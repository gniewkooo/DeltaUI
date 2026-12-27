use crate::{
    matrix::CODES,
    protocol::{Profile, Res},
};

pub(crate) fn key(k: u16) -> bool {
    k > 0 && k <= 255 && k != 100 && CODES.contains(&(k as u8))
}
pub(crate) fn action(code: u16) -> bool {
    match code >> 8 {
        1 | 225..=239 => key(code & 255),
        _ => matches!(code,0|768|769|771..=776|783..=785|1281..=1290|1536|2048|2052|2305..=2311),
    }
}
pub(crate) fn valid_index(i: u16) -> bool {
    i < 96 && (i == 71 || key(CODES[i as usize] as u16))
}

// The UI sends only typed edits. Never accept arbitrary reports or offsets.
impl Profile {
    pub fn edit(&self, commands: &str) -> Res<Self> {
        let mut next = self.clone();
        let b = &mut next.blocks;
        for line in commands.lines() {
            let mut fields = line.split_whitespace();
            let command = fields.next().ok_or("Missing operation.")?;
            let args = fields
                .map(str::parse::<u16>)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| "Invalid numeric value.")?;
            match (command, args.as_slice()) {
                ("bind", &[layer, i, code, times])
                    if layer < 2 && valid_index(i) && action(code) && times <= 256 =>
                {
                    let index = i as usize;
                    b[1 + layer as usize][8 + index] =
                        if code == 0 { CODES[index] } else { code as u8 };
                    b[1 + layer as usize][104 + index] = (code >> 8) as u8;
                    if code >> 8 == 5 {
                        let n = layer as usize * 192 + index * 2;
                        let part = &mut b[3 + n / 248];
                        let j = 8 + n % 248;
                        part[j] = if times == 256 { 255 } else { 0 };
                        part[j + 1] = times.min(255) as u8;
                    }
                }
                ("rgb", &[slot, i, r, g, blue])
                    if slot < 5 && valid_index(i) && r.max(g).max(blue) <= 255 =>
                {
                    let j = 6 + 2 * slot as usize;
                    b[j][8 + i as usize] = r as u8;
                    b[j][104 + i as usize] = g as u8;
                    b[j + 1][8 + i as usize] = blue as u8;
                }
                ("effect", &[e, slot]) if e <= 14 && slot < 5 => {
                    b[0][9] = e as u8;
                    b[0][53] = if e == 14 { slot as u8 + 1 } else { 0 };
                }
                ("brightness", &[e, v]) if e <= 14 && v <= 4 => b[0][10 + e as usize] = v as u8,
                ("speed", &[e, v]) if e < 14 && (1..=5).contains(&v) => {
                    b[0][24 + e as usize] = v as u8
                }
                ("multi", &[e, v]) if e < 14 && matches!(v, 0 | 8) => {
                    b[0][38 + e as usize] = v as u8
                }
                ("color", &[r, g, blue]) if r.max(g).max(blue) <= 255 => {
                    b[0][59] = r as u8;
                    b[0][67] = g as u8;
                    b[0][75] = blue as u8;
                }
                ("settings", &[rate, debounce]) if (1..=4).contains(&rate) && debounce <= 3 => {
                    b[0][8] = rate as u8;
                    b[0][88] = debounce as u8;
                }
                ("macro", [slot, events @ ..])
                    if *slot < 10 && events.len() <= 240 && events.len() % 3 == 0 =>
                {
                    let data = &mut b[16 + *slot as usize][8..248];
                    data.fill(0);
                    for (dst, ev) in data.chunks_exact_mut(3).zip(events.chunks_exact(3)) {
                        let [hid, down, ms] = [ev[0], ev[1], ev[2]];
                        if !key(hid) || down > 1 || ms > 32767 {
                            return Err("Invalid keyboard event or delay.".into());
                        }
                        dst.copy_from_slice(&[
                            ((down << 7) | (ms >> 8)) as u8,
                            ms as u8,
                            hid as u8,
                        ]);
                    }
                }
                ("snap", [enabled, pairs @ ..])
                    if *enabled <= 1 && pairs.len() <= 60 && pairs.len() % 3 == 0 =>
                {
                    b[5][8] = *enabled as u8;
                    b[5][9..69].fill(0);
                    for (dst, g) in b[5][9..69].chunks_exact_mut(3).zip(pairs.chunks_exact(3)) {
                        if g[0] > 3 || !key(g[1]) || !key(g[2]) || g[1] == g[2] {
                            return Err("Select two different keys.".into());
                        }
                        dst.copy_from_slice(&[g[0] as u8, g[1] as u8, g[2] as u8]);
                    }
                }
                _ => return Err(format!("Invalid edit: {command}")),
            }
        }
        next.validate()?;
        Ok(next)
    }
}
