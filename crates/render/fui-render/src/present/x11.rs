//! Presents a frame to an X11 window over the wire, in bands the server accepts.
//!
//! The connection is a pure-Rust X11 connection: presentation does not use `libxcb` or its
//! file-descriptor passing, which older systems such as Kylin V4 lack. Whole rows are sent in
//! bands that fit the server's request limit; a 4K frame is larger than that limit on servers
//! which accept only small requests, as an X11 connection forwarded over `ssh` does.

use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::{
    ConnectionExt as _, CreateGCAux, Gcontext, ImageFormat, ImageOrder, Window as XWindow,
};
use x11rb::rust_connection::RustConnection;

/// Bytes a `PutImage` request takes besides the image, a whole number of four-byte words.
const HEADER: usize = 24;

/// A connection that draws the presented pixels into the window itself.
pub(crate) struct Wire {
    connection: RustConnection,
    window: XWindow,
    gc: Gcontext,
    /// Depth of the window, which every `PutImage` names.
    depth: u8,
    /// The most bytes one request may take, image included.
    limit: usize,
    /// False once drawing failed, which stops further presentation attempts.
    enabled: bool,
}

impl Wire {
    /// `None` for a window that is not X11 or uses a pixel format that cannot be drawn to over
    /// the wire.
    pub(crate) fn new(window: &Window) -> Option<Self> {
        let id = match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Xlib(handle) => XWindow::try_from(handle.window).ok()?,
            RawWindowHandle::Xcb(handle) => handle.window.get(),
            _ => return None,
        };
        let (connection, _) = RustConnection::connect(None).ok()?;
        let setup = connection.setup();
        // A pixel travels as a `u32` of the host's byte order, which the server has to read.
        let lsb_first = setup.image_byte_order == ImageOrder::LSB_FIRST;
        if lsb_first != cfg!(target_endian = "little") {
            return None;
        }
        let depth = connection.get_geometry(id).ok()?.reply().ok()?.depth;
        // A pixel travels as a `u32`; the window's depth must have a format the server reads so.
        let pixel = setup
            .pixmap_formats
            .iter()
            .any(|format| format.depth == depth && format.bits_per_pixel == 32);
        if !pixel {
            return None;
        }
        let gc = connection.generate_id().ok()?;
        let aux = CreateGCAux::new().graphics_exposures(0);
        connection.create_gc(gc, id, &aux).ok()?;
        Some(Self {
            limit: connection.maximum_request_bytes(),
            connection,
            window: id,
            gc,
            depth,
            enabled: true,
        })
    }

    /// Draws `pixels`, a `width` by `height` frame, into the window; false when it cannot do so
    /// or drawing failed, which stops further attempts.
    pub(crate) fn present(&mut self, pixels: &[u32], width: u32, height: u32) -> bool {
        // A `PutImage` names the width in a `u16` and the row of a band in an `i16`.
        if !self.enabled
            || width == 0
            || height == 0
            || width > u16::MAX.into()
            || height > i16::MAX as u32
        {
            return false;
        }
        let (width_u16, width) = (width as u16, width as usize);
        let height = height as usize;
        let stride = width * 4;
        let rows = band_rows(self.limit, stride);
        if rows == 0 {
            self.enabled = false;
            return false;
        }
        if width.checked_mul(height).is_none_or(|count| pixels.len() < count) {
            return false;
        }
        let data = bytes(pixels);
        for top in (0..height).step_by(rows) {
            let band = rows.min(height - top);
            let sent = self.connection.put_image(
                ImageFormat::Z_PIXMAP,
                self.window,
                self.gc,
                width_u16,
                band as u16,
                0,
                top as i16,
                0,
                self.depth,
                &data[top * stride..(top + band) * stride],
            );
            // Flushing a band as it goes keeps a slow link from buffering the whole frame, and lets
            // the server draw the top of it while the rest still travels.
            if sent.is_err() || self.connection.flush().is_err() {
                self.enabled = false;
                return false;
            }
        }
        true
    }
}

impl Drop for Wire {
    fn drop(&mut self) {
        let _ = self.connection.free_gc(self.gc);
        let _ = self.connection.flush();
    }
}

/// Whole rows of `stride` bytes that fit in one request of up to `limit` bytes, header included;
/// 0 when not even one does.
fn band_rows(limit: usize, stride: usize) -> usize {
    limit.saturating_sub(HEADER) / stride
}

/// `pixels` as the bytes the server reads, [`Wire::new`] having checked the order.
#[allow(unsafe_code)]
fn bytes(pixels: &[u32]) -> &[u8] {
    // SAFETY: every byte of a `u32` is a valid `u8`, and the slice borrows `pixels`.
    unsafe { std::slice::from_raw_parts(pixels.as_ptr().cast(), pixels.len() * 4) }
}

#[cfg(test)]
mod tests {
    use super::{HEADER, band_rows};

    #[test]
    fn a_4k_frame_is_split_into_bands_that_fit_one_request() {
        let (limit, stride, height) = (16_777_212, 3840 * 4, 2106_usize);
        let rows = band_rows(limit, stride);
        assert_eq!(rows, 1092);
        assert!(HEADER + rows * stride <= limit, "a band fits the request");
        assert_eq!(height.div_ceil(rows), 2, "a 4K frame goes in two bands");
        assert_eq!(
            band_rows(HEADER, stride),
            0,
            "a limit under one row fits none"
        );
    }
}
