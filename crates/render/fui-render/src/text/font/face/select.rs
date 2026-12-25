//! 字体的选择、命名实例解析、字重轴与字体文件内容缓存。

use super::*;

pub(crate) const WGHT: Tag = Tag::new(b"wght");

pub(crate) const OPSZ: Tag = Tag::new(b"opsz");
pub(crate) const ITAL: Tag = Tag::new(b"ital");

pub(crate) const SLNT: Tag = Tag::new(b"slnt");

pub(crate) const REGULAR: f32 = 400.0;

/// The weight difference [`BOLD_RATIO`](crate::text::BOLD_RATIO) stands for: regular 400 to
/// bold 700. Bold text is this much heavier than the text's weight.
pub(crate) const BOLD_STEP: f32 = 300.0;

/// A named instance of a variable font.
pub(crate) struct Instance {
    pub(crate) coords: Vec<i16>,
    /// Values per axis, in the font's axis order.
    values: Vec<f32>,
}

impl Instance {
    /// The named instance `index` of `font`.
    pub(crate) fn new(font: &Font, index: u32) -> Option<Instance> {
        let named = font.named_instances().get(index)?;
        Some(Instance {
            coords: coords(font.instance_builder().named_instance(index)),
            values: named.user_coords().collect(),
        })
    }

    /// Returns the instance's weight; 400 without a `wght` axis.
    pub(crate) fn weight(&self, font: &Font) -> f32 {
        let axis = font.axes().get_by_tag(WGHT);
        axis.and_then(|axis| self.values.get(axis.index() as usize).copied())
            .unwrap_or(REGULAR)
    }

    /// Returns the coordinates and weight with the weight moved by `shift` within `range`, other
    /// axes unchanged.
    pub(crate) fn shifted(&self, font: &Font, shift: f32, range: (f32, f32)) -> (Vec<i16>, f32) {
        let weight = (self.weight(font) + shift).clamp(range.0, range.1);
        let settings = font.axes().iter().zip(&self.values).map(|(axis, &value)| {
            let value = if axis.tag() == WGHT { weight } else { value };
            (axis.tag(), value)
        });
        (coords(font.instance_builder().variations(settings)), weight)
    }
}

/// Glyph tables drawn here. Fonts with only other formats shape fine but render blank.
pub(crate) const GLYPH_TABLES: [&[u8; 4]; 5] = [b"glyf", b"CFF ", b"CFF2", b"sbix", b"CBDT"];

/// Apple's undocumented glyph table. System `PingFang` has only this since macOS 15, so the system
/// provides the outlines.
pub(crate) const SYSTEM_GLYPH_TABLE: &[u8; 4] = b"hvgl";

pub(crate) struct Selected {
    /// The chosen font.
    pub font: Font,
    /// The named instance when the requested PostScript name is one; otherwise `None`.
    pub instance: Option<Instance>,
    /// The glyphs live only in `SYSTEM_GLYPH_TABLE` (the `hvgl` table), so the system must provide
    /// the outlines.
    pub system: bool,
}

/// Returns whether the font `file` names opens and draws emoji in color: it has color glyphs
/// (`COLR`, `CBDT` or `sbix`) and `😀` or, as a font of flags alone does, a regional indicator.
pub(crate) fn is_color_emoji(file: &FontFile) -> bool {
    let data = load(&file.path);
    let selected = data.and_then(|data| select(&data, file.postscript.as_deref(), file.index));
    selected.is_some_and(|selected| {
        let font = &selected.font;
        let tables = font.tables();
        (tables.colr().is_ok() || tables.cbdt().is_ok() || tables.sbix().is_ok())
            && ['😀', '\u{1f1e6}'].into_iter().any(|c| glyph(font, c) != 0)
    })
}

/// Returns whether the font `file` names opens and has `c`.
pub(crate) fn has_char(file: &FontFile, c: char) -> bool {
    let data = load(&file.path);
    let selected = data.and_then(|data| select(&data, file.postscript.as_deref(), file.index));
    selected.is_some_and(|selected| glyph(&selected.font, c) != 0)
}

/// Returns the font in `data` with the PostScript name `postscript`, matching named instances of
/// variable fonts too, else the one at collection `index`.
///
/// Takes the first font when neither finds one. Returns `None` if the data cannot be parsed or
/// the font has no drawable glyphs.
pub(crate) fn select(
    data: &Arc<FontData>,
    postscript: Option<&str>,
    index: Option<u32>,
) -> Option<Selected> {
    let (index, font, instance) = match postscript.and_then(|postscript| find(data, postscript)) {
        Some(found) => found,
        None => match index.and_then(|index| Some((index, open_font(data, index)?))) {
            Some((index, font)) => (index, font, None),
            None => (0, open_font(data, 0)?, None),
        },
    };
    let has = |tag: &[u8; 4]| has_table(data, index, tag);
    let system = if GLYPH_TABLES.iter().any(|tag| has(tag)) {
        false
    } else if cfg!(target_vendor = "apple") && has(SYSTEM_GLYPH_TABLE) {
        true
    } else {
        return None;
    };
    Some(Selected {
        font,
        instance,
        system,
    })
}

/// Finds a font by PostScript name, with its index and the named instance it names, if any.
pub(crate) fn find(
    data: &Arc<FontData>,
    postscript: &str,
) -> Option<(u32, Font, Option<Instance>)> {
    let named = |font: &Font| postscript_name(font).as_deref() == Some(postscript);
    if let Some((index, font)) = fonts(data).find(|(_, font)| named(font)) {
        return Some((index, font, None));
    }
    fonts(data).find_map(|(index, font)| {
        let named = font.named_instances().iter().find(|named| {
            named.postscript_name().and_then(|id| name(&font, id)).as_deref() == Some(postscript)
        })?;
        let instance = Instance::new(&font, named.index())?;
        Some((index, font, Some(instance)))
    })
}

pub(crate) fn postscript_name(font: &Font) -> Option<String> {
    name(font, NameId::POSTSCRIPT_NAME)
}

/// Returns whether the font `file` names is bold and italic; `None` if it cannot be opened.
///
/// Uses the OS/2 attributes, or for a named instance its `wght`, `ital` and `slnt` values: bold
/// from 600, italic when nonzero.
pub(crate) fn actual_style(file: &FontFile) -> Option<(bool, bool)> {
    let data = load(&file.path)?;
    let selected = select(&data, file.postscript.as_deref(), file.index)?;
    let attributes = selected.font.default_attributes();
    let mut bold = attributes.weight.value() >= 600.0;
    let mut italic = attributes.style != Style::Normal;
    if let Some(instance) = &selected.instance {
        for (axis, &value) in selected.font.axes().iter().zip(&instance.values) {
            match axis.tag() {
                WGHT => bold = value >= 600.0,
                ITAL | SLNT => italic = value != 0.0,
                _ => {}
            }
        }
    }
    Some((bold, italic))
}
