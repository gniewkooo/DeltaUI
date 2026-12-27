//! Extension template compiled with --features custom-keyboard.
//! This intentionally targets the real Delta until you supply a verified port.
//! See docs/ADDING_KEYBOARDS.md before changing the USB identity.
pub const DEVICE: crate::keyboards::Device = crate::keyboards::DELTA;

// For your own layout, replace this re-export with your own CODES, KEYS and
// LABELS constants, using src/keyboards/delta_layout.rs as the template.
pub use crate::keyboards::delta_layout::{CODES, KEYS, LABELS};
