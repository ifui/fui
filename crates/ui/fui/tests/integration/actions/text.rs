//! 同帧触发、平台首键、快捷键文本解析与键位表往返。

use super::*;

#[test]
fn key_for_gives_the_first_key_of_this_platform() {
    let harness = editor(Editor::default());
    assert_eq!(harness.app.save_key, Some(Shortcut::command('s')));
    let keymap = Keymap::new().bind("cmd-,", Command::Save).bind("ctrl-alt-s", Command::Save);
    let first = keymap.keys(Command::Save).next();
    if cfg!(target_vendor = "apple") {
        assert_eq!(first, Shortcut::parse("cmd-,"));
    } else {
        assert_eq!(
            first,
            Shortcut::parse("ctrl-alt-s"),
            "other platforms have no Command"
        );
    }
}

#[test]
fn shortcuts_parse_and_show() {
    let minus = Shortcut::parse("mod--").unwrap();
    assert_eq!(minus, Shortcut::command('-'));
    let up = Shortcut::parse("Alt-Up").unwrap();
    assert_eq!(up.key, KeyCode::Named(Key::Up));
    assert_eq!(
        up.mods,
        Mods {
            alt: true,
            ..Mods::default()
        }
    );
    assert_eq!(Shortcut::parse("esc"), Shortcut::parse("escape"));
    for bad in ["", "mod-", "f13", "super-s", "mod-shift-enterr", " "] {
        assert_eq!(Shortcut::parse(bad), None, "{bad:?}");
    }
    // Written as they are parsed, for libraries that register shortcuts with the system.
    for text in [
        "mod-shift-s",
        "mod--",
        "ctrl-alt-f2",
        "cmd-pagedown",
        "shift-escape",
        "é",
    ] {
        let shortcut = Shortcut::parse(text).unwrap();
        let written = shortcut.to_text().unwrap();
        assert_eq!(
            Shortcut::parse(&written),
            Some(shortcut),
            "{text} as {written}"
        );
    }
    assert_eq!(
        Shortcut::parse("Alt-Up").unwrap().to_text().as_deref(),
        Some("alt-up")
    );
    let upper = Shortcut {
        key: KeyCode::Char('S'),
        ..Shortcut::command('s')
    };
    assert_eq!(upper.to_text().as_deref(), Some("mod-s"));
    assert_eq!(Shortcut::new(Key::SelectAll).to_text(), None);
    assert_eq!(Shortcut::new(' ').to_text(), None);
    let shown = Shortcut::parse("mod-shift-pageup").unwrap().to_string();
    if cfg!(target_vendor = "apple") {
        assert_eq!(shown, "⇧⌘⇞");
        assert_eq!(Shortcut::parse("ctrl-alt-f2").unwrap().to_string(), "⌃⌥F2");
    } else {
        assert_eq!(shown, "Ctrl+Shift+PageUp");
        assert_eq!(
            Shortcut::parse("ctrl-alt-f2").unwrap().to_string(),
            "Ctrl+Alt+F2"
        );
    }
}

#[test]
fn keymap_text_round_trips_and_reports_problems() {
    let defaults = Keymap::new()
        .bind("mod-s", Command::Save)
        .bind("f5", Command::Rescan)
        .bind("mod-r", Command::Rescan)
        .bind("mod-,", Command::Next);
    let text = defaults.to_text::<Command>();
    assert_eq!(
        text,
        "save = mod-s\nrescan = f5, mod-r\nselect-all =\nnext = mod-,\n"
    );
    let (same, problems) = Keymap::new().with_overrides::<Command>(&text);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(same, defaults);

    let custom = "\
# 我的键位
save = mod-k
rescan =
next = mod-,, f6
select-all = mod-k
oops
open = mod-o
save = mod-s, mod-q, hyper-x
";
    let (keymap, problems) = defaults.with_overrides::<Command>(custom);
    let keys = |command| keymap.keys(command).collect::<Vec<_>>();
    assert_eq!(keys(Command::Rescan), []);
    assert_eq!(
        keys(Command::Next),
        [Shortcut::command(','), Shortcut::new(Key::F6)]
    );
    assert_eq!(keys(Command::SelectAll), [Shortcut::command('k')]);
    assert_eq!(
        keys(Command::Save),
        [Shortcut::command('s'), Shortcut::command('q')]
    );
    assert_eq!(
        problems,
        [
            KeymapProblem::Taken {
                line: 5,
                key: "mod-k".into(),
                other: "save"
            },
            KeymapProblem::Syntax { line: 6 },
            KeymapProblem::UnknownAction {
                line: 7,
                name: "open".into()
            },
            KeymapProblem::UnknownKey {
                line: 8,
                key: "hyper-x".into()
            },
        ]
    );
}
