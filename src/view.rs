mod caps;
use crate::cap_editor::{blend, Command};
use crate::keycaps::{Cap, MOUNTS, SUPPORTED};
use crate::i18n::{message, tr};
use crate::{draw::*, matrix::*, model::*, win::GetKeyState};
use Act::*;
const ICONS: [&str; 6] = ["", "cube", "sun", "macro", "snap", "settings"];
const ASSIGN: [&str; 8] = [
    "restore", "keyboard", "mouse", "macro", "play", "shortcut", "function", "disable",
];
const TIPS: [&str; 8] = [
    "Default",
    "Keyboard",
    "Mouse",
    "Assign macro",
    "Media",
    "Shortcut",
    "Functions",
    "Disable key",
];
// v24 client at 1912 × 1049. The 305 × 215 lead is stored as three
// tightly cropped BGR strips, including the original fade at the exit.
const PHOTO_PITCH: f32 = 42.4;
const CABLE_HEIGHT: f32 = 215.;
const CASE_RIM: Color = 0xd4d9df;
const CASE_BASE: Color = 0xc6cbd1;

fn draw_coil(d: &mut Surface, board: R) {
    let source: &[u8; 51990] = include_bytes!("../assets/coil-v24.bgr");
    let scale = board.w / (19.44 * PHOTO_PITCH);
    if scale <= 0. { return; }
    let left = board.cx() - 11. * scale;
    let top = board.y - CABLE_HEIGHT * scale;
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();
    let mut offset = 0;
    for (x, y, width, height) in [(294, 0, 11, 38), (0, 38, 305, 46), (0, 84, 22, 131)] {
        let b = r(left + x as f32 * scale, top + y as f32 * scale,
                  width as f32 * scale, height as f32 * scale);
        let bounds = b.px();
        for row in bounds.top.max(0)..bounds.bottom.min(h) {
            let v = ((row as f32 + 0.5 - b.y) / scale - 0.5).clamp(0., height as f32 - 1.);
            for col in bounds.left.max(0)..bounds.right.min(w) {
                let u = ((col as f32 + 0.5 - b.x) / scale - 0.5).clamp(0., width as f32 - 1.);
                let pixel = &mut pixels[(row * w + col) as usize];
                let sample = |i: usize, j: usize| {
                    let k = offset + 3 * (j * width + i);
                    let color = u32::from_be_bytes([0, source[k + 2], source[k + 1], source[k]]);
                    // Undo the dark matte only on antialiased edges and the fading tip.
                    let alpha = ((source[k + 2] as f32 - 32.) / 204.).clamp(0., 1.);
                    if y == 0 || source[k + 2] < 125 {
                        mix(*pixel, 0xece9e4, alpha)
                    } else { color }
                };
                let line = |j| mix(sample(u as usize, j), sample((u as usize + 1).min(width - 1), j), u.fract());
                *pixel = mix(line(v as usize), line((v as usize + 1).min(height - 1)), v.fract());
            }
        }
        offset += 3 * width * height;
    }
}

fn key_bounds(board: R, x: f32, y: f32, width: f32) -> R {
    let pitch = board.w / 19.44;
    r(board.x + (0.62 + x) * pitch, board.y + (0.61 + y) * pitch,
      width * pitch, pitch)
}

fn legend_size(u: f32) -> f32 {
    (u * 0.245).max(5.).min(u * 0.31)
}

// Filled, straight-sided triangles measured relative to key pitch.
fn key_arrow(d: &mut Surface, text: R, unit: f32, key: usize, ink: Color) {
    let width = (unit * if key == 79 { 0.078 } else { 0.12 }).max(4.);
    let height = 0.90 * width;
    let (cx, cy) = (text.cx(), text.cy());
    let bounds = r(cx - width / 2., cy - width / 2., width, width)
        .inset(-0.5)
        .px();
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();
    for y in bounds.top.max(0)..bounds.bottom.min(h) {
        for x in bounds.left.max(0)..bounds.right.min(w) {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let (across, along) = match key {
                76 => (dx.abs(), dy),
                82 => (dy.abs(), -dx),
                79 | 89 => (dy.abs(), dx),
                _ => (dx.abs(), -dy),
            };
            let edge = (along + height / 2.) * width / (2. * height) - across;
            let alpha = (edge * 0.875).min(height / 2. - along) + 0.5;
            let pixel = &mut pixels[(y * w + x) as usize];
            *pixel = mix(*pixel, ink, alpha);
        }
    }
}

// Each recess has one continuous inner wall. The two overlapping parts
// of the inverted T share a floor, without a divider below Up.
fn recesses(d: &mut Surface, b: R, u: f32) {
    for (inset, radius, color) in [
        (-0.065, 0.14, 0xafb3bb),
        (-0.044, 0.12, 0x656771),
        (-0.012, 0.09, 0x31313a),
    ] {
        for (x, y, w, h) in [
            (0., 0., 1., 1.), (2., 0., 4., 1.), (6.5, 0., 4., 1.),
            (11., 0., 4., 1.), (15.2, 0., 3., 1.),
            (0., 1.26, 15., 5.), (15.2, 1.26, 3., 2.),
            (16.2, 4.26, 1., 1.5), (15.2, 5.26, 3., 1.),
        ] {
            let well = r(b.x + (0.62 + x) * u, b.y + (0.61 + y) * u, w * u, h * u);
            d.round(well.inset(inset * u), radius * u, color);
        }
    }
}

// Light above the switch reaches the rear gap first. Keep each LED in its
// own footprint so adjacent colours meet without additive RGB halos.
fn key_glow(d: &mut Surface, cap: R, color: Color, brightness: f32) {
    let bounds = cap.px();
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();
    for y in bounds.top.max(0)..bounds.bottom.min(h) {
        let v = (y as f32 + 0.5 - cap.y) / cap.h;
        let side = v > 0.12 && v < 0.88;
        let span = (cap.h * 0.12).ceil() as i32;
        let mut x = bounds.left.max(0);
        while x < bounds.right.min(w) {
            if side && x >= bounds.left + span && x < bounds.right - span {
                x = bounds.right - span;
                continue;
            }
            let u = (x as f32 + 0.5 - cap.cx()) / cap.w;
            let falloff = (1. - 2.7 * u * u) * (1. - 0.58 * v);
            let p = &mut pixels[(y * w + x) as usize];
            *p = mix(*p, color, brightness * (0.14 + 0.82 * falloff));
            x += 1;
        }
    }
}

// Align the gaps to whole pixels and smooth only the sloping edges.
fn key_legend(d: &mut Surface, text: R, font_size: f32, windows: bool, ink: Color) {
    // Match the visible height of the adjacent lettering, excluding font padding.
    let size = (font_size * if windows { 0.84 } else { 0.87 }).round() as i32;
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
                        let menu = u < 1.15 || (v < 1.15 && u < 7.)
                            || (u >= 5.85 && u < 7. && v < 2.25)
                            || (u < 5.8 && v >= 7.85)
                            || (u < 4. && ((2.65..3.75).contains(&v) || (5.2..6.3).contains(&v)));
                        let tip = u - 5.;
                        let dy = v - 3.;
                        let pointer = dy >= tip * 0.19 && tip >= dy * 0.19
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

fn symbol(d: &mut Surface, b: R, name: &str, c: Color) {
    let s = b.w / 24.;
    let t = (s * 1.6).max(1.);
    let line = |d: &mut Surface, x: f32, y: f32, u: f32, v: f32| {
        d.line(b.x + x * s, b.y + y * s, b.x + u * s, b.y + v * s, t, c)
    };
    let path = |d: &mut Surface, points: &[(u8, u8)]| {
        for pair in points.windows(2) {
            let ((x, y), (u, v)) = (pair[0], pair[1]);
            line(d, x as f32, y as f32, u as f32, v as f32);
        }
    };
    let arc = |d: &mut Surface, radius: f32, start: i32, end: i32| {
        for i in start..end {
            let point = |n: i32| {
                let (x, y) = (n as f32 * std::f32::consts::TAU / 32.).sin_cos();
                (12. + radius * x, 12. - radius * y)
            };
            let (x, y) = point(i);
            let (u, v) = point(i + 1);
            line(d, x, y, u, v);
        }
    };
    match name {
        "back" => {
            path(d, &[(10, 5), (3, 12), (10, 19)]);
            line(d, 3., 12., 21., 12.);
        }
        "undo" => {
            arc(d, 8., -6, 20);
            path(d, &[(4, 3), (4, 9), (10, 9)]);
        }
        "redo" => {
            arc(d, 8., -20, 6);
            path(d, &[(20, 3), (20, 9), (14, 9)]);
        }
        "up" => path(d, &[(5, 15), (12, 8), (19, 15)]),
        "down" => path(d, &[(5, 9), (12, 16), (19, 9)]),
        "settings" => {
            arc(d, 3., 0, 32);
            arc(d, 8., 0, 32);
            for i in 0..8 {
                let (x, y) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(d, 12. + x * 8., 12. + y * 8., 12. + x * 10., 12. + y * 10.);
            }
        }
        "read" => {
            path(d, &[(3, 15), (3, 21), (21, 21), (21, 15)]);
            path(d, &[(6, 10), (12, 16), (18, 10)]);
            line(d, 12., 2., 12., 16.);
        }
        "save" => {
            path(d, &[(3, 3), (17, 3), (21, 7), (21, 21), (3, 21), (3, 3)]);
            path(d, &[(7, 3), (7, 9), (16, 9), (16, 3)]);
            path(d, &[(7, 21), (7, 14), (17, 14), (17, 21)]);
        }
        "power" => {
            arc(d, 9., 3, 29);
            line(d, 12., 1., 12., 12.);
        }
        "trash" => {
            path(d, &[(5, 6), (7, 21), (17, 21), (19, 6)]);
            path(d, &[(9, 6), (9, 3), (15, 3), (15, 6)]);
            line(d, 3., 6., 21., 6.);
        }
        "check" => path(d, &[(3, 12), (9, 18), (21, 5)]),
        "restore" => {
            arc(d, 9., -6, 22);
            path(d, &[(3, 3), (3, 9), (9, 9)]);
        }
        "keyboard" => {
            d.ring(r(b.x + s, b.y + 5. * s, 22. * s, 14. * s), 3. * s, t, c);
            for x in [6., 10., 14., 18.] {
                line(d, x, 10., x, 10.5);
            }
            line(d, 7., 15., 17., 15.);
        }
        "mouse" => {
            d.ring(r(b.x + 5. * s, b.y + s, 14. * s, 22. * s), 7. * s, t, c);
            line(d, 12., 2., 12., 10.);
            line(d, 5., 10., 19., 10.);
        }
        "play" => path(d, &[(6, 3), (21, 12), (6, 21), (6, 3)]),
        "shortcut" => {
            path(d, &[(3, 20), (3, 15), (5, 11), (9, 9), (20, 9)]);
            path(d, &[(14, 3), (20, 9), (14, 15)]);
        }
        "function" => d.text(b, "Fn", 17. * s, c, true, true),
        "disable" => {
            arc(d, 9., 0, 32);
            line(d, 6., 6., 18., 18.);
        }
        "close" => {
            line(d, 5., 5., 19., 19.);
            line(d, 19., 5., 5., 19.);
        }
        "cube" => {
            for [x, y, a, z] in [
                [5, 5, 14, 2],
                [14, 2, 20, 7],
                [20, 7, 22, 16],
                [22, 16, 11, 22],
                [11, 22, 2, 14],
                [2, 14, 5, 5],
                [5, 5, 12, 11],
                [12, 11, 20, 7],
                [12, 11, 11, 22],
                [14, 2, 12, 11],
            ] {
                line(d, x as f32, y as f32, a as f32, z as f32)
            }
        }
        "sun" => {
            for i in 0..8 {
                let (a, b) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(d, 12. + a * 9., 12. + b * 9., 12. + a * 11., 12. + b * 11.)
            }
            for i in 0..24 {
                let (a, b) = (i as f32 * std::f32::consts::PI / 12.).sin_cos();
                let (x, y) = ((i + 1) as f32 * std::f32::consts::PI / 12.).sin_cos();
                line(
                    d,
                    12. + a * 5.8,
                    12. + b * 5.8,
                    12. + x * 5.8,
                    12. + y * 5.8,
                )
            }
        }
        "macro" => {
            for [x, y, a, z] in [
                [2, 4, 16, 4],
                [16, 4, 16, 20],
                [16, 20, 2, 20],
                [2, 20, 2, 4],
                [16, 10, 22, 7],
                [22, 7, 22, 17],
                [16, 14, 22, 17],
            ] {
                line(d, x as f32, y as f32, a as f32, z as f32)
            }
            d.text(r(b.x, b.y, 18. * s, b.h), "M", 11. * s, c, true, false)
        }
        "snap" => {
            for [x, y, a, z] in [
                [4, 2, 20, 2],
                [22, 4, 22, 20],
                [4, 22, 20, 22],
                [2, 4, 2, 20],
                [2, 4, 4, 2],
                [20, 2, 22, 4],
                [2, 20, 4, 22],
                [20, 22, 22, 20],
            ] {
                line(d, x as f32, y as f32, a as f32, z as f32)
            }
            for (x, y) in [(7., 10.), (12., 15.), (17., 8.)] {
                line(d, x, 6., x, 18.);
                line(d, x - 1., y, x + 1., y)
            }
        }
        "import" | "export" => {
            for [x, y, a, z] in [
                [22, 6, 22, 4],
                [22, 4, 20, 2],
                [20, 2, 4, 2],
                [4, 2, 2, 4],
                [2, 4, 2, 20],
                [2, 20, 4, 22],
                [4, 22, 20, 22],
                [20, 22, 22, 20],
                [22, 20, 22, 18],
                [10, 12, 23, 12],
            ] {
                line(d, x as f32, y as f32, a as f32, z as f32)
            }
            let (x, u) = if name == "import" {
                (10., 14.)
            } else {
                (23., 19.)
            };
            line(d, x, 12., u, 8.);
            line(d, x, 12., u, 16.);
        }
        _ => d.write(b, name, b.h * 0.88, c, true, 1),
    }
}
pub fn options(list: List) -> Vec<String> {
    let strings = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    match list {
        List::Profile => (1..=3).map(|p| message("Profile {}", &[&p])).collect(),
        List::Effect => strings(&EFFECTS),
        List::Palette => (1..=5).map(|n| format!("Cust{n}")).collect(),
        List::Speed => strings(&["100%", "75%", "50%", "25%", "0%"]),
        List::Slot | List::AssignMacro => (1..=10).map(|n| message("Macro {}", &[&n])).collect(),
        List::Repeat => strings(&["No Repeat", "Repeat count", "While pressed", "Toggle"]),
        List::Shortcut | List::MacroKey => KEYS
            .iter()
            .filter(|k| CODES[k.id] != 0)
            .map(|k| LABELS[k.id].to_string())
            .collect(),
        List::Mode => strings(&["Edit", "Insert", "Append", "Delete"]),
        List::Action => strings(&["Keyboard", "Mice"]),
        List::Direction => strings(&["Key down", "Key up"]),
        List::Mouse => strings(&MOUSE),
        List::Priority(_) => strings(&[
            "Last input Priority",
            "First key Priority",
            "Second key Priority",
            "Neutral",
        ]),
        List::Language => crate::settings::LANGUAGES.map(str::to_owned).to_vec(),
        List::AppearanceMode => strings(&["Dark mode", "Light mode"]),
        List::ColorPreset => crate::theme::PRESETS.iter().map(|&(name, _)| tr(name).to_owned())
            .chain(std::iter::once(tr("Custom color").to_owned())).collect(),
        List::Poll => strings(&["125 Hz", "250 Hz", "500 Hz", "1000 Hz"]),
        List::Debounce => strings(&["0 ms", "2 ms", "8 ms", "12 ms"]),
    }
}
pub fn key_at(n: usize) -> usize {
    KEYS.iter()
        .filter(|k| CODES[k.id] != 0)
        .nth(n)
        .map_or(9, |k| k.id)
}
impl App {
    pub fn index(&self, list: List) -> usize {
        let cfg = &self.profile.blocks[0];
        let pos = |n| {
            KEYS.iter()
                .filter(|k| CODES[k.id] != 0)
                .position(|k| k.id == n)
                .unwrap_or(0)
        };
        match list {
            List::Profile => self.profile.p as usize - 1,
            List::Effect => cfg[9] as usize,
            List::Palette => self.scheme,
            List::Speed => cfg[24 + cfg[9] as usize].clamp(1, 5) as usize - 1,
            List::Slot => self.slot,
            List::AssignMacro => self.assigned,
            List::Repeat => match self.repeats {
                1 => 0,
                0 => 2,
                256 => 3,
                _ => 1,
            },
            List::Shortcut => pos(self.shortcut),
            List::MacroKey => pos(self.macro_key),
            List::Mode => self.edit_mode,
            List::Action => self.mouse as usize,
            List::Direction => self.direction,
            List::Mouse => self.mouse_id,
            List::Priority(i) => self.pairs[i][0] as usize,
            List::Poll => self.settings.rate.saturating_sub(1) as usize,
            List::Debounce => self.settings.debounce as usize,
            List::Language => self.settings.language,
            List::AppearanceMode => usize::from(self.appearance.light),
            List::ColorPreset => self.appearance.preset,
        }
    }
    fn hovered(&self, act: Act, rect: R) -> bool {
        self.hover == Some(act) && self.hover_rect.is_none_or(|b| b == rect)
            && self.enabled_action(act)
    }
    fn hit(&mut self, b: R, act: Act, tip: &str) {
        self.hits.push(Hit {
            rect: b,
            act,
            tip: tip.into(),
        });
    }
    fn icon(
        &mut self,
        d: &mut Surface,
        b: R,
        act: Act,
        name: &str,
        tip: &str,
        on: bool,
        plain: bool,
    ) {
        let ui = d.ui;
        let hover = self.hovered(act, b);
        if !plain || on || hover {
            d.round(
                b,
                (CONTROL * self.s).min(b.w * 0.24),
                if on {
                    ui.accent
                } else if hover {
                    ui.hover
                } else {
                    ui.subtle
                },
            );
        }
        let color = if on {
            ui.on_accent
        } else if hover {
            ui.text
        } else if matches!(act, Import | Export) {
            ui.focus
        } else {
            ui.dim
        };
        symbol(
            d,
            b.inset(b.w * if plain { 0.12 } else { 0.21 }),
            name,
            color,
        );
        self.hit(b, act, tip)
    }
    fn button(&mut self, d: &mut Surface, b: R, act: Act, label: &str, on: bool) {
        let ui = d.ui;
        let c = if self.page == 5 && !ui.light && self.appearance.preset == 0 {
            match (on, self.hovered(act, b)) {
                (_, true) => 0x383a3d,
                (true, false) => 0x2d3034,
                (false, false) => 0x252628,
            }
        } else if on {
            ui.accent
        } else if self.hovered(act, b) {
            ui.hover
        } else {
            ui.button
        };
        d.round(b, (CONTROL * self.s).min(b.h / 4.), c);
        let label = tr(label);
        let size = (16. * self.s)
            .min(b.h * 0.55)
            .min(b.w / (label.chars().count().max(1) as f32 * 0.57))
            .max(9.);
        d.text(b, label, size, if c == ui.accent { ui.on_accent } else { ui.text }, true, false);
        self.hit(b, act, "");
    }
    fn select(&mut self, d: &mut Surface, b: R, list: List) {
        let ui = d.ui;
        let vals = options(list);
        let i = self.index(list);
        let s = self.s;
        let active = self.hovered(Select(list), b)
            || self
                .popup
                .as_ref()
                .is_some_and(|p| p.list == list && !p.closing);
        let profile = list == List::Profile;
        let color = if matches!(list,List::Priority(k) if k==self.group) {
            ui.accent
        } else {
            ui.field
        };
        d.frame(b, CONTROL * s, 1., if active { ui.focus } else { ui.control_edge }, color);
        let size = match list {
            List::Slot => 21.,
            List::Priority(_) | List::Repeat | List::AssignMacro => 14.,
            _ => 16.,
        } * s;
        let text = vals.get(i).map_or("—", String::as_str);
        let gap = if profile { 28. * s } else { 18. * s };
        d.text(
            r(b.x + 9. * s, b.y, b.w - gap - 19. * s, b.h),
            text,
            size,
            if color == ui.accent { ui.on_accent } else { ui.text },
            false,
            !profile,
        );
        let cx = b.right() - gap;
        let y = b.cy();
        for j in 0..(8. * s).round() as i32 {
            let w = (8. * s - j as f32).max(1.);
            d.fill(
                r(cx - w, y - 3. * s + j as f32, w * 2., 1.),
                if color == ui.accent { ui.on_accent } else if active { ui.text } else { ui.dim },
            )
        }
        self.hit(b, Select(list), "");
    }
    fn number(&mut self, d: &mut Surface, b: R, n: Number, value: u16) {
        let ui = d.ui;
        let editing = self.input.as_ref().filter(|p| p.0 == n);
        let text = editing
            .map(|p| format!("{}|", p.1))
            .unwrap_or_else(|| value.to_string());
        d.frame(
            b,
            CONTROL * self.s,
            1.,
            if editing.is_some() { ui.focus } else { ui.control_edge },
            ui.field,
        );
        d.numeric(b, &text, 16. * self.s, ui.text);
        self.hit(b, Num(n), "Type a number");
    }
    fn board(&mut self, d: &mut Surface, b: R, mini: bool, register_keys: bool) {
        let mut bounds = b.px();
        bounds.left = bounds.left.max(0);
        bounds.top = bounds.top.max(0);
        bounds.right = bounds.right.min(d.w);
        bounds.bottom = bounds.bottom.min(d.h);
        let width = 2 * (bounds.right - bounds.left);
        let height = 2 * (bounds.bottom - bounds.top);
        if width <= 0 || height <= 0 {
            return;
        }

        let slot = usize::from(mini);
        // Reuse the last supersampled layer during motion. Resolve a fresh
        // frame at rest, or when the lifted key or its drop target changes.
        let moving = self.caps.moving_cap()
            .map(|c| (self.caps.session.layout, c, self.caps.target()));
        let reuse = d.moving == moving && (moving.is_some() || self.caps.zooming());
        if reuse && d.scale_board(slot, bounds) {
            if !mini && self.caps.open {
                for (i, m) in MOUNTS.iter().enumerate() {
                    let k = KEYS.iter().find(|k| k.id == m.key).unwrap();
                    let rect = key_bounds(b, k.x, k.y, k.w);
                    self.caps.slots[i] = rect;
                    if let Some(c) = self.caps.session.layout.at(i).filter(|c| !self.caps.floating(*c)) {
                        self.hit(rect, Caps(Command::Grab(c)), c.spec().name);
                    }
                }
            }
            return;
        }
        if !mini { d.moving = moving; }
        let ui = d.ui;
        let mut layer = d.board_layers[slot]
            .take()
            .filter(|layer| layer.w >= width && layer.h >= height)
            .unwrap_or_else(|| {
                // Grow in blocks during the zoom. resolve_board uses the real stride.
                let round = |v: i32| (v + 127) / 128 * 128;
                Box::new(Surface::new(round(width), round(height)))
            });
        layer.ui = ui;
        layer.board_size = (width, height);
        layer.fill(
            r(0., 0., width as f32, height as f32),
            if mini { ui.rail } else { ui.bg },
        );
        self.draw_board(
            &mut layer,
            b,
            bounds.left as f32,
            bounds.top as f32,
            mini,
            register_keys,
        );
        d.resolve_board(bounds, &mut layer);
        d.board_layers[slot] = Some(layer);
    }

    fn draw_board(
        &mut self,
        d: &mut Surface,
        board: R,
        left: f32,
        top: f32,
        mini: bool,
        register_keys: bool,
    ) {
        let to_layer = |b: R| r((b.x - left) * 2., (b.y - top) * 2., b.w * 2., b.h * 2.);
        let ui = d.ui;
        let b = to_layer(board);
        let pitch = board.w / 19.44;
        let unit = pitch * 2.;
        d.round(b, unit * 0.78, CASE_RIM);
        d.round(b.inset(unit * 0.06), unit * 0.72, 0xcdd2d8);
        d.round(b.inset(unit * 0.17), unit * 0.61, CASE_BASE);
        recesses(d, b, unit);
        let cfg = &self.profile.blocks[0];
        let effect = cfg[9] as usize;
        let brightness = self.brightness_percent[effect] as f32 / 100.;
        let multicolor = effect != 14 && cfg[38 + effect] == 8;
        let rgb_keyboard = self.rgb_keyboard();
        let phase = self.rgb_phase;
        let speed = cfg[24 + effect].clamp(1, 5);
        let animated = phase.is_some() && self.rgb_animates();
        let caps = KEYS.map(|k| {
            let hit_rect = key_bounds(board, k.x, k.y, k.w);
            let cap = to_layer(hit_rect);
            let pressed = self.held[k.id]
                || (!mini && self.pressed == Some((Key(k.id), hit_rect)));
            let rgb = if animated && multicolor { 0 } else if multicolor {
                crate::lighting::preview_rgb(hue((k.x + k.w * 0.5) / 18.25 + 0.72))
            } else {
                rgb_keyboard[k.id]
            };
            let (rgb, intensity) = if animated {
                let position = (k.x + k.w * 0.5) / 18.25;
                let seconds = phase.unwrap_or_default();
                let age = self.key_pulse[k.id].map(|start| start.elapsed().as_secs_f32());
                let (shift, level) = crate::lighting::effect_sample(
                    effect, position, k.y / 6., k.id,
                    seconds * (5 - speed) as f32 * 0.25, age,
                );
                let rgb = if multicolor {
                    crate::lighting::preview_rgb(hue(position + 0.72 + shift))
                } else {
                    rgb
                };
                (rgb, level)
            } else {
                (rgb, 1.)
            };
            let light = if rgb == 0 || pressed { 0. } else { brightness * intensity };
            if light > 0. {
                key_glow(d, cap, rgb, light);
            }
            (k, cap, hit_rect, rgb, light, pressed)
        });
        let editing = self.caps.open && !mini;
        for (k, cap, hit_rect, rgb, light, pressed) in caps {
            let i = k.id;
            let white =
                k.w > 1. && i != 29 || k.x > 15. || i == 0 || k.y == 0. && k.x > 6. && k.x < 11.;
            let mut inside = cap.inset((unit * 0.037).round().max(1.));
            if pressed {
                inside.y += unit * 0.10;
                inside.h -= unit * 0.10;
            }
            let base = if pressed {
                0x90939a
            } else if white {
                crate::keycaps::WHITE
            } else {
                crate::keycaps::GREY
            };
            let ink = if animated {
                mix(0x48484a, rgb, light)
            } else if light > 0. {
                rgb
            } else {
                0x48484a
            };
            if !mini {
                let paired = self.page == 4
                    && CODES[i] != 0
                    && self
                        .pairs
                        .get(self.group)
                        .is_some_and(|g| g[1..].contains(&CODES[i]));
                let selected = self.selected == Some(i) && self.page == 1
                    || self.page == 2
                        && self.profile.blocks[0][9] == 14
                        && self
                            .lighting_keys
                            .as_ref()
                            .map_or(self.selected == Some(i), |keys| keys[i]);
                if !editing && !pressed && (selected || paired) {
                    let border = if selected {
                        ui.accent
                    } else {
                        0x248461
                    };
                    d.round(inside, unit * 0.10, border);
                    inside = inside.inset((unit * 0.045).round().max(1.));
                }
                if register_keys && !editing {
                    self.hit(hit_rect, Key(i), if multicolor { "" } else { LABELS[i] });
                }
            }
            if SUPPORTED {
                if let Some(slot) = MOUNTS.iter().position(|m| m.key == i) {
                    let layout = if editing {
                        self.caps.session.layout
                    } else {
                        self.caps.saved
                    };
                    let item = layout.at(slot);
                    let ink = if item == Some(Cap::RedEsc) {
                        // The translucent white insert still reflects ambient light when the LED is red.
                        mix(crate::keycaps::ESC_INSERT, rgb, 0.20 * light)
                    } else {
                        ink
                    };
                    if editing {
                        self.caps.slots[slot] = hit_rect;
                        self.caps.ink[slot] = ink;
                        if item.is_none_or(|c| self.caps.floating(c)) {
                            caps::switch(d, cap, ink, self.caps.target() == Some(slot));
                            continue;
                        }
                    }
                    if let Some(c) = item {
                        if editing && register_keys {
                            self.hit(hit_rect, Caps(Command::Grab(c)), c.spec().name);
                        }
                        caps::face(d, inside, unit, c, ink, pressed);
                        continue;
                    }
                }
            }
            caps::plastic(d, inside, unit, base);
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
            let text = caps::legend_rect(inside, unit);
            if pitch >= 10. || matches!(i, 76 | 82 | 89 | 95) {
                let font_size = legend_size(unit);
                match i {
                    17 | 77 => key_legend(d, text, font_size, i == 17, ink),
                    76 | 82 | 89 | 95 => key_arrow(d, text, unit, i, ink),
                    71 => {
                        for j in 0..4 {
                            let x = text.cx() + (j as f32 - 1.5) * unit * 0.064;
                            let y = text.cy() + (j % 2) as f32 * unit * 0.034;
                            let half = unit * if j == 1 || j == 2 { 0.084 } else { 0.042 };
                            d.line(x, y - half, x, y + half, (unit * 0.023).max(1.), ink);
                        }
                    }
                    29 => d.line(
                        text.cx() - unit * 0.3,
                        text.cy(),
                        text.cx() + unit * 0.3,
                        text.cy(),
                        (unit * 0.035).max(1.),
                        ink,
                    ),
                    79 => {
                        let x = text.cx() - unit * 0.135;
                        let y = text.cy().floor() + 0.5;
                        d.line(
                            x,
                            y,
                            text.cx() + unit * 0.17,
                            y,
                            (unit * 0.018).max(1.),
                            ink,
                        );
                        key_arrow(d, r(x, y, 0., 0.), unit, i, ink);
                    }
                    _ => d.legend(text, label, font_size, ink),
                }
            } else if !mini || i != 29 {
                d.fill(
                    r(text.cx() - unit * 0.11, text.cy(), unit * 0.22, 1.),
                    ink,
                )
            }
        }
        let caps_lock = unsafe { GetKeyState(0x14) } & 1 != 0;
        let scroll_lock = unsafe { GetKeyState(0x91) } & 1 != 0;
        // Keep Win Lock unlit because its hardware state is unavailable.
        for (j, active) in [caps_lock, scroll_lock, false].into_iter().enumerate() {
            let bar = r(
                b.x + 1.88 * unit,
                b.y + (0.73 + j as f32 * 0.33) * unit,
                unit * 0.46,
                unit * 0.115,
            );
            if active {
                d.round(bar.inset(-unit * 0.043), unit * 0.1, 0x7dc7ef)
            }
            d.round(bar, unit * 0.08, if active { 0xb3e7ff } else { 0x747474 });
        }
    }
    pub fn render(&mut self, d: &mut Surface) {
        d.ui = self.appearance.palette();
        let ui = d.ui;
        self.hits.clear();
        self.board_bounds = R::default();
        self.mini_board = R::default();
        d.overflow.clear();
        self.dirty = false;
        let (w, h) = (d.w as f32, d.h as f32);
        if (self.w, self.h) != (w, h) {
            self.cap_pointer(None);
        }
        let t = self.caps.tick(self.reduced);
        self.w = w;
        self.h = h;
        let compact = w < 1000.;
        let s = (w / 1920.).min(h / 960.).clamp(0.70, 2.4);
        self.s = s;
        let head = (84. * s).min(h * 0.105);
        let side = if compact { 0. } else { (w * 0.25).max(260.) };
        let main = w - side;
        let wide = ((w - 1200.) / 480.).clamp(0., 1.);
        let pad = if compact {
            w * 0.025
        } else {
            main * (0.045 + 0.0272 * wide)
        };
        let left = pad;
        let width = main - 2. * pad;
        let right = left + width;
        let top = head + if compact { 58. * s } else { 0. };
        let height = h - top;
        let title = top + height * 0.056;
        let size = 47. * s;
        let panel = r(left, top + height * 0.531, width, height * 0.469 - 16. * s);
        self.inspector = match self.page {
            3 => r(left, top + height * 0.145 - 32. * s, width, height * 0.855 + 32. * s),
            5 => r(left, top, width, h - top),
            _ => panel,
        };
        d.fill(r(0., 0., w, h), ui.bg);
        d.fill(r(0., 0., w, head), ui.panel);
        d.fill(r(0., head - 1., w, 1.), ui.edge);
        d.text(
            r(23. * s, 0., 85. * s, head),
            "DeltaUI",
            20. * s,
            ui.text,
            false,
            true,
        );
        d.text(r(108. * s, 0., 78. * s, head), concat!("v", env!("CARGO_PKG_VERSION")),
               15. * s, ui.dim, false, false);
        let status = if self.pending.is_some() {
            tr(self.busy).to_string()
        } else {
            let mut status = if self.online() {
                String::new()
            } else {
                format!("{}   ", tr("Offline preview"))
            };
            if self.changed() {
                status += tr("Unsaved");
                status += "   "
            }
            status + tr(&self.status)
        };
        if !status.is_empty() {
            let ink = if self.pending.is_some() {
                ui.focus
            } else if self.error {
                ui.error
            } else if self.changed() {
                ui.warning
            } else {
                ui.dim
            };
            let width = ((status.chars().count() as f32 * 8.6 + 40.) * s).min(w - 571. * s);
            let pill = r(((w - width) / 2.).min(w - 380. * s - width), head / 2. - 17. * s, width, 34. * s);
            d.frame(pill, pill.h / 2., 1., mix(ui.panel, ink, 0.28), mix(ui.panel, ink, 0.08));
            d.text(pill.inset(4. * s), &status, 15. * s, ink, true, true);
        }
        // Let outgoing controls clear the board before the spring settles.
        let leaving = (t * 1.28).min(1.);
        if leaving < 1. {
            let (px, py, pw, nx, ny, nw) = if compact {
                d.fill(r(0., head, w, 58. * s), ui.rail);
                (
                    left,
                    head + 8. * s,
                    235. * s,
                    right - 330. * s,
                    head + 6. * s,
                    330. * s,
                )
            } else {
                d.fill(r(main, head, side, h - head), ui.rail);
                d.fill(r(main, head, 1., h - head), ui.edge);
                let x = main + side * 0.1;
                let sw = side * 0.8;
                d.text(
                    r(x, head + 14. * s, sw, 30. * s),
                    "Keyboard",
                    16. * s,
                    ui.text,
                    false,
                    false,
                );
                let mw = sw;
                let mini = r(
                    x,
                    head + 60. * s,
                    mw,
                    mw * 7.48 / 19.44,
                );
                self.mini_board = mini;
                self.board(d, mini, true, false);
                let y = (mini.bottom() + 52. * s).min(h - 166. * s);
                d.text(
                    r(x, y - 42. * s, sw, 30. * s),
                    "Current Profile",
                    16. * s,
                    ui.text,
                    false,
                    false,
                );
                d.text(
                    r(x, y + 64. * s, sw, 24. * s),
                    "Tools",
                    16. * s,
                    ui.text,
                    false,
                    false,
                );
                (x, y, sw, x, y + 100. * s, sw)
            };
            if !compact || self.page != 5 {
                for (i, (a, name, tip)) in [
                    (Import, "import", "Import"),
                    (Export, "export", "Export"),
                    (Read, "read", "Read from keyboard"),
                ]
                .iter()
                .enumerate()
                {
                    let x = if compact {
                        px + pw + 24. * s
                    } else {
                        px + pw - 94. * s
                    };
                    self.icon(
                        d,
                        r(x + i as f32 * 34. * s, head + 16. * s, 26. * s, 26. * s),
                        *a,
                        name,
                        tip,
                        false,
                        true,
                    )
                }
                self.select(
                    d,
                    r(px, py, pw, if compact { 42. * s } else { 48. * s }),
                    List::Profile,
                );
            }
            let pages = self.navigation.pages().collect::<Vec<_>>();
            let pitch = if pages.len() > 1 { (nw - size) / (pages.len() - 1) as f32 } else { 0. };
            for (index, page) in pages.into_iter().enumerate() {
                self.icon(
                    d,
                    r(nx + index as f32 * pitch, ny, size, size),
                    Page(page),
                    ICONS[page],
                    PAGES[page],
                    self.page == page,
                    false,
                )
            }
        }
        if self.page == 5 {
            self.board_bounds = R::default();
            let y = top + 14. * s;
            self.settings(d, r(left, y, width, h - y - 18. * s));
        } else {
            if leaving > 0. && leaving < 1. {
                if compact {
                    d.tint(r(0., head, w, 58. * s), ui.bg, leaving);
                } else {
                    d.slide(r(main, head, side, h - head), side * leaving, 0., leaving);
                }
            }
            self.icon(
                d,
                r(left + 3. * s, title - size / 2., size, size),
                Page(self.page),
                ICONS[self.page],
                PAGES[self.page],
                true,
                false,
            );
            d.text(
                r(left + 65. * s, title - size / 2., 200. * s, size),
                PAGES[self.page],
                23. * s,
                ui.text,
                false,
                false,
            );
            if self.page == 3 {
                self.macro_view(
                    d,
                    r(left, top + height * 0.145, width, height * 0.51),
                    r(left, top + height * 0.68, width, height * 0.32 - 18. * s),
                    title,
                )
            } else {
                let width_fraction = if compact {
                    0.936
                } else {
                    0.792 - 0.132 * wide
                };
                // Fit the whole cable above the case. Keep the title and
                // the lighting shortcut clear on either side of the coil.
                let available = panel.y - top - 16. * s;
                let unit = (width * width_fraction * 0.96 / 19.44)
                    .min(available / (7.48 + CABLE_HEIGHT / PHOTO_PITCH))
                    .max(1.);
                let bw = 19.44 * unit;
                let bh = 7.48 * unit;
                let spare = (available - bh - CABLE_HEIGHT * unit / PHOTO_PITCH).max(0.);
                let x = (main - bw) / 2. + width * 0.1 * wide;
                let max_x = right - 60. * s - 16.7 * unit;
                self.board_bounds = r(
                    x.min(max_x).max(left),
                    panel.y - 10. * s - spare * 0.5 - bh,
                    bw,
                    bh,
                );
                let (expanded, bar) = caps::geometry(w, h, head, s);
                if self.caps.active() {
                    if leaving < 1. {
                        self.lighting(d, panel);
                        d.slide(r(0., panel.y, main, h - panel.y), 0., panel.h * leaving, leaving);
                    }
                    d.tint(r(left, title - size / 2., 270. * s, size), ui.bg, leaving);
                    self.hits.clear();
                    d.overflow.clear();
                    self.board_bounds = blend(self.board_bounds, expanded, t);
                }
                draw_coil(d, self.board_bounds);
                self.board(d, self.board_bounds, false, true);
                if self.caps.active() {
                    self.cap_panel(d, bar, t);
                    if !self.caps.open {
                        self.hits.clear();
                    }
                } else {
                    match self.page {
                        1 => self.assignment(d, panel, title),
                        2 => self.lighting(d, panel),
                        4 => self.snap_view(d, panel),
                        _ => (),
                    }
                }
            }
        }
        if let Some(selection) = &self.selection_drag {
            if selection.moved {
                let b = selection.rect;
                for (x1, y1, x2, y2) in [
                    (b.x, b.y, b.right(), b.y),
                    (b.right(), b.y, b.right(), b.bottom()),
                    (b.right(), b.bottom(), b.x, b.bottom()),
                    (b.x, b.bottom(), b.x, b.y),
                ] {
                    d.line(x1, y1, x2, y2, 1.5 * s, ui.accent);
                }
            }
        }
        if !self.caps.confirm {
            use crate::updates::Status;
            let (label, ink) = match self.updates {
                Status::Checking => ("Checking for updates…", ui.dim),
                Status::Failed => ("Check failed", ui.warning),
                Status::Available => ("Update available", ui.focus),
                Status::Current => ("Up to date", ui.dim),
            };
            let status = r(w - 369. * s, 0., 204. * s, head);
            let action = r(w - 157. * s, (head - 36. * s) / 2., 137. * s, 36. * s);
            if self.updates == Status::Checking {
                d.text(r(status.x, 0., action.right() - status.x, head), label, 15. * s, ink, true, false);
            } else {
                d.text(status, label, 15. * s, ink, true, false);
                if self.updates == Status::Available {
                    self.button(d, action, OpenRelease, "View release", true);
                } else {
                    self.button(d, action, CheckUpdates, "Check updates", false);
                }
            }
        }
        self.draw_feedback(d, false);
        if let Some((text, anchor)) = &self.tip {
            if let Some(Key(i)) = self.hover {
                let rgb = self.color(i);
                let tip = r(anchor.cx() - 83. * s, anchor.y - 44. * s, 166. * s, 38. * s);
                d.round(tip, 6. * s, ui.panel);
                d.frame(r(tip.x + 7. * s, tip.y + 6. * s, 26. * s, 26. * s),
                    4. * s, 1., ui.dim, rgb);
                d.text(r(tip.x + 39. * s, tip.y, 122. * s, tip.h),
                    &format!("{text}  #{rgb:06X}"), 14. * s, ui.text, true, true);
                return;
            }
            let width = ((tr(text).chars().count() as f32 * 8.6 + 22.) * s).min(w - 4.);
            let tip = r(
                (anchor.cx() - width / 2.).clamp(2., w - width - 2.),
                if anchor.y < 48. * s {
                    anchor.bottom() + 5. * s
                } else {
                    anchor.y - 43. * s
                },
                width,
                36. * s,
            );
            d.round(tip, 5. * s, ui.accent);
            d.text(tip, text, 16. * s, ui.on_accent, true, false);
        }
    }

    pub fn render_rgb_frame(&mut self, d: &mut Surface) {
        if self.mini_board.w > 0. {
            self.board(d, self.mini_board, true, false);
        }
        if self.board_bounds.w > 0. {
            self.board(d, self.board_bounds, false, false);
            self.draw_feedback(d, true);
        }
    }

    fn draw_feedback(&self, d: &mut Surface, keys_only: bool) {
        let ui = d.ui;
        for hit in &self.hits {
            let b = hit.rect;
            let act = hit.act;
            if keys_only && !matches!(act, Key(_) | Caps(Command::Grab(_))) {
                continue;
            }
            let radius = match act {
                Key(_) => b.h * 0.10,
                Swatch(_) | Record | Stop => b.h / 2.,
                _ => (CONTROL * self.s).min(b.h / 4.),
            };
            if let Key(i) = act {
                if self.held[i] || self.pressed == Some((act, b)) {
                    continue;
                }
            }
            if !self.enabled_action(act) {
                if !matches!(act, Key(_)) {
                    d.tint(b, ui.panel, 0.50);
                }
            } else if self.pressed == Some((act, b)) {
                d.ring(b, radius, (3. * self.s).max(2.), ui.text);
            } else if self.hovered(act, b) && !matches!(act, Select(_)) {
                d.ring(b, radius, (1.5 * self.s).max(1.), ui.focus);
            }
        }
        if let Some(act) = self.focus.filter(|&act| self.enabled_action(act) && (!keys_only || matches!(act, Key(_)))) {
            if let Some(hit) = self.hits.iter().find(|h| h.act == act) {
                let b = hit.rect;
                if matches!(act, Key(i) if self.held[i] || self.pressed == Some((act, b))) {
                    return;
                }
                let radius = (CONTROL * self.s).min(b.h / 4.);
                d.ring(b.inset(-2.), radius + 2., 2., ui.field);
                d.ring(b.inset(-1.), radius + 1., 2., ui.focus)
            }
        }
    }

    fn assignment(&mut self, d: &mut Surface, b: R, title: f32) {
        let ui = d.ui;
        let s = self.s;
        self.button(
            d,
            r(b.x + 205. * s, title - 22. * s, 48. * s, 44. * s),
            Layer,
            "Fn1",
            self.layer == 1,
        );
        if self.navigation.visible(2) {
            self.icon(
                d,
                r(b.right() - 53. * s, title - 22. * s, 45. * s, 45. * s),
                Page(2),
                "sun",
                "Open lighting settings",
                false,
                false,
            );
        }
        let sample = r(b.x, b.y, b.w * 0.2, b.h);
        let body = r(b.x + b.w * 0.22, b.y, b.w * 0.78, b.h);
        d.card(sample, s);
        d.card(body, s);
        let key = r(sample.cx() - 40. * s, b.y + b.h * 0.07, 80. * s, 80. * s);
        d.frame(key, 5. * s, 3. * s, ui.control_edge, ui.button);
        if let Some(i) = self.selected {
            d.text(key, LABELS[i], 15. * s, ui.text, true, false);
            d.text(
                r(sample.x + 4., key.bottom() + 7. * s, sample.w - 8., 40. * s),
                &description(self.binding()),
                15. * s,
                ui.text,
                true,
                false,
            );
        }
        self.icon(
            d,
            r(
                sample.cx() - 24. * s,
                b.bottom() - b.h * 0.22,
                48. * s,
                48. * s,
            ),
            Save,
            "save",
            "Save changes",
            self.changed(),
            false,
        );
        let icon = (35. * s).min(b.h * 0.1);
        for i in 0..8 {
            self.icon(
                d,
                r(
                    body.x + body.w * (i as f32 + 0.5) / 8. - icon / 2.,
                    body.y + b.h * 0.06 - icon / 2.,
                    icon,
                    icon,
                ),
                Tab(i),
                ASSIGN[i],
                TIPS[i],
                i == self.tab,
                false,
            )
        }
        let inner = r(
            body.x + 19. * s,
            b.y + b.h * 0.12,
            body.w - 38. * s,
            b.h * 0.85,
        );
        let (x, y, w) = (inner.x, inner.y, inner.w);
        let fw = w * 0.235;
        let h = 36. * s;
        match self.tab {
            0 if self.selected.is_none() => d.text(
                inner, "Select a key on the white keyboard first.", 16. * s, ui.dim, true, false,
            ),
            0 => self.button(
                d,
                r(x, y + 24. * s, 190. * s, h),
                Default,
                "Restore default",
                false,
            ),
            1 => {
                for a in 0..2 {
                    self.button(
                        d,
                        r(x + a as f32 * w * 0.135, y, w * 0.122, inner.h * 0.115),
                        Area(a),
                        if a == 0 { "Area 1" } else { "Area 2" },
                        self.area == a,
                    )
                }
                let step = inner.h * 0.145;
                for k in KEYS {
                    if (k.x >= 15.) != (self.area == 1) {
                        continue;
                    }
                    let unit = w / if self.area == 0 { 15. } else { 3. };
                    let rect = r(
                        x + (k.x - if self.area == 1 { 15.2 } else { 0. }) * unit,
                        y + inner.h * 0.16 + k.y.floor() * step,
                        k.w * unit,
                        step,
                    )
                    .inset(2.6 * s);
                    let code = if k.id == 71 {
                        1536
                    } else {
                        256 + CODES[k.id] as u16
                    };
                    let on = self.selected.is_some() && code == self.binding();
                    self.button(d, rect, Bind(code), LABELS[k.id], on);
                }
            }
            2 | 4 | 6 => {
                let items = match self.tab {
                    2 => MOUSE
                        .iter()
                        .enumerate()
                        .map(|(i, &t)| (t, 2305 + i as u16))
                        .collect::<Vec<_>>(),
                    4 => MEDIA.to_vec(),
                    _ => FN.to_vec(),
                };
                for (i, (name, code)) in items.into_iter().enumerate() {
                    self.button(
                        d,
                        r(
                            x + (i % 4) as f32 * w / 4.,
                            y + 24. * s + (i / 4) as f32 * 52. * s,
                            w * 0.24,
                            h,
                        ),
                        Bind(code),
                        name,
                        self.selected.is_some() && code == self.binding(),
                    )
                }
            }
            3 => {
                for (j, (label, list)) in [
                    ("Select Macro", List::AssignMacro),
                    ("Select Type of Macro", List::Repeat),
                ]
                .into_iter()
                .enumerate()
                {
                    let x = x + j as f32 * w * 0.30;
                    d.text(
                        r(x, y + 17. * s, w * 0.29, h),
                        label,
                        16. * s,
                        ui.text,
                        false,
                        false,
                    );
                    self.select(d, r(x, y + 53. * s, fw.max(145. * s), h), list)
                }
                if (2..=255).contains(&self.repeats) {
                    d.text(
                        r(x + w * 0.6, y + 17. * s, fw, h),
                        "Repeat count",
                        16. * s,
                        ui.text,
                        false,
                        false,
                    );
                    self.number(
                        d,
                        r(x + w * 0.6, y + 53. * s, fw, h),
                        Number::Count,
                        self.repeats,
                    )
                }
                if self.selected.is_some() {
                    self.button(d, r(x, y + 110. * s, fw, h), AssignMacro, "Assign", true)
                }
            }
            5 => {
                for (i, m) in MODS.iter().enumerate() {
                    self.button(
                        d,
                        r(x + i as f32 * fw, y + 18. * s, fw * 0.92, h),
                        Mod(i),
                        m,
                        self.modifiers & (1 << i) != 0,
                    )
                }
                self.select(d, r(x, y + 80. * s, fw, h), List::Shortcut);
                self.button(
                    d,
                    r(x + fw + 20. * s, y + 80. * s, fw, h),
                    Shortcut,
                    "Assign",
                    true,
                )
            }
            7 => self.button(
                d,
                r(x, y + 20. * s, 180. * s, h),
                if self.selected.is_some() && self.binding() == 0 {
                    Default
                } else {
                    Bind(0)
                },
                if self.selected.is_some() && self.binding() == 0 {
                    "Restore default"
                } else {
                    "Disable key"
                },
                false,
            ),
            _ => (),
        }
    }
    fn lighting(&mut self, d: &mut Surface, b: R) {
        let ui = d.ui;
        let s = self.s;
        d.card(b, s);
        let x = b.x + 20. * s;
        let cfg = self.profile.blocks[0];
        let e = cfg[9] as usize;
        self.select(d, r(x, b.y + 18. * s, 200. * s, 41. * s), List::Effect);
        if SUPPORTED {
            let width = (b.w - 380. * s).min(266. * s);
            self.button(
                d,
                r(x + 220. * s, b.y + 18. * s, width, 41. * s),
                Caps(Command::Open),
                "Change keycap",
                false,
            );
        }
        self.icon(
            d,
            r(b.right() - 120. * s, b.y + 21. * s, 30. * s, 30. * s),
            Power,
            "power",
            "Toggle lighting",
            self.brightness_percent[e] > 0,
            false,
        );
        self.icon(
            d,
            r(b.right() - 60. * s, b.y + 21. * s, 30. * s, 30. * s),
            Save,
            "save",
            "Save changes",
            self.changed(),
            false,
        );
        let y = b.y + (b.h * 0.25).max(71. * s);
        let lx = b.x + b.w * 0.415;
        let rx = b.x + b.w * 0.69;
        let h = 36. * s;
        d.text(
            r(x, y, 180. * s, 24. * s),
            "Brightness",
            16. * s,
            ui.text,
            false,
            false,
        );
        d.text(
            r(lx, y, 180. * s, 24. * s),
            if e == 14 { "Select Area" } else { "Speed" },
            16. * s,
            ui.text,
            false,
            false,
        );
        self.select(
            d,
            r(lx, y + 44. * s, (b.w * 0.21).min(195. * s), h),
            if e == 14 { List::Palette } else { List::Speed },
        );
        if e != 14 {
            self.button(
                d,
                r(lx, y + 110. * s, 150. * s, h),
                Multi,
                "Multicolor",
                cfg[38 + e] == 8,
            )
        }
        let a = r(x + 14. * s, y + 60. * s, b.w * 0.33 - 101. * s, 11. * s);
        let percent = self.brightness_percent[e];
        let t = a.w * percent as f32 / 100.;
        d.round(a, 6. * s, ui.control_edge);
        d.round(r(a.x, a.y, t, a.h), 6. * s, ui.accent);
        d.frame(
            r(a.x + t - 9. * s, a.cy() - 9. * s, 18. * s, 18. * s),
            9. * s, 1., ui.control_edge, 0xffffff,
        );
        self.hit(
            r(a.x, a.cy() - 16. * s, a.w, 32. * s),
            Brightness,
            "Arrows adjust by 1%. USB saves the nearest 25%.",
        );
        symbol(
            d,
            r(a.right() + 18. * s, a.cy() - 10. * s, 19. * s, 19. * s),
            "sun",
            ui.dim,
        );
        let out = r(a.right() + 44. * s, a.cy() - 18. * s, 65. * s, h);
        d.frame(out, 5. * s, 1., ui.dim, ui.panel);
        d.numeric(out, &format!("{percent}%"), 16. * s, ui.text);
        let [tone, sat, val] = self.hsv;
        let palette = r(rx, y, b.w * 0.172, (b.h * 0.398).min(165. * s));
        let base = hue(tone);
        d.shade(palette, 0., |u, v| mix(0, mix(0xffffff, base, u), 1. - v));
        self.hit(palette, Square, "");
        let band = r(rx, palette.bottom() + b.h * 0.04, palette.w, b.h * 0.06);
        d.shade(band, 0., |u, _| hue(u));
        self.hit(band, Hue, "");
        for (cx, cy) in [
            (rx + sat * palette.w, y + (1. - val) * palette.h),
            (rx + tone * band.w, band.cy()),
        ] {
            let marker = r(cx - 12. * s, cy - 12. * s, 24. * s, 24. * s);
            d.ring(marker.inset(-1.), 12. * s + 1., 4. * s, 0x15161a);
            d.ring(marker, 12. * s, 2. * s, 0xffffff);
        }
        let c = self.color(self.selected.unwrap_or(9)).to_be_bytes();
        for (i, label) in ["R", "G", "B"].iter().enumerate() {
            let yy = y + i as f32 * b.h * 0.14;
            let xx = palette.right() + 15. * s;
            d.text(r(xx, yy, 18. * s, h), label, 16. * s, ui.text, true, false);
            self.number(
                d,
                r(xx + 21. * s, yy, (b.right() - xx - 32. * s).min(78. * s), h),
                Number::Channel(i),
                c[i + 1] as u16,
            )
        }
        let cy = b.bottom() - b.h * 0.127;
        d.text(
            r(rx, cy - 16. * s, 52. * s, 32. * s),
            "Basic",
            15. * s,
            ui.text,
            false,
            false,
        );
        let step = (b.right() - rx - 62. * s) / 9.;
        let dot = (23. * s).min(step - 3.);
        for (i, c) in BASIC.iter().enumerate() {
            let rect = r(
                rx + 46. * s + step * (i as f32 + 0.5) - dot / 2.,
                cy - dot / 2.,
                dot,
                dot,
            );
            d.round(rect, dot / 2., *c);
            if *c == self.color(self.selected.unwrap_or(9)) {
                d.ring(rect.inset(-2.), dot / 2. + 2., 1.5, ui.text);
            }
            self.hit(rect.inset(-2.), Swatch(i), "");
        }
    }
    fn snap_view(&mut self, d: &mut Surface, b: R) {
        let ui = d.ui;
        let s = self.s;
        let b = r(b.x + 22. * s, b.y, b.w - 22. * s, b.h);
        d.card(b, s);
        let cy = b.y + b.h * 0.10;
        d.text(
            r(b.x + 36. * s, cy - 20. * s, 150. * s, 40. * s),
            "Key Priority",
            18. * s,
            ui.text,
            false,
            true,
        );
        let toggle = r(b.x + b.w * 0.18, cy - 17. * s, 60. * s, 34. * s);
        d.round(toggle, 17. * s, if self.enabled { ui.accent } else { ui.control_edge });
        d.round(
            r(
                toggle.x + if self.enabled { 29. * s } else { 3. * s },
                cy - 14. * s,
                28. * s,
                28. * s,
            ),
            14. * s,
            if self.enabled { ui.on_accent } else { 0xffffff },
        );
        self.hit(toggle, Enable, "Key Priority");
        for (offset, text, width) in [
            (0., "FN", 82.),
            (110., "+", 26.),
            (152., "Right Shift", 126.),
        ] {
            let k = r(
                b.x + b.w * 0.32 + offset * s,
                cy - 22. * s,
                width * s,
                44. * s,
            );
            if text != "+" {
                d.frame(k, 5. * s, 1.5 * s, ui.control_edge, ui.panel)
            }
            d.text(k, text, 18. * s, ui.text, true, false);
        }
        self.icon(
            d,
            r(b.right() - 60. * s, cy - 19. * s, 38. * s, 38. * s),
            Save,
            "save",
            "Save changes",
            self.changed(),
            false,
        );
        let y = b.y + b.h * 0.2;
        d.fill(r(b.x, y, b.w, 1.6 * s), ui.edge);
        for (i, text) in [
            "Select 2 keys from your keyboard.",
            "Key Priority monitors 2 selected keys.",
        ]
        .iter()
        .enumerate()
        {
            d.text(
                r(
                    b.x + 14. * s,
                    y + (12. + 46. * i as f32) * s,
                    b.w * 0.47,
                    26. * s,
                ),
                text,
                15. * s,
                ui.text,
                false,
                false,
            )
        }
        let sz = (74. * s).min(b.h * 0.20);
        for n in 1..=2 {
            let sq = r(
                b.x + b.w * (0.065 + 0.125 * n as f32) - sz / 2.,
                b.bottom() - b.h * 0.13 - sz,
                sz,
                sz,
            );
            d.text(
                r(sq.x, sq.y - 35. * s, sq.w, 26. * s),
                &message("Key {}", &[&n]),
                15. * s,
                ui.text,
                true,
                false,
            );
            d.frame(
                sq,
                10. * s,
                2. * s,
                if n == self.target { ui.accent } else { ui.button },
                ui.button,
            );
            let value = self.pairs.get(self.group).map_or(0, |p| p[n]);
            d.text(sq, &key_name(value), 17. * s, ui.text, true, false);
            self.hit(sq, Target(n), "");
        }
        let x = b.cx() + 14. * s;
        let w = b.w * 0.5 - 30. * s;
        self.button(
            d,
            r(x, y + 11. * s, w, 44. * s),
            NewPair,
            "Create a new group",
            false,
        );
        let step = 43. * s;
        let start = y + 64. * s;
        self.visible = ((b.bottom() - start) / step).floor().max(1.) as usize;
        self.scroll = self
            .scroll
            .min(self.pairs.len().saturating_sub(self.visible));
        for i in self.scroll..(self.scroll + self.visible).min(self.pairs.len()) {
            let line = r(x, start + step * (i - self.scroll) as f32, w, step - 6. * s);
            let pair = self.pairs[i];
            d.round(line, 3. * s, if self.group == i { ui.accent } else { ui.subtle });
            let k = r(x, line.y, w * 0.46, line.h);
            d.text(
                k,
                &format!(
                    "{}     {} , {}",
                    i + 1,
                    key_name(pair[1]),
                    key_name(pair[2])
                ),
                16. * s,
                if self.group == i { ui.on_accent } else { ui.text },
                true,
                false,
            );
            self.hit(k, Pair(i), "");
            self.select(d, r(k.right(), line.y, w * 0.43, line.h), List::Priority(i));
            self.icon(
                d,
                r(
                    line.right() - 30. * s,
                    line.cy() - 12. * s,
                    24. * s,
                    24. * s,
                ),
                DeletePair(i),
                "close",
                "Remove group",
                false,
                true,
            )
        }
    }
    fn macro_view(&mut self, d: &mut Surface, list: R, b: R, title: f32) {
        let ui = d.ui;
        let s = self.s;
        self.select(
            d,
            r(b.right() - 344. * s, title - 19. * s, 155. * s, 38. * s),
            List::Slot,
        );
        self.icon(
            d,
            r(b.right() - 110. * s, title - 18. * s, 36. * s, 36. * s),
            Clear,
            "trash",
            "Clear macro",
            false,
            true,
        );
        d.card(list, s);
        d.card(b, s);
        for (i, act) in [Record, Stop].into_iter().enumerate() {
            let a = r(
                list.x + (14. + i as f32 * 66.) * s,
                list.y - 25. * s,
                41. * s,
                41. * s,
            );
            d.round(a.inset(-6. * s), 27. * s, ui.bg);
            d.frame(a, 21. * s, 1., ui.edge, ui.bg);
            if i == 0 {
                d.round(
                    a.inset(15. * s),
                    7. * s,
                    if self.recording.is_some() {
                        0xf25252
                    } else {
                        ui.accent
                    },
                )
            } else {
                d.frame(a.inset(15. * s), 1., 1., ui.text, ui.bg)
            }
            self.hit(
                a,
                act,
                if i == 0 {
                    "Record keyboard"
                } else {
                    "Stop recording"
                },
            );
        }
        if self.recording.is_some() {
            d.text(
                r(list.x + 145. * s, list.y - 11. * s, 290. * s, 25. * s),
                &message("Recording   {} / 80", &[&self.events.len()]),
                15. * s,
                ui.text,
                false,
                false,
            )
        }
        if self.events.is_empty() && self.recording.is_none() {
            d.text(list, "Start recording to add events.", 16. * s, ui.dim, true, false);
        }
        let step = 42. * s;
        self.visible = ((list.h - 36. * s) / step).floor().max(1.) as usize;
        self.scroll = self
            .scroll
            .min(self.events.len().saturating_sub(self.visible));
        for i in self.scroll..(self.scroll + self.visible).min(self.events.len()) {
            let ev = self.events[i];
            let line = r(
                list.x + 18. * s,
                list.y + 26. * s + step * (i - self.scroll) as f32,
                list.w - 36. * s,
                step - 5. * s,
            );
            d.round(
                line,
                5. * s,
                if Some(i) == self.event {
                    ui.accent
                } else {
                    ui.subtle
                },
            );
            for (n, v) in [
                format!("{:02}", i + 1),
                key_name(ev[0] as u8),
                if ev[1] == 1 {
                    "Key down".into()
                } else {
                    "Key up".into()
                },
                format!("{} ms", ev[2]),
            ]
            .iter()
            .enumerate()
            {
                let cell = r(line.x + line.w * n as f32 / 4., line.y, line.w / 4., line.h);
                let ink = if Some(i) == self.event { ui.on_accent } else { ui.text };
                if n == 0 || n == 3 {
                    d.numeric(cell, v, 16. * s, ink);
                } else {
                    d.text(cell, v, 16. * s, ink, true, false);
                }
            }
            self.hit(line, Event(i), "Edit event");
        }
        self.select(
            d,
            r(b.x + 20. * s, b.y + 16. * s, 183. * s, 41. * s),
            List::Mode,
        );
        self.icon(
            d,
            r(b.right() - 108. * s, b.y + 15. * s, 34. * s, 34. * s),
            Apply,
            "check",
            "Apply event",
            false,
            false,
        );
        self.icon(
            d,
            r(b.right() - 58. * s, b.y + 15. * s, 34. * s, 34. * s),
            Save,
            "save",
            "Save changes",
            self.changed(),
            false,
        );
        let y = b.y + (b.h * 0.34).max(62. * s);
        let pitch = (b.w - 26. * s) * 0.20;
        for (i, label) in [
            "Select Action",
            "Key Press/Release",
            "Select Key",
            "",
            "Delay time (ms)",
        ]
        .iter()
        .enumerate()
        {
            let x = b.x + 20. * s + i as f32 * pitch;
            d.text(
                r(x, y, pitch - 8. * s, 25. * s),
                label,
                15.5 * s,
                ui.text,
                false,
                false,
            );
            let sel = r(x, y + 34. * s, pitch - 19. * s, 37. * s);
            if i == 4 {
                self.number(d, sel, Number::Delay, self.delay)
            } else if (i == 2 && self.mouse) || (i == 3 && !self.mouse) {
                d.frame(sel, 4. * s, 1., ui.edge, ui.panel);
                if i == 3 {
                    d.text(sel, "Left Click", 15. * s, ui.dim, true, false)
                }
            } else {
                self.select(
                    d,
                    sel,
                    [List::Action, List::Direction, List::MacroKey, List::Mouse][i],
                )
            }
        }
        if self.mouse {
            self.button(
                d,
                r(b.x + 20. * s, b.bottom() - 40. * s, 365. * s, 32. * s),
                MouseBinding,
                "Assign this mouse button to a key",
                false,
            )
        }
    }
    fn settings(&mut self, d: &mut Surface, b: R) {
        let ui = d.ui;
        use crate::settings::SETTINGS_PAGE;

        let s = self.s;
        d.card(b, s);
        let padding = 28. * s;
        let x = b.x + padding;
        let heading = r(x, b.y + 16. * s, 36. * s, 36. * s);
        symbol(d, heading.inset(6. * s), ICONS[SETTINGS_PAGE], ui.text);
        d.text(r(heading.right() + 10. * s, heading.y, b.w - 6. * padding, heading.h),
            "Settings", 23. * s, ui.text, false, true);

        let back = if self.navigation.visible(self.page_before_settings)
            && self.page_before_settings != SETTINGS_PAGE
        {
            self.page_before_settings
        } else {
            self.navigation.startup()
        };
        if back != SETTINGS_PAGE {
            let close = r(b.right() - padding - 34. * s, heading.y, 34. * s, 34. * s);
            self.icon(d, close, Page(back), "close", "Close settings", false, true);
        }

        let gap = 22. * s;
        let content_width = b.w - 2. * padding - gap;
        let width = (content_width * 0.45).min(380. * s);
        let nav_width = content_width - width;
        let label_height = 18. * s;
        let row_gap = 8. * s;
        let mut y = b.y + 68. * s;
        let available = b.bottom() - y - 22. * s - 3. * label_height - 8. * row_gap;
        let row = (available / 9.).min(40. * s);
        let right = x + width + gap;
        let appearance_height = 118. * s;
        self.appearance_settings(d, r(right, y, nav_width, appearance_height));
        let nav_y = y + appearance_height;
        self.navigation_settings(d, r(right, nav_y, nav_width, b.bottom() - nav_y - padding));

        for (label, list) in [
            ("Language", List::Language),
            ("Polling rate", List::Poll),
            ("Debounce", List::Debounce),
        ] {
            d.text(r(x, y, width, label_height), label, 15. * s, ui.text, false, false);
            y += label_height;
            self.select(d, r(x, y, width, row), list);
            y += row + row_gap;
        }
        for (label, action) in [
            ("Apply changes", ApplySettings),
            ("Import settings", ImportSettings),
            ("Export settings", ExportSettings),
            ("Restore defaults", ResetSettings),
            ("Read", Read),
            ("Activate profile", Activate),
        ] {
            self.button(d, r(x, y, width, row), action, label, action == ApplySettings);
            y += row + row_gap;
        }
    }

    fn appearance_settings(&mut self, d: &mut Surface, b: R) {
        let ui = d.ui;
        let s = self.s;
        d.text(r(b.x, b.y, b.w, 24. * s), "Appearance", 17. * s, ui.text, false, true);
        let gap = 10. * s;
        let left = (b.w - gap) * 0.39;
        let right = b.x + left + gap;
        let y = b.y + 42. * s;
        d.text(r(b.x, y - 18. * s, left, 18. * s), "Theme", 14. * s, ui.dim, false, false);
        d.text(r(right, y - 18. * s, b.right() - right, 18. * s), "Color palette", 14. * s, ui.dim, false, false);
        self.select(d, r(b.x, y, left, 32. * s), List::AppearanceMode);
        self.select(d, r(right, y, b.right() - right, 32. * s), List::ColorPreset);
        let choose = r(b.x, y + 38. * s, left + 35. * s, 28. * s);
        self.button(d, choose, ChooseUiColor, "Choose color…", false);
        let chip = r(choose.right() + gap, choose.y, 100. * s, choose.h);
        d.frame(r(chip.x, chip.y + 4. * s, 20. * s, 20. * s), 5. * s, 1.,
            ui.control_edge, self.appearance.accent());
        d.numeric(r(chip.x + 23. * s, chip.y, chip.w - 23. * s, chip.h),
            &format!("#{:06X}", self.appearance.accent()), 14. * s, ui.text);
    }

    fn navigation_settings(&mut self, d: &mut Surface, b: R) {
        let ui = d.ui;
        use crate::settings::SETTINGS_PAGE;

        let s = self.s;
        let row = ((b.h - 80. * s) / 5.).min(46. * s);
        d.text(r(b.x, b.y, b.w, 24. * s), "Navigation", 17. * s, ui.text, false, true);

        for (index, page) in self.navigation.order.into_iter().enumerate() {
            let line = r(b.x, b.y + 32. * s + index as f32 * row, b.w, row - 4. * s);
            d.frame(line, CONTROL * s, 1., ui.edge, ui.rail);
            let size = line.h.min(32. * s);
            let arrow_x = line.right() - 2. * size - 6. * s;
            let toggle_width = (line.w * 0.29).min(110. * s);
            let toggle_x = arrow_x - toggle_width - 6. * s;
            let label_x = line.x + 10. * s;
            d.text(r(label_x, line.y, toggle_x - label_x - 8. * s, line.h),
                PAGES[page], 15. * s, ui.text, false, false);
            let y = line.cy() - size / 2.;
            let toggle = r(toggle_x, y, toggle_width, size);
            if page == SETTINGS_PAGE {
                d.text(toggle, "Always visible", 13. * s, ui.dim, true, false);
            } else {
                let label = if self.navigation.visible(page) { "Hide tab" } else { "Show tab" };
                self.button(d, toggle, TogglePage(page), label, false);
            }
            for (index, (icon, label, down)) in [
                ("up", "Move up", false),
                ("down", "Move down", true),
            ].into_iter().enumerate() {
                self.icon(d, r(arrow_x + index as f32 * size, y, size, size),
                    MovePage(page, down), icon, label, false, true);
            }
        }
        self.button(d, r(b.x, b.y + 39. * s + 5. * row, b.w, 36. * s),
            ResetNavigation, "Reset tab layout", false);
    }
}

#[test]
fn coil_fades_above_the_last_turn() {
    let mut surface = Surface::new(1024, 420);
    surface.fill(r(0., 0., 1024., 420.), 0);
    let pitch = PHOTO_PITCH;
    draw_coil(&mut surface, r(340. - 9.72 * pitch, 300., 19.44 * pitch, 7.48 * pitch));
    let pixels = surface.pixels();
    let level = |y: usize| pixels[y * 1024 + 628] & 255;
    assert_eq!(level(84), 0);
    assert!(level(88) < level(104) && level(104) < level(121));
    assert_ne!(pixels[295 * 1024 + 340], 0);
    assert_ne!(pixels[145 * 1024 + 440], 0);
}
