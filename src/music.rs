//! Play any retained Mirui subtree. The reader knows nothing about the editor.
//! Attach one Measure to the container and Voice to any number of descendants.
use mirui::audio::{AudioHandle, AudioTone, Waveform::*};
use mirui::ecs::{DeltaTimeMs, MonoClock};
use mirui::prelude::*;
use mirui::ui::Parent;
use mirui::ui::{LayoutGeometry, LayoutGeometryRead, Outputs};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    #[default]
    Right,
    Down,
    Left,
    Up,
}
impl Direction {
    pub fn vertical(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }
    pub fn reverse(self) -> bool {
        matches!(self, Self::Left | Self::Up)
    }
    pub fn turn(self) -> Self {
        match self {
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
            Self::Up => Self::Right,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Instrument {
    Bell,
    Pluck,
    Glass,
    Bass,
    Reed,
    Drive,
    Kick,
    Snare,
    Hat,
    Zither,
    // Keep earlier MIRX instrument numbers stable.
    Tom,
    Rim,
    Clap,
    Crash,
}
impl Instrument {
    pub const ALL: [Self; 14] = [
        Self::Bell,
        Self::Pluck,
        Self::Glass,
        Self::Bass,
        Self::Reed,
        Self::Drive,
        Self::Kick,
        Self::Snare,
        Self::Hat,
        Self::Zither,
        Self::Tom,
        Self::Rim,
        Self::Clap,
        Self::Crash,
    ];
    pub fn name(self) -> &'static str {
        [
            "Felt", "Nylon", "Tines", "Bass", "Strings", "Drive", "Kick", "Snare", "Hat", "Zither",
            "Tom", "Rim", "Clap", "Crash",
        ][self as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sound {
    pub instrument: Instrument,
    pub pitch: u8,
    pub gain: u8,
    pub muted: bool,
    #[serde(default, skip_serializing_if = "crate::feel::Feel::straight")]
    pub feel: crate::feel::Feel,
}
impl Sound {
    pub const fn new(instrument: Instrument, pitch: u8) -> Self {
        Self {
            instrument,
            pitch,
            gain: 75,
            muted: false,
            feel: crate::feel::Feel::STRAIGHT,
        }
    }
    pub fn frequency(self) -> f32 {
        440.0 * 2.0_f32.powf((f32::from(self.pitch) - 69.0) / 12.0)
    }
    pub fn strike(self, out: &AudioHandle, ms: u16) {
        self.tones(ms, |tone| {
            out.tone(tone);
        });
    }
    /// The portable oscillator recipe also supplies the contours and the attack
    /// accents for the visual score. The web player layers recorded instruments.
    pub fn tones(self, ms: u16, mut emit: impl FnMut(AudioTone)) {
        if self.muted || self.gain == 0 {
            return;
        }
        let mut tone = |shift: i8, wave, len: u16, volume: u16, delay| {
            let pitch = self.pitch.saturating_add_signed(shift).min(127);
            let gain = (volume * self.gain.min(100) as u16 / 100) as u8;
            // Keep the first oscillator audible at very low, non-zero volumes.
            if gain != 0 || (shift == 0 && delay == 0) {
                emit(AudioTone::new(pitch, wave, len.max(1), gain.max(1)).with_delay_ms(delay));
            }
        };
        use Instrument::*;
        match self.instrument {
            Bell => {
                tone(0, Sine, ms, 68, 0);
                tone(12, Triangle, ms.min(155), 25, 0);
                tone(19, Sine, ms.min(72), 15, 0);
            }
            Pluck => {
                tone(0, Triangle, ms.min(235), 65, 0);
                tone(12, Sine, ms.min(86), 26, 0);
                tone(0, Sine, ms.min(130), 13, 100);
            }
            Glass => {
                tone(0, Sine, ms, 56, 0);
                tone(7, Sine, ms.min(600), 16, 30);
                tone(24, Sine, ms.min(190), 12, 64);
            }
            Bass => {
                tone(0, Sine, ms, 99, 0);
                tone(12, Triangle, ms.min(225), 26, 0);
            }
            Reed => {
                tone(0, Triangle, ms, 49, 0);
                tone(12, Square, ms.min(410), 8, 4);
            }
            Drive => {
                tone(0, Triangle, ms, 66, 0);
                tone(12, Square, ms.min(340), 13, 0);
                tone(19, Sine, ms.min(85), 16, 0);
            }
            Zither => {
                tone(0, Sine, ms, 69, 0);
                tone(12, Triangle, ms.min(315), 38, 0);
                tone(19, Sine, ms.min(165), 26, 0);
                tone(24, Sine, ms.min(80), 13, 8);
            }
            Kick => {
                tone(0, Sine, 140, 106, 0);
                tone(12, Sine, 38, 55, 0);
            }
            Snare => {
                tone(0, Triangle, 76, 42, 0);
                tone(18, Noise, 49, 28, 0);
            }
            Hat => {
                tone(0, Noise, 22, 13, 0);
            }
            Tom => {
                tone(0, Sine, 245, 88, 0);
                tone(8, Triangle, 64, 26, 0);
                tone(20, Noise, 14, 22, 0);
            }
            Rim => {
                tone(0, Triangle, 42, 48, 0);
                tone(17, Sine, 54, 38, 0);
                tone(25, Noise, 9, 18, 0);
            }
            Clap => {
                for delay in [0, 10, 22] {
                    tone(0, Noise, if delay == 22 { 86 } else { 12 }, 28, delay);
                }
            }
            Crash => {
                tone(0, Noise, 380, 17, 0);
                tone(11, Noise, 96, 12, 5);
                tone(21, Sine, 89, 6, 0);
            }
        }
    }
}

#[component]
#[depends_on(LayoutGeometry)]
pub struct Measure;

#[component]
#[depends_on(LayoutGeometry)]
pub struct Voice {
    pub sound: Sound,
    pub lit: Signal<bool>,
    pub pulse: Signal<Option<(u16, u16)>>,
}
impl Voice {
    pub fn new(sound: Sound) -> Self {
        Self {
            sound,
            lit: Signal::new(false),
            pulse: Signal::new(None),
        }
    }
    pub fn instrument(instrument: Instrument, pitch: u8, gain: u8) -> Self {
        Self::new(Sound {
            gain,
            ..Sound::new(instrument, pitch)
        })
    }
    pub fn with_feel(mut self, swing: u8, human: u8, repeats: u8) -> Self {
        self.sound.feel = crate::feel::Feel {
            swing,
            human,
            repeats,
        };
        self
    }
    pub fn note(pitch: u8) -> Self {
        Self::new(Sound::new(Instrument::Bell, pitch))
    }
}

#[view(component=Measure)]
fn measure_view() {}
#[view(component=Voice)]
fn voice_view() {}

#[derive(Clone, Copy)]
pub enum Attack {
    Preview,
    Score { late_ms: u16 },
}
pub type Player = std::rc::Rc<dyn Fn(&AudioHandle, Sound, u16, Attack)>;
#[model]
pub struct Transport {
    player: Option<Player>,
    #[observe]
    pub running: bool,
    #[observe]
    pub direction: Direction,
    #[observe]
    pub cursor: i32,
    #[observe]
    pub lap: u32,
    bpm: u16,
    beats: u8,
    elapsed: i32,
    last_ms: Option<u32>,
    fresh: bool,
    reset: bool,
}

impl Default for Transport {
    fn default() -> Self {
        Self {
            running: false,
            direction: Direction::Right,
            cursor: 0,
            lap: 0,
            player: None,
            bpm: 108,
            beats: 4,
            elapsed: 0,
            last_ms: None,
            fresh: true,
            reset: false,
        }
    }
}

#[model]
impl Transport {
    pub fn set_player(&mut self, player: Player) {
        self.player = Some(player);
    }
    pub fn play_sound(&self, out: &AudioHandle, sound: Sound, len: u16, attack: Attack) {
        if let Some(p) = &self.player {
            p(out, sound, len, attack);
        } else {
            sound.strike(out, len);
        }
    }
    pub fn start(&mut self) {
        self.running = true;
    }
    pub fn stop(&mut self) {
        self.running = false;
        self.reset = true;
    }
    pub fn restart(&mut self) {
        self.reset = true;
    }
    pub fn configure(&mut self, bpm: u16, beats: u8, direction: Direction) {
        let beats = beats.clamp(1, 16);
        self.reset |= self.direction != direction || self.beats != beats;
        self.direction = direction;
        self.bpm = bpm.clamp(30, 240);
        self.beats = beats;
    }
    fn clear(&mut self) {
        self.reset = false;
        self.lap = 0;
        self.cursor = 0;
        self.elapsed = 0;
        self.last_ms = None;
        self.fresh = true;
    }
    fn needs_reset(&self) -> bool {
        self.reset
    }
    // Differences of absolute timestamps retain fractional frames over the
    // whole song. Summing the truncated per-frame deltas would lose tempo.
    fn delta(&self, now: u32, first: u16) -> u16 {
        self.last_ms.map_or(first.min(100), |last| {
            now.wrapping_sub(last).min(100) as u16
        })
    }
    pub fn tempo(&self) -> (u16, u8) {
        (self.bpm, self.beats)
    }
    fn timing(&self) -> (i32, i32, i32, bool) {
        (
            self.elapsed,
            self.bpm.into(),
            i32::from(self.beats) * 60_000,
            self.fresh,
        )
    }
    fn advance(&mut self, next: i32, cursor: i32, duration: i32, stamp: Option<u32>) {
        self.last_ms = stamp;
        self.fresh = next >= duration;
        if self.fresh {
            self.lap = self.lap.wrapping_add(1);
        }
        self.elapsed = next % duration;
        self.cursor = cursor;
    }
}

// Project all four corners, even for a rotated control. Keep the fractional pixels
// until after clipping. The renderer and the scanner share the same geometry.
pub(crate) fn extent(g: LayoutGeometryRead, vertical: bool) -> Option<(Fixed, Fixed)> {
    let q = g.transform().apply_rect(g.border_rect())?;
    let clip = g.clip();
    let xs = q.map(|p| p.x);
    let ys = q.map(|p| p.y);
    let x0 = (*xs.iter().min()?).max(clip.x);
    let x1 = (*xs.iter().max()?).min(clip.x + clip.w);
    let y0 = (*ys.iter().min()?).max(clip.y);
    let y1 = (*ys.iter().max()?).min(clip.y + clip.h);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(if vertical { (y0, y1) } else { (x0, x1) })
}

/// Both the live playhead and offline hosts use exactly this projection.
/// Positions are in milliseconds multiplied by BPM to avoid premature rounding.
pub(crate) fn gate(
    bounds: (Fixed, Fixed),
    note: (Fixed, Fixed),
    direction: Direction,
    bar: i32,
) -> (i32, i32) {
    let (lo, hi) = bounds;
    let time = |x: Fixed| {
        let x = x.clamp(lo, hi);
        let dx = if direction.reverse() { hi - x } else { x - lo };
        (i64::from(dx.to_bits()) * i64::from(bar) / i64::from((hi - lo).to_bits())) as i32
    };
    let (a, b) = (time(note.0), time(note.1));
    (a.min(b), a.max(b))
}

#[system]
fn scan(
    clock: model!(Transport),
    dt: res!(DeltaTimeMs),
    timer: res!(optional MonoClock),
    out: res!(AudioHandle),
    measures: query!(Entity; with Measure;),
    voices: query!(Entity, Voice),
    parents: query!(Parent),
    outputs: res!(optional Outputs<LayoutGeometry>),
) {
    if clock.needs_reset() {
        out.stop_all();
        for (_, v) in voices {
            v.pulse.set(None);
            if v.lit.get() {
                v.lit.set(false);
            }
        }
        clock.clear();
        return;
    }
    if !clock.running() {
        return;
    }
    let Some(outputs) = outputs else { return };
    let direction = clock.direction();
    let read = |id| {
        outputs
            .get(id)
            .and_then(|g| extent(g, direction.vertical()))
    };
    let Some((measure, (lo, hi))) = measures
        .into_iter()
        .find_map(|id| read(id).map(|bounds| (id, bounds)))
    else {
        return;
    };
    let belongs = |mut node: Entity| {
        while node != measure {
            let Some(p) = parents.get(node) else {
                return false;
            };
            node = p.0;
        }
        true
    };
    let (phase, bpm, bar, fresh) = clock.timing();
    let stamp = timer.as_ref().map(|timer| timer.now_ms());
    let delta = stamp.map_or(dt.0.min(100), |now| clock.delta(now, dt.0));
    let next = phase + i32::from(delta) * bpm;
    if next == phase {
        return;
    }
    let from = if fresh { 0 } else { phase };
    let span = hi - lo;
    for (id, voice) in voices {
        let mut lit = false;
        let mut pulse = voice.pulse.get().and_then(|(age, length)| {
            let age = age.saturating_add(delta);
            (age < length.max(320)).then_some((age, length))
        });
        if !voice.sound.muted
            && belongs(id)
            && let Some((a, b)) = read(id)
        {
            for (start, end, sound) in voice
                .sound
                .hits(gate((lo, hi), (a, b), direction, bar), bpm)
            {
                if end > start && (from..next).contains(&start) {
                    let length = ((end - start) / bpm).max(1) as u16;
                    // Late frames can carry several onsets. Preserve their spacing on
                    // the audio clock instead of sounding all of them at the same time.
                    let late_ms = ((next - start) / bpm) as u16;
                    clock.play_sound(&out, sound, length, Attack::Score { late_ms });
                    pulse = Some((0, length));
                }
                lit |= (start..end).contains(&next);
            }
        }
        if pulse != voice.pulse.get() {
            voice.pulse.set(pulse);
        }
        if lit != voice.lit.get() {
            voice.lit.set(lit);
        }
    }
    let width = span.to_int().max(1);
    let pos = (i64::from(next % bar) * i64::from(width) / i64::from(bar)) as i32;
    clock.advance(
        next,
        if direction.reverse() {
            width - 1 - pos
        } else {
            pos
        },
        bar,
        stamp,
    );
}

/// Call once after installing the default systems and an AudioPlugin.
/// Use one Measure per app. Controls with a Voice keep their usual input behavior.
pub fn install<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {
    let clock = app.add_model(Transport::default()).finish();
    app.with_widget(measure_view::view())
        .with_widget(voice_view::view().with_systems([scan::system(clock.clone())]));
    clock
}
