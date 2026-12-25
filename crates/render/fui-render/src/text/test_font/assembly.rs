// 完整字体与 GSUB、字距、字体集合的拼装。

fn build(
    names: &Names<'_>,
    weight: u16,
    italic: bool,
    glyphs: &[(char, u16, Option<[i16; 4]>)],
    pairs: &[(char, char, i16)],
) -> Vec<u8> {
    pack(font_tables(names, weight, italic, glyphs, pairs))
}

fn font_tables(
    names: &Names<'_>,
    weight: u16,
    italic: bool,
    glyphs: &[(char, u16, Option<[i16; 4]>)],
    pairs: &[(char, char, i16)],
) -> Vec<(&'static [u8; 4], Vec<u8>)> {
    let bold = weight >= 600;
    let mut sorted = glyphs.to_vec();
    sorted.sort_unstable_by_key(|&(c, ..)| c);
    let chars: Vec<char> = sorted.iter().map(|&(c, ..)| c).collect();
    // `.notdef`, then one glyph per character in codepoint order.
    let count = sorted.len() as u16 + 1;
    let (glyf_table, loca_table) = glyf_and_loca(&sorted);
    let max_advance = sorted.iter().map(|&(_, a, _)| a).max().unwrap_or(500).max(500);
    let mut tables: Vec<(&[u8; 4], Vec<u8>)> = vec![
        (b"OS/2", os2(weight, bold, italic)),
        (b"cmap", cmap(&chars)),
        (b"glyf", glyf_table),
        (b"head", head(bold, italic)),
        (b"hhea", hhea(count, max_advance)),
        (b"hmtx", hmtx(&sorted)),
        (b"loca", loca_table),
        (b"maxp", maxp(count, sorted.iter().any(|g| g.2.is_some()))),
        (b"name", name(names)),
        (b"post", post()),
    ];
    if !pairs.is_empty() {
        tables.push((b"kern", kern(&chars, pairs)));
    }
    tables
}

fn pack(mut tables: Vec<(&[u8; 4], Vec<u8>)>) -> Vec<u8> {
    tables.sort_by_key(|(tag, _)| *tag);

    let count = tables.len() as u16;
    let mut power = 1u16;
    while power * 2 <= count {
        power *= 2;
    }
    let mut out = Vec::new();
    be32(&mut out, 0x0001_0000);
    be16(&mut out, count);
    be16(&mut out, power * 16);
    be16(&mut out, power.trailing_zeros() as u16);
    be16(&mut out, count * 16 - power * 16);

    let mut offset = 12 + 16 * u32::from(count);
    let mut body = Vec::new();
    for (tag, data) in &tables {
        out.extend_from_slice(*tag);
        be32(&mut out, checksum(data));
        be32(&mut out, offset);
        be32(&mut out, data.len() as u32);
        body.extend_from_slice(data);
        let padded = (data.len() + 3) & !3;
        body.resize(body.len() + padded - data.len(), 0);
        offset += padded as u32;
    }
    out.extend_from_slice(&body);
    out
}

/// Builds a `GSUB` table with one single-substitution lookup for `feature`.
fn gsub(feature: &[u8; 4], from: u16, to: u16) -> Vec<u8> {
    let mut out = Vec::new();
    be32(&mut out, 0x0001_0000);
    be16(&mut out, 10); // ScriptList
    be16(&mut out, 30); // FeatureList
    be16(&mut out, 44); // LookupList
    // ScriptList: DFLT script whose default language uses feature 0.
    be16(&mut out, 1);
    out.extend_from_slice(b"DFLT");
    be16(&mut out, 8);
    be16(&mut out, 4);
    be16(&mut out, 0);
    be16(&mut out, 0);
    be16(&mut out, 0xffff);
    be16(&mut out, 1);
    be16(&mut out, 0);
    // FeatureList
    be16(&mut out, 1);
    out.extend_from_slice(feature);
    be16(&mut out, 8);
    be16(&mut out, 0);
    be16(&mut out, 1);
    be16(&mut out, 0);
    // LookupList: one single-substitution lookup, format 1.
    be16(&mut out, 1);
    be16(&mut out, 4);
    be16(&mut out, 1);
    be16(&mut out, 0);
    be16(&mut out, 1);
    be16(&mut out, 8);
    be16(&mut out, 1);
    be16(&mut out, 6);
    be16(&mut out, (i32::from(to) - i32::from(from)) as i16 as u16);
    be16(&mut out, 1);
    be16(&mut out, 1);
    be16(&mut out, from);
    out
}

/// Builds a horizontal format 0 `kern` subtable.
fn kern(chars: &[char], pairs: &[(char, char, i16)]) -> Vec<u8> {
    let id = |c| chars.binary_search(&c).unwrap() as u16 + 1;
    let mut pairs: Vec<_> = pairs.iter().map(|&(a, b, value)| (id(a), id(b), value)).collect();
    pairs.sort_unstable();
    let count = pairs.len() as u16;
    let selector = count.ilog2() as u16;
    let search = 6 << selector;
    let mut table = Vec::new();
    for value in [
        0,
        1,
        0,
        14 + 6 * count,
        1,
        count,
        search,
        selector,
        6 * count - search,
    ] {
        be16(&mut table, value);
    }
    for (a, b, value) in pairs {
        be16(&mut table, a);
        be16(&mut table, b);
        be16(&mut table, value as u16);
    }
    table
}

/// Returns a minimal TrueType collection.
pub(crate) fn collection(faces: &[(&str, &str, u16, bool)]) -> Vec<u8> {
    let mut fonts: Vec<Vec<u8>> = faces
        .iter()
        .map(|(family, subfamily, weight, italic)| font(family, subfamily, *weight, *italic))
        .collect();
    let header = 12 + 4 * fonts.len() as u32;
    let mut offsets = Vec::new();
    let mut start = header;
    for font in &fonts {
        offsets.push(start);
        start += font.len() as u32;
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"ttcf");
    be32(&mut out, 0x0001_0000);
    be32(&mut out, fonts.len() as u32);
    for offset in &offsets {
        be32(&mut out, *offset);
    }
    for (font, start) in fonts.iter_mut().zip(offsets) {
        // Table offsets in a collection are from the start of the file.
        let count = u16::from_be_bytes([font[4], font[5]]) as usize;
        for index in 0..count {
            let at = 12 + 16 * index + 8;
            let offset = u32::from_be_bytes(font[at..at + 4].try_into().unwrap());
            font[at..at + 4].copy_from_slice(&(start + offset).to_be_bytes());
        }
        out.extend_from_slice(font);
    }
    out
}
