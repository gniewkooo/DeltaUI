//! Compile-time keyboard selection. See docs/ADDING_KEYBOARDS.md.
pub mod delta_layout;

pub struct Device {
    pub vendor_id: u16,
    pub product_id: u16,
    pub product_prefix: &'static str,
    pub product_suffix: &'static str,
    pub usage: u16,
    pub usage_page: u16,
    pub not_found: &'static str,
    pub multiple_found: &'static str,
}

impl Device {
    pub fn matches_ids(&self, vendor_id: u16, product_id: u16) -> bool {
        self.vendor_id == vendor_id && self.product_id == product_id
    }

    pub fn matches_path(&self, path: &str) -> bool {
        path.to_ascii_lowercase().contains(&format!(
            "vid_{:04x}&pid_{:04x}",
            self.vendor_id, self.product_id
        ))
    }

    pub fn matches_product(&self, product: &str) -> bool {
        let name = product.trim_end_matches('\0').to_ascii_uppercase();
        name.starts_with(&self.product_prefix.to_ascii_uppercase())
            && name.ends_with(&self.product_suffix.to_ascii_uppercase())
    }
}

pub const DELTA: Device = Device {
    vendor_id: 0x342d,
    product_id: 0xe40f,
    product_prefix: "DPKB_DELTA_87",
    product_suffix: "ANSI",
    usage: 1,
    usage_page: 0xff01,
    not_found: "Connect a supported keyboard via USB, close other keyboard configuration apps, and retry.",
    multiple_found: "Connect only one supported keyboard.",
};

#[cfg(feature = "custom-keyboard")]
#[path = "../../examples/custom_keyboard.rs"]
mod custom;

#[cfg(feature = "custom-keyboard")]
pub use custom::{CODES, DEVICE, KEYS, LABELS};
#[cfg(not(feature = "custom-keyboard"))]
pub use delta_layout::{CODES, KEYS, LABELS};
#[cfg(not(feature = "custom-keyboard"))]
pub const DEVICE: Device = DELTA;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_requires_usb_identity_and_product_variant() {
        assert!(DELTA.matches_ids(0x342d, 0xe40f));
        assert!(!DELTA.matches_ids(0x342d, 0xe410));
        assert!(!DELTA.matches_ids(0x0000, 0xe40f));
        assert!(DELTA.matches_path(r"\\?\hid#VID_342D&PID_E40F&mi_01"));
        assert!(!DELTA.matches_path(r"\\?\hid#vid_342d&pid_e410"));
        assert!(DELTA.matches_product("DPKB_DELTA_87_TEST_ANSI\0\0"));
        assert!(!DELTA.matches_product("DPKB_DELTA_87_TEST_ISO"));
        assert!(!DELTA.matches_product("OTHER_ANSI"));
    }

    #[test]
    fn selected_layout_has_valid_unique_slots() {
        assert_eq!(CODES.len(), 96);
        assert_eq!(LABELS.len(), 96);
        let mut seen = [false; 96];
        for key in KEYS {
            assert!(key.id < 96);
            assert!(!seen[key.id], "Duplicate matrix slot {}", key.id);
            seen[key.id] = true;
            assert!(key.x.is_finite() && key.x >= 0.);
            assert!(key.y.is_finite() && key.y >= 0.);
            assert!(key.w.is_finite() && key.w > 0.);
            assert!(!LABELS[key.id].is_empty());
        }
    }
}
