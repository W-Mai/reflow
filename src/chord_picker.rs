//! Compare two readings of the same bar without changing the document.
use super::*;
use Change::{Remap, Replace};
pub(super) fn target(d: &EditorHandle) -> Chord {
    d.draft()
        .map_or_else(|| d.score().chord(), |draft| draft.target)
}

// Compare a few actual pitches rather than a synthetic major triad. Omit
// repeats, rests and drums; the listen buttons play the complete arrangement.
fn example(d: &EditorHandle, mode: Change) -> String {
    fn pairs(a: &crate::score::Node, b: &crate::score::Node, notes: &mut Vec<(u8, u8)>) {
        if notes.len() == 3 {
            return;
        }
        if let (Some(x), Some(y)) = (a.sound(), b.sound()) {
            if x.instrument.pitched()
                && !x.muted
                && x.gain != 0
                && !notes.contains(&(x.pitch, y.pitch))
            {
                notes.push((x.pitch, y.pitch));
            }
        } else {
            for (x, y) in a.children().iter().zip(b.children()) {
                pairs(x, y, notes);
            }
        }
    }
    let Some(draft) = d.draft() else {
        return String::new();
    };
    let score = d.score();
    let mut notes = Vec::new();
    pairs(score.active(), &draft.mapped, &mut notes);
    if notes.is_empty() {
        return tr(d, "无旋律音").into();
    }
    notes
        .into_iter()
        .map(|(a, b)| {
            let view = d.notation();
            let chord = if mode == Replace && view.mode == Mode::Letters {
                score.chord()
            } else {
                draft.target
            };
            view.label(&score, chord, if mode == Remap { b } else { a }, true)
        })
        .collect::<Vec<_>>()
        .join("    ")
}

#[compose]
fn choice(d: model!(Editor), t: model!(Transport), mode: Change, phone: bool) -> Entity {
    let (w, h, play, size, text, gap) = if phone {
        (508, 136, 124, 38, 48, 16)
    } else {
        (300, 48, 48, 16, 22, 8)
    };
    let confirm = w - play - gap;
    ui! {
        Column (width: w, gap: gap, align: AlignItems::Stretch) {
            Text (
                text: ${ tr(&d, if mode == Remap { "音符跟随新和弦" } else { "保留现有音高" }) },
                capacity: 44,
                height: text,
                font_size: size,
                paragraph: ParagraphStyle::label(),
                text_color: ${ palette(&d).secondary }
            )
            Text (
                text: ${ example(&d, mode) },
                height: text,
                font_size: size,
                capacity: 50,
                paragraph: ParagraphStyle::label(),
                text_color: ${ if mode == Remap { palette(&d).primary } else { palette(&d).text } }
            )
            Row (gap: gap, align: AlignItems::Center) {
                button (d.clone(), t.clone(), Listen(mode), play, h)
                button (d.clone(), t.clone(), Commit(mode), confirm, h)
            }
        }
    }
}

#[compose]
pub(super) fn picker(d: model!(Editor), t: model!(Transport), phone: bool) -> Entity {
    let (w, h, pad, gap, head, sz, from, root, kind, row) = if phone {
        (1120, 1144, 40, 16, 116, 54, 40, 160, 248, 124)
    } else {
        (664, 438, 24, 8, 44, 26, 17, 96, 148, 42)
    };
    let x = (1200 - w) / 2;
    let space = if phone { 24 } else { 16 };
    let divider = if phone { 3 } else { 1 };
    ui! {
        Stack (style: StylePreset::OVERLAY) {
            View (style: StylePreset::OVERLAY, bg_color: Color::rgba(4, 8, 24, 148)) on Tap { Dismiss.activate(&d, &t); }
            Column (
                left: x,
                top: ${ (d.viewport_height() - h) / 2 },
                frame: (w, h),
                padding: (pad, pad),
                border_radius: pad,
                bg_color: ${ palette(&d).surface },
                align: AlignItems::Stretch
            ) {
                Row (height: head, gap: space, align: AlignItems::Center) {
                    Text (
                        text: ${ format!("{}  {:02}", tr(& d, "小节"), d.score().page + 1) },
                        capacity: 18,
                        font_size: from,
                        text_color: ${ palette(&d).secondary }
                    )
                    Text (
                        text: ${ format!("{}  >  {}", d.score().chord().symbol(), target(& d).symbol()) },
                        capacity: 30,
                        font_size: sz,
                        text_color: ${ palette(&d).text }
                    )
                    Spacer ()
                    Text (
                        text: ${ note_picker::tones(&d, target(&d)) },
                        capacity: 36,
                        font_size: from,
                        text_color: ${ palette(&d).primary }
                    )
                    button (d.clone(), t.clone(), Dismiss, head, head)
                }
                Spacer ()
                Column (gap: gap) {
                    walk ${ 0..2u8 } with r by r {
                        Row (gap: gap) {
                            walk ${ 0..6u8 } with i by i {
                                button (d.clone(), t.clone(), Root(r * 6 + i), root, row)
                            }
                        }
                    }
                }
                Spacer ()
                Column (gap: gap) {
                    walk ${ 0..2usize } with r by r {
                        Row (gap: gap) {
                            walk ${ 0..4usize } with i by i {
                                button (
                                    d.clone(),
                                    t.clone(),
                                    Kind(Quality::ALL[r * 4 + i]),
                                    kind,
                                    row
                                )
                            }
                        }
                    }
                }
                Spacer ()
                View (height: divider, bg_color: ${ palette(&d).line })
                Spacer ()
                Row (gap: space) {
                    choice (d.clone(), t.clone(), Replace, phone)
                    choice (d.clone(), t.clone(), Remap, phone)
                }
            } on Tap { }
        }
    }
}
