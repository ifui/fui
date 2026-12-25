# fui-render

FUI 的渲染层：文字整形、字形栅格化，以及向窗口或离屏图像进行 CPU 合成；不创建 GPU 上下文，也不嵌入 WebView。它不包含事件循环与控件，可供需要脱离控件层自绘的应用使用。

```rust
use fui_render::{Color, Rect, Renderer};

let mut renderer = Renderer::offscreen(200.0, 100.0, 2.0, Color::hex(0xffffff))?;
renderer.draw(|frame| {
    frame.rounded(Rect::new(20.0, 20.0, 160.0, 60.0), 8.0, Color::hex(0x2563eb));
});
let image = renderer.snapshot().expect("离屏渲染器会保留最后一帧");
assert_eq!((image.width, image.height), (400, 200));
# Ok::<(), fui_render::Error>(())
```

应用通常只需依赖 `fui`（见[使用指南](../../../docs/guide.md)），它重导出常用绘制类型；只有不经过控件层时才需要直接依赖本 crate。分层与职责边界见[架构文档](../../../docs/architecture.md)。本 crate 当前 `publish = false`。

## 许可与归属

本 crate 以 Apache-2.0 许可，详见仓库根 [LICENSE](../../../LICENSE)、[NOTICE](../../../NOTICE) 与 [TRADEMARKS.md](../../../TRADEMARKS.md)。渲染层源自 Winc，原始版权与许可声明见根 NOTICE 及[上游与许可](../../../docs/upstream.md)。
