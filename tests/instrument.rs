#![cfg(feature = "studio")]
use mirui::app::plugins::AudioPlugin;
use mirui::audio::{AudioBank, AudioCommand, AudioSink, AudioTone, Waveform};
use mirui::prelude::*;
use mirui::ui::widgets::{Button, Text};
use reflow::{
    BANK, H, W,
    editor::Action,
    music::{self, Direction, Measure, Voice},
    score::{Edit, PRESETS, Score, preset, songs},
};
use std::{cell::RefCell, convert::Infallible, rc::Rc};

#[rustfmt::skip]
#[path="fixtures/bar.rs"]
mod exported;

#[derive(Default, Clone)]
struct Recording(Rc<RefCell<Vec<AudioTone>>>);
impl AudioSink for Recording {
    type Error = Infallible;
    fn start(&mut self, _: &'static AudioBank) -> Result<(), Self::Error> {
        Ok(())
    }
    fn submit(&mut self, command: AudioCommand) -> Result<(), Self::Error> {
        if let AudioCommand::Tone(t) = command {
            self.0.borrow_mut().push(t);
        }
        Ok(())
    }
}
impl Recording {
    fn notes(&self) -> Vec<(u8, u16)> {
        let mut events = self.0.borrow_mut();
        let mut keys: Vec<_> = events
            .drain(..)
            .filter(|t| t.waveform == Waveform::Sine && t.duration_ms > 100)
            .map(|t| (t.pitch, t.duration_ms))
            .collect();
        keys.sort();
        keys
    }
}

// Real Mirui widgets, no editor and no score model. The spacer occupies the
// middle third. Flipping the scan axis should turn two notes into a chord.
#[compose]
fn widgets() {
    ui! {
        Row (width: Dimension::FULL, height: Dimension::FULL, align: AlignItems::Stretch) [
            Measure,
        ] {
            Button ("One", width: 120) [
                Voice::note(60),
            ]
            Spacer ()
            Text ("Two", width: 120) [
                Voice::note(67),
            ]
        }
    };
}

#[test]
fn button_and_label_use_layout_for_onset_duration_and_axis() {
    let mut app = App::headless(360, 80);
    let rec = Recording::default();
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    app.with_default_widgets().with_default_systems();
    let clock = music::install(&mut app);
    let root = app.spawn_root().id();
    app.compose(root, widgets());
    app.advance_ms(20);
    for (dir, first, last) in [(Direction::Right, 60, 67), (Direction::Left, 67, 60)] {
        clock.configure(120, 3, dir);
        clock.start();
        app.advance_ms(48);
        assert_eq!(rec.notes(), [(first, 500)]);
        app.advance_ms(905);
        assert!(rec.notes().is_empty());
        app.advance_ms(100);
        assert_eq!(rec.notes(), [(last, 500)]);
        clock.stop();
        app.advance_ms(16);
    }
    for dir in [Direction::Down, Direction::Up] {
        clock.configure(120, 3, dir);
        clock.start();
        app.advance_ms(48);
        assert_eq!(rec.notes(), [(60, 1500), (67, 1500)]);
        clock.stop();
        app.advance_ms(16);
    }
}

#[test]
fn saved_bar_is_valid_rust_and_plays_the_same_opening_as_editor() {
    // This checked-in fixture is both generated source and compiled test code.
    assert_eq!(
        preset(0).snapshot(0).to_rust().unwrap(),
        include_str!("fixtures/bar.rs")
    );
    let rec = Recording::default();
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    let (d, t) = reflow::install(&mut app);
    d.action(Action::Edit(Edit::Preset(0)));
    app.advance_ms(32);
    t.start();
    app.advance_ms(32);
    let opening = rec.notes();
    assert_eq!(
        opening.iter().map(|(pitch, _)| *pitch).collect::<Vec<_>>(),
        [34, 50]
    );
    let mut app = App::headless(1120, 338);
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    app.with_default_widgets().with_default_systems();
    exported::score().mount(&mut app);
    app.advance_ms(48);
    assert_eq!(rec.notes(), opening);
}

#[test]
fn rust_song_recomposes_on_each_downbeat_with_reused_pad_ids() {
    let mut app = App::headless(1120, 338);
    app.add_plugin(AudioPlugin::new(Recording::default(), &BANK));
    app.with_default_widgets().with_default_systems();
    let mut song = Score::from_rust(include_str!("../docs/C-to-G.rs")).unwrap();
    song.bpm = 120;
    song.beats = 1;
    let clock = song.mount(&mut app);
    let pitches = Rc::new(RefCell::new(vec![]));
    let recorded = pitches.clone();
    clock.set_player(Rc::new(move |_, sound, _, _| {
        recorded.borrow_mut().push(sound.pitch)
    }));
    for _ in 0..72 {
        app.advance_ms(16);
    }
    assert_eq!(*pitches.borrow(), [60, 64, 67, 67, 71, 74, 60]);
}

#[test]
fn nested_edits_are_reversible_and_bad_files_are_atomic() {
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(Recording::default(), &BANK));
    let (d, _) = reflow::install(&mut app);
    for i in 0..PRESETS.len() {
        d.action(Action::Edit(Edit::Preset(i)));
        assert_eq!(Score::from_rust(&d.source().unwrap()).unwrap(), preset(i));
    }
    let before = d.source().unwrap();
    for op in [
        Edit::Split(false),
        Edit::Split(true),
        Edit::Pitch(-5),
        Edit::Orbit,
        Edit::Turn,
        Edit::Weight(1),
        Edit::Mute,
        Edit::Rotate,
        Edit::Tempo(5),
        Edit::Gap(1),
    ] {
        d.action(Action::Edit(op));
        app.advance_ms(16);
    }
    let after = d.source().unwrap();
    let current = d.selected();
    assert_eq!(d.selected_sound().pitch, 62);
    assert!(d.selected_sound().muted);
    assert!(d.score().group(current).unwrap().orbit());
    for _ in 0..10 {
        d.action(Action::Undo);
    }
    assert_eq!(d.source().unwrap(), before);
    for _ in 0..10 {
        d.action(Action::Redo);
    }
    assert_eq!(d.source().unwrap(), after);
    assert_eq!(d.selected(), current);
    d.action(Action::Edit(Edit::Delete));
    app.advance_ms(20);
    d.load(&after);
    app.advance_ms(20);
    assert_eq!(d.source().unwrap(), after);
    for invalid in [
        "garbage".to_owned(),
        after.replace("bpm: 113", "bpm: 0"),
        after.replace("id: 1,", "id: 0,"),
    ] {
        let version = d.revision();
        d.load(&invalid);
        assert_eq!(d.revision(), version);
        assert_eq!(d.source().unwrap(), after);
    }
}

#[test]
fn orbit_is_a_keyed_reordering_with_a_moving_rest() {
    let s = preset(1);
    let notes = &s.root.children()[0];
    let mut expected = notes.keys(0);
    for lap in 0..10 {
        assert_eq!(notes.keys(lap), expected);
        let code = s.snapshot(lap).to_rust().unwrap();
        assert_eq!(code.matches("Rest(").count(), 3);
        expected.rotate_left(1);
    }
}

#[test]
fn live_orbit_moves_the_rest_and_preserves_mute() {
    let rec = Recording::default();
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    let (d, t) = reflow::install(&mut app);
    d.action(Action::Edit(Edit::Preset(1)));
    d.action(Action::Edit(Edit::Tempo(92))); // 200 BPM
    d.action(Action::Edit(Edit::Beats));
    // The five cells share a 1500 ms measure. Ignore the kick and pluck overtones.
    app.advance_ms(32);
    t.start();
    let mut pitches = Vec::new();
    for _ in 0..3 {
        app.advance_ms(48);
        let opening: Vec<_> = rec
            .0
            .borrow_mut()
            .drain(..)
            .filter(|note| note.duration_ms >= 230)
            .map(|note| note.pitch)
            .collect();
        pitches.push(opening);
        app.advance_ms(1452);
        rec.notes();
    }
    assert_eq!(pitches[0][0], 50);
    assert_eq!(pitches[1][0], 57);
    assert!(pitches[2].is_empty());
}

#[test]
fn audition_is_separate_from_mute_and_a_drag_is_one_undo() {
    use reflow::editor::Pane;
    let mut app = App::headless(W, H);
    let rec = Recording::default();
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    let (d, _) = reflow::install(&mut app);
    d.action(Action::Edit(Edit::Preset(6)));
    app.advance_ms(16);
    let id = d.selected();
    let before = d.source().unwrap();
    for _ in 0..2 {
        d.tap(id);
        app.advance_ms(20);
        assert_eq!(rec.notes(), [(60, 310)]);
        assert_eq!(d.source().unwrap(), before);
    }
    d.action(Action::Edit(Edit::Mute));
    d.tap(id);
    app.advance_ms(20);
    assert!(d.selected_sound().muted);
    assert_eq!(rec.notes(), [(60, 310)]);
    d.action(Action::Undo);
    d.drag(id);
    d.tune(0, -20);
    d.tune(80, -40); // vertical already locked
    assert_eq!(d.selected_sound().pitch, 64);
    assert_eq!(d.selected_sound().gain, 75);
    assert_eq!(d.source().unwrap(), before);
    d.release(0);
    assert_eq!(d.selected_sound().pitch, 64);
    d.action(Action::Undo);
    assert_eq!(d.source().unwrap(), before);
    d.drag(id);
    d.tune(-60, 2);
    assert_eq!(d.selected_sound().gain, 45);
    d.cancel_drag();
    assert_eq!(d.source().unwrap(), before);
    assert_eq!(d.selected_sound().gain, 75);
    d.play_key(7);
    assert_eq!(d.selected_sound().pitch, 67);
    d.action(Action::Edit(Edit::Split(true)));
    let other = d.selected();
    d.show(Pane::Layout);
    d.drag(id);
    d.release(other);
    assert_eq!(d.score().sound(id).unwrap().pitch, 74);
    assert_eq!(d.score().sound(other).unwrap().pitch, 67);
    assert_eq!(d.selected(), other);
}

#[test]
fn pitch_dial_respects_octaves_and_the_top_of_the_keyboard() {
    use reflow::editor::Editor;
    let mut d = Editor::default();
    d.action(Action::Edit(Edit::Preset(6)));
    for key in 0..12 {
        d.play_key(key);
        assert_eq!(d.selected_sound().pitch, 60 + key);
        if key == 9 {
            assert_eq!(d.selected_sound().frequency(), 440.0);
        }
    }
    d.tweak(Edit::Pitch(25));
    assert_eq!(d.selected_sound().pitch, 96);
    d.play_key(11);
    assert_eq!(d.selected_sound().pitch, 95);
}

#[test]
fn songs_round_trip_and_remain_editable_per_bar() {
    for index in songs::FIRST..songs::FIRST + songs::TITLES.len() {
        let mut score = preset(index);
        let saved = score.to_rust().unwrap();
        assert_eq!(Score::from_rust(&saved).unwrap(), score);
        let count = score.count();
        assert_eq!(
            count,
            [8, 8, 8, 8, 12, 8, 12, 8, 16, 8, 12, 8, 8, 16][index - songs::FIRST]
        );
        assert_eq!(score.track, Some(index - songs::FIRST));
        let original = score.root.clone();
        for i in 1..score.count() {
            score.page = i;
            let id = score.active().first();
            let before = score.sound(id).unwrap();
            score.apply(id, Edit::Pitch(1)).unwrap();
            assert_eq!(score.sound(id).unwrap().pitch, before.pitch + 1);
            assert_eq!(score.root, original);
        }
        let id = score.active().first();
        if count < reflow::score::MAX_BARS {
            score.apply(id, Edit::CopyBar).unwrap();
            assert_eq!(score.count(), count + 1);
            score.apply(id, Edit::RemoveBar).unwrap();
        } else {
            assert!(score.apply(id, Edit::CopyBar).is_err());
        }
        assert_eq!(score.count(), count);
        score.page = 0;
        assert_eq!(Score::from_rust(&score.to_rust().unwrap()).unwrap(), score);
    }
}

#[test]
fn bar_changes_sound_on_the_downbeat_and_language_is_not_a_score_edit() {
    let rec = Recording::default();
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    let (d, t) = reflow::install(&mut app);
    d.action(Action::Edit(Edit::Preset(6)));
    d.action(Action::Edit(Edit::Tempo(92)));
    d.action(Action::Edit(Edit::CopyBar));
    d.tweak(Edit::Pitch(7));
    d.select_bar(0);
    let saved = d.source().unwrap();
    app.advance_ms(48);
    rec.notes();
    t.start();
    for (bar, expected) in [(0, 60), (1, 67), (0, 60)] {
        app.advance_ms(65);
        assert_eq!(d.score().page, bar);
        assert_eq!(rec.notes(), [(expected, 1200)]);
        d.language(bar != 1);
        app.advance_ms(1135);
        rec.notes();
    }
    assert_eq!(saved, d.source().unwrap());
    t.stop();
    app.advance_ms(32);
    d.action(Action::Undo);
    assert_eq!(d.score().page, 1);
    assert_eq!(d.selected_sound().pitch, 60);
}

#[test]
fn each_bar_rebuilds_its_own_chords_before_the_playhead_passes() {
    use reflow::music::Instrument::*;
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(Recording::default(), &BANK));
    let (d, t) = reflow::install(&mut app);
    let events = Rc::new(RefCell::new(vec![]));
    let record = events.clone();
    t.set_player(Rc::new(move |_, s, _, _| {
        record.borrow_mut().push((s.instrument, s.pitch))
    }));
    // This sequence checks Snowfall, independent of the welcome score.
    d.action(Action::Edit(Edit::Preset(songs::FIRST)));
    d.action(Action::Edit(Edit::Tempo(98)));
    for _ in 0..10 {
        d.action(Action::Edit(Edit::Beats));
    }
    app.advance_ms(48);
    t.start();
    for (i, m) in [76, 83, 72, 76, 72, 86, 80, 72, 76].into_iter().enumerate() {
        app.advance_ms(32);
        let mut notes = events.borrow_mut().drain(..).collect::<Vec<_>>();
        notes.sort_by_key(|(inst, n)| (*inst as usize, *n));
        assert_eq!(d.score().page, i % 8);
        assert_eq!(
            notes,
            [
                (Bell, [57, 55, 53, 52, 57, 50, 52, 57][i % 8]),
                (Bell, m),
                (Reed, [45, 43, 41, 40, 45, 38, 40, 45][i % 8])
            ],
            "page {}",
            i % 8
        );
        app.advance_ms(268);
        events.borrow_mut().clear();
    }
}

#[cfg(feature = "compiler")]
#[test]
fn mirrored_bar_plays_via_vm() {
    let rec = Recording::default();
    let mut app = App::headless(1120, 338);
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    app.with_default_widgets().with_default_systems();
    let clock = reflow::vm::install(&mut app);
    let root = app.spawn_root().id();
    let bytes = reflow::vm::compile(&preset(0), 0).unwrap();
    assert!(reflow::vm::mount(&mut app, root, bytes[..20].to_vec()).is_err());
    let mounted = reflow::vm::mount(&mut app, root, bytes).unwrap();
    clock.start();
    app.advance_ms(96);
    assert_eq!(
        rec.notes().iter().map(|v| v.0).collect::<Vec<_>>(),
        [34, 50]
    );
    let next = reflow::vm::compile(&preset(6), 0).unwrap();
    assert!(mounted.reload(&mut app, next[..12].to_vec()).is_err());
    assert!(app.world.query::<Voice>().iter().count() > 1);
    mounted.reload(&mut app, next).unwrap();
    app.advance_ms(128);
    assert_eq!(app.world.query::<Voice>().iter().count(), 1);
    assert!(rec.notes().iter().any(|(key, _)| *key == 60));
    assert!(mounted.unmount(&mut app));
    assert_eq!(app.world.query::<Voice>().iter().count(), 0);
}

#[test]
fn split_follows_scan_and_theme_does_not_change_history() {
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(Recording::default(), &BANK));
    let (d, _) = reflow::install(&mut app);
    let before = d.source().unwrap();
    d.light_mode(true);
    d.language(true);
    app.advance_ms(32);
    assert!(d.light());
    assert_eq!(d.revision(), 0);
    assert!(!d.can_undo());
    assert_eq!(before, d.source().unwrap());
    for axis in 0..4 {
        d.action(Action::Edit(Edit::Preset(6)));
        for _ in 0..axis {
            d.action(Action::Edit(Edit::Rotate));
        }
        for together in [false, true] {
            let start = d.source().unwrap();
            d.split_notes(together);
            let score = d.score();
            let reflow::score::Content::Group { column, .. } = score.active().content else {
                panic!()
            };
            assert_eq!(column, score.direction.vertical() != together);
            assert_eq!(d.selected_sound().pitch, if together { 67 } else { 60 });
            d.action(Action::Undo);
            assert_eq!(start, d.source().unwrap());
            assert!(d.light());
        }
    }
}

#[cfg(feature = "compiler")]
#[test]
fn every_demo_bar_is_a_mountable_mirx_score() {
    use reflow::music::Voice;
    fn audible(n: &reflow::score::Node) -> usize {
        if let Some(s) = n.sound() {
            return usize::from(!s.muted);
        }
        n.children().iter().map(audible).sum()
    }
    for demo in songs::FIRST..songs::FIRST + songs::TITLES.len() {
        let mut score = preset(demo);
        for page in 0..score.count() {
            score.page = page;
            let bytes = reflow::vm::compile(&score, 0).unwrap();
            let rec = Recording::default();
            let mut app = App::headless(1120, 338);
            app.with_default_widgets().with_default_systems();
            app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
            let clock = reflow::vm::install(&mut app);
            let root = app.spawn_root().id();
            let mounted = reflow::vm::mount(&mut app, root, bytes).unwrap();
            clock.start();
            app.advance_ms(128);
            assert_eq!(
                app.world.query::<Voice>().iter().count(),
                audible(score.active())
            );
            assert!(!rec.0.borrow().is_empty(), "silent demo {demo} bar {page}");
            assert!(mirvm::VmRuntime::unmount(&mut app.world, mounted.mount));
            assert!(mirvm::VmRuntime::unload(&mut app.world, mounted.module));
        }
    }
}

#[test]
fn adjacent_pad_wraps_without_changing_the_score() {
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(Recording::default(), &BANK));
    let (d, _) = reflow::install(&mut app);
    d.action(Action::Edit(Edit::Preset(6)));
    d.split_notes(false);
    d.split_notes(true);
    let before = d.source().unwrap();
    let rev = d.revision();
    let last = d.selected();
    d.adjacent_pad(true, 0);
    assert_eq!(d.selected(), d.score().active().focus());
    d.adjacent_pad(false, 0);
    assert_eq!(d.selected(), last);
    assert_eq!(before, d.source().unwrap());
    assert_eq!(rev, d.revision());
}

#[test]
fn resizing_the_measure_keeps_vertical_timing_and_history() {
    // A non-uniform three-note run with two gaps exposes unscaled rows.
    fn run(height: u16, phone: bool, focus: bool) -> Vec<(u8, u16)> {
        let mut app = App::headless(W, height);
        let rec = Recording::default();
        app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
        let (d, t) = reflow::install(&mut app);
        for op in [
            Edit::Preset(6),
            Edit::Tempo(12),
            Edit::Rotate,
            Edit::Split(true),
            Edit::Pitch(2),
            Edit::Split(true),
            Edit::Pitch(3),
            Edit::Weight(1),
        ] {
            d.action(Action::Edit(op));
        }
        let before = (d.source().unwrap(), d.revision());
        d.resize(phone, height.into());
        d.focus(focus);
        app.advance_ms(48);
        t.start();
        app.advance_ms(80);
        let mut heard = rec.notes();
        assert_eq!(heard.len(), 1);
        d.focus(!focus);
        app.advance_ms(1850);
        heard.extend(rec.notes());
        assert!(t.running());
        assert_eq!(before, (d.source().unwrap(), d.revision()));
        assert_eq!(heard.len(), 3);
        heard
    }
    let original = run(H, false, false);
    for (height, phone, focus) in [(675, false, true), (1500, true, false), (2597, true, true)] {
        let notes = run(height, phone, focus);
        for (&(key, length), &(expected, duration)) in notes.iter().zip(&original) {
            assert_eq!(key, expected);
            assert!(length.abs_diff(duration) <= 1, "{notes:?} vs {original:?}");
        }
    }
}

#[test]
fn preview_uses_the_actual_bar_and_never_advances_the_document() {
    use reflow::harmony::{Change::*, Chord, Quality};
    let rec = Recording::default();
    let mut app = App::headless(W, H);
    app.add_plugin(AudioPlugin::new(rec.clone(), &BANK));
    let (d, t) = reflow::install(&mut app);
    for op in [
        Edit::Preset(6),
        Edit::Tempo(92),
        Edit::Split(true),
        Edit::CopyBar,
    ] {
        d.action(Action::Edit(op));
    }
    app.advance_ms(32);
    let before = d.source().unwrap();
    d.begin_chord(false);
    d.propose_chord(Chord::new(7, Quality::Major));
    for (mode, keys) in [(Remap, [67, 74]), (Replace, [60, 67])] {
        d.compare(Some(mode));
        t.start();
        app.advance_ms(80);
        assert_eq!(rec.notes(), [(keys[0], 1200), (keys[1], 1200)]);
    }
    app.advance_ms(1280);
    assert_eq!(d.score().page, 1);
    assert_eq!(d.source().unwrap(), before);
    rec.notes();
    d.finish_chord(None);
    app.advance_ms(80);
    assert_eq!(rec.notes(), [(60, 1200), (67, 1200)]);
    assert_eq!(d.source().unwrap(), before);
}
