//! The probe's pages. Each method is an ordinary immediate-mode view function:
//! it reads and edits `Probe` state and appends human-readable event lines.

use fui::{FileDialog, Ui};

use crate::{ANIMATION_SECS, CLIPBOARD_SAMPLE, LIST_ROWS, Probe};

impl Probe {
    pub(super) fn overview(&mut self, ui: &mut Ui<'_>, events: &mut Vec<String>) {
        ui.card().w_fill().children(|ui| {
            ui.heading("测试机信息（启动时读取一次）");
            for (label, value) in &self.report.rows {
                ui.row().w_fill().gap(12).children(|ui| {
                    ui.text(label).muted().w(130);
                    ui.text(value);
                });
            }
        });

        ui.card().w_fill().children(|ui| {
            ui.heading("怎么测");
            ui.text("① 先记下上面的系统、架构、glibc 与构建目标；② 切到“文本输入”测中文输入法；③ 逐页操作按钮、文件拖放、剪贴板与虚拟列表。");
            ui.text("文件对话框选择、取消或不可用（Unavailable）都是诊断结果；发生异常时请截图并写清步骤。").muted();
            ui.text("本探针只在本地显示信息，不发送、不写配置；请勿放入含敏感内容的文件或剪贴板数据。").muted();
        });

        if ui.button("退出探针（关闭窗口）").danger().clicked() {
            events.push("点击了退出探针按钮".into());
            ui.quit();
        }
    }

    pub(super) fn input(&mut self, ui: &mut Ui<'_>, events: &mut Vec<String>) {
        ui.card().w_fill().children(|ui| {
            ui.heading("中文输入与编辑");
            ui.text("请先切换系统的中文输入法（如拼音/FCITX/IBUS），在框内输入、选词并提交。")
                .muted();

            let submitted = ui.field("单行输入（测试中文输入法）").children(|ui| {
                ui.text_input(&mut self.single)
                    .placeholder("请在这里输入：麒麟、统信，没问题")
                    .submitted()
            });
            if submitted {
                self.submissions += 1;
                events.push(format!(
                    "单行输入按 Enter 提交（累计 {} 次）",
                    self.submissions
                ));
            }
            ui.text(format_args!(
                "单行：{} 字符 · {} 字节 · 提交事件 {} 次",
                self.single.chars().count(),
                self.single.len(),
                self.submissions
            ))
            .muted();
            if !self.single.is_empty() {
                ui.text(format_args!("单行当前内容：{}", self.single));
            }

            ui.field("多行输入（测试换行、插入与粘贴）").children(|ui| {
                ui.textarea(&mut self.multi)
                    .placeholder("多行模式：Enter 换行；试试粘贴中文和输入法选词");
            });
            ui.text(format_args!(
                "多行：{} 字符 · {} 字节 · {} 行",
                self.multi.chars().count(),
                self.multi.len(),
                self.multi.lines().count()
            ))
            .muted();
            if !self.multi.is_empty() {
                ui.text(format_args!("多行当前内容：\n{}", self.multi));
            }

            ui.row().gap(8).children(|ui| {
                if ui.button("清空两段输入").clicked() {
                    self.single.clear();
                    self.multi.clear();
                    events.push("清空了两段输入".into());
                }
                ui.text("也可以右键输入框测试复制/粘贴菜单。").muted();
            });
        });

        ui.card().w_fill().children(|ui| {
            ui.heading("键盘路径");
            ui.text("点击输入框后：输入中文 → 数字选词/空格上屏 → Enter 提交；Tab 应移动焦点；Ctrl+A/C/V 应作用于文本。");
            ui.text("若光标、预编辑文本或候选窗口位置异常，请记录输入法名称与版本。").muted();
        });
    }

    pub(super) fn controls(&mut self, ui: &mut Ui<'_>, events: &mut Vec<String>, now: f64) {
        ui.card().w_fill().children(|ui| {
            ui.heading("鼠标、键盘与主题");
            ui.row().gap(8).w_fill().children(|ui| {
                if ui.button(format_args!("点击计数：{}", self.clicks)).primary().clicked() {
                    self.clicks += 1;
                    events.push(format!("主按钮点击，计数变为 {}", self.clicks));
                }
                if ui.button("普通按钮").clicked() {
                    events.push("普通按钮点击".into());
                }
                if ui.button("危险样式按钮（只记事件）").danger().clicked() {
                    events.push("危险样式按钮点击（不会删除任何东西）".into());
                }
            });

            if ui.checkbox(&mut self.checked, "复选框（点击勾选）").changed() {
                events.push(format!(
                    "复选框：{}",
                    if self.checked {
                        "已勾选"
                    } else {
                        "已取消"
                    }
                ));
            }
            if ui.switch(&mut self.enabled, "开关（键盘空格也可操作）").changed() {
                events.push(format!("开关：{}", if self.enabled { "开" } else { "关" }));
            }
            ui.row().w_fill().gap(12).children(|ui| {
                let _ = ui.slider(&mut self.volume, 0.0..=100.0).step(1.0);
                ui.text(format_args!("滑块值：{:.0}", self.volume)).muted();
            });
            ui.text("顶部的“页面”和“外观”是下拉选择；切换外观应即时更新主题。").muted();
        });

        ui.card().w_fill().children(|ui| {
            ui.heading("进度动画与空闲重绘");
            ui.progress(self.progress);
            ui.row().gap(10).children(|ui| {
                ui.text(format_args!("{:.0}%", self.progress * 100.0));
                let phase = if self.animation_started.is_some() {
                    "动画进行中"
                } else if self.animation_done {
                    "已完成，停止请求重绘"
                } else {
                    "未开始"
                };
                ui.text(phase).muted();
            });
            if ui.button("开始进度动画（约 4 秒）").clicked() {
                self.animation_started = Some(now);
                self.animation_done = false;
                self.progress = 0.0;
                events.push("进度动画开始".into());
            }
            if self.animation_done {
                ui.text(format_args!(
                    "动画在约 {ANIMATION_SECS:.0} 秒后到达 100%；此时空闲不应继续高占用重绘。"
                ))
                .muted();
            } else {
                ui.text("开始后计时约 4 秒；动画期间约 60 帧/秒，结束后不再主动请求重绘。")
                    .muted();
            }
        });
    }

    pub(super) fn files(&mut self, ui: &mut Ui<'_>, events: &mut Vec<String>) {
        ui.card().w_fill().children(|ui| {
            ui.heading("剪贴板");
            ui.row().gap(8).children(|ui| {
                if ui.button("复制测试文本").clicked() {
                    ui.copy_text(CLIPBOARD_SAMPLE);
                    self.clipboard_status =
                        "已安排复制测试文本；可打开文本编辑器粘贴验证，或稍后点“读取剪贴板”。".into();
                    events.push("剪贴板：已请求复制测试文本".into());
                }
                if ui.button("读取剪贴板").clicked() {
                    match ui.clipboard_text() {
                        Some(text) => {
                            let count = text.chars().count();
                            self.clipboard_status = format!(
                                "读取成功：{count} 字符 / {} 字节 · 摘要：{}",
                                text.len(),
                                clip_preview(&text)
                            );
                            events.push(format!("剪贴板：读取成功（{count} 字符）"));
                        }
                        None => {
                            self.clipboard_status = "读取失败、剪贴板为空，或当前系统不支持。".into();
                            events.push("剪贴板：读取失败或为空".into());
                        }
                    }
                }
            });
            ui.text(&self.clipboard_status).muted();
            ui.text("为减少隐私暴露，最近事件只记字符数，不记剪贴板原文；这里的摘要最多显示 24 个字符。")
                .muted();
            ui.text(format_args!("测试样本：{CLIPBOARD_SAMPLE}")).muted();
        });

        ui.card().w_fill().children(|ui| {
            ui.heading("文件对话框");
            ui.row().gap(8).children(|ui| {
                if ui.button("打开文件…").clicked() {
                    ui.show_file_dialog(
                        "open",
                        FileDialog::open_file().title("FUI 探针：选择任意文件"),
                    );
                    self.file_dialog_status = "已请求打开文件对话框，等待系统返回…".into();
                    events.push("文件对话框：已请求打开".into());
                }
            });
            ui.text(&self.file_dialog_status);
            for path in self.dialog_paths.iter().take(8) {
                ui.text(format_args!("· {}", path.display())).muted();
            }
            if self.dialog_paths.len() > 8 {
                ui.text(format_args!(
                    "…另有 {} 个文件未展开",
                    self.dialog_paths.len() - 8
                ))
                .muted();
            }
            ui.text("Linux 上无 portal 时可能显示 Unavailable；这属于兼容性诊断结果。")
                .muted();
        });

        ui.card().w_fill().children(|ui| {
            ui.heading("拖放文件到窗口");
            if ui.files_hovering() {
                ui.badge("正在悬停文件…松开即可测试拖放").primary();
            }
            if self.dropped.is_empty() {
                ui.text("尚未拖入文件。从文件管理器拖 1～3 个文件到本窗口任意位置。").muted();
            } else {
                ui.text(format_args!("已接受拖入：{} 个文件", self.dropped.len()));
                for path in self.dropped.iter().take(12) {
                    ui.text(format_args!("· {}", path.display()));
                }
                if self.dropped.len() > 12 {
                    ui.text(format_args!(
                        "…另有 {} 个文件未展开",
                        self.dropped.len() - 12
                    ))
                    .muted();
                }
            }
            ui.text("拖放区域覆盖整个窗口；成功后会切到此页并列出路径。路径不会写盘或上传。")
                .muted();
        });
    }

    pub(super) fn stress(&mut self, ui: &mut Ui<'_>, events: &mut Vec<String>) {
        ui.card().w_fill().children(|ui| {
            ui.heading(format_args!("虚拟列表：{LIST_ROWS} 行"));
            ui.text("请滚动列表、点击行内按钮选行，再测试上下键/PageUp/PageDown 与窗口缩放。")
                .muted();
            let selected = self.list_selected;
            let mut clicked = None;
            ui.list(LIST_ROWS).row_height(30).h(340).bordered().show(|ui, row| {
                ui.row().fill().px(10).gap(12).children(|ui| {
                    ui.text(format_args!("{:>5}", row + 1)).muted().w(58);
                    ui.text(format_args!("第 {} 行：只有可见的行才布局和绘制", row + 1));
                    let button = if selected == Some(row) {
                        "已选中"
                    } else {
                        "选我"
                    };
                    if ui.button(button).small().clicked() {
                        clicked = Some(row);
                    }
                });
            });
            match selected {
                Some(row) => ui.text(format_args!("当前选中：第 {} 行", row + 1)),
                None => ui.text("尚未选行。").muted(),
            };
            if let Some(row) = clicked {
                self.list_selected = Some(row);
                events.push(format!("虚拟列表：选中第 {} 行", row + 1));
            }
        });
    }
}

fn clip_preview(text: &str) -> String {
    let mut preview = String::new();
    for character in text.chars().filter(|character| !character.is_control()).take(24) {
        preview.push(character);
    }
    if preview.is_empty() {
        return "（无可显示字符）".into();
    }
    if text.chars().count() > 24 {
        preview.push('…');
    }
    preview
}
