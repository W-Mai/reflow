//! The MODULE remains playable by MirVM alone. A META entry retains the
//! editable source, even for rests and orbit groups erased by compilation.
use super::{Meter, Note};
use crate::{
    harmony::Chord,
    music::{Direction, Instrument, Sound},
    score::{BOARD, Content, MAX_BYTES, Node, Score},
};
use mirui::{
    prelude::*,
    ui::{Children, Style},
};
use mirx::{ChunkType, Document, meta::MetaValueRef};

const SOURCE: &str = "reflow.score.v1";

#[cfg(feature = "compiler")]
pub(super) fn encode(bytes: Vec<u8>, score: &Score, lap: u32) -> Result<Vec<u8>, String> {
    use mirx::{
        document::EncodeOptions,
        meta::{Meta, MetaEntry},
    };
    fn order(n: &mut Node, lap: u32) {
        if let Content::Group {
            children, orbit, ..
        } = &mut n.content
        {
            if *orbit {
                let amount = lap as usize % children.len();
                children.rotate_left(amount);
            }
            for child in children {
                order(child, lap);
            }
        }
    }
    let mut bar = Score {
        root: score.active().clone(),
        bars: vec![],
        chords: vec![score.chord()],
        track: None,
        page: 0,
        version: score.version,
        bpm: score.bpm,
        beats: score.beats,
        gap: score.gap,
        direction: score.direction,
    };
    order(&mut bar.root, lap);
    let mut meta = Meta::default();
    meta.push(MetaEntry::text(
        SOURCE,
        serde_json::to_string(&bar).map_err(|e| e.to_string())?,
    ))
    .map_err(|e| format!("{e:?}"))?;
    let mut doc = Document::open(&bytes).map_err(|e| format!("{e:?}"))?;
    doc.push_meta(&meta).map_err(|e| format!("{e:?}"))?;
    doc.encode(&EncodeOptions::default())
        .map_err(|e| format!("{e:?}"))
}

/// One editable measure. Legacy modules preserve the rendered order but
/// contain no chord, original muted notes or orbit flags.
#[derive(serde::Serialize)]
pub struct ImportedBar {
    pub score: Score,
    pub legacy: bool,
}

/// Open a trusted Reflow MIRX. Old modules have to be mounted to recover
/// their static widget tree. Use a separate worker for browser imports.
pub fn open_score(bytes: Vec<u8>) -> Result<ImportedBar, String> {
    if bytes.len() > MAX_BYTES {
        return Err("MIRX exceeds the project limit".into());
    }
    let doc = Document::open(&bytes).map_err(|e| format!("{e:?}"))?;
    for chunk in doc.chunks_of_type(ChunkType::META) {
        let meta = chunk.meta().map_err(|e| format!("{e:?}"))?;
        if let Some(entry) = meta.get_first(SOURCE) {
            let MetaValueRef::Text(text) = entry.value else {
                return Err("Invalid Reflow source".into());
            };
            let score = Score::from_json(text)?;
            if score.count() != 1 {
                return Err("Expected one measure".into());
            }
            mirvm::Module::from_mirx(bytes).map_err(|e| format!("{e:?}"))?;
            return Ok(ImportedBar {
                score,
                legacy: false,
            });
        }
    }
    recover(bytes)
        .map(|score| ImportedBar {
            score,
            legacy: true,
        })
        .ok_or_else(|| "No editable Reflow tree".into())
}

fn recover(bytes: Vec<u8>) -> Option<Score> {
    use mirui::{app::plugins::AudioPlugin, audio::SilentAudioSink};
    let mut app = App::headless(BOARD.0 as u16, BOARD.1 as u16);
    app.with_default_widgets()
        .with_default_systems()
        .add_plugin(AudioPlugin::new(SilentAudioSink::default(), &crate::BANK));
    let clock = super::install(&mut app);
    let parent = app.spawn_root().id();
    let _mounted = super::mount(&mut app, parent, bytes).ok()?;
    clock.stop();
    app.advance_ms(48);
    let w = &app.world;
    let meters = w.query::<Meter>();
    let mut iter = meters.iter();
    let (entity, meter) = iter.next()?;
    if iter.next().is_some() {
        return None;
    }
    let &[child] = w.get::<Children>(entity)?.0.as_slice() else {
        return None;
    };
    let mut gap = None;
    let root = read_node(w, child, &mut 0, &mut gap, 0)?;
    let score = Score {
        version: 1,
        bpm: meter.bpm,
        beats: meter.beats,
        gap: gap.unwrap_or(8),
        direction: match meter.direction {
            0 => Direction::Right,
            1 => Direction::Down,
            2 => Direction::Left,
            3 => Direction::Up,
            _ => return None,
        },
        root,
        bars: vec![],
        chords: vec![Chord::default()],
        track: None,
        page: 0,
    };
    score.validate().ok()?;
    Some(score)
}

fn read_node(
    world: &mirui::ecs::World,
    e: Entity,
    counter: &mut u32,
    gap: &mut Option<u8>,
    depth: usize,
) -> Option<Node> {
    if depth > 10 || *counter >= 127 {
        return None;
    }
    *counter += 1;
    let id = *counter;
    let layout = &world.get::<Style>(e)?.layout;
    let weight = u8::try_from(layout.grow.to_int()).ok()?;
    let nodes = &world.get::<Children>(e)?.0;
    let content = if nodes.is_empty() {
        let sound = if let Some(n) = world.get::<Note>(e) {
            Sound {
                gain: n.gain,
                ..Sound::new(*Instrument::ALL.get(n.instrument as usize)?, n.pitch)
            }
        } else {
            Sound {
                muted: true,
                ..Sound::new(Instrument::Bell, 60)
            }
        };
        Content::Pad(sound)
    } else {
        if nodes.len() > 127 || world.get::<Note>(e).is_some() {
            return None;
        }
        let column = match layout.direction {
            FlexDirection::Row => false,
            FlexDirection::Column => true,
            _ => return None,
        };
        let Dimension::Px(px) = layout.row_gap else {
            return None;
        };
        let space = u8::try_from(px.to_int()).ok()?;
        if layout.row_gap != layout.column_gap || *gap.get_or_insert(space) != space {
            return None;
        }
        let children = nodes
            .iter()
            .map(|&child| read_node(world, child, counter, gap, depth + 1))
            .collect::<Option<Vec<_>>>()?;
        Content::Group {
            children,
            column,
            orbit: false,
        }
    };
    let node = Node {
        id,
        weight,
        content,
        degree: None,
    };
    let (w, h) = node.minimum(gap.unwrap_or(8));
    (layout.min_width == Dimension::px(w) && layout.min_height == Dimension::px(h)).then_some(node)
}
