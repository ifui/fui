// 描边、路径、覆盖率、分层填充与阴影。

#[test]
fn strokes_blend_once_where_they_cross() {
    let mut px = vec![0xff00_0000u32; 20 * 20];
    let mut c = canvas(&mut px, 20, 20);
    let cross = [
        Stroke::Line(2.0, 10.0, 18.0, 10.0),
        Stroke::Line(10.0, 2.0, 10.0, 18.0),
    ];
    c.stroke(
        &cross,
        2.0,
        1.0,
        (0, 0),
        0x80ff_ffff,
        ALL,
        &mut VectorScratch::default(),
    );
    // A crossing blends only once; distant pixels are untouched.
    assert_eq!(px[10 * 20 + 10], px[10 * 20 + 4]);
    assert_ne!(px[10 * 20 + 4], 0xff00_0000);
    assert_eq!(px[4 * 20 + 4], 0xff00_0000);

    let mut px = vec![0xff00_0000u32; 20 * 20];
    let mut c = canvas(&mut px, 20, 20);
    c.stroke(
        &[Stroke::Circle(10.0, 10.0, 6.0)],
        2.0,
        1.0,
        (0, 0),
        0xffff_ffff,
        ALL,
        &mut VectorScratch::default(),
    );
    assert_eq!(px[10 * 20 + 15], 0xffff_ffff);
    assert_eq!(px[10 * 20 + 10], 0xff00_0000);

    let mut px = vec![0xff00_0000u32; 20 * 20];
    let mut c = canvas(&mut px, 20, 20);
    let upper = Stroke::Arc(10.0, 10.0, 6.0, -std::f32::consts::PI, 0.0);
    c.stroke(
        &[upper],
        2.0,
        1.0,
        (0, 0),
        0xffff_ffff,
        ALL,
        &mut VectorScratch::default(),
    );
    // Only the upper half is drawn.
    assert_eq!(px[4 * 20 + 10], 0xffff_ffff);
    assert_eq!(px[16 * 20 + 10], 0xff00_0000);
}

#[test]
fn arcs_draw_the_same_any_number_of_turns_around() {
    use std::f32::consts::PI;
    let render = |shape: Stroke| {
        let mut px = vec![0xff00_0000u32; 32 * 32];
        let mut c = canvas(&mut px, 32, 32);
        let mut scratch = VectorScratch::default();
        c.stroke(
            &[shape],
            2.5,
            1.0,
            (0, 0),
            0xffff_ffff,
            IRect::new(0, 0, 32, 32),
            &mut scratch,
        );
        px
    };
    let arc = |from: f32, to: f32| Stroke::Arc(16.0, 16.0, 10.0, from, to);
    // The lower half, as a spinner draws it turns on: its body, not only its ends.
    let base = render(arc(0.0, PI));
    for (from, to) in [(4.0 * PI, 5.0 * PI), (-4.0 * PI, -3.0 * PI)] {
        let shifted = render(arc(from, to));
        // `f32` at 5π moves the ends by about 1e-6 px: a coverage step at most.
        let near = |(a, b): (&u32, &u32)| (a & 0xff).abs_diff(b & 0xff) <= 1;
        assert!(shifted.iter().zip(&base).all(near), "[{from}, {to}]");
        assert_eq!(shifted[26 * 32 + 16], 0xffff_ffff);
    }
}

#[test]
fn strokes_of_no_length_draw_their_round_ends() {
    use std::f32::consts::PI;
    // A dot of the "more" icon at 16 px, a circle of no radius and a line of no length, each
    // alone, so that nothing else covers where it should be.
    let dots = [
        Stroke::Circle(8.3, 8.6, 0.0067),
        Stroke::Circle(8.3, 8.6, 0.0),
        Stroke::Line(8.3, 8.6, 8.3, 8.6),
    ];
    let mut scratch = VectorScratch::default();
    let mut mask = |shapes: &[Stroke], scale: f32| {
        let area = stroke_area(shapes, 2.0, scale).unwrap();
        crate::vector::rasterize_stroke_mask(shapes, 2.0, scale, area, &mut scratch)
    };
    for scale in [1.0, 1.25, 1.5, 2.0] {
        for dot in dots {
            let ink: f32 = mask(&[dot], scale).iter().map(|&a| f32::from(a) / 255.0).sum();
            let disc = PI * scale * scale;
            assert!((ink / disc - 1.0).abs() < 0.2, "{dot:?} ×{scale}: {ink}");
        }
    }
}

#[test]
fn strokes_that_meet_are_no_heavier_than_one() {
    // A line, and the same one in two pieces with a dot where they meet: their round ends
    // overlap, which must not darken the edges there.
    let one = [Stroke::Line(2.0, 6.3, 20.0, 6.3)];
    let pieces = [
        Stroke::Line(2.0, 6.3, 11.4, 6.3),
        Stroke::Line(11.4, 6.3, 11.4, 6.3),
        Stroke::Line(11.4, 6.3, 20.0, 6.3),
    ];
    let mut scratch = VectorScratch::default();
    for scale in [1.0, 1.25, 2.0] {
        let area = stroke_area(&one, 1.33, scale).unwrap();
        let mut mask = |shapes: &[Stroke]| {
            crate::vector::rasterize_stroke_mask(shapes, 1.33, scale, area, &mut scratch)
        };
        let (whole, joined) = (mask(&one), mask(&pieces));
        // Round ends may leave the joint a shade lighter, never darker.
        let pairs = || whole.iter().zip(&joined);
        let darker = pairs().map(|(&a, &b)| b.saturating_sub(a)).max();
        let lighter = pairs().map(|(&a, &b)| a.saturating_sub(b)).max();
        assert!(
            darker <= Some(2) && lighter <= Some(16),
            "×{scale}: {darker:?} {lighter:?}"
        );
    }
}

#[test]
fn rounded_rect_spans_match_pixel_by_pixel() {
    // Matches a per-pixel test, including oversized radii, translucency and partial cover.
    let reference = |area: IRect, radii: [f32; 4], color: u32, covered: Option<Covered>| {
        let mut px = vec![0xff20_4060u32; 30 * 30];
        let limit = ((area.x1 - area.x0).min(area.y1 - area.y0) as f32 / 2.0).max(0.0);
        let radii = radii.map(|r| r.clamp(0.0, limit));
        let r_max = radii.iter().copied().fold(0.0, f32::max).ceil() as i32;
        let center = (
            (area.x0 + area.x1) as f32 / 2.0,
            (area.y0 + area.y1) as f32 / 2.0,
        );
        let v = area.intersect(IRect::new(0, 0, 30, 30));
        for y in v.y0..v.y1 {
            let py = y as f32 + 0.5;
            let solid = if y >= area.y0 + r_max && y < area.y1 - r_max {
                i32::MIN..i32::MAX
            } else {
                area.x0 + r_max..area.x1 - r_max
            };
            for (a, b) in uncovered(v, covered, y) {
                for x in a..b {
                    let p = &mut px[y as usize * 30 + x as usize];
                    if solid.contains(&x) {
                        *p = blend(*p, color, 255);
                        continue;
                    }
                    let px = x as f32 + 0.5;
                    let r = corner_radius(radii, px < center.0, py < center.1);
                    let cov = rounded_coverage(area, r, x, y);
                    if cov > 0 {
                        *p = blend(*p, color, cov);
                    }
                }
            }
        }
        px
    };
    let cases = [
        (IRect::new(2, 3, 21, 17), [6.0, 2.0, 0.0, 4.5]),
        (IRect::new(4, 4, 5, 12), [4.0; 4]),
        (IRect::new(-3, 1, 30, 25), [7.0; 4]),
    ];
    for (area, radii) in cases {
        for color in [0xffee_eeee, 0x80ff_ffff] {
            for covered in [None, Some(Covered::new(IRect::new(6, 6, 12, 14), [3.0; 4]))] {
                let mut px = vec![0xff20_4060u32; 30 * 30];
                canvas(&mut px, 30, 30).rounded_rect(area, radii, color, ALL, covered, None);
                let want = reference(area, radii, color, covered);
                assert!(px == want, "{area:?} {radii:?} {color:08x}");
            }
        }
    }
}

#[test]
fn coverage_is_clipped_against_its_own_origin() {
    let mut px = vec![0xff00_0000u32; 4 * 4];
    let data = [255, 0, 0, 255];
    canvas(&mut px, 4, 4).coverage(IRect::new(-1, -1, 2, 2), &data, 0xffff_ffff, ALL);
    assert_eq!(px[0], 0xffff_ffff);
    assert_eq!(px[1], 0xff00_0000);
}

#[test]
fn fill_except_leaves_the_covered_block_alone() {
    let (w, h) = (8, 6);
    let mut px = vec![7; w * h];
    let area = IRect {
        x0: 2,
        y0: 1,
        x1: 6,
        y1: 4,
    };
    canvas(&mut px, w, h).fill_except(0x123456, Some(Covered::new(area, [0.0; 4])));
    for y in 0..h {
        for x in 0..w {
            let inside = (2..6).contains(&x) && (1..4).contains(&y);
            let want = if inside { 7 } else { 0xff12_3456 };
            assert_eq!(px[y * w + x], want, "({x}, {y})");
        }
    }
    // With nothing to skip, same as `fill`.
    canvas(&mut px, w, h).fill_except(0x123456, None);
    assert!(px.iter().all(|&p| p == 0xff12_3456));
}

#[test]
fn layered_fill_matches_filling_then_drawing_each_rect() {
    let rect = |x0, y0, x1, y1| IRect { x0, y0, x1, y1 };
    let rects = [
        (rect(1, 1, 4, 6), 0xff11_1111),
        // Overlaps the previous one; alpha is not `0xff`.
        (rect(3, 0, 9, 3), 0x0022_2222),
        // Off canvas.
        (rect(-5, 5, 30, 40), 0xff33_3333),
        // Empty, and entirely outside.
        (rect(4, 4, 4, 6), 0xff44_4444),
        (rect(-8, 0, 0, 7), 0xff55_5555),
    ];
    // Stride exceeds width; `short` drops the last row's padding.
    let (w, h, stride) = (9, 7, 12);
    for (count, short) in [(5, false), (5, true), (1, false), (0, false)] {
        let len = stride * h - if short { stride - w } else { 0 };
        let rects = &rects[..count];
        let mut want = vec![7; len];
        let mut c = Canvas::new(&mut want, w, h, stride);
        c.fill(0x123456);
        for &(area, color) in rects {
            c.rect(area, color | 0xff00_0000, ALL, None, None);
        }
        let mut got = vec![7; len];
        let mut c = Canvas::new(&mut got, w, h, stride);
        c.fill_layered(0x123456, rects);
        assert_eq!(got, want, "{count} rects, short = {short}");
    }
    canvas(&mut [], 0, 4).fill_layered(0x123456, &rects);
}

#[test]
fn shadows_blend_their_flat_parts_as_each_pixel_would() {
    // Wide enough for spans worth batching on every target.
    let (w, h) = (320, 48);
    let areas = [
        IRect::new(2, 3, 300, 30),
        IRect::new(-5, -4, 290, 25),
        IRect::new(0, 0, 320, 48),
    ];
    let holes = [None, Some(Covered::new(IRect::new(6, 8, 22, 26), [4.0; 4]))];
    for (alpha, area, radius, blur, covered) in (areas.into_iter())
        .flat_map(|a| [0.0, 8.0].map(|r| (a, r)))
        .flat_map(|(a, r)| [1.0, 6.0].map(|b| (a, r, b)))
        .flat_map(|(a, r, b)| holes.map(|c| (a, r, b, c)))
        .flat_map(|(a, r, b, c)| [false, true].map(|alpha| (alpha, a, r, b, c)))
    {
        let shadow = |px: &mut [u32], clip: IRect| {
            let mut c = canvas(px, w, h);
            c.alpha = alpha;
            c.shadow(area, [radius; 4], blur, 0x8012_3456, clip, covered);
        };
        // In columns narrower than a span worth batching, each pixel blends on its own.
        let mut want = vec![0xff20_4060u32; w * h];
        for x in (0..w as i32).step_by(8) {
            shadow(&mut want, IRect::new(x, 0, 8, h as i32));
        }
        let mut got = vec![0xff20_4060u32; w * h];
        shadow(&mut got, ALL);
        let case = format!("alpha {alpha}, {area:?}, radius {radius}, blur {blur}, {covered:?}");
        assert!(got == want, "{case}");
    }
}
