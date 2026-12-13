use crate::harmony::{Change, Chord};
use crate::music::{Instrument, Sound, Transport, Voice};
use crate::score::{Edit, Id, Score, preset};
use crate::studio::Key;
use mirui::prelude::*;
use mirui::ui::{LayoutGeometry, Outputs};
use std::collections::VecDeque;
use std::rc::Rc;

type Snapshot = (Rc<Score>, Id, Option<usize>);
const HISTORY: usize = 64;
pub const HINT: &str =
    "点音块试听     /     上下拖调音高，左右拖调音量     /     点小节旁的 + 复制小节";
#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pane {
    #[default]
    Sound,
    Layout,
    Guide,
    Library,
    Files,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Axis {
    Free,
    Pitch,
    Gain,
    Swap,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tuning {
    pub id: Id,
    pub axis: Axis,
    pub sound: Sound,
}
pub const PREVIEW_MS: u16 = 310;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Edit(Edit),
    Undo,
    Redo,
    Open,
    Save,
    Export,
    Bundle,
    Wave,
}

/// Only the sounding tree changes during a comparison. The document and
/// history remain untouched until one of the two choices is confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub target: Chord,
    pub listening: Option<Change>,
    pub(crate) resume: bool,
    pub mapped: Rc<crate::score::Node>,
}
#[model]
pub struct Editor {
    #[observe]
    pub score: Rc<Score>,
    #[observe]
    pub draft: Option<Draft>,
    #[observe]
    pub english: bool,
    #[observe]
    pub light: bool,
    #[observe]
    pub portrait: bool,
    #[observe]
    pub viewport_height: i32,
    #[observe]
    pub selected: Id,
    #[observe]
    pub preset: Option<usize>,
    #[observe]
    pub message: &'static str,
    #[observe]
    pub can_undo: bool,
    #[observe]
    pub can_redo: bool,
    #[observe]
    pub revision: u32,
    #[observe]
    pub hover: Id,
    #[observe]
    pub(crate) focus_mode: bool,
    #[observe]
    pub(crate) hot: Option<Key>,
    #[observe]
    pub(crate) held: Option<Key>,
    #[observe]
    pub(crate) clicked: Option<Key>,
    #[observe]
    pub(crate) tip: Option<(Key, i32, i32)>,
    #[observe]
    pub(crate) hot_pad: Id,
    #[observe]
    pub(crate) pressed_pad: Id,
    anchor: (i32, i32),
    delay: u16,
    bounce: u16,
    notice_age: u16,
    past: VecDeque<Snapshot>,
    future: Vec<Snapshot>,
    seen_lap: u32,
    restart: bool,
    changed: bool,
    command: u8,
    #[observe]
    pub pane: Pane,
    #[observe]
    pub tuning: Option<Tuning>,
    #[observe]
    pub flash: Option<(Id, u16)>,
    preview: Option<Sound>,
    cooldown: u16,
}

impl Default for Editor {
    fn default() -> Self {
        let score = Rc::new(preset(7));
        Self {
            selected: score.active().focus(),
            score,
            draft: None,
            english: false,
            light: false,
            portrait: false,
            viewport_height: crate::H as i32,
            preset: Some(7),
            message: HINT,
            can_undo: false,
            can_redo: false,
            revision: 0,
            hover: 0,
            focus_mode: false,
            hot: None,
            held: None,
            clicked: None,
            tip: None,
            hot_pad: 0,
            pressed_pad: 0,
            anchor: (0, 0),
            delay: 0,
            bounce: 0,
            notice_age: 0,
            past: VecDeque::new(),
            future: Vec::new(),
            seen_lap: 0,
            restart: false,
            changed: true,
            command: 0,
            pane: Pane::Sound,
            tuning: None,
            flash: None,
            preview: None,
            cooldown: 0,
        }
    }
}
impl Editor {
    fn current(&self) -> Snapshot {
        (self.score.clone(), self.selected, self.preset)
    }
    fn push(&mut self) {
        if self.past.len() == HISTORY {
            self.past.pop_front();
        }
        self.past.push_back(self.current());
        self.future.clear();
    }
    fn replace(&mut self, next: Snapshot, restart: bool) {
        (self.score, self.selected, self.preset) = next;
        self.revision = self.revision.wrapping_add(1);
        self.can_undo = !self.past.is_empty();
        self.can_redo = !self.future.is_empty();
        self.message = HINT;
        self.flash = None;
        self.cooldown = 0;
        self.changed = true;
        self.restart |= restart;
    }
}
#[model]
impl Editor {
    pub fn begin_chord(&mut self, was_playing: bool) {
        if self.draft.is_some() {
            return;
        }
        self.cancel_drag();
        self.reset_pointer();
        self.message = HINT;
        self.draft = Some(Draft {
            target: self.score.chord(),
            listening: None,
            resume: was_playing,
            mapped: Rc::new(self.score.active().clone()),
        });
    }
    pub fn propose_chord(&mut self, target: Chord) {
        let Some(draft) = &mut self.draft else {
            return;
        };
        if target.root >= 12 || draft.target == target {
            return;
        }
        let mut bar = self.score.active().clone();
        bar.reharmonize(self.score.chord(), target, Change::Remap);
        draft.target = target;
        draft.mapped = Rc::new(bar);
        self.changed = true;
        self.restart = true;
    }
    pub fn compare(&mut self, choice: Option<Change>) {
        if let Some(draft) = &mut self.draft {
            draft.listening = choice;
            self.changed = true;
            self.restart = true;
        }
    }
    pub fn finish_chord(&mut self, choice: Option<Change>) {
        let Some(draft) = self.draft.take() else {
            return;
        };
        self.reset_pointer();
        self.changed = true;
        self.restart = true;
        if let Some(mode) = choice {
            self.action(Action::Edit(Edit::Reharmonize(draft.target, mode)));
        }
    }
    pub fn focus(&mut self, enabled: bool) {
        self.cancel_drag();
        self.reset_pointer();
        self.focus_mode = enabled;
        self.message = HINT;
    }
    fn reset_pointer(&mut self) {
        self.held = None;
        self.hot = None;
        self.tip = None;
        self.delay = 0;
        self.hot_pad = 0;
        self.pressed_pad = 0;
    }
    pub(crate) fn point(&mut self, k: Key, over: bool, x: i32, y: i32) {
        if over {
            self.hot = Some(k);
            self.anchor = (x, y);
            self.tip = None;
            self.delay = 360;
        } else if self.hot == Some(k) {
            self.hot = None;
            self.tip = None;
            self.delay = 0;
        }
    }
    pub(crate) fn press(&mut self, k: Key, x: i32, y: i32) {
        self.held = Some(k);
        self.anchor = (x, y);
        self.delay = 0;
        self.tip = None;
    }
    pub(crate) fn explain(&mut self, k: Key) {
        self.tip = Some((k, self.anchor.0, self.anchor.1));
    }
    pub(crate) fn lift(&mut self, k: Key) {
        if self.held == Some(k) {
            self.held = None;
            self.tip = None;
        }
    }
    pub(crate) fn pulse(&mut self, k: Key) {
        self.lift(k);
        self.tip = None;
        self.clicked = Some(k);
        self.bounce = 95;
    }
    pub(crate) fn pad_over(&mut self, id: Id, over: bool) {
        if over {
            self.hot_pad = id;
        } else if self.hot_pad == id {
            self.hot_pad = 0;
        }
    }
    pub(crate) fn pad_down(&mut self, id: Id, down: bool) {
        if down {
            self.pressed_pad = id;
        } else if self.pressed_pad == id {
            self.pressed_pad = 0;
        }
    }
    pub(crate) fn feedback(&mut self, dt: u16) {
        if self.delay > 0 {
            self.delay = self.delay.saturating_sub(dt);
            if let (0, Some(k)) = (self.delay, self.hot) {
                self.explain(k);
            }
        }
        if self.bounce > 0 {
            self.bounce = self.bounce.saturating_sub(dt);
            if self.bounce == 0 {
                self.clicked = None;
            }
        }
        if self.message != HINT {
            self.notice_age = self.notice_age.saturating_add(dt);
            if self.notice_age > 2800 {
                self.message = HINT;
            }
        } else {
            self.notice_age = 0;
        }
    }
    pub fn set_portrait(&mut self, portrait: bool) {
        self.resize(portrait, if portrait { 2100 } else { crate::H as i32 });
    }
    pub fn resize(&mut self, portrait: bool, height: i32) {
        let height = if portrait {
            height.clamp(1500, 3000)
        } else {
            height.clamp(660, 1340)
        };
        if self.portrait == portrait && self.viewport_height == height {
            return;
        }
        self.viewport_height = height;
        self.reset_pointer();
        self.cancel_drag();
        self.portrait = portrait;
    }
    pub fn light_mode(&mut self, light: bool) {
        self.light = light;
    }
    pub fn language(&mut self, english: bool) {
        self.english = english;
    }
    pub fn select_bar(&mut self, index: usize) {
        if self.draft.is_none() && index < self.score.count() {
            self.cancel_drag();
            Rc::make_mut(&mut self.score).page = index;
            self.selected = self.score.active().focus();
            self.flash = None;
            self.restart = true;
            self.changed = true;
            self.message = HINT;
        }
    }
    pub fn last_lap(&self) -> u32 {
        self.seen_lap
    }
    pub fn follow(&mut self, lap: u32) {
        if self.draft.is_none()
            && lap > self.seen_lap
            && !self.restart
            && self.score.count() > 1
            && self.tuning.is_none()
        {
            let next = (self.score.page + 1) % self.score.count();
            Rc::make_mut(&mut self.score).page = next;
            if self.score.sound(self.selected).is_none() {
                self.selected = self.score.active().focus();
            }
            self.changed = true;
        }
        self.seen_lap = lap;
    }
    pub fn action(&mut self, action: Action) {
        use Action::*;
        if self.draft.is_some() {
            return;
        }
        self.tuning = None;
        self.hover = 0;
        if matches!(action, Edit(crate::score::Edit::Preset(_))) {
            self.pane = Pane::Sound;
        }
        match action {
            Edit(op) => {
                let mut next = (*self.score).clone();
                let selected = match next.apply(self.selected, op) {
                    Ok(id) => id,
                    Err(e) => {
                        self.message = e;
                        return;
                    }
                };
                if self.score.as_ref() == &next {
                    if matches!(op, crate::score::Edit::Preset(_)) {
                        self.restart = true;
                        self.changed = true;
                    }
                    self.selected = selected;
                    return;
                }
                self.push();
                let label = if let crate::score::Edit::Preset(p) = op {
                    Some(p)
                } else {
                    None
                };
                let restart = matches!(
                    op,
                    crate::score::Edit::Preset(_)
                        | crate::score::Edit::Reharmonize(..)
                        | crate::score::Edit::Turn
                        | crate::score::Edit::Delete
                        | crate::score::Edit::CopyBar
                        | crate::score::Edit::RemoveBar
                        | crate::score::Edit::Split(_)
                );
                self.replace((Rc::new(next), selected, label), restart);
            }
            Undo => {
                if let Some(previous) = self.past.pop_back() {
                    self.future.push(self.current());
                    self.replace(previous, true);
                }
            }
            Redo => {
                if let Some(next) = self.future.pop() {
                    self.past.push_back(self.current());
                    self.replace(next, true);
                }
            }
            Open => self.command = 1,
            Save => self.command = 2,
            Export => self.command = 3,
            Bundle => self.command = 4,
            Wave => self.command = 5,
        }
    }
    pub fn selected_sound(&self) -> Sound {
        if let Some(t) = self.tuning {
            return t.sound;
        }
        self.score
            .sound(self.selected)
            .unwrap_or(Sound::new(Instrument::Bell, 60))
    }
    pub fn json(&self) -> String {
        if self.score.count() == 1 {
            return serde_json::to_string_pretty(&*self.score).unwrap();
        }
        serde_json::to_string(&*self.score).expect("score has a finite tree")
    }
    pub fn load(&mut self, json: &str) {
        if self.draft.is_some() {
            return;
        }
        match Score::from_json(json) {
            Ok(score) => {
                self.push();
                let selected = score.active().focus();
                self.replace((Rc::new(score), selected, None), true);
                self.pane = Pane::Sound;
                self.cancel_drag();
                self.message = "已打开乐谱，撤销可恢复上一个作品";
            }
            Err(e) => self.message = e,
        }
    }
    pub fn notice(&mut self, text: &'static str) {
        self.notice_age = 0;
        self.message = text;
    }
    pub fn command(&self) -> u8 {
        self.command
    }
    pub fn complete(&mut self) {
        self.command = 0;
    }
    pub fn changed(&self) -> bool {
        self.changed
    }
    pub fn pending(&self) -> bool {
        self.restart
    }
    pub fn synced(&mut self) {
        self.restart = false;
        self.changed = false;
    }
    pub fn show(&mut self, pane: Pane) {
        self.cancel_drag();
        self.pane = if self.pane == pane { Pane::Sound } else { pane };
        self.message = HINT;
    }
    /// Step through the visible ordering, including rotating groups and rests.
    pub fn adjacent_pad(&mut self, forward: bool, lap: u32) {
        fn visit(n: &crate::score::Node, lap: u32, ids: &mut Vec<Id>) {
            let children = n.children();
            if children.is_empty() {
                ids.push(n.id);
                return;
            }
            let start = if n.orbit() {
                lap as usize % children.len()
            } else {
                0
            };
            for child in children[start..].iter().chain(&children[..start]) {
                visit(child, lap, ids);
            }
        }
        let mut ids = Vec::new();
        visit(self.score.active(), lap, &mut ids);
        let at = ids.iter().position(|id| *id == self.selected).unwrap_or(0);
        let by = if forward { 1 } else { ids.len() - 1 };
        self.tap(ids[(at + by) % ids.len()]);
    }
    pub fn tap(&mut self, id: Id) {
        if self.draft.is_some() || self.score.sound(id).is_none() {
            return;
        }
        self.cancel_drag();
        if matches!(self.pane, Pane::Library | Pane::Files) {
            self.pane = Pane::Sound;
        }
        self.selected = id;
        self.message = HINT;
        self.audition();
    }
    pub fn audition(&mut self) {
        let mut sound = self.selected_sound();
        // A preview is independent of whether this pad participates in the loop.
        sound.muted = false;
        self.preview = Some(sound);
        self.flash = Some((self.selected, 0));
        self.cooldown = 68;
    }
    #[effects]
    fn take_preview(&mut self) -> Option<Sound> {
        self.preview.take()
    }
    pub fn update_preview(&mut self, dt: u16) {
        self.cooldown = self.cooldown.saturating_sub(dt);
        if let Some((id, age)) = self.flash {
            let age = age.saturating_add(dt);
            self.flash = (age < PREVIEW_MS).then_some((id, age));
        }
    }
    /// Split relative to the playhead, so the same gesture works on both axes.
    pub fn split_notes(&mut self, together: bool) {
        let column = self.score.direction.vertical() != together;
        let rev = self.revision;
        self.action(Action::Edit(Edit::Split(column)));
        if self.revision != rev {
            self.pane = Pane::Sound;
            self.audition();
        }
    }
    pub fn tweak(&mut self, op: Edit) {
        self.action(Action::Edit(op));
        if matches!(
            op,
            Edit::Step(_) | Edit::Pitch(_) | Edit::Gain(_) | Edit::Instrument(_)
        ) {
            self.audition();
        }
    }
    pub fn play_key(&mut self, key: u8) {
        let sound = self.selected_sound();
        let pitch = sound.pitch;
        let chord = if sound.instrument.pitched() {
            self.score.chord()
        } else {
            Chord::default()
        };
        let target = chord.ring_pitch(pitch, key);
        self.tweak(Edit::Pitch(target as i8 - pitch as i8));
    }
    pub fn drag(&mut self, id: Id) {
        if self.draft.is_some() {
            return;
        }
        let Some(sound) = self.score.sound(id) else {
            return;
        };
        self.selected = id;
        self.hover = 0;
        self.message = HINT;
        self.tuning = Some(Tuning {
            id,
            sound,
            axis: if self.pane == Pane::Layout {
                Axis::Swap
            } else {
                Axis::Free
            },
        });
    }
    pub fn tune(&mut self, dx: i32, dy: i32) {
        let Some(mut t) = self.tuning else {
            return;
        };
        let Some(start) = self.score.sound(t.id) else {
            return;
        };
        if t.axis == Axis::Free {
            if dx.abs().max(dy.abs()) < 6 {
                return;
            }
            t.axis = if dy.abs() >= dx.abs() {
                Axis::Pitch
            } else {
                Axis::Gain
            };
        }
        let mut next = start;
        match t.axis {
            Axis::Pitch => {
                next.pitch = self.score.chord().step(
                    start,
                    (-(dy / if self.portrait { 36 } else { 20 })).clamp(-72, 72) as i8,
                )
            }
            Axis::Gain => next.gain = (i32::from(start.gain) + dx / 2).clamp(0, 100) as u8,
            _ => return,
        }
        let changed = t.sound != next;
        t.sound = next;
        self.tuning = Some(t);
        if changed && self.cooldown == 0 {
            self.audition();
        }
    }
    pub fn gain(&mut self, gain: u8) {
        let gain = gain.min(100);
        let Some(mut t) = self.tuning else {
            self.tweak(Edit::Gain(gain as i8 - self.selected_sound().gain as i8));
            return;
        };
        t.axis = Axis::Gain;
        t.sound.gain = gain;
        self.tuning = Some(t);
        if self.cooldown == 0 {
            self.audition();
        }
    }
    pub fn target(&mut self, id: Id) {
        self.hover = id;
    }
    pub fn cancel_drag(&mut self) {
        self.tuning = None;
        self.hover = 0;
    }
    pub fn release(&mut self, target: Id) {
        let Some(t) = self.tuning.take() else { return };
        self.hover = 0;
        let Some(start) = self.score.sound(t.id) else {
            return;
        };
        self.selected = t.id;
        match t.axis {
            Axis::Swap if target != 0 && target != t.id => {
                self.action(Action::Edit(Edit::Swap(target)))
            }
            Axis::Pitch | Axis::Gain if start != t.sound => {
                let op = if t.axis == Axis::Pitch {
                    Edit::Pitch(t.sound.pitch as i8 - start.pitch as i8)
                } else {
                    Edit::Gain(t.sound.gain as i8 - start.gain as i8)
                };
                self.tweak(op);
            }
            _ => {}
        }
    }
}

#[component]
pub struct Pad(pub Id);

// Bridge editor metadata to the independent player before the scanner runs.
#[system(order=Animation)]
pub fn bind(
    d: model!(Editor),
    t: model!(Transport),
    pads: query!(Pad, mut Voice),
    dt: res!(mirui::ecs::DeltaTimeMs),
) {
    d.feedback(dt.0);
    if d.flash().is_some() {
        d.update_preview(dt.0);
    }
    if !d.changed() {
        return;
    }
    let s = d.score();
    if d.pending() {
        t.restart();
    }
    d.synced();
    t.configure(s.bpm, s.beats, s.direction);
    let draft = d.draft().filter(|p| p.listening == Some(Change::Remap));
    let playing = draft
        .as_ref()
        .map_or_else(|| s.active(), |p| p.mapped.as_ref());
    for (pad, voice) in pads {
        if let Some(sound) = playing.find(pad.0).and_then(crate::score::Node::sound) {
            voice.sound = sound;
        }
    }
}

fn under<'a>(
    x: Fixed,
    y: Fixed,
    pads: impl IntoIterator<Item = (Entity, &'a Pad)>,
    outputs: &Outputs<LayoutGeometry>,
) -> Id {
    pads.into_iter()
        .find_map(|(entity, pad)| {
            let g = outputs.get(entity)?;
            let p = g.transform().apply_rect(g.border_rect())?;
            (x >= p[0].x && x < p[2].x && y >= p[0].y && y < p[2].y).then_some(pad.0)
        })
        .unwrap_or(0)
}
#[event]
pub fn moving(
    d: model!(Editor),
    e: event!(DragMove),
    pads: query!(Entity, Pad),
    outputs: res!(Outputs<LayoutGeometry>),
) {
    if d.pane() == Pane::Layout {
        d.target(under(e.x, e.y, pads, &outputs));
    } else {
        d.tune(e.dx.to_int(), e.dy.to_int());
    }
}
#[event]
pub fn dropped(
    d: model!(Editor),
    e: event!(DragEnd),
    pads: query!(Entity, Pad),
    outputs: res!(Outputs<LayoutGeometry>),
) {
    d.release(under(e.x, e.y, pads, &outputs));
}

// Turn the page just after the playhead wraps, so the following scan sees
// the new layout even when a chord becomes a run of individual notes.
#[system(order=PreRender)]
pub fn turn_page(d: model!(Editor), t: model!(Transport)) {
    if d.last_lap() != t.lap() {
        d.follow(t.lap());
    }
}
