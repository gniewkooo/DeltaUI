use crate::i18n::message;
use crate::{
    draw::*,
    hid::Keyboard,
    matrix::*,
    protocol::{self, Profile, Res},
    win::*,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc::{channel, Receiver, TryRecvError},
    time::Instant,
};
pub const PAGES: [&str; 6] = [
    "Home",
    "Assignment",
    "Lighting",
    "Macro",
    "SNAP TAP",
    "Settings",
];
pub const EFFECTS: [&str; 15] = [
    "Wave",
    "Color cycle",
    "Random",
    "Breathing",
    "Trail",
    "Solid color",
    "Spiral",
    "Star",
    "River",
    "Ripple",
    "Reactive",
    "Flash",
    "Sine wave",
    "Rain",
    "Custom effect",
];
pub const MEDIA: [(&str, u16); 11] = [
    ("Media player", 768),
    ("Play / Pause", 769),
    ("Volume up", 771),
    ("Volume down", 772),
    ("Stop", 773),
    ("Previous track", 774),
    ("Next track", 775),
    ("Homepage", 776),
    ("Explorer", 783),
    ("Calculator", 784),
    ("Mail", 785),
];
pub const MOUSE: [&str; 7] = [
    "Left Click",
    "Right Click",
    "Middle Click",
    "Back",
    "Forward",
    "Scroll up",
    "Scroll down",
];
pub const FN: [(&str, u16); 3] = [
    ("Fn", 1536),
    ("Next profile", 2048),
    ("Previous profile", 2052),
];
pub const MODS: [&str; 4] = ["Ctrl", "Shift", "Alt", "Win"];
pub const BASIC: [u32; 9] = [
    0xd96146, 0xbf4dcf, 0xe2aa4f, 0xa79425, 0x59bc6b, 0x5095c3, 0x476dd2, 0x5942bb, 0xeaeaea,
];
pub fn key_name(code: u8) -> String {
    if code == 0 {
        return "–".into();
    }
    CODES
        .iter()
        .position(|&n| n == code)
        .map(|i| LABELS[i].into())
        .unwrap_or_else(|| message("Code {}", &[&code]))
}
pub fn description(code: u16) -> String {
    let low = code as u8;
    match code >> 8 {
        1 => key_name(low),
        5 => message("Macro {}", &[&low]),
        9 if (1..=7).contains(&low) => MOUSE[low as usize - 1].into(),
        225..=239 => {
            let mut result = String::new();
            for (i, m) in MODS.iter().enumerate() {
                if (code >> 8) & (1 << i) != 0 {
                    result += m;
                    result += " + "
                }
            }
            result + &key_name(low)
        }
        _ if code == 0 => "Disabled".into(),
        _ => MEDIA
            .iter()
            .chain(FN.iter())
            .find(|(_, n)| *n == code)
            .map(|(s, _)| s.to_string())
            .unwrap_or_else(|| message("Code {}", &[&code])),
    }
}
pub fn demo(p: u8) -> Profile {
    let mut b = vec![[0u8; 256]; 26];
    b[0][8] = 4;
    b[0][9] = 14;
    b[0][53] = 1;
    b[0][10..25].fill(4);
    b[0][25..38].fill(2);
    b[0][75] = 255;
    for k in KEYS {
        let i = k.id;
        for data in &mut b[1..3] {
            data[8 + i] = CODES[i];
            data[104 + i] = if i == 71 { 6 } else { 1 };
        }
        for n in 0..5 {
            let c = if i == 9 {
                255
            } else {
                hsv(
                    (i * 137 + n * 48 + p as usize * 10) as f32 / 360.,
                    0.85,
                    0.96,
                )
            };
            let j = 6 + 2 * n;
            b[j][8 + i] = (c >> 16) as u8;
            b[j][104 + i] = (c >> 8) as u8;
            b[j + 1][8 + i] = c as u8;
        }
    }
    b[5][9..12].copy_from_slice(&[0, 4, 7]);
    Profile { p, blocks: b }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Profile,
    Effect,
    Palette,
    Speed,
    AssignMacro,
    Repeat,
    Shortcut,
    Slot,
    Mode,
    Action,
    Direction,
    MacroKey,
    Mouse,
    Priority(usize),
    Poll,
    Debounce,
    Language,
    Theme,
    Accent,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Number {
    Channel(usize),
    Delay,
    Count,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Page(usize),
    Key(usize),
    Select(List),
    Num(Number),
    Tab(usize),
    Area(usize),
    Layer,
    Save,
    ApplySettings,
    ImportSettings,
    ExportSettings,
    ResetSettings,
    Read,
    Import,
    Export,
    Activate,
    Info,
    Bind(u16),
    Default,
    Mod(usize),
    Shortcut,
    AssignMacro,
    Power,
    Brightness,
    Hue,
    Square,
    Swatch(usize),
    Multi,
    Enable,
    NewPair,
    Pair(usize),
    Target(usize),
    DeletePair(usize),
    Record,
    Stop,
    Clear,
    Apply,
    Event(usize),
    Scroll(i32),
    MouseBinding,
    AccentPreset(usize),
}
impl Act {
    pub fn allowed_offline(self) -> bool {
        matches!(self, Self::Page(_) | Self::Read | Self::Info | Self::ApplySettings
            | Self::AccentPreset(_) | Self::Select(List::Language | List::Theme | List::Accent))
    }
}
#[derive(Clone)]
pub struct Hit {
    pub rect: R,
    pub act: Act,
    pub tip: String,
}
pub struct Popup {
    pub anchor: R,
    pub bounds: R,
    pub list: List,
    pub items: Vec<String>,
    pub selected: usize,
    pub hover: usize,
    pub top: usize,
    pub rows: usize,
    pub up: bool,
    pub start: Instant,
    pub closing: bool,
    pub settled: bool,
    pub from: f32,
    pub reduced: bool,
}
impl Popup {
    pub fn progress(&self) -> f32 {
        if self.reduced {
            return if self.closing { 0. } else { 1. };
        }
        let v = self.start.elapsed().as_secs_f32();
        if self.closing {
            (self.from - v / 0.1).max(0.)
        } else {
            (self.from + v / 0.145).min(1.)
        }
    }
    pub fn amount(&self) -> f32 {
        1. - (1. - self.progress()).powi(3)
    }
    pub fn animated(&self) -> bool {
        // Keep requesting frames until the final state has actually been painted.
        !self.settled
    }
    pub fn move_to(&mut self, n: usize) {
        self.hover = n.min(self.items.len() - 1);
        self.top = self
            .top
            .min(self.hover)
            .max((self.hover + 1).saturating_sub(self.rows));
    }
    pub fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        if self.closing || !self.bounds.has(x, y) {
            return None;
        }
        let idx = self.top
            + (((y - self.bounds.y) / self.bounds.h * self.rows as f32) as usize)
                .min(self.rows - 1);
        Some(idx)
    }
}
pub enum Job {
    Init,
    Read(u8),
    Save(Profile, Profile),
    Activate(u8),
    SelectPalette(Profile, usize),
    Settings(Profile, crate::settings::Settings),
    Import(Profile, PathBuf),
    Export(u8, PathBuf),
}
pub(crate) enum Update {
    None,
    Full(Profile),
    Palette { effect: u8, slot: u8 },
    Settings { rate: u8, debounce: u8 },
}
type Outcome = Res<(Update, String)>;
pub(crate) fn save_file(path: &Path, extension: &str, data: &[u8]) -> Res<()> {
    if !crate::settings::regular_path(path) || !path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case(extension)) {
        return Err("Select a file with the expected extension.".into());
    }
    use std::io::Write;
    let tmp = path.with_extension(format!("{extension}.{}.tmp", std::process::id()));
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = out.write_all(data).and_then(|_| out.sync_all());
    drop(out);
    if let Err(e) = result.and_then(|_| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    Ok(())
}
impl Job {
    fn execute(self) -> Outcome {
        let mut kb = Keyboard::open()?;
        let (p, message) = match self {
            Job::Init => (protocol::active(&mut kb)?, ""),
            Job::Read(p) => (p, "Profile loaded"),
            Job::Activate(p) => {
                protocol::activate(&mut kb, p)?;
                return Ok((Update::None, message("Profile {} activated", &[&p])));
            }
            Job::SelectPalette(old, i) => {
                let next = old.select_palette(&mut kb, i)?;
                return Ok((
                    Update::Palette { effect: next.blocks[0][9], slot: next.blocks[0][53] },
                    message("Cust{} active on the keyboard", &[&(i + 1)]),
                ));
            }
            Job::Settings(old, settings) => {
                let next = old.edit(&format!("settings {} {}", settings.rate, settings.debounce))?;
                old.write(&mut kb, &next)?;
                return Ok((Update::Settings { rate: settings.rate, debounce: settings.debounce },
                    "Settings applied.".into()));
            }
            Job::Save(old, new) => {
                old.write(&mut kb, &new)?;
                (old.p, "Saved and verified via USB")
            }
            Job::Export(p, path) => {
                let file = Profile::read(&mut kb, p)?.export()?;
                save_file(&path, "delta", &file)?;
                return Ok((Update::None, "Backup exported".into()));
            }
            Job::Import(old, path) => {
                let file = crate::settings::read_bounded(&path, protocol::BACKUP_SIZE)?;
                let next = old.import(&file)?;
                old.write(&mut kb, &next)?;
                (old.p, "Backup imported and verified")
            }
        };
        Ok((Update::Full(Profile::read(&mut kb, p)?), message.into()))
    }
}
pub struct KeySelection {
    pub start: (f32, f32),
    pub rect: R,
    pub base: [bool; 96],
    pub moved: bool,
}
pub struct App {
    pub settings: crate::settings::Settings,
    pub appearance: crate::theme::Appearance,
    pub settings_hardware_staged: bool,
    pub window: H,
    pub profile: Profile,
    pub original: Option<Profile>,
    pub device_connected: bool,
    pub presence_seen: Option<bool>,
    pub presence_pending: Option<Receiver<Res<bool>>>,
    pub page: usize,
    pub page_before_settings: usize,
    pub tab: usize,
    pub area: usize,
    pub layer: usize,
    pub selected: Option<usize>,
    pub lighting_keys: Option<[bool; 96]>,
    pub selection_drag: Option<KeySelection>,
    pub board_bounds: R,
    pub mini_board_bounds: R,
    pub preview_start: Instant,
    pub preview_press: Option<(usize, Instant)>,
    pub preview_focused: bool,
    pub preview_minimized: bool,
    pub scheme: usize,
    pub hsv: [f32; 3],
    pub brightness_percent: [u8; EFFECTS.len()],
    pub last_brightness: u8,
    pub assigned: usize,
    pub repeats: u16,
    pub modifiers: u16,
    pub shortcut: usize,
    pub slot: usize,
    pub event: Option<usize>,
    pub edit_mode: usize,
    pub mouse: bool,
    pub mouse_id: usize,
    pub direction: usize,
    pub macro_key: usize,
    pub delay: u16,
    pub pairs: Vec<[u8; 3]>,
    pub group: usize,
    pub target: usize,
    pub enabled: bool,
    pub scroll: usize,
    pub visible: usize,
    pub recording: Option<(usize, Instant)>,
    pub held: [bool; 96],
    pub events: Vec<[u16; 3]>,
    pub status: String,
    pub error: bool,
    pub pending: Option<Receiver<Outcome>>,
    pub busy: &'static str,
    pub hits: Vec<Hit>,
    pub hover: Option<Act>,
    pub focus: Option<Act>,
    pub drag: Option<(Act, R)>,
    pub popup: Option<Popup>,
    pub input: Option<(Number, String)>,
    pub w: f32,
    pub h: f32,
    pub s: f32,
    pub reduced: bool,
    pub dirty: bool,
    pub tip: Option<(String, R)>,
}
impl App {
    pub fn new(window: H) -> Self {
        let mut animation = 1;
        unsafe {
            SystemParametersInfoW(0x1042, 0, &mut animation, 0);
        }
        let mut a = Self {
            window,
            profile: demo(2),
            original: None,
            device_connected: false,
            presence_seen: None,
            presence_pending: None,
            settings: crate::settings::Settings::defaults(crate::i18n::current()),
            appearance: if window == 0 { crate::theme::Appearance::default() } else {
                crate::theme::Appearance::from_dword(crate::i18n::preference("Appearance").unwrap_or(0))
            },
            settings_hardware_staged: false,
            page: 1,
            page_before_settings: 1,
            tab: 0,
            area: 0,
            layer: 0,
            selected: None,
            lighting_keys: None,
            selection_drag: None,
            board_bounds: R::default(),
            mini_board_bounds: R::default(),
            preview_start: Instant::now(),
            preview_press: None,
            preview_focused: false,
            preview_minimized: false,
            scheme: 0,
            hsv: [0.66, 1., 1.],
            brightness_percent: [100; EFFECTS.len()],
            last_brightness: 100,
            assigned: 0,
            repeats: 1,
            modifiers: 1,
            shortcut: 9,
            slot: 0,
            event: None,
            edit_mode: 0,
            mouse: false,
            mouse_id: 0,
            direction: 0,
            macro_key: 9,
            delay: 1,
            pairs: vec![],
            group: 0,
            target: 1,
            enabled: false,
            scroll: 0,
            visible: 1,
            recording: None,
            held: [false; 96],
            events: vec![],
            status: String::new(),
            error: false,
            pending: None,
            busy: "",
            hits: vec![],
            hover: None,
            focus: None,
            drag: None,
            popup: None,
            input: None,
            w: 0.,
            h: 0.,
            s: 1.,
            reduced: animation == 0,
            dirty: true,
            tip: None,
        };
        a.unpack();
        a
    }
    pub fn palette(&self) -> crate::theme::Palette {
        self.appearance.palette()
    }
    pub fn set_appearance(&mut self, appearance: crate::theme::Appearance) {
        let appearance = crate::theme::Appearance::from_dword(appearance.dword());
        if self.window != 0 {
            if let Err(error) = crate::i18n::set_preference("Appearance", appearance.dword()) {
                self.note(error, true);
                return;
            }
            // Only the title-bar appearance of this window is changed.
            let dark = i32::from(!appearance.light);
            unsafe { DwmSetWindowAttribute(self.window, 20, &dark, 4); }
        }
        self.appearance = appearance;
        self.dirty = true;
    }
    pub fn online(&self) -> bool {
        self.device_connected && self.original.is_some()
    }
    pub fn changed(&self) -> bool {
        self.original
            .as_ref()
            .is_some_and(|p| p.blocks != self.profile.blocks)
            || self.incomplete()
    }
    pub fn incomplete(&self) -> bool {
        self.pairs.iter().any(|g| g[1] == 0 || g[2] == 0)
    }
    pub fn unpack(&mut self) {
        self.preview_start = Instant::now();
        self.preview_press = None;
        let cfg = self.profile.blocks[0];
        if self.online() && !self.settings_hardware_staged {
            self.settings.rate = cfg[8];
            self.settings.debounce = cfg[88];
        }
        for (i, percent) in self.brightness_percent.iter_mut().enumerate() {
            *percent = cfg[10 + i].min(4) * 25;
        }
        self.scheme = cfg[53].clamp(1, 5) as usize - 1;
        self.pairs = self.profile.blocks[5][9..69]
            .chunks_exact(3)
            .take_while(|g| g[1] != 0)
            .map(|g| [g[0], g[1], g[2]])
            .collect();
        self.enabled = self.profile.blocks[5][8] != 0;
        self.group = 0;
        self.target = 1;
        self.layer = 0;
        self.tab = 0;
        self.selected = None;
        self.lighting_keys = None;
        self.selection_drag = None;
        self.scroll = 0;
        self.read_events();
        self.sync_color();
    }
    pub fn read_events(&mut self) {
        self.events = self.profile.blocks[16 + self.slot][8..248]
            .chunks_exact(3)
            .take_while(|v| v[2] != 0)
            .map(|v| {
                [
                    v[2] as u16,
                    (v[0] >> 7) as u16,
                    ((v[0] & 127) as u16) * 256 + v[1] as u16,
                ]
            })
            .collect();
        self.event = None;
        self.scroll = 0;
    }
    pub fn start(&mut self, job: Job) {
        if self.pending.is_some() || self.recording.is_some()
            || (!self.device_connected && !matches!(&job, Job::Init | Job::Read(_))) {
            return;
        }
        self.busy = match job {
            Job::Save(..) | Job::Import(..) | Job::Settings(..) => "Saving…",
            Job::Activate(_) => "Activating…",
            Job::SelectPalette(..) => "Switching lighting…",
            _ => "Reading USB…",
        };
        let (send, recv) = channel();
        self.pending = Some(recv);
        let h = self.window;
        std::thread::spawn(move || {
            let _ = send.send(job.execute());
            unsafe {
                PostMessageW(h, 0x8001, 0, 0);
            }
        });
        self.dirty = true;
    }
    pub fn start_presence_check(&mut self) {
        if self.window == 0 || self.presence_pending.is_some() || self.pending.is_some() {
            return;
        }
        let (send, receive) = channel();
        self.presence_pending = Some(receive);
        let h = self.window;
        std::thread::spawn(move || {
            let _ = send.send(Keyboard::present());
            unsafe { PostMessageW(h, 0x8002, 0, 0); }
        });
    }
    pub fn finish_presence(&mut self) {
        let Some(rx) = self.presence_pending.take() else { return; };
        match rx.try_recv() {
            Ok(Ok(present)) => {
                // A job begun after this probe may have a newer connection state.
                if self.pending.is_none() { self.observe_presence(present); }
            }
            Err(TryRecvError::Empty) => self.presence_pending = Some(rx),
            _ => {} // A failed enumeration is not evidence of disconnection.
        }
    }
    pub fn observe_presence(&mut self, present: bool) {
        let previous = self.presence_seen.replace(present);
        if !present {
            if self.device_connected || previous != Some(false) {
                self.device_connected = false;
                self.lost_focus();
                self.input = None;
                self.focus = None;
                self.selected = None;
                self.lighting_keys = None;
                self.note("", false);
            }
        } else if !self.device_connected && previous != Some(true) {
            if self.changed() {
                self.note("Read to reconnect.", false);
            } else if self.window != 0 {
                self.start(Job::Init);
            }
        }
    }
    pub fn finish(&mut self) {
        let Some(rx) = self.pending.take() else {
            return;
        };
        // The window message is only a notification, not proof that the
        // worker has completed. Never block the UI while processing it.
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                self.pending = Some(rx);
                return;
            }
            Err(TryRecvError::Disconnected) => Err("USB worker stopped".into()),
        };
        match result {
            Ok((data, message)) => {
                match data {
                    Update::Full(p) => {
                        self.device_connected = true;
                        self.presence_seen = Some(true);
                        self.presence_pending = None;
                        self.profile = p.clone();
                        self.original = Some(p);
                        self.unpack();
                        self.popup = None;
                        self.input = None;
                    }
                    Update::Palette { effect, slot } => {
                        if let Some(original) = &mut self.original {
                            original.blocks[0][9] = effect;
                            original.blocks[0][53] = slot;
                        }
                    }
                    Update::Settings { rate, debounce } => {
                        self.settings_hardware_staged = false;
                        self.profile.blocks[0][8] = rate;
                        self.profile.blocks[0][88] = debounce;
                        if let Some(original) = &mut self.original {
                            original.blocks[0][8] = rate;
                            original.blocks[0][88] = debounce;
                        }
                    }
                    Update::None => {}
                }
                self.note(message, false)
            }
            Err(err) => {
                if self.device_connected { self.note(err, true); }
                else { self.note("Read to reconnect.", false); }
                self.start_presence_check();
            }
        }
        self.dirty = true;
    }
    pub fn note(&mut self, msg: impl Into<String>, err: bool) {
        self.error = err;
        self.status = msg.into();
        self.dirty = true;
    }
    pub fn edit(&mut self, cmd: String) {
        match self.profile.edit(&cmd) {
            Ok(p) => {
                self.profile = p;
                self.note("", false)
            }
            Err(e) => self.note(e, true),
        }
    }
    pub fn binding(&self) -> u16 {
        let i = self.selected.unwrap_or(9);
        let b = &self.profile.blocks[1 + self.layer];
        if b[104 + i] == 0 {
            0
        } else {
            u16::from_be_bytes([b[104 + i], b[8 + i]])
        }
    }
    pub fn bind(&mut self, code: u16) {
        if let Some(i) = self.selected {
            self.edit(format!("bind {} {i} {code} {}", self.layer, self.repeats))
        } else {
            self.note("Select a key on the white keyboard first.", true)
        }
    }
    pub fn color(&self, i: usize) -> Color {
        let b = &self.profile.blocks;
        let j = 6 + self.scheme * 2;
        let (red, green, blue) = if b[0][9] == 14 {
            (b[j][8 + i], b[j][104 + i], b[j + 1][8 + i])
        } else {
            (b[0][59], b[0][67], b[0][75])
        };
        u32::from_be_bytes([0, red, green, blue])
    }
    // Both maps are derived from the current profile on demand, so changing a
    // profile, importing a backup or editing a palette cannot leave stale colors.
    pub fn rgb_out(&self) -> [Color; 96] {
        std::array::from_fn(|i| self.color(i))
    }
    pub fn rgb_keyboard(&self) -> [Color; 96] {
        self.rgb_out().map(crate::lighting::preview_rgb)
    }
    // Animate only on the active Lighting page; never send USB reports.
    pub fn lighting_preview_enabled(&self) -> bool {
        let cfg = &self.profile.blocks[0];
        let effect = cfg[9] as usize;
        self.device_connected && self.page == 2
            && self.preview_focused
            && !self.preview_minimized
            && crate::lighting::animated(effect)
            && !(self.reduced && effect == 11)
            && self.brightness_percent[effect] > 0
    }
    pub fn lighting_preview_running(&self) -> bool {
        if !self.lighting_preview_enabled() || self.popup.is_some() {
            return false;
        }
        let effect = self.profile.blocks[0][9];
        !matches!(effect, 4 | 10)
            || self.preview_press.is_some_and(|(_, at)| at.elapsed().as_secs_f32() < 1.6)
    }
    pub fn lighting_frame(&self) -> Option<crate::lighting::Frame> {
        if !self.lighting_preview_enabled() {
            return None;
        }
        let cfg = &self.profile.blocks[0];
        let effect = cfg[9] as usize;
        let speed = (6 - cfg[24 + effect].clamp(1, 5)) as f32 * 0.20;
        let seconds = (self.preview_start.elapsed().as_secs_f64() * speed as f64 % 4096.) as f32;
        let press = self.preview_press.and_then(|(id, at)| {
            let k = KEYS.iter().find(|key| key.id == id)?;
            let age = at.elapsed().as_secs_f32();
            (age < 1.6).then_some(crate::lighting::Press {
                key: id, x: (k.x + k.w * 0.5) / 18.25, y: (k.y + 0.5) / 6.25, age
            })
        });
        Some(crate::lighting::Frame {
            effect, seconds, multicolor: cfg[38 + effect] == 8,
            base: self.color(9), press
        })
    }
    pub fn sync_color(&mut self) {
        self.hsv = to_hsv(self.color(self.selected.unwrap_or(9)), self.hsv[0])
    }
    pub fn set_color(&mut self, c: u32) {
        let [_, red, g, b] = c.to_be_bytes();
        let e = self.profile.blocks[0][9];
        if e == 14 {
            let keys = self.lighting_keys.unwrap_or_else(|| {
                let mut keys = [false; 96];
                keys[self.selected.unwrap_or(9)] = true;
                keys
            });
            let commands = keys
                .iter()
                .enumerate()
                .filter(|(_, on)| **on)
                .map(|(i, _)| format!("rgb {} {i} {red} {g} {b}", self.scheme))
                .collect::<Vec<_>>()
                .join("\n");
            if !commands.is_empty() {
                self.edit(commands)
            }
        } else {
            self.edit(format!("color {red} {g} {b}\nmulti {e} 0"))
        }
    }
    pub fn update_pairs(&mut self) {
        if self.incomplete() {
            self.note("Choose two different keys.", false);
            return;
        }
        let mut cmd = format!("snap {}", self.enabled as u8);
        for [m, a, b] in &self.pairs {
            cmd += &format!(" {m} {a} {b}")
        }
        self.edit(cmd);
    }
    pub fn update_events(&mut self) {
        let mut cmd = format!("macro {}", self.slot);
        for [k, d, ms] in &self.events {
            cmd += &format!(" {k} {d} {ms}")
        }
        self.edit(cmd);
    }
}
