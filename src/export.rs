//! Lower validated score data to MirCC input for each executable module.
#[cfg(feature = "compiler")]
use crate::score::{Content, Node, Score};
use mirui::prelude::Color;
#[cfg(feature = "compiler")]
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

#[cfg(feature = "compiler")]
fn emit(n: &Node, score: &Score, lap: u32, depth: usize, out: &mut String) {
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
                emit(c, score, lap, depth + 1, out);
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
            writeln!(
                out,
                "{pad}    Note {{ instrument: {}u8, pitch: {}u8, gain: {}u8, swing: {}u8, human: {}u8, repeats: {}u8 }},",
                s.instrument as u8, s.pitch, s.gain, s.feel.swing, s.feel.human, s.feel.repeats
            )
            .unwrap();
            writeln!(out, "{pad}]").unwrap();
        }
    }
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
    emit(score.active(), score, lap, 3, &mut out);
    out.push_str("        }\n    }\n}\n");
    out
}
