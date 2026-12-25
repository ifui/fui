//! PNG 扫描线解码：块头解析、行滤波还原、像素解包与 Adam7 交错扫描。

use super::*;

pub(super) struct Header {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) depth: u8,
    pub(super) color: u8,
    pub(super) interlaced: bool,
}

impl Header {
    pub(super) fn read(data: &[u8]) -> Option<Header> {
        let number = |at: usize| Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?));
        let header = Header {
            width: number(0)?,
            height: number(4)?,
            depth: *data.get(8)?,
            color: *data.get(9)?,
            interlaced: *data.get(12)? == 1,
        };
        let valid = match header.color {
            0 => matches!(header.depth, 1 | 2 | 4 | 8 | 16),
            3 => matches!(header.depth, 1 | 2 | 4 | 8),
            2 | 4 | 6 => matches!(header.depth, 8 | 16),
            _ => false,
        };
        (valid && header.width > 0 && header.height > 0).then_some(header)
    }

    /// Copies an unfiltered `line` of 8-bit RGBA, or RGB without a transparent color, into
    /// `rgba`, as most images are, and returns whether it did; other lines go pixel by pixel.
    pub(super) fn copies(&self, line: &[u8], keyed: bool, rgba: &mut [u8]) -> bool {
        match (self.color, self.depth) {
            (6, 8) => rgba.copy_from_slice(line),
            (2, 8) if !keyed => {
                for (out, &[r, g, b]) in
                    rgba.as_chunks_mut::<4>().0.iter_mut().zip(line.as_chunks::<3>().0)
                {
                    *out = [r, g, b, 255];
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn channels(&self) -> usize {
        match self.color {
            2 => 3,
            4 => 2,
            6 => 4,
            _ => 1,
        }
    }

    pub(super) fn bits_per_pixel(&self) -> usize {
        self.channels() * usize::from(self.depth)
    }

    /// The byte distance to the pixel a filter refers to: at least one.
    pub(super) fn bytes_per_pixel(&self) -> usize {
        self.bits_per_pixel().div_ceil(8)
    }

    pub(super) fn passes(&self) -> &'static [Pass] {
        if self.interlaced {
            &ADAM7
        } else {
            &[Pass::WHOLE]
        }
    }

    /// Pixel `column` of an unfiltered `line`, as straight RGBA.
    pub(super) fn pixel(
        &self,
        line: &[u8],
        column: usize,
        palette: &[u8],
        alpha: &[u8],
    ) -> Option<[u8; 4]> {
        let depth = usize::from(self.depth);
        // A sample: the high byte of 16 bits, or bits scaled to 8.
        let sample = |index: usize| -> Option<u16> {
            if depth == 16 {
                let at = index * 2;
                return Some(u16::from_be_bytes([*line.get(at)?, *line.get(at + 1)?]));
            }
            let bit = index * depth;
            let byte = *line.get(bit / 8)?;
            Some(u16::from(byte >> (8 - depth - bit % 8)) & ((1 << depth) - 1))
        };
        let channels = self.channels();
        let first = column * channels;
        let to_8 = |value: u16| match depth {
            16 => (value >> 8) as u8,
            _ => (u32::from(value) * 255 / ((1 << depth) - 1)) as u8,
        };
        // `tRNS` gives one transparent color for gray and RGB images, in their bit depth.
        let keyed = |values: &[u16]| {
            let key = alpha.as_chunks::<2>().0.iter().map(|&b| u16::from_be_bytes(b));
            alpha.len() == values.len() * 2 && key.eq(values.iter().copied())
        };
        Some(match self.color {
            0 => {
                let gray = sample(first)?;
                let a = if keyed(&[gray]) { 0 } else { 255 };
                let g = to_8(gray);
                [g, g, g, a]
            }
            2 => {
                let rgb = [sample(first)?, sample(first + 1)?, sample(first + 2)?];
                let a = if keyed(&rgb) { 0 } else { 255 };
                [to_8(rgb[0]), to_8(rgb[1]), to_8(rgb[2]), a]
            }
            3 => {
                let index = usize::from(sample(first)?);
                let rgb = palette.get(index * 3..index * 3 + 3)?;
                [
                    rgb[0],
                    rgb[1],
                    rgb[2],
                    alpha.get(index).copied().unwrap_or(255),
                ]
            }
            4 => {
                let g = to_8(sample(first)?);
                [g, g, g, to_8(sample(first + 1)?)]
            }
            _ => [
                to_8(sample(first)?),
                to_8(sample(first + 1)?),
                to_8(sample(first + 2)?),
                to_8(sample(first + 3)?),
            ],
        })
    }
}

/// Reverses the filter `kind` of `line` in place, given the unfiltered line above.
pub(super) fn unfilter(kind: u8, line: &mut [u8], above: &[u8], step: usize) -> Option<()> {
    if kind > 4 {
        return None;
    }
    for at in 0..line.len() {
        let left = if at >= step { line[at - step] } else { 0 };
        let corner = if at >= step { above[at - step] } else { 0 };
        line[at] = line[at].wrapping_add(predict(kind, left, above[at], corner));
    }
    Some(())
}

pub(super) fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let estimate = i16::from(left) + i16::from(up) - i16::from(corner);
    let distance = |value: u8| (estimate - i16::from(value)).abs();
    let (a, b, c) = (distance(left), distance(up), distance(corner));
    if a <= b && a <= c {
        left
    } else if b <= c {
        up
    } else {
        corner
    }
}

/// The pixels of one pass: every `step` from `start`, in columns and rows.
pub(super) struct Pass {
    pub(super) start: (usize, usize),
    pub(super) step: (usize, usize),
}

impl Pass {
    pub(super) const WHOLE: Pass = Pass {
        start: (0, 0),
        step: (1, 1),
    };

    /// The pass's columns and rows in an image of `width` × `height`.
    pub(super) fn size(&self, width: usize, height: usize) -> (usize, usize) {
        let count =
            |length: usize, start: usize, step: usize| length.saturating_sub(start).div_ceil(step);
        (
            count(width, self.start.0, self.step.0),
            count(height, self.start.1, self.step.1),
        )
    }

    /// The image position of pixel `column` of pass row `row`.
    pub(super) fn at(&self, column: usize, row: usize) -> (usize, usize) {
        (
            self.start.0 + column * self.step.0,
            self.start.1 + row * self.step.1,
        )
    }
}

pub(super) const ADAM7: [Pass; 7] = [
    Pass {
        start: (0, 0),
        step: (8, 8),
    },
    Pass {
        start: (4, 0),
        step: (8, 8),
    },
    Pass {
        start: (0, 4),
        step: (4, 8),
    },
    Pass {
        start: (2, 0),
        step: (4, 4),
    },
    Pass {
        start: (0, 2),
        step: (2, 4),
    },
    Pass {
        start: (1, 0),
        step: (2, 2),
    },
    Pass {
        start: (0, 1),
        step: (1, 2),
    },
];
