# Changelog

FUI 不跟随 CPUI 的版本线。这里的条目是本仓库的变更，不是上游发布说明。
格式参考 Keep a Changelog；版本遵循 semver（在 1.0 前 API 仍可能变化，但每项变化
仍会记录）。

## [0.1.0] — Phase 0 预发布（未发布）

这是 FUI 的起点：从 CPUI 的固定快照建立独立身份，先验证目标机能否运行。

### Added

- 独立的 FUI 项目文档、路线、构建/测试/探针说明与 `AGENTS.md`。
- `fui-probe` 真机兼容性探针：系统信息、中文单行/多行输入、剪贴板、文件对话框、
  拖放、组合控件、主题、10,000 行虚拟列表、进度动画与最近事件日志。
- 探针的无窗口测试（由 `fui-test` 驱动；覆盖能力以 `crates/fui-probe/src/tests.rs`
  为准）。
- FUI 自有 `.github/workflows/ci.yml` 与探针构建产物。
- 可选的 `.github/workflows/probe-legacy.yml`：Rust 1.89 + Zig 0.13 构建的
  Linux x64 glibc 2.28 与 Linux arm64 glibc 2.23 探针产物，上传前用 `readelf`
  校验 glibc 符号上限。
- 自有 `README.md` / `README.zh-CN.md`、`LICENSE` 保持、`NOTICE` 与
  `TRADEMARKS.md` 的 FUI/上游归属说明。
- 实验性 `fui` 的 `win7-compat` 特性：动态解析 Windows 8+ 的 `GetPointerType`，
  并在 nightly Windows 7 MSVC x64 探针中绕开 `combase.dll` 导入；导入表已
  检查，Windows 7 真机启动/可用反馈见 Verification。该构建不默认启用，也不是
  CI 常规发布产物。

### Changed

- 文档澄清常规 Windows 探针面向现代 Windows，不是 Windows 7 兼容构建。
- 将上游 crate 目录与代码引用改名为 `fui`、`fui-*`；工作区版本改为 `0.1.0`，
  且所有 crate 设 `publish = false`。
- 上游 `docs/` 移到 `docs/upstream/`（历史参考，保留原品牌/网址）；FUI 自己的
  文档放在 `docs/`。
- 没有带入上游 `tools/`、`scripts/`、旧 `.github` 和构建产物。

### Fixed

- Linux 渲染层通过 `SYS_memfd_create` 系统调用创建匿名共享内存文件，不再直接
  引用 glibc 2.27 才导出的 `memfd_create` 包装符号，使面向旧 glibc 的 aarch64
  探针可以链接。
- Linux X11 呈现改为通过纯 Rust 的 x11rb 连接按请求上限分带发送 `PutImage`，
  不再经 softbuffer 上传共享内存；同时为 x11rb 0.13.2 的 libxcb 动态加载打补丁，
  把只有文件描述符请求才用到的 `xcb_send_request_with_fds64` 从必需符号改为可选，
  使只有旧 libxcb 的麒麟 V4 等系统可以启动窗口。
- 随仓库补丁的 `windows-core` 0.62.2 对新版 Rust 已弃用的
  `Atomic::fetch_update` 保留局部兼容豁免，避免在 `-D warnings` 构建中失败，同时
  不提高工作区 Rust 1.89 的最低工具链要求。

### Upstream

- 基于 CPUI `19c602dc654202816065bfb40c6338cb064e9786`（2026-12-21，dev）的
  工作树快照；上游发布查询时为 v0.4.3。详见 `docs/upstream.md`。
- 保留 Apache-2.0、CPUI/Winc 原归属与商标说明；FUI 不是 CPUI 官方项目。

### Verification

- 当前版本的验证状态以对应 commit 的 CI、本地命令记录和真机反馈为准；本文档
  不把未运行的构建或未做过的真机测试写成通过。
- 2026-12-24 真机反馈：Kylin 4.0.2 aarch64（glibc 2.23）运行提交 `5e51c43`
  的 `fui-probe-linux-arm64-glibc223` 包正常；Kylin V10 aarch64（glibc 2.31）
  此前反馈正常。反馈来自维护者试跑，未附完整测试清单的逐项记录，不扩大为对
  其它旧发行版的认证。
- 2026-12-24 Windows 7 真机反馈：维护者在 Windows 7 x64 上运行实验包
  `fui-probe-win7-x64-spike.zip`（源码提交 `9b3935d`）后反馈“Win7 也可以了”。
  此前的导入表审计确认无 `combase.dll`/`GetPointerType`，Windows 11 快速验证
  可打开并正常关闭探针。Win7 反馈未附完整测试清单，不推断输入法、剪贴板、拖放
  或文件对话框已逐项通过；详见 `docs/progress.md`。
