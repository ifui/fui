# 上游：来源、固定版本与同步规则

## 来源

- 上游仓库：<https://github.com/DEEIX-AI/cpui>
- 导入时使用上游仓库的只读检出（未由 FUI 修改，仅作对照，不入库；不记录本机路径）
- 固定提交（导入时的 `dev` HEAD）：
  `19c602dc654202816065bfb40c6338cb064e9786`（2026-12-21，提交说明
  "fix(x11): release XIM on compound text panic (#582)"）
- 导入时 `/api/v1/repos/DEEIX-AI/cpui/releases/latest` 返回 `v0.4.3`；但 FUI
  的版本线是 `0.1.0`，不表示与 CPUI 0.4.3 是同一发布或 API 同版本。
- 上游许可证：Apache-2.0；`crates/fui-render` 的前身 `crates/cpui-render` 还带
  Winc 的再归属（见根 `NOTICE` 与各 crate 的 `NOTICE`）。上游商标文件与 docs 保留
  在导入位置/此处供查阅，FUI 不使用 CPUI 的标识作为自有标识。

## 导入时做了什么

1. 把上游工作树复制为独立仓库，**排除** `.git`、`.github`、`tools/`、`scripts/`、
   `target/`。排除上游 CI/发布和开发工具，是因为它们引用旧品牌/旧站点/旧包名，且
   FUI 需要先有自己最小的可验证路线；不是删除上游归属。
2. 将上游 `docs/` 整体移到 `docs/upstream/`，并把上游 `CHANGELOG.md` 改名成
   `docs/upstream/CHANGELOG-cpui.md`。这些文件保留历史名称与网址；它们不代表 FUI
   官网或现时包名。
3. 重命名工作树里的 crate 目录和代码引用：`cpui` → `fui`、`CPUI` → `FUI`、
   `Cpui` → `Fui`（保护上游归属链接，避免误改许可证与致谢）。保留平台相关文件与
   测试，但 Android/iOS/browser 等不在本仓库当前验证声明里。
4. 根 `Cargo.toml` 改为 FUI 版本 `0.1.0`、`crates/*` members、FUI 仓库地址；关
   闭 crates.io 发布（`publish = false`）。`tools/` 与 `scripts/` 未带入，因此原
   提及上游开发工具的文档可能失效，以 FUI 文档/源码为准。
5. 新增 FUI 的 README/AGENTS/自有 docs、探针 `fui-probe`、自有 CI 与产物流程；
   不改上游的许可证正文、crate NOTICE、归属文件。
6. `docs/upstream/` 的历史指南保留 CPUI 时代的代码块，但不再被引入为 FUI 的
   doctest，避免把旧 `cpui::` API 示例当作当前 API 测试；当前源码的公开 API 文档示例
   和各 README 示例仍由 `cargo test --doc` 编译运行。

## 与上游的关系

- FUI 是**修改后的分支**，不是上游的官方版本；不承诺与上游 API、crate 名或发布
  流程兼容。不要把自己的改动推给上游仓库，也不要在上游 clone 中提交 FUI 品牌。
- 不自动 merge/rebase 上游。需要更新时：先阅读上游提交/CHANGELOG → 记录新的
  commit → 在 FUI 分支中逐项移植，运行 `cargo fmt --check`、Clippy、工作区测试、
  探针构建与真机检查 → 更新 FUI `CHANGELOG.md` 和本文档的 pin/清单。
- 升级上游后先检查 `NOTICE`、`LICENSE`、`TRADEMARKS` 与 Winc 归属有没有变化；
  保留出处，不以压缩许可证作为省事方式。

## 导入时的校验记录

- 上游 clone 的 `git status` 为干净，HEAD 与上述 commit 一致。
- 源码检索确认顶层 `crates/` 有 `fui`、`fui-render`、`fui-icons`、`fui-test`、
  `fui-desktop`、`fui-notify` 六个 crate；根 `Cargo.toml` 的 MSRV 为 1.89。
- 导入后本仓库的改名/构建结果以 git diff、提交记录和 CI 为准；本文档不是验证
  通过证书，也不替代真机测试记录。
