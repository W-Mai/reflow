#![cfg(feature = "studio")]
use reflow::{
    editor::{Action, Editor, Pane},
    harmony::{Change, Chord, Quality},
    music::{Direction, Instrument},
    score::{Edit, Node, Score, preset},
};

fn blank() -> Editor {
    let mut d = Editor::default();
    d.action(Action::Edit(Edit::Preset(6)));
    d
}
fn pitches(n: &Node) -> Vec<u8> {
    match n.sound() {
        Some(s) => vec![s.pitch],
        None => n.children().iter().flat_map(pitches).collect(),
    }
}
#[test]
fn keys_follow_the_chord_and_use_the_existing_pad_first() {
    let mut d = blank();
    d.action(Action::Edit(Edit::Reharmonize(
        Chord::new(7, Quality::Minor),
        Change::Remap,
    )));
    for i in [1, 3, 5, 0, 8] {
        d.enter_note(i);
    }
    let row = d.score.active().children();
    assert_eq!(pitches(d.score.active()), [67, 70, 74, 74, 79]);
    assert!(row[3].sound().unwrap().muted);
    assert!(!row[4].sound().unwrap().muted);
    let old = d.source().unwrap();
    d.tap(row[1].id);
    d.shift_octave(-1);
    d.enter_note(3);
    assert_eq!(pitches(d.score.active()), [67, 58, 74, 74, 79]);
    d.action(Action::Undo);
    assert_eq!(d.source().unwrap(), old);
    assert!(!d.insert);
    d.action(Action::Redo);
    assert!(d.insert);
    assert_eq!(Score::from_rust(&d.source().unwrap()).unwrap(), *d.score);
}
#[test]
fn numeric_paste_is_atomic_and_does_not_overwrite_later_bars() {
    let mut d = blank();
    d.action(Action::Edit(Edit::CopyBar));
    d.tweak(Edit::Pitch(7));
    d.select_bar(0);
    d.show(Pane::Write);
    let before = d.source().unwrap();
    let rev = d.revision;
    for invalid in [
        "1|3Q4",
        "11||",
        "1|",
        "9",
        "1--------",
        "111111111111111111111111111111",
    ] {
        d.paste_phrase(invalid);
        assert_eq!(d.source().unwrap(), before);
        assert_eq!(d.revision, rev);
    }
    d.paste_phrase("1155665- | 4433221-");
    assert_eq!(d.revision, rev + 1);
    assert_eq!(d.score.count(), 3);
    assert_eq!(pitches(&d.score.root), [60, 60, 67, 67, 69, 69, 67]);
    assert_eq!(d.score.root.children()[6].weight, 2);
    assert_eq!(pitches(&d.score.bars[0]), [65, 65, 64, 64, 62, 62, 60]);
    assert_eq!(pitches(&d.score.bars[1]), [67]);
    d.action(Action::Undo);
    assert_eq!(d.source().unwrap(), before);
}
#[test]
fn reverse_scan_inserts_in_playback_order_on_both_axes() {
    for direction in [Direction::Left, Direction::Up] {
        let mut s = preset(6);
        s.direction = direction;
        s.write_phrase(s.active().first(), false, 4, "1234")
            .unwrap();
        assert_eq!(s.active().column(), direction.vertical());
        assert_eq!(pitches(s.active()), [65, 64, 62, 60]);
    }
}
#[test]
fn mixed_instruments_are_replaced_absolutely_and_undo_together() {
    let mut d = blank();
    for n in [1, 3, 5, 8] {
        d.enter_note(n);
    }
    let ids: Vec<_> = d.score.active().children().iter().map(|n| n.id).collect();
    d.tap(ids[1]);
    d.tweak(Edit::Instrument(1));
    d.tweak(Edit::Gain(-20));
    d.action(Action::Edit(Edit::Mute));
    let before = d.source().unwrap();
    d.show(Pane::Select);
    assert!(d.marks.is_empty());
    d.tap(ids[0]);
    d.tap(ids[1]);
    let rev = d.revision;
    d.tweak(Edit::Instrument(1));
    assert_eq!(d.revision, rev + 1);
    for (i, &id) in ids.iter().enumerate() {
        let s = d.score.sound(id).unwrap();
        assert_eq!(
            s.instrument,
            if i < 2 {
                Instrument::Glass
            } else {
                Instrument::Bell
            }
        );
        assert_eq!(s.muted, i == 1);
        assert_eq!(s.gain, if i == 1 { 55 } else { 75 });
    }
    assert_eq!(pitches(d.score.active()), [60, 64, 67, 72]);
    d.action(Action::Undo);
    assert_eq!(d.source().unwrap(), before);
    assert_eq!(d.marks, ids[..2]);
    d.action(Action::Redo);
    d.action(Action::Edit(Edit::Mute));
    assert!(d.marks.iter().all(|id| d.score.sound(*id).unwrap().muted));
    d.action(Action::Edit(Edit::Mute));
    assert!(d.marks.iter().all(|id| !d.score.sound(*id).unwrap().muted));
    d.select_set(true);
    assert_eq!(d.marks, ids[..2]);
    d.select_set(false);
    assert_eq!(d.marks, ids);
}
#[test]
fn brush_cancel_and_empty_selection_never_change_the_document() {
    let mut d = blank();
    for n in [1, 3, 5] {
        d.enter_note(n);
    }
    let ids: Vec<_> = d.score.active().children().iter().map(|n| n.id).collect();
    let before = d.source().unwrap();
    let rev = d.revision;
    d.show(Pane::Select);
    d.tweak(Edit::Gain(-20));
    d.drag(ids[0]);
    d.brush_to(ids[1]);
    d.brush_to(ids[0]);
    assert_eq!(d.marks, ids[..2]);
    d.cancel_drag();
    assert!(d.marks.is_empty());
    d.show(Pane::Sound);
    d.additive(true);
    d.tap(ids[0]);
    assert_eq!(d.marks, [ids[2], ids[0]]);
    d.drag(ids[0]);
    d.brush_to(ids[2]);
    d.release(0);
    assert!(d.marks.is_empty());
    assert_eq!(d.revision, rev);
    assert_eq!(d.source().unwrap(), before);
}

#[test]
fn clip_between_chords_keeps_pitches_rests_weights_and_fresh_selection() {
    let mut d = blank();
    for i in [1, 3, 5] {
        d.enter_note(i);
    }
    d.tweak(Edit::Weight(1));
    d.action(Action::Edit(Edit::Mute));
    let ids: Vec<_> = d.score.root.children().iter().map(|n| n.id).collect();
    d.show(Pane::Select);
    d.tap(ids[2]);
    d.tap(ids[0]);
    d.copy_pads();
    let first = d.score.root.clone();
    d.action(Action::Edit(Edit::CopyBar));
    d.action(Action::Edit(Edit::Reharmonize(
        Chord::new(7, Quality::Major),
        Change::Remap,
    )));
    let before = d.source().unwrap();
    let rev = d.revision;
    d.paste_pads("");
    assert_eq!(d.revision, rev + 1);
    assert_eq!(d.marks.len(), 2);
    assert!(d.marks.iter().all(|id| !ids.contains(id)));
    assert_eq!(first, d.score.root);
    let copied: Vec<_> = d.marks.iter().map(|id| d.score.node(*id)).collect();
    assert_eq!(copied[0].sound().unwrap().pitch, 60);
    assert_eq!(copied[1].sound().unwrap().pitch, 67);
    assert!(copied[1].sound().unwrap().muted);
    assert_eq!(copied[1].weight, 2);
    assert!(Score::from_rust(&d.source().unwrap()).is_ok());
    let marks = d.marks.clone();
    d.action(Action::Undo);
    assert_eq!(before, d.source().unwrap());
    d.action(Action::Redo);
    assert_eq!(marks, d.marks);
}
#[test]
fn clipboard_retains_chords_and_rejects_invalid_or_oversized_pastes() {
    let mut d = blank();
    d.split_notes(true);
    d.select_set(false);
    d.copy_pads();
    d.paste_pads("");
    let groups = d.score.root.children();
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|g| g.column() && pitches(g) == [60, 67]));
    let text = d.clipboard.clone().unwrap();
    let mut other = blank();
    other.paste_pads(&text);
    assert_eq!(pitches(&other.score.root), [60, 60, 67]);
    let mut dense = blank();
    dense.show(Pane::Write);
    dense.paste_phrase("123456781234567812");
    dense.select_set(false);
    dense.copy_pads();
    let before = dense.source().unwrap();
    let rev = dense.revision;
    dense.paste_pads("");
    dense.paste_pads("not a Reflow clip");
    assert_eq!(before, dense.source().unwrap());
    assert_eq!(rev, dense.revision);
}

#[test]
fn rename_is_one_undoable_edit_and_is_independent_of_locale() {
    let mut d = blank();
    d.action(Action::Edit(Edit::CopyBar));
    let original = d.score.clone();
    let rev = d.revision;
    d.rename("   ");
    d.rename("one\ntwo");
    d.rename(&"月".repeat(65));
    assert_eq!(d.revision, rev);
    d.rename("  雾中航线 / A  ");
    d.rename("雾中航线 / A");
    assert_eq!(d.revision, rev + 1);
    assert_eq!(d.score.page, 1);
    d.language(true);
    assert_eq!(
        Score::from_rust(&d.source().unwrap()).unwrap().title,
        "雾中航线 / A"
    );
    d.action(Action::Undo);
    assert_eq!(d.score, original);
    d.action(Action::Redo);
    assert_eq!(d.score.title, "雾中航线 / A");
    d.action(Action::Edit(Edit::Preset(6)));
    assert!(d.score.title.is_empty());
    let file = d.score.to_rust().unwrap();
    let bad = file.replace(r#"Song("""#, &format!(r#"Song("{}""#, "x".repeat(65)));
    assert!(Score::from_rust(&bad).is_err());
}

#[test]
fn rename_keeps_demos_pristine_and_zither_is_a_pitched_batch_voice() {
    let mut d = Editor::default();
    d.action(Action::Edit(Edit::Preset(11)));
    d.rename("渡灯 · 变奏");
    assert!(preset(11).title.is_empty());
    let mut d = blank();
    d.show(Pane::Write);
    d.paste_phrase("135");
    d.show(Pane::Select);
    d.select_set(false);
    let pitches_before = pitches(d.score.active());
    d.action(Action::Edit(Edit::Instrument(Instrument::Zither as i8)));
    assert!(Instrument::Zither.pitched());
    assert_eq!(d.marks.len(), 3);
    assert!(
        d.marks
            .iter()
            .all(|id| d.score.sound(*id).unwrap().instrument == Instrument::Zither)
    );
    assert_eq!(pitches_before, pitches(d.score.active()));
}
