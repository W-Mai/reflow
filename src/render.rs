//! Render a bar or a whole song without opening a window or audio device.
//! The host mounts actual Mirui code, lays it out, then reads the same
//! transformed and clipped voice rectangles as the live transport.
use crate::{
    music::{self, Direction, Measure, Sound, TransportHandle, Voice},
    score::BOARD,
    synth,
};
use mirui::{
    app::{HeadlessFlush, plugins::AudioPlugin},
    audio::SilentAudioSink,
    prelude::*,
    surface::framebuf::FramebufSurface,
    ui::{LayoutGeometry, Outputs, Parent},
};

pub const RATE: u32 = synth::RATE as u32;
pub type Host = App<FramebufSurface<HeadlessFlush>>;

/// One sounding pad. Times are stereo sample frames at [RATE].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub sound: Sound,
    pub start: u32,
    pub length: u32,
}

/// One pass through a score. All note offsets share the same timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Take {
    bars: usize,
    bpm: u16,
    beats: u8,
    direction: Direction,
    frames: u32,
    notes: Vec<Note>,
}
fn host() -> Host {
    let mut app = App::headless(BOARD.0 as u16, BOARD.1 as u16);
    app.with_default_widgets()
        .with_default_systems()
        .add_plugin(AudioPlugin::new(SilentAudioSink::default(), &crate::BANK));
    app
}

impl Take {
    /// Render an entire Rust declaration without invoking MirVM or a Rust compiler.
    pub fn from_score(score: &crate::score::Score) -> Result<Self, String> {
        score.validate()?;
        let mut s = score.clone();
        s.page = 0;
        let mut take = Self::from_rust(|app| s.snapshot(0).mount(app))?;
        for i in 1..s.count() {
            s.page = i;
            take.append(Self::from_rust(|app| s.snapshot(i as u32).mount(app))?)?;
        }
        Ok(take)
    }
    fn append(&mut self, bar: Self) -> Result<(), String> {
        if (bar.bpm, bar.beats, bar.direction) != (self.bpm, self.beats, self.direction) {
            return Err("Inconsistent Reflow meter".into());
        }
        for mut note in bar.notes {
            note.start += self.frames;
            self.notes.push(note);
        }
        self.bars += 1;
        // Round downbeats on the global sample clock, not once per bar.
        self.frames = (self.bars as u64 * u64::from(self.beats) * 60 * u64::from(RATE)
            / u64::from(self.bpm)) as u32;

        Ok(())
    }

    /// Measure one custom Mirui layout.
    pub fn from_rust(mount: impl FnOnce(&mut Host) -> TransportHandle) -> Result<Self, String> {
        let mut app = host();
        let clock = mount(&mut app);
        Self::capture(&mut app, &clock)
    }

    /// Render every measure of a trusted Reflow MIRX. Reuse one Mirui
    /// host, but retain the tails of the previous notes across downbeats.
    #[cfg(feature = "mirvm")]
    pub fn from_mirx(bytes: Vec<u8>) -> Result<Self, String> {
        let modules = crate::vm::sequence(bytes)?;
        let mut app = host();
        let clock = crate::vm::install(&mut app);
        let root = app.spawn_root().id();
        let mounted = crate::vm::mount_module(&mut app, root, &modules[0])
            .map_err(|e| format!("Cannot mount Reflow bar: {e:?}"))?;
        let mut take = Self::capture(&mut app, &clock)?;
        for module in &modules[1..] {
            mounted
                .reload_module(&mut app, module)
                .map_err(|e| format!("Cannot mount bar {}: {e:?}", take.bars + 1))?;
            let bar = Self::capture(&mut app, &clock)?;
            take.append(bar)?;
        }
        Ok(take)
    }

    fn capture(app: &mut Host, clock: &TransportHandle) -> Result<Self, String> {
        clock.stop();
        // One tick for VM binding, then layout and the new voice components.
        app.advance_ms(48);
        let world = &app.world;
        let mut measures = world
            .query::<Measure>()
            .iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        if measures.len() != 1 {
            return Err("Expected exactly one Reflow measure".into());
        }
        let measure = measures.pop().unwrap();
        let direction = clock.direction();
        let (bpm, beats) = clock.tempo();
        let bar = i32::from(beats) * 60_000;
        let frames =
            |pos: i32| ((i64::from(pos) * i64::from(RATE)) / (1000 * i64::from(bpm))) as u32;
        let outputs = world
            .resource::<Outputs<LayoutGeometry>>()
            .ok_or("Missing Mirui layout outputs")?;
        let bounds = |id| {
            outputs
                .get(id)
                .and_then(|g| music::extent(g, direction.vertical()))
        };
        let area = bounds(measure).ok_or("The measure has no visible area")?;
        let mut notes = Vec::new();
        for (id, voice) in world.query::<Voice>().iter() {
            let sound = voice.sound;
            if sound.muted || sound.gain == 0 {
                continue;
            }
            let mut parent = id;
            while let Some(p) = world.get::<Parent>(parent) {
                parent = p.0;
                if parent == measure {
                    break;
                }
            }
            if parent != measure {
                continue;
            }
            let Some(rect) = bounds(id) else {
                continue;
            };
            for (a, b, sound) in sound.hits(music::gate(area, rect, direction, bar), i32::from(bpm))
            {
                let start = frames(a);
                notes.push(Note {
                    sound,
                    start,
                    length: (frames(b) - start).max(1),
                });
            }
        }
        notes.sort_by_key(|n| {
            (
                n.start,
                n.sound.instrument as u8,
                n.sound.pitch,
                n.length,
                n.sound.gain,
            )
        });
        Ok(Self {
            bars: 1,
            bpm,
            beats,
            direction,
            frames: frames(bar),
            notes,
        })
    }
    pub fn bars(&self) -> usize {
        self.bars
    }
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }
    pub fn bpm(&self) -> u16 {
        self.bpm
    }
    pub fn beats(&self) -> u8 {
        self.beats
    }
    pub fn direction(&self) -> Direction {
        self.direction
    }
    pub fn frames(&self) -> u32 {
        self.frames
    }

    /// A dry stereo mix using the studio's samples, envelopes and panning.
    /// Ends exactly on the next downbeat, with a short fade to prevent clicks.
    pub fn stereo(&self) -> Vec<[f32; 2]> {
        let mut out = vec![[0.0f32; 2]; self.frames as usize];
        let mut notes = self.notes.clone();
        notes.sort_by_key(|n| (n.sound.instrument as u8, n.sound.pitch));
        // Group by sample so even a dense bar keeps only one sample in memory.
        let mut last = None;
        let mut sample = Vec::new();
        for n in notes {
            let s = n.sound;
            let key = (s.instrument, s.pitch);
            if last != Some(key) {
                sample = synth::sample(s);
                last = Some(key);
            }
            let (amp, release, _, pan) = synth::mix(s);
            let gain = amp * (s.gain as f32 / 100.).powf(1.28);
            let (right, left) = ((pan + 1.) * std::f32::consts::FRAC_PI_4).sin_cos();
            let hold = (n.length as usize).max(synth::RATE * 45 / 1000);
            let decay = if release > 0. {
                (-1. / (release * RATE as f64)).exp() as f32
            } else {
                1.
            };
            let mut env = gain;
            for (i, (frame, &v)) in out[n.start as usize..].iter_mut().zip(&sample).enumerate() {
                if i >= hold {
                    env *= decay;
                }
                if env < 0.000001 {
                    break;
                }
                frame[0] += v * env * left;
                frame[1] += v * env * right;
            }
        }
        let peak = out.iter().flatten().fold(0.0f32, |p, &v| p.max(v.abs()));
        let level = 0.94 / peak.max(0.94);
        let fade = synth::RATE / 160;
        for (i, frame) in out.iter_mut().rev().enumerate() {
            let gain = level * (i.min(fade) as f32 / fade as f32);
            frame[0] *= gain;
            frame[1] *= gain;
        }
        out
    }
    /// A complete RIFF/WAVE file, 16-bit PCM stereo at 32 kHz.
    pub fn wav(&self) -> Vec<u8> {
        let bytes = self.frames * 4;
        let mut out = Vec::with_capacity(44 + bytes as usize);
        out.extend(b"RIFF");
        out.extend((bytes + 36).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(2u16.to_le_bytes());
        out.extend(RATE.to_le_bytes());
        out.extend((RATE * 4).to_le_bytes());
        out.extend(4u16.to_le_bytes());
        out.extend(16u16.to_le_bytes());
        out.extend(b"data");
        out.extend(bytes.to_le_bytes());
        for v in self.stereo().into_iter().flatten() {
            out.extend(((v * 32767.).round() as i16).to_le_bytes());
        }
        out
    }
}
