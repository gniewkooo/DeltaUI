//! Delta 87 ANSI. All distances are relative to one switch pitch, even on wide keys.
use crate::{draw::*, matrix::LABELS};

// Round a small triangular core by the same radius on all three sides.
fn key_arrow(d: &mut Surface, text: R, size: f32, key: usize, color: Color) {
    let radius = (size * 0.14).max(0.8);
    let half = size * 0.41 - radius;
    let cx = text.cx();
    let cy = text.cy();
    let bounds = r(cx - size / 2., cy - size / 2., size, size).px();
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();
    for y in bounds.top.max(0)..bounds.bottom.min(h) {
        for x in bounds.left.max(0)..bounds.right.min(w) {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let (u, v) = match key {
                76 => (dx.abs(), dy),
                82 => (dy.abs(), -dx),
                89 => (dy.abs(), dx),
                _ => (dx.abs(), -dy),
            };
            let v = v + half;
            let t = ((u + 2. * v) / 5.).clamp(0., half);
            let dist = if u <= half && v >= 2. * u {
                (v - 2. * half).max(0.)
            } else {
                ((u - t).powi(2) + (v - 2. * t).powi(2)).sqrt()
            };
            let p = &mut pixels[(y * w + x) as usize];
            *p = mix(*p, color, radius + 0.5 - dist);
        }
    }
}

// Align the gaps to whole pixels and smooth only the sloping edges.
fn key_legend(d: &mut Surface, text: R, font_size: f32, windows: bool, ink: Color) {
    // Match the visible height of the adjacent lettering, excluding font padding.
    let size = (font_size * 0.75).round() as i32;
    let left = (text.cx() - size as f32 * 0.5).round() as i32;
    let top = (text.cy() - size as f32 * 0.5).round() as i32;
    let gap = (size / 8).max(1);
    let split = (size - gap) / 2;
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();
    for y in top.max(0)..(top + size).min(h) {
        for x in left.max(0)..(left + size).min(w) {
            let (i, j) = (x - left, y - top);
            let coverage = if windows {
                let seam = ((size - gap) * 4 + 4) / 9;
                if (seam..seam + gap).contains(&i) || (split..split + gap).contains(&j) {
                    continue;
                }
                let inset = (size as f32 - i as f32 - 0.5) * 0.115;
                ((j.min(size - 1 - j) + 1) as f32 - inset).clamp(0., 1.)
            } else {
                // Open menu outline, two rows and a pointer aimed up-left.
                let mut hits = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let scale = 9. / size as f32;
                        let u = (i as f32 + (sx as f32 + 0.5) / 4.) * scale;
                        let v = (j as f32 + (sy as f32 + 0.5) / 4.) * scale;
                        let menu = u < 1.15
                            || (v < 1.15 && u < 7.)
                            || (u >= 5.85 && u < 7. && v < 2.25)
                            || (u < 5.8 && v >= 7.85)
                            || (u < 4. && ((2.65..3.75).contains(&v) || (5.2..6.3).contains(&v)));
                        let tip = u - 5.;
                        let dy = v - 3.;
                        let pointer = dy >= tip * 0.19
                            && tip >= dy * 0.19
                            && (tip + dy <= 3.6 || ((tip - dy).abs() <= 0.95 && tip + dy <= 7.));
                        hits += (menu || pointer) as u32;
                    }
                }
                hits as f32 / 16.
            };
            let pixel = &mut pixels[(y * w + x) as usize];
            *pixel = mix(*pixel, ink, coverage);
        }
    }
}

fn legend(d: &mut Surface, cap: R, i: usize, ink: Color, pressed: bool, base: Color) {
    let label = match i {
        1 => "\u{60} ~",
        7 => "1 !",
        13 => "2 @",
        19 => "3 #",
        25 => "4 $",
        31 => "5 %",
        37 => "6 ^",
        43 => "7 &",
        49 => "8 *",
        55 => "9 (",
        61 => "0 )",
        67 => "- _",
        73 => "= +",
        68 => "[ {",
        74 => "] }",
        80 => "\\ |",
        63 => "; :",
        69 => "' \"",
        52 => ", <",
        58 => ". >",
        64 => "/ ?",
        5 | 70 => "Shift",
        11 | 83 => "Ctrl",
        23 | 65 => "Alt",
        _ => LABELS[i],
    };
    let u = cap.h;
    let cy = cap.y + u * if pressed { 0.39 } else { 0.29 };
    let text = r(cap.x, cy - u * 0.205, cap.w, u * 0.41);
    if i == 29 {
        spacebar(d, cap, ink, pressed, base);
        return;
    }
    if i == 0 {
        escape(d, cap, ink, pressed);
        return;
    }
    // A very small thumbnail cannot fit entire words. Retain the LED at
    // the same height as the print and preserve the distinct symbol keys.
    let font = (u * if label.len() >= 4 { 0.254 } else { 0.278 }).max(6.);
    let stroke = (u * 0.031).max(1.);
    match i {
        17 | 77 => key_legend(d, text, font, i == 17, ink),
        76 | 82 | 89 | 95 => key_arrow(d, text, u * 0.20, i, ink),
        71 => {
            for (j, h) in [0.09, 0.21, 0.14, 0.07].into_iter().enumerate() {
                let x = text.cx() + (j as f32 - 1.5) * 0.055 * u;
                d.line(x, cy - h * u * 0.5, x, cy + h * u * 0.5, stroke, ink);
            }
        }
        79 => {
            let x = text.cx() - u * 0.17;
            d.line(x, cy, x + u * 0.34, cy, stroke, ink);
            for s in [-1., 1.] {
                d.line(x, cy, x + u * 0.066, cy + s * u * 0.029, stroke, ink);
            }
        }
        _ if u >= 22. => d.key_text(text, label, font, ink),
        _ => d.line(
            text.cx() - 0.09 * u,
            cy,
            text.cx() + 0.09 * u,
            cy,
            stroke,
            ink,
        ),
    }
}

fn escape(d: &mut Surface, b: R, ink: Color, pressed: bool) {
    let u = b.h;
    let cy = b.y + u * if pressed { 0.52 } else { 0.42 };
    let frame = r(b.cx() - u * 0.28, cy - u * 0.29, u * 0.56, u * 0.58);
    d.ring(frame, 0.12 * u, (0.023 * u).max(1.), 0xad2c19);
    let count = if u < 64. { 4 } else { 6 };
    let height = if u < 46. { 0.13 } else { 0.11 };
    let y = if u < 46. { cy } else { cy - u * 0.055 };
    for n in 0..count {
        let x = b.cx() + u * (0.02 - 0.30 * n as f32 / count as f32);
        for sign in [-1., 1.] {
            d.line(
                x,
                y + sign * u * height,
                x + 0.11 * u,
                y,
                (0.018 * u).max(0.9),
                ink,
            );
        }
    }
    if u >= 46. {
        let name = r(frame.x, cy + u * 0.055, frame.w, u * 0.17);
        d.key_text(name, "ESC", u * 0.123, ink);
    }
}

fn spacebar(d: &mut Surface, b: R, ink: Color, pressed: bool, base: Color) {
    let u = b.h;
    let cy = b.cy() + if pressed { u * 0.065 } else { 0. };
    let stroke = (u * 0.021).max(1.);
    for x in [b.x + u * 0.53, b.right() - u * 0.53] {
        let badge = r(x - 0.18 * u, cy - 0.068 * u, 0.36 * u, 0.136 * u);
        d.ring(badge, 0.068 * u, stroke, ink);
    }
    // Three hollow diagonal strokes, cut into the same opaque cap.
    for j in 0..3 {
        let x = b.right() - (1.51 - 0.23 * j as f32) * u;
        let slash =
            |d: &mut Surface, t, c| d.line(x, cy + u * 0.15, x + u * 0.29, cy - u * 0.15, t, c);
        slash(d, 0.115 * u, ink);
        slash(d, (0.115 * u - 2. * stroke).max(0.4), base);
    }
}

pub(super) fn case(d: &mut Surface, board: R, u: f32, exposure: f32) {
    let shell = mix(0xf4f1ec, 0xb9b0a3, exposure);
    let lip = mix(shell, 0x645953, 0.32);
    let rim = mix(shell, 0xffffff, 0.38);
    let radius = u * 0.72;
    d.shade(board, radius, |x, y| {
        let dx = x.min(1. - x) * board.w;
        let dy = y.min(1. - y) * board.h;
        if dx.min(dy) > radius {
            return shell;
        }
        let edge = if dx < radius && dy < radius {
            radius - ((radius - dx).powi(2) + (radius - dy).powi(2)).sqrt()
        } else {
            dx.min(dy)
        };
        let shade = mix(rim, lip, 0.26 * x + 0.74 * y);
        mix(shell, shade, 1. - edge / (u * 0.14))
    });
}

pub(super) struct Keycap {
    pub id: usize,
    pub cap: R,
    pub row: f32,
    pub rgb: Color,
    pub light: f32,
    pub pressed: bool,
    pub border: Option<Color>,
}

impl Keycap {
    // First pass: fill the wells. Each key has one LED, near the north edge.
    // Its light drops off towards the ends of wider caps.
    pub(super) fn well(&self, d: &mut Surface) {
        let (cap, rgb, light) = (self.cap, self.rgb, self.light);
        let dark = 0x241f20;
        let foot = if self.id == 29 { 0.36 } else { 0.84 };
        let top = mix(dark, rgb, light);
        let bottom = mix(dark, rgb, light * foot);
        let width = cap.w / cap.h;
        let hot = mix(top, 0xffffff, light * 0.33);
        d.shade(cap, cap.h * 0.025, |x, y| {
            let dx = (x - 0.5).abs() * width;
            // The middle is covered by the cap. Only shade exposed edges.
            if dx < width * 0.5 - 0.12 && y > 0.16 && y < 0.88 {
                return dark;
            }
            let edge = mix(top, bottom, y);
            if dx < 0.38 && y < 0.14 {
                mix(edge, hot, (1. - dx / 0.38) * (1. - y / 0.14))
            } else {
                mix(edge, dark, (dx - 0.40) * 0.18)
            }
        });
    }

    // Second pass: diffuse a little of each LED into the neighbouring wells
    // before drawing any plastic. Skip the interior hidden by the keycap.
    pub(super) fn spill(&self, d: &mut Surface) {
        let (cap, rgb, light) = (self.cap, self.rgb, self.light);
        let spread = cap.h * 0.145;
        let bounds = cap.inset(-spread).px();
        let (w, h) = (d.w, d.h);
        let pixels = d.pixels();
        let tint = mix(0x302525, rgb, light);
        for y in bounds.top.max(0)..bounds.bottom.min(h) {
            let dy = (y as f32 + 0.5 - cap.cy()).abs() - cap.h * 0.5;
            let south = (y as f32 + 0.5 - cap.y) / cap.h;
            let strength = 0.29 + 0.21 * (south - light).abs();
            for x in bounds.left.max(0)..bounds.right.min(w) {
                let dx = (x as f32 + 0.5 - cap.cx()).abs() - cap.w * 0.5;
                if dx.max(dy) <= 0. {
                    continue;
                }
                let dist = (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt();
                if dist < spread {
                    let p = &mut pixels[(y * w + x) as usize];
                    let falloff = (1. - dist / spread).powi(2);
                    *p = mix(*p, tint, strength * falloff);
                }
            }
        }
    }

    fn plastic(&self, exposure: f32) -> Color {
        if self.pressed {
            return 0x90939a;
        }
        let (day, night) = match self.id {
            0 => (0xf5532c, 0xb62b1d),
            29 => (0x8c858c, 0x594f4b),
            // Modifiers, F5–F8, navigation and arrows. Backslash is grey.
            2 | 3 | 5 | 11 | 17 | 23 | 30 | 36 | 42 | 48 | 65 | 70 | 71 | 75..=79 | 82..=95 => {
                (0xeeeae2, 0xa39a8c)
            }
            _ => (0xc3c0b7, 0x777166),
        };
        mix(day, night, exposure)
    }

    pub(super) fn draw(&self, d: &mut Surface, exposure: f32) {
        let cap = self.cap;
        let u = cap.h;
        let base = self.plastic(exposure);
        let gap = (0.033 * u).max(0.9);
        let mut skirt = cap.inset(gap);
        if self.pressed {
            skirt.y += u * 0.10;
            skirt.h -= u * 0.10;
        }
        let dark = mix(base, 0x211c20, 0.54);
        let sheen = mix(base, 0xffffff, 0.17);
        let side = mix(dark, self.rgb, self.light * 0.46);
        let width = skirt.w / u;
        // The sloping side walls are measured in pitches, not as a fraction
        // of the width. The upper left receives slightly more ambient light.
        d.shade(skirt, u * 0.064, |x, y| {
            let horizontal = x.min(1. - x) * width;
            if horizontal > 0.19 && (0.15..0.70).contains(&y) {
                return base;
            }
            let edge = horizontal.min(y.min(1. - y));
            let roll = (edge * 9.).min(1.);
            let front = ((y - 0.60) * 2.5).max(0.);
            let ambient = 0.96 - 0.37 * x - 0.46 * front;
            let wall = mix(dark, sheen, ambient);
            mix(side, wall, roll)
        });
        let front = if self.id == 29 {
            0.072
        } else if self.row >= 5. {
            0.096
        } else if self.row >= 4. {
            0.124
        } else {
            0.171
        };
        let inset = if self.id == 29 { 0.077 } else { 0.083 };
        let face = r(
            skirt.x + inset * u,
            skirt.y + u * 0.022,
            skirt.w - 2. * inset * u,
            skirt.h - front * u,
        );
        d.shade(face, u * 0.128, |x, y| {
            let edge = (x.min(1. - x) * face.w).min(y.min(1. - y) * face.h);
            if edge < u * 0.035 {
                mix(base, sheen, 1. - edge / (u * 0.035))
            } else {
                base
            }
        });
        let ink = match self.id {
            0 => mix(0xffc7a2, 0xe18056, exposure),
            29 => mix(base, 0xf6e9de, 0.41 - exposure * 0.19),
            _ => mix(0x545457, self.rgb, self.light),
        };
        legend(d, cap, self.id, ink, self.pressed, base);
        if let Some(border) = self.border {
            d.ring(skirt, u * 0.08, (u * 0.05).max(2.), border);
        }
    }
}
