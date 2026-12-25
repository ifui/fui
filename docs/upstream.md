# 上游、许可与来源

## 来源与独立性

FUI 是 [CPUI](https://github.com/DEEIX-AI/cpui) 的**独立修改分支**，不是 CPUI 官方项目、官方延续版或受其背书的发行版。FUI 使用自己的项目名、图标与版本线（`0.1.0`），不跟随 CPUI 的发布节奏，也不使用 CPUI 的名称或 logo 作为自有标识。

- **上游项目**：`DEEIX-AI/cpui`，<https://github.com/DEEIX-AI/cpui>。
- **固定上游快照**：commit `19c602dc654202816065bfb40c6338cb064e9786`（2026-12-21，上游 `dev` 分支提交）。导入时上游发布查询为 `v0.4.3`；FUI 的版本号与此无关。
- **渲染层来源**：上游的渲染层派生自 Winc，<https://github.com/DEEIX-AI/Winc>；见根 `NOTICE` 的原文。
- 仓库的权威归属声明是根 [`LICENSE`](../LICENSE)、[`NOTICE`](../NOTICE) 与 [`TRADEMARKS.md`](../TRADEMARKS.md)，以及各 crate 的 `NOTICE`。本文是维护说明，**不替代也不改写**这些法律文本；如本文与根声明不一致，以许可证原文与根声明为准。

## FUI 相对上游做了什么

本轮迁移前后的改动主线（更细的可见变更记在 [CHANGELOG](../CHANGELOG.md)）：

- 将上游 crate 与引用改为 FUI 名称并重新分层到 `crates/render`、`crates/ui`、`crates/desktop`、`crates/testing`、`crates/apps`；版本改为 `0.1.0`、`publish = false`。核心仍保留大量上游代码与 API 思路，但不等同于上游发布内容。
- 删除或不再带入上游的站点、工具脚本、旧 `.github` 工作流与构建产物；FUI 使用自己的 CI、探针与测试。
- 将上游文档整体归档为内部溯源材料，对外只保留 FUI 自有的简洁文档。上游历史文档中的名称、网址、路径与命令是**当时上游的记录**，不是 FUI 当前 API 或操作说明。
- Tauri 桌面壳与旧 Vue 前端属于已迁移的 `fuly-burn`，不在本仓库现有提交历史中；FUI 也不把 Tauri/WebView2 或 Node 前端作为构建依赖。`fuly-burn` 已迁移为以路径依赖使用 FUI 的外部消费方，旧资料中的相关描述仅作历史。
- 补充 FUI 自己的探针、测试夹具与兼容性修复（如 Linux 呈现与旧 libxcb 符号、旧 glibc 构建、实验性 `win7-compat`），细节见 CHANGELOG 与[兼容性](compatibility.md)。

## 许可与保留声明

FUI 整体按 **Apache License 2.0** 分发（根 `LICENSE`）。上游 CPUI 同样采用 Apache-2.0；根 `NOTICE` 保留 CPUI 的版权与许可说明，并说明 `crates/render/fui-render`（上游 `crates/cpui-render` 的后续位置）派生自 Winc、其版权与 Apache-2.0 许可。FUI 保留原始版权、许可与归属，不把上游来源声明改写为 FUI 自己的声明或从源码中删除。

- **通知与归属**：根 `NOTICE` 保留上游 CPUI 版权、Winc 来源、上游链接与商标说明，并列出 FUI 的修改。各 crate 的 `NOTICE` 随所在目录保留；FUI 继续分发时应一并保留许可证与相关通知。
- **修改标记**：FUI 的重命名、目录迁移、行为变更和文档重做记录在 `CHANGELOG.md`、根 `NOTICE` 及相关源码头注释中；不通过删除归属信息来做“纯品牌改名”。
- **字体**：测试用 Inter 与 Geist Mono 字体按其自身许可（SIL Open Font License 1.1）分发，许可证文本随字体放在 `crates/testing/fui-test/fonts/` 等目录，具体见 `crates/testing/fui-test/NOTICE`。它们不因为位于 Apache-2.0 仓库就自动改按 Apache-2.0 授权。
- **依赖与补丁**：新增第三方依赖或 `vendor/` 补丁前核对许可证、MSRV、平台与 CPU-only 路线，保留原许可证与补丁说明；不随意删除或替换声明。
- **上游资料归档**：上游文档与 FUI 旧文档已归档留存，仅供内部溯源、参考许可证与历史记录，**不作为对外文档或当前 API 依据**。归档原文用于溯源，不为修复链接而改动；FUI 对外文档以 `docs/` 为准。

## 商标、名称与专利边界

- **名称与标识**：Apache-2.0 授予的是代码版权许可，不授予项目名称、logo 等商标权。根 `TRADEMARKS.md` 说明 FUI 名称的使用方式：可用 FUI 指称本项目，二次修改或分发的分支应使用自己的名称与标识，不得暗示官方身份；CPUI 名称与 logo 归其各自权利人，不应把 CPUI logo/官网当作 FUI 的标识或官方入口。FUI 自己的标识为 `docs/images/fui-mark.svg`。
- **专利**：Apache-2.0 包含其标准文本中的专利许可与终止条款；FUI 保留这些条款与来源声明。除此之外，本项目**不保证**所用算法、字体、图标或依赖不涉及第三方专利，也未声称完成专利检索、无效性分析或自由实施（FTO）评估。已做的合规措施是：固定并记录上游来源、保留许可证/版权/商标声明、记录修改、为自制内容使用自有标识、审慎引入依赖。这些是工程合规动作，不是法律意见或免责担保；商用、再分发或对专利敏感的场景请自行咨询专业法律意见。
- **不提供法律担保**：本文与仓库内说明不构成律师意见；对具体分发场景的许可证义务、商标使用或专利风险请由分发方自行评估。

## 上游文档在哪里

- 许可证与版权的最权威文本：根 `LICENSE`、根 `NOTICE`、根 `TRADEMARKS.md` 与各 crate 的 `NOTICE`。
- 上游历史资料与 FUI 早期计划、调研归档仅供内部溯源，可能保留旧名称、过期路径、旧 crate 结构、已移除组件或失效链接，不应作为当前事实。
- FUI 当前事实：本 `docs/`、根 `README.md`、`CHANGELOG.md` 与源文件。测试和构建命令分别见[构建](building.md)与[测试](testing.md)。

## 如何手工同步上游

FUI 不自动 rebase、merge 或订阅上游更新；上游是独立项目，同步需维护者评估后进行：

1. **获取与核对**：在仓库外或只读远程获取上游指定 commit，核对提交、版本与 `LICENSE`/`NOTICE`/`TRADEMARKS.md` 是否变化；不要在不相关分支上自动同步。
2. **分段移植**：按主题拆分小补丁（渲染、控件、平台修复等），逐项评估 API 兼容、MSRV 1.89、edition 2024、依赖与许可证、CPU-only 与不引入网络/遥测的边界；不要整树覆盖 FUI 的目录与文档结构。
3. **保留声明**：若上游版权/通知有更新，按许可证要求评估更新根 `NOTICE`、crate `NOTICE` 与来源记录；不得删除上游版权与商标说明。`LICENSE`、`NOTICE`、`TRADEMARKS.md` 的变动需要维护者明确决定，普通代码贡献不擅自修改。
4. **验证与记录**：为受影响行为补测试，更新 `CHANGELOG.md`、对应 `docs/` 与必要注释；在真机验证边界内表述结论。更新固定 commit 与快照说明前，确认 `NOTICE` 等归属仍准确。

上述是工作约定，不构成对上游兼容性的承诺；上游项目自身的目标、许可证与商标规则以其官方仓库为准。
