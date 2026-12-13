use crate::theme::palette;
use crate::words::{name, tr};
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

fn label(s: Sound) -> String {
    if s.muted {
        return "-".into();
    }
    match s.instrument {
        Instrument::Kick => "K".into(),
        Instrument::Hat => "H".into(),
        Instrument::Snare => "S".into(),
        _ => pitch(s.pitch),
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
            grow: weight, min_width:46,min_height:34,
            bg_color: ${ palette(&d).pad(current(&d,id),glow.get()) },
            container:true, clip_children:true, border_radius:14,
            animate:(bg_color = SNAPPY)
        ) [voice,Pad(id), TouchAction::None]
          on Tap {d.tap(id);}
          on DragStart {d.drag(id);}
          on DragMove(moving::callback(d.clone()))
          on DragEnd(dropped::callback(d.clone()))
          on DragCancel {d.cancel_drag();}
        {
            View(style:StylePreset::OVERLAY) [
                Print::new(d.clone(),t.clone(),id,pulse), IgnoreHitTest
            ]
            if ${d.portrait()} {
                Text(left:10,top:5,text:${label(current(&d,id))},font_size:31,capacity:12,
                    visible:@(width,height){width>=148 && height>=54},
                    text_color:${palette(&d).text})[IgnoreHitTest]
            } else {
            Row(left:0, top:0, width:Dimension::FULL, height:@height {height.min(Fixed::from_int(46))},
                padding: (12,0), gap:8,align:AlignItems::Center) [IgnoreHitTest] {
                Text(text:${label(current(&d,id))},capacity:8,
                    font_size:@width {if width<135 {14}else{18}},
                    text_color:${if current(&d,id).muted{palette(&d).secondary}else{palette(&d).text}})
                Text(text:${name(&d,current(&d,id).instrument)},capacity:16,font_size:14,
                    visible:@(width,height) {width>=196 && height>=108},
                    text_color:${palette(&d).voice(current(&d,id).instrument)})
                Spacer()
                if ${current(&d,id).muted} {
                    Text(text:${tr(&d,"已静音")},capacity:12,visible:@(width,height){width>=184 && height<108},font_size:13,text_color:${palette(&d).secondary})
                }
                Text(text:${let s=current(&d,id); if s.muted {tr(&d,"已静音").into()} else {format!("{}%",s.gain)}},
                    capacity:12,visible:@(width,height) {width>=122 && height>=108},font_size:14,text_color:${palette(&d).secondary})
            }
            }
            if ${!d.portrait() && d.selected()==id && matches!(d.pane(),Pane::Sound|Pane::Guide)} {
                Stack(visible:@(width,height){playable(width,height)},
                    left:@(width,height){(width-width.min(height))/2+Fixed::from_int(8)},
                    top:@(width,height){(height-width.min(height))/2+Fixed::from_int(8)},
                    width:@(width,height){(width.min(height)-Fixed::from_int(50)).max(Fixed::ZERO)},
                    height:@(width,height){(width.min(height)-Fixed::from_int(50)).max(Fixed::ZERO)}
                ){
                    walk ${0..12u8} with key by key {
                        Text(text:KEYS[key as usize],font_size:14,frame:34,border_radius:17,
                            paragraph:ParagraphStyle::label(),
                            left:Dimension::Percent(key_position(key).x),
                            top:Dimension::Percent(key_position(key).y),
                            bg_color:${if key==marker(note(&d).pitch){palette(&d).primary}else{palette(&d).control}},
                            text_color:${if key==marker(note(&d).pitch){palette(&d).canvas}else if KEYS[key as usize].len()==1{palette(&d).text}else{palette(&d).secondary}},
                            animate:(bg_color=SNAPPY,text_color=SNAPPY)
                        ) on Tap { d.play_key(key); }
                    }
                }
            }
            View(style:StylePreset::OVERLAY,border_radius:14,
                border_color:${if d.hover()==id {palette(&d).text} else if d.selected()==id {palette(&d).primary}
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
                    s.node(id).minimum(s.gap).1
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
                    s.node(id).minimum(s.gap).1
                },
                row_gap: ${ d.score().gap as i32 }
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
        Stack (frame: (crate::score::BOARD.0, crate::score::BOARD.1), clip_children: true) [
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
