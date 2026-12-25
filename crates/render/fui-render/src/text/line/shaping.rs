//! 已整形行的入口、缓存查找与行整形。

use super::*;

impl GlyphCache {
    /// Passes the clusters of `text`, shaped as one line in direction `dir`, to `each`, from
    /// left to right.
    pub(crate) fn clusters(
        &mut self,
        (kind, style, size): (FontKind, FontStyle, f32),
        text: &str,
        dir: Direction,
        mut each: impl FnMut(TextCluster),
    ) {
        let line = self.line(kind, style, size, text, Some(dir));
        for cluster in &line.clusters {
            each(TextCluster {
                range: cluster.range.start as usize..cluster.range.end as usize,
                x: cluster.x,
                width: cluster.w,
                rtl: cluster.rtl,
            });
        }
    }

    /// Returns `text` shaped in direction `dir` (`None`: from content), cached.
    pub(crate) fn line(
        &mut self,
        kind: FontKind,
        style: FontStyle,
        size: f32,
        text: &str,
        dir: Option<Direction>,
    ) -> Rc<ShapedLine> {
        self.line_in((kind, style, size), text, (text, 0), dir)
    }

    pub(crate) fn line_in(
        &mut self,
        face: (FontKind, FontStyle, f32),
        text: &str,
        (context, start): (&str, usize),
        dir: Option<Direction>,
    ) -> Rc<ShapedLine> {
        self.line_cached(face, text, (context, start), dir, None, None)
    }

    /// Returns byte `range` of `text` shaped as a line of its own, in direction `dir` and with
    /// the directions its neighbours in `text` give its letters; `None` lays it out per character.
    ///
    /// A row of a wrapped paragraph is drawn this way: it is a line of its own, so its rows come
    /// one after another, yet its letters keep the order the whole paragraph resolves them to.
    pub(crate) fn line_row(
        &mut self,
        face: (FontKind, FontStyle, f32),
        text: &str,
        range: Range<usize>,
        dir: Direction,
    ) -> Option<Rc<ShapedLine>> {
        let (_, style, _) = face;
        // A row that is the whole paragraph is the line itself, which resolves its own levels.
        if range.start == 0 && range.end == text.len()
            || !needs_line(text, style, dir)
            || !needs_levels(&text[range.clone()], dir)
        {
            return None;
        }
        let mut levels = std::mem::take(&mut self.row_levels);
        self.bidi.row(text, dir, range.clone(), &mut levels);
        let digest = digest(&levels);
        let line = self.line_cached(
            face,
            &text[range.clone()],
            (text, range.start),
            Some(dir),
            Some(digest),
            Some(&levels),
        );
        self.row_levels = levels;
        Some(line)
    }

    pub(super) fn line_cached(
        &mut self,
        (kind, style, size): (FontKind, FontStyle, f32),
        text: &str,
        (context, start): (&str, usize),
        dir: Option<Direction>,
        digest: Option<u64>,
        levels: Option<&[Level]>,
    ) -> Rc<ShapedLine> {
        let (quarters, size) = crate::text::quantize(size);
        let params = (kind, style, quarters, dir);
        if let Some(found) = self.cached_line(0, params, digest, text, (context, start)) {
            return found;
        }
        if self.lines.count >= LINE_HARD_LIMIT {
            self.lines.rotate();
        }
        let line = match self.cached_line(1, params, digest, text, (context, start)) {
            Some(kept) => {
                // Moved with its text and what else was shaped from it, without an allocation.
                let [new, old] = &mut self.lines.generations;
                if !new.contains_key(text)
                    && let Some((text, lines)) = old.remove_entry(text)
                {
                    self.lines.count += lines.len();
                    new.insert(text, lines);
                    return kept;
                }
                kept
            }
            None => {
                Rc::new(self.shape_line((kind, style, size), text, (context, start), dir, levels))
            }
        };
        let entry = self.lines.generations[0].entry(text.into()).or_default();
        entry.push((params, digest, line.clone()));
        self.lines.count += 1;
        line
    }

    /// Returns a line of `generation` shaped from `text` with `params` whose punctuation fonts
    /// hold in `context`.
    pub(super) fn cached_line(
        &mut self,
        generation: usize,
        params: LineParams,
        digest: Option<u64>,
        text: &str,
        (context, start): (&str, usize),
    ) -> Option<Rc<ShapedLine>> {
        let whole = text.len() == context.len();
        let mut index = 0;
        loop {
            let line = {
                let (found, kept, line) =
                    self.lines.generations[generation].get(text)?.get(index)?;
                index += 1;
                if *found != params || *kept != digest {
                    continue;
                }
                line.clone()
            };
            if line.context.is_empty() || (whole && line.own_context) {
                return Some(line);
            }
            let (kind, style, ..) = params;
            let mut punctuation = PunctuationContext::new(context);
            let same = line.context.iter().all(|&(at, glyph)| {
                let at = at as usize;
                text[at..].chars().next().is_some_and(|c| {
                    punctuation.glyph(&mut self.fonts, (kind, style), start + at, c) == glyph
                })
            });
            if same {
                return Some(line);
            }
        }
    }

    pub(super) fn shape_line(
        &mut self,
        (kind, style, size): (FontKind, FontStyle, f32),
        text: &str,
        (context, start): (&str, usize),
        dir: Option<Direction>,
        levels: Option<&[Level]>,
    ) -> ShapedLine {
        let digit = match text.contains('\t') {
            true => self.lookup_styled(kind, style, size, '0').advance,
            false => 0.0,
        };
        let mut placement = Placement {
            digit,
            text,
            context: PunctuationContext::new(context),
            start,
            size,
            pen: 0.0,
            prev: None,
            decisions: Vec::new(),
            line: ShapedLine::default(),
        };
        let plain = levels.is_none_or(|levels| levels.iter().all(Level::is_ltr));
        if dir != Some(Direction::Rtl) && plain && text.bytes().all(|b| (b' '..=b'~').contains(&b))
        {
            // Printable ASCII in an LTR paragraph has one bidi run and no emoji sequences.
            placement.line.glyphs.reserve(text.len());
            placement.line.clusters.reserve(text.len());
            if let Some(piece) = self.ascii_piece((kind, style.italic), text) {
                self.shape_piece((kind, style), &piece, false, &mut placement);
            } else {
                self.shape_text((kind, style), 0..text.len(), false, &mut placement);
            }
        } else if let Some(levels) = levels {
            // A row of a paragraph: its runs are the row's share of the paragraph's, resolved
            // with every row of it.
            placement.line.dir = dir.unwrap_or_default();
            for run in visual_runs(levels) {
                let rtl = levels[run.start].is_rtl();
                self.shape_run((kind, style), size, text, run, rtl, &mut placement);
            }
        } else {
            let level = dir.map(|d| {
                if d.is_rtl() {
                    Level::rtl()
                } else {
                    Level::ltr()
                }
            });
            let info = BidiInfo::new(text, level);
            placement.line.dir = match info.paragraphs.first() {
                Some(p) if p.level.is_rtl() => Direction::Rtl,
                Some(_) => Direction::Ltr,
                None => dir.unwrap_or_default(),
            };
            for para in &info.paragraphs {
                let (levels, runs) = info.visual_runs(para, para.range.clone());
                for run in runs {
                    let rtl = levels[run.start].is_rtl();
                    self.shape_run((kind, style), size, text, run, rtl, &mut placement);
                }
            }
        }
        let mut line = placement.line;
        line.width = placement.pen;
        if style.spacing != 0 {
            line.apply_spacing(text, f32::from_bits(style.spacing), digit);
        }
        line.rtl = line.clusters.iter().any(|c| c.rtl);
        line.context = placement.decisions.into_boxed_slice();
        line.own_context = text.len() == context.len();
        line.last = placement.prev;
        line.glyphs.shrink_to_fit();
        line.clusters.shrink_to_fit();
        {
            let ShapedLine {
                clusters, logical, ..
            } = &mut line;
            logical.extend(0..clusters.len() as u32);
            logical.sort_unstable_by_key(|&i| clusters[i as usize].range.start);
            logical.shrink_to_fit();
        }
        line
    }

    /// Places one run of a line, left to right or right to left.
    pub(super) fn shape_run(
        &mut self,
        (kind, style): (FontKind, FontStyle),
        size: f32,
        text: &str,
        run: Range<usize>,
        rtl: bool,
        placement: &mut Placement<'_>,
    ) {
        let segments = self.segments(size, text, run);
        for i in 0..segments.len() {
            match &segments[if rtl { segments.len() - 1 - i } else { i }] {
                Segment::Emoji(range) => {
                    placement.pen = self.place_sequence(
                        size,
                        text,
                        range.clone(),
                        rtl,
                        placement.pen,
                        &mut placement.line,
                    );
                    placement.prev = None;
                }
                Segment::Text(range) => {
                    self.shape_text((kind, style), range.clone(), rtl, placement);
                }
            }
        }
    }

    /// Finds a single-font piece by resolving each distinct printable ASCII byte once.
    pub(super) fn ascii_piece(
        &mut self,
        (kind, italic): (FontKind, bool),
        text: &str,
    ) -> Option<Piece> {
        let first = text.bytes().next()?;
        let slot = self.fonts.resolve(kind, italic, char::from(first)).0;
        let mut seen = [false; 128];
        seen[usize::from(first)] = true;
        let mut latin = first.is_ascii_alphabetic();
        for b in text.bytes() {
            if !seen[usize::from(b)] {
                seen[usize::from(b)] = true;
                if self.fonts.resolve(kind, italic, char::from(b)).0 != slot {
                    return None;
                }
                latin |= b.is_ascii_alphabetic();
            }
        }
        let script = if latin { Script::LATIN } else { Script::COMMON };
        Some(Piece {
            range: 0..text.len(),
            slot,
            script,
            widen: None,
        })
    }

    /// Places the font and script pieces of one bidi text segment.
    pub(super) fn shape_text(
        &mut self,
        (kind, style): (FontKind, FontStyle),
        range: Range<usize>,
        rtl: bool,
        placement: &mut Placement<'_>,
    ) {
        let pieces = self.pieces((kind, style), placement, range);
        for i in 0..pieces.len() {
            let piece = &pieces[if rtl { pieces.len() - 1 - i } else { i }];
            self.shape_piece((kind, style), piece, rtl, placement);
        }
    }
}

/// The runs of a line with the given levels, from left to right.
///
/// Rule L2 of UAX#9: stretches of runs at the highest level down to the lowest odd one are
/// reversed. Within a run the text keeps the direction of its level.
fn visual_runs(levels: &[Level]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    if levels.is_empty() {
        return runs;
    }
    let (mut start, mut lowest, mut highest) = (0, levels[0], levels[0]);
    for (at, &level) in levels.iter().enumerate().skip(1) {
        if level != levels[start] {
            runs.push(start..at);
            start = at;
            lowest = lowest.min(level);
            highest = highest.max(level);
        }
    }
    runs.push(start..levels.len());
    let Ok(level) = lowest.new_lowest_ge_rtl() else {
        return runs;
    };
    // Stop at the lowest odd level: below it, everything runs left to right.
    while highest >= level {
        let count = runs.len();
        let mut i = 0;
        while i < count {
            if levels[runs[i].start] < highest {
                i += 1;
                continue;
            }
            let mut end = i + 1;
            while end < count && levels[runs[end].start] >= highest {
                end += 1;
            }
            runs[i..end].reverse();
            i = end;
        }
        if highest.lower(1).is_err() {
            break;
        }
    }
    runs
}

/// A number that changes with `levels`, so that a line shaped with others is shaped again.
fn digest(levels: &[Level]) -> u64 {
    levels.iter().fold(0xcbf2_9ce4_8422_2325, |hash, level| {
        (hash ^ u64::from(level.number())).wrapping_mul(0x100_0000_01b3)
    })
}
