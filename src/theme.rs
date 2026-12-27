//! Local appearance preferences. Never stored in keyboard configuration.
use crate::draw::Color;

pub const MODES: [&str; 2] = ["Dark", "Light"];
pub const ACCENTS: [&str; 6] = ["Blue", "Rose", "Sage", "Lavender", "Peach", "Teal"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Appearance {
    pub light: bool,
    pub accent: usize,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub header: Color,
    pub side: Color,
    pub panel: Color,
    pub control: Color,
    pub hover: Color,
    pub button: Color,
    pub input: Color,
    pub border: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub accent_line: Color,
    pub status: Color,
    pub error: Color,
}

impl Appearance {
    pub fn from_dword(value: u32) -> Self {
        let accent = (value >> 1) as usize;
        if accent >= ACCENTS.len() {
            return Self::default();
        }
        Self { light: value & 1 != 0, accent }
    }
    pub fn dword(self) -> u32 {
        ((self.accent.min(ACCENTS.len() - 1) as u32) << 1) | u32::from(self.light)
    }
    pub fn palette(self) -> Palette {
        let i = self.accent.min(ACCENTS.len() - 1);
        // Light: soft pastel fills with darker borders and dark text.
        // Dark: deeper muted shades of the same hues with light text.
        let pastel = [0xbed5f4, 0xf3bfd2, 0xc3dfc7, 0xd9c8ef, 0xf4d3b3, 0xb9e1df];
        let strong = [0x42669d, 0x9b416b, 0x376b50, 0x7055a1, 0x9b5b28, 0x316f70];
        let muted = [0x465f97, 0x824263, 0x3e6c52, 0x625086, 0x82572f, 0x326b6c];
        if self.light {
            Palette {
                bg: 0xf0f2f6, header: 0xffffff, side: 0xe7ebf1, panel: 0xffffff,
                control: 0xe4e9f1, hover: 0xd5dfe9, button: 0xe1e6ed, input: 0xf9fafc,
                border: 0xb9c2ce, text: 0x242a34, dim: 0x5b6573, accent: pastel[i],
                accent_line: strong[i], status: 0x46556b, error: 0x9b302f,
            }
        } else {
            Palette {
                bg: 0x242424, header: 0x18191b, side: 0x141414, panel: 0x171717,
                control: 0x292a2c, hover: 0x3b3e45, button: 0x5d5d5e, input: 0x202124,
                border: 0x51545a, text: 0xf6f6f9, dim: 0xa2a5ab, accent: muted[i],
                accent_line: pastel[i], status: 0xbcc5de, error: 0xffb5aa,
            }
        }
    }
}
