//! Windows HID feature reports. The handle is never shared between operations.
use crate::protocol::{Report, Transport};
use std::{
    ffi::c_void,
    fs::OpenOptions,
    os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle},
    ptr::null,
};

type Handle = *mut c_void;
#[link(name = "hid")]
extern "system" {
    fn HidD_GetHidGuid(guid: *mut [u32; 4]);
    fn HidD_GetProductString(h: Handle, buffer: *mut u16, n: u32) -> u8;
    fn HidD_GetPreparsedData(h: Handle, data: *mut Handle) -> u8;
    fn HidD_FreePreparsedData(data: Handle) -> u8;
    fn HidP_GetCaps(data: Handle, caps: *mut [u16; 32]) -> i32;
    fn HidD_SetFeature(h: Handle, data: *const u8, n: u32) -> u8;
    fn HidD_GetFeature(h: Handle, data: *mut u8, n: u32) -> u8;
}
#[link(name = "cfgmgr32")]
extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(
        n: *mut u32,
        guid: *const [u32; 4],
        id: *const u16,
        flags: u32,
    ) -> u32;
    fn CM_Get_Device_Interface_ListW(
        guid: *const [u32; 4],
        id: *const u16,
        paths: *mut u16,
        n: u32,
        flags: u32,
    ) -> u32;
}
pub struct Keyboard(std::fs::File);

impl Keyboard {
    pub fn open() -> Result<Self, String> {
        let mut guid = [0; 4];
        let mut n = 0;
        unsafe {
            HidD_GetHidGuid(&mut guid);
            if CM_Get_Device_Interface_List_SizeW(&mut n, &guid, null(), 0) != 0 || n == 0 {
                return Err("Cannot list Windows HID devices.".into());
            }
        }
        let mut paths = vec![0u16; n as usize];
        if unsafe { CM_Get_Device_Interface_ListW(&guid, null(), paths.as_mut_ptr(), n, 0) } != 0 {
            return Err("USB devices changed. Retry the read.".into());
        }
        let mut found = None;
        for path in paths.split(|&v| v == 0) {
            if !String::from_utf16_lossy(path)
                .to_ascii_lowercase()
                .contains("vid_342d&pid_e40f")
            {
                continue;
            }
            let Ok(file) = OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(3)
                .open(std::ffi::OsString::from_wide(path))
            else {
                continue;
            };
            let h = file.as_raw_handle();
            let mut product = [0u16; 126];
            if unsafe { HidD_GetProductString(h, product.as_mut_ptr(), 252) } == 0 {
                continue;
            }
            let name = String::from_utf16_lossy(&product)
                .trim_end_matches('\0')
                .to_ascii_uppercase();
            if !name.starts_with("DPKB_DELTA_87") || !name.ends_with("ANSI") {
                continue;
            }
            let mut data = std::ptr::null_mut();
            let mut caps = [0; 32];
            unsafe {
                if HidD_GetPreparsedData(h, &mut data) == 0 {
                    continue;
                }
                let result = HidP_GetCaps(data, &mut caps);
                HidD_FreePreparsedData(data);
                if result != 0x110000 || caps[0] != 1 || caps[1] != 0xff01 || caps[4] != 256 {
                    continue;
                }
            }
            if found.is_some() {
                return Err("Connect only one Delta keyboard.".into());
            }
            found = Some(Self(file));
        }
        found.ok_or_else(|| "Connect the Delta 87 ANSI via USB, close Web Lab and retry.".into())
    }
}
impl Transport for Keyboard {
    fn send(&mut self, data: &Report) -> Result<(), String> {
        if unsafe { HidD_SetFeature(self.0.as_raw_handle(), data.as_ptr(), 256) } == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(())
    }
    fn receive(&mut self) -> Result<Report, String> {
        let mut data = [0; 256];
        data[0] = 7;
        if unsafe { HidD_GetFeature(self.0.as_raw_handle(), data.as_mut_ptr(), 256) } == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(data)
    }
}
