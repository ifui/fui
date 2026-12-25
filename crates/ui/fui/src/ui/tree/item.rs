//! 树节点的声明与放置：`TreeItem` 的图标/默认展开选项、`show`/`children` 入口，以及缩进引导线、展开箭头、选择高亮和可访问性描述。

use super::*;

impl<'a, T: PartialEq + Hash> TreeItem<'_, '_, 'a, T> {
    /// An icon before the label.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut selected).children(|tree| {
    ///     tree.item(1, "photo.png").icon(IconName::Image).show();
    /// });
    /// # });
    /// ```
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Starts expanded when first shown.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut selected).children(|tree| {
    ///     tree.item(1, "Favorites").default_open(true).children(|tree| {
    ///         tree.item(2, "Desktop").show();
    ///     });
    /// });
    /// # });
    /// ```
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Places an item without children.
    ///
    /// [`changed`](Response::changed) reports selection, [`submitted`](Response::submitted) double
    /// click or Enter, [`secondary_clicked`](Response::secondary_clicked) a context menu.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut selected).children(|tree| {
    ///     if tree.item(1, "notes.txt").show().changed() {
    ///         // Show a preview of the selected file.
    ///     }
    /// });
    /// # });
    /// ```
    pub fn show(self) -> Response {
        self.place(None::<fn(&mut TreeUi<'_, 'a, T>)>)
    }

    /// Places an item whose children `f` declares while expanded. Responds as [`show`](Self::show).
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut selected = None;
    /// # let folders = [("Music", 3), ("Video", 2)];
    /// # fui::doctest::show(move |ui| {
    /// // Items are told apart by (folder, track); a folder itself has no track.
    /// ui.tree(&mut selected).children(|tree| {
    ///     for (f, (name, count)) in folders.into_iter().enumerate() {
    ///         tree.item((f, None), name).children(|tree| {
    ///             for t in 0..count {
    ///                 tree.item((f, Some(t)), format_args!("Track {}", t + 1)).show();
    ///             }
    ///         });
    ///     }
    /// });
    /// # });
    /// ```
    pub fn children(self, f: impl FnOnce(&mut TreeUi<'_, 'a, T>)) -> Response {
        self.place(Some(f))
    }

    fn place(self, children: Option<impl FnOnce(&mut TreeUi<'_, 'a, T>)>) -> Response {
        let TreeItem {
            tree,
            value,
            label,
            icon,
            default_open,
        } = self;
        let branch = children.is_some();
        let first = std::mem::replace(&mut tree.first, false);
        let ui = &mut *tree.ui;
        let t = ui.ctx.theme;
        let id = ui.parent.with(("tree-item", &value));
        ui.ctx.check_key(id);
        let frame = ui.ctx.frames;
        let mut open = branch
            && match &mut tree.expanded {
                Some(expanded) => {
                    // A click or an arrow since the last pass.
                    if let Some((asked, _)) = ui.ctx.toggles.remove(&id) {
                        match asked {
                            true => expanded.insert(&value),
                            false => expanded.remove(&value),
                        };
                    }
                    expanded.contains(&value)
                }
                None => match ui.ctx.toggles.get_mut(&id) {
                    Some(entry) => {
                        entry.1 = frame;
                        entry.0
                    }
                    None => {
                        ui.ctx.toggles.insert(id, (default_open, frame));
                        if let Some(outer) = tree.parent {
                            ui.ctx.inside.insert(id, outer);
                        }
                        default_open
                    }
                },
            };
        let disabled = ui.disabled;
        let mut response = ui.respond(id);
        let (focused, ring) = ui.take_focus(id, KeySet::ACTIVATE);
        let keys = ui.ctx.input.widget_keys();
        let (space, enter) = (
            focused && keys.contains(&Key::Space),
            focused && keys.contains(&Key::Enter),
        );
        let mods = ui.ctx.input.command || ui.ctx.input.shift;
        let multi = tree.selection.is_some();
        // Rows far from view are only counted, except the ones focus is on or moves to.
        let near = tree.y + t.row_height > tree.window.0 && tree.y < tree.window.1;
        let selected = if let Some(sel) = &mut tree.selection {
            match tree.op {
                TreeOp::None => {
                    // Far from view, only until the first selected row, for the Tab stop.
                    let look = near || !tree.found_selected || focused || tree.focus == Some(id);
                    let on = look && sel.contains(&value);
                    tree.found_selected |= on;
                    on
                }
                TreeOp::Only(target) => {
                    let prev = sel.contains(&value);
                    let on = !disabled && !tree.closing && id == target;
                    if on {
                        sel.insert(&value);
                        tree.chosen += 1;
                        *tree.selected = Some(value);
                    } else if prev {
                        sel.remove(&value);
                    }
                    response.changed = on != prev;
                    on
                }
                TreeOp::Toggle(target) => {
                    if !disabled && !tree.closing && id == target {
                        let on = if sel.remove(&value) {
                            false
                        } else {
                            sel.insert(&value);
                            true
                        };
                        *tree.selected = Some(value);
                        response.changed = true;
                        on
                    } else {
                        sel.contains(&value)
                    }
                }
                TreeOp::Range { ends, lead } => {
                    let prev = sel.contains(&value);
                    // Rows come in display order: the range runs from the end met first to the
                    // other.
                    let end = !tree.closing && (id == ends.0 || id == ends.1);
                    let in_range = !disabled && !tree.closing && (tree.between || end);
                    if end {
                        tree.between = !tree.between && ends.0 != ends.1;
                    }
                    if in_range {
                        sel.insert(&value);
                        tree.chosen += 1;
                        if id == lead {
                            *tree.selected = Some(value);
                        } else {
                            tree.kept.push(value);
                        }
                    } else if prev {
                        sel.remove(&value);
                    }
                    response.changed = in_range != prev;
                    in_range
                }
                TreeOp::All => {
                    if !disabled && !tree.closing {
                        let added = sel.insert(&value);
                        response.changed = added;
                        true
                    } else {
                        sel.contains(&value)
                    }
                }
            }
        } else {
            let mut on = tree.selected.as_ref() == Some(&value);
            let chosen = response.clicked || space || (tree.focus == Some(id) && !disabled);
            if chosen && !on {
                *tree.selected = Some(value);
                (on, response.changed) = (true, true);
            }
            on
        };
        let activated = (response.double_clicked() && !(multi && mods)) || enter;
        response.submitted = activated;
        let mut toggle = branch && activated;
        let turn = match branch {
            true => ui.ctx.animate_slower(id, 1, f32::from(open), REVEAL),
            false => 0.0,
        };
        // The tree's one Tab stop is the focused item, the first selected item, or the first item
        // without a selection.
        let tab_stop = if tree.closing {
            false
        } else if focused {
            tree.tab_stop_placed = true;
            true
        } else if multi {
            let pick = !tree.focused
                && !tree.tab_stop_placed
                && (selected || (first && !tree.has_selected));
            if pick {
                tree.tab_stop_placed = true;
            }
            pick
        } else {
            selected || (first && !tree.has_selected)
        };
        tree.y += t.row_height;
        if !(near || tab_stop || tree.focus == Some(id) || tree.ui.ctx.wants_focus(id)) {
            tree.skipped += t.row_height;
        } else {
            tree.flush();
            let ui = &mut *tree.ui;
            let hover = (ui.ctx).animate(id, 0, if response.hovered { 1.0 } else { 0.0 });
            // The selected row is tinted with the accent while the tree has the keyboard, and
            // half as much while it does not; the pointer shows the plain fill of a row.
            let on = ui.ctx.animate(id, 2, f32::from(selected));
            let held = ui.ctx.animate(id, 3, f32::from(tree.focused));
            let tint = t.accent.alpha(0.08 + 0.08 * held);
            let fill = t.muted.alpha(hover).mix(tint, on);
            // The fill stops a pixel short above and below, so that rows read apart; the guides
            // run the whole height, and join from row to row.
            let style = Style::stack().w_fill().h(t.row_height).dimmed(&t, disabled);
            let node = ui.open(style, Content::Box);
            if !disabled {
                ui.ctx.widgets.push((id, node));
                ui.focus_item(id, node, tab_stop);
            }
            let pill = Style::default()
                .w_fill()
                .h(t.row_height - 2.0)
                .offset(0, 1)
                .rounded(t.radius_sm)
                .bg(fill)
                .focus_ring(&t, ring);
            ui.leaf(pill, (0.0, 0.0), Content::Box);
            ui.open(Style::row().w_fill().h_fill().pl(PAD).pr(PAD), Content::Box);
            ui.nested(id, |ui| {
                // A line down from each open ancestor's arrow.
                for _ in 0..tree.depth {
                    let guide =
                        Style::row().w(INDENT).self_stretch().items_stretch().pl(ARROW / 2.0);
                    ui.open(guide, Content::Box);
                    ui.leaf(
                        Style::default().w(1).bg(t.border),
                        (0.0, 0.0),
                        Content::Rule,
                    );
                    ui.ctx.tree.close();
                }
                if branch {
                    toggle |= ui.tree_arrow(turn).clicked;
                } else {
                    ui.leaf(Style::default().w(ARROW), (0.0, 0.0), Content::Box);
                }
                if let Some(icon) = icon {
                    ui.icon_slot(&icon, t.font_size + 2.0, t.muted_foreground);
                    ui.leaf(Style::default().w(6), (0.0, 0.0), Content::Box);
                }
                ui.text_from(label.clone()).truncate();
            });
            ui.ctx.tree.close();
            ui.ctx.tree.close();
            let access = ui.describe(id, node, accesskit::Role::TreeItem);
            access.label = label;
            access.selected = Some(selected);
            access.level = Some(tree.depth);
            access.disabled = disabled;
        }
        let ui = &mut *tree.ui;
        if toggle {
            open = !open;
            ui.ctx.toggles.insert(id, (open, frame));
            // Taken into the app's set by the next pass.
            ui.ctx.relayout |= tree.expanded.is_some();
        }
        if let Some(access) = (ui.ctx.access.last_mut()).filter(|a| a.id == id) {
            access.expanded = branch.then_some(open);
        }
        let line = TreeLine {
            tree: tree.tree,
            item: id,
            parent: tree.parent,
            branch,
            open,
            selected,
        };
        if !tree.closing {
            ui.ctx.tree_lines.push(line);
        }
        // The children are declared while open, and until they have closed. On the way they
        // are clipped to last frame's height times the progress, so the rows below slide.
        if let Some(f) = children.filter(|_| open || turn > 0.0) {
            tree.flush();
            let body = Style::column().w_fill();
            let body_id = id.with("children");
            // A moving body shows its last height times the progress, as `begin_reveal` clips.
            let shown = tree.ui.ctx.local_rect_of(body_id).map_or(0.0, |r| r.h) * turn;
            let moving = tree.ui.begin_reveal(body_id, turn, body);
            let start = tree.y;
            let outer = (
                tree.parent.replace(id),
                tree.depth,
                tree.closing,
                tree.window,
            );
            tree.depth += 1;
            tree.closing |= !open;
            if moving {
                tree.window.1 = tree.window.1.min(start + shown);
            }
            let saved = (tree.ui.parent, tree.ui.counts);
            (tree.ui.parent, tree.ui.counts) = (id, [0; crate::ui::KINDS]);
            f(tree);
            tree.flush();
            (tree.ui.parent, tree.ui.counts) = saved;
            (tree.parent, tree.depth, tree.closing, tree.window) = outer;
            if moving {
                tree.y = start + shown;
            }
            tree.ui.end_reveal(moving);
        }
        response
    }
}

impl Ui<'_> {
    /// The arrow of a folder: a small one, pointing right at `turn` 0 and down at 1.
    fn tree_arrow(&mut self, turn: f32) -> Response {
        self.canvas(ARROW, ARROW).paint(|p| {
            let (sin, cos) = (turn * std::f32::consts::FRAC_PI_2).sin_cos();
            let c = ARROW / 2.0;
            let at = |x: f32, y: f32| (c + x * cos - y * sin, c + x * sin + y * cos);
            let color = p.theme().muted_foreground.alpha(0.7);
            p.line(at(-1.5, -3.0), at(1.5, 0.0), 1.25, color);
            p.line(at(1.5, 0.0), at(-1.5, 3.0), 1.25, color);
        })
    }
}
