//! 树控件的声明入口与键盘/多选导航：`Ui::tree`、`Tree` 的声明和放置、`Tree::selection`/`expanded`，以及按上一帧行记录处理方向键、Shift 与 Command 选择。

use super::*;

impl<'a> Ui<'a> {
    /// A hierarchical list of expandable items, with the selection bound to `selected`.
    ///
    /// [`Tree::children`] declares top-level [`TreeUi::item`]s. Values identify items, preserving
    /// expansion across insertion, removal and reordering. Every item is declared, but only the
    /// rows near the visible part of the tree are built and drawn.
    ///
    /// A click selects; the arrow or a double click toggles. The tree is one Tab stop. Focused, Up
    /// and Down select, Right expands or enters the first child, Left collapses or goes to the
    /// parent, Home and End go to the ends, and Enter activates. Chain [`Tree::selection`] to allow
    /// selecting several items with Command/Control-click, Shift-click, Shift + arrows and
    /// Command/Control + A.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::IconName;
    /// # let mut selected = Some(2);
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut selected).children(|tree| {
    ///     tree.item(1, "Inbox").icon(IconName::Mail).show();
    ///     tree.item(2, "Projects").default_open(true).children(|tree| {
    ///         tree.item(3, "FUI").show();
    ///         tree.item(4, "Website").show();
    ///     });
    /// });
    /// # });
    /// ```
    pub fn tree<'u, T: PartialEq + Hash>(
        &'u mut self,
        selected: &'u mut Option<T>,
    ) -> Tree<'u, 'a, T> {
        Tree {
            ui: self,
            selected,
            selection: None,
            expanded: None,
        }
    }
}

impl<'u, 'a, T: Ord + Clone + Hash> Tree<'u, 'a, T> {
    /// Allows selecting several items, bound to `items`.
    ///
    /// Click selects one item, Command-click (Control outside macOS) toggles it and Shift-click
    /// selects the visible items from the last non-Shift anchor. Focused Up, Down, Home and End
    /// move, or with Shift extend, the selection; Command + A selects all visible items.
    /// `selected` holds the last chosen item. A secondary click inside the selection keeps it for
    /// a context menu, and one outside selects only that item.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::collections::BTreeSet;
    /// # use fui::IconName;
    /// # let mut last = None;
    /// # let mut picked = BTreeSet::new();
    /// # fui::doctest::show(move |ui| {
    /// ui.tree(&mut last).selection(&mut picked).children(|tree| {
    ///     tree.item("src", "src").icon(IconName::Folder).default_open(true).children(|tree| {
    ///         tree.item("src/main.rs", "main.rs").icon(IconName::File).show();
    ///         tree.item("src/lib.rs", "lib.rs").icon(IconName::File).show();
    ///     });
    /// });
    /// ui.text(format_args!("{} selected", picked.len()));
    /// # });
    /// ```
    pub fn selection(mut self, items: &'u mut BTreeSet<T>) -> Self {
        self.selection = Some(items);
        self
    }

    /// Keeps which branches are expanded in `items`, by their values: the user's clicks and
    /// arrows change it, and so can the app, as to show a file in a tree of folders or to
    /// collapse them all. [`TreeItem::default_open`] is then without effect.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::collections::BTreeSet;
    /// # let mut selected = None;
    /// # let mut open = BTreeSet::new();
    /// # fui::doctest::show(move |ui| {
    /// if ui.button("Show main.rs").clicked() {
    ///     open.insert("src");
    ///     selected = Some("src/main.rs");
    /// }
    /// ui.tree(&mut selected).expanded(&mut open).children(|tree| {
    ///     tree.item("src", "src").children(|tree| {
    ///         tree.item("src/main.rs", "main.rs").show();
    ///     });
    /// });
    /// # });
    /// ```
    pub fn expanded(mut self, items: &'u mut BTreeSet<T>) -> Self {
        self.expanded = Some(items);
        self
    }
}

impl<'a, T: PartialEq + Hash> Tree<'_, 'a, T> {
    /// Places the tree; `f` declares its top-level items.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut selected = None;
    /// # fui::doctest::show(move |ui| {
    /// ui.scroll().h(200).children(|ui| {
    ///     ui.tree(&mut selected).children(|tree| {
    ///         for i in 0..20 {
    ///             tree.item(i, format_args!("Item {i}")).show();
    ///         }
    ///     });
    /// });
    /// # });
    /// ```
    pub fn children(self, f: impl FnOnce(&mut TreeUi<'_, 'a, T>)) {
        let Tree {
            ui,
            selected,
            selection,
            expanded,
        } = self;
        let id = ui.next_id(crate::ui::Kind::Container);
        let multi = selection.is_some();
        let nav = ui.tree_navigation(id, multi);
        let has_selected = (ui.ctx.last_tree_lines.iter()).any(|l| l.tree == id && l.selected);
        // The keyboard is in the tree: focus is on one of its rows.
        let focus_now = ui.ctx.focus;
        let focused =
            (ui.ctx.last_tree_lines.iter()).any(|l| l.tree == id && Some(l.item) == focus_now);
        let op = match selection {
            Some(_) => ui.plan_tree_selection(id, &nav, focus_now),
            None => TreeOp::None,
        };
        let node = ui.open(Style::column().w_fill(), Content::Box);
        ui.describe(id, node, accesskit::Role::Tree);
        let window = ui.cull_window(id);
        ui.nested(id, |ui| {
            let mut tree = TreeUi {
                ui,
                selected,
                selection: selection.map(|s| s as &mut dyn Selected<T>),
                expanded: expanded.map(|s| s as &mut dyn Selected<T>),
                op,
                between: false,
                tree: id,
                parent: None,
                depth: 0,
                focus: nav.focus,
                has_selected,
                focused,
                tab_stop_placed: false,
                found_selected: false,
                chosen: 0,
                kept: Vec::new(),
                first: true,
                closing: false,
                y: 0.0,
                window,
                skipped: 0.0,
            };
            f(&mut tree);
            tree.flush();
            tree.keep_only_chosen();
        });
        ui.ctx.tree.close();
        ui.ctx.culled.push((id, node, window.0, window.1));
    }
}

impl Ui<'_> {
    /// Handles navigation keys using last pass's rows.
    fn tree_navigation(&mut self, tree: Id, multi: bool) -> TreeNav {
        let empty = TreeNav {
            focus: None,
            start: None,
            target: None,
            range_move: false,
            select_all: false,
        };
        let ctx = &mut *self.ctx;
        let Some(start) =
            (ctx.last_tree_lines.iter()).position(|l| l.tree == tree && Some(l.item) == ctx.focus)
        else {
            return empty;
        };
        ctx.claim_keys(if multi {
            MULTI_NAVIGATION_KEYS
        } else {
            NAVIGATION_KEYS
        });
        let lines = &ctx.last_tree_lines;
        // Last pass declared exactly the visible rows, in display order.
        let ours = |i: &usize| lines[*i].tree == tree;
        let mut at = start;
        let (mut focus, mut moved, mut range_move, mut select_all, mut toggle) =
            (None, None, false, false, None);
        for &key in ctx.input.widget_keys() {
            if multi && key == Key::SelectAll {
                select_all = true;
                continue;
            }
            let line = lines[at];
            let next = || (at + 1..lines.len()).find(ours);
            let (target, is_range) = match key {
                Key::Down => (next(), true),
                Key::Up => ((0..at).rev().find(ours), true),
                Key::Home => ((0..lines.len()).find(ours), true),
                Key::End => ((0..lines.len()).rev().find(ours), true),
                Key::Right if line.branch && !line.open => {
                    toggle = Some((line.item, true));
                    (None, false)
                }
                // An open branch without children keeps the focus.
                Key::Right if line.branch => (
                    next().filter(|&i| lines[i].parent == Some(line.item)),
                    false,
                ),
                Key::Left if line.branch && line.open => {
                    toggle = Some((line.item, false));
                    (None, false)
                }
                Key::Left => (
                    line.parent
                        .and_then(|p| (0..at).rev().find(|&i| ours(&i) && lines[i].item == p)),
                    false,
                ),
                _ => (None, false),
            };
            if let Some(target) = target {
                at = target;
                focus = Some(lines[target].item);
                moved = Some(target);
                range_move = is_range;
                select_all = false;
            }
        }
        if let Some(focus) = focus {
            ctx.focus = Some(focus);
            ctx.focus_visible = true;
            ctx.reveal_focus = true;
        }
        if let Some((item, open)) = toggle {
            let frame = ctx.frames;
            ctx.toggles.insert(item, (open, frame));
        }
        TreeNav {
            focus,
            start: Some(start),
            target: moved,
            range_move,
            select_all,
        }
    }

    /// Plans this pass's multi-selection change and updates the range anchor.
    fn plan_tree_selection(&mut self, tree: Id, nav: &TreeNav, focus_now: Option<Id>) -> TreeOp {
        if self.disabled {
            return TreeOp::None;
        }
        let mut anchor = self.local((tree, "anchor"), || None::<Id>);
        let lines = &self.ctx.last_tree_lines;
        let pos = |item: Id| lines.iter().position(|l| l.tree == tree && l.item == item);
        if anchor.is_some_and(|a| pos(a).is_none()) {
            anchor = None;
        }
        let (command, shift) = (self.ctx.input.command, self.ctx.input.shift);
        // A click or Space on `item`: toggles it with Command, selects up to it from the anchor
        // with Shift, else selects only it.
        let choose = |item: Id, anchor: &mut Option<Id>| {
            if shift && !command {
                let from = anchor.unwrap_or(item);
                return TreeOp::Range {
                    ends: (from, item),
                    lead: item,
                };
            }
            *anchor = Some(item);
            match command {
                true => TreeOp::Toggle(item),
                false => TreeOp::Only(item),
            }
        };
        let on_line = |item: Id| pos(item).map(|_| item);
        let op = if let Some(clicked) = self.ctx.clicked.and_then(on_line) {
            choose(clicked, &mut anchor)
        } else if let Some((sec, idx)) = self.ctx.secondary.and_then(|s| Some((s, pos(s)?))) {
            // A secondary click inside the selection keeps it for a context menu.
            if lines[idx].selected {
                TreeOp::None
            } else {
                anchor = Some(sec);
                TreeOp::Only(sec)
            }
        } else if nav.select_all {
            TreeOp::All
        } else if let Some(target) = nav.target {
            let lead = lines[target].item;
            if shift && nav.range_move {
                let from = anchor.or(nav.start.map(|start| lines[start].item));
                anchor = from;
                TreeOp::Range {
                    ends: (from.unwrap_or(lead), lead),
                    lead,
                }
            } else {
                anchor = Some(lead);
                TreeOp::Only(lead)
            }
        } else if self.ctx.input.widget_keys().contains(&Key::Space)
            && let Some(focused) = focus_now.and_then(on_line)
        {
            choose(focused, &mut anchor)
        } else {
            TreeOp::None
        };
        self.local_mut((tree, "anchor"), || None::<Id>, |a| *a = anchor);
        op
    }
}
