# FUI 文档

FUI 是**面向国产信创环境的 Rust 原生桌面应用 UI 栈**：立即模式界面用 Rust 声明，在 CPU 上自绘，不需要 GPU 上下文或 WebView。当前版本线为 `0.1.0`，处于 **Phase 0 预发布**——目标机兼容性、接口与性能边界仍在验证，不承诺稳定，也不代表已通过任何系统或输入法认证。

公开文档由本目录与根 [README](../README.md) 提供；对外事实以本目录文档、根 README、源码与 rustdoc 为准。

## 文档导航

| 页面 | 内容 |
| --- | --- |
| [快速上手](quickstart.md) | 用 path 依赖接入、最小可运行应用与仓库示例 |
| [使用指南](guide.md) | 应用状态、主题、字体、窗口选项、可选特性与无障碍 |
| [组件与样式](components.md) | 布局、按钮、输入与表单、数据展示、浮层和自绘的实用写法 |
| [部署](deployment.md) | release 构建、特性选择、字体与素材、目标机验收和排查 |
| [架构](architecture.md) | 仓库分层、crate 职责、数据流、拆分进展与设计约束 |
| [构建](building.md) | 工具链、常用命令、离线/Windows 注意事项、CI 与版本规则 |
| [测试](testing.md) | `fui-test` 无窗口测试、快照约定、探针检查清单与当前验证边界 |
| [兼容性](compatibility.md) | 国产系统/架构目标范围、Linux glibc 基线、Windows 7 实验分支与已有证据 |
| [路线图](roadmap.md) | 当前阶段、下一阶段门槛与明确不做的事 |
| [上游与许可](upstream.md) | CPUI 来源与固定提交、Apache-2.0、Winc 归属、商标与专利边界 |

根 [README](../README.md) 是项目入口；[CHANGELOG](../CHANGELOG.md) 记录本仓库的变更；[LICENSE](../LICENSE)、[NOTICE](../NOTICE)、[TRADEMARKS.md](../TRADEMARKS.md) 是具有约束力的许可与归属文件。

建议阅读顺序：第一次接入看[快速上手](quickstart.md)，写页面前按任务查看[组件与样式](components.md)，需要主题、字体或后台任务时查[使用指南](guide.md)，准备交付前过一遍[部署](deployment.md)清单。

## 当前定位

- **纯 CPU 自绘**：`fui-render` 负责字体整形、字形栅格化、CPU 合成与呈现；`fui` 提供立即模式应用模型、控件、布局、主题、输入/IME 与可访问性语义。
- **无 GPU / 无 WebView 依赖**：不创建 GPU 上下文、不嵌入浏览器内核；但仍需要图形显示服务、系统字体与平台运行库，并非“零系统依赖”。
- **当前未发布到 crates.io**：所有 crate `publish = false`；消费方通过 path 依赖 `crates/ui/fui`（仓库内见根 `Cargo.toml` 的 `[workspace.dependencies]`）。
- **真实消费方**：`fuly-burn` 的 `fuly-burn-fui` 已作为独立 crate 通过 path 依赖使用 FUI；其业务与验收记录不在本仓库，也不能据此推断 FUI 已稳定。

## 目录速览

```text
crates/render/fui-render    字体整形、字形栅格化、CPU 合成与呈现
crates/ui/fui               立即模式 UI 核心：App、Ui、控件、布局、主题、输入
crates/ui/fui-icons         纯几何线条图标集（无第三方依赖，支持 no_std）
crates/desktop/fui-desktop  单实例、全局快捷键、托盘图标
crates/desktop/fui-notify   系统通知（可选能力）
crates/testing/fui-test     无窗口 Harness、虚拟时间与快照测试
crates/apps/fui-probe       Phase 0 真机兼容性探针（本地诊断，不联网）
docs/                        FUI 对外文档（本目录）
.github/workflows/           FUI 自有 CI 与可选的旧 glibc 探针构建
vendor/                      第三方 crate 的最小本地补丁
```

“源码存在某平台适配”不等于 FUI 已验证支持该平台；兼容性结论一律以[兼容性](compatibility.md)与[测试](testing.md)中的实际证据为限。

## 许可与来源

FUI 代码以 Apache-2.0 提供，详见根 [LICENSE](../LICENSE)、[NOTICE](../NOTICE) 与 [TRADEMARKS.md](../TRADEMARKS.md)。FUI 是 CPUI 固定快照的独立修改分支，不是 CPUI 官方延续版；原始版权、Winc 渲染层归属与商标边界继续保留。来源、修改说明与专利边界见[上游与许可](upstream.md)。
