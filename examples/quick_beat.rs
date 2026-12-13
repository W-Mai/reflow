//! A four-bar loop made with the same stamps and brush as the studio.
//! cargo run --example quick_beat --no-default-features > Slipstream.json
use reflow::{
    feel::Feel,
    harmony::{Change, Chord, Quality::*},
    music::{Instrument::*, Sound},
    score::{
        Edit,
        pattern::{Brush, Pattern},
        preset,
    },
};

fn main() -> Result<(), &'static str> {
    let mut song = preset(6);
    song.rename("Slipstream")?;
    song.bpm = 104;
    // Nudge two kicks off the grid of quarter notes and answer on beats 2 and 4.
    let mut kick = Pattern::default();
    for i in [4, 6, 11, 12, 14] {
        kick.toggle(i);
    }
    let cursor = kick.stamp(&mut song, false, &[])?;
    for (instrument, hits, rotation) in [(Snare, 2, 4), (Hat, 8, 0), (Bass, 0, 0), (Glass, 0, 0)] {
        Pattern {
            instrument,
            hits,
            rotation,
            ..Pattern::default()
        }
        .stamp(&mut song, true, &[])?;
    }
    for (bar, (root, quality)) in [(2, Minor7), (7, Dominant7), (0, Major7), (9, Dominant7)]
        .into_iter()
        .enumerate()
    {
        let chord = Chord::new(root, quality);
        if bar != 0 {
            song.apply(cursor, Edit::CopyBar)?;
        }
        song.apply(cursor, Edit::Reharmonize(chord, Change::Remap))?;
        // Bass and tines use scale degrees of the active chord.
        let melody = match bar {
            0 => [3, 5, 7, 5, 3],
            1 => [3, 2, 1, 2, 3],
            2 => [5, 7, 8, 7, 5],
            _ => [5, 3, 2, 1, 3],
        };
        for (row, inst, octave, steps, degrees, gain) in [
            (3, Bass, 2, [0, 6, 8, 11, 14], [1, 5, 1, 7, 5], 77),
            (4, Glass, 4, [2, 5, 7, 10, 12], melody, 64),
        ] {
            for (i, deg) in steps.into_iter().zip(degrees) {
                let id = song.active().children()[row].children()[i].id;
                let mut sound = Sound::new(inst, chord.degree_pitch(octave, deg).unwrap());
                sound.gain = gain;
                song.paint(id, Brush::Draw, sound, 0, octave);
            }
        }
        song.groove(
            &[],
            Feel {
                swing: 28,
                human: 18,
                repeats: 1,
            },
            [true; 3],
        );
        // Answer the first phrase with a double, the last with a triplet.
        if bar % 2 == 1 {
            let hat = song.active().children()[2].children()[14].id;
            song.groove(
                &[hat],
                Feel {
                    repeats: if bar == 1 { 2 } else { 3 },
                    ..Feel::default()
                },
                [false, false, true],
            );
        }
    }
    println!("{}", serde_json::to_string(&song).unwrap());
    Ok(())
}
