//! A pitch dial around a polar trace of the actual synth voices.
//! The traces change only on edits. Playback transforms the cached paths.
use crate::editor::{Editor, EditorHandle, PREVIEW_MS, Pane};
use crate::music::{Instrument, Sound, Transport};
use crate::score::Id;
use mirui::audio::{AudioTone, Waveform};
use mirui::prelude::*;
use mirui::render::command::{DrawCommand, LineCap, LineJoin, Paint};
use mirui::render::raster::FillRule;
use mirui::render::scene::{GradientStop, GradientUnits, RadialGradient, SpreadMode};
use mirui::types::Transform;
use std::{borrow::Cow, cell::RefCell, f32::consts::TAU};

pub fn mix(a: Color, b: Color, v: u8) -> Color {
    let c =
        |x, y| ((u16::from(x) * (255 - u16::from(v)) + u16::from(y) * u16::from(v)) / 255) as u8;
    Color::rgb(c(a.r, b.r), c(a.g, b.g), c(a.b, b.b))
}
pub const KEYS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
pub fn pitch(n: u8) -> String {
    format!("{}{}", KEYS[marker(n) as usize], n as i16 / 12 - 1)
}
pub fn playable(width: Fixed, height: Fixed) -> bool {
    width >= 260 && height >= 224
}
pub fn key_position(key: u8) -> Point {
    let r = Fixed::from_int(50);
    let a = Transform::rotate_deg(Fixed::from_int(i32::from(key) * 30));
    Point::new(r - a.m01 * r, r - a.m11 * r)
}
pub fn current(d: &EditorHandle, id: Id) -> Sound {
    d.tuning()
        .filter(|e| e.id == id)
        .map(|e| e.sound)
        .or_else(|| d.score().sound(id))
        .unwrap_or(Sound::new(Instrument::Bell, 60))
}
pub fn note(d: &EditorHandle) -> Sound {
    current(d, d.selected())
}
pub const fn lobes(pitch: u8) -> u8 {
    pitch / 12 + 1
}
pub const fn marker(pitch: u8) -> u8 {
    pitch % 12
}

const SAMPLES: usize = 168;
const LAYERS: usize = 4;
struct Trace {
    last: Option<Sound>,
    lines: [Path; LAYERS],
    reach: f32,
    count: usize,
}
impl Trace {
    fn new() -> Self {
        Self {
            last: None,
            lines: std::array::from_fn(|_| Path::new()),
            reach: 0.,
            count: 0,
        }
    }
    fn prepare(&mut self, mut s: Sound) {
        s.muted = false;
        if self.last == Some(s) {
            return;
        }
        self.last = Some(s);
        self.count = 0;
        self.reach = 0.;
        let amount = f32::from(s.gain) / 100.;
        let steps = f32::from(lobes(s.pitch));
        let mut tones = [None; LAYERS];
        let mut n = 0;
        // The pitch, harmonic weights and waveforms come from the same command
        // stream as Sound::strike. Silence still needs a visible resting outline.
        let mut voice = s;
        voice.gain = 100;
        voice.tones(500, |t| {
            tones[n] = Some(t);
            n += 1;
        });
        for (layer, t) in tones.into_iter().flatten().enumerate() {
            let path = &mut self.lines[layer];
            path.clear();
            path.try_reserve_commands(SAMPLES + 2)
                .expect("trace capacity");
            let ratio = (f32::from(t.pitch) - f32::from(s.pitch)) / 12.;
            let base = 0.32 + amount * 0.24;
            let depth = amount * (0.27 + 0.075 * f32::from(t.gain) / 100.);
            for j in 0..SAMPLES {
                let a = TAU * j as f32 / SAMPLES as f32;
                let x = a * steps + layer as f32 * 0.55;
                let fundamental = x.cos();
                let contour = match t.waveform {
                    Waveform::Sine => fundamental,
                    Waveform::Triangle => 1. - ((x / TAU + 0.5).fract() - 0.5).abs() * 4.,
                    Waveform::Square => (fundamental * 3.2).tanh(),
                    Waveform::Noise => fundamental * 0.81 + (x * 5.).cos() * 0.19,
                };
                let overtone = (x * 2. + ratio * 2.3).sin() * 0.16;
                let r = 100. * (base + depth * (contour + overtone)) * (1. - 0.095 * layer as f32);
                self.reach = self.reach.max(r);
                let p = Point::new(Fixed::from_f32(r * a.sin()), Fixed::from_f32(-r * a.cos()));
                if j == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            path.close();
            self.count += 1;
        }
    }
}

#[component]
pub struct Print {
    pub d: model!(Editor),
    pub t: model!(Transport),
    pub id: Id,
    pulse: Signal<Option<(u16, u16)>>,
    trace: RefCell<Trace>,
}
impl Print {
    pub fn new(
        d: EditorHandle,
        t: crate::music::TransportHandle,
        id: Id,
        pulse: Signal<Option<(u16, u16)>>,
    ) -> Self {
        Self {
            d,
            t,
            id,
            pulse,
            trace: RefCell::new(Trace::new()),
        }
    }
}

const fn gradient(r: u8, g: u8, b: u8) -> [GradientStop; 3] {
    use mirx::types::{Color as C, Fixed as F};
    [
        GradientStop {
            offset: F::ZERO,
            color: C::rgba(r, g, b, 255),
        },
        GradientStop {
            offset: F::from_ratio(55, 100),
            color: C::rgba(r, g, b, 110),
        },
        GradientStop {
            offset: F::ONE,
            color: C::rgba(r, g, b, 0),
        },
    ]
}
static LIGHTS: [[GradientStop; 3]; Instrument::ALL.len()] = [
    gradient(69, 193, 255),
    gradient(149, 100, 253),
    gradient(60, 112, 255),
    gradient(82, 88, 254),
    gradient(248, 80, 217),
    gradient(255, 86, 137),
    gradient(244, 112, 188),
    gradient(185, 138, 251),
    gradient(125, 181, 246),
    gradient(210, 137, 255),
    gradient(113, 105, 255),
    gradient(45, 186, 255),
    gradient(255, 90, 206),
    gradient(157, 192, 255),
];
static SQUARE: Path = path!("M -120 -120 H 120 V 120 H -120 Z");
fn haze(i: usize) -> Paint {
    let c = Point::new(Fixed::from_ratio(1, 2), Fixed::from_ratio(1, 2));
    Paint::RadialGradient(RadialGradient {
        center: c.into(),
        focal: c.into(),
        radius: Fixed::from_ratio(1, 2).into(),
        focal_radius: Fixed::ZERO.into(),
        stops: Cow::Borrowed(&LIGHTS[i]),
        spread: SpreadMode::Pad,
        units: GradientUnits::ObjectBoundingBox,
        transform: Transform::IDENTITY.into(),
    })
}
fn energy(t: AudioTone, age: u16) -> f32 {
    if age < t.delay_ms {
        return 0.;
    }
    let u = f32::from(age - t.delay_ms) / f32::from(t.duration_ms.max(1));
    (1. - u).max(0.).powi(3)
}
fn low_voice(instrument: Instrument) -> bool {
    matches!(
        instrument,
        Instrument::Bass | Instrument::Kick | Instrument::Tom
    )
}

// A hi-hat's oscillator lasts 22 ms. Give the eye a separate envelope
// driven by the same strike, without stretching the note or moving its pad.
#[derive(Default, Clone, Copy)]
struct Impact {
    glow: f32,
    lift: f32,
    travel: f32,
    wave: f32,
}

impl Impact {
    fn at(sound: Sound, age: u16, gate: u16, reduced: bool) -> Self {
        if age >= 320 || sound.muted || sound.gain == 0 {
            return Self::default();
        }
        let lifetime = if low_voice(sound.instrument) {
            320.
        } else if sound.instrument.pitched() {
            295.
        } else {
            225.
        };
        let level = 0.42 + 0.58 * (f32::from(sound.gain) / 100.).sqrt();
        let age = f32::from(age);
        let fade = (age / lifetime).min(1.);
        let glow = level * (1. - fade * fade * (3. - 2. * fade));
        if reduced {
            return Self {
                glow: glow * 0.56,
                ..Self::default()
            };
        }

        // A ratchet starts a new attack before the previous afterglow dies.
        // Fit the recoil inside one subdivision so the next hit reads clearly.
        let duration = if sound.feel.repeats > 1 {
            (f32::from(gate) * 0.94).clamp(48., lifetime)
        } else {
            lifetime
        };
        let t = (age / duration).min(1.);
        let travel = 1. - (1. - t).powi(2);
        let recoil = if t < 0.15 {
            1. - 0.54 * (1. - t / 0.15).powi(2)
        } else {
            (1. - (t - 0.15) / 0.85).powi(3)
        };
        Self {
            glow: if sound.feel.repeats > 1 {
                glow * (0.45 + 0.55 * (1. - t))
            } else {
                glow
            },
            lift: level * recoil,
            travel,
            wave: level * (1. - t).powi(2),
        }
    }
}

#[view(component=Print,priority=64)]
pub fn ornament(
    figure: component!(),
    desk: model!(
        component.d,
        watch(
            score,
            tuning,
            flash,
            selected,
            pane,
            light,
            portrait,
            focus_mode,
            reduced_motion
        )
    ),
    clock: model!(component.t, watch(cursor, running)),
    paint: paint!(),
) {
    let theme = crate::theme::colors(desk.light);
    let Some(mut s) = desk.score.sound(figure.id) else {
        return;
    };
    if let Some(t) = desk.tuning.filter(|t| t.id == figure.id) {
        s = t.sound;
    }
    let test = desk
        .flash
        .filter(|f| f.0 == figure.id)
        .map(|f| (f.1, PREVIEW_MS));
    let playing = if clock.running && !s.muted {
        figure.pulse.get()
    } else {
        None
    };
    let pulse = match (test, playing) {
        (Some(a), Some(b)) => Some(a.min(b)),
        _ => test.or(playing),
    };
    let silent = s.muted && test.is_none();
    let (age, len) = pulse.unwrap_or((u16::MAX, 500));
    let mut envelopes = [0.; LAYERS];
    let mut i = 0;
    let mut voice = s;
    voice.muted = silent;
    voice.tones(len, |t| {
        envelopes[i] = energy(t, age);
        i += 1;
    });
    let hit = Impact::at(voice, age, len, desk.reduced_motion);
    let e = envelopes[0].max(hit.glow);
    let r = paint.rect();
    let (w, h) = (r.w.to_f32(), r.h.to_f32());
    let c = if silent {
        theme.secondary
    } else {
        theme.voice(s.instrument)
    };
    // Large sustained chords share the screen. Keep their energy around the
    // trace; let tiny drum pads use the edge as an extra visual cue.
    if hit.glow > 0. {
        let compact = w.min(h) < 108.;
        let edge = if desk.portrait { 6. } else { 3.5 };
        let tint = if compact { 54. } else { 24. };
        paint.draw(&DrawCommand::Fill {
            area: r,
            transform: paint.transform(),
            quad: None,
            color: c,
            radius: Fixed::from_int(14),
            opa: (hit.glow * tint) as u8,
        });
        paint.draw(&DrawCommand::Border {
            area: r,
            transform: paint.transform(),
            quad: None,
            color: mix(c, theme.text, (hit.lift * 100.) as u8),
            width: Fixed::from_f32(edge + hit.lift * 1.7),
            radius: Fixed::from_int(14),
            opa: (hit.glow * 225.) as u8,
        });
    }
    let keys = !desk.focus_mode
        && !desk.portrait
        && desk.selected == figure.id
        && matches!(desk.pane, Pane::Sound | Pane::Guide)
        && playable(r.w, r.h);
    let wide = h < 108.;
    let radius = if keys {
        w.min(h) / 2. - 47.
    } else if wide || w < 106. {
        (h * 0.38).min(w * 0.38)
    } else {
        ((h - 34.) * 0.46).min(w * 0.44)
    };
    if radius < 11.0 {
        if !silent && w >= 58. {
            let q = Fixed::from_f32(1.25 + f32::from(s.gain) * 0.022 + e * 1.5);
            paint.draw(&DrawCommand::Fill {
                area: Rect {
                    x: r.x + r.w - Fixed::from_int(12) - q,
                    y: r.y + r.h / 2 - q,
                    w: q * 2,
                    h: q * 2,
                },
                transform: paint.transform(),
                quad: None,
                color: mix(theme.voice(s.instrument), theme.text, (e * 240.) as u8),
                radius: q,
                opa: 209,
            });
        }
        return;
    }
    let cx = r.x + r.w / 2;
    let cy = r.y + r.h / 2 + Fixed::from_int(if keys || wide || w < 106. { 0 } else { 6 });
    let center = paint.transform().compose(&Transform::translate(cx, cy));
    let scale = Fixed::from_f32(radius / 100.);
    let pose = center.compose(&Transform::scale(scale, scale));
    if !silent {
        let spread = Fixed::from_f32(1. + hit.lift * 0.56);
        paint.draw(&DrawCommand::FillPath {
            path: &SQUARE,
            transform: pose.compose(&Transform::scale(spread, spread)),
            paint: &haze(s.instrument as usize),
            opa: if desk.light {
                (14. + e * 60. + hit.glow * 46.) as u8
            } else {
                (35. + s.gain as f32 * 0.29 + e * 90. + hit.glow * 60.) as u8
            },
            fill_rule: FillRule::EvenOdd,
        });
    }
    let mut cache = figure.trace.borrow_mut();
    cache.prepare(s);
    let angle = i32::from(if s.instrument.pitched() {
        desk.score.chord().interval(s.pitch)
    } else {
        marker(s.pitch)
    }) * 30;
    // Expand inside the ornament. The scan still reads the exact same
    // LayoutGeometry, even on a short note or while hovering a pad.
    let heavy = low_voice(s.instrument);
    // Reserve the key ring even on a loud voice with wide harmonics.
    let limit = if keys { 96. } else { 106. } / cache.reach.max(1.);
    let bright = !heavy && !s.instrument.pitched();
    let weight = if heavy { 0.36 } else { 0.25 };
    let twist = if heavy {
        0.
    } else if bright {
        14.
    } else {
        9.
    };
    let stroke = (80. / radius).clamp(1., 2.5);
    let spark = mix(c, theme.text, (hit.glow * 190.) as u8);
    if hit.wave > 0.01 && !bright {
        // A kick pushes out a circular wave. A pitched strike leaves an
        // expanding copy of its own contour behind the contracting voice.
        if heavy {
            let rr = Fixed::from_f32(radius * (0.56 + hit.travel * if keys { 0.42 } else { 0.55 }));
            paint.draw(&DrawCommand::Border {
                area: Rect {
                    x: cx - rr,
                    y: cy - rr,
                    w: rr * 2,
                    h: rr * 2,
                },
                transform: paint.transform(),
                quad: None,
                color: spark,
                radius: rr,
                width: Fixed::from_f32((radius * 0.031).clamp(1.5, 4.) * (1.3 - hit.travel)),
                opa: (225. * hit.wave) as u8,
            });
        } else if radius >= 26. {
            let expand = Fixed::from_f32((1.06 + hit.travel * 0.46).min(limit));
            let turn = Fixed::from_f32(angle as f32 - hit.travel * 10.);
            paint.draw(&DrawCommand::StrokePath {
                path: &cache.lines[0],
                transform: pose
                    .compose(&Transform::rotate_deg(turn))
                    .compose(&Transform::scale(expand, expand)),
                paint: &Paint::Color(c.into()),
                width: Fixed::from_f32(1.65 * stroke),
                opa: (180. * hit.wave) as u8,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                miter_limit: Fixed::from_int(4),
                dash: &[],
            });
        }
    }
    let span = if radius < 30. {
        2
    } else if radius < 66. {
        4
    } else {
        8
    };
    for (layer, path) in cache.lines.iter().take(cache.count).enumerate().rev() {
        let rings = if layer == 0 { span } else { (span / 2).max(1) };
        let energy = envelopes[layer].max(hit.glow * if layer == 0 { 1. } else { 0.55 });
        let color = Paint::Color(mix(c, theme.text, (energy * 180.) as u8).into());
        let swell = if desk.reduced_motion {
            0.
        } else {
            hit.lift * weight + envelopes[layer] * 0.045
        };
        for j in 0..rings {
            let f = j as f32 / rings as f32;
            let zoom = Fixed::from_f32((1. - f * 0.45) * (1. + swell).min(limit));
            let offset = if s.gain == 0 {
                0.
            } else {
                f * (135. / lobes(s.pitch) as f32)
            };
            let turn = Fixed::from_f32(angle as f32 + offset + hit.lift * twist * (1. - 1.8 * f));
            let transform = pose
                .compose(&Transform::rotate_deg(turn))
                .compose(&Transform::scale(zoom, zoom));
            if j == 0 && layer == 0 && hit.glow > 0.01 {
                paint.draw(&DrawCommand::FillPath {
                    path,
                    transform,
                    paint: &Paint::Color(c.into()),
                    opa: (hit.glow * 105.) as u8,
                    fill_rule: FillRule::EvenOdd,
                });
            }
            let alpha = if silent {
                36
            } else if j == 0 && layer == 0 {
                245
            } else {
                (164. - f * 109.) as u8 / (layer as u8 + 1)
            };
            paint.draw(&DrawCommand::StrokePath {
                path,
                transform,
                paint: &color,
                width: Fixed::from_f32(
                    (if j == 0 && layer == 0 {
                        1.7 + 2.2 * hit.glow
                    } else {
                        0.95 + 0.45 * hit.glow
                    }) * stroke,
                ),
                opa: alpha,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                miter_limit: Fixed::from_int(4),
                dash: &[],
            });
        }
    }
    if keys {
        return;
    }
    // Twelve fixed semitones on the rim. C is at twelve o'clock.
    for k in 0..12 {
        let a = Fixed::from_int(k * 30);
        let pos = Transform::rotate_deg(a);
        let lead = k * 30 == angle;
        let size = if lead {
            if radius > 52. { 3.6 } else { 2.5 }
        } else if k % 3 == 0 {
            1.65
        } else {
            1.
        };
        let size = size + hit.lift * if lead { 1.6 } else { 0.7 };
        let rim = Fixed::from_f32(radius * (0.97 + hit.lift * 0.085));
        if bright && hit.wave > 0.01 && (radius > 36. || k % 2 == 0) {
            let start = Fixed::from_f32(radius * (0.49 + 0.6 * hit.travel));
            let end = Fixed::from_f32(radius * (0.9 + 0.32 * hit.travel));
            paint.draw(&DrawCommand::Line {
                p1: Point::new(cx - pos.m01 * start, cy - pos.m11 * start),
                p2: Point::new(cx - pos.m01 * end, cy - pos.m11 * end),
                transform: paint.transform(),
                color: spark,
                width: Fixed::from_f32((radius * 0.025).clamp(1.25, 3.)),
                opa: (hit.wave * 245.) as u8,
            });
        }
        let x = cx - pos.m01 * rim;
        let y = cy - pos.m11 * rim;
        for (rad, opa) in [
            (size * 2.35, if lead && !silent { 42 } else { 0 }),
            (size, if lead { 255 } else { 106 }),
        ] {
            if opa == 0 {
                continue;
            }
            let q = Fixed::from_f32(rad);
            paint.draw(&DrawCommand::Fill {
                area: Rect {
                    x: x - q,
                    y: y - q,
                    w: q * 2,
                    h: q * 2,
                },
                transform: paint.transform(),
                quad: None,
                color: if lead && !silent { theme.text } else { c },
                radius: q,
                opa,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_instrument_has_room_for_its_full_trace() {
        let mut trace = Trace::new();
        for instrument in Instrument::ALL {
            let mut s = Sound::new(instrument, 60);
            s.gain = 100;
            trace.prepare(s);
            let mut count = 0;
            s.tones(500, |_| count += 1);
            assert_eq!(trace.count, count);
            assert!((1..=LAYERS).contains(&count));
        }
    }

    #[test]
    fn three_clock_positions_and_an_octave() {
        assert_eq!(pitch(60), "C4");
        assert_eq!(
            key_position(marker(60)),
            Point::new(Fixed::from_int(50), Fixed::ZERO)
        );
        assert_eq!(
            key_position(marker(63)),
            Point::new(Fixed::from_int(100), Fixed::from_int(50))
        );
        assert_eq!(
            key_position(marker(69)),
            Point::new(Fixed::ZERO, Fixed::from_int(50))
        );
        for n in 24..=84 {
            assert_eq!(marker(n), marker(n + 12));
            assert_eq!(lobes(n) + 1, lobes(n + 12));
        }
    }

    #[test]
    fn glow_follows_each_synth_layer_including_delayed_notes() {
        let mut tones = vec![];
        Sound::new(Instrument::Glass, 60).tones(500, |t| tones.push(t));
        assert_eq!(tones.len(), 3);
        assert_eq!(energy(tones[2], 32), 0.);
        assert_eq!(energy(tones[2], 64), 1.);
        assert_eq!(energy(tones[2], 280), 0.);
        assert!(energy(tones[0], 280) > 0.);
    }

    #[test]
    fn short_hits_remain_visible_and_decay_without_a_second_attack() {
        let hat = Sound::new(Instrument::Hat, 84);
        let at = |age| Impact::at(hat, age, 22, false);
        assert!(at(35).lift > at(0).lift);
        assert!(at(95).glow > 0.5);
        assert!(at(210).glow < 0.05);
        assert_eq!(at(225).glow, 0.);
        for inst in Instrument::ALL {
            let mut sound = Sound::new(inst, 60);
            let loud = Impact::at(sound, 30, 55, false);
            sound.gain = 12;
            assert!(loud.lift > Impact::at(sound, 30, 55, false).lift);
            let mut last = 1.;
            for age in 0..=320 {
                let hit = Impact::at(sound, age, 55, false);
                assert!((0.0..=last).contains(&hit.glow));
                last = hit.glow;
            }
            assert_eq!(last, 0.);
        }
    }

    #[test]
    fn ratchets_recoil_before_the_next_strike() {
        let mut kick = Sound::new(Instrument::Kick, 34);
        kick.feel.repeats = 4;
        let start = Impact::at(kick, 0, 60, false);
        let peak = Impact::at(kick, 10, 60, false);
        let rest = Impact::at(kick, 58, 60, false);
        assert!(peak.lift > start.lift && start.lift > rest.lift);
        assert!(rest.lift < 0.01 && rest.glow < start.glow * 0.5);
        assert_eq!(rest.wave, 0.);
    }

    #[test]
    fn silent_notes_and_motion_preferences_do_not_trigger_geometry() {
        let mut pad = Sound::new(Instrument::Pluck, 64);
        let reduced = Impact::at(pad, 35, 160, true);
        assert!(reduced.glow > 0.);
        assert_eq!((reduced.lift, reduced.travel, reduced.wave), (0., 0., 0.));
        pad.muted = true;
        assert_eq!(Impact::at(pad, 0, 160, false).glow, 0.);
        pad.muted = false;
        pad.gain = 0;
        assert_eq!(Impact::at(pad, 0, 160, false).glow, 0.);
    }
}
