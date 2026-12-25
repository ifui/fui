//! Minimal TrueType fonts for tests, with chosen names, weight and style.

/// Returns a minimal TrueType font without characters, whose typographic names equal the legacy
/// ones.
pub(crate) fn font(family: &str, subfamily: &str, weight: u16, italic: bool) -> Vec<u8> {
    font_covering(family, subfamily, weight, italic, &[])
}

/// Like [`font`], mapping each of `chars` to a blank glyph.
pub(crate) fn font_covering(
    family: &str,
    subfamily: &str,
    weight: u16,
    italic: bool,
    chars: &[char],
) -> Vec<u8> {
    let names = Names {
        family,
        subfamily,
        typographic_family: Some(family),
        typographic_subfamily: Some(subfamily),
    };
    let glyphs: Vec<_> = chars.iter().map(|&c| (c, 500, None)).collect();
    build(&names, weight, italic, &glyphs, &[])
}

/// Returns a regular test font with the given `(char, advance, [x0, y0, x1, y1])` rectangles in
/// 1000-unit em space (ascent 800, descent -200).
pub(crate) fn font_with_glyphs(family: &str, glyphs: &[(char, u16, [i16; 4])]) -> Vec<u8> {
    let names = Names {
        family,
        subfamily: "Regular",
        typographic_family: Some(family),
        typographic_subfamily: Some("Regular"),
    };
    let entries: Vec<_> = glyphs.iter().map(|&(c, adv, r)| (c, adv, Some(r))).collect();
    build(&names, 400, false, &entries, &[])
}

/// Returns a regular test font with the given glyphs and a `GSUB` single substitution for
/// `feature` replacing `from` with `to`.
pub(crate) fn font_with_substitution(
    family: &str,
    glyphs: &[(char, u16, [i16; 4])],
    feature: &[u8; 4],
    from: char,
    to: char,
) -> Vec<u8> {
    let names = Names {
        family,
        subfamily: "Regular",
        typographic_family: Some(family),
        typographic_subfamily: Some("Regular"),
    };
    let entries: Vec<_> = glyphs.iter().map(|&(c, adv, r)| (c, adv, Some(r))).collect();
    let mut chars: Vec<char> = entries.iter().map(|&(c, ..)| c).collect();
    chars.sort_unstable();
    let id = |c: char| chars.binary_search(&c).unwrap() as u16 + 1;
    let mut tables = font_tables(&names, 400, false, &entries, &[]);
    tables.push((b"GSUB", gsub(feature, id(from), id(to))));
    pack(tables)
}

/// Returns a 500-unit font with signed kerning adjustments for the given pairs.
pub(crate) fn font_with_kerning(family: &str, chars: &str, pairs: &[(char, char, i16)]) -> Vec<u8> {
    let names = Names {
        family,
        subfamily: "Regular",
        typographic_family: Some(family),
        typographic_subfamily: Some("Regular"),
    };
    let glyphs: Vec<_> = chars
        .chars()
        .map(|c| (c, 500, (c != ' ').then_some([0, 0, 450, 700])))
        .collect();
    build(&names, 400, false, &glyphs, pairs)
}

/// A `GSUB` table whose one rule, the `ccmp` feature of every script, replaces glyph `first`
/// followed by glyph `second` with `joined`.
fn ligature(first: u16, second: u16, joined: u16) -> Vec<u8> {
    let mut out = Vec::new();
    // Version 1.0, then the lists of scripts, features and lookups.
    be32(&mut out, 0x0001_0000);
    for offset in [10, 30, 44] {
        be16(&mut out, offset);
    }
    // One script, `DFLT`: no languages but the default, whose only feature is the first.
    be16(&mut out, 1);
    out.extend_from_slice(b"DFLT");
    for value in [8, 4, 0, 0, 0xffff, 1, 0] {
        be16(&mut out, value);
    }
    // One feature, `ccmp`, of the first lookup.
    be16(&mut out, 1);
    out.extend_from_slice(b"ccmp");
    for value in [8, 0, 1, 0] {
        be16(&mut out, value);
    }
    // One lookup of ligatures (type 4) with one subtable.
    for value in [1, 4, 4, 0, 1, 8] {
        be16(&mut out, value);
    }
    // The subtable: its coverage 18 bytes in, and one set of one ligature of two glyphs.
    for value in [1, 18, 1, 8, 1, 4, joined, 2, second] {
        be16(&mut out, value);
    }
    // The coverage: the glyph a ligature starts with.
    for value in [1, 1, first] {
        be16(&mut out, value);
    }
    out
}

/// Returns a 500-unit font with a `trak` table adding 40 units to every character at any size,
/// and the `STAT` table that has shaping apply it.
pub(crate) fn tracked_font(family: &str, chars: &str) -> Vec<u8> {
    let names = Names {
        family,
        subfamily: "Regular",
        typographic_family: None,
        typographic_subfamily: None,
    };
    let glyphs: Vec<_> = chars
        .chars()
        .map(|c| (c, 500, (c != ' ').then_some([0, 0, 450, 700])))
        .collect();
    let mut tables = font_tables(&names, 400, false, &glyphs, &[]);
    let mut trak = Vec::new();
    // Version 1.0, format 0, the horizontal data at 12 and none vertical.
    for value in [1, 0, 0, 12, 0, 0] {
        be16(&mut trak, value);
    }
    // One track of one size: the sizes follow its entry, and its value follows them.
    be16(&mut trak, 1);
    be16(&mut trak, 1);
    be32(&mut trak, 28);
    be32(&mut trak, 0);
    be16(&mut trak, 256);
    be16(&mut trak, 32);
    be32(&mut trak, 12 << 16);
    be16(&mut trak, 40);
    let mut stat = Vec::new();
    for value in [1, 2, 8, 0] {
        be16(&mut stat, value);
    }
    be32(&mut stat, 0);
    be16(&mut stat, 0);
    be32(&mut stat, 0);
    be16(&mut stat, 2);
    tables.extend([(b"STAT", stat), (b"trak", trak)]);
    pack(tables)
}

/// Returns a font whose advances and the outline of A change with optical size.
pub(crate) fn optical_font() -> Vec<u8> {
    let names = Names {
        family: "FuiOptical",
        subfamily: "Regular",
        typographic_family: None,
        typographic_subfamily: None,
    };
    let rect = Some([0, 0, 450, 700]);
    let mut tables = font_tables(
        &names,
        400,
        false,
        &[('0', 500, rect), ('A', 500, rect)],
        &[],
    );

    let mut fvar = Vec::new();
    for value in [1, 0, 16, 2, 1, 20, 0, 8] {
        be16(&mut fvar, value);
    }
    fvar.extend(b"opsz");
    for value in [10, 20, 40] {
        be32(&mut fvar, value << 16);
    }
    be16(&mut fvar, 0);
    be16(&mut fvar, 256);

    let mut hvar = Vec::new();
    be16(&mut hvar, 1);
    be16(&mut hvar, 0);
    for value in [20, 0, 0, 0] {
        be32(&mut hvar, value);
    }
    // One variation region, from the default to the maximum on the `opsz` axis.
    be16(&mut hvar, 1);
    be32(&mut hvar, 12);
    be16(&mut hvar, 1);
    be32(&mut hvar, 22);
    for value in [1, 1, 0, 0x4000, 0x4000] {
        be16(&mut hvar, value);
    }
    // Item deltas for .notdef, 0 and A, in glyph ID order.
    for value in [3, 1, 1, 0, 0, 200, 200] {
        be16(&mut hvar, value);
    }
    // Map the midpoint between the default and maximum to one quarter of their distance.
    let mut avar = Vec::new();
    for value in [
        1, 0, 0, 1, 4, 0xc000, 0xc000, 0, 0, 0x2000, 0x1000, 0x4000, 0x4000,
    ] {
        be16(&mut avar, value);
    }

    let mut gvar = Vec::new();
    for value in [1, 0, 1, 0] {
        be16(&mut gvar, value);
    }
    be32(&mut gvar, 28);
    be16(&mut gvar, 3);
    be16(&mut gvar, 0);
    be32(&mut gvar, 28);
    // Short offsets, in two-byte units. Only glyph 2 (A) has variation data.
    for value in [0, 0, 0, 15] {
        be16(&mut gvar, value);
    }
    // One tuple with an embedded peak at maximum optical size.
    for value in [1, 10, 19, 0xa000, 0x4000] {
        be16(&mut gvar, value);
    }
    gvar.push(0); // Applies to all points.
    // Move the two right corners of A rightward by 200 units, keeping all y positions.
    gvar.push(0x47);
    for value in [0, 0, 200, 200, 0, 0, 0, 0] {
        be16(&mut gvar, value);
    }
    gvar.extend([0x87, 0]);

    tables.extend([
        (b"fvar", fvar),
        (b"avar", avar),
        (b"HVAR", hvar),
        (b"gvar", gvar),
    ]);
    pack(tables)
}

/// A face's names: the legacy family of up to four styles, and the typographic names of the whole
/// family, which some fonts omit.
pub(crate) struct Names<'a> {
    pub(crate) family: &'a str,
    pub(crate) subfamily: &'a str,
    pub(crate) typographic_family: Option<&'a str>,
    pub(crate) typographic_subfamily: Option<&'a str>,
}

/// Returns a minimal TrueType font named by `names`, without characters.
pub(crate) fn named(names: &Names<'_>, weight: u16, italic: bool) -> Vec<u8> {
    build(names, weight, italic, &[], &[])
}

include!("test_font/color.rs");
include!("test_font/assembly.rs");
include!("test_font/tables.rs");
