# 应用开发指南

已经有第一个窗口后，这一页说明怎样组织状态、主题、字体与窗口选项。第一次接入请看[快速上手](quickstart.md)；按组件查用法与样式看[组件与样式](components.md)。

## 接入与入口

应用通过 Cargo path 依赖本仓库的 `crates/ui/fui`，当前**未发布到 crates.io**。入口是 `fui::run(options, app)`：`app` 实现 `fui::App`，在 `App::ui(&mut self, ui)` 中声明界面：

```rust
use fui::{App, Options, Ui};

struct AppState {
    name: String,
}

impl App for AppState {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(24).gap(12).children(|ui| {
            ui.field("名称").children(|ui| {
                ui.text_input(&mut self.name);
            });
            ui.text(format_args!("你好，{}", self.name)).muted();
        });
    }
}

fn main() -> Result<(), fui::Error> {
    fui::run(Options::new("开发指南"), AppState { name: String::new() })
}
```

`fui::run` 需要图形桌面会话；无窗口环境应使用 `fui-test` 验证界面逻辑，见[测试](testing.md)。多窗口示例在 `crates/ui/fui/examples/windows.rs`；桌面集成 crate 另行提供单实例、全局快捷键、托盘与系统通知，不放在核心 `fui` 中。

## 状态与副作用

每次处理输入时，`App::ui` 可能被调用多次，同一段回调也可能在一帧中重入。把界面写成“由当前状态得到界面”的纯声明，再由交互返回值修改状态：

- 用 `clicked()`、`changed()`、`submitted()` 等返回值触发一次业务动作，不在布局链中顺带执行网络请求或磁盘写入。
- 一次性任务放进状态标志或命令队列，在用户动作确定后执行；弹窗不要仅凭某次布局被构建就弹出。
- 列表项需要稳定身份时用 `Ui::key`。长列表优先用 `ui.list(count)`，它只构建可见行。
- 动画以 `ui.elapsed()` 为时钟，在动画期间 `ui.request_repaint_after(Duration)` 或 `ui.request_repaint()`；动画结束后停止请求，避免空闲时持续重绘。
- 界面状态归应用所有，FUI 不会替你自动保存表单。需要持久化时明确区分草稿、已提交数据与待办动作。

后台任务不要直接操作界面状态。常见做法是让线程把结果发到 `std::sync::mpsc` 通道或应用自己的线程安全队列，再调用启动任务时取得的 `Waker::wake()`；下一帧在 UI 线程从队列收取结果并更新 `App`。`let waker = ui.waker();` 取得能在其他线程调用的唤醒句柄。界面只在 UI 线程构建和修改，这样不会跨线程读写控件状态。

## 主题与外观

默认主题、明暗主题和主色由 `Options` 传入。下面的配置跟随系统外观，浅色与深色共用同一个蓝色主色：

```rust
use fui::{Appearance, BaseColor, Color, Options, Theme};

let accent = Color::hex(0x2563eb);
let options = Options::new("主题示例")
    .appearance(Appearance::System)
    .themes(
        Theme::light().with_base_color(BaseColor::Slate).with_accent(accent),
        Theme::dark().with_base_color(BaseColor::Slate).with_accent(accent),
    );
```

`Theme` 的常用构建方法：

| 方法 | 作用 |
| --- | --- |
| `Theme::light()` / `Theme::dark()` | 从浅色或深色基准开始 |
| `.with_base_color(BaseColor::…)` | 换一组中性色；有 Zinc、Slate、Gray、Neutral、Stone |
| `.with_accent(Color)` | 换主色及其交互状态色 |
| `.with_font_size(f32)` / `.with_text_scale(f32)` | 改字号或文字缩放 |
| `.with_radius(f32)` / `.compact()` | 改圆角或更紧凑的密度 |
| `.with_motion_effect(…)` | 调整动效；应用也可以按无障碍偏好减少动效 |

`Options::text_scale(TextScale::System)` 是默认行为；需要固定文字比例时使用 `TextScale::Fixed(1.0)`（范围 0.5–3）。窗口打开后仍可动态切换：

```rust
if ui.segmented(&mut self.appearance).aria_label("外观").children(|group| {
    group.item(Appearance::Light, "浅色");
    group.item(Appearance::Dark, "深色");
    group.item(Appearance::System, "跟随系统");
}) {
    ui.set_appearance(self.appearance);
}
```

`Ui::set_theme`、`Ui::set_themes`、`Ui::set_text_scale` 也可在运行中调用；主题切换后保持应用状态不变。

自定义容器和自绘都从当前主题取色，不要硬编码只适合浅色的数值：

```rust
let theme = ui.theme();
ui.column()
    .w_fill()
    .p(theme.spacing * 2.0)
    .gap(theme.spacing)
    .bg(theme.surface)
    .bordered()
    .rounded(theme.radius_lg)
    .children(|ui| {
        ui.heading("面板");
        ui.text("次要说明").muted();
    });
```

`Theme` 公开了语义色字段（如 `background`、`surface`、`foreground`、`muted_foreground`、`border`、`accent`、`danger`、`success`、`warning` 及其交互状态）和尺寸字段（`spacing`、`radius`、`control_height`、`row_height` 等）。内置控件和自绘共用这些值；需要精确字段列表时看 `Theme` 的 rustdoc。

## 字体与文本

默认字体栈来自系统。部署到另一台机器前，请确认目标机有覆盖界面文字（尤其是中文、符号和等宽文本）的字体。可以用 `FontSpec` 追加应用字体或回退字体：

- `FontSpec::Name("Noto Sans CJK SC".into())`：按系统字体名/族名查找。
- `FontSpec::Path("assets/fonts/app.ttf".into())`：运行时打开字体文件；确认启动后的工作目录能找到它。
- `FontSpec::Bytes(include_bytes!("../assets/app.ttf"))`：编译进二进制，启动不依赖外部字体文件；字体文件增大二进制体积。
- `FontSpec::Generic(…)`：请求系统提供某一类字体。

```rust
use fui::{FontSpec, Options};

let options = Options::new("字体示例")
    .font(FontSpec::Bytes(include_bytes!("../assets/MySans.ttf")))
    .mono_font(FontSpec::Bytes(include_bytes!("../assets/MyMono.ttf")));
```

`Options::font` 追加普通字体的回退项，`Options::mono_font` 追加等宽字体回退项；需要完整控制字重、字体族和文本样式栈时使用 `Options::fonts(FontSet)`。请只打包你有权再分发的字体，并随包保留其许可证；字体许可与 FUI 的代码许可分别处理。

文字直接放在 `ui.text(…)`、`ui.heading(…)`、`ui.title(…)` 中，返回的元素可链式设置 `.muted()`、`.text_sm()`、`.text_color(…)` 等样式。输入、显示与换行遵循 Unicode；字符计数不要用 UTF-8 字节长度冒充字符数，见[架构](architecture.md)。

## 窗口与交互

启动窗口由 `Options` 设定，常用项包括 `new(title)`、`size(w, h)`、`min_size`、`max_size`、`resizable(bool)`、`centered()`、`fullscreen(bool)`、`maximized(bool)`、`always_on_top(bool)`、`decorations(bool)`、`transparent(bool)`、`app_id(…)` 和 `icon(Bitmap)`。完整选项与平台边界以 rustdoc 和[兼容性](compatibility.md)为准。

运行中可以 `ui.set_title(…)` 改标题，`ui.quit()` 退出自身；`ui.set_fullscreen`、`ui.set_always_on_top`、`ui.show_window` / `ui.hide_window`、`ui.minimize_window` 等调整窗口。键盘快捷键用 `ui.shortcut_pressed(Shortcut::command(','))` 读取；窗口缩放或布局尺寸用 `ui.window_size()` 与 `ui.scale_factor()`。

可访问性与键盘操作不是“附加样式”：

- 输入用 `ui.field("字段名")` 命名，按钮、标签本身提供可见文字。
- 纯图标按钮加 `.aria_label("…")` 并提供 `.tooltip("…")`；不要只有图标而没有可读名称。
- 保持 Tab 顺序与可见焦点让键盘用户能完成全部操作；拖拽重排等操作同时提供键盘路径（例如 `ui.reorderable`）。
- 输入框使用 `submitted()` 响应回车；需要禁用某动作时用 `.disabled(条件)` 而不是只改变颜色。

## 可选特性

`crates/ui/fui` 的默认特性为空（`default = []`）；按需启用：

| 特性 | 作用 |
| --- | --- |
| `jpeg` | JPEG 图片解码（`Bitmap::from_jpeg`） |
| `webp` | WebP 图片解码（`Bitmap::from_webp`） |
| `i18n` | `fui::i18n` 与 `t!` 宏的 Fluent 翻译支持 |
| `word-break` | 泰语、老挝语、高棉语、缅甸语按词换行（会增加字典体积） |
| `win7-compat` | 实验性 Windows 7 MSVC x64 导入兼容；非常规发行构建，边界见[兼容性](compatibility.md) |
| `png` | 为兼容旧配置保留的空特性；PNG 解码已默认内置 |

`--all-features` 用于全量检查，不等于默认发行配置；发布时只开启自己实际使用的特性。需要 `i18n` 的示例命令是 `cargo run -p fui --example i18n --features i18n`。

## 进一步阅读

仓库的 `crates/ui/fui/examples/` 有 `hello`、`gallery`、`catalog`、`theme`、`list`、`overlay`、`canvas`、`icons`、`i18n`、`windows` 等可运行示例。组件的取舍与样式写法见[组件与样式](components.md)；交付前的打包与运行库注意事项见[部署](deployment.md)；分层与设计约束见[架构](architecture.md)；上游来源与许可见[上游与许可](upstream.md)。
