use super::{hid::Keyboard, protocol::*};
struct Mock {
    state: Profile,
    active: u8,
    request: Report,
    pending_palette: Option<Report>,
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
            pending_palette: None,
            writes: 0,
            ignore: false,
        }
    }
}
impl Transport for Mock {
    fn wait(&self, _: u64) {}
    fn send(&mut self, b: &Report) -> Res<()> {
        if b[1] >= 128 {
            self.pending_palette = None;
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
        let i = sections(self.state.p)
            .iter()
            .position(|s| s.0 == b[1..5])
            .ok_or("Unknown write")?;
        if b[1] == 10 {
            if b[4] == 1 {
                self.pending_palette = Some(*b);
                return Ok(());
            }
            let first = self
                .pending_palette
                .take()
                .ok_or("Missing first palette report")?;
            if first[1..4] != b[1..4] {
                return Err("Palette reports do not match".into());
            }
            self.state.blocks[i - 1][8..200].copy_from_slice(&first[8..200]);
            self.state.blocks[i][8..200].copy_from_slice(&b[8..200]);
            self.state.blocks[0][53] = b[3];
            return Ok(());
        }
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
fn palette_writes_both_parts_even_when_only_one_changes() {
    let mut k = Mock::new();
    let mut old = Profile::read(&mut k, 2).unwrap();
    for (n, command) in [
        "rgb 0 27 255 255 255",
        "rgb 0 27 255 255 0",
        "rgb 0 27 0 0 0",
    ]
    .into_iter()
    .enumerate()
    {
        let next = old.edit(command).unwrap();
        old.write(&mut k, &next).unwrap();
        assert_eq!(k.writes, (n + 1) * 3);
        let actual = Profile::read(&mut k, 2).unwrap();
        assert_eq!(actual.blocks, next.blocks);
        old = actual;
    }

    // Saving a red or green change must not overwrite independently changed blue data.
    let next = old.edit("rgb 0 27 255 255 0").unwrap();
    k.state.blocks[7][8 + 27] = 128;
    assert!(old.write(&mut k, &next).is_err());
    assert_eq!(k.writes, 9);
    assert_eq!(k.state.blocks[7][8 + 27], 128);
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
fn win_can_be_restored_and_unconfirmed_binding_is_reported() {
    let mut k = Mock::new();
    k.state.blocks[1][25] = 227;
    let disabled = k.state.clone();
    let restored = disabled.edit("bind 0 17 483 1").unwrap();
    k.ignore = true;
    let err = disabled.write(&mut k, &restored).unwrap_err();
    assert!(err.contains("slot 17 (Win): expected 01E3, read 00E3"));
    assert_eq!(k.writes, 4);
    k.ignore = false;
    disabled.write(&mut k, &restored).unwrap();
    let actual = Profile::read(&mut k, 2).unwrap();
    assert_eq!(actual.blocks, restored.blocks);
    actual
        .write(&mut k, &actual.edit("bind 0 17 0 1").unwrap())
        .unwrap();
    assert_eq!(k.state.blocks, disabled.blocks);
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
    let mut app = App::new(0);
    app.profile = data.clone();
    app.unpack();
    println!("Effect {}, slot {}, F1 #{:06X}, F3 #{:06X}", data.blocks[0][9],
        app.scheme + 1, app.color(6), app.color(18));
    println!(
        "Read profile {p}: {} sections, {} backup bytes",
        data.blocks.len(),
        data.export()?.len()
    );
    data.validate()
}

use super::{draw::*, model::*, win::*, Window};
use std::time::{Duration, Instant};
fn lighting_app() -> App {
    let mut a = App::new(0);
    a.activate(Act::Page(2), R::default(), 0., 0.);
    a.edit("effect 14 0".into());
    let mut canvas = Surface::new(1366, 700);
    a.render(&mut canvas);
    a
}
fn key_rect(a: &App, i: usize) -> R {
    a.hits.iter().find(|h| h.act == Act::Key(i)).unwrap().rect
}
#[test]
fn lighting_shift_selection_applies_color_to_the_group() {
    let mut a = lighting_app();
    let before = a.profile.clone();
    for (i, shift) in [(9, false), (15, true), (21, true), (15, true)] {
        let b = key_rect(&a, i);
        a.click_with_shift(b.cx(), b.cy(), shift);
        a.end_selection();
    }
    let keys = a.lighting_keys.unwrap();
    assert_eq!(keys.iter().filter(|&&on| on).count(), 3);
    assert_eq!(
        a.profile.blocks, before.blocks,
        "Selection must not edit colors"
    );
    a.activate(Act::Swatch(2), R::default(), 0., 0.);
    for k in super::matrix::KEYS {
        assert_eq!(
            a.color(k.id),
            if keys[k.id] {
                BASIC[2]
            } else {
                let j = 6 + a.scheme * 2;
                u32::from_be_bytes([
                    0,
                    before.blocks[j][8 + k.id],
                    before.blocks[j][104 + k.id],
                    before.blocks[j + 1][8 + k.id],
                ])
            }
        );
    }
    a.input = Some((Number::Channel(1), "123".into()));
    a.commit_input();
    for i in [9, 15, 21] {
        assert_eq!(a.color(i).to_be_bytes()[2], 123);
    }
    let b = key_rect(&a, 27);
    a.click(b.cx(), b.cy());
    a.end_selection();
    assert_eq!(a.lighting_keys.unwrap().iter().filter(|&&on| on).count(), 1);
    assert_eq!(a.selected, Some(27));
}
#[test]
fn lighting_marquee_tracks_intersections_in_both_directions() {
    let mut a = lighting_app();
    let bounds = a.board_bounds;
    let start = (bounds.right() - 1., bounds.bottom() - 1.);
    a.click(start.0, start.1);
    a.drag_to(bounds.x + 1., bounds.y + 1.);
    let keys = a.lighting_keys.unwrap();
    for k in super::matrix::KEYS {
        assert!(keys[k.id]);
    }
    // Shrinking a live marquee must remove keys that are no longer inside it.
    a.drag_to(bounds.right() - 6., bounds.bottom() - 6.);
    assert!(a.lighting_keys.unwrap().iter().all(|&on| !on));
    a.end_selection();
    let before = a.profile.blocks.clone();
    a.set_color(0x123456);
    assert_eq!(
        a.profile.blocks, before,
        "Empty selection must not recolor A"
    );
    let b = key_rect(&a, 9);
    a.click(b.cx(), b.cy());
    a.end_selection();
    a.click_with_shift(bounds.x + 1., bounds.y + 1., true);
    let rect = r(bounds.x + 1., bounds.y + 1., bounds.w * 0.4, bounds.h * 0.3);
    a.drag_to(rect.right(), rect.bottom());
    let keys = a.lighting_keys.unwrap();
    for k in super::matrix::KEYS {
        let cap = key_rect(&a, k.id);
        let intersects = rect.x < cap.right()
            && rect.right() > cap.x
            && rect.y < cap.bottom()
            && rect.bottom() > cap.y;
        assert_eq!(keys[k.id], k.id == 9 || intersects);
    }
    a.lost_focus();
    assert!(a.selection_drag.is_none());
    a.activate(Act::Page(1), R::default(), 0., 0.);
    assert!(a.lighting_keys.is_none());
}
#[test]
fn lighting_selection_is_limited_to_custom_and_unblocked_ui() {
    let mut a = lighting_app();
    let b = key_rect(&a, 9);
    let (_sender, receiver) = std::sync::mpsc::channel();
    a.pending = Some(receiver);
    a.click_with_shift(b.cx(), b.cy(), true);
    assert!(a.lighting_keys.is_none());
    assert!(a.selection_drag.is_none());
    a.pending = None;
    a.edit("effect 5 0".into());
    a.click_with_shift(b.cx(), b.cy(), true);
    assert!(a.lighting_keys.is_none());
    assert!(a.selection_drag.is_none());
    a.activate(Act::Page(1), R::default(), 0., 0.);
    a.click_with_shift(b.cx(), b.cy(), true);
    assert_eq!(a.selected, Some(9));
    assert!(a.selection_drag.is_none());
}
#[test]
fn native_controls() {
    let mut a = App::new(0);
    a.activate(Act::Page(1), R::default(), 0., 0.);
    let mut canvas = Surface::new(1366, 700);
    a.render(&mut canvas);
    let mut tap = |a: &mut App, act: Act| {
        a.render(&mut canvas);
        let b = a
            .hits
            .iter()
            .find(|h| h.act == act)
            .unwrap_or_else(|| panic!("Missing {act:?}"))
            .rect;
        a.click(b.cx(), b.cy());
        a.drag = None;
    };
    tap(&mut a, Act::Key(9));
    tap(&mut a, Act::Tab(3));
    tap(&mut a, Act::Select(List::AssignMacro));
    a.keyboard(40, 0, true);
    a.keyboard(13, 0, true);
    assert_eq!(a.binding(), 1282);
    tap(&mut a, Act::Page(2));
    tap(&mut a, Act::Brightness);
    for percent in (0..=50).rev() {
        assert_eq!(a.brightness_percent[14], percent);
        a.keyboard(37, 0, true);
    }
    for percent in 0..=100 {
        assert_eq!(a.brightness_percent[14], percent);
        assert_eq!(a.profile.blocks[0][24], (percent + 12) / 25);
        a.keyboard(39, 0, true);
    }
    assert_eq!(a.brightness_percent[14], 100);
    tap(&mut a, Act::Key(21));
    tap(&mut a, Act::Swatch(2));
    assert_eq!(a.color(21), BASIC[2]);
    tap(&mut a, Act::Page(4));
    tap(&mut a, Act::Key(14));
    assert_eq!(a.pairs[0], [0, 26, 7]);
    tap(&mut a, Act::Page(3));
    tap(&mut a, Act::Record);
    a.keyboard(65, 0, true);
    a.keyboard(65, 0, true);
    a.keyboard(65, 0, false);
    tap(&mut a, Act::Stop);
    assert_eq!(a.events.len(), 2);
    assert_eq!(a.profile.blocks[16][10], 4);
    tap(&mut a, Act::Num(Number::Delay));
    a.keyboard(53, 0, true);
    a.keyboard(48, 0, true);
    a.keyboard(13, 0, true);
    assert_eq!(a.delay, 50);
}
#[test]
fn preview_calibration_keeps_hardware_values_intact() {
    let mut app = App::new(0);
    app.edit("effect 14 4\nrgb 4 5 255 255 255\nrgb 4 6 255 0 0\nrgb 4 18 255 30 0".into());
    app.unpack();
    let before = app.profile.export().unwrap();
    let rgb_out = app.rgb_out();
    let rgb_keyboard = app.rgb_keyboard();
    for (key, out, preview) in [
        (5, 0xffffff, 0xe6f5ff),
        (6, 0xff0000, 0xff3861),
        (18, 0xff1e00, 0xff9463),
    ] {
        assert_eq!(rgb_out[key], out);
        assert_eq!(rgb_keyboard[key], preview);
    }
    assert_eq!(app.profile.export().unwrap(), before);
    assert_eq!(crate::lighting::preview_rgb(0), 0);
    app.edit("rgb 4 18 255 135 0".into());
    assert_eq!(app.rgb_keyboard()[18], 0xffdf59);
    assert_eq!(app.rgb_out()[18], 0xff8700);
}

#[test]
fn similar_function_key_colors_stay_distinct() {
    let mut app = App::new(0);
    app.edit("effect 14 4\nrgb 4 6 255 0 0\nrgb 4 18 255 30 0".into());
    app.unpack();
    let mut canvas = Surface::new(1673, 879);
    app.render(&mut canvas);
    for (id, expected) in [(6, 0xff0000), (18, 0xff1e00)] {
        let hit = app.hits.iter().find(|h| h.act == Act::Key(id)).unwrap().clone();
        assert!(!hit.tip.is_empty());
        app.hover = Some(hit.act);
        app.tip = Some((hit.tip, hit.rect));
        app.render(&mut canvas);
        let x = hit.rect.cx() as usize;
        let y = hit.rect.y as usize;
        let pixels = canvas.pixels();
        assert!((y - 36..y - 6).any(|row| {
            pixels[row * 1673 + x - 76..row * 1673 + x].iter()
                .filter(|&&pixel| pixel & 0xffffff == expected).count() >= 12
        }));
    }
}

#[test]
fn lighting_follows_profile_across_keyboard_pages() {
    let mut app = App::new(0);
    let mut canvas = Surface::new(1366, 700);
    app.edit("effect 5 0\ncolor 255 0 0\nmulti 5 0".into());
    for page in [2, 1, 4] {
        app.activate(Act::Page(page), R::default(), 0., 0.);
        for enabled in [true, false] {
            app.render(&mut canvas);
            let cap = app.hits.iter().find(|hit| hit.act == Act::Key(17)).unwrap().rect;
            let pixels = canvas.pixels();
            for (key, plastic) in [(17, 0x413d3d), (9, 0x302e30)] {
                let rect = app.hits.iter().find(|hit| hit.act == Act::Key(key)).unwrap().rect;
                let x = rect.cx() as usize;
                // Sample the plastic well inside the bevel and below the legend.
                for offset in [0.58, 0.65, 0.72] {
                    let y = (rect.y + rect.h * offset) as usize;
                    assert_eq!(pixels[y * 1366 + x] & 0xffffff, plastic);
                }
            }
            // The symbol remains saturated, while the last row can blend with the bevel.
            for (start, end, contrast) in [(0.19, 0.45, 85), (0.90, 1.0, 40)] {
                let red = (cap.y as usize..cap.bottom().ceil() as usize).any(|y| {
                    let v = (y as f32 + 0.5 - cap.y) / cap.h;
                    (start..end).contains(&v) && (cap.cx() as usize - 4..cap.cx() as usize + 4)
                        .any(|x| {
                            let [_, r, g, _] = pixels[y * 1366 + x].to_be_bytes();
                            r.saturating_sub(g) > contrast
                        })
                });
                assert_eq!(red, enabled, "page {page}, key region {start}..{end}");
            }
            app.activate(Act::Power, R::default(), 0., 0.);
        }
    }
}

#[test]
fn native_layout() {
    let mut a = App::new(0);
    for (w, h) in [
        (744, 551),
        (999, 645),
        (1000, 620),
        (1366, 700),
        (1920, 960),
        (2560, 1440),
    ] {
        let mut canvas = Surface::new(w, h);
        for page in 1..6 {
            a.page = page;
            a.render(&mut canvas);
            if page != 3 && page != 5 {
                assert_eq!(
                    a.hits
                        .iter()
                        .filter(|hit| matches!(hit.act, Act::Key(_)))
                        .count(),
                    87
                );
            }
            for hit in a.hits.clone() {
                let b = hit.rect;
                assert!(
                    b.x >= 0.
                        && b.y >= 0.
                        && b.right() <= w as f32 + 1.
                        && b.bottom() <= h as f32 + 1.,
                    "{page}: {w} {h} {:?} {b:?}",
                    hit.act
                );
                if let Act::Select(list) = hit.act {
                    a.open_list(b, list);
                    let p = a.popup.take().unwrap();
                    assert!(p.bounds.y >= 0. && p.bounds.bottom() <= h as f32);
                }
            }
        }
    }
}
#[test]
#[ignore = "Diagnostic rendering to a temporary directory, no USB"]
fn native_render() -> std::io::Result<()> {
    use std::io::Write;
    let path = std::env::temp_dir().join("delta-frames");
    std::fs::create_dir_all(&path)?;
    for (w, h, page, tab, theme) in [
        (1920, 960, 1, 0, None),
        (1673, 879, 1, 0, None),
        (1366, 700, 1, 1, None),
        (1366, 700, 2, 0, None),
        (1366, 700, 4, 0, None),
        (744, 551, 3, 0, None),
        (744, 551, 5, 0, None),
        (1366, 700, 5, 0, None),
        (744, 551, 2, 0, None),
        (744, 551, 5, 0, Some((true, 2))),
        (1366, 700, 2, 0, Some((true, 2))),
        (1366, 700, 2, 0, Some((false, 1))),
    ] {
        let mut window = Window::new(0);
        let mut out = Surface::new(w, h);
        window.app.page = page;
        window.app.tab = tab;
        if let Some((light, preset)) = theme {
            window.app.appearance.light = light;
            window.app.appearance.preset = preset;
        }
        let area = r(0., 0., w as f32, h as f32).px();
        window.paint(out.dc, area, w, h);
        if w == 1920 {
            let a = &mut window.app;
            let b = a
                .hits
                .iter()
                .find(|v| v.act == Act::Select(List::Profile))
                .unwrap()
                .rect;
            for _ in 0..15 {
                a.click(b.cx(), b.cy());
                a.click(b.cx(), b.cy());
            }
            a.click(b.cx(), b.cy());
            let p = a.popup.as_mut().unwrap();
            assert!(!p.closing);
            let damage = p.bounds.inset(-2.).px();
            let mut times = vec![];
            for i in 0..240 {
                window.app.popup.as_mut().unwrap().start =
                    Instant::now() - Duration::from_millis((i % 24) * 7);
                let start = Instant::now();
                window.paint(out.dc, damage, w, h);
                unsafe {
                    GdiFlush();
                }
                times.push(start.elapsed().as_micros());
            }
            times.sort();
            println!(
                "Menu draw CPU, us: median {} p95 {} max {}",
                times[120], times[228], times[239]
            );
        }
        let name = match theme {
            Some((light, preset)) => format!("{w}-{page}-{}-{preset}.bmp", if light { "light" } else { "dark" }),
            None => format!("{w}-{page}.bmp"),
        };
        let mut file = std::fs::File::create(path.join(name))?;
        let n = (w * h * 4) as u32;
        file.write_all(b"BM")?;
        for field in [
            54 + n,
            0,
            54,
            40,
            w as u32,
            (-h) as u32,
            0x200001,
            0,
            n,
            0,
            0,
            0,
            0,
        ] {
            file.write_all(&field.to_le_bytes())?
        }
        let data = out.pixels();
        file.write_all(unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const u8, n as usize)
        })?;
    }
    Ok(())
}

#[test]
fn native_window_lifecycle() {
    // Exercise the same HWND and message handler as the release build, without showing it or opening USB.
    let hwnd = super::create_window();
    assert_ne!(hwnd, 0);
    super::WINDOW.with(|cell| *cell.borrow_mut() = Some(Window::new(hwnd)));
    unsafe {
        let mut size = Rect::default();
        assert_ne!(GetClientRect(hwnd, &mut size), 0);
        assert!(size.right > 0 && size.bottom > 0);
        super::window_proc(hwnd, 0x104, 115, 0);
        let mut msg: Msg = std::mem::zeroed();
        assert_ne!(PeekMessageW(&mut msg, hwnd, 16, 16, 1), 0);
        assert_eq!(msg.id, 16);
        DispatchMessageW(&msg);
        assert_eq!(GetClientRect(hwnd, &mut size), 0);
        PeekMessageW(&mut msg, 0, 18, 18, 1);
    }
    super::WINDOW.with(|cell| *cell.borrow_mut() = None);
}

#[test]
fn menu_finishes_after_a_delayed_frame() {
    let mut window = Window::new(0);
    let out = Surface::new(1000, 620);
    let area = r(0., 0., 1000., 620.).px();
    window.paint(out.dc, area, 1000, 620);
    let a = &mut window.app;
    let b = a
        .hits
        .iter()
        .find(|h| h.act == Act::Select(List::Profile))
        .unwrap()
        .rect;
    a.reduced = false;
    a.click(b.cx(), b.cy());
    let p = a.popup.as_mut().unwrap();
    p.start = Instant::now() - Duration::from_secs(1);
    assert!(p.animated());
    window.paint(out.dc, area, 1000, 620);
    assert!(!window.app.popup.as_ref().unwrap().animated());
    window.app.click(b.cx(), b.cy());
    let p = window.app.popup.as_mut().unwrap();
    p.start = Instant::now() - Duration::from_secs(1);
    assert!(p.animated());
    window.paint(out.dc, area, 1000, 620);
    assert!(window.app.popup.is_none());
}

#[test]
#[cfg(not(feature = "custom-keyboard"))]
#[ignore = "Hardware write test: explicitly select profile 3, exercise Win, then restore"]
fn profile3_win_roundtrip() -> Res<()> {
    let mut kb = Keyboard::open()?;
    let previous = std::env::var("DELTA_PREVIOUS_PROFILE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(active(&mut kb)?);
    let before = Profile::read(&mut kb, 3)?;
    let before = if let Ok(path) = std::env::var("DELTA_RESTORE_BACKUP") {
        before.import(&std::fs::read(path).map_err(|e| e.to_string())?)?
    } else {
        before
    };
    let backup = before.export()?;
    let path = std::env::temp_dir().join(format!("delta-profile3-{}.delta", std::process::id()));
    std::fs::write(&path, &backup).map_err(|e| e.to_string())?;
    println!("Backup: {}; previous profile: {previous}", path.display());
    let exercise = (|| {
        activate(&mut kb, 3)?;
        let mut current = Profile::read(&mut kb, 3)?;
        if current.export()? != backup {
            return Err("Profile changed before test".into());
        }
        for code in [483, 0, 483] {
            let next = current.edit(&format!("bind 0 17 {code} 1"))?;
            current.write(&mut kb, &next)?;
            current = Profile::read(&mut kb, 3)?;
            if current.export()? != next.export()? {
                return Err("Profile mismatch".into());
            }
            println!("Verified Win action {code:04X}");
        }
        Ok(())
    })();
    let restore: Res<()> = (|| {
        let live = Profile::read(&mut kb, 3)?;
        let mut target = live.clone();
        for byte in [25, 121] {
            target.blocks[1][byte] = before.blocks[1][byte];
        }
        if live.export()? != target.export()? {
            live.write(&mut kb, &target)?;
        }
        if Profile::read(&mut kb, 3)?.export()? != backup {
            return Err("Backup comparison failed".into());
        }
        println!("Profile 3 matches backup");
        Ok(())
    })();
    let switch = activate(&mut kb, previous);
    restore?;
    switch?;
    exercise
}

#[test]
#[cfg(not(feature = "custom-keyboard"))]
#[ignore = "Comprehensive profile 3 hardware write/read test with backup and restore"]
fn profile3_all_options() -> Res<()> {
    let mut kb = Keyboard::open()?;
    let previous = std::env::var("DELTA_PREVIOUS_PROFILE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(active(&mut kb)?);
    let before = Profile::read(&mut kb, 3)?;
    let before = if let Ok(path) = std::env::var("DELTA_RESTORE_BACKUP") {
        before.import(&std::fs::read(path).map_err(|e| e.to_string())?)?
    } else {
        before
    };
    let backup = before.export()?;
    let path = std::env::temp_dir().join(format!("delta-all-options-{}.delta", std::process::id()));
    std::fs::write(&path, &backup).map_err(|e| e.to_string())?;
    println!("Backup {}; active {previous}", path.display());
    let mut cases: Vec<(String, String)> = vec![];
    let slots: Vec<_> = crate::matrix::KEYS.iter().map(|k| k.id).collect();
    let mut actions = crate::matrix::CODES
        .iter()
        .copied()
        .filter(|&c| c != 0 && c != 100)
        .map(|c| 256 + c as u16)
        .collect::<Vec<_>>();
    actions.extend(MEDIA.iter().chain(FN.iter()).map(|(_, c)| *c));
    actions.extend(2305..=2311);
    actions.extend([0, 1281, 1290]);
    for mask in 1..16 {
        actions.push((224 + mask) * 256 + 4);
    }
    for layer in 0..2 {
        for (batch, codes) in actions.chunks(slots.len()).enumerate() {
            let cmd = codes
                .iter()
                .zip(&slots)
                .map(|(code, slot)| format!("bind {layer} {slot} {code} 1"))
                .collect::<Vec<_>>()
                .join("\n");
            cases.push((format!("bindings layer {layer} batch {batch}"), cmd));
        }
    }
    for repeats in [0, 1, 2, 255, 256] {
        cases.push((
            format!("macro repeats {repeats}"),
            format!("bind 0 9 1281 {repeats}\nbind 1 95 1290 {repeats}"),
        ));
    }
    for effect in 0..15 {
        for level in 0..5 {
            let mut cmd =
                format!("effect {effect} 0\nbrightness {effect} {level}\ncolor 255 40 77");
            if effect < 14 {
                cmd += &format!(
                    "\nspeed {effect} {}\nmulti {effect} {}",
                    level + 1,
                    if level % 2 == 0 { 0 } else { 8 }
                );
            }
            cases.push((format!("effect {effect} level {level}"), cmd));
        }
    }
    for slot in 0..5 {
        cases.push((
            format!("custom palette {slot}"),
            format!("effect 14 {slot}\nrgb {slot} 9 255 40 77\nrgb {slot} 95 0 255 120"),
        ));
    }
    for slot in 0..10 {
        cases.push((
            format!("macro slot {slot}"),
            format!("macro {slot} 4 1 50 4 0 32767"),
        ));
        cases.push((format!("clear macro {slot}"), format!("macro {slot}")));
    }
    for priority in 0..4 {
        cases.push((
            format!("snap priority {priority}"),
            format!("snap 1 {priority} 4 7"),
        ));
    }
    cases.push((
        "snap 20 groups".into(),
        format!("snap 1{}", " 0 4 7".repeat(20)),
    ));
    cases.push(("snap disable".into(), "snap 0".into()));
    for rate in 1..5 {
        for debounce in 0..4 {
            cases.push((
                format!("poll {rate} debounce {debounce}"),
                format!("settings {rate} {debounce}"),
            ));
        }
    }
    if let Ok(filter) = std::env::var("DELTA_TEST_FILTER") {
        cases.retain(|(name, _)| name.contains(&filter));
    }
    let mut failures = vec![];
    let exercise: Res<()> = (|| {
        activate(&mut kb, 3)?;
        for (name, commands) in &cases {
            let live = Profile::read(&mut kb, 3)?;
            let result: Res<()> = (|| {
                let next = live.edit(&commands.replace(
                    "\n", "
",
                ))?;
                live.write(&mut kb, &next)?;
                let read = Profile::read(&mut kb, 3)?;
                if read.export()? != next.export()? {
                    return Err(format!(
                        "Full profile differs: {:?}",
                        read.blocks
                            .iter()
                            .zip(next.blocks.iter())
                            .enumerate()
                            .flat_map(|(i, (a, b))| (8..256)
                                .filter(move |&j| a[j] != b[j])
                                .map(move |j| (i, j, b[j], a[j])))
                            .collect::<Vec<_>>()
                    ));
                }
                let exported = read.export()?;
                if read.import(&exported)?.export()? != exported {
                    return Err("Backup roundtrip differs".into());
                }
                Ok(())
            })();
            match result {
                Ok(()) => println!("PASS {name}"),
                Err(e) => {
                    println!("FAIL {name}: {e}");
                    failures.push(format!("{name}: {e}"));
                }
            }
        }
        Ok(())
    })();
    let restoration: Res<()> = (|| {
        activate(&mut kb, 3)?;
        for attempt in 0..8 {
            let live = Profile::read(&mut kb, 3)?;
            match live.write(&mut kb, &before) {
                Ok(()) => break,
                Err(e) => println!("Restore attempt {attempt}: {e}"),
            }
        }
        if Profile::read(&mut kb, 3)?.export()? != backup {
            return Err(format!(
                "RESTORE MISMATCH {:?}",
                Profile::read(&mut kb, 3)?
                    .export()?
                    .iter()
                    .zip(&backup)
                    .enumerate()
                    .filter(|(_, (a, b))| a != b)
                    .map(|(i, (a, b))| (i, *b, *a))
                    .collect::<Vec<_>>()
            ));
        }
        println!("RESTORED profile 3 and shared macros, exact backup match");
        Ok(())
    })();
    let activation = activate(&mut kb, previous);
    restoration?;
    activation?;
    exercise?;
    println!("{} cases, {} failures", cases.len(), failures.len());
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join(
            "
",
        ))
    }
}

#[test]
fn assignment_categories_restore_and_macro_edit_controls() {
    let mut a = App::new(0);
    let b = R::default();
    a.page = 1;
    a.selected = Some(17);
    for layer in 0..2 {
        a.layer = layer;
        for code in MEDIA
            .iter()
            .chain(FN.iter())
            .map(|(_, c)| *c)
            .chain(2305..=2311)
            .chain([0, 483, 1281, 1290, 57604])
        {
            a.activate(Act::Bind(code), b, 0., 0.);
            assert!(!a.error, "Rejected {code}");
            assert_eq!(a.binding(), code);
        }
        a.activate(Act::Default, b, 0., 0.);
        assert_eq!(a.binding(), 483);
        a.activate(Act::Bind(0), b, 0., 0.);
        let mut canvas = Surface::new(1366, 700);
        a.tab = 7;
        a.render(&mut canvas);
        assert!(a.hits.iter().any(|h| h.act == Act::Default));
    }
    a.page = 3;
    a.events.clear();
    a.edit_mode = 2;
    a.macro_key = 9;
    a.delay = 32767;
    a.activate(Act::Apply, b, 0., 0.);
    assert_eq!(a.events.len(), 1);
    a.edit_mode = 0;
    a.delay = 20;
    a.activate(Act::Apply, b, 0., 0.);
    assert_eq!(a.events[0][2], 20);
    a.edit_mode = 1;
    a.activate(Act::Apply, b, 0., 0.);
    assert_eq!(a.events.len(), 2);
    a.edit_mode = 3;
    a.activate(Act::Apply, b, 0., 0.);
    assert_eq!(a.events.len(), 1);
    a.activate(Act::Record, b, 0., 0.);
    a.keyboard(65, 0, true);
    a.lost_focus();
    assert_eq!(a.events.len(), 1);
    assert!(a.recording.is_none());
}

#[test]
fn live_palette_switch_changes_only_the_active_slot_and_effect() {
    let mut device = Mock::new();
    for slot in [4, 1, 0, 3, 2] {
        let old = device.state.clone();
        let next = old.select_palette(&mut device, slot).unwrap();
        assert_eq!(next.blocks, device.state.blocks);
        assert_eq!(next.blocks[0][9], 14);
        assert_eq!(next.blocks[0][53], slot as u8 + 1);
        assert_eq!(next.blocks[1..], old.blocks[1..]);
    }
    assert_eq!(device.writes, 15);
    let unchanged = device.state.clone();
    unchanged.select_palette(&mut device, 2).unwrap();
    assert_eq!(device.writes, 17);
    assert_eq!(device.state.blocks, unchanged.blocks);

    device.active = 3;
    assert!(device.state.clone().select_palette(&mut device, 0).is_err());
    assert_eq!(device.writes, 17);
}

#[test]
fn saving_a_palette_preserves_the_selected_custom_slot() {
    let mut device = Mock::new();
    let selected = device.state.clone().select_palette(&mut device, 4).unwrap();
    let next = selected.edit("rgb 1 27 255 255 255").unwrap();
    selected.write(&mut device, &next).unwrap();
    assert_eq!(device.state.blocks, next.blocks);
    assert_eq!(device.state.blocks[0][53], 5);
}

#[test]
fn profile_backup_restores_all_editable_data_and_reimport_writes_nothing() {
    let mut device = Mock::new();
    let original = device.state.clone();
    let mut source = original.edit(
        "bind 0 9 1281 256\nbind 1 27 1282 255\nbind 1 28 1283 0\n\
         bind 0 17 57604 1\nbind 1 18 61191 1\n\
         snap 1 0 4 7 3 26 22\neffect 14 4\nbrightness 14 3\nsettings 2 1"
    ).unwrap();
    for slot in 0..10 {
        source = source.edit(&format!("macro {slot} 7 1 32767 7 0 129")).unwrap();
    }
    for slot in 0..5 {
        source = source.edit(&format!("rgb {slot} 27 12 34 56")).unwrap();
    }
    // Unknown configuration bytes from a backup must not reach the device.
    source.blocks[0][86] = 255;
    let file = source.export().unwrap();
    assert_eq!(file.len(), BACKUP_SIZE);
    let imported = original.import(&file).unwrap();
    assert_eq!(imported.blocks[1..], source.blocks[1..]);
    source.blocks[0][86] = original.blocks[0][86];
    assert_eq!(imported.blocks[0], source.blocks[0]);
    original.write(&mut device, &imported).unwrap();
    let actual = Profile::read(&mut device, 2).unwrap();
    assert_eq!(actual.blocks, imported.blocks);
    let writes = device.writes;
    let imported_again = actual.import(&file).unwrap();
    actual.write(&mut device, &imported_again).unwrap();
    assert_eq!(device.writes, writes, "Identical imports must not write USB reports");
    assert_eq!(actual.export().unwrap(), imported_again.export().unwrap());
}

#[test]
fn profile_import_can_replace_or_clear_macros_and_special_bindings() {
    let mut device = Mock::new();
    let original = device.state.edit(
        "macro 0 4 1 1 4 0 1\nbind 0 9 1281 256\nbind 1 27 57604 1"
    ).unwrap();
    let source = original.edit(
        "macro 0\nbind 0 9 260 1\nbind 1 27 1282 5"
    ).unwrap();
    device.state = original.clone();
    let imported = original.import(&source.export().unwrap()).unwrap();
    assert_eq!(imported.blocks, source.blocks);
    original.write(&mut device, &imported).unwrap();
    assert_eq!(device.writes, 5); // Four binding/repeat reports and one macro slot.
    assert_eq!(Profile::read(&mut device, 2).unwrap().blocks, source.blocks);
}

#[test]
fn profile_import_validates_every_changed_macro_and_repeat_before_writing() {
    let mut device = Mock::new();
    let original = device.state.clone();
    let changed = original.edit("settings 2 1\nmacro 9 4 1 1 4 0 1").unwrap();
    for (block, byte, value) in [
        (25, 10, 255), // Unknown key code in an imported macro.
        (25, 10, 0),   // Delay without a key is not a terminator.
        (25, 19, 4),   // Nonzero event after a zero terminator.
        (3, 26, 1),   // Unknown repeat mode.
        (3, 26, 255), // Held mode must be FF FF, not FF 00.
        (4, 8, 255),  // First entry after the report boundary: layer 1, key 28.
        (1, 104 + 9, 255), // Unknown binding action.
        (0, 10, 255), // Unsupported brightness of an inactive effect.
    ] {
        let mut bad = changed.clone();
        bad.blocks[block][byte] = value;
        let file = bad.export().unwrap();
        assert!(original.import(&file).and_then(|next| original.write(&mut device, &next)).is_err(),
            "block {block}, byte {byte}, value {value}");
        assert_eq!(device.writes, 0);
        assert_eq!(device.state.blocks, original.blocks);
    }
}

#[test]
fn profile_import_supports_full_macros_and_repeat_table_boundaries() {
    let mut device = Mock::new();
    let original = device.state.clone();
    let mut source = original.edit(
        "bind 1 27 1281 255\nbind 1 28 1282 256\nbind 0 95 1283 0\nbind 1 95 1284 1"
    ).unwrap();
    source = source.edit(&format!("macro 0{}", " 4 1 32767".repeat(80))).unwrap();
    let imported = original.import(&source.export().unwrap()).unwrap();
    assert_eq!(imported.blocks, source.blocks);
    original.write(&mut device, &imported).unwrap();
    assert_eq!(device.writes, 5);
    let actual = Profile::read(&mut device, 2).unwrap();
    assert_eq!(actual.blocks, source.blocks);
}

#[test]
fn importing_rgb_with_a_builtin_effect_preserves_config_and_is_idempotent() {
    let mut device = Mock::new();
    let original = device.state.clone();
    let source = original.edit("rgb 1 27 1 2 3").unwrap();
    let file = source.export().unwrap();
    let imported = original.import(&file).unwrap();
    original.write(&mut device, &imported).unwrap();
    assert_eq!(device.writes, 3); // Both colors and restore the slot changed by firmware.
    let actual = Profile::read(&mut device, 2).unwrap();
    assert_eq!(actual.blocks, source.blocks);
    actual.write(&mut device, &actual.import(&file).unwrap()).unwrap();
    assert_eq!(device.writes, 3);
}

#[test]
fn profile_import_writes_only_the_changed_macro_slot() {
    let mut device = Mock::new();
    let original = device.state.clone();
    let source = original.edit("macro 7 4 1 0 4 0 32767").unwrap();
    let imported = original.import(&source.export().unwrap()).unwrap();
    original.write(&mut device, &imported).unwrap();
    assert_eq!(device.writes, 1);
    assert_eq!(Profile::read(&mut device, 2).unwrap().blocks, source.blocks);
}

#[test]
fn profile_backup_can_restore_to_another_profile_without_switching_it() {
    let mut device = Mock::new();
    let mut source = device.state.edit("bind 0 9 57604 1\nmacro 0 4 1 1 4 0 1").unwrap();
    source.p = 1;
    for (block, section) in source.blocks.iter_mut().zip(sections(1)) {
        block[1..5].copy_from_slice(&section.0);
        block[1] |= 128;
    }
    device.state.p = 3;
    device.active = 3;
    for (block, section) in device.state.blocks.iter_mut().zip(sections(3)) {
        block[1..5].copy_from_slice(&section.0);
        block[1] |= 128;
    }
    let original = Profile::read(&mut device, 3).unwrap();
    let imported = original.import(&source.export().unwrap()).unwrap();
    assert_eq!(imported.p, 3);
    for (block, original) in imported.blocks.iter().zip(&original.blocks) {
        assert_eq!(&block[..8], &original[..8]);
    }
    original.write(&mut device, &imported).unwrap();
    assert_eq!(device.active, 3);
    assert_eq!(device.writes, 5);
    assert_eq!(Profile::read(&mut device, 3).unwrap().export().unwrap(), source.export().unwrap());
}

#[test]
fn writes_ignore_report_headers_and_unused_payload_padding() {
    let mut device = Mock::new();
    let original = device.state.clone();
    let mut next = original.clone();
    for (block, section) in next.blocks.iter_mut().zip(sections(2)) {
        block[1] ^= 128;
        if section.1 < 248 { block[255] = 42; }
    }
    next.blocks[7][200] = 42; // Blue reports have only 96 payload bytes.
    original.write(&mut device, &next).unwrap();
    assert_eq!(device.writes, 0);
    assert_eq!(device.state.blocks, original.blocks);
}

#[test]
fn settings_page_has_language_and_settings_actions_without_keyboard_preview() {
    let mut app = App::new(0);
    app.activate(Act::Page(2), R::default(), 0., 0.);
    app.activate(Act::Page(5), R::default(), 0., 0.);
    for (width, height) in [(900, 600), (1440, 900)] {
        let mut surface = Surface::new(width, height);
        app.render(&mut surface);
        assert!(app.board_bounds.w == 0.);
        assert!(!app.hits.iter().any(|hit| matches!(hit.act, Act::Key(_))));
        let sidebar_profile = app.hits.iter().find(|hit| hit.act == Act::Select(List::Profile));
        assert_eq!(sidebar_profile.is_some(), width >= 1000);
        if let Some(profile) = sidebar_profile {
            assert!(profile.rect.x > width as f32 * 0.7);
        }
        let close = app.hits.iter().find(|hit| hit.tip == "Close settings").unwrap();
        assert_eq!(close.act, Act::Page(2));
        assert!(close.rect.y < 145. && close.rect.x > width as f32 * 0.6);
        if let Some(profile) = sidebar_profile {
            assert!(close.rect.right() < profile.rect.x);
        }
        let actions = [
            Act::Select(List::Language), Act::Select(List::Poll), Act::Select(List::Debounce),
            Act::ApplySettings, Act::ImportSettings, Act::ExportSettings, Act::ResetSettings,
            Act::Read, Act::Activate,
        ];
        let controls = actions.map(|action| {
            app.hits.iter().rev().find(|hit| hit.act == action).unwrap().rect
        });
        for pair in controls.windows(2) {
            assert_eq!(pair[0].x, pair[1].x);
            assert_eq!(pair[0].w, pair[1].w);
            assert!(pair[0].bottom() < pair[1].y);
        }
        assert!(controls[8].bottom() < height as f32);
        let apply = controls[3];
        let pixel = surface.pixels()[apply.cy() as usize * width as usize + apply.x as usize + 8];
        assert_eq!(pixel & 0x00ffffff, 0x2d3034);
    }
    let close = app.hits.iter().find(|hit| hit.tip == "Close settings").unwrap().clone();
    app.activate(close.act, close.rect, close.rect.cx(), close.rect.cy());
    assert_eq!(app.page, 2);
}

#[test]
#[ignore = "Persists the language selection to the test Windows account"]
fn apply_language_updates_the_running_application() {
    let mut app = App::new(0);
    app.settings.language = 1;
    app.activate(Act::ApplySettings, R::default(), 0., 0.);
    assert!(!app.error, "{}", app.status);
    assert_eq!(crate::i18n::tr("Lighting"), "Oświetlenie");
    assert_eq!(app.settings.language, 1);
}

#[test]
fn motion_is_bounded_and_reduced_motion_skips_intermediate_frames() {
    assert_eq!(settle(0.), 0.);
    assert_eq!(settle(1.), 1.);
    for i in 1..=100 {
        let t = i as f32 / 100.;
        assert!(settle(t) >= settle(t - 0.01));
        assert!(settle(t) <= 1.);
    }
    let mut window = Window::new(0);
    let out = Surface::new(1000, 620);
    let area = r(0., 0., 1000., 620.).px();
    window.app.reduced = true;
    window.paint(out.dc, area, 1000, 620);
    window.app.activate(Act::Page(2), R::default(), 0., 0.);
    window.paint(out.dc, area, 1000, 620);
    assert!(window.reveal.is_none());
    let a = &mut window.app;
    let profile = a.hits.iter().find(|h| h.act == Act::Select(List::Profile)).unwrap().rect;
    a.open_list(profile, List::Profile);
    assert_eq!(a.popup.as_ref().unwrap().amount(), 1.);
    a.close_list();
    assert_eq!(a.popup.as_ref().unwrap().amount(), 0.);
}

#[test]
fn inspector_transition_uses_current_hits_and_keeps_keyboard_interactive() {
    let mut window = Window::new(0);
    window.app.activate(Act::Page(1), R::default(), 0., 0.);
    let out = Surface::new(1000, 620);
    let area = r(0., 0., 1000., 620.).px();
    window.app.reduced = false;
    window.paint(out.dc, area, 1000, 620);
    window.app.activate(Act::Page(2), R::default(), 0., 0.);
    window.paint(out.dc, area, 1000, 620);
    assert!(window.reveal.is_some());
    let key = key_rect(&window.app, 17);
    window.app.click(key.cx(), key.cy());
    assert_eq!(window.app.selected, Some(17));
    window.paint(out.dc, area, 1000, 620);
    assert!(window.reveal.is_none());
    assert_eq!(key_rect(&window.app, 17), key);
}

#[test]
fn tab_visits_each_action_once_even_when_a_page_has_shortcuts() {
    let mut a = App::new(0);
    a.render(&mut Surface::new(1366, 700));
    let mut visited = vec![];
    for _ in 0..=a.hits.len() {
        assert!(a.keyboard(9, 0, true));
        let action = a.focus.unwrap();
        if visited.contains(&action) {
            assert_eq!(action, visited[0]);
            break;
        }
        visited.push(action);
    }
    assert!(a.hits.iter().all(|hit| visited.contains(&hit.act)));
}

#[test]
fn resizing_past_1440_keeps_the_keyboard_in_place() {
    let mut a = App::new(0);
    a.render(&mut Surface::new(1439, 840));
    let before = a.board_bounds;
    a.render(&mut Surface::new(1440, 840));
    assert!((a.board_bounds.cx() - before.cx()).abs() < 2.);
    assert!((a.board_bounds.w - before.w).abs() < 2.);
}

#[test]
fn pressed_keycap_moves_without_moving_its_hit_target() {
    let mut app = App::new(0);
    app.brightness_percent[14] = 0;
    let mut canvas = Surface::new(1366, 700);
    app.render(&mut canvas);
    let cap = key_rect(&app, 17);
    let pixel = |canvas: &mut Surface, offset: f32| {
        let x = cap.cx() as usize;
        let y = (cap.y + cap.h * offset) as usize;
        canvas.pixels()[y * 1366 + x] & 0xffffff
    };
    // Between the resting face (11%) and the depressed face (21%).
    let top = pixel(&mut canvas, 0.16);
    app.held[17] = true;
    app.render(&mut canvas);
    assert_eq!(key_rect(&app, 17), cap);
    assert_ne!(pixel(&mut canvas, 0.16), top);
    assert_eq!(pixel(&mut canvas, 0.72), 0x19191c);
}

#[test]
fn rgb_preview_repaints_without_modifying_profile_or_hit_regions() {
    let mut app = App::new(0);
    let mut canvas = Surface::new(1366, 700);
    app.edit("effect 0 0\nspeed 0 2\nmulti 0 8".into());
    app.reduced = false;
    assert!(app.rgb_animates());
    app.rgb_phase = Some(0.);
    app.render(&mut canvas);
    let cap = key_rect(&app, 17);
    let sample = (cap.y.round() as usize * 1366) + cap.cx() as usize;
    let first = canvas.pixels()[sample];
    let blocks = app.profile.blocks.clone();
    app.rgb_phase = Some(1.);
    app.render_rgb_frame(&mut canvas);
    assert_ne!(canvas.pixels()[sample], first);
    assert_eq!(key_rect(&app, 17), cap);
    assert_eq!(app.profile.blocks, blocks);
    app.reduced = true;
    assert!(!app.rgb_animates());
}

#[test]
fn only_labels_that_overflow_are_registered_for_expansion() {
    let mut canvas = Surface::new(400, 200);
    let anchor = r(12., 12., 40., 24.);
    canvas.text(anchor, "A long label that must be truncated", 16., 0xffffff, false, false);
    canvas.text(r(12., 40., 250., 24.), "Fits", 16., 0xffffff, false, false);
    assert_eq!(canvas.overflow.len(), 1);
    let label = canvas.overflow.pop().unwrap();
    assert_eq!(label.anchor, anchor);
    canvas.expanded_text(&label, 1.);
    assert_ne!(canvas.pixels()[24 * 400 + 60], 0);
}

#[test]
fn settings_controls_update_visible_tabs_in_both_layouts() {
    let mut app = App::new(0);
    assert_eq!(app.page, 2);
    app.activate(Act::Page(5), R::default(), 0., 0.);
    app.activate(Act::MovePage(4, false), R::default(), 0., 0.);
    app.activate(Act::TogglePage(2), R::default(), 0., 0.);

    for (width, height) in [(744, 551), (1366, 700)] {
        app.render(&mut Surface::new(width, height));
        let pages: Vec<_> = app.hits.iter().filter_map(|hit| {
            match hit.act {
                Act::Page(page) if hit.tip != "Close settings" => Some(page),
                _ => None,
            }
        }).collect();
        assert_eq!(pages, [1, 4, 3, 5]);
        assert_eq!(app.hits.iter().find(|hit| hit.tip == "Close settings").unwrap().act, Act::Page(1));
    }
    app.activate(Act::Page(2), R::default(), 0., 0.);
    assert_eq!(app.page, 5);
    app.activate(Act::ResetNavigation, R::default(), 0., 0.);
    assert!(app.navigation.visible(2));
}

#[test]
fn appearance_changes_through_settings_without_editing_keyboard_profile() {
    let mut app = App::new(0);
    assert_eq!(app.navigation.pages().collect::<Vec<_>>(), [2, 1, 3, 4, 5]);
    app.activate(Act::Page(5), R::default(), 0., 0.);
    let mut canvas = Surface::new(744, 551);
    app.render(&mut canvas);
    let initial_bg = canvas.pixels()[0] & 0xffffff;
    let profile = app.profile.blocks.clone();

    let mut choose_next = |app: &mut App, list| {
        let control = app.hits.iter().find(|hit| hit.act == Act::Select(list)).unwrap().rect;
        app.click(control.cx(), control.cy());
        app.keyboard(40, 0, true);
        app.keyboard(13, 0, true);
        app.render(&mut canvas);
    };
    choose_next(&mut app, List::AppearanceMode);
    choose_next(&mut app, List::ColorPreset);

    assert!(app.appearance.light);
    assert_eq!(app.appearance.preset, 1);
    assert_eq!(app.profile.blocks, profile);
    assert_eq!(canvas.pixels()[0] & 0xffffff, app.appearance.palette().panel);
    assert_ne!(canvas.pixels()[0] & 0xffffff, initial_bg);
}

#[test]
fn single_instance_guard_blocks_duplicates_until_exit() {
    let name = format!(r"Local\DeltaUI.Test.{}", std::process::id());
    let first = crate::claim_instance(&name).unwrap().unwrap();
    assert!(crate::claim_instance(&name).unwrap().is_none());
    drop(first);
    assert!(crate::claim_instance(&name).unwrap().is_some());
}

#[test]
fn preview_tracks_chords_repeats_and_releases_by_device() {
    let mut a = App::new(0);
    a.device_change(42, true);
    a.preview_key(Some(11), 65, 0, true);
    assert!(!a.held[9]);
    a.preview_key(Some(42), 65, 0, true);
    assert!(a.held[9]);
    let pulse = a.key_pulse[9];
    a.dirty = false;
    a.preview_key(Some(42), 65, 0, true);
    assert!(!a.dirty);
    assert_eq!(a.key_pulse[9], pulse);
    a.preview_key(Some(42), 65, 0, false);
    assert!(!a.held[9]);

    for (vk, flags) in [(17, 0), (16, 54 << 16), (39, 1 << 24), (65, 0)] {
        a.preview_key(Some(42), vk, flags, true);
    }
    a.lost_focus();
    a.device_change(11, false);
    assert!(!a.disconnected && a.plug_motion.is_none());
    assert!([11, 70, 82, 9].iter().all(|&i| a.held[i]));
    a.preview_key(Some(42), 17, 0, false);
    assert!(!a.held[11] && a.held[70] && a.held[82] && a.held[9]);
}

#[test]
fn unplug_during_hold_extinguishes_board_and_reconnect_restores_it() {
    let mut a = App::new(0);
    a.reduced = false;
    a.device_change(42, true);
    a.edit("effect 5 0\ncolor 255 0 0\nmulti 5 0".into());
    let mut canvas = Surface::new(1366, 700);
    a.render(&mut canvas);
    let b = a.board_bounds;
    let pitch = b.w / 19.44;
    let x = (b.x + 9.87 * pitch) as usize;
    let gap = (b.y - 0.26 * pitch) as usize * 1366 + x;
    let tip = (b.y - 0.64 * pitch) as usize * 1366 + x;
    let cap = key_rect(&a, 9);
    let led = cap.y.round() as usize * 1366 + cap.cx() as usize;
    let lit = canvas.pixels()[led];
    let connected = canvas.pixels()[gap];
    a.preview_key(Some(42), 65, 0, true);
    a.device_change(42, false);
    assert!(a.disconnected && a.plug_motion.is_some());
    assert!(a.held.iter().all(|&v| !v) && a.key_pulse.iter().all(Option::is_none));
    a.preview_key(Some(42), 65, 0, true);
    a.keyboard(65, 0, true);
    assert!(!a.held[9]);
    a.render(&mut canvas);
    let dark = canvas.pixels()[led];
    assert_ne!(dark, lit);
    a.plug_motion.as_mut().unwrap().0 -= std::time::Duration::from_millis(250);
    a.advance_plug();
    a.render(&mut canvas);
    assert_eq!(a.board_bounds, b);
    assert_eq!(canvas.pixels()[led], dark);
    assert_eq!(a.plug_offset, 1.);
    let bg = canvas.ui.bg;
    assert_eq!(canvas.pixels()[gap], bg);
    assert_ne!(canvas.pixels()[tip], bg);
    a.device_change(73, true);
    a.plug_motion.as_mut().unwrap().0 -= std::time::Duration::from_millis(250);
    a.advance_plug();
    a.render(&mut canvas);
    assert_eq!(a.plug_offset, 0.);
    assert_eq!(canvas.pixels()[gap], connected);
    assert_eq!(canvas.pixels()[led], lit);
    a.preview_key(Some(73), 65, 0, true);
    assert!(a.held[9]);
}
