//! 复用像素重建位图后的重绘。

use super::*;

#[test]
fn rebuilding_a_bitmap_from_reused_pixels_repaints_it() {
    struct Picture {
        pixels: Arc<[u8]>,
        red: u8,
    }

    impl App for Picture {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            // The previous frame's Bitmap has been dropped by the time this runs.
            Arc::get_mut(&mut self.pixels).unwrap()[0] = self.red;
            let bitmap = Bitmap::from_rgba(1, 1, self.pixels.clone()).unwrap();
            ui.image(&bitmap).size(16, 16);
        }
    }

    let mut target = Offscreen::new(64.0, 64.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Picture {
        pixels: Arc::from([0, 0, 255, 255]),
        red: 0,
    };
    let pixel = |target: &Offscreen| target.snapshot().pixels[8 * 64 + 8] & 0x00ff_ffff;
    ctx.frame(&mut target, &mut app);
    assert_eq!(pixel(&target), 0x0000ff);
    app.red = 255;
    ctx.frame(&mut target, &mut app);
    assert_eq!(pixel(&target), 0xff00ff);
}
