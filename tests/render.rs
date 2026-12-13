#![cfg(feature = "render")]
use reflow::render::{RATE, Take};
#[rustfmt::skip]
#[path="fixtures/bar.rs"]
mod bar;

#[test]
fn source_renders_a_real_measure() {
    let take = Take::from_score(&bar::score()).unwrap();
    assert_eq!((take.bpm(), take.beats()), (104, 4));
    assert_eq!(take.frames(), RATE * 240 / 104);
    let bytes = take.wav();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(bytes.len(), 44 + take.frames() as usize * 4);
    assert!(bytes[44..].iter().any(|&x| x != 0));
    assert!(take.notes().iter().any(|n| n.start > 0));
}
#[cfg(feature = "compiler")]
#[test]
fn both_exports_agree_on_geometry_timing_and_samples() {
    let bytes = reflow::vm::compile(&reflow::score::preset(0), 0).unwrap();
    let a = Take::from_score(&bar::score()).unwrap();
    let b = Take::from_mirx(bytes).unwrap();
    assert_eq!(a, b);
    assert!(a.wav() == b.wav());
    assert!(Take::from_mirx(b"garbage".to_vec()).is_err());
}

#[cfg(feature = "compiler")]
#[test]
fn reverse_scan_preserves_rests_and_a_silent_bar_keeps_its_length() {
    use reflow::{
        music::Direction,
        score::{Edit, preset},
        vm::compile,
    };
    let mut score = preset(6);
    let first = score.active().first();
    let second = score.apply(first, Edit::Split(false)).unwrap();
    score.apply(second, Edit::Mute).unwrap();
    score.direction = Direction::Left;
    let take = Take::from_mirx(compile(&score, 0).unwrap()).unwrap();
    assert_eq!(take.direction(), Direction::Left);
    assert_eq!(take.notes().len(), 1);
    assert!(take.notes()[0].start >= take.frames() / 2);
    score.apply(first, Edit::Mute).unwrap();
    let rest = Take::from_mirx(compile(&score, 0).unwrap()).unwrap();
    assert_eq!(rest.frames(), take.frames());
    assert!(rest.notes().is_empty());
    assert!(rest.wav()[44..].iter().all(|&byte| byte == 0));
}
