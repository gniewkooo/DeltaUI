use std::{thread, time::Duration};
pub type Report = [u8; 256];
pub type Res<T> = Result<T, String>;
pub trait Transport {
    fn send(&mut self, data: &Report) -> Res<()>;
    fn receive(&mut self) -> Res<Report>;
    fn wait(&self, ms: u64) {
        thread::sleep(Duration::from_millis(ms))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Section(pub [u8; 4], pub usize);
impl Section {
    fn payload_len(self) -> usize {
        if self.0[0] == 10 && self.0[3] == 2 {
            96
        } else {
            self.1
        }
    }

    fn same_payload(self, a: &Report, b: &Report) -> bool {
        a[8..8 + self.payload_len()] == b[8..8 + self.payload_len()]
    }
}

// Order and lengths are part of the legacy .delta file format.
pub fn sections(p: u8) -> Vec<Section> {
    let mut list = vec![
        Section([2, p, 0, 0], 88),
        Section([3, p, 1, 0], 192),
        Section([3, p, 2, 0], 192),
        Section([4, 0, p, 0], 248),
        Section([4, 1, p, 0], 136),
        Section([9, p, 0, 0], 61),
    ];
    for slot in 1..=5 {
        for part in 1..=2 {
            list.push(Section([10, p, slot, part], 192))
        }
    }
    for slot in 1..=10 {
        list.push(Section([5, slot, 0, 0], 240))
    }
    list
}
fn query(k: &mut impl Transport, id: [u8; 4]) -> Res<Report> {
    let mut q = [0; 256];
    q[0] = 7;
    q[1..5].copy_from_slice(&id);
    q[1] |= 128;
    k.send(&q)?;
    k.wait(if id[0] == 1 { 60 } else { 35 });
    let mut b = k.receive()?;
    let ok = match id[0] {
        1 => b[1] == 129 && (1..=3).contains(&b[2]),
        2 => matches!(b[1], 2 | 130) && b[2] == id[1] && valid_config(&b),
        _ => q[1..5] == b[1..5],
    };
    if b[0] != 7 || !ok {
        return Err(format!("Unexpected USB reply for {id:?}. Write blocked."));
    }
    if id[0] == 2 {
        // Firmware toggles the breathing phase in bit zero independently of edits.
        b[41] &= !1;
    }
    Ok(b)
}
fn valid_config(b: &Report) -> bool {
    (1..=4).contains(&b[8])
        && b[9] <= 14
        && (b[9] == 14 || b[10 + b[9] as usize] <= 4)
        && b[88] <= 3
}
pub fn active(k: &mut impl Transport) -> Res<u8> {
    Ok(query(k, [1, 0, 0, 0])?[2])
}
pub fn activate(k: &mut impl Transport, p: u8) -> Res<()> {
    if !(1..=3).contains(&p) {
        return Err("Invalid profile.".into());
    }
    if active(k)? != p {
        let mut b = [0; 256];
        b[..3].copy_from_slice(&[7, 1, p]);
        k.send(&b)?;
        k.wait(150);
        if active(k)? != p {
            return Err("Profile change was not confirmed.".into());
        }
    }
    Ok(())
}
#[derive(Clone, Debug)]
pub struct Profile {
    pub p: u8,
    pub blocks: Vec<Report>,
}

impl Profile {
    pub fn read(k: &mut impl Transport, p: u8) -> Res<Self> {
        if !(1..=3).contains(&p) {
            return Err("Invalid profile.".into());
        }
        let blocks = sections(p)
            .iter()
            .map(|s| query(k, s.0))
            .collect::<Res<_>>()?;
        Ok(Self { p, blocks })
    }
    pub fn validate(&self) -> Res<()> {
        if !(1..=3).contains(&self.p) || self.blocks.len() != sections(self.p).len()
            || !valid_config(&self.blocks[0]) {
            return Err("Unsupported profile settings.".into());
        }
        let snap = &self.blocks[5];
        for group in snap[9..69].chunks_exact(3).take_while(|g| g[1] != 0) {
            if group[0] > 3 || group[2] == 0 || group[1] == group[2] {
                return Err("Select two different Snap Tap keys and a priority.".into());
            }
        }
        Ok(())
    }
    pub fn select_palette(&self, k: &mut impl Transport, slot: usize) -> Res<Self> {
        let next = self.edit(&format!("effect 14 {slot}"))?;
        if active(k)? != self.p {
            return Err("Activate this profile first in Settings.".into());
        }

        let sections = sections(self.p);
        let start = 6 + 2 * slot;
        let palette = start..start + 2;
        self.checked(k, 0, sections[0])?;
        for i in palette.clone() {
            self.checked(k, i, sections[i])?;
        }

        // Match the lighting write sequence: select the slot first, then
        // send both saved color reports to apply it to the LEDs.
        if self.blocks[0] != next.blocks[0] {
            self.commit(k, 0, sections[0], &next.blocks[0])?;
        }
        if active(k)? != self.p {
            return Err("Active profile changed. Read the profile again.".into());
        }
        self.commit_group(k, start, &sections[palette.clone()], &self.blocks[palette])
            .map_err(|e| crate::i18n::message("Could not apply the lighting palette: {} Read the profile again.", &[&crate::i18n::tr(&e)]))?;
        next.checked(k, 0, sections[0])?;
        Ok(next)
    }

    pub fn write(&self, k: &mut impl Transport, next: &Self) -> Res<()> {
        next.validate()?;
        if self.p != next.p || active(k)? != self.p {
            return Err("Activate this profile first in Settings.".into());
        }
        let list = sections(self.p);
        let mut changes = vec![];
        // Verify all modified sections before the first write. The device consumes binding layers followed by both repeat tables.
        for i in [1, 5]
            .into_iter()
            .chain((6..16).step_by(2))
            .chain(16..list.len())
        {
            let count = match list[i].0[0] {
                3 => 4,
                10 => 2,
                _ => 1,
            };
            if (i..i + count).any(|j| !list[j].same_payload(&self.blocks[j], &next.blocks[j])) {
                for j in i..i + count {
                    self.checked(k, j, list[j])?;
                }
                changes.push(i)
            }
        }
        let config_changed = !list[0].same_payload(&self.blocks[0], &next.blocks[0]);
        let last_palette = changes.iter().rev().find(|&&i| list[i].0[0] == 10);
        // Palette writes change the selected slot even under a built-in effect.
        // Restore it so an identical import remains a no-op on its second run.
        let restore_slot = last_palette.is_some_and(|&i| list[i].0[2] != next.blocks[0][53]);
        if config_changed || restore_slot {
            self.checked(k, 0, list[0])?;
            changes.push(0);
        }
        let mut baseline = self.clone();
        for i in changes {
            let result = if i == 1 {
                baseline.commit_group(k, i, &list[i..i + 4], &next.blocks[i..i + 4])
            } else if list[i].0[0] == 10 {
                baseline.commit_group(k, i, &list[i..i + 2], &next.blocks[i..i + 2])
            } else {
                baseline.commit(k, i, list[i], &next.blocks[i])
            };
            if let Err(e) = result {
                return Err(format!(
                    "Section {}: {e} Some changes may already be saved. Read again.",
                    i + 1
                ));
            }
            if list[i].0[0] == 10 {
                // A palette write also selects that custom slot in configuration.
                baseline.blocks[0][53] = list[i].0[2];
            }
        }
        Ok(())
    }
    fn checked(&self, k: &mut impl Transport, i: usize, s: Section) -> Res<Report> {
        let b = query(k, s.0)?;
        if b[8..8 + s.payload_len()] != self.blocks[i][8..8 + s.payload_len()] {
            let offset = (8..8 + s.payload_len())
                .find(|&n| b[n] != self.blocks[i][n])
                .unwrap();
            return Err(format!("The profile changed on the keyboard. Section {}, byte {}: expected {}, read {}. Read it again.", i+1, offset, self.blocks[i][offset], b[offset]));
        }
        Ok(b)
    }
    fn commit_group(
        &self,
        k: &mut impl Transport,
        start: usize,
        sections: &[Section],
        new: &[Report],
    ) -> Res<()> {
        // Finish the firmware write sequence before issuing any read, even if
        // only one payload changed. Check every member before sending the first.
        for (part, section) in sections.iter().enumerate() {
            self.checked(k, start + part, *section)?;
        }
        for (section, data) in sections.iter().zip(new) {
            let mut report = [0; 256];
            report[0] = 7;
            report[1..5].copy_from_slice(&section.0);
            report[8..8 + section.payload_len()]
                .copy_from_slice(&data[8..8 + section.payload_len()]);
            k.send(&report)?;
            k.wait(35);
        }
        k.wait(180);
        for (section, data) in sections.iter().zip(new) {
            let read = query(k, section.0)?;
            if read[8..8 + section.payload_len()] != data[8..8 + section.payload_len()] {
                if section.0[0] == 3 {
                    let offset = (0..section.1)
                        .find(|&n| read[8 + n] != data[8 + n])
                        .unwrap();
                    let slot = offset % 96;
                    let code = |r: &Report| u16::from_le_bytes([r[8 + slot], r[104 + slot]]);
                    return Err(format!(
                        "Layer {} slot {} ({}): expected {:04X}, read {:04X}.",
                        section.0[2],
                        slot,
                        crate::matrix::LABELS[slot],
                        code(data),
                        code(&read)
                    ));
                }
                return Err("USB verification failed.".into());
            }
        }
        Ok(())
    }
    fn commit(&self, k: &mut impl Transport, i: usize, s: Section, new: &Report) -> Res<()> {
        let op = s.0[0];
        let mut b = self.checked(k, i, s)?;
        b[1] = op;
        if op == 9 {
            // Snap Tap puts enable in the header only on writes.
            b[3] = u8::from(new[8] != 0);
            b[4..].fill(0);
            b[8..68].copy_from_slice(&new[9..69]);
        } else {
            if op == 2 {
                // Firmware writes command 2 to the active profile regardless of b[2].
                if active(k)? != self.p {
                    return Err("Active profile changed.".into());
                }
            }
            b[8..8 + s.payload_len()].copy_from_slice(&new[8..8 + s.payload_len()]);
        }
        k.send(&b)?;
        k.wait(120);
        let read = query(k, s.0)?;
        let mut ok = read[8..8 + s.payload_len()] == new[8..8 + s.payload_len()];
        if op == 9 {
            ok = read[8] == b[3];
            for j in (9..69).step_by(3) {
                ok &= read[j + 1] == new[j + 1];
                if new[j + 1] == 0 {
                    break;
                }
                ok &= read[j..j + 3] == new[j..j + 3];
            }
        }
        if !ok {
            return Err("USB verification failed.".into());
        }
        Ok(())
    }
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(
        h: *mut isize,
        id: *const u16,
        implementation: *const u16,
        flags: u32,
    ) -> i32;
    fn BCryptHash(
        h: isize,
        secret: *const u8,
        secret_len: u32,
        input: *const u8,
        len: u32,
        out: *mut u8,
        out_len: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(h: isize, flags: u32) -> i32;
}
fn digest(data: &[u8]) -> Res<[u8; 32]> {
    let id: Vec<u16> = "SHA256\0".encode_utf16().collect();
    let mut handle = 0;
    let mut result = [0; 32];
    unsafe {
        if BCryptOpenAlgorithmProvider(&mut handle, id.as_ptr(), std::ptr::null(), 0) != 0 {
            return Err("SHA256 unavailable.".into());
        }
        let status = BCryptHash(
            handle,
            std::ptr::null(),
            0,
            data.as_ptr(),
            data.len() as u32,
            result.as_mut_ptr(),
            32,
        );
        BCryptCloseAlgorithmProvider(handle, 0);
        if status != 0 {
            return Err("SHA256 error.".into());
        }
    }
    Ok(result)
}
const MAGIC: &[u8] = b"DPS-DELTA-ANSI-01";
pub const BACKUP_SIZE: usize = 5286;
impl Profile {
    pub fn export(&self) -> Res<Vec<u8>> {
        self.validate()?;
        let mut file = MAGIC.to_vec();
        for (s, b) in sections(self.p).iter().zip(&self.blocks) {
            file.extend(&b[8..8 + s.payload_len()]);
            file.resize(file.len() + s.1 - s.payload_len(), 0)
        }
        file.extend(digest(&file)?);
        Ok(file)
    }
    pub fn import(&self, file: &[u8]) -> Res<Self> {
        self.validate()?;
        let list = sections(self.p);
        let size = MAGIC.len() + list.iter().map(|s| s.1).sum::<usize>();
        if file.len() != size + 32
            || !file.starts_with(MAGIC)
            || digest(&file[..size])? != file[size..]
        {
            return Err("Invalid or damaged .delta backup.".into());
        }
        let mut next = self.clone();
        let mut offset = MAGIC.len();
        for (index, section) in list.iter().enumerate() {
            let data = &file[offset..offset + section.payload_len()];
            offset += section.1;
            if index == 0 {
                let previous = &self.blocks[0];
                let config = &mut next.blocks[0];
                for (i, allowed) in (8..=88).filter_map(|i| {
                    let allowed = match i {
                        8 => (1..=4).contains(&data[i - 8]),
                        9 => data[i - 8] <= 14,
                        10..=23 => data[i - 8] <= 4,
                        24..=37 => data[i - 8] <= 5,
                        38..=51 => matches!(data[i - 8], 0 | 8),
                        53 => data[i - 8] <= 5,
                        59 | 67 | 75 => true,
                        88 => data[i - 8] <= 3,
                        _ => return None,
                    };
                    Some((i, allowed))
                }) {
                    if !allowed && data[i - 8] != previous[i] {
                        return Err("The backup contains unsupported keyboard settings.".into());
                    }
                    config[i] = data[i - 8];
                }
                if previous[9..=53] != config[9..=53]
                    && config[9] == 14 && !(1..=5).contains(&config[53])
                {
                    return Err("The backup contains unsupported keyboard settings.".into());
                }
            } else if index == 1 || index == 2 {
                let block = &mut next.blocks[index];
                for key in (0..96).filter(|&key| crate::editor::valid_index(key as u16)) {
                    let old = u16::from_le_bytes([block[8 + key], block[104 + key]]);
                    let code = u16::from_le_bytes([data[key], data[96 + key]]);
                    if old == code {
                        continue;
                    }
                    if !crate::editor::action(code) && !(code >> 8 == 0 && code as u8 == crate::matrix::CODES[key]) {
                        return Err("The backup contains unsupported keyboard settings.".into());
                    }
                    block[8 + key] = data[key];
                    block[104 + key] = data[96 + key];
                }
            } else if index == 3 || index == 4 {
                // Repeat entries are split across two reports (248 + 136 bytes).
                // Preserve unused matrix positions and accept only the encodings
                // generated by the editor: 0..255 repeats, or FF FF = held mode.
                let first = if index == 3 { 0 } else { 248 };
                for (entry, pair) in data.chunks_exact(2).enumerate() {
                    let key = ((first + entry * 2) % 192) / 2;
                    let start = 8 + entry * 2;
                    let previous = &self.blocks[index][start..start + 2];
                    if !crate::editor::valid_index(key as u16) || previous == pair {
                        continue;
                    }
                    if pair[0] != 0 && pair != [255, 255] {
                        return Err("The backup contains unsupported keyboard settings.".into());
                    }
                    next.blocks[index][start..start + 2].copy_from_slice(pair);
                }
            } else if index == 5 {
                let block = &mut next.blocks[index][8..69];
                if block != data {
                    let mut ended = false;
                    if data[0] > 1 || data[1..].chunks_exact(3).any(|group| {
                        if group == [0, 0, 0] {
                            ended = true;
                            false
                        } else {
                            ended || group[0] > 3 || group[1] == group[2]
                                || !crate::editor::key(group[1].into())
                                || !crate::editor::key(group[2].into())
                        }
                    }) {
                        return Err("The backup contains unsupported keyboard settings.".into());
                    }
                    block.copy_from_slice(data);
                }
            } else if (6..16).contains(&index) {
                next.blocks[index][8..8 + data.len()].copy_from_slice(data);
            } else if index >= 16 {
                if self.blocks[index][8..248] == *data {
                    continue;
                }
                // A zero event terminates a macro; trailing bytes must be empty.
                // This validates every imported slot before write() can use USB.
                let mut ended = false;
                for event in data.chunks_exact(3) {
                    if event == [0, 0, 0] {
                        ended = true;
                    } else if ended || !crate::editor::key(event[2].into()) {
                        return Err("The backup contains unsupported keyboard settings.".into());
                    }
                }
                next.blocks[index][8..248].copy_from_slice(data);
            }
        }
        next.validate()?;
        Ok(next)
    }
}
