//! Change the reading of pitches without touching the arrangement.
use super::*;

pub(crate) fn label(d: &EditorHandle, pitch: u8) -> String {
    let s = d.score();
    d.notation().label(&s, s.chord(), pitch, true)
}

pub(super) fn tones(d: &EditorHandle, chord: Chord) -> String {
    let score = d.score();
    let notation = d.notation();
    chord
        .tone_pitches()
        .map(|p| notation.label(&score, chord, p, false))
        .collect::<Vec<_>>()
        .join("   ")
}

fn example(d: &EditorHandle) -> String {
    let s = d.score();
    let chord = s.chord();
    let sound = note(d);
    let p = if sound.instrument.pitched() {
        sound.pitch
    } else {
        60 + chord.root
    };
    let name = chord.note_name(p);
    let notation = d.notation();
    if notation.mode == Mode::Letters {
        return name;
    }
    format!("{}    {} = {}", notation.indicator(&s), name, label(d, p))
}

#[compose]
pub(super) fn note_panel(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    let (w, pad, gap, head, h, size, small, y) = if phone {
        (1120, 40, 16, 110, 114, 47, 36, 304)
    } else {
        (532, 20, 12, 42, 42, 20, 16, 122)
    };
    let x = (1200 - w) / 2;
    let inner = w - pad * 2;
    let third = (inner - 2 * gap) / 3;
    let half = (inner - gap) / 2;
    let key = (inner - 5 * gap) / 6;
    ui! {
        Stack (style: StylePreset::OVERLAY) {
            View (style: StylePreset::OVERLAY, bg_color: Color::rgba(4, 8, 24, 138)) on Tap { d.note_picker(false); }
            Column (
                left: x,
                top: y,
                width: w,
                height: ${
                    2 * pad + head
                        + (h + gap)
                            * match d.notation().mode {
                                Mode::Letters => 1,
                                Mode::Fixed => 2,
                                Mode::Movable => 5,
                            }
                },
                padding: (pad, pad),
                gap: gap,
                align: AlignItems::Stretch,
                bg_color: ${ palette(&d).surface },
                border_radius: pad
            ) {
                Row (height: head, align: AlignItems::Center, gap: gap) {
                    Text (
                        text: ${ tr(&d, "音高显示") },
                        font_size: size,
                        capacity: 24,
                        text_color: ${ palette(&d).text }
                    )
                    Spacer ()
                    Text (
                        text: ${ example(&d) },
                        font_size: small,
                        capacity: 56,
                        text_color: ${ palette(&d).primary }
                    )
                    button (d.clone(), t.clone(), CloseReading, head, head)
                }
                Row (height: h, gap: gap) {
                    button (d.clone(), t.clone(), ReadAs(Mode::Letters), third, h)
                    button (d.clone(), t.clone(), ReadAs(Mode::Fixed), third, h)
                    button (d.clone(), t.clone(), ReadAs(Mode::Movable), third, h)
                }
                if ${ d.notation().mode != Mode::Letters } {
                    Row (height: h, gap: gap) {
                        button (d.clone(), t.clone(), Numerals(false), half, h)
                        button (d.clone(), t.clone(), Numerals(true), half, h)
                    }
                }
                if ${ d.notation().mode == Mode::Movable } {
                    Row (height: h, gap: gap) {
                        button (d.clone(), t.clone(), Reference(Anchor::Song), half, h)
                        button (d.clone(), t.clone(), Reference(Anchor::Chord), half, h)
                    }
                    Column (gap: gap) {
                        walk ${ 0..2u8 } with r by r {
                            Row (height: h, gap: gap) {
                                walk ${ 0..6u8 } with i by i {
                                    button (
                                        d.clone(),
                                        t.clone(),
                                        Reference(Anchor::Root(r * 6 + i)),
                                        key,
                                        h
                                    )
                                }
                            }
                        }
                    }
                }
            } on Tap { }
        }
    }
}
