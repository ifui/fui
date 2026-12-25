//! X11 `COMPOUND_TEXT` 安全解码：支持 ASCII/UTF-8/Latin-1、`ESC % G`、扩展段、ISO-8859 GR 设计以及 GB2312、JIS X 0208、KS X 1001 多字节 94×94 字符集（含混合字符集），对畸形序列返回 `None`，并包含解码回归测试。

#[derive(Clone, Copy)]
enum Charset {
    Ascii,
    Latin1,
    Iso8859(&'static encoding_rs::Encoding),
    Gb2312,
    JisX0208,
    KsX1001,
    Unsupported,
}

/// Decodes an X11 `COMPOUND_TEXT` byte sequence into UTF-8 without panicking.
///
/// Supports unescaped UTF-8/ASCII/Latin-1, `ESC % G` UTF-8 segments, `ESC % /` extended segments,
/// ISO-8859 GR designations, and multi-byte 94×94 sets (`ESC $ ( A` GB2312, `ESC $ ( B` JIS X 0208,
/// `ESC $ ( C` KS X 1001), including mixed-charset strings produced by Xlib's
/// `Xutf8TextListToTextProperty`. Returns `None` on malformed or unsupported sequences so callers
/// can keep the editing session alive.
pub(super) fn decode_compound_text(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return Some(String::new());
    }
    if !bytes.contains(&0x1b) {
        return Some(match std::str::from_utf8(bytes) {
            Ok(text) => text.to_owned(),
            Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
        });
    }

    let mut out = String::with_capacity(bytes.len());
    let mut gl = Charset::Ascii;
    let mut gr = Charset::Latin1;
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == 0x1b {
            if bytes[i..].starts_with(b"\x1b%G") {
                let start = i + 3;
                let end = find_subslice(&bytes[start..], b"\x1b%@")
                    .map_or(bytes.len(), |pos| start + pos);
                out.push_str(&String::from_utf8_lossy(&bytes[start..end]));
                i = if end + 3 <= bytes.len() && &bytes[end..end + 3] == b"\x1b%@" {
                    end + 3
                } else {
                    end
                };
                continue;
            }
            if bytes[i..].starts_with(b"\x1b%/") {
                let &l1 = bytes.get(i + 4)?;
                let &l2 = bytes.get(i + 5)?;
                let len = (usize::from(l1 & 0x7f) << 7) | usize::from(l2 & 0x7f);
                let start = i + 6;
                let end = start.checked_add(len)?;
                let segment = bytes.get(start..end)?;
                let sep = segment.iter().position(|&b| b == 0x02)?;
                let (label, payload) = (&segment[..sep], &segment[sep + 1..]);
                if label.eq_ignore_ascii_case(b"utf8") || label.eq_ignore_ascii_case(b"utf-8") {
                    out.push_str(&String::from_utf8_lossy(payload));
                } else {
                    let enc = encoding_rs::Encoding::for_label(label)?;
                    out.push_str(&enc.decode_without_bom_handling(payload).0);
                }
                i = end;
                continue;
            }
            if bytes[i..].starts_with(b"\x1b$(") || bytes[i..].starts_with(b"\x1b$)") {
                let &final_byte = bytes.get(i + 3)?;
                let charset = match final_byte {
                    b'A' => Charset::Gb2312,
                    b'B' => Charset::JisX0208,
                    b'C' => Charset::KsX1001,
                    _ => Charset::Unsupported,
                };
                if bytes[i + 2] == b'(' {
                    gl = charset;
                } else {
                    gr = charset;
                }
                i += 4;
                continue;
            }
            if bytes[i..].starts_with(b"\x1b$B") || bytes[i..].starts_with(b"\x1b$@") {
                gl = Charset::JisX0208;
                i += 3;
                continue;
            }
            if let Some(&kind) = bytes.get(i + 1)
                && matches!(kind, b'(' | b')' | b'-')
            {
                let &final_byte = bytes.get(i + 2)?;
                if kind == b'(' {
                    gl = match final_byte {
                        b'B' | b'J' => Charset::Ascii,
                        _ => Charset::Unsupported,
                    };
                } else {
                    gr = match final_byte {
                        b'A' => Charset::Latin1,
                        b'B' => Charset::Iso8859(encoding_rs::ISO_8859_2),
                        b'C' => Charset::Iso8859(encoding_rs::ISO_8859_3),
                        b'D' => Charset::Iso8859(encoding_rs::ISO_8859_4),
                        b'F' => Charset::Iso8859(encoding_rs::ISO_8859_7),
                        b'G' => Charset::Iso8859(encoding_rs::ISO_8859_6),
                        b'H' => Charset::Iso8859(encoding_rs::ISO_8859_8),
                        b'L' => Charset::Iso8859(encoding_rs::ISO_8859_5),
                        b'M' => Charset::Iso8859(encoding_rs::WINDOWS_1254),
                        b'V' => Charset::Iso8859(encoding_rs::ISO_8859_10),
                        b'Y' => Charset::Iso8859(encoding_rs::ISO_8859_13),
                        b'_' => Charset::Iso8859(encoding_rs::ISO_8859_14),
                        b'b' => Charset::Iso8859(encoding_rs::ISO_8859_15),
                        b'f' => Charset::Iso8859(encoding_rs::ISO_8859_16),
                        _ => Charset::Unsupported,
                    };
                }
                i += 3;
                continue;
            }
            return None;
        }

        let b = bytes[i];
        if b < 0x20 || b == 0x7f || (0x80..=0x9f).contains(&b) {
            out.push(char::from(b));
            i += 1;
            continue;
        }

        let is_gr = b >= 0x80;
        let charset = if is_gr { gr } else { gl };
        match charset {
            Charset::Ascii | Charset::Latin1 => {
                out.push(char::from(b));
                i += 1;
            }
            Charset::Iso8859(enc) => {
                out.push_str(&enc.decode_without_bom_handling(&[b]).0);
                i += 1;
            }
            Charset::Gb2312 | Charset::JisX0208 | Charset::KsX1001 => {
                if !is_gr && b == 0x20 {
                    out.push(' ');
                    i += 1;
                    continue;
                }
                let mut euc = Vec::new();
                while i + 1 < bytes.len() {
                    let (b1, b2) = (bytes[i], bytes[i + 1]);
                    let in_plane = if is_gr {
                        (0xa1..=0xfe).contains(&b1) && (0xa1..=0xfe).contains(&b2)
                    } else {
                        (0x21..=0x7e).contains(&b1) && (0x21..=0x7e).contains(&b2)
                    };
                    if !in_plane {
                        break;
                    }
                    euc.push(b1 | 0x80);
                    euc.push(b2 | 0x80);
                    i += 2;
                }
                if euc.is_empty() {
                    return None;
                }
                let enc = match charset {
                    Charset::Gb2312 => encoding_rs::GB18030,
                    Charset::JisX0208 => encoding_rs::EUC_JP,
                    Charset::KsX1001 => encoding_rs::EUC_KR,
                    _ => unreachable!(),
                };
                out.push_str(&enc.decode_without_bom_handling(&euc).0);
            }
            Charset::Unsupported => return None,
        }
    }

    Some(out)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::decode_compound_text;

    #[test]
    fn decodes_mixed_gb2312_and_jis_compound_text() {
        // Exact COMPOUND_TEXT produced by Xlib `Xutf8TextListToTextProperty` for "你好，世界！":
        // ESC $ ( A (GB2312) "你" + ESC $ ( B (JIS X 0208) "好，世界！".
        let bytes = [
            0x1b, 0x24, 0x28, 0x41, 0x44, 0x63, //
            0x1b, 0x24, 0x28, 0x42, 0x39, 0x25, 0x21, 0x24, 0x40, 0x24, 0x33, 0x26, 0x21, 0x2a,
        ];
        assert_eq!(
            decode_compound_text(&bytes).as_deref(),
            Some("你好，世界！")
        );
    }

    #[test]
    fn decodes_utf8_and_extended_segments_and_rejects_malformed_without_panic() {
        // ESC % G <UTF-8> ESC % @
        let mut utf8 = b"\x1b%G".to_vec();
        utf8.extend_from_slice("你好 world".as_bytes());
        utf8.extend_from_slice(b"\x1b%@");
        assert_eq!(decode_compound_text(&utf8).as_deref(), Some("你好 world"));

        // Truncated ESC % G without closing ESC % @ must not underflow/panic.
        assert_eq!(decode_compound_text(b"\x1b%Ga").as_deref(), Some("a"));

        // Extended UTF-8 segment: ESC % / 0 <len_hi> <len_lo> "utf8\x02你好"
        let payload = b"utf8\x02\xe4\xbd\xa0\xe5\xa5\xbd";
        let mut ext = vec![0x1b, 0x25, 0x2f, 0x30, 0x80, 0x80 | payload.len() as u8];
        ext.extend_from_slice(payload);
        assert_eq!(decode_compound_text(&ext).as_deref(), Some("你好"));

        // Unsupported or truncated escape sequences return None instead of panicking.
        assert_eq!(decode_compound_text(b"\x1b$(Z\x21\x21"), None);
        assert_eq!(decode_compound_text(b"\x1b$("), None);
        assert_eq!(decode_compound_text(b"\x1b%/0"), None);
    }
}
