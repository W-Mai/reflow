//! Editable scores. Every sounding part is a real Mirui pad.
//! A slice of a line is one beat. Subdivisions nest inside that beat, so
//! the downbeats align even when adjacent beats have different note counts.
use super::*;
use Instrument::*;

pub const FIRST: usize = 7;
/// First track on the new page. Original track numbers remain stable for saved scores.
pub const ENCORE: usize = 4;
#[path = "encore.rs"]
mod encore;
pub const DRUMS: usize = 9;
/// Newest scores first in the picker. The stored track numbers never move.
pub const SHELVES: [std::ops::Range<usize>; 3] = [DRUMS..TITLES.len(), ENCORE..DRUMS, 0..ENCORE];
#[path = "drums.rs"]
mod drums;
pub const TITLES: [(&str, &str); 14] = [
    ("雪落回廊", "Snowfall"),
    ("失重来信", "Weightless"),
    ("越过红线", "Redline"),
    ("零点偏移", "After Hours"),
    ("渡灯", "Lanterns"),
    ("潮汐邮局", "Sea Mail"),
    ("蓝调末班", "Last Train"),
    ("第五盏灯", "Fifth Light"),
    ("夜航信号", "Nightflight"),
    ("鬼手", "Palm Trick"),
    ("碎帧", "Frame Skip"),
    ("后巷巡游", "Back Alley"),
    ("七号引擎", "V Seven"),
    ("狮醒", "Lionheart"),
];
// Home keys, in the same stable order as TITLES. Nightflight opens on
// Amaj7 but resolves to C# minor, so the first root alone is insufficient.
pub const TONICS: [u8; TITLES.len()] = [9, 2, 4, 4, 2, 5, 10, 2, 1, 2, 2, 2, 2, 2];
pub const STYLES: [(&str, &str); TITLES.len()] = [
    ("古典", "Classical"),
    ("流行", "Pop"),
    ("摇滚", "Rock"),
    ("放克", "Funk"),
    ("中国风", "Chinese folk"),
    ("波萨诺瓦", "Bossa nova"),
    ("摇摆蓝调", "Swing blues"),
    ("五拍室内乐", "Chamber · 5/4"),
    ("合成器浪潮", "Synthwave"),
    ("切分放克鼓", "Funk drums"),
    ("丛林碎拍", "Jungle"),
    ("拉丁打击乐", "Latin drums"),
    ("七拍双踩", "Double kick 7/4"),
    ("醒狮鼓", "Lion drums"),
];

pub fn song(index: usize) -> Score {
    if (DRUMS..TITLES.len()).contains(&index) {
        return drums::song(index);
    }
    if index >= ENCORE {
        return encore::song(index);
    }
    let (bpm, beats, arrange): (u16, u8, fn(usize) -> Node) = match index {
        0 => (102, 3, snowfall),
        1 => (94, 4, weightless),
        2 => (136, 4, redline),
        _ => (108, 4, after_hours),
    };
    use crate::harmony::Quality::*;
    // Harmonic roots are independent of bass inversions and pickup notes.
    let chords = match index {
        0 => [
            (9, Minor),
            (4, Minor),
            (5, Major),
            (4, Dominant7),
            (9, Minor),
            (2, Minor7),
            (4, Dominant7),
            (9, Minor),
        ],
        1 => [
            (2, Major7),
            (9, Major),
            (11, Minor7),
            (7, Major7),
            (2, Major7),
            (4, Minor7),
            (7, Major7),
            (9, Major),
        ],
        2 => [
            (4, Minor),
            (0, Major),
            (7, Major),
            (2, Major),
            (4, Minor),
            (0, Major),
            (7, Major),
            (2, Major),
        ],
        _ => [
            (4, Dominant7),
            (4, Dominant7),
            (9, Dominant7),
            (9, Dominant7),
            (4, Dominant7),
            (4, Dominant7),
            (11, Dominant7),
            (9, Dominant7),
        ],
    }
    .map(|(root, quality)| Chord::new(root, quality));
    assemble(
        index,
        bpm,
        beats,
        chords.into_iter().zip((0..8).map(arrange)),
    )
}

fn assemble(index: usize, bpm: u16, beats: u8, bars: impl Iterator<Item = (Chord, Node)>) -> Score {
    let (chords, trees): (Vec<_>, Vec<_>) = bars
        .map(|(chord, mut root)| {
            number(&mut root, &mut 0);
            (chord, root)
        })
        .unzip();
    let mut bars = trees.into_iter();
    Score {
        chords,
        track: Some(index),
        title: String::new(),
        version: 1,
        bpm,
        beats,
        direction: Direction::Right,
        gap: if index == 0 { 8 } else { 5 },
        root: bars.next().unwrap(),
        bars: bars.collect(),
        page: 0,
    }
}

// A negative note is a ghost note. Zero leaves an editable rest.
fn note(inst: Instrument, p: i16, level: u8) -> Node {
    if p == 0 {
        return rest(note_at_gain(inst, 60, level));
    }
    note_at_gain(
        inst,
        p.unsigned_abs() as u8,
        if p < 0 { level / 2 } else { level },
    )
}
fn line(inst: Instrument, pitches: &[i16], level: u8) -> Node {
    let mut parts = Vec::new();
    for (i, &p) in pitches.iter().enumerate() {
        let accent = [0, 10, 5, 14, 3, 11, 6, 13][i % 8];
        parts.push(note(inst, p, level - accent));
    }
    if parts.len() == 1 {
        parts.pop().unwrap()
    } else {
        row(parts)
    }
}
fn beat(inst: Instrument, notes: &[i16], v: u8) -> Node {
    line(inst, notes, v)
}
fn kit(pattern: &str) -> Node {
    row(pattern
        .chars()
        .map(|ch| match ch {
            'K' => note(Kick, 34, 90),
            'k' => note(Kick, 35, 73),
            'S' => note(Snare, 50, 82),
            's' => note(Snare, 53, 37),
            'H' => note(Hat, 84, 68),
            'h' => note(Hat, 80, 47),
            'o' => note(Hat, 90, 79),
            _ => rest(note(Hat, 84, 47)),
        })
        .collect())
}

// A minor, 3/4. A rising question over a falling bass, answered in bars 5–8.
fn snowfall(i: usize) -> Node {
    let (mel, arp, low) = [
        ([76, 81, 83, 84], [57, 64, 72, 76, 72, 64], 45),
        ([83, 79, 76, 74], [55, 64, 71, 76, 71, 64], 43),
        ([72, 76, 81, 79], [53, 60, 69, 72, 69, 60], 41),
        ([76, 74, 72, 71], [52, 59, 68, 74, 68, 59], 40),
        ([72, 76, 81, 88], [57, 64, 72, 76, 72, 64], 45),
        ([86, 84, 81, 77], [50, 57, 65, 72, 69, 65], 38),
        ([80, 77, 76, 74], [52, 59, 68, 74, 71, 68], 40),
        ([72, 71, 69, 69], [57, 64, 72, 76, 72, 64], 45),
    ][i];
    let stress = [83, 74, 79, 72, 86, 82, 76, 69][i];
    let tune = if i == 7 {
        row(vec![
            beat(Bell, &mel[..2], 71),
            wide(note(Bell, mel[3], 75), 2),
        ])
    } else if i == 3 || i == 6 {
        row(vec![
            beat(Bell, &mel[..2], stress),
            note(Bell, mel[2], 79),
            note(Bell, mel[3], 69),
        ])
    } else {
        row(vec![
            note(Bell, mel[0], stress),
            beat(Bell, &mel[1..3], stress - 4),
            note(Bell, mel[3], if i == 4 { 79 } else { 72 }),
        ])
    };
    col(vec![
        wide(tune, 6),
        wide(line(Bell, &arp, 53), 3),
        wide(note(Reed, low, 68), 2),
    ])
}

// D major, a repeating hook on electric keys and an answering nylon string.
fn weightless(i: usize) -> Node {
    let (mel, chord, bass) = [
        ([69, 73, 76, 78, 76, 73], [57, 62, 66, 73], [38, 45, 50, 45]),
        ([71, 69, 66, 64, 66, 69], [57, 61, 64, 69], [37, 45, 49, 45]),
        ([66, 69, 73, 74, 73, 69], [54, 59, 62, 69], [35, 42, 47, 42]),
        ([67, 66, 62, 64, 66, 0], [55, 59, 62, 66], [31, 38, 43, 45]),
        ([69, 73, 76, 78, 81, 78], [57, 62, 66, 73], [42, 45, 50, 45]),
        ([76, 74, 71, 69, 66, 64], [55, 59, 62, 66], [40, 47, 52, 47]),
        ([62, 66, 69, 71, 74, 71], [55, 59, 62, 69], [31, 38, 43, 47]),
        ([69, 66, 64, 61, 64, 66], [57, 61, 64, 71], [33, 40, 45, 49]),
    ][i];
    let [a, b, c, d] = chord;
    let lead = row(vec![
        note(Glass, mel[0], 84),
        beat(Glass, &mel[1..3], 79),
        note(Glass, mel[3], 90),
        beat(Glass, &mel[4..], 78),
    ]);
    let bassline = row(vec![
        note(Bass, bass[0], 76),
        beat(Bass, &[0, bass[1]], 66),
        note(Bass, bass[2], 72),
        beat(Bass, &[bass[3], 0], 63),
    ]);
    col(vec![
        wide(lead, 5),
        wide(line(Pluck, &[a, c, d, c, b, c, d, c], 55), 3),
        line(Reed, &[b, c], 39),
        line(Reed, &[d, b], 33),
        wide(bassline, 2),
        kit(if i == 7 {
            "K.h.S.hk.hsKShhh"
        } else if i.is_multiple_of(2) {
            "K.h.S.hkK.h.S.h."
        } else {
            "K.h.S..k.hK.S.ho"
        }),
    ])
}

// E minor, alternating ringing fifths with short palm-muted upstrokes.
fn redline(i: usize) -> Node {
    let (base, turn, lead) = [
        (40, 43, [76, 74, 71, 67, 71, 74]),
        (36, 38, [72, 71, 67, 64, 67, 71]),
        (43, 42, [71, 74, 79, 78, 74, 71]),
        (38, 39, [69, 66, 62, 66, 69, 74]),
        (40, 38, [76, 74, 71, 79, 78, 76]),
        (36, 38, [79, 76, 72, 71, 67, 64]),
        (43, 45, [67, 71, 74, 79, 78, 74]),
        (38, 42, [81, 78, 74, 69, 71, 74]),
    ][i];
    let guitar = |offset, level| {
        let r = base + offset;
        row(vec![
            note(Drive, r, level),
            beat(Drive, &[0, r], level - 3),
            note(Drive, r, level - 4),
            beat(Drive, &[r, turn + offset], level - 5),
        ])
    };
    let lead = row(vec![
        note(Drive, lead[0], 81),
        beat(Drive, &lead[1..3], 78),
        note(Drive, lead[3], 85),
        beat(Drive, &lead[4..], 74),
    ]);
    let b = base - 12;
    col(vec![
        wide(lead, 5),
        wide(guitar(0, 82), 2),
        wide(guitar(7, 72), 2),
        wide(line(Bass, &[b, b, b, b, b, b, b, turn - 12], 79), 2),
        kit(if i % 4 == 3 {
            "K.h.S.K.KhSssSKS"
        } else {
            "K.h.S.hKK.h.S.kh"
        }),
        kit("H.h.H.h.H.h.H.ho"),
    ])
}

// A tight sixteenth-note pocket. The clipped upper voices play the 3rd,
// 7th and 9th, leaving the root and octave pickups to the bass.
fn after_hours(i: usize) -> Node {
    let (root, chord, answer) = [
        (40, [56, 62, 66], [71, 73, 74, 76]),
        (40, [56, 62, 66], [78, 76, 74, 71]),
        (33, [55, 61, 64], [69, 71, 73, 76]),
        (33, [55, 61, 64], [79, 76, 73, 69]),
        (40, [56, 62, 66], [71, 73, 74, 76]),
        (40, [56, 62, 66], [83, 81, 78, 76]),
        (35, [57, 63, 66], [75, 78, 81, 83]),
        (33, [55, 61, 64], [81, 79, 76, 71]),
    ][i];
    let up = root + 12;
    let riff = if i.is_multiple_of(2) {
        [
            root,
            0,
            0,
            up,
            0,
            root + 7,
            -up,
            root + 10,
            root,
            0,
            up,
            0,
            0,
            root + 7,
            root + 10,
            0,
        ]
    } else {
        [
            root,
            0,
            up,
            0,
            0,
            -up,
            root + 10,
            root + 7,
            0,
            root,
            0,
            up,
            root + 10,
            0,
            root + 7,
            root - 1,
        ]
    };
    let chop = |p| line(Glass, &[0, p, 0, p, 0, 0, p, 0], 63);
    let lead = row(vec![
        beat(Pluck, &[0, answer[0]], 79),
        note(Pluck, answer[1], 76),
        beat(Pluck, &[0, answer[2]], 85),
        note(Pluck, answer[3], 79),
    ]);
    col(vec![
        wide(lead, 5),
        chop(chord[0]),
        chop(chord[1]),
        chop(chord[2]),
        wide(line(Bass, &riff, 94), 2),
        kit(if i.is_multiple_of(2) {
            "K..kS.shK.k.S.hs"
        } else {
            "K.h.S.K..k.hSsk."
        }),
        kit("H.h.HhhoH.h.Hhho"),
    ])
}
