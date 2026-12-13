#[path = "phone.rs"]
mod phone;
use crate::board::board;
use crate::editor::{Action, Editor, EditorHandle, HINT, Pane};
use crate::music::{Direction, Instrument, Transport};
use crate::print::*;
use crate::score::{BOARD, Edit};
use crate::theme::palette;
use crate::{
    score::songs::{FIRST, STYLES, TITLES},
    words::{name, pair, tr},
};
use Action::{Bundle, Edit as op, Export, Open, Redo, Save, Undo};
use Dial::{Gap, Pitch, Tempo, Weight};
use Pane::{Files, Guide, Layout, Library, Sound};
use mirui::prelude::*;
use mirui::ui::icons::{ICON_PLAY, ICON_STOP};
use mirui::ui::widgets::icon::Icon;
use mirui::ui::{
    IgnoreHitTest,
    widgets::{ParagraphStyle, Slider, Text},
};
use phone::{phone_header, phone_panel};

const TOOL: StylePreset = style! {
    height: 42, border_radius: 10, font_size: 16,
    animate: (bg_color = SNAPPY, text_color = SNAPPY)
};
fn active(d: &EditorHandle, a: Action) -> bool {
    match a {
        Action::Edit(Edit::Preset(i)) => d.preset() == Some(i),
        Action::Edit(Edit::Mute) => note(d).muted,
        Action::Edit(Edit::Orbit) => d.score().group(d.selected()).is_some_and(|n| n.orbit()),
        _ => false,
    }
}
fn available(d: &EditorHandle, a: Action) -> bool {
    match a {
        Undo => d.can_undo(),
        op(Edit::RemoveBar) => d.score().count() > 1,
        op(Edit::CopyBar) => d.score().count() < crate::score::MAX_BARS,
        Redo => d.can_redo(),
        Action::Edit(Edit::Turn | Edit::Orbit | Edit::Delete) => {
            d.score().group(d.selected()).is_some()
        }
        _ => true,
    }
}
#[compose]
fn tool(d: model!(Editor), label: &'static str, a: Action, w: i32) -> Entity {
    ui! {
        Text (
            style: TOOL,
            width: w,
            paragraph: ParagraphStyle::label(),
            text: ${tr(&d,if a==op(Edit::Mute) && active(&d,a){"取消静音"}else{label})},
            capacity: 24,
            bg_color: ${
                if active(&d, a) {
                    palette(&d).violet
                } else {
                    palette(&d).control
                }
            },
            text_color: ${
                if !available(&d, a) {
                    palette(&d).disabled
                } else if active(&d, a) {
                    palette(&d).canvas
                } else if matches!(a,op(Edit::Delete|Edit::RemoveBar)) {
                    palette(&d).coral
                } else {
                    palette(&d).text
                }
            }
        ) on Tap {
            if available(&d, a) {
                d.action(a);
            }
        }
    }
}
#[compose]
fn tab(d: model!(Editor), p: Pane, label: &'static str) -> Entity {
    ui! {
        Text (
            style: TOOL,
            width: 86,
            paragraph: ParagraphStyle::label(),
            text: ${tr(&d,label)},capacity:18,
            bg_color: ${
                if d.pane() == p {
                    palette(&d).selected
                } else if p == Library {
                    palette(&d).control
                } else {
                    palette(&d).surface
                }
            },
            text_color: ${ if d.pane() == p { palette(&d).primary } else if p == Library { palette(&d).text } else { palette(&d).secondary } }
        ) on Tap { d.show(p); }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dial {
    Pitch,
    Weight,
    Gap,
    Tempo,
}
impl Dial {
    fn change(self, by: i8) -> Edit {
        match self {
            Pitch => Edit::Pitch(by),
            Weight => Edit::Weight(by),
            Gap => Edit::Gap(by),
            Tempo => Edit::Tempo(i16::from(by)),
        }
    }
    fn read(self, d: &EditorHandle) -> String {
        match self {
            Pitch => pitch(note(d).pitch),
            Weight => format!("{}x", d.score().node(d.selected()).weight),
            Gap => format!("{} px", d.score().gap),
            Tempo => format!("{} BPM", d.score().bpm),
        }
    }
}
#[compose]
fn adjust(d: model!(Editor), dial: Dial, by: i8) -> Entity {
    let symbol = if by < 0 { "-" } else { "+" };
    ui! {
        Text (
            text: symbol,
            frame: (41, 42),
            border_radius: 10,
            font_size: 21,
            bg_color: ${palette(&d).control},
            text_color: ${palette(&d).text},
            paragraph: ParagraphStyle::label()
        ) on Tap { d.tweak(dial.change(by)); }
    }
}
#[compose]
fn dial(d: model!(Editor), kind: Dial, w: i32) -> Entity {
    ui! {
        Row (frame: (w, 42), align: AlignItems::Center, bg_color: ${palette(&d).surface}, border_radius: 11) {
            adjust (d.clone(), kind, -1)
            Text (
                text: ${ kind.read(&d) },
                capacity: 16,
                font_size: 17,
                grow: 1,
                height: 42,
                text_color: ${palette(&d).text},
                paragraph: ParagraphStyle::label()
            )
            adjust (d.clone(), kind, 1)
        }
    }
}

#[compose]
fn header(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 56, gap: 8, align: AlignItems::Center) {
            Row (gap: 4, align: AlignItems::Center) {
                View (frame: (6, 17), border_radius: 3, bg_color: ${palette(&d).primary})
                View (frame: (6, 35), border_radius: 3, bg_color: ${palette(&d).primary})
                View (frame: (6, 25), border_radius: 3, bg_color: ${palette(&d).blue})
                View (frame: (6, 42), border_radius: 3, bg_color: ${palette(&d).violet})
                View (frame: (6, 19), border_radius: 3, bg_color: ${palette(&d).pink})
            }
            View (width: 4)
            Text ("Reflow", font_size: 36, text_color: ${palette(&d).text})
            View (width: 12)
            tool (d.clone(), "+  新建", op(Edit::Preset(6)), 96)
            tab (d.clone(), Library, "示例")
            Spacer ()
            Text(style: TOOL, width:74, text:${tr(&d,if d.light(){"暗色"}else{"亮色"})}, capacity:12,
                paragraph:ParagraphStyle::label(),text_color:${palette(&d).text},bg_color:${palette(&d).surface},
                border_width:1,border_color:${palette(&d).line}) on Tap {d.light_mode(!d.light());}
            Text(style: TOOL, width:64, text:${if d.english(){"中文"}else{"EN"}}, capacity:10,
                paragraph:ParagraphStyle::label(),text_color:${palette(&d).primary},bg_color:${palette(&d).surface},
                border_width:1,border_color:${palette(&d).line}) on Tap {d.language(!d.english());}
            View(width:6)
            tool (d.clone(), "撤销", Undo, 76)
            tool (d.clone(), "重做", Redo, 76)
            View (width: 6)
            tool (d.clone(), "打开", Open, 76)
            tool (d.clone(), "保存", Save, 76)
            View (width: 12)
            Row (
                frame: (146, 50),
                align: AlignItems::Center,
                justify: JustifyContent::Center,
                gap: 10,
                border_radius: 15,
                bg_color: ${ if t.running() { palette(&d).text } else { palette(&d).primary } },
                animate: (bg_color = SNAPPY)
            ) {
                Stack (frame: 18) [
                    IgnoreHitTest,
                ] {
                    walk ${core::iter::once(d.light())} with light by light {
                    if ${ t.running() } {
                        Icon (path: ICON_STOP, color: crate::theme::colors(light).canvas, size: 18)
                    } else {
                        Icon (path: ICON_PLAY, color: crate::theme::colors(light).canvas, size: 18)
                    }
                    }
                }
                Text (
                    text: ${tr(&d,if t.running() { "停止" } else { "播放" })},capacity:12,
                    font_size: 19,
                    text_color: ${palette(&d).canvas}
                ) [
                    IgnoreHitTest,
                ]
            } on Tap {
                if t.running() {
                    t.stop();
                } else {
                    t.start();
                };
            }
        }
    }
}
fn beat(direction: Direction, cursor: i32, count: u8) -> u8 {
    let span = if direction.vertical() {
        BOARD.1
    } else {
        BOARD.0
    };
    let pos = if direction.reverse() {
        span - 1 - cursor
    } else {
        cursor
    };
    (pos * i32::from(count) / span) as u8
}
fn direction_label(d: &EditorHandle) -> &'static str {
    tr(
        d,
        match d.score().direction {
            Direction::Right => "向右扫描",
            Direction::Left => "向左扫描",
            Direction::Up => "向上扫描",
            Direction::Down => "向下扫描",
        },
    )
}
#[compose]
fn strip(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 42, gap: 12, align: AlignItems::Center) {
            dial (d.clone(), Tempo, 192)
            Text (
                style: TOOL,
                width: 86,
                bg_color: ${palette(&d).control},
                text_color: ${palette(&d).text},
                text: ${ {let n=d.score().beats; if d.english(){format!("{n} beat{}",if n==1{""}else{"s"})}else{format!("{n} 拍")}} },
                capacity: 10,
                paragraph: ParagraphStyle::label()
            ) on Tap { d.action(op(Edit::Beats)); }
            View (width: 12)
            Text(text:${if let Some(i)=d.score().track{pair(&d,TITLES[i]).to_string()}
                else{format!("{}  {:02}",tr(&d,"小节"),d.score().page+1)}},
                capacity:32,font_size:16,text_color:${palette(&d).text})
            if ${d.score().count()>1}{
                Row(grow:1,height:40,gap:5,align:AlignItems::Center){
                    walk ${0..d.score().count()} with i by i {
                        Text(text:format!("{:02}",i+1),font_size:14,height:36,grow:1,
                            paragraph:ParagraphStyle::label(),border_radius:9,
                            text_color:${if d.score().page==i{palette(&d).canvas}else{palette(&d).secondary}},
                            bg_color:${if d.score().page==i{palette(&d).primary}else{palette(&d).surface}},
                            animate:(bg_color=SNAPPY)
                        ) on Tap {d.select_bar(i);}
                    }
                }
            }else{
            Row (grow: 1, height: 26, gap: 8, align: AlignItems::Center) {
                walk ${ 0..d.score().beats } with i by i {
                    View (
                        grow: 1,
                        height: 5,
                        border_radius: 3,
                        bg_color: ${
                            if t.running() && beat(t.direction(), t.cursor(), d.score().beats) == i {
                                palette(&d).primary
                            } else {
                                palette(&d).line
                            }
                        },
                        animate: (bg_color = SNAPPY)
                    )
                }
            }
            }
            Text (style:TOOL, width:44, text:"+", font_size:24, paragraph:ParagraphStyle::label(),
                text_color:${if d.score().count()<crate::score::MAX_BARS{palette(&d).primary}else{palette(&d).disabled}},
                bg_color:${palette(&d).surface}
            ) on Tap { d.action(op(Edit::CopyBar)); }
            Text (
                style: TOOL,
                width: 132,
                bg_color: ${palette(&d).control},
                text_color: ${palette(&d).text},
                text: ${
                    direction_label(&d)
                },
                capacity: 16,
                paragraph: ParagraphStyle::label()
            ) on Tap { d.action(op(Edit::Rotate)); }
        }
    }
}

#[compose]
fn sound_controls(d: model!(Editor)) -> Entity {
    ui! {
        Row (height: 70, gap: 30, align: AlignItems::Center) {
            Column (width: 168, gap: 8) {
                Row (height: 20, width: 168, align: AlignItems::Center) {
                    Text (text: ${tr(&d,"音高")},capacity:64, font_size: 15, text_color: ${palette(&d).secondary})
                    Spacer ()
                    Text (
                        text: ${ format!("{:.1} Hz", note(& d).frequency()) },
                        capacity: 18,
                        font_size: 15,
                        text_color: ${palette(&d).primary}
                    )
                }
                dial (d.clone(), Pitch, 168)
            }
            Column (width: 184, gap: 8) {
                Row (height: 20, width: 184, align: AlignItems::Center) {
                    Text (text: ${tr(&d,"音量")},capacity:64, font_size: 15, text_color: ${palette(&d).secondary})
                    Spacer ()
                    Text (
                        text: ${ format!("{}%", note(& d).gain) },
                        capacity: 8,
                        font_size: 15,
                        text_color: ${palette(&d).primary}
                    )
                }
                Row (height: 42, align: AlignItems::Center) {
                    Slider (
                        frame: (184, 18),
                        min: Fixed::ZERO,
                        max: Fixed::from_int(100),
                        value: ${ Fixed::from_int(note(&d).gain as i32) },
                        track_color: ${palette(&d).line},
                        fill_color: ${palette(&d).primary},
                        thumb_color: ${palette(&d).text}
                    ) on DragStarted { d.drag(d.selected()); } on ValueChanged { d.gain(event.new.to_int() as u8); } on DragEnded { d.release(0); } on DragCancelled { d.cancel_drag(); }
                }
            }
            Column (grow: 1, gap: 8, align: AlignItems::Stretch) {
                Text (text: ${tr(&d,"音色")},capacity:64, font_size: 15, text_color: ${palette(&d).secondary}, height: 20)
                Row (height: 42, gap: 6) {
                    walk ${ 0..Instrument::ALL.len() } with i by i {
                        Text (
                            style: TOOL,
                            grow: 1,
                            text: ${name(&d,Instrument::ALL[i])},font_size:15,capacity:16,
                            paragraph: ParagraphStyle::label(),
                            text_color: ${
                                if note(&d).instrument == Instrument::ALL[i] {
                                    palette(&d).canvas
                                } else {
                                    palette(&d).voice(Instrument::ALL[i])
                                }
                            },
                            bg_color: ${
                                if note(&d).instrument == Instrument::ALL[i] {
                                    palette(&d).voice(Instrument::ALL[i])
                                } else {
                                    palette(&d).control
                                }
                            }
                        ) on Tap { d.tweak(Edit::Instrument(i as i8 - d.selected_sound().instrument as i8)); }
                    }
                }
            }
        }
    }
}
#[compose]
fn layout_controls(d: model!(Editor)) -> Entity {
    ui! {
        Row (height: 70, gap: 10, align: AlignItems::Center) {
            Text (text: ${tr(&d,"大小")},capacity:64, font_size: 16, text_color: ${palette(&d).secondary})
            dial (d.clone(), Weight, 158)
            Text (text: ${tr(&d,"间距")},capacity:64, font_size: 16, text_color: ${palette(&d).secondary})
            dial (d.clone(), Gap, 170)
            Spacer ()
            tool(d.clone(),"复制小节",op(Edit::CopyBar),101)
            tool(d.clone(),"删小节",op(Edit::RemoveBar),100)
            tool (d.clone(), "行列互换", op(Edit::Turn), 107)
            tool (d.clone(), "每轮换位", op(Edit::Orbit), 97)
            tool (d.clone(), "删除", op(Edit::Delete), 78)
        }
    }
}
#[compose]
fn guide(d: model!(Editor)) -> Entity {
    ui! {
        Row (height: 70, align: AlignItems::Center, justify: JustifyContent::SpaceBetween) {
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}", tr(&d,"音名"),pitch(note(&d).pitch)) },
                    capacity: 24,
                    text_color: ${palette(&d).primary},
                    font_size: 17
                )
                Text (text: ${tr(&d,"正上方是 C，顺时针一格升半音")},capacity:64,
                    text_color: ${palette(&d).secondary},
                    font_size: 15
                )
            }
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}", tr(&d,"花瓣"),lobes(note(&d).pitch)) },
                    capacity: 28,
                    text_color: ${palette(&d).violet},
                    font_size: 17
                )
                Text (text: ${tr(&d,"升一个八度，多一瓣")},capacity:64, text_color: ${palette(&d).secondary}, font_size: 15)
            }
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}%", tr(&d,"音量"),note(&d).gain) },
                    capacity: 24,
                    text_color: ${palette(&d).primary},
                    font_size: 17
                )
                Text (text: ${tr(&d,"音量越大，花瓣张得越开")},capacity:64, text_color: ${palette(&d).secondary}, font_size: 15)
            }
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}",tr(&d,"轮廓"),name(&d,note(&d).instrument)) },
                    capacity: 24,
                    text_color: ${palette(&d).pink},
                    font_size: 17
                )
                Text (text: ${tr(&d,"音色决定线形，光随余音消退")},capacity:64, text_color: ${palette(&d).secondary}, font_size: 15)
            }
        }
    }
}
#[compose]
fn library(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row(height:70,align:AlignItems::Center,gap:12){
            walk ${0..TITLES.len()} with i by i{
                Row(grow:1,height:67,padding:(18,0),gap:15,border_radius:13,align:AlignItems::Center,
                    bg_color:${palette(&d).control},border_width:1,
                    border_color:${if d.score().track==Some(i){palette(&d).primary}else{palette(&d).line}}
                ){
                    walk ${core::iter::once(d.light())} with light by light {
                        Icon(path:ICON_PLAY,color:crate::theme::colors(light).voice([Instrument::Bell,Instrument::Pluck,Instrument::Drive,Instrument::Reed][i]),size:19)[IgnoreHitTest]
                    }
                    Column(gap:3)[IgnoreHitTest]{
                        Text(text:${pair(&d,TITLES[i])},capacity:32,font_size:18,text_color:${palette(&d).text})
                        Text(text:${format!("{}    /    {} BPM",pair(&d,STYLES[i]),[102,94,136,108][i])},
                            capacity:44,font_size:14,text_color:${palette(&d).secondary})
                    }
                } on Tap { d.action(op(Edit::Preset(FIRST+i))); t.start(); }
            }
        }
    }
}
#[compose]
fn split(d: model!(Editor), together: bool) -> Entity {
    ui! {
        Row (height:42, width:137, border_radius:10, gap:9, align:AlignItems::Center,
             justify:JustifyContent::Center,
             bg_color:${if together {mix(palette(&d).surface,palette(&d).violet,31)} else {palette(&d).selected}}) {
            if ${ d.score().direction.vertical() != together } {
                Column(gap:3)[IgnoreHitTest] {
                    View(frame:(17,7),border_radius:2,bg_color:${if together{palette(&d).violet}else{palette(&d).primary}})
                    View(frame:(17,7),border_radius:2,bg_color:${if together{palette(&d).violet}else{palette(&d).primary}})
                }
            } else {
                Row(gap:3)[IgnoreHitTest] {
                    View(frame:(7,17),border_radius:2,bg_color:${if together{palette(&d).violet}else{palette(&d).primary}})
                    View(frame:(7,17),border_radius:2,bg_color:${if together{palette(&d).violet}else{palette(&d).primary}})
                }
            }
            Text(text:${tr(&d,if together{"叠成和弦"}else{"拆成旋律"})},capacity:24,font_size:16,
                text_color:${if together{palette(&d).violet}else{palette(&d).primary}})[IgnoreHitTest]
        } on Tap { d.split_notes(together); }
    }
}

#[compose]
fn file_card(
    d: model!(Editor),
    title: &'static str,
    detail: &'static str,
    action: Action,
) -> Entity {
    ui! {
        Column(grow:1,height:68,border_radius:12,padding:(17,10),gap:4,
            bg_color:${palette(&d).control}) {
            Text(text:${tr(&d,title)},font_size:17,capacity:40,text_color:${palette(&d).primary})[IgnoreHitTest]
            Text(text:${tr(&d,detail)},font_size:14,capacity:84,text_color:${palette(&d).secondary})[IgnoreHitTest]
        } on Tap { d.action(action); }
    }
}
#[compose]
fn files(d: model!(Editor)) -> Entity {
    ui! {
        Row(height:70,gap:12,align:AlignItems::Center) {
            file_card(d.clone(),"乐谱  .json","整首作品，可在排练里重新打开",Save)
            file_card(d.clone(),"Rust  .rs","当前小节，嵌入 Mirui 应用",Export)
            if ${ cfg!(feature="compiler") } {
                file_card(d.clone(),"MirVM  .mirx","当前小节，供 Reflow 宿主动态加载",Bundle)
            }
        }
    }
}

#[compose]
fn inspector(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Column (
            height: 152,
            gap: 12,
            padding: (18, 14),
            bg_color: ${palette(&d).surface},
            border_radius: 18,
            align: AlignItems::Stretch
        ) {
            Row (height: 42, align: AlignItems::Center, gap: 8) {
                tab (d.clone(), Sound, "声音")
                tab (d.clone(), Layout, "布局")
                tab (d.clone(), Guide, "读图")
                tab (d.clone(), Files, "导出")
                Spacer ()
                if ${matches!(d.pane(), Pane::Library | Pane::Files)} {
                    Text(text:${tr(&d,if d.pane()==Pane::Library {"点曲名试听，点音块开始编辑"} else {"保存整首或导出当前小节"})},font_size:16,capacity:80,text_color:${palette(&d).secondary})
                } else {
                    Text(text:${format!("{}    {}",name(&d,note(&d).instrument),pitch(note(&d).pitch))},font_size:16,
                         capacity:42,text_color:${palette(&d).voice(note(&d).instrument)})
                    View(width:10)
                    tool (d.clone(), "静音", op(Edit::Mute), 100)
                    split(d.clone(),false)
                    split(d.clone(),true)
                }
            }
            match ${ d.pane() } {
                Pane :: Sound => {
                    sound_controls (d.clone())
                }
                Pane :: Layout => {
                    layout_controls (d.clone())
                }
                Pane :: Guide => {
                    guide (d.clone())
                }
                Pane :: Files => {
                    files(d.clone())
                }
                Pane :: Library => {
                    library (d.clone(),t.clone())
                }
            }
        }
    }
}
fn hint(d: &EditorHandle) -> &'static str {
    if d.message() != HINT {
        return d.message();
    }
    if let Some(t) = d.tuning() {
        use crate::editor::Axis;
        match t.axis {
            Axis::Pitch => return "上滑升高，下滑降低     /     亮点走一圈就是一个八度",
            Axis::Gain => return "向右更响，向左更轻     /     音量降到零时，花瓣收成圆环",
            Axis::Swap => return "拖到另一个音块上松手，交换它们的声音",
            Axis::Free => {}
        }
    }
    match d.pane() {
        Library => "从零开始，点新建     /     试听示例后，撤销可恢复原作",
        Files => "乐谱保存全部小节     /     代码和模块保留当前排列",
        Layout => "把一个音块拖到另一个上交换声音     /     每轮换位会让本组音块依次移动",
        Guide => "小音块的亮点表示音名     /     试着上下拖动，看亮点怎么走",

        Sound if d.score().active().sound().is_some() => {
            "点音名换音     /     拆成旋律让两音先后响，叠成和弦让两音一起响"
        }
        Sound => HINT,
    }
}
#[compose]
pub fn studio(d: model!(Editor), t: model!(Transport)) {
    ui! {
        Column (bg_color: ${palette(&d).canvas}, padding: (40, 24), gap: 22, align: AlignItems::Stretch) {
            if ${d.portrait()} {
                phone_header(d.clone(),t.clone())
            } else {
                header (d.clone(), t.clone())
                strip (d.clone(), t.clone())
            }
            board (d.clone(), t.clone())
            if ${d.portrait()} {
                phone_panel(d.clone(),t.clone())
            } else {
            inspector (d.clone(),t.clone())
            Row (height: 26, align: AlignItems::Center, gap: 10) {
                View (frame: 7, border_radius: 4, bg_color: ${palette(&d).primary})
                Text (text: ${ tr(&d,hint(&d)) }, capacity: 180, text_color: ${palette(&d).secondary}, font_size: 15)
                Spacer ()
                Text (text: ${tr(&d,"空格  播放或停止")},capacity:48, height:26, text_color:${palette(&d).secondary},font_size:14)
            }
            }
        }
    };
}
