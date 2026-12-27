use crate::win::*;
use std::collections::HashMap;
pub type Color = u32;
pub const WHITE: Color = 0xf6f6f9;
pub const BLUE: Color = 0x4959f2;
pub const PANEL: Color = 0x171717;
pub const BG: Color = 0x242424;
pub const DIM: Color = 0x93959e;
pub const BTN: Color = 0x5d5d5e;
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
pub struct Surface {
    pub dc: H,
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
        Self::try_new(w, h).expect("Cannot create a drawing surface")
    }

    pub fn try_new(w: i32, h: i32) -> Option<Self> {
        // Two 32-bit back buffers are kept. Bound unusually large window
        // dimensions before allocating or performing signed pixel indexing.
        if w <= 0 || h <= 0 || w.checked_mul(h)? > 64 * 1024 * 1024 {
            return None;
        }
        // SAFETY: the bitmap info describes a top-down 32-bit DIB; GDI owns
        // its pixel allocation until the bitmap is deleted in Drop.
        unsafe {
            let dc = CreateCompatibleDC(0);
            if dc == 0 {
                return None;
            }
            let mut info = [0u32; 11];
            info[..4].copy_from_slice(&[40, w as u32, (-h) as u32, 0x00200001]);
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, info.as_ptr(), 0, &mut bits, 0, 0);
            if bits.is_null() || bmp == 0 {
                if bmp != 0 {
                    DeleteObject(bmp);
                }
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bmp);
            if old == 0 || old == -1 {
                DeleteObject(bmp);
                DeleteDC(dc);
                return None;
            }
            SetBkMode(dc, 1);
            Some(Self {
                dc,
                w,
                h,
                bmp,
                old,
                bits,
                fonts: HashMap::new(),
                pending: false,
            })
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
    // Capture only the bounded bitmap region to be animated.
    pub fn capture(src: &Surface, area: R) -> Option<(Self, R)> {
        let q = area.px();
        let left = q.left.max(0);
        let top = q.top.max(0);
        let right = q.right.min(src.w);
        let bottom = q.bottom.min(src.h);
        let w = right.checked_sub(left)?;
        let h = bottom.checked_sub(top)?;
        let mut out = Self::try_new(w, h)?;
        // SAFETY: source and destination are live distinct surfaces; both
        // rectangles fit the bitmap dimensions checked above.
        if unsafe { BitBlt(out.dc, 0, 0, w, h, src.dc, left, top, 0xcc0020) } == 0 {
            return None;
        }
        out.pending = true;
        Some((out, r(left as f32, top as f32, w as f32, h as f32)))
    }

    pub fn blend(&mut self, src: &Surface, area: R, alpha: u8) -> bool {
        self.blend_at(src, 0, 0, area, alpha)
    }

    // Blend a cached surface, clipped to damage and both bitmaps. Offset lets
    // a small captured keyboard slide without allocating a window-sized layer.
    pub fn blend_at(&mut self, src: &Surface, x: i32, y: i32, area: R, alpha: u8) -> bool {
        let q = area.px();
        let left = q.left.max(0).max(x);
        let top = q.top.max(0).max(y);
        let right = q.right.min(self.w).min(x.saturating_add(src.w));
        let bottom = q.bottom.min(self.h).min(y.saturating_add(src.h));
        if alpha == 0 || right <= left || bottom <= top {
            return true;
        }
        let w = right - left;
        let h = bottom - top;
        // SAFETY: both DCs belong to live distinct Surfaces; the rectangles
        // are clipped to their actual dimensions. AC_SRC_OVER, no pixel alpha.
        let ok = unsafe {
            GdiAlphaBlend(self.dc, left, top, w, h, src.dc, left - x, top - y, w, h,
                BlendFunction { op: 0, flags: 0, constant_alpha: alpha, alpha_format: 0 })
        } != 0;
        self.pending |= ok;
        ok
    }
    pub fn pixels(&mut self) -> &mut [u32] {
        self.flush();
        // SAFETY: try_new checked the positive dimensions and bounded their
        // product; the selected DIB is live and GDI work was flushed above.
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) }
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
                let c = f(dx / bw, v);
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
    pub fn write(&mut self, b: R, s: &str, size: f32, c: Color, center: bool, weight: i32) {
        if s.is_empty() || b.w < 2. {
            return;
        }
        let height = size.round().max(5.) as i32;
        let font = *self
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
                    5,
                    0,
                    wide(if weight == 1 {
                        "Segoe MDL2 Assets"
                    } else if weight == 700 {
                        "SF Pro Rounded"
                    } else if weight == 600 {
                        "Segoe UI Semibold"
                    } else {
                        "Segoe UI"
                    })
                    .as_ptr(),
                )
            });
        let text = wide(crate::i18n::tr(s));
        let mut q = b.px();
        unsafe {
            SelectObject(self.dc, font);
            SetTextColor(self.dc, c.swap_bytes() >> 8);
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
