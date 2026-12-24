# FUI 的测试约定

FUI 沿用上游的无窗口测试工具 `fui-test`。它不创建系统窗口，就能构造应用、找到
控件、按角色模拟操作，并断言 App 状态与绘制结果。上层（包括 `fui-probe` 的单元
测试）使用它；不要为测试真实桌面交互而 mock 掉整个 `App::ui`。

## 工具入口

```sh
cargo test --workspace --all-features
cargo test -p fui-probe
cargo test --workspace --all-features -- --test-threads=1   # 调试共享状态时
```

`fui-test` 的详细 API 文档在 `crates/fui-test` 与其 README；上游说明见
`upstream/testing.md`，但代码以当前 crate 为准。常用模式：

```rust
use fui_test::{Harness, Role, Setup};

let mut harness = Harness::with(Setup::new().size(1000.0, 800.0), probe);
harness.frame();                              // 画出首帧并建立控件树
let input = harness.only(Role::TextInput);    // 只有一个文本框时
harness.click_at(input.center());
harness.type_text("中文");                     // 结束时提交 preedit
harness.advance(std::time::Duration::from_secs(2)); // 动画时间
```

- 用 **角色 + 可访问名称**（如 `Role::TextInput, "单行输入（测试中文输入法）"`）定位
  控件，不写死屏幕坐标；像素快照只用于回归画面细节。
- 测中文 IME 要区分 `compose("ni")`（预编辑，不写 app 状态）与 `type_text("你")`
  （提交）。也要测空 preedit、取消、退格、选区和多行。
- 测一次性动作（按钮点击）要验证副作用只发生一次；测动画要在 `advance` 后断言
  `request_repaint_after` 的设置/停止，不依赖真实 wall clock。
- 为探测不同页面，可直接改测试里的 `harness.app` 内部状态后 `frame()`；不要给
  `App` 增加只为测试而存在的公开 setter。
- 新回归测试应能在无显示环境跑；依赖 X11/Wayland portal 的真实对话框行为属于
  真机探针清单，不在无窗口测试里伪造为已覆盖。

## 当前新增测试

`crates/fui-probe/src/tests.rs`（随探针加入）至少覆盖：

1. 首屏是 FUI 探针，版本/标题可读；
2. 切到输入页后，单行中文 `type_text` 会写进状态、显示字符数且记事件；
3. 点击计数按钮只加 1 并能看到日志；
4. 切主题/切页面、进度动画在时间推进后完成且不再请求重绘；
5. 虚拟列表显示 10,000 项并可选行（按角色或内部状态断言）；
6. 剪贴板复制/读取的路径以探针自身安全文本为输入，不依赖真实系统剪贴板。

实际测试内容以文件为准；如果某个断言不能在没有窗口的环境稳定运行，请把它降为
真机检查项并在 `probe-testing.md` 说明覆盖边界，而不是删除或跳过并声称通过。
