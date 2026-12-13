//! Transient previews and pointer strokes share a single undo boundary.
use super::*;
use crate::{
    feel::Feel,
    score::pattern::{Brush, Locks, Pattern, Variation},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Stamp,
    Groove,
    Vary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Steps,
    Hits,
    Rotate,
    Swing,
    Human,
    Repeats,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Paint(Brush),
    Open(Tool),
    Shape(u8),
    Step(u8),
    Kit(Instrument),
    Adjust(Knob, i8),
    Layer(bool),
    All(bool),
    Style(Variation),
    Lock(u8),
    Shuffle,
    Reset,
    Listen,
    Done(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub brush: Brush,
    pub ink: Sound,
    pub pattern: Pattern,
    pub shape: u8,
    pub layer: bool,
    pub feel: Feel,
    pub changed: [bool; 3],
    pub all: bool,
    pub style: Variation,
    pub seed: u32,
    pub locks: Locks,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            brush: Brush::Pick,
            ink: Sound::new(Instrument::Bell, 60),
            pattern: Pattern::default(),
            shape: 0,
            layer: false,
            feel: Feel::default(),
            changed: [false; 3],
            all: true,
            style: Variation::Bounce,
            seed: 0,
            locks: Locks::default(),
        }
    }
}

impl Settings {
    fn set(&mut self, op: Op) {
        use Knob::*;
        let p = &mut self.pattern;
        match op {
            Op::Shape(index) => {
                use Instrument::*;
                let (instrument, hits, rotation) = match index {
                    0 => (Kick, 4, 0),
                    1 => (Snare, 2, 4),
                    2 => (Hat, 4, 2),
                    3 => (Hat, 16, 0),
                    4 => (Rim, 5, 0),
                    _ => (Snare, 8, 0),
                };
                self.shape = index;
                *p = Pattern {
                    instrument,
                    steps: 16,
                    hits,
                    rotation,
                    roll: index == 5,
                    mask: None,
                };
            }
            Op::Step(i) => {
                p.toggle(i);
                self.shape = 6;
            }
            Op::Kit(inst) => p.instrument = inst,
            Op::Adjust(k, delta) => {
                let adj = |v: u8, max: u8| v.saturating_add_signed(delta).min(max);
                match k {
                    Steps => {
                        p.steps = adj(p.steps, 20).max(2);
                        p.hits = p.hits.min(p.steps);
                        p.rotation %= p.steps;
                    }
                    Hits => p.hits = adj(p.hits, p.steps),
                    Rotate => {
                        p.rotation = (i16::from(p.rotation) + i16::from(delta))
                            .rem_euclid(i16::from(p.steps))
                            as u8
                    }
                    Swing => {
                        self.feel.swing = adj(self.feel.swing, 100);
                        self.changed[0] = true;
                    }
                    Human => {
                        self.feel.human = adj(self.feel.human, 100);
                        self.changed[1] = true;
                    }
                    Repeats => {
                        self.feel.repeats = adj(self.feel.repeats, 8).max(1);
                        self.changed[2] = true;
                    }
                }
                if matches!(k, Steps | Hits | Rotate) {
                    self.shape = 6;
                    if k != Rotate {
                        p.mask = None;
                        p.roll = false;
                    }
                }
            }
            Op::Layer(v) => self.layer = v,
            Op::All(v) => self.all = v,
            Op::Style(v) => self.style = v,
            Op::Shuffle => self.seed = self.seed.wrapping_add(1),
            Op::Lock(0) => self.locks.pitch = !self.locks.pitch,
            Op::Lock(1) => self.locks.rhythm = !self.locks.rhythm,
            Op::Lock(_) => self.locks.voice = !self.locks.voice,
            Op::Reset => {
                self.feel = Feel::default();
                self.changed = [true; 3];
            }
            _ => {}
        }
    }
}
impl Tile {
    pub(super) fn level(self, x: i32, y: i32, vertical: bool) -> u8 {
        let v = if vertical {
            (x - self.x) * 100 / self.w.max(1)
        } else {
            100 - (y - self.y) * 100 / self.h.max(1)
        };
        v.clamp(0, 100) as u8
    }
}
impl Editor {
    fn begin_try(&mut self) {
        self.original = Some(self.current());
    }
    pub(super) fn end_try(&mut self, keep: bool) {
        let Some((score, id, preset, insert, marks)) = self.original.take() else {
            return;
        };
        let candidate = self.current();
        self.score = score;
        self.selected = id;
        self.preset = preset;
        self.insert = insert;
        self.marks = marks;
        self.stroke = None;
        self.changed = true;
        if keep && self.score != candidate.0 {
            self.push();
            self.replace(
                (candidate.0, candidate.1, None, candidate.3, candidate.4),
                self.tool.is_some(),
            );
        }
    }
    pub(super) fn command_quick(&mut self, op: Op, running: bool) {
        if self.draft.is_some() || self.reading {
            return;
        }
        match op {
            Op::Paint(b) => {
                self.cancel_drag();
                self.quick.ink = self.selected_sound();
                self.quick.brush = b;
                self.marks.clear();
                return;
            }
            Op::Open(tool) => {
                if self.tool.is_some() {
                    return;
                }
                self.cancel_drag();
                self.resume = running;
                self.begin_try();
                self.reset_pointer();
                self.message = HINT;
                self.tool = Some(tool);
                self.quick.layer = self.score.active().sound().is_none() && self.marks.is_empty();
                self.quick.feel = self.selected_sound().feel;
                self.quick.changed = [false; 3];
                self.quick.all = tool == Tool::Vary && self.marks.is_empty();
            }
            Op::Done(keep) => {
                if self.tool.is_none() {
                    return;
                }
                self.end_try(keep && self.problem.is_none());
                self.problem = None;
                self.tool = None;
                self.quick.brush = Brush::Pick;
                self.reset_pointer();
                self.restart = true;
                return;
            }
            Op::Listen => return,
            _ => self.quick.set(op),
        }
        let (Some(tool), Some((src, id, _, _, marks))) = (self.tool, self.original.as_ref()) else {
            return;
        };
        // Keep the beat count of factory stamps when the short scan axis
        // has room for only eight (or four) steps. Never truncate a custom beat.
        if tool == Tool::Stamp
            && self.quick.shape < 6
            && matches!(op, Op::Shape(_) | Op::Open(_) | Op::Layer(_))
        {
            let (span, minimum) = if src.direction.vertical() {
                (crate::score::BOARD.1, 34)
            } else {
                (crate::score::BOARD.0, 46)
            };
            let gap = i32::from(src.gap);
            let fits = (span + gap) / (minimum + gap);
            let kit = self.quick.pattern.instrument;
            self.quick.set(Op::Shape(self.quick.shape));
            let p = &mut self.quick.pattern;
            p.instrument = kit;
            let steps = if !self.quick.layer && !marks.is_empty() || fits >= 16 {
                16
            } else if fits >= 8 {
                8
            } else {
                4
            };
            p.rotation = p.rotation * steps / p.steps;
            if self.quick.shape == 3 || p.roll {
                p.hits = if p.roll { steps / 2 } else { steps };
            }
            p.steps = steps;
            p.hits = p.hits.min(steps);
        }
        let q = self.quick;
        let mut next = (**src).clone();
        let ids = if q.all {
            &[][..]
        } else if marks.is_empty() {
            std::slice::from_ref(id)
        } else {
            &marks[..]
        };
        self.problem = None;
        self.selected = *id;
        match tool {
            Tool::Stamp => match q.pattern.stamp(&mut next, q.layer, marks) {
                Ok(cursor) => self.selected = cursor,
                Err(message) => self.problem = Some(message),
            },
            Tool::Groove => next.groove(ids, q.feel, q.changed),
            Tool::Vary => next.vary(ids, q.style, q.locks, q.seed),
        }
        self.score = Rc::new(next);
        self.changed = true;
        self.restart = true;
    }
    pub(super) fn paint_at(&mut self, id: Id, level: u8) {
        self.selected = id;
        Rc::make_mut(&mut self.score).paint(
            id,
            self.quick.brush,
            self.quick.ink,
            level,
            self.octave,
        );
        self.changed = true;
        if self.cooldown == 0 && !self.selected_sound().muted {
            self.audition();
        }
    }
    pub(super) fn paint_path(&mut self, tiles: &[(Id, Tile)], x: i32, y: i32, finish: bool) {
        let Some((sx, sy)) = self.stroke else {
            return;
        };
        let dx = x - sx;
        let dy = y - sy;
        let steps = (dx.abs().max(dy.abs()) / 5).clamp(1, 600);
        let mut last = None;
        for i in 0..=steps {
            let (px, py) = (sx + dx * i / steps, sy + dy * i / steps);
            if let Some(&(id, tile)) = tiles.iter().find(|(_, t)| t.contains(px, py)) {
                let level = tile.level(px, py, self.score.direction.vertical());
                if let Some((prev, l)) = last
                    && prev != id
                {
                    self.paint_at(prev, l);
                }
                last = Some((id, level));
            }
        }
        if let Some((id, l)) = last {
            self.paint_at(id, l);
        }
        self.stroke = Some((x, y));
        if finish {
            self.end_try(true);
        }
    }
    pub(super) fn ink_start(&mut self, x: i32, y: i32) {
        self.cancel_drag();
        self.begin_try();
        self.stroke = Some((x, y));
    }
}
