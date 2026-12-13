//! The Mirui audio bus transports one cue for each complete instrument strike.
//! The transient bank retains pitch, articulation and the gate from layout.
use crate::music::{
    Attack,
    Instrument::{self, *},
    Player, Sound,
};
use crate::synth::{self, RATE};
use mirui::audio::{AudioBank, AudioCommand, AudioOutputState, AudioSink, CueId};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
use wasm_bindgen::JsValue;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode,
    GainNode,
};

type Result<T> = std::result::Result<T, JsValue>;
#[derive(Clone, Copy)]
struct Strike {
    sound: Sound,
    gate: u16,
    attack: Attack,
}
type Bank = Rc<RefCell<[Option<Strike>; 256]>>;

pub struct Output {
    events: Bank,
    room: Option<Room>,
    suspended: bool,
    muted: bool,
    volume: u8,
}
pub fn studio_output() -> (Output, Player) {
    // Twice the command queue size, so no outstanding command can be overwritten.
    let events = Rc::new(RefCell::new([None; 256]));
    let sender = events.clone();
    let next = Cell::new(0u8);
    let play: Player = Rc::new(move |audio, sound, gate, attack| {
        if sound.muted || sound.gain == 0 {
            return;
        }
        let id = next.get();
        if audio.play(CueId::new(id.into())) {
            sender.borrow_mut()[id as usize] = Some(Strike {
                sound,
                gate,
                attack,
            });
            next.set(id.wrapping_add(1));
        }
    });
    (
        Output {
            events,
            room: None,
            suspended: false,
            muted: false,
            volume: 220,
        },
        play,
    )
}
struct Playing {
    source: AudioBufferSourceNode,
    gain: GainNode,
    end: f64,
    preview: bool,
}
impl Playing {
    fn fade(&self, t: f64) -> Result<()> {
        let p = self.gain.gain();
        p.cancel_scheduled_values(t)?;
        p.set_target_at_time(0., t, 0.009)?;
        let src: &AudioScheduledSourceNode = &self.source;
        src.stop_with_when(t + 0.055)
    }
}
struct Room {
    ctx: AudioContext,
    master: GainNode,
    send: GainNode,
    playing: Vec<Playing>,
    cache: VecDeque<(Instrument, u8, AudioBuffer)>,
    frame: f64,
}
impl Room {
    fn open() -> Result<Self> {
        let ctx = AudioContext::new()?;
        let master = ctx.create_gain()?;
        let send = ctx.create_gain()?;
        let verb = ctx.create_convolver()?;
        verb.set_normalize(false);
        let rate = ctx.sample_rate() as usize;
        let ir = ctx.create_buffer(2, (rate * 3 / 2) as u32, ctx.sample_rate())?;
        ir.copy_to_channel(&synth::room(rate, 0xcd101), 0)?;
        ir.copy_to_channel(&synth::room(rate, 0xe2732), 1)?;
        verb.set_buffer(Some(&ir));
        send.connect_with_audio_node(&verb)?;
        verb.connect_with_audio_node(&master)?;
        let glue = ctx.create_dynamics_compressor()?;
        glue.threshold().set_value(-13.);
        glue.ratio().set_value(4.);
        glue.knee().set_value(12.);
        glue.attack().set_value(0.003);
        glue.release().set_value(0.17);
        master.connect_with_audio_node(&glue)?;
        glue.connect_with_audio_node(&ctx.destination())?;
        Ok(Self {
            ctx,
            master,
            send,
            playing: vec![],
            cache: VecDeque::new(),
            frame: 0.,
        })
    }
    fn buffer(&mut self, s: Sound) -> Result<AudioBuffer> {
        if let Some(i) = self
            .cache
            .iter()
            .position(|(inst, key, _)| *inst == s.instrument && *key == s.pitch)
        {
            let entry = self.cache.remove(i).unwrap();
            let buf = entry.2.clone();
            self.cache.push_back(entry);
            return Ok(buf);
        }
        let pcm = synth::sample(s);
        let buf = self.ctx.create_buffer(1, pcm.len() as u32, RATE as f32)?;
        buf.copy_to_channel(&pcm, 0)?;
        if self.cache.len() >= 56 {
            self.cache.pop_front();
        }
        self.cache.push_back((s.instrument, s.pitch, buf.clone()));
        Ok(buf)
    }
    fn play(&mut self, n: Strike) -> Result<()> {
        let s = n.sound;
        let buf = self.buffer(s)?;
        let c = &self.ctx;
        let now = c.current_time();
        let preview = matches!(n.attack, Attack::Preview);
        let at = match n.attack {
            Attack::Preview => now + 0.005,
            Attack::Score { late_ms } => (self.frame - f64::from(late_ms) / 1000.).max(now + 0.002),
        };
        let gate = f64::from(n.gate) / 1000.;
        // Peak level, release time constant, room send and stereo position.
        let (amp, release, wet, pan) = match s.instrument {
            Bell => (0.235, 0.143, 0.275, -0.07),
            Pluck => (0.229, 0.085, 0.126, 0.23),
            Glass => (0.252, 0.091, 0.167, 0.09),
            Bass => (0.245, 0.018, 0.012, 0.),
            Reed => (0.169, 0.132, 0.285, -0.25),
            Drive => (
                0.223,
                0.026,
                0.108,
                if s.pitch >= 61 { 0.27 } else { -0.23 },
            ),
            Kick => (0.342, 0., 0.009, 0.),
            Snare => (0.247, 0., 0.18, 0.06),
            Hat => (0.147, 0., 0.069, 0.24),
        };
        if preview {
            let mut i = 0;
            while i < self.playing.len() {
                let v = &self.playing[i];
                if v.preview {
                    self.playing.swap_remove(i).fade(now)?;
                } else {
                    i += 1;
                }
            }
        }
        if self.playing.len() >= 64 {
            self.playing.remove(0).fade(now)?;
        }
        let source = c.create_buffer_source()?;
        source.set_buffer(Some(&buf));
        let gain = c.create_gain()?;
        let panner = c.create_stereo_panner()?;
        let distant = c.create_gain()?;
        panner.pan().set_value(pan);
        distant.gain().set_value(wet);
        source.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&panner)?;
        panner.connect_with_audio_node(&self.master)?;
        panner.connect_with_audio_node(&distant)?;
        distant.connect_with_audio_node(&self.send)?;
        let level = amp * (s.gain as f32 / 100.).powf(1.28);
        gain.gain().set_value(level);
        let mut end = at + buf.duration();
        if release > 0. {
            let hold = at + gate.max(0.045);
            gain.gain().set_target_at_time(0., hold, release)?;
            end = end.min(hold + release * 6.);
        }
        source.start_with_when(at)?;
        let src: &AudioScheduledSourceNode = &source;
        src.stop_with_when(end)?;
        self.playing.push(Playing {
            source,
            gain,
            end,
            preview,
        });
        Ok(())
    }
}
impl AudioSink for Output {
    type Error = JsValue;
    fn start(&mut self, _: &'static AudioBank) -> Result<()> {
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        if self.room.is_none() {
            self.room = Some(Room::open()?);
        }
        self.resume()
    }
    fn update(&mut self) -> Result<()> {
        if let Some(r) = &mut self.room {
            let now = r.ctx.current_time();
            r.frame = now + 0.033;
            r.playing.retain(|v| v.end > now);
        }
        Ok(())
    }
    fn submit(&mut self, cmd: AudioCommand) -> Result<()> {
        let Some(r) = &mut self.room else {
            return Ok(());
        };
        match cmd {
            AudioCommand::Play { cue, .. } => {
                if let Some(note) = self
                    .events
                    .borrow_mut()
                    .get_mut(usize::from(cue.get()))
                    .and_then(Option::take)
                {
                    r.play(note)?;
                }
            }
            AudioCommand::StopAll => {
                for v in r.playing.drain(..) {
                    v.fade(r.ctx.current_time())?;
                }
            }
            AudioCommand::SetMuted(mute) => self.muted = mute,
            AudioCommand::SetMasterGain(v) => self.volume = v,
            _ => return Ok(()),
        }
        r.master.gain().set_value(if self.muted {
            0.
        } else {
            self.volume as f32 / 255.
        });
        Ok(())
    }
    fn suspend(&mut self) {
        self.suspended = true;
        if let Some(r) = &self.room {
            let _ = r.ctx.suspend();
        }
    }
    fn resume(&mut self) -> Result<()> {
        self.suspended = false;
        if let Some(r) = &self.room {
            let _ = r.ctx.resume()?;
        }
        Ok(())
    }
    fn stop(&mut self) {
        if let Some(r) = self.room.take() {
            let _ = r.ctx.close();
        }
    }
    fn state(&self) -> AudioOutputState {
        if self.suspended {
            AudioOutputState::Suspended
        } else if self
            .room
            .as_ref()
            .is_some_and(|r| r.ctx.state() == AudioContextState::Running)
        {
            AudioOutputState::Ready
        } else {
            AudioOutputState::Locked
        }
    }
}
