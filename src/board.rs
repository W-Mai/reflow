use crate::score::BOARD;
use crate::theme::palette;

use crate::{editor::EditorHandle, music::TransportHandle};
use crate::{
    editor::{Editor, Pad, Pane, dropped, moving, pad_tapped},
    music::{Instrument, Measure, Sound, Transport, Voice},
    print::*,
    score::Id,
};
use mirui::input::event::scroll::TouchAction;
use mirui::prelude::*;
use mirui::ui::{
    IgnoreHitTest,
    widgets::{ParagraphStyle, Text},
};

// Preserve the ratios used by the exported score. The horizontal axis is
// unchanged, and every vertical minimum and gap scales with the live measure.
pub(crate) fn height(d: &EditorHandle) -> i32 {
    // Insets, headers and the optional editing controls are fixed. Every
    // additional row of the viewport belongs to the playable measure.
    let chrome = match (d.portrait(), d.focus_mode()) {
        (false, false) => 224,
        (false, true) => 92,
        (true, false) => 900,
        (true, true) => 212,
    };
    d.viewport_height() - chrome
}
fn scaled(d: &EditorHandle, px: i32) -> Fixed {
    Fixed::from_ratio(px * height(d), BOARD.1)
}

fn pad_label_size(width: Fixed, screen: Fixed) -> i32 {
    if screen >= crate::PORTRAIT_MIN {
        ((width.to_int() - 12) / 3).clamp(14, 31)
    } else {
        16
    }
}
fn label(d: &EditorHandle, s: Sound) -> String {
    match s.instrument {
        Instrument::Kick => "K".into(),
        Instrument::Hat => "H".into(),
        Instrument::Snare => "S".into(),
        Instrument::Tom => match s.pitch {
            0..=41 => "T4",
            42..=47 => "T3",
            48..=53 => "T2",
            _ => "T1",
        }
        .into(),
        Instrument::Rim => "R".into(),
        Instrument::Clap => "C".into(),
        Instrument::Crash => "X".into(),
        _ => crate::studio::note_picker::label(d, s.pitch),
    }
}

fn reference(d: &EditorHandle) -> crate::harmony::Chord {
    if note(d).instrument.pitched() {
        d.score().chord()
    } else {
        Default::default()
    }
}
#[compose]
fn pitch_key(d: model!(Editor), key: u8) -> Entity {
    let over = Signal::new(false);
    let (enter, fill, ink) = (over.clone(), over.clone(), over.clone());
    let down = Signal::new(false);
    let (press, lift, cancel) = (down.clone(), down.clone(), down.clone());
    ui! {
        Stack (
            frame: 34,
            left: Dimension::Percent(key_position(key).x),
            top: Dimension::Percent(key_position(key).y)
        ) {
            Text (
                style: StylePreset::OVERLAY,
                text: ${
                    let c = reference(&d);
                    if note(&d).instrument.pitched() {
                        d.notation().label(&d.score(), c, c.root + key, false)
                    } else {
                        c.name(c.root + key)
                    }
                },
                capacity: 8,
                font_size: ${ if d.notation().mode == crate::notation::Mode::Letters { 14 } else { 12 } },
                border_radius: 17,
                paragraph: ParagraphStyle::label(),
                scale: ${ if down.get() { 0.88 } else if over.get() { 1.12 } else { 1.0 } },
                bg_color: ${
                    if key == reference(&d).interval(note(&d).pitch) {
                        palette(&d).primary
                    } else if fill.get() || reference(&d).chord_tone(key) {
                        palette(&d).selected
                    } else {
                        palette(&d).control
                    }
                },
                text_color: ${
                    if key == reference(&d).interval(note(&d).pitch) {
                        palette(&d).canvas
                    } else if ink.get() || reference(&d).chord_tone(key) {
                        palette(&d).primary
                    } else if reference(&d).quality.scale().contains(&key) {
                        palette(&d).text
                    } else {
                        palette(&d).secondary
                    }
                },
                animate: (scale = SNAPPY, bg_color = SNAPPY, text_color = SNAPPY)
            ) [
                IgnoreHitTest,
            ]
        } on HoverChanged { enter.set(event.hovered); } on Pressed { press.set(true); } on Released { lift.set(false); } on PressCancelled { cancel.set(false); } on Tap { d.play_key(key); }
    }
}

fn has_selection(d: &EditorHandle) -> bool {
    d.pane() == Pane::Select || (d.pane() == Pane::Quick && !d.marks().is_empty())
}
fn marked(d: &EditorHandle, id: Id) -> bool {
    if has_selection(d) {
        d.marks().contains(&id)
    } else {
        d.selected() == id
    }
}
fn vacant(d: &EditorHandle, id: Id) -> bool {
    d.flight().is_some_and(|f| f.hides(id))
}
fn destination(d: &EditorHandle, id: Id) -> bool {
    d.flight().is_some_and(|f| f.target(id))
}
fn fill(d: &EditorHandle, id: Id, lit: bool) -> Color {
    let p = palette(d);
    if vacant(d, id) {
        return mix(p.canvas, p.line, 36);
    }
    let sound = current(d, id);
    let base = p.pad(sound, lit && sound.gain > 0);
    if destination(d, id) {
        mix(base, p.primary, 65)
    } else if has_selection(d) && marked(d, id) {
        mix(base, p.primary, 38)
    } else {
        base
    }
}
// An independent drag surface keeps pitch and volume gestures on the pad itself.
#[compose]
fn grip(d: model!(Editor), id: Id, phone: bool) -> Entity {
    // On narrow portrait pads leave the first line clear for accidentals.
    let size = if phone { 94 } else { 38 };
    let unit = if phone { 9 } else { 4 };
    let over = Signal::new(false);
    let hover = over.clone();
    let shade = over.clone();
    ui! {
        Stack (
            frame: size,
            top: @(width, id("reflow-studio").height as screen) { if screen >= crate::PORTRAIT_MIN && width < 180 { 35 } else { 3 } },
            left: @(width, height) { width },
            translate_x: -(size + 3),
            visible: @(width, height, id("reflow-studio").height as screen) {
                width >= 112 && height >= 68
                    && (screen < crate::PORTRAIT_MIN || width >= 180 || height >= 110)
            }
        ) [
            TouchAction::None,
        ] {
            Row (
                style: StylePreset::OVERLAY,
                align: AlignItems::Center,
                justify: JustifyContent::Center,
                gap: unit,
                visible: ${ !vacant(&d, id) },
                border_radius: size / 3,
                scale: ${ if over.get() { 1.09 } else { 1.0 } },
                bg_color: ${ if shade.get() { palette(&d).selected } else { Color::rgba(0, 0, 0, 0) } },
                animate: (scale = SNAPPY, bg_color = SNAPPY)
            ) [
                IgnoreHitTest,
            ] {
                walk ${ 0..2 } with col by col {
                    Column (gap: unit) [
                        IgnoreHitTest,
                    ] {
                        walk ${ 0..3 } with row by row {
                            View (
                                frame: unit,
                                border_radius: unit,
                                bg_color: ${ palette(&d).secondary }
                            ) [
                                IgnoreHitTest,
                            ]
                        }
                    }
                }
            }
        } on HoverChanged { hover.set(event.hovered); } on Tap { d.tap(id); } on DragStart { d.grab(id); } on DragMove(moving::callback(d.clone())) on DragEnd(dropped::callback(d.clone())) on DragCancel { d.cancel_drag(); }
    }
}

#[compose]
fn pad(d: model!(Editor), t: model!(Transport), id: Id) -> Entity {
    let weight = d.score().node(id).weight as i32;
    let voice = Voice::new(current(&d, id));
    let pulse = voice.pulse.clone();
    let glow = voice.lit.clone();
    // Mount twelve interactive keys only on the selected pad. Cached
    // branches would retain every dial, even on dense drum tracks.
    ui! {
        Stack (
            grow: weight,
            min_width: 46,
            min_height: ${ scaled(&d, 34) },
            bg_color: ${ fill(&d, id, glow.get()) },
            container: true,
            clip_children: true,
            border_radius: 14,
            animate: (bg_color = SNAPPY)
        ) [
            voice,
            Pad(id),
            TouchAction::None,
        ] {
            View (
                style: StylePreset::OVERLAY,
                visible: ${ !vacant(&d, id) },
                scale: ${ if d.pressed_pad() == id { 0.93 } else if d.hot_pad() == id { 1.045 } else { 1.0 } },
                animate: (scale = SNAPPY)
            ) [
                Print::new(d.clone(), t.clone(), id, pulse),
                IgnoreHitTest,
            ]
            if ${ !d.focus_mode() && !vacant(&d, id) && !current(&d, id).muted } {
                Text (
                    left: 10,
                    top: 6,
                    text: ${ label(&d, current(&d, id)) },
                    capacity: 10,
                    font_size: @(width, id("reflow-studio").height as screen) { pad_label_size(width, screen) },
                    visible: @(width, height) { width >= 56 && height >= 58 },
                    text_color: ${ palette(&d).text }
                ) [
                    IgnoreHitTest,
                ]
            }
            walk ${
                (!d.focus_mode() && !d.portrait() && d.selected() == id && !vacant(&d, id)
                    && matches!(d.pane(), Pane::Sound | Pane::Guide))
                    .then_some(id)
            } with focused by focused {
                Stack (
                    visible: @(width, height) { playable(width, height) },
                    left: @(width, height) { (width - width.min(height)) / 2 + Fixed::from_int(8) },
                    top: @(width, height) { (height - width.min(height)) / 2 + Fixed::from_int(8) },
                    width: @(width, height) { (width.min(height) - Fixed::from_int(50)).max(Fixed::ZERO) },
                    height: @(width, height) { (width.min(height) - Fixed::from_int(50)).max(Fixed::ZERO) }
                ) {
                    walk ${ 0..12u8 } with key by key {
                        pitch_key (d.clone(), key)
                    }
                }
            }
            walk ${
                (!d.focus_mode() && d.pane() == Pane::Sound && d.score().group(id).is_some())
                    .then_some(d.portrait())
            } with phone by phone {
                grip (d.clone(), id, phone)
            }
            if ${ d.pane() == Pane::Quick && !d.focus_mode() && !current(&d, id).muted } {
                Stack (
                    left: 7,
                    top: @(width, height) { height },
                    translate_y: -10,
                    height: 4,
                    width: @(width) { width - Fixed::from_int(14) }
                ) [
                    IgnoreHitTest,
                ] {
                    View (
                        left: 0,
                        top: 0,
                        height: 4,
                        border_radius: 2,
                        width: ${ Dimension::Percent(Fixed::from_int(i32::from(current(&d, id).gain))) },
                        bg_color: ${ palette(&d).primary }
                    ) [
                        IgnoreHitTest,
                    ]
                }
            }
            if ${ has_selection(&d) && marked(&d, id) && !vacant(&d, id) } {
                View (
                    left: @(width, height) { width },
                    translate_x: ${ if d.portrait() { -33 } else { -21 } },
                    top: 7,
                    width: ${ if d.portrait() { 24 } else { 13 } },
                    height: ${ if d.portrait() { 24 } else { 13 } },
                    border_radius: 14,
                    bg_color: ${ palette(&d).primary }
                ) [
                    IgnoreHitTest,
                ]
            }
            if ${ d.pane() == Pane::Write && d.selected() == id && !vacant(&d, id) } {
                View (
                    left: 8,
                    top: 4,
                    width: ${ if d.portrait() { 44 } else { 24 } },
                    height: ${ if d.portrait() { 6 } else { 3 } },
                    border_radius: 3,
                    bg_color: ${ palette(&d).primary }
                ) [
                    IgnoreHitTest,
                ]
            }
            View (
                style: StylePreset::OVERLAY,
                border_radius: 14,
                border_color: ${
                    if destination(&d, id) {
                        palette(&d).violet
                    } else if vacant(&d, id) {
                        palette(&d).line
                    } else if d.hot_pad() == id && d.flight().is_none() {
                        palette(&d).text
                    } else if marked(&d, id) {
                        palette(&d).primary
                    } else {
                        mix(palette(&d).canvas, palette(&d).voice(current(&d, id).instrument), 48)
                    }
                },
                border_width: ${
                    if destination(&d, id) {
                        if d.portrait() { 10 } else { 4 }
                    } else if marked(&d, id) {
                        if d.portrait() { 6 } else { 2 }
                    } else if d.portrait() {
                        2
                    } else {
                        1
                    }
                },
                animate: (border_color = SNAPPY)
            ) [
                IgnoreHitTest,
            ]
        } on HoverChanged { d.pad_over(id, event.hovered); } on Pressed { d.pad_down(id, true); } on PressCancelled { d.pad_down(id, false); } on Released { d.pad_down(id, false); } on Tap(pad_tapped::callback(d.clone())) on DragStart { d.drag_at(id, event.x.to_int(), event.y.to_int()); } on DragMove(moving::callback(d.clone())) on DragEnd(dropped::callback(d.clone())) on DragCancel { d.cancel_drag(); }
    }
}

fn children(d: &EditorHandle, t: &TransportHandle, id: Id) -> Vec<u64> {
    let score = d.score();
    let Some(n) = score.active().find(id) else {
        return Vec::new();
    };
    n.keys(if n.orbit() { t.lap() } else { 0 })
}

// The same recursive composition is used by a blank instrument, by every
// starter score and by imported scores. No separate coordinate model.
#[compose]
fn branch(d: model!(Editor), t: model!(Transport), key: u64) -> Entity {
    let id = (key >> 8) as Id;
    let weight = d.score().node(id).weight as i32;
    match key & 3 {
        0 => ui! {
            pad (d, t, id)
        },
        1 => ui! {
            Row (
                grow: weight,
                align: AlignItems::Stretch,
                min_width: ${
                    let s = d.score();
                    s.node(id).minimum(s.gap).0
                },
                min_height: ${
                    let s = d.score();
                    scaled(&d, s.node(id).minimum(s.gap).1)
                },
                column_gap: ${ d.score().gap as i32 }
            ) {
                walk ${ children(&d, &t, id) } with child by child {
                    branch (d.clone(), t.clone(), child)
                }
            }
        },
        _ => ui! {
            Column (
                grow: weight,
                align: AlignItems::Stretch,
                min_width: ${
                    let s = d.score();
                    s.node(id).minimum(s.gap).0
                },
                min_height: ${
                    let s = d.score();
                    scaled(&d, s.node(id).minimum(s.gap).1)
                },
                row_gap: ${ scaled(&d, d.score().gap as i32) }
            ) {
                walk ${ children(&d, &t, id) } with child by child {
                    branch (d.clone(), t.clone(), child)
                }
            }
        },
    }
}

#[compose]
pub fn board(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Stack (width: BOARD.0, height: ${ height(&d) }, clip_children: true) [
            Measure,
        ] {
            Row (style: StylePreset::OVERLAY, align: AlignItems::Stretch) {
                walk ${ core::iter::once(d.score().active().key()) } with key by key {
                    branch (d.clone(), t.clone(), key)
                }
            }
            if ${ d.box_armed() && d.pane() == Pane::Select } {
                Stack (
                    style: StylePreset::OVERLAY,
                    border_radius: 12,
                    border_width: 2,
                    border_color: ${ palette(&d).primary }
                ) [
                    TouchAction::None,
                ] on DragStart { d.begin_box(event.x.to_int(), event.y.to_int()); } on DragMove(moving::callback(d.clone())) on DragEnd(dropped::callback(d.clone())) on DragCancel { d.cancel_drag(); } on Tap { d.end_box(); }
            }
            View (
                left: ${ if t.direction().vertical() { 0 } else { t.cursor() } },
                top: ${ if t.direction().vertical() { t.cursor() } else { 0 } },
                width: ${ if t.direction().vertical() { Dimension::FULL } else { Dimension::px(2) } },
                height: ${ if t.direction().vertical() { Dimension::px(2) } else { Dimension::FULL } },
                bg_color: ${ palette(&d).text },
                visible: ${ t.running() }
            ) [
                IgnoreHitTest,
            ]
        }
    }
}

pub(crate) fn flights(d: &EditorHandle) -> Vec<u64> {
    d.flight().map_or_else(Vec::new, |f| f.keys())
}
fn tile(d: &EditorHandle, id: Id) -> crate::editor::lift::Tile {
    d.flight().map(|f| f.tile(id)).unwrap_or_default()
}
#[compose]
pub(crate) fn flying(d: model!(Editor), t: model!(Transport), key: u64) -> Entity {
    let back = key & 1 == 1;
    let id = (key >> 1) as Id;
    ui! {
        Stack (
            left: ${ tile(&d, id).x },
            top: ${ tile(&d, id).y },
            width: ${ tile(&d, id).w },
            height: ${ tile(&d, id).h },
            rotate: ${ if back { Fixed::ZERO } else { d.flight().map_or(Fixed::ZERO, |f| f.angle()) } }
        ) [
            IgnoreHitTest,
        ] {
            walk ${ 1..=5i32 } with layer by layer {
                View (
                    style: StylePreset::OVERLAY,
                    border_radius: 18,
                    translate_y: ${ layer * if d.portrait() { 7 } else { 3 } },
                    scale: ${ 1. + 0.018 * layer as f32 },
                    bg_color: Color::rgba(3, 6, 25, 20)
                ) [
                    IgnoreHitTest,
                ]
            }
            Stack (
                style: StylePreset::OVERLAY,
                border_radius: 15,
                clip_children: true,
                container: true,
                bg_color: ${
                    let p = palette(&d);
                    mix(p.surface, p.voice(current(&d, id).instrument), if back { 22 } else { 44 })
                },
                border_color: ${ if back { palette(&d).line } else { palette(&d).primary } },
                border_width: ${ if d.portrait() { 5 } else { 2 } }
            ) [
                IgnoreHitTest,
            ] {
                View (style: StylePreset::OVERLAY) [
                    Print::new(d.clone(), t.clone(), id, Signal::new(None)),
                    IgnoreHitTest,
                ]
                Text (
                    left: 10,
                    top: 7,
                    text: ${ label(&d, current(&d, id)) },
                    capacity: 10,
                    visible: @(width, height) { width >= 82 && height >= 60 },
                    font_size: @(width, id("reflow-studio").height as screen) { pad_label_size(width, screen) },
                    text_color: ${ palette(&d).text }
                ) [
                    IgnoreHitTest,
                ]
            }
        }
    }
}
