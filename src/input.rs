use crate::i18n::{message, tr};
use crate::{
    draw::*,
    matrix::*,
    model::*,
    view::{key_at, options},
    win::*,
};
use std::time::Instant;
use Act::*;
impl App {
    pub fn close_list(&mut self) {
        if let Some(p) = &mut self.popup {
            if !p.closing {
                p.from = p.amount();
                p.start = Instant::now();
                p.closing = true;
                p.settled = false;
                self.dirty |= self.hover != Some(Select(p.list));
            }
        }
    }
    pub fn open_list(&mut self, b: R, list: List) {
        let mut from = 0.;
        if let Some(p) = &self.popup {
            if p.list == list {
                if !p.closing {
                    self.close_list();
                    return;
                }
                from = p.amount();
            }
        }
        let values = options(list);
        let i = self.index(list);
        let s = self.s;
        let width = b.w.max(180. * s);
        let row = (40. * s).round();
        let below = self.h - b.bottom() - 9.;
        let above = b.y - 9.;
        let up = below < row * (values.len().min(7) as f32) && above > below;
        let rows = values
            .len()
            .min(8)
            .min(((if up { above } else { below }) / row).floor().max(1.) as usize);
        let height = row * rows as f32;
        let bounds = r(
            b.x.min(self.w - width - 6.),
            if up {
                b.y - height - 4.
            } else {
                b.bottom() + 4.
            },
            width,
            height,
        );
        let top = (i + 1).saturating_sub(rows);
        self.popup = Some(Popup {
            anchor: b,
            bounds,
            list,
            items: values,
            selected: i,
            hover: i,
            top,
            rows,
            up,
            start: Instant::now(),
            closing: false,
            settled: false,
            from,
            reduced: self.reduced,
        });
        self.tip = None;
    }
    fn change_list(&mut self, l: List, i: usize) {
        self.close_list();
        if self.pending.is_some() || (self.index(l) == i && l != List::Palette) {
            return;
        }
        let e = self.profile.blocks[0][9];
        match l {
            List::Profile => self.read(i as u8 + 1),
            List::Effect => {
                self.edit(format!("effect {i} {}", self.scheme));
                self.sync_color()
            }
            List::Palette => {
                self.scheme = i;
                self.edit(format!("effect 14 {i}"));
                self.sync_color();
                if let Some(old) = self.original.clone() {
                    self.start(Job::SelectPalette(old, i));
                }
            }
            List::Speed => self.edit(format!("speed {e} {}", i + 1)),
            List::AssignMacro => {
                self.assigned = i;
                self.bind(1281 + i as u16)
            }
            List::Repeat => {
                self.repeats = [1, 2, 0, 256][i];
                self.bind(1281 + self.assigned as u16)
            }
            List::Shortcut => self.shortcut = key_at(i),
            List::Slot => {
                self.slot = i;
                self.read_events()
            }
            List::Mode => self.edit_mode = i,
            List::Action => self.mouse = i == 1,
            List::Direction => self.direction = i,
            List::MacroKey => self.macro_key = key_at(i),
            List::Mouse => self.mouse_id = i,
            List::Priority(group) => {
                self.pairs[group][0] = i as u8;
                self.group = group;
                self.update_pairs()
            }
            List::Poll => {
                self.settings.rate = i as u8 + 1;
                self.settings_hardware_staged = true;
            }
            List::Debounce => {
                self.settings.debounce = i as u8;
                self.settings_hardware_staged = true;
            }
            List::Language => self.settings.language = i,
            List::AppearanceMode | List::ColorPreset => {
                let mut appearance = self.appearance;
                if l == List::AppearanceMode {
                    appearance.light = i == 1;
                } else {
                    appearance.preset = i;
                }
                self.apply_appearance(appearance);
            }
        }
        self.dirty = true;
    }
    fn apply_appearance(&mut self, appearance: crate::theme::Appearance) {
        if self.window != 0 {
            if let Err(error) = appearance.save() {
                self.note(error, true);
                return;
            }
            apply_titlebar_theme(self.window, appearance);
        }
        self.appearance = appearance;
        self.dirty = true;
    }

    fn read(&mut self, p: u8) {
        if !self.changed()
            || dialog(
                self.window,
                "Discard unsaved changes and read the profile?",
                true,
            )
        {
            self.start(Job::Read(p))
        }
    }
    pub fn save(&mut self) {
        if self.incomplete() {
            self.note("Complete the Snap Tap pair before saving.", true);
            return;
        }
        let Some(old) = &self.original else {
            self.note("Connect the keyboard and click Read.", true);
            return;
        };
        if !self.changed() {
            self.note("No changes to save.", false);
            return;
        }
        if old.blocks[16..] != self.profile.blocks[16..]
            && !dialog(
                self.window,
                "Save all changes, including macros shared by all profiles?",
                true,
            )
        {
            return;
        }
        self.start(Job::Save(old.clone(), self.profile.clone()))
    }
    fn pick(&mut self, i: usize) {
        match self.page {
            1 => {
                self.selected = Some(i);
                self.assigned = 0;
                self.repeats = 1;
                let code = self.binding();
                if (1281..=1290).contains(&code) {
                    self.assigned = (code - 1281) as usize;
                    let n = self.layer * 192 + i * 2;
                    let b = &self.profile.blocks[3 + n / 248];
                    let j = 8 + n % 248;
                    self.repeats = if b[j] == 255 { 256 } else { b[j + 1] as u16 };
                }
            }
            2 if self.profile.blocks[0][9] == 14 => {
                let mut keys = [false; 96];
                keys[i] = true;
                self.lighting_keys = Some(keys);
                self.selected = Some(i);
                self.sync_color()
            }
            4 => {
                if CODES[i] == 0 {
                    self.note("Fn is unavailable for Snap Tap.", true);
                    return;
                }
                if self.pairs.is_empty() {
                    self.pairs.push([0; 3]);
                    self.group = 0;
                    self.target = 1
                }
                let pair = &mut self.pairs[self.group];
                if pair[3 - self.target] == CODES[i] {
                    self.note("Select two different keys.", true);
                    return;
                }
                pair[self.target] = CODES[i];
                self.target = 3 - self.target;
                self.update_pairs();
            }
            _ => (),
        }
    }
    pub fn commit_input(&mut self) {
        let Some((num, s)) = self.input.take() else {
            return;
        };
        self.dirty = true;
        let Ok(v) = s.parse::<u16>() else { return };
        match num {
            Number::Count => {
                self.repeats = v.clamp(1, 255);
                self.bind(self.assigned as u16 + 1281)
            }
            Number::Delay => self.delay = v.min(32767),
            Number::Channel(i) => {
                let mut bytes = self.color(self.selected.unwrap_or(9)).to_be_bytes();
                bytes[i + 1] = v.min(255) as u8;
                self.set_color(u32::from_be_bytes(bytes));
                self.sync_color()
            }
        }
    }
    fn scroll_to(&mut self, i: usize) {
        self.scroll = self.scroll.min(i).max((i + 1).saturating_sub(self.visible));
    }
    fn apply_event(&mut self) {
        if self.edit_mode == 3 {
            if let Some(i) = self.event.take() {
                self.events.remove(i);
            } else {
                self.note("Select the event to delete.", true);
                return;
            }
        } else {
            if self.mouse {
                self.note("Mouse buttons can be mapped directly in Assignment.", true);
                return;
            }
            let ev = [
                CODES[self.macro_key] as u16,
                1 - self.direction as u16,
                self.delay,
            ];
            let at = if self.edit_mode == 2 {
                self.events.len()
            } else {
                self.event.unwrap_or(self.events.len())
            };
            if self.edit_mode == 0 && at < self.events.len() {
                self.events[at] = ev
            } else if self.events.len() < 80 {
                self.events.insert(at, ev)
            } else {
                self.note("Maximum 80 events.", true);
                return;
            }
            self.event = Some(at);
            self.scroll_to(at)
        }
        self.update_events();
    }
    pub fn enabled_action(&self, a: Act) -> bool {
        (self.recording.is_none() || a == Stop)
            && (self.pending.is_none() || matches!(a, Page(_) | OpenRelease))
            && match a {
                Page(page) => self.navigation.visible(page),
                MovePage(page, down) => self.navigation.neighbor(page, down).is_some(),
                _ => true,
            }
    }

    pub fn activate(&mut self, a: Act, b: R, x: f32, y: f32) {
        if !self.enabled_action(a) {
            return;
        }
        // A hovered selector already has the active border in the backing buffer.
        self.dirty |= !matches!(a, Select(_))
            || self.hover != Some(a)
            || self.popup.as_ref().is_some_and(|p| Select(p.list) != a);
        let p = self.profile.p;
        let e = self.profile.blocks[0][9] as usize;
        match a {
            Page(i) => {
                if i == 5 && self.page != 5 {
                    self.page_before_settings = self.page;
                }
                self.page = i;
                self.selected = None;
                self.lighting_keys = None;
                self.selection_drag = None;
                self.tab = 0;
                self.scroll = 0;
                self.sync_color();
                self.focus = None
            }
            Select(l) => self.open_list(b, l),
            Num(n) => self.input = Some((n, String::new())),
            Read => self.read(p),
            Activate if self.online() => self.start(Job::Activate(p)),
            Activate => self.note("Read your keyboard first.", true),
            Save => self.save(),
            ApplySettings => {
                if let Err(error) = crate::i18n::set(self.settings.language) {
                    self.note(error, true);
                    return;
                }
                self.popup = None;
                self.tip = None;
                if let Some(old) = self.original.clone() {
                    if (old.blocks[0][8], old.blocks[0][88]) != (self.settings.rate, self.settings.debounce) {
                        self.start(Job::Settings(old, self.settings));
                        return;
                    }
                } else {
                    self.note("Language applied. Connect a keyboard to apply USB settings.", false);
                    return;
                }
                self.settings_hardware_staged = false;
                self.note("Settings applied.", false);
            }
            ImportSettings => {
                if let Some(path) = choose_settings_path(self.window, false) {
                    match crate::settings::import(&path) {
                        Ok(settings) => {
                            self.settings = settings;
                            self.settings_hardware_staged = true;
                            self.note("Settings loaded. Choose Apply changes to use them.", false);
                        }
                        Err(error) => self.note(error, true),
                    }
                }
            }
            ExportSettings => {
                if let Some(path) = choose_settings_path(self.window, true) {
                    match save_file(&path, "deltaui-settings", &self.settings.export()) {
                        Ok(()) => self.note("Settings exported.", false),
                        Err(error) => self.note(error, true),
                    }
                }
            }
            ResetSettings => {
                self.settings = crate::settings::Settings::defaults(crate::i18n::installed_language());
                self.settings_hardware_staged = true;
                self.note("Defaults loaded. Choose Apply changes to use them.", false);
            }
            Import => {
                if let Some(old) = self.original.clone() {
                    if let Some(file) = choose_path(self.window, false, p) {
                        if dialog(self.window,&message("Restore profile {} from this backup? This includes shortcuts, repeat settings and macros shared by all profiles. Unsaved edits will be discarded. Only changed data will be written.", &[&p]),true){self.start(Job::Import(old,file))}
                    }
                } else {
                    self.note("Read the keyboard first.", true)
                }
            }
            Export => {
                if let Some(path) = choose_path(self.window, true, p) {
                    self.start(Job::Export(p, path))
                }
            }
            MovePage(..) | TogglePage(_) | ResetNavigation => {
                let mut navigation = self.navigation;
                match a {
                    MovePage(page, down) => navigation.move_page(page, down),
                    TogglePage(page) => navigation.toggle(page),
                    _ => navigation = crate::settings::Navigation::default(),
                }
                let saved = if self.window == 0 { Ok(()) } else { navigation.save() };
                match saved {
                    Ok(()) => self.navigation = navigation,
                    Err(error) => self.note(error, true),
                }
            }
            ChooseUiColor => {
                if let Some(color) = choose_ui_color(self.window, self.appearance.accent()) {
                    self.apply_appearance(crate::theme::Appearance {
                        preset: crate::theme::CUSTOM,
                        custom: color,
                        ..self.appearance
                    });
                }
            }
            OpenRelease => crate::updates::open_release(self.window),
            Key(i) => self.pick(i),
            Layer => {
                self.layer = 1 - self.layer;
                if let Some(i) = self.selected {
                    self.pick(i)
                }
            }
            Tab(n) => self.tab = n,
            Area(n) => self.area = n,
            Default => {
                if let Some(i) = self.selected {
                    self.bind(if i == 71 { 1536 } else { 256 + CODES[i] as u16 })
                }
            }
            Bind(code) => self.bind(code),
            Mod(n) => self.modifiers ^= 1 << n,
            Shortcut => {
                if self.modifiers != 0 {
                    self.bind((224 + self.modifiers) * 256 + CODES[self.shortcut] as u16)
                } else {
                    self.note("Select a modifier.", true)
                }
            }
            AssignMacro => self.bind(1281 + self.assigned as u16),
            Multi => self.edit(format!(
                "multi {e} {}",
                if self.profile.blocks[0][38 + e] == 8 {
                    0
                } else {
                    8
                }
            )),
            Power => {
                let current = self.brightness_percent[e];
                let next = if current > 0 {
                    self.last_brightness = current;
                    0
                } else {
                    self.last_brightness
                };
                self.set_brightness(next)
            }
            Brightness | Hue | Square => {
                if a == Brightness {
                    self.focus = Some(Brightness);
                }
                self.drag = Some((a, b));
                self.drag_to(x, y)
            }
            Swatch(i) => {
                self.set_color(BASIC[i]);
                self.sync_color()
            }
            Enable => {
                self.enabled = !self.enabled;
                self.update_pairs()
            }
            Target(i) => self.target = i,
            Pair(i) => {
                self.group = i;
                self.target = 1
            }
            NewPair => {
                if self.pairs.len() >= 20 {
                    self.note("Maximum 20 groups.", true)
                } else if self.incomplete() {
                    self.note("Complete the current pair first.", true)
                } else {
                    self.group = self.pairs.len();
                    self.pairs.push([0; 3]);
                    self.target = 1;
                    self.scroll_to(self.group);
                    self.update_pairs()
                }
            }
            DeletePair(i) => {
                self.pairs.remove(i);
                self.group = self.group.min(self.pairs.len().saturating_sub(1));
                self.target = 1;
                self.update_pairs()
            }
            Record => {
                if self.events.len() > 78 {
                    self.note("Not enough space to record.", true)
                } else {
                    self.recorded_down.fill(false);
                    self.event = None;
                    self.recording = Some((self.events.len(), Instant::now()))
                }
            }
            Stop => {
                if self.recorded_down.iter().any(|v| *v) {
                    self.note("Release the keys before stopping.", true)
                } else if self.recording.take().is_some() {
                    self.update_events()
                }
            }
            Clear => {
                if !self.events.is_empty() && dialog(self.window, "Clear this macro?", true) {
                    self.event = None;
                    self.events.clear();
                    self.update_events()
                }
            }
            Event(i) => {
                self.event = Some(i);
                self.edit_mode = 0;
                self.mouse = false;
                let ev = self.events[i];
                self.direction = 1 - ev[1] as usize;
                self.delay = ev[2];
                self.macro_key = CODES.iter().position(|&n| n == ev[0] as u8).unwrap_or(9)
            }
            Apply => self.apply_event(),
            MouseBinding => {
                self.page = 1;
                self.tab = 2;
                self.selected = None;
                self.note(
                    message("Select a key, then choose {}.", &[&tr(MOUSE[self.mouse_id])]),
                    false,
                )
            }
            Scroll(n) => self.scroll = self.scroll.saturating_add_signed(n as isize),
        }
    }
    fn set_brightness(&mut self, percent: u8) {
        let e = self.profile.blocks[0][9] as usize;
        let level = (percent + 12) / 25;
        if self.profile.blocks[0][10 + e] != level {
            self.edit(format!("brightness {e} {level}"));
            if self.error {
                return;
            }
        }
        self.brightness_percent[e] = percent;
        self.dirty = true;
    }
    pub fn drag_to(&mut self, x: f32, y: f32) {
        if let Some(selection) = &mut self.selection_drag {
            let (sx, sy) = selection.start;
            if !selection.moved && (x - sx).abs().max((y - sy).abs()) < 4. * self.s {
                return;
            }
            selection.moved = true;
            let rect = r(sx.min(x), sy.min(y), (x - sx).abs(), (y - sy).abs());
            selection.rect = rect;
            let mut keys = selection.base;
            for hit in &self.hits {
                if let Key(i) = hit.act {
                    let b = hit.rect;
                    if rect.x < b.right()
                        && rect.right() > b.x
                        && rect.y < b.bottom()
                        && rect.bottom() > b.y
                    {
                        keys[i] = true;
                    }
                }
            }
            self.lighting_keys = Some(keys);
            self.selected = self
                .selected
                .filter(|&i| keys[i])
                .or_else(|| keys.iter().position(|&on| on));
            self.sync_color();
            self.dirty = true;
            return;
        }
        if let Some((act, b)) = self.drag {
            let u = ((x - b.x) / b.w).clamp(0., 1.);
            let v = ((y - b.y) / b.h).clamp(0., 1.);
            match act {
                Brightness => {
                    self.set_brightness((u * 100.).round() as u8);
                    return;
                }
                Square => {
                    self.hsv[1] = u;
                    self.hsv[2] = 1. - v
                }
                Hue => self.hsv[0] = u,
                _ => return,
            }
            let [h, s, v] = self.hsv;
            self.set_color(hsv(h, s, v));
        }
    }
    pub fn hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        self.hits.iter().rev().find(|h| h.rect.has(x, y)).cloned()
    }
    pub fn click(&mut self, x: f32, y: f32) {
        self.click_with_shift(x, y, false)
    }
    pub fn click_with_shift(&mut self, x: f32, y: f32, shift: bool) {
        self.dirty |= self.tip.take().is_some() || self.focus.is_some();
        self.focus = None;
        if let Some(p) = self.popup.as_ref().filter(|p| !p.closing) {
            if let Some(i) = p.row_at(x, y) {
                self.change_list(p.list, i);
                return;
            }
            if p.anchor.has(x, y) {
                self.close_list();
                return;
            }
            self.popup = None;
            self.dirty = true;
        }
        self.commit_input();
        let hit = self.hit_at(x, y);
        if let Some(Key(i)) = hit.as_ref().map(|hit| hit.act) {
            if self.enabled_action(Key(i)) {
                self.key_pulse[i] = Some(Instant::now());
            }
        }
        if self.page == 2
            && self.profile.blocks[0][9] == 14
            && self.pending.is_none()
            && self.recording.is_none()
            && self.board_bounds.inset(-12. * self.s).has(x, y)
            && hit.as_ref().is_none_or(|h| matches!(h.act, Key(_)))
        {
            let base = if shift {
                self.lighting_keys.unwrap_or_else(|| {
                    let mut keys = [false; 96];
                    if let Some(i) = self.selected {
                        keys[i] = true;
                    }
                    keys
                })
            } else {
                [false; 96]
            };
            let mut keys = base;
            if let Some(Hit { act: Key(i), .. }) = hit {
                keys[i] = true;
                self.selected = Some(i);
            } else if !shift {
                self.selected = None;
            }
            self.lighting_keys = Some(keys);
            self.selection_drag = Some(KeySelection {
                start: (x, y),
                rect: r(x, y, 0., 0.),
                base,
                moved: false,
            });
            self.sync_color();
            self.dirty = true;
            return;
        }
        if let Some(hit) = self.hit_at(x, y) {
            self.activate(hit.act, hit.rect, x, y)
        }
    }
    pub fn wheel(&mut self, delta: i32) {
        if let Some(p) = self.popup.as_mut().filter(|p| !p.closing) {
            p.top = p
                .top
                .saturating_add_signed(delta as isize * 3)
                .min(p.items.len() - p.rows);
            p.hover = p.hover.clamp(p.top, p.top + p.rows - 1);
        } else if matches!(self.page, 3 | 4) {
            self.activate(Scroll(delta * 2), R::default(), 0., 0.)
        }
    }
    pub fn lost_focus(&mut self) {
        self.popup = None;
        self.drag = None;
        self.end_selection();
        self.recorded_down.fill(false);
        if self.device.is_none() {
            self.held.fill(false);
            self.key_pulse.fill(None);
        }
        self.hover = None;
        self.hover_rect = None;
        self.pressed = None;
        self.tip = None;
        if let Some((start, _)) = self.recording.take() {
            self.events.truncate(start);
            self.note("Recording cancelled on focus loss.", true);
        }
        self.dirty = true;
    }
    pub fn end_selection(&mut self) {
        if self.selection_drag.take().is_some() {
            self.dirty = true;
        }
    }
    pub fn device_change(&mut self, device: H, arrived: bool) {
        if arrived {
            if self.device.is_some() {
                return;
            }
            self.device = Some(device);
        } else {
            if self.device != Some(device) {
                return;
            }
            self.device = None;
            self.pressed = None;
            if let Some((start, _)) = self.recording.take() {
                self.events.truncate(start);
                self.recorded_down.fill(false);
            }
        }
        self.held.fill(false);
        self.key_pulse.fill(None);
        self.disconnected = !arrived;
        self.plug_motion = Some((Instant::now(), self.plug_offset));
        self.advance_plug();
        self.dirty = true;
    }

    pub fn advance_plug(&mut self) {
        if let Some((start, from)) = self.plug_motion {
            let target = u8::from(self.disconnected) as f32;
            let t = (start.elapsed().as_secs_f32() / 0.22).min(1.);
            if self.reduced || t >= 1. || from == target {
                self.plug_offset = target;
                self.plug_motion = None;
            } else {
                self.plug_offset = from + (target - from) * t * t * (3. - 2. * t);
            }
            self.dirty = true;
        }
    }

    pub fn preview_key(&mut self, device: Option<H>, vk: usize, flags: isize, down: bool) {
        if self.disconnected || self.device != device {
            return;
        }
        if let Some(i) = physical_key(vk, flags) {
            if self.held[i] != down {
                self.held[i] = down;
                if down {
                    self.key_pulse[i] = Some(Instant::now());
                }
                self.dirty = true;
            }
        }
    }

    pub fn keyboard(&mut self, vk: usize, flags: isize, down: bool) -> bool {
        // Preserve the interactive editor preview before the first USB connection.
        self.preview_key(None, vk, flags, down);
        let key = physical_key(vk, flags);
        if let Some((start, last)) = self.recording {
            if let Some(i) = key {
                if down == self.recorded_down[i] {
                    return true;
                }
                if down && self.events.len() + self.recorded_down.iter().filter(|h| **h).count() + 2 > 80 {
                    return true;
                }
                self.recorded_down[i] = down;
                let ms = if self.events.len() == start {
                    0
                } else {
                    last.elapsed().as_millis().min(32767) as u16
                };
                self.events.push([CODES[i] as u16, down as u16, ms]);
                self.recording = Some((start, Instant::now()));
                self.scroll_to(self.events.len() - 1);
                self.dirty = true;
            }
            return true;
        }
        if down && vk == 83 && unsafe { GetKeyState(17) } < 0 {
            self.commit_input();
            self.save();
            return true;
        }
        if down && self.pending.is_none() {
            if let Some(p) = self.popup.as_mut().filter(|p| !p.closing) {
                let n = p.hover;
                match vk {
                    13 | 32 => {
                        let l = p.list;
                        self.change_list(l, n)
                    }
                    27 | 9 => self.close_list(),
                    38 => p.move_to(n.saturating_sub(1)),
                    40 => p.move_to(n + 1),
                    36 => p.move_to(0),
                    35 => p.move_to(p.items.len() - 1),
                    33 => p.move_to(n.saturating_sub(p.rows)),
                    34 => p.move_to(n + p.rows),
                    48..=90 => {
                        let ch = (vk as u8 as char).to_ascii_lowercase();
                        for offset in 1..=p.items.len() {
                            let j = (offset + n) % p.items.len();
                            if p.items[j].to_lowercase().starts_with(ch) {
                                p.move_to(j);
                                break;
                            }
                        }
                    }
                    _ => (),
                }
                return true;
            }
            if let Some((_, buf)) = &mut self.input {
                match vk {
                    48..=57 | 96..=105 if buf.len() < 5 => {
                        buf.push((b'0' + (vk % 48) as u8) as char)
                    }
                    8 => {
                        buf.pop();
                    }
                    13 | 9 => self.commit_input(),
                    27 => self.input = None,
                    _ => (),
                }
                self.dirty = true;
                return true;
            }
            if vk == 9 {
                let back = unsafe { GetKeyState(16) } < 0;
                // Navigation shortcuts and the page heading can share an action.
                // Focus identifies actions, so each must occur only once in the cycle.
                let mut actions = Vec::with_capacity(self.hits.len());
                for hit in &self.hits {
                    if self.enabled_action(hit.act) && !actions.contains(&hit.act) {
                        actions.push(hit.act);
                    }
                }
                let n = actions.len();
                if n > 0 {
                    let i = actions.iter().position(|&act| Some(act) == self.focus);
                    self.focus = Some(actions[if back {
                        (i.unwrap_or(0) + n - 1) % n
                    } else {
                        i.map_or(0, |i| (i + 1) % n)
                    }]);
                    self.dirty = true;
                }
                return true;
            }
            if self.focus == Some(Brightness) && matches!(vk, 37..=40) {
                let current = self.brightness_percent[self.profile.blocks[0][9] as usize];
                self.set_brightness(if matches!(vk, 38 | 39) {
                    (current + 1).min(100)
                } else {
                    current.saturating_sub(1)
                });
                return true;
            }
            if matches!(vk, 13 | 32 | 40) {
                if let Some(h) = self
                    .hits
                    .iter()
                    .find(|h| Some(h.act) == self.focus)
                    .cloned()
                {
                    self.activate(h.act, h.rect, h.rect.cx(), h.rect.cy());
                    return true;
                }
            }
            if vk == 27 {
                self.focus = None;
                self.dirty = true
            }
        }
        false
    }
}
fn physical_key(vk: usize, flags: isize) -> Option<usize> {
    let right = flags & (1 << 24) != 0;
    let code = match vk {
        65..=90 => vk - 65 + 4,
        49..=57 => vk - 49 + 30,
        48 => 39,
        112..=123 => vk - 112 + 58,
        13 => 40,
        27 => 41,
        8 => 42,
        9 => 43,
        32 => 44,
        189 => 45,
        187 => 46,
        219 => 47,
        221 => 48,
        220 => 49,
        186 => 51,
        222 => 52,
        192 => 53,
        188 => 54,
        190 => 55,
        191 => 56,
        20 => 57,
        44 => 70,
        145 => 71,
        19 => 72,
        45 => 73,
        36 => 74,
        33 => 75,
        46 => 76,
        35 => 77,
        34 => 78,
        39 => 79,
        37 => 80,
        40 => 81,
        38 => 82,
        93 => 101,
        16 => {
            if (flags >> 16) & 255 == 54 {
                229
            } else {
                225
            }
        }
        17 => {
            if right {
                228
            } else {
                224
            }
        }
        18 => {
            if right {
                230
            } else {
                226
            }
        }
        91 => 227,
        _ => return None,
    };
    CODES.iter().position(|&n| n == code as u8)
}
