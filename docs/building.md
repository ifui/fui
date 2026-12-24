# 构建、测试与发布

## 环境

- Rust **1.89+**，edition 2024（工作区 `rust-version = "1.89"`；这是上游核过的 MSRV）。
- 本仓库的 CI 在 Linux、Windows、macOS 的 GitHub Runner 上验证；本地在 Windows /
  Rust 1.91.1 上跑过格式、Clippy、工作区全量测试与探针 release 构建，具体结果
  以每次提交的 CI 和产物实测为准。
- Linux 运行探针还需要图形显示会话与中文字体；CI 的测试 job 安装
  `fonts-dejavu-core fonts-noto-cjk fonts-noto-color-emoji`。X11 下还依赖桌面系统的
  Xlib、libxcb、Xcursor、XInput2 与 xkbcommon-x11；X11 画面由 FUI 通过纯 Rust
  x11rb 连接直接绘制，不再经 softbuffer 的共享内存上传。窗口库仍会加载 libxcb，
  FUI 的 x11rb 补丁只在需要传递文件描述符时才要求较新的
  `xcb_send_request_with_fds64`，见 `vendor/x11rb/PATCHES.md`。
- 探针不需要 Node、WebView2、Tauri CLI 或 GPU 上下文。构建探针不需要网络，但
  首次拉取 Cargo 依赖需要 crates.io（CI 用锁定 Cargo.lock）。

## 常用命令

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
cargo run -p fui-probe
cargo build --release -p fui-probe
```

`cargo test --workspace --all-features` 会运行源码公开 API 示例与 README 示例的
doctest；`docs/upstream/` 里的 CPUI 历史指南保留旧 crate 名，不参与 doctest。

Windows 上可执行文件是 `target/release/fui-probe.exe`，Linux 上是
`target/release/fui-probe`。`cargo run -p fui-probe` 在真实桌面上运行；没有显示
服务的 SSH 会话不是有效的 UI 测试环境。无窗口逻辑测试用 `fui-test`，它不需要
窗口系统（见 [`testing.md`](testing.md)）。

如果本地依赖缓存或工具链有问题，先清理对应 target/冲突进程并看实际错误；不要
用 `--locked` 去硬拦还没更新的 Cargo.lock，也不要把 `target/` 提进 Git。

## CI 与产物

`.github/workflows/ci.yml` 是 FUI 自己的检查入口：

- `fmt`、`test`、`msrv`：分别检查格式；在 Linux / Windows / macOS 上运行 Clippy
  （`-D warnings`）与工作区测试；在 Rust 1.89 上检查最低支持版本。
- **探针构建**以独立 job 编译 `fui-probe` 的 release 二进制并上传 Artifact，至少
  覆盖 Windows x64、Linux x64；aarch64 等目标只有在对应 job 真成功后才算产物。
  常规 `linux-x64` 在 Ubuntu 22.04 构建，要求 glibc 2.35；`linux-arm64` 在
  Ubuntu 24.04 构建，要求 glibc 2.39。
- 旧发行版优先用可选工作流 `.github/workflows/probe-legacy.yml` 的 legacy
  Artifact：它在 Rust 1.89 上用 Zig 0.13 显式链接较旧的 glibc，并在上传前用
  `readelf` 检查所需符号版本不高于目标。矩阵产出
  `fui-probe-linux-x64-glibc228`（Linux x64，目标 glibc 2.28）与
  `fui-probe-linux-arm64-glibc223`（Linux arm64，目标 glibc 2.23）。这些 job
  不属于必需的 `ci` gate，只有对应矩阵项在该 commit 上成功才有对应 Artifact；
  手动 `workflow_dispatch` 或改动工作区 crate、依赖、该工作流时触发。
- `workflow_dispatch` 手动触发与推送到 `main` 都可运行。进入某次运行的结果页查看
  job 状态与 Artifacts。**不要从不成功的运行下载“看起来像”的探针。**

产物是可运行的应用二进制压缩包/文件；它会随 artifact 保留期限过期，长期追踪请
以运行编号与本仓库 commit 为准。常规 `linux-arm64` 在 glibc 2.39 的 Ubuntu 24.04
上构建，不能发给 glibc 更旧的发行版；较旧系统应选上面对应架构的 legacy 包。
glibc 2.28 不是所有架构的 Rust 标准库下限，更旧 glibc 或未列出的架构需要另加
匹配的交叉构建并实测，不能仅凭在较新 Ubuntu 上编译成功推断旧发行版可用。

## 版本规则

- 当前版本在根 `Cargo.toml` 的 `[workspace.package].version`，由各 crate 的
  `version.workspace = true` 派生，不在 crate 里重复硬编码。
- `0.1.0` 是 Phase 0 预发布。FUI 不跟随 CPUI 的版本线；需要发布 FUI 自己的
  `CHANGELOG.md` 与 git tag，不要冒充上游版本。
- 所有 crate 当前 `publish = false`。未经明确发布策略，不要发布到 crates.io，也
  不要改回 `publish = true`。
- 一个 commit 对应一个可复现的探针产物；改动代码与更新文档/CHANGELOG 一起提交。

## 依赖与安全

- 不引入未经评估的第三方依赖。若确需新增，先确认其版本要求、平台支持、许可证与
  CPU-only 路线是否相容，并保留可验证的变更理由。
- 第三方 crate 的本地补丁放在 `vendor/`，保留原许可证与补丁说明，只做定位问题所需
  的最小改动，并在 `Cargo.toml` 用 `[patch.crates-io]` 固定到可审计的来源。
- 不使用 `unsafe` 绕过平台差异；FUI 的工作区 lints 禁止不安全代码，平台接入通过
  已有安全封装完成。新增 FFI 需单独评审，不发生在业务/UI 回调里。
- CI 行为失败即红；不要把 macOS 或 aarch64 等未验证目标写成已通过。上游的
  `release` / `targets` / 发布工具 job 未纳入 FUI。
