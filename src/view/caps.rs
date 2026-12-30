use super::*;
use crate::{
    cap_editor::Command::{Back, Continue, Discard, Grab, Redo, Save as SaveCaps, Undo},
    keycaps::{Cap, Light, MOUNTS},
};

pub(super) fn plastic(d: &mut Surface, b: R, u: f32, base: Color) {
    // Use pitch for the side wall thickness, also on the wide keys.
    d.shade(b, 0.105 * u, |x, y| {
        let left = x * b.w / u;
        let right = (1. - x) * b.w / u;
        let edge = left.min(right);
        let side = (1. - edge / 0.09).max(0.);
        let corner = (1. - edge / 0.185).max(0.);
        let front = ((y + 0.145 * corner * corner - 0.795) / 0.065).clamp(0., 1.);
        let shadow =
            (side * if left < right { 0.16 } else { 0.31 }).max(front * (0.18 + 0.62 * (y - 0.80)));
        let highlight = (1. - y / 0.12).max(0.) * 0.38 + (1. - left / 0.06).max(0.) * 0.15;
        mix(mix(base, 0x24232a, shadow), 0xffffff, highlight)
    });
}

pub(super) fn face(d: &mut Surface, b: R, u: f32, c: Cap, ink: Color, pressed: bool) {
    let spec = c.spec();
    let base = if pressed {
        mix(spec.plastic, 0x303038, 0.43)
    } else {
        spec.plastic
    };
    let base = if pressed && spec.plastic == crate::keycaps::WHITE {
        0x90939a
    } else {
        base
    };
    plastic(d, b, u, base);
    let center = b.cx();
    let cy = b.y + 0.30 * b.h;
    let text = r(b.x, cy - u * 0.215, b.w, u * 0.43);
    let size = legend_size(u);
    match spec.light {
        Light::Text(s) => d.legend(text, s, size, ink),
        Light::Logo => key_legend(d, text, size, true, ink),
        Light::Chevrons => {
            let y = b.y + b.h * 0.34;
            let block = r(center - 0.30 * u, y - 0.20 * u, 0.60 * u, 0.54 * u);
            d.ring(
                block,
                u * 0.11,
                (u * 0.013).max(0.7),
                mix(base, 0x341510, 0.27),
            );
            for n in 0..5 {
                let x = center + u * (0.072 * n as f32 - 0.205);
                for sign in [-1., 1.] {
                    d.line(
                        x,
                        y + sign * u * 0.112,
                        x + 0.11 * u,
                        y,
                        (u * 0.032).max(0.8),
                        ink,
                    );
                }
            }
            d.legend(r(b.x, y + u * 0.09, b.w, u * 0.21), "ESC", u * 0.155, ink);
        }
        Light::Slit => {
            let slit = r(
                center - u * 0.30,
                cy - u * 0.021,
                u * 0.60,
                (u * 0.042).max(1.),
            );
            d.round(slit.inset(-u * 0.018), 0.05 * u, mix(base, ink, 0.33));
            d.round(slit, u * 0.032, ink);
        }
        Light::Opaque => {
            let y = b.y + b.h * 0.40;
            let line = mix(base, 0x313137, 0.55);
            let stroke = (u * 0.022).max(0.7);
            for x in [b.x + u * 0.23, b.right() - u * 0.61] {
                d.ring(
                    r(x, y - u * 0.058, u * 0.38, u * 0.116),
                    u * 0.06,
                    stroke,
                    line,
                );
            }
            for n in 0..3 {
                let x = b.right() - u * (1.55 - n as f32 * 0.224);
                d.line(
                    x,
                    y + u * 0.15,
                    x + u * 0.30,
                    y - u * 0.15,
                    stroke * 3.9,
                    line,
                );
                d.line(
                    x,
                    y + u * 0.15,
                    x + u * 0.30,
                    y - u * 0.15,
                    stroke * 2.,
                    base,
                );
            }
        }
    }
}

pub(super) fn switch(d: &mut Surface, b: R, ink: Color, target: bool) {
    let u = b.h;
    let x = b.cx();
    let y = b.cy();
    d.frame(
        b.inset(u * 0.038),
        u * 0.11,
        u * 0.049,
        if target { 0x7affbb } else { 0x535562 },
        0x272831,
    );
    if b.w > 1.8 * u {
        for sign in [-1., 1.] {
            let sx = x + sign * (b.w * 0.5 - u * 0.40);
            d.frame(
                r(sx - u * 0.13, y - u * 0.24, u * 0.26, u * 0.48),
                u * 0.05,
                u * 0.045,
                0x14141b,
                0x888994,
            );
            d.round(
                r(sx - u * 0.07, y - u * 0.09, u * 0.14, u * 0.18),
                u * 0.02,
                0x424354,
            );
        }
    }
    let body = r(x - u * 0.35, y - u * 0.35, u * 0.7, u * 0.7);
    d.frame(
        body,
        u * 0.07,
        u * 0.032,
        0xb7bfca,
        mix(0x575766, ink, 0.33),
    );
    d.round(
        r(x - u * 0.17, y - u * 0.30, u * 0.34, u * 0.09),
        u * 0.04,
        ink,
    );
    d.frame(body.inset(u * 0.15), u * 0.15, u * 0.05, 0xa0a1ae, 0x383c46);
    for (w, h) in [(0.32, 0.095), (0.095, 0.32)] {
        d.round(
            r(x - u * w / 2., y - u * h / 2., u * w, u * h),
            u * 0.022,
            0xf2f2ef,
        );
    }
}

pub(super) fn geometry(w: f32, h: f32, head: f32, s: f32) -> (R, R) {
    let pad = (w * 0.045).min(100. * s);
    let bar = r(pad, h - 140. * s, w - 2. * pad, 108. * s);
    let bottom = bar.y - 30. * s;
    let free = bottom - head - FADE;
    let pitch = ((w - 2. * pad) / 19.44).min(free / (7.48 + CABLE_HEIGHT / PHOTO_PITCH));
    let bw = 19.44 * pitch;
    let bh = 7.48 * pitch;
    let spare = (free - bh - CABLE_HEIGHT * pitch / PHOTO_PITCH).max(0.);
    (r((w - bw) / 2., bottom - bh - spare * 0.38, bw, bh), bar)
}

impl App {
    pub(super) fn cap_panel(&mut self, d: &mut Surface, mut bar: R, t: f32) {
        let s = self.s;
        let ui = d.ui;
        bar.y += (1. - t) * bar.h * 1.35;
        d.card(bar, s);
        let size = 40. * s;
        let button = |x| r(x, bar.cy() - size / 2., size, size);
        let left = bar.x + 16. * s;
        self.icon(d, button(left), Caps(Back), "back", "Back", false, false);
        d.text(
            r(left + 54. * s, bar.y, 170. * s, bar.h),
            "Replace keycap",
            18. * s,
            ui.text,
            false,
            true,
        );
        let right = bar.right() - 208. * s;
        for (i, (cmd, name, tip)) in [
            (Undo, "undo", "Undo"),
            (Redo, "redo", "Redo"),
            (Discard, "close", "Discard changes"),
            (SaveCaps, "save", "Save changes"),
        ]
        .into_iter()
        .enumerate()
        {
            self.icon(
                d,
                button(right + i as f32 * 48. * s),
                Caps(cmd),
                name,
                tip,
                cmd == SaveCaps && self.caps.changed(),
                false,
            );
        }
        let tray = r(
            left + 230. * s,
            bar.y + 7. * s,
            right - left - 246. * s,
            bar.h - 14. * s,
        );
        self.caps.tray = tray;
        let u = (65. * s).clamp(42., tray.h * 0.83);
        let gap = 12. * s;
        let layout = self.caps.session.layout;
        let mut x = gap;
        for c in layout.tray() {
            let w = c.spec().quarters as f32 * u / 4.;
            self.caps.items[c.index()] = r(x, tray.cy() - u / 2., w, u);
            x += w + gap;
        }
        self.caps.limit = (x - tray.w).max(0.);
        self.caps.clamp_scroll();
        if let Some(cap) = self.caps.reveal.take() {
            let item = self.caps.items[cap.index()];
            let start = item.x - gap;
            let end = (item.right() + gap - tray.w).min(start);
            self.caps.set_scroll(self.caps.scroll.clamp(end, start));
        }
        // Render into a clipped strip so wide caps cannot overlap the actions.
        let mut strip = d
            .tray_layer
            .take()
            .filter(|layer| layer.w == tray.w.ceil() as i32 && layer.h == tray.h.ceil() as i32)
            .unwrap_or_else(|| Box::new(Surface::new(tray.w.ceil() as i32, tray.h.ceil() as i32)));
        strip.ui = ui;
        let area = r(0., 0., tray.w, tray.h);
        strip.fill(area, ui.panel);
        if self
            .caps
            .drag
            .is_some_and(|drag| !layout.available(drag.cap))
        {
            strip.ring(area.inset(1.), 8. * s, 2. * s, ui.focus);
        }
        for c in layout.tray() {
            let mut item = self.caps.items[c.index()];
            item.x += tray.x - self.caps.scroll;
            self.caps.items[c.index()] = item;
            if self.caps.floating(c) {
                continue;
            }
            let x = item.x.max(tray.x);
            let w = item.right().min(tray.right()) - x;
            if w <= 0. {
                continue;
            }
            let local = r(item.x - tray.x, item.y - tray.y, item.w, item.h);
            face(
                &mut strip,
                local.inset(u * 0.037),
                u,
                c,
                if c == Cap::RedEsc { 0xffffff } else { 0x404046 },
                false,
            );
            self.hit(r(x, item.y, w, u), Caps(Grab(c)), c.spec().name);
        }
        if self.caps.limit > 0. {
            let w = tray.w * tray.w / (tray.w + self.caps.limit);
            strip.round(
                r(
                    (tray.w - w) * self.caps.scroll / self.caps.limit,
                    tray.h - 4. * s,
                    w,
                    3. * s,
                ),
                2. * s,
                ui.dim,
            )
        }
        d.paste(&strip, tray);
        d.tray_layer = Some(strip);
        if self.caps.confirm {
            self.hits.clear();
            d.card(bar, s);
            let bw = (bar.w * 0.175).min(182. * s);
            let x = bar.right() - 3. * (bw + 12. * s);
            d.text(
                r(left, bar.y, x - left - 8. * s, bar.h),
                "Save keycap changes?",
                18. * s,
                ui.text,
                false,
                true,
            );
            for (i, (cmd, name)) in [
                (Continue, "Continue editing"),
                (Discard, "Discard changes"),
                (SaveCaps, "Save changes"),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(
                    d,
                    r(
                        x + i as f32 * (bw + 12. * s),
                        bar.cy() - 23. * s,
                        bw,
                        46. * s,
                    ),
                    Caps(cmd),
                    name,
                    cmd == SaveCaps,
                );
            }
        } else if !self.caps.message.is_empty() {
            d.text(
                r(bar.x, bar.y - 29. * s, bar.w, 29. * s),
                &self.caps.message,
                16. * s,
                ui.warning,
                true,
                true,
            );
        }
        if t < 1. {
            d.tint(bar, ui.bg, 1. - t)
        }
        if !self.caps.confirm {
            if let Some((c, b, lift)) = self.caps.floating_rect(self.reduced) {
                let mut shade = b;
                shade.y += b.h * (0.04 + 0.11 * lift);
                shade.x += b.h * 0.055 * lift;
                for step in (1..=5).rev() {
                    let outer = shade.inset(-b.h * step as f32 * 0.025 * lift);
                    d.tint(outer, 0x0b0c11, 0.035 + 0.055 * lift)
                }
                let ink = MOUNTS
                    .iter()
                    .position(|m| m.position == c.spec().position)
                    .map_or(0x48484a, |i| self.caps.ink[i]);
                face(d, b.inset(b.h * 0.037), b.h, c, ink, false);
            }
        }
    }
}

#[test]
fn small_triangles_point_in_all_four_directions() {
    let mut d = Surface::new(40, 40);
    for pitch in [40., 80., 128.] {
        for (key, dx, dy) in [(76, 0, -1), (82, 1, 0), (89, -1, 0), (95, 0, 1)] {
            d.pixels().fill(0);
            key_arrow(&mut d, r(0., 0., 40., 40.), pitch, key, 0xffffff);
            let (mut tip, mut base) = (0, 0);
            for (i, &c) in d.pixels().iter().enumerate() {
                let x = 2 * (i as i32 % 40) - 39;
                let y = 2 * (i as i32 / 40) - 39;
                if x.abs().max(y.abs()) as f32 > pitch * 0.12 + 1. {
                    assert_eq!(c, 0)
                }
                if x * dx + y * dy > 0 {
                    tip += c & 255
                } else {
                    base += c & 255
                }
            }
            assert!(base > 2 * tip && tip > 0);
        }
    }
}

#[cfg(all(test, not(feature = "custom-keyboard")))]
#[test]
fn only_white_space_has_a_light_slot_in_both_previews() {
    use crate::keycaps::{Move, Session};
    let mut a = App::new(0);
    let mut d = Surface::new(1050, 410);
    a.edit("effect 5 0\ncolor 255 0 0\nmulti 5 0".into());
    let mut s = Session::default();
    for white in [false, true] {
        if white {
            for cap in [Cap::GreySpace, Cap::WhiteSpace] {
                assert!(s.transfer(Move {
                    cap,
                    slot: 4,
                    install: cap == Cap::WhiteSpace
                }));
            }
        }
        a.caps.saved = s.layout;
        for (mini, u) in [(true, 16.), (false, 52.)] {
            a.board(&mut d, r(0., 0., 19.44 * u, 7.48 * u), mini, false);
            let x = ((0.62 + 3.75 + 3.125) * u) as usize;
            let y = ((0.61 + 5.26 + 0.32) * u) as usize;
            let lit = (y - 2..=y + 2).any(|row| {
                let [_, red, green, _] = d.pixels()[row * 1050 + x].to_be_bytes();
                red.saturating_sub(green) > 42
            });
            assert_eq!(lit, white, "mini {mini}");
        }
    }
}
