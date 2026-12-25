//! Color picker: a button showing the color, and a panel to choose another.

mod view;

use fui_render::{Color, Rect};

use super::{Element, Kind, Painter, Ui, Widget};
use crate::element::Content;
use crate::input::{Key, KeySet};
use crate::layout::{FLOAT_GAP, Place};
use crate::style::{Sizing, Style};

/// The keys the focused area claims; the bars also take Home and End.
const AREA_KEYS: KeySet = KeySet::of(&[Key::Left, Key::Right, Key::Up, Key::Down]);
const BAR_KEYS: KeySet = AREA_KEYS.union(KeySet::of(&[Key::Home, Key::End]));

/// Size of the saturation and brightness area, in logical pixels.
const AREA: (f32, f32) = (224.0, 140.0);
/// Thickness of the hue and opacity bars; their knobs stand out above and below.
const BAR: f32 = 10.0;
/// Radius of the knob that marks the chosen place.
const KNOB: f32 = 8.0;
/// Side of a preset swatch.
const SWATCH: f32 = 20.0;

/// A color picker made by [`Ui::color_picker`], set up through [`Element`].
///
/// # Examples
///
/// ```
/// # use fui::Color;
/// # let mut accent = Color::hex(0x2563eb);
/// # fui::doctest::show(move |ui| {
/// if ui.color_picker(&mut accent).changed() {
///     // Use the new color.
/// }
/// # });
/// ```
#[derive(Debug)]
pub struct ColorPicker<'v> {
    value: &'v mut Color,
    alpha: bool,
    presets: &'v [Color],
}

impl<'a> Ui<'a> {
    /// A color picker for `value`: a button showing the color and its hex code, which opens a
    /// panel to choose another by saturation and brightness, by hue, or by typing a hex code.
    ///
    /// In the panel the area and each bar are a Tab stop. On the area Left and Right change the
    /// saturation and Up and Down the brightness, by 1%; on a bar the arrows move by 1% or 1° of
    /// hue, and Home and End go to the ends. Shift moves ten times as far. Presets are buttons.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Color;
    /// # let mut color = Color::hex(0x16a34a);
    /// # fui::doctest::show(move |ui| {
    /// ui.color_picker(&mut color);
    /// # });
    /// ```
    pub fn color_picker<'u>(
        &'u mut self,
        value: &'u mut Color,
    ) -> Element<'u, 'a, ColorPicker<'u>> {
        let picker = ColorPicker {
            value,
            alpha: false,
            presets: &[],
        };
        Element::new(self, picker)
    }
}

impl<'u> Element<'u, '_, ColorPicker<'u>> {
    /// Adds a bar for the opacity, and shows it in the hex code as two more digits.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Color;
    /// # let mut shade = Color::hex(0x000000).alpha(0.4);
    /// # fui::doctest::show(move |ui| {
    /// ui.color_picker(&mut shade).alpha();
    /// # });
    /// ```
    pub fn alpha(self) -> Self {
        self.with(|c| c.alpha = true)
    }

    /// Colors offered as swatches under the hex code; a click chooses one.
    ///
    /// # Examples
    ///
    /// ```
    /// # use fui::Color;
    /// # let mut tag = Color::hex(0xdc2626);
    /// # fui::doctest::show(move |ui| {
    /// let presets = [Color::hex(0xdc2626), Color::hex(0x16a34a), Color::hex(0x2563eb)];
    /// ui.color_picker(&mut tag).presets(&presets);
    /// # });
    /// ```
    pub fn presets(self, colors: &'u [Color]) -> Self {
        self.with(|c| c.presets = colors)
    }
}

/// A color as hue (0–360), saturation and brightness (0–1), kept beside the color it came from:
/// a gray has no hue of its own, and must not lose the one being edited.
#[derive(Clone, Copy)]
struct Hsv {
    /// The color these stand for, as `0xRRGGBB`.
    key: u32,
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn of(color: Color) -> Hsv {
        let (r, g, b) = (color.r, color.g, color.b);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let delta = max - min;
        let h = if delta <= 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let s = if max <= 0.0 { 0.0 } else { delta / max };
        Hsv {
            key: key(color),
            h,
            s,
            v: max,
        }
    }

    fn color(self) -> Color {
        hsv(self.h, self.s, self.v)
    }
}

/// A color as `#RRGGBB`, followed by an opacity as `AA` when there is one.
struct Hex(Color, Option<f32>);

impl std::fmt::Display for Hex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:06X}", key(self.0))?;
        match self.1 {
            Some(opacity) => write!(f, "{:02X}", byte(opacity)),
            None => Ok(()),
        }
    }
}

fn hsv(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    Color {
        r: r + m,
        g: g + m,
        b: b + m,
        a: 1.0,
    }
}

fn byte(channel: f32) -> u32 {
    (channel.clamp(0.0, 1.0) * 255.0).round() as u32
}

/// The color as `0xRRGGBB`.
fn key(color: Color) -> u32 {
    byte(color.r) << 16 | byte(color.g) << 8 | byte(color.b)
}

/// Reads `RGB`, `RRGGBB` or `RRGGBBAA`, with or without `#`; the opacity only with eight digits.
fn parse(text: &str) -> Option<(Color, Option<f32>)> {
    let digits = text.trim().trim_start_matches('#');
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        3 => {
            let wide = |n: u32| (n & 0xf) * 0x11;
            let rgb = wide(value >> 8) << 16 | wide(value >> 4) << 8 | wide(value);
            Some((Color::hex(rgb), None))
        }
        6 => Some((Color::hex(value), None)),
        8 => Some((Color::hex(value >> 8), Some((value & 0xff) as f32 / 255.0))),
        _ => None,
    }
}

/// A knob at `at`: the chosen `color` in a white disc, with a soft edge so that it shows on any
/// color.
fn knob(p: &mut Painter<'_>, at: (f32, f32), color: Color) {
    let disc = |r: f32| Rect::new(at.0 - r, at.1 - r, 2.0 * r, 2.0 * r);
    p.rounded(
        disc(KNOB + 1.0),
        KNOB + 1.0,
        Color::hex(0x000000).alpha(0.18),
    );
    p.rounded(disc(KNOB), KNOB, Color::hex(0xffffff));
    p.rounded(disc(KNOB - 3.0), KNOB - 3.0, color.alpha(1.0));
}

/// Rounds the corners of `rect`, drawn square, by covering them with `around`: a drawing has no
/// clip of its own. In half-pixel rows, which are whole pixels on a dense display.
fn round_corners(p: &mut Painter<'_>, rect: Rect, radius: f32, around: Color) {
    const STEP: f32 = 0.5;
    let rows = (radius / STEP).ceil() as usize;
    for row in 0..rows {
        let y = row as f32 * STEP;
        // How far in the arc is at the middle of this row.
        let up = radius - y - STEP / 2.0;
        let cut = radius - (radius * radius - up * up).max(0.0).sqrt();
        if cut <= 0.0 {
            continue;
        }
        for (top, left) in [(true, true), (true, false), (false, true), (false, false)] {
            let x = if left { rect.x } else { rect.right() - cut };
            let y = if top {
                rect.y + y
            } else {
                rect.bottom() - y - STEP
            };
            p.rect(Rect::new(x, y, cut, STEP), around);
        }
    }
}

/// What a bar sets, for keys and assistive technology.
struct Channel {
    label: &'static str,
    /// The value at the bar's end, in the units the keys step by: 360° of hue or 100%.
    max: f32,
}

impl Ui<'_> {
    /// Where arrow keys move a point `at` (0–1 on each axis) of an area with `steps` across, ten
    /// times as far with Shift; `None` if they do not. A `bar` moves along x with every arrow,
    /// as a slider does, and goes to its ends with Home and End.
    fn nudged(&self, at: (f32, f32), steps: f32, bar: bool) -> Option<(f32, f32)> {
        let step = if self.ctx.input.shift { 10.0 } else { 1.0 } / steps;
        let (mut x, mut y) = at;
        for &key in self.ctx.input.widget_keys() {
            match key {
                Key::Left => x -= step,
                Key::Right => x += step,
                Key::Down if bar => x -= step,
                Key::Up if bar => x += step,
                Key::Down => y -= step,
                Key::Up => y += step,
                Key::Home if bar => x = 0.0,
                Key::End if bar => x = 1.0,
                _ => {}
            }
        }
        let moved = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
        (moved != at).then_some(moved)
    }

    /// Makes the canvas just declared the Tab stop `id`, and describes it as a slider named
    /// `label` at `value` of (value, max), stepping by 1.
    fn color_slider(
        &mut self,
        id: crate::id::Id,
        label: &str,
        value: (f32, f32),
    ) -> Option<&mut crate::access::Access> {
        let &(_, node) = self.ctx.widgets.last()?;
        let disabled = self.disabled;
        self.focus_order(id, node);
        let label = self.push_text(label);
        let access = self.describe(id, node, accesskit::Role::Slider);
        (access.label, access.disabled) = (label, disabled);
        access.numeric = Some((value.0.into(), 0.0, value.1.into(), Some(1.0)));
        Some(access)
    }

    /// A bar the pointer drags along and arrow keys move: returns where it was put, from 0 to 1,
    /// if it was.
    fn color_bar(
        &mut self,
        at: f32,
        column: impl Fn(f32) -> Color,
        checked: bool,
        channel: Channel,
    ) -> Option<f32> {
        let t = self.ctx.theme;
        let surface = t.surface;
        let id = self.peek_id(Kind::Canvas);
        let before = self.respond(id);
        let (focused, ring) = self.take_focus(id, BAR_KEYS);
        self.grab(&before);
        let mut moved = None;
        if focused && let Some((x, _)) = self.nudged((at, 0.0), channel.max, true) {
            moved = Some(x);
        }
        let rect = before.last_rect;
        if before.pressed
            && rect.w > 0.0
            && let Some((x, _)) = self.ctx.input.pointer
        {
            moved = Some(((x - rect.x) / rect.w).clamp(0.0, 1.0));
        }
        let at = moved.unwrap_or(at);
        // The ring goes around the whole bar, knob included, as a drawing cannot draw past its
        // edges.
        let around = Style::default().rounded(KNOB).focus_ring(&t, ring);
        self.open(around, Content::Box);
        self.canvas(AREA.0, 2.0 * KNOB).paint(|p| {
            let (w, full) = p.size();
            // The bar, in the middle of the knob's height.
            let (top, h) = ((full - BAR) / 2.0, BAR);
            if checked {
                // What shows through a translucent color.
                let (light, dark) = (Color::hex(0xffffff), Color::hex(0xd4d4d8));
                let cell = h / 2.0;
                let mut x = 0.0;
                let mut odd = false;
                while x < w {
                    let width = cell.min(w - x);
                    let (upper, lower) = if odd { (dark, light) } else { (light, dark) };
                    p.rect(Rect::new(x, top, width, cell), upper);
                    p.rect(Rect::new(x, top + cell, width, cell), lower);
                    (x, odd) = (x + cell, !odd);
                }
            }
            let columns = w.ceil().max(1.0) as usize;
            for i in 0..columns {
                let t = i as f32 / (columns - 1).max(1) as f32;
                p.rect(Rect::new(i as f32, top, 1.0, h), column(t));
            }
            round_corners(p, Rect::new(0.0, top, w, h), h / 2.0, surface);
            let x = (at * w).clamp(KNOB, (w - KNOB).max(KNOB));
            knob(p, (x, full / 2.0), column(at));
        });
        self.ctx.tree.close();
        self.color_slider(id, channel.label, (at * channel.max, channel.max));
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_survive_the_trip_through_hue_saturation_and_brightness() {
        for rgb in [
            0x000000, 0xffffff, 0x2563eb, 0xdc2626, 0x16a34a, 0x808080, 0xf59e0b,
        ] {
            assert_eq!(key(Hsv::of(Color::hex(rgb)).color()), rgb, "{rgb:06x}");
        }
    }

    #[test]
    fn hex_codes_are_read_in_three_six_and_eight_digits() {
        assert_eq!(
            parse("#fff").map(|(c, a)| (key(c), a)),
            Some((0xffffff, None))
        );
        assert_eq!(
            parse("2563EB").map(|(c, a)| (key(c), a)),
            Some((0x2563eb, None))
        );
        let (color, opacity) = parse("#00000080").unwrap();
        assert_eq!(key(color), 0);
        assert!((opacity.unwrap() - 0.5).abs() < 0.01);
        assert_eq!(parse("#12"), None);
        assert_eq!(parse("#zzzzzz"), None);
    }
}
