//! One tray replaces the existing inspector. Dialogs are transient overlays.
use super::*;
use crate::editor::quick::{Knob, Op, Tool};
use crate::score::pattern::{Brush, Variation};
use Knob::{Hits, Human, Repeats, Rotate, Steps, Swing};
use Op::{Adjust, All, Done, Kit, Layer, Listen, Lock, Open, Paint, Reset, Shape, Shuffle, Style};
use Tool::*;

impl Op {
    pub(super) fn icon(self) -> bool {
        matches!(self, Paint(_) | Kit(_) | Adjust(..) | Listen)
    }
    pub(super) fn active(self, d: &EditorHandle) -> bool {
        let q = d.quick();
        match self {
            Paint(b) => q.brush == b,
            Open(v) => d.tool() == Some(v),
            Shape(i) => q.shape == i,
            Kit(inst) => q.pattern.instrument == inst,
            Layer(v) => q.layer == v,
            All(v) => q.all == v,
            Style(v) => q.style == v,
            Lock(0) => q.locks.pitch,
            Lock(1) => q.locks.rhythm,
            Lock(_) => q.locks.voice,
            Done(true) => d.problem().is_none(),
            _ => false,
        }
    }
    pub(super) fn text(self, d: &EditorHandle) -> &'static str {
        use Brush::*;
        use Variation::*;
        pair(
            d,
            match self {
                Paint(Pick) => ("选取音色", "Pick sound"),
                Paint(Draw) => ("画入所选音", "Paint sound"),
                Paint(Erase) => ("静音笔", "Mute brush"),
                Paint(Level) => ("画力度", "Draw velocity"),
                Paint(Melody) => ("画旋律", "Draw melody"),
                Open(Stamp) => ("节奏印章", "Stamps"),
                Open(Groove) => ("律动", "Groove"),
                Open(Vary) => ("变奏", "Variations"),
                Op::Step(_) => ("击打", "Hit"),
                Shape(i) => [
                    ("四踩", "Four kicks"),
                    ("反拍军鼓", "Backbeat"),
                    ("反拍", "Offbeat"),
                    ("十六分", "Hi-hats"),
                    ("切分", "Syncopate"),
                    ("滚奏", "Roll"),
                ][i as usize],
                Kit(inst) => return name(d, inst),
                Layer(true) => ("叠加新行", "Add layer"),
                Layer(false) if !d.marks().is_empty() => ("覆盖选区", "Fill selection"),
                Layer(false) => ("替换本小节", "Replace bar"),
                All(true) => ("整小节", "Whole bar"),
                All(false) if d.marks().is_empty() => ("当前音块", "One pad"),
                All(false) => ("选区", "Selection"),
                Style(Space) => ("留白", "Sparse"),
                Style(Bounce) => ("跳跃", "Bounce"),
                Style(Dense) => ("加花", "Fills"),
                Style(Wild) => ("狂野", "Wild"),
                Shuffle => ("再来一组", "Reseed"),
                Reset => ("重置", "Reset"),
                Lock(0) => ("音高", "Pitch"),
                Lock(1) => ("节奏", "Rhythm"),
                Lock(_) => ("音色", "Voice"),
                Listen => ("试听", "Preview"),
                Done(false) => ("取消", "Cancel"),
                Done(true) => ("应用", "Apply"),
                Adjust(k, _) => return knob_name(d, k),
            },
        )
    }
    pub(super) fn run(self, d: &EditorHandle, t: &TransportHandle) {
        let running = t.running();
        if self == Listen {
            if running {
                t.stop()
            } else {
                t.start()
            }
            return;
        }
        if self == Done(true) && d.problem().is_some() {
            return;
        }
        d.quick_op(self, running);
        match self {
            Done(_) => {
                if d.resume() {
                    t.start()
                } else {
                    t.stop()
                }
            }
            Paint(_) => {}
            _ if d.problem().is_some() => t.stop(),
            _ => t.start(),
        }
    }
}

fn knob_name(d: &EditorHandle, k: Knob) -> &'static str {
    use Knob::*;
    pair(
        d,
        match k {
            Steps => ("格数", "Steps"),
            Hits => ("击打", "Hits"),
            Rotate => ("旋转", "Rotate"),
            Swing => ("摇摆", "Swing"),
            Human => ("人性化", "Humanize"),
            Repeats => ("连击", "Ratchet"),
        },
    )
}
fn number(d: &EditorHandle, k: Knob) -> String {
    use Knob::*;
    let q = d.quick();
    match k {
        Steps => q.pattern.steps.to_string(),
        Hits => q.pattern.hits.to_string(),
        Rotate => q.pattern.rotation.to_string(),
        Swing => format!("{}%", q.feel.swing),
        Human => format!("{}%", q.feel.human),
        Repeats => format!("x{}", q.feel.repeats),
    }
}
#[compose]
fn knob(d: model!(Editor), t: model!(Transport), k: Knob, phone: bool) -> Entity {
    let (w, h, sz, small, top) = if phone {
        (332, 109, 43, 36, 55)
    } else {
        (200, 44, 19, 16, 26)
    };
    let amount = if matches!(k, Knob::Swing | Knob::Human) {
        10
    } else {
        1
    };
    ui! {
        Column (width: w, align: AlignItems::Stretch) {
            Text (
                height: top,
                text: ${ knob_name(&d, k) },
                capacity: 22,
                font_size: small,
                paragraph: ParagraphStyle::label(),
                text_color: ${ palette(&d).secondary }
            )
            Row (height: h, align: AlignItems::Center) {
                button (d.clone(), t.clone(), Q(Adjust(k, -amount)), h, h)
                Text (
                    text: ${ number(&d, k) },
                    height: h,
                    grow: 1,
                    capacity: 10,
                    font_size: sz,
                    paragraph: ParagraphStyle::label(),
                    text_color: ${ palette(&d).text }
                )
                button (d.clone(), t.clone(), Q(Adjust(k, amount)), h, h)
            }
        }
    }
}
#[compose]
pub(super) fn quick_tray(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    let (w, h, gap, tool) = if phone {
        (198, 140, 14, 348)
    } else {
        (50, 48, 9, 142)
    };
    let brushes = [
        Brush::Pick,
        Brush::Draw,
        Brush::Erase,
        Brush::Level,
        Brush::Melody,
    ];
    if phone {
        ui! {
            Column (gap: 30, align: AlignItems::Center) {
                Row (gap: gap) {
                    walk ${ 0..5usize } with i by i {
                        button (d.clone(), t.clone(), Q(Paint(brushes[i])), w, h)
                    }
                }
                Row (gap: gap) {
                    button (d.clone(), t.clone(), Q(Open(Stamp)), tool, h)
                    button (d.clone(), t.clone(), Q(Open(Groove)), tool, h)
                    button (d.clone(), t.clone(), Q(Open(Vary)), tool, h)
                }
            }
        }
    } else {
        ui! {
            Row (grow: 1, gap: gap, align: AlignItems::Center, justify: JustifyContent::Center) {
                walk ${ 0..5usize } with i by i {
                    button (d.clone(), t.clone(), Q(Paint(brushes[i])), w, h)
                }
                Text (
                    text: ${ Paint(d.quick().brush).text(&d) },
                    capacity: 30,
                    width: 128,
                    height: h,
                    font_size: 15,
                    paragraph: ParagraphStyle::label(),
                    text_color: ${ palette(&d).secondary }
                )
                button (d.clone(), t.clone(), Q(Open(Stamp)), tool, h)
                button (d.clone(), t.clone(), Q(Open(Groove)), tool, h)
                button (d.clone(), t.clone(), Q(Open(Vary)), tool, h)
            }
        }
    }
}

#[compose]
fn beat(d: model!(Editor), t: model!(Transport), i: u8, h: i32) -> Entity {
    let hover = Signal::new(false);
    let over = hover.clone();
    let down = Signal::new(false);
    let (start, release, cancel) = (down.clone(), down.clone(), down.clone());
    ui! {
        View (
            grow: 1,
            height: h,
            border_radius: 8,
            scale: ${ if down.get() { 0.84 } else if hover.get() { 1.07 } else { 1.0 } },
            bg_color: ${ if d.quick().pattern.at(i) { palette(&d).primary } else { palette(&d).control } },
            animate: (scale = SNAPPY, bg_color = SNAPPY)
        ) on HoverChanged { over.set(event.hovered); } on Pressed { start.set(true); } on Released { release.set(false); } on PressCancelled { cancel.set(false); } on Tap { Q(Op::Step(i)).activate(&d, &t); }
    }
}
#[compose]
fn rhythm(d: model!(Editor), t: model!(Transport), w: i32, phone: bool) -> Entity {
    let (gap, h) = if phone { (8, 54) } else { (5, 30) };
    ui! {
        Row (width: w, height: h, gap: gap) {
            walk ${ 0..d.quick().pattern.steps } with i by i {
                beat (d.clone(), t.clone(), i, h)
            }
        }
    }
}

#[compose]
pub(super) fn quick_panel(
    d: model!(Editor),
    t: model!(Transport),
    phone: bool,
    tool: Tool,
) -> Entity {
    let (w, pad, gap, h, sz, sm, head) = if phone {
        (1120, 40, 18, 115, 50, 36, 105)
    } else {
        (670, 24, 10, 46, 23, 16, 44)
    };
    let (height, info) = match (phone, tool) {
        (true, Stamp) => (1290, 88),
        (true, _) => (1020, 88),
        (false, Stamp) => (550, 30),
        (false, _) => (430, 30),
    };
    let inner = w - 2 * pad;
    let half = (inner - gap) / 2;
    let third = (inner - 2 * gap) / 3;
    let fourth = (inner - 3 * gap) / 4;
    let unit = (inner - 6 * gap) / 7;
    let confirm = (inner - 2 * gap - h) / 2;
    let styles = [
        Variation::Space,
        Variation::Bounce,
        Variation::Dense,
        Variation::Wild,
    ];
    ui! {
        Stack (style: StylePreset::OVERLAY) {
            View (style: StylePreset::OVERLAY, bg_color: Color::rgba(4, 8, 24, 144)) on Tap { Q(Done(false)).activate(&d, &t); }
            Column (
                frame: (w, height),
                left: (1200 - w) / 2,
                top: ${ (d.viewport_height() - height) / 2 },
                padding: (pad, pad),
                bg_color: ${ palette(&d).surface },
                border_radius: pad,
                align: AlignItems::Stretch
            ) {
                Row (height: head, align: AlignItems::Center) {
                    Text (
                        text: ${ Open(tool).text(&d) },
                        capacity: 36,
                        font_size: sz,
                        text_color: ${ palette(&d).text }
                    )
                    Spacer ()
                    Text (
                        text: ${ format!("{}   /   {} BPM", d.score().chord().symbol(), d.score().bpm) },
                        capacity: 36,
                        font_size: sm,
                        text_color: ${ palette(&d).primary }
                    )
                }
                Spacer ()
                if tool == Stamp {
                    Row (gap: gap) {
                        button (d.clone(), t.clone(), Q(Layer(true)), half, h)
                        button (d.clone(), t.clone(), Q(Layer(false)), half, h)
                    }
                    Spacer ()
                    Column (gap: gap) {
                        walk ${ 0..2u8 } with r by r {
                            Row (gap: gap) {
                                walk ${ 0..3u8 } with c by c {
                                    button (d.clone(), t.clone(), Q(Shape(r * 3 + c)), third, h)
                                }
                            }
                        }
                    }
                    Spacer ()
                    Row (gap: gap) {
                        walk ${ bank_voices(true) } with i by i {
                            button (d.clone(), t.clone(), Q(Kit(Instrument::ALL[i])), unit, h)
                        }
                    }
                    Spacer ()
                    rhythm (d.clone(), t.clone(), inner, phone)
                    Spacer ()
                    Row (gap: gap) {
                        knob (d.clone(), t.clone(), Steps, phone)
                        knob (d.clone(), t.clone(), Hits, phone)
                        knob (d.clone(), t.clone(), Rotate, phone)
                    }
                } else {
                    Row (gap: gap) {
                        button (d.clone(), t.clone(), Q(All(false)), half, h)
                        button (d.clone(), t.clone(), Q(All(true)), half, h)
                    }
                    Spacer ()
                    if tool == Groove {
                        Row (gap: gap) {
                            knob (d.clone(), t.clone(), Swing, phone)
                            knob (d.clone(), t.clone(), Human, phone)
                            knob (d.clone(), t.clone(), Repeats, phone)
                        }
                        Spacer ()
                        button (d.clone(), t.clone(), Q(Reset), inner, h)
                    } else {
                        Row (gap: gap) {
                            walk ${ 0..4usize } with i by i {
                                button (d.clone(), t.clone(), Q(Style(styles[i])), fourth, h)
                            }
                        }
                        Spacer ()
                        Row (height: h, gap: gap, align: AlignItems::Center) {
                            Text (
                                text: ${ pair(&d, ("锁定", "Lock")) },
                                capacity: 12,
                                font_size: sm,
                                text_color: ${ palette(&d).secondary }
                            )
                            Spacer ()
                            walk ${ 0..3u8 } with i by i {
                                button (d.clone(), t.clone(), Q(Lock(i)), fourth, h)
                            }
                        }
                        Spacer ()
                        button (d.clone(), t.clone(), Q(Shuffle), inner, h)
                    }
                }
                Spacer ()
                Text (
                    text: ${ hint(&d, tool) },
                    capacity: 126,
                    font_size: sm,
                    height: info,
                    paragraph: ParagraphStyle::label(),
                    text_color: ${ if d.problem().is_some() { palette(&d).coral } else { palette(&d).secondary } }
                )
                Spacer ()
                Row (gap: gap) {
                    button (d.clone(), t.clone(), Q(Listen), h, h)
                    button (d.clone(), t.clone(), Q(Done(false)), confirm, h)
                    button (d.clone(), t.clone(), Q(Done(true)), confirm, h)
                }
            } on Tap { }
        }
    }
}
fn hint(d: &EditorHandle, tool: Tool) -> String {
    if let Some(err) = d.problem() {
        return tr(d, err).into();
    }
    match tool {
        Stamp => format!(
            "{}   ·   {}   {}/{}",
            name(d, d.quick().pattern.instrument),
            pair(
                d,
                if d.quick().pattern.mask.is_some() {
                    ("自定义", "Custom")
                } else if d.quick().pattern.roll {
                    ("渐强", "Roll")
                } else {
                    ("欧几里得", "Euclidean")
                }
            ),
            d.quick().pattern.hits,
            d.quick().pattern.steps
        ),
        Groove => pair(
            d,
            ("只应用你调过的参数", "Only adjusted values will change"),
        )
        .into(),
        Vary => format!(
            "{}   {}   ·   {}",
            pair(d, ("版本", "Seed")),
            d.quick().seed.wrapping_add(1),
            pair(d, ("和弦不变", "Chord stays fixed"))
        ),
    }
}
