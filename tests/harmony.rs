#![cfg(feature = "studio")]
use reflow::{
    editor::{Action, Editor},
    harmony::{Change::*, Chord, Quality::*},
    music::{Instrument, Sound},
    score::{Edit, Node, Score, preset},
};

fn pitches(node: &Node) -> Vec<u8> {
    if let Some(s) = node.sound() {
        vec![s.pitch]
    } else {
        node.children().iter().flat_map(pitches).collect()
    }
}

fn triad() -> Editor {
    let mut d = Editor::default();
    for op in [
        Edit::Preset(6),
        Edit::Split(false),
        Edit::Step(2),
        Edit::Split(false),
        Edit::Step(2),
    ] {
        d.action(Action::Edit(op));
    }
    assert_eq!(pitches(d.score.active()), [60, 64, 67]);
    d
}
#[test]
fn fork_preview_cancel_commit_and_undo_are_isolated() {
    let mut d = triad();
    let first = d.score.root.clone();
    d.action(Action::Edit(Edit::CopyBar));
    let before = (d.json(), d.revision);
    assert_eq!(d.score.page, 1);
    assert_eq!(d.score.chords, [Chord::default(); 2]);
    let change = Chord::new(7, Major);
    d.begin_chord(false);
    d.propose_chord(change);
    d.compare(Some(Remap));
    assert_eq!(pitches(&d.draft.as_ref().unwrap().mapped), [67, 71, 74]);
    d.follow(8);
    assert_eq!(d.score.page, 1);
    assert_eq!((d.json(), d.revision), before);
    d.finish_chord(None);
    assert_eq!((d.json(), d.revision), before);
    d.begin_chord(false);
    d.propose_chord(change);
    d.finish_chord(Some(Remap));
    assert_eq!(d.revision, before.1 + 1);
    assert_eq!(d.score.root, first);
    assert_eq!(d.score.chord(), change);
    assert_eq!(pitches(d.score.active()), [67, 71, 74]);
    let file = d.json();
    assert!(reflow::rust_bar(&d.score, 0).contains("Instrument::Bell, 71,"));
    d.action(Action::Undo);
    assert_eq!(d.json(), before.0);
    d.action(Action::Redo);
    assert_eq!(d.json(), file);
    d.load(&file);
    d.select_bar(1);
    assert_eq!(d.score.chord(), change);
    assert_eq!(pitches(d.score.active()), [67, 71, 74]);
    d.action(Action::Edit(Edit::Reharmonize(Chord::new(7, Minor), Remap)));
    assert_eq!(pitches(d.score.active()), [67, 70, 74]);
    assert_eq!(d.score.chord().note_name(70), "Bb4");
    d.action(Action::Edit(Edit::Reharmonize(
        Chord::new(7, Minor7),
        Replace,
    )));
    assert_eq!(pitches(d.score.active()), [67, 70, 74]);
    d.select_bar(0);
    d.action(Action::Edit(Edit::RemoveBar));
    assert_eq!(d.score.chords, [Chord::new(7, Minor7)]);
    assert_eq!(pitches(d.score.active()), [67, 70, 74]);
}
#[test]
fn replace_keeps_notes_but_changes_the_next_step_and_the_ring() {
    let mut d = triad();
    let original = d.score.root.clone();
    d.action(Action::Edit(Edit::Reharmonize(
        Chord::new(7, Minor),
        Replace,
    )));
    assert_eq!(d.score.root, original);
    d.tweak(Edit::Step(2));
    assert_eq!(d.selected_sound().pitch, 70);
    d.play_key(0);
    assert_eq!(d.selected_sound().pitch, 67);
    d.play_key(7);
    assert_eq!(d.selected_sound().pitch, 74);
    d.play_key(0);
    let id = d.selected;
    d.drag(id);
    d.tune(0, -40);
    assert_eq!(d.selected_sound().pitch, 70);
    d.release(0);
    d.split_notes(true);
    assert_eq!(d.selected_sound().pitch, 77);
}
#[test]
fn changing_modes_preserves_muted_passing_tones_and_ignores_drums() {
    let mut d = triad();
    d.tap(d.score.active().first());
    d.tweak(Edit::Pitch(3)); // D# collides with the minor third in C minor.
    d.action(Action::Edit(Edit::Mute));
    let id = d.selected;
    d.adjacent_pad(false, 0);
    d.tweak(Edit::Instrument(6));
    let drum = d.selected_sound();
    let original = d.json();
    d.action(Action::Edit(Edit::Reharmonize(Chord::new(0, Minor), Remap)));
    assert_eq!(pitches(d.score.active()), [63, 63, 67]);
    assert!(d.score.sound(id).unwrap().muted);
    assert!(d.score.node(id).degree.is_some());
    let file = d.json();
    d.load(&file);
    d.action(Action::Edit(Edit::Reharmonize(Chord::new(7, Major), Remap)));
    assert_eq!(pitches(d.score.active()), [70, 71, 67]);
    assert_eq!(d.score.active().children()[2].sound(), Some(drum));
    d.action(Action::Edit(Edit::Reharmonize(Chord::default(), Remap)));
    assert_eq!(d.json(), original);
}
#[test]
fn all_voicings_can_return_from_the_register_limits() {
    for q in reflow::harmony::Quality::ALL {
        for root in 0..12 {
            let mut s = preset(6);
            let id = s.root.id;
            let chord = Chord::new(root, q);
            for pitch in 24..=96 {
                s.apply(
                    id,
                    Edit::Pitch(pitch as i8 - s.sound(id).unwrap().pitch as i8),
                )
                .unwrap();
                s.apply(id, Edit::Reharmonize(chord, Remap)).unwrap();
                assert!((24..=96).contains(&s.sound(id).unwrap().pitch));
                s.apply(id, Edit::Reharmonize(Chord::default(), Remap))
                    .unwrap();
                assert_eq!(s.sound(id).unwrap().pitch, pitch);
            }
        }
    }
    let b = Sound::new(Instrument::Bell, 71);
    assert_eq!(Chord::default().fifth(b), 77);
    assert_eq!(
        Chord::new(0, Dim).fifth(Sound::new(Instrument::Bell, 60)),
        66
    );
}
#[test]
fn legacy_scores_keep_their_audio_and_bad_metadata_is_rejected() {
    let mut file = serde_json::to_value(preset(9)).unwrap();
    file.as_object_mut().unwrap().remove("chords");
    let score = Score::from_json(&file.to_string()).unwrap();
    assert_eq!(score.chords, [Chord::default(); 8]);
    assert_eq!(score.root, preset(9).root);
    let mut file = serde_json::to_value(score).unwrap();
    file["chords"][0]["root"] = 12.into();
    assert!(Score::from_json(&file.to_string()).is_err());
    file["chords"] = serde_json::json!([{"root":0,"quality":"Major"}]);
    assert!(Score::from_json(&file.to_string()).is_err());
}
