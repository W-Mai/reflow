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
