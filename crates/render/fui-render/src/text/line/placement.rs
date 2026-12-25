//! 将已整形片段与字形簇排到行上，以及制表位与分词。

use super::*;

impl GlyphCache {
    /// Splits `run` into text and composed emoji sequences, in logical order, as per-character
    /// layout does (see [`GlyphCache::shaped`]).
    pub(super) fn segments(&mut self, size: f32, text: &str, run: Range<usize>) -> Vec<Segment> {
        let mut segments: Vec<Segment> = Vec::new();
        let mut at = run.start;
        for unit in sequence::units(&text[run]) {
            let (len, emoji) = match unit {
                sequence::Unit::Char(c) => (c.len_utf8(), false),
                sequence::Unit::Sequence(unit) => (unit.len(), self.shaped(size, unit).is_some()),
            };
            let range = at..at + len;
            at += len;
            match segments.last_mut() {
                Some(Segment::Text(text)) if !emoji => text.end = range.end,
                _ if emoji => segments.push(Segment::Emoji(range)),
                _ => segments.push(Segment::Text(range)),
            }
        }
        segments
    }

    /// Places an emoji sequence at `pen` and returns the new pen position.
    pub(super) fn place_sequence(
        &mut self,
        size: f32,
        text: &str,
        range: Range<usize>,
        rtl: bool,
        pen: f32,
        line: &mut ShapedLine,
    ) -> f32 {
        let unit = &text[range.clone()];
        let Some(shaped) = self.shaped(size, unit) else {
            return pen;
        };
        let base = unit.chars().next().unwrap_or(' ');
        let glyph = line.glyphs.len() as u32;
        let mut x = pen;
        for &(id, dx, dy, advance) in &shaped.glyphs {
            line.glyphs.push(LineGlyph {
                slot: shaped.slot,
                id,
                x: x + dx * size,
                y: dy * size,
                base,
            });
            x += advance * size;
        }
        let width = shaped.advance() * size;
        line.clusters.push(LineCluster {
            range: range.start as u32..range.end as u32,
            x: pen,
            w: width,
            rtl,
            pen,
            glyph,
        });
        pen + width
    }

    /// Splits `run` by font and script, in logical order.
    ///
    /// Marks and format characters follow the preceding one. Ambiguous-width punctuation uses
    /// the same bounded quote and neighbour rules as unshaped text. Other script-neutral
    /// characters take the first font that has them, as unshaped text does. They stay in the
    /// current piece instead, if its font has them, in a script whose shaping spans them, and
    /// ASCII ones in the word of another script's letters, except CJK's.
    pub(super) fn pieces(
        &mut self,
        (kind, style): (FontKind, FontStyle),
        placement: &mut Placement<'_>,
        run: Range<usize>,
    ) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = Vec::new();
        let mut cjk_piece = false;
        // Monospaced text keeps its own punctuation, as per-character layout does.
        let mono = self.fonts.monospaced(kind);
        for (i, c) in placement.text[run.clone()].char_indices() {
            let at = run.start + i;
            let end = at + c.len_utf8();
            let script = unicode::script(c);
            let common = is_shared(script);
            let contextual = contextual(c) && !mono;
            if let Some(Piece {
                range,
                slot,
                script: piece_script,
                widen,
            }) = pieces.last_mut()
            {
                let attached = attaches(c);
                // Not in emoji: a space after an emoji takes the text font, as per-character
                // layout gives it.
                let kept = common
                    && !contextual
                    && !cjk_piece
                    && widen.is_none()
                    && (unicode::is_complex(*piece_script)
                        || c.is_ascii() && !is_shared(*piece_script))
                    // After a space, ASCII starts a word of its own.
                    && !(c.is_ascii() && placement.text[..at].ends_with(' '))
                    && !self.fonts.is_emoji_slot(*slot)
                    && self.fonts.face(*slot).is_some_and(|f| f.glyph(c) != 0);
                if attached || kept {
                    range.end = end;
                    continue;
                }
            }
            let selected = contextual
                .then(|| {
                    let glyph = placement.context.glyph(
                        &mut self.fonts,
                        (kind, style),
                        placement.start + at,
                        c,
                    );
                    placement.decisions.push((at as u32, glyph));
                    glyph
                })
                .flatten();
            let (next, widen) = if let Some((slot, _, widen)) = selected {
                (slot, (style.step != 0).then_some(widen))
            } else if contextual && style.step != 0 {
                let (slot, _, widen) =
                    self.fonts.resolve_weighted(kind, style.step, style.italic, c);
                (slot, Some(widen))
            } else {
                (self.fonts.resolve(kind, style.italic, c).0, None)
            };
            if let Some(Piece {
                range,
                slot,
                script: piece_script,
                widen: previous,
            }) = pieces.last_mut()
                && next == *slot
                && widen == *previous
            {
                let neutral_piece = is_shared(*piece_script);
                if common || *piece_script == script || neutral_piece {
                    if !common {
                        *piece_script = script;
                        cjk_piece = !c.is_ascii() && is_cjk(c);
                    } else if neutral_piece && !cjk_piece && !c.is_ascii() {
                        cjk_piece = is_cjk(c);
                    }
                    range.end = end;
                    continue;
                }
            }
            cjk_piece = !c.is_ascii() && is_cjk(c);
            pieces.push(Piece {
                range: at..end,
                slot: next,
                script,
                widen,
            });
        }
        pieces
    }

    /// Selects the weight and shapes a piece with the context its script needs.
    pub(super) fn shape_piece(
        &mut self,
        (kind, style): (FontKind, FontStyle),
        Piece {
            range,
            slot,
            script,
            widen,
        }: &Piece,
        rtl: bool,
        placement: &mut Placement<'_>,
    ) {
        let source = &placement.text[range.clone()];
        // Shape with the font's own weight where it covers the piece, else widen the strokes.
        let (slot, widen) = if let Some(widen) = widen {
            (*slot, *widen)
        } else {
            let step = if self.fonts.is_emoji_slot(*slot) {
                0
            } else {
                style.step
            };
            let own = (step != 0).then(|| self.fonts.weighted(*slot, step)).flatten();
            match own.filter(|&own| self.fonts.covers(*slot, own, source)) {
                Some(own) => (own, 0),
                None => (*slot, step.max(0) as u8),
            }
        };
        let optical = self.optical(slot, placement.size);
        let Some(face) = self.fonts.face(slot) else {
            return;
        };
        // No ligatures in monospaced text: `->` and `!=` stay literal and aligned. Only for the
        // alphabets code is written in: other scripts need these features to join letters and
        // place marks.
        let literal =
            [Script::LATIN, Script::GREEK, Script::CYRILLIC].contains(script) || is_shared(*script);
        let ligatures = !(literal && (self.fonts.monospaced(kind) || style.spacing != 0));
        let size = placement.size;
        let features = self.fonts.feature_id(kind);
        let settings = Settings {
            slot,
            optical,
            script: *script,
            rtl,
            ligatures,
            tabular: style.tabular,
            kerning: true,
            features,
        };
        let wider = size * widening(widen);
        // Complex scripts and combining marks shape with their neighbours; other letters, accented
        // ones too, word by word.
        if rtl
            || unicode::is_complex(*script)
            || (!source.is_ascii() && source.chars().any(attaches))
        {
            let extra = self.fonts.feature_list(features);
            let fragment = shape_clusters(&mut self.shaper, face, settings, extra, size, source);
            self.place_clusters(placement, &fragment, (range.start, slot, rtl), (1.0, wider));
        } else {
            let scale = if size == 0.0 {
                1.0
            } else {
                size / face.units_per_em()
            };
            let individual = [Script::HAN, Script::HIRAGANA, Script::KATAKANA].contains(script);
            for (at, word) in words(source, individual) {
                // A word that would not be shaped alone, such as a number, is laid out as it is alone.
                let shaped = needs_shaping(word, style);
                let settings = Settings {
                    ligatures: ligatures && shaped,
                    kerning: shaped,
                    ..settings
                };
                let face = self.fonts.face(slot).expect("the selected slot is loaded");
                let extra = self.fonts.feature_list(features);
                let fragment = self.lines.words.get(&mut self.shaper, face, settings, extra, word);
                let at = (range.start + at, slot, false);
                self.place_clusters(placement, &fragment, at, (scale, wider));
            }
        }
    }

    /// Appends clusters in visual order, applying squeezing across fragment boundaries.
    #[inline]
    pub(super) fn place_clusters(
        &mut self,
        placement: &mut Placement<'_>,
        fragment: &RawShape,
        (offset, slot, rtl): (usize, u8, bool),
        (scale, wider): (f32, f32),
    ) {
        let Placement {
            size,
            pen,
            prev,
            line,
            digit,
            ..
        } = placement;
        let offset = offset as u32;
        for cluster in &fragment.clusters {
            let glyphs = &fragment.glyphs[cluster.glyphs.clone()];
            let base = cluster.base;
            let source = cluster.source.start + offset..cluster.source.end + offset;
            let mut x = *pen;
            // Right-to-left pieces are placed out of logical order: nothing squeezes against them.
            let mark = |c, glyph: Option<&ShapedGlyph>| {
                let &(id, _, _, advance) = glyph.filter(|_| !rtl && squeeze::candidate(c))?;
                Some((slot, id, advance * scale + wider))
            };
            if prev.is_some()
                && let Some(trim) = self.trim(*size, *prev, mark(base, glyphs.first()))
            {
                *pen -= trim.width;
                if trim.first {
                    x = *pen;
                    if let Some(last) = line.clusters.last_mut() {
                        last.w -= trim.width;
                    }
                }
            }
            *prev = mark(cluster.last, glyphs.last());
            let (start, glyph) = (*pen, line.glyphs.len() as u32);
            for &(id, dx, dy, advance) in glyphs {
                if cluster.marked && id == 0 {
                    continue;
                }
                line.glyphs.push(LineGlyph {
                    slot,
                    id,
                    x: *pen + dx * scale,
                    y: dy * scale,
                    base,
                });
                *pen += advance * scale;
            }
            if !base.is_whitespace() {
                *pen += wider;
            }
            if base == '\t' {
                *pen = tab_stop(start, *digit);
            }
            line.clusters.push(LineCluster {
                range: source,
                x,
                w: *pen - x,
                rtl,
                pen: start,
                glyph,
            });
        }
    }
}

/// Digits from one tab stop to the next.
const TAB_SIZE: f32 = 4.0;

/// Where a tab at `x` from the start of its line ends, `digit` being the advance of `0`: at the
/// next stop, past any closer than half a digit. Stops go by digits, as a space is too narrow to
/// make columns of in a proportional font.
pub fn tab_stop(x: f32, digit: f32) -> f32 {
    let tab = TAB_SIZE * digit;
    match tab > 0.0 {
        true => (((x + digit / 2.0) / tab).floor() + 1.0) * tab,
        false => x,
    }
}

/// Yields spaces and tabs separately. Han, Hiragana and Katakana pieces yield individual
/// characters.
fn words(text: &str, individual: bool) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = &text[at..];
        let first = rest.chars().next()?;
        let len = if individual || matches!(first, ' ' | '\t') {
            first.len_utf8()
        } else {
            rest.find([' ', '\t']).unwrap_or(rest.len())
        };
        let start = at;
        at += len;
        Some((start, &rest[..len]))
    })
}
