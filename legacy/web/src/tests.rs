use super::{hid::Keyboard, protocol::*};
struct Mock {
    state: Profile,
    active: u8,
    request: Report,
    writes: usize,
    ignore: bool,
}
impl Mock {
    fn new() -> Self {
        let mut blocks = vec![[0u8; 256]; 26];
        for (b, s) in blocks.iter_mut().zip(sections(2)) {
            b[0] = 7;
            b[1..5].copy_from_slice(&s.0);
            b[1] |= 128;
        }
        blocks[0][8] = 4;
        blocks[0][9] = 5;
        Self {
            state: Profile { p: 2, blocks },
            active: 2,
            request: [0; 256],
            writes: 0,
            ignore: false,
        }
    }
}
impl Transport for Mock {
    fn wait(&self, _: u64) {}
    fn send(&mut self, b: &Report) -> Res<()> {
        if b[1] >= 128 {
            self.request = *b;
            return Ok(());
        }
        self.writes += 1;
        if self.ignore {
            return Ok(());
        }
        if b[1] == 1 {
            self.active = b[2];
            return Ok(());
        }
        if b[1] == 9 {
            let target = &mut self.state.blocks[5];
            target[8] = b[3];
            target[9..69].copy_from_slice(&b[8..68]);
            return Ok(());
        }
        let i = sections(2)
            .iter()
            .position(|s| s.0 == b[1..5])
            .ok_or("Unknown write")?;
        self.state.blocks[i][8..].copy_from_slice(&b[8..]);
        Ok(())
    }
    fn receive(&mut self) -> Res<Report> {
        if self.request[1] == 129 {
            let mut r = self.request;
            r[2] = self.active;
            return Ok(r);
        }
        self.state
            .blocks
            .iter()
            .find(|b| b[1..5] == self.request[1..5])
            .copied()
            .ok_or("Unknown read".into())
    }
}
#[test]
fn legacy_backup_roundtrip() {
    let mut k = Mock::new();
    let profile = Profile::read(&mut k, 2).unwrap();
    let mut file = profile.export().unwrap();
    assert_eq!(file.len(), 5286);
    assert_eq!(&file[..17], b"DPS-DELTA-ANSI-01");
    assert_eq!(profile.import(&file).unwrap().blocks, profile.blocks);
    file[300] ^= 1;
    assert!(profile.import(&file).is_err());
    assert!(profile.import(&file[..512]).is_err());
}
#[test]
fn applies_and_verifies_all_sections() {
    let mut k = Mock::new();
    let old = Profile::read(&mut k, 2).unwrap();
    let new=old.edit("bind 0 9 1281 256\nbind 1 27 1282 5\nbind 1 28 1283 0\nrgb 4 95 255 40 77\nsnap 1 0 4 7 3 26 22\nmacro 9 4 1 32767 4 0 129\neffect 14 4\nbrightness 14 3\nsettings 3 2").unwrap();
    assert_eq!(&new.blocks[3][26..28], &[255, 255]);
    assert_eq!(&new.blocks[3][254..256], &[0, 5]);
    assert_eq!(&new.blocks[4][8..10], &[0, 0]);
    assert_eq!(&new.blocks[25][8..14], &[255, 255, 4, 0, 129, 4]);
    assert_eq!(new.blocks[15][103], 77);
    assert_eq!(new.blocks[0][53], 5);
    old.write(&mut k, &new).unwrap();
    assert_eq!(Profile::read(&mut k, 2).unwrap().blocks, new.blocks);
}
#[test]
fn inactive_and_stale_block_writes() {
    let mut k = Mock::new();
    let old = k.state.clone();
    let next = old.edit("settings 2 0\nbind 0 9 262 1").unwrap();
    k.active = 3;
    assert!(old.write(&mut k, &next).is_err());
    k.active = 2;
    k.state.blocks[0][8] = 1;
    assert!(old.write(&mut k, &next).is_err());
    assert_eq!(k.writes, 0);
}
#[test]
fn unconfirmed_write_fails() {
    let mut k = Mock::new();
    k.ignore = true;
    let old = k.state.clone();
    assert!(old
        .write(&mut k, &old.edit("settings 1 1").unwrap())
        .is_err());
}
#[test]
fn invalid_edits_do_not_reach_usb() {
    let p = Mock::new().state;
    for line in [
        "snap 1 0 4 4",
        "settings 0 0",
        "rgb 5 9 1 2 3",
        "bind 0 35 260 1",
        "macro 0 4 1 32768",
        "macro 10",
        "macro 2 0 1 4",
        "speed 14 1",
        "effect 15 0",
        "brightness 0 5",
        "bind 1 98 0 0",
    ] {
        assert!(p.edit(line).is_err(), "{line}")
    }
    assert!(p.edit(&format!("macro 0{}", " 4 1 3".repeat(81))).is_err());
    assert!(p.edit(&format!("snap 1{}", " 0 4 7".repeat(21))).is_err());
}
#[test]
#[ignore = "Requires a connected Delta. Reads only, never activates a profile."]
fn connected_keyboard() -> Res<()> {
    let mut k = Keyboard::open()?;
    let p = active(&mut k)?;
    let data = Profile::read(&mut k, p)?;
    println!(
        "Read profile {p}: {} sections, {} backup bytes",
        data.blocks.len(),
        data.export()?.len()
    );
    data.validate()
}
