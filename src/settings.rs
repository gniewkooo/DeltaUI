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
