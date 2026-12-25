# 测试与验证

FUI 用无窗口测试验证逻辑与画面，用 `fui-probe` 在真实桌面采集兼容性反馈。两者覆盖范围不同：无窗口测试不能替代真实窗口系统、输入法、剪贴板与 portal 的逐项验证。当前为 Phase 0 预发布，本文不把未实际执行的测试写成通过。

## 无窗口测试 `fui-test`

`crates/testing/fui-test` 运行真实 `App::ui` 与控件树，但不创建系统窗口：按无障碍角色与可访问名称定位控件，用指针/键盘事件操作，在虚拟时间中推进动画，并把绘制结果与参考 PNG 比较。测试使用内置字体，默认关闭过渡动画；相同断言不依赖宿主桌面的字体或真实时钟。

```rust
use fui::{App, Ui};
use fui_test::{Harness, Role};

struct Counter(u32);

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Add one").clicked() {
            self.0 += 1;
        }
        ui.text(format!("Count {}", self.0));
    }
}

#[test]
fn the_button_counts() {
    let mut harness = Harness::new(Counter(0));
    harness.click(Role::Button, "Add one");
    assert_eq!(harness.app.0, 1);
    assert!(harness.find(Role::Label, "Count 1").is_some());
}
```

- **定位**：`get` 要求恰好一个匹配；`find`、`only`、`all` 分别处理可选、唯一和多个匹配。优先按 `Role` + 可访问名称，不写死像素坐标；`Setup::new().size(width, height)` 可设视口。
- **指针与键盘**：`click`、`double_click`、`secondary_click`、`hover` 可按名称操作，按压、拖动、滚动按点位；`key`、`shortcut`、`type_text`、`compose` 按窗口投递的方式发送。
- **虚拟时间**：`advance(duration)` 让时间经过，`settle()` 将运动推进到终点；不要用真实 `sleep` 或墙钟等待动画。
- **IME**：`compose("...")` 是预编辑，不写入应用状态；`type_text("...")` 提交文本并结束组合。测中文输入时要区分二者，并覆盖取消、退格、选区与多行等场景。
- **动作与动画**：测一次性动作时断言副作用只发生一次；测动画时断言推进时间后完成并停止请求重绘。探测页面时可驱动测试内的 `harness.app` 内部状态，但不要为测试给正式 API 增加 setter。
- 测试工具不依赖真实屏幕像素或系统剪贴板；剪贴板复制的内容由框架输出，粘贴由输入文本注入。细节与签名以 `crates/testing/fui-test/src/` 与 rustdoc 为准。

## 快照测试约定

- `Harness::assert_snapshot("name")` 将当前帧与 `crates/testing/fui-test/tests/snapshots/<系统>/<name>.png` 逐像素比较；仓库内已有 `linux/`、`macos/`、`windows/` 的参考图。**参考图存在不等于本轮已在对应系统跑过测试。**
- 仅在视觉变化是有意的情况下，审查差异后重新生成参考图并随测试提交。PowerShell 示例：

```powershell
$env:FUI_UPDATE_SNAPSHOTS = "1"
cargo test -p fui-test --all-features --offline
Remove-Item Env:FUI_UPDATE_SNAPSHOTS
```

- 比较失败时会在参考图旁留下 `*.new.png` 与 `*.diff.png`（已在 `.gitignore` 中忽略）。先看差异，不要为了“变绿”盲目更新参考图、跳过测试或删除断言。
- 快照只用于画面回归；交互、焦点、可访问性、IME 与一次性动作应配行为断言，不能只靠图片。

## 常用命令

在仓库根、PowerShell 中执行（依赖缓存后可用 `--offline`）：

```powershell
cargo test -p fui --all-features --offline
cargo test -p fui-icons --all-features --offline
cargo test -p fui-test --all-features --offline
cargo test -p fui-probe --all-features --offline
cargo test --workspace --all-features --offline
```

工作区测试包含源码与 README 示例的 doctest；文档里的示例片段不等同于已运行测试。本轮在 Windows 上实际运行工作区测试时显式跳过了 1 个被本机剪贴板环境阻塞的用例，结果与限制见下节。

## 当前验证边界

本轮模块拆分完成后，在 Windows（rustc/cargo 1.91.1）实际执行并取得退出码 0 的记录：

- `cargo fmt --all --check`。
- 把 `RUSTFLAGS` 设为 `-D warnings` 后运行 `cargo check --workspace --all-targets --all-features --offline`。
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`。
- `cargo test --workspace --all-features --offline -- --skip platform::windows::drop::tests::what_is_dragged_over_a_window_is_reported_where_it_is_and_taken_on_a_drop`：**2704 passed、0 failed、1 filtered**，含单元/集成测试与 doctest。

唯一被跳过的用例在本机曾因剪贴板环境失败：`OpenClipboard 0x800401D0`（环境无法打开剪贴板）。因此该项记为未通过而非通过，本文不写成“全部测试通过”，也不把该环境失败直接当作渲染或控件逻辑回归；修正环境后应重跑该用例并据实记录。`--all-features` 是全量检查组合，不代表默认发布配置。

- **未在本轮验证**：Linux、ARM64、旧 glibc 发行版、Windows 7、真实中文输入法、系统剪贴板/拖放/文件对话框等，均需在对应真机按清单实测。CI 工作流存在或旧提交有反馈，不等于当前 commit 已验证。

环境性失败（无显示会话、缺字体、无法打开剪贴板、缺 portal/运行库）要与逻辑失败分开记录；不要用 `#[ignore]`、删除测试或放宽 lint 掩盖。

## 真机探针 `fui-probe`

`crates/apps/fui-probe` 是 Phase 0 的本地诊断应用（lib + bin + tests）：用真实控件树配合 `fui-test` 做无窗口测试，也可在图形会话中 `cargo run -p fui-probe`，或使用 CI 对应 run 成功产出的包。它没有网络客户端，不采集遥测、不写用户配置，不需要管理员权限。

### 检查清单

每项记录“通过 / 失败 / 不可用 / 未测”，一次只改一个变量并截图（先脱敏）：

1. **启动与概览**：窗口能否正常显示；标题、版本、系统/架构/构建目标和 glibc 等信息是否与机器相符；退出是否正常。
2. **绘制、主题与缩放**：切换浅色/深色/跟随系统；切页、滚动时有无错位、残影、截断或遮挡；最大化、最小化恢复以及 125%/150% 等缩放。
3. **鼠标与键盘**：按钮、复选框、开关、滑块是否响应；Tab 焦点顺序与 Enter/Space 是否正确。
4. **中文输入法**：单行与多行框分别用系统中文输入法输入、选词并提交；测退格、左右移动、选区、Esc 取消、Enter 提交/换行、粘贴多行文本与字符计数。
5. **剪贴板**：用探针的测试文本复制后在系统编辑器粘贴；从其他程序复制文本回探针点“读取”，核对摘要与字符数。失败时记录来源程序、MIME 类型与会话（X11/Wayland）。
6. **拖放与文件对话框**：拖入单个/多个、中文与带空格路径，确认列表与计数；文件对话框分别验证选择成功、取消、不可用。门户未安装时会显示 `Unavailable`，这是能力缺口，不是崩溃。
7. **虚拟列表与动画**：滚动 10,000 行列表至中段/末尾并选行，观察卡顿或空白；启动进度动画，确认其完成后不再请求重绘、空闲时不持续高占用。
8. **退出与重启**：正常关闭再启动，检查是否残留内容或崩溃提示。

### 回报内容

- 运行编号或 commit、产物文件名/二进制、系统版本（Linux 如 `/etc/os-release` 的 `PRETTY_NAME`）、架构、glibc 或 Windows 版本、桌面会话（X11/Wayland 与桌面环境）、缩放比例。
- 每项的“通过/失败/不可用/未测”、复现步骤、失败截图或终端输出；输入法问题注明输入法框架与版本。不要附真实剪贴板内容、密码、凭据或个人文件路径（截图先遮挡）。
- 先区分层次：启动失败（无显示/缺动态库）、黑屏或无字形（渲染/字体）、输入无效（焦点/IME）、系统弹窗不出现（portal/桌面服务）。同类问题可附本地 `cargo run -p fui-probe` 是否复现、是否只出现在 CI 产物。

探针把系统信息、剪贴板长度与截断摘要、拖入路径等只显示在本进程内存中；剪贴板仅在用户点击读取时访问，不记录全文、不上传、不写配置。历史真机反馈与系统边界见[兼容性](compatibility.md)。
