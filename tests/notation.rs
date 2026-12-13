use reflow::{
    harmony::{Chord, Quality},
    notation::{Anchor, Mode, Notation},
    score::{Edit, preset},
};

fn movable(anchor: Anchor) -> Notation {
    Notation {
        mode: Mode::Movable,
        anchor,
        numbers: false,
    }
}

#[test]
fn same_g_in_two_bars_can_follow_the_key_or_the_chord() {
    let mut score = preset(6);
    score.apply(score.root.first(), Edit::CopyBar).unwrap();
    score.chords[1] = Chord::new(7, Quality::Major);
    let song = movable(Anchor::Song);
    let chord = movable(Anchor::Chord);
    let manual = movable(Anchor::Root(2));
    let fixed = Notation {
        mode: Mode::Fixed,
        ..manual
    };
    for (page, expected) in [(0, "Sol4"), (1, "Do4")] {
        score.page = page;
        let c = score.chord();
        assert_eq!(Notation::default().label(&score, c, 67, true), "G4");
        assert_eq!(fixed.label(&score, c, 67, true), "Sol4");
        assert_eq!(song.label(&score, c, 67, true), "Sol4");
        assert_eq!(chord.label(&score, c, 67, true), expected);
        assert_eq!(manual.label(&score, c, 67, true), "Fa4");
    }
    assert_eq!(manual.indicator(&score), "Do=D");
    assert_eq!(fixed.indicator(&score), "Do=C");
    assert_eq!(song.indicator(&score), "Do=C");
    assert_eq!(chord.indicator(&score), "Do=G");
    let new = Chord::new(2, Quality::Major);
    assert_eq!(song.label(&score, new, 62, false), "Re");
    score.page = 0;
    assert_eq!(song.label(&score, new, 62, false), "Do");
}

#[test]
fn library_tonic_is_independent_of_first_chord_and_current_page() {
    let mut score = preset(15);
    let song = movable(Anchor::Song);
    assert_eq!(score.chord().symbol(), "Amaj7");
    assert_eq!(song.indicator(&score), "Do=C#");
    assert_eq!(movable(Anchor::Chord).indicator(&score), "Do=A");
    for page in 0..score.count() {
        score.page = page;
        assert_eq!(song.label(&score, score.chord(), 61, true), "Do4");
    }
}

#[test]
fn accidentals_and_octaves_use_the_same_spelling_as_letter_names() {
    let score = preset(6);
    let fixed = Notation {
        mode: Mode::Fixed,
        ..Default::default()
    };
    let relative = movable(Anchor::Chord);
    let gm = Chord::new(7, Quality::Minor);
    assert_eq!(gm.note_name(70), "Bb4");
    assert_eq!(fixed.label(&score, gm, 70, true), "bSi4");
    assert_eq!(relative.label(&score, gm, 70, true), "bMi4");
    assert_eq!(relative.label(&score, gm, 74, true), "Sol4");
    let sharp = Chord::new(1, Quality::Major);
    assert_eq!(sharp.note_name(72), "B#4");
    assert_eq!(fixed.label(&score, sharp, 72, true), "#Si4");
    assert_eq!(relative.label(&score, sharp, 72, true), "Si4");
    let flat = Chord::new(8, Quality::Minor);
    assert_eq!(flat.note_name(59), "Cb4");
    assert_eq!(fixed.label(&score, flat, 59, true), "bDo4");
    assert_eq!(relative.label(&score, flat, 59, false), "bMi");
}

#[test]
fn numerals_cross_octaves_at_the_tonic() {
    let score = preset(6);
    let c = Chord::new(7, Quality::Minor);
    let n = Notation {
        numbers: true,
        ..movable(Anchor::Root(7))
    };
    assert_eq!(n.indicator(&score), "1=G");
    for (p, text) in [
        (55, "1,"),
        (65, "b7,"),
        (67, "1"),
        (70, "b3"),
        (74, "5"),
        (79, "1'"),
        (91, "1''"),
    ] {
        assert_eq!(n.label(&score, c, p, true), text);
    }
    assert_eq!(n.label(&score, c, 91, false), "1");
    for root in 0..12 {
        let v = movable(Anchor::Root(root));
        let major = Chord::new(root, Quality::Major);
        let names = major
            .quality
            .scale()
            .map(|step| v.label(&score, major, 60 + root + step, false));
        assert_eq!(names, ["Do", "Re", "Mi", "Fa", "Sol", "La", "Si"]);
    }
}

#[cfg(feature = "studio")]
#[test]
fn changing_labels_preserves_the_score_history_and_entry_keys() {
    use reflow::editor::{Action, Editor};
    let mut a = Editor::default();
    let mut b = Editor::default();
    let before = a.source().unwrap();
    let rev = a.revision;
    a.note_picker(true);
    a.display_notes(movable(Anchor::Root(3)));
    a.begin_chord(false);
    assert!(a.draft.is_none());
    a.note_picker(false);
    assert_eq!(a.source().unwrap(), before);
    assert_eq!(a.revision, rev);
    for d in [&mut a, &mut b] {
        d.enter_note(3);
    }
    assert_eq!(a.source().unwrap(), b.source().unwrap());
    a.display_notes(Notation::default());
    a.action(Action::Undo);
    assert_eq!(a.source().unwrap(), before);
    assert_eq!(a.notation, Notation::default());
}
