use crate::i18n::{message, tr};
use crate::{draw::*, matrix::*, model::*, win::GetKeyState};
use Act::*;
// Measured from the reference photo using one key pitch as the unit.
pub const COIL_CLEARANCE_UNITS: f32 = 5.15;
const ICONS: [&str; 6] = ["\u{e80f}", "cube", "sun", "macro", "snap", "\u{e713}"];
const ASSIGN: [&str; 8] = [
    "\u{e9e9}", "\u{e765}", "\u{e962}", "\u{e713}", "\u{e768}", "\u{e8c8}", "\u{e80a}", "\u{e738}",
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

// Draw spill on the plate before any caps, so adjacent lights stay underneath.
fn key_glow(d: &mut Surface, cap: R, color: Color, brightness: f32) {
    let spread = cap.h * 0.18;
    let bounds = cap.inset(-spread).px();
    let (w, h) = (d.w, d.h);
    let pixels = d.pixels();
    for y in bounds.top.max(0)..bounds.bottom.min(h) {
        let dy = ((y as f32 + 0.5 - cap.cy()).abs() - cap.h * 0.43).max(0.);
        let north = ((cap.bottom() - y as f32 - 0.5) / cap.h).clamp(0., 1.);
        for x in bounds.left.max(0)..bounds.right.min(w) {
            let dx = ((x as f32 + 0.5 - cap.cx()).abs() - cap.w * 0.5 + cap.h * 0.07).max(0.);
            if dx == 0. && dy == 0. {
                continue;
            }
            let fade = (1. - (dx * dx + dy * dy).sqrt() / spread).max(0.);
            let p = &mut pixels[(y * w + x) as usize];
            *p = mix(*p, color, brightness * (0.65 + 0.35 * north) * fade * fade);
        }
    }
}

// Rounded, softly lit braided textile. This is a true shaded tube (not
// a stack of contrasting stripes), rendered only when the UI is redrawn.
fn braided_tube(d: &mut Surface, a: (f32, f32), z: (f32, f32), diameter: f32, fading: bool) {
    let (w, h) = (d.w, d.h);
    let radius = (diameter * 0.5).max(0.65);
    let (dx, dy) = (z.0 - a.0, z.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    let margin = radius + 1.;
    let pixels = d.pixels();
    for py in ((a.1.min(z.1)-margin).floor() as i32).max(0)
        ..((a.1.max(z.1)+margin).ceil() as i32).min(h)
    {
        for px in ((a.0.min(z.0)-margin).floor() as i32).max(0)
            ..((a.0.max(z.0)+margin).ceil() as i32).min(w)
        {
            let vx = px as f32 + 0.5 - a.0;
            let vy = py as f32 + 0.5 - a.1;
            let along = (vx*ux + vy*uy).clamp(0., len);
            let across = vx*nx + vy*ny;
            let (rx, ry) = (vx-along*ux, vy-along*uy);
            let dist = (rx*rx + ry*ry).sqrt();
            let coverage = (radius + 0.5 - dist).clamp(0., 1.);
            if coverage == 0. { continue; }
            let t = along/len;
            let fade = if fading { 1. - t*t*(3.-2.*t) } else { 1. };
            let radial = (dist/radius).clamp(0., 1.);
            let front = (1. - radial*radial).sqrt();
            // Soft upper-left lighting and very fine diagonal textile weave.
            let side = (-0.45*rx - 0.55*ry)/radius;
            let weave = if diameter >= 3.5 {
                let warp = ((along + across)*1.12).floor() as i32;
                let weft = ((along - across)*1.12).floor() as i32;
                if (warp ^ weft) & 1 == 0 { 0.025 } else { -0.025 }
            } else { 0. };
            let l = (0.50 + 0.42*front + 0.20*side + weave).clamp(0.,1.);
            let color = mix(0x9c9b96, 0xf4f3ef, l);
            let pixel = &mut pixels[(py*w+px) as usize];
            *pixel = mix(*pixel, color, coverage*fade);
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
    match name {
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
        List::Theme => strings(&crate::theme::MODES),
        List::Accent => strings(&crate::theme::ACCENTS),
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
            List::Theme => usize::from(self.appearance.light),
            List::Accent => self.appearance.accent,
        }
    }
    fn hit(&mut self, b: R, act: Act, tip: &str) {
        if !self.device_connected && !act.allowed_offline() { return; }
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
        let enabled = self.device_connected || act.allowed_offline();
        let on = on && enabled;
        let hover = enabled && self.hover == Some(act);
        if !plain || on || hover {
            d.round(
                b,
                b.w * 0.14,
                if on {
                    self.palette().accent
                } else if hover {
                    self.palette().hover
                } else {
                    self.palette().control
                },
            );
        }
        let color = if !enabled { self.palette().border } else if on || hover {
            self.palette().text
        } else if matches!(act, Import | Export) {
            self.palette().accent_line
        } else {
            self.palette().dim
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
        let enabled = self.device_connected || act.allowed_offline();
        let c = if !enabled { self.palette().control } else if self.page == 5 && !self.appearance.light {
            match (on, self.hover == Some(act)) {
                (_, true) => 0x383a3d,
                (true, false) => 0x2d3034,
                (false, false) => 0x252628,
            }
        } else if on {
            self.palette().accent
        } else if self.hover == Some(act) {
            self.palette().hover
        } else {
            self.palette().button
        };
        d.round(b, (9. * self.s).min(b.h / 4.), c);
        let label = tr(label);
        let size = (16. * self.s)
            .min(b.h * 0.55)
            .min(b.w / (label.chars().count().max(1) as f32 * 0.57))
            .max(9.);
        d.text(b, label, size, if enabled { self.palette().text } else { self.palette().dim }, true, false);
        self.hit(b, act, "");
    }
    fn select(&mut self, d: &mut Surface, b: R, list: List) {
        let vals = options(list);
        let i = self.index(list);
        let s = self.s;
        let theme = self.palette();
        let open = self.popup.as_ref().is_some_and(|p| p.list == list && !p.closing);
        let enabled = self.device_connected || Select(list).allowed_offline();
        let active = enabled && (self.hover == Some(Select(list)) || open);
        let chosen = enabled && matches!(list, List::Priority(k) if k == self.group);
        let color = if chosen { theme.accent } else if active { theme.control } else { theme.input };
        d.frame(b, (9. * s).min(b.h * 0.25), 1.2 * s,
            if active { theme.accent_line } else { theme.border }, color);
        let size = match list {
            List::Slot => 19.,
            List::Priority(_) | List::Repeat | List::AssignMacro => 14.,
            _ => 16.,
        } * s;
        let text = vals.get(i).map_or("—", String::as_str);
        let gap = 20. * s;
        let left = if list == List::Accent {
            let chip = crate::theme::Appearance { accent: self.appearance.accent, ..self.appearance }.palette();
            d.round(r(b.x + 10. * s, b.cy() - 6. * s, 12. * s, 12. * s), 4. * s, chip.accent);
            30. * s
        } else { 12. * s };
        d.text(r(b.x + left, b.y, (b.w - left - 2. * gap).max(1.), b.h),
            text, size, if enabled { theme.text } else { theme.dim }, false, false);
        let x = b.right() - gap;
        let y = b.cy();
        let dy = if open { -3.2 * s } else { 3.2 * s };
        let ink = if active { theme.accent_line } else { theme.dim };
        d.line(x - 5. * s, y - dy / 2., x, y + dy, 1.7 * s, ink);
        d.line(x, y + dy, x + 5. * s, y - dy / 2., 1.7 * s, ink);
        self.hit(b, Select(list), "");
    }
    fn number(&mut self, d: &mut Surface, b: R, n: Number, value: u16) {
        let editing = self.input.as_ref().filter(|p| p.0 == n);
        let text = editing
            .map(|p| format!("{}|", p.1))
            .unwrap_or_else(|| value.to_string());
        d.frame(
            b,
            3. * self.s,
            1.,
            if editing.is_some() { self.palette().accent_line } else { self.palette().border },
            self.palette().input,
        );
        d.text(b, &text, 16. * self.s, if self.device_connected { self.palette().text } else { self.palette().dim }, true, false);
        self.hit(b, Num(n), "Type a number");
    }
    // White braided cable: USB-C plug, straight lead, closely packed
    // horizontal turns, and a short lead curving upwards at the far end.
    // Preserve the photographed proportions; layout reserves space above the board.
    fn coil_cable(&self, d: &mut Surface, b: R, mini: bool) {
        let u = b.w / 19.44;
        if u < 5. { return; }
        let x = b.x + b.w * 0.465;
        // Shorten only the straight lead by ten percent; the released
        // vertical space is used for the fading far end of the cable.
        let y = b.y - 3.883 * u;
        let gap = if self.device_connected { 0. } else { 0.46 * u };
        let tip = b.y - gap;
        let turn_pitch = 0.215*u;
        let start = x + 0.13*u;
        let length = 31. * turn_pitch;
        // A 89-degree corner matches the requested orientation.
        let (sin, cos) = (-1_f32).to_radians().sin_cos();
        let point = |along: f32, normal: f32| {
            (start + along*cos - normal*sin, y + along*sin + normal*cos)
        };
        let bg = if mini { self.palette().side } else { self.palette().bg };
        // One soft shadow below the dense coil, then the continuous braided
        // lead. The first turn blends into its straight vertical segment.
        let shadow_a = point(0.39*u, 0.10*u);
        let shadow_z = point(length-0.39*u, 0.10*u);
        d.line(shadow_a.0, shadow_a.1, shadow_z.0, shadow_z.1, 0.88*u,
            mix(bg, 0x151515, 0.12));
        braided_tube(d, (x, tip-0.92*u), (x, y+0.29*u), 0.205*u, false);
        braided_tube(d, (x, y+0.29*u), (x+0.035*u, y-0.12*u), 0.205*u, false);
        braided_tube(d, (x+0.035*u, y-0.12*u), point(0.,-0.32*u), 0.205*u, false);
        // Tight overlapping rounded turns reproduce the photographed white
        // coil, including its cylindrical cross-section and woven surface.
        // Recess the supporting shading inside the turns, never show solid
        // end caps: a real coil ends with the braided strand itself.
        let core_a = point(0.39*u,0.);
        let core_z = point(length-0.39*u,0.);
        d.line(core_a.0, core_a.1, core_z.0, core_z.1, 0.75*u, 0xb7b6b0);
        for i in 0..32 {
            let tx = i as f32 * turn_pitch;
            braided_tube(d, point(tx+0.075*u,-0.36*u),
                point(tx-0.075*u,0.36*u), 0.232*u, false);
        }
        // Like the real cable, the last turn bends upwards. Its far end
        // becomes transparent rather than turning into a hard visible cut.
        let lower_tail = point(length+0.17*u,0.22*u);
        let upper_tail = point(length+0.26*u,-0.07*u);
        braided_tube(d, point(length-0.04*u,0.33*u), lower_tail, 0.205*u, false);
        braided_tube(d, lower_tail, upper_tail, 0.205*u, false);
        braided_tube(d, upper_tail, point(length+0.30*u,-1.047*u), 0.205*u, true);
        // Strain relief and the off-white moulded connector. The silver
        // USB-C tip is only exposed when the plug is unplugged.
        d.round(r(x - 0.14*u, tip - 0.94*u, 0.28*u, 0.23*u), 0.04*u, 0xe1e0dc);
        let body = r(x - 0.29*u, tip - 0.72*u, 0.58*u, 0.72*u);
        d.shade(body, 0.045*u, |v, _| mix(0xbfbeb9, 0xf1f0ec,
            (1. - (v-0.44).abs()*1.45).clamp(0.,1.)));
        if !self.device_connected {
            // 8.4 mm USB-C shell relative to an approximately 12 mm
            // moulded housing; the exposed metal stays outside the case.
            d.shade(r(x - 0.21*u, tip, 0.42*u, 0.31*u), 0.045*u,
                |v, _| mix(0x929aa2, 0xe7eaed, (1. - (v-0.42).abs()*1.7).clamp(0.,1.)));
        }
    }
    fn board(&mut self, d: &mut Surface, b: R, mini: bool, frame: Option<crate::lighting::Frame>, record_hits: bool) {
        if mini {
            self.mini_board_bounds = b;
        } else {
            self.board_bounds = b;
        }
        let unit = b.w / 19.44;
        d.shade(b, unit * 0.78, |x, y| {
            let e = (x.min(1. - x) * 19.44).min(y.min(1. - y) * 7.48);
            mix(0xd7dce1, 0xe1e6eb, (0.28 - e) * 2.5)
        });
        if record_hits { self.coil_cable(d, b, mini); }
        let cfg = &self.profile.blocks[0];
        let effect = (cfg[9] as usize).min(EFFECTS.len() - 1);
        let brightness = if self.device_connected { self.brightness_percent[effect] as f32 / 100. } else { 0. };
        let multicolor = effect != 14 && cfg[38 + effect] == 8;
        let rgb_keyboard = self.rgb_keyboard();
        let caps = KEYS.map(|k| {
            let cap = r(
                b.x + (0.62 + k.x) * unit,
                b.y + (0.61 + k.y) * unit,
                k.w * unit,
                unit,
            );
            let (rgb, level) = if let Some(frame) = frame {
                frame.sample(k.id, (k.x + k.w * 0.5) / 18.25, (k.y + 0.5) / 6.25, self.held[k.id])
            } else if multicolor {
                (crate::lighting::preview_rgb(hue((k.x + k.w * 0.5) / 18.25 + 0.72)), 1.)
            } else {
                (rgb_keyboard[k.id], 1.)
            };
            let light = if rgb == 0 { 0. } else { brightness * level };
            if light > 0. {
                key_glow(d, cap, rgb, light);
            }
            (k, cap, rgb, light)
        });
        for (k, cap, rgb, light) in caps {
            let i = k.id;
            let white =
                k.w > 1. && i != 29 || k.x > 15. || i == 0 || k.y == 0. && k.x > 6. && k.x < 11.;
            d.shade(cap, unit * 0.085, |x, y| {
                let center = 1. - (2. * x - 1.).abs();
                mix(0x383838, rgb, light * (0.73 + (1. - y) * 0.26 + center * 0.12))
            });
            let mut inside = cap.inset((unit * 0.037).round().max(1.));
            let base = if white { 0xe1e6eb } else { 0xcacaca };
            let ink = if frame.is_some() {
                crate::lighting::legend_light(rgb, light)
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
                let selected = self.hover == Some(Key(i))
                    || self.selected == Some(i) && self.page == 1
                    || self.page == 2
                        && self.profile.blocks[0][9] == 14
                        && self
                            .lighting_keys
                            .as_ref()
                            .map_or(self.selected == Some(i), |keys| keys[i]);
                if self.device_connected && (self.held[i] || selected || paired) {
                    let border = if self.held[i] {
                        self.palette().accent_line
                    } else if selected {
                        self.palette().accent_line
                    } else {
                        0x248461
                    };
                    d.round(inside, unit * 0.10, border);
                    inside = inside.inset((unit * 0.045).round().max(1.));
                }
                if record_hits {
                    self.hit(cap, Key(i), if multicolor { "" } else { LABELS[i] });
                }
            }
            // Neutral bevel, measured in pixels so wide caps have the same edges.
            d.shade(inside, unit * 0.10, |x, y| {
                let edge = (x.min(1. - x) * inside.w).min(y.min(1. - y) * inside.h);
                let shadow = (1. - edge / (unit * 0.095)).max(0.);
                mix(base, 0x333333, 0.14 * shadow * shadow)
            });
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
            let text = r(cap.x, cap.y + unit * 0.105, cap.w, unit * 0.43);
            if unit >= 16. {
                let font_size = (unit * 0.24).round().max(6.);
                match i {
                    17 => key_legend(d, text, font_size, true, ink),
                    76 | 82 | 89 | 95 => key_arrow(d, text, font_size, i, ink),
                    29 | 79 => {
                        let half = unit * if i == 29 { 0.3 } else { 0.17 };
                        let x = text.cx() - half;
                        let y = text.cy().floor() + 0.5;
                        let stroke = (unit * 0.035).max(1.);
                        d.line(x, y, x + half * 2., y, stroke, ink);
                        if i == 79 {
                            for sign in [-1., 1.] {
                                d.line(x, y, x + half * 0.42, y + sign * half * 0.29, stroke, ink);
                            }
                        }
                    }
                    _ => d.write(text, label, font_size, ink, true, 700),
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
            let active = active && self.device_connected;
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
    // Only the two keyboard rectangles need new pixels between animation
    // frames. The hit map and every other part of the window stay cached.
    pub fn render_lighting_preview(&mut self, d: &mut Surface) {
        let frame = self.lighting_frame();
        if self.mini_board_bounds.w > 0. {
            self.board(d, self.mini_board_bounds, true, frame, false);
        }
        if self.board_bounds.w > 0. {
            self.board(d, self.board_bounds, false, frame, false);
        }
    }
    pub fn render(&mut self, d: &mut Surface) {
        let frame = self.lighting_frame();
        self.mini_board_bounds = R::default();
        self.board_bounds = R::default();
        self.hits.clear();
        self.dirty = false;
        let (w, h) = (d.w as f32, d.h as f32);
        self.w = w;
        self.h = h;
        let compact = w < 1000.;
        let s = (w / 1920.).min(h / 960.).clamp(0.70, 2.4);
        self.s = s;
        let head = (84. * s).min(h * 0.105);
        let side = if compact { 0. } else { (w * 0.25).max(260.) };
        let main = w - side;
        let pad = if compact {
            w * 0.025
        } else if w < 1440. {
            main * 0.045
        } else {
            main * 0.0722
        };
        let left = pad;
        let width = main - 2. * pad;
        let right = left + width;
        let top = head + if compact { 58. * s } else { 0. };
        let height = h - top;
        let title = top + height * 0.056;
        let size = 47. * s;
        let panel = r(left, top + height * 0.531, width, height * 0.469 - 16. * s);
        d.fill(r(0., 0., w, h), self.palette().bg);
        d.fill(r(0., 0., w, head), self.palette().header);
        d.text(
            r(23. * s, 0., 200. * s, head),
            "DeltaUI",
            20. * s,
            self.palette().text,
            false,
            true,
        );
        let status = if self.pending.is_some() {
            self.busy.to_string()
        } else {
            let mut status = if self.online() {
                String::new()
            } else {
                format!("{}   ", tr(if self.presence_seen == Some(true) { "Keyboard not ready" } else { "Keyboard disconnected" }))
            };
            if self.changed() {
                status += tr("Unsaved");
                status += "   "
            }
            status + tr(&self.status)
        };
        d.text(
            r(230. * s, 0., w - 445. * s, head),
            &status,
            14. * s,
            if self.error { self.palette().error } else { self.palette().status },
            true,
            false,
        );
        self.icon(
            d,
            r(w - 165. * s, (head - 28. * s) / 2., 28. * s, 28. * s),
            Info,
            "\u{ea8f}",
            "Notifications",
            false,
            true,
        );
        if self.page != 5 {
            self.icon(
                d,
                r(w - 72. * s, (head - 28. * s) / 2., 28. * s, 28. * s),
                Page(5),
                ICONS[5],
                "Settings",
                false,
                true,
            );
        }
        if !compact || self.page != 5 {
            let (px, py, pw, nx, ny, nw) = if compact {
                d.fill(r(0., head, w, 58. * s), self.palette().side);
                (
                    left,
                    head + 8. * s,
                    235. * s,
                    right - 330. * s,
                    head + 6. * s,
                    330. * s,
                )
            } else {
                d.fill(r(main, head, side, h - head), self.palette().side);
                let x = main + side * 0.1;
                let sw = side * 0.8;
                d.text(
                    r(x, head + 14. * s, sw, 30. * s),
                    "Keyboard",
                    16. * s,
                    self.palette().text,
                    false,
                    false,
                );
                let mw = (sw * 0.75).min(310. * s);
                let mini = r(
                    main + (side - mw) / 2.,
                    head + 56. * s + COIL_CLEARANCE_UNITS * (mw / 19.44),
                    mw,
                    mw * 7.48 / 19.44,
                );
                self.board(d, mini, true, frame, true);
                let y = (mini.bottom() + 138. * s).min(h - 166. * s);
                d.text(
                    r(x, y - 42. * s, sw, 30. * s),
                    "Current Profile",
                    16. * s,
                    self.palette().text,
                    false,
                    false,
                );
                d.text(
                    r(x, y + 64. * s, sw, 24. * s),
                    "Tools",
                    16. * s,
                    self.palette().text,
                    false,
                    false,
                );
                (x, y, sw, x, y + 106. * s, sw.min(334. * s))
            };
            for (i, (a, name, tip)) in [
                (Import, "import", "Import"),
                (Export, "export", "Export"),
                (Read, "\u{e72c}", "Read from keyboard"),
            ]
            .iter()
            .enumerate()
            {
                let x = if compact {
                    px + pw + 24. * s
                } else {
                    px + pw - 110. * s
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
            for i in 0..5 {
                self.icon(
                    d,
                    r(nx + i as f32 * (nw - size) / 4., ny, size, size),
                    Page(i),
                    ICONS[i],
                    PAGES[i],
                    self.page == i,
                    false,
                )
            }
        }
        if self.page == 5 {
            self.board_bounds = R::default();
            let y = head + 14. * s;
            self.settings(d, r(left, y, width, h - y - 18. * s));
        } else {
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
                self.palette().text,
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
                } else if w < 1440. {
                    0.792
                } else {
                    0.66
                };
                let aspect = 19.44 / 7.48;
                // Fit the keyboard and its full-length proportional cable as
                // one visual unit, keeping the controls' existing panel area.
                let margin = 8. * s;
                let available = (panel.y - top - 2. * margin).max(1.);
                let bw = (width * width_fraction)
                    .min(available * 19.44 / (7.48 + COIL_CLEARANCE_UNITS));
                let bh = bw / aspect;
                let cable_height = COIL_CLEARANCE_UNITS * (bw / 19.44);
                let visual_top = top + margin + (available - bh - cable_height).max(0.) * 0.5;
                let board_y = visual_top + cable_height;
                self.board(
                    d,
                    r(
                        (main - bw) / 2. + if w >= 1440. { width * 0.1 } else { 0. },
                        board_y,
                        bw,
                        bh,
                    ),
                    false,
                    frame,
                    true,
                );
                match self.page {
                    1 => self.assignment(d, panel, title),
                    2 => self.lighting(d, panel),
                    4 => self.snap_view(d, panel),
                    _ => self.settings(d, panel),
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
                    d.line(x1, y1, x2, y2, 1.5 * s, self.palette().accent);
                }
            }
        }
        if let Some(act) = self.focus {
            if let Some(hit) = self.hits.iter().find(|h| h.act == act) {
                let b = hit.rect;
                d.round(r(b.x, b.bottom() + 1., b.w, 2.), 1., self.palette().accent_line)
            }
        }
        if let Some((text, anchor)) = &self.tip {
            if let Some(Key(i)) = self.hover {
                let rgb = self.color(i);
                let tip = r(anchor.cx() - 83. * s, anchor.y - 44. * s, 166. * s, 38. * s);
                d.round(tip, 6. * s, self.palette().panel);
                d.frame(r(tip.x + 7. * s, tip.y + 6. * s, 26. * s, 26. * s),
                    4. * s, 1., self.palette().dim, rgb);
                d.text(r(tip.x + 39. * s, tip.y, 122. * s, tip.h),
                    &format!("{text}  #{rgb:06X}"), 14. * s, self.palette().text, true, true);
                return;
            }
            let width = (text.chars().count() as f32 * 8.6 + 22.) * s;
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
            d.round(tip, 5. * s, self.palette().accent);
            d.text(tip, text, 16. * s, self.palette().text, true, false);
        }
    }

    fn assignment(&mut self, d: &mut Surface, b: R, title: f32) {
        let s = self.s;
        self.button(
            d,
            r(b.x + 205. * s, title - 22. * s, 48. * s, 44. * s),
            Layer,
            "Fn1",
            self.layer == 1,
        );
        self.icon(
            d,
            r(b.right() - 53. * s, title - 22. * s, 45. * s, 45. * s),
            Page(2),
            "sun",
            "Open lighting settings",
            false,
            false,
        );
        let sample = r(b.x, b.y, b.w * 0.2, b.h);
        let body = r(b.x + b.w * 0.22, b.y, b.w * 0.78, b.h);
        d.round(sample, 11. * s, self.palette().panel);
        d.round(body, 11. * s, self.palette().panel);
        let key = r(sample.cx() - 40. * s, b.y + b.h * 0.07, 80. * s, 80. * s);
        d.frame(key, 5. * s, 3. * s, self.palette().border, self.palette().button);
        if let Some(i) = self.selected {
            d.text(key, LABELS[i], 15. * s, self.palette().text, true, false);
            d.text(
                r(sample.x + 4., key.bottom() + 7. * s, sample.w - 8., 40. * s),
                &description(self.binding()),
                15. * s,
                self.palette().text,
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
            "\u{e73e}",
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
            0 if self.selected.is_some() => self.button(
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
                    let on = if self.selected.is_none() {
                        k.id == 9
                    } else {
                        code == self.binding()
                    };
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
                        self.palette().text,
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
                        self.palette().text,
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
        let s = self.s;
        d.round(b, 11. * s, self.palette().panel);
        let x = b.x + 20. * s;
        let cfg = self.profile.blocks[0];
        let e = cfg[9] as usize;
        self.select(d, r(x, b.y + 18. * s, 200. * s, 41. * s), List::Effect);
        self.icon(
            d,
            r(b.right() - 120. * s, b.y + 21. * s, 30. * s, 30. * s),
            Power,
            "\u{e7e8}",
            "Toggle lighting",
            false,
            false,
        );
        self.icon(
            d,
            r(b.right() - 60. * s, b.y + 21. * s, 30. * s, 30. * s),
            Save,
            "\u{e74e}",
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
            self.palette().text,
            false,
            false,
        );
        d.text(
            r(lx, y, 180. * s, 24. * s),
            if e == 14 { "Select Area" } else { "Speed" },
            16. * s,
            self.palette().text,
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
        d.round(a, 6. * s, self.palette().control);
        d.round(r(a.x, a.y, t, a.h), 6. * s, self.palette().accent);
        d.round(
            r(a.x + t - 9. * s, a.cy() - 9. * s, 18. * s, 18. * s),
            9. * s,
            self.palette().text,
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
            self.palette().dim,
        );
        let out = r(a.right() + 44. * s, a.cy() - 18. * s, 65. * s, h);
        d.frame(out, 5. * s, 1., self.palette().dim, self.palette().panel);
        d.text(out, &format!("{percent}%"), 16. * s, self.palette().text, true, false);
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
            for i in 0..36 {
                let (a, b) = (i as f32 * std::f32::consts::PI / 18.).sin_cos();
                let (x, y) = ((i + 1) as f32 * std::f32::consts::PI / 18.).sin_cos();
                d.line(
                    cx + a * 11. * s,
                    cy + b * 11. * s,
                    cx + x * 11. * s,
                    cy + y * 11. * s,
                    2. * s,
                    self.palette().text,
                )
            }
        }
        let c = self.color(self.selected.unwrap_or(9)).to_be_bytes();
        for (i, label) in ["R", "G", "B"].iter().enumerate() {
            let yy = y + i as f32 * b.h * 0.14;
            let xx = palette.right() + 15. * s;
            d.text(r(xx, yy, 18. * s, h), label, 16. * s, self.palette().text, true, false);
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
            self.palette().text,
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
            self.hit(rect.inset(-2.), Swatch(i), "");
        }
    }
    fn snap_view(&mut self, d: &mut Surface, b: R) {
        let s = self.s;
        let b = r(b.x + 22. * s, b.y, b.w - 22. * s, b.h);
        d.round(b, 11. * s, self.palette().panel);
        let cy = b.y + b.h * 0.10;
        d.text(
            r(b.x + 36. * s, cy - 20. * s, 150. * s, 40. * s),
            "Key Priority",
            18. * s,
            self.palette().text,
            false,
            true,
        );
        let toggle = r(b.x + b.w * 0.18, cy - 17. * s, 60. * s, 34. * s);
        d.round(toggle, 17. * s, if self.enabled { self.palette().accent } else { 0x808080 });
        d.round(
            r(
                toggle.x + if self.enabled { 29. * s } else { 3. * s },
                cy - 14. * s,
                28. * s,
                28. * s,
            ),
            14. * s,
            self.palette().text,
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
                d.frame(k, 5. * s, 1.5 * s, self.palette().border, self.palette().panel)
            }
            d.text(k, text, 18. * s, self.palette().text, true, false);
        }
        self.icon(
            d,
            r(b.right() - 60. * s, cy - 19. * s, 38. * s, 38. * s),
            Save,
            "\u{e74e}",
            "Save changes",
            self.changed(),
            false,
        );
        let y = b.y + b.h * 0.2;
        d.fill(r(b.x, y, b.w, 1.6 * s), self.palette().border);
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
                self.palette().text,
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
                self.palette().text,
                true,
                false,
            );
            d.frame(
                sq,
                10. * s,
                2. * s,
                if n == self.target { self.palette().accent } else { self.palette().button },
                self.palette().button,
            );
            let value = self.pairs.get(self.group).map_or(0, |p| p[n]);
            d.text(sq, &key_name(value), 17. * s, self.palette().text, true, false);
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
            d.round(line, 3. * s, if self.group == i { self.palette().accent } else { self.palette().control });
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
                self.palette().text,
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
                "\u{e711}",
                "Remove group",
                false,
                true,
            )
        }
    }
    fn macro_view(&mut self, d: &mut Surface, list: R, b: R, title: f32) {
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
            "\u{e712}",
            "Clear macro",
            false,
            true,
        );
        d.frame(list, 11. * s, 1., self.palette().border, self.palette().panel);
        d.frame(b, 11. * s, 1., self.palette().border, self.palette().panel);
        for (i, act) in [Record, Stop].into_iter().enumerate() {
            let a = r(
                list.x + (14. + i as f32 * 66.) * s,
                list.y - 25. * s,
                41. * s,
                41. * s,
            );
            d.round(a.inset(-6. * s), 27. * s, self.palette().bg);
            d.frame(a, 21. * s, 1., self.palette().border, self.palette().bg);
            if i == 0 {
                d.round(
                    a.inset(15. * s),
                    7. * s,
                    if self.recording.is_some() {
                        0xf25252
                    } else {
                        self.palette().accent
                    },
                )
            } else {
                d.frame(a.inset(15. * s), 1., 1., self.palette().text, self.palette().bg)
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
                self.palette().text,
                false,
                false,
            )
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
                    self.palette().accent
                } else {
                    self.palette().control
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
                d.text(
                    r(line.x + line.w * n as f32 / 4., line.y, line.w / 4., line.h),
                    v,
                    16. * s,
                    self.palette().text,
                    true,
                    false,
                )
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
            "\u{e73e}",
            "Apply event",
            false,
            false,
        );
        self.icon(
            d,
            r(b.right() - 58. * s, b.y + 15. * s, 34. * s, 34. * s),
            Save,
            "\u{e74e}",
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
                self.palette().text,
                false,
                false,
            );
            let sel = r(x, y + 34. * s, pitch - 19. * s, 37. * s);
            if i == 4 {
                self.number(d, sel, Number::Delay, self.delay)
            } else if (i == 2 && self.mouse) || (i == 3 && !self.mouse) {
                d.frame(sel, 4. * s, 1., self.palette().border, self.palette().panel);
                if i == 3 {
                    d.text(sel, "Left Click", 15. * s, self.palette().dim, true, false)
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
        let s = self.s;
        d.round(b, 11. * s, self.palette().panel);
        let x = b.x + 25. * s;
        if self.page == 5 {
            let padding = 44. * s;
            let x = b.x + padding;
            let heading = r(x, b.y + 25. * s, 36. * s, 36. * s);
            symbol(d, heading.inset(6. * s), ICONS[5], self.palette().text);
            d.text(
                r(heading.right() + 14. * s, heading.y, b.w - 2. * padding - 92. * s, heading.h),
                "Settings",
                23. * s,
                self.palette().text,
                false,
                true,
            );
            let close = r(b.right() - padding - 34. * s, heading.y, 34. * s, 34. * s);
            let back = Page(self.page_before_settings);
            if self.hover == Some(back) {
                d.round(close, 6. * s, self.palette().button);
            }
            symbol(d, close.inset(8. * s), "close", self.palette().dim);
            self.hit(close, back, "Close settings");
            let width = (b.w - 2. * padding).min(380. * s);
            let label_height = 18. * s;
            let gap = 12. * s;
            let mut y = b.y + 83. * s;
            let available = b.bottom() - y - 28. * s - 3. * label_height - 8. * gap;
            let row = (available / 9.).min(40. * s);
            for (label, list) in [
                ("Language", List::Language),
                ("Polling rate", List::Poll),
                ("Debounce", List::Debounce),
            ] {
                d.text(r(x, y, width, label_height), label, 15. * s, self.palette().text, false, false);
                y += label_height;
                self.select(d, r(x, y, width, row), list);
                y += row + gap;
            }
            // Use the existing free right column so the established hardware
            // settings and their vertical keyboard navigation stay in place.
            let ax = x + width + 28. * s;
            let aw = (b.right() - padding - ax).min(380. * s);
            if aw >= 110. * s {
                let mut ay = b.y + 83. * s;
                for (label, list) in [("Theme", List::Theme), ("Accent color", List::Accent)] {
                    d.text(r(ax, ay, aw, label_height), label, 15. * s, self.palette().text, false, false);
                    ay += label_height;
                    self.select(d, r(ax, ay, aw, row), list);
                    ay += row + gap;
                }
                let step = aw / crate::theme::ACCENTS.len() as f32;
                for i in 0..crate::theme::ACCENTS.len() {
                    let swatch = r(ax + i as f32 * step, ay + 2. * s, (step - 5. * s).min(32. * s), row.min(32. * s));
                    let palette = crate::theme::Appearance { accent: i, ..self.appearance }.palette();
                    let selected = self.appearance.accent == i;
                    d.frame(swatch, 7. * s, if selected { 2. * s } else { 1. },
                        if selected { palette.accent_line } else { self.palette().border },
                        palette.accent);
                    self.hit(swatch, AccentPreset(i), crate::theme::ACCENTS[i]);
                }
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
                y += row + gap;
            }
            return;
        } else {
            d.text(r(x, b.y + 19. * s, b.w - 50. * s, 36. * s),
                "Keyboard", 21. * s, self.palette().text, false, true);
        }
        let content_width = b.w - 50. * s;
        let column = content_width / 3.;
        for (i, (label, list)) in [
            ("Language", List::Language),
            ("Polling rate", List::Poll),
            ("Debounce", List::Debounce),
        ].into_iter().enumerate() {
            let x = x + i as f32 * column;
            d.text(r(x, b.y + 70. * s, column - 12. * s, 28. * s),
                label, 16. * s, self.palette().text, false, false);
            self.select(d, r(x, b.y + 102. * s, (column - 12. * s).min(225. * s), 40. * s), list);
        }
        let pitch = content_width / 4.;
        for (i, (label, action)) in [
            ("Apply changes", ApplySettings),
            ("Import settings", ImportSettings),
            ("Export settings", ExportSettings),
            ("Restore defaults", ResetSettings),
        ].into_iter().enumerate() {
            self.button(d, r(x + i as f32 * pitch, b.y + 174. * s,
                pitch - 10. * s, 42. * s), action, label, i == 0);
        }
        let action_y = b.bottom() - 60. * s;
        self.button(d, r(x, action_y, pitch - 10. * s, 38. * s), Read, "Read", false);
        self.button(d, r(x + pitch, action_y, pitch, 38. * s), Activate, "Activate profile", false);
    }
}
