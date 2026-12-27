//! Windows HID feature reports. The handle is never shared between operations.
use crate::keyboards::DEVICE;
use crate::protocol::{Report, Transport};
use std::{
    ffi::c_void,
    fs::OpenOptions,
    os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle},
    ptr::null,
};

type Handle = *mut c_void;

// HIDD_ATTRIBUTES: ULONG Size, USHORT VendorID, ProductID, VersionNumber.
#[repr(C)]
struct HidAttributes {
    size: u32,
    vendor_id: u16,
    product_id: u16,
    version_number: u16,
}
#[link(name = "hid")]
extern "system" {
    fn HidD_GetHidGuid(guid: *mut [u32; 4]);
    fn HidD_GetAttributes(h: Handle, attributes: *mut HidAttributes) -> u8;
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

fn interfaces() -> Result<Vec<u16>, String> {
        let mut guid = [0; 4];
        let mut n = 0;
        unsafe {
            HidD_GetHidGuid(&mut guid);
            if CM_Get_Device_Interface_List_SizeW(&mut n, &guid, null(), 0) != 0 || n == 0 || n > 1_048_576 {
                return Err("Cannot list Windows HID devices.".into());
            }
        }
        let mut paths = vec![0u16; n as usize];
        if unsafe { CM_Get_Device_Interface_ListW(&guid, null(), paths.as_mut_ptr(), n, 0) } != 0 {
            return Err("USB devices changed. Retry the read.".into());
        }
    Ok(paths)
}

impl Keyboard {
    /// A read-only presence hint. Matching the path does not authorize USB writes;
    /// a complete validated profile read is still required.
    pub fn present() -> Result<bool, String> {
        Ok(interfaces()?.split(|&v| v == 0)
            .any(|path| DEVICE.matches_path(&String::from_utf16_lossy(path))))
    }
    pub fn open() -> Result<Self, String> {
        let paths = interfaces()?;
        let mut found = None;
        for path in paths.split(|&v| v == 0) {
            if !DEVICE.matches_path(&String::from_utf16_lossy(path)) {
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
            let mut attributes = HidAttributes {
                size: std::mem::size_of::<HidAttributes>() as u32,
                vendor_id: 0,
                product_id: 0,
                version_number: 0,
            };
            // SAFETY: the live file handle and correctly sized C-layout buffer
            // remain valid during this synchronous call. The path is only a
            // prefilter; the opened device's attributes must also match.
            if unsafe { HidD_GetAttributes(h, &mut attributes) } == 0
                || !DEVICE.matches_ids(attributes.vendor_id, attributes.product_id)
            {
                continue;
            }
            let mut product = [0u16; 126];
            if unsafe { HidD_GetProductString(h, product.as_mut_ptr(), 252) } == 0 {
                continue;
            }
            if !DEVICE.matches_product(&String::from_utf16_lossy(&product)) {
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
                if result != 0x110000
                    || caps[0] != DEVICE.usage
                    || caps[1] != DEVICE.usage_page
                    || caps[4] != std::mem::size_of::<Report>() as u16
                {
                    continue;
                }
            }
            if found.is_some() {
                return Err(DEVICE.multiple_found.into());
            }
            found = Some(Self(file));
        }
        found.ok_or_else(|| DEVICE.not_found.into())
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
