//! PNG images: decoding, for emoji bitmaps and images, and encoding, for the clipboard.

mod scanlines;

use scanlines::*;

/// Decodes a PNG of any color type and bit depth, interlaced or not, to its size and straight
/// 8-bit RGBA, of at most `max_pixels` pixels.
///
/// # Errors
///
/// Says why when the data is not a PNG, is damaged or holds a larger image.
pub fn decode(png: &[u8], max_pixels: usize) -> Result<(u32, u32, Vec<u8>), &'static str> {
    const DAMAGED: &str = "the image data is damaged";
    if !png.starts_with(SIGNATURE) {
        return Err("not a PNG image");
    }
    let mut header = None;
    let mut palette: &[u8] = &[];
    let mut transparency: &[u8] = &[];
    let mut compressed = Vec::new();
    for (kind, data, _) in chunks(png) {
        match kind {
            b"IHDR" => header = Some(Header::read(data).ok_or(DAMAGED)?),
            b"PLTE" => palette = data,
            b"tRNS" => transparency = data,
            b"IDAT" => compressed.extend_from_slice(data),
            _ => {}
        }
    }
    let header = header.ok_or(DAMAGED)?;
    let (width, height) = (header.width as usize, header.height as usize);
    if width.checked_mul(height).is_none_or(|pixels| pixels > max_pixels) {
        return Err("the image is too large");
    }
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&compressed).map_err(|_| DAMAGED)?;
    let mut rgba = vec![0; width * height * 4];
    let mut rest = &raw[..];
    for pass in header.passes() {
        let (columns, rows) = pass.size(width, height);
        if columns == 0 || rows == 0 {
            continue;
        }
        let stride = (columns * header.bits_per_pixel()).div_ceil(8);
        let image = rest.get(..(stride + 1) * rows).ok_or(DAMAGED)?;
        rest = &rest[image.len()..];
        let mut previous = vec![0; stride];
        let mut line = vec![0; stride];
        for (row, scanline) in image.chunks_exact(stride + 1).enumerate() {
            line.copy_from_slice(&scanline[1..]);
            unfilter(scanline[0], &mut line, &previous, header.bytes_per_pixel()).ok_or(DAMAGED)?;
            let keyed = !transparency.is_empty();
            let whole = &mut rgba[row * width * 4..][..width * 4];
            if header.interlaced || !header.copies(&line, keyed, whole) {
                for column in 0..columns {
                    let (x, y) = pass.at(column, row);
                    let pixel =
                        header.pixel(&line, column, palette, transparency).ok_or(DAMAGED)?;
                    rgba[(y * width + x) * 4..][..4].copy_from_slice(&pixel);
                }
            }
            std::mem::swap(&mut line, &mut previous);
        }
    }
    Ok((header.width, header.height, rgba))
}

/// Encodes `width` × `height` straight RGBA pixels, without alpha when all are opaque. Favors
/// speed over size: images on the clipboard are read once.
///
/// # Panics
///
/// Panics if `rgba` is not `width × height × 4` bytes.
pub fn encode(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    assert_eq!(
        rgba.len(),
        width as usize * height as usize * 4,
        "one RGBA pixel each"
    );
    let opaque = rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
    let (color, channels) = if opaque { (2, 3) } else { (6, 4) };
    let stride = width as usize * channels;
    // Each row is filtered as the one of the five filters with the smallest sum of magnitudes, as
    // most encoders choose.
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    let (mut previous, mut line) = (vec![0; stride], Vec::with_capacity(stride));
    let mut filtered = vec![0; stride];
    for row in rgba.chunks_exact((width as usize * 4).max(1)).take(height as usize) {
        line.clear();
        line.extend(row.as_chunks::<4>().0.iter().flat_map(|p| p[..channels].iter().copied()));
        let mut best = (u64::MAX, 0);
        for kind in 0..5 {
            filter(kind, &line, &previous, channels, &mut filtered);
            let cost = filtered.iter().map(|&b| u64::from((b as i8).unsigned_abs())).sum();
            if cost < best.0 {
                best = (cost, kind);
            }
        }
        filter(best.1, &line, &previous, channels, &mut filtered);
        raw.push(best.1);
        raw.extend_from_slice(&filtered);
        std::mem::swap(&mut line, &mut previous);
        line.resize(stride, 0);
    }
    let mut header = Vec::with_capacity(13);
    header.extend(width.to_be_bytes());
    header.extend(height.to_be_bytes());
    header.extend([8, color, 0, 0, 0]);
    let mut png = SIGNATURE.to_vec();
    for (kind, data) in [
        (b"IHDR", header),
        (b"IDAT", miniz_oxide::deflate::compress_to_vec_zlib(&raw, 1)),
        (b"IEND", Vec::new()),
    ] {
        png.extend((data.len() as u32).to_be_bytes());
        let start = png.len();
        png.extend(kind);
        png.extend(&data);
        let crc = crc32(&png[start..]);
        png.extend(crc.to_be_bytes());
    }
    png
}

/// The size of the PNG at the start of `data` and its length in bytes, up to its end chunk;
/// `None` if it is not one or is cut short.
pub fn extent(data: &[u8]) -> Option<(u32, u32, usize)> {
    if !data.starts_with(SIGNATURE) {
        return None;
    }
    let mut chunks = chunks(data);
    let (kind, header, _) = chunks.next()?;
    let size = |at: usize| Some(u32::from_be_bytes(header.get(at..at + 4)?.try_into().ok()?));
    let (width, height) = (size(0)?, size(4)?);
    let (_, _, end) = chunks.find(|(kind, ..)| *kind == b"IEND")?;
    (kind == b"IHDR" && width > 0 && height > 0).then_some((width, height, end))
}

const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// The chunks after the signature, up to the end chunk or the first one cut short: each one's type,
/// data and the offset in `png` just past it.
fn chunks(png: &[u8]) -> impl Iterator<Item = (&[u8; 4], &[u8], usize)> {
    let mut at = SIGNATURE.len();
    let mut ended = false;
    std::iter::from_fn(move || {
        let length = u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?) as usize;
        let kind: &[u8; 4] = png.get(at + 4..at + 8)?.try_into().ok()?;
        // Length, type, data and checksum.
        let end = (at + 12).checked_add(length).filter(|&end| end <= png.len() && !ended)?;
        let data = &png[at + 8..end - 4];
        (at, ended) = (end, kind == b"IEND");
        Some((kind, data, end))
    })
}

/// The CRC-32 of a chunk's type and data.
fn crc32(bytes: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut n = 0;
        while n < 256 {
            let mut c = n as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
                k += 1;
            }
            table[n] = c;
            n += 1;
        }
        table
    };
    !bytes.iter().fold(!0, |c, &b| {
        TABLE[((c ^ u32::from(b)) & 0xFF) as usize] ^ (c >> 8)
    })
}

/// Filters `line` with `kind`, given the line above, into `out`.
fn filter(kind: u8, line: &[u8], above: &[u8], step: usize, out: &mut [u8]) {
    for at in 0..line.len() {
        let left = if at >= step { line[at - step] } else { 0 };
        let corner = if at >= step { above[at - step] } else { 0 };
        out[at] = line[at].wrapping_sub(predict(kind, left, above[at], corner));
    }
}

/// The value filter `kind` predicts from the bytes to the left, above and above left.
fn predict(kind: u8, left: u8, up: u8, corner: u8) -> u8 {
    match kind {
        1 => left,
        2 => up,
        3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
        4 => paeth(left, up, corner),
        _ => 0,
    }
}

#[cfg(test)]
mod tests;
