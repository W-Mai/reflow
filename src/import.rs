//! Each MODULE is one playable measure. A META entry retains the
//! editable source, even for rests and orbit groups erased by compilation.
use super::{Meter, Note};
use crate::{
    harmony::Chord,
    music::{Direction, Instrument, Sound},
    score::{BOARD, Content, MAX_BARS, Node, Score},
};
use mirui::{
    prelude::*,
    ui::{Children, Style},
};
use mirvm::Module;
use mirx::{ChunkType, Document, document::OpenOptions, meta::MetaValueRef, reader::PayloadLimits};

pub(super) const SOURCE: &str = "reflow.score.v1";
pub(super) const SONG: &str = "reflow.song.v1";
/// Includes bytecode for up to 16 bars. The editable JSON has its own smaller limit.
pub const MAX_MIRX_BYTES: usize = 4 * 1024 * 1024;
// A full score exceeds the embedded 64 KiB META and 128 KiB decoded limits.
// Budget the JSON and one owned META entry.
const LIMITS: PayloadLimits = PayloadLimits::EMBEDDED
    .with_max_meta_bytes(crate::score::MAX_BYTES + SOURCE.len())
    .with_max_decoded_bytes(crate::score::MAX_BYTES + 1024);

#[cfg(feature = "compiler")]
pub(super) fn snapshot(score: &Score, lap: u32) -> Score {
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
        title: score.title.clone(),
        page: 0,
        version: score.version,
        bpm: score.bpm,
        beats: score.beats,
        gap: score.gap,
        direction: score.direction,
    };
    order(&mut bar.root, lap);
    bar
}

#[cfg(feature = "compiler")]
pub(super) fn encode(mut score: Score, key: &str) -> Result<Vec<u8>, String> {
    use mirui::api::NativeApi;
    use mirx::{
        document::EncodeOptions,
        meta::{Meta, MetaEntry},
    };
    let text = serde_json::to_string(&score).map_err(|e| e.to_string())?;
    if text.len() > crate::score::MAX_BYTES {
        return Err("Score exceeds the project limit".into());
    }
    let mut doc = Document::new_with_limits(LIMITS);
    // Reflow's modules have no bundled assets. Chunk order is playback order.
    let compiler = mircc::Compiler::new()
        .with_module_name("reflow_bar")
        .with_api(super::ReflowApi::description())
        .with_api(super::GrooveApi::description());
    for i in 0..score.count() {
        score.page = i;
        let source = crate::export::module_source(&score, i as u32);
        let output = compiler
            .compile_str(&source)
            .map_err(|e| format!("Bar {}: {e:?}", i + 1))?;
        mirvm::inspect_mrvm(&output.mrvm_bytes).map_err(|e| format!("{e:?}"))?;
        let id = doc
            .push_module(output.mrvm_bytes)
            .map_err(|e| format!("{e:?}"))?;
        if i == 0 {
            doc.set_primary(id).map_err(|e| format!("{e:?}"))?;
        }
    }
    let mut meta = Meta::default();
    meta.push(MetaEntry::text(key, text))
        .map_err(|e| format!("{e:?}"))?;
    doc.push_meta(&meta).map_err(|e| format!("{e:?}"))?;
    let bytes = doc
        .encode(&EncodeOptions::default())
        .map_err(|e| format!("{e:?}"))?;
    if bytes.len() > MAX_MIRX_BYTES {
        return Err("MIRX exceeds the project limit".into());
    }
    Ok(bytes)
}

/// An editable bar or song. Legacy modules preserve the rendered order but
/// contain no chord, original muted notes or orbit flags.
#[derive(serde::Serialize)]
pub struct ImportedScore {
    pub score: Score,
    pub legacy: bool,
}
/// Compatibility name for the original single-bar importer.
pub type ImportedBar = ImportedScore;

/// Read all playable measures in order. A plain MirVM package still uses
/// its primary module, including any co-packaged resources.
pub fn sequence(bytes: Vec<u8>) -> Result<Vec<Module>, String> {
    decode(bytes).map(|(_, modules)| modules)
}

fn decode(bytes: Vec<u8>) -> Result<(Option<Score>, Vec<Module>), String> {
    if bytes.len() > MAX_MIRX_BYTES {
        return Err("MIRX exceeds the project limit".into());
    }
    let doc = Document::open_with(&bytes, &OpenOptions::default().with_payload_limits(LIMITS))
        .map_err(|e| format!("{e:?}"))?;
    let mut source = None;
    let mut song = false;
    for chunk in doc.chunks_of_type(ChunkType::META) {
        let meta = chunk.meta().map_err(|e| format!("{e:?}"))?;
        for key in [SOURCE, SONG] {
            let Some(entry) = meta.get_first(key) else {
                continue;
            };
            let MetaValueRef::Text(text) = entry.value else {
                return Err("Invalid Reflow source".into());
            };
            if source.is_some() {
                return Err("Ambiguous Reflow source".into());
            }
            song = key == SONG;
            source = Some(Score::from_json(text)?);
        }
    }
    let count = doc
        .chunks_of_type(ChunkType::MODULE)
        .take(MAX_BARS + 1)
        .count();
    if let Some(score) = &source
        && (count != score.count() || (!song && count != 1))
    {
        return Err("MIRX modules do not match the score".into());
    }
    if !song {
        let module = Module::from_mirx(bytes).map_err(|e| format!("{e:?}"))?;
        return Ok((source, vec![module]));
    }
    let mut modules = Vec::with_capacity(count);
    for chunk in doc.chunks_of_type(ChunkType::MODULE) {
        let raw = chunk
            .module()
            .map_err(|e| format!("{e:?}"))?
            .ok_or("Missing module")?;
        modules.push(Module::from_mrvm(raw.bytes().to_vec()).map_err(|e| format!("{e:?}"))?);
    }
    Ok((source, modules))
}

/// Open a trusted Reflow MIRX. Old modules have to be mounted to recover
/// their static widget tree. Use a separate worker for browser imports.
pub fn open_score(bytes: Vec<u8>) -> Result<ImportedScore, String> {
    let (source, modules) = decode(bytes)?;
    let legacy = source.is_none();
    let score = match source {
        Some(score) => score,
        None => recover(&modules[0]).ok_or("No editable Reflow tree")?,
    };
    Ok(ImportedScore { score, legacy })
}

fn recover(module: &Module) -> Option<Score> {
    use mirui::{app::plugins::AudioPlugin, audio::SilentAudioSink};
    let mut app = App::headless(BOARD.0 as u16, BOARD.1 as u16);
    app.with_default_widgets()
        .with_default_systems()
        .add_plugin(AudioPlugin::new(SilentAudioSink::default(), &crate::BANK));
    let clock = super::install(&mut app);
    let parent = app.spawn_root().id();
    let _mounted = super::mount_module(&mut app, parent, module).ok()?;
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
        title: String::new(),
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
                feel: world
                    .get::<super::Timing>(e)
                    .map_or_else(Default::default, |t| t.feel()),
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
