# 兼容性边界与已有证据

FUI 面向国产信创环境下的 Rust 原生桌面应用，重点观察国产 Linux 发行版（如麒麟）、国产 CPU 架构以及旧系统/旧桌面环境；当前工作流给出的 Linux 探针目标为 x86_64 与 aarch64。**目标不等于已支持**：FUI 仍是 Phase 0 预发布，没有正式的兼容性认证矩阵，也不把单次“能启动”扩大为全功能通过。

## 结果怎么表述

- **通过**：在指定系统、架构、显示会话、输入法、构建产物与 commit 上按清单实测某项通过。
- **不可用 / 未测 / 失败**要分开写；无 portal 导致文件对话框返回 `Unavailable` 是能力不可用，不是应用崩溃，也不等于该项“通过”。
- 兼容结论至少带：系统与版本、架构、glibc（Linux）、桌面会话、输入法、产物/commit、测试项与结果。缺少这些证据时写“未验证”。

## 历史真机反馈（仅作记录）

以下反馈来自 2026-12-24 的旧提交与旧布局，早于本轮目录调整与模块拆分；它们不是对当前工作区或未来构建的验证结论，也没有附完整清单的逐项结果。

- **Kylin V10 aarch64（glibc 2.31）**：旧基线包在维护者试跑中反馈正常。
- **Kylin 4.0.2 aarch64（glibc 2.23）**：运行提交 `5e51c43` 对应的 `fui-probe-linux-arm64-glibc223` 包，维护者反馈“运行得不错”。此前较新机器上出现过 `GLIBC_2.35`/`GLIBC_2.39` 动态加载失败，以及旧 libxcb 缺少 `xcb_send_request_with_fds64` 的加载失败；后续修复改善的是加载兼容性，不等于输入法、剪贴板、拖放等逐项通过。
- **Windows 7 x64**：维护者在 Windows 7 x64 上运行实验包 `fui-probe-win7-x64-spike.zip`（源码提交 `9b3935d`）后反馈“Win7 也可以了”。这只确认跨过静态导入阻塞并启动使用；Windows 7 的输入法、剪贴板、拖放、文件对话框等尚无逐项清单结果。

本轮结构调整后，没有新增 Linux/ARM64/旧系统的真机验证；本机 Windows（rustc/cargo 1.91.1）的格式化、检查、clippy 与测试记录及未覆盖项见[测试](testing.md#当前验证边界)。

## 工具链与 Linux glibc 基线

- FUI 的 MSRV 是 **Rust 1.89**、edition 2024；`fuly-burn` 历史资料中的 Linux Rust 1.77.2 基线属于外部项目背景，**不是 FUI 的 MSRV**。
- 常规探针产物由以下工作流定义（是否产出以对应 run 实际成功为准）：

| 工作流任务 | 构建环境 | 构建目标的 glibc 基线 | 产物名 |
| --- | --- | --- | --- |
| `ci.yml` / `probe` Windows | `windows-latest` | — | `fui-probe-windows-x64` |
| `ci.yml` / `probe` Linux x64 | `ubuntu-22.04` | 2.35 | `fui-probe-linux-x64` |
| `ci.yml` / `probe-arm64` | `ubuntu-24.04-arm` | 2.39 | `fui-probe-linux-arm64` |

- 面向更旧 glibc 的产物在可选工作流 `probe-legacy.yml` 中单独构建：Rust 1.89 下用 Zig 0.13 交叉链接，并在上传前用 `readelf` 检查所需 glibc 符号版本不高于目标。它不属于必需 CI gate，只有对应矩阵项在某次 run 中成功时才可下载。

| 旧基线产物 | 目标 glibc |
| --- | --- |
| `fui-probe-linux-x64-glibc228` | 2.28（x86_64） |
| `fui-probe-linux-arm64-glibc223` | 2.23（aarch64） |

- glibc 下限只是构建目标与符号检查，不是“在任何满足该 glibc 的系统上必然可用”的保证；glibc 2.28 也不是所有架构的 Rust 标准库下限。更旧系统或未列出的架构需要单独匹配的构建与真机实测，不能仅凭在较新 Ubuntu 上编译成功推断旧发行版可用。
- 除 glibc 外，Linux 启动还依赖桌面的显示服务、系统字体和 X11/Wayland 客户端库（如 libxcb、libxkbcommon-x11、Xcursor、XInput2 等）。报 `libxcb.so.1: undefined symbol: xcb_send_request_with_fds64` 属于旧 libxcb 在动态加载阶段缺少符号，需使用包含仓库 `vendor/x11rb` 补丁的构建；报缺其他 `.so` 时记录完整库名，先补齐桌面运行库，不要归为渲染失败。系统没有 portal 时，文件对话框等能力会返回可判定的 `Unavailable`。

## Windows 与其它平台

- 常规 Windows 探针由现代 MSVC 工具链与依赖构建，导入表含 Windows 8+ 的输入/同步入口和 Windows 10 的 `ProcessPrng` 等符号，**不是 Windows 7 兼容包**。Windows 10/11 上的结果不能代替目标机验证。
- `fui` 提供**不默认启用**的 `win7-compat` 实验特性：面向 MSVC x64，使用 Rust nightly 的 `x86_64-win7-windows-msvc` 目标、`-Z build-std=std,panic_abort` 与静态 CRT 构建。它把 `GetPointerType` 改为运行时解析，并通过 `vendor/windows-core` 补丁等处理 `combase.dll` 相关静态导入（细节以源码与 `vendor/` 说明为准）。该实验构建不在常规 CI 产物中；Windows 7 的历史反馈只覆盖启动可用，不能推断全部桌面能力通过。
- 源码中保留 Android/iOS/Web 等平台适配路径，但 FUI 当前没有把它们纳入 Phase 0 的验证声明；路径存在不代表已验证支持。

## 兼容性工作纪律

- 平台相关改动尽量保留 `Unavailable`/`Cancelled` 等可判定结果，不让可选系统能力失败拖垮 UI；平台差异应留在分层边界内（见[架构](architecture.md)）。
- 不用“理论上”“上游支持”代替真机实测；不把运行截图、快照基准图或一次 CI 绿勾当作国产系统认证。
- 提交真机结论前记录环境、commit、产物与清单结果；发现新系统问题先收集复现信息，再决定修复与是否纳入支持范围。

完整检查清单与隐私要求见[测试](testing.md)；上游来源与许可边界见[上游与许可](upstream.md)。
