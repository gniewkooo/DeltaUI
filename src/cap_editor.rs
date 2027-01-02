use crate::{
    draw::{r, R},
    keycaps::{Cap, Layout, Move, Session, ALL, MOUNTS, SUPPORTED},
    model::{settle, App},
};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Open,
    Back,
    Undo,
    Redo,
    Save,
    Discard,
    Continue,
    Grab(Cap),
}
use Command::*;

#[derive(Clone, Copy)]
pub struct Drag {
    pub cap: Cap,
    slot: Option<usize>,
    grip: (f32, f32),
    pub pointer: (f32, f32),
    velocity: (f32, f32),
    sample: Instant,
    height: f32,
    lift: f32,
    start: Instant,
}
impl Drag {
    pub fn move_to(&mut self, p: (f32, f32)) {
        let now = Instant::now();
        let dt = now.duration_since(self.sample).as_secs_f32();
        if dt > 0.001 {
            self.velocity = ((p.0 - self.pointer.0) / dt, (p.1 - self.pointer.1) / dt);
            self.sample = now;
        }
        self.pointer = p;
    }
}

#[derive(Clone, Copy)]
struct Flight {
    cap: Cap,
    from: R,
    start: Instant,
    velocity: (f32, f32),
    lift: f32,
}

pub fn blend(a: R, b: R, t: f32) -> R {
    let f = |x: f32, y: f32| x + (y - x) * t;
    r(f(a.x, b.x), f(a.y, b.y), f(a.w, b.w), f(a.h, b.h))
}
// Closed-form spring displacement for a unit mass. A quick throw can
// cross the target slightly. Slow drops and navigation settle critically.
fn spring(delta: f32, velocity: f32, t: f32, fast: bool) -> (f32, f32) {
    let decay = (-20. * t).exp();
    let b = velocity + 20. * delta;
    let (pos, speed) = if fast {
        let (sin, cos) = (13. * t).sin_cos();
        (delta * cos + b * sin / 13., b * cos - 13. * delta * sin)
    } else {
        (delta + b * t, b)
    };
    (pos * decay, (speed - 20. * pos) * decay)
}

#[derive(Default)]
pub struct Editor {
    pub saved: Layout,
    pub session: Session,
    pub open: bool,
    pub confirm: bool,
    pub message: String,
    pub slots: [R; MOUNTS.len()],
    pub ink: [u32; MOUNTS.len()],
    pub tray: R,
    pub items: [R; ALL.len()],
    pub scroll: f32,
    pub limit: f32,
    pub reveal: Option<Cap>,
    scroll_target: f32,
    progress: f32,
    speed: f32,
    last: Option<Instant>,
    pub drag: Option<Drag>,
    flight: Option<Flight>,
}

impl Editor {
    pub fn new(load: bool) -> Self {
        Self {
            saved: if load {
                Layout::load()
            } else {
                Layout::default()
            },
            ..Self::default()
        }
    }
    pub fn active(&self) -> bool {
        self.open || self.progress > 0.
    }
    pub fn zooming(&self) -> bool {
        self.progress != self.open as u8 as f32
    }
    pub fn animated(&self) -> bool {
        self.zooming()
            || self.flight.is_some()
            || self
                .drag
                .is_some_and(|d| d.start.elapsed().as_secs_f32() < 0.16)
            || (self.scroll_target - self.scroll).abs() > 0.1
    }
    pub fn tick(&mut self, reduced: bool) -> f32 {
        let now = Instant::now();
        let dt = self
            .last
            .replace(now)
            .map_or(0., |t| now.duration_since(t).as_secs_f32());
        let target = self.open as u8 as f32;
        let (offset, speed) = spring(self.progress - target, self.speed, dt, false);
        if reduced || offset.abs() < 0.002 && speed.abs() < 0.04 {
            self.progress = target;
            self.speed = 0.;
        } else {
            self.progress = target + offset;
            self.speed = speed;
        }
        if reduced || (self.scroll_target - self.scroll).abs() <= 0.1 {
            self.scroll = self.scroll_target;
        } else {
            self.scroll += (self.scroll_target - self.scroll) * (1. - (-dt * 24.).exp());
        }
        if self
            .flight
            .is_some_and(|f| reduced || f.start.elapsed().as_secs_f32() >= 0.40)
        {
            self.flight = None;
        }
        self.progress
    }
    pub fn scroll_by(&mut self, delta: i32) {
        if self.drag.is_none() && !self.confirm {
            self.scroll_target =
                (self.scroll_target + delta as f32 * self.tray.h * 1.65).clamp(0., self.limit);
            self.last = Some(Instant::now());
        }
    }
    pub fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.min(self.limit);
        self.scroll_target = self.scroll_target.min(self.limit);
    }
    pub fn set_scroll(&mut self, x: f32) {
        self.scroll = x.clamp(0., self.limit);
        self.scroll_target = self.scroll;
    }
    pub fn moving_cap(&self) -> Option<Cap> {
        self.drag
            .map(|d| d.cap)
            .or_else(|| self.flight.map(|f| f.cap))
    }
    pub fn floating(&self, c: Cap) -> bool {
        self.moving_cap() == Some(c)
    }
    pub fn changed(&self) -> bool {
        self.session.layout != self.saved
    }
    pub fn enabled(&self, cmd: Command) -> bool {
        if cmd == Open {
            return SUPPORTED && !self.open;
        }
        if !self.open || self.drag.is_some() {
            return false;
        }
        if self.confirm {
            return matches!(cmd, Save | Discard | Continue | Back);
        }
        match cmd {
            Redo | Undo => self.session.next(cmd == Redo).is_some(),
            _ => true,
        }
    }
    fn origin(&self, c: Cap) -> (R, Option<usize>) {
        for (i, &rect) in self.slots.iter().enumerate() {
            if self.session.layout.at(i) == Some(c) {
                return (rect, Some(i));
            }
        }
        (self.items[c.index()], None)
    }
    fn begin(&mut self, cap: Cap, x: f32, y: f32) {
        let (origin, slot) = self.origin(cap);
        let (b, lift) =
            if let Some((_, b, lift)) = self.floating_rect(false).filter(|(c, _, _)| *c == cap) {
                (b, lift)
            } else {
                if !origin.has(x, y) || slot.is_none() && !self.tray.has(x, y) {
                    return;
                }
                (origin, 0.)
            };
        self.flight = None;
        self.set_scroll(self.scroll);
        self.message.clear();
        self.drag = Some(Drag {
            cap,
            slot,
            pointer: (x, y),
            velocity: (0., 0.),
            sample: Instant::now(),
            height: b.h,
            lift,
            grip: ((x - b.x) / b.w, (y - b.y) / b.h),
            start: Instant::now(),
        });
    }
    pub fn target(&self) -> Option<usize> {
        let drag = self.drag?;
        let (x, y) = drag.pointer;
        if drag.slot.is_some() {
            return None;
        }
        self.slots.iter().enumerate().position(|(i, b)| {
            self.session.layout.at(i).is_none()
                && drag.cap.fits(i)
                && b.inset(-b.h * 0.26).has(x, y)
        })
    }
    fn dragged(&self, drag: Drag, reduced: bool) -> (R, f32) {
        let (x, y) = drag.pointer;
        let (a, b) = drag.grip;
        let t = if reduced {
            0.
        } else {
            settle(drag.start.elapsed().as_secs_f32() / 0.16)
        };
        let lift = drag.lift + (1. - drag.lift) * t;
        let h = drag.height + (self.slots[0].h * 1.04 - drag.height) * t;
        let w = h * drag.cap.spec().quarters as f32 / 4.;
        (r(x - w * a, y - h * b, w, h), lift)
    }
    pub fn floating_rect(&self, reduced: bool) -> Option<(Cap, R, f32)> {
        if let Some(drag) = self.drag {
            let (rect, lift) = self.dragged(drag, reduced);
            return Some((drag.cap, rect, lift));
        }
        let f = self.flight?;
        let time = f.start.elapsed().as_secs_f32();
        let dest = self.origin(f.cap).0;
        let (vx, vy) = f.velocity;
        let fast = vx.hypot(vy) > 12. * dest.h;
        let t = settle(time / 0.4);
        let mut rect = blend(f.from, dest, t);
        rect.x = dest.x + spring(f.from.x - dest.x, vx, time, fast).0;
        rect.y = dest.y + spring(f.from.y - dest.y, vy, time, fast).0;
        Some((f.cap, rect, f.lift * (1. - t)))
    }
    pub fn release(&mut self, point: Option<(f32, f32)>, reduced: bool) {
        let Some(mut drag) = self.drag else { return };
        if let Some(p) = point {
            if p != drag.pointer {
                drag.move_to(p);
            }
            self.drag = Some(drag)
        }
        let (from, lift) = self.dragged(drag, reduced);
        let destination = match drag.slot {
            Some(i) => self.tray.has(drag.pointer.0, drag.pointer.1).then_some(i),
            None => self.target(),
        };
        self.drag = None;
        let cap = drag.cap;
        let valid = point.is_some()
            && destination.is_some_and(|slot| {
                self.session.transfer(Move {
                    cap,
                    slot,
                    install: drag.slot.is_none(),
                })
            });
        if valid && drag.slot.is_some() {
            self.reveal = Some(cap)
        }
        if !reduced {
            let limit = from.h * 18.;
            let velocity = if point.is_none() || drag.sample.elapsed().as_millis() > 60 {
                (0., 0.)
            } else {
                (
                    drag.velocity.0.clamp(-limit, limit),
                    drag.velocity.1.clamp(-limit, limit),
                )
            };
            self.flight = Some(Flight {
                cap,
                from,
                start: Instant::now(),
                velocity,
                lift,
            })
        }
    }
    fn history(&mut self, redo: bool, reduced: bool) {
        let Some(m) = self.session.next(redo) else {
            return;
        };
        let from = self
            .floating_rect(reduced)
            .filter(|(c, _, _)| *c == m.cap)
            .map_or_else(|| self.origin(m.cap).0, |(_, b, _)| b);
        self.session.history(redo);
        self.message.clear();
        self.reveal = (!m.install).then_some(m.cap);
        self.flight = (!reduced).then_some(Flight {
            cap: m.cap,
            from,
            start: Instant::now(),
            velocity: (0., 0.),
            lift: 0.,
        });
    }
}

impl App {
    pub fn cap_command(&mut self, command: Command, x: f32, y: f32) {
        use crate::i18n::tr;
        if !self.caps.enabled(command) {
            return;
        }
        self.dirty = true;
        self.hover = None;
        self.hover_rect = None;
        self.tip = None;
        self.focus = None;
        let c = &mut self.caps;
        match command {
            Open => {
                c.open = true;
                c.last = Some(Instant::now());
                c.session.layout = c.saved;
                self.popup = None;
                self.selection_drag = None;
            }
            Grab(cap) => c.begin(cap, x, y),
            Continue => c.confirm = false,
            Back if c.confirm => c.confirm = false,
            Back if c.changed() => c.confirm = true,
            Redo | Undo => c.history(command == Redo, self.reduced),
            Save | Discard | Back => {
                if command == Save {
                    c.confirm = false;
                    let layout = c.session.layout;
                    if layout.encode().is_none() {
                        let missing = MOUNTS
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| layout.at(*i).is_none())
                            .map(|(_, m)| tr(m.label))
                            .collect::<Vec<_>>()
                            .join(", ");
                        c.message = format!("{} {}", tr("Fit the missing keycaps"), missing);
                        return;
                    }
                    if self.window != 0 && !layout.save() {
                        c.message = tr("Could not save keycaps").into();
                        return;
                    }
                    c.saved = layout;
                }
                *c = Editor {
                    saved: c.saved,
                    progress: c.progress,
                    speed: c.speed,
                    last: Some(Instant::now()),
                    ..Editor::default()
                };
            }
        }
    }
    pub fn cap_shortcut(&mut self, vk: usize, ctrl: bool, shift: bool) -> bool {
        if !self.caps.active() {
            return false;
        }
        if vk == 27 && self.caps.drag.is_some() {
            self.caps.release(None, self.reduced);
            self.pressed = None;
            self.dirty = true;
            return true;
        }
        let cmd = match (vk, ctrl, shift) {
            (27, _, _) => Back,
            (90, true, false) => Undo,
            (89, true, _) | (90, true, true) => Redo,
            (83, true, _) => Save,
            _ => return false,
        };
        self.cap_command(cmd, 0., 0.);
        true
    }
    pub fn cap_pointer(&mut self, point: Option<(f32, f32)>) {
        if self.caps.drag.is_some() {
            self.caps.release(point, self.reduced);
            self.pressed = None;
            self.dirty = true;
        }
    }
}

#[cfg(all(test, not(feature = "custom-keyboard")))]
mod tests {
    use super::*;
    use crate::{draw::Surface, keycaps::Cap::*, model::Act};
    fn start(w: i32, h: i32) -> (App, Surface) {
        let mut a = App::new(0);
        let mut d = Surface::new(w, h);
        a.reduced = true;
        a.render(&mut d);
        let before = a.board_bounds;
        let b = a
            .hits
            .iter()
            .find(|h| h.act == Act::Caps(Open))
            .unwrap()
            .rect;
        a.click(b.cx(), b.cy());
        a.render(&mut d);
        assert!(a.caps.open && a.board_bounds.w > before.w);
        assert!(a.board_bounds.bottom() < a.caps.tray.y && a.board_bounds.right() <= w as f32);
        assert!(a
            .hits
            .iter()
            .all(|h| matches!(h.act, Act::Caps(_) | Act::CheckUpdates | Act::OpenRelease)));
        (a, d)
    }

    fn grab(a: &mut App, c: Cap) {
        let b = a
            .hits
            .iter()
            .find(|h| h.act == Act::Caps(Grab(c)))
            .unwrap()
            .rect;
        a.click(b.cx(), b.cy());
        assert_eq!(a.caps.drag.unwrap().cap, c);
    }

    #[test]
    fn transfers_through_rendered_hits_do_not_change_usb_data() {
        let (mut a, mut d) = start(1920, 1080);
        let before = a.profile.blocks.clone();
        let rgb = a.rgb_out();
        for i in 0..MOUNTS.len() {
            let original = a.caps.session.layout.at(i).unwrap();
            if original == Win {
                assert!(!a.caps.session.layout.tray().any(|c| c.fits(i)));
                continue;
            }
            let alt = a.caps.session.layout.tray().find(|c| c.fits(i)).unwrap();
            for (old, new) in [(original, alt), (alt, original)] {
                let b = a.caps.slots[i];
                let tray = a.caps.tray;
                grab(&mut a, new);
                a.cap_pointer(Some((b.cx(), b.cy())));
                assert_eq!(a.caps.session.layout.at(i), Some(old));
                grab(&mut a, old);
                a.cap_pointer(Some((tray.cx(), tray.cy())));
                a.render(&mut d);
                assert!(a.caps.session.layout.at(i).is_none());
                assert!(a.caps.session.layout.available(old));
                grab(&mut a, new);
                a.cap_pointer(Some((b.right() + b.h * 0.10, b.cy())));
                a.render(&mut d);
                assert_eq!(a.caps.slots[i], b);
                assert_eq!(a.caps.session.layout.at(i), Some(new));
                assert!(!a.caps.session.layout.available(new));
            }
        }
        assert_eq!(before, a.profile.blocks);
        assert_eq!(rgb, a.rgb_out());
        assert!(!a.caps.changed() && a.pending.is_none());
        assert!(a.cap_shortcut(27, false, false));
        a.render(&mut d);
        assert!(!a.caps.active());
    }
    #[test]
    fn cancel_invalid_drop_shortcuts_confirmation_and_commit() {
        let (mut a, mut d) = start(1366, 700);
        let slot = a.caps.slots[0];
        let tray = a.caps.tray;
        grab(&mut a, WhiteEsc);
        assert!(a.cap_shortcut(27, false, false));
        grab(&mut a, WhiteEsc);
        a.cap_pointer(Some((-10., 2.)));
        assert!(!a.caps.changed());
        grab(&mut a, WhiteEsc);
        a.cap_pointer(Some((tray.cx(), tray.cy())));
        a.render(&mut d);
        grab(&mut a, CustomStart);
        a.cap_pointer(Some((slot.cx(), slot.cy())));
        assert!(a.caps.session.layout.at(0).is_none());
        assert!(a.cap_shortcut(83, true, false));
        assert!(a.caps.message.contains("Esc") && a.caps.open);
        assert!(a.cap_shortcut(90, true, false));
        assert!(!a.caps.changed());
        for shift in [false, true] {
            a.cap_shortcut(if shift { 90 } else { 89 }, true, shift);
            assert!(a.caps.changed());
            if !shift {
                a.cap_shortcut(90, true, false);
            }
        }
        a.cap_shortcut(27, false, false);
        assert!(a.caps.confirm);
        a.cap_command(Continue, 0., 0.);
        a.render(&mut d);
        grab(&mut a, RedEsc);
        a.cap_pointer(Some((slot.cx(), slot.cy())));
        a.cap_shortcut(83, true, false);
        a.render(&mut d);
        assert_eq!(a.caps.saved.at(0), Some(RedEsc));
        assert!(!a.caps.active());
        a.cap_command(Open, 0., 0.);
        a.render(&mut d);
        grab(&mut a, RedEsc);
        a.cap_pointer(Some((tray.cx(), tray.cy())));
        a.cap_command(Discard, 0., 0.);
        assert_eq!(a.caps.saved.at(0), Some(RedEsc));
    }
    #[test]
    fn resize_profile_theme_and_physical_modifiers() {
        let (mut a, mut d) = start(744, 551);
        assert!(a.caps.limit > 0.);
        a.wheel(4);
        a.render(&mut d);
        assert!(a.caps.scroll > 0.);
        grab(&mut a, WhiteEsc);
        a.render(&mut Surface::new(1450, 900));
        assert!(a.caps.drag.is_none() && !a.caps.changed());
        a.keyboard(18, 0, true);
        a.keyboard(91, 0, true);
        assert!(a.held[23] && a.held[17]);
        a.lost_focus();
        assert!(!a.held[23] && !a.held[17]);
        a.profile.p = 1;
        a.profile.blocks[0][9] = 5;
        a.appearance.light = true;
        a.render(&mut d);
        assert!(a.caps.open && !a.caps.changed());
    }
    #[test]
    fn throw_and_regrab_preserve_the_pointer_offset() {
        let (mut a, mut d) = start(1366, 700);
        a.reduced = false;
        grab(&mut a, WhiteEsc);
        let b = a.caps.tray;
        a.cap_pointer(Some((b.cx(), b.cy())));
        a.render(&mut d);
        let (_, before, _) = a.caps.floating_rect(false).unwrap();
        let pointer = (before.cx(), before.cy());
        a.cap_command(Grab(WhiteEsc), pointer.0, pointer.1);
        let (_, after, _) = a.caps.floating_rect(false).unwrap();
        assert!(a.caps.drag.is_some());
        assert!((before.cx() - after.cx()).abs() < 1.);
        assert!((before.cy() - after.cy()).abs() < 1.);
        assert!(spring(1., 0., 0.21, false).0 > 0.);
        assert!(spring(1., 0., 0.21, true).0 < 0.);
    }
    #[test]
    fn reversal_and_rapid_history() {
        let mut a = App::new(0);
        a.reduced = false;
        for _ in 0..6 {
            a.cap_command(Open, 0., 0.);
            a.caps.last = Some(Instant::now() - std::time::Duration::from_millis(220));
            let amount = a.caps.tick(false);
            assert!(amount > 0. && amount < 1.);
            a.cap_command(Back, 0., 0.);
            assert!((a.caps.tick(false) - amount).abs() < 0.05);
            assert_eq!(a.caps.tick(true), 0.);
        }
        let (mut a, _) = start(1366, 700);
        a.reduced = false;
        grab(&mut a, WhiteEsc);
        a.cap_pointer(Some((a.caps.tray.cx(), a.caps.tray.cy())));
        assert!(a.caps.floating(WhiteEsc));
        for _ in 0..20 {
            a.cap_command(Undo, 0., 0.);
            a.cap_command(Redo, 0., 0.);
        }
        a.caps.tick(true);
        assert!(!a.caps.animated());
        assert_eq!(a.caps.session.layout.tray().count(), 4);
    }
}
