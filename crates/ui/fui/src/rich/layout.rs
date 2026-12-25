//! 段落行布局：将一行切成按 run 与方向组织的 Piece，并把接缝处相连的字符成组塑形。

use super::*;

/// Lays out one line of a paragraph and returns its width.
pub(crate) struct Line<'l> {
    pub(crate) fonts: &'l FontSystem,
    pub(crate) strings: &'l str,
    /// The paragraph's runs, in order and end to end.
    pub(crate) runs: &'l [Run],
    /// Index of the first of `runs` in `Context::runs`.
    pub(crate) first_run: u32,
    /// The paragraph's own font, which orders mixed directions.
    pub(crate) font: Font,
}

impl Line<'_> {
    /// Appends the pieces of the line `(a, b)` of `strings`, row `row` of a paragraph running in
    /// `dir`, to `pieces` in visual order, from x 0. `order` is scratch space. Returns the width.
    pub(crate) fn lay_out(
        &self,
        (a, b): (u32, u32),
        dir: Direction,
        row: u32,
        order: &mut Vec<(u32, u32, bool)>,
        pieces: &mut Vec<Piece>,
    ) -> f32 {
        let text = &self.strings[a as usize..b as usize];
        // A tab is placed on its own, at a width of the line's.
        let tab = |at: u32| self.strings.as_bytes()[at as usize] == b'\t';
        order.clear();
        if dir.is_rtl() || has_rtl(text) {
            // The renderer's reordering of the whole line, merged into runs of one direction.
            self.fonts.clusters(self.font, text, dir, |c| {
                let (lo, hi) = (a + c.range.start as u32, a + c.range.end as u32);
                match order.last_mut() {
                    Some(last) if last.2 != c.rtl || tab(lo) || tab(last.0) => {
                        order.push((lo, hi, c.rtl));
                    }
                    Some(last) if c.rtl && hi == last.0 => last.0 = lo,
                    Some(last) if !c.rtl && lo == last.1 => last.1 = hi,
                    _ => order.push((lo, hi, c.rtl)),
                }
            });
        } else {
            let mut from = a;
            for (at, _) in text.match_indices('\t') {
                let at = a + at as u32;
                if from < at {
                    order.push((from, at, false));
                }
                order.push((at, at + 1, false));
                from = at + 1;
            }
            if from < b {
                order.push((from, b, false));
            }
        }
        let digit = match text.contains('\t') {
            true => self.fonts.measure(self.font, "0"),
            false => 0.0,
        };
        let mut x = 0.0;
        for &(lo, hi, rtl) in order.iter() {
            let first = self.runs.partition_point(|r| r.text.1 <= lo);
            let last = self.runs.partition_point(|r| r.text.0 < hi);
            let count = last - first;
            // The runs of this visual run, left to right, without collecting them.
            let nth = |k: usize| if rtl { last - 1 - k } else { first + k };
            // A run this visual run cuts, one with padding, or one starting with a tab is placed
            // on its own; neighbours that share a font are shaped together where a letter joins
            // across the seam, so a word split by a style change keeps its joined forms.
            let keeps = |i: usize| {
                let run = &self.runs[i];
                run.look.pad == 0.0 && !tab(run.text.0) && run.text.0 >= lo && run.text.1 <= hi
            };
            let mut at = 0;
            while at < count {
                let mut end = at + 1;
                if keeps(nth(at)) {
                    let font = self.runs[nth(at)].look.font;
                    while end < count {
                        let prev = &self.runs[nth(end - 1)];
                        let next = &self.runs[nth(end)];
                        let seam = if rtl { prev.text.0 } else { prev.text.1 };
                        let joins = keeps(nth(end))
                            && next.look.font == font
                            && joined(self.strings, seam)
                            && if rtl {
                                next.text.1 == prev.text.0
                            } else {
                                prev.text.1 == next.text.0
                            };
                        if !joins {
                            break;
                        }
                        end += 1;
                    }
                }
                if end - at == 1 {
                    let i = nth(at);
                    let run = &self.runs[i];
                    let (from, to) = (lo.max(run.text.0), hi.min(run.text.1));
                    if from < to {
                        let pad = run.look.pad;
                        let (starts, ends) = (from == run.text.0, to == run.text.1);
                        let (left, right) = if rtl { (ends, starts) } else { (starts, ends) };
                        let pads = (if left { pad } else { 0.0 }, if right { pad } else { 0.0 });
                        let s = &self.strings[from as usize..to as usize];
                        let w = match tab(from) {
                            true => tab_stop(x + pads.0, digit) - (x + pads.0),
                            false => self.fonts.measure(run.look.font, s),
                        };
                        pieces.push(Piece {
                            text: (from, to),
                            run: self.first_run + i as u32,
                            row,
                            x: x + pads.0,
                            w,
                            rtl,
                            pads,
                            grouped: false,
                        });
                        x += pads.0 + w + pads.1;
                    }
                } else {
                    // Shape the whole group once and give each run the band its clusters take,
                    // without allocating: clusters come in visual order, one run after another.
                    let font = self.runs[nth(at)].look.font;
                    let dir = if rtl { Direction::Rtl } else { Direction::Ltr };
                    let (mut g_lo, mut g_hi) = (u32::MAX, 0u32);
                    for k in at..end {
                        let run = &self.runs[nth(k)];
                        g_lo = g_lo.min(run.text.0);
                        g_hi = g_hi.max(run.text.1);
                    }
                    let span = &self.strings[g_lo as usize..g_hi as usize];
                    let mut pos = at;
                    let mut band = (f32::INFINITY, f32::NEG_INFINITY);
                    self.fonts.clusters(font, span, dir, |c| {
                        // Clusters come left to right, so a run of a right-to-left group is done
                        // once the cluster reaches back past its first byte; a left-to-right one
                        // once the cluster moves past its last.
                        while pos + 1 < end
                            && match rtl {
                                true => (self.runs[nth(pos)].text.0 - g_lo) as usize >= c.range.end,
                                false => {
                                    (self.runs[nth(pos)].text.1 - g_lo) as usize <= c.range.start
                                }
                            }
                        {
                            let run = &self.runs[nth(pos)];
                            if band.1 > band.0 {
                                pieces.push(Piece {
                                    text: run.text,
                                    run: self.first_run + nth(pos) as u32,
                                    row,
                                    x: x + band.0,
                                    w: band.1 - band.0,
                                    rtl,
                                    pads: (0.0, 0.0),
                                    grouped: true,
                                });
                            }
                            band = (f32::INFINITY, f32::NEG_INFINITY);
                            pos += 1;
                        }
                        band.0 = band.0.min(c.x);
                        band.1 = band.1.max(c.x + c.width);
                    });
                    let run = &self.runs[nth(pos)];
                    if band.1 > band.0 {
                        pieces.push(Piece {
                            text: run.text,
                            run: self.first_run + nth(pos) as u32,
                            row,
                            x: x + band.0,
                            w: band.1 - band.0,
                            rtl,
                            pads: (0.0, 0.0),
                            grouped: true,
                        });
                    }
                    // The group takes the room the line it is drawn as takes, so what follows it
                    // starts where it does.
                    x += self.fonts.measure_line(font, span, dir);
                }
                at = end;
            }
        }
        x
    }
}

/// Returns the top of the first line in the content box `inner`: a single line sits in its
/// middle, as plain text does.
pub(crate) fn first_top(inner: Rect, lines: usize, line: f32) -> f32 {
    match lines {
        0 | 1 => inner.y + (inner.h - line) / 2.0,
        _ => inner.y,
    }
}
