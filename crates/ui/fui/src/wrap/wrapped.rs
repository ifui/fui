//! 换行缓存：记住上次文本与宽度，只重排发生变化所在的段落。

use super::line::break_editable_lines;

/// The text and width a list of lines was wrapped from, so that wrapping a changed text again
/// redoes only the paragraphs the change touches.
#[derive(Default)]
pub(crate) struct Wrapped {
    text: String,
    /// The width, font size and font revision; `None` before the first wrap.
    key: Option<(u32, u32, u64)>,
    /// Lines of the paragraphs wrapped again, kept to reuse its memory.
    redone: Vec<(usize, usize)>,
    /// Whether lines are measured too, as text that scrolls across needs.
    pub(crate) measured: bool,
    /// The width of each line, where measured.
    widths: Vec<f32>,
}

impl Wrapped {
    /// Updates `lines`, last wrapped from the text this saw, to `text` at `width`, keeping
    /// trailing spaces for editable inputs. `measure`, the font size's bits and the fonts'
    /// revision, changes whenever `width_of` measures differently.
    pub(crate) fn rewrap(
        &mut self,
        text: &str,
        width: f32,
        measure: (u32, u64),
        mut width_of: impl FnMut(&str) -> f32,
        lines: &mut Vec<(usize, usize)>,
    ) {
        let key = Some((width.to_bits(), measure.0, measure.1));
        if self.key != key || lines.is_empty() || self.measured == self.widths.is_empty() {
            lines.clear();
            break_editable_lines(text, width, &mut width_of, |r| lines.push((r.start, r.end)));
            self.widths.clear();
            if self.measured {
                let widths = lines.iter().map(|&(a, b)| width_of(&text[a..b]));
                self.widths.extend(widths);
            }
        } else if self.text != text {
            let old = self.text.as_str();
            let mut prefix = common_prefix(old.as_bytes(), text.as_bytes());
            let room = old.len().min(text.len()) - prefix;
            let suffix = common_suffix(old.as_bytes(), text.as_bytes()).min(room);
            let mut tail = text.len() - suffix;
            // Widened to whole characters, then to the paragraphs the change starts and ends in.
            while !text.is_char_boundary(prefix) {
                prefix -= 1;
            }
            while !text.is_char_boundary(tail) {
                tail += 1;
            }
            let start = text[..prefix].rfind('\n').map_or(0, |i| i + 1);
            let end = text[tail..].find('\n').map_or(text.len(), |i| tail + i);
            let old_end = end + old.len() - text.len();
            let from = lines.partition_point(|&(a, _)| a < start);
            let to = lines.partition_point(|&(a, _)| a <= old_end);
            let redone = &mut self.redone;
            redone.clear();
            break_editable_lines(&text[start..end], width, &mut width_of, |r| {
                redone.push((start + r.start, start + r.end));
            });
            for line in &mut lines[to..] {
                line.0 = line.0 + text.len() - old.len();
                line.1 = line.1 + text.len() - old.len();
            }
            if self.measured {
                let widths = redone.iter().map(|&(a, b)| width_of(&text[a..b]));
                self.widths.splice(from..to, widths);
            }
            lines.splice(from..to, redone.drain(..));
        }
        self.key = key;
        if self.text != text {
            self.text.clear();
            self.text.push_str(text);
        }
    }

    /// The widest line, where measured.
    pub(crate) fn widest(&self) -> f32 {
        self.widths.iter().fold(0.0, |widest, &w| widest.max(w))
    }
}

/// The length of the bytes `a` and `b` start with in common.
fn common_prefix(a: &[u8], b: &[u8]) -> usize {
    let words = a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0);
    let same = words.take_while(|(x, y)| x == y).count() * 8;
    same + (a[same..].iter().zip(&b[same..])).take_while(|(x, y)| x == y).count()
}

/// The length of the bytes `a` and `b` end with in common.
fn common_suffix(a: &[u8], b: &[u8]) -> usize {
    let words = a.as_rchunks::<8>().1.iter().rev().zip(b.as_rchunks::<8>().1.iter().rev());
    let same = words.take_while(|(x, y)| x == y).count() * 8;
    let (a, b) = (&a[..a.len() - same], &b[..b.len() - same]);
    same + (a.iter().rev().zip(b.iter().rev())).take_while(|(x, y)| x == y).count()
}
