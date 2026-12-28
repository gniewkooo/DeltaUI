//! Small Win32 binding surface for the window, GDI back buffer and file picker.
use std::ffi::c_void;
pub type H = isize;
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
pub struct Paint {
    pub dc: H,
    pub erase: i32,
    pub area: Rect,
    restore: i32,
    inc: i32,
    reserved: [u8; 32],
}
#[repr(C)]
pub struct Class {
    pub style: u32,
    pub proc: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    pub ce: i32,
    pub we: i32,
    pub instance: H,
    pub icon: H,
    pub cursor: H,
    pub bg: H,
    pub menu: *const u16,
    pub name: *const u16,
}
#[repr(C)]
pub struct Msg {
    pub hwnd: H,
    pub id: u32,
    pub w: usize,
    pub l: isize,
    pub time: u32,
    pub x: i32,
    pub y: i32,
    pub private: u32,
}
#[repr(C)]
struct OpenFile {
    size: u32,
    owner: H,
    inst: H,
    filter: *const u16,
    custom: *mut u16,
    max_custom: u32,
    index: u32,
    file: *mut u16,
    max_file: u32,
    file_title: *mut u16,
    max_title: u32,
    dir: *const u16,
    title: *const u16,
    flags: u32,
    offset: u16,
    extension: u16,
    default_ext: *const u16,
    data: H,
    hook: H,
    template: H,
    reserved: H,
    reserved2: u32,
    ex: u32,
}
#[repr(C)]
struct ChooseColor {
    size: u32,
    window: H,
    instance: H,
    rgb: u32,
    custom: *mut u32,
    flags: u32,
    data: isize,
    hook: H,
    template: *const u16,
}

#[link(name = "comdlg32")]
extern "system" {
    fn ChooseColorW(dialog: *mut ChooseColor) -> i32;
    fn GetOpenFileNameW(ofn: *mut OpenFile) -> i32;
    fn GetSaveFileNameW(ofn: *mut OpenFile) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> H;
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(handle: H) -> i32;
    pub fn GetModuleHandleW(s: *const u16) -> H;
}
#[repr(C)]
pub struct MouseTracking {
    pub size: u32,
    pub flags: u32,
    pub window: H,
    pub timeout: u32,
}
#[link(name = "user32")]
extern "system" {
    pub fn SetWindowPos(hwnd: H, order: H, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn RedrawWindow(window: H, rect: *const Rect, region: H, flags: u32) -> i32;
    pub fn SetProcessDpiAwarenessContext(v: H) -> i32;
    pub fn RegisterClassW(c: *const Class) -> u16;
    pub fn CreateWindowExW(
        ex: u32,
        c: *const u16,
        t: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        m: H,
        instance: H,
        p: *mut c_void,
    ) -> H;
    pub fn IsIconic(h: H) -> i32;
    pub fn FindWindowW(class: *const u16, title: *const u16) -> H;
    pub fn SetForegroundWindow(window: H) -> i32;
    pub fn ShowWindowAsync(window: H, command: i32) -> i32;
    pub fn ShowWindow(h: H, cmd: i32) -> i32;
    pub fn DestroyWindow(h: H) -> i32;
    pub fn LoadCursorW(inst: H, id: usize) -> H;
    pub fn LoadIconW(inst: H, id: usize) -> H;
    pub fn SetCursor(cur: H) -> H;
    pub fn TrackMouseEvent(request: *mut MouseTracking) -> i32;
    pub fn PostQuitMessage(n: i32);
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn GetMessageW(msg: *mut Msg, w: H, a: u32, b: u32) -> i32;
    #[cfg(test)]
    pub fn PeekMessageW(msg: *mut Msg, w: H, a: u32, b: u32, remove: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn PostMessageW(h: H, msg: u32, w: usize, l: isize) -> i32;
    pub fn InvalidateRect(h: H, r: *const Rect, erase: i32) -> i32;
    pub fn BeginPaint(h: H, p: *mut Paint) -> H;
    pub fn EndPaint(h: H, p: *const Paint) -> i32;
    pub fn GetClientRect(h: H, r: *mut Rect) -> i32;
    pub fn GetSystemMetrics(n: i32) -> i32;
    pub fn MessageBoxW(h: H, text: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn SetCapture(h: H) -> H;
    pub fn ReleaseCapture() -> i32;
    pub fn SetTimer(h: H, id: usize, ms: u32, cb: H) -> usize;
    pub fn KillTimer(h: H, id: usize) -> i32;
    pub fn DrawTextW(dc: H, text: *const u16, n: i32, r: *mut Rect, flags: u32) -> i32;
    pub fn FillRect(dc: H, r: *const Rect, brush: H) -> i32;
    pub fn SystemParametersInfoW(action: u32, p: u32, data: *mut i32, flags: u32) -> i32;
}
#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(h: H, id: u32, data: *const i32, n: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(h: H) -> H;
    pub fn CreateDIBSection(
        dc: H,
        info: *const u32,
        usage: u32,
        bits: *mut *mut u32,
        section: H,
        offset: u32,
    ) -> H;
    pub fn SelectObject(dc: H, obj: H) -> H;
    pub fn DeleteObject(obj: H) -> i32;
    pub fn DeleteDC(dc: H) -> i32;
    // BLENDFUNCTION is four bytes passed by value (AC_SRC_OVER, 0, alpha, 0).
    pub fn GdiAlphaBlend(dc: H, x: i32, y: i32, w: i32, h: i32, src: H,
        sx: i32, sy: i32, sw: i32, sh: i32, blend: u32) -> i32;
    pub fn BitBlt(dc: H, x: i32, y: i32, w: i32, h: i32, src: H, sx: i32, sy: i32, rop: u32)
        -> i32;
    pub fn SetBkMode(dc: H, m: i32) -> i32;
    pub fn SetTextColor(dc: H, c: u32) -> u32;
    pub fn SetDCBrushColor(dc: H, c: u32) -> u32;
    pub fn GetStockObject(i: i32) -> H;
    pub fn CreateFontW(
        h: i32,
        w: i32,
        esc: i32,
        ori: i32,
        weight: i32,
        italic: u32,
        line: u32,
        strike: u32,
        charset: u32,
        out: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        name: *const u16,
    ) -> H;
    pub fn GdiFlush() -> i32;
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn dialog(window: H, msg: &str, question: bool) -> bool {
    unsafe {
        MessageBoxW(
            window,
            wide(crate::i18n::tr(msg)).as_ptr(),
            wide("DeltaUI").as_ptr(),
            if question { 0x124 } else { 0x40 },
        ) == 6
    }
}
pub fn choose_path(window: H, save: bool, p: u8) -> Option<std::path::PathBuf> {
    choose_file(window, save, &format!("DeltaUI-profile-{p}.delta"), "DeltaUI (*.delta)\0*.delta\0", "delta")
}

pub fn choose_ui_color(window: H, initial: u32) -> Option<u32> {
    let mut custom = [0xffffff; 16];
    let mut dialog = ChooseColor {
        size: std::mem::size_of::<ChooseColor>() as u32,
        window,
        instance: 0,
        rgb: initial.swap_bytes() >> 8,
        custom: custom.as_mut_ptr(),
        flags: 3, // CC_RGBINIT | CC_FULLOPEN
        data: 0,
        hook: 0,
        template: std::ptr::null(),
    };
    (unsafe { ChooseColorW(&mut dialog) } != 0).then(|| dialog.rgb.swap_bytes() >> 8)
}

pub fn apply_titlebar_theme(window: H, appearance: crate::theme::Appearance) {
    const IMMERSIVE_DARK_MODE: u32 = 20;
    const LEGACY_DARK_MODE: u32 = 19;
    const CAPTION_COLOR: u32 = 35;
    const TEXT_COLOR: u32 = 36;
    const FRAME_CHANGED: u32 = 0x0020;
    const KEEP_POSITION_SIZE_AND_ORDER: u32 = 0x0001 | 0x0002 | 0x0004 | 0x0010;
    const INVALIDATE_FRAME: u32 = 0x0001 | 0x0400;

    let dark = i32::from(!appearance.light);
    let palette = appearance.palette();
    let caption = (palette.panel.swap_bytes() >> 8) as i32;
    let text = (palette.text.swap_bytes() >> 8) as i32;

    unsafe {
        // Windows 10 uses the immersive mode flag. Windows 11 can additionally
        // take explicit caption and title colors from the current palette.
        if DwmSetWindowAttribute(window, IMMERSIVE_DARK_MODE, &dark, 4) < 0 {
            DwmSetWindowAttribute(window, LEGACY_DARK_MODE, &dark, 4);
        }
        DwmSetWindowAttribute(window, CAPTION_COLOR, &caption, 4);
        DwmSetWindowAttribute(window, TEXT_COLOR, &text, 4);
        SetWindowPos(window, 0, 0, 0, 0, 0, FRAME_CHANGED | KEEP_POSITION_SIZE_AND_ORDER);
        RedrawWindow(window, std::ptr::null(), 0, INVALIDATE_FRAME);
    }
}

pub fn choose_settings_path(window: H, save: bool) -> Option<std::path::PathBuf> {
    choose_file(window, save, "DeltaUI.deltaui-settings", "DeltaUI (*.deltaui-settings)\0*.deltaui-settings\0", "deltaui-settings")
}

fn choose_file(window: H, save: bool, filename: &str, filter: &str, extension: &str) -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let mut path = [0u16; 32768];
    if save {
        let name = wide(filename);
        path[..name.len()].copy_from_slice(&name)
    }
    let filter = wide(filter);
    let ext = wide(extension);
    let mut of: OpenFile = unsafe { std::mem::zeroed() };
    of.owner = window;
    of.size = std::mem::size_of::<OpenFile>() as u32;
    of.filter = filter.as_ptr();
    of.file = path.as_mut_ptr();
    of.max_file = path.len() as u32;
    of.default_ext = ext.as_ptr();
    of.index = 1;
    of.flags = 0x80000 | 0x800 | 8 | if save { 2 } else { 0x1000 };
    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut of)
        } else {
            GetOpenFileNameW(&mut of)
        }
    };
    if ok == 0 {
        return None;
    }
    Some(std::ffi::OsString::from_wide(&path[..path.iter().position(|v| *v == 0)?]).into())
}
