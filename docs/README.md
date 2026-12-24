# FUI 文档

FUI 是一个用 Rust 写、在 CPU 上自绘的桌面 UI 栈。本目录的项目文档由 FUI
维护；基于 CPUI 的上游原始文档完整保存在 [`upstream/`](upstream/README.md)，仅作参考。

## 从哪里开始

| 文档 | 内容 |
| --- | --- |
| [`architecture.md`](architecture.md) | 分层、crate 职责、为什么选 CPU 自绘、FUI 的改造边界 |
| [`probe-testing.md`](probe-testing.md) | 真机探针能测什么、怎么测、怎么回报、隐私边界 |
| [`building.md`](building.md) | 本地构建、CI 产物、发布与版本规则 |
| [`roadmap.md`](roadmap.md) | Phase 0 到迁移 fuly-burn 的门槛与顺序 |
| [`progress.md`](progress.md) | 近期旧麒麟与 Windows 7 真机进展、验证证据与未覆盖项 |
| [`upstream.md`](upstream.md) | CPUI 来源、固定 commit、改名清单与后续同步方式 |
| [`testing.md`](testing.md) | 无窗口测试工具 `fui-test` 的约定与常用命令 |

上游组件、主题、布局等详细参考见 `upstream/zh-CN/` 与 `upstream/`。这些文档中的
`CPUI`、旧网址和旧 Linux 包名是历史资料，不是 FUI 的当前品牌或下载地址；它们的
代码示例保留上游原文，不参与 FUI 的 doctest。当前 API 请以源码文档、README 和
`crates/fui/examples/` 为准。

## 当前状态（0.1.0，Phase 0）

- 已建立独立仓库与 `fui` / `fui-*` crate 命名，保留 Apache-2.0 与上游归属。
- 当前重点是 **真机兼容性验证**，不是宣布 1.0，也不是宣称已在所有信创系统认证。
- `fui-probe` 是第一阶段探针：验证窗口、中文输入法、剪贴板、拖放、文件对话框、
  字体绘制、虚拟列表、主题与进度动画；它不访问网络、不采集遥测。
- 改动最先影响真实用户的两个门槛：能否在没有 GPU / WebView2 的机器上稳定启动，
  以及中文日常输入是否可用。二者通过前不开始 fuly-burn 迁移。
- 2026-12-24 真机反馈：旧基线包使 Kylin V10 aarch64（glibc 2.31）与 Kylin
  4.0.2 aarch64（glibc 2.23）可用，实验性 `win7-compat` 包在 Windows 7 上也已
  反馈可用；详见[进展记录](progress.md)。这些是启动/可用反馈，不等于完整清单
  逐项认证。

## 许可与归属

代码以 Apache-2.0 发布，详见根目录 [`LICENSE`](../LICENSE)、[`NOTICE`](../NOTICE)
和 [`TRADEMARKS.md`](../TRADEMARKS.md)。FUI 是 CPUI 的独立分支，不是 CPUI 官方
项目；上游版权、Winc 的渲染层归属与商标条款仍然有效。
