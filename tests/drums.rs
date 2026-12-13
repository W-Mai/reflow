use reflow::{
    harmony::{Change, Chord, Quality},
    music::{Instrument, Sound},
    score::{Edit, Node, Score, songs},
};

fn strokes(node: &Node) -> Vec<Sound> {
    if let Some(s) = node.sound() {
        return vec![s];
    }
    node.children().iter().flat_map(strokes).collect()
}

#[test]
fn drum_parts_stay_editable_and_ignore_harmonic_changes() {
    let mut library = songs::SHELVES.into_iter().flatten().collect::<Vec<_>>();
    library.sort_unstable();
    assert_eq!(library, (0..songs::TITLES.len()).collect::<Vec<_>>());
    let mut voices = Vec::new();
    for i in songs::DRUMS..songs::TITLES.len() {
        let mut song = songs::song(i);
        for bar in 0..song.count() {
            song.page = bar;
            let original = song.active().clone();
            let notes = strokes(&original);
            assert!(notes.iter().all(|n| !n.instrument.pitched()));
            assert!(notes.iter().any(|n| !n.muted && n.gain > 0));
            voices.extend(notes.iter().filter(|s| !s.muted).map(|s| s.instrument));
            song.apply(
                original.first(),
                Edit::Reharmonize(Chord::new(7, Quality::Minor7), Change::Remap),
            )
            .unwrap();
            assert_eq!(&original, song.active());
        }
        // Saved songs open on the first bar regardless of the last playhead.
        song.page = 0;
        assert_eq!(
            Score::from_json(&serde_json::to_string(&song).unwrap()).unwrap(),
            song
        );
    }
    for voice in Instrument::ALL {
        assert_eq!(voices.contains(&voice), !voice.pitched());
    }
    assert_eq!(Instrument::Zither as u8, 9);
}

#[test]
fn two_beat_roll_accelerates_then_leaves_space() {
    let mut dance = songs::song(songs::DRUMS + 4);
    assert_eq!(dance.beats, 2);
    for (page, strokes_in_roll) in [(8, 10), (9, 12), (10, 14), (11, 1)] {
        dance.page = page;
        let toms = strokes(dance.active())
            .into_iter()
            .filter(|s| !s.muted && s.instrument == Instrument::Tom)
            .count();
        assert_eq!(toms, strokes_in_roll);
    }
}

#[cfg(all(feature = "compiler", feature = "render"))]
#[test]
fn drum_songs_round_trip_with_every_hit_and_rest() {
    use reflow::{render::Take, vm};
    for i in songs::DRUMS..songs::TITLES.len() {
        let s = songs::song(i);
        let count = std::iter::once(&s.root)
            .chain(&s.bars)
            .flat_map(strokes)
            .filter(|n| !n.muted)
            .count();
        let bytes = vm::compile_song(&s).unwrap();
        assert_eq!(vm::open_score(bytes.clone()).unwrap().score, s);
        let t = Take::from_mirx(bytes).unwrap();
        assert_eq!((t.bars(), t.beats(), t.bpm()), (s.count(), s.beats, s.bpm));
        assert_eq!(t.notes().len(), count);
        assert!(
            t.notes()
                .iter()
                .all(|n| n.length > 0 && n.start < t.frames())
        );
    }
}
