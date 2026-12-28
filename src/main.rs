#![cfg_attr(not(test), windows_subsystem = "windows")]
mod draw;
mod editor;
mod hid;
mod i18n;
mod input;
mod keyboards;
mod lighting;
mod matrix;
mod model;
mod protocol;
mod settings;
mod theme;
#[cfg(test)]
mod tests;
mod view;
mod win;
use draw::*;
use model::*;
use std::{cell::RefCell, ptr::null, time::Instant};
use win::*;

// Only deliberate navigation and substantial content switches trigger a
// transition; hovering, typing, selecting keys and dragging sliders do not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Scene {
    page: usize,
    profile: u8,
    detail: [usize; 3],
    appearance: u32,
    connected: bool,
}
impl Scene {
    fn of(a: &App) -> Self {
        let detail = match a.page {
            1 => [a.tab, a.area, a.layer],
            2 => [a.profile.blocks[0][9] as usize, a.scheme, 0],
            3 => [a.slot, 0, 0],
            _ => [0; 3],
        };
        Self { page: a.page, profile: a.profile.p, detail, appearance: a.appearance.dword(), connected: a.device_connected }
    }
}
const SCENE_FADE_MS: f32 = 170.;
const KEYBOARD_EXIT_MS: f32 = 500.;
struct SceneFade {
    previous: Surface,
    start: Instant,
}
impl SceneFade {
    fn alpha_at(ms: f32) -> u8 {
        // The new screen becomes visible immediately and settles quickly.
        let t = (ms / SCENE_FADE_MS).clamp(0., 1.);
        (224. * (1. - t).powi(2)).round() as u8
    }
    fn alpha(&self) -> u8 {
        Self::alpha_at(self.start.elapsed().as_secs_f32() * 1000.)
    }
}

struct KeyboardExit {
    previous: Surface,
    bounds: R,
    start: Instant,
}
impl KeyboardExit {
    fn amount_at(ms: f32) -> (f32, u8) {
        let t = (ms / KEYBOARD_EXIT_MS).clamp(0., 1.);
        let travel = t * t * (3. - 2. * t);
        let fade = (1. - t * t).clamp(0., 1.);
        (travel, (255. * fade).round() as u8)
    }
    fn amount(&self) -> (f32, u8) {
        Self::amount_at(self.start.elapsed().as_secs_f32() * 1000.)
    }
}

struct Window {
    app: App,
    base: Surface,
    overlay: Surface,
    preview_timer: bool,
    preview_dirty: bool,
    scene: Option<Scene>,
    scene_fade: Option<SceneFade>,
    keyboard_exit: Option<KeyboardExit>,
    fade_timer: bool,
}
impl Window {
    fn new(h: H) -> Self {
        Self {
            app: App::new(h),
            base: Surface::new(1, 1),
            overlay: Surface::new(1, 1),
            preview_timer: false,
            preview_dirty: false,
            scene: None,
            scene_fade: None,
            keyboard_exit: None,
            fade_timer: false,
        }
    }
    // The timer is independent of the popup animation loop. At most ~15
    // lighting frames per second, and only while the active page needs them.
    fn sync_preview_timer(&mut self) {
        let run = self.app.lighting_preview_running();
        if run && !self.preview_timer {
            self.preview_timer = unsafe { SetTimer(self.app.window, 2, 67, 0) } != 0;
        } else if !run && self.preview_timer {
            unsafe { KillTimer(self.app.window, 2); }
            self.preview_timer = false;
        }
    }
    fn request_preview_frame(&mut self) {
        let a = &mut self.app;
        if !a.lighting_preview_enabled() || a.popup.is_some() {
            return;
        }
        if a.dirty || a.tip.is_some() || a.selection_drag.is_some()
            || matches!(a.focus, Some(Act::Key(_))) || a.board_bounds.w <= 0.
        {
            // In these cases repaint the UI so overlays remain above the board.
            a.dirty = true;
            refresh(a);
            return;
        }
        self.preview_dirty = true;
        unsafe {
            let rect = a.board_bounds.px();
            InvalidateRect(a.window, &rect, 0);
            if a.mini_board_bounds.w > 0. {
                let rect = a.mini_board_bounds.px();
                InvalidateRect(a.window, &rect, 0);
            }
        }
    }
    fn stop_scene_fade(&mut self) {
        self.scene_fade = None;
        self.keyboard_exit = None;
        if self.fade_timer {
            unsafe { KillTimer(self.app.window, 3); }
            self.fade_timer = false;
        }
    }
    fn begin_scene_fade(&mut self, next: Scene) {
        let (w, h) = (self.base.w, self.base.h);
        // Keep the extra snapshot temporary and bounded. On a low-memory
        // machine or with reduced motion, navigation still works instantly.
        if self.app.window == 0 || self.app.reduced || self.app.preview_minimized
            || i64::from(w) * i64::from(h) > 8_388_608
        {
            self.stop_scene_fade();
            return;
        }
        let Some(mut previous) = Surface::try_new(w, h) else {
            self.stop_scene_fade();
            return;
        };
        let whole = r(0., 0., w as f32, h as f32);
        previous.copy(&self.base, whole);
        // If another option is selected rapidly, start from the current
        // composite rather than flashing back to an older screen.
        if let Some(old) = &self.scene_fade {
            previous.blend(&old.previous, whole, old.alpha());
        }
        // Hide the large board with its own half-second downward exit while
        // the surrounding UI changes normally. The sidebar preview stays put.
        self.keyboard_exit = None;
        if let Some(old) = self.scene {
            if matches!(old.page, 0 | 1 | 2 | 4) && matches!(next.page, 3 | 5)
                && self.app.board_bounds.w > 0.
            {
                let b = self.app.board_bounds;
                let top = b.w / 19.44 * crate::view::COIL_CLEARANCE_UNITS;
                if let Some((mut snapshot, bounds)) = Surface::capture(&self.base, r(b.x, b.y - top, b.w, b.h + top)) {
                    let old_bg = crate::theme::Appearance::from_dword(old.appearance).palette().bg;
                    let cable_left = b.x + b.w * 0.43;
                    let cable_right = b.x + b.w * 0.85;
                    // Exclude the unrelated page heading from the departing keyboard crop.
                    let strip_h = b.y - bounds.y;
                    snapshot.fill(r(0., 0., cable_left - bounds.x, strip_h), old_bg);
                    snapshot.fill(r(cable_right - bounds.x, 0., bounds.right() - cable_right, strip_h), old_bg);
                    previous.fill(b, old_bg);
                    previous.fill(r(cable_left, bounds.y, cable_right-cable_left, strip_h), old_bg);
                    self.keyboard_exit = Some(KeyboardExit {
                        previous: snapshot, bounds, start: Instant::now(),
                    });
                }
            }
        }
        if !self.fade_timer {
            self.fade_timer = unsafe { SetTimer(self.app.window, 3, 16, 0) } != 0;
        }
        self.scene_fade = self.fade_timer.then_some(SceneFade {
            previous, start: Instant::now(),
        });
        if !self.fade_timer {
            self.keyboard_exit = None;
        }
    }
    fn finish_transitions(&mut self) {
        if self.scene_fade.as_ref().is_some_and(|fade| fade.alpha() == 0) {
            self.scene_fade = None;
        }
        if self.keyboard_exit.as_ref().is_some_and(|exit| exit.amount().1 == 0) {
            self.keyboard_exit = None;
        }
        if self.scene_fade.is_none() && self.keyboard_exit.is_none() && self.fade_timer {
            self.stop_scene_fade();
        }
    }
    fn paint(&mut self, dc: H, area: Rect, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        if (self.base.w, self.base.h) != (w, h) {
            // Keep the old surfaces if an extreme resize or GDI allocation
            // failure prevents creating either new back buffer.
            let Some(base) = Surface::try_new(w, h) else {
                return;
            };
            let Some(overlay) = Surface::try_new(w, h) else {
                return;
            };
            self.stop_scene_fade();
            self.scene = None;
            self.base = base;
            self.overlay = overlay;
            self.app.dirty = true;
            self.app.popup = None;
            self.app.tip = None;
        }
        let next = Scene::of(&self.app);
        if self.scene != Some(next) {
            if self.scene.is_some() {
                self.begin_scene_fade(next);
            }
            self.scene = Some(next);
            self.app.dirty = true;
        }
        self.finish_transitions();
        let a = &mut self.app;
        if a.dirty {
            a.render(&mut self.base);
        } else if self.preview_dirty {
            a.render_lighting_preview(&mut self.base);
        }
        self.preview_dirty = false;
        let mut source = self.base.dc;
        let damage = r(area.left as f32, area.top as f32,
            (area.right - area.left) as f32, (area.bottom - area.top) as f32);
        if let Some(fade) = &self.scene_fade {
            self.overlay.copy(&self.base, damage);
            self.overlay.blend(&fade.previous, damage, fade.alpha());
            source = self.overlay.dc;
        }
        if let Some(exit) = &self.keyboard_exit {
            if source == self.base.dc {
                self.overlay.copy(&self.base, damage);
            }
            let (travel, alpha) = exit.amount();
            let y = exit.bounds.y + exit.bounds.h * 0.62 * travel;
            self.overlay.blend_at(&exit.previous, exit.bounds.x.round() as i32, y.round() as i32, damage, alpha);
            source = self.overlay.dc;
        }
        let theme = a.palette();
        let appearance = a.appearance;
        if let Some(p) = a.popup.as_mut() {
            let t = p.amount();
            p.settled = !p.closing && t >= 1.;
            if t <= 0. && p.closing {
                a.popup = None
            } else {
                // Copy only the invalidated pixels. The keyboard stays in the cached background.
                let d = &mut self.overlay;
                if source == self.base.dc {
                    d.copy(&self.base, damage);
                }
                let bounds = p.bounds;
                let height = bounds.h * t;
                let clip = r(
                    bounds.x,
                    if p.up {
                        bounds.bottom() - height
                    } else {
                        bounds.y
                    },
                    bounds.w,
                    height,
                );
                if height > 2. {
                    d.frame(clip, (9. * a.s).min(clip.h / 2.), 1.2 * a.s, theme.border, theme.panel);
                    let row = bounds.h / p.rows as f32;
                    for j in 0..p.rows {
                        let i = p.top + j;
                        let y = bounds.y + row * j as f32;
                        let top = y.max(clip.y + 2.);
                        let end = (y + row).min(clip.bottom() - 2.);
                        if end <= top {
                            continue;
                        }
                        let line = r(bounds.x + 5. * a.s, top + 1., bounds.w - 10. * a.s, (end - top - 2.).max(0.));
                        if p.selected == i || p.hover == i {
                            d.round(line, (6. * a.s).min(line.h * 0.5),
                                if p.selected == i { theme.accent } else { theme.hover });
                        }
                        if line.h > row * 0.68 {
                            let text_x = if p.list == List::Accent {
                                let color = crate::theme::Appearance { accent: i, ..appearance }.palette().accent;
                                d.frame(r(line.x + 8. * a.s, line.cy() - 6. * a.s, 12. * a.s, 12. * a.s),
                                    4. * a.s, 1., theme.border, color);
                                line.x + 29. * a.s
                            } else { line.x + 10. * a.s };
                            d.text(r(text_x, line.y, (line.right() - text_x - 24. * a.s).max(1.), line.h),
                                &p.items[i], 15. * a.s, theme.text, false, p.selected == i);
                            if p.selected == i {
                                let x = line.right() - 17. * a.s;
                                let y = line.cy();
                                d.line(x - 5. * a.s, y, x - 1. * a.s, y + 4. * a.s, 1.6 * a.s, theme.text);
                                d.line(x - 1. * a.s, y + 4. * a.s, x + 5. * a.s, y - 4. * a.s, 1.6 * a.s, theme.text);
                            }
                        }
                    }
                    if p.items.len() > p.rows {
                        let step = bounds.h / p.items.len() as f32;
                        let start = (bounds.y + p.top as f32 * step).max(clip.y + 2.);
                        let end =
                            (bounds.y + (p.top + p.rows) as f32 * step).min(clip.bottom() - 2.);
                        if end > start {
                            d.round(r(bounds.right() - 6., start, 3., end - start), 1., theme.dim)
                        }
                    }
                }
                source = d.dc;
            }
        }
        unsafe {
            BitBlt(
                dc,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                source,
                area.left,
                area.top,
                0xcc0020,
            );
        }
    }
}
thread_local! {static WINDOW:RefCell<Option<Window>>=const{RefCell::new(None)};}
fn refresh(a: &App) {
    let bounds = a.popup.as_ref().map(|p| p.bounds.inset(-2.).px());
    let region = if a.dirty {
        null()
    } else if let Some(rect) = &bounds {
        rect as *const Rect
    } else {
        return;
    };
    unsafe {
        InvalidateRect(a.window, region, 0);
    }
}
unsafe extern "system" fn window_proc(h: H, msg: u32, w: usize, l: isize) -> isize {
    if msg == 0x24 {
        let min = l as *mut i32;
        *min.add(6) = 760;
        *min.add(7) = 590;
        return 0;
    }
    if msg == 2 {
        PostQuitMessage(0);
        return 0;
    }
    if msg == 20 {
        return 1;
    }
    if msg == 0x02e0 {
        let b = *(l as *const Rect);
        SetWindowPos(
            h,
            0,
            b.left,
            b.top,
            b.right - b.left,
            b.bottom - b.top,
            0x14,
        );
        return 0;
    }
    WINDOW.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return DefWindowProcW(h, msg, w, l);
        };
        let Some(window) = state.as_mut() else {
            return DefWindowProcW(h, msg, w, l);
        };
        let a = &mut window.app;
        let (x, y) = (l as i16 as f32, (l >> 16) as i16 as f32);
        match msg {
            15 => {
                let mut paint: Paint = std::mem::zeroed();
                let dc = BeginPaint(h, &mut paint);
                let mut b = Rect::default();
                GetClientRect(h, &mut b);
                window.paint(dc, paint.area, b.right, b.bottom);
                EndPaint(h, &paint);
                window.sync_preview_timer();
                return 0;
            }
            5 => {
                if w == 1 {
                    window.scene_fade = None;
                    window.keyboard_exit = None;
                    if window.fade_timer {
                        KillTimer(h, 3);
                        window.fade_timer = false;
                    }
                }
                a.preview_minimized = w == 1;
                a.end_selection();
                a.popup = None;
                a.dirty = true
            }
            0x8001 => a.finish(),
            0x8002 => a.finish_presence(),
            0x0219 => a.start_presence_check(),
            0x113 if w == 4 => a.start_presence_check(),
            7 => {
                a.preview_focused = true;
                a.dirty = true;
            }
            8 => {
                a.preview_focused = false;
                a.lost_focus();
            }
            16 => {
                if a.pending.is_some() {
                    a.note("Wait for USB communication to finish.", false);
                    refresh(a);
                    return 0;
                }
                if (!a.changed() && a.recording.is_none())
                    || dialog(h, "Discard unsaved edits and exit?", true)
                {
                    DestroyWindow(h);
                }
                return 0;
            }
            0x201 => {
                if w & 4 != 0 {
                    a.click_with_shift(x, y, true);
                } else {
                    a.click(x, y);
                }
                if a.drag.is_some() || a.selection_drag.is_some() {
                    SetCapture(h);
                }
            }
            0x202 => {
                if a.selection_drag.is_some() {
                    a.drag_to(x, y);
                }
                a.end_selection();
                a.drag = None;
                ReleaseCapture();
            }
            0x215 => {
                a.end_selection();
                a.drag = None;
            }
            0x200 => {
                if a.drag.is_some() || a.selection_drag.is_some() {
                    a.drag_to(x, y)
                } else if let Some(p) = a.popup.as_mut().filter(|p| !p.closing) {
                    if let Some(n) = p.row_at(x, y) {
                        if n == p.hover {
                            return 0;
                        }
                        p.hover = n;
                    } else {
                        return 0;
                    }
                } else {
                    let hit = a.hit_at(x, y);
                    let next = hit.as_ref().map(|hit| hit.act);
                    SetCursor(LoadCursorW(0, if next.is_some() { 32649 } else { 32512 }));
                    if next == a.hover {
                        return 0;
                    }
                    a.hover = next;
                    a.tip = None;
                    KillTimer(h, 1);
                    if hit.is_some_and(|v| !v.tip.is_empty()) {
                        SetTimer(h, 1, 420, 0);
                    }
                    a.dirty = true;
                }
            }
            0x113 if w == 3 => {
                if window.fade_timer {
                    // Invalidate one final frame even if the fade has expired.
                    window.finish_transitions();
                    InvalidateRect(h, null(), 0);
                }
                return 0;
            }
            0x113 if w == 2 => {
                if window.preview_timer {
                    window.request_preview_frame();
                    window.sync_preview_timer();
                }
                return 0;
            }
            0x113 if w == 1 => {
                KillTimer(h, 1);
                if a.popup.is_none() && a.drag.is_none() && a.selection_drag.is_none() {
                    a.tip = a
                        .hits
                        .iter()
                        .find(|hit| Some(hit.act) == a.hover && !hit.tip.is_empty())
                        .map(|hit| (hit.tip.clone(), hit.rect));
                    a.dirty = true;
                }
            }
            0x20 if l as u16 == 1 && a.hover.is_some() => {
                SetCursor(LoadCursorW(0, 32649));
                return 1;
            }
            0x20a => a.wheel(if (w >> 16) as i16 > 0 { -1 } else { 1 }),
            0x100 | 0x101 | 0x104 | 0x105 => {
                if w == 115 && msg == 0x104 {
                    PostMessageW(h, 16, 0, 0);
                    return 0;
                }
                let handled = a.keyboard(w, l, msg == 0x100 || msg == 0x104);
                refresh(a);
                window.sync_preview_timer();
                if !handled && msg >= 0x104 {
                    drop(state);
                    return DefWindowProcW(h, msg, w, l);
                }
                return 0;
            }
            0x102 | 0x106 => return 0,
            _ => {
                drop(state);
                return DefWindowProcW(h, msg, w, l);
            }
        }
        refresh(a);
        window.sync_preview_timer();
        0
    })
}
#[link(name = "user32")]
extern "system" {
    fn SetWindowPos(hwnd: H, order: H, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
}
fn create_window() -> H {
    unsafe {
        let instance = GetModuleHandleW(null());
        let name = wide("DeltaUIRust");
        let class = Class {
            style: 3,
            proc: window_proc,
            ce: 0,
            we: 0,
            instance,
            icon: LoadIconW(instance, 1),
            cursor: LoadCursorW(0, 32512),
            bg: 0,
            menu: null(),
            name: name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return 0;
        }
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let w = (sw * 88 / 100).clamp(760, 1920);
        let h = (sh * 85 / 100).clamp(590, 1120);
        CreateWindowExW(
            0,
            name.as_ptr(),
            wide("DeltaUI").as_ptr(),
            0xcf0000,
            (sw - w) / 2,
            (sh - h) / 2,
            w,
            h,
            0,
            0,
            instance,
            std::ptr::null_mut(),
        )
    }
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let hwnd = create_window();
        if hwnd == 0 {
            dialog(0, "Cannot open the application window.", false);
            return;
        }
        let mut window = Window::new(hwnd);
        let dark = i32::from(!window.app.appearance.light);
        DwmSetWindowAttribute(hwnd, 20, &dark, 4);
        window.app.start(Job::Init);
        WINDOW.with(|v| *v.borrow_mut() = Some(window));
        ShowWindow(hwnd, 5);
        SetTimer(hwnd, 4, 1500, 0);
        let mut msg: Msg = std::mem::zeroed();
        loop {
            let animating = WINDOW.with(|v| {
                v.borrow()
                    .as_ref()
                    .is_some_and(|w| w.app.popup.as_ref().is_some_and(Popup::animated))
            });
            if animating && PeekMessageW(&mut msg, 0, 0, 0, 1) == 0 {
                if DwmFlush() != 0 {
                    std::thread::sleep(std::time::Duration::from_millis(6))
                }
                WINDOW.with(|v| {
                    if let Some(window) = v.borrow().as_ref() {
                        refresh(&window.app)
                    }
                });
                continue;
            }
            if !animating && GetMessageW(&mut msg, 0, 0, 0) <= 0 {
                break;
            }
            if msg.id == 18 {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        WINDOW.with(|v| *v.borrow_mut() = None);
    }
}
