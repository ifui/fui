<div align="center">
  <img src="docs/images/fui-mark.svg" width="84" alt="FUI 标识">
  <h1>FUI</h1>
  <p><strong>面向国产信创环境的 Rust 原生桌面 UI 栈</strong></p>
  <p>纯 CPU 自绘 · 不依赖 GPU / WebView · 0.1.0（Phase 0 预发布）</p>
</div>

FUI 为国产系统上的 Rust 桌面应用提供一套结构清晰、系统依赖少的 UI 解决方案：用 Rust 写界面，窗口基于 `winit`，文本整形、字形栅格化、绘制与合成全部在 CPU 上完成，不依赖 GPU 图形上下文、WebView2 或 Node 前端。它关注国产 Linux 发行版、x86_64/aarch64 与旧系统/旧桌面的实际表现，同时适配 Windows 桌面。

> **当前是 Phase 0 预发布。** API、模块边界与兼容范围都可能调整；未经过真机验证的平台或能力不作支持承诺。路线见 [路线图](docs/roadmap.md)。

## 特性一览

- **纯 CPU 自绘**：渲染层不要求显卡加速或驱动；窗口创建与事件循环交给 `winit`，自绘逻辑集中在 `fui-render`。
- **Immediate-mode API**：`App::ui(&mut self, ui)` 中直接描述界面并读取交互结果；提供列/行、网格、覆盖层、样式链与明暗主题等构建方式。
- **中文与输入法友好**：单行/多行文本、选区、IME 预编辑与提交、键盘焦点、Tab 顺序与可访问角色均纳入核心设计；文本计数按 Unicode 标量/字素处理。
- **按需重绘与虚拟列表**：`Ui::list` 只构建可见行，`Ui::canvas` 按需重绘，动画通过请求重绘驱动并在结束后停止请求；稳定界面的分配目标由 `tests/zero_alloc.rs` 回归约束。
- **可测试而不依赖窗口**：`fui-test` 提供 `Harness`、`Setup`、`Role`、虚拟时间、按键与 IME 注入、PNG 快照；逻辑测试不需要真实屏幕或剪贴板。
- **分层且可扩展**：核心不依赖桌面能力，单实例/全局快捷键/托盘在 `fui-desktop`，系统通知在 `fui-notify`；应用通过依赖核心 crate 使用 FUI。
- **本地优先**：探针不联网、不采集遥测、不写用户配置；剪贴板仅在用户点击读取时访问，界面只显示长度或截断摘要。

## 仓库结构

| 路径 | 职责 |
| --- | --- |
| `crates/render/fui-render` | 文本整形、字形栅格化、绘制、CPU 合成与呈现 |
| `crates/ui/fui` | 核心 immediate-mode UI：`App`、`Ui`、控件、布局、主题、输入法、焦点、动画与可访问性 |
| `crates/ui/fui-icons` | 24×24 线条图标集（纯几何，无第三方依赖） |
| `crates/desktop/fui-desktop` | 可选的桌面集成：单实例、全局快捷键、托盘 |
| `crates/desktop/fui-notify` | 可选的系统通知 |
| `crates/testing/fui-test` | 无窗口 UI 测试与快照 |
| `crates/apps/fui-probe` | Phase 0 真机兼容性诊断探针 |
| `docs/` | 对外文档入口（本页下方有完整索引） |

`fuly-burn` 已迁移为 FUI 的外部消费方，通过路径依赖使用 `crates/ui/fui`；FUI 核心不包含它的业务代码。依赖方向见[架构](docs/architecture.md)。

## 快速开始

环境：**Rust 1.89 或更新**（这是 FUI 的 MSRV；edition 2024），在仓库根执行。依赖已缓存后可保留 `--offline`；首次解析需联网时请去掉它。

```powershell
# 检查核心与图标集（本机验证记录详见下方“验证状态”）
cargo check -p fui --all-features --offline
cargo test -p fui-icons --all-features --offline

# 查看最小控件示例（需要图形桌面会话与系统字体）
cargo run -p fui --example hello

# 构建并运行真机诊断探针
cargo run -p fui-probe
cargo build --release -p fui-probe
```

- 核心测试命令为 `cargo test -p fui --all-features --offline`；完整测试与无窗口测试命令、Windows 临时目录处理及快照更新约定见[构建](docs/building.md)与[测试](docs/testing.md)。
- 外部应用接入方式与最小计数器示例见[快速上手](docs/quickstart.md)；主题、字体、窗口与后台任务见[使用指南](docs/guide.md)，组件写法见[组件与样式](docs/components.md)，交付前的发布构建与资源检查见[部署](docs/deployment.md)。
- 探针是本地交互程序：没有网络客户端、遥测或配置写入。真机检查清单与隐私要求见[测试](docs/testing.md#真机探针-fui-probe)。

## 验证状态与兼容边界

- 当前为 **0.1.0 / Phase 0 预发布**，不承诺稳定 API 或兼容性认证。本轮拆分完成后，本机（Windows，rustc/cargo 1.91.1）实际执行 `cargo fmt --all --check`、全工作区 `cargo check`（`-D warnings`）、`cargo clippy`（`-D warnings`）与工作区测试，退出码均为 0。测试结果为 **2704 passed、0 failed、1 filtered**，详见[测试](docs/testing.md#当前验证边界)。
- 被过滤的 1 项是曾因本机剪贴板环境失败（`OpenClipboard 0x800401D0`）的用例；该项记为未通过而非通过，因此这里仍不写“全部测试通过”，也不把环境失败直接当作逻辑回归。
- Linux、ARM64、旧 glibc/旧系统、真实中文输入法、系统剪贴板、拖放与文件对话框等需在真机上按清单实测。历史上 Kylin 与 Windows 7 的反馈来自旧提交与人工试跑，只作线索，不代表当前构建或全部能力通过，详见[兼容性](docs/compatibility.md)。
- 想要参与：按[测试](docs/testing.md#回报内容)提供系统、架构、commit、产物与复现步骤；代码改动保持小步、可审查，注释与提交说明使用中文，并同步受影响的文档与 [CHANGELOG](CHANGELOG.md)。

## 文档索引

- [文档总入口](docs/README.md)：按角色选择阅读路径。
- [快速上手](docs/quickstart.md)：添加 path 依赖、最小计数器、运行仓库示例与后续阅读。
- [使用指南](docs/guide.md)：应用状态、主题与外观、字体、窗口选项、可选特性与背景任务。
- [组件与样式](docs/components.md)：样式链、布局、按钮与选择、输入与表单、数据展示、浮层、自绘与无障碍。
- [部署](docs/deployment.md)：release 构建、特性取舍、字体与素材、运行库、目标机验收和常见故障。
- [架构](docs/architecture.md)：分层职责、依赖、一帧数据流、模块拆分现状与设计原则。
- [构建](docs/building.md)：工具链、构建/检查命令、验证边界、CI 与产物定义。
- [测试](docs/testing.md)：无窗口测试、快照约定、当前验证状态、真机探针清单。
- [兼容性](docs/compatibility.md)：系统与架构、Linux glibc 基线、Windows 7 实验边界与历史反馈。
- [路线图](docs/roadmap.md)：Phase 0 当前门槛与后续计划（尚未完成的明确标注）。
- [上游与许可](docs/upstream.md)：CPUI 来源、固定提交、保留声明、商标与专利边界、手工同步规则。

## 许可与来源

FUI 以 **Apache License 2.0** 分发，见 [LICENSE](LICENSE)。FUI 是 [CPUI](https://github.com/DEEIX-AI/cpui) 固定提交 `19c602dc654202816065bfb40c6338cb064e9786` 的独立修改分支，不是 CPUI 官方项目或官方延续版，也不暗示上游背书。

- [NOTICE](NOTICE) 保留 CPUI 的版权与许可说明、FUI 的修改说明，以及渲染层（`crates/render/fui-render`，源自上游 `crates/cpui-render`）派生自 Winc 的归属声明。
- 名称与标识的使用边界见 [TRADEMARKS.md](TRADEMARKS.md)；FUI 使用自有标识，不把 CPUI 名称或 logo 当作自有品牌。
- 测试字体（Inter、Geist Mono）按 SIL Open Font License 1.1 分发，许可证在字体旁，见 `crates/testing/fui-test/NOTICE`。
- 项目已做来源固定、声明保留、修改记录与依赖审慎评估等合规工作；不提供法律担保，不宣称专利风险已彻底规避。详情见[上游与许可](docs/upstream.md)。
