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
