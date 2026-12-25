//! 拖动项跨邻居重排与释放帧落点。

use super::*;

struct Tasks {
    tasks: Vec<&'static str>,
    moves: Vec<(usize, usize)>,
}

impl App for Tasks {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let moved = ui.reorderable(&mut self.tasks, |task| *task).w_fill().show(|ui, task, _| {
            ui.row().h(30).children(|ui| {
                ui.text(*task);
            });
        });
        self.moves.extend(moved);
    }
}

/// The middle of the item showing `task`.
fn task(harness: &Harness<Tasks>, task: &str) -> (f32, f32) {
    harness.get(Role::Label, task).center()
}

fn tasks() -> Harness<Tasks> {
    window(Tasks {
        tasks: vec!["A", "B", "C", "D"],
        moves: Vec::new(),
    })
}

/// An item dragged past the middle of the items after it takes their place when let go, not
/// before; Escape puts it back, and carrying ends if the item is removed.
#[test]
fn a_dragged_item_moves_past_the_middle_of_its_neighbors() {
    let mut harness = tasks();
    let a = task(&harness, "A");
    harness.press_at(a);
    // Its bottom passes the middles of B and C, not of D.
    harness.move_to((a.0, a.1 + 50.0));
    harness.frame();
    assert_eq!(
        harness.app.tasks,
        ["A", "B", "C", "D"],
        "moved only when let go"
    );
    harness.release();
    assert_eq!(
        (harness.app.tasks.as_slice(), harness.app.moves.as_slice()),
        (&["B", "C", "A", "D"][..], &[(0, 2)][..])
    );

    let a = task(&harness, "A");
    harness.press_at(a);
    harness.move_to((a.0, a.1 - 60.0));
    harness.key(Key::Escape);
    harness.release();
    assert_eq!(harness.app.tasks, ["B", "C", "A", "D"]);

    // The application may remove the item it carries.
    let c = task(&harness, "C");
    harness.press_at(c);
    harness.move_to((c.0, c.1 + 40.0));
    harness.app.tasks.retain(|&task| task != "C");
    harness.frame();
    harness.release();
    assert_eq!(harness.app.tasks, ["B", "A", "D"]);
}

/// A drop moves the item by its key to the slot at the release point, even when the list or its
/// order changed before the release.
#[test]
fn a_drop_follows_the_list_and_pointer_of_its_release_frame() {
    let drop_at_end = |harness: &mut Harness<Tasks>| {
        let a = task(harness, "A");
        harness.press_at(a);
        harness.move_to((a.0, 200.0));
    };
    let mut harness = tasks();
    drop_at_end(&mut harness);
    harness.app.tasks.truncate(2);
    harness.release();
    assert_eq!(harness.app.tasks, ["B", "A"]);

    let mut harness = tasks();
    drop_at_end(&mut harness);
    harness.app.tasks.swap(0, 1);
    harness.release();
    assert_eq!(harness.app.tasks, ["B", "C", "D", "A"]);

    let mut harness = tasks();
    let a = task(&harness, "A");
    harness.press_at(a);
    harness.move_to((a.0, a.1 + 8.0));
    harness.release_at((a.0, 200.0));
    assert_eq!(
        (harness.app.tasks.as_slice(), harness.app.moves.as_slice()),
        (&["B", "C", "D", "A"][..], &[(0, 3)][..])
    );
}

/// Each item takes focus, Alt with an arrow moves it, and screen readers know its place.
#[test]
fn alt_and_an_arrow_move_the_focused_item() {
    let mut harness = tasks();
    let c = task(&harness, "C");
    harness.click_at(c);
    harness.ctx.input.shortcuts.push(Shortcut::new(Key::Up).alt());
    harness.key(Key::Up);
    assert_eq!(
        (harness.app.tasks.as_slice(), harness.app.moves.as_slice()),
        (&["A", "C", "B", "D"][..], &[(2, 1)][..])
    );
    assert_eq!(harness.only(Role::List).node.size_of_set(), Some(4));
}
