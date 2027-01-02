//! Artwork measured on the unrotated caps. Coordinates use a 560 × 560
//! Escape and a 990 × 430 START. The lettering belongs to the mould.
use super::{mix, Cap, Color, Surface, R};

fn rounded(x: f32, y: f32, radius: f32) -> f32 {
    let a = x + radius;
    let b = y + radius;
    a.max(b).min(0.) + (a.max(0.).powi(2) + b.max(0.).powi(2)).sqrt() - radius
}

// The two inscriptions share the same square S. Only the outside bends
// are rounded. Its terminals extend into the openings by nine units.
fn letter(ch: u8, x: f32, y: f32) -> bool {
    if !(0. ..100.).contains(&x) || !(0. ..100.).contains(&y) {
        return false;
    }
    let top = y < 21.;
    let bottom = y >= 79.;
    let left = x < 21.;
    let right = x >= 79.;
    let middle = (39.5..60.5).contains(&y);
    match ch {
        b'S' => {
            let (x, y) = if y < 50. {
                (x, y)
            } else {
                (100. - x, 100. - y)
            };
            let top = rounded((x - 50.).abs() - 50., -y, 20.) <= 0.;
            let turn = rounded(-x, y - 60.5, 20.) <= 0.;
            let centre = rounded(x - 100., 39.5 - y, 20.) <= 0.;
            top && turn && (y < 21. || x < 21. || x >= 79. && y < 30. || centre)
        }
        b'T' => top || (39.5..60.5).contains(&x),
        b'A' => {
            rounded((x - 50.).abs() - 50., -y, 20.) <= 0.
                && (left || right || top || (46. ..67.).contains(&y))
        }
        b'R' => {
            let bowl =
                rounded(x - 100., (y - 33.5).abs() - 33.5, 20.) <= 0. && (top || right || y >= 46.);
            left || bowl || y >= 66. && (47. ..74.).contains(&(x - (y - 66.) * 0.88))
        }
        b'E' => left || top || bottom || middle && x < 90.,
        b'C' => rounded(-x, (y - 50.).abs() - 50., 20.) <= 0. && (left || top || bottom),
        _ => false,
    }
}

fn start(x: f32, y: f32) -> bool {
    if (157. ..264.).contains(&y) {
        for (ch, origin) in b"START".iter().zip([219., 338., 456., 580., 697.5]) {
            if letter(*ch, (x - origin) / 1.065, (y - 157.5) / 1.065) {
                return true;
            }
        }
    }
    // Four hollow slots. Measure the distance to the centre segment so
    // both arcs and both straight edges have exactly the same thickness.
    let dx = (x - 504.75).abs() - 382.5;
    let dy = (y - 205.5 - (x - 505.) / 380.).abs() - 87.5;
    let t = ((dx + dy) * 0.5).clamp(-27., 27.);
    let r2 = (dx - t).powi(2) + (dy - t).powi(2);
    (22.25_f32.powi(2)..30.75_f32.powi(2)).contains(&r2)
}

fn escape(x: f32, y: f32) -> bool {
    let dx = x - 286.5;
    let dy = y - 264.;
    if rounded(dx.abs() - 103.5, dy.abs() - 103., 17.) > 0. {
        return false;
    }
    // The top slash at the left of E reaches the edge of the notch.
    let left = if y < 320. { 206. } else { 202.5 };
    if y >= 310.5 && (left..370.5).contains(&x) {
        return letter(b'E', (x - 212.5) / 0.425, (y - 320.5) / 0.46)
            || letter(b'S', (x - 263.) / 0.455, (y - 320.5) / 0.46)
            || letter(b'C', (x - 317.) / 0.435, (y - 320.75) / 0.46);
    }
    // The diagonals continue down both sides of ESC, cropped by the
    // same rounded square as the six right-facing points.
    const PITCH: f32 = 33.25;
    // Soften the point without changing the pitch of the diagonals.
    let phase = dx + ((y - 266.5).powi(2) + 2.25).sqrt() + 84.75;
    if y >= 310.5 && (3. * PITCH..7. * PITCH).contains(&phase) {
        return false;
    }
    phase >= 0. && phase % PITCH < 15.
}

fn frame(x: f32, y: f32) -> bool {
    let dx = (x - 286.5).abs();
    let dy = (y - 264.75).abs();
    let diagonal = (dx + dy - 262.) * std::f32::consts::FRAC_1_SQRT_2;
    (dx - dy).abs() > 9.5 && (dx.max(dy) - 170.).max(diagonal).abs() < 5.9
}

fn shell(x: f32, y: f32, red: bool) -> Color {
    let (side, end, radius, face, wall, back, front) = if red {
        let side = (x - 280.).abs() - 225. + 9. * ((y - 260.) / 218.).powi(2);
        let end = (y - 260.).abs() - 221. + 11. * ((x - 280.) / 224.).powi(2);
        let face = mix(0xee6042, 0xfc8162, (y - 60.) / 410.);
        let wall = if x < 280. { 0xc26040 } else { 0xa54a2d };
        let wall = mix(wall, 0xee5939, (1. - side / 38.).max(0.).powi(2) * 0.57);
        (side, end, 76., face, wall, 0xffac83, 0x772609)
    } else {
        let side = (x - 498.).abs() - 480. + 6. * ((y - 215.) / 180.).powi(2);
        let end = (y - 215.).abs() - 183. + 19. * ((x - 495.) / 495.).powi(2);
        let face = mix(0xd1dde3, 0xe2edf3, (y - 45.) / 330.);
        let wall = mix(0xa6a5a1, 0xb8babb, (1. - side / 13.).max(0.).powi(2));
        (side, end, 49., face, wall, 0xe3e6e8, 0x58534c)
    };
    let rim = rounded(side, end, radius);
    let north = (0.5 + (200. - y) / 200.).clamp(0., 1.);
    let blend = (0.5 + (end - side) / (radius * 1.9)).clamp(0., 1.);
    let blend = blend * blend * (3. - 2. * blend);
    let skirt = mix(wall, mix(front, back, north), blend);
    let fade = if red {
        (y - 520.) / 240.
    } else {
        (y - 413.) / 150.
    };
    let skirt = mix(skirt, 0x251714, fade);
    let plastic = mix(face, skirt, 0.5 + rim / 4.);
    let highlight = (1. - (rim / 7.).abs()).max(0.) * north * blend;
    mix(plastic, 0xffffff, highlight * if red { 0.48 } else { 0.9 })
}

pub(super) fn draw(d: &mut Surface, b: R, cap: Cap, ink: Color, pressed: bool) {
    let red = cap == Cap::RedEsc;
    let (width, height) = if red { (560., 560.) } else { (990., 430.) };
    let step_x = width / b.w;
    let step_y = height / b.h;
    // Supersample the fine printing even in the tray, where the normal
    // board-wide downsampling pass isn't used.
    let samples = (step_y / 2.5).ceil().clamp(3., 8.) as i32;
    d.shade(b, b.h * 0.043, |u, v| {
        let x = u * width;
        let y = v * height;
        let mut paint = shell(x, y, red);
        let mut mark = 0;
        let mut border = 0;
        for row in 0..samples {
            let sy = y + ((row as f32 + 0.5) / samples as f32 - 0.5) * step_y;
            for col in 0..samples {
                let sx = x + ((col as f32 + 0.5) / samples as f32 - 0.5) * step_x;
                if red {
                    border += frame(sx, sy) as i32;
                    mark += escape(sx, sy) as i32;
                } else {
                    mark += start(sx, sy) as i32;
                }
            }
        }
        let area = (samples * samples) as f32;
        if red {
            let groove = mix(0xb8191b, 0xd62c2c, (y - 94.) / 340.);
            paint = mix(paint, groove, border as f32 / area);
        }
        let print = if red {
            ink
        } else {
            mix(0x99a3ab, 0xa2a9ae, (y - 120.) / 170.)
        };
        paint = mix(paint, print, mark as f32 / area);
        if pressed {
            mix(paint, 0x303038, 0.43)
        } else {
            paint
        }
    });
}

#[test]
fn six_chevrons_and_four_breaks_in_the_escape_frame() {
    let points: Vec<_> = (180..390)
        .filter(|&x| escape(x as f32, 266.5) && !escape(x as f32 - 1., 266.5))
        .collect();
    assert_eq!(points, [201, 234, 267, 300, 334, 367]);
    assert!(!escape(370., 311.));
    assert!(escape(201., 339.) && !escape(204., 339.));
    for sx in [-1., 1.] {
        for sy in [-1., 1.] {
            for offset in [-10., 0., 10.] {
                assert_eq!(
                    frame(286.5 + sx * (131. + offset), 264.75 + sy * (131. - offset)),
                    offset != 0.
                );
            }
        }
    }
}

#[test]
fn start_has_four_hollow_slots_and_separate_letters() {
    for x in [122., 887.] {
        for y in [117., 294.] {
            assert!(!start(x, y));
            assert!(start(x + 37., y) && start(x - 37., y));
        }
    }
    for x in [332., 450., 570., 692.] {
        assert!((155..266).all(|y| !start(x, y as f32)));
    }
    assert!(start(464., 165.) && !start(457., 158.));
    assert!(start(677., 261.) && !start(641., 261.));
}
