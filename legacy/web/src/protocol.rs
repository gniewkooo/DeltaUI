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
    let b = k.receive()?;
    let ok = match id[0] {
        1 => b[1] == 129 && (1..=3).contains(&b[2]),
        2 => matches!(b[1], 2 | 130) && b[2] == id[1] && valid_config(&b),
        _ => q[1..5] == b[1..5],
    };
    if b[0] != 7 || !ok {
        return Err(format!("Unexpected USB reply for {id:?}. Write blocked."));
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
    pub fn bytes(&self) -> Vec<u8> {
        let mut v = vec![self.p];
        for b in &self.blocks {
            v.extend(b)
        }
        v
    }
    pub fn validate(&self) -> Res<()> {
        if !valid_config(&self.blocks[0]) {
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
    pub fn write(&self, k: &mut impl Transport, next: &Self) -> Res<()> {
        next.validate()?;
        if self.p != next.p || active(k)? != self.p {
            return Err("Activate this profile first in Settings.".into());
        }
        let list = sections(self.p);
        let mut changes = vec![];
        // Verify all modified sections before the first write. Repeats precede bindings.
        for i in [3, 4, 1, 2].into_iter().chain(5..list.len()).chain([0]) {
            if self.blocks[i] != next.blocks[i] {
                self.checked(k, i, list[i])?;
                changes.push(i)
            }
        }
        for i in changes {
            let result = self.commit(k, i, list[i], &next.blocks[i]);
            if let Err(e) = result {
                return Err(format!(
                    "Section {}: {e} Some changes may already be saved. Read again.",
                    i + 1
                ));
            }
        }
        Ok(())
    }
    fn checked(&self, k: &mut impl Transport, i: usize, s: Section) -> Res<Report> {
        let b = query(k, s.0)?;
        if b[8..8 + s.1] != self.blocks[i][8..8 + s.1] || (i == 0 && b != self.blocks[i]) {
            return Err("The profile changed on the keyboard. Read it again.".into());
        }
        Ok(b)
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
            if op == 10 {
                b[5..8].fill(0)
            }
            b[8..8 + s.1].copy_from_slice(&new[8..8 + s.1]);
        }
        k.send(&b)?;
        k.wait(if op == 10 { 180 } else { 120 });
        let read = query(k, s.0)?;
        let mut ok = read[8..8 + s.1] == new[8..8 + s.1];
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
impl Profile {
    pub fn export(&self) -> Res<Vec<u8>> {
        let mut file = MAGIC.to_vec();
        for (s, b) in sections(self.p).iter().zip(&self.blocks) {
            file.extend(&b[8..8 + s.1])
        }
        file.extend(digest(&file)?);
        Ok(file)
    }
    pub fn import(&self, file: &[u8]) -> Res<Self> {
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
        for (s, b) in list.iter().zip(&mut next.blocks) {
            b[8..8 + s.1].copy_from_slice(&file[offset..offset + s.1]);
            offset += s.1;
        }
        next.validate()?;
        Ok(next)
    }
}
