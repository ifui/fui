<div align="center">
  <img src="docs/images/fui-mark.svg" width="80" alt="FUI">
  <h1>FUI</h1>
  <p>在 CPU 上自绘的原生 Rust 桌面 UI 栈。</p>
  <p>
    <a href="README.md">English</a> ·
    <a href="docs/README.md">文档</a> ·
    <a href="docs/probe-testing.md">真机测试</a> ·
    <a href="docs/roadmap.md">路线</a>
  </p>
  <p>
    Apache-2.0 · Rust 1.89+ · 0.1.0（Phase 0 预发布）
  </p>
</div>

FUI 想解决的是一个具体问题：**桌面界面为什么要为一个窗口背上一整套浏览器内核？**
它是一条 CPU 自绘的 Rust UI 路线，不需要 GPU 上下文，也不依赖 WebView2。当前它
先服务于 fuly-burn 这类内部桌面工具，再按真机验证结果决定能走多远。

> **当前是 0.1.0 的 Phase 0。** 首要目标是拿真实机器做兼容性诊断，不是宣布稳定、
> 通过信创认证或已完全替代 Tauri。可验证的边界见[路线](docs/roadmap.md)。

## 从哪里开始

- [`docs/architecture.md`](docs/architecture.md)：分层、crate 职责、immediate-mode
  的运行模型，以及为什么选择 CPU 自绘。
- [`docs/probe-testing.md`](docs/probe-testing.md)：真机探针测什么、怎么回报、
  隐私边界。
- [`docs/building.md`](docs/building.md)：本地命令、CI 产物与版本约定。
- [`docs/upstream.md`](docs/upstream.md)：来自 CPUI 的固定 commit、改名清单和同步
  规则。
- [`docs/README.md`](docs/README.md)：完整目录。上游的组件/布局/主题原文保存在
  [`docs/upstream/`](docs/upstream/README.md)，仅作参考。

## 真机测试怎么走

`fui-probe` 是专门的**真机兼容性探针**（`crates/fui-probe`），界面内有系统/构建
信息、中文输入框、剪贴板、文件对话框、文件拖放、组合控件、10,000 行虚拟列表和
进度动画，并把操作记入最近事件。它不联网、不写配置、不自动上传。

1. 等到本仓库 GitHub Actions 的探针构建 job 成功，在该次运行页的 **Artifacts** 下载
   对应平台产物；或在目标机按[构建说明](docs/building.md)本地构建。
2. 按[真机清单](docs/probe-testing.md)操作并截屏。重点先看启动、中文输入法、鼠标
   与滚动。
3. 把系统/架构/glibc、Artifact/commit 与失败步骤反馈到 issue。**没有实际跑过就
   不写“通过”**；不可用与未测要分开写。

本地预览（在带桌面的会话）：

```sh
cargo run -p fui-probe
```

## 仓库结构

| 路径 | 内容 |
| --- | --- |
| `crates/fui` | 应用模型、控件、布局、主题、输入接入 |
| `crates/fui-render` | 文本 shaping、字形栅格化与 CPU 绘制（源自 CPUI/Winc） |
| `crates/fui-icons` | 图标集 |
| `crates/fui-test` | 无窗口测试驱动与断言 |
| `crates/fui-desktop` / `crates/fui-notify` | 系统集成与通知 |
| `crates/fui-probe` | 本次新增的真机探针 |
| `docs/` | FUI 文档；`docs/upstream/` 是上游历史文档 |
| `AGENTS.md` | 给后续 AI/维护者的工作约束与常用命令 |

## 它不是什么

- 它不是 CPUI 官方发布或官方背书。FUI 是独立分支，保留原归属与许可证；不使用
  CPUI 的 logo 作为 FUI 的标识。
- 它不是因为“自研”就自动更安全的替代品。键盘输入、字体、剪贴板、文件对话框与
  旧系统库都必须在目标机上验证；路线图里的门槛不过，就不开始迁移 fuly-burn。
- 它不是把 Web 前端搬进另一种浏览器。框架是 Rust 的原生 immediate-mode UI；风格
  应服务桌面工具，而不是重新实现一整套 Web 生态。

## 许可与致谢

以 Apache-2.0 发布，完整条款见 [`LICENSE`](LICENSE)。FUI 基于
[CPUI](https://github.com/DEEIX-AI/cpui) 的固定快照（见
[`docs/upstream.md`](docs/upstream.md)）改造，原始版权、归属与 Winc 的渲染层声明
保留在 [`NOTICE`](NOTICE)。名称与标识边界见
[`TRADEMARKS.md`](TRADEMARKS.md)。
