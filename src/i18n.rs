use std::{collections::HashMap, sync::{OnceLock, atomic::{AtomicUsize, Ordering}}};

static LANGUAGE: OnceLock<AtomicUsize> = OnceLock::new();
const INSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\DeltaUI";
const PREFERENCES_KEY: &str = r"Software\DeltaUI";
const HKCU: usize = 0x80000001u32 as i32 as isize as usize;
static CATALOG: OnceLock<HashMap<&'static str, [&'static str; 5]>> = OnceLock::new();

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: usize,
        subkey: *const u16,
        value: *const u16,
        flags: u32,
        value_type: *mut u32,
        data: *mut u16,
        size: *mut u32,
    ) -> i32;
    fn RegSetKeyValueW(
        key: usize, subkey: *const u16, value: *const u16,
        value_type: u32, data: *const u32, size: u32,
    ) -> i32;
}

fn language_index(id: u16) -> usize {
    match id {
        1045 => 1,
        1031 => 2,
        1036 => 3,
        1049 => 4,
        1034 | 3082 => 5,
        _ => 0,
    }
}

pub fn installed_language() -> usize {
    let path = crate::win::wide(INSTALL_KEY);
    let name = crate::win::wide("InstallerLanguage");
    let mut buffer = [0u16; 16];
    let mut size = std::mem::size_of_val(&buffer) as u32;
    let result = unsafe {
        RegGetValueW(
            HKCU,
            path.as_ptr(),
            name.as_ptr(),
            2, // RRF_RT_REG_SZ
            std::ptr::null_mut(),
            buffer.as_mut_ptr(),
            &mut size,
        )
    };
    if result != 0 {
        return 0;
    }
    let end = buffer.iter().position(|&value| value == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
        .parse()
        .map_or(0, language_index)
}

pub fn preference(key: &str) -> Option<u32> {
    let path = crate::win::wide(PREFERENCES_KEY);
    let name = crate::win::wide(key);
    let mut value = 0u32;
    let mut size = 4;
    let result = unsafe {
        RegGetValueW(HKCU, path.as_ptr(), name.as_ptr(), 16, std::ptr::null_mut(),
            (&mut value as *mut u32).cast(), &mut size)
    };
    (result == 0 && size == 4).then_some(value)
}

pub fn set_preference(key: &str, value: u32) -> crate::protocol::Res<()> {
    let path = crate::win::wide(PREFERENCES_KEY);
    let name = crate::win::wide(key);
    let result = unsafe { RegSetKeyValueW(HKCU, path.as_ptr(), name.as_ptr(), 4, &value, 4) };
    if result == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(result).to_string()) }
}

fn preferred_language() -> usize {
    let path = crate::win::wide(PREFERENCES_KEY);
    let name = crate::win::wide("Language");
    let mut value = 0u32;
    let mut size = 4;
    let result = unsafe {
        RegGetValueW(HKCU, path.as_ptr(), name.as_ptr(), 16, std::ptr::null_mut(),
            (&mut value as *mut u32).cast(), &mut size)
    };
    if result == 0 && (value as usize) < crate::settings::LANGUAGES.len() {
        value as usize
    } else {
        installed_language()
    }
}

pub fn current() -> usize {
    LANGUAGE.get_or_init(|| AtomicUsize::new(preferred_language())).load(Ordering::Relaxed)
}

pub fn set(index: usize) -> crate::protocol::Res<()> {
    if index >= crate::settings::LANGUAGES.len() {
        return Err("Invalid DeltaUI settings file.".into());
    }
    let path = crate::win::wide(PREFERENCES_KEY);
    let name = crate::win::wide("Language");
    let value = index as u32;
    let result = unsafe { RegSetKeyValueW(HKCU, path.as_ptr(), name.as_ptr(), 4, &value, 4) };
    if result != 0 {
        return Err(std::io::Error::from_raw_os_error(result).to_string());
    }
    LANGUAGE.get_or_init(|| AtomicUsize::new(index)).store(index, Ordering::Relaxed);
    Ok(())
}

fn catalog() -> &'static HashMap<&'static str, [&'static str; 5]> {
    CATALOG.get_or_init(|| {
        include_str!("translations.txt")
            .lines()
            .map(|line| {
                let [key, pl, de, fr, ru, es] = line.split('|').collect::<Vec<_>>().try_into()
                    .expect("Each translation must contain English and five translations");
                (key, [pl, de, fr, ru, es])
            })
            .collect()
    })
}

pub fn tr(text: &str) -> &str {
    let language = current();
    if language == 0 {
        return text;
    }
    catalog().get(text).map_or(text, |entry| entry[language - 1])
}

pub fn message(template: &str, values: &[&dyn std::fmt::Display]) -> String {
    let mut parts = tr(template).split("{}");
    let mut output = parts.next().unwrap_or_default().to_owned();
    for (value, part) in values.iter().zip(parts) {
        use std::fmt::Write;
        let _ = write!(output, "{value}{part}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installer_language_ids_select_complete_catalogs() {
        let translations = catalog();
        assert_eq!(translations.len(), include_str!("translations.txt").lines().count());
        for (id, expected) in [(1045, "Oświetlenie"), (1031, "Beleuchtung"), (1036, "Éclairage"), (1049, "Подсветка"), (1034, "Iluminación")] {
            assert_eq!(translations["Lighting"][language_index(id) - 1], expected);
        }
        assert_eq!(language_index(1033), 0);
        assert!(translations.values().flatten().all(|text| !text.is_empty()));
    }

    #[test]
    #[ignore = "Checks the language saved by the installer in the current Windows user account"]
    fn installed_language_is_used() {
        let expected = std::env::var("DELTA_EXPECT_LIGHTING").unwrap();
        assert_eq!(tr("Lighting"), expected);
    }
}
