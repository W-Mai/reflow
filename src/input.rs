//! The two note-entry trays share the same keys and transport as the inspector.
use super::*;

pub(super) fn degree_name(d: &EditorHandle, i: u8) -> String {
    let chord = d.score().chord();
    chord
        .degree_pitch(d.octave(), i)
        .map_or_else(|| tr(d, "休止").into(), |p| note_picker::label(d, p))
}

#[compose]
fn degree_key(d: model!(Editor), t: model!(Transport), i: u8, phone: bool) -> Entity {
    let k = Degree(i);
    let w = if phone { 126 } else { 67 };
    let h = if phone {
        if i == 0 { 140 } else { 172 }
    } else {
        56
    };
    ui! {
        Stack (frame: (w, h)) {
            Column (
                style: StylePreset::OVERLAY,
                border_radius: if phone { 24 } else { 11 },
                align: AlignItems::Center,
                justify: JustifyContent::Center,
                gap: if phone { 5 } else { 1 },
                scale: ${
                    if d.held() == Some(k) || d.clicked() == Some(k) {
                        0.88
                    } else if d.hot() == Some(k) {
                        1.04
                    } else {
                        1.0
                    }
                },
                translate_y: ${ if d.held() == Some(k) { 3 } else if d.hot() == Some(k) { -2 } else { 0 } },
                bg_color: ${
                    let p = palette(&d);
                    if d.held() == Some(k) || d.clicked() == Some(k) {
                        p.primary
                    } else if d.hot() == Some(k) {
                        mix(p.selected, p.primary, 55)
                    } else if chord_key(&d, i) {
                        p.selected
                    } else {
                        p.control
                    }
                },
                animate: (scale = SNAPPY, translate_y = SNAPPY, bg_color = SNAPPY)
            ) [
                IgnoreHitTest,
            ] {
                Text (
                    text: ${ i.to_string() },
                    font_size: if phone { 53 } else { 19 },
                    capacity: 4,
                    text_color: ${
                        let p = palette(&d);
                        if d.held() == Some(k) || d.clicked() == Some(k) {
                            p.canvas
                        } else if chord_key(&d, i) {
                            p.primary
                        } else {
                            p.text
                        }
                    }
                ) [
                    IgnoreHitTest,
                ]
                Text (
                    text: ${ degree_name(&d, i) },
                    font_size: if phone { 35 } else { 13 },
                    capacity: 12,
                    text_color: ${
                        if d.held() == Some(k) || d.clicked() == Some(k) {
                            palette(&d).canvas
                        } else {
                            palette(&d).secondary
                        }
                    }
                ) [
                    IgnoreHitTest,
                ]
            }
        } on HoverChanged { d.point(k, event.hovered, event.x.to_int(), event.y.to_int()); } on Pressed { d.press(k, event.x.to_int(), event.y.to_int()); } on Released { d.lift(k); } on PressCancelled { d.lift(k); } on Tap { k.activate(&d, &t); }
    }
}
fn chord_key(d: &EditorHandle, i: u8) -> bool {
    matches!(i, 1 | 3 | 5 | 8) || i == 7 && d.score().chord().quality.seventh()
}
#[compose]
pub(super) fn write_panel(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    if phone {
        ui! {
            Column (gap: 18, align: AlignItems::Stretch) {
                Row (height: 144, gap: 16, align: AlignItems::Center) {
                    button (d.clone(), t.clone(), Insertion, 136, 124)
                    Spacer ()
                    button (d.clone(), t.clone(), Octave(-1), 112, 124)
                    Text (
                        text: ${ degree_name(&d, 1) },
                        font_size: 44,
                        capacity: 12,
                        width: 126,
                        height: 120,
                        paragraph: ParagraphStyle::label(),
                        text_color: ${ palette(&d).text }
                    )
                    button (d.clone(), t.clone(), Octave(1), 112, 124)
                    Spacer ()
                    degree_key (d.clone(), t.clone(), 0, true)
                    button (d.clone(), t.clone(), Lengthen, 132, 124)
                }
                Row (gap: 10) {
                    walk ${ 1..=8u8 } with i by i {
                        degree_key (d.clone(), t.clone(), i, true)
                    }
                }
            }
        }
    } else {
        ui! {
            Row (
                grow: 1,
                height: 58,
                gap: 6,
                align: AlignItems::Center,
                justify: JustifyContent::Center
            ) {
                button (d.clone(), t.clone(), Insertion, 42, 46)
                button (d.clone(), t.clone(), Octave(-1), 38, 46)
                Text (
                    text: ${ degree_name(&d, 1) },
                    width: 44,
                    height: 48,
                    font_size: 13,
                    capacity: 12,
                    paragraph: ParagraphStyle::label(),
                    text_color: ${ palette(&d).text }
                )
                button (d.clone(), t.clone(), Octave(1), 38, 46)
                walk ${ 1..=8u8 } with i by i {
                    degree_key (d.clone(), t.clone(), i, false)
                }
                degree_key (d.clone(), t.clone(), 0, false)
                button (d.clone(), t.clone(), Lengthen, 42, 46)
            }
        }
    }
}

#[compose]
fn selection_tools(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    let w = if phone { 108 } else { 35 };
    let h = if phone { 126 } else { 46 };
    ui! {
        Row (gap: if phone { 12 } else { 3 }, align: AlignItems::Center) {
            Text (
                text: ${ d.marks().len().to_string() },
                width: w,
                height: h,
                font_size: if phone { 46 } else { 18 },
                capacity: 5,
                paragraph: ParagraphStyle::label(),
                text_color: ${ palette(&d).primary },
                border_radius: w / 3,
                bg_color: ${ palette(&d).selected }
            )
            if !phone {
                button (d.clone(), t.clone(), Marquee, w, h)
            }
            button (d.clone(), t.clone(), AllPads, w, h)
            button (d.clone(), t.clone(), Similar, w, h)
            button (d.clone(), t.clone(), ClearMarks, w, h)
            View (frame: (1, h / 2), bg_color: ${ palette(&d).line })
            if !phone {
                button (d.clone(), t.clone(), CopyPads, w, h)
                button (d.clone(), t.clone(), PastePads, w, h)
                View (frame: (1, h / 2), bg_color: ${ palette(&d).line })
            }
            button (d.clone(), t.clone(), Step(Pitch, -1), w, h)
            button (d.clone(), t.clone(), Step(Pitch, 1), w, h)
            button (d.clone(), t.clone(), Level(-5), w, h)
            button (d.clone(), t.clone(), Level(5), w, h)
            button (d.clone(), t.clone(), Mute, w, h)
        }
    }
}
#[compose]
pub(super) fn batch_panel(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    if phone {
        ui! {
            Column (gap: 42, align: AlignItems::Stretch) {
                selection_tools (d.clone(), t.clone(), true)
                voices (d.clone(), t.clone(), true)
            }
        }
    } else {
        ui! {
            Row (grow: 1, height: 54, gap: 3, align: AlignItems::Center) {
                selection_tools (d.clone(), t.clone(), false)
                Spacer ()
                voices (d.clone(), t.clone(), false)
            }
        }
    }
}
