# AGENTS.md — FUI 工作指南

你在 **FUI** 仓库中工作。FUI 是 fuly-burn 的桌面 UI 栈：一个以 CPUI 固定快照为起点
的独立 Rust 分支，走 CPU 自绘、低系统依赖的路线。先读本文件与 `docs/architecture.md`
再改代码。用户要的是能实际验真机的工具，不是品牌改名的样子货。

## 当前目标与停止点

- 仓库：独立的 FUI Git 仓库。上游只读对照放在本仓库之外，按 `docs/upstream.md` 的
  固定提交核对；绝不修改上游，也不把 FUI 改动提交到那里。仓库文档不记录本机路径。
- 版本线是 FUI `0.1.0`（根 `Cargo.toml` 单一来源，crate 用 `version.workspace = true`）。
- 当前里程碑是 **Phase 0：探针 + 自有 CI 产物 + 真机反馈**，不是宣布稳定、1.0 或
  已认证。没有跑过的真机/CI 不得声称通过。
- 路线与门槛见 `docs/roadmap.md`。在探针门槛通过前，不开始把 fuly-burn 迁到 FUI。

## 硬约束（先于速度）

1. **不改上游克隆**，不自动 merge/rebase CPUI。升级按 `docs/upstream.md` 手工评估并
   更新 pin、归属与 FUI CHANGELOG。
2. **保留许可与归属**：`LICENSE` 不动；根 `NOTICE`、`TRADEMARKS.md`、crate 内 `NOTICE`
   与 `docs/upstream/` 的版权/旧名称是有意的历史，不要全库盲删或把上游链接改成
   FUI。`docs/upstream/` 是只读参考；FUI 自有文档放 `docs/` 其余位置。
3. **品牌**：我们不是 CPUI 官方，不使用 CPUI 的 logo/官网作为 FUI 自有标识。不要
   编造官网、发布链接、徽章或平台认证。改动先更新 FUI 自有文档。
4. **不发布**：所有 crate `publish = false`；未经明确决定不改回，不 push 到上游，
   不发 crates.io，不启动发布站。不把 `target/`、真机日志/隐私截图、凭据入 Git。
5. **不收集遥测/不联网**：探针（以及 FUI 核心）没有网络客户端，不自动上传数据、
   不写用户配置。剪贴板只在用户动作时读取；界面/日志只展示长度、摘要，不批量
   记录真实剪贴板或路径到持久化存储。不要测试真实凭据/个人文件。
6. **真实验收**：先本地跑 `cargo fmt`/Clippy/测试/探针 build，并检查真实产物。
   只有实际存在的 GitHub Actions run/artifact 才能报告为已构建；标明 commit/run。
   不能用“命令发出成功/文件写出”代替构建结论。

## 地图

| 路径 | 职责 / 注意 |
| --- | --- |
| `crates/fui` | 核心 immediate-mode UI：`App::ui`、控件、布局、主题、输入。大部分上游代码保持原名 `fui`；不在这里塞 fuly-burn 业务 |
| `crates/fui-render` | 文本 shaping/栅格化/绘制，源自 CPUI/Winc；改性能前先读 `docs/upstream/performance.md`，不引 GPU 依赖 |
| `crates/fui-icons` | 图标集，目标是不依赖 `std`；自定义图标/商标不得混用 CPUI logo |
| `crates/fui-desktop` | 系统集成：文件对话框/剪贴板/打开方式；阻塞与平台差异应隔离，Linux 无 portal 时返回可判定的 Unavailable |
| `crates/fui-notify` | 系统通知，可选能力，不能因通知失败拖垮 UI |
| `crates/fui-test` | 无窗口 Harness/Setup/Role/按键/IME/快照；不要绕开真实控件树写假 UI 测试 |
| `crates/fui-probe` | FUI 自有探针（lib + bin + tests）：真机兼容性测试入口。只能本地交互，不联网/不写配置 |
| `docs/` | FUI 文档索引、架构、构建、测试、探针、路线、upstream 记录；`docs/upstream/` 只读 |
| `.github/workflows/ci.yml` | FUI 自有 CI/探针产物；不要恢复旧站点发布工作流 |
| `AGENTS.md` / `README*.md` / `CHANGELOG.md` | 面向后续 AI/维护者与用户；改功能同批更新相关文档 |

## 常用命令（PowerShell，工作区根）

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
cargo test -p fui-probe
cargo run -p fui-probe               # 有图形会话时
cargo build --release -p fui-probe
git status --short
```

- Rust **1.89** MSRV；edition **2024**。本地可能是 1.91.x，但别用 >1.89 新语法，
  除非先在 MSRV job 上确认。
- 工作区 lints 禁 `unsafe_code`、缺 docs 是 warn；CI 的 `RUSTFLAGS=-D warnings` 会
  把它变 error。新 public API 写文档与例子（如上游风格），不靠压警告交付。
- 首次编译较久；不要因为超时就改坏锁文件。Cargo.lock 是提交的一部分。
- Linux 无窗口测试需要系统字体（CI 装 `fonts-dejavu-core fonts-noto-cjk
  fonts-noto-color-emoji` 等）。缺少显示服务时，`cargo run -p fui-probe` 失败是环境
  限制，不是 UI 逻辑结论。

## 代码规则

- **Immediate-mode 语义**：`App::ui(&mut self, ui)` 一帧可能重入多次。不要在 `ui`
  回调里做一次性副作用（网络、磁盘写、弹窗只弹一次、任意阻塞）。用户动作用
  `clicked()`/`changed()`/`submitted()` 等返回值；状态变更是 app 状态。一次性任务
  用 state flag/command queue；工作线程不要直接改 UI，用 `Waker` 唤醒后再应用。
- **动画**用 `ui.elapsed()` 作时钟，按需 `ui.request_repaint_after(Duration)`；完成后
  停请求，空闲不要每帧重绘。`request_repaint()` 仅用于连帧动画。探针的进度动画
  约 4 秒、16ms 帧间隔，不做 busy-loop。
- 控件标签、可访问角色（`Role`）与名称是 UI 与无窗口测试的共享契约。用
  `ui.field("标签").children(...)` 给输入框命名；保留键盘焦点、Tab 顺序与 IME。
- 中文文本按 Unicode 标量/字素正确计数值；不要用 UTF-8 字节长度当字符数。
- 不新增第三方依赖，除非明确评估 MSRV、许可证、平台与 CPU-only 路线并在
  `CHANGELOG.md` 说明。系统能力已在 `fui-desktop` 的，不复制到 `fui` 或探针。
- 单文件按职责控制；新增模块尽量 < 400 行，超过就拆分。不要顺手大规模重排上游
  代码；做小 slice、可回滚。
- 改动 UI 行为加无窗口测试（`fui-test` 的 `Harness/Setup/Role`）。测试可用
  `harness.app` 的内部状态切页/驱动状态机，但别为测试加正式 API。IME 用
  `compose` 与 `type_text` 区分 preedit/提交。需要 X11/Wayland portal 的真机行为
  写进 `docs/probe-testing.md` 的清单，不能假称无窗口测试已覆盖。
- 新测试/功能不写 `#[allow(...)]` 压警告；不删除失败测试来通过。真实 bug 先写最小
  复现，再修。
- 文档要区分「事实（已有 run/实际结果）」「建议/计划」「未验证/阻塞」。不要把计划中
  的探针功能、artifact 名称、平台支持写成已上线。所有现有文件提到时用相对链接或
  清晰路径标签，涉及命令行/路径用反引号。

## 探针的实现约定

- crate `fui-probe` 是 FUI 自有，不是上游组件；不为了它改变核心 API 太多。需要扩
  核心 API 时保持通用、有文档和测试。
- 状态/页面/匹配表采用小而清晰的结构；标题与事件文案中文，便于真机回报。测试用
  版本从 `env!("CARGO_PKG_VERSION")` 取，不硬编码漂移。
- 启动时一次性收集系统信息（OS、arch、build target、Linux glibc/ldd 首行、/etc/os-release
  的 PRETTY_NAME、WAYLAND_DISPLAY/DISPLAY/XDG_SESSION_TYPE 等），只显示不联网；
  失败显示“不可用/未检测到”，不要 panic。构建时用 build.rs 捕获 TARGET 到 env 或
  等价方式；不把特定机器信息硬编码。
- 页面覆盖：Overview 系统报告 + 退出；Input 中文单行/多行 + 字符/字节计数 + Enter
  提交事件；Controls 按钮计数/checkbox/switch/slider/进度动画；Files 剪贴板写入、
  读取摘要、文件对话框 Chosen/Cancelled/Unavailable、拖入文件列表/悬停提示；Stress
  10,000 行 `ui.list` 虚拟列表选行。页切换/外观切换在顶部；最近事件 ≤6 固定显示。
- 文本输入用 `ui.field(...)` 命名；多行至少 3 行；`submitted()` 等动作只执行一次。
- 剪贴板只由按钮读；**不得把真实剪贴板全文写日志/上传**，只显示成功/失败、字符
  数和截断摘要。文件对话框结果为 `Unavailable` 时是诊断项，不是崩溃。
- 页面切换用 `PartialEq` 枚举 + `ui.select`；状态字段默认值/Default 不能让启动
  失败。无窗口测试不能依赖真实屏幕像素/真实剪贴板。新增状态需要测试时写同 crate
  的 `src/tests.rs`，或按上游测试风格集成测试但别暴露私有字段。

## Git / CI / 发布

- 分支 `main`。工作区修改先 `git status --short` 看清是否有别人的改动；不要覆盖
  来路不明的修改或删非本任务文件。写入/运行命令后重新看状态。
- commit 前：`cargo fmt --all --check`、Clippy、测试、release build 探针。提交标题用
  简洁动词（例 `feat(probe): add real-machine compatibility probe`）；一次提交只含
  FUI 仓库改动，不带 fuly-burn 的 docs/ 变更。
- GitHub 凭据由 git credential helper 提供（账号 `ifui`）；**绝不能打印 token/密码**。
  创建 `ifui/fui` 远程、推送 `main` 前先确认仓库与本仓库 remote。不要 force push。
- CI 使用 `.github/workflows/ci.yml`（自有）；旧的 `.github`、`tools/`、`scripts/` 未
  导入。改 workflow 后本地无法完整断言远端成功：推到 GitHub 后看真实 run 结果，
  只有成功 job 的 artifact 才算。
- **版本/CHANGELOG**：版本唯一来源根 `Cargo.toml`；版本变化同步 CHANGELOG、契约
  文字与发布记录。不自动版本号；不在 crate 中另写版本。`publish=false` 不得擅改。
- 真机测试后更新事实记录（测试机/系统/commit/artifact/结果/链接）。没有记录的
  结论保持“未验证”，不要作为 README 的既成事实。

## 出问题时

- 先查状态与真实错误：cwd、锁文件、toolchain、target 缓存/旧进程、端口/显示会话、
  字体与登录态；不盲目重试。Windows 里 `rg` 不存在（本机情况），用仓库 `grep`
  工具或 PowerShell `Select-String`，不要假定已装。
- 不能完成的事项说明具体阻塞与已做部分，不伪造构建/结果。要恢复某项决定或旧调查
  用会话的上下文压缩块/文档；原文件路径保留并读回，别依赖转述。
