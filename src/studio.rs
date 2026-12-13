use crate::board::board;
use crate::editor::{Action, Editor, EditorHandle, HINT, Pane};
use crate::music::{Direction, Instrument, Transport};
use crate::print::*;
use crate::score::{BOARD, Edit};
use crate::{
    score::songs::{FIRST, STYLES, TITLES},
    words::{name, pair, tr},
};
use Action::{Edit as op, Export, Open, Redo, Save, Undo};
use Dial::{Gap, Pitch, Tempo, Weight};
use Pane::{Guide, Layout, Library, Sound};
use mirui::prelude::*;
use mirui::ui::icons::{ICON_PLAY, ICON_STOP};
use mirui::ui::widgets::icon::Icon;
use mirui::ui::{
    IgnoreHitTest,
    widgets::{ParagraphStyle, Slider, Text},
};

const DARK: Color = Color::rgb(16, 21, 34);
const EDGE: Color = Color::rgb(41, 52, 75);
const TOOL: StylePreset = style! {
    height: 42, border_radius: 11, font_size: 16,
    animate: (bg_color = SNAPPY, text_color = SNAPPY)
};
fn active(d: &EditorHandle, a: Action) -> bool {
    match a {
        Action::Edit(Edit::Preset(i)) => i == 6 || d.preset() == Some(i),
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
                    if a == op(Edit::Preset(6)) { WHITE } else { LILAC }
                } else {
                    PANEL
                }
            },
            text_color: ${
                if !available(&d, a) {
                    Color::rgb(103, 117, 147)
                } else if active(&d, a) {
                    INK
                } else if matches!(a,op(Edit::Delete|Edit::RemoveBar)) {
                    CORAL
                } else {
                    WHITE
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
                    Color::rgb(30, 55, 78)
                } else if p == Library {
                    PANEL
                } else {
                    DARK
                }
            },
            text_color: ${ if d.pane() == p { ICE } else if p == Library { WHITE } else { MUTED } }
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
            bg_color: PANEL,
            text_color: WHITE,
            paragraph: ParagraphStyle::label()
        ) on Tap { d.tweak(dial.change(by)); }
    }
}
#[compose]
fn dial(d: model!(Editor), kind: Dial, w: i32) -> Entity {
    ui! {
        Row (frame: (w, 42), align: AlignItems::Center, bg_color: DARK, border_radius: 11) {
            adjust (d.clone(), kind, -1)
            Text (
                text: ${ kind.read(&d) },
                capacity: 16,
                font_size: 17,
                grow: 1,
                height: 42,
                text_color: WHITE,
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
                View (frame: (6, 17), border_radius: 3, bg_color: ICE)
                View (frame: (6, 35), border_radius: 3, bg_color: ICE)
                View (frame: (6, 25), border_radius: 3, bg_color: BLUE)
                View (frame: (6, 42), border_radius: 3, bg_color: LILAC)
                View (frame: (6, 19), border_radius: 3, bg_color: ROSE)
            }
            View (width: 4)
            Text ("Reflow", font_size: 36, text_color: WHITE)
            View (width: 18)
            tool (d.clone(), "+  新建", op(Edit::Preset(6)), 105)
            tab (d.clone(), Library, "示例")
            Spacer ()
            Text(style: TOOL, width:64, text:${if d.english(){"中文"}else{"EN"}}, capacity:10,
                paragraph:ParagraphStyle::label(),text_color:ICE,bg_color:DARK,
                border_width:1,border_color:EDGE) on Tap {d.language(!d.english());}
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
                border_radius: 25,
                bg_color: ${ if t.running() { WHITE } else { ICE } },
                animate: (bg_color = SNAPPY)
            ) {
                Stack (frame: 18) [
                    IgnoreHitTest,
                ] {
                    if ${ t.running() } {
                        Icon (path: ICON_STOP, color: INK, size: 18)
                    } else {
                        Icon (path: ICON_PLAY, color: INK, size: 18)
                    }
                }
                Text (
                    text: ${tr(&d,if t.running() { "停止" } else { "播放" })},capacity:12,
                    font_size: 19,
                    text_color: INK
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
#[compose]
fn strip(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 42, gap: 12, align: AlignItems::Center) {
            dial (d.clone(), Tempo, 192)
            Text (
                style: TOOL,
                width: 86,
                bg_color: PANEL,
                text_color: WHITE,
                text: ${ {let n=d.score().beats; if d.english(){format!("{n} beat{}",if n==1{""}else{"s"})}else{format!("{n} 拍")}} },
                capacity: 10,
                paragraph: ParagraphStyle::label()
            ) on Tap { d.action(op(Edit::Beats)); }
            View (width: 12)
            Text(text:${if let Some(i)=d.score().track{pair(&d,TITLES[i]).to_string()}
                else{format!("BAR  {:02}",if d.score().count()>1 {d.score().page+1}else{t.lap() as usize+1})}},
                capacity:32,font_size:16,text_color:WHITE)
            if ${d.score().count()>1}{
                Row(grow:1,height:40,gap:5,align:AlignItems::Center){
                    walk ${0..d.score().count()} with i by i {
                        Text(text:format!("{:02}",i+1),font_size:14,height:36,grow:1,
                            paragraph:ParagraphStyle::label(),border_radius:9,
                            text_color:${if d.score().page==i{ICE}else{MUTED}},
                            bg_color:${if d.score().page==i{Color::rgb(29,55,74)}else{DARK}},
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
                                ICE
                            } else {
                                EDGE
                            }
                        },
                        animate: (bg_color = SNAPPY)
                    )
                }
            }
            }
            View (width: 12)
            Text (
                style: TOOL,
                width: 132,
                bg_color: PANEL,
                text_color: WHITE,
                text: ${
                    tr(&d,match d.score().direction {
                        Direction::Right => "向右扫描",
                        Direction::Down => "向下扫描",
                        Direction::Left => "向左扫描",
                        Direction::Up => "向上扫描",
                    })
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
                    Text (text: ${tr(&d,"音高")},capacity:64, font_size: 15, text_color: MUTED)
                    Spacer ()
                    Text (
                        text: ${ format!("{:.1} Hz", note(& d).frequency()) },
                        capacity: 18,
                        font_size: 15,
                        text_color: ICE
                    )
                }
                dial (d.clone(), Pitch, 168)
            }
            Column (width: 184, gap: 8) {
                Row (height: 20, width: 184, align: AlignItems::Center) {
                    Text (text: ${tr(&d,"音量")},capacity:64, font_size: 15, text_color: MUTED)
                    Spacer ()
                    Text (
                        text: ${ format!("{}%", note(& d).gain) },
                        capacity: 8,
                        font_size: 15,
                        text_color: ICE
                    )
                }
                Row (height: 42, align: AlignItems::Center) {
                    Slider (
                        frame: (184, 18),
                        min: Fixed::ZERO,
                        max: Fixed::from_int(100),
                        value: ${ Fixed::from_int(note(&d).gain as i32) },
                        track_color: EDGE,
                        fill_color: ICE,
                        thumb_color: WHITE
                    ) on DragStarted { d.drag(d.selected()); } on ValueChanged { d.gain(event.new.to_int() as u8); } on DragEnded { d.release(0); } on DragCancelled { d.cancel_drag(); }
                }
            }
            Column (grow: 1, gap: 8, align: AlignItems::Stretch) {
                Text (text: ${tr(&d,"音色")},capacity:64, font_size: 15, text_color: MUTED, height: 20)
                Row (height: 42, gap: 6) {
                    walk ${ 0..Instrument::ALL.len() } with i by i {
                        Text (
                            style: TOOL,
                            grow: 1,
                            text: ${name(&d,Instrument::ALL[i])},font_size:15,capacity:16,
                            paragraph: ParagraphStyle::label(),
                            text_color: ${
                                if note(&d).instrument == Instrument::ALL[i] {
                                    INK
                                } else {
                                    accent(Instrument::ALL[i])
                                }
                            },
                            bg_color: ${
                                if note(&d).instrument == Instrument::ALL[i] {
                                    accent(Instrument::ALL[i])
                                } else {
                                    PANEL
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
            Text (text: ${tr(&d,"大小")},capacity:64, font_size: 16, text_color: MUTED)
            dial (d.clone(), Weight, 158)
            Text (text: ${tr(&d,"间距")},capacity:64, font_size: 16, text_color: MUTED)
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
                    text_color: ICE,
                    font_size: 17
                )
                Text (text: ${tr(&d,"正上方是 C，顺时针一格升半音")},capacity:64,
                    text_color: MUTED,
                    font_size: 15
                )
            }
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}", tr(&d,"花瓣"),lobes(note(&d).pitch)) },
                    capacity: 28,
                    text_color: LILAC,
                    font_size: 17
                )
                Text (text: ${tr(&d,"升一个八度，多一瓣")},capacity:64, text_color: MUTED, font_size: 15)
            }
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}%", tr(&d,"音量"),note(&d).gain) },
                    capacity: 24,
                    text_color: ICE,
                    font_size: 17
                )
                Text (text: ${tr(&d,"音量越大，花瓣张得越开")},capacity:64, text_color: MUTED, font_size: 15)
            }
            Column (gap: 8) {
                Text (
                    text: ${ format!("{}   /   {}",tr(&d,"轮廓"),name(&d,note(&d).instrument)) },
                    capacity: 24,
                    text_color: ROSE,
                    font_size: 17
                )
                Text (text: ${tr(&d,"音色决定线形，光随余音消退")},capacity:64, text_color: MUTED, font_size: 15)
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
                    bg_color:PANEL,border_width:1,
                    border_color:${if d.score().track==Some(i){ICE}else{EDGE}}
                ){
                    Icon(path:ICON_PLAY,color:[ICE,LILAC,CORAL,ROSE][i],size:19)[IgnoreHitTest]
                    Column(gap:3)[IgnoreHitTest]{
                        Text(text:${pair(&d,TITLES[i])},capacity:32,font_size:18,text_color:WHITE)
                        Text(text:${format!("{}    /    {} BPM",pair(&d,STYLES[i]),[102,94,136,108][i])},
                            capacity:44,font_size:14,text_color:MUTED)
                    }
                } on Tap { d.action(op(Edit::Preset(FIRST+i))); t.start(); }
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
            bg_color: DARK,
            border_radius: 18,
            align: AlignItems::Stretch
        ) {
            Row (height: 42, align: AlignItems::Center, gap: 8) {
                tab (d.clone(), Sound, "声音")
                tab (d.clone(), Layout, "布局")
                tab (d.clone(), Guide, "读图")
                Spacer ()
                tool (d.clone(), "静音", op(Edit::Mute), 102)
                tool (d.clone(), "左右拆分", op(Edit::Split(false)), 120)
                tool (d.clone(), "上下拆分", op(Edit::Split(true)), 120)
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
        Library => "点一首立即播放，撤销可恢复原作",
        Layout => "把一个音块拖到另一个上交换声音     /     每轮换位会让本组音块依次移动",
        Guide => "小音块的亮点表示音名     /     试着上下拖动，看亮点怎么走",
        Sound if d.score().active().sound().is_some() && !d.score().direction.vertical() => {
            "点中心试听，点外圈换音     /     上下拖调音高，左右拖调音量     /     左右拆分先后响，上下拆分一起响"
        }
        Sound if d.score().active().sound().is_some() => {
            "当前纵向扫描     /     上下拆分先后响，左右拆分一起响"
        }
        Sound => HINT,
    }
}
#[compose]
pub fn studio(d: model!(Editor), t: model!(Transport)) {
    ui! {
        Column (bg_color: INK, padding: (40, 24), gap: 22, align: AlignItems::Stretch) {
            header (d.clone(), t.clone())
            strip (d.clone(), t.clone())
            board (d.clone(), t.clone())
            inspector (d.clone(),t.clone())
            Row (height: 26, align: AlignItems::Center, gap: 10) {
                View (frame: 7, border_radius: 4, bg_color: ICE)
                Text (text: ${ tr(&d,hint(&d)) }, capacity: 180, text_color: MUTED, font_size: 15)
                Spacer ()
                Text (text: ${tr(&d,"导出 Rust")},capacity:64, height: 26, text_color: LILAC, font_size: 15) on Tap { d.action(Export); }
            }
        }
    };
}
