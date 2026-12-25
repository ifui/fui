# Changelog

FUI 不跟随 CPUI 的版本线。这里的条目是本仓库的变更，不是上游发布说明。
格式参考 Keep a Changelog；版本遵循 semver（在 1.0 前 API 仍可能变化，但每项变化仍会记录）。
当前只有未发布的 `0.1.0`（Phase 0 预发布）条目，不预写发布日期。

## [0.1.0] — Phase 0 预发布（未发布）

这是 FUI 的起点：从 CPUI 的固定快照建立独立身份，先验证目标机能否运行，再完成目录与文档结构重做。

### Added

- 补充面向使用者的文档：新增快速上手（外部项目接入与最小应用）、组件与样式（布局、选择控件、表单、数据展示、浮层、自绘与无障碍）、部署（发布构建、特性与资源、目标机验收和排查）；应用开发指南补充主题、字体、窗口与后台任务注意事项。
- 重做 FUI 对外文档：新增中文根 `README.md` 与精简的 `docs/` 入口、使用指南、架构、构建、测试、兼容性、路线图与上游许可说明；文档使用仓库相对链接，不包含本机绝对路径或未核实结论。
- 面向维护者的内部规则、历史资料与上游文档原文另行归档留存，不纳入公开文档或提交；归档原文保留原貌供溯源，不作为当前 API 文档。
- `fui-probe` 真机兼容性探针：系统信息、中文单行/多行输入、剪贴板、文件对话框、拖放、组合控件、主题、10,000 行虚拟列表、进度动画与最近事件日志。
- 探针的无窗口测试（由 `fui-test` 驱动；覆盖能力以 `crates/apps/fui-probe/src/tests.rs` 为准）。
- FUI 自有 `.github/workflows/ci.yml` 与可选 `.github/workflows/probe-legacy.yml`：工作流**定义**格式检查、测试、MSRV 与探针构建；是否产出可下载产物以对应成功运行及上传结果为准，不在本文写成已构建。
- 保留 `LICENSE` 与 `NOTICE`、`TRADEMARKS.md` 的 FUI/上游归属说明；`docs/images/fui-mark.svg` 为 FUI 自有标识。
- 实验性 `fui` 的 `win7-compat` 特性：动态解析 Windows 8+ 的 `GetPointerType`，并在 nightly Windows 7 MSVC x64 探针中绕开 `combase.dll` 导入；该构建不默认启用，也不是 CI 常规发布产物，历史启动反馈见 Verification。

### Changed

- **工作区按职责分层**：crates 迁移到 `crates/render/fui-render`、`crates/ui/fui`、`crates/ui/fui-icons`、`crates/desktop/fui-desktop`、`crates/desktop/fui-notify`、`crates/testing/fui-test`、`crates/apps/fui-probe`；根 `Cargo.toml` 使用显式 members，各 crate 共享 `[workspace.package]` 的版本与元数据。
- **拆分超长模块**：本轮结束时 `crates/` 下 863 个 Rust 文件（含生产源码、测试与示例）均不超过 400 行。`fui-icons` 的图标数据与分类绘制、`fui` 的样式/控件/应用/上下文/布局、`fui-render` 的整形绘制合成与呈现、桌面/通知/测试/探针的大文件均按职责拆为子模块；保持公开路径、行为与测试，模块文档使用中文。明细以源码树与架构文档为准。
- 将上游 crate 目录与代码引用改名为 `fui`、`fui-*`；工作区版本为 `0.1.0`，所有 crate 设 `publish = false`；根 Cargo 配置明确 edition 2024 与 MSRV（`rust-version = "1.89"`）。
- 文档体系重做：对外 `docs/` 只保留 FUI 自己的简洁文档，与上游文档区分；旧根目录文档、旧 FUI 计划/测试记录与上游文档原文移出公开文档并另行归档，`README.md` 改为中文主入口。归档中的过期链接不再作为对外引用。
- 仓库停止带入上游 `tools/`、`scripts/`、旧 `.github` 工作流与构建产物，使用自己的 CI 与测试资产。
- `fuly-burn` 已迁移为使用 FUI 的外部消费方（路径依赖 `crates/ui/fui`）；FUI 不再包含其业务代码。
- 常规 Windows 探针面向现代 Windows，不是 Windows 7 兼容构建。
- 更新 Linux 呈现实现并保留旧基线构建路径：详见下方 Fixed 与 `docs/compatibility.md`。

### Removed

- 本仓库（含现有提交历史）不包含 Tauri 桌面壳或旧 Vue 前端；这些旧前端属于已迁移的 `fuly-burn`，现已由以路径依赖使用 FUI 的外部消费方式取代。FUI 不把 Tauri/WebView2 或 Node 前端作为构建依赖。
- 不再把内部维护规则或上游历史文档放进公开的 `docs/`；相关内部资料加入忽略规则，不提交、不发布（上游许可证和归属仍按根声明保留）。

### Fixed

- Linux 渲染层通过 `SYS_memfd_create` 系统调用创建匿名共享内存文件，不再直接引用 glibc 2.27 才导出的 `memfd_create` 包装符号，使面向旧 glibc 的 aarch64 探针可以链接。
- Linux X11 呈现改为通过纯 Rust 的 x11rb 连接按请求上限分带发送 `PutImage`，不再经 softbuffer 上传共享内存；同时为 x11rb 0.13.2 的 libxcb 动态加载打补丁，把只有文件描述符请求才用到的 `xcb_send_request_with_fds64` 从必需符号改为可选，使只有旧 libxcb 的麒麟 V4 等系统可以启动窗口。
- 随仓库补丁的 `windows-core` 0.62.2 对新版 Rust 已弃用的 `Atomic::fetch_update` 保留局部兼容豁免，避免在 `-D warnings` 构建中失败，同时不提高工作区 Rust 1.89 的最低工具链要求。

### Upstream

- 基于 CPUI `19c602dc654202816065bfb40c6338cb064e9786`（2026-12-21，dev）的工作树快照；上游发布查询时为 v0.4.3。FUI 版本线独立，详见 `docs/upstream.md`。
- 保留 Apache-2.0 许可；根 `NOTICE` 保留 CPUI 的版权与许可说明，以及渲染层（`crates/render/fui-render`，源自上游 `crates/cpui-render`）派生自 Winc 的归属声明与商标说明。FUI 不是 CPUI 官方项目。

### Verification

- 验证状态必须以对应 commit 的 CI、本地命令记录和真机反馈为准；本文不把未运行的构建或未做过的真机测试写成通过。Linux、ARM64、旧系统等需要真机实测。
- **本轮模块拆分后的本机记录**：Windows，rustc/cargo 1.91.1；`cargo fmt --all --check`、把 `RUSTFLAGS` 设为 `-D warnings` 后的全工作区 `cargo check`、`cargo clippy ... -- -D warnings` 与工作区测试均已执行并取得退出码 0。测试命令显式跳过 1 个在本机因剪贴板环境失败的用例（`OpenClipboard 0x800401D0`），结果为 **2704 passed、0 failed、1 filtered**；该项不计为通过，不据此宣称“全部测试通过”，也不把它直接当作逻辑回归。Linux、ARM64、旧系统等未在真机验证，详见 `docs/testing.md`。
- 以下为**旧提交的历史真机反馈**，早于本轮目录/模块重构，仅作线索，不代表当前构建或全部桌面能力已逐项通过：
  - 2026-12-24：Kylin 4.0.2 aarch64（glibc 2.23）运行提交 `5e51c43` 对应的 `fui-probe-linux-arm64-glibc223` 包，维护者试跑后反馈正常；Kylin V10 aarch64（glibc 2.31）此前反馈正常。反馈未附完整测试清单的逐项记录，不扩大为对其它旧发行版的认证。详见 `docs/compatibility.md`。
  - 2026-12-24：Windows 7 真机反馈：维护者在 Windows 7 x64 上运行实验包 `fui-probe-win7-x64-spike.zip`（源码提交 `9b3935d`）后反馈“Win7 也可以了”。此前的导入表审计针对该实验构建，Windows 11 快速验证可打开并正常关闭探针；未附完整测试清单，不推断输入法、剪贴板、拖放或文件对话框已逐项通过。详见 `docs/compatibility.md`。
