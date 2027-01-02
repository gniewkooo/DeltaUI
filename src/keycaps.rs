//! Physical inventory is independent of RGB profiles, bindings and USB reports.
use crate::{matrix::KEYS, settings};

pub const SUPPORTED: bool = !cfg!(feature = "custom-keyboard");
pub const GREY: u32 = 0x939399;
pub const ESC_INSERT: u32 = 0xfff8f6;
pub const WHITE: u32 = 0xc8cdd2;
const PREFERENCE: &str = "Keycaps.DPKB_DELTA_87.ANSI.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Escape,
    LeftShift,
    Enter,
    Windows,
    Space,
}
use Position::*;

pub struct Mount {
    pub position: Position,
    pub key: usize,
    pub quarters: u8,
    pub label: &'static str,
}

pub const MOUNTS: [Mount; 5] = [
    Mount {
        position: Escape,
        key: 0,
        quarters: 4,
        label: "Esc",
    },
    Mount {
        position: LeftShift,
        key: 5,
        quarters: 9,
        label: "Left Shift",
    },
    Mount {
        position: Enter,
        key: 75,
        quarters: 9,
        label: "Enter",
    },
    Mount {
        position: Windows,
        key: 17,
        quarters: 5,
        label: "Windows",
    },
    Mount {
        position: Space,
        key: 29,
        quarters: 25,
        label: "Space",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Text(&'static str),
    Logo,
    Chevrons,
    Slit,
    PrintedSpace,
    PrintedStart,
}
pub struct Spec {
    pub name: &'static str,
    pub position: Position,
    pub quarters: u8,
    pub plastic: u32,
    pub light: Light,
}

// Nonzero IDs stay stable even if the tray is reordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cap {
    WhiteEsc = 1,
    RedEsc = 2,
    WhiteShift = 3,
    WhiteEnter = 5,
    Win = 7,
    CustomStart = 8,
    PrintedSpacebar = 9,
    LitSpacebar = 10,
}
use Cap::*;
pub const ALL: [Cap; 8] = [
    WhiteEsc,
    RedEsc,
    WhiteShift,
    WhiteEnter,
    Win,
    CustomStart,
    PrintedSpacebar,
    LitSpacebar,
];

impl Cap {
    pub fn spec(self) -> Spec {
        use Light::*;
        let (name, position, quarters, plastic, light) = match self {
            WhiteEsc => ("White Escape", Escape, 4, WHITE, Text("Esc")),
            RedEsc => ("Red Escape", Escape, 4, 0xf36b4e, Chevrons),
            WhiteShift => ("White Shift", LeftShift, 9, WHITE, Text("Shift")),
            WhiteEnter => ("White Enter", Enter, 9, WHITE, Text("Enter")),
            Win => ("Windows", Windows, 5, WHITE, Logo),
            CustomStart => ("START", LeftShift, 9, WHITE, PrintedStart),
            PrintedSpacebar => ("Printed spacebar", Space, 25, GREY, PrintedSpace),
            LitSpacebar => ("Shine-through spacebar", Space, 25, GREY, Slit),
        };
        Spec {
            name,
            position,
            quarters,
            plastic,
            light,
        }
    }
    pub fn index(self) -> usize {
        ALL.iter().position(|&cap| cap == self).unwrap()
    }
    pub fn fits(self, slot: usize) -> bool {
        let Some(m) = MOUNTS.get(slot) else {
            return false;
        };
        let spec = self.spec();
        SUPPORTED
            && (spec.position == m.position || self == CustomStart && m.position == Enter)
            && spec.quarters == m.quarters
            && KEYS
                .iter()
                .any(|k| k.id == m.key && k.w * 4. == m.quarters as f32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout([Option<Cap>; MOUNTS.len()]);
impl Default for Layout {
    fn default() -> Self {
        Self([WhiteEsc, WhiteShift, WhiteEnter, Win, PrintedSpacebar].map(Some))
    }
}
impl Layout {
    pub fn at(self, slot: usize) -> Option<Cap> {
        self.0[slot]
    }
    pub fn available(self, c: Cap) -> bool {
        !self.0.contains(&Some(c))
    }
    pub fn tray(self) -> impl Iterator<Item = Cap> {
        ALL.into_iter().filter(move |&c| self.available(c))
    }
    pub fn encode(self) -> Option<u32> {
        let mut value = 0;
        for (i, c) in self.0.into_iter().enumerate() {
            let cap = c?;
            if !cap.fits(i) || self.0[..i].contains(&Some(cap)) {
                return None;
            }
            value |= (cap as u32) << (4 * i);
        }
        Some(value)
    }
    pub fn decode(mut value: u32) -> Option<Self> {
        // Migrate discontinued caps only in their original registry slots.
        for (slot, old, cap) in [(1, 4, WhiteShift), (2, 6, WhiteEnter), (3, 8, Win)] {
            let shift = 4 * slot;
            if value >> shift & 15 == old {
                value = (value & !(15 << shift)) | ((cap as u32) << shift);
            }
        }
        let layout = Self(std::array::from_fn(|i| {
            ALL.into_iter()
                .find(|&c| c as u32 == (value >> (4 * i)) & 15)
        }));
        (layout.encode() == Some(value)).then_some(layout)
    }
    pub fn load() -> Self {
        if !SUPPORTED {
            return Self::default();
        }
        settings::preference(PREFERENCE)
            .and_then(Self::decode)
            .unwrap_or_default()
    }
    pub fn save(self) -> bool {
        self.encode()
            .is_some_and(|v| settings::set_preference(PREFERENCE, v).is_ok())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub cap: Cap,
    pub slot: usize,
    pub install: bool,
}
#[derive(Default)]
pub struct Session {
    pub layout: Layout,
    undo: Vec<Move>,
    redo: Vec<Move>,
}
impl Session {
    fn apply(&mut self, m: Move) -> bool {
        if !m.cap.fits(m.slot) {
            return false;
        }
        let current = self.layout.at(m.slot);
        if m.install {
            if current.is_some() || !self.layout.available(m.cap) {
                return false;
            }
        } else if current != Some(m.cap) {
            return false;
        }
        self.layout.0[m.slot] = m.install.then_some(m.cap);
        true
    }
    pub fn transfer(&mut self, m: Move) -> bool {
        if !self.apply(m) {
            return false;
        }
        self.undo.push(m);
        self.redo.clear();
        true
    }
    pub fn next(&self, redo: bool) -> Option<Move> {
        if redo {
            self.redo.last().copied()
        } else {
            self.undo.last().map(|m| Move {
                install: !m.install,
                ..*m
            })
        }
    }
    pub fn history(&mut self, redo: bool) -> Option<Move> {
        let m = self.next(redo)?;
        if !self.apply(m) {
            return None;
        }
        if redo {
            self.undo.push(self.redo.pop()?)
        } else {
            self.redo.push(self.undo.pop()?)
        }
        Some(m)
    }
}

#[cfg(all(test, not(feature = "custom-keyboard")))]
mod tests {
    use super::*;
    #[test]
    fn fit_is_physical_and_profile_independent() {
        let mut s = Session::default();
        assert_eq!(ALL.map(|cap| cap as u8), [1, 2, 3, 5, 7, 8, 9, 10]);
        for (index, cap) in ALL.into_iter().enumerate() {
            assert_eq!(cap.index(), index);
            for (slot, mount) in MOUNTS.iter().enumerate() {
                let expected = if cap == CustomStart {
                    matches!(mount.position, LeftShift | Enter)
                } else {
                    mount.position == cap.spec().position
                };
                assert_eq!(cap.fits(slot), expected);
                assert!(!s.transfer(Move {
                    cap,
                    slot,
                    install: true
                }));
            }
        }
        let stock = s.layout;
        for i in 0..MOUNTS.len() {
            let cap = s.layout.at(i).unwrap();
            assert!(s.transfer(Move {
                cap,
                slot: i,
                install: false
            }));
            assert!(!s.transfer(Move {
                cap,
                slot: i,
                install: false
            }));
            assert_eq!(s.layout.encode(), None);
            assert_eq!(s.layout.tray().count(), 4);
            let other = s
                .layout
                .tray()
                .find(|&c| c != cap && c.fits(i))
                .unwrap_or(cap);
            assert!(s.transfer(Move {
                cap: other,
                slot: i,
                install: true
            }));
            assert_eq!(Layout::decode(s.layout.encode().unwrap()), Some(s.layout));
        }
        for _ in 0..10 {
            assert!(s.history(false).is_some())
        }
        assert_eq!(s.layout, stock);
        s.history(true);
        assert!(s.transfer(Move {
            cap: WhiteEsc,
            slot: 0,
            install: true
        }));
        assert_eq!(s.history(true), None);
        assert_eq!(s.layout, stock);
    }
    #[test]
    fn discontinued_caps_migrate_in_their_original_slots() {
        for (old, current) in [
            (0xA_8_6_4_2, 0xA_7_5_3_2),
            (0xA_8_6_8_2, 0xA_7_5_8_2),
            (0xA_8_8_4_2, 0xA_7_8_3_2),
        ] {
            assert_eq!(Layout::decode(old).and_then(Layout::encode), Some(current));
        }
    }

    #[test]
    fn start_is_unique() {
        let v = Layout::default().encode().unwrap();
        assert!(Layout::decode((v & !0xff0) | 0x880).is_none());
        for slot in [1, 2] {
            let mut layout = Layout::default();
            layout.0[slot] = Some(CustomStart);
            assert_eq!(Layout::decode(layout.encode().unwrap()), Some(layout));
            assert!(!layout.available(CustomStart));
        }
    }
    #[test]
    fn invalid_registry_values_are_rejected() {
        let v = Layout::default().encode().unwrap();
        for bad in [
            0,
            u32::MAX,
            v | 0xf0000000,
            v & !15,
            v & !15 | 3,
            v & !15 | 15,
            (v & !0xff0) | 0x460,
        ] {
            assert!(Layout::decode(bad).is_none());
        }
    }
}
