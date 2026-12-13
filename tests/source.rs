//! Read the same declarations as text and as compiled Rust modules.
use reflow::score::{Score, songs};
#[path="../docs/C-to-G.rs"]
#[rustfmt::skip]
mod progression;

#[test]
fn compiled_module_and_import_are_the_same_piece() {
    let s = progression::score();
    let text = include_str!("../docs/C-to-G.rs");
    assert_eq!(s, Score::from_rust(text).unwrap());
    assert_eq!(text, s.to_rust().unwrap());
    assert_eq!(s.count(), 2);
}

#[test]
fn every_library_piece_round_trips_canonically() {
    for i in 0..songs::TITLES.len() {
        let mut s = songs::song(i);
        s.rename("引号 \" 雨 \\ 夜 🎶 // { }").unwrap();
        let text = s.to_rust().unwrap();
        let opened = Score::from_rust(&text).unwrap();
        assert_eq!(opened, s);
        assert_eq!(opened.to_rust().unwrap(), text);
    }
}

const SOURCE: &str = r#"reflow::song! {
    Song("测试 // test", bpm: 99) {
        Bar(D, Minor7) {
            Row(orbit: true) {
                // Both note names and MIDI numbers work.
                Note(F4, Glass, swing: 42, ratchet: 3, human: 8)
                Rest(62, Bass, id: 1, gain: 45, grow: 2)
            }
        }
    }
}"#;
#[test]
fn handwritten_source_preserves_rests_and_assigns_free_ids() {
    let s = Score::from_rust(SOURCE).unwrap();
    assert_eq!(s.title, "测试 // test");
    let n = &s.root.children()[0];
    assert_eq!(n.sound().unwrap().pitch, 65);
    assert_eq!(n.sound().unwrap().feel.repeats, 3);
    assert!(s.sound(1).unwrap().muted);
    assert_eq!(s.sound(1).unwrap().pitch, 62);
    assert!(s.root.orbit());
    assert_eq!(s, Score::from_rust(&s.to_rust().unwrap()).unwrap());
}

#[test]
fn rejects_unknown_or_partial_input() {
    for (from, to) in [
        ("F4", "C9"),
        ("F4", "other()"),
        ("F4", "include!(\"song\")"),
        ("bpm: 99", "bpm: 85, bpm: 100"),
        ("grow: 2", "orbit: true"),
        ("ratchet: 3", "ratchet: 9"),
        ("swing: 42", "id: 1"),
        ("gain: 45", "gain: 123"),
        ("Minor7", "Minor7, 113"),
        ("Row(orbit: true)", "Row(orbit: true, x: 1)"),
        ("Row(orbit: true)", "Note(C4,Bell) Row(orbit: true)"),
        ("id: 1", "id: 0"),
        ("Rest(62", "Rest(-1"),
        ("Bass", "Unknown"),
    ] {
        let text = SOURCE.replace(from, to);
        assert!(Score::from_rust(&text).is_err(), "accepted {to}");
    }
    assert!(Score::from_rust(&format!("{SOURCE}\nfn main() {{}}")).is_err());
    assert!(Score::from_rust(&"x".repeat(reflow::score::MAX_BYTES + 1)).is_err());
    assert!(Score::from_rust(r#"{"version":1,"bpm":108}"#).is_err());
}

#[test]
#[cfg(feature = "studio")]
fn rejected_files_and_previews_leave_the_saved_song_untouched() {
    use reflow::editor::{
        Editor,
        quick::{Op, Tool},
    };
    let mut editor = Editor::default();
    editor.load(SOURCE);
    let before = editor.source().unwrap();
    let rev = editor.revision;
    for bad in ["{}", "std::process::exit(0)", "reflow::song!{}"] {
        editor.load(bad);
        assert_eq!(editor.source().unwrap(), before);
        assert_eq!(editor.revision, rev);
    }
    editor.quick_op(Op::Open(Tool::Vary), false);
    assert_eq!(editor.source().unwrap(), before);
    editor.quick_op(Op::Done(false), false);
    assert_eq!(editor.source().unwrap(), before);
}

#[test]
#[cfg(all(feature = "compiler", feature = "render"))]
fn same_source_and_same_sound_on_both_backends() {
    use reflow::{render::Take, vm};
    for s in [progression::score(), Score::from_rust(SOURCE).unwrap()] {
        let text = s.to_rust().unwrap();
        let bytes = vm::compile_song(&s).unwrap();
        assert!(
            bytes
                .windows(text.len())
                .any(|window| window == text.as_bytes())
        );
        assert_eq!(vm::open_score(bytes.clone()).unwrap(), s);
        let source = Take::from_score(&s).unwrap();
        let vm = Take::from_mirx(bytes).unwrap();
        assert_eq!(source, vm);
        assert_eq!(source.wav(), vm.wav());
    }
}

#[test]
#[cfg(feature = "compiler")]
fn a_different_module_with_the_right_bar_count_fails_the_checksum() {
    use mirx::{
        ChunkType, Document,
        meta::{Meta, MetaEntry, MetaValueRef},
    };
    use reflow::{score::preset, vm};
    let bytes = vm::compile_song(&preset(0)).unwrap();
    let document = Document::open(&bytes).unwrap();
    let metadata = document
        .chunks_of_type(ChunkType::META)
        .next()
        .unwrap()
        .meta()
        .unwrap();
    let mut meta = Meta::default();
    for entry in metadata.entries() {
        meta.push(match entry.value {
            MetaValueRef::Text(text) => MetaEntry::text(entry.key, text),
            MetaValueRef::Bytes(data) => MetaEntry::bytes(entry.key, data.to_vec()),
            _ => panic!(),
        })
        .unwrap();
    }
    let other = vm::sequence(vm::compile_song(&preset(6)).unwrap()).unwrap();
    let mut swapped = Document::new();
    let id = swapped.push_module(other[0].mrvm_slice().to_vec()).unwrap();
    swapped.set_primary(id).unwrap();
    swapped.push_meta(&meta).unwrap();
    let mismatch = swapped.encode(&Default::default()).unwrap();
    assert!(
        vm::open_score(mismatch.clone())
            .unwrap_err()
            .contains("disagree")
    );
    assert!(vm::sequence(mismatch).is_err());
}
