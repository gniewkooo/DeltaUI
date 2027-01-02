mod artwork;
use super::*;
use crate::{
    cap_editor::Command::{Back, Continue, Discard, Grab, Redo, Save as SaveCaps, Undo},
    keycaps::{Cap, Light, ESC_INSERT, MOUNTS},
};

pub(super) fn plastic(d: &mut Surface, b: R, u: f32, base: Color) {
    // CSA: a broad rounded dish over a tapered skirt. Keep the wall width
    // independent of key length. Light comes from the upper left.
    d.shade(b, 0.065 * u, |x, y| {
        let edge = x.min(1. - x) * b.w / u;
        let side = 0.082 - edge;
        let front = y - 0.805;
        let back = 0.048 - y;
        let end = front.max(back);
        let radius = 0.15;
        let dx = (side + radius).max(0.);
        let dy = (end + radius).max(0.);
        let rim = (dx * dx + dy * dy).sqrt() - radius;
        if rim < -0.024 {
            let bowl = ((0.43 - y) * 0.43).max(0.) + (0.25 - edge).max(0.) * 0.14;
            return mix(base, 0x393844, bowl);
        }
        let wall = (rim / 0.043 + 0.48).clamp(0., 1.);
        let slope = if x < 0.5 { 0.13 } else { 0.27 };
        let end_shade = if front > back {
            0.22 + 0.65 * front
        } else {
            -0.42
        };
        let shade = slope + (end_shade - slope) * dy / (dx + dy).max(0.001);
        let shine = (1. - (rim / 0.024).abs()).max(0.) * (0.17 - 0.12 * y);
        let amount = shade * wall - shine;
        mix(
            base,
            if amount < 0. { 0xffffff } else { 0x20202a },
            amount.abs(),
        )
    });
}

pub(super) fn legend_rect(b: R, u: f32) -> R {
    r(b.x, b.y - 0.025 * u, b.w, 0.43 * u)
}

// An outlined capsule uses the same stroke on straight and diagonal marks.
fn mark(d: &mut Surface, x: f32, y: f32, dx: f32, dy: f32, u: f32, ink: Color, base: Color) {
    for (width, color) in [(0.117, ink), (0.073, base)] {
        d.line(x, y, x + dx * u, y + dy * u, width * u, color);
    }
}

pub(super) fn face(d: &mut Surface, b: R, u: f32, c: Cap, ink: Color, pressed: bool) {
    let spec = c.spec();
    let base = match (pressed, spec.plastic) {
        (false, plastic) => plastic,
        (true, crate::keycaps::WHITE) => 0x90939a,
        (true, plastic) => mix(plastic, 0x303038, 0.43),
    };
    if !matches!(spec.light, Light::Chevrons | Light::PrintedStart) {
        plastic(d, b, u, base);
    }
    let center = b.cx();
    let text = legend_rect(b, u);
    let cy = text.cy();
    let size = legend_size(u);
    match spec.light {
        Light::Text(s) => d.legend(text, s, size, ink),
        Light::Logo => key_legend(d, text, size, true, ink),
        Light::Chevrons | Light::PrintedStart => artwork::draw(d, b, c, ink, pressed),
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
        Light::PrintedSpace => {
            let y = b.y + b.h * 0.43;
            let line = mix(base, 0xf1f4ff, 0.58);
            for x in [b.x + u * 0.28, b.right() - u * 0.55] {
                mark(d, x, y, 0.27, 0., u, line, base);
            }
            for n in 0..3 {
                let x = b.right() - u * (1.55 - n as f32 * 0.224);
                mark(d, x, y + u * 0.15, 0.30, -0.30, u, line, base);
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
    let free = bottom - head - 8. * s;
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
                if c == Cap::RedEsc {
                    ESC_INSERT
                } else {
                    0x404046
                },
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
                let shadow = r(
                    b.x + b.h * 0.046 * lift,
                    b.y + b.h * (0.07 + 0.11 * lift),
                    b.w,
                    b.h * 0.92,
                );
                let blur = b.h * (0.045 + 0.105 * lift);
                let area = shadow.inset(-blur).px();
                let (w, h) = (d.w, d.h);
                let pixels = d.pixels();
                for y in area.top.max(0)..area.bottom.min(h) {
                    let dy = ((y as f32 - shadow.cy()).abs() - shadow.h * 0.39).max(0.);
                    for x in area.left.max(0)..area.right.min(w) {
                        let dx =
                            ((x as f32 - shadow.cx()).abs() - shadow.w * 0.5 + b.h * 0.1).max(0.);
                        let dist = (dx * dx + dy * dy).sqrt() - b.h * 0.1;
                        let p = &mut pixels[(y * w + x) as usize];
                        *p = mix(
                            *p,
                            0x0b0c11,
                            0.32 * (0.5 - dist / (2. * blur)).clamp(0., 1.),
                        );
                    }
                }
                let ink = MOUNTS
                    .iter()
                    .position(|m| m.position == c.spec().position)
                    .map_or(0x48484a, |i| self.caps.ink[i]);
                let ink = if c == Cap::RedEsc { ESC_INSERT } else { ink };
                face(d, b.inset(b.h * 0.037), b.h, c, ink, false);
                if self.caps.drag.is_none() {
                    self.hit(b, Caps(Grab(c)), c.spec().name);
                }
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
fn only_shine_through_space_has_a_light_slot_in_both_previews() {
    use crate::keycaps::{Move, Session};
    let mut a = App::new(0);
    let mut d = Surface::new(1050, 410);
    a.edit("effect 5 0\ncolor 255 0 0\nmulti 5 0".into());
    let mut s = Session::default();
    for lit_space in [false, true] {
        if lit_space {
            for cap in [Cap::PrintedSpacebar, Cap::LitSpacebar] {
                assert!(s.transfer(Move {
                    cap,
                    slot: 4,
                    install: cap == Cap::LitSpacebar
                }));
            }
        }
        a.caps.saved = s.layout;
        for (mini, u) in [(true, 16.), (false, 52.)] {
            a.board(&mut d, r(0., 0., 19.44 * u, 7.48 * u), mini, false);
            let x = ((0.62 + 3.75 + 3.125) * u) as usize;
            let y = ((0.61 + 5.26 + 0.22) * u) as usize;
            let lit = (y - 2..=y + 2).any(|row| {
                let [_, red, green, _] = d.pixels()[row * 1050 + x].to_be_bytes();
                red.saturating_sub(green) > 42
            });
            assert_eq!(lit, lit_space, "mini {mini}");
        }
    }
}

#[test]
fn printed_marks_do_not_follow_the_led() {
    let mut surface = Surface::new(420, 64);
    for cap in [Cap::CustomStart, Cap::PrintedSpacebar] {
        let b = r(0., 0., cap.spec().quarters as f32 * 16., 64.);
        let mut render = |ink| {
            surface.pixels().fill(0);
            face(&mut surface, b, 64., cap, ink, false);
            surface.pixels().to_vec()
        };
        assert_eq!(render(0xff0000), render(0x00ff00));
    }
    assert_eq!(Cap::LitSpacebar.spec().plastic, crate::keycaps::GREY);
    assert_eq!(Cap::PrintedSpacebar.spec().plastic, crate::keycaps::GREY);
}

#[cfg(all(test, not(feature = "custom-keyboard")))]
#[test]
fn white_led_legends_contrast_with_white_and_grey_caps() {
    let mut app = App::new(0);
    app.caps.saved = crate::keycaps::Layout::default();
    app.edit("effect 5 0\ncolor 255 255 255\nmulti 5 0".into());
    let board = r(0., 0., 972., 374.);
    let mut d = Surface::new(972, 374);
    app.board(&mut d, board, false, false);

    let pixels = d.pixels();
    let green = |color: Color| (color >> 8 & 255) as u8;
    for (id, minimum) in [(17, 48), (9, 102)] {
        assert_eq!(app.rgb_out()[id], 0xffffff);
        let key = KEYS.iter().find(|key| key.id == id).unwrap();
        let bounds = key_bounds(board, key.x, key.y, key.w);
        let center = bounds.cx() as usize;
        let edge = (bounds.cx() - bounds.h * 0.26) as usize;
        let mut contrast = 0;
        for y in (bounds.y + bounds.h * 0.10) as usize..(bounds.y + bounds.h * 0.33) as usize {
            let background = green(pixels[y * 972 + edge]);
            for x in center - 7..=center + 7 {
                let pixel = pixels[y * 972 + x];
                if pixel & 0xffffff == 0xe6f5ff {
                    contrast = contrast.max(green(pixel).saturating_sub(background));
                }
            }
        }
        assert!(
            contrast >= minimum,
            "key {id} green contrast was {contrast}, expected {minimum}"
        );
    }
}

#[test]
#[ignore = "Render the two illustrated keycaps at reference and tray sizes"]
fn render_special_caps() -> std::io::Result<()> {
    for (cap, name, w, h) in [
        (Cap::RedEsc, "escape", 560, 560),
        (Cap::CustomStart, "start", 990, 430),
    ] {
        let mut out = Surface::new(w, h);
        out.pixels().fill(0x202126);
        face(
            &mut out,
            r(0., 0., w as f32, h as f32),
            h as f32 / 0.926,
            cap,
            ESC_INSERT,
            false,
        );
        crate::tests::save_frame(&mut out, &format!("{name}.bmp"))?;
    }
    let mut out = Surface::new(340, 220);
    out.pixels().fill(0x202126);
    for (y, u) in [(6., 24.), (40., 46.), (104., 96.)] {
        for (x, cap) in [(4., Cap::RedEsc), (u + 14., Cap::CustomStart)] {
            let b = r(x, y, u * cap.spec().quarters as f32 / 4., u);
            face(&mut out, b.inset(0.037 * u), u, cap, ESC_INSERT, false);
        }
    }
    crate::tests::save_frame(&mut out, "sizes.bmp")?;
    let mut app = App::new(0);
    app.edit("effect 5 0\ncolor 255 255 255\nmulti 5 0".into());
    let mut board = Surface::new(972, 374);
    app.board(&mut board, r(0., 0., 972., 374.), false, false);
    crate::tests::save_frame(&mut board, "white.bmp")
}
