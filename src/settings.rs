use std::{fs::File, io::Read, path::Path};

use crate::protocol::Res;

const HEADER: &[u8] = b"DeltaUI-settings-v1\n";

pub const LANGUAGES: [&str; 6] = ["English", "Polski", "Deutsch", "Français", "Русский", "Español"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub language: usize,
    pub rate: u8,
    pub debounce: u8,
}

impl Settings {
    pub fn defaults(language: usize) -> Self {
        Self { language, rate: 4, debounce: 0 }
    }

    pub fn export(self) -> Vec<u8> {
        let mut data = HEADER.to_vec();
        data.extend([self.language as u8, self.rate, self.debounce]);
        data
    }

    pub fn import(data: &[u8]) -> Res<Self> {
        if let Some([language, rate, debounce]) = data.strip_prefix(HEADER) {
            if (*language as usize) < LANGUAGES.len() && (1..=4).contains(rate) && *debounce < 4 {
                return Ok(Self { language: *language as usize, rate: *rate, debounce: *debounce });
            }
        }
        Err("Invalid DeltaUI settings file.".into())
    }
}

const PREFERENCES_KEY: &str = r"Software\DeltaUI";
const HKCU: usize = 0x80000001u32 as i32 as isize as usize;

#[link(name = "advapi32")]
extern "system" {
    pub(crate) fn RegGetValueW(key: usize, subkey: *const u16, value: *const u16, flags: u32,
        value_type: *mut u32, data: *mut std::ffi::c_void, size: *mut u32) -> i32;
    fn RegSetKeyValueW(key: usize, subkey: *const u16, value: *const u16,
        value_type: u32, data: *const u32, size: u32) -> i32;
}

pub fn preference(name: &str) -> Option<u32> {
    let path = crate::win::wide(PREFERENCES_KEY);
    let name = crate::win::wide(name);
    let mut value = 0;
    let mut size = 4;
    let result = unsafe {
        RegGetValueW(HKCU, path.as_ptr(), name.as_ptr(), 16, std::ptr::null_mut(),
            (&mut value as *mut u32).cast(), &mut size)
    };
    (result == 0).then_some(value)
}

pub fn set_preference(name: &str, value: u32) -> Res<()> {
    let path = crate::win::wide(PREFERENCES_KEY);
    let name = crate::win::wide(name);
    let result = unsafe { RegSetKeyValueW(HKCU, path.as_ptr(), name.as_ptr(), 4, &value, 4) };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::from_raw_os_error(result).to_string())
    }
}

pub const LIGHTING_PAGE: usize = 2;
pub const SETTINGS_PAGE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Navigation {
    pub order: [usize; 5],
    hidden: u32,
}

impl Default for Navigation {
    fn default() -> Self {
        Self { order: [LIGHTING_PAGE, 1, 3, 4, SETTINGS_PAGE], hidden: 0 }
    }
}

impl Navigation {
    fn decode(value: u32) -> Option<Self> {
        let order = std::array::from_fn(|index| (value >> (index * 3) & 7) as usize);
        let mut seen = 0;
        for page in order {
            if !(1..=5).contains(&page) || seen & (1 << page) != 0 {
                return None;
            }
            seen |= 1 << page;
        }
        let hidden = value >> 15;
        if hidden & !0b011110 != 0 {
            return None;
        }
        Some(Self { order, hidden })
    }

    fn encode(self) -> u32 {
        self.order.iter().enumerate().fold(self.hidden << 15, |value, (index, &page)| {
            value | (page as u32) << (index * 3)
        })
    }

    pub fn load() -> Self {
        preference("Navigation").and_then(Self::decode).unwrap_or_default()
    }

    pub fn save(self) -> Res<()> {
        set_preference("Navigation", self.encode())
    }

    pub fn visible(self, page: usize) -> bool {
        (1..=5).contains(&page) && self.hidden & (1 << page) == 0
    }

    pub fn pages(self) -> impl Iterator<Item = usize> {
        self.order.into_iter().filter(move |&page| self.visible(page))
    }

    pub fn startup(self) -> usize {
        if self.visible(LIGHTING_PAGE) {
            LIGHTING_PAGE
        } else {
            self.pages().find(|&page| page != SETTINGS_PAGE).unwrap_or(SETTINGS_PAGE)
        }
    }

    pub fn toggle(&mut self, page: usize) {
        if (1..SETTINGS_PAGE).contains(&page) {
            self.hidden ^= 1 << page;
        }
    }

    pub fn neighbor(self, page: usize, down: bool) -> Option<(usize, usize)> {
        let index = self.order.iter().position(|&item| item == page)?;
        let neighbor = if down { index.checked_add(1) } else { index.checked_sub(1) }?;
        (neighbor < self.order.len()).then_some((index, neighbor))
    }

    pub fn move_page(&mut self, page: usize, down: bool) {
        if let Some((from, to)) = self.neighbor(page, down) {
            self.order.swap(from, to);
        }
    }
}

pub fn regular_path(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    path.components().all(|component| match component {
        Component::Prefix(prefix) => !matches!(prefix.kind(), Prefix::DeviceNS(_) | Prefix::Verbatim(_)),
        Component::Normal(name) => !name.to_string_lossy().contains(':'),
        _ => true,
    })
}

pub fn read_bounded(path: &Path, max: usize) -> Res<Vec<u8>> {
    if !regular_path(path) || !std::fs::metadata(path).map_err(|error| error.to_string())?.is_file() {
        return Err("Select a regular file.".into());
    }
    let file = File::open(path).map_err(|error| error.to_string())?;
    if !file.metadata().map_err(|error| error.to_string())?.is_file() {
        return Err("Select a regular file.".into());
    }
    let mut data = Vec::new();
    file.take(max as u64 + 1).read_to_end(&mut data).map_err(|error| error.to_string())?;
    if data.len() > max {
        return Err("The selected file is too large.".into());
    }
    Ok(data)
}

pub fn import(path: &Path) -> Res<Settings> {
    Settings::import(&read_bounded(path, HEADER.len() + 3)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_roundtrips_and_rejects_invalid_saved_orders() {
        let mut navigation = Navigation::default();
        assert_eq!(navigation.startup(), LIGHTING_PAGE);
        navigation.move_page(4, false);
        navigation.toggle(LIGHTING_PAGE);
        navigation.toggle(SETTINGS_PAGE);
        assert!(navigation.visible(SETTINGS_PAGE));
        assert_eq!(navigation.pages().collect::<Vec<_>>(), [1, 4, 3, 5]);
        assert_eq!(navigation.startup(), 1);
        assert_eq!(Navigation::decode(navigation.encode()), Some(navigation));
        assert_eq!(Navigation::decode(0), None);
        assert_eq!(Navigation::decode(navigation.encode() | (1 << (15 + SETTINGS_PAGE))), None);
        for page in [1, 3, 4] {
            navigation.toggle(page);
        }
        assert_eq!(navigation.startup(), SETTINGS_PAGE);
    }

    #[test]
    fn settings_import_accepts_only_the_three_supported_values() {
        let settings = Settings { language: 5, rate: 3, debounce: 2 };
        let data = settings.export();
        assert_eq!(Settings::import(&data).unwrap(), settings);
        assert!(Settings::import(b"powershell.exe").is_err());
        assert!(Settings::import(&data[..data.len() - 1]).is_err());
        assert!(Settings::import(&[data.as_slice(), b"extra"].concat()).is_err());
        for index in HEADER.len()..data.len() {
            let mut bad = data.clone();
            bad[index] = 255;
            assert!(Settings::import(&bad).is_err());
        }
    }
}
