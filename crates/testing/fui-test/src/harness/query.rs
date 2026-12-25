//! 按角色与名称查找控件，取得它们在屏幕上的位置。

use super::*;
use crate::element::{Element, names};
use fui::accesskit::Role;

/// Finding widgets.
impl<A: App> Harness<A> {
    /// The widget of `role` named `name`: by its label, or text by its words, which have the
    /// role `Label`. The name has to match in full.
    ///
    /// What is not shown to assistive technology is not found, such as what lies behind an open
    /// dialog.
    ///
    /// Called for nothing but this, it asserts that the widget is there.
    ///
    /// # Panics
    ///
    /// Panics when no widget is such, naming those of the role that are there, and when several
    /// are: a test that acts on the first of them by chance tells little. Tell them apart with
    /// [`all`](Harness::all).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Form(String);
    /// # impl fui::App for Form {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.field("Name").children(|ui| {
    /// #             ui.text_input(&mut self.0);
    /// #         });
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Form("Ada".into()));
    /// assert_eq!(harness.get(Role::TextInput, "Name").node.value(), Some("Ada"));
    /// ```
    #[track_caller]
    pub fn get(&self, role: Role, name: &str) -> Element {
        if let Some(element) = self.find(role, name) {
            return element;
        }
        let there = self.all(role);
        if there.is_empty() {
            panic!("no {role:?} is shown");
        }
        panic!(
            "no {role:?} is named {name:?}: those shown are {}",
            names(&there)
        );
    }

    /// Like [`get`](Harness::get), with `None` when there is no such widget: to tell that
    /// something is not shown.
    ///
    /// # Panics
    ///
    /// Panics when several widgets are such.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Hello;
    /// # impl fui::App for Hello {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text("Saved");
    /// #     }
    /// # }
    /// let harness = Harness::new(Hello);
    /// assert!(harness.find(Role::Label, "Saved").is_some());
    /// assert!(harness.find(Role::Label, "Failed").is_none());
    /// ```
    #[track_caller]
    #[must_use]
    pub fn find(&self, role: Role, name: &str) -> Option<Element> {
        let mut found = self.all(role);
        found.retain(|element| element.name() == Some(name));
        assert!(
            found.len() <= 1,
            "{} widgets with the role {role:?} are named {name:?}: tell them apart with `all`",
            found.len()
        );
        found.pop()
    }

    /// The one widget of `role`, whatever its name.
    ///
    /// # Panics
    ///
    /// Panics when there is none, or more than one.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct Form(String);
    /// # impl fui::App for Form {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.text_input(&mut self.0);
    /// #     }
    /// # }
    /// let mut harness = Harness::new(Form(String::new()));
    /// harness.click_at(harness.only(Role::TextInput).center());
    /// harness.type_text("Ada");
    /// assert_eq!(harness.app.0, "Ada");
    /// ```
    #[track_caller]
    pub fn only(&self, role: Role) -> Element {
        let mut found = self.all(role);
        match found.len() {
            1 => found.remove(0),
            0 => panic!("no {role:?} is shown"),
            n => panic!(
                "{n} widgets with the role {role:?} are shown: {}",
                names(&found)
            ),
        }
    }

    /// Every widget of `role`, in the order they are declared; what is declared later, such as a
    /// popup, comes later.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_test::{Harness, Role};
    ///
    /// # struct List;
    /// # impl fui::App for List {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         for name in ["Open", "Save", "Close"] {
    /// #             ui.button(name);
    /// #         }
    /// #     }
    /// # }
    /// let harness = Harness::new(List);
    /// let buttons = harness.all(Role::Button);
    /// let names: Vec<_> = buttons.iter().filter_map(|button| button.name()).collect();
    /// assert_eq!(names, ["Open", "Save", "Close"]);
    /// ```
    #[must_use]
    pub fn all(&self, role: Role) -> Vec<Element> {
        let nodes = self.ctx.accessibility().nodes.into_iter();
        nodes
            .filter(|(_, node)| node.role() == role)
            .map(|(id, node)| Element { id, node })
            .collect()
    }

    /// The widget that has the keyboard.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Key;
    /// use fui_test::{Harness, Role};
    ///
    /// # struct List;
    /// # impl fui::App for List {
    /// #     fn ui(&mut self, ui: &mut fui::Ui<'_>) {
    /// #         ui.button("Open");
    /// #         ui.button("Save");
    /// #     }
    /// # }
    /// let mut harness = Harness::new(List);
    /// harness.key(Key::Tab);
    /// harness.key(Key::Tab);
    /// assert_eq!(harness.focused().unwrap().name(), Some("Save"));
    /// ```
    #[must_use]
    pub fn focused(&self) -> Option<Element> {
        let tree = self.ctx.accessibility();
        let mut nodes = tree.nodes.into_iter();
        let (id, node) = nodes.find(|(id, _)| *id == tree.focus)?;
        // Nothing focused is reported as the window.
        (node.role() != Role::Window).then_some(Element { id, node })
    }

    /// Where the pointer goes to act on the widget of `role` named `name`.
    #[track_caller]
    pub(super) fn point(&self, role: Role, name: &str) -> (f32, f32) {
        let (x, y) = self.get(role, name).center();
        let (width, height) = self.size;
        assert!(
            (0.0..width).contains(&x) && (0.0..height).contains(&y),
            "the {role:?} named {name:?} is outside the window, at ({x}, {y}): scroll it into \
             view first"
        );
        (x, y)
    }
}
