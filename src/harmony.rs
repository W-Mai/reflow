//! A bar owns one harmonic reference. Audio, Rust and MirVM consume the same
//! resolved MIDI notes. Only ambiguous spellings need additional storage.
use crate::music::{Instrument, Sound};
use crate::score::{Content, Node};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    #[default]
    Major,
    Minor,
    Dominant7,
    Major7,
    Minor7,
    Dim,
    Aug,
    HalfDim,
}
impl Quality {
    pub const ALL: [Self; 8] = [
        Self::Major,
        Self::Minor,
        Self::Dominant7,
        Self::Major7,
        Self::Minor7,
        Self::Dim,
        Self::Aug,
        Self::HalfDim,
    ];
    pub fn suffix(self) -> &'static str {
        use Quality::*;
        match self {
            Major => "",
            Minor => "m",
            Dominant7 => "7",
            Major7 => "maj7",
            Minor7 => "m7",
            Dim => "dim",
            Aug => "aug",
            HalfDim => "m7b5",
        }
    }
    // Pick a seven-degree collection for passing tones as well as chord tones.
    pub fn scale(self) -> [u8; 7] {
        use Quality::*;
        match self {
            Major | Major7 => [0, 2, 4, 5, 7, 9, 11],
            Minor | Minor7 => [0, 2, 3, 5, 7, 8, 10],
            Dominant7 => [0, 2, 4, 5, 7, 9, 10],
            Dim | HalfDim => [0, 1, 3, 5, 6, 8, 10],
            Aug => [0, 2, 4, 5, 8, 9, 11],
        }
    }
    pub fn seventh(self) -> bool {
        matches!(
            self,
            Self::Dominant7 | Self::Major7 | Self::Minor7 | Self::HalfDim
        )
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    pub root: u8,
    pub quality: Quality,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Reinterpret the existing pitches against the new chord.
    Replace,
    /// Keep each note's scale degree, register and chromatic alteration.
    Remap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Degree {
    step: i8,
    alteration: u8,
}

impl Instrument {
    pub fn pitched(self) -> bool {
        !matches!(
            self,
            Self::Kick | Self::Snare | Self::Hat | Self::Tom | Self::Rim | Self::Clap | Self::Crash
        )
    }
}

pub const ROOTS: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];
/// A written note. Enharmonic spellings can fall across an octave boundary.
pub(crate) struct Spelling {
    pub degree: usize,
    pub accidental: &'static str,
}
impl Spelling {
    pub fn octave(&self, pitch: i16) -> i16 {
        pitch.div_euclid(12) - 1
            + match (self.degree, self.accidental) {
                (0, "b") => 1,  // Cb
                (6, "#") => -1, // B#
                _ => 0,
            }
    }
    fn name(&self) -> String {
        let name = ["C", "D", "E", "F", "G", "A", "B"][self.degree];
        format!("{name}{}", self.accidental)
    }
}
impl Chord {
    pub const fn new(root: u8, quality: Quality) -> Self {
        Self { root, quality }
    }
    pub fn symbol(self) -> String {
        format!(
            "{}{}",
            ROOTS[(self.root % 12) as usize],
            self.quality.suffix()
        )
    }
    /// Numeric melody keys run from the root through the next octave.
    pub fn degree_pitch(self, octave: u8, degree: u8) -> Option<u8> {
        let offset = match degree {
            1..=7 => self.quality.scale()[degree as usize - 1],
            8 => 12,
            _ => return None,
        };
        Some((octave.clamp(1, 5) + 1) * 12 + self.root + offset)
    }
    pub fn interval(self, pitch: u8) -> u8 {
        (i16::from(pitch) - i16::from(self.root)).rem_euclid(12) as u8
    }
    pub fn chord_tone(self, interval: u8) -> bool {
        let s = self.quality.scale();
        [s[0], s[2], s[4]].contains(&interval) || (self.quality.seventh() && s[6] == interval)
    }
    fn degree(self, pitch: u8) -> Degree {
        let distance = i16::from(pitch) - 60 - i16::from(self.root);
        let offset = distance.rem_euclid(12) as u8;
        let scale = self.quality.scale();
        let index = scale.partition_point(|&p| p <= offset) - 1;
        Degree {
            step: (7 * distance.div_euclid(12)) as i8 + index as i8,
            alteration: offset - scale[index],
        }
    }
    fn resolve(self, degree: Degree) -> i16 {
        let step = i16::from(degree.step);
        60 + i16::from(self.root)
            + step.div_euclid(7) * 12
            + i16::from(self.quality.scale()[step.rem_euclid(7) as usize])
            + i16::from(degree.alteration)
    }
    // Octave folding avoids turning several different notes into a single C.
    fn folded(self, degree: Degree) -> u8 {
        let n = self.resolve(degree);
        match n {
            ..24 => (24 + n.rem_euclid(12)) as u8,
            97.. => (96 - (-n).rem_euclid(12)) as u8,
            _ => n as u8,
        }
    }
    pub(crate) fn valid(self, degree: Degree, s: Sound) -> bool {
        s.instrument.pitched()
            && (-28..=21).contains(&degree.step)
            && degree.alteration <= 2
            && self.folded(degree) == s.pitch
    }
    /// Step from a chromatic passing note to the adjacent scale tone first.
    pub fn step(self, s: Sound, by: i8) -> u8 {
        if !s.instrument.pitched() {
            return s.pitch.saturating_add_signed(by).clamp(24, 96);
        }
        if by == 0 {
            return s.pitch;
        }
        let mut degree = self.degree(s.pitch);
        let lower = by < 0 && degree.alteration > 0;
        degree.step = degree
            .step
            .saturating_add(by)
            .saturating_add(i8::from(lower));
        degree.alteration = 0;
        let n = self.resolve(degree);
        if n > 96 {
            let mut top = self.degree(96);
            top.alteration = 0;
            return self.resolve(top).max(i16::from(s.pitch)) as u8;
        }
        if n < 24 {
            let mut bottom = self.degree(24);
            if bottom.alteration > 0 {
                bottom.step += 1;
                bottom.alteration = 0;
            }
            return self.resolve(bottom).min(i16::from(s.pitch)) as u8;
        }
        n as u8
    }
    pub fn fifth(self, s: Sound) -> u8 {
        let mut d = self.degree(s.pitch);
        d.step += 4;
        self.folded(d)
    }
    pub fn ring_pitch(self, pitch: u8, interval: u8) -> u8 {
        let base = i16::from(pitch) - i16::from(self.interval(pitch));
        let n = base + i16::from(interval % 12);
        if n > 96 {
            (n - 12) as u8
        } else if n < 24 {
            (n + 12) as u8
        } else {
            n as u8
        }
    }
    // Spell scale degrees with their own letter where possible, e.g. Gm has Bb.
    pub(crate) fn spelling(self, pitch: u8) -> Spelling {
        // Diatonic letters used by ROOTS, including Eb, Ab and Bb.
        const LETTER: [usize; 12] = [0, 0, 1, 2, 2, 3, 3, 4, 5, 5, 6, 6];
        let pc = (pitch % 12) as usize;
        let offset = self.interval(pitch);
        if let Some(i) = self.quality.scale().iter().position(|&n| n == offset) {
            let degree = (LETTER[(self.root % 12) as usize] + i) % 7;
            let base = Quality::Major.scale()[degree];
            let diff = (pitch % 12 + 12 - base) % 12;
            if matches!(diff, 0 | 1 | 11) {
                let accidental = match diff {
                    1 => "#",
                    11 => "b",
                    _ => "",
                };
                return Spelling { degree, accidental };
            }
        }
        Spelling {
            degree: LETTER[pc],
            accidental: &ROOTS[pc][1..],
        }
    }
    pub fn name(self, pitch: u8) -> String {
        self.spelling(pitch).name()
    }
    pub fn note_name(self, pitch: u8) -> String {
        let note = self.spelling(pitch);
        format!("{}{}", note.name(), note.octave(i16::from(pitch)))
    }
    pub(crate) fn tone_pitches(self) -> impl Iterator<Item = u8> {
        [0, 2, 4, 6]
            .into_iter()
            .take(if self.quality.seventh() { 4 } else { 3 })
            .map(move |i| self.root % 12 + self.quality.scale()[i])
    }
    pub fn tones(self) -> String {
        self.tone_pitches()
            .map(|p| self.name(p))
            .collect::<Vec<_>>()
            .join("   ")
    }
}
impl Node {
    pub(crate) fn reharmonize(&mut self, old: Chord, new: Chord, mode: Change) {
        match &mut self.content {
            Content::Group { children, .. } => {
                for n in children {
                    n.reharmonize(old, new, mode);
                }
            }
            Content::Pad(s) if s.instrument.pitched() => {
                let degree = self.degree.take().unwrap_or_else(|| old.degree(s.pitch));
                if mode == Change::Remap {
                    s.pitch = new.folded(degree);
                    // A chromatic offset can coincide with a diatonic note in
                    // the new mode. Preserve it for the return trip and JSON.
                    self.degree = (new.degree(s.pitch) != degree).then_some(degree);
                }
            }
            _ => {}
        }
    }
}
