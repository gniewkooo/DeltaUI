use crate::{
    draw::{mix, Color},
    protocol::Res,
    settings::{preference, set_preference},
};

pub const PRESETS: [(&str, Color); 6] = [
    ("Classic blue", 0x3956cc),
    ("Lavender", 0xc6b6f2),
    ("Mint", 0xa6deca),
    ("Pastel pink", 0xefb7ce),
    ("Sky blue", 0xa9d2f3),
    ("Peach", 0xf6c5a5),
];
pub const CUSTOM: usize = PRESETS.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    pub light: bool,
    pub preset: usize,
    pub custom: Color,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            light: false,
            preset: 0,
            custom: PRESETS[1].1,
        }
    }
}

impl Appearance {
    fn decode(value: u32) -> Option<Self> {
        let preset = (value >> 24 & 7) as usize;
        (value >> 28 == 0 && preset <= CUSTOM).then_some(Self {
            light: value & (1 << 27) != 0,
            preset,
            custom: value & 0xffffff,
        })
    }

    fn encode(self) -> u32 {
        self.custom | (self.preset as u32) << 24 | u32::from(self.light) << 27
    }

    pub fn load() -> Self {
        preference("Appearance").and_then(Self::decode).unwrap_or_default()
    }

    pub fn save(self) -> Res<()> {
        set_preference("Appearance", self.encode())
    }

    pub fn accent(self) -> Color {
        PRESETS.get(self.preset).map_or(self.custom, |&(_, color)| color)
    }

    pub fn palette(self) -> Palette {
        let accent = self.accent();
        let tint = |neutral, amount| {
            if self.preset == 0 { neutral } else { mix(neutral, accent, amount) }
        };
        let adaptive = |light, dark| if self.light { light } else { dark };
        let rail = tint(adaptive(0xe9edf4, 0x141519), 0.13);
        let panel = tint(adaptive(0xfafcff, 0x191a1f), 0.08);
        let text = adaptive(0x171d29, 0xf6f6f9);
        let focus = if self.preset == 0 && !self.light {
            0x96caff
        } else {
            // Derive a visible focus ring even when the chosen color is white or black.
            (0..=16).map(|step| mix(accent, text, step as f32 / 16.))
                .find(|&color| contrast(color, rail).min(contrast(color, panel)) >= 4.5)
                .unwrap_or(text)
        };
        Palette {
            light: self.light,
            bg: tint(adaptive(0xf1f4f9, 0x202126), 0.11),
            rail,
            panel,
            field: tint(adaptive(0xffffff, 0x101115), 0.04),
            edge: tint(adaptive(0xc5cbd6, 0x3c3e46), 0.16),
            control_edge: adaptive(0x747c8a, 0x696d79),
            button: tint(adaptive(0xdce3ee, 0x41444e), 0.19),
            subtle: tint(adaptive(0xe6ebf4, 0x292a2c), 0.15),
            hover: tint(adaptive(0xcdd7e8, 0x3b3e45), 0.25),
            text,
            dim: adaptive(0x3f4858, 0xc1c5d0),
            accent,
            on_accent: if contrast(accent, 0xffffff) >= contrast(accent, 0x000000) {
                0xffffff
            } else {
                0x000000
            },
            focus,
            error: adaptive(0x992d21, 0xffb5aa),
            warning: adaptive(0x754408, 0xffd18c),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub light: bool,
    pub bg: Color,
    pub rail: Color,
    pub panel: Color,
    pub field: Color,
    pub edge: Color,
    pub control_edge: Color,
    pub button: Color,
    pub subtle: Color,
    pub hover: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub focus: Color,
    pub error: Color,
    pub warning: Color,
}

fn contrast(a: Color, b: Color) -> f32 {
    fn luminance(color: Color) -> f32 {
        let linear = |shift: u32| {
            let channel = ((color >> shift) & 255) as f32 / 255.;
            if channel <= 0.04045 { channel / 12.92 } else { ((channel + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_roundtrips_and_keeps_accent_text_readable() {
        for light in [false, true] {
            for preset in 0..=CUSTOM {
                for custom in [0x000000, 0x858585, 0xffffff] {
                    let appearance = Appearance { light, preset, custom };
                    assert_eq!(Appearance::decode(appearance.encode()), Some(appearance));
                    let ui = appearance.palette();
                    assert!(contrast(ui.accent, ui.on_accent) >= 4.5);
                    assert!(contrast(ui.focus, ui.rail) >= 4.5);
                    assert!(contrast(ui.text, ui.panel) >= 4.5);
                    assert!(contrast(ui.dim, ui.subtle) >= 4.5, "{appearance:?}");
                }
            }
        }
        assert_eq!(Appearance::decode(u32::MAX), None);
    }
}
