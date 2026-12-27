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


// Local visual approximation only: does not modify profile data or USB reports.
pub fn animated(effect: usize) -> bool {
    effect < 14 && effect != 5
}

#[derive(Clone, Copy)]
pub struct Press {
    pub key: usize,
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

#[derive(Clone, Copy)]
pub struct Frame {
    pub effect: usize,
    pub seconds: f32,
    pub multicolor: bool,
    pub base: Color,
    pub press: Option<Press>,
}

fn pulse(phase: f32) -> f32 {
    0.5 + 0.5 * (phase * std::f32::consts::TAU).cos()
}

fn noise(key: usize, tick: u32) -> f32 {
    let mut n = (key as u32).wrapping_mul(0x9e3779b9) ^ tick.wrapping_mul(0x85ebca6b);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    (n & 0xffff) as f32 / 65535.
}

impl Frame {
    pub fn sample(self, key: usize, x: f32, y: f32, held: bool) -> (Color, f32) {
        use crate::draw::hue;
        let t = self.seconds;
        let center_x = x - 0.5;
        let center_y = y - 0.5;
        let radius = (center_x * center_x + center_y * center_y).sqrt();
        let angle = center_y.atan2(center_x) / std::f32::consts::TAU;
        let (tone, level) = match self.effect {
            0 => (x - t, 0.22 + 0.78 * pulse(x - t)), // Wave
            1 => (t * 0.6, if self.multicolor { 1. } else { 0.2 + 0.8 * pulse(t * 0.6) }),
            2 => { // Random, interpolate between deterministic per-key values.
                let at = t * 1.5;
                let tick = at.floor() as u32;
                let a = noise(key, tick);
                let b = noise(key, tick.wrapping_add(1));
                let n = a + (b - a) * at.fract();
                (n, 0.12 + 0.88 * n)
            }
            3 => (t * 0.3, 0.12 + 0.88 * pulse(t * 0.6)), // Breathing
            4 => { // Trail, triggered by a local key press.
                let level = self.press.map_or(0., |p| {
                    let distance = ((x - p.x).powi(2) + (y - p.y).powi(2)).sqrt();
                    (1. - p.age / 1.5).clamp(0., 1.) * (1. - distance * 3.).max(0.)
                });
                (x + t * 0.25, 0.06 + 0.94 * level)
            }
            6 => (angle + radius - t, 0.12 + 0.88 * pulse(angle + radius - t)), // Spiral
            7 => { // Star: staggered, gently fading individual stars.
                let offset = noise(key, 0);
                let twinkle = pulse(t * (0.65 + offset * 0.55) + offset).powi(6);
                (offset + t * 0.12, 0.06 + 0.94 * twinkle)
            }
            8 => (x + y * 0.7 - t, 0.12 + 0.88 * pulse(x * 1.3 + y * 0.8 - t)), // River
            9 => {
                let (distance, age) = self.press.map_or((radius, t.fract()), |p| {
                    (((x - p.x).powi(2) + (y - p.y).powi(2)).sqrt(), p.age)
                });
                (distance - t * 0.3, 0.08 + 0.92 * (1. - (distance - age * 0.75).abs() * 7.).max(0.))
            }
            10 => { // Reactive: held key or short afterglow, never global capture.
                let level = if held { 1. } else { self.press.map_or(0., |p| {
                    if p.key == key { (1. - p.age / 1.2).clamp(0., 1.) } else { 0. }
                }) };
                (x + t * 0.2, 0.05 + 0.95 * level)
            }
            11 => (t * 0.5, 0.25 + 0.75 * pulse(t * 0.8).powi(3)), // Soft, slow flash
            12 => (x - t, 0.12 + 0.88 * pulse(x * 1.8 + y * 0.5 - t)), // Sine wave
            13 => { // Stagger falling lights by keyboard column.
                let column = (x * 18.).round() as usize;
                let offset = noise(column, 0);
                let drop = (y - t * (0.5 + offset * 0.4) + offset).rem_euclid(1.);
                (offset + t * 0.12, 0.06 + 0.94 * (1. - drop * 3.).max(0.))
            }
            _ => (0., 1.),
        };
        let raw = if self.multicolor { hue(tone) } else { self.base };
        (preview_rgb(raw), level.clamp(0., 1.))
    }
}


// The legend is the visible part of the LED, not a separate always-on color.
// At zero light use the neutral unlit label; at full light retain calibrated RGB.
pub fn legend_light(rgb: Color, brightness: f32) -> Color {
    crate::draw::mix(0x48484a, rgb, brightness)
}
