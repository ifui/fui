//! 帧耗时追踪与焦点检查：记录帧阶段耗时、导出 JSON 轨迹并保存焦点变化历史。

use super::*;

/// 帧耗时与焦点检查的可选状态；关闭对应检查时清空已记录的数据。
pub(super) struct Inspector {
    /// 是否在统计并保留各阶段耗时。
    pub(super) timing: bool,
    /// 最近保留的帧耗时，最旧在前。
    pub(super) timings: Vec<FrameTiming>,
    /// 是否在描述焦点控件并记录焦点变化。
    pub(super) inspect: bool,
    /// 最近的焦点变化，最旧在前。
    pub(super) focus_log: Vec<FocusChange>,
    /// 上次记录的焦点控件。
    pub(super) focused_seen: Option<Id>,
    /// 上次焦点如何移动。
    pub(super) focus_via: FocusVia,
    /// 上一帧是否绘制了焦点检查信息。
    pub(super) inspected: bool,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            timing: false,
            timings: Vec::new(),
            inspect: false,
            focus_log: Vec::new(),
            focused_seen: None,
            focus_via: FocusVia::Other,
            inspected: false,
        }
    }
}

impl Context {
    /// Starts or stops timing frames, keeping the last 120 of them for
    /// [`frame_times`](Self::frame_times) and [`frame_trace`](Self::frame_trace). Off by default,
    /// and turning it off forgets the frames kept so far.
    ///
    /// The clock is read only while frames are timed, so timing starts with the next frame: the
    /// one this is called in has already begun.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut ctx = fui::Context::new(fui::Theme::light());
    /// ctx.profile_frames(true);
    /// assert!(ctx.frame_times().is_empty());
    /// ```
    pub fn profile_frames(&mut self, on: bool) {
        self.inspector.timing = on;
        if !on {
            self.inspector.timings.clear();
        }
    }

    /// The frames timed since [`profile_frames`](Self::profile_frames) turned it on, oldest
    /// first.
    ///
    /// # Examples
    ///
    /// ```
    /// let ctx = fui::Context::new(fui::Theme::light());
    /// assert!(ctx.frame_times().is_empty());
    /// ```
    pub fn frame_times(&self) -> &[FrameTiming] {
        &self.inspector.timings
    }

    /// The frames timed since [`profile_frames`](Self::profile_frames) turned it on, as JSON for a
    /// profiler: `{"frames":[{"input":0.012,"layout":0.345,"paint":0.210,"total":0.601}]}`, each
    /// phase in milliseconds, oldest first.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Counter(u32);
    /// # impl fui::App for Counter {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.profile_frames(true);
    /// #         ui.text(format_args!("{}", self.0));
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Counter(0);
    /// # ctx.frame(&mut target, &mut app);
    /// # ctx.frame(&mut target, &mut app);
    /// let trace = ctx.frame_trace();
    /// assert!(trace.starts_with("{\"frames\":[{\"input\":"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn frame_trace(&self) -> String {
        use std::fmt::Write;

        let ms = |time: Duration| time.as_secs_f64() * 1000.0;
        let mut trace = String::with_capacity(self.inspector.timings.len() * 64 + 16);
        trace.push_str("{\"frames\":[");
        for (i, time) in self.inspector.timings.iter().enumerate() {
            if i > 0 {
                trace.push(',');
            }
            let _ = write!(
                trace,
                "{{\"input\":{:.3},\"layout\":{:.3},\"paint\":{:.3},\"total\":{:.3}}}",
                ms(time.input),
                ms(time.layout),
                ms(time.paint),
                ms(time.total)
            );
        }
        trace.push_str("]}");
        trace
    }

    /// Outlines the focused widget with its id, role and bounds, and keeps the focus changes for
    /// [`focus_history`](Self::focus_history). Off by default, and turning it off forgets the
    /// history kept so far. While it is on, the whole frame is redrawn each time it is drawn, so
    /// that the outline leaves nothing behind.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut ctx = fui::Context::new(fui::Theme::light());
    /// ctx.inspect_focus(true);
    /// assert!(ctx.focus_history().is_empty());
    /// ```
    pub fn inspect_focus(&mut self, on: bool) {
        self.inspector.inspect = on;
        if !on {
            self.inspector.focus_log.clear();
            self.inspector.focused_seen = None;
        }
    }

    /// The focus changes since [`inspect_focus`](Self::inspect_focus) turned it on, oldest first,
    /// up to 32, each with the widget focused and what moved it there.
    ///
    /// # Examples
    ///
    /// ```
    /// let ctx = fui::Context::new(fui::Theme::light());
    /// assert!(ctx.focus_history().is_empty());
    /// ```
    pub fn focus_history(&self) -> &[FocusChange] {
        &self.inspector.focus_log
    }
}
