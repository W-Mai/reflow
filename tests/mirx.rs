#![cfg(all(feature = "compiler", feature = "render"))]
use reflow::{
    harmony::{Change, Chord, Quality},
    render::Bar,
    score::{Edit, preset},
    vm,
};

#[test]
fn edit_source_has_the_selected_bar_only_and_keeps_muted_notes() {
    let mut s = preset(6);
    let id = s.root.id;
    s.apply(id, Edit::CopyBar).unwrap();
    s.apply(
        id,
        Edit::Reharmonize(Chord::new(7, Quality::Minor), Change::Remap),
    )
    .unwrap();
    s.write_phrase(id, false, 4, "1350").unwrap();
    s.apply(id, Edit::Mute).unwrap();
    s.apply(id, Edit::Orbit).unwrap();
    let bytes = vm::compile(&s, 0).unwrap();
    let opened = vm::open_score(bytes.clone()).unwrap();
    assert!(!opened.legacy);
    assert_eq!(opened.score.count(), 1);
    assert_eq!(opened.score.root, *s.active());
    assert_eq!(opened.score.chord(), s.chord());
    let rotated = vm::compile(&s, 2).unwrap();
    let saved = vm::open_score(rotated.clone()).unwrap().score;
    assert!(saved.root.orbit());
    assert_eq!(saved.root.keys(0), s.active().keys(2));
    assert_eq!(
        Bar::from_mirx(rotated).unwrap(),
        Bar::from_mirx(vm::compile(&saved, 0).unwrap()).unwrap()
    );
    let mut broken = bytes;
    let at = broken
        .windows(13)
        .position(|s| s == b"reflow.score.")
        .unwrap();
    broken[at + 1] ^= 1;
    assert!(vm::open_score(broken).is_err());
    assert!(vm::open_score(vec![1, 2, 3]).is_err());
}
#[test]
fn old_module_recovers_live_tree_with_identical_timing_and_audio() {
    let bytes = include_bytes!("fixtures/legacy.mirx").to_vec();
    let opened = vm::open_score(bytes.clone()).unwrap();
    assert!(opened.legacy);
    let orig = Bar::from_mirx(bytes).unwrap();
    let rebuilt = Bar::from_mirx(vm::compile(&opened.score, 0).unwrap()).unwrap();
    assert_eq!(orig, rebuilt);
    assert_eq!(orig.notes().len(), 44);
    assert!(orig.wav() == rebuilt.wav());
}

#[test]
fn song_keeps_harmony_orbits_and_rests_from_any_playhead() {
    let mut s = preset(6);
    s.bpm = 109;
    let last = s.write_phrase(s.root.id, false, 4, "135|1350|000").unwrap();
    assert_eq!(s.page, 2);
    s.page = 1;
    let id = s.active().focus();
    s.apply(
        id,
        Edit::Reharmonize(Chord::new(7, Quality::Minor), Change::Remap),
    )
    .unwrap();
    s.apply(id, Edit::Orbit).unwrap();
    let bytes = vm::compile_song(&s).unwrap();
    let opened = vm::open_score(bytes.clone()).unwrap();
    s.page = 0;
    assert!(!opened.legacy);
    assert_eq!(opened.score, s);
    assert_eq!(vm::compile_song(&s).unwrap(), bytes);
    let modules = vm::sequence(bytes.clone()).unwrap();
    assert_eq!(modules.len(), 3);
    let primary = mirvm::Module::from_mirx(bytes.clone()).unwrap();
    assert_eq!(primary.mrvm_slice(), modules[0].mrvm_slice());

    let take = reflow::render::Take::from_mirx(bytes).unwrap();
    let downbeat = |bar: u32| bar * reflow::render::RATE * u32::from(s.beats) * 60 / 109;
    let mut expected = Vec::new();
    for i in 0..s.count() {
        s.page = i;
        let bar = Bar::from_mirx(vm::compile(&s, i as u32).unwrap()).unwrap();
        expected.extend(bar.notes().iter().copied().map(|mut n| {
            n.start += downbeat(i as u32);
            n
        }));
    }
    assert!(s.sound(last).unwrap().muted);
    assert_eq!(take.notes(), expected);
    assert_eq!(take.notes().len(), 6);
    assert_eq!(take.bars(), 3);
    assert_eq!(take.frames(), downbeat(3));
    assert_eq!(take.wav().len(), 44 + 4 * downbeat(3) as usize);
}

#[test]
fn sixteen_dense_bars_exceed_embedded_meta_limits_and_still_round_trip() {
    use reflow::score::{Content, Node};
    let mut s = preset(6);
    s.gap = 2;
    s.write_phrase(s.root.id, false, 4, "13581358135813")
        .unwrap();
    let mut rows = vec![s.root.clone(); 8];
    let mut id = 1;
    for row in &mut rows {
        id += 1;
        row.id = id;
        let Content::Group { children, .. } = &mut row.content else {
            unreachable!()
        };
        for child in children {
            id += 1;
            child.id = id;
        }
    }
    s.root = Node {
        id: 1,
        weight: 1,
        degree: None,
        content: Content::Group {
            column: true,
            orbit: false,
            children: rows,
        },
    };
    while s.count() < reflow::score::MAX_BARS {
        s.apply(s.active().focus(), Edit::CopyBar).unwrap();
    }
    assert!(serde_json::to_vec(&s).unwrap().len() > 128 * 1024);
    let bytes = vm::compile_song(&s).unwrap();
    s.page = 0;
    assert!(bytes.len() > reflow::score::MAX_BYTES);
    assert_eq!(vm::open_score(bytes.clone()).unwrap().score, s);
    let take = reflow::render::Take::from_mirx(bytes).unwrap();
    assert_eq!(take.bars(), s.count());
    assert_eq!(take.notes().len(), 16 * 8 * 14);
    assert!(take.notes().last().unwrap().start > take.frames() * 15 / 16);
}

#[test]
fn mismatched_song_is_never_partially_opened() {
    let s = preset(6);
    let bytes = vm::compile_song(&s).unwrap();
    let mut doc = mirx::Document::open(&bytes).unwrap();
    let module = mirvm::Module::from_mirx(bytes.clone()).unwrap();
    doc.push_module(module.mrvm_slice().to_vec()).unwrap();
    let mismatched = doc.encode(&Default::default()).unwrap();
    assert!(vm::open_score(mismatched.clone()).is_err());
    assert!(vm::sequence(mismatched).is_err());
}

#[test]
fn names_survive_song_and_bar_exports_with_the_zither() {
    let mut s = preset(11);
    s.rename("月 / 弦 • Lanterns").unwrap();
    let song = vm::compile_song(&s).unwrap();
    assert_eq!(vm::open_score(song.clone()).unwrap().score, s);
    let take = reflow::render::Take::from_mirx(song).unwrap();
    assert_eq!(take.bars(), 12);
    assert!(
        take.notes()
            .iter()
            .any(|n| n.sound.instrument == reflow::music::Instrument::Zither)
    );
    s.page = 8;
    let bar = vm::open_score(vm::compile(&s, 0).unwrap()).unwrap().score;
    assert_eq!(bar.count(), 1);
    assert_eq!(bar.title, s.title);
    assert_eq!(bar.root, *s.active());
}
