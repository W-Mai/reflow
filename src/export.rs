//! Export one visible bar as editable Rust. No runtime score decoder needed.
use crate::score::{Content, Node, Score};
use mirui::prelude::Color;
use std::fmt::Write;

pub(crate) const fn rgb(hex: u32) -> Color {
    Color::rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub(crate) const INK: [Color; crate::music::Instrument::ALL.len()] = [
    rgb(0x69daff),
    rgb(0xae94ff),
    rgb(0x72aaff),
    rgb(0x829aff),
    rgb(0xf686e3),
    rgb(0xff84a1),
    rgb(0xf094b3),
    rgb(0xc2aeff),
    rgb(0xa0d0fc),
    rgb(0xe0b4ff),
    rgb(0x8f9fff),
    rgb(0x52d2ff),
    rgb(0xff91e1),
    rgb(0xc7ddff),
];

fn emit(n: &Node, score: &Score, lap: u32, depth: usize, vm: bool, out: &mut String) {
    let pad = "    ".repeat(depth);
    let (w, h) = n.minimum(score.gap);
    let flex = format!("grow: {}, min_width: {w}, min_height: {h}", n.weight);
    match &n.content {
        Content::Group {
            column, children, ..
        } => {
            let layout = if *column { "Column" } else { "Row" };
            writeln!(
                out,
                "{pad}{layout} ({flex}, gap: {}, align: AlignItems::Stretch) {{",
                score.gap
            )
            .unwrap();
            for key in n.keys(lap) {
                let c = children.iter().find(|c| c.key() == key).unwrap();
                emit(c, score, lap, depth + 1, vm, out);
            }
            writeln!(out, "{pad}}}").unwrap();
        }
        Content::Pad(s) if s.muted => writeln!(out, "{pad}Spacer ({flex})").unwrap(),
        Content::Pad(s) => {
            let color = INK[s.instrument as usize];
            writeln!(out, "{pad}View ({flex}, border_radius: 12,").unwrap();
            writeln!(
                out,
                "{pad}      bg_color: Color::rgb({}, {}, {})) [",
                color.r, color.g, color.b
            )
            .unwrap();
            if vm {
                writeln!(
                    out,
                    "{pad}    Note {{ instrument: {}u8, pitch: {}u8, gain: {}u8 }},",
                    s.instrument as u8, s.pitch, s.gain
                )
                .unwrap();
                if !s.feel.straight() {
                    writeln!(
                        out,
                        "{pad}    Timing {{ swing: {}u8, human: {}u8, repeats: {}u8 }},",
                        s.feel.swing, s.feel.human, s.feel.repeats
                    )
                    .unwrap();
                }
            } else {
                let feel = if s.feel.straight() {
                    String::new()
                } else {
                    format!(
                        ".with_feel({}, {}, {})",
                        s.feel.swing, s.feel.human, s.feel.repeats
                    )
                };
                writeln!(
                    out,
                    "{pad}    Voice::instrument(Instrument::{:?}, {}, {}){feel},",
                    s.instrument, s.pitch, s.gain
                )
                .unwrap();
            }
            writeln!(out, "{pad}]").unwrap();
        }
    }
}
pub fn rust_bar(score: &Score, lap: u32) -> String {
    let mut out = format!(
        r#"// Reflow / Mirui 0.61.2 | Bar {} | {} | {} BPM | {}/4 | fixed orbit order
// SDK: save as player/src/bar.rs, then run: cargo run -- --rust out.wav
// App: install default widgets, systems and AudioPlugin, then call mount(app).
// Existing transport: attach(app, parent, &clock) once, then clock.start().
use mirui::prelude::*;
use reflow::music::{{self, Direction, Measure, TransportHandle}};
#[allow(unused_imports)]
use reflow::music::{{Instrument, Voice}};

pub fn mount<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {{
    let clock = music::install(app);
    let root = app.spawn_root().id();
    attach(app, root, &clock);
    clock.start();
    clock
}}

pub fn attach<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>, parent: Entity, clock: &TransportHandle) {{
    clock.configure({}, {}, Direction::{:?});
    app.compose(parent, bar());
}}

#[compose]
fn bar() {{
    ui! {{
        Row (frame: (1120, 338), align: AlignItems::Stretch) [Measure] {{
"#,
        score.page + 1,
        score.chord().symbol(),
        score.bpm,
        score.beats,
        score.bpm,
        score.beats,
        score.direction
    );
    emit(score.active(), score, lap, 3, false, &mut out);
    out.push_str("        }\n    };\n}\n");
    out
}

#[cfg(feature = "compiler")]
pub(crate) fn module_source(score: &Score, lap: u32) -> String {
    let mut out = format!(
        r#"use mirui::prelude::*;
use reflow::{{Meter, Note}};
use groove::Timing;
#[compose(export)]
pub fn bar() -> Entity {{
    ui! {{
        Row (frame: (1120, 338), align: AlignItems::Stretch) [
            Meter {{ bpm: {}u16, beats: {}u8, direction: {}u8 }}
        ] {{
"#,
        score.bpm, score.beats, score.direction as u8
    );
    emit(score.active(), score, lap, 3, true, &mut out);
    out.push_str("        }\n    }\n}\n");
    out
}
