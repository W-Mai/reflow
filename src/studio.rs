#[path = "phone.rs"]
mod phone;
use self::Key::*;
use crate::board::{board, flying};
#[path = "input.rs"]
mod input;
use crate::editor::{Action, Editor, EditorHandle, HINT, Pane};
use crate::glyph::Glyph;
use crate::harmony::{Change, Chord, Quality, ROOTS};
use input::{batch_panel, degree_name, write_panel};
#[path = "chord_picker.rs"]
mod chord_picker;
#[path = "note_picker.rs"]
pub(crate) mod note_picker;
use crate::music::{Direction, Instrument, Transport, TransportHandle};
use crate::notation::{Anchor, Mode};
use crate::print::{mix, note, pitch};
use crate::score::{
    Edit, Id, Score,
    songs::{ENCORE, FIRST, SHELVES, STYLES, TITLES},
};
use crate::theme::palette;
use crate::words::{name, pair, tr};
use Dial::{Gap, Pitch, Tempo, Weight};
use Pane::{Files, Guide, Layout, Library, Select, Sound, Write};
use chord_picker::{picker, target};
use mirui::prelude::*;
use mirui::ui::{
    IgnoreHitTest,
    widgets::{ParagraphStyle, Slider, Text, TextOverflow},
};
use note_picker::note_panel;
#[path = "workshop.rs"]
mod workshop;
use crate::editor::quick::Op;
use phone::{phone_header, phone_panel, phone_strip};
use workshop::{quick_panel, quick_tray};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dial {
    Pitch,
    Weight,
    Gap,
    Tempo,
}
impl Dial {
    fn change(self, n: i8) -> Edit {
        match self {
            Pitch => Edit::Step(n),
            Weight => Edit::Weight(n),
            Gap => Edit::Gap(n),
            Tempo => Edit::Tempo(i16::from(n)),
        }
    }
    fn read(self, d: &EditorHandle) -> String {
        match self {
            Pitch => {
                let s = note(d);
                if s.instrument.pitched() {
                    note_picker::label(d, s.pitch)
                } else {
                    pitch(s.pitch)
                }
            }
            Weight => format!("{}x", d.score().node(d.selected()).weight),
            Gap => format!("{} px", d.score().gap),
            Tempo if d.portrait() => d.score().bpm.to_string(),
            Tempo => format!("{} BPM", d.score().bpm),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Degree(u8),
    Octave(i8),
    Lengthen,
    Insertion,
    AllPads,
    Marquee,
    CopyPads,
    PastePads,
    Similar,
    ClearMarks,
    Level(i8),
    Harmony,
    Reading,
    ReadAs(Mode),
    Numerals(bool),
    Reference(Anchor),
    CloseReading,
    Root(u8),
    Kind(Quality),
    Listen(Change),
    Commit(Change),
    Dismiss,
    New,
    Open,
    Save,
    Tab(Pane),
    Q(Op),
    Undo,
    Redo,
    Play,
    Theme,
    Language,
    Focus,
    Scan,
    Beats,
    Copy,
    Drop,
    Mute,
    Split(bool),
    Delete,
    Turn,
    Orbit,
    Bank(bool),
    Voice(usize),
    Demo(usize),
    MoreSongs,
    Rename,
    Bar(usize),
    Step(Dial, i8),
    BarBy(bool),
    PadBy(bool),
    SongRust,
    Rust,
    Bundle,
    SongBundle,
    Wave,
}
impl Key {
    pub(crate) fn enabled(self, score: &Score, selected: Id, undo: bool, redo: bool) -> bool {
        match self {
            Undo => undo,
            Redo => redo,
            Drop | BarBy(_) => score.count() > 1,
            Copy => score.count() < crate::score::MAX_BARS,
            Turn | Orbit | Delete | PadBy(_) => score.group(selected).is_some(),
            _ => true,
        }
    }
    fn active(self, d: &EditorHandle) -> bool {
        match self {
            Marquee => d.box_armed(),
            Insertion => d.insert(),
            Harmony => true,
            Reading => d.reading() || d.notation().mode != Mode::Letters,
            ReadAs(mode) => d.notation().mode == mode,
            Numerals(numbers) => d.notation().numbers == numbers,
            Reference(anchor) => d.notation().anchor == anchor,
            Root(i) => target(d).root == i,
            Kind(q) => target(d).quality == q,
            Listen(mode) => d.draft().is_some_and(|p| p.listening == Some(mode)),
            Tab(p) => d.pane() == p,
            Q(op) => op.active(d),
            Demo(i) => d.score().track == Some(i) && d.score().title.is_empty(),
            Bar(i) => d.score().page == i,
            Bank(kit) => drum_bank(d) == kit,
            Voice(i) if d.pane() == Select => {
                let s = d.score();
                let ids = d.marks();
                !ids.is_empty()
                    && ids
                        .iter()
                        .all(|&id| s.sound(id).is_some_and(|v| v.instrument as usize == i))
            }
            Voice(i) => note(d).instrument as usize == i,
            Orbit => d.score().group(d.selected()).is_some_and(|n| n.orbit()),
            Mute if d.pane() == Select => {
                let s = d.score();
                let ids = d.marks();
                !ids.is_empty() && ids.iter().all(|&id| s.sound(id).is_some_and(|v| v.muted))
            }
            Mute => note(d).muted,
            _ => false,
        }
    }
    fn label(self, d: &EditorHandle, t: &TransportHandle) -> String {
        tr(
            d,
            match self {
                Insertion => {
                    if d.insert() {
                        "插入 / 覆盖"
                    } else {
                        "覆盖 / 插入"
                    }
                }
                Degree(0) => "休止",
                Degree(i) => return degree_name(d, i),
                Octave(n) => {
                    if n < 0 {
                        "低八度 Z"
                    } else {
                        "高八度 X"
                    }
                }
                Lengthen => "延长一格",
                AllPads => "全选本小节",
                Marquee => "框选 B",
                CopyPads => "复制音块",
                PastePads => "粘贴音块",
                Similar => "选同音色",
                ClearMarks => "清空选择",
                Level(n) => {
                    if n < 0 {
                        "减小音量"
                    } else {
                        "增大音量"
                    }
                }
                Harmony => "小节和弦",
                Reading => "音高显示 L",
                ReadAs(_) | Numerals(_) | Reference(_) => return self.caption(d),
                CloseReading => "关闭",
                Root(i) => return ROOTS[i as usize].into(),
                Kind(q) => match q {
                    Quality::Major => "大三和弦",
                    Quality::Minor => "小三和弦",
                    Quality::Dominant7 => "属七和弦",
                    Quality::Major7 => "大七和弦",
                    Quality::Minor7 => "小七和弦",
                    Quality::Dim => "减三和弦",
                    Quality::Aug => "增三和弦",
                    Quality::HalfDim => "半减七和弦",
                },
                Listen(Change::Replace) => "试听原音",
                Listen(Change::Remap) => "试听映射",
                Commit(_) => "确认更改",
                Dismiss => "取消",
                New => "新建",
                Open => "打开 RS / MIRX",
                Save => "保存整曲 RS",
                Undo => "撤销",
                Redo => "重做",
                Play => {
                    if t.running() {
                        "停止"
                    } else {
                        "播放"
                    }
                }
                Focus => {
                    return format!(
                        "{}   F",
                        tr(
                            d,
                            if d.focus_mode() {
                                "退出专注"
                            } else {
                                "专注演奏"
                            }
                        )
                    );
                }
                Language => return if d.english() { "中文" } else { "English" }.into(),
                Theme => {
                    if d.light() {
                        "暗色"
                    } else {
                        "亮色"
                    }
                }
                Scan => match d.score().direction {
                    Direction::Right => "向右扫描",
                    Direction::Left => "向左扫描",
                    Direction::Up => "向上扫描",
                    Direction::Down => "向下扫描",
                },
                Beats => "每小节拍数",
                Copy => "复制小节",
                Drop => "删小节",
                Turn => "行列互换",
                Orbit => "每轮换位",
                Mute => {
                    if self.active(d) {
                        "取消静音"
                    } else {
                        "静音"
                    }
                }
                Delete => "删除音块",
                Split(false) => "拆成旋律",
                Split(true) => "叠成和弦",
                Step(kind, sign) => {
                    return format!(
                        "{}  {}",
                        tr(
                            d,
                            match kind {
                                Pitch => "音高",
                                Gap => "间距",
                                Weight => "大小",
                                Tempo => "速度",
                            }
                        ),
                        if sign > 0 { "+" } else { "-" }
                    );
                }
                Q(op) => return op.text(d).into(),
                Tab(p) => match p {
                    Pane::Quick => "快编 Q",
                    Library => "示例",
                    Sound => "声音",
                    Write => "写旋律 1-8",
                    Select => "多选 / 滑选",
                    Layout => "布局",
                    Guide => "读图",
                    Files => "导出",
                },
                Bank(true) => "鼓组",
                Bank(false) => "旋律乐器",
                Voice(i) => name(d, Instrument::ALL[i]),
                Demo(i) => pair(d, STYLES[i]),
                MoreSongs => "切换曲目",
                Rename => "重命名 F2",
                Bar(i) => return format!("{}  {}", tr(d, "小节"), i + 1),
                BarBy(next) => {
                    if next {
                        "下一小节"
                    } else {
                        "上一小节"
                    }
                }
                PadBy(next) => {
                    if next {
                        "下一个音"
                    } else {
                        "上一个音"
                    }
                }
                SongRust => "保存整首",
                Rust => "导出小节 RS",
                Bundle => "导出当前小节 MIRX",
                SongBundle => "导出整首 MIRX",
                Wave => "导出本小节音频",
            },
        )
        .into()
    }
    fn caption(self, d: &EditorHandle) -> String {
        match self {
            Q(op) => op.text(d).into(),
            Demo(i) => pair(d, TITLES[i]).into(),
            MoreSongs => format!("{} / {}", d.library_page() + 1, SHELVES.len()),
            Harmony => d.score().chord().symbol(),
            Reading => d.notation().indicator(&d.score()),
            ReadAs(mode) => tr(
                d,
                match mode {
                    Mode::Letters => "音名",
                    Mode::Fixed => "固定调",
                    Mode::Movable => "首调",
                },
            )
            .into(),
            Numerals(n) => if n { "1  2  3" } else { "Do Re Mi" }.into(),
            Reference(Anchor::Root(root)) => ROOTS[root as usize].into(),
            Reference(anchor) => {
                let s = d.score();
                let mut notation = d.notation();
                notation.anchor = anchor;
                let root = notation.tonic(&s, s.chord());
                let text = tr(
                    d,
                    if anchor == Anchor::Song {
                        "全曲"
                    } else {
                        "随和弦"
                    },
                );
                format!("{} · {}", text, ROOTS[root as usize])
            }
            Root(i) => ROOTS[i as usize].into(),
            Kind(q) => if q == Quality::Major {
                "Maj"
            } else {
                q.suffix()
            }
            .into(),
            Commit(Change::Replace) => tr(d, "替换").into(),
            Commit(Change::Remap) => tr(d, "映射").into(),
            Bar(i) => {
                let score = d.score();
                let symbol = score.chords.get(i).copied().unwrap_or_default().symbol();
                if score.count() <= 8 {
                    format!("{}   {}", i + 1, symbol)
                } else {
                    symbol
                }
            }
            Beats => format!("{}/4", d.score().beats),
            Language => if d.english() { "中文" } else { "EN" }.into(),
            SongRust => tr(d, "整曲 RS").into(),
            Rust => tr(d, "小节 RS").into(),
            Bundle => tr(d, "小节 MIRX").into(),
            SongBundle => tr(d, "整曲 MIRX").into(),
            Wave => "WAV".into(),
            _ => String::new(),
        }
    }
    pub(crate) fn activate(self, d: &EditorHandle, t: &TransportHandle) {
        if d.draft().is_some()
            != matches!(self, Root(_) | Kind(_) | Listen(_) | Commit(_) | Dismiss)
        {
            return;
        }
        if !self.enabled(&d.score(), d.selected(), d.can_undo(), d.can_redo()) {
            return;
        }
        d.pulse(self);
        let edit = |op| d.action(Action::Edit(op));
        match self {
            Degree(i) => d.enter_note(i),
            Octave(n) => d.shift_octave(n),
            Insertion => d.insertion(),
            Lengthen => edit(Edit::Weight(1)),
            AllPads => d.select_set(false),
            Marquee => d.box_mode(),
            CopyPads => d.copy_pads(),
            PastePads => d.paste_pads(""),
            Similar => d.select_set(true),
            ClearMarks => d.clear_marks(),
            Level(n) => d.tweak(Edit::Gain(n)),
            Reading => d.note_picker(!d.reading()),
            CloseReading => d.note_picker(false),
            ReadAs(mode) => d.display_notes(crate::notation::Notation {
                mode,
                ..d.notation()
            }),
            Numerals(numbers) => d.display_notes(crate::notation::Notation {
                numbers,
                ..d.notation()
            }),
            Reference(anchor) => d.display_notes(crate::notation::Notation {
                anchor,
                ..d.notation()
            }),
            Harmony => {
                d.begin_chord(t.running());
                t.stop();
            }
            Root(root) => d.propose_chord(Chord { root, ..target(d) }),
            Kind(quality) => d.propose_chord(Chord {
                quality,
                ..target(d)
            }),
            Listen(mode) => {
                if d.draft().is_some_and(|p| p.listening == Some(mode)) {
                    d.compare(None);
                    t.stop();
                } else {
                    d.compare(Some(mode));
                    t.start();
                }
            }
            Commit(_) | Dismiss => {
                let choice = if let Commit(mode) = self {
                    if target(d) == d.score().chord() {
                        return;
                    }
                    Some(mode)
                } else {
                    None
                };
                let resume = d.draft().is_some_and(|p| p.resume);
                t.stop();
                d.finish_chord(choice);
                if resume {
                    t.start();
                }
            }
            New => {
                t.stop();
                edit(Edit::Preset(6));
            }
            Open => d.action(Action::Open),
            Save | SongRust => d.action(Action::Save),
            Bundle => d.action(Action::Bundle),
            SongBundle => d.action(Action::SongBundle),
            Wave => d.action(Action::Wave),
            Rust => d.action(Action::Export),
            Undo => d.action(Action::Undo),
            Redo => d.action(Action::Redo),
            Play => {
                if t.running() {
                    t.stop()
                } else {
                    t.start()
                }
            }
            Theme => d.light_mode(!d.light()),
            Language => d.language(!d.english()),
            Focus => d.focus(!d.focus_mode()),
            Tab(p) => d.show(p),
            Q(op) => op.run(d, t),
            Rename => d.action(Action::Rename),
            MoreSongs => d.flip_library(),
            Step(k, n) => d.tweak(k.change(n)),
            Scan => edit(Edit::Rotate),
            Beats => edit(Edit::Beats),
            Copy => edit(Edit::CopyBar),
            Drop => edit(Edit::RemoveBar),
            Mute => edit(Edit::Mute),
            Split(b) => d.split_notes(b),
            Delete => edit(Edit::Delete),
            Turn => edit(Edit::Turn),
            Orbit => edit(Edit::Orbit),
            Bank(kit) => d.voice_bank(kit),
            Voice(i) => d.tweak(Edit::Instrument(i as i8 - note(d).instrument as i8)),
            Demo(i) => {
                edit(Edit::Preset(i + FIRST));
                t.start();
            }
            Bar(i) => d.select_bar(i),
            BarBy(next) => {
                let s = d.score();
                let n = s.count();
                d.select_bar((s.page + if next { 1 } else { n - 1 }) % n);
            }
            PadBy(next) => d.adjacent_pad(next, t.lap()),
        }
    }
}

fn face(d: &EditorHandle, t: &TransportHandle, k: Key) -> Color {
    let p = palette(d);
    let base = if matches!(k, Commit(_)) && target(d) == d.score().chord() {
        p.control
    } else if k == Commit(Change::Remap) {
        p.primary
    } else if k == Commit(Change::Replace) {
        p.selected
    } else if k == Play {
        if t.running() { p.pink } else { p.primary }
    } else if k.active(d) {
        if k == Mute {
            mix(p.surface, p.coral, 52)
        } else {
            p.selected
        }
    } else if matches!(
        k,
        Demo(_)
            | Q(_)
            | Reading
            | ReadAs(_)
            | Reference(_)
            | Numerals(_)
            | Bar(_)
            | Beats
            | SongRust
            | Bundle
            | SongBundle
            | Wave
            | Rust
            | Split(_)
            | Root(_)
            | Kind(_)
            | Listen(_)
    ) {
        p.control
    } else {
        Color::rgba(0, 0, 0, 0)
    };
    let tinted = if base.a == 0 { p.control } else { base };
    if d.held() == Some(k) || d.clicked() == Some(k) {
        mix(tinted, p.primary, 92)
    } else if d.hot() == Some(k) {
        mix(tinted, p.primary, 40)
    } else {
        base
    }
}

// The hit target stays put. Only the ink moves, including on a very fast tap.
#[compose]
fn button(d: model!(Editor), t: model!(Transport), k: Key, w: i32, h: i32) -> Entity {
    let icon = if k == Rename {
        if h > 80 { 40 } else { 17 }
    } else if matches!(k, Demo(_) | MoreSongs) {
        if h > 80 { 48 } else { 22 }
    } else if k == Harmony {
        if h > 80 { 34 } else { 16 }
    } else if h > 80 {
        if k == Play { 64 } else { 56 }
    } else if k == Play {
        26
    } else if h < 40 {
        21
    } else {
        24
    };
    let size = if matches!(k, Q(_)) {
        if h > 80 { 36 } else { 16 }
    } else if k == Reading {
        if h > 80 { 34 } else { 15 }
    } else if k == Rename {
        if h > 80 { 38 } else { 15 }
    } else if k == Harmony && h > 80 {
        36
    } else if matches!(k, Bar(_)) {
        14
    } else if h > 80 {
        if matches!(k, Demo(_)) { 39 } else { 41 }
    } else if h < 40 {
        15
    } else {
        17
    };
    let radius = if h > 80 {
        30
    } else if h < 40 {
        9
    } else {
        13
    };
    let gap = if matches!(k, Demo(_) | MoreSongs | Rename) {
        if h > 80 { 14 } else { 7 }
    } else if k == Harmony {
        4
    } else if h > 80 {
        26
    } else {
        12
    };
    ui! {
        Stack (
            height: h,
            width: ${ if matches!(k, Bar(_)) { (712 / d.score().count() as i32 - 6).min(w) } else { w } }
        ) {
            Row (
                style: StylePreset::OVERLAY,
                align: AlignItems::Center,
                justify: JustifyContent::Center,
                gap: gap,
                bg_color: ${ face(&d, &t, k) },
                border_radius: radius,
                scale: ${
                    if d.held() == Some(k) || d.clicked() == Some(k) {
                        0.89
                    } else if d.hot() == Some(k) {
                        1.045
                    } else {
                        1.0
                    }
                },
                translate_y: ${ if d.hot() == Some(k) && d.held() != Some(k) { -2 } else { 0 } },
                animate: (bg_color = SNAPPY, scale = SNAPPY, translate_y = SNAPPY)
            ) [
                IgnoreHitTest,
            ] {
                if ${
                    !matches!(k, Q(op) if ! op.icon())
                        && !matches!(
                            k, Reading | ReadAs(_) | Reference(_) | Numerals(_) | Language | Beats |
                            Bar(_) | Root(_) | Kind(_) | Commit(_)
                        )
                } {
                    View (frame: icon) [
                        Glyph {
                            key: k,
                            d: d.clone(),
                            t: t.clone(),
                        },
                        IgnoreHitTest,
                    ]
                }
                if ${ k == Rename } {
                    Text (
                        text: ${ title(&d) },
                        width: w - icon - gap - 3,
                        height: h,
                        capacity: 256,
                        font_size: size,
                        paragraph: ParagraphStyle::label_start().with_overflow(TextOverflow::Ellipsis),
                        text_color: ${ palette(&d).text }
                    ) [
                        IgnoreHitTest,
                    ]
                }
                if ${
                    matches!(k, Q(op) if ! op.icon())
                        || matches!(
                            k, Reading | ReadAs(_) | Reference(_) | Numerals(_) | Language | Harmony |
                            Root(_) | Kind(_) | Commit(_) | Beats | Bar(_) | Demo(_) | MoreSongs |
                            SongRust | Rust | Bundle | SongBundle | Wave
                        )
                } {
                    Text (
                        text: ${ k.caption(&d) },
                        font_size: ${
                            if matches!(k, Bar(_)) && d.score().count() > 13 && k.caption(&d).len() > 4 {
                                11
                            } else {
                                size
                            }
                        },
                        capacity: 32,
                        text_color: ${
                            if matches!(k, Commit(_)) && target(&d) == d.score().chord() {
                                palette(&d).disabled
                            } else if k == Commit(Change::Remap) {
                                palette(&d).canvas
                            } else if k.active(&d) {
                                palette(&d).primary
                            } else {
                                palette(&d).text
                            }
                        }
                    ) [
                        IgnoreHitTest,
                    ]
                }
            }
        } on HoverChanged { d.point(k, event.hovered, event.x.to_int(), event.y.to_int()); } on Pressed { d.press(k, event.x.to_int(), event.y.to_int()); } on Released { d.lift(k); } on PressCancelled { d.lift(k); } on LongPress { d.explain(k); } on Tap { k.activate(&d, &t); }
    }
}
#[compose]
fn dial(d: model!(Editor), t: model!(Transport), kind: Dial, w: i32, h: i32) -> Entity {
    ui! {
        Row (
            frame: (w, h),
            border_radius: h / 3,
            bg_color: ${ palette(&d).surface },
            align: AlignItems::Center
        ) {
            button (d.clone(), t.clone(), Step(kind, -1), h, h)
            Text (
                text: ${ kind.read(&d) },
                font_size: ${
                    if !d.portrait() {
                        16
                    } else if kind == Pitch && kind.read(&d).len() >= 5 {
                        36
                    } else {
                        42
                    }
                },
                grow: 1,
                height: h,
                capacity: 16,
                paragraph: ParagraphStyle::label(),
                text_color: ${ palette(&d).text }
            )
            button (d.clone(), t.clone(), Step(kind, 1), h, h)
        }
    }
}

#[compose]
fn logo(d: model!(Editor), unit: i32) -> Entity {
    ui! {
        Row (gap: unit, align: AlignItems::Center) {
            View (
                frame: (unit + 1, unit * 4),
                border_radius: unit,
                bg_color: ${ palette(&d).primary }
            )
            View (
                frame: (unit + 1, unit * 8),
                border_radius: unit,
                bg_color: ${ palette(&d).primary }
            )
            View (
                frame: (unit + 1, unit * 5),
                border_radius: unit,
                bg_color: ${ palette(&d).blue }
            )
            View (
                frame: (unit + 1, unit * 10),
                border_radius: unit,
                bg_color: ${ palette(&d).violet }
            )
            View (
                frame: (unit + 1, unit * 4),
                border_radius: unit,
                bg_color: ${ palette(&d).pink }
            )
        }
    }
}

#[compose]
fn header(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 48, align: AlignItems::Center, gap: 6) {
            logo (d.clone(), 3)
            View (width: 1)
            Text ("Reflow", font_size: 28, text_color: ${ palette(&d).text })
            View (width: 12)
            if ${ !d.focus_mode() } {
                button (d.clone(), t.clone(), New, 44, 44)
                button (d.clone(), t.clone(), Tab(Library), 44, 44)
                button (d.clone(), t.clone(), Open, 44, 44)
                button (d.clone(), t.clone(), Save, 44, 44)
                button (d.clone(), t.clone(), Tab(Files), 44, 44)
                View (frame: (1, 24), bg_color: ${ palette(&d).line })
                button (d.clone(), t.clone(), Undo, 44, 44)
                button (d.clone(), t.clone(), Redo, 44, 44)
                button (d.clone(), t.clone(), Tab(Guide), 38, 44)
            } else {
                button (d.clone(), t.clone(), Rename, 324, 44)
            }
            Spacer ()
            dial (d.clone(), t.clone(), Tempo, 174, 44)
            button (d.clone(), t.clone(), Beats, 56, 44)
            button (d.clone(), t.clone(), Scan, 44, 44)
            View (frame: (1, 24), bg_color: ${ palette(&d).line })
            button (d.clone(), t.clone(), Theme, 44, 44)
            if ${ !d.focus_mode() } {
                button (d.clone(), t.clone(), Language, 52, 44)
            }
            button (d.clone(), t.clone(), Focus, 44, 44)
            View (width: 4)
            button (d.clone(), t.clone(), Play, 80, 48)
        }
    }
}
pub(crate) fn title(d: &EditorHandle) -> String {
    let s = d.score();
    if !s.title.is_empty() {
        return s.title.clone();
    }
    s.track
        .map(|i| pair(d, TITLES[i]))
        .unwrap_or_else(|| tr(d, "我的乐谱"))
        .into()
}
#[compose]
fn strip(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 34, align: AlignItems::Center, gap: 8) {
            button (d.clone(), t.clone(), Rename, 106, 34)
            button (d.clone(), t.clone(), Harmony, 96, 34)
            button (d.clone(), t.clone(), Reading, 78, 34)
            Row (grow: 1, height: 34, gap: 6, align: AlignItems::Center) {
                walk ${ 0..d.score().count() } with i by i {
                    button (d.clone(), t.clone(), Bar(i), 104, 34)
                }
                walk ${ 0..if d.score().count() < 8 { d.score().beats } else { 0 } } with beat by beat {
                    View (
                        grow: 1,
                        height: 4,
                        border_radius: 2,
                        bg_color: ${
                            let length = if t.direction().vertical() {
                                crate::board::height(&d)
                            } else {
                                crate::score::BOARD.0
                            };
                            let time = if t.direction().reverse() { length - t.cursor() } else { t.cursor() };
                            if t.running() && time * d.score().beats as i32 / length == beat as i32 {
                                palette(&d).primary
                            } else {
                                palette(&d).line
                            }
                        }
                    )
                }
            }
            button (d.clone(), t.clone(), Copy, 40, 34)
            button (d.clone(), t.clone(), Drop, 40, 34)
        }
    }
}

#[compose]
fn volume(d: model!(Editor), w: i32, h: i32) -> Entity {
    ui! {
        Slider (
            frame: (w, h),
            min: Fixed::ZERO,
            max: Fixed::from_int(100),
            value: ${ Fixed::from_int(note(&d).gain as i32) },
            track_color: ${ palette(&d).line },
            fill_color: ${ palette(&d).primary },
            thumb_color: ${ palette(&d).text }
        ) on DragStarted { d.drag(d.selected()); } on ValueChanged { d.gain(event.new.to_int() as u8); } on DragEnded { d.release(0); } on DragCancelled { d.cancel_drag(); }
    }
}
fn drum_bank(d: &EditorHandle) -> bool {
    d.kit().unwrap_or_else(|| !note(d).instrument.pitched())
}
fn bank_voices(kit: bool) -> impl Iterator<Item = usize> {
    Instrument::ALL
        .into_iter()
        .filter(move |v| v.pitched() != kit)
        .map(|v| v as usize)
}

#[compose]
fn voices(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    let (w, h, gap, line) = if phone {
        (112, 130, 8, 4)
    } else {
        (40, 46, 3, 1)
    };
    ui! {
        Row (height: h, gap: gap, align: AlignItems::Center) {
            button (d.clone(), t.clone(), Bank(false), w, h)
            button (d.clone(), t.clone(), Bank(true), w, h)
            View (frame: (line, h * 2 / 3), bg_color: ${ palette(&d).line })
            walk ${ bank_voices(drum_bank(&d)) } with i by i {
                button (d.clone(), t.clone(), Voice(i), w, h)
            }
        }
    }
}

#[compose]
fn sound_panel(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (grow: 1, height: 54, gap: 4, align: AlignItems::Center) {
            dial (d.clone(), t.clone(), Pitch, 146, 44)
            button (d.clone(), t.clone(), Mute, 44, 44)
            volume (d.clone(), 95, 16)
            Text (
                width: 49,
                text: ${ format!("{}%", note(& d).gain) },
                capacity: 8,
                font_size: 15,
                text_color: ${ palette(&d).secondary }
            )
            Spacer ()
            voices (d.clone(), t.clone(), false)
            Spacer ()
            button (d.clone(), t.clone(), Split(false), 50, 46)
            button (d.clone(), t.clone(), Split(true), 50, 46)
        }
    }
}

#[compose]
fn inspector(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (
            height: 74,
            padding: (10, 0),
            gap: 6,
            align: AlignItems::Center,
            border_radius: 19,
            bg_color: ${ palette(&d).surface }
        ) {
            button (d.clone(), t.clone(), Tab(Sound), 36, 46)
            button (d.clone(), t.clone(), Tab(Layout), 36, 46)
            button (d.clone(), t.clone(), Tab(Write), 36, 46)
            button (d.clone(), t.clone(), Tab(Select), 36, 46)
            button (d.clone(), t.clone(), Tab(Pane::Quick), 36, 46)
            View (frame: (1, 30), bg_color: ${ palette(&d).line })
            match ${ d.pane() } {
                Pane :: Quick => {
                    quick_tray (d.clone(), t.clone(), false)
                }
                Pane :: Select => {
                    batch_panel (d.clone(), t.clone(), false)
                }
                Pane :: Write => {
                    write_panel (d.clone(), t.clone(), false)
                }
                Pane :: Sound => {
                    sound_panel (d.clone(), t.clone())
                }
                Pane :: Library => {
                    Row (
                        grow: 1,
                        align: AlignItems::Center,
                        justify: JustifyContent::Center,
                        gap: 10
                    ) {
                        walk ${ SHELVES[d.library_page()].clone() } with i by i {
                            button (
                                d.clone(),
                                t.clone(),
                                Demo(i),
                                if i < ENCORE { 185 } else { 146 },
                                52
                            )
                        }
                        button (d.clone(), t.clone(), MoreSongs, 90, 52)
                    }
                }
                Pane :: Layout => {
                    Row (grow: 1, align: AlignItems::Center, gap: 10) {
                        Text (
                            text: ${ tr(&d, "大小") },
                            capacity: 12,
                            font_size: 15,
                            text_color: ${ palette(&d).secondary }
                        )
                        dial (d.clone(), t.clone(), Weight, 142, 44)
                        Text (
                            text: ${ tr(&d, "间距") },
                            capacity: 12,
                            font_size: 15,
                            text_color: ${ palette(&d).secondary }
                        )
                        dial (d.clone(), t.clone(), Gap, 150, 44)
                        Spacer ()
                        button (d.clone(), t.clone(), Turn, 52, 46)
                        button (d.clone(), t.clone(), Orbit, 52, 46)
                        button (d.clone(), t.clone(), Split(false), 52, 46)
                        button (d.clone(), t.clone(), Split(true), 52, 46)
                        button (d.clone(), t.clone(), Delete, 52, 46)
                    }
                }
                Pane :: Files => {
                    Row (
                        grow: 1,
                        align: AlignItems::Center,
                        justify: JustifyContent::Center,
                        gap: 12
                    ) {
                        button (d.clone(), t.clone(), SongRust, 152, 52)
                        button (d.clone(), t.clone(), Wave, 136, 52)
                        button (d.clone(), t.clone(), Rust, 136, 52)
                        button (d.clone(), t.clone(), SongBundle, 210, 52)
                        button (d.clone(), t.clone(), Bundle, 200, 52)
                    }
                }
                Pane :: Guide => {
                    Column (grow: 1, gap: 6, padding: (14, 0)) {
                        Text (
                            text: ${
                                tr(
                                    &d,
                                    "1-8 写音   0 休止   - 延长   Z/X 八度   /   N 粘贴数字谱，用 | 分节",
                                )
                            },
                            capacity: 136,
                            font_size: 16,
                            text_color: ${ palette(&d).text }
                        )
                        Text (
                            text: ${
                                tr(
                                    &d,
                                    "B 框选   V 滑选   Shift+V 同音色   /   拖选区移动   /   Ctrl 或 Cmd + C、V 复制粘贴",
                                )
                            },
                            capacity: 136,
                            font_size: 15,
                            text_color: ${ palette(&d).secondary }
                        )
                    }
                }
            }
        }
    }
}

// Tooltip and file feedback are overlays and cannot steal a drag or reserve space.
#[compose]
pub fn studio(d: model!(Editor), t: model!(Transport)) {
    ui! {
        Column (
            id: "reflow-studio",
            bg_color: ${ palette(&d).canvas },
            padding: (40, 16),
            row_gap: ${ if d.portrait() { 24 } else { 12 } },
            align: AlignItems::Stretch
        ) {
            if ${ d.portrait() } {
                phone_header (d.clone(), t.clone())
            } else {
                header (d.clone(), t.clone())
            }
            if ${ d.portrait() && !d.focus_mode() } {
                phone_strip (d.clone(), t.clone())
            }
            if ${ !d.portrait() && !d.focus_mode() } {
                strip (d.clone(), t.clone())
            }
            board (d.clone(), t.clone())
            if ${ d.portrait() && !d.focus_mode() } {
                phone_panel (d.clone(), t.clone())
            }
            if ${ !d.portrait() && !d.focus_mode() } {
                inspector (d.clone(), t.clone())
            }
            if ${ d.area().is_some() } {
                View (
                    left: ${ d.area().unwrap_or_default().x },
                    top: ${ d.area().unwrap_or_default().y },
                    width: ${ d.area().unwrap_or_default().w },
                    height: ${ d.area().unwrap_or_default().h },
                    border_color: ${ palette(&d).primary },
                    border_width: ${ if d.portrait() { 5 } else { 2 } },
                    border_radius: 5,
                    bg_color: ${
                        let c = palette(&d).primary;
                        Color::rgba(c.r, c.g, c.b, 42)
                    }
                ) [
                    IgnoreHitTest,
                ]
            }
            walk ${ crate::board::flights(&d) } with item by item {
                flying (d.clone(), t.clone(), item)
            }
            walk ${ d.draft().is_some().then_some(d.portrait()) } with phone by phone {
                picker (d.clone(), t.clone(), phone)
            }
            walk ${ d.reading().then_some(d.portrait()) } with phone by phone {
                note_panel (d.clone(), t.clone(), phone)
            }
            walk ${ d.tool().map(|tool| (d.portrait(), tool)) } with item by item {
                quick_panel (d.clone(), t.clone(), item.0, item.1)
            }
            if ${ d.message() != HINT && d.draft().is_none() && !d.reading() && d.tool().is_none() } {
                Text (
                    left: ${ if d.portrait() { 60 } else { 320 } },
                    top: ${ if d.portrait() { 318 } else { 134 } },
                    width: ${ if d.portrait() { 1080 } else { 560 } },
                    height: ${ if d.portrait() { 132 } else { 44 } },
                    text: ${ tr(&d, d.message()) },
                    capacity: 164,
                    font_size: ${ if d.portrait() { 32 } else { 16 } },
                    paragraph: ParagraphStyle::label(),
                    border_radius: 14,
                    bg_color: ${ palette(&d).text },
                    text_color: ${ palette(&d).canvas }
                ) [
                    IgnoreHitTest,
                ]
            }
            if ${ d.tip().is_some() } {
                Text (
                    left: ${
                        let x = d.tip().map_or(600, |v| v.1);
                        if d.portrait() { (x - 210).clamp(16, 764) } else { (x - 78).clamp(12, 1032) }
                    },
                    top: ${
                        let y = d.tip().map_or(0, |v| v.2);
                        if d.portrait() {
                            if y < 340 { y + 118 } else { y - 250 }
                        } else if y < 140 {
                            y + 34
                        } else {
                            y - 64
                        }
                    },
                    width: ${ if d.portrait() { 420 } else { 156 } },
                    height: ${ if d.portrait() { 104 } else { 36 } },
                    text: ${ d.tip().map_or_else(String::new, |(k, _, _)| k.label(&d, &t)) },
                    capacity: 64,
                    font_size: ${ if d.portrait() { 40 } else { 16 } },
                    paragraph: ParagraphStyle::label(),
                    border_radius: 12,
                    bg_color: ${ palette(&d).text },
                    text_color: ${ palette(&d).canvas }
                ) [
                    IgnoreHitTest,
                ]
            }
        }
    };
}
