//! Export one visible bar as editable Rust. No runtime score decoder needed.
use crate::score::{Content, Node, Score};
use std::fmt::Write;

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
            let color = crate::print::accent(s.instrument);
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
            } else {
                writeln!(
                    out,
                    "{pad}    Voice::instrument(Instrument::{:?}, {}, {}),",
                    s.instrument, s.pitch, s.gain
                )
                .unwrap();
            }
            writeln!(out, "{pad}]").unwrap();
        }
    }
}
pub fn rust_bar(score: &Score, lap: u32) -> String {
    let mut out = String::from(
        "// Reflow 0.5 / Mirui 0.61.2. A frozen bar, including the current orbit phase.\n\
// Install default widgets, default systems and an AudioPlugin before calling mount.\n\
use mirui::prelude::*;\n\
use reflow::music::{self, Direction, Measure, TransportHandle};\n\
#[allow(unused_imports)]\nuse reflow::music::{Instrument, Voice};\n\n\
pub fn mount<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {\n    let clock = music::install(app);\n",
    );
    writeln!(
        out,
        "    clock.configure({}, {}, Direction::{:?});",
        score.bpm, score.beats, score.direction
    )
    .unwrap();
    out.push_str("    let root = app.spawn_root().id();\n    app.compose(root, bar());\n    clock.start();\n    clock\n}\n\n#[compose]\nfn bar() {\n    ui! {\n        Row (frame: (1120, 338), align: AlignItems::Stretch) [Measure] {\n");
    emit(score.active(), score, lap, 3, false, &mut out);
    out.push_str("        }\n    };\n}\n");
    out
}

#[cfg(feature = "compiler")]
pub(crate) fn module_source(score: &Score, lap: u32) -> String {
    let mut out = format!(
        r#"use mirui::prelude::*;
use reflow::{{Meter, Note}};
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
