//! Read a pitch in a different notation without transposing the score.
use crate::{
    harmony::{Chord, ROOTS},
    score::Score,
};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    #[default]
    Letters,
    Fixed,
    Movable,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    /// The home key of a library piece, or the opening root of a custom score.
    #[default]
    Song,
    /// The current chord root, including the proposed chord in a remap preview.
    Chord,
    /// Pin Do to a pitch class independently of the harmony.
    Root(u8),
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Notation {
    pub mode: Mode,
    pub anchor: Anchor,
    pub numbers: bool,
}

impl Notation {
    pub fn preference(self) -> String {
        let anchor = match self.anchor {
            Anchor::Song => 12,
            Anchor::Chord => 13,
            Anchor::Root(n) => n,
        };
        format!("{:?}/{anchor}/{}", self.mode, self.numbers)
    }
    pub fn parse_preference(text: &str) -> Option<Self> {
        let (mode, rest) = text.split_once('/')?;
        let (anchor, numbers) = rest.split_once('/')?;
        let mode = match mode {
            "Letters" => Mode::Letters,
            "Movable" => Mode::Movable,
            "Fixed" => Mode::Fixed,
            _ => return None,
        };
        let anchor = match anchor.parse().ok()? {
            12 => Anchor::Song,
            13 => Anchor::Chord,
            n @ 0..=11 => Anchor::Root(n),
            _ => return None,
        };
        Some(Self {
            mode,
            anchor,
            numbers: numbers.parse().ok()?,
        })
    }

    pub fn tonic(self, score: &Score, chord: Chord) -> u8 {
        if self.mode != Mode::Movable {
            return 0;
        }
        match self.anchor {
            Anchor::Root(n) => n % 12,
            Anchor::Chord => chord.root % 12,
            Anchor::Song => score
                .track
                .and_then(|i| crate::score::songs::TONICS.get(i).copied())
                .unwrap_or_else(|| {
                    if score.page == 0 {
                        chord.root % 12
                    } else {
                        score.chords.first().map_or(0, |c| c.root % 12)
                    }
                }),
        }
    }

    pub fn indicator(self, score: &Score) -> String {
        if self.mode == Mode::Letters {
            return "CDE".into();
        }
        let tonic = self.tonic(score, score.chord());
        let one = if self.numbers { "1" } else { "Do" };
        format!("{one}={}", ROOTS[tonic as usize])
    }

    /// Label the same sounding note in all views, including octave when requested.
    pub fn label(self, score: &Score, chord: Chord, pitch: u8, octave: bool) -> String {
        if self.mode == Mode::Letters {
            return if octave {
                chord.note_name(pitch)
            } else {
                chord.name(pitch)
            };
        }
        let tonic = self.tonic(score, chord);
        let offset = i16::from(pitch) - i16::from(tonic);
        let pc = offset.rem_euclid(12) as u8;
        // Preserve flats in minor and dominant chords. E.g. B flat in G minor
        // reads as bMi when Do is G, and bSi with fixed Do.
        let transposed = Chord::new((chord.root % 12 + 12 - tonic) % 12, chord.quality);
        let written = transposed.spelling(pc);
        let degree = written.degree;
        let name = if self.numbers {
            ["1", "2", "3", "4", "5", "6", "7"][degree]
        } else {
            ["Do", "Re", "Mi", "Fa", "Sol", "La", "Si"][degree]
        };
        let mut label = format!("{}{name}", written.accidental);
        if octave {
            let register = written.octave(offset);
            if self.numbers {
                // 1 is the tonic in octave 4. Primes go up, commas go down.
                let suffix = if register < 4 { ',' } else { '\'' };
                label.extend(std::iter::repeat_n(suffix, register.abs_diff(4) as usize));
            } else {
                label.push_str(&register.to_string());
            }
        }
        label
    }
}
