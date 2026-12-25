# 快速上手

这一页让你在自己的 Rust 项目里写出并运行第一个 FUI 窗口。FUI 当前是 **0.1.0 Phase 0 预发布**，接口仍可能变化；可运行的完整示例在仓库的 `crates/ui/fui/examples/` 中。

## 1. 准备环境

- **Rust 1.89 或更新**（edition 2024）。用 `rustc --version` 与 `cargo --version` 确认。
- 一个图形桌面会话与可用的系统字体。FUI 的窗口由 `winit` 创建；实际能否启动取决于目标平台的桌面会话、系统字体与运行库，已有证据和未验证范围见[兼容性](compatibility.md)。无显示服务的 SSH 会话不能打开窗口。
- 首次拉取依赖需要访问 crates.io，之后的开发可以按需使用 `--offline`。

不需要 Node.js、WebView2、Tauri CLI，也不需要 GPU 图形上下文。FUI 使用 CPU 自绘，但仍然需要操作系统的窗口、显示服务与字体等运行库，详见[部署](deployment.md)与[兼容性](compatibility.md)。

## 2. 添加依赖

所有 crate 目前都是 `publish = false`，**没有发布到 crates.io**。在自己的 `Cargo.toml` 中用 Cargo path 依赖接入本仓库的核心 crate；按你本机的目录布局调整相对路径：

```toml
[dependencies]
fui = { path = "../fui/crates/ui/fui" }
```

应用只依赖 `fui` 即可，渲染层与图标集由它传递依赖。图片解码等可选能力按需启用：

```toml
[dependencies]
fui = { path = "../fui/crates/ui/fui", features = ["jpeg", "webp"] }
```

各特性的用途见[使用指南](guide.md#可选特性)。日常运行不要启用 `win7-compat`，它是单独的实验构建，不是常规发行配置。

## 3. 写一个计数器

把下面的代码放到你的应用入口（例如 `src/main.rs`）。这是一个完整的最小应用：

```rust
use fui::{App, Options, Ui};

#[derive(Default)]
struct Counter {
    count: u32,
}

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(24).gap(12).children(|ui| {
            ui.heading(format_args!("点击 {} 次", self.count));
            ui.row().gap(8).children(|ui| {
                if ui.button("加一").primary().clicked() {
                    self.count += 1;
                }
                if ui.button("清零").outline().clicked() {
                    self.count = 0;
                }
            });
        });
    }
}

fn main() -> Result<(), fui::Error> {
    fui::run(Options::new("计数器"), Counter::default())
}
```

在自己的项目里运行：

```sh
cargo run
```

窗口打开后，点击按钮会更新并显示新的次数。应用状态保存在 `Counter` 中；`App::ui` 在需要时重新构建界面，按钮的 `clicked()` 只在本次交互命中时返回 `true`。

## 4. 在仓库里先看示例

如果是在 FUI 仓库里体验，可以跳过上面的建项目步骤，直接运行已有的示例（需要图形桌面会话与字体）：

```sh
cargo run -p fui --example hello
cargo run -p fui --example theme
cargo run -p fui --example catalog
cargo run -p fui --example gallery
```

- `hello`：最小控件与状态。
- `theme`：切换明暗主题、主色、字体大小、圆角与密度。
- `catalog`：控件目录与常用样式，按页面查看变体与状态。
- `gallery`：把控件组合成更完整的页面。

列表、覆盖层、自绘与多窗口分别看 `list`、`overlay`、`canvas`、`windows`；需要 `i18n` 特性时运行 `cargo run -p fui --example i18n --features i18n`。

## 5. 接下来读什么

- 想做真实页面：看[组件与样式](components.md)，从布局、按钮、输入与数据展示开始。
- 需要状态管理、主题、字体、窗口选项与背景任务：看[使用指南](guide.md)。
- 要交付给别人运行：看[部署](deployment.md)，包括 release 构建、字体与资源、平台运行库和打包检查清单。
- 要自动化验证界面：看[测试](testing.md)。逻辑和界面交互可以用 `fui-test` 无窗口运行。

如果在第一步就遇到问题：先确认你在图形桌面会话中运行，再用仓库的 `cargo run -p fui --example hello` 检查环境。Linux 上缺显示服务、缺少桌面运行库或系统字体时，窗口可能无法创建或文字缺失，排查顺序见[部署](deployment.md#排查运行问题)与[兼容性](compatibility.md)。
