//! Second set. The phrases below describe gestures on the pad, with each
//! row carrying its own rhythm. All the accompaniment is editable, too.
use super::*;
use crate::harmony::Quality::*;

pub(super) fn song(index: usize) -> Score {
    match index {
        4 => assemble(index, 82, 4, (0..12).map(lanterns)),
        5 => assemble(index, 112, 4, (0..8).map(sea_mail)),
        6 => assemble(index, 126, 4, (0..12).map(last_train)),
        7 => assemble(index, 118, 5, (0..8).map(fifth_light)),
        8 => assemble(index, 124, 4, (0..16).map(nightflight)),
        _ => super::song(0),
    }
}

// D gong pentatonic (D E F# A B). Three crossings of the river: first
// a single picked voice, then the strings lead, then the opening returns
// one octave higher. The oar strokes fall away entirely in bars 7 and 8.
fn lanterns(i: usize) -> (Chord, Node) {
    let (low, quality, tune, reply) = [
        (50, Major, [0, 57, 62, 64, 66, 69, 66, 64], [0, 0, 57, 62]),
        (47, Minor7, [62, 64, 62, 57, 59, 62, 59, 57], [54, 57, 0, 0]),
        (43, Major, [0, 54, 57, 59, 62, 66, 64, 62], [0, 50, 54, 59]),
        (45, Major, [64, 66, 64, 62, 57, 59, 57, 0], [57, 0, 52, 0]),
        (
            47,
            Minor7,
            [66, 69, 71, 69, 66, 64, 62, 64],
            [0, 54, 59, 62],
        ),
        (42, Minor, [66, 64, 62, 57, 54, 57, 62, 64], [61, 57, 0, 54]),
        (
            40,
            Minor7,
            [59, 62, 64, 66, 69, 71, 69, 66],
            [52, 0, 59, 62],
        ),
        (45, Major, [50, 52, 54, 57, 59, 62, 64, 66], [57, 0, 0, 0]),
        (50, Major, [0, 69, 74, 76, 78, 81, 78, 76], [54, 57, 62, 64]),
        (
            47,
            Minor7,
            [74, 76, 74, 69, 71, 74, 71, 69],
            [66, 62, 59, 57],
        ),
        (45, Major, [66, 69, 66, 64, 62, 64, 59, 57], [0, 57, 52, 57]),
        (50, Major, [62, 64, 66, 64, 62, 0, 0, 0], [54, 57, 50, 0]),
    ][i];
    let lead = if i == 7 {
        row(vec![
            wide(note(Reed, 64, 74), 4),
            wide(note(Zither, 0, 68), 2),
            row(tune
                .into_iter()
                .enumerate()
                .map(|(j, p)| note(Zither, p, 44 + j as u8 * 5))
                .collect()),
        ])
    } else if i == 11 {
        row(vec![
            beat(Zither, &tune[..2], 80),
            beat(Zither, &tune[2..4], 73),
            wide(note(Zither, 62, 86), 2),
        ])
    } else if (4..7).contains(&i) {
        row(vec![
            beat(Reed, &tune[..2], 78),
            note(Reed, tune[2], 90),
            beat(Reed, &tune[4..6], 75),
            beat(Reed, &tune[6..], 70),
        ])
    } else {
        // Quick neighbour notes resolve onto the long fourth beat.
        row(vec![
            beat(Zither, &tune[..2], 91),
            row(vec![
                wide(note(Zither, tune[2], 93), 2),
                note(Zither, tune[3], 71),
                note(Zither, tune[4], 78),
            ]),
            beat(Zither, &tune[5..7], 86),
            note(Zither, tune[7], 77),
        ])
    };
    let answering = if (4..8).contains(&i) { Zither } else { Reed };
    let mut parts = vec![wide(lead, 6), wide(line(answering, &reply, 57), 3)];
    if !matches!(i, 6 | 7) {
        let fifth = low + 7;
        parts.push(wide(
            line(
                Bell,
                &[low, fifth, low + 12, 0, fifth, 0, low + 12, -fifth],
                55,
            ),
            2,
        ));
        parts.push(note(Reed, low - 12, 51));
    }
    (Chord::new((low % 12) as u8, quality), col(parts))
}

// Rootless nylon voicings, alternating bass and a two-bar partido alto
// rhythm. The little rising sixth in the pickup comes back inverted.
fn sea_mail(i: usize) -> (Chord, Node) {
    let (r, quality, [a, b, c], m) = [
        (41, Major7, [57, 64, 67], [0, 60, 69, 67, 65, 64]),
        (38, Dominant7, [54, 60, 64], [66, 69, 72, 69, 66, 64]),
        (43, Minor7, [58, 65, 69], [0, 62, 70, 69, 67, 65]),
        (36, Dominant7, [58, 64, 69], [64, 67, 69, 67, 64, 0]),
        (45, Minor7, [55, 60, 64], [72, 71, 69, 64, 67, 69]),
        (38, Dominant7, [54, 60, 64], [74, 72, 69, 66, 64, 60]),
        (43, Minor7, [58, 62, 65], [70, 69, 67, 65, 62, 65]),
        (36, Dominant7, [58, 64, 67], [64, 62, 60, 0, 55, 58]),
    ][i];
    let odd = i % 2 == 1;
    let comp = |p| {
        if odd {
            line(Pluck, &[0, p, 0, p, 0, 0, p, 0], 61)
        } else {
            line(Pluck, &[p, 0, 0, p, 0, p, 0, 0], 59)
        }
    };
    let lead = if odd {
        row(vec![
            note(Glass, m[0], 85),
            beat(Glass, &m[1..3], 82),
            beat(Glass, &m[3..5], 80),
            note(Glass, m[5], 71),
        ])
    } else {
        row(vec![
            beat(Glass, &m[..2], 83),
            note(Glass, m[2], 86),
            note(Glass, m[3], 77),
            beat(Glass, &m[4..], 79),
        ])
    };
    let fifth = if r >= 41 { r - 5 } else { r + 7 };
    let bass = row(vec![
        note(Bass, r, 78),
        beat(Bass, &[0, -fifth], 69),
        note(Bass, fifth, 75),
        beat(Bass, &[0, -r], 66),
    ]);
    (
        Chord::new((r % 12) as u8, quality),
        col(vec![
            wide(lead, 5),
            comp(c),
            comp(b),
            comp(a),
            wide(bass, 2),
            kit(if odd {
                "k.h..sh.k..kh.s."
            } else {
                "k.hsk.h.k.h..sh."
            }),
        ]),
    )
}

// Twelve-bar Bb blues. Each pair lives inside one beat so the late note
// lines up with the third triplet of the ride even on a narrow screen.
fn last_train(i: usize) -> (Chord, Node) {
    let (quality, walk, [lo, hi], riff) = [
        (
            Dominant7,
            [34, 38, 41, 40],
            [56, 62],
            [0, 65, 68, 69, 70, 0, 65, 63],
        ),
        (
            Dominant7,
            [39, 43, 46, 45],
            [55, 61],
            [64, 63, 61, 58, 0, 0, 0, 0],
        ),
        (
            Dominant7,
            [34, 38, 41, 44],
            [56, 62],
            [0, 65, 68, 69, 70, 72, 73, 74],
        ),
        (
            Dominant7,
            [46, 44, 41, 40],
            [56, 62],
            [77, 74, 70, 68, 65, 0, 0, 0],
        ),
        (
            Dominant7,
            [39, 43, 46, 48],
            [55, 61],
            [0, 70, 73, 74, 75, 0, 70, 68],
        ),
        (
            Dominant7,
            [51, 49, 48, 47],
            [55, 61],
            [67, 65, 63, 61, 0, 63, 64, 65],
        ),
        (
            Dominant7,
            [46, 41, 38, 36],
            [56, 62],
            [70, 0, 68, 65, 63, 64, 65, 0],
        ),
        (
            Dominant7,
            [43, 47, 50, 49],
            [53, 59],
            [0, 62, 65, 67, 71, 74, 71, 67],
        ),
        (
            Minor7,
            [36, 39, 43, 42],
            [58, 63],
            [0, 67, 70, 72, 75, 0, 74, 72],
        ),
        (
            Dominant7,
            [41, 45, 48, 47],
            [57, 63],
            [69, 72, 75, 76, 77, 75, 72, 69],
        ),
        (
            Dominant7,
            [46, 44, 41, 38],
            [56, 62],
            [70, 0, 65, 68, 70, 0, 0, 0],
        ),
        (
            Dominant7,
            [41, 39, 36, 33],
            [57, 63],
            [0, 60, 63, 64, 65, 63, 60, 57],
        ),
    ][i];
    let voice = if matches!(i, 1 | 3 | 5 | 11) {
        Drive
    } else {
        Bell
    };
    let melody = row(riff
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| {
            if p[1] == 0 {
                note(voice, p[0], 81)
            } else {
                row(vec![wide(note(voice, p[0], 81), 2), note(voice, p[1], 70)])
            }
        })
        .collect());
    let hit = |n| {
        if i.is_multiple_of(2) {
            line(Glass, &[0, 0, n, 0, 0, 0, 0, 0, 0, n, 0, 0], 66)
        } else {
            line(Glass, &[0, 0, 0, n, 0, 0, 0, 0, n, 0, 0, 0], 69)
        }
    };
    (
        Chord::new((walk[0] % 12) as u8, quality),
        col(vec![
            wide(melody, 5),
            hit(hi),
            hit(lo),
            wide(line(Bass, &walk, 88), 3),
            kit("H..H.hH..H.h"),
            kit(match i {
                3 | 7 => "k..s..k.ss.s",
                11 => "k..S..s.sSsh",
                _ => "k..s..k..s..",
            }),
        ]),
    )
}

// A 3 + 2 ostinato. The two held notes in the cello answer the shorter
// piano figure. Bars 5–7 exchange the parts without changing the pulse.
fn fifth_light(i: usize) -> (Chord, Node) {
    let (r, quality, [a, b, c], m) = [
        (38, Minor, [50, 57, 65], [69, 74, 76, 77, 76]),
        (34, Major7, [50, 58, 65], [74, 72, 69, 65, 69]),
        (41, Major, [53, 60, 69], [72, 77, 79, 81, 79]),
        (36, Major, [52, 60, 67], [76, 74, 72, 67, 64]),
        (43, Minor7, [50, 58, 65], [67, 70, 74, 77, 74]),
        (38, Minor, [50, 57, 65], [69, 72, 74, 76, 77]),
        (33, Dominant7, [52, 57, 61], [76, 79, 76, 73, 69]),
        (38, Minor, [50, 57, 65], [74, 69, 65, 64, 62]),
    ][i];
    let (lead, ost) = if (4..7).contains(&i) {
        (Reed, Pluck)
    } else {
        (Bell, Bell)
    };
    let tune = row(vec![
        wide(note(lead, m[0], 82), 2),
        beat(lead, &m[1..3], 78),
        note(lead, m[3], 85),
        note(lead, m[4], 68),
    ]);
    let pulse = row(vec![
        wide(line(ost, &[a, b, c, b, c, b], 59), 3),
        wide(line(ost, &[a, b, c, -b], 62), 2),
    ]);
    let cello = row(vec![
        wide(note(Reed, r, 73), 3),
        wide(note(Reed, r + 7, 61), 2),
    ]);
    (
        Chord::new((r % 12) as u8, quality),
        col(vec![wide(tune, 5), wide(pulse, 3), wide(cello, 2)]),
    )
}

// A sixteen-bar swell in C# minor. The rhythm section enters in stages,
// drops out under the bridge and returns with a harmonized final hook.
fn nightflight(i: usize) -> (Chord, Node) {
    let (r, quality, [a, b, c, d]) = match i {
        0 | 4 | 10 | 12 => (33, Major7, [57, 61, 64, 68]),
        1 | 5 | 11 | 13 => (35, Major, [54, 59, 63, 71]),
        3 | 7 => (40, Major, [52, 59, 64, 68]),
        8 => (30, Minor7, [54, 57, 61, 64]),
        9 => (32, Minor7, [56, 59, 63, 66]),
        15 => (32, Dominant7, [56, 60, 63, 66]),
        _ => (37, Minor7, [52, 56, 61, 71]),
    };
    let m: [i16; 6] = [
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 71, 75],
        [76, 75, 73, 68, 71, 73],
        [71, 68, 66, 64, 0, 0],
        [76, 75, 73, 81, 80, 76],
        [78, 75, 71, 78, 76, 75],
        [76, 75, 73, 80, 78, 76],
        [71, 68, 66, 64, 68, 71],
        [69, 68, 66, 73, 0, 0],
        [71, 70, 68, 75, 0, 0],
        [73, 76, 80, 81, 80, 76],
        [78, 80, 83, 87, 83, 78],
        [76, 75, 73, 81, 80, 76],
        [78, 75, 71, 83, 81, 78],
        [80, 78, 76, 73, 71, 68],
        [72, 75, 78, 80, 0, 0],
    ][i];
    let hook = |voice, offset: i16, v| {
        let p = m.map(|p| if p == 0 { 0 } else { p + offset });
        row(vec![
            note(voice, p[0], v),
            beat(voice, &p[1..3], v - 5),
            note(voice, p[3], v + 3),
            beat(voice, &p[4..], v - 4),
        ])
    };
    let mut parts = vec![
        wide(
            line(
                Glass,
                &[a, b, c, b, d, c, b, c],
                if i < 2 { 78 } else { 54 },
            ),
            3,
        ),
        note(Reed, b, 52),
        note(Reed, c, 48),
    ];
    if i != 0 {
        parts.insert(
            0,
            wide(
                hook(
                    if i < 4 || (8..10).contains(&i) {
                        Glass
                    } else {
                        Drive
                    },
                    0,
                    79,
                ),
                5,
            ),
        );
    }
    if i >= 12 {
        parts.push(hook(Bell, -12, 57));
    }
    if (8..10).contains(&i) {
        parts.push(wide(note(Bass, r, 77), 2));
    } else {
        let up = r + 12;
        parts.push(wide(line(Bass, &[r, up, r, up, r, up, r + 7, up], 84), 2));
        parts.push(kit(match i {
            0 | 1 => "K.......K.......",
            3 | 11 | 15 => "K...S..kK.s.SSsS",
            _ => "K...S...K...S..k",
        }));
        if i >= 4 {
            parts.push(kit("..H...h...H...ho"));
        }
    }
    (Chord::new((r % 12) as u8, quality), col(parts))
}
