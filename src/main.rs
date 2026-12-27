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
#[cfg(test)]
mod tests;
mod view;
mod win;
use draw::*;
use model::*;
use std::{cell::RefCell, ptr::null};
use win::*;

struct Window {
    app: App,
    base: Surface,
    overlay: Surface,
    preview_timer: bool,
    preview_dirty: bool,
}
impl Window {
    fn new(h: H) -> Self {
        Self {
            app: App::new(h),
            base: Surface::new(1, 1),
            overlay: Surface::new(1, 1),
            preview_timer: false,
            preview_dirty: false,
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
    fn paint(&mut self, dc: H, area: Rect, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let a = &mut self.app;
        if (self.base.w, self.base.h) != (w, h) {
            // Keep the old surfaces if an extreme resize or GDI allocation
            // failure prevents creating either new back buffer.
            let Some(base) = Surface::try_new(w, h) else {
                return;
            };
            let Some(overlay) = Surface::try_new(w, h) else {
                return;
            };
            self.base = base;
            self.overlay = overlay;
            a.dirty = true;
            a.popup = None;
            a.tip = None;
        }
        if a.dirty {
            a.render(&mut self.base);
        } else if self.preview_dirty {
            a.render_lighting_preview(&mut self.base);
        }
        self.preview_dirty = false;
        let mut source = self.base.dc;
        if let Some(p) = a.popup.as_mut() {
            let t = p.amount();
            p.settled = !p.closing && t >= 1.;
            if t <= 0. && p.closing {
                a.popup = None
            } else {
                // Copy only the invalidated pixels. The keyboard stays in the cached background.
                let d = &mut self.overlay;
                d.copy(
                    &self.base,
                    r(
                        area.left as f32,
                        area.top as f32,
                        (area.right - area.left) as f32,
                        (area.bottom - area.top) as f32,
                    ),
                );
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
                    d.frame(clip, 5. * a.s, 1.6 * a.s, 0x737373, 0x272727);
                    let row = bounds.h / p.rows as f32;
                    for j in 0..p.rows {
                        let i = p.top + j;
                        let y = bounds.y + row * j as f32;
                        let top = y.max(clip.y + 2.);
                        let end = (y + row).min(clip.bottom() - 2.);
                        if end <= top {
                            continue;
                        }
                        let line = r(bounds.x + 2., top, bounds.w - 4., end - top);
                        if p.hover == i || p.selected == i {
                            d.round(
                                line,
                                2. * a.s,
                                if p.hover == i { 0x8eafff } else { 0x45527e },
                            )
                        }
                        if line.h > row * 0.68 {
                            d.text(
                                r(line.x + 8. * a.s, line.y, line.w - 14. * a.s, line.h),
                                &p.items[i],
                                15.7 * a.s,
                                WHITE,
                                false,
                                true,
                            )
                        }
                    }
                    if p.items.len() > p.rows {
                        let step = bounds.h / p.items.len() as f32;
                        let start = (bounds.y + p.top as f32 * step).max(clip.y + 2.);
                        let end =
                            (bounds.y + (p.top + p.rows) as f32 * step).min(clip.bottom() - 2.);
                        if end > start {
                            d.round(r(bounds.right() - 6., start, 3., end - start), 1., 0xbababa)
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
                a.preview_minimized = w == 1;
                a.end_selection();
                a.popup = None;
                a.dirty = true
            }
            0x8001 => a.finish(),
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
        DwmSetWindowAttribute(hwnd, 20, &1, 4);
        let mut window = Window::new(hwnd);
        window.app.start(Job::Init);
        WINDOW.with(|v| *v.borrow_mut() = Some(window));
        ShowWindow(hwnd, 5);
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
