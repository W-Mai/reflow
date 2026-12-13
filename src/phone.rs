//! A portrait control deck. Keep the actual Measure at the desktop dimensions
//! so a change in screen orientation does not quantize the performance again.
use super::*;

const KEY: StylePreset = style! {
    height:116, grow:1, font_size:40, border_radius:26,
    animate:(bg_color = SNAPPY,text_color = SNAPPY)
};
#[compose]
fn button(d: model!(Editor), label: &'static str, action: Action) -> Entity {
    ui! {
        Text(style:KEY,paragraph:ParagraphStyle::label(),
            text:${tr(&d,label)},capacity:42,bg_color:${palette(&d).control},
            text_color:${if !available(&d,action){palette(&d).disabled}
                else if matches!(action,op(Edit::Delete|Edit::RemoveBar)){palette(&d).coral}
                else {palette(&d).text}})
            on Tap {if available(&d,action){d.action(action);};}
    }
}
#[compose]
fn page_button(d: model!(Editor), label: &'static str, pane: Pane) -> Entity {
    ui! {
        Text(style:KEY,paragraph:ParagraphStyle::label(),text:${tr(&d,label)},capacity:24,
          text_color:${if d.pane()==pane{palette(&d).canvas}else{palette(&d).text}},
          bg_color:${if d.pane()==pane{palette(&d).primary}else{palette(&d).control}})
        on Tap { d.show(pane); }
    }
}
#[compose]
fn stepper(d: model!(Editor), kind: Dial) -> Entity {
    ui! {
        Row(height:116,grow:1,align:AlignItems::Center,border_radius:26,bg_color:${palette(&d).surface}){
            Text("-",frame:116,font_size:54,paragraph:ParagraphStyle::label(),text_color:${palette(&d).primary})
                on Tap {d.tweak(kind.change(-1));}
            Text(text:${kind.read(&d)},capacity:24,grow:1,height:116,font_size:40,
                paragraph:ParagraphStyle::label(),text_color:${palette(&d).text})
            Text("+",frame:116,font_size:54,paragraph:ParagraphStyle::label(),text_color:${palette(&d).primary})
                on Tap {d.tweak(kind.change(1));}
        }
    }
}

#[compose]
pub(super) fn phone_header(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Column(height:538,gap:22,align:AlignItems::Stretch) {
            Row(height:124,gap:18,align:AlignItems::Center){
                Row(gap:7,align:AlignItems::Center){
                    View(frame:(13,48),border_radius:7,bg_color:${palette(&d).primary})
                    View(frame:(13,87),border_radius:7,bg_color:${palette(&d).blue})
                    View(frame:(13,60),border_radius:7,bg_color:${palette(&d).violet})
                    View(frame:(13,34),border_radius:7,bg_color:${palette(&d).pink})
                }
                Text("Reflow",font_size:74,text_color:${palette(&d).text})
                Spacer()
                Text(text:${tr(&d,if d.light(){"暗色"}else{"亮色"})},frame:(162,112),capacity:14,
                    bg_color:${palette(&d).surface},border_radius:28,font_size:40,
                    text_color:${palette(&d).text},paragraph:ParagraphStyle::label())
                    on Tap {d.light_mode(!d.light());}
                Text(text:${if d.english(){"中文"}else{"EN"}},frame:(142,112),capacity:12,
                    bg_color:${palette(&d).surface},border_radius:28,font_size:40,
                    text_color:${palette(&d).text},paragraph:ParagraphStyle::label())
                    on Tap {d.language(!d.english());}
                Text(text:${tr(&d,if t.running(){"停止"}else{"播放"})},frame:(246,116),capacity:18,
                    bg_color:${if t.running(){palette(&d).text}else{palette(&d).primary}},
                    text_color:${palette(&d).canvas},font_size:46,paragraph:ParagraphStyle::label(),border_radius:30)
                    on Tap {if t.running(){t.stop();}else{t.start();};}
            }
            Row(height:116,gap:15) {
                button(d.clone(),"+  新建",op(Edit::Preset(6)))
                page_button(d.clone(),"示例",Library)
                button(d.clone(),"撤销",Undo)
                button(d.clone(),"重做",Redo)
                button(d.clone(),"保存",Save)
            }
            Row(height:116,gap:18){
                Row(width:477) {stepper(d.clone(),Tempo)}
                Text(style:KEY,text:${format!("{} {}",d.score().beats,tr(&d,"拍"))},capacity:24,
                    text_color:${palette(&d).text},bg_color:${palette(&d).surface},paragraph:ParagraphStyle::label())
                    on Tap {d.action(op(Edit::Beats));}
                Text(frame:(342,116),font_size:40,border_radius:26,
                    text:${direction_label(&d)},capacity:24,paragraph:ParagraphStyle::label(),
                    bg_color:${palette(&d).surface},text_color:${palette(&d).primary})
                    on Tap {d.action(op(Edit::Rotate));}
            }
            Row(height:116,gap:16,align:AlignItems::Center){
                Text(text:${d.score().track.map(|i|pair(&d,TITLES[i])).unwrap_or(tr(&d,"小节"))},
                    capacity:36,font_size:44,text_color:${palette(&d).text})
                Spacer()
                Text("<",frame:112,font_size:48,border_radius:25,paragraph:ParagraphStyle::label(),
                    text_color:${palette(&d).text},bg_color:${palette(&d).control})
                    on Tap {let s=d.score();d.select_bar((s.page+s.count()-1)%s.count());}
                Text(frame:(206,112),text:${format!("{:02} / {:02}",d.score().page+1,d.score().count())},
                    font_size:42,capacity:20,paragraph:ParagraphStyle::label(),text_color:${palette(&d).primary})
                Text(">",frame:112,font_size:48,border_radius:25,paragraph:ParagraphStyle::label(),
                    text_color:${palette(&d).text},bg_color:${palette(&d).control})
                    on Tap {let s=d.score();d.select_bar((s.page+1)%s.count());}
                Text("+",frame:112,font_size:54,border_radius:25,paragraph:ParagraphStyle::label(),
                    text_color:${palette(&d).primary},bg_color:${palette(&d).selected})
                    on Tap {d.action(op(Edit::CopyBar));}
            }
        }
    }
}
#[compose]
fn demo(d: model!(Editor), t: model!(Transport), index: usize) -> Entity {
    ui! {
        Row(height:146,padding:(34,0),gap:28,align:AlignItems::Center,border_radius:28,
            bg_color:${palette(&d).surface},border_width:4,
            border_color:${if d.score().track==Some(index){palette(&d).primary}else{palette(&d).surface}}) {
            View(frame:24,border_radius:12,bg_color:${palette(&d).voice([Instrument::Bell,Instrument::Pluck,Instrument::Drive,Instrument::Reed][index])})[IgnoreHitTest]
            Text(text:${pair(&d,TITLES[index])},capacity:40,font_size:46,text_color:${palette(&d).text})[IgnoreHitTest]
            Spacer()
            Text(text:${format!("{}   /   {} BPM",pair(&d,STYLES[index]),[102,94,136,108][index])},
                capacity:56,font_size:35,text_color:${palette(&d).secondary})[IgnoreHitTest]
        } on Tap { d.action(op(Edit::Preset(FIRST+index)));t.start(); }
    }
}

#[compose]
pub(super) fn phone_panel(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Column(gap:22,grow:1,align:AlignItems::Stretch) {
            Row(height:116,gap:14) {
                page_button(d.clone(),"声音",Sound)
                page_button(d.clone(),"布局",Layout)
                page_button(d.clone(),"读图",Guide)
                page_button(d.clone(),"导出",Files)
            }
            match ${d.pane()} {
                Pane::Library => {
                    Column(gap:20,align:AlignItems::Stretch) {
                        Text(text:${tr(&d,"点曲名试听，点音块开始编辑")},font_size:40,height:72,capacity:80,text_color:${palette(&d).secondary})
                        walk ${0..4usize} with i by i { demo(d.clone(),t.clone(),i) }
                        Row(height:116) {button(d.clone(),"打开乐谱",Open)}
                    }
                }
                Pane::Sound => {
                    Column(gap:22,align:AlignItems::Stretch) {
                    Row(height:116,gap:14){
                        Text(style:KEY,text:${tr(&d,if note(&d).muted{"取消静音"}else{"静音"})},
                             capacity:24,paragraph:ParagraphStyle::label(),bg_color:${palette(&d).control},
                             text_color:${palette(&d).text}) on Tap {d.action(op(Edit::Mute));}
                        Text(style:KEY,text:${tr(&d,"拆成旋律")},capacity:24,paragraph:ParagraphStyle::label(),
                            text_color:${palette(&d).primary},bg_color:${palette(&d).selected}) on Tap { d.split_notes(false); }
                        Text(style:KEY,text:${tr(&d,"叠成和弦")},capacity:24,paragraph:ParagraphStyle::label(),
                            text_color:${palette(&d).violet},bg_color:${mix(palette(&d).surface,palette(&d).violet,31)}) on Tap { d.split_notes(true); }
                    }
                    Row(height:60,align:AlignItems::Center) {
                        Text(text:${tr(&d,"音高")},capacity:20,font_size:38,text_color:${palette(&d).secondary})
                        Spacer()
                        Text(text:${format!("{}   {}%",tr(&d,"音量"),note(&d).gain)},capacity:28,font_size:38,text_color:${palette(&d).secondary})
                    }
                    Row(height:116,gap:44,align:AlignItems::Center) {
                        stepper(d.clone(),Pitch)
                        Slider(frame:(552,54),min:Fixed::ZERO,max:Fixed::from_int(100),
                            value:${Fixed::from_int(note(&d).gain as i32)},track_color:${palette(&d).line},
                            fill_color:${palette(&d).primary},thumb_color:${palette(&d).text})
                            on DragStarted {d.drag(d.selected());} on ValueChanged {d.gain(event.new.to_int() as u8);}
                            on DragEnded {d.release(0);} on DragCancelled {d.cancel_drag();}
                    }
                    Row(height:104,gap:14,align:AlignItems::Center){
                        Text(text:${tr(&d,"<  上一个音")},frame:(272,102),font_size:37,capacity:28,
                            paragraph:ParagraphStyle::label(),border_radius:24,
                            bg_color:${palette(&d).surface},text_color:${palette(&d).primary})
                            on Tap {d.adjacent_pad(false,t.lap());}
                        Text(text:${format!("{}   {}",name(&d,note(&d).instrument),pitch(note(&d).pitch))},
                            grow:1,height:102,capacity:40,font_size:40,paragraph:ParagraphStyle::label(),
                            text_color:${palette(&d).voice(note(&d).instrument)})
                        Text(text:${tr(&d,"下一个音  >")},frame:(272,102),font_size:37,capacity:28,
                            paragraph:ParagraphStyle::label(),border_radius:24,
                            bg_color:${palette(&d).surface},text_color:${palette(&d).primary})
                            on Tap {d.adjacent_pad(true,t.lap());}
                    }
                    walk ${0..3usize} with row by row {
                        Row(height:116,gap:16) {
                            walk ${row*3..row*3+3} with i by i {
                                Text(style:KEY,paragraph:ParagraphStyle::label(),text:${name(&d,Instrument::ALL[i])},capacity:28,
                                    text_color:${if note(&d).instrument==Instrument::ALL[i]{palette(&d).canvas}else{palette(&d).voice(Instrument::ALL[i])}},
                                    bg_color:${if note(&d).instrument==Instrument::ALL[i]{palette(&d).voice(Instrument::ALL[i])}else{palette(&d).surface}})
                                    on Tap {d.tweak(Edit::Instrument(i as i8-d.selected_sound().instrument as i8));}
                            }
                        }
                    }
                    }
                }
                Pane::Layout => {
                    Column(gap:22,align:AlignItems::Stretch) {
                    Row(height:64) {
                        Text(text:${tr(&d,"大小")},capacity:20,font_size:40,text_color:${palette(&d).secondary})
                        Spacer()
                        Text(text:${tr(&d,"间距")},capacity:20,font_size:40,text_color:${palette(&d).secondary})
                    }
                    Row(height:116,gap:20){stepper(d.clone(),Weight) stepper(d.clone(),Gap)}
                    Row(height:116,gap:20){button(d.clone(),"行列互换",op(Edit::Turn)) button(d.clone(),"每轮换位",op(Edit::Orbit))}
                    Row(height:116,gap:20){button(d.clone(),"复制小节",op(Edit::CopyBar)) button(d.clone(),"删小节",op(Edit::RemoveBar))}
                    Row(height:116){button(d.clone(),"删除音块",op(Edit::Delete))}
                    }
                }
                Pane::Guide => {
                    Column(gap:22,align:AlignItems::Stretch) {
                    walk ${0..4usize} with i by i {
                        Column(height:157,gap:12,border_radius:28,padding:24,bg_color:${palette(&d).surface}) {
                            Text(text:${tr(&d,["音名","花瓣","音量","轮廓"][i])},font_size:42,capacity:30,text_color:${palette(&d).primary})
                            Text(text:${tr(&d,["正上方是 C，顺时针一格升半音","升一个八度，多一瓣","音量越大，花瓣张得越开","音色决定线形，光随余音消退"][i])},
                                capacity:78,font_size:36,text_color:${palette(&d).text})
                        }
                    }
                    }
                }
                Pane::Files => {
                    Column(gap:22,align:AlignItems::Stretch) {
                    Row(height:116){button(d.clone(),"打开乐谱",Open)}
                    walk ${0..if cfg!(feature="compiler"){3usize}else{2usize}} with i by i {
                        Column(height:184,gap:16,border_radius:28,padding:32,bg_color:${palette(&d).surface}) {
                            Text(text:${tr(&d,["乐谱  .json","Rust  .rs","MirVM  .mirx"][i])},font_size:46,capacity:34,text_color:${palette(&d).primary})[IgnoreHitTest]
                            Text(text:${tr(&d,["整首作品，可在排练里重新打开","当前小节，嵌入 Mirui 应用","当前小节，供 Reflow 宿主动态加载"][i])},
                                capacity:80,font_size:36,text_color:${palette(&d).secondary})[IgnoreHitTest]
                        } on Tap {d.action([Save,Export,Bundle][i]);}
                    }
                    }
                }
            }
            Spacer()
            Text(text:${if d.message()!=HINT{tr(&d,d.message())}else{tr(&d,"点音块试听，上下拖调音高")}},
                font_size:32,capacity:155,height:70,text_color:${palette(&d).secondary})
        }
    }
}
