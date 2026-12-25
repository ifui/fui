# 架构

FUI 把桌面界面拆成“渲染、UI 核心、可选桌面能力、测试、探针”几个职责层：界面和文本排版在 Rust 进程内完成，CPU 生成帧，窗口只负责事件与呈现。仓库从 CPUI 固定快照起步，来源与许可见[上游与许可](upstream.md)。

## 分层与目录

```text
crates/
  render/fui-render/     文本整形、字形栅格化、CPU 合成与呈现
  ui/fui/                immediate-mode UI 核心
  ui/fui-icons/          纯几何线条图标集
  desktop/fui-desktop/   单实例、全局快捷键、托盘图标
  desktop/fui-notify/    系统通知
  testing/fui-test/      无窗口 Harness 与快照
  apps/fui-probe/        Phase 0 真机兼容性探针
docs/                    FUI 对外文档与图像
vendor/                  第三方 crate 的最小本地补丁
assets/                  字体等资源
.github/                 FUI 自有 CI 工作流定义
```

| 层 / crate | 职责 | 边界 |
| --- | --- | --- |
| `crates/render/fui-render` | 字体选择/整形、字形栅格化、路径与文字绘制、CPU 合成、向窗口表面呈现 | 不承载应用模型、控件语义或事件循环；不引入 GPU 上下文 |
| `crates/ui/fui` | 立即模式应用模型（`App`/`Ui`）、布局、控件、样式与主题、输入/IME、焦点、动画、可访问性语义；宿主接入 API（`Context`、`FrameOutput`、`Offscreen`）及窗口运行器 | 不包含 fuly-burn 等业务逻辑；核心不依赖可选桌面 crate |
| `crates/ui/fui-icons` | 24×24 网格线条图标，以线、圆、弧的纯几何数据表示；可按需输出 SVG | 无第三方依赖；`std` 仅用于 SVG 输出，其余支持 `no_std` |
| `crates/desktop/fui-desktop` | 单实例（`SingleInstance`）、全局快捷键（`GlobalShortcuts`）、托盘图标（`Tray`） | 可选能力；平台差异封装在本 crate |
| `crates/desktop/fui-notify` | 发送、替换、移除系统通知并接收点击 | 可选能力；通知失败不应拖垮 UI |
| `crates/testing/fui-test` | 无窗口运行应用、按角色/名称定位控件、指针/键盘/IME 事件、虚拟时间、PNG 快照 | 仅测试使用；不依赖真实屏幕与系统剪贴板 |
| `crates/apps/fui-probe` | 真机诊断探针：系统信息、中文输入、控件、文件/剪贴板/拖放、虚拟列表、动画 | 本地诊断，不联网、无遥测、不写配置 |

依赖方向保持单向：

```text
fui-probe ──> fui ──> fui-render
                    └> fui-icons
fui-test  ──> fui + fui-render
fui-desktop ──> fui
fui-notify  ──> fui
外部消费方 fuly-burn-fui ──path──> fui
```

`fuly-burn` 是外部消费方，不属于本仓库；FUI 不依赖它，也不为它保留业务分支。

## 一帧如何流动

1. 窗口与平台事件经 `winit` 和平台适配层进入，形成 `Input`；焦点、指针、键盘、IME 等状态由上下文维护。
2. 应用在 `App::ui(&mut self, ui)` 中根据自身状态声明界面；输入或布局变化可能使界面在一帧内重建多次。
3. 布局、命中测试、焦点/IME 处理与样式/主题解析把声明转成绘制数据。
4. `fui-render` 做文本整形、字形栅格化、路径绘制与 CPU 合成；只重绘发生变化的区域。
5. 合成后的帧经窗口表面呈现。无窗口测试改用 `Offscreen`/`fui-test` 直接取得绘制结果并与参考图比较。
6. 后台线程只通过 `Waker` 请求重绘，不直接改 UI 状态；结果回到 UI 线程后再生效。

## 模块拆分与重构现状

目标是**按职责分层、单一职责、源码单文件不超过 400 行**。本轮重构结束时，`crates/` 下 863 个 Rust 文件（含生产源码、测试与示例）均不超过 400 行。拆分以职责、数据归属与可维护性为准，不机械按行数切割或增加无语义转发层，并保持既有公开路径、行为与测试语义。

- `crates/render/fui-render`：文本整形、字形栅格化、绘制、合成、呈现与帧生命周期按职责组织为子模块，相关测试随对应职责拆分。
- `crates/ui/fui`：`style`、`ui` 控件、`app`、`context`、布局与主题等按职责拆分；上下文状态按归属分为检查器、指针跟踪、滚动状态、动画与绘制缓存等子状态；示例与较大的集成测试也按场景拆分。
- `crates/ui/fui-icons`：名称、分类、形状与数据表数据和 `draw/` 分类绘制分开。
- `crates/desktop/fui-desktop`、`crates/desktop/fui-notify`、`crates/testing/fui-test` 与 `crates/apps/fui-probe`：平台实现、通知、测试驱动与探针页面等按职责拆分，不改变 crate 间依赖方向。
- 可见性取调用所需的最小范围；新增或拆出的模块使用中文模块文档，公开 API 保持兼容。

拆分后的真实测试记录与限制见[测试](testing.md#当前验证边界)；本地测试通过不替代[兼容性](compatibility.md)要求的真机逐项验证。

## 设计原则

- **立即模式，副作用在动作之后**：每次 `App::ui` 都可能重入，不在回调里执行一次性副作用或阻塞工作；用动作返回值推进 `App` 状态，一次性任务交给状态标志/命令队列。后台线程通过 `Waker` 回到 UI 线程。
- **按需工作**：动画用 `ui.elapsed()` 作为时钟并用 `request_repaint_after` 安排下一帧，结束后停止请求；稳定界面不无故每帧重绘。`Ui::list` 只构建可见行；框架文档把“变化区域重绘、稳定界面零分配”列为设计约束，并由 `crates/ui/fui/tests/zero_alloc.rs` 等测试约束。性能改动先测量，不预设或夸大数字。
- **可访问性与测试共享契约**：控件角色（`Role`）、标签与输入框命名（如 `ui.field("标签")`）同时服务可访问性与 `fui-test`。中文计数按 Unicode 标量/字素而非 UTF-8 字节长度。改动 UI 行为要配无窗口回归测试。
- **平台差异隔离**：平台相关代码位于 `crates/ui/fui/src/platform/`、`crates/render/fui-render/src/present/` 以及 `fui-desktop`/`fui-notify`；可选能力不可用时返回可判定的 `Unavailable`/`Cancelled`，不 panic、不拖垮 UI。CPU 自绘减少的是 GPU 与 WebView 依赖，显示服务、字体和系统运行库仍不可少。
- **可扩展但不耦合**：通用绘制（`Ui::canvas` 等）、自定义控件、样式 builder 与独立桌面 crate 提供扩展点；新能力优先放在对应职责层，不把系统能力复制进核心或探针，也不新增未经评估的第三方依赖。

兼容性范围、glibc 基线与真机证据见[兼容性](compatibility.md)；测试与探针约定见[测试](testing.md)。
