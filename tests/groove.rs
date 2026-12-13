use reflow::{
    feel::Feel,
    score::{Content, preset},
};

#[test]
fn saved_timing_and_validation() {
    let mut score = preset(6);
    let text = score.to_rust().unwrap();
    assert!(!text.contains("feel"));
    let Content::Pad(ref mut s) = score.root.content else {
        panic!()
    };
    s.feel = Feel {
        swing: 80,
        human: 15,
        repeats: 0,
    };
    assert!(score.to_rust().is_err());
}

#[cfg(all(feature = "compiler", feature = "render"))]
#[test]
fn ratchets_and_swing_survive_compilation() {
    use reflow::{render::Take, score::Edit, vm};
    let mut score = preset(6);
    score.apply(score.root.first(), Edit::Split(false)).unwrap();
    let Content::Group { children, .. } = &mut score.root.content else {
        panic!()
    };
    let Content::Pad(s) = &mut children[1].content else {
        panic!()
    };
    s.feel = Feel {
        swing: 80,
        human: 27,
        repeats: 4,
    };
    score.beats = 1;
    let src = score.snapshot(0).to_rust().unwrap();
    assert!(src.contains("swing: 80, human: 27, ratchet: 4"));
    let bytes = vm::compile(&score, 0).unwrap();
    assert_eq!(vm::open_score(bytes.clone()).unwrap(), score);
    let t = Take::from_mirx(bytes).unwrap();
    assert_eq!(t.notes().len(), 5);
    assert!(t.notes()[1].start > t.frames() * 3 / 5);
    assert!(t.notes().windows(2).all(|p| p[0].start < p[1].start));
}

#[test]
fn rotated_patterns_keep_the_pulse_count_and_phase() {
    use reflow::score::pattern::Pattern;
    for steps in 2..=20 {
        for hits in 0..=steps {
            let p = Pattern {
                steps,
                hits,
                ..Pattern::default()
            };
            assert_eq!((0..steps).filter(|&i| p.at(i)).count(), usize::from(hits));
            for rotation in 0..steps {
                let r = Pattern { rotation, ..p };
                for i in 0..steps {
                    assert_eq!(r.at((i + rotation) % steps), p.at(i));
                }
            }
        }
    }
}

#[test]
fn layer_failure_preserves_the_entire_bar() {
    use reflow::score::pattern::Pattern;
    let mut score = preset(6);
    let p = Pattern::default();
    p.stamp(&mut score, false, &[]).unwrap();
    let first = score.root.clone();
    p.stamp(&mut score, true, &[]).unwrap();
    assert_eq!(score.root.children()[0], first);
    let old = score.clone();
    // At 20 steps and a 24px gap the track would be wider than the score.
    let mut wide = preset(6);
    wide.gap = 24;
    let before = wide.clone();
    assert!(
        Pattern { steps: 20, ..p }
            .stamp(&mut wide, false, &[])
            .is_err()
    );
    assert_eq!(wide, before);
    assert!(p.stamp(&mut score, false, &[999999]).is_err());
    assert_eq!(score, old);
}

#[test]
fn sparse_keeps_a_lone_offbeat_and_locks_preserve_selected_fields() {
    use reflow::score::pattern::{Locks, Pattern, Variation};
    let mut score = preset(6);
    let p = Pattern {
        hits: 1,
        rotation: 3,
        ..Pattern::default()
    };
    let id = p.stamp(&mut score, false, &[]).unwrap();
    for seed in 0..32 {
        let mut next = score.clone();
        next.vary(&[], Variation::Space, Locks::default(), seed);
        assert_eq!(next.root.first_audible(), Some(id));
    }
    let locked = Locks {
        rhythm: true,
        pitch: true,
        voice: true,
    };
    let before = score.clone();
    score.vary(&[id], Variation::Wild, locked, 3);
    for pad in before.root.children() {
        let mut expected = pad.sound().unwrap();
        let actual = score.sound(pad.id).unwrap();
        if pad.id == id {
            expected.gain = actual.gain;
        }
        assert_eq!(actual, expected);
    }
    assert_eq!(before.chord(), score.chord());
}

#[cfg(feature = "studio")]
#[test]
fn pending_edits_are_not_saved_and_selection_survives_preview_and_undo() {
    use reflow::editor::{
        Action, Editor, Pane,
        quick::{Knob, Op, Tool},
    };
    use reflow::score::Edit;
    let mut d = Editor::default();
    d.action(Action::Edit(Edit::Preset(6)));
    d.show(Pane::Quick);
    let blank = d.source().unwrap();
    d.quick_op(Op::Open(Tool::Stamp), false);
    assert_eq!(d.score.root.children().len(), 16);
    assert_eq!(d.source().unwrap(), blank);
    d.quick_op(Op::Done(false), false);
    assert_eq!(d.source().unwrap(), blank);
    d.quick_op(Op::Open(Tool::Stamp), false);
    d.quick_op(Op::Done(true), false);
    let ids = [d.score.root.children()[0].id, d.score.root.children()[4].id];
    d.show(Pane::Select);
    for id in ids {
        d.tap(id);
    }
    d.show(Pane::Quick);
    let base = d.source().unwrap();
    let before = d.score.clone();
    assert_eq!(d.marks, ids);
    d.quick_op(Op::Open(Tool::Groove), false);
    d.quick_op(Op::Adjust(Knob::Repeats, 2), true);
    d.quick_op(Op::Adjust(Knob::Swing, 30), true);
    assert_eq!(d.source().unwrap(), base);
    d.quick_op(Op::Done(true), true);
    for pad in before.root.children() {
        let mut expected = pad.sound().unwrap();
        if ids.contains(&pad.id) {
            expected.feel.repeats = 3;
            expected.feel.swing = 30;
        }
        assert_eq!(d.score.sound(pad.id), Some(expected));
    }
    d.action(Action::Undo);
    assert_eq!(d.source().unwrap(), base);
    assert_eq!(d.marks, ids);
    d.action(Action::Undo);
    assert_eq!(d.source().unwrap(), blank);
}

#[test]
fn hand_edited_steps_follow_rotation_and_reverse_scan() {
    use reflow::{music::Direction, score::pattern::Pattern};
    let mut p = Pattern {
        rotation: 1,
        ..Pattern::default()
    };
    p.toggle(1);
    p.toggle(0);
    assert_eq!(p.hits, 4);
    assert!(p.at(0) && !p.at(1));
    p.rotation += 1;
    assert!(p.at(1) && !p.at(2));
    let mut s = preset(6);
    s.direction = Direction::Left;
    p.stamp(&mut s, false, &[]).unwrap();
    for (i, pad) in s.root.children().iter().rev().enumerate() {
        assert_eq!(!pad.sound().unwrap().muted, p.at(i as u8));
    }
}

#[cfg(feature = "studio")]
#[test]
fn stock_stamps_also_fit_a_vertical_bar() {
    use reflow::{
        editor::{
            Editor,
            quick::{Op, Tool},
        },
        music::Direction,
    };
    let mut d = Editor::default();
    let mut score = preset(6);
    score.direction = Direction::Up;
    d.load(&score.to_rust().unwrap());
    d.quick_op(Op::Open(Tool::Stamp), false);
    for i in 0..6 {
        d.quick_op(Op::Shape(i), true);
        assert!(d.problem.is_none());
        assert_eq!(d.score.root.children().len(), 8);
    }
}
