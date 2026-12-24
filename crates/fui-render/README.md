# fui-render

The rendering layer of FUI: text shaping, glyph
rasterization and CPU composition into a window or an offscreen image. No GPU context is created.

Applications use the [`fui`](https://crates.io/crates/fui) crate, which re-exports the types
needed for custom drawing. Depend on this crate directly only to draw without the widget layer.

```rust
use fui_render::{Color, Rect, Renderer};

let mut renderer = Renderer::offscreen(200.0, 100.0, 2.0, Color::hex(0xffffff))?;
renderer.draw(|frame| {
    frame.rounded(Rect::new(20.0, 20.0, 160.0, 60.0), 8.0, Color::hex(0x2563eb));
});
let image = renderer.snapshot().expect("an offscreen renderer keeps its frame");
assert_eq!((image.width, image.height), (400, 200));
# Ok::<(), fui_render::Error>(())
```

Licensed under Apache-2.0. The license does not cover the FUI name or logo; see
[TRADEMARKS.md](https://github.com/DEEIX-AI/cpui/blob/main/TRADEMARKS.md).
