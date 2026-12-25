//! XIM 回调状态机：实现 `zed_xim::ClientHandler`，维护输入法与输入上下文的映射、预编辑文本与光标、同步按键期望及待取回的 `TextEvent` 队列，并在组合开始时重新发送光标位置。

use std::collections::HashMap;

use x11rb::protocol::xproto::{KeyPressEvent, Window};
use zed_xim::{
    AHashMap, AttributeName, CaretDirection, CaretStyle, Client, ClientError, ClientHandler,
    ForwardEventFlag, InputStyle, PreeditDrawStatus,
};

use super::{XimClient, locale, spot_attributes};
use crate::platform::TextEvent;

#[derive(Default)]
pub(super) struct Preedit {
    text: Vec<char>,
    caret: usize,
}

#[derive(Default)]
pub(super) struct Handler {
    pub(super) im_id: u16,
    /// The window waiting for the first input context.
    pub(super) pending_window: Option<Window>,
    /// The window waiting for the input context just asked for.
    pub(super) pending_ic: Option<Window>,
    /// The input context of each window.
    pub(super) ics: HashMap<Window, u16>,
    /// The window of each input context.
    pub(super) windows_by_ic: HashMap<u16, Window>,
    /// The spot of each input context, in physical pixels of its window.
    pub(super) spots: HashMap<u16, (i16, i16)>,
    /// The composition in progress of each input context.
    pub(super) preedit: HashMap<u16, Preedit>,
    /// The key event being forwarded while waiting for its reply.
    pub(super) expected: Option<(u8, u8)>,
    /// Whether the server returned that key event as unconsumed.
    pub(super) forwarded: bool,
    /// Text changes, with the window they belong to.
    pub(super) events: Vec<(Window, TextEvent)>,
    pub(super) disconnected: bool,
}
impl Handler {
    pub(super) fn new(window: Window) -> Self {
        Handler {
            pending_window: Some(window),
            ..Handler::default()
        }
    }

    pub(super) fn create_ic(
        &mut self,
        client: &mut XimClient,
        im: u16,
        window: Window,
    ) -> Result<(), ClientError> {
        let attributes = client
            .build_ic_attributes()
            .push(
                AttributeName::InputStyle,
                InputStyle::PREEDIT_CALLBACKS | InputStyle::STATUS_NOTHING,
            )
            .push(AttributeName::ClientWindow, window)
            .push(AttributeName::FocusWindow, window)
            .build();
        self.pending_ic = Some(window);
        client.create_ic(im, attributes)
    }

    fn push(&mut self, ic: u16, event: TextEvent) {
        if let Some(&window) = self.windows_by_ic.get(&ic) {
            self.events.push((window, event));
        }
    }

    pub(super) fn clear_preedit(&mut self, ic: u16) {
        if self.preedit.remove(&ic).is_some() {
            self.push(ic, TextEvent::Preedit(String::new(), None));
        }
    }

    fn emit_preedit(&mut self, ic: u16) {
        let Some(preedit) = self.preedit.get(&ic) else {
            return;
        };
        let text: String = preedit.text.iter().collect();
        let caret: usize = preedit.text.iter().take(preedit.caret).map(|c| c.len_utf8()).sum();
        self.push(ic, TextEvent::Preedit(text, Some((caret, caret))));
    }

    /// Sends the spot again when the composition starts or changes, as some input methods read
    /// it then.
    fn resend_spot(&self, client: &mut XimClient, im: u16, ic: u16) -> Result<(), ClientError> {
        if let Some(&spot) = self.spots.get(&ic) {
            let attributes = spot_attributes(client, spot);
            if !attributes.is_empty() {
                client.set_ic_values(im, ic, attributes)?;
            }
        }
        Ok(())
    }
}

impl ClientHandler<XimClient> for Handler {
    fn handle_connect(&mut self, client: &mut XimClient) -> Result<(), ClientError> {
        client.open(&locale())
    }

    fn handle_open(
        &mut self,
        client: &mut XimClient,
        input_method_id: u16,
    ) -> Result<(), ClientError> {
        self.im_id = input_method_id;
        client.get_im_values(input_method_id, &[AttributeName::QueryInputStyle])
    }

    fn handle_get_im_values(
        &mut self,
        client: &mut XimClient,
        input_method_id: u16,
        _attributes: AHashMap<AttributeName, Vec<u8>>,
    ) -> Result<(), ClientError> {
        match self.pending_window.take() {
            Some(window) => self.create_ic(client, input_method_id, window),
            None => Ok(()),
        }
    }

    fn handle_create_ic(
        &mut self,
        _client: &mut XimClient,
        _input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        if let Some(window) = self.pending_ic.take() {
            self.ics.insert(window, input_context_id);
            self.windows_by_ic.insert(input_context_id, window);
        }
        Ok(())
    }

    fn handle_commit(
        &mut self,
        _client: &mut XimClient,
        _input_method_id: u16,
        input_context_id: u16,
        text: &str,
    ) -> Result<(), ClientError> {
        self.preedit.remove(&input_context_id);
        self.push(input_context_id, TextEvent::Commit(text.to_owned()));
        Ok(())
    }

    fn handle_forward_event(
        &mut self,
        _client: &mut XimClient,
        _input_method_id: u16,
        _input_context_id: u16,
        _flag: ForwardEventFlag,
        xev: KeyPressEvent,
    ) -> Result<(), ClientError> {
        if self.expected == Some((xev.detail, xev.response_type)) {
            self.forwarded = true;
        }
        Ok(())
    }

    fn handle_preedit_start(
        &mut self,
        client: &mut XimClient,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.preedit.insert(input_context_id, Preedit::default());
        self.push(input_context_id, TextEvent::Preedit(String::new(), None));
        self.resend_spot(client, input_method_id, input_context_id)
    }

    fn handle_preedit_draw(
        &mut self,
        client: &mut XimClient,
        input_method_id: u16,
        input_context_id: u16,
        caret: i32,
        chg_first: i32,
        chg_len: i32,
        status: PreeditDrawStatus,
        preedit_string: &str,
        _feedbacks: Vec<zed_xim::Feedback>,
    ) -> Result<(), ClientError> {
        let preedit = self.preedit.entry(input_context_id).or_default();
        let len = preedit.text.len();
        let start = (chg_first.max(0) as usize).min(len);
        let count = chg_len.max(0) as usize;
        let end = start.saturating_add(count).min(len);
        let replacement: Vec<char> = if status.contains(PreeditDrawStatus::NO_STRING) {
            Vec::new()
        } else {
            preedit_string.chars().collect()
        };
        preedit.text.splice(start..end, replacement);
        if caret >= 0 {
            preedit.caret = (caret as usize).min(preedit.text.len());
        } else {
            preedit.caret = preedit.caret.min(preedit.text.len());
        }
        self.emit_preedit(input_context_id);
        self.resend_spot(client, input_method_id, input_context_id)
    }

    fn handle_preedit_caret(
        &mut self,
        _client: &mut XimClient,
        _input_method_id: u16,
        input_context_id: u16,
        position: &mut i32,
        direction: CaretDirection,
        _style: CaretStyle,
    ) -> Result<(), ClientError> {
        if direction == CaretDirection::AbsolutePosition && *position >= 0 {
            if let Some(preedit) = self.preedit.get_mut(&input_context_id) {
                preedit.caret = (*position as usize).min(preedit.text.len());
            }
            self.emit_preedit(input_context_id);
        }
        Ok(())
    }

    fn handle_preedit_done(
        &mut self,
        _client: &mut XimClient,
        _input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.preedit.remove(&input_context_id);
        self.push(input_context_id, TextEvent::Preedit(String::new(), None));
        Ok(())
    }

    fn handle_reset_ic(
        &mut self,
        _client: &mut XimClient,
        _input_method_id: u16,
        input_context_id: u16,
        _preedit_text: &str,
    ) -> Result<(), ClientError> {
        self.preedit.remove(&input_context_id);
        self.push(input_context_id, TextEvent::Preedit(String::new(), None));
        Ok(())
    }

    fn handle_disconnect(&mut self) {
        self.disconnected = true;
    }
}
