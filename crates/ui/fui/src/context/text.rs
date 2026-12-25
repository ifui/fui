//! Label text: line wrapping, selection, copying and position mapping.

mod select;

use fui_render::{Direction, Font, FontSystem, Rect, Renderer};

use super::Context;
use super::touch::{End, move_end};
use crate::edit::Cursor;
use crate::element::Content;
use crate::id::Id;
use crate::input::{Key, KeySet};
use crate::rich::{Laid, Line, RunWidths};
use crate::wrap::LineBox;

/// A command of the edit menu of a text input or selectable text, which touch or a right click
/// shows, in the menu's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditCommand {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl Context {
    /// Wraps text to its laid-out width, up to its line clamp, or ellipsizes unwrapped overflow, and
    /// writes back heights.
    pub(super) fn wrap_texts(&mut self, renderer: &Renderer) {
        self.lines.clear();
        self.pieces.clear();
        for i in 0..self.elements.len() {
            if let Content::Rich { .. } = self.elements[i] {
                self.wrap_rich(renderer, i);
                continue;
            }
            let Content::Text {
                text,
                font,
                wrap,
                line_clamp,
                metrics,
                ..
            } = &self.elements[i]
            else {
                continue;
            };
            let (range, face, wrap, clamp) = (text.clone(), *font, *wrap, *line_clamp);
            let metrics = *metrics;
            let node = &self.tree.nodes[i];
            let width = node.rect.w - node.style.padding.left - node.style.padding.right;
            let s = &self.strings[range.start as usize..range.end as usize];
            let mut width_of = crate::wrap::LabelMeasure::new(renderer.font_system(), face, s);
            let room = || renderer.font_system().measure(face, crate::wrap::ELLIPSIS);
            let start = self.lines.len() as u32;
            let lines = &mut self.lines;
            let mut push = |r: std::ops::Range<usize>| {
                lines.push((range.start + r.start as u32, range.start + r.end as u32));
            };
            let cut = if !wrap {
                if node.content.0 <= width + 0.5 {
                    continue;
                }
                let end = crate::wrap::truncate(s, 0..s.len(), width + 0.5 - room(), &mut width_of);
                push(0..end);
                true
            } else {
                let (lines, cut) = self.labels.lines(face, s, (width, clamp), |lines| {
                    let line = |r| lines.push(r);
                    match clamp {
                        Some(max) => {
                            let room = room();
                            crate::wrap::clamp_lines(
                                s,
                                width + 0.5,
                                max as usize,
                                room,
                                width_of,
                                line,
                            )
                        }
                        None => {
                            crate::wrap::break_lines(s, width + 0.5, width_of, line);
                            false
                        }
                    }
                });
                lines.iter().cloned().for_each(push);
                cut
            };
            let count = self.lines.len() - start as usize;
            if wrap {
                self.tree.nodes[i].content.1 = metrics.height(count);
            }
            if let Content::Text {
                lines, ellipsis, ..
            } = &mut self.elements[i]
            {
                (*lines, *ellipsis) = (start..self.lines.len() as u32, cut);
            }
        }
    }

    /// Breaks the paragraph of runs at node `i` into lines, or truncates it, and lays out the
    /// pieces of each line.
    fn wrap_rich(&mut self, renderer: &Renderer, i: usize) {
        let Content::Rich {
            text,
            font,
            wrap,
            line_clamp,
            runs,
            metrics,
            align,
            ..
        } = &self.elements[i]
        else {
            return;
        };
        let (range, face, wrap, runs, align) = (text.clone(), *font, *wrap, runs.clone(), *align);
        let (clamp, metrics) = (*line_clamp, *metrics);
        let node = &self.tree.nodes[i];
        let width = node.rect.w - node.style.padding.left - node.style.padding.right;
        let fonts = renderer.font_system();
        let s = &self.strings[range.start as usize..range.end as usize];
        let own = &self.runs[runs.start as usize..runs.end as usize];
        let widths = || RunWidths {
            fonts,
            runs: own,
            base: range.start,
            font: face,
        };
        let first_line = self.lines.len();
        let room = || fonts.measure(face, crate::wrap::ELLIPSIS);
        let lines = &mut self.lines;
        let mut push = |r: std::ops::Range<usize>| {
            lines.push((range.start + r.start as u32, range.start + r.end as u32));
        };
        // Room for the ellipsis that ends the last line, if it has one.
        let ellipsis = if !wrap && node.content.0 <= width + 0.5 {
            push(0..s.len());
            None
        } else if !wrap {
            let end = crate::wrap::truncate(s, 0..s.len(), width + 0.5 - room(), &mut widths());
            push(0..end);
            Some(room())
        } else if let Some(max) = clamp {
            let room = room();
            let cut = crate::wrap::clamp_lines(s, width + 0.5, max as usize, room, widths(), push);
            cut.then_some(room)
        } else {
            crate::wrap::break_lines(s, width + 0.5, widths(), push);
            None
        };
        let layout = Line {
            fonts,
            strings: &self.strings,
            runs: own,
            first_run: runs.start,
            font: face,
        };
        let first_piece = self.pieces.len();
        let mut paragraphs = crate::wrap::Paragraphs::new(s);
        let mut ellipsis_at = None;
        for row in first_line..self.lines.len() {
            let (a, b) = self.lines[row];
            let dir = paragraphs.dir((a - range.start) as usize);
            let from = self.pieces.len();
            let order = &mut self.line_order;
            let row_index = (row - first_line) as u32;
            let mut w = layout.lay_out((a, b), dir, row_index, order, &mut self.pieces);
            let mut end = None;
            if let Some(room) = ellipsis.filter(|_| row + 1 == self.lines.len()) {
                // The ellipsis ends the text: on the left of a right-to-left line.
                if dir.is_rtl() {
                    self.pieces[from..].iter_mut().for_each(|p| p.x += room);
                    end = Some(0.0);
                } else {
                    end = Some(w);
                }
                w += room;
            }
            let shift = crate::wrap::align_offset(align, (width - w).max(0.0), dir);
            self.pieces[from..].iter_mut().for_each(|p| p.x += shift);
            ellipsis_at = end.map(|x| x + shift).or(ellipsis_at);
        }
        let count = self.lines.len() - first_line;
        if wrap {
            self.tree.nodes[i].content.1 = metrics.height(count);
        }
        let (all_lines, all_pieces) = (self.lines.len() as u32, self.pieces.len() as u32);
        if let Content::Rich {
            lines,
            pieces,
            ellipsis,
            ..
        } = &mut self.elements[i]
        {
            *lines = first_line as u32..all_lines;
            *pieces = first_piece as u32..all_pieces;
            *ellipsis = ellipsis_at;
        }
    }

    /// Records where the links and tags of the paragraph at `node` can be pointed at, when `id`,
    /// the widget at `at`, is the first of them. Returns how many widgets they are, all in a row.
    pub(super) fn link_hits(&mut self, at: usize, id: Id, node: u32) -> Option<usize> {
        let laid = self.link_layout(node)?;
        if !self.links[laid.links.clone()].iter().any(|&(link, _)| link == id) {
            return None;
        }
        let (clip, layer) = (self.clips[node as usize], self.layers[node as usize]);
        let t = self.tree.transform_of(node as usize);
        for k in laid.pieces.clone() {
            if let Some((id, full)) = self.link_piece(&laid, k) {
                self.hits.push((id, clip.intersect(t.rect(full)), layer));
            }
        }
        // The paragraph's links are its last widgets.
        let rest = self.widgets[at + 1..].iter().take_while(|&&(_, n)| n == node).count();
        Some(1 + rest)
    }

    /// Records the visible and full rects of every link and tag shown, interactive or not. One
    /// with no piece, such as one cut off by an ellipsis, gets none.
    pub(super) fn link_rects(&mut self) {
        for node in 0..self.elements.len() as u32 {
            let Some(laid) = self.link_layout(node) else {
                continue;
            };
            let clip = self.clips[node as usize];
            let t = self.tree.transform_of(node as usize);
            for k in laid.pieces.clone() {
                let Some((id, full)) = self.link_piece(&laid, k) else {
                    continue;
                };
                let full = t.rect(full);
                let seen = clip.intersect(full);
                let seen = (seen.w > 0.0 && seen.h > 0.0).then_some(seen);
                let both = self.rects.entry(id).or_insert((Rect::new(0.0, 0.0, 0.0, 0.0), full));
                both.1 = union(both.1, full);
                if let Some(seen) = seen {
                    let empty = both.0.w <= 0.0 || both.0.h <= 0.0;
                    both.0 = if empty { seen } else { union(both.0, seen) };
                }
            }
        }
    }

    /// Drops focus from a link or tag that has no piece left, such as one an ellipsis now cuts
    /// off: nothing shows it, so nothing should act on it.
    pub(super) fn drop_focus_from_cut_links(&mut self) {
        let Some(focus) = self.focus else {
            return;
        };
        let on_link = (self.focusables.iter())
            .find(|&&(id, _)| id == focus)
            .is_some_and(|&(_, node)| matches!(self.elements[node as usize], Content::Rich { .. }));
        if on_link && !self.rects.contains_key(&focus) {
            self.focus = None;
        }
    }

    /// The visible (window) and full (node-local) bounds of a focus target, using the link's
    /// bounds for rich text.
    pub(super) fn focus_rects(&self, id: Id, node: u32) -> Option<(Rect, Rect)> {
        let i = node as usize;
        let t = self.tree.transform_of(i);
        if matches!(self.elements[i], Content::Rich { .. }) {
            // Offscreen links have full bounds; a link removed by ellipsis has none.
            let (seen, full) = self.rects.get(&id).copied()?;
            Some((seen, t.inverse_rect(full)))
        } else {
            let local = self.tree.nodes[i].rect;
            Some((self.clips[i].intersect(t.rect(local)), local))
        }
    }

    /// Where the links and tags of the paragraph at `node` are; `None` without any.
    fn link_layout(&self, node: u32) -> Option<LinkLayout> {
        let Content::Rich {
            links,
            pieces,
            lines,
            metrics,
            ..
        } = &self.elements[node as usize]
        else {
            return None;
        };
        if links.is_empty() {
            return None;
        }
        let inner = self.content_box(node);
        Some(LinkLayout {
            links: links.start as usize..links.end as usize,
            pieces: pieces.start as usize..pieces.end as usize,
            left: inner.x,
            top: crate::rich::first_top(inner, lines.len(), metrics.line),
            metrics: *metrics,
        })
    }

    /// The link or tag that piece `k` belongs to, and its rect with its padding.
    fn link_piece(&self, laid: &LinkLayout, k: usize) -> Option<(Id, Rect)> {
        let piece = &self.pieces[k];
        let links = &self.links[laid.links.clone()];
        let found = links.binary_search_by_key(&piece.run, |&(_, run)| run).ok()?;
        let (x0, x1) = piece.span();
        let m = laid.metrics;
        let y = laid.top + piece.row as f32 * m.advance + m.glyph_top();
        Some((
            links[found].0,
            Rect::new(laid.left + x0, y, x1 - x0, m.glyphs),
        ))
    }

    /// The box inside the padding of `node`.
    fn content_box(&self, node: u32) -> Rect {
        let node = &self.tree.nodes[node as usize];
        node.content_in(node.rect)
    }

    /// The lines of the paragraph of runs at `node`, for mapping bytes and positions.
    fn laid(&self, node: u32) -> Option<Laid<'_>> {
        let Content::Rich {
            text,
            runs,
            lines,
            pieces,
            metrics,
            ..
        } = &self.elements[node as usize]
        else {
            return None;
        };
        let inner = self.content_box(node);
        Some(Laid {
            strings: &self.strings,
            runs: &self.runs[runs.start as usize..runs.end as usize],
            first_run: runs.start,
            pieces: &self.pieces[pieces.start as usize..pieces.end as usize],
            lines: &self.lines[lines.start as usize..lines.end as usize],
            start: text.start as usize,
            left: inner.x,
            top: crate::rich::first_top(inner, lines.len(), metrics.line),
            line: metrics.line,
            advance: metrics.advance,
        })
    }
}

/// The smallest rect holding `a` and `b`.
pub(super) fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect::new(
        x,
        y,
        a.right().max(b.right()) - x,
        a.bottom().max(b.bottom()) - y,
    )
}

/// Where the pieces of a paragraph's links and tags lie, for their rects.
struct LinkLayout {
    /// The paragraph's links in `Context::links` and pieces in `Context::pieces`.
    links: std::ops::Range<usize>,
    pieces: std::ops::Range<usize>,
    /// Content left and first line top, in window coordinates.
    left: f32,
    top: f32,
    metrics: LineBox,
}
