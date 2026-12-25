// 彩色与渐变 emoji 测试字体。

/// Returns a font whose `A` is drawn in color from two layers, as `COLR` version 0 lists them: the
/// rectangle of `B` in opaque red, then that of `C` over it in half transparent blue.
pub(crate) fn color_font() -> Vec<u8> {
    let mut colr = Vec::new();
    for value in [0, 1] {
        be16(&mut colr, value);
    }
    be32(&mut colr, 14);
    be32(&mut colr, 20);
    be16(&mut colr, 2);
    for value in [1, 0, 2, 2, 0, 3, 1] {
        be16(&mut colr, value);
    }
    color_tables(colr)
}

/// Returns a font whose `A` is `COLR` version 1: the rectangle of `B`, 600 units wide, painted with
/// a linear gradient from opaque red at its left edge to half transparent blue at its right.
pub(crate) fn gradient_font() -> Vec<u8> {
    let mut graph = Vec::new();
    // PaintGlyph of B, whose paint follows it.
    graph.push(10);
    be24(&mut graph, 6);
    be16(&mut graph, 2);
    // PaintLinearGradient from (0, 0) to (600, 0), its color line 16 bytes in.
    graph.push(4);
    be24(&mut graph, 16);
    for value in [0, 0, 600, 0, 0, 600] {
        be16(&mut graph, value);
    }
    // Pad, two stops: red at 0, blue at 1 (F2Dot14, 16384 is 1).
    graph.push(0);
    be16(&mut graph, 2);
    for value in [0, 0, 16384, 16384, 1, 16384] {
        be16(&mut graph, value);
    }
    color_tables(colr_v1(&graph))
}

/// Returns a font whose `A` is `COLR` version 1: the rectangle of `B` in opaque red, composited
/// with `SrcIn` by that of `C` in half transparent blue, which leaves the blue where both are.
pub(crate) fn composite_font() -> Vec<u8> {
    let mut graph = Vec::new();
    // PaintComposite: source 8 bytes in, mode SrcIn (5), backdrop 19 bytes in.
    graph.push(32);
    be24(&mut graph, 8);
    graph.push(5);
    be24(&mut graph, 19);
    for (glyph, palette) in [(3, 1), (2, 0)] {
        // PaintGlyph, then the PaintSolid it fills with.
        graph.push(10);
        be24(&mut graph, 6);
        be16(&mut graph, glyph);
        graph.push(2);
        be16(&mut graph, palette);
        be16(&mut graph, 16384);
    }
    color_tables(colr_v1(&graph))
}

/// Returns a font whose `A` is `COLR` version 1: the rectangle of `B` painted with a sweep
/// gradient around its center, one full turn counterclockwise from the right, from opaque red to
/// half transparent blue.
pub(crate) fn sweep_font() -> Vec<u8> {
    let mut graph = Vec::new();
    // PaintGlyph of B, then PaintSweepGradient around (300, 300), its color line 12 bytes in. The
    // angles are in half turns from the left (F2Dot14): -1 is the right-hand direction, 1 a full
    // turn on.
    graph.push(10);
    be24(&mut graph, 6);
    be16(&mut graph, 2);
    graph.push(8);
    be24(&mut graph, 12);
    for value in [300, 300, (-16384i16) as u16, 16384] {
        be16(&mut graph, value);
    }
    graph.push(0);
    be16(&mut graph, 2);
    for value in [0, 0, 16384, 16384, 1, 16384] {
        be16(&mut graph, value);
    }
    color_tables(colr_v1(&graph))
}

/// A `COLR` version 1 table whose only base glyph, `A` (glyph 1), is painted by `graph`.
fn colr_v1(graph: &[u8]) -> Vec<u8> {
    let mut colr = Vec::new();
    be16(&mut colr, 1);
    // No version 0 records; the list of base glyphs follows the 34 bytes of header.
    for value in [0, 0, 0, 0, 0, 0] {
        be16(&mut colr, value);
    }
    be32(&mut colr, 34);
    for _ in 0..4 {
        be32(&mut colr, 0);
    }
    // One base glyph, A, painted by what follows the list.
    be32(&mut colr, 1);
    be16(&mut colr, 1);
    be32(&mut colr, 10);
    colr.extend_from_slice(graph);
    colr
}

/// The tables of the fonts above around their `COLR`: `A`, drawn in color, and `B` and `C`, two
/// rectangles; a palette of opaque red and half transparent blue.
fn color_tables(colr: Vec<u8>) -> Vec<u8> {
    let names = Names {
        family: "FuiColor",
        subfamily: "Regular",
        typographic_family: None,
        typographic_subfamily: None,
    };
    let glyphs = [
        ('A', 1000, None),
        ('B', 1000, Some([0, 0, 600, 600])),
        ('C', 1000, Some([300, 300, 900, 900])),
    ];
    let mut tables = font_tables(&names, 400, false, &glyphs, &[]);
    // Glyphs follow `.notdef` in character order: A is 1, B 2 and C 3.
    let mut cpal = Vec::new();
    for value in [0, 2, 1, 2] {
        be16(&mut cpal, value);
    }
    be32(&mut cpal, 14);
    be16(&mut cpal, 0);
    // Blue, green, red and alpha.
    cpal.extend([0, 0, 255, 255, 255, 0, 0, 128]);
    tables.extend([(b"COLR", colr), (b"CPAL", cpal)]);
    pack(tables)
}

/// Returns a font mapping each of `chars` to a blank glyph, with an empty `COLR` table when
/// `colored`: what tells a color emoji font from a text font.
pub(crate) fn emoji_font(family: &str, chars: &[char], colored: bool) -> Vec<u8> {
    let glyphs: Vec<_> = chars.iter().map(|&c| (c, 500, None)).collect();
    pack(emoji_tables(family, &glyphs, colored))
}

/// Returns a color emoji font like [`emoji_font`] that draws the two regional indicators of `flag`,
/// which must be among `chars`, as one glyph 900 units wide, the way emoji fonts compose a flag: a
/// `ccmp` rule replaces the pair with the glyph of [`FLAG`].
pub(crate) fn flag_font(family: &str, chars: &[char], flag: [char; 2]) -> Vec<u8> {
    let mut glyphs: Vec<_> = chars.iter().map(|&c| (c, 500, None)).collect();
    glyphs.push((FLAG, 900, None));
    let mut tables = emoji_tables(family, &glyphs, true);
    // Glyphs follow `.notdef` in character order.
    let mut sorted: Vec<char> = glyphs.iter().map(|&(c, ..)| c).collect();
    sorted.sort_unstable();
    let [first, second, joined] =
        [flag[0], flag[1], FLAG].map(|c| sorted.binary_search(&c).unwrap() as u16 + 1);
    tables.push((b"GSUB", ligature(first, second, joined)));
    pack(tables)
}

/// The private use character whose glyph is the flag of [`flag_font`].
const FLAG: char = '\u{f0000}';

/// The tables of [`emoji_font`]: a glyph for each character, and the `COLR` table when `colored`.
fn emoji_tables(
    family: &str,
    glyphs: &[(char, u16, Option<[i16; 4]>)],
    colored: bool,
) -> Vec<(&'static [u8; 4], Vec<u8>)> {
    let names = Names {
        family,
        subfamily: "Regular",
        typographic_family: Some(family),
        typographic_subfamily: Some("Regular"),
    };
    let mut tables = font_tables(&names, 400, false, glyphs, &[]);
    if colored {
        // Version 0 without base glyphs or layers.
        let mut colr = Vec::new();
        for value in [0, 0] {
            be16(&mut colr, value);
        }
        be32(&mut colr, 14);
        be32(&mut colr, 14);
        be16(&mut colr, 0);
        tables.push((b"COLR", colr));
    }
    tables
}
