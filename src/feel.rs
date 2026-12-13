//! Per-pad performance settings. Timings are in milliseconds multiplied by BPM,
//! exactly the same units as the Mirui layout scanner.
use crate::music::Sound;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feel {
    /// 0 is straight, 100 moves the offbeat to the last triplet eighth.
    pub swing: u8,
    pub human: u8,
    pub repeats: u8,
}

impl Default for Feel {
    fn default() -> Self {
        Self::STRAIGHT
    }
}

impl Feel {
    pub const STRAIGHT: Self = Self {
        swing: 0,
        human: 0,
        repeats: 1,
    };
    pub fn straight(&self) -> bool {
        *self == Self::STRAIGHT
    }
    pub fn valid(self) -> bool {
        self.swing <= 100 && self.human <= 100 && (1..=8).contains(&self.repeats)
    }
    fn warp(self, t: i32) -> i32 {
        let phase = t % 60000;
        t + phase.min(60000 - phase) * i32::from(self.swing.min(100)) / 300
    }
}

impl Sound {
    /// A single scheduling path for the live playhead, Rust and MirVM renders.
    /// The jitter is repeatable for a given pad, so auditioning and bouncing agree.
    pub(crate) fn hits(
        self,
        (start, end): (i32, i32),
        bpm: i32,
    ) -> impl Iterator<Item = (i32, i32, Sound)> {
        let feel = self.feel;
        let a = feel.warp(start);
        let b = feel.warp(end);
        let count = i32::from(feel.repeats.clamp(1, 8));
        (0..count).filter_map(move |i| {
            let mut s = self;
            let mut t = a + (b - a) * i / count;
            let finish = a + (b - a) * (i + 1) / count;
            if t >= finish {
                return None;
            }
            if feel.human > 0 {
                let mut seed = (start as u32 / 100)
                    ^ (u32::from(s.pitch) << 12)
                    ^ ((s.instrument as u32) << 24)
                    ^ i as u32;
                seed = seed.wrapping_mul(0x9e3779b1);
                seed ^= seed >> 16;
                seed = seed.wrapping_mul(0x85ebca6b);
                let scale = i32::from(feel.human.min(100));
                let limit = (bpm * 16).min((finish - t) / 4);
                let jitter = ((seed % 201) as i32 - 100) * scale * limit / 10_000;
                t = (t + jitter).max(0);
                if s.gain > 0 {
                    let delta = (((seed >> 12) % 25) as i32 - 12) * scale / 100;
                    s.gain = (i32::from(s.gain) + delta).clamp(1, 100) as u8;
                }
            }
            Some((t, finish, s))
        })
    }
}
