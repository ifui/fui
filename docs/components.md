# 组件与样式

这一页按常见任务列出 FUI 的控件与样式写法。示例默认位于 `App::ui(&mut self, ui)` 中，状态字段归应用所有；完整入口见[快速上手](quickstart.md)。

内置控件从当前 `Theme` 取色，自动适配明暗主题。排版、控件尺寸与状态应当来自主题，不要在业务界面里写死只适合浅色的背景和文字颜色。

## 样式从哪里来

布局元素、文本和控件都返回可链式配置的构建值。常用方法分为几组：

| 类别 | 常用方法 | 说明 |
| --- | --- | --- |
| 间距 | `.p(16.0)`、`.px(…)`、`.py(…)`、`.pt/.pr/.pb/.pl`、`.m…`、`.gap(…)`、`.gap_x(…)`、`.gap_y(…)` | 内边距、外边距与子项间距 |
| 尺寸 | `.w(…)`、`.h(…)`、`.size(w, h)`、`.w_fill()`、`.h_fill()` | `.w_fill()` 让元素占满可用宽度 |
| 背景与边界 | `.bg(Color)`、`.bg_surface()`、`.bg_muted()`、`.bordered()`、`.border(Color)`、`.rounded(radius)`、`.rounded_md()`、`.rounded_lg()`、`.rounded_full()`、`.shadow_sm/md/lg` | 边框和圆角使用主题色与主题半径 |
| 文本 | `.muted()`、`.text_color(Color)`、`.text_sm()`、`.tabular_nums(true)` | `muted()` 使用次一级文字色；数字对齐优先用等宽数字 |
| 布局 | `.flex_row()`、`.flex_col()`、`.items_center()`、`.items_baseline()`、`.justify_between()`、`.justify_end()`、`.grow()`、`.shrink()` | 控制方向、交叉轴对齐、剩余空间分配 |
| 状态 | `.disabled(true)`、`.aria_label(…)`、`.tooltip(…)` | 禁用是真实状态，不只是变淡；可访问名称不要只靠颜色表达 |

下面是一个从主题取值、铺满宽度的面板：

```rust
let theme = ui.theme();
ui.column()
    .w_fill()
    .p(theme.spacing * 2.0)
    .gap(theme.spacing)
    .bg(theme.surface)
    .bordered()
    .rounded(theme.radius_lg)
    .children(|ui| {
        ui.heading("用量面板");
        ui.text("数据每 5 分钟更新").muted().text_sm();
    });
```

`Theme` 的语义色（`surface`、`foreground`、`muted_foreground`、`border`、`accent`、`danger` 等）和尺寸（`spacing`、`radius`、`control_height`、`row_height`）见[应用开发指南](guide.md#主题与外观)。不要把 `Color::hex(…)` 写进普通面板；自定义主题才集中定义颜色。

## 布局与容器

### 行、列与卡片

`ui.row()` 是横向布局，`ui.column()` 是纵向布局，`ui.card()` 在纵向布局上带背景、边框、圆角、内边距与间距。用 `.children(|ui| …)` 放入子元素：

```rust
ui.row().w_fill().gap(12).items_center().children(|ui| {
    ui.column().gap(4).children(|ui| {
        ui.heading("发布检查");
        ui.text("3 项待确认").muted().text_sm();
    });
    ui.spacer();
    ui.button("查看详情").outline();
    ui.button("开始发布").primary();
});
```

一行空间不足时可用 `ui.row().flex_wrap()`；多行说明用 `ui.flow()` 自动换行：

```rust
ui.flow().gap(6).children(|ui| {
    ui.badge("本地构建").primary();
    ui.badge("待真机验证").warning();
});
```

`ui.stack()` 把子项放在同一块区域，适合角标或卡片上的覆盖内容；`ui.scroll()` 把超出视口的内容放入滚动区域：

```rust
ui.scroll().w_fill().h(160).p(12).gap(8).bordered().rounded_md().children(|ui| {
    for line in &self.message_lines {
        ui.text(line).muted();
    }
});
```

### 网格与分隔

`ui.grid(最小列宽)` 按可用宽度自动排成多列；`ui.grid_cols(n)` 使用固定列数。子项可用 `.col_span(2)` 跨列：

```rust
ui.grid(140).gap(8).children(|ui| {
    for metric in &self.metrics {
        ui.card().children(|ui| {
            ui.text(&metric.label).muted().text_sm();
            ui.title(&metric.value);
        });
    }
});
```

`ui.separator()` 画横向分隔线，`ui.vertical_separator()` 画纵向分隔线。需要弹性占位时用 `ui.spacer()`，不要用空白文本凑距离。`ui.collapsible(标题)` 负责可展开区域；内容较长时优先折叠次级设置，而不是让主流程被说明文字淹没。

## 按钮与选择

### 按钮

`ui.button(文字)` 默认是次要按钮；`primary()` 是当前区域的主要动作，`outline()` 是描边次要动作，`ghost()` 用于工具条或列表行内操作，`danger()` 明确破坏性动作，`link()` 是文本链接样式。同一表单通常只放一个主按钮。

```rust
ui.row().gap(8).children(|ui| {
    ui.button("取消");
    ui.button("保存").primary();
    ui.button("更多操作").outline();
    ui.button("删除").danger();
});
```

尺寸用 `.small()`、默认或 `.large()`，横向撑满用 `.w_fill()`。按钮也可以带图标：

```rust
ui.row().gap(8).children(|ui| {
    ui.button("新建").primary().icon(IconName::Plus);
    ui.button("刷新").icon(IconName::Refresh).icon_only()
        .aria_label("刷新列表").tooltip("刷新列表");
    ui.button("正在保存").primary().loading(true);
    ui.button("暂不可用").disabled(true);
});
```

只有图标时务必同时给出 `.aria_label(…)` 与 `.tooltip(…)`。提交、删除、发布等动作应在处理阶段读取 `.clicked()`，不要只在布局时立即产生副作用。按钮在提交期间用 `.loading(true)` 表示进行中，配合 `.disabled(true)` 防止重复提交。

### 勾选与开关

`ui.checkbox(&mut bool, 标签)` 用于独立的是/否选项，可选 `.indeterminate(true)` 表示部分选中。`ui.switch(&mut bool, 标签)` 用于立即生效的设置。`ui.toggle(&mut bool, 标签)` 是保持按下的工具按钮，适合粗体、固定等状态：

```rust
ui.column().gap(8).children(|ui| {
    ui.checkbox(&mut self.accept_terms, "我已阅读服务条款");
    ui.switch(&mut self.notifications, "启用桌面通知");
    ui.toggle(&mut self.pinned, "固定到顶部").outline();
});
```

互斥的少量选项用 `ui.radio_group`；横向且更紧凑的选项可以用 `ui.segmented`。`segmented` 的 `.children(…)` 返回本轮是否发生变化，可直接据此更新状态或主题：

```rust
ui.radio_group(&mut self.plan).aria_label("套餐").children(|group| {
    group.item(0, "免费");
    group.item(1, "专业");
});

if ui.segmented(&mut self.appearance).aria_label("外观").children(|group| {
    group.item(Appearance::Light, "浅色");
    group.item(Appearance::Dark, "深色");
    group.item(Appearance::System, "跟随系统");
}) {
    ui.set_appearance(self.appearance);
}
```

选项超过一屏或来自远端数据时用下拉选择，而不是堆一排标签：

```rust
let sort_options = [(0, "按名称"), (1, "按更新时间")];
ui.select(&mut self.sort_order, &sort_options).w(180);
```

`ui.combobox` 支持按输入过滤，适合城市、成员等可搜索列表；`ui.multi_combobox` 用于多选。`ui.toggle_group` 管理一组可同时生效的开关，`ui.tabs` 用于在页面间切换：

```rust
let views = [(0, "概览"), (1, "设置")];
ui.tabs(&mut self.view, &views).line();
```

选择控件的建议：能互斥的少量选项用单选或分段；表单里需要说明的选项用 checkbox/radio label；超过约 10 项或需要搜索时用 select/combobox；页面级导航用 tabs，而不是把大量页面塞进同一个分段控件。

## 输入与表单

### 输入框

`ui.text_input(&mut String)` 是单行输入。`ui.textarea(&mut String)` 是多行文本；`text_input` 也可以通过 `.multiline(行数)` 变成多行并支持换行：

```rust
ui.text_input(&mut self.search)
    .placeholder("搜索项目")
    .icon(IconName::Search)
    .clearable()
    .w_fill();
```

常用修饰包括 `.password()`、`.password().revealable()`、`.read_only()`、`.max_length(字符数)`、`.small()`、`.large()`、`.mono()`、`.multiline(3)` 和 `.unframed()`。长文本输入应限制最大长度并显示超出后的提示；密码输入不要默认显示明文。

输入框的返回值可读取 `.changed()`、`.submitted()`、`.clicked()`。比如只对回车执行搜索：

```rust
if ui.text_input(&mut self.query).placeholder("项目名").submitted() {
    self.search_requested = true;
}
```

多行输入也可以直接用 `ui.textarea(&mut self.notes)`，并同样链式设置占位文字、最大长度与行数：

```rust
ui.textarea(&mut self.notes)
    .placeholder("补充说明")
    .max_length(200)
    .multiline(4);
```

### 字段、校验与表单

给控件包上 `ui.field("字段名")`，让标签、说明和错误信息与控件关联。校验信息在提交或失焦后出现，避免刚打开表单就满屏报错：

```rust
let email_invalid = self.submit_attempted && !self.email.contains('@');

ui.form().children(|ui| {
    ui.field("姓名").required().children(|ui| {
        ui.text_input(&mut self.name).placeholder("例如：林晓").w_fill();
    });
    ui.field("邮箱")
        .required()
        .description("用于登录与接收通知。")
        .when(email_invalid, |field| field.error("请输入有效的邮箱地址"))
        .children(|ui| {
            ui.text_input(&mut self.email)
                .placeholder("name@example.com")
                .icon(IconName::Mail)
                .w_fill();
        });
    ui.field("席位").description("1 到 99。").children(|ui| {
        ui.number_input(&mut self.seats, 1..=99).step(1).w(120);
    });
    ui.field("备注").children(|ui| {
        ui.textarea(&mut self.notes).placeholder("选填").max_length(200).multiline(3);
    });
});
```

`ui.form()` 统一表单中字段的标签位置与间距。`.error("…")` 直接用文字给出错误；`.when(条件, |field| …)` 可以让错误只在条件成立时出现。用 `ui.field("…").error_frame(true)` 需要错误边框而不显示文字时，请仍然在可访问名称或相邻文本中说明原因。

`ui.number_input` 接受上下界范围，支持 `.step(…)`、`.decimals(…)`、`.steppers_start()`、`.steppers_around()` 与 `.disabled(true)`；数量或者金额优先用它，而不是要求用户自己输入合法数字。`ui.slider` 与 `ui.range_slider` 适合大致可拖动的比例或区间：

```rust
ui.field("音量").children(|ui| {
    ui.slider(&mut self.volume, 0.0..=100.0).step(1.0).w(220.0);
});
ui.range_slider(&mut self.price_start, &mut self.price_end, 0..=1000).step(50);
```

`ui.color_picker(&mut self.color)` 选择颜色；透明度相关设置再加 `.alpha()`，需要固定色板时用 `.presets(&[……])`。日期和时间控件：

```rust
ui.date_picker(&mut self.due).placeholder("选择截止日期");
let start = Time::new(9, 0).expect("9 点是有效时间");
let end = Time::new(17, 0).expect("17 点是有效时间");
ui.time_input(&mut self.alarm).min(start).max(end);
```

`ui.calendar` 直接显示月历，`ui.calendar_range` 选择一段日期；`ui.date_range_picker` 把它们收进输入框。日期限制用 `.min(Date)`、`.max(Date)`，禁用日期/星期用 `.disabled_dates(&[…])` 与 `.disabled_weekdays(&[…])`。日期、时间的具体类型与构造方式见 `crates/ui/fui` 的 rustdoc 和示例。

提交动作只在表单渲染完成后读取一次结果，并先验证再写入；校验失败时保留用户输入，把焦点或错误说明放在最靠近出错字段的位置。

## 数据展示与导航

### 列表与表格

长列表用 `ui.list(总数)`，只构建可见行；在 `.show(|ui, index| …)` 中按索引渲染。行内按钮产生的结果先写回状态或命令队列，不在闭包里直接发起网络请求：

```rust
ui.list(self.tasks.len())
    .row_height(32)
    .h(180)
    .show(|ui, index| {
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            ui.text(&self.tasks[index]);
            ui.spacer();
            if ui.button("删除").ghost().small().clicked() {
                self.pending_delete = Some(index);
            }
        });
    });
```

`ui.table(&columns, rows)` 用于列对齐的表格。列定义用 `TableColumn::new("列名")`，可链式 `.w(…)`、`.sortable()`、`.resizable()`；表格的排序状态和行选中状态由应用通过 `.sort(&mut …)`、`.selected(&mut …)`、`.selection(&mut …)` 提供。表头只负责显示排序方向，实际排序由应用完成：

```rust
let columns = [
    TableColumn::new("文件").w(200).sortable(),
    TableColumn::new("大小").w(80),
];
ui.table(&columns, self.files.len())
    .row_height(32)
    .h(180)
    .sort(&mut self.sort)
    .show(|row, index| {
        let file = &self.files[index];
        row.text(&file.name);
        row.text(format_args!("{} KB", file.size_kb));
    });
```

表格行高与列表一致时，点击区域要足够容易命中；可排序、可选中、可调整列宽不是装饰，而是用户能察觉并依赖的交互状态。超大数据集仍要分页或服务端排序，不要把加载全部数据再做排序当成虚拟列表。

### 状态、空态与反馈

`ui.badge(文字)` 可加 `.primary()`、`.success()`、`.warning()`、`.danger()` 或 `.closable()`，适合短状态标签。`ui.alert(文字)` 适合需要在页面内持续看到的提示，可加 `.title(…)` 与 `.closable()`：

```rust
ui.alert("连接已断开，当前显示离线缓存。").title("离线").warning().closable();
ui.badge("已发布").success();
ui.badge("需要处理").danger();
```

没有内容时要解释原因并给出下一步，而不是只留空白：

```rust
ui.empty("还没有项目")
    .description("创建第一个项目后，它会显示在这里。")
    .children(|ui| {
        ui.button("新建项目").primary();
    });
```

长时间操作可用 `ui.progress(fraction)` 显示已知比例，`fraction` 会被限制在 0–1；`None` 表示无法确定进度的忙碌状态。`ui.spinner()` 用在局部加载指示，不要用它替代进度条和明确状态文字。

### 导航组件

- `ui.tabs(&mut current, &tabs)`：页面级切换，当前值归应用所有。
- `ui.breadcrumb()`：在 `.children(|path| …)` 中用 `.item(文字)`、`.current(文字)` 标记层级；可配 `.icon(…)`。
- `ui.steps(current)`：在 `.children(|steps| …)` 中逐项 `.item(标题)`，并可加 `.description(…)`；`current` 是零基索引。
- `ui.pagination(&mut page, total_pages)`：分页游标归应用所有，可用 `.siblings(2)` 控制省略号两侧的页数。
- `ui.sidebar_label(…)` 与 `ui.sidebar_item(&mut page, id, 标题)`：侧栏分组与导航项；可配 `.icon(…)`。
- `ui.tree(&mut selected)`：树形选择，在 `.children(|tree| …)` 中用 `.item(id, 标题)`，有子项时 `.children(|tree| …)`，需要展开父项时加 `.default_open(true)`，叶子项用 `.show()`。

```rust
ui.breadcrumb().children(|path| {
    path.item("项目").icon(IconName::Folder);
    path.item("FUI");
    path.current("文档");
});
ui.steps(self.step).children(|steps| {
    steps.item("选择模板");
    steps.item("填写信息");
    steps.item("完成");
});
ui.pagination(&mut self.page, 10).siblings(2);
```

侧栏、标签页和步骤条只负责呈现当前选中状态；真正的内容切换由应用根据当前索引决定。禁用不可达的步骤时保留其标题和原因，不要把它从界面中悄悄删掉。

## 浮层、菜单与提示

### 菜单与确认

`ui.dropdown_menu(&触发按钮.response())` 与 `ui.context_menu(&目标.response())` 在点击或右键目标后弹出菜单。菜单项用 `ui.menu_item("文字")`，分隔用 `ui.menu_separator()`，危险动作加 `.danger()`：

```rust
let more = ui.button("更多").outline().response();
ui.dropdown_menu(&more).children(|ui| {
    if ui.menu_item("复制链接").clicked() {
        self.copy_requested = true;
    }
    ui.menu_separator();
    if ui.menu_item("删除").danger().clicked() {
        self.confirm_delete = true;
    }
});
```

破坏性操作先确认；确认对话框只在状态要求时打开。`ui.open_dialog("rename")` 打开具名对话框，`ui.dialog("rename")` 声明内容，关闭时调用 `ui.close_dialog("rename")`。`ui.dialog_dismissed("rename")` 可判断用户是否通过 Escape 或点击遮罩关闭：

```rust
if ui.button("重命名").clicked() {
    ui.open_dialog("rename");
}
ui.dialog("rename").title("重命名项目").children(|ui| {
    ui.field("新名称").children(|ui| {
        ui.text_input(&mut self.name_draft).w_fill();
    });
    ui.row().justify_end().gap(8).children(|ui| {
        if ui.button("取消").clicked() {
            ui.close_dialog("rename");
        }
        if ui.button("保存").primary().clicked() {
            self.save_name_requested = true;
            ui.close_dialog("rename");
        }
    });
});
```

`ui.hover_card(&target.response())` 用于鼠标悬停查看摘要，`ui.popover(&target.response())` 用于指定目标的浮层，`ui.tooltip("说明")` 只提供简短补充，不承载必读信息。`ui.toast("已保存").success()` 适合短暂、无需用户确认的结果；错误如果要求用户处理，应留在页面里的 alert 或字段错误中，而不是只闪一个 toast。

## 自绘与可访问性

内置控件覆盖不了的图形可以用 `ui.canvas(width, height).paint(|paint| …)` 自绘。画笔从当前主题取色；需要交互时用 `paint.response()` 判断悬停、按下，并处理键盘操作，不要只响应鼠标：

```rust
let accent = ui.theme().accent;
ui.canvas(120.0, 8.0).paint(move |paint| {
    paint.rounded(Rect::new(0.0, 0.0, 120.0, 8.0), 4.0, accent);
});
```

自绘不自动获得无障碍语义。用 `.aria_label(…)` 给交互图形可读名称；纯装饰图形不要伪造按钮语义。颜色、图标或位置不能成为唯一的信息通道，选中状态要同时有文字、形状或可访问状态。

交付界面前至少检查：

- 每个输入都有 `ui.field("…")` 或可关联标签；纯图标按钮同时有 `.aria_label(…)` 与 `.tooltip(…)`。
- Tab 顺序能走遍主要操作，Enter、Space、Escape 的方向符合控件预期；焦点可见。
- 禁用与加载是真实交互状态，用户知道为什么不可用以及何时重试。
- 文本溢出、窄窗口、长中文和放大文字后仍能完成主流程；不依赖固定像素宽度裁切文字。
- 错误提示说明原因与修正办法，不只靠红色；成功与失败都不只靠短暂动画表达。

### 怎么选一个组件

| 需求 | 优先选择 |
| --- | --- |
| 执行动作、提交或取消 | `button`；主操作一个，破坏性操作用 `danger` |
| 是/否、立即生效的设置 | `checkbox`、`switch`、`toggle` |
| 少量互斥选项 | `radio_group`、`segmented` |
| 可搜索的长选项列表 | `combobox`、`multi_combobox` |
| 数字、金额、比例 | `number_input`、`slider`、`range_slider` |
| 文本或说明 | `text_input`、`textarea`；用 `field` 加标签与错误 |
| 多行对齐数据 | `table`；长列表用 `list` |
| 页面切换、层级与当前位置 | `tabs`、`sidebar_item`、`breadcrumb`、`steps` |
| 临时结果或需要用户确认 | `toast`；需要处理的信息留在 `alert` 或字段错误 |
| 只有内置控件无法表达的图形 | `canvas` 自绘，同时补齐可访问语义 |

更多完整组合见 `crates/ui/fui/examples/catalog.rs`、`gallery.rs` 与 `theme.rs`；主题和全局设置见[应用开发指南](guide.md)，测试方式见[测试](testing.md)。
