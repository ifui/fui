# fui-desktop

为 FUI 应用提供桌面系统能力：单实例、全局快捷键与托盘图标。

`SingleInstance` 让应用只保留一个运行进程：后启动的实例把参数交给已有实例后退出，已有实例读取参数并在窗口中打开文件或把窗口带到前台。`GlobalShortcuts` 注册在任意应用获得键盘焦点时都有效的快捷键；`Tray` 在菜单栏或通知区放置图标和菜单。

| 平台 | 运行实例发现方式 |
| --- | --- |
| macOS、Linux、BSD | 用户目录下的文件锁与 Unix socket |
| Windows | 其他用户不可写的命名管道 |
| Android、iOS、Web | 不需要：系统本身只运行一个实例 |

```rust,no_run
use fui::{App, AppControl, Options, Ui, Window};
use fui_desktop::{Acquired, SingleInstance};

struct Notes {
    instance: SingleInstance,
    opened: Vec<String>,
}

impl App for Notes {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        for path in &self.opened {
            ui.text(path);
        }
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        self.instance.wake_with(app.waker());
        for activation in self.instance.activations() {
            let paths = activation.args().iter().map(|arg| arg.to_string_lossy());
            self.opened.extend(paths.map(String::from));
            app.focus_window(Window::MAIN);
        }
    }
}

fn main() -> Result<(), fui::Error> {
    let instance = match SingleInstance::acquire("com.example.notes") {
        Ok(Acquired::Held(instance)) => instance,
        Ok(Acquired::Forwarded) => return Ok(()),
        Err(error) => panic!("无法判断是否已有实例运行：{error}"),
    };
    fui::run(Options::new("Notes"), Notes { instance, opened: Vec::new() })
}
```

在 `main` 最先调用 `SingleInstance::acquire`，并在整个进程生命周期内持有返回值。能力可用性与降级见[使用指南](../../../docs/guide.md)与[兼容性说明](../../../docs/compatibility.md)。

## 许可

以 Apache-2.0 许可，详见仓库根 [LICENSE](../../../LICENSE) 与 [NOTICE](../../../NOTICE)。许可不包含 FUI 名称或标识，见 [TRADEMARKS.md](../../../TRADEMARKS.md)。
