//! One 24-unit drawing grid for the studio. Paths are parsed at compile time.
use crate::editor::Editor;
use crate::music::{Direction, Transport};
use crate::studio::Key;
use crate::theme::colors;
use mirui::prelude::*;
use mirui::render::command::{DrawCommand, LineCap, LineJoin, Paint};
use mirui::render::raster::FillRule;
use mirui::types::Transform;

macro_rules! outlines {
    ($($id:ident: $svg:literal),+ $(,)?) => {
        $(static $id: Path = path!($svg);)+
    };
}

outlines! {
    ZITHER:"M2 5Q12 2 22 5V19Q12 22 2 19Z M2 8H22M2 12H22M2 16H22 M8 7L6 9 M13 11L11 13 M18 15L16 17",
    PENCIL:"M4 16L16 4Q18 2 20 4Q22 6 20 8L8 20L3 21Z M14 6L18 10",
    CHEVRON:"M5 9L12 16L19 9",CLOSE:"M5 5L19 19M19 5L5 19",
    KEYS:"M3 4H21Q22 4 22 5V19Q22 20 21 20H3Q2 20 2 19V5Q2 4 3 4Z M7 4V12M9 4V12M15 4V12M17 4V12M8 12V20M16 12V20",
    BOX_SELECT:"M3 7V4Q3 3 4 3H7 M11 3H13 M17 3H20Q21 3 21 4V7 M3 11V13 M21 11V13 M3 17V20Q3 21 4 21H7 M11 21H13 M11 11L21 15L17 17L15 21Z",
    COPY_PADS:"M7 7V5Q7 3 9 3H19Q21 3 21 5V15Q21 17 19 17H17 M3 9Q3 7 5 7H15Q17 7 17 9V19Q17 21 15 21H5Q3 21 3 19Z",
    PASTE_PADS:"M8 5H6Q4 5 4 7V19Q4 21 6 21H18Q20 21 20 19V7Q20 5 18 5H16 M8 3H16V7H8Z M12 10V17 M9 14L12 17L15 14",
    MULTI:"M9 3H5Q3 3 3 5V9 M15 3H19Q21 3 21 5V9 M3 15V19Q3 21 5 21H9 M21 15V19Q21 21 19 21H15 M7 12L11 16L17 9",
    ALL_PADS:"M3 3H10V10H3Z M14 3H21V10H14Z M3 14H10V21H3Z M14 14H21V21H14Z",
    MATCHING:"M2 10V14 M5 6V18 M8 9V15 M10 12H14 M16 9V15 M19 6V18 M22 10V14",
    ADD_NOTE:"M3 5H9V19H3Z M14 5H21M14 19H21M17 8V16M13 12H21",
    REPLACE_NOTE:"M3 4H10V20H3Z M14 6L18 2L22 6 M18 2V17Q18 20 15 20H13",
    LONGER:"M3 7V17 M21 7V17 M7 12H21 M16 8L21 12L16 16",
    QUIETER:"M2 9H6L11 5V19L6 15H2Z M15 12H22",
    LOUDER:"M2 9H6L11 5V19L6 15H2Z M15 12H22 M18.5 8.5V15.5",
    NEW:"M5 20V5Q5 3 7 3H14L19 8V11 M14 3V8H19 M5 20Q5 21 7 21H11 M17 14V22 M13 18H21",
    LIBRARY:"M3 5V19 M7 5V19 M11 5V19 M15 5L21 18",
    FOLDER:"M3 17V6Q3 4 5 4H10L13 7H19Q21 7 21 9 M3 18L6 11H22L19 19Q19 20 17 20H5Q3 20 3 18Z",
    SAVE:"M12 3V15 M7 10L12 15L17 10 M3 15V19Q3 21 5 21H19Q21 21 21 19V15",
    EXPORT:"M12 15V3 M7 8L12 3L17 8 M6 10H5Q3 10 3 12V19Q3 21 5 21H19Q21 21 21 19V12Q21 10 19 10H18",
    UNDO:"M9 5L3 11L9 17 M3 11H13Q21 11 21 19",
    REDO:"M15 5L21 11L15 17 M21 11H11Q3 11 3 19",
    SUN:"M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12Z M12 2V4 M12 20V22 M2 12H4 M20 12H22 M5 5L6 6 M18 18L19 19 M5 19L6 18 M18 6L19 5",
    MOON:"M21 14A9 9 0 1 1 10 3A8 8 0 0 0 21 14Z",
    EXPAND:"M3 9V4Q3 3 4 3H9 M15 3H20Q21 3 21 4V9 M21 15V20Q21 21 20 21H15 M9 21H4Q3 21 3 20V15",
    RESTORE:"M8 3V8H3 M16 3V8H21 M8 21V16H3 M16 21V16H21",
    PLAY:"M6 4Q6 2 8 3L21 11Q23 12 21 13L8 21Q6 22 6 20Z",
    STOP:"M6 4H18Q20 4 20 6V18Q20 20 18 20H6Q4 20 4 18V6Q4 4 6 4Z",
    RIGHT:"M3 4V20 M7 12H21 M15 6L21 12L15 18",
    DOWN:"M4 3H20 M12 7V21 M6 15L12 21L18 15",
    LEFT:"M21 4V20 M17 12H3 M9 6L3 12L9 18",
    UP:"M4 21H20 M12 17V3 M6 9L12 3L18 9",
    PLUS:"M5 12H19 M12 5V19", MINUS:"M5 12H19",
    PREV:"M15 5L8 12L15 19", NEXT:"M9 5L16 12L9 19",
    COPY:"M8 5V4Q8 2 10 2H20Q22 2 22 4V14Q22 16 20 16H19 M3 10Q3 8 5 8H14Q16 8 16 10V20Q16 22 14 22H5Q3 22 3 20Z M6 15H13 M9.5 11.5V18.5",
    DROP:"M3 4H21V20H3Z M8 12H16",
    MIX:"M3 6H6 M10 6H21 M3 12H14 M18 12H21 M3 18H7 M11 18H21 M6 6A2 2 0 1 0 10 6A2 2 0 1 0 6 6Z M14 12A2 2 0 1 0 18 12A2 2 0 1 0 14 12Z M7 18A2 2 0 1 0 11 18A2 2 0 1 0 7 18Z",
    LAYOUT:"M5 3H19Q21 3 21 5V19Q21 21 19 21H5Q3 21 3 19V5Q3 3 5 3Z M11 3V21 M11 12H21",
    HELP:"M2.5 12A9.5 9.5 0 1 0 21.5 12A9.5 9.5 0 1 0 2.5 12Z M9 9C9 5 16 5 15 9Q15 11 12 12V13 M12 17V17.3",
    LOUD:"M3 9H7L12 5V19L7 15H3Z M16 9Q19 12 16 15 M19 6Q25 12 19 18",
    MUTED:"M3 9H7L12 5V19L7 15H3Z M16 10L21 15 M16 15L21 10",
    SEQUENCE:"M4 7H8Q10 7 10 9V15Q10 17 8 17H4Q2 17 2 15V9Q2 7 4 7Z M16 7H20Q22 7 22 9V15Q22 17 20 17H16Q14 17 14 15V9Q14 7 16 7Z",
    CHORD:"M7 4Q7 2 9 2H15Q17 2 17 4V8Q17 10 15 10H9Q7 10 7 8Z M7 16Q7 14 9 14H15Q17 14 17 16V20Q17 22 15 22H9Q7 22 7 20Z",
    DELETE:"M3 6H21 M9 6V3H15V6 M5 6L6 20Q6 21 8 21H16Q18 21 18 20L19 6 M10 10V17 M14 10V17",
    TURN:"M4 10V4H10 M4 4L11 11 M20 14V20H14 M20 20L13 13 M15 3H21V9 M3 15V21H9",
    ORBIT:"M19 3V8H14 M5 21V16H10 M19 8A8 8 0 0 0 4 10 M5 16A8 8 0 0 0 20 14",
    PIANO:"M4 5H20Q22 5 22 7V17Q22 19 20 19H4Q2 19 2 17V7Q2 5 4 5Z M9 5V19 M15 5V19 M7 6V12H9 M13 6V12H15",
    NYLON:"M16 5L19 2L22 5L19 8Z M18 6L12 12 M14 10Q11 5 8 10Q8 12 5 12C0 13 3 22 9 21Q12 21 12 18Q12 16 15 16Q20 13 14 10Z M9 15L10 14 M5 16L8 19",
    TINES:"M3 6H21V18H3Z M3 10H21 M7 13V18 M12 13V18 M17 13V18 M6 8H7 M10 8H11",
    BASS:"M6 4L18 2V11L15 14V22H9V14L6 11Z M4 6H6 M4 10H6 M18 5H20 M18 9H20 M10 7V12 M14 6V12",
    STRINGS:"M12 2V14 M10 3H14 M11 7Q6 5 7 10C11 13 4 14 6 18Q7 21 12 20Q17 21 18 18C20 14 13 13 17 10Q18 5 13 7 M10 16H14 M12 20V22",
    DRIVE:"M18 6L21 3 M17 4L20 7 M18 6L10 14 M14 10L10 7L9 12L2 14L10 22L12 16L18 15Z M6 15L9 18",
    WAND:"M3 18L14 7L17 10L6 21Z M11 10L14 13 M6 3V9 M3 6H9 M19 2V6 M17 4H21 M19 14V20 M16 17H22",
    PICK:"M5 3L20 13L13 14L9 21Z",
    DRAW:"M4 16L16 4Q18 2 20 4Q22 6 20 8L8 20L3 21Z M14 6L18 10 M4 16L8 20",
    ERASE:"M3 13L14 2L22 10L11 21H9L3 15Z M8 8L16 16 M11 21H22",
    LEVEL:"M3 21V19 M8 21V14 M13 21V9 M18 21V5 M3 12L12 3",
    KIT:"M7 15A5 5 0 1 0 17 15A5 5 0 1 0 7 15Z M9 19L7 22 M15 19L17 22 M8 5H16V8H8Z M1 6L5 4 M3 5V19 M20 8V19 M18 7H22 M18 10H22",
    NOTES:"M8 17V6L20 3V14 M8 10L20 7 M2 18A3 2.5 0 1 0 8 18A3 2.5 0 1 0 2 18Z M14 15A3 2.5 0 1 0 20 15A3 2.5 0 1 0 14 15Z",
    TOM:"M3 6Q12 2 21 6V18Q12 22 3 18Z M3 6Q12 10 21 6 M3 15Q12 19 21 15 M7 11V14 M17 11V14",
    RIM:"M3 14C3 9 21 9 21 14C21 19 3 19 3 14Z M3 14V18Q12 24 21 18V14 M5 14L19 3 M7 5L10 9",
    CLAP:"M3 15L7 12L9 14L12 8Q14 6 15 9L13 14L18 10Q20 10 19 13L15 19L10 22Z M5 6L7 9 M11 2V5 M17 3L16 5 M22 7L20 8",
    CRASH:"M2 14L8 10Q9 6 13 8L22 7Q19 11 12 13Q5 16 2 14Z M12 13V20 M8 22L12 19L16 22 M10 5L9 2 M15 5L17 2",
    KICK:"M3 11A9 9 0 1 0 21 11A9 9 0 1 0 3 11Z M6 18L3 22 M18 18L21 22 M12 21V14 M10 12A2 2 0 1 0 14 12A2 2 0 1 0 10 12Z",
    SNARE:"M3 11Q12 8 21 11V19Q12 22 3 19Z M3 12L8 19L12 12L16 19L21 12 M4 3L12 7L20 3",
    HAT:"M12 3V20 M4 10L12 7L20 10Z M3 13H21 M8 21L12 19L16 21",
    CODE:"M7 6L2 12L7 18 M17 6L22 12L17 18 M14 4L10 20",
    WAVE:"M2 10V14 M6 6V18 M10 2V22 M14 8V16 M18 5V19 M22 10V14",
    SONG:"M2 7L12 2L22 7L12 12Z M2 12L12 17L22 12 M2 17L12 22L22 17",
    VM:"M3 7L12 2L21 7V17L12 22L3 17Z M3 7L12 12L21 7 M12 12V22",
    SCORE:"M10 17V6L20 4V15 M10 9L20 7 M10 17A3.5 3 0 1 1 3 17A3.5 3 0 1 1 10 17 M20 15A3 3 0 1 1 14 15A3 3 0 1 1 20 15",
}

#[component]
pub struct Glyph {
    pub key: Key,
    pub d: model!(Editor),
    pub t: model!(Transport),
}

static VOICES: [&Path; crate::music::Instrument::ALL.len()] = [
    &PIANO, &NYLON, &TINES, &BASS, &STRINGS, &DRIVE, &KICK, &SNARE, &HAT, &ZITHER, &TOM, &RIM,
    &CLAP, &CRASH,
];

#[view(component=Glyph,priority=70)]
pub fn symbol(
    glyph: component!(),
    desk: model!(
        component.d,
        watch(
            score, selected, light, can_undo, can_redo, pane, focus_mode, hot, draft, insert,
            marks, box_armed, clipboard
        )
    ),
    clock: model!(component.t, watch(running)),
    paint: paint!(),
) {
    use Key::*;
    let theme = colors(desk.light);
    let selecting = desk.pane == crate::editor::Pane::Select;
    let muted = if selecting {
        !desk.marks.is_empty()
            && desk
                .marks
                .iter()
                .all(|&id| desk.score.sound(id).is_some_and(|s| s.muted))
    } else {
        desk.score.sound(desk.selected).is_some_and(|s| s.muted)
    };
    let key = glyph.key;
    let path = match key {
        New => &NEW,
        Tab(crate::editor::Pane::Quick) => &WAND,
        Q(op) => {
            use crate::editor::quick::Op;
            use crate::score::pattern::Brush;
            match op {
                Op::Paint(Brush::Draw) => &DRAW,
                Op::Paint(Brush::Erase) => &ERASE,
                Op::Paint(Brush::Level) => &LEVEL,
                Op::Paint(Brush::Melody) => &NOTES,
                Op::Paint(Brush::Pick) => &PICK,
                Op::Kit(inst) => VOICES[inst as usize],
                Op::Adjust(_, n) => {
                    if n > 0 {
                        &PLUS
                    } else {
                        &MINUS
                    }
                }
                Op::Listen => {
                    if clock.running {
                        &STOP
                    } else {
                        &PLAY
                    }
                }
                _ => return,
            }
        }
        Tab(crate::editor::Pane::Write) => &KEYS,
        Tab(crate::editor::Pane::Select) => &MULTI,
        Degree(_) => return,
        Insertion => {
            if desk.insert {
                &ADD_NOTE
            } else {
                &REPLACE_NOTE
            }
        }
        Lengthen => &LONGER,
        Octave(n) => {
            if n > 0 {
                &PLUS
            } else {
                &MINUS
            }
        }
        Similar => &MATCHING,
        Marquee => &BOX_SELECT,
        CopyPads => &COPY_PADS,
        PastePads => &PASTE_PADS,
        AllPads => &ALL_PADS,
        ClearMarks => &CLOSE,
        Level(n) => {
            if n > 0 {
                &LOUDER
            } else {
                &QUIETER
            }
        }
        Tab(crate::editor::Pane::Library) => &LIBRARY,
        Open => &FOLDER,
        Save => &SAVE,
        Tab(crate::editor::Pane::Files) => &EXPORT,
        Undo => &UNDO,
        Redo => &REDO,
        Theme => {
            if desk.light {
                &MOON
            } else {
                &SUN
            }
        }
        Focus => {
            if desk.focus_mode {
                &RESTORE
            } else {
                &EXPAND
            }
        }
        Play => {
            if clock.running {
                &STOP
            } else {
                &PLAY
            }
        }
        Scan => match desk.score.direction {
            Direction::Right => &RIGHT,
            Direction::Down => &DOWN,
            Direction::Left => &LEFT,
            Direction::Up => &UP,
        },
        Step(_, v) => {
            if v > 0 {
                &PLUS
            } else {
                &MINUS
            }
        }
        PadBy(f) | BarBy(f) => {
            if f {
                &NEXT
            } else {
                &PREV
            }
        }
        Copy => &COPY,
        Drop => &DROP,
        Tab(crate::editor::Pane::Sound) => &MIX,
        Tab(crate::editor::Pane::Layout) => &LAYOUT,
        Tab(crate::editor::Pane::Guide) => &HELP,
        Mute => {
            if muted {
                &MUTED
            } else {
                &LOUD
            }
        }
        Split(together) => {
            if desk.score.direction.vertical() != together {
                &CHORD
            } else {
                &SEQUENCE
            }
        }
        Delete => &DELETE,
        Turn => &TURN,
        Orbit => &ORBIT,
        Bank(true) => &KIT,
        Bank(false) => &NOTES,
        Voice(i) => VOICES[i],
        Demo(i) => {
            const LEADS: [usize; crate::score::songs::TITLES.len()] =
                [0, 1, 5, 3, 9, 2, 3, 4, 5, 7, 8, 11, 6, 10];
            VOICES[LEADS[i]]
        }
        MoreSongs => &NEXT,
        Rename => &PENCIL,
        Rust => &CODE,
        Bundle => &VM,
        SongBundle => &SONG,
        Wave => &WAVE,
        SongRust => &SCORE,
        Harmony => &CHEVRON,
        Dismiss | CloseReading => &CLOSE,
        Listen(mode) => {
            if desk
                .draft
                .as_ref()
                .is_some_and(|p| p.listening == Some(mode))
            {
                &STOP
            } else {
                &PLAY
            }
        }
        Reading | ReadAs(_) | Numerals(_) | Reference(_) | Language | Beats | Bar(_) | Root(_)
        | Kind(_) | Commit(_) => return,
    };
    let empty = selecting
        && desk.marks.is_empty()
        && matches!(
            key,
            Mute | Level(_)
                | CopyPads
                | ClearMarks
                | Voice(_)
                | Step(crate::studio::Dial::Pitch, _)
        );
    let color = if (key == PastePads && desk.clipboard.is_none())
        || empty
        || !key.enabled(&desk.score, desk.selected, desk.can_undo, desk.can_redo)
    {
        theme.disabled
    } else if key == Play {
        theme.canvas
    } else if let Demo(i) = key {
        [theme.primary, theme.violet, theme.coral, theme.pink][i % 4]
    } else if let Voice(i) = key {
        theme.voice(crate::music::Instrument::ALL[i])
    } else if matches!(key, Delete | Drop) || key == Mute && muted {
        theme.coral
    } else if matches!(key,Tab(p) if desk.pane==p)
        || key == Marquee && desk.box_armed
        || desk.hot == Some(key)
        || matches!(
            key,
            MoreSongs | Rename | Split(_) | Bundle | SongBundle | Harmony | Listen(_)
        )
    {
        theme.primary
    } else {
        theme.text
    };
    let r = paint.rect();
    let scale = r.w.min(r.h) / 24;
    let transform = paint
        .transform()
        .compose(&Transform::translate(
            r.x + r.w / 2 - scale * 12,
            r.y + r.h / 2 - scale * 12,
        ))
        .compose(&Transform::scale(scale, scale));
    let ink = Paint::Color(color.into());
    if matches!(key, Play | Listen(_)) {
        paint.draw(&DrawCommand::FillPath {
            path,
            transform,
            paint: &ink,
            opa: 255,
            fill_rule: FillRule::EvenOdd,
        });
    } else {
        paint.draw(&DrawCommand::StrokePath {
            path,
            transform,
            paint: &ink,
            width: Fixed::from_f32(1.85),
            opa: 255,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            miter_limit: Fixed::from_int(4),
            dash: &[],
        });
    }
}
