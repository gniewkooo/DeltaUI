use crate::draw::Color;

// RGB bytes sent to the Delta and their approximate appearance on its LEDs.
// Calibrated visually against the user's photo of hardware profile 2, Cust5.
const CALIBRATION: [(Color, Color); 10] = [
    (0xff0000, 0xff3861),
    (0xff1e00, 0xff9463),
    (0xff8700, 0xffdf59),
    (0x000fff, 0x209be9),
    (0x00ff00, 0x37ed69),
    (0x7d00ff, 0xa48aff),
    (0x0096ff, 0x37d5ff),
    (0xff0064, 0xff60d0),
    (0x00dcd2, 0x38e5db),
    (0xffffff, 0xe6f5ff),
];

pub fn preview_rgb(rgb_out: Color) -> Color {
    if rgb_out == 0 {
        return 0;
    }
    // Interpolate close to a measured color without changing unrelated colors.
    let channels = |c: Color| [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32];
    let raw = channels(rgb_out);
    let mut correction = [0.; 3];
    let mut weights = 0.;
    for (out, keyboard) in CALIBRATION {
        if out == rgb_out {
            return keyboard;
        }
        let a = channels(out);
        let b = channels(keyboard);
        let distance = ((raw[0] - a[0]).powi(2) + (raw[1] - a[1]).powi(2)
            + (raw[2] - a[2]).powi(2)).sqrt();
        let weight = ((1. - distance / 80.).max(0.) / distance).powi(2);
        weights += weight;
        for i in 0..3 {
            correction[i] += (b[i] - a[i]) * weight;
        }
    }
    let result = std::array::from_fn::<_, 3, _>(|i| {
        (raw[i] + correction[i] / weights.max(0.0004)).round().clamp(0., 255.) as u8
    });
    u32::from_be_bytes([0, result[0], result[1], result[2]])
}

// Desktop preview of each firmware effect. It never writes to the device.
pub fn effect_sample(
    effect: usize, x: f32, y: f32, key: usize, time: f32, age: Option<f32>,
) -> (f32, f32) {
    use std::f32::consts::TAU;
    let wave = |phase: f32| 0.5 + 0.5 * (phase * TAU).cos();
    let radius = (x - 0.5).hypot(y - 0.42);
    let angle = (y - 0.42).atan2(x - 0.5) / TAU;
    let noise = |step: f32| {
        let seed = (step as u32)
            .wrapping_mul(0x9e3779b9)
            .wrapping_add((key as u32).wrapping_mul(0x85ebca6b));
        let hash = (seed ^ (seed >> 16)).wrapping_mul(0x21f0aaad);
        ((hash ^ (hash >> 15)) & 255) as f32 / 255.
    };
    let reactive = age.map_or(0., |age| (1. - age / 0.9).clamp(0., 1.));
    match effect {
        0 => (-time * 0.55, 0.20 + 0.80 * wave(x - time * 0.55)),
        1 => (time * 0.30 - x, 0.70 + 0.30 * wave(time * 0.30)),
        2 => {
            let frame = time * 3.;
            let a = noise(frame.floor());
            let b = noise(frame.floor() + 1.);
            let value = a + (b - a) * frame.fract();
            (value, 0.15 + 0.85 * value)
        }
        3 => (0., 0.10 + 0.90 * wave(time * 0.40)),
        4 => (-time * 0.65, 0.08 + 0.92 * (1. - (time * 0.65 - x).rem_euclid(1.)).powi(3)),
        6 => (angle + radius - time * 0.6 - x, 0.15 + 0.85 * wave(angle + radius - time * 0.6)),
        7 => (noise(0.), 0.12 + 0.88 * wave(time * 0.8 + noise(0.)).powi(7)),
        8 => (time * 0.4 + y, 0.18 + 0.82 * wave(x * 0.5 + y - time * 0.70)),
        9 => (radius - time * 0.65, 0.08 + 0.92 * wave(radius * 1.7 - time * 0.65).powi(4)),
        10 => (reactive * 0.2, 0.08 + 0.92 * reactive),
        11 => (time * 0.35 - x, 0.16 + 0.84 * wave(time * 0.75).powi(8)),
        12 => (time * 0.45, 0.12 + 0.88 * (1. - (y - wave(x - time * 0.55)).abs()).powi(4)),
        13 => (x + time * 0.45, 0.08 + 0.92 * wave(y - time * 1.4 + wave(x * 9.)).powi(7)),
        _ => (0., 1.),
    }
}
