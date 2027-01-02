//! Calibrated printing on a procedural CSA shell. Dimensions and colour
//! measurements use the same local coordinates at every display scale.
use super::{mix, Cap, Color, Surface, ESC_INSERT, R};
use std::sync::OnceLock;

// Each scanline span is (row, column, length) in little-endian u16,
// followed by one RGB measurement per point, including the soft edge.
// Unmeasured regions are transparent so the shell provides the lighting.
fn markings(red: bool) -> &'static [Color] {
    static ESC: OnceLock<Box<[Color]>> = OnceLock::new();
    static START: OnceLock<Box<[Color]>> = OnceLock::new();
    let (cache, mut data, width, height): (_, &[u8], _, _) = if red {
        (
            &ESC,
            include_bytes!("../../../assets/escape.runs"),
            560,
            560,
        )
    } else {
        (
            &START,
            include_bytes!("../../../assets/start.runs"),
            990,
            430,
        )
    };
    cache.get_or_init(move || {
        let mut pixels = vec![0; width * height];
        while !data.is_empty() {
            let word = |i: usize| u16::from_le_bytes([data[i], data[i + 1]]) as usize;
            let pos = word(0) * width + word(2);
            let len = word(4);
            let (colors, tail) = data[6..].split_at(3 * len);
            for (dst, rgb) in pixels[pos..pos + len]
                .iter_mut()
                .zip(colors.chunks_exact(3))
            {
                *dst = u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]);
            }
            data = tail;
        }
        pixels.into_boxed_slice()
    })
}

fn rounded(x: f32, y: f32, radius: f32) -> f32 {
    let a = x + radius;
    let b = y + radius;
    a.max(b).min(0.) + (a.max(0.).powi(2) + b.max(0.).powi(2)).sqrt() - radius
}

fn shell(x: f32, y: f32, red: bool) -> Color {
    let (side, end, radius, face, wall, back, front) = if red {
        let side = (x - 281.25).abs() - 228.5 + 11.25 * ((y - 262.75) / 218.).powi(2);
        let end = (y - 262.75).abs() - 220.5 + 15. * ((x - 281.25) / 224.).powi(2);
        let face = mix(0xee6042, 0xfc8162, (y - 60.) / 410.);
        let wall = if x < 280. { 0xc35f3d } else { 0xa44b2d };
        let width = if x < 280. { 38. } else { 17. };
        let wall = mix(wall, 0xee5939, (1. - side / width).max(0.).powi(2) * 0.46);
        (side, end, 74., face, wall, 0xfea881, 0x7a250a)
    } else {
        let side = (x - 498.2).abs() - 480.1 + 13.5 * ((y - 216.2) / 180.).powi(2);
        let end = (y - 216.2).abs() - 183.7 + 21. * ((x - 498.2) / 495.).powi(2);
        let face = mix(0xd1dde3, 0xe2edf3, (y - 45.) / 330.);
        let wall = mix(
            if x < 498. { 0xa6a49e } else { 0xaeafad },
            0xb8babb,
            (1. - side / 13.).max(0.).powi(2),
        );
        let back = mix(0xdcdedf, 0xe9eff2, ((x - 495.) / 495.).powi(2));
        (side, end, 51.5, face, wall, back, 0x5b584f)
    };
    let rim = rounded(side, end, radius);
    let north = (0.5 + (200. - y) / 200.).clamp(0., 1.);
    let lift = if red { 22. } else { 34. };
    let blend = (0.5 + (end - side + lift * north) / (radius * 1.9)).clamp(0., 1.);
    let blend = blend * blend * (3. - 2. * blend);
    // Warm reflected light fills the two upper corners of the red shell.
    let skirt = mix(wall, mix(front, back, north), blend);
    let skirt = if red {
        mix(skirt, 0xff6536, north * blend * (1. - blend) * 0.95)
    } else {
        skirt
    };
    let fade = if red {
        (y - 500.) / 315.
    } else {
        (y - 407.) / 145.
    };
    let skirt = mix(skirt, 0x251714, fade);
    let t = (0.5 + rim / if red { 11. } else { 7. }).clamp(0., 1.);
    let plastic = mix(face, skirt, t * t * (3. - 2. * t));
    let highlight = (1. - ((rim - if red { 4. } else { 2.3 }) / 7.).abs()).max(0.) * north * blend;
    mix(plastic, 0xffffff, highlight * if red { 0.08 } else { 0.98 })
}

pub(super) fn draw(d: &mut Surface, b: R, cap: Cap, ink: Color, pressed: bool) {
    let red = cap == Cap::RedEsc;

    let marks = markings(red);
    let (w, h) = if red { (560, 560) } else { (990, 430) };
    let bounds = b.px();
    let dx = w as f32 / (bounds.right - bounds.left).max(1) as f32;
    let dy = h as f32 / (bounds.bottom - bounds.top).max(1) as f32;
    let samples = (dy.ceil() as usize).clamp(1, 10);
    let area = (samples * samples) as u32;
    d.shade_over(b, b.h * 0.043, |u, v, behind| {
        let x = u * w as f32;
        let y = v * h as f32;
        // The long edges bow inwards between the corners of a CSA cap.
        let bow = 4. * u * (1. - u);
        let (top, bottom) = if red { (5., 3.) } else { (8., 4.) };
        let coverage = 0.5 + (y - bow * top).min(h as f32 - y - bow * bottom) / dy;
        let base = shell(x, y, red);
        let mut sum = [0u32; 3];
        for row in 0..samples {
            let sy = ((y + ((row as f32 + 0.5) / samples as f32 - 0.5) * dy) as usize).min(h - 1);
            for col in 0..samples {
                let sx =
                    ((x + ((col as f32 + 0.5) / samples as f32 - 0.5) * dx) as usize).min(w - 1);
                let mut c = marks[sy * w + sx];
                if c == 0 {
                    c = base;
                } else if red && ink != ESC_INSERT {
                    // Only the translucent insert accepts LED light.
                    let transmission = ((c >> 8 & 255) as f32 - 150.) / 100.;
                    c = mix(c, ink, transmission);
                }
                let [_, r, g, b] = c.to_be_bytes();
                sum[0] += r as u32;
                sum[1] += g as u32;
                sum[2] += b as u32;
            }
        }
        let [r, g, b] = sum.map(|c| ((c + area / 2) / area) as u8);
        let paint = u32::from_be_bytes([0, r, g, b]);
        let paint = if pressed {
            mix(paint, 0x303038, 0.43)
        } else {
            paint
        };
        mix(behind, paint, coverage)
    });
}

#[test]
fn six_chevrons_and_four_breaks_in_the_escape_frame() {
    let marks = markings(true);
    let white = |x: usize| (marks[266 * 560 + x] >> 8 & 255) > 185;
    let tips: Vec<_> = (180..390).filter(|&x| white(x) && !white(x - 1)).collect();
    assert_eq!(tips, [200, 233, 266, 299, 332, 365]);
    for sx in [-1, 1] {
        for sy in [-1, 1] {
            for offset in [-10, 0, 10] {
                let x = 286 + sx * (131 + offset);
                let y = 265 + sy * (131 - offset);
                let c = marks[(y * 560 + x) as usize];
                assert_eq!(c != 0 && (c >> 8 & 255) < 73, offset != 0);
            }
        }
    }
}

#[test]
fn start_has_four_hollow_slots_and_separate_letters() {
    let marks = markings(false);
    let printed = |x: usize, y: usize| {
        let c = marks[y * 990 + x];
        c != 0 && (c >> 8 & 255) < 192
    };
    // Inclusive ink spans through each slot, measured on the aligned photo.
    for ((x, y), horizontal, vertical) in [
        ((122, 117), [80..=91, 153..=166], [73..=85, 148..=160]),
        ((887, 117), [847..=857, 920..=931], [75..=86, 150..=161]),
        ((122, 294), [75..=83, 150..=162], [249..=257, 323..=332]),
        ((887, 294), [844..=855, 919..=928], [251..=261, 328..=337]),
    ] {
        for column in x - 64..=x + 64 {
            assert_eq!(
                printed(column, y),
                horizontal.iter().any(|span| span.contains(&column)),
                "horizontal slot edge at ({column}, {y})"
            );
        }
        for row in y - 64..=y + 64 {
            assert_eq!(
                printed(x, row),
                vertical.iter().any(|span| span.contains(&row)),
                "vertical slot edge at ({x}, {row})"
            );
        }
    }
    for x in [332, 450, 570, 692] {
        assert!((155..266).all(|y| !printed(x, y)));
    }
    assert!(printed(466, 166) && !printed(457, 158));
    assert!(printed(677, 261) && !printed(641, 261));
}
