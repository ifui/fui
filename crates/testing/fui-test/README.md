# fui-test

FUI 应用的无窗口测试工具。`Harness` 不创建真实窗口即可运行应用：像辅助技术一样按角色与名称查找控件，像用户一样用指针和键盘操作，并把绘制结果与参考图逐像素比较。

```rust,test_harness
use fui::{App, Ui};
use fui_test::{Harness, Role};

struct Counter(u32);

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("加一").clicked() {
            self.0 += 1;
        }
        ui.text(format!("计数 {}", self.0));
    }
}

#[test]
fn the_button_counts() {
    let mut harness = Harness::new(Counter(0));
    harness.click(Role::Button, "加一");
    assert_eq!(harness.app.0, 1);
    assert!(harness.find(Role::Label, "计数 1").is_some());
}
```

| 能力 | 接口 |
| --- | --- |
| 查找控件 | `get`（角色与名称必须唯一）、`find`、`only`、`all` |
| 指针 | 按名称 `click`、`double_click`、`secondary_click`、`hover`；按坐标按压、拖动、滚动 |
| 键盘 | `key`、`shortcut`、`type_text`、`compose`，按窗口事件投递 |
| 时间 | 自带时钟：`advance` 推进时间，`settle` 运行到动画结束 |
| 参考图 | `assert_snapshot` 逐像素比较同目录 PNG；`FUI_UPDATE_SNAPSHOTS=1` 更新基线 |

无窗口测试使用程序内置字体与确定性时钟，不依赖真实桌面会话；它验证控件语义与绘制结果，不能替代目标机真机验证。约定与命令见[测试文档](../../../docs/testing.md)，环境要求见[构建说明](../../../docs/building.md)。本 crate 当前 `publish = false`，未发布到 crates.io，工作区内通过 path 依赖使用。

## 许可

以 Apache-2.0 许可，详见仓库根 [LICENSE](../../../LICENSE) 与 [NOTICE](../../../NOTICE)。测试使用的 Inter 与 Geist Mono 字体采用 SIL Open Font License 1.1，许可全文位于 `fonts/` 目录。许可不包含 FUI 名称或标识，见 [TRADEMARKS.md](../../../TRADEMARKS.md)。
