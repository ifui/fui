//! 构建当前帧的无障碍树：按活动层级与可见性筛选记录、挂接父子关系并生成 AccessKit 树更新。

use super::*;

impl Context {
    /// Whether `a` is a link inside text that nothing shows, such as one an ellipsis cuts off.
    /// It is left out: its text stays in the paragraph's, and nobody can act on what is unseen.
    pub(super) fn cut(&self, a: &Access) -> bool {
        a.own_rect && self.rects_of(a.id).is_none()
    }

    /// Returns this frame's accessibility tree as a full AccessKit tree update.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::{App, Context, Offscreen, Theme, Ui};
    ///
    /// struct Form;
    ///
    /// impl App for Form {
    ///     fn ui(&mut self, ui: &mut Ui<'_>) {
    ///         ui.button("Submit");
    ///     }
    /// }
    ///
    /// # fn main() -> Result<(), fui::Error> {
    /// let mut target = Offscreen::new(200.0, 100.0, 1.0)?;
    /// let mut ctx = Context::new(Theme::light());
    /// ctx.frame(&mut target, &mut Form);
    ///
    /// let tree = ctx.accessibility();
    /// assert!(tree.nodes.iter().any(|(_, node)| node.label() == Some("Submit")));
    /// # Ok(())
    /// # }
    /// ```
    pub fn accessibility(&self) -> TreeUpdate {
        let text = |r: &Range<u32>| &self.strings[r.start as usize..r.end as usize];
        let nodes = &self.tree.nodes;
        let floor = self.modal_floor();
        // Find ancestors within the active layer. A modal can be declared inside a background
        // row or accordion item, but its accessibility subtree belongs above that background.
        let mut owner = vec![usize::MAX; nodes.len()];
        for (i, a) in self.access.iter().enumerate() {
            let slot = &mut owner[a.node as usize];
            if *slot == usize::MAX && self.layers[a.node as usize] >= floor {
                *slot = i;
            }
        }
        let parent_of = |i: usize| {
            let mut p = nodes[self.access[i].node as usize].parent;
            while p != NONE {
                let k = owner[p as usize];
                if k != usize::MAX && k != i {
                    return Some(k);
                }
                p = nodes[p as usize].parent;
            }
            None
        };
        let parents: Vec<Option<usize>> = (0..self.access.len()).map(parent_of).collect();
        // Items under a repeated key share ids; adapters reject a tree that lists one twice, so
        // keep the first.
        let mut seen = IdSet::default();
        let hidden: Vec<bool> = self
            .access
            .iter()
            .map(|a| self.layers[a.node as usize] < floor || self.cut(a) || !seen.insert(a.id))
            .collect();
        // Records anywhere inside a widget named by its text are hidden. Parents are recorded after
        // children, so walk each ancestor chain.
        let shown: Vec<bool> = (0..self.access.len())
            .map(|i| {
                if hidden[i] {
                    return false;
                }
                // Skip empty text (such as blank table cells).
                let a = &self.access[i];
                if matches!(a.role, Role::Label | Role::Heading)
                    && text(&a.label).trim().is_empty()
                    && text(&a.value).trim().is_empty()
                {
                    return false;
                }
                // An alert or a badge speaks for its text, but its close button is listed.
                let button = self.access[i].role == Role::Button;
                let mut ancestor = parents[i];
                while let Some(p) = ancestor {
                    let role = self.access[p].role;
                    let listed = button && matches!(role, Role::Alert | Role::Label);
                    if hidden[p] || (speaks_for_children(role) || self.access[p].speaks) && !listed
                    {
                        return false;
                    }
                    ancestor = parents[p];
                }
                true
            })
            .collect();
        let mut children = vec![Vec::new(); self.access.len()];
        let mut top = Vec::new();
        for i in (0..self.access.len()).filter(|&i| shown[i]) {
            let id = node_id(self.access[i].id);
            match parents[i] {
                Some(p) => children[p].push(id),
                None => top.push(id),
            }
        }

        let mut update = Vec::with_capacity(self.access.len() + 1);
        for (i, a) in self.access.iter().enumerate() {
            if !shown[i] {
                continue;
            }
            let mut node = Node::new(a.role);
            let r = self.tree.window_rect(a.node as usize);
            let r = (self.rects_of(a.id).map(|(_, full)| full)).filter(|_| a.own_rect).unwrap_or(r);
            node.set_bounds(Rect {
                x0: f64::from(r.x),
                y0: f64::from(r.y),
                x1: f64::from(r.right()),
                y1: f64::from(r.bottom()),
            });
            if !a.label.is_empty() {
                node.set_label(text(&a.label));
            }
            let editable = matches!(
                a.role,
                Role::TextInput | Role::MultilineTextInput | Role::PasswordInput | Role::SpinButton
            );
            if !a.value.is_empty() || editable {
                node.set_value(text(&a.value));
            }
            if !a.placeholder.is_empty() {
                node.set_placeholder(text(&a.placeholder));
            }
            if !a.description.is_empty() {
                node.set_description(text(&a.description));
            } else if !a.tooltip.is_empty() && text(&a.tooltip) != text(&a.label) {
                node.set_description(text(&a.tooltip));
            }
            if let Some(shortcut) = a.shortcut {
                node.set_keyboard_shortcut(shortcut.to_string());
            }
            if a.invalid {
                node.set_invalid(accesskit::Invalid::True);
            }
            if a.required {
                node.set_required();
            }
            if let Some(on) = a.toggled {
                node.set_toggled(if a.mixed {
                    Toggled::Mixed
                } else {
                    Toggled::from(on)
                });
            }
            if let Some(selected) = a.selected {
                node.set_selected(selected);
            }
            if let Some(current) = a.current {
                node.set_aria_current(current);
            }
            if let Some(expanded) = a.expanded {
                node.set_expanded(expanded);
            }
            if let Some((value, min, max, step)) = a.numeric {
                node.set_numeric_value(value);
                node.set_min_numeric_value(min);
                node.set_max_numeric_value(max);
                if let Some(step) = step {
                    node.set_numeric_value_step(step);
                }
            }
            if a.read_only {
                node.set_read_only();
            }
            if a.modal {
                node.set_modal();
            }
            if let Some(sort) = a.sort {
                node.set_sort_direction(sort);
            }
            if let Some(level) = a.level {
                node.set_level(level);
            }
            if let Some(size) = a.size_of_set {
                node.set_size_of_set(size);
            }
            if let Some(position) = a.position_in_set {
                node.set_position_in_set(position);
            }
            if let Some(live) = a.live {
                node.set_live(live);
            }
            if a.disabled {
                node.set_disabled();
            }
            for action in a.actions() {
                node.add_action(action);
            }
            node.set_children(std::mem::take(&mut children[i]));
            update.push((node_id(a.id), node));
        }
        let mut root = Node::new(Role::Window);
        root.set_transform(Affine::scale(f64::from(self.scale)));
        root.set_children(top);
        update.push((ROOT, root));

        // Adapters reject focus on a record the tree leaves out, such as an input inside a widget
        // described as a button.
        let focus = (self.focus)
            .filter(|id| (0..self.access.len()).any(|i| shown[i] && self.access[i].id == *id));
        TreeUpdate {
            nodes: update,
            tree: Some(TreeInfo {
                root: ROOT,
                toolkit_name: Some("FUI".to_owned()),
                toolkit_version: Some(env!("CARGO_PKG_VERSION").to_owned()),
            }),
            tree_id: TreeId::ROOT,
            focus: focus.map_or(ROOT, node_id),
        }
    }
}
