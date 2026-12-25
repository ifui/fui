// 低层 SFNT 表：头表、度量、cmap、name、OS/2 与 post。

/// Sums big-endian 4-byte words, zero-padding the tail.
fn checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    for chunk in data.chunks(4) {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum = sum.wrapping_add(u32::from_be_bytes(word));
    }
    sum
}

fn be16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn be24(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes()[1..]);
}

fn be32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

/// `head` table. Style only sets `macStyle`; fontconfig mainly reads `OS/2`.
fn head(bold: bool, italic: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(54);
    be32(&mut out, 0x0001_0000);
    be32(&mut out, 0x0001_0000);
    be32(&mut out, 0);
    be32(&mut out, 0x5F0F_3CF5);
    be16(&mut out, 0x0003);
    be16(&mut out, 1000);
    out.extend_from_slice(&[0; 16]);
    for value in [0i16, 0, 1000, 1000] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, u16::from(bold) | u16::from(italic) << 1);
    be16(&mut out, 8);
    be16(&mut out, 2);
    be16(&mut out, 0);
    be16(&mut out, 0);
    assert_eq!(out.len(), 54);
    out
}

fn hhea(glyphs: u16, max_advance: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(36);
    be32(&mut out, 0x0001_0000);
    for value in [800i16, -200, 0] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, max_advance);
    for value in [0i16, 0, max_advance as i16] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 1);
    be16(&mut out, 0);
    be16(&mut out, 0);
    out.extend_from_slice(&[0; 8]);
    be16(&mut out, 0);
    be16(&mut out, glyphs);
    assert_eq!(out.len(), 36);
    out
}

fn maxp(glyphs: u16, has_outlines: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(32);
    be32(&mut out, 0x0001_0000);
    be16(&mut out, glyphs);
    be16(&mut out, if has_outlines { 4 } else { 0 });
    be16(&mut out, if has_outlines { 1 } else { 0 });
    out.extend_from_slice(&[0; 22]);
    assert_eq!(out.len(), 32);
    out
}

fn hmtx(glyphs: &[(char, u16, Option<[i16; 4]>)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 * (glyphs.len() + 1));
    be16(&mut out, 500);
    be16(&mut out, 0);
    for &(_, advance, rect) in glyphs {
        be16(&mut out, advance);
        be16(&mut out, rect.map_or(0, |r| r[0]) as u16);
    }
    out
}

/// Returns `(glyf, loca)` in short `loca` format for `.notdef` followed by `glyphs`.
fn glyf_and_loca(glyphs: &[(char, u16, Option<[i16; 4]>)]) -> (Vec<u8>, Vec<u8>) {
    let mut glyf = Vec::new();
    let mut loca = Vec::with_capacity(2 * (glyphs.len() + 2));
    // `.notdef` is empty.
    be16(&mut loca, 0);
    be16(&mut loca, 0);
    for &(_, _, rect) in glyphs {
        if let Some([x0, y0, x1, y1]) = rect {
            be16(&mut glyf, 1);
            for v in [x0, y0, x1, y1] {
                be16(&mut glyf, v as u16);
            }
            be16(&mut glyf, 3);
            be16(&mut glyf, 0);
            glyf.extend_from_slice(&[0x01; 4]);
            for dx in [x0, 0, x1 - x0, 0] {
                be16(&mut glyf, dx as u16);
            }
            for dy in [y0, y1 - y0, 0, y0 - y1] {
                be16(&mut glyf, dy as u16);
            }
        }
        be16(&mut loca, (glyf.len() / 2) as u16);
    }
    (glyf, loca)
}

/// `cmap` table: one format 4 Windows BMP subtable mapping `chars` to glyphs 1 onward, and with
/// characters past the BMP a format 12 subtable of all of them.
fn cmap(chars: &[char]) -> Vec<u8> {
    let mut all: Vec<u32> = chars.iter().map(|&c| c as u32).collect();
    all.sort_unstable();
    // Glyphs are in code point order, so those of the BMP come first.
    let chars: Vec<u16> = all.iter().filter_map(|&c| u16::try_from(c).ok()).collect();
    // One segment per character, then the required 0xFFFF segment.
    let segments = chars.len() as u16 + 1;
    let search = 2 * (1u16 << (15 - segments.leading_zeros()));
    let mut table = Vec::new();
    be16(&mut table, 4);
    be16(&mut table, 16 + 8 * segments);
    be16(&mut table, 0);
    be16(&mut table, 2 * segments);
    be16(&mut table, search);
    be16(&mut table, (search / 2).trailing_zeros() as u16);
    be16(&mut table, 2 * segments - search);
    for &c in &chars {
        be16(&mut table, c);
    }
    be16(&mut table, 0xFFFF);
    be16(&mut table, 0);
    for &c in &chars {
        be16(&mut table, c);
    }
    be16(&mut table, 0xFFFF);
    for (glyph, &c) in (1u16..).zip(&chars) {
        be16(&mut table, glyph.wrapping_sub(c));
    }
    be16(&mut table, 1);
    for _ in 0..segments {
        be16(&mut table, 0);
    }

    let full = all.len() > chars.len();
    let records = 1 + u16::from(full);
    let start = 4 + 8 * u32::from(records);
    let mut out = Vec::with_capacity(start as usize + table.len());
    be16(&mut out, 0);
    be16(&mut out, records);
    be16(&mut out, 3);
    be16(&mut out, 1);
    be32(&mut out, start);
    if full {
        // Windows, full Unicode.
        be16(&mut out, 3);
        be16(&mut out, 10);
        be32(&mut out, start + table.len() as u32);
    }
    out.extend_from_slice(&table);
    if full {
        // Format 12: one group per character.
        be16(&mut out, 12);
        be16(&mut out, 0);
        be32(&mut out, 16 + 12 * all.len() as u32);
        be32(&mut out, 0);
        be32(&mut out, all.len() as u32);
        for (glyph, &c) in (1u32..).zip(&all) {
            for value in [c, c, glyph] {
                be32(&mut out, value);
            }
        }
    }
    out
}

/// `name` table with Windows Unicode records.
fn name(names: &Names<'_>) -> Vec<u8> {
    let (family, subfamily) = (names.family, names.subfamily);
    let full = format!("{family} {subfamily}");
    let postscript: String = family.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let postscript = format!("{postscript}-{subfamily}");
    let mut entries = vec![
        (1u16, family),
        (2, subfamily),
        (4, full.as_str()),
        (6, postscript.as_str()),
    ];
    entries.extend(names.typographic_family.map(|family| (16, family)));
    entries.extend(names.typographic_subfamily.map(|subfamily| (17, subfamily)));

    let mut records = Vec::new();
    let mut storage = Vec::new();
    let mut offset = 0u16;
    for &(id, value) in &entries {
        let mut bytes = Vec::new();
        for unit in value.encode_utf16() {
            be16(&mut bytes, unit);
        }
        be16(&mut records, 3);
        be16(&mut records, 1);
        be16(&mut records, 0x0409);
        be16(&mut records, id);
        be16(&mut records, bytes.len() as u16);
        be16(&mut records, offset);
        offset += bytes.len() as u16;
        storage.extend_from_slice(&bytes);
    }

    let mut out = Vec::new();
    be16(&mut out, 0);
    be16(&mut out, entries.len() as u16);
    be16(&mut out, 6 + 12 * entries.len() as u16);
    out.extend_from_slice(&records);
    out.extend_from_slice(&storage);
    out
}

/// `OS/2` table, where fontconfig reads weight and slant.
fn os2(weight: u16, bold: bool, italic: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    be16(&mut out, 4);
    be16(&mut out, 500);
    be16(&mut out, weight);
    be16(&mut out, 5);
    be16(&mut out, 0);
    for value in [650i16, 600, 0, 75] {
        be16(&mut out, value as u16);
    }
    for value in [650i16, 600, 0, 350] {
        be16(&mut out, value as u16);
    }
    for value in [50i16, 250] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 0);
    out.extend_from_slice(&[0; 10]);
    out.extend_from_slice(&[0; 16]);
    // OpenType vendor IDs are exactly four bytes.
    out.extend_from_slice(b"FUI ");
    let mut selection = if bold { 0x20 } else { 0 };
    if italic {
        selection |= 0x01;
    }
    if !bold && !italic {
        selection |= 0x40;
    }
    be16(&mut out, selection);
    be16(&mut out, 0xFFFF);
    be16(&mut out, 0);
    for value in [800i16, -200, 0] {
        be16(&mut out, value as u16);
    }
    be16(&mut out, 800);
    be16(&mut out, 200);
    be32(&mut out, 1);
    be32(&mut out, 0);
    be16(&mut out, 500);
    be16(&mut out, 700);
    be16(&mut out, 0);
    be16(&mut out, 32);
    be16(&mut out, 1);
    assert_eq!(out.len(), 96);
    out
}

/// `post` table, version 3 (no glyph names).
fn post() -> Vec<u8> {
    let mut out = Vec::with_capacity(32);
    be32(&mut out, 0x0003_0000);
    be32(&mut out, 0);
    be16(&mut out, (-100i16) as u16);
    be16(&mut out, 50);
    be32(&mut out, 0);
    for _ in 0..4 {
        be32(&mut out, 0);
    }
    assert_eq!(out.len(), 32);
    out
}
