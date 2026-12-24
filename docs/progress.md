# Phase 0 进展记录

本文记录已经取得证据的阶段成果，不把“能启动”扩大为“所有功能都通过”，也不
表示已经完成信创认证。完整测试项目与回报格式见 [`probe-testing.md`](probe-testing.md)。

## 2026-12-24：旧麒麟与 Windows 7 真机进展

### 旧 Linux 发行版

- 可选的 legacy 工作流在 Rust 1.89 上使用 Zig 0.13 交叉链接，并由 `readelf`
  检查所需 glibc 符号版本上限；目前提供 Linux x64（目标 glibc 2.28）与 Linux
  arm64（目标 glibc 2.23）两类产物，不属于必需的 CI gate。
- 修正了 AArch64 旧 glibc 链接与 X11 运行库兼容问题：共享内存改用
  `SYS_memfd_create` 系统调用，不再静态引用 glibc 2.27 才导出的包装符号；X11
  呈现通过 x11rb 分带发送 `PutImage`，不再经 softbuffer 上传共享内存；随仓库
  补丁的 x11rb 0.13.2 将只有传递文件描述符请求才使用的
  `xcb_send_request_with_fds64` 改为可选符号。
- 真机人工反馈：
  - Kylin V10 aarch64（glibc 2.31）：旧基线包反馈正常。
  - Kylin 4.0.2 aarch64（glibc 2.23）：运行提交 `5e51c43` 对应的
    `fui-probe-linux-arm64-glibc223` 包，反馈“运行得不错”。
- 此前在较新机器上出现的 `GLIBC_2.35`/`GLIBC_2.39` 报错属于动态加载失败；
  Kylin 4.0.2 后续遇到的 `xcb_send_request_with_fds64` 未定义符号属于旧
  libxcb 加载失败。它们都不是窗口、绘制或输入法缺陷；修复后的通过反馈仅针对
  启动与基本可用，尚未取得完整测试清单的逐项结果。

### Windows 7

- 普通 Windows 探针仍由现代 MSVC 工具链与依赖构建，不是 Windows 7 兼容包。
  `fui` crate 现提供不默认启用的 `win7-compat` 特性，面向 MSVC x64、使用 Rust
  nightly 的 `x86_64-win7-windows-msvc` 目标与静态 CRT 的实验构建。
- 该特性从 `user32.dll` 运行时解析 Windows 8+ 才导出的 `GetPointerType`，缺失
  时跳过触摸板手势跟随，不再使 Win7 在入口前因静态导入而无法加载。针对
  `windows`/`windows-core` 剩余指向 `combase.dll` 的静态导入，实验性兼容路径把
  `CoTaskMemFree` 与 `CoCreateFreeThreadedMarshaler` 改为运行时从 Win7 自带的
  `ole32.dll` 解析；随仓库保留的 `vendor/windows-core` 0.62.2 补丁、许可证与
  修改说明一并保留。
- 已有验证：
  - `dumpbin /imports` 确认实验探针最终导入表不含 `combase.dll`、
    `GetPointerType`、`WaitOnAddress` 或 `ProcessPrng`。
  - Windows 11 快速验证：探针窗口成功出现并可正常关闭，退出码为 0。
  - 默认配置下宿主机 `cargo test -p fui --lib` 192 项通过，格式检查通过；
    实验构建本身使用 nightly，不属于常规稳定工具链产物。
- 真机人工反馈（2026-12-24）：用户在 Windows 7 x64 上运行该实验包
  （`fui-probe-win7-x64-spike.zip`，源码提交 `9b3935d`）后确认“Win7 也可以了”。
  这确认了探针能够跨过此前的静态导入阻塞并启动使用，但反馈未附完整测试清单，
  因此不能写成输入法、剪贴板、拖放、文件对话框、主题与动画均已逐项通过。

### 当前边界与下一步

- `0.1.0` 仍是 Phase 0 预发布。常规 Linux x64/arm64 产物的 glibc 门槛仍分别为
  2.35/2.39；legacy 产物与 Windows 7 实验构建都不是常规 CI 发布包。
- 麒麟旧版与 Windows 7 的人工反馈目前解决的是“能否跨过加载门槛并运行探针”。
  Phase 0 仍需在目标机上逐项确认中文输入法、剪贴板、拖放、文件对话框、布局、
  主题和字体绘制等日常使用门槛；不据单条“可用”反馈宣布门槛全部通过。
- 下一步优先收集目标机（尤其中文输入法）的测试清单结果与失败截图/日志，再据此
  决定 Windows 7 构建是否进入常规工作流，以及是否开始 fuly-burn 迁移。本文不
  承诺完成时间。
