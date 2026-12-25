//! XIM 协议消息泵：轮询并推进 X 连接事件，拦截 `zed-xim` 未暴露或会 panic 的 `SyncReply`、`Commit`、`PreeditDraw`、`ResetIcReply` 等消息，安全解码 `COMPOUND_TEXT` 并通过其传输层回复同步请求。

use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, CLIENT_MESSAGE_EVENT, ClientMessageEvent, ConnectionExt as _, Window,
};
use zed_xim::x11rb::HasConnection;
use zed_xim::{Client, ClientHandler, CommitData, PreeditDrawStatus, Request};

use super::client::Xim;
use super::compound::decode_compound_text;

impl Xim {
    pub(super) fn pump(&mut self) -> Result<(), ()> {
        loop {
            let event = match self.client.conn().poll_for_event() {
                Ok(Some(event)) => event,
                Ok(None) => return Ok(()),
                Err(_) => return Err(()),
            };
            self.handle_event(event)?;
        }
    }

    pub(super) fn pump_until(
        &mut self,
        deadline: Instant,
        mut done: impl FnMut(&Self) -> bool,
    ) -> Result<bool, ()> {
        loop {
            self.pump()?;
            if done(self) {
                return Ok(true);
            }
            let now = Instant::now();
            if now >= deadline {
                return Ok(false);
            }
            std::thread::sleep((deadline - now).min(Duration::from_millis(1)));
        }
    }

    fn handle_event(&mut self, event: Event) -> Result<(), ()> {
        if let Event::KeyPress(key) | Event::KeyRelease(key) = &event
            && let Some(state) = self.windows.get_mut(&key.event)
        {
            if state.selected {
                state.keys.push_back(*key);
            }
            return Ok(());
        }
        if self.handle_protocol_event(&event)? {
            if self.handler.disconnected {
                return Err(());
            }
            return Ok(());
        }
        self.client.filter_event(&event, &mut self.handler).map_err(|_| ())?;
        if self.handler.disconnected {
            return Err(());
        }
        Ok(())
    }

    /// Intercepts XIM protocol messages that `zed-xim` either does not surface (`SyncReply`) or
    /// decodes with `.expect("Encoding Error")` (`Commit`, `PreeditDraw`, `ResetIcReply`), so
    /// unsupported or mixed-charset `COMPOUND_TEXT` never panics the main thread.
    fn handle_protocol_event(&mut self, event: &Event) -> Result<bool, ()> {
        let Event::ClientMessage(message) = event else {
            return Ok(false);
        };
        if message.type_ != self.protocol {
            return Ok(false);
        }
        let (data, property) = match message.format {
            8 => (message.data.as_data8().to_vec(), None),
            32 => {
                let [length, atom, ..] = message.data.as_data32();
                let Ok(cookie) = self.client.conn().get_property(
                    false,
                    message.window,
                    atom,
                    AtomEnum::ANY,
                    0,
                    length,
                ) else {
                    return Ok(false);
                };
                match cookie.reply() {
                    Ok(reply) if reply.value_len > 0 => (reply.value, Some((message.window, atom))),
                    _ => return Ok(false),
                }
            }
            _ => return Ok(false),
        };
        let Ok(request) = zed_xim::read::<Request>(&data) else {
            return Ok(false);
        };
        match request {
            Request::SyncReply { .. } => {
                self.pending_sync = self.pending_sync.saturating_sub(1);
                self.delete_protocol_property(property);
                Ok(true)
            }
            Request::Commit {
                input_method_id,
                input_context_id,
                data,
            } => {
                self.delete_protocol_property(property);
                let sync = match data {
                    CommitData::Keysym { syncronous, .. } => syncronous,
                    CommitData::Chars {
                        commited,
                        syncronous,
                    }
                    | CommitData::Both {
                        commited,
                        syncronous,
                        ..
                    } => {
                        if let Some(text) = decode_compound_text(&commited) {
                            let _ = self.handler.handle_commit(
                                &mut self.client,
                                input_method_id,
                                input_context_id,
                                &text,
                            );
                        }
                        syncronous
                    }
                };
                if sync {
                    self.send_sync_reply(message.window, input_method_id, input_context_id)?;
                }
                Ok(true)
            }
            Request::PreeditDraw {
                input_method_id,
                input_context_id,
                caret,
                chg_first,
                chg_length,
                preedit_string,
                status,
                feedbacks,
            } => {
                self.delete_protocol_property(property);
                let text = if status.contains(PreeditDrawStatus::NO_STRING) {
                    String::new()
                } else {
                    decode_compound_text(&preedit_string).unwrap_or_default()
                };
                self.handler
                    .handle_preedit_draw(
                        &mut self.client,
                        input_method_id,
                        input_context_id,
                        caret,
                        chg_first,
                        chg_length,
                        status,
                        &text,
                        feedbacks,
                    )
                    .map_err(|_| ())?;
                Ok(true)
            }
            Request::ResetIcReply {
                input_method_id,
                input_context_id,
                preedit_string,
            } => {
                self.delete_protocol_property(property);
                let text = decode_compound_text(&preedit_string).unwrap_or_default();
                self.handler
                    .handle_reset_ic(&mut self.client, input_method_id, input_context_id, &text)
                    .map_err(|_| ())?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn delete_protocol_property(&self, property: Option<(Window, Atom)>) {
        if let Some((window, atom)) = property {
            let _ = self.client.conn().delete_property(window, atom);
        }
    }

    /// Replies to a synchronous XIM request through `zed-xim`'s own transport layer.
    fn send_sync_reply(
        &mut self,
        window: Window,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ()> {
        let mut data = [0u8; 20];
        zed_xim::write(
            Request::Sync {
                input_method_id,
                input_context_id,
            },
            &mut data,
        );
        let event = Event::ClientMessage(ClientMessageEvent {
            response_type: CLIENT_MESSAGE_EVENT,
            format: 8,
            sequence: 0,
            window,
            type_: self.protocol,
            data: data.into(),
        });
        self.client.filter_event(&event, &mut self.handler).map_err(|_| ())?;
        Ok(())
    }
}
