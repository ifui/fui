// 像素混合、插值、alpha 混合、裁剪与圆角。

#[test]
fn blend_endpoints() {
    assert_eq!(blend(0xff00_0000, 0xffff_ffff, 255), 0xffff_ffff);
    assert_eq!(blend(0xff12_3456, 0xffff_ffff, 0), 0xff12_3456);
    assert_eq!(blend(0xff12_3456, 0x00ff_ffff, 255), 0xff12_3456);

    // Half-opaque white on black gives mid grey, within 1 of 128.
    let mid = blend(0xff00_0000, 0x80ff_ffff, 255);
    assert!(((mid >> 16) & 0xff).abs_diff(128) <= 1);
}

#[test]
fn mix_matches_per_channel() {
    // Distinct channels together cover all `(src, dst, sa)`.
    for sa in 0..=255 {
        for s in 0..=255 {
            for d in 0..=255 {
                let src = s << 16 | (255 - s) << 8 | s;
                let dst = 0xff00_0000 | d << 16 | d << 8 | (255 - d);
                let want = |shift: u32| {
                    div255(((src >> shift) & 0xff) * sa + ((dst >> shift) & 0xff) * (255 - sa))
                        << shift
                };
                let want = 0xff00_0000 | want(16) | want(8) | want(0);
                assert_eq!(
                    mix(dst, src, sa),
                    want,
                    "src={src:06x} dst={dst:08x} sa={sa}"
                );
            }
        }
    }
    assert_eq!(mix(0xff12_3456, 0x00ab_cdef, 0), 0xff12_3456);
    assert_eq!(mix(0xff12_3456, 0x00ab_cdef, 255), 0xffab_cdef);
}

#[test]
fn span_loops_match_the_single_pixel_functions() {
    let row: Vec<u32> = (0..1031u32)
        .map(|i| 0xff00_0000 | ((i * 89) & 0xff) << 16 | ((i * 3) & 0xff) << 8 | ((i * 17) & 0xff))
        .collect();
    let other: Vec<u32> = row.iter().rev().copied().collect();
    let weights: Vec<u32> = (0..row.len() as u32).map(|i| i % 257).collect();
    let run = |f: &dyn Fn(&mut [u32])| {
        let mut out = row.clone();
        f(&mut out);
        out
    };
    for (color, a) in [(0x00c8_4010, 0), (0x80c8_4010, 128), (0xfe01_ff7f, 256)] {
        let sa = a.min(255);

        // A translucent fill matches per-pixel `blend`.
        let want: Vec<u32> = row.iter().map(|&p| blend(p, color, 255)).collect();
        assert_eq!(run(&|o| wide::mix_span(o, color, color >> 24)), want);
        let want: Vec<u32> = row.iter().map(|&p| mix(p, color, sa)).collect();
        assert_eq!(run(&|o| wide::mix_span(o, color, sa)), want);

        let want: Vec<u32> = other.iter().map(|&s| lerp(s, color, a)).collect();
        assert_eq!(run(&|o| wide::lerp_to_color(o, &other, color, a)), want);
        let want: Vec<u32> = (0..row.len()).map(|i| lerp(other[i], row[i], a)).collect();
        assert_eq!(run(&|o| wide::lerp_rows(o, &other, &row, a)), want);
        let want: Vec<u32> = (0..row.len()).map(|i| lerp(row[i], other[i], a)).collect();
        assert_eq!(run(&|o| wide::lerp_onto(o, &other, a)), want);
        let want: Vec<u32> = (0..row.len())
            .map(|i| lerp(row[i], lerp(row[i], other[i], weights[i]), a))
            .collect();
        let pairs = run(&|o| wide::lerp_pairs_onto(o, &row, &other, &weights, a));
        assert_eq!(pairs, want);
    }
}

#[test]
fn lerp_matches_per_channel() {
    let per_channel = |d: u32, s: u32, a: u32| {
        let ch = |shift: u32| {
            let (d, s) = ((d >> shift) & 0xff, (s >> shift) & 0xff);
            ((d * (256 - a) + s * a) >> 8) << shift
        };
        0xff00_0000 | ch(16) | ch(8) | ch(0)
    };
    let values = [0x00u32, 0x01, 0x7f, 0x80, 0xfe, 0xff];
    for &d in &values {
        for &s in &values {
            let (d, s) = (d << 16 | (255 - d) << 8 | d, s << 16 | s << 8 | (255 - s));
            for a in 0..=256 {
                assert_eq!(lerp(d, s, a), per_channel(d, s, a), "{d:x} {s:x} {a}");
            }
        }
    }
}

#[test]
fn alpha_blending_keeps_premultiplied_pixels() {
    // Over a clear canvas, a pixel becomes its color times its opacity.
    for src in [
        0xff7d_8ba3,
        0x737d_8ba3,
        0x80ff_ffff,
        0x2000_0000,
        0x00ff_0000,
    ] {
        let a = src >> 24;
        let pixel = blend_alpha(0, src, 255);
        assert_eq!(pixel >> 24, a, "{src:08x}");
        for shift in [0, 8, 16] {
            let want = div255(((src >> shift) & 0xff) * a);
            assert!(((pixel >> shift) & 0xff).abs_diff(want) <= 1, "{src:08x}");
        }
    }
    // Opaque content stays opaque.
    assert_eq!(blend_alpha(0, 0xff33_66cc, 255), 0xff33_66cc);
}

#[test]
fn blending_adds_up_the_opacity_of_what_is_there() {
    // Three quarter-opaque layers over a clear canvas, as `blend_alpha` composes them.
    let mut pixel = 0;
    for _ in 0..3 {
        pixel = blend_alpha(pixel, 0x4012_3456, 255);
    }
    assert_eq!(pixel >> 24, 148);
    // The destination's own alpha raises the result, whatever its color.
    let sum = |dst_alpha: u32| mix_alpha(dst_alpha << 24, 0x4000_0000, 128) >> 24;
    assert_eq!(sum(0), 128);
    assert_eq!(sum(128), 192);
    assert_eq!(sum(255), 255);
    // Colors composite as premultiplied: each is weighed by the coverage, then added.
    let mixed = mix_alpha(0x4020_3010, 0x4000_4080, 128);
    for shift in [0, 8, 16] {
        let (dst, src) = ((0x4020_3010 >> shift) & 0xff, (0x4000_4080 >> shift) & 0xff);
        let want = div255(dst * 127 + src * 128);
        assert!(
            ((mixed >> shift) & 0xff).abs_diff(want) <= 1,
            "shift {shift}"
        );
    }
}

#[test]
fn div255_exact() {
    for x in 0..=255 * 255 {
        assert_eq!(div255(x), (x as f32 / 255.0).round() as u32, "x={x}");
    }
}

#[test]
fn rect_is_clipped_to_canvas_and_clip() {
    let mut px = vec![0u32; 8 * 4];
    let mut c = canvas(&mut px, 8, 4);
    c.rect(IRect::new(-2, -2, 6, 4), 0xffff_0000, ALL, None, None);
    c.rect(
        IRect::new(4, 0, 10, 10),
        0xff00_ff00,
        IRect::new(5, 1, 2, 2),
        None,
        None,
    );

    assert_eq!(px[0], 0xffff_0000);
    assert_eq!(px[3], 0xffff_0000);
    assert_eq!(px[4], 0);
    assert_eq!(px[8 + 3], 0xffff_0000);
    assert_eq!(px[2 * 8], 0);
    assert_eq!(px[8 + 5], 0xff00_ff00);
    assert_eq!(px[2 * 8 + 6], 0xff00_ff00);
    assert_eq!(px[8 + 7], 0);
    assert_eq!(px[3 * 8 + 5], 0);
}

#[test]
fn stride_padding_is_untouched() {
    let mut px = vec![7u32; 6 * 2];
    let mut c = Canvas::new(&mut px, 4, 2, 6);
    c.rect(IRect::new(0, 0, 100, 100), 0xff00_00ff, ALL, None, None);
    assert_eq!(&px[4..6], &[7, 7]);
    assert_eq!(px[6], 0xff00_00ff);
}

#[test]
fn rounded_corners_are_soft() {
    let mut px = vec![0xff00_0000u32; 20 * 20];
    let mut c = canvas(&mut px, 20, 20);
    c.rounded_rect(
        IRect::new(0, 0, 20, 20),
        [8.0; 4],
        0xffff_ffff,
        ALL,
        None,
        None,
    );
    assert_eq!(px[0], 0xff00_0000);
    assert_eq!(px[10 * 20 + 10], 0xffff_ffff);
    assert_ne!(px[2 * 20 + 2], 0xffff_ffff);
}

#[test]
fn per_corner_radii_and_shadow() {
    let mut px = vec![0xff00_0000u32; 20 * 20];
    let mut c = canvas(&mut px, 20, 20);
    c.rounded_rect(
        IRect::new(0, 0, 20, 20),
        [8.0, 0.0, 0.0, 0.0],
        0xffff_ffff,
        ALL,
        None,
        None,
    );
    // Only the top left corner is rounded.
    assert_eq!(px[0], 0xff00_0000);
    assert_eq!(px[19], 0xffff_ffff);
    assert_eq!(px[19 * 20], 0xffff_ffff);
    // Trimming rounds only the top right corner.
    let mut c = canvas(&mut px, 20, 20);
    c.round_corners(
        IRect::new(0, 0, 20, 20),
        [0.0, 8.0, 0.0, 0.0],
        0xff00_0000,
        ALL,
        None,
    );
    assert_eq!(px[19], 0xff00_0000);
    assert_eq!(px[19 * 20 + 19], 0xffff_ffff);

    let mut px = vec![0xffff_ffffu32; 20 * 20];
    let mut c = canvas(&mut px, 20, 20);
    c.shadow(
        IRect::new(5, 5, 10, 10),
        [2.0, 2.0, 5.0, 0.0],
        4.0,
        0x8000_0000,
        ALL,
        None,
    );
    // Darkest at the center, fading outward, nothing beyond `blur`.
    let at = |x: usize| px[10 * 20 + x] & 0xff;
    assert!(at(10) < at(15) && at(15) < at(16) && at(16) < 0xff);
    assert_eq!(at(19), 0xff);
    // A square corner casts more shadow than a round one.
    assert!(px[15 * 20 + 4] & 0xff < px[15 * 20 + 15] & 0xff);
}

#[test]
fn skipping_what_an_opaque_card_covers_changes_nothing_you_can_see() {
    // Skipping covered pixels does not change the result.
    let draw = |covered: bool| {
        let mut px = vec![0xff20_4060u32; 40 * 40];
        let mut c = canvas(&mut px, 40, 40);
        let card = IRect::new(8, 6, 24, 26);
        let skip = covered.then(|| Covered::new(card, [5.0, 0.0, 8.0, 2.0]));
        c.rect(IRect::new(0, 0, 40, 40), 0x5900_0000, ALL, skip, None);
        c.shadow(
            IRect::new(8, 9, 24, 26),
            [5.0; 4],
            6.0,
            0x8000_0000,
            ALL,
            skip,
        );
        c.rounded_rect(
            IRect::new(7, 5, 26, 28),
            [6.0; 4],
            0x14ff_ffff,
            ALL,
            skip,
            None,
        );
        c.rounded_rect(card, [5.0, 0.0, 8.0, 2.0], 0xffee_eeee, ALL, None, None);
        px
    };
    assert_eq!(draw(true), draw(false));
}
