# fui-notify

FUI 的桌面通知能力：按 key 发送通知、用同一 key 替换或撤回，并读取用户点击了哪一条通知，供应用把窗口带到前台。

| 平台 | 实现 |
| --- | --- |
| macOS、iOS | `UNUserNotificationCenter`；macOS 需要应用包 |
| Windows | Toast 通知 |
| Linux、BSD | 会话总线上的 `org.freedesktop.Notifications` |
| Android、Web | 不支持 |

```rust,no_run
use fui::{App, Ui};
use fui_notify::{Notification, Notifications};

struct Console {
    notifications: Notifications,
}

impl App for Console {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("请求审批").clicked() {
            let notification = Notification::new("需要审批").body("是否运行迁移？");
            let _ = self.notifications.send("task-42", notification);
        }
        for _key in self.notifications.clicked() {
            ui.focus_window();
        }
    }
}
```

在应用启动时用 `Notifications::new(name, ui.waker())` 创建一次。各平台权限与限制见[使用指南](../../../docs/guide.md)；通知是可选能力，不可用时应由应用自行降级。

## 许可

以 Apache-2.0 许可，详见仓库根 [LICENSE](../../../LICENSE) 与 [NOTICE](../../../NOTICE)。许可不包含 FUI 名称或标识，见 [TRADEMARKS.md](../../../TRADEMARKS.md)。上游归属与来源见[上游与许可](../../../docs/upstream.md)。
