//! Raw Input identifies the keyboard collection even when several keyboards
//! share the desktop. Only the live preview consumes these events.
use crate::{hid, keyboards::DEVICE, win::H};
use std::{mem::size_of, ptr::null_mut};

#[repr(C)]
struct Registration {
    page: u16,
    usage: u16,
    flags: u32,
    target: H,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Device {
    handle: H,
    kind: u32,
}
#[repr(C)]
#[derive(Default)]
struct Header {
    kind: u32,
    size: u32,
    device: H,
    param: usize,
}
#[repr(C)]
#[derive(Default)]
struct Key {
    header: Header,
    scan: u16,
    flags: u16,
    reserved: u16,
    vk: u16,
    message: u32,
    extra: u32,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterRawInputDevices(devices: *const Registration, count: u32, size: u32) -> i32;
    fn GetRawInputDeviceList(list: *mut Device, count: *mut u32, size: u32) -> u32;
    fn GetRawInputDeviceInfoW(device: H, info: u32, path: *mut u16, count: *mut u32) -> u32;
    fn GetRawInputData(input: H, command: u32, key: *mut Key, size: *mut u32, header: u32) -> u32;
}

pub fn supported(device: H) -> bool {
    const NAME: u32 = 0x20000007;
    let mut count = 0;
    unsafe {
        if GetRawInputDeviceInfoW(device, NAME, null_mut(), &mut count) != 0 || count == 0 {
            return false;
        }
        let mut path = vec![0; count as usize];
        if GetRawInputDeviceInfoW(device, NAME, path.as_mut_ptr(), &mut count) == u32::MAX {
            return false;
        }
        let path = path.split(|&v| v == 0).next().unwrap_or_default();
        DEVICE.matches_path(&String::from_utf16_lossy(path)) && hid::matches_keyboard(path)
    }
}

pub fn listen(window: H) -> Option<H> {
    // DEVNOTIFY + INPUTSINK keeps releases paired across focus changes.
    let registration = Registration {
        page: 1,
        usage: 6,
        flags: 0x2100,
        target: window,
    };
    unsafe {
        if RegisterRawInputDevices(&registration, 1, size_of::<Registration>() as u32) == 0 {
            return None;
        }
        let mut n = 0;
        let size = size_of::<Device>() as u32;
        if GetRawInputDeviceList(null_mut(), &mut n, size) != 0 {
            return None;
        }
        let mut devices = vec![Device::default(); n as usize];
        let count = GetRawInputDeviceList(devices.as_mut_ptr(), &mut n, size);
        let mut matches = devices
            .get(..count as usize)?
            .iter()
            .filter(|d| d.kind == 1 && supported(d.handle));
        let first = matches.next()?.handle;
        matches.next().is_none().then_some(first)
    }
}

// Set 1 positions on the ANSI board stay fixed when the active keyboard
// layout changes (e.g. QWERTZ). Leave extended/navigation keys to Windows.
fn preview_vk(scan: u16, flags: u16, vk: u16) -> usize {
    if flags & 6 != 0 {
        return vk as usize;
    }
    match scan {
        0x02..=0x0b => b"1234567890"[scan as usize - 2] as usize,
        0x0c => 189,
        0x0d => 187,
        0x10..=0x19 => b"QWERTYUIOP"[scan as usize - 0x10] as usize,
        0x1a => 219,
        0x1b => 221,
        0x1e..=0x26 => b"ASDFGHJKL"[scan as usize - 0x1e] as usize,
        0x27 => 186,
        0x28 => 222,
        0x29 => 192,
        0x2b => 220,
        0x2c..=0x32 => b"ZXCVBNM"[scan as usize - 0x2c] as usize,
        0x33 => 188,
        0x34 => 190,
        0x35 => 191,
        _ => vk as usize,
    }
}

pub fn read(input: H) -> Option<(H, usize, isize, bool)> {
    let mut key = Key::default();
    let mut size = size_of::<Key>() as u32;
    let bytes = unsafe {
        GetRawInputData(
            input,
            0x10000003,
            &mut key,
            &mut size,
            size_of::<Header>() as u32,
        )
    };
    if bytes != size_of::<Key>() as u32 || key.header.kind != 1 || key.vk == 255 {
        return None;
    }
    let flags = (key.scan as isize) << 16 | ((key.flags & 2) as isize) << 23;
    Some((
        key.header.device,
        preview_vk(key.scan, key.flags, key.vk),
        flags,
        key.flags & 1 == 0,
    ))
}

#[test]
fn preview_uses_physical_ansi_positions() {
    assert_eq!(preview_vk(0x15, 0, 90), 89);
    assert_eq!(preview_vk(0x33, 1, 0), 188);
    assert_eq!(preview_vk(0x35, 2, 111), 111);
}
