//! A small, deterministic sample maker. A note is rendered once on first use,
//! then shared by all strikes of that key. The sink applies the live gate.
use crate::music::{
    Instrument::{self, *},
    Sound,
};
use std::f64::consts::TAU;

pub const RATE: usize = 32_000;

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / i32::MAX as f32
    }
}

// Each mode has its own tuning and decay. The two-pole recurrence only
// needs one pair of trig evaluations, even for a long ringing string.
fn mode(buf: &mut [f32], hz: f64, amplitude: f64, decay: f64, phase: f64) {
    if hz > RATE as f64 * 0.445 {
        return;
    }
    let step = TAU * hz / RATE as f64;
    let r = (-1. / (decay * RATE as f64)).exp();
    let a = 2. * r * step.cos();
    let b = r * r;
    let mut x = amplitude * phase.sin();
    let mut y = amplitude * (phase - step).sin() / r;
    for v in buf.iter_mut().take((decay * RATE as f64 * 8.) as usize) {
        *v += x as f32;
        (y, x) = (x, a * x - b * y);
    }
}
fn soft(x: f32) -> f32 {
    x / (1. + x.abs())
}

fn strings(inst: Instrument, hz: f64, out: &mut [f32]) {
    // Modal strengths, decay of the fundamental, inharmonicity, attack.
    let (spectrum, life, stretch, attack): (&[f64], f64, f64, f32) = match inst {
        Bell => (
            &[1., 0.47, 0.21, 0.11, 0.16, 0.06, 0.023, 0.038, 0.025, 0.014],
            1.14,
            0.00014,
            0.003,
        ),
        Pluck => (
            &[1., 0.36, 0.49, 0.18, 0.028, 0.09, 0.082, 0.031, 0.022],
            0.57,
            0.00005,
            0.0016,
        ),
        Glass => (
            &[1., 0.115, 0.21, 0.032, 0.064, 0.017, 0.021],
            1.28,
            0.000018,
            0.005,
        ),
        Bass => (
            &[1., 0.53, 0.23, 0.17, 0.085, 0.044, 0.032, 0.013],
            0.67,
            0.00006,
            0.003,
        ),
        Reed => (
            &[
                0.94, 0.4, 0.31, 0.21, 0.13, 0.12, 0.088, 0.064, 0.038, 0.025, 0.017,
            ],
            3.8,
            0.,
            0.08,
        ),
        Drive => (
            &[1., 0.45, 0.5, 0.12, 0.24, 0.14, 0.07, 0.13, 0.06, 0.05],
            1.14,
            0.00004,
            0.002,
        ),
        _ => unreachable!(),
    };
    let decay = life * (270. / hz).powf(0.27).clamp(0.55, 1.45);
    for (index, &level) in spectrum.iter().enumerate() {
        let n = index as f64 + 1.;
        let freq = hz * n * (1. + stretch * (n * n - 1.)).sqrt();
        let amp = level / (1. + (freq / 4100.).powi(2));
        let tau = decay / (1. + index as f64 * if inst == Reed { 0.065 } else { 0.46 });
        let phase = 0.39 * n * n;
        match inst {
            Reed => {
                for (detune, mix, offset) in [
                    (1.0, 0.46, 0.),
                    (0.9953, 0.33, 1.1),
                    (1.0036, 0.31, 3.7),
                    (1.0014, 0.25, 0.45),
                ] {
                    mode(out, freq * detune, amp * mix, tau, phase + offset * n);
                }
            }
            Bell if index < 4 => {
                mode(out, freq, amp * 0.61, tau, phase);
                mode(out, freq * 1.0016, amp * 0.39, tau * 0.86, phase + 0.31);
            }
            _ => mode(out, freq, amp, tau, phase),
        }
    }
    match inst {
        Glass => {
            mode(out, hz * 5.92, 0.17, 0.046, 0.);
            mode(out, hz * 1.003, 0.21, 0.98, 0.7);
        }
        Pluck => mode(out, 116., 0.13, 0.064, 0.8),
        Bell => mode(out, hz * 2.011, 0.18, 0.048, 0.),
        _ => {}
    }
    let mut rng = Noise(0x191fa57);
    let (mut lp, mut lp2, mut dc, mut air) = (0., 0., 0., 0.);
    let click = match inst {
        Pluck => 0.33,
        Bass => 0.18,
        Drive => 0.22,
        Bell => 0.13,
        _ => 0.02,
    };
    let mut pick = click;
    let drop = (-1.0 / (0.006 * RATE as f32)).exp();
    for (i, v) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        air += 0.31 * (rng.next() - air);
        let x = *v + pick * air;
        pick *= drop;
        let body = match inst {
            Drive => {
                // Smooth drive, then the low and high roll-offs of a small cabinet.
                let hot = soft(3.6 * x);
                dc += 0.014 * (hot - dc);
                lp += 0.49 * (hot - dc - lp);
                lp2 += 0.39 * (lp - lp2);
                0.92 * lp2
            }
            Bass => soft(x * 1.28) * 1.76,
            Glass => x * (0.87 + 0.08 * (t * 28.).sin()),
            Bell => x * 0.86,
            Pluck => x * 0.86,
            Reed => x * 0.82,
            _ => unreachable!(),
        };
        let fade = (t / attack).min(1.);
        *v = body * fade * (2. - fade);
    }
}

// A plucked zither. The pick position cancels every sixth partial.
// Slightly detuned bridge modes keep sounding as the nail noise dies out.
fn zither(hz: f64, out: &mut [f32]) {
    let life = (310. / hz).powf(0.25).clamp(0.62, 1.5);
    for n in 1..=16 {
        let k = f64::from(n);
        let freq = hz * k * (1. + 0.000135 * (k * k - 1.)).sqrt();
        let excitation = (k * TAU / 12.).sin() / k.powf(1.09);
        let amp = excitation * 1.26 / (1. + (freq / 5350.).powi(2));
        let decay = life * 1.41 / (1. + (k - 1.) * 0.45);
        mode(out, freq, amp, decay, k * 0.36);
        if n <= 3 {
            mode(out, freq * 1.0024, amp * 0.22, decay * 1.3, k * 0.79);
        }
    }
    mode(out, 138., 0.055, 0.082, 1.);
    mode(out, 317., 0.047, 0.049, 0.);
    // A short sharp attack relaxes into pitch. On sustained notes an
    // oscillating pressure behind the bridge adds a gentle pitch bend.
    // Read ahead so interpolation never touches an already retuned frame.
    let mut shift = 0.;
    let mut attack = 0.021;
    let relax = (-1. / (0.026 * RATE as f64)).exp();
    for i in 0..out.len() {
        let t = i as f64 / RATE as f64;
        let pressure = ((t - 0.16) * 7.).clamp(0., 1.) * (TAU * 5.1 * t).sin();
        let at = i as f64 + shift + (1. - pressure) * 6.;
        let j = at as usize;
        if j + 1 >= out.len() {
            out[i..].fill(0.);
            break;
        }
        out[i] = out[j] + (out[j + 1] - out[j]) * at.fract() as f32;
        shift += attack;
        attack *= relax;
    }
    let mut rng = Noise(0xd050e);
    let mut pick = 0.29;
    let mut air = 0.;
    let fall = (-1.0 / (0.004 * RATE as f32)).exp();
    for (i, v) in out.iter_mut().enumerate() {
        air += 0.6 * (rng.next() - air);
        let fade = (i as f32 / (0.0018 * RATE as f32)).min(1.);
        *v = (*v + air * pick) * fade * (2. - fade);
        pick *= fall;
    }
}

fn drum(inst: Instrument, hz: f64, out: &mut [f32]) {
    let mut rng = Noise(0xb3caf00d);
    // Leave the original three kit voices bit-for-bit reproducible.
    if matches!(inst, Tom | Rim | Clap | Crash) {
        rng.0 ^= (hz * 89.) as u32;
    }
    let (mut lo, mut hi, mut mid) = (0., 0., 0.);
    let f = match inst {
        Kick => 53. * (hz / 58.).powf(0.4).clamp(0.7, 2.5),
        Tom => 127. * (hz / 127.).powf(0.76).clamp(0.47, 3.5),
        Rim => 495. * (hz / 369.).powf(0.48).clamp(0.62, 2.1),
        Snare => 188. * (hz / 147.).powf(0.5).clamp(0.57, 2.2),
        _ => hz,
    };
    let mut phase = 0.;
    let (mut sweep, bend) = match inst {
        Kick => (119., 0.021),
        Tom => (f * 0.31, 0.028),
        _ => (95., 0.008),
    };
    let fall = (-1. / (RATE as f64 * bend)).exp();
    if inst == Tom {
        // The lower head rings sympathetically after the initial pitch drop.
        mode(out, f * 1.59, 0.38, 0.088, 0.2);
        mode(out, f * 2.17, 0.24, 0.051, 0.4);
        mode(out, f * 3.13, 0.13, 0.024, 0.);
    }
    if inst == Rim {
        mode(out, f, 0.58, 0.025, 0.);
        mode(out, f * 2.62, 0.45, 0.021, 0.2);
        mode(out, f * 4.19, 0.34, 0.012, 0.);
    }
    if inst == Crash {
        // Close but unequal modes beat against the more diffuse bronze tail.
        let size = (hz / 1320.).powf(0.22).clamp(0.6, 1.6);
        for ratio in [
            1., 1.04, 1.51, 1.83, 2.27, 2.66, 3.07, 3.19, 4.48, 5.23, 6.78, 7.52,
        ] {
            mode(out, size * 1240. * ratio, 0.052, 0.35 / ratio.sqrt(), ratio);
        }
    }
    let mut hands = 0.;
    let mut room = 0.;
    let air = (0.49 * (hz / 330.).powf(0.25)).clamp(0.32, 0.88) as f32;
    if inst == Snare {
        mode(out, f * 1.52, 0.36, 0.055, 0.);
        mode(out, f * 2.13, 0.15, 0.06, 0.3);
    }
    if inst == Hat {
        for ratio in [1., 1.34, 1.73, 2.21, 2.61, 3.09] {
            mode(
                out,
                (hz / 950.).powf(0.27) * ratio * 3420.,
                0.047,
                0.029,
                ratio,
            );
        }
    }
    for (i, v) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = rng.next();
        lo += 0.17 * (noise - lo);
        hi += 0.79 * (noise - hi);
        mid += 0.52 * (noise - mid);
        phase += TAU * (f + sweep) / RATE as f64;
        sweep *= fall;
        let base = phase.sin() as f32;
        *v = match inst {
            Kick => {
                soft(1.65 * base) * 2.07 * (-t * 9.8).exp() + (mid - lo) * 0.32 * (-t * 194.).exp()
            }
            Snare => {
                (*v + 0.8 * base * (-t * 24.).exp()
                    + (hi - lo) * 0.96 * (-t * 19.).exp()
                    + (noise - mid) * 0.25 * (-t * 85.).exp())
                    * 0.86
            }
            Tom => *v + 1.18 * base * (-t * 8.8).exp() + (hi - lo) * 0.56 * (-t * 106.).exp(),
            Rim => *v + (hi - lo) * 0.94 * (-t * 194.).exp(),
            Clap => {
                // Four palms arrive slightly apart, with a shared, softer tail.
                if matches!(i, 0 | 243 | 588 | 836) {
                    hands = if i == 588 { 1.6 } else { 1.25 };
                }
                hands *= 0.994;
                room += air * (noise - room);
                (room - lo) * (hands + 1.05 * (-t * 17.).exp()) + (hi - mid) * hands * 0.57
            }
            Crash => {
                let bloom = 1. - 0.56 * (-t * 72.).exp();
                *v + (noise - mid) * (0.65 * (-t * 7.).exp() + 0.42 * (-t * 2.8).exp()) * bloom
                    + (mid - lo) * 0.24 * (-t * 3.9).exp()
            }
            Hat => *v + ((noise - mid) * 0.89 + (noise - hi) * 0.75) * (-t * 28.).exp(),
            _ => unreachable!(),
        } * (t * 1300.).min(1.);
    }
}

// The pack contains source index, MIDI root, frame count and little-endian
// 24 kHz mono PCM. Read adjacent keys at the same pitch ratio as the synth.
fn recorded(inst: Instrument, pitch: u8) -> Option<Vec<f32>> {
    let bank = match inst {
        Bell => 0,
        Pluck => 1,
        Bass => 2,
        Reed => 3,
        Drive => 4,
        _ => return None,
    };
    let mut raw: &[u8] = include_bytes!("../assets/voices.pcm");
    let (mut nearest, mut data) = (u8::MAX, &[][..]);
    while !raw.is_empty() {
        let len = u32::from_le_bytes(raw[2..6].try_into().unwrap()) as usize;
        if raw[0] == bank && raw[1].abs_diff(pitch) < nearest.abs_diff(pitch) {
            nearest = raw[1];
            data = &raw[6..6 + len * 2];
        }
        raw = &raw[6 + len * 2..];
    }
    if data.is_empty() || pitch.abs_diff(nearest) > 11 {
        return None;
    }
    let rate = 24000. / RATE as f64 * 2.0_f64.powf((pitch as f64 - nearest as f64) / 12.);
    let read = |i: usize| i16::from_le_bytes([data[i * 2], data[i * 2 + 1]]) as f32 / 32768.;
    let frames = ((data.len() / 2 - 2) as f64 / rate) as usize;
    let mut out = Vec::with_capacity(frames);
    for i in 0..frames {
        let pos = i as f64 * rate;
        let j = pos as usize;
        let f = pos.fract() as f32;
        out.push(read(j) * (1. - f) + read(j + 1) * f);
    }
    Some(out)
}

fn instrument(s: Sound, hz: f64, out: &mut [f32]) {
    let inst = s.instrument;
    let Some(wave) = recorded(inst, s.pitch) else {
        return strings(inst, hz, out);
    };
    let mut dc = 0.;
    let mut lp = 0.;
    let mut cabinet = 0.;
    let mut pick = 0.;
    match inst {
        Drive => {
            // Two takes, offset by 11 ms and detuned very slightly. The
            // saturation precedes a two-pole cabinet roll-off.
            for (i, (v, &x)) in out.iter_mut().zip(&wave).enumerate() {
                let twin = if i > 359 {
                    wave[((i - 359) as f32 * 0.997) as usize]
                } else {
                    0.
                };
                pick += 0.095 * (x - pick);
                let hot = soft((x - 0.67 * pick) * 28.) + 0.48 * soft(twin * 13.);
                dc += 0.013 * (hot - dc);
                lp += 0.59 * (hot - dc - lp);
                cabinet += 0.47 * (lp - cabinet);
                *v = cabinet * 0.80;
            }
        }
        Bass => {
            mode(out, hz, 0.84, 0.54, 0.);
            for (i, (v, &x)) in out.iter_mut().zip(&wave).enumerate() {
                lp += 0.29 * (x - lp);
                *v *= (i as f32 / 95.).min(1.);
                *v += soft(lp * 3.5) * 1.23;
            }
        }
        _ => {
            let (cut, amp) = match inst {
                Bell => (0.32, 3.1),
                Pluck => (0.45, 3.0),
                _ => (0.27, 2.38),
            };
            for (v, &x) in out.iter_mut().zip(&wave) {
                lp += cut * (x - lp);
                *v = amp * lp;
            }
        }
    }
}

#[cfg(any(all(feature = "studio", target_arch = "wasm32"), feature = "render"))]
pub fn mix(s: Sound) -> (f32, f64, f32, f32) {
    // Peak level, release time constant, room send and stereo position.
    match s.instrument {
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
        Tom => (
            0.304,
            0.,
            0.108,
            ((48. - f32::from(s.pitch)) * 0.042).clamp(-0.47, 0.47),
        ),
        Rim => (0.231, 0., 0.126, -0.22),
        Clap => (0.325, 0., 0.24, -0.07),
        Crash => (0.181, 0., 0.26, if s.pitch < 82 { -0.37 } else { 0.38 }),
        Zither => (0.215, 0.18, 0.28, 0.16),
    }
}

pub fn sample(s: Sound) -> Vec<f32> {
    let length = match s.instrument {
        Kick => 0.67,
        Snare => 0.43,
        Hat => 0.24,
        Tom => 0.84,
        Rim => 0.23,
        Clap => 0.47,
        Crash => 1.72,
        Pluck | Bass => 2.6,
        Reed => 5.,
        _ => 4.,
    };
    let mut out = vec![0.; (length * RATE as f32) as usize];
    let hz = f64::from(s.frequency());
    match s.instrument {
        Zither => zither(hz, &mut out),
        Kick | Snare | Hat | Tom | Rim | Clap | Crash => drum(s.instrument, hz, &mut out),
        _ => instrument(s, hz, &mut out),
    }
    for (i, v) in out.iter_mut().rev().take(RATE / 8).enumerate() {
        *v *= i as f32 / (RATE / 8) as f32;
    }
    out
}

// Stereo early reflections followed by a damped, diffuse tail.
#[cfg(any(all(feature = "studio", target_arch = "wasm32"), test))]
pub fn room(rate: usize, seed: u32) -> Vec<f32> {
    let mut rng = Noise(seed);
    let mut ir = vec![0.; rate * 3 / 2];
    let mut low = 0.;
    let mut bass = 0.;
    for (i, x) in ir.iter_mut().enumerate().skip(rate / 50) {
        let t = i as f32 / rate as f32;
        low += 0.43 * (rng.next() - low);
        bass += 0.053 * (low - bass);
        *x = (low - bass) * (-t * 4.6).exp() * 0.082 * (32000. / rate as f32).sqrt();
    }
    ir[rate / 40 + (seed % 320) as usize] = 0.49;
    ir[rate / 18 + (seed % 520) as usize] = -0.32;
    ir
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tones_have_bounded_transients_and_silent_edges() {
        for instrument in Instrument::ALL {
            for p in [24, 38, 60, 71, 96] {
                let buf = sample(Sound::new(instrument, p));
                assert_eq!(buf[0], 0.);
                assert_eq!(*buf.last().unwrap(), 0.);
                let peak = buf.iter().map(|v| v.abs()).fold(0., f32::max);
                assert!((0.08..3.0).contains(&peak), "{instrument:?} {p} {peak}");
                assert!(buf.iter().all(|v| v.is_finite()));
            }
        }
        assert_ne!(room(48000, 31), room(48000, 32));
    }
}
