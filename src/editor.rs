use crate::harmony::{Change, Chord};
use crate::music::{Instrument, Sound, Transport, Voice};
use crate::notation::Notation;
use crate::score::{Edit, Id, Score, preset, songs};
use crate::studio::Key;
use mirui::prelude::*;
use mirui::ui::{LayoutGeometry, Outputs};
use std::collections::VecDeque;
use std::rc::Rc;

type Snapshot = (Rc<Score>, Id, Option<usize>, bool, Vec<Id>);
#[path = "lift.rs"]
pub(crate) mod lift;
#[path = "quick.rs"]
pub mod quick;
use crate::score::pattern::Brush;
use lift::{Flight, Tile};
use quick::{Op, Settings, Tool};
const HISTORY: usize = 64;
pub const HINT: &str =
    "点音块试听     /     上下拖调音高，左右拖调音量     /     点小节旁的 + 复制小节";
#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pane {
    #[default]
    Sound,
    Layout,
    Write,
    Select,
    Guide,
    Library,
    Quick,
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
    SongBundle,
    Rename,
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
    pub notation: Notation,
    #[observe]
    pub reading: bool,
    #[observe]
    pub quick: Settings,
    #[observe]
    pub tool: Option<Tool>,
    #[observe]
    pub problem: Option<&'static str>,
    #[observe]
    pub resume: bool,
    original: Option<Snapshot>,
    stroke: Option<(i32, i32)>,
    #[observe]
    pub library_page: usize,
    #[observe]
    pub kit: Option<bool>,
    #[observe]
    pub light: bool,
    #[observe]
    pub reduced_motion: bool,
    #[observe]
    pub portrait: bool,
    #[observe]
    pub viewport_height: i32,
    #[observe]
    pub selected: Id,
    #[observe]
    pub marks: Vec<Id>,
    #[observe]
    pub clipboard: Option<Rc<String>>,
    #[observe]
    pub octave: u8,
    #[observe]
    pub insert: bool,
    #[observe]
    pub(crate) flight: Option<Rc<Flight>>,
    #[observe]
    pub box_armed: bool,
    #[observe]
    pub(crate) area: Option<Tile>,
    box_origin: Option<(i32, i32)>,
    brush: Option<(Vec<Id>, Id, bool)>,
    additive: bool,
    brush_tip: Option<(i32, i32)>,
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
        let opening = songs::FIRST + songs::ENCORE;
        let score = Rc::new(preset(opening));
        Self {
            selected: score.active().focus(),
            marks: Vec::new(),
            clipboard: None,
            octave: 4,
            insert: false,
            flight: None,
            box_armed: false,
            area: None,
            box_origin: None,
            brush: None,
            additive: false,
            brush_tip: None,
            score,
            draft: None,
            english: false,
            notation: Notation::default(),
            reading: false,
            quick: Settings::default(),
            tool: None,
            problem: None,
            resume: false,
            original: None,
            stroke: None,
            library_page: 0,
            kit: None,
            light: false,
            reduced_motion: false,
            portrait: false,
            viewport_height: crate::H as i32,
            preset: Some(opening),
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
    // The scratch score is committed only if the entire batch succeeds.
    // Resolve relative instrument buttons once, before touching mixed voices.
    fn apply_selection(&self, next: &mut Score, op: Edit) -> Result<Id, &'static str> {
        if self.pane != Pane::Select
            || !matches!(
                op,
                Edit::Instrument(_) | Edit::Step(_) | Edit::Pitch(_) | Edit::Gain(_) | Edit::Mute
            )
        {
            return next.apply(self.selected, op);
        }
        let lead = self.selected_sound();
        if self.marks.is_empty() {
            return Err("请先选中音块");
        }
        let mute = self
            .marks
            .iter()
            .any(|&id| next.sound(id).is_some_and(|s| !s.muted));
        for &id in &self.marks {
            let s = next.sound(id).ok_or("请先选中音块")?;
            let edit = match op {
                Edit::Instrument(by) => {
                    let target = (lead.instrument as i16 + by as i16)
                        .rem_euclid(Instrument::ALL.len() as i16);
                    Edit::Instrument(target as i8 - s.instrument as i8)
                }
                Edit::Mute if s.muted == mute => continue,
                _ => op,
            };
            next.apply(id, edit)?;
        }
        Ok(self.selected)
    }
    fn mark(&mut self, id: Id, add: bool) {
        if self.score.sound(id).is_none() || self.marks.contains(&id) == add {
            return;
        }
        if add {
            self.marks.push(id);
            self.selected = id;
        } else {
            self.marks.retain(|&other| other != id);
            if self.selected == id
                && let Some(&last) = self.marks.last()
            {
                self.selected = last;
            }
        }
        self.message = HINT;
    }
    fn current(&self) -> Snapshot {
        (
            self.score.clone(),
            self.selected,
            self.preset,
            self.insert,
            self.marks.clone(),
        )
    }
    fn push(&mut self) {
        if self.past.len() == HISTORY {
            self.past.pop_front();
        }
        self.past.push_back(self.current());
        self.future.clear();
    }
    fn replace(&mut self, next: Snapshot, restart: bool) {
        (
            self.score,
            self.selected,
            self.preset,
            self.insert,
            self.marks,
        ) = next;
        self.kit = None;
        self.flight = None;
        if !matches!(self.pane, Pane::Select | Pane::Quick) {
            self.box_armed = false;
            self.marks.clear();
        }
        self.marks.retain(|id| self.score.sound(*id).is_some());
        if self.pane == Pane::Select
            && !self.marks.is_empty()
            && !self.marks.contains(&self.selected)
        {
            self.marks = vec![self.selected];
        }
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
    pub fn additive(&mut self, down: bool) {
        self.additive = down;
    }
    pub fn select_set(&mut self, same_voice: bool) {
        if self.draft.is_some() || self.focus_mode {
            return;
        }
        if self.pane != Pane::Select {
            self.show(Pane::Select);
        }
        let voice = self.selected_sound().instrument;
        fn collect(n: &crate::score::Node, voice: Option<Instrument>, out: &mut Vec<Id>) {
            if let Some(s) = n.sound()
                && voice.is_none_or(|v| v == s.instrument)
            {
                out.push(n.id);
            }
            for child in n.children() {
                collect(child, voice, out);
            }
        }
        self.marks.clear();
        collect(
            self.score.active(),
            same_voice.then_some(voice),
            &mut self.marks,
        );
    }
    pub fn clear_marks(&mut self) {
        self.marks.clear();
    }
    pub fn shift_octave(&mut self, by: i8) {
        self.octave = self.octave.saturating_add_signed(by).clamp(1, 5);
    }
    pub fn insertion(&mut self) {
        self.insert = !self.insert;
    }
    pub fn paste_phrase(&mut self, text: &str) {
        if self.pane != Pane::Write || self.draft.is_some() || self.focus_mode {
            return;
        }
        let mut score = (*self.score).clone();
        let first = score.page;
        match score.write_phrase(self.selected, self.insert, self.octave, text) {
            Ok(last) => {
                self.cancel_drag();
                self.push();
                // Let Space play the entire passage after a multi-bar paste.
                if score.page != first {
                    score.page = first;
                    self.pane = Pane::Sound;
                    let cursor = score.active().focus();
                    self.replace((Rc::new(score), cursor, None, false, vec![]), true);
                } else {
                    self.replace((Rc::new(score), last, None, true, vec![]), true);
                    if !self.selected_sound().muted {
                        self.audition();
                    }
                }
            }
            Err(message) => self.notice(message),
        }
    }
    pub fn enter_note(&mut self, degree: u8) {
        if self.draft.is_some() || self.focus_mode || degree > 8 {
            return;
        }
        if self.pane != Pane::Write {
            self.show(Pane::Write);
        }
        let pitch = self.score.chord().degree_pitch(self.octave, degree);
        let rev = self.revision;
        self.action(Action::Edit(Edit::Enter {
            pitch,
            insert: self.insert,
        }));
        if self.revision != rev || self.message == HINT {
            if pitch.is_some() {
                self.audition();
            } else {
                self.preview = None;
                self.flash = None;
            }
        }
    }
    pub(crate) fn brush_line(
        &mut self,
        tiles: Vec<(Id, Tile)>,
        start: (i32, i32),
        end: (i32, i32),
    ) {
        if self.brush.is_none() {
            return;
        }
        let (sx, sy) = self.brush_tip.unwrap_or(start);
        let (dx, dy) = (end.0 - sx, end.1 - sy);
        // Cover even narrow pads when pointer events are coalesced.
        let steps = (dx.abs().max(dy.abs()) / 6).clamp(1, 600);
        for i in 0..=steps {
            if let Some(&(id, _)) = tiles
                .iter()
                .find(|(_, tile)| tile.contains(sx + dx * i / steps, sy + dy * i / steps))
            {
                self.brush_to(id);
            }
        }
        self.brush_tip = Some(end);
    }
    pub fn brush_to(&mut self, id: Id) {
        if let Some((_, _, add)) = self.brush {
            self.mark(id, add);
        }
    }
    pub fn begin_chord(&mut self, was_playing: bool) {
        if self.reading || self.draft.is_some() {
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
        self.box_armed = false;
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
        if let Some(f) = &mut self.flight
            && Rc::make_mut(f).tick(dt)
        {
            self.flight = None;
        }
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
            height.clamp(crate::PORTRAIT_MIN, 3000)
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
    pub fn quick_op(&mut self, op: Op, running: bool) {
        self.command_quick(op, running);
    }
    pub(crate) fn stroke_move(&mut self, tiles: Vec<(Id, Tile)>, x: i32, y: i32, finish: bool) {
        self.paint_path(&tiles, x, y, finish);
    }
    pub fn display_notes(&mut self, notation: Notation) {
        self.notation = notation;
    }
    pub fn note_picker(&mut self, open: bool) {
        if self.draft.is_some() {
            return;
        }
        self.cancel_drag();
        self.reset_pointer();
        self.reading = open;
        self.message = HINT;
    }
    pub fn reduce_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
    }
    pub fn light_mode(&mut self, light: bool) {
        self.light = light;
    }
    pub fn language(&mut self, english: bool) {
        self.english = english;
    }
    pub fn select_bar(&mut self, index: usize) {
        if self.draft.is_none() && index < self.score.count() {
            self.kit = None;
            self.cancel_drag();
            Rc::make_mut(&mut self.score).page = index;
            self.selected = self.score.active().focus();
            self.marks.clear();
            self.box_armed = false;
            self.insert = false;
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
            && !matches!(self.pane, Pane::Select | Pane::Write | Pane::Quick)
            && self.tool.is_none()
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
        self.cancel_drag();
        if matches!(action, Edit(crate::score::Edit::Preset(_))) {
            self.kit = None;
            self.pane = Pane::Sound;
            self.marks.clear();
            self.box_armed = false;
            self.insert = false;
            self.octave = 4;
        }
        match action {
            Edit(op) => {
                let mut next = (*self.score).clone();
                let selected = match self.apply_selection(&mut next, op) {
                    Ok(id) => id,
                    Err(e) => {
                        self.notice(e);
                        return;
                    }
                };
                if self.score.as_ref() == &next {
                    if matches!(op, crate::score::Edit::Preset(_)) {
                        self.restart = true;
                        self.changed = true;
                    }
                    self.selected = selected;
                    if matches!(op, crate::score::Edit::Enter { .. }) {
                        self.insert = true;
                    }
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
                        | crate::score::Edit::Enter { .. }
                        | crate::score::Edit::Split(_)
                );
                let insert = match op {
                    crate::score::Edit::Enter { .. } => true,
                    crate::score::Edit::Preset(_) | crate::score::Edit::RemoveBar => false,
                    _ => self.insert,
                };
                let marks = if next.page == self.score.page {
                    self.marks.clone()
                } else {
                    Vec::new()
                };
                self.replace((Rc::new(next), selected, label, insert, marks), restart);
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
            SongBundle => self.command = 6,
            Rename => self.command = 7,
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
        let score = self
            .original
            .as_ref()
            .map_or(self.score.as_ref(), |s| s.0.as_ref());
        if score.count() == 1 {
            return serde_json::to_string_pretty(score).unwrap();
        }
        serde_json::to_string(score).expect("score has a finite tree")
    }
    pub fn flip_library(&mut self) {
        self.library_page = (self.library_page + 1) % songs::SHELVES.len();
    }
    pub fn voice_bank(&mut self, kit: bool) {
        self.kit = Some(kit);
    }
    pub fn rename(&mut self, name: &str) {
        if self.draft.is_some() {
            return;
        }
        let mut next = self.current();
        if Rc::make_mut(&mut next.0).rename(name).is_err() {
            return;
        }
        if self.score.title != next.0.title {
            self.push();
            self.replace(next, false);
        }
    }
    pub fn load(&mut self, json: &str) {
        if self.draft.is_some() {
            return;
        }
        match Score::from_json(json) {
            Ok(score) => {
                self.push();
                let selected = score.active().focus();
                self.replace((Rc::new(score), selected, None, false, vec![]), true);
                self.marks.clear();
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
        self.box_armed = false;
        self.pane = if self.pane == pane { Pane::Sound } else { pane };
        if self.pane != Pane::Quick && self.pane != Pane::Select {
            self.marks.clear();
        }
        self.quick.brush = Brush::Pick;
        if self.pane == Pane::Write {
            self.insert = !self.score.active().children().is_empty();
        }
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
        self.tap_at(id, 70);
    }
    pub fn tap_at(&mut self, id: Id, level: u8) {
        if self.pane == Pane::Quick && !self.focus_mode && self.score.sound(id).is_some() {
            self.marks.clear();
            if self.quick.brush != Brush::Pick {
                self.ink_start(0, 0);
                self.paint_at(id, level);
                self.end_try(true);
                return;
            }
        }
        if self.draft.is_some() || self.score.sound(id).is_none() {
            return;
        }
        self.kit = None;
        self.cancel_drag();
        if self.additive && !self.focus_mode && self.pane != Pane::Select {
            self.show(Pane::Select);
            self.marks.push(self.selected);
        }
        if self.pane == Pane::Select {
            self.mark(id, !self.marks.contains(&id));
            return;
        }
        if self.pane == Pane::Write {
            self.insert = false;
        }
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
        if self.pane == Pane::Select && self.marks.is_empty() {
            self.notice("请先选中音块");
            return;
        }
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
    pub fn grab(&mut self, id: Id) {
        self.drag(id);
        if let Some(t) = &mut self.tuning {
            t.axis = Axis::Swap;
        }
    }
    pub(crate) fn drag_at(&mut self, id: Id, x: i32, y: i32) {
        if self.pane == Pane::Quick && self.quick.brush != Brush::Pick && !self.focus_mode {
            self.ink_start(x, y);
            return;
        }
        self.drag(id);
        if self.pane == Pane::Select && self.tuning.is_some() && self.marks.len() > 1 {
            let mut flight = Flight::default();
            flight.grab = Some((x, y));
            self.flight = Some(Rc::new(flight));
        }
    }
    pub fn drag(&mut self, id: Id) {
        if self.draft.is_some() {
            return;
        }
        let Some(sound) = self.score.sound(id) else {
            return;
        };
        self.cancel_drag();
        if self.pane == Pane::Select && (!self.marks.contains(&id) || self.additive) {
            self.brush_tip = None;
            let add = !self.marks.contains(&id);
            self.brush = Some((self.marks.clone(), self.selected, add));
            self.mark(id, add);
            return;
        }
        self.selected = id;
        self.hover = 0;
        self.message = HINT;
        self.tuning = Some(Tuning {
            id,
            sound,
            axis: if matches!(self.pane, Pane::Layout | Pane::Write | Pane::Select) {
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
    pub fn copy_pads(&mut self) {
        if self.draft.is_some() {
            return;
        }
        let ids = if self.pane == Pane::Select {
            &self.marks[..]
        } else {
            std::slice::from_ref(&self.selected)
        };
        if let Some(data) = self.score.clip(ids, self.seen_lap) {
            self.clipboard = Some(Rc::new(data));
            self.notice("已复制音块");
        } else {
            self.notice("请先选中音块");
        }
    }
    pub fn paste_pads(&mut self, clip_text: &str) {
        if self.draft.is_some() || self.focus_mode {
            return;
        }
        let text = if clip_text.is_empty() {
            self.clipboard.as_deref().map_or("", |v| v.as_str())
        } else {
            clip_text
        };
        let targets = if self.pane == Pane::Select && !self.marks.is_empty() {
            &self.marks[..]
        } else {
            std::slice::from_ref(&self.selected)
        };
        let (next, marks) = match self.score.with_clip(text, targets) {
            Ok(v) => v,
            Err(msg) => {
                self.notice(msg);
                return;
            }
        };
        if !clip_text.is_empty() {
            self.clipboard = Some(Rc::new(clip_text.to_owned()));
        }
        self.cancel_drag();
        self.push();
        self.pane = Pane::Select;
        self.box_armed = false;
        self.replace(
            (Rc::new(next), *marks.last().unwrap(), None, true, marks),
            true,
        );
    }
    pub fn box_mode(&mut self) {
        if self.focus_mode || self.draft.is_some() {
            return;
        }
        if self.pane != Pane::Select {
            self.show(Pane::Select);
        }
        self.cancel_drag();
        self.box_armed = !self.box_armed;
    }
    pub fn begin_box(&mut self, x: i32, y: i32) {
        if self.pane != Pane::Select || !self.box_armed {
            return;
        }
        self.cancel_drag();
        self.box_origin = Some((x, y));
        self.brush = Some((self.marks.clone(), self.selected, self.additive));
        self.area = Some(Tile { x, y, w: 1, h: 1 });
    }
    pub(crate) fn box_move(&mut self, tiles: Vec<(Id, Tile)>, x: i32, y: i32) {
        let (Some((a, b)), Some((old, lead, add))) = (self.box_origin, &self.brush) else {
            return;
        };
        let r = Tile {
            x: x.min(a),
            y: y.min(b),
            w: (x - a).abs().max(1),
            h: (y - b).abs().max(1),
        };
        self.area = Some(r);
        self.marks = if *add { old.clone() } else { Vec::new() };
        self.selected = *lead;
        for (id, tile) in tiles {
            if r.intersects(tile) {
                self.mark(id, true);
            }
        }
    }
    pub fn end_box(&mut self) {
        self.brush = None;
        self.box_armed = false;
        self.box_origin = None;
        self.area = None;
    }
    pub(crate) fn carry(&mut self, tiles: Vec<(Id, Tile)>, x: i32, y: i32, hit: Id) {
        let Some(t) = self.tuning else { return };
        let f = self
            .flight
            .get_or_insert_with(|| Rc::new(Flight::default()));
        let ids = if self.pane == Pane::Select {
            self.marks.as_slice()
        } else {
            std::slice::from_ref(&t.id)
        };
        Rc::make_mut(f).follow(&tiles, ids, t.id, (x, y), hit, self.portrait);
        self.hover = hit;
    }
    pub(crate) fn drop_tiles(&mut self, tiles: Vec<(Id, Tile)>, x: i32, y: i32) {
        let hit = tiles
            .iter()
            .find(|(_, r)| r.contains(x, y))
            .map_or(0, |v| v.0);
        if self.area.is_some() {
            self.box_move(tiles, x, y);
            self.end_box();
            return;
        }
        if self.brush.is_some() {
            self.brush_to(hit);
            self.release(0);
            return;
        }
        let Some(t) = self.tuning.filter(|t| t.axis == Axis::Swap) else {
            self.release(hit);
            return;
        };
        let grouped = self.pane == Pane::Select;
        let ids = if grouped {
            self.marks.clone()
        } else {
            vec![t.id]
        };
        let mut flight = self.flight.take().unwrap_or_default();
        let f = Rc::make_mut(&mut flight);
        f.follow(&tiles, &ids, t.id, (x, y), hit, self.portrait);
        self.tuning = None;
        self.hover = 0;
        let commit = !f.moves.is_empty();
        if commit {
            let mut next = (*self.score).clone();
            next.permute(&f.moves);
            let marks = if grouped {
                f.moves.iter().take(ids.len()).map(|v| v.1).collect()
            } else {
                Vec::new()
            };
            self.push();
            self.replace((Rc::new(next), hit, None, self.insert, marks), false);
        } else if grouped && hit != 0 && hit != t.id {
            self.notice("整组选区放不下，已归位");
        }
        f.land(&tiles, commit);
        self.flight = Some(flight);
    }
    pub fn target(&mut self, id: Id) {
        self.hover = id;
    }
    pub fn cancel_drag(&mut self) {
        if self.stroke.is_some() {
            self.end_try(false);
        }
        if let Some((marks, selected, _)) = self.brush.take() {
            self.marks = marks;
            self.selected = selected;
        }
        self.area = None;
        self.box_origin = None;
        self.flight = None;
        self.tuning = None;
        self.hover = 0;
    }
    pub fn release(&mut self, target: Id) {
        if self.brush.take().is_some() {
            return;
        }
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

fn rectangle(entity: Entity, outputs: &Outputs<LayoutGeometry>) -> Option<Tile> {
    let g = outputs.get(entity)?;
    let p = g.transform().apply_rect(g.border_rect())?;
    let (x, y) = (p[0].x.to_int(), p[0].y.to_int());
    Some(Tile {
        x,
        y,
        w: p[2].x.to_int() - x,
        h: p[2].y.to_int() - y,
    })
}
fn rectangles<'a>(
    pads: impl IntoIterator<Item = (Entity, &'a Pad)>,
    outputs: &Outputs<LayoutGeometry>,
) -> Vec<(Id, Tile)> {
    pads.into_iter()
        .filter_map(|(entity, pad)| Some((pad.0, rectangle(entity, outputs)?)))
        .collect()
}
#[event]
pub fn pad_tapped(
    node: entity!(),
    d: model!(Editor),
    e: event!(Tap),
    pads: query!(Pad),
    outputs: res!(Outputs<LayoutGeometry>),
) {
    let Some(pad) = pads.get(node) else {
        return;
    };
    if d.pane() == Pane::Quick
        && d.quick().brush != Brush::Pick
        && !d.focus_mode()
        && let Some(tile) = rectangle(node, &outputs)
    {
        d.tap_at(
            pad.0,
            tile.level(e.x.to_int(), e.y.to_int(), d.score().direction.vertical()),
        );
    } else {
        d.tap(pad.0);
    }
}
#[event]
pub fn moving(
    d: model!(Editor),
    e: event!(DragMove),
    pads: query!(Entity, Pad),
    outputs: res!(Outputs<LayoutGeometry>),
) {
    if d.pane() == Pane::Quick && d.quick().brush != Brush::Pick && !d.focus_mode() {
        d.stroke_move(
            rectangles(pads, &outputs),
            e.x.to_int(),
            e.y.to_int(),
            false,
        );
        return;
    }
    if d.pane() != Pane::Select && !d.tuning().is_some_and(|t| t.axis == Axis::Swap) {
        d.tune(e.dx.to_int(), e.dy.to_int());
        return;
    }
    let (x, y) = (e.x.to_int(), e.y.to_int());
    let tiles = rectangles(pads, &outputs);
    if d.area().is_some() {
        d.box_move(tiles, x, y);
    } else if d.tuning().is_some_and(|t| t.axis == Axis::Swap) {
        let hit = tiles
            .iter()
            .find(|(_, r)| r.contains(x, y))
            .map_or(0, |p| p.0);
        d.carry(tiles, x, y, hit);
    } else {
        d.brush_line(tiles, (x - e.dx.to_int(), y - e.dy.to_int()), (x, y));
    }
}
#[event]
pub fn dropped(
    d: model!(Editor),
    e: event!(DragEnd),
    pads: query!(Entity, Pad),
    outputs: res!(Outputs<LayoutGeometry>),
) {
    if d.pane() == Pane::Quick && d.quick().brush != Brush::Pick && !d.focus_mode() {
        d.stroke_move(rectangles(pads, &outputs), e.x.to_int(), e.y.to_int(), true);
        return;
    }
    d.drop_tiles(rectangles(pads, &outputs), e.x.to_int(), e.y.to_int());
}

// Turn the page just after the playhead wraps, so the following scan sees
// the new layout even when a chord becomes a run of individual notes.
#[system(order=PreRender)]
pub fn turn_page(d: model!(Editor), t: model!(Transport)) {
    if d.last_lap() != t.lap() {
        d.follow(t.lap());
    }
}
