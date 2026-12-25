//! Tests of fallbacks, italics, weights, bold and the fast paths.

use super::*;

/// Builds font data with only a table directory listing `tags`, each table empty.
pub(crate) fn bare_font(tags: &[&[u8; 4]]) -> Vec<u8> {
    let count = tags.len() as u16;
    let mut data = Vec::new();
    data.extend(0x0001_0000u32.to_be_bytes());
    data.extend(count.to_be_bytes());
    data.extend([0; 6]);
    let end = 12 + 16 * u32::from(count);
    for tag in tags {
        data.extend(*tag);
        data.extend(0u32.to_be_bytes());
        data.extend(end.to_be_bytes());
        data.extend(0u32.to_be_bytes());
    }
    data
}

/// `bytes` as the contents of a font file.
pub(crate) fn shared(bytes: Vec<u8>) -> std::sync::Arc<face::FontData> {
    std::sync::Arc::new(face::FontData::Owned(bytes))
}

/// Loads `mono`, `ui` and one monospaced stack of `stack` with weights `(ui, mono, stack)`.
fn fonts_with(
    mono: &[FontSpec],
    ui: &[FontSpec],
    stack: &[FontSpec],
    (ui_weight, mono_weight, stack_weight): (u16, u16, u16),
) -> Fonts {
    let mut set = FontSet {
        mono: mono.to_vec(),
        ui: ui.to_vec(),
        // Not the languages of whoever runs the tests, which pick other CJK fonts.
        cjk_language: Some("zh-CN".into()),
        ..FontSet::default()
    };
    set.weights = FontWeights {
        ui: FontWeight(ui_weight),
        mono: FontWeight(mono_weight),
    };
    assert_eq!(
        set.add(FontStack::monospaced(stack.to_vec()).weight(FontWeight(stack_weight))),
        STACK
    );
    Fonts::load(&set).expect("the system has fonts")
}

/// The stack of [`fonts_with`].
const STACK: FontKind = FontKind::Custom(0);

/// Loads the platform defaults.
fn defaults() -> Fonts {
    fonts_with(&[], &[], &[], (400, 400, 400))
}

/// Returns the platform fallback slots at the weight of `kind`.
fn fallbacks(fonts: &mut Fonts, kind: FontKind) -> Vec<u8> {
    let shift = fonts.families[fonts.family(kind)].shift;
    fonts.fallback_slots(shift)
}

/// A generated font as a configured one. Leaked: built-in fonts live as long as the program.
fn generated(bytes: Vec<u8>) -> FontSpec {
    FontSpec::Bytes(bytes.leak())
}

/// The file of the configured color emoji font; `None` when no configured font is one.
fn configured_emoji(fonts: &mut Fonts) -> Option<FontFile> {
    let slot = fonts.configured_emoji?;
    fonts.ensure_loaded(slot);
    match &fonts.slots[usize::from(slot)] {
        Slot::Ready(loaded) => loaded.origin.as_ref().map(|(file, _)| file.clone()),
        _ => None,
    }
}

include!("tests/fallbacks.rs");
include!("tests/styles.rs");
include!("tests/emoji_and_system.rs");
