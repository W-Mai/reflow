//! Layout-native editing. Every step is an ordinary pad, including silent ones.
use super::*;
use crate::feel::Feel;
use crate::music::{Instrument, Sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    Pick,
    Draw,
    Erase,
    Level,
    Melody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub steps: u8,
    pub hits: u8,
    pub rotation: u8,
    pub instrument: Instrument,
    pub roll: bool,
    /// Explicit hits in unrotated order after editing individual cells.
    pub mask: Option<u32>,
}
impl Default for Pattern {
    fn default() -> Self {
        Self {
            steps: 16,
            hits: 4,
            rotation: 0,
            instrument: Instrument::Kick,
            roll: false,
            mask: None,
        }
    }
}
impl Pattern {
    pub fn at(self, i: u8) -> bool {
        let n = u16::from(self.steps.max(1));
        let pos = (u16::from(i) + n - u16::from(self.rotation) % n) % n;
        if let Some(bits) = self.mask {
            bits & 1u32.checked_shl(u32::from(pos)).unwrap_or(0) != 0
        } else if self.roll {
            pos + u16::from(self.hits) >= n
        } else {
            pos * u16::from(self.hits) % n < u16::from(self.hits)
        }
    }
    /// Keep the rotation independent so a custom rhythm can still be shifted.
    pub fn toggle(&mut self, step: u8) {
        if !(2..=20).contains(&self.steps) || step >= self.steps {
            return;
        }
        let mut unrotated = *self;
        unrotated.rotation = 0;
        let mut bits = 0;
        for i in 0..self.steps {
            if unrotated.at(i) {
                bits |= 1 << i;
            }
        }
        let i = (step + self.steps - self.rotation % self.steps) % self.steps;
        bits ^= 1 << i;
        self.mask = Some(bits);
        self.roll = false;
        self.hits = bits.count_ones() as u8;
    }
    pub fn stamp(
        self,
        score: &mut Score,
        layer: bool,
        selection: &[Id],
    ) -> Result<Id, &'static str> {
        if !(2..=20).contains(&self.steps) || self.hits > self.steps {
            return Err("节奏参数有误");
        }
        let direction = score.direction;
        let mut source = score.active().clone();
        let pitch = match self.instrument {
            Instrument::Kick => 34,
            Instrument::Snare => 50,
            Instrument::Hat => 84,
            Instrument::Tom => 48,
            Instrument::Clap => 62,
            Instrument::Rim => 68,
            Instrument::Crash => 81,
            _ => 60 + score.chord().root,
        };
        let make = |i: u8| {
            let mut sound = Sound::new(self.instrument, pitch);
            sound.muted = !self.at(i);
            sound.gain = if self.roll {
                32 + (i.saturating_sub(self.steps - self.hits) as u16 * 65
                    / u16::from(self.hits.saturating_sub(1).max(1))) as u8
            } else if i.is_multiple_of(4) {
                94
            } else if i.is_multiple_of(2) {
                78
            } else {
                63
            };
            sound
        };
        let mut last = source.highest();
        let selected;
        if !layer && !selection.is_empty() {
            let mut ids = source.leaves();
            ids.retain(|id| selection.contains(id));
            if direction.reverse() {
                ids.reverse();
            }
            selected = *ids.first().ok_or("请先选中音块")?;
            for (i, id) in ids.into_iter().enumerate() {
                source.write(id, make(i as u8 % self.steps));
            }
        } else {
            let mut steps = (0..self.steps)
                .map(|i| {
                    let mut n = pad(self.instrument, pitch);
                    n.content = Content::Pad(make(i));
                    n
                })
                .collect::<Vec<_>>();
            if direction.reverse() {
                steps.reverse();
            }
            let mut track = group(direction.vertical(), false, steps);
            number(&mut track, &mut last);
            selected = track.focus();
            if !layer {
                source = track;
            } else if let Content::Group {
                column,
                children,
                orbit: false,
            } = &mut source.content
                && *column != direction.vertical()
            {
                children.push(track);
            } else {
                source = group(!direction.vertical(), false, vec![source, track]);
                source.id = last + 1;
            }
        }
        let original = std::mem::replace(score.active_mut(), source);
        if let Err(error) = score.validate() {
            *score.active_mut() = original;
            return Err(error);
        }
        Ok(selected)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variation {
    Space,
    Bounce,
    Dense,
    Wild,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locks {
    pub pitch: bool,
    pub rhythm: bool,
    pub voice: bool,
}
impl Default for Locks {
    fn default() -> Self {
        Self {
            pitch: false,
            rhythm: false,
            voice: true,
        }
    }
}
impl Node {
    pub(crate) fn leaves(&self) -> Vec<Id> {
        fn visit(n: &Node, out: &mut Vec<Id>) {
            if n.sound().is_some() {
                out.push(n.id)
            }
            for child in n.children() {
                visit(child, out);
            }
        }
        let mut v = vec![];
        visit(self, &mut v);
        v
    }
    fn write(&mut self, id: Id, sound: Sound) {
        if let Some(n) = self.find_mut(id)
            && let Content::Pad(old) = &mut n.content
        {
            if old.pitch != sound.pitch || !sound.instrument.pitched() {
                n.degree = None;
            }
            *old = sound;
        }
    }
}
impl Score {
    pub fn paint(&mut self, id: Id, brush: Brush, ink: Sound, level: u8, octave: u8) {
        let Some(mut s) = self.sound(id) else {
            return;
        };
        let level = level.min(100);
        match brush {
            Brush::Pick => return,
            Brush::Draw => {
                s = ink;
                s.muted = false;
                if s.gain == 0 {
                    s.gain = 75;
                }
            }
            Brush::Erase => s.muted = true,
            Brush::Level => s.gain = level,
            Brush::Melody => {
                if !s.instrument.pitched() {
                    s.instrument = if ink.instrument.pitched() {
                        ink.instrument
                    } else {
                        Instrument::Bell
                    };
                }
                s.pitch = self
                    .chord()
                    .degree_pitch(octave, (u16::from(level) * 8 / 101) as u8 + 1)
                    .unwrap();
                s.muted = false;
                if s.gain == 0 {
                    s.gain = 75;
                }
            }
        }
        self.active_mut().write(id, s);
    }

    // A zero-length selection denotes the whole active bar.
    pub fn groove(&mut self, ids: &[Id], feel: Feel, changed: [bool; 3]) {
        if !feel.valid() {
            return;
        }
        for id in self.active().leaves() {
            if !ids.is_empty() && !ids.contains(&id) {
                continue;
            }
            let mut s = self.sound(id).unwrap();
            if changed[0] {
                s.feel.swing = feel.swing;
            }
            if changed[1] {
                s.feel.human = feel.human;
            }
            if changed[2] {
                s.feel.repeats = feel.repeats;
            }
            self.active_mut().write(id, s);
        }
    }
    pub fn vary(&mut self, ids: &[Id], kind: Variation, locks: Locks, seed: u32) {
        use Variation::*;
        let chord = self.chord();
        let mut stream = seed.wrapping_add(913);
        let leaves = self.active().leaves();
        let anchor = leaves.iter().copied().find(|id| {
            (ids.is_empty() || ids.contains(id))
                && self.sound(*id).is_some_and(|s| !s.muted && s.gain > 0)
        });
        for (i, id) in leaves.into_iter().enumerate() {
            if !ids.is_empty() && !ids.contains(&id) {
                continue;
            }
            let mut s = self.sound(id).unwrap();
            stream = stream.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = stream >> 16;
            let accent = if i % 4 == 0 { 10 } else { -8 };
            let mut gain = accent + (r % 11) as i8 - 5;
            if !locks.rhythm {
                match kind {
                    Space => {
                        if Some(id) != anchor && i % 4 != 0 && (s.gain < 60 || r % 5 < 2) {
                            s.muted = true;
                        }
                        s.feel.repeats = 1;
                    }
                    Bounce => {
                        s.feel.swing = 68;
                        s.feel.human = 25;
                        if i % 4 == 3 && !r.is_multiple_of(3) {
                            s.muted = false;
                        }
                    }
                    Dense => {
                        if r % 4 < 2 {
                            s.muted = false;
                        }
                        if i % 4 == 3 {
                            s.feel.repeats = 2;
                        }
                    }
                    Wild => {
                        s.feel.human = 50;
                        if !r.is_multiple_of(3) {
                            s.muted = false;
                        }
                        if i % 4 == 3 || r.is_multiple_of(5) {
                            s.feel.repeats = 3 + (r % 3) as u8;
                        }
                    }
                }
            }
            if !locks.pitch && s.instrument.pitched() && i % 4 != 0 {
                let step = match kind {
                    Space => -1,
                    Bounce => {
                        if i % 2 == 0 {
                            1
                        } else {
                            -1
                        }
                    }
                    Dense => (r % 5) as i8 - 2,
                    Wild => (r % 9) as i8 - 4,
                };
                s.pitch = chord.step(s, step);
            }
            if !locks.voice && i % 3 == 2 {
                let family = if s.instrument.pitched() {
                    [Instrument::Glass, Instrument::Pluck, Instrument::Zither]
                } else {
                    [Instrument::Rim, Instrument::Tom, Instrument::Clap]
                };
                s.instrument = family[(r % 3) as usize];
            }
            gain += match kind {
                Space => -12,
                Bounce => {
                    if i % 2 == 0 {
                        -14
                    } else {
                        18
                    }
                }
                Dense => 4,
                Wild => (r % 42) as i8 - 15,
            };
            if s.gain != 0 {
                s.gain = s.gain.saturating_add_signed(gain).clamp(1, 100);
            }
            self.active_mut().write(id, s);
        }
    }
}
