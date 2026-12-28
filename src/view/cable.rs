//! Projected centerlines traced in the reference photo, in pixels.
//! One key pitch is 148 px. The plug meets the case at (720, 879).
use crate::draw::{mix, r, Surface, R};

const PITCH: f32 = 148.;
const RADIUS: f32 = 15.5;
pub(super) const HEIGHT: f32 = (879. - 189. + RADIUS) / PITCH;

// Each pair is the top of a turn and its low point on the far side.
// The near side climbs rightward from there to the next top.
const TURNS: [(f32, f32, f32, f32); 21] = [
    (731., 189., 738., 297.),
    (763., 193., 769., 301.),
    (794., 197., 801., 304.),
    (825., 200., 832., 309.),
    (855., 206., 863., 312.),
    (885., 208., 894., 313.),
    (915., 209., 925., 314.),
    (945., 209., 956., 314.),
    (976., 209., 987., 313.),
    (1007., 208., 1017., 313.),
    (1037., 208., 1048., 313.),
    (1068., 206., 1078., 312.),
    (1099., 204., 1109., 311.),
    (1130., 205., 1140., 312.),
    (1161., 204., 1171., 312.),
    (1192., 203., 1202., 312.),
    (1224., 205., 1233., 312.),
    (1255., 204., 1264., 311.),
    (1286., 203., 1295., 311.),
    (1318., 203., 1326., 310.),
    (1350., 202., 1357., 309.),
];

pub(super) fn draw(d: &mut Surface, board: R, unit: f32, top: f32) {
    if unit <= 0. {
        return;
    }
    let scale = unit / PITCH;
    // Just right of F7's center.
    let port = board.x + 9.86 * unit;
    let x = |u: f32| port + (u - 720.) * scale;
    let y = |v: f32| board.y + (v - 879.) * scale;
    let radius = RADIUS * scale;
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();

    // The raised coil casts a wider, softer shadow than the straight lead.
    for (left, right, start, end, blur) in [
        (735., 1360., 242., 312., 61.),
        (709., 723., 270., 768., 26.),
        (692., 759., 793., 879., 22.),
    ] {
        let spread = blur * scale;
        let bounds = r(
            x(left),
            y(start),
            (right - left) * scale,
            (end - start) * scale,
        );
        let area = bounds.inset(-spread).px();
        for j in area.top.max(0)..area.bottom.min(h) {
            let dy = ((j as f32 + 0.5 - bounds.cy()).abs() - bounds.h * 0.5).max(0.);
            for i in area.left.max(0)..area.right.min(w) {
                let dx = ((i as f32 + 0.5 - bounds.cx()).abs() - bounds.w * 0.5).max(0.);
                let fade = (1. - (dx * dx + dy * dy).sqrt() / spread).max(0.);
                let pixel = &mut pixels[(j * w + i) as usize];
                *pixel = mix(*pixel, 0, 0.54 * fade * fade);
            }
        }
    }

    // Sweep each strand by scanline, with round ends. Keep the shading
    // continuous along the lead, including the bend over the first turn.
    let mut strand = |start: f32, end: f32, center: &dyn Fn(f32) -> f32, rear: bool| {
        let first = ((y(start) - radius - 1.) as i32)
            .max(top.round() as i32)
            .max(0);
        let last = ((y(end) + radius + 1.) as i32).min(h);
        for j in first..last {
            let v = 879. + (j as f32 + 0.5 - board.y) / scale;
            let row = v.clamp(start, end);
            let cx = x(center(row));
            let dy = (v - row) / RADIUS;
            let roll = (row - start) / (end - start);
            let light = if rear {
                0.20
            } else {
                0.94 - 0.30 * roll * roll
            };
            for i in ((cx - radius - 1.) as i32).max(0)..((cx + radius + 1.) as i32).min(w) {
                let dx = (i as f32 + 0.5 - cx) / radius;
                let distance = (dx * dx + dy * dy).sqrt();
                let alpha = radius * (1. - distance) + 0.5;
                if alpha <= 0. {
                    continue;
                }
                let normal = (1. - distance * distance).max(0.).sqrt();
                // Offset alternating diagonal threads around the cylinder.
                let across = 14. * dx;
                let braid =
                    (v + across).cos() * (v - across).cos() + 0.6 * (v * 0.74 + across.abs()).cos();
                let diffuse =
                    light * (0.18 + 0.82 * normal) - 0.12 * dx - 0.17 * dy + 0.055 * braid;
                let color = mix(0x64605c, 0xfffcf4, diffuse);
                let pixel = &mut pixels[(j * w + i) as usize];
                *pixel = mix(*pixel, color, alpha);
            }
        }
    };

    for (top_x, top_y, bottom_x, bottom_y) in TURNS {
        let slope = (bottom_x - top_x) / (bottom_y - top_y);
        strand(top_y, bottom_y, &|v| top_x + slope * (v - top_y), true);
    }
    // The photo crops the right end. Continue the last rising strand
    // under the header, without adding a second connector.
    let exit = 879. + (top - board.y) / scale;
    let (_, _, last_x, last_y) = TURNS[TURNS.len() - 1];
    strand(
        exit,
        last_y,
        &|v| {
            let t = ((last_y - v) / 160.).min(1.);
            last_x + 24. * t * (2. - t)
        },
        false,
    );
    for pair in TURNS.windows(2).rev() {
        let (_, _, bottom_x, bottom_y) = pair[0];
        let (top_x, top_y, _, _) = pair[1];
        strand(
            top_y,
            bottom_y,
            &|v| {
                let t = (v - top_y) / (bottom_y - top_y);
                top_x + (bottom_x - top_x) * t - 10. * t * (1. - t)
            },
            false,
        );
    }
    strand(
        189.,
        750.,
        &|v| {
            if v < 300. {
                710. + 21. * ((300. - v) / 111.).powi(2)
            } else {
                710. + 2. * ((v - 300.) / 90.).sin().powi(2)
                    + 6. * ((v - 580.).max(0.) / 170.).powi(2)
            }
        },
        false,
    );

    // The strain relief covers the braid, the shell covers the relief,
    // and the keyboard case is painted last over the base of the shell.
    for (width, start, end) in [(47., 737., 781.), (84., 770., 890.)] {
        let b = r(
            x(720. - width * 0.5),
            y(start),
            width * scale,
            (end - start) * scale,
        );
        d.shade(b, 6. * scale, |u, v| {
            let bevel = (1. - 8. * u.min(1. - u)).max(0.);
            let shade = 0.84 - 0.16 * u - 0.1 * v - 0.28 * bevel + (0.2 - v * 3.).max(0.);
            mix(0x757270, 0xfffcf5, shade)
        });
    }
}

#[test]
fn lead_overlaps_first_turn_and_front_strands_rise_to_the_right() {
    // At photo scale the first rear strand passes through both sampled rows.
    let mut surface = Surface::new(800, 330);
    let board = r(720. - 9.86 * PITCH, 879., 19.44 * PITCH, 7.48 * PITCH);
    draw(&mut surface, board, PITCH, 150.);
    let pixels = surface.pixels();
    let red = |x: usize, y: usize| (pixels[800 * y + x] >> 16) & 255;

    // At the top the lead and rising strand flank the shaded return.
    assert!(red(725, 220) > red(738, 220) + 50);
    assert!(red(754, 220) > red(738, 220) + 50);
    // At the bottom the rising strand now covers that same return.
    assert!(red(738, 285) > red(754, 285) + 40);
}
