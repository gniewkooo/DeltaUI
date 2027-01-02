use crate::win::*;
use std::collections::HashMap;
pub type Color = u32;

// Only legend text uses the process-private Outfit subset. The keyboard's
// existing supersampled DIB provides grayscale antialiasing at small sizes.
const LEGEND: i32 = 700;
fn legend_face() -> &'static str {
    static FONT: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
    FONT.get_or_init(|| {
        let bytes = include_bytes!("../assets/fonts/DeltaUI-Legends.ttf");
        let mut count = 0;
        let handle = unsafe {
            AddFontMemResourceEx(
                bytes.as_ptr(),
                bytes.len() as u32,
                std::ptr::null_mut(),
                &mut count,
            )
        };
        if handle != 0 && count > 0 {
            "DeltaUI Legends"
        } else {
            "Segoe UI Semibold"
        }
    })
}
pub const UNIT: f32 = 4.;
pub const CONTROL: f32 = 2. * UNIT;
pub const CARD: f32 = 3. * UNIT;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w, h }
}
impl R {
    pub fn inset(self, d: f32) -> Self {
        r(self.x + d, self.y + d, self.w - d * 2., self.h - d * 2.)
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn cx(self) -> f32 {
        self.x + self.w * 0.5
    }
    pub fn cy(self) -> f32 {
        self.y + self.h * 0.5
    }
    pub fn has(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }
    pub fn px(self) -> Rect {
        Rect {
            left: self.x.round() as i32,
            top: self.y.round() as i32,
            right: self.right().round() as i32,
            bottom: self.bottom().round() as i32,
        }
    }
}
pub fn mix(a: Color, b: Color, f: f32) -> Color {
    let f = (256. * f.clamp(0., 1.)) as u32;
    let rb = 0xff00ff;
    let g = 0xff00;
    ((((a & rb) * (256 - f) + (b & rb) * f) >> 8) & rb)
        | ((((a & g) * (256 - f) + (b & g) * f) >> 8) & g)
}
pub fn hue(h: f32) -> Color {
    let h = h.rem_euclid(1.) * 6.;
    let stops = [
        0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000,
    ];
    let i = (h as usize).min(5);
    mix(stops[i], stops[i + 1], h - i as f32)
}
pub fn hsv(h: f32, s: f32, v: f32) -> Color {
    mix(0, mix(0xffffff, hue(h), s), v)
}
pub fn to_hsv(c: Color, old: f32) -> [f32; 3] {
    let [a, b, d] = [(c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32];
    let max = a.max(b).max(d);
    let diff = max - a.min(b).min(d);
    if diff == 0. {
        return [old, 0., max / 255.];
    }
    let h = if max == a {
        (b - d) / diff
    } else if max == b {
        2. + (d - a) / diff
    } else {
        4. + (a - b) / diff
    };
    [(h / 6.).rem_euclid(1.), diff / max, max / 255.]
}
#[derive(Clone, PartialEq)]
pub struct OverflowText {
    pub anchor: R,
    text: Vec<u16>,
    size: f32,
    weight: i32,
    width: f32,
}

pub struct Surface {
    pub dc: H,
    pub ui: crate::theme::Palette,
    pub overflow: Vec<OverflowText>,
    pub tray_layer: Option<Box<Surface>>,
    pub board_size: (i32, i32),
    pub moving: Option<(crate::keycaps::Layout, crate::keycaps::Cap, Option<usize>)>,
    pub board_layers: [Option<Box<Surface>>; 2],
    pub w: i32,
    pub h: i32,
    bmp: H,
    old: H,
    bits: *mut u32,
    fonts: HashMap<(i32, i32), H>,
    pending: bool,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteDC(self.dc);
            DeleteObject(self.bmp);
            for &font in self.fonts.values() {
                DeleteObject(font);
            }
        }
    }
}
impl Surface {
    pub fn new(w: i32, h: i32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(0);
            let mut info = [0u32; 11];
            info[..4].copy_from_slice(&[40, w as u32, (-h) as u32, 0x00200001]);
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, info.as_ptr(), 0, &mut bits, 0, 0);
            assert!(!bits.is_null() && dc != 0 && bmp != 0);
            let old = SelectObject(dc, bmp);
            SetBkMode(dc, 1);
            Self {
                dc,
                ui: crate::theme::Appearance::default().palette(),
                overflow: Vec::new(),
                board_size: (0, 0),
                moving: None,
                board_layers: [None, None],
                tray_layer: None,
                w,
                h,
                bmp,
                old,
                bits,
                fonts: HashMap::new(),
                pending: false,
            }
        }
    }
    fn flush(&mut self) {
        if self.pending {
            unsafe {
                GdiFlush();
            }
            self.pending = false
        }
    }
    pub fn copy(&mut self, src: &Surface, b: R) {
        let a = b.px();
        unsafe {
            BitBlt(
                self.dc,
                a.left,
                a.top,
                a.right - a.left,
                a.bottom - a.top,
                src.dc,
                a.left,
                a.top,
                0xcc0020,
            );
        }
        self.pending = true;
    }
    pub fn scale_board(&mut self, slot: usize, bounds: Rect) -> bool {
        let Some(layer) = &self.board_layers[slot] else { return false };
        let (w, h) = layer.board_size;
        let drawn = unsafe {
            GdiAlphaBlend(self.dc, bounds.left, bounds.top, bounds.right - bounds.left,
                bounds.bottom - bounds.top, layer.dc, 0, 0, w, h, 255 << 16)
        };
        self.pending = true;
        drawn != 0
    }

    pub fn paste(&mut self, src: &Surface, b: R) {
        let q = b.px();
        unsafe {
            BitBlt(
                self.dc,
                q.left,
                q.top,
                q.right - q.left,
                q.bottom - q.top,
                src.dc,
                0,
                0,
                0xcc0020,
            );
        }
        self.pending = true;
    }

    pub fn slide(&mut self, b: R, dx: f32, dy: f32, fade: f32) {
        let q = b.px();
        let x = dx.round() as i32;
        let y = dy.round() as i32;
        unsafe {
            BitBlt(
                self.dc,
                q.left + x,
                q.top + y,
                q.right - q.left,
                q.bottom - q.top,
                self.dc,
                q.left,
                q.top,
                0xcc0020,
            );
        }
        self.pending = true;
        if x > 0 {
            self.fill(r(b.x, b.y, x as f32, b.h), self.ui.bg);
        }
        if y > 0 {
            self.fill(r(b.x, b.y, b.w, y as f32), self.ui.bg);
        }
        self.tint(r(b.x + dx, b.y + dy, b.w - dx, b.h - dy), self.ui.bg, fade);
    }
    pub fn pixels(&mut self) -> &mut [u32] {
        self.flush();
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) }
    }
    pub fn resolve_board(&mut self, bounds: Rect, layer: &mut Surface) {
        let w = self.w as usize;
        let stride = layer.w as usize;
        let source = layer.pixels();
        let pixels = self.pixels();
        for y in bounds.top..bounds.bottom {
            for x in bounds.left..bounds.right {
                let top = 2 * ((y - bounds.top) as usize * stride + (x - bounds.left) as usize);
                let a = source[top];
                let b = source[top + 1];
                let c = source[top + stride];
                let d = source[top + stride + 1];
                // Sum channels separately to keep the four samples from carrying into one another.
                let rb = ((a & 0xff00ff) + (b & 0xff00ff) + (c & 0xff00ff) + (d & 0xff00ff) + 0x020002) >> 2;
                let g = ((a & 0xff00) + (b & 0xff00) + (c & 0xff00) + (d & 0xff00) + 0x0200) >> 2;
                pixels[y as usize * w + x as usize] = (rb & 0xff00ff) | (g & 0xff00);
            }
        }
    }
    pub fn fill(&mut self, b: R, c: Color) {
        let q = b.px();
        unsafe {
            SetDCBrushColor(self.dc, c.swap_bytes() >> 8);
            FillRect(self.dc, &q, GetStockObject(18));
        }
        self.pending = true;
    }
    pub fn shade(&mut self, b: R, rad: f32, mut f: impl FnMut(f32, f32) -> Color) {
        self.shade_over(b, rad, |u, v, _| f(u, v));
    }
    pub fn shade_over(&mut self, b: R, rad: f32, mut f: impl FnMut(f32, f32, Color) -> Color) {
        let q = b.px();
        let (w, h) = (self.w, self.h);
        let pixels = self.pixels();
        let bw = (q.right - q.left).max(1) as f32;
        let bh = (q.bottom - q.top).max(1) as f32;
        let radius = rad.min(bw * 0.5).min(bh * 0.5);
        for y in q.top.max(0)..q.bottom.min(h) {
            let dy = (y - q.top) as f32 + 0.5;
            let off = (radius - dy.min(bh - dy)).max(0.);
            let edge = radius - (radius * radius - off * off).sqrt();
            let v = dy / bh;
            for x in q.left.max(0)..q.right.min(w) {
                let dx = (x - q.left) as f32 + 0.5;
                let alpha = dx.min(bw - dx) - edge + 0.5;
                if alpha <= 0. {
                    continue;
                }
                let p = &mut pixels[(y * w + x) as usize];
                let c = f(dx / bw, v, *p);
                *p = if alpha >= 1. { c } else { mix(*p, c, alpha) };
            }
        }
    }
    pub fn round(&mut self, b: R, rad: f32, col: Color) {
        if b.w <= 0. || b.h <= 0. {
            return;
        }
        if rad < 0.6 {
            self.fill(b, col);
            return;
        }
        let t = rad.ceil();
        if b.h > t * 2. + 1. {
            self.fill(r(b.x, b.y + t, b.w, b.h - 2. * t), col);
            let (w, h) = (self.w, self.h);
            let data = self.pixels();
            let q = b.px();
            let radius = rad.min(b.w * 0.5);
            for j in 0..t as i32 {
                let d = (radius - j as f32 - 0.5).max(0.);
                let gap = radius - (radius * radius - d * d).sqrt();
                for y in [q.top + j, q.bottom - 1 - j] {
                    if y < 0 || y >= h {
                        continue;
                    }
                    for x in q.left.max(0)..q.right.min(w) {
                        let a = (x - q.left + 1).min(q.right - x) as f32 - gap;
                        if a > 0. {
                            let p = &mut data[(y * w + x) as usize];
                            *p = if a >= 1. { col } else { mix(*p, col, a) };
                        }
                    }
                }
            }
        } else {
            self.shade(b, rad, |_, _| col)
        }
    }
    pub fn tint(&mut self, b: R, color: Color, amount: f32) {
        let q = b.px();
        let (w, h) = (self.w, self.h);
        let pixels = self.pixels();
        for y in q.top.max(0)..q.bottom.min(h) {
            for x in q.left.max(0)..q.right.min(w) {
                let i = (y * w + x) as usize;
                pixels[i] = mix(pixels[i], color, amount);
            }
        }
    }
    pub fn card(&mut self, b: R, scale: f32) {
        self.frame(b, CARD * scale, 1., self.ui.edge, self.ui.panel);
    }
    // Draw only the perimeter. The cap, legend and live RGB stay intact.
    pub fn ring(&mut self, b: R, radius: f32, stroke: f32, color: Color) {
        let q = b.px();
        let (w, h) = (self.w, self.h);
        let pixels = self.pixels();
        let rad = radius.min(b.w * 0.5).min(b.h * 0.5);
        let inner = (rad - stroke).max(0.);
        for y in q.top.max(0)..q.bottom.min(h) {
            let dy = (y as f32 + 0.5 - b.cy()).abs() - b.h * 0.5 + rad;
            for x in q.left.max(0)..q.right.min(w) {
                let dx = (x as f32 + 0.5 - b.cx()).abs() - b.w * 0.5 + rad;
                let dist = dx.max(dy).min(0.) + (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt();
                let alpha = (rad - dist + 0.5).min(dist - inner + 0.5);
                if alpha > 0. {
                    let i = (y * w + x) as usize;
                    pixels[i] = mix(pixels[i], color, alpha);
                }
            }
        }
    }
    pub fn numeric(&mut self, b: R, text: &str, size: f32, ink: Color) {
        self.write(b, text, size, ink, true, 2);
    }
    pub fn frame(&mut self, b: R, rad: f32, stroke: f32, line: Color, bg: Color) {
        self.round(b, rad, line);
        self.round(b.inset(stroke.max(1.)), (rad - stroke).max(0.), bg)
    }
    pub fn line(&mut self, x: f32, y: f32, u: f32, v: f32, t: f32, c: Color) {
        let (w, h) = (self.w, self.h);
        let pixels = self.pixels();
        let dx = u - x;
        let dy = v - y;
        let len = (dx * dx + dy * dy).max(0.01);
        let rad = t * 0.5 + 0.5;
        for j in ((y.min(v) - rad) as i32).max(0)..((y.max(v) + rad).ceil() as i32).min(h) {
            for i in ((x.min(u) - rad) as i32).max(0)..((x.max(u) + rad).ceil() as i32).min(w) {
                let a = i as f32 + 0.5 - x;
                let b = j as f32 + 0.5 - y;
                let s = ((a * dx + b * dy) / len).clamp(0., 1.);
                let f = rad - ((a - s * dx).powi(2) + (b - s * dy).powi(2)).sqrt();
                if f > 0. {
                    let p = &mut pixels[(j * w + i) as usize];
                    *p = mix(*p, c, f)
                }
            }
        }
    }
    pub fn text(&mut self, b: R, s: &str, size: f32, c: Color, center: bool, bold: bool) {
        self.write(b, s, size, c, center, if bold { 600 } else { 400 });
    }
    pub fn expanded_text(&mut self, label: &OverflowText, scale: f32) {
        let pad = 8. * scale;
        let width = (label.width + 2. * pad + 2.).min(self.w as f32 - 4.);
        let left = (label.anchor.x - pad).clamp(2., self.w as f32 - width - 2.);
        let length = label.text.len() as i32 - 1;
        let font = self.font(label.size, label.weight);
        let mut measured = r(0., 0., width - 2. * pad, 0.).px();
        unsafe {
            SelectObject(self.dc, font);
            DrawTextW(self.dc, label.text.as_ptr(), length, &mut measured, 0x400 | 0x10 | 0x800);
        }
        let height = ((measured.bottom - measured.top) as f32 + 2. * pad)
            .max(label.anchor.h).min(self.h as f32 - 4.);
        let top = (label.anchor.cy() - label.size * 0.62 - pad)
            .clamp(2., self.h as f32 - height - 2.);
        let bounds = r(left, top, width, height);
        self.frame(bounds, CONTROL * scale, 1., self.ui.control_edge, self.ui.rail);
        let mut text_bounds = bounds.inset(pad).px();
        unsafe {
            SetTextColor(self.dc, self.ui.text.swap_bytes() >> 8);
            DrawTextW(self.dc, label.text.as_ptr(), length, &mut text_bounds, 0x10 | 0x800);
        }
        self.pending = true;
    }

    fn font(&mut self, size: f32, weight: i32) -> H {
        let height = size.round().max(5.) as i32;
        *self
            .fonts
            .entry((height, weight))
            .or_insert_with(|| unsafe {
                CreateFontW(
                    -height,
                    0,
                    0,
                    0,
                    weight.max(400),
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    if weight == LEGEND { 4 } else { 5 },
                    0,
                    wide(if weight == LEGEND {
                        legend_face()
                    } else if weight == 1 {
                        "Segoe MDL2 Assets"
                    } else if weight == 2 {
                        "Consolas"
                    } else if weight == 600 {
                        "Segoe UI Semibold"
                    } else {
                        "Segoe UI"
                    })
                    .as_ptr(),
                )
            })
    }

    pub fn legend(&mut self, b: R, text: &str, size: f32, ink: Color) {
        self.write(b, text, size, ink, true, LEGEND);
        // The embedded subset has a single weight. Thicken its outlines by
        // one supersample without changing the face or character advances.
        if size >= 10. {
            self.write(R { x: b.x + 1., ..b }, text, size, ink, true, LEGEND);
        }
    }

    pub fn write(&mut self, b: R, s: &str, size: f32, c: Color, center: bool, weight: i32) {
        if s.is_empty() || b.w < 2. {
            return;
        }
        let font = self.font(size, weight);
        let mut legend = [0u16; 32];
        let translated;
        let text = if weight == LEGEND && s.is_ascii() && s.len() < legend.len() {
            for (dst, byte) in legend.iter_mut().zip(s.bytes()) {
                *dst = u16::from(byte);
            }
            &legend[..=s.len()]
        } else {
            translated = wide(if weight == LEGEND {
                s
            } else {
                crate::i18n::tr(s)
            });
            &translated[..]
        };
        let mut q = b.px();
        unsafe {
            SelectObject(self.dc, font);
            SetTextColor(self.dc, c.swap_bytes() >> 8);
            // Key legends have their own hover feedback. Measure UI labels with
            // the same selected font used by the ellipsis renderer.
            if weight != LEGEND && weight != 1 {
                let mut measured = Rect::default();
                DrawTextW(self.dc, text.as_ptr(), text.len() as i32 - 1,
                    &mut measured, 0x400 | 32 | 2048);
                if measured.right > q.right - q.left {
                    self.overflow.push(OverflowText {
                        anchor: b,
                        text: text.to_vec(),
                        size,
                        weight,
                        width: measured.right as f32,
                    });
                }
            }
            DrawTextW(
                self.dc,
                text.as_ptr(),
                text.len() as i32 - 1,
                &mut q,
                4 | 32 | 2048 | 0x8000 | u32::from(center),
            );
        }
        self.pending = true;
    }
}

#[test]
fn gdi_selects_the_embedded_legend_face() {
    let mut surface = Surface::new(120, 40);
    surface.legend(r(0., 0., 120., 40.), "Home", 24., 0xffffff);
    let mut face = [0; 64];
    assert!(unsafe { GetTextFaceW(surface.dc, face.len() as i32, face.as_mut_ptr()) } > 0);
    let end = face.iter().position(|&x| x == 0).unwrap();
    assert_eq!(String::from_utf16_lossy(&face[..end]), "DeltaUI Legends");
}
