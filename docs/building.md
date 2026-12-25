# 构建与本地检查

## 工具链与前置条件

- Rust **1.89 或更新**：MSRV 为 1.89，edition 2024，版本唯一来源根 `Cargo.toml` 的 `[workspace.package]`。本机曾用 rustc/cargo 1.91.1；更高版本能编译不代表可以抬高 MSRV。`fuly-burn` 历史资料里的 Rust 1.77.2 属于外部项目背景，**不是 FUI 的 MSRV**。
- 在仓库根执行 Cargo 命令。`Cargo.lock` 随仓库提交；锁文件未更新时不要用 `--locked` 硬拦，也不要把 `target/` 提交进 Git。
- 首次解析/下载依赖需要 crates.io；依赖已缓存后可加 `--offline`。构建不需要 Node、WebView2、Tauri CLI 或 GPU 上下文。
- 运行探针与示例需要图形桌面会话（Windows 桌面、Linux 的 X11/Wayland 等）、中文字体与桌面运行库；无显示服务的 SSH 会话启动失败不等于 UI 逻辑失败。Linux 的测试/CI 环境可安装 `fonts-dejavu-core fonts-noto-cjk fonts-noto-color-emoji`（Debian/Ubuntu 包名，以发行版为准）。

## 常用命令

在仓库根、PowerShell 中：

```powershell
# 格式与静态检查
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --offline -- -D warnings

# 核心检查与图标测试：本机通过记录见 testing.md 的“当前验证边界”
cargo check -p fui --all-features --offline
cargo test -p fui-icons --all-features --offline

# 核心与探针测试：本机运行结果与唯一跳过项见 testing.md 的验证边界
cargo test -p fui --all-features --offline
cargo test -p fui-probe --all-features --offline

# 需要图形桌面与字体
cargo run -p fui-probe
cargo run -p fui --example hello
cargo build --release -p fui-probe
```

- 首次编译较慢；不要因超时改写 `Cargo.lock` 或删除锁文件。
- Windows 若因临时目录权限出现构建/测试异常，可把 `TEMP`/`TMP` 指向仓库内的 `target/tmp` 后重跑（不要写系统目录）：

```powershell
New-Item -ItemType Directory -Force target\tmp | Out-Null
$env:TEMP = "$PWD\target\tmp"
$env:TMP = "$PWD\target\tmp"
cargo test -p fui --all-features --offline
```

- `--all-features` 用于全量检查，会启用包括实验性 `win7-compat` 在内的所有特性，不代表默认发布配置。各特性的用途见[使用指南](guide.md#可选特性)。

## 当前验证状态

本轮拆分后，本机（Windows，rustc/cargo 1.91.1）实际执行并取得退出码 0：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`，以及把 `RUSTFLAGS` 设为 `-D warnings` 后运行 `cargo check --workspace --all-targets --all-features --offline`。工作区测试显式跳过了 1 个被本机剪贴板环境阻塞的用例（`OpenClipboard 0x800401D0`），结果为 **2704 passed、0 failed、1 filtered**；完整命令、跳过项名称与限制见[测试](testing.md#当前验证边界)。被跳过的用例不计为通过，**不能据此写“全部测试通过”**。Linux、ARM64 与旧系统需要真机实测，细节与清单见[测试](testing.md)和[兼容性](compatibility.md)。

## CI 与探针产物

`.github/workflows/ci.yml` 是 FUI 自己的检查入口，定义了 `fmt`、`test`（Linux/Windows/macOS）、`msrv`（Rust 1.89）与探针构建任务；`probe` 与 `probe-arm64` 的构建环境及产物名如下（**工作流定义不等于运行成功**）：

| 工作流任务 | 构建环境 | 构建目标 glibc 基线 | Artifact 名 |
| --- | --- | --- | --- |
| `probe` Windows | `windows-latest` | — | `fui-probe-windows-x64` |
| `probe` Linux x64 | `ubuntu-22.04` | 2.35 | `fui-probe-linux-x64` |
| `probe-arm64` | `ubuntu-24.04-arm` | 2.39 | `fui-probe-linux-arm64` |

- 只有某次实际成功运行的对应 job 才产生可下载产物；下载前核对 run 结论、commit 与 Artifact 名。Artifact 保留期限由托管平台决定，长期追踪请记录 run 编号与 commit。
- 常规 Linux 包不能发给 glibc 更旧的系统。可选工作流 `.github/workflows/probe-legacy.yml` 用 Rust 1.89、Zig 0.13 与 `cargo-zigbuild` 单独构建旧基线包，并在上传前用 `readelf` 校验所需 glibc 符号不高于目标：`fui-probe-linux-x64-glibc228`（x86_64，glibc 2.28）与 `fui-probe-linux-arm64-glibc223`（aarch64，glibc 2.23）。它不属于必需 CI gate，只有对应矩阵项成功时才可下载。边界见[兼容性](compatibility.md#工具链与-linux-glibc-基线)。
- 这些 job 的本地替代是 `cargo build --release -p fui-probe`；产物位于 `target/release/`（Windows 为 `fui-probe.exe`）。

## 版本与发布规则

- 当前版本 `0.1.0` 是 Phase 0 预发布；根 `Cargo.toml` 的 `[workspace.package].version` 是单一来源，各 crate 使用 `version.workspace = true`。不要在 crate 中重复写版本号。
- FUI 不跟随 CPUI 的版本线；本仓库有自己的 `CHANGELOG.md`，不要在版本说明中冒充上游版本。
- 所有 crate 当前 `publish = false`。未经明确发布决策不改为 `true`、不发布到 crates.io。`0.1.0` 之前 API 仍可能变化。

## 依赖与安全

- 不新增未经评估的第三方依赖；确需新增时先核对 MSRV、许可证、目标平台与 CPU-only 路线，并在 `CHANGELOG.md` 说明理由。
- 第三方 crate 的本地补丁放在 `vendor/`，保留原许可证与补丁说明，只做定位问题所需的最小改动。工作区 lint 将 `unsafe_code` 设为 `deny`；不要用 `unsafe` 或放宽 lint 绕过平台差异，平台接入通过现有安全封装。新增 FFI/unsafe 例外需单独评审。

版本策略、许可与上游同步规则分别见[上游与许可](upstream.md)与 [CHANGELOG](../CHANGELOG.md)。
