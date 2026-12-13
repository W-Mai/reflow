//! Each MODULE is one playable measure. A META entry retains the
//! editable source, even for rests and orbit groups erased by compilation.
use crate::score::{MAX_BARS, Score};
use mirvm::Module;
use mirx::{ChunkType, Document, document::OpenOptions, meta::MetaValueRef, reader::PayloadLimits};
use sha2::{Digest, Sha256};

pub(super) const SOURCE: &str = "reflow.score.rs.v2";
pub(super) const SONG: &str = "reflow.song.rs.v2";
const CHECK: &str = "reflow.source.sha256";

/// Includes bytecode for up to 16 bars. The editable Rust has its own smaller limit.
pub const MAX_MIRX_BYTES: usize = 4 * 1024 * 1024;
// A full score exceeds the embedded 64 KiB META and 128 KiB decoded limits.
// Budget the source and checksum entries.
const LIMITS: PayloadLimits = PayloadLimits::EMBEDDED
    .with_max_meta_bytes(crate::score::MAX_BYTES + 256)
    .with_max_decoded_bytes(crate::score::MAX_BYTES + 1024);

// Bind the exact source to the ordered module bytes. This catches stale edits
// and accidental recombination, not the identity of the author.
fn append(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}
fn fingerprint(key: &str, text: &str) -> Sha256 {
    let mut hash = Sha256::new();
    append(&mut hash, key.as_bytes());
    append(&mut hash, text.as_bytes());
    hash
}

#[cfg(feature = "compiler")]
pub(super) fn encode(mut score: Score, key: &str) -> Result<Vec<u8>, String> {
    use mirui::api::NativeApi;
    use mirx::{
        document::EncodeOptions,
        meta::{Meta, MetaEntry},
    };
    let text = score.to_rust()?;
    let mut hash = fingerprint(key, &text);
    let mut doc = Document::new_with_limits(LIMITS);
    // Reflow's modules have no bundled assets. Chunk order is playback order.
    let compiler = mircc::Compiler::new()
        .with_module_name("reflow_bar")
        .with_api(super::ReflowApi::description());
    for i in 0..score.count() {
        score.page = i;
        let source = crate::export::module_source(&score, i as u32);
        let output = compiler
            .compile_str(&source)
            .map_err(|e| format!("Bar {}: {e:?}", i + 1))?;
        mirvm::inspect_mrvm(&output.mrvm_bytes).map_err(|e| format!("{e:?}"))?;
        append(&mut hash, &output.mrvm_bytes);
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
    meta.push(MetaEntry::bytes(CHECK, hash.finalize().to_vec()))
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

/// Read the verified playback order. Every package must have one Rust score.
pub fn sequence(bytes: Vec<u8>) -> Result<Vec<Module>, String> {
    decode(&bytes).map(|(_, modules)| modules)
}

/// Validate the source and the playback modules together before editing.
pub fn open_score(bytes: Vec<u8>) -> Result<Score, String> {
    decode(&bytes).map(|(score, _)| score)
}

fn decode(bytes: &[u8]) -> Result<(Score, Vec<Module>), String> {
    if bytes.len() > MAX_MIRX_BYTES {
        return Err("MIRX exceeds the project limit".into());
    }
    let doc = Document::open_with(bytes, &OpenOptions::default().with_payload_limits(LIMITS))
        .map_err(|e| format!("{e:?}"))?;
    let (mut source, mut checksum) = (None, None);
    for chunk in doc.chunks_of_type(ChunkType::META) {
        let meta = chunk.meta().map_err(|e| format!("{e:?}"))?;
        for entry in meta.entries() {
            match (entry.key, entry.value) {
                (key @ (SOURCE | SONG), MetaValueRef::Text(text)) if source.is_none() => {
                    source = Some((key, text))
                }
                (CHECK, MetaValueRef::Bytes(data)) if checksum.is_none() => checksum = Some(data),
                (key, _) if key.starts_with("reflow.") => {
                    return Err("Unknown or duplicate Reflow metadata".into());
                }
                _ => (),
            }
        }
    }
    let (key, text) = source.ok_or("Missing Rust source")?;
    let expected = checksum.ok_or("Missing source checksum")?;
    let score = Score::from_rust(text)?;
    let count = doc
        .chunks_of_type(ChunkType::MODULE)
        .take(MAX_BARS + 1)
        .count();
    if count != score.count() || (key == SOURCE && count != 1) {
        return Err("MIRX modules do not match the score".into());
    }
    let mut hash = fingerprint(key, text);
    let mut modules = Vec::with_capacity(count);
    for chunk in doc.chunks_of_type(ChunkType::MODULE) {
        if modules.is_empty() && doc.primary() != Some(chunk.id()) {
            return Err("Expected the first measure as primary".into());
        }
        let raw = chunk
            .module()
            .map_err(|e| format!("{e:?}"))?
            .ok_or("Missing module")?;
        append(&mut hash, raw.bytes());
        modules.push(Module::from_mrvm(raw.bytes().to_vec()).map_err(|e| format!("{e:?}"))?);
    }
    if &hash.finalize()[..] != expected {
        return Err("MIRX source and modules disagree".into());
    }
    Ok((score, modules))
}
