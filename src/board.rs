use crate::score::BOARD;
use crate::theme::palette;

use crate::{editor::EditorHandle, music::TransportHandle};
use crate::{
    editor::{Editor, Pad, Pane, dropped, moving},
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

fn label(d: &EditorHandle, s: Sound) -> String {
    match s.instrument {
        Instrument::Kick => "K".into(),
        Instrument::Hat => "H".into(),
        Instrument::Snare => "S".into(),
        _ => d.score().chord().note_name(s.pitch),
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
        Stack(frame:34,
            left:Dimension::Percent(key_position(key).x),
            top:Dimension::Percent(key_position(key).y))
            on HoverChanged {enter.set(event.hovered);}
            on Pressed {press.set(true);}
            on Released {lift.set(false);}
            on PressCancelled {cancel.set(false);}
            on Tap {d.play_key(key);}
        {
            Text(style:StylePreset::OVERLAY,text:${let c=reference(&d);c.name(c.root+key)},capacity:6,font_size:14,border_radius:17,
                paragraph:ParagraphStyle::label(),
                scale:${if down.get(){0.88}else if over.get(){1.12}else{1.0}},
                bg_color:${if key==reference(&d).interval(note(&d).pitch){palette(&d).primary}else if fill.get()||reference(&d).chord_tone(key){palette(&d).selected}else{palette(&d).control}},
                text_color:${if key==reference(&d).interval(note(&d).pitch){palette(&d).canvas}else if ink.get()||reference(&d).chord_tone(key){palette(&d).primary}else if reference(&d).quality.scale().contains(&key){palette(&d).text}else{palette(&d).secondary}},
                animate:(scale=SNAPPY,bg_color=SNAPPY,text_color=SNAPPY)
            )[IgnoreHitTest]
        }
    }
}

#[compose]
fn pad(d: model!(Editor), t: model!(Transport), id: Id) -> Entity {
    let weight = d.score().node(id).weight as i32;
    let voice = Voice::new(current(&d, id));
    let pulse = voice.pulse.clone();
    let glow = voice.lit.clone();
    ui! {
        Stack (
            grow: weight, min_width:46,min_height:${scaled(&d,34)},
            bg_color: ${ palette(&d).pad(current(&d,id),glow.get()) },
            container:true, clip_children:true, border_radius:14,
            animate:(bg_color = SNAPPY)
        ) [voice,Pad(id), TouchAction::None]
          on HoverChanged {d.pad_over(id,event.hovered);}
          on Pressed {d.pad_down(id,true);}
          on PressCancelled {d.pad_down(id,false);}
          on Released {d.pad_down(id,false);}
          on Tap {d.tap(id);}
          on DragStart {d.drag(id);}
          on DragMove(moving::callback(d.clone()))
          on DragEnd(dropped::callback(d.clone()))
          on DragCancel {d.cancel_drag();}
        {
            View(style:StylePreset::OVERLAY,
                scale:${if d.pressed_pad()==id{0.93}else if d.hot_pad()==id{1.045}else{1.0}},
                animate:(scale=SNAPPY)) [
                Print::new(d.clone(),t.clone(),id,pulse), IgnoreHitTest
            ]
            if ${!d.focus_mode() && !current(&d,id).muted} {
                Text(left:10,top:6,text:${label(&d,current(&d,id))},capacity:10,
                    font_size:${if d.portrait(){31}else{16}},
                    visible:@(width,height){width>=106 && height>=68},
                    text_color:${palette(&d).text})[IgnoreHitTest]
            }
            // Mount twelve interactive keys only on the selected pad. Cached
            // branches would retain every dial, even on dense drum tracks.
            walk ${(!d.focus_mode() && !d.portrait() && d.selected()==id &&
                matches!(d.pane(),Pane::Sound|Pane::Guide)).then_some(id)} with focused by focused {
                Stack(visible:@(width,height){playable(width,height)},
                    left:@(width,height){(width-width.min(height))/2+Fixed::from_int(8)},
                    top:@(width,height){(height-width.min(height))/2+Fixed::from_int(8)},
                    width:@(width,height){(width.min(height)-Fixed::from_int(50)).max(Fixed::ZERO)},
                    height:@(width,height){(width.min(height)-Fixed::from_int(50)).max(Fixed::ZERO)}
                ){
                    walk ${0..12u8} with key by key {
                        pitch_key(d.clone(),key)
                    }
                }
            }
            View(style:StylePreset::OVERLAY,border_radius:14,
                border_color:${if d.hover()==id || d.hot_pad()==id {palette(&d).text} else if d.selected()==id {palette(&d).primary}
                    else {mix(palette(&d).canvas,palette(&d).voice(current(&d,id).instrument),48)}},
                border_width:${if d.hover()==id || d.selected()==id{if d.portrait(){6}else{2}}else if d.portrait(){2}else{1}},
                animate:(border_color=SNAPPY))[IgnoreHitTest]
        }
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
                    scaled(&d,s.node(id).minimum(s.gap).1)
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
                    scaled(&d,s.node(id).minimum(s.gap).1)
                },
                row_gap: ${ scaled(&d,d.score().gap as i32) }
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
        Stack (width: BOARD.0, height:${height(&d)}, clip_children: true) [
            Measure,
        ] {
            Row (style: StylePreset::OVERLAY, align: AlignItems::Stretch) {
                walk ${ core::iter::once(d.score().active().key()) } with key by key {
                    branch (d.clone(), t.clone(), key)
                }
            }
            View (
                left: ${ if t.direction().vertical() { 0 } else { t.cursor() } },
                top: ${ if t.direction().vertical() { t.cursor() } else { 0 } },
                width: ${ if t.direction().vertical() { Dimension::FULL } else { Dimension::px(2) } },
                height: ${ if t.direction().vertical() { Dimension::px(2) } else { Dimension::FULL } },
                bg_color: ${palette(&d).text},
                visible: ${ t.running() }
            ) [
                IgnoreHitTest,
            ]
        }
    }
}
