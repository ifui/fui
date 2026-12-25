//! 单选、折叠构建与折叠动画。

use super::*;

#[test]
fn radios_select_one_value() {
    let mut harness = page();
    assert_eq!(
        harness.get(Role::RadioButton, "免费").node.toggled(),
        Some(Toggled::True)
    );
    harness.click(Role::RadioButton, "团队");
    assert_eq!(harness.app.plan, 2);
    assert_eq!(
        harness.get(Role::RadioButton, "团队").node.toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness.get(Role::RadioButton, "免费").node.toggled(),
        Some(Toggled::False)
    );
}

#[test]
fn collapsing_builds_its_body_only_when_open() {
    let mut harness = page();
    assert_eq!(harness.app.body_built, 0);
    let header = harness.get(Role::Button, "高级设置").node;
    assert_eq!(header.is_expanded(), Some(false));
    harness.click(Role::Button, "高级设置");
    assert!(harness.app.open && harness.app.body_built > 0);
    assert_eq!(
        harness.get(Role::Button, "高级设置").node.is_expanded(),
        Some(true)
    );
}

/// Content is built until collapsing finishes.
#[test]
fn collapsing_animates_its_height() {
    let mut harness = page();
    // The harness turns transitions off.
    harness.ctx.set_themes(Theme::light(), Theme::dark());
    let below = |harness: &Harness<Page>| harness.only(Role::SpinButton).node.bounds().unwrap().y0;
    let mut step = |harness: &mut Harness<Page>| {
        harness.advance(Duration::from_millis(20));
        below(harness)
    };
    let closed = step(&mut harness);
    let header = harness.get(Role::Button, "高级设置").center();
    let click = |harness: &mut Harness<Page>, step: &mut dyn FnMut(&mut Harness<Page>) -> f64| {
        harness.ctx.input.pointer = Some(header);
        (harness.ctx.input.pressed, harness.ctx.input.down) = (true, true);
        step(harness);
        (harness.ctx.input.released, harness.ctx.input.down) = (true, false);
    };
    click(&mut harness, &mut step);
    let opening: Vec<f64> = (0..3).map(|_| step(&mut harness)).collect();
    assert!(
        opening.windows(2).all(|w| w[0] < w[1]) && closed < opening[0],
        "widgets below move down frame by frame while opening: {closed} {opening:?}"
    );
    let open = (0..20).map(|_| step(&mut harness)).last().unwrap();
    assert!(opening[2] < open);
    assert_eq!(
        step(&mut harness),
        open,
        "nothing moves after the transition ends"
    );

    click(&mut harness, &mut step);
    let closing = step(&mut harness);
    assert!(
        closed < closing && closing < open,
        "halfway closed: {closing}"
    );
    assert!(harness.app.open, "content stays while closing");
    let built = harness.app.body_built;
    let path: Vec<f64> = (0..20).map(|_| step(&mut harness)).collect();
    // No jump at the last step: the gap collapses with the height.
    let last = (path.windows(2).map(|w| w[0] - w[1])).rfind(|&moved| moved > 0.0);
    assert!(
        last.unwrap() < (open - closed) / 3.0,
        "frames while closing: {closing} {path:?}"
    );
    let end = path[19];
    assert_eq!(end, closed, "back in place once closed");
    assert!(!harness.app.open);
    step(&mut harness);
    assert!(harness.app.body_built > built);
    let settled = harness.app.body_built;
    step(&mut harness);
    assert_eq!(
        harness.app.body_built, settled,
        "content is not built once closed"
    );
}
