//! 处理辅助技术发来的请求：目标校验、应用点击/聚焦/设值/步进动作、辅助焦点结算与控件角色查询。

use super::*;

impl Context {
    fn access_target(&self, id: Id, action: Action) -> Option<&Access> {
        let floor = self.modal_floor();
        self.access
            .iter()
            .find(|a| a.id == id && self.layers[a.node as usize] >= floor && !self.cut(a))
            .filter(|a| a.actions().any(|supported| supported == action))
    }

    /// Resolves assistive focus after the current layout has established availability and scope.
    pub(crate) fn apply_assistive_focus(&mut self) -> Option<Id> {
        let id = self.assistive_focus.take()?;
        self.access_target(id, Action::Focus)?;
        self.request_focus(id, true);
        // Like an explicit app request, validated assistive focus wins over dialog entry defaults.
        self.entry_focus = None;
        // An already focused target may have been scrolled away or focused by pointer.
        self.settle |= !self.focus_visible;
        self.focus_visible = true;
        self.reveal_focus = true;
        Some(id)
    }

    /// Performs an action requested by assistive technology and returns whether it is supported.
    ///
    /// Supports click, focus, setting input text and stepping a slider, applied next frame in the
    /// order they arrived, each to its own target.
    ///
    /// # Examples
    ///
    /// ```
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Hello");
    /// #     }
    /// # }
    /// # fn main() -> Result<(), fui::Error> {
    /// # let mut target = fui::Offscreen::new(200.0, 100.0, 1.0)?;
    /// # let mut ctx = fui::Context::new(fui::Theme::light());
    /// # let mut app = Hello;
    /// # ctx.frame(&mut target, &mut app);
    /// use fui::accesskit::{Action, ActionRequest, Role, TreeId};
    ///
    /// let tree = ctx.accessibility();
    /// let (button, _) = tree.nodes.iter().find(|(_, node)| node.role() == Role::Button).unwrap();
    /// let request = ActionRequest {
    ///     action: Action::Click,
    ///     target_tree: TreeId::ROOT,
    ///     target_node: *button,
    ///     data: None,
    /// };
    /// assert!(ctx.accessibility_action(request));
    /// ctx.frame(&mut target, &mut app);
    /// # Ok(())
    /// # }
    /// ```
    pub fn accessibility_action(&mut self, request: ActionRequest) -> bool {
        let Some(target) = self.access_target(Id(request.target_node.0), request.action) else {
            return false;
        };
        let id = target.id;
        let pending = match request.action {
            Action::Click => AccessRequest::Click,
            Action::Focus => AccessRequest::Focus,
            Action::SetValue => {
                let value = match request.data {
                    Some(ActionData::Value(text)) => text.into(),
                    Some(ActionData::NumericValue(n))
                        if target.role == Role::SpinButton && n.is_finite() =>
                    {
                        // A shortest decimal can name a different integer above 2^53.
                        if n.fract() == 0.0 {
                            format!("{n:.0}")
                        } else {
                            n.to_string()
                        }
                    }
                    _ => return false,
                };
                AccessRequest::SetValue(value)
            }
            // Sliders and number inputs step with Up and Down; Left and Right move the caret.
            Action::Increment => AccessRequest::Step(Key::Up),
            Action::Decrement => AccessRequest::Step(Key::Down),
            _ => return false,
        };
        self.access_requests.push_back((id, pending));
        true
    }

    /// Applies the oldest request from assistive technology whose target is still shown above any
    /// modal, unless this pass has typed input or a pointer click, which go first. Returns whether
    /// one was applied.
    pub(crate) fn apply_access_request(&mut self) -> bool {
        if !self.input.widget_keys().is_empty()
            || !self.input.widget_text().is_empty()
            || self.input.widget_pasted()
            || self.clicked.is_some()
        {
            return false;
        }
        // An earlier request may have opened a modal or removed the target.
        let (id, request) = loop {
            let Some((id, request)) = self.access_requests.pop_front() else {
                return false;
            };
            if self.access_target(id, request.action()).is_some() {
                break (id, request);
            }
        };
        match request {
            AccessRequest::Click => {
                // A single click, whatever the pointer counted last.
                (self.clicked, self.clicks) = (Some(id), 1);
            }
            AccessRequest::Focus => self.assistive_focus = Some(id),
            AccessRequest::SetValue(text) => self.access_value = Some((id, text)),
            AccessRequest::Step(key) => {
                self.focus = Some(id);
                self.input.keys.push(key);
            }
        }
        true
    }

    /// The role of the record that describes widget `id`, itself or through the widget whose
    /// part it is, if one does.
    pub(crate) fn role_of(&self, id: Id) -> Option<Role> {
        let role = |id| self.access.iter().find(|access| access.is_of(id)).map(|a| a.role);
        role(id).or_else(|| {
            let whole = (self.parts.iter().chain(&self.parts_before))
                .find(|&&(_, part)| part == id)
                .map(|&(whole, _)| whole)?;
            role(whole)
        })
    }
}

/// An action from assistive technology waiting for its pass.
pub(crate) enum AccessRequest {
    Click,
    Focus,
    SetValue(String),
    /// A key the target steps with.
    Step(Key),
}

impl AccessRequest {
    fn action(&self) -> Action {
        match self {
            Self::Click => Action::Click,
            Self::Focus => Action::Focus,
            Self::SetValue(_) => Action::SetValue,
            Self::Step(Key::Up) => Action::Increment,
            Self::Step(_) => Action::Decrement,
        }
    }
}
