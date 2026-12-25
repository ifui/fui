# fui-icons

FUI 的线条图标集：24 × 24 网格、2 单位线宽、圆头圆角连接。图标只是纯几何数据（线段、圆、圆弧），可用于任意渲染器；本 crate 无第三方依赖并支持 `no_std`。

## 几何数据

```rust
use fui_icons::{IconName, Shape};

for shape in &IconName::Folder.shapes() {
    match shape {
        Shape::Line { from, to } => println!("线段：{from:?} -> {to:?}"),
        Shape::Circle { center, radius } => println!("圆：{center:?}，半径 {radius}"),
        Shape::Arc { center, radius, start, end } => {
            println!("圆弧：{center:?}，半径 {radius}，{start}° 到 {end}°")
        }
    }
}
```

绘制时把坐标乘以 `size / GRID`，线宽按 `STROKE_WIDTH` 网格单位缩放。

## SVG 输出

默认启用 `std` feature 时可以把图标输出为 SVG，描边继承当前文字颜色：

```rust
use fui_icons::IconName;

let svg = IconName::Search.to_svg();
assert!(svg.starts_with("<svg"));
```

## 名称、检索与分类

`IconName::ALL` 列出全部图标；`name()` 返回代码中的名称，`keywords()` 返回用于搜索的英文关键词，`category()` 返回 `Category`（如箭头、文件、媒体、设备），`Category::ALL` 按展示顺序排列。

FUI 不运营在线图标浏览站点；图标清单、几何数据与说明以本仓库源码和文档为准。

## 许可与归属

本 crate 以 Apache-2.0 许可，详见仓库根 [LICENSE](../../../LICENSE)、[NOTICE](../../../NOTICE) 与 [TRADEMARKS.md](../../../TRADEMARKS.md)。来源与商标边界见[上游与许可](../../../docs/upstream.md)。
