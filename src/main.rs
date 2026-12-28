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
mod raw;
mod settings;
mod theme;
#[cfg(test)]
mod tests;
mod updates;
mod view;
mod win;
use draw::*;
use model::*;
use std::{cell::RefCell, ptr::null};
use win::*;
use std::time::Instant;

const FRAME_TIMER: usize = 2;
const RGB_TIMER: usize = 3;
const INSPECTOR_SECONDS: f32 = 0.140;

struct Window {
    app: App,
    base: Surface,
    overlay: Surface,
    view: Option<(usize, usize, usize)>,
    reveal: Option<Instant>,
    rgb_start: Instant,
    rgb_effect: usize,
    rgb_frame: bool,
    pointer: Option<(f32, f32)>,
}
impl Window {
    fn new(h: H) -> Self {
        Self {
            app: App::new(h),
            base: Surface::new(1, 1),
            overlay: Surface::new(1, 1),
            view: None,
            reveal: None,
            rgb_start: Instant::now(),
            rgb_effect: usize::MAX,
            rgb_frame: false,
            pointer: None,
        }
    }
    fn overflow_at(&self, pointer: Option<(f32, f32)>) -> Option<&OverflowText> {
        let (x, y) = pointer?;
        let labels = if let Some(p) = &self.app.popup {
            if !p.bounds.has(x, y) || p.closing {
                return None;
            }
            &self.overlay.overflow
        } else {
            &self.base.overflow
        };
        labels.iter().rev().find(|label| label.anchor.has(x, y))
    }

    fn rgb_running(&self) -> bool {
        let a = &self.app;
        a.rgb_animates() && a.popup.is_none() && a.tip.is_none()
            && a.drag.is_none() && a.selection_drag.is_none()
            && (a.board_bounds.w > 0. || a.mini_board.w > 0.)
    }

    fn paint(&mut self, dc: H, area: Rect, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let rgb_frame = std::mem::take(&mut self.rgb_frame) && self.rgb_running();
        let a = &mut self.app;
        if (self.base.w, self.base.h) != (w, h) {
            self.view = None;
            self.reveal = None;
            self.base = Surface::new(w, h);
            self.overlay = Surface::new(w, h);
            a.dirty = true;
            a.popup = None;
            a.tip = None;
        }
        self.overlay.overflow.clear();
        if a.dirty {
            let effect = a.profile.blocks[0][9] as usize;
            if self.rgb_effect != effect {
                self.rgb_start = Instant::now();
                self.rgb_effect = effect;
            }
            a.rgb_phase = Some(self.rgb_start.elapsed().as_secs_f32());
            let next = (a.page, a.tab, a.area);
            let changed = self.view.is_some_and(|last| last != next);
            self.view = Some(next);
            a.render(&mut self.base);
            if changed {
                self.reveal = Some(Instant::now());
            }
        } else if rgb_frame {
            a.rgb_phase = Some(self.rgb_start.elapsed().as_secs_f32());
            a.render_rgb_frame(&mut self.base);
        }
        if self.reveal.is_some() && a.popup.is_some() && a.window != 0 {
            // A selector can invalidate just the menu while a reveal is active.
            unsafe { InvalidateRect(a.window, &a.inspector.px(), 0); }
        }
        if a.reduced || a.popup.is_some() || a.drag.is_some() || a.selection_drag.is_some()
            || a.pending.is_some() || a.recording.is_some()
        {
            self.reveal = None;
        }
        let ui = self.base.ui;
        self.overlay.ui = ui;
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
                    d.frame(clip, CARD * a.s, 1., ui.control_edge, ui.panel);
                    let row = bounds.h / p.rows as f32;
                    for j in 0..p.rows {
                        let i = p.top + j;
                        let y = bounds.y + row * j as f32;
                        let top = y.max(clip.y + 2.);
                        let end = (y + row).min(clip.bottom() - 2.);
                        if end <= top {
                            continue;
                        }
                        let gap = UNIT * a.s;
                        let line = r(bounds.x + gap, top, bounds.w - 2. * gap, end - top);
                        if p.hover == i || p.selected == i {
                            d.round(
                                line,
                                CONTROL * a.s,
                                if p.hover == i { ui.accent } else { mix(ui.panel, ui.accent, 0.21) },
                            )
                        }
                        if line.h >= row - 4. {
                            d.text(
                                r(line.x + 8. * a.s, y, line.w - 14. * a.s, row),
                                &p.items[i],
                                15.7 * a.s,
                                if p.hover == i { ui.on_accent } else { ui.text },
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
                            d.round(r(bounds.right() - 6., start, 3., end - start), 1., ui.dim)
                        }
                    }
                }
                source = d.dc;
            }
        }
        // Animate a cached inspector only. Hit regions and USB status are final
        // from the first paint, even if an intermediate frame is skipped.
        if let Some(start) = self.reveal {
            let t = start.elapsed().as_secs_f32() / INSPECTOR_SECONDS;
            if t >= 1. {
                self.reveal = None;
            } else {
                let b = a.inspector.px();
                let (x, y) = (b.left, b.top);
                let (width, height) = (b.right - x, b.bottom - y);
                let alpha = (205. + 50. * settle(t)).round() as u32;
                self.overlay.copy(&self.base, r(area.left as f32, area.top as f32,
                    (area.right - area.left) as f32, (area.bottom - area.top) as f32));
                self.overlay.fill(a.inspector, ui.bg);
                if unsafe {
                    GdiAlphaBlend(self.overlay.dc, x, y, width, height, self.base.dc,
                        x, y, width, height, alpha << 16)
                } != 0 {
                    source = self.overlay.dc;
                }
            }
        }
        let scale = a.s;
        let show_label = self.app.drag.is_none() && self.app.selection_drag.is_none();
        if let Some(label) = show_label.then(|| self.overflow_at(self.pointer)).flatten().cloned() {
            if source == self.base.dc {
                self.overlay.copy(&self.base, r(
                    area.left as f32, area.top as f32,
                    (area.right - area.left) as f32, (area.bottom - area.top) as f32,
                ));
            }
            self.overlay.expanded_text(&label, scale);
            source = self.overlay.dc;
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
        let (x, y) = (l as i16 as f32, (l >> 16) as i16 as f32);
        if msg == 0x200 {
            let pointer = Some((x, y));
            let changed = window.overflow_at(window.pointer) != window.overflow_at(pointer);
            if window.pointer.is_none() {
                TrackMouseEvent(&mut MouseTracking {
                    size: std::mem::size_of::<MouseTracking>() as u32,
                    flags: 2, // TME_LEAVE
                    window: h,
                    timeout: 0,
                });
            }
            window.pointer = pointer;
            if changed {
                InvalidateRect(h, null(), 0);
            }
        }
        if matches!(msg, 0x8 | 0x201 | 0x20a | 0x100 | 0x104) && window.overflow_at(window.pointer).is_some() {
            window.pointer = None;
            InvalidateRect(h, null(), 0);
        }
        let a = &mut window.app;
        match msg {
            0xfe => { // WM_INPUT_DEVICE_CHANGE
                if w == 2 {
                    a.device_change(l, false);
                } else if w == 1 && a.device.is_none() && raw::supported(l) {
                    a.device_change(l, true);
                }
            }
            0xff => { // WM_INPUT, foreground packets require DefWindowProc cleanup
                if let Some((device, vk, flags, down)) = raw::read(l) {
                    a.preview_key(Some(device), vk, flags, down);
                    if a.dirty {
                        refresh(a);
                    }
                }
                drop(state);
                return DefWindowProcW(h, msg, w, l);
            }
            15 => {
                let mut paint: Paint = std::mem::zeroed();
                let dc = BeginPaint(h, &mut paint);
                let mut b = Rect::default();
                GetClientRect(h, &mut b);
                window.paint(dc, paint.area, b.right, b.bottom);
                EndPaint(h, &paint);
                // WM_TIMER has lower priority than input and posted worker results.
                if window.app.plug_motion.is_some() || window.reveal.is_some() || window.app.popup.as_ref().is_some_and(Popup::animated) {
                    SetTimer(h, FRAME_TIMER, 16, 0);
                }
                if window.rgb_running() && IsIconic(h) == 0 {
                    SetTimer(h, RGB_TIMER, 33, 0);
                }
                return 0;
            }
            0x113 if w == RGB_TIMER => {
                KillTimer(h, RGB_TIMER);
                if window.rgb_running() && IsIconic(h) == 0 {
                    window.rgb_frame = true;
                    for bounds in [window.app.board_bounds, window.app.mini_board] {
                        if bounds.w > 0. {
                            InvalidateRect(h, &bounds.px(), 0);
                        }
                    }
                }
                return 0;
            }
            0x113 if w == FRAME_TIMER => {
                KillTimer(h, FRAME_TIMER);
                if a.plug_motion.is_some() {
                    a.advance_plug();
                    refresh(a);
                    return 0;
                }
                if window.reveal.is_some() {
                    InvalidateRect(h, &a.inspector.px(), 0);
                } else if a.popup.as_ref().is_some_and(Popup::animated) {
                    refresh(a);
                }
                return 0;
            }
            0x1a => {
                a.reduced = App::reduced_motion();
                if let Some(p) = &mut a.popup {
                    p.reduced = a.reduced;
                }
                a.dirty = true;
            }
            5 => {
                a.hover = None;
                a.hover_rect = None;
                a.tip = None;
                a.end_selection();
                a.popup = None;
                a.dirty = true
            }
            0x8001 => a.finish(),
            updates::AVAILABLE_MESSAGE => {
                a.update_available = true;
                a.dirty = true;
            }
            7 => a.dirty = true,
            8 => a.lost_focus(),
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
                if a.popup.is_none() {
                    a.pressed = a.hit_at(x, y)
                        .filter(|hit| a.enabled_action(hit.act) && !matches!(hit.act, Act::Select(_)))
                        .map(|hit| (hit.act, hit.rect));
                }
                if w & 4 != 0 {
                    a.click_with_shift(x, y, true);
                } else {
                    a.click(x, y);
                }
                // A modal file picker or confirmation may have consumed the release.
                if GetKeyState(1) >= 0 {
                    a.pressed = None;
                }
                if a.pressed.is_some() || a.drag.is_some() || a.selection_drag.is_some() {
                    SetCapture(h);
                }
            }
            0x202 => {
                a.dirty |= a.pressed.take().is_some();
                if a.selection_drag.is_some() {
                    a.drag_to(x, y);
                }
                a.end_selection();
                a.drag = None;
                ReleaseCapture();
            }
            0x215 => {
                a.dirty |= a.pressed.take().is_some();
                a.end_selection();
                a.drag = None;
            }
            0x2a3 => { // WM_MOUSELEAVE
                window.pointer = None;
                KillTimer(h, 1);
                a.hover = None;
                a.hover_rect = None;
                a.tip = None;
                a.dirty = true;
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
                    let next = hit.as_ref().map(|hit| hit.act).filter(|&act| a.enabled_action(act));
                    SetCursor(LoadCursorW(0, if next.is_some() { 32649 } else { 32512 }));
                    let rect = hit.as_ref().map(|hit| hit.rect).filter(|_| next.is_some());
                    if next == a.hover && rect == a.hover_rect {
                        return 0;
                    }
                    a.hover = next;
                    a.hover_rect = rect;
                    a.tip = None;
                    KillTimer(h, 1);
                    if next.is_some() && hit.is_some_and(|v| !v.tip.is_empty()) {
                        SetTimer(h, 1, 420, 0);
                    }
                    a.dirty = true;
                }
            }
            0x113 if w == 1 => {
                KillTimer(h, 1);
                if a.popup.is_none() && a.drag.is_none() && a.selection_drag.is_none() {
                    a.tip = a
                        .hits
                        .iter()
                        .find(|hit| Some(hit.rect) == a.hover_rect && Some(hit.act) == a.hover && !hit.tip.is_empty())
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
        0
    })
}
const WINDOW_CLASS: &str = "DeltaUIRust";

struct Instance(H);

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0); }
    }
}

fn claim_instance(name: &str) -> std::io::Result<Option<Instance>> {
    let name = wide(name);
    unsafe {
        let handle = CreateMutexW(null(), 0, name.as_ptr());
        let error = GetLastError();
        if handle == 0 {
            return Err(std::io::Error::from_raw_os_error(error as i32));
        }
        let guard = Instance(handle);
        Ok((error != 183).then_some(guard)) // ERROR_ALREADY_EXISTS
    }
}

fn create_window() -> H {
    unsafe {
        let instance = GetModuleHandleW(null());
        let name = wide(WINDOW_CLASS);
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
        let _instance = match claim_instance(r"Local\DeltaUI.SingleInstance") {
            Ok(Some(guard)) => guard,
            Ok(None) => {
                let existing = FindWindowW(wide(WINDOW_CLASS).as_ptr(), null());
                if existing != 0 {
                    if IsIconic(existing) != 0 {
                        ShowWindowAsync(existing, 9); // SW_RESTORE
                    }
                    SetForegroundWindow(existing);
                }
                return;
            }
            Err(error) => {
                dialog(0, &error.to_string(), false);
                return;
            }
        };
        let hwnd = create_window();
        if hwnd == 0 {
            dialog(0, "Cannot open the application window.", false);
            return;
        }
        let mut window = Window::new(hwnd);
        window.app.device = raw::listen(hwnd);
        apply_titlebar_theme(hwnd, window.app.appearance);
        window.app.start(Job::Init);
        WINDOW.with(|v| *v.borrow_mut() = Some(window));
        ShowWindow(hwnd, 5);
        updates::check_on_startup(hwnd);
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        WINDOW.with(|v| *v.borrow_mut() = None);
    }
}
