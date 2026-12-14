//! Same controls and input model, with larger targets and a two-row tray.
use super::*;

#[compose]
pub(super) fn phone_header(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 140, align: AlignItems::Center, gap: 6) {
            if ${ !d.focus_mode() } {
                button (d.clone(), t.clone(), Rename, 222, 116)
                button (d.clone(), t.clone(), New, 100, 116)
                button (d.clone(), t.clone(), Tab(Library), 100, 116)
                button (d.clone(), t.clone(), Undo, 100, 116)
                button (d.clone(), t.clone(), Redo, 100, 116)
                button (d.clone(), t.clone(), Language, 100, 116)
            } else {
                logo (d.clone(), 9)
                View (width: 16)
                button (d.clone(), t.clone(), Rename, 538, 116)
            }
            Spacer ()
            button (d.clone(), t.clone(), Theme, 100, 116)
            button (d.clone(), t.clone(), Focus, 100, 116)
            button (d.clone(), t.clone(), Play, 136, 118)
        }
    }
}

#[compose]
pub(super) fn phone_strip(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Row (height: 100, align: AlignItems::Center, gap: 4) {
            button (d.clone(), t.clone(), BarBy(false), 76, 100)
            Text (
                width: 96,
                height: 100,
                paragraph: ParagraphStyle::label(),
                text: ${ format!("{}/{}", d.score().page + 1, d.score().count()) },
                capacity: 10,
                font_size: 34,
                text_color: ${ palette(&d).text }
            )
            button (d.clone(), t.clone(), BarBy(true), 76, 100)
            button (d.clone(), t.clone(), Harmony, 172, 100)
            button (d.clone(), t.clone(), Reading, 166, 100)
            dial (d.clone(), t.clone(), Tempo, 294, 100)
            button (d.clone(), t.clone(), Beats, 112, 100)
            button (d.clone(), t.clone(), Scan, 92, 100)
        }
    }
}
#[compose]
pub(super) fn phone_panel(d: model!(Editor), t: model!(Transport)) -> Entity {
    ui! {
        Column (
            height: 540,
            padding: (16, 20),
            gap: 30,
            bg_color: ${ palette(&d).surface },
            border_radius: 40,
            align: AlignItems::Stretch
        ) {
            Row (height: 124, align: AlignItems::Center, gap: 12) {
                button (d.clone(), t.clone(), Tab(Sound), 102, 124)
                button (d.clone(), t.clone(), Tab(Layout), 102, 124)
                button (d.clone(), t.clone(), Tab(Files), 102, 124)
                button (d.clone(), t.clone(), Tab(Write), 102, 124)
                button (d.clone(), t.clone(), Tab(Select), 102, 124)
                button (d.clone(), t.clone(), Tab(Pane::Quick), 102, 124)
                Spacer ()
                match ${ d.pane() } {
                    Pane :: Select => {
                        button (d.clone(), t.clone(), Marquee, 114, 124)
                        button (d.clone(), t.clone(), CopyPads, 124, 124)
                        button (d.clone(), t.clone(), PastePads, 124, 124)
                    }
                    Pane :: Write => {
                        button (d.clone(), t.clone(), Tab(Guide), 112, 124)
                        button (d.clone(), t.clone(), Copy, 124, 124)
                    }
                    _ => {
                        button (d.clone(), t.clone(), Mute, 114, 124)
                        button (d.clone(), t.clone(), Split(false), 124, 124)
                        button (d.clone(), t.clone(), Split(true), 124, 124)
                    }
                }
            }
            match ${ d.pane() } {
                Pane :: Quick => {
                    quick_tray (d.clone(), t.clone(), true)
                }
                Pane :: Select => {
                    batch_panel (d.clone(), t.clone(), true)
                }
                Pane :: Write => {
                    write_panel (d.clone(), t.clone(), true)
                }
                Pane :: Library => {
                    Column (gap: 18, align: AlignItems::Stretch) {
                        Row (gap: 16) {
                            walk ${
                                let page = SHELVES[d.library_page()].clone();
                                page.start..page.end - 2
                            } with i by i {
                                button (
                                    d.clone(),
                                    t.clone(),
                                    Demo(i),
                                    if i < ENCORE { 536 } else { 352 },
                                    160
                                )
                            }
                        }
                        Row (gap: 16) {
                            walk ${
                                let end = SHELVES[d.library_page()].end;
                                end - 2..end
                            } with i by i {
                                button (d.clone(), t.clone(), Demo(i), 352, 160)
                            }
                            button (d.clone(), t.clone(), MoreSongs, 352, 160)
                        }
                    }
                }
                Pane :: Sound => {
                    Column (gap: 50, align: AlignItems::Stretch) {
                        Row (height: 144, align: AlignItems::Center, gap: 8) {
                            button (d.clone(), t.clone(), PadBy(false), 108, 124)
                            button (d.clone(), t.clone(), PadBy(true), 108, 124)
                            View (frame: (3, 68), bg_color: ${ palette(&d).line })
                            dial (d.clone(), t.clone(), Pitch, 350, 120)
                            Spacer ()
                            volume (d.clone(), 304, 44)
                            Text (
                                width: 132,
                                text: ${ format!("{}%", note(& d).gain) },
                                font_size: 42,
                                capacity: 10,
                                text_color: ${ palette(&d).secondary }
                            )
                        }
                        voices (d.clone(), t.clone(), true)
                    }
                }
                Pane :: Layout => {
                    Column (gap: 48, align: AlignItems::Stretch) {
                        Row (height: 130, align: AlignItems::Center, gap: 12) {
                            Text (
                                text: ${ tr(&d, "大小") },
                                font_size: 39,
                                capacity: 12,
                                text_color: ${ palette(&d).secondary }
                            )
                            dial (d.clone(), t.clone(), Weight, 368, 124)
                            Spacer ()
                            Text (
                                text: ${ tr(&d, "间距") },
                                font_size: 39,
                                capacity: 12,
                                text_color: ${ palette(&d).secondary }
                            )
                            dial (d.clone(), t.clone(), Gap, 392, 124)
                        }
                        Row (
                            height: 132,
                            align: AlignItems::Center,
                            gap: 46,
                            justify: JustifyContent::Center
                        ) {
                            button (d.clone(), t.clone(), Turn, 164, 132)
                            button (d.clone(), t.clone(), Orbit, 164, 132)
                            button (d.clone(), t.clone(), Delete, 164, 132)
                            View (frame: (3, 84), bg_color: ${ palette(&d).line })
                            button (d.clone(), t.clone(), Copy, 164, 132)
                            button (d.clone(), t.clone(), Drop, 164, 132)
                        }
                    }
                }
                Pane :: Files => {
                    Column (gap: 34, align: AlignItems::Stretch) {
                        Row (
                            height: 144,
                            gap: 20,
                            align: AlignItems::Center,
                            justify: JustifyContent::Center
                        ) {
                            button (d.clone(), t.clone(), Open, 257, 144)
                            button (d.clone(), t.clone(), SongRust, 257, 144)
                            button (d.clone(), t.clone(), Wave, 257, 144)
                            button (d.clone(), t.clone(), Tab(Guide), 257, 144)
                        }
                        Row (gap: 20) {
                            button (d.clone(), t.clone(), Rust, 252, 144)
                            button (d.clone(), t.clone(), SongBundle, 400, 144)
                            button (d.clone(), t.clone(), Bundle, 396, 144)
                        }
                    }
                }
                Pane :: Guide => {
                    Column (padding: (22, 0), gap: 18) {
                        walk ${ 0..4usize } with i by i {
                            Text (
                                text: ${
                                    tr(
                                        &d,
                                        [
                                            "琴键写音，0 休止，箭头延长",
                                            "上下调音高，左右调音量",
                                            "框选后拖动，或复制粘贴",
                                            "拖六点手柄交换，长按图标看名称",
                                        ][i],
                                    )
                                },
                                font_size: 42,
                                capacity: 120,
                                text_color: ${ palette(&d).text }
                            )
                        }
                    }
                }
            }
        }
    }
}
