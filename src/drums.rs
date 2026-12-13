//! Five drum studies. Each line spans a bar, so overlapping rows can play
//! different subdivisions against each other using the normal layout clock.
use super::*;

pub(super) fn song(index: usize) -> Score {
    let (bpm, beats, bars, play): (u16, u8, usize, fn(usize) -> Node) = match index - DRUMS {
        0 => (106, 4, 8, palm_trick),
        1 => (172, 4, 12, frame_skip),
        2 => (116, 4, 8, back_alley),
        3 => (154, 7, 8, v_seven),
        4 => (120, 2, 16, lionheart),
        _ => return super::song(0),
    };
    let chord = Chord::new(TONICS[index], crate::harmony::Quality::Major);
    assemble(index, bpm, beats, (0..bars).map(|i| (chord, play(i))))
}

// Uppercase strokes are accents. Lowercase strokes vary the tuning as well
// as the velocity. Empty steps can be unmuted with the voice of their lane.
fn stroke(mark: u8) -> (Instrument, i16, u8) {
    match mark {
        b'K' => (Kick, 34, 96),
        b'k' => (Kick, 36, 74),
        b'S' => (Snare, 50, 93),
        b's' => (Snare, 52, 57),
        b'g' => (Snare, 54, 33),
        b'F' => (Snare, 56, 86),
        b'f' => (Snare, 55, 68),
        b'H' => (Hat, 85, 80),
        b'h' => (Hat, 81, 61),
        b'i' => (Hat, 79, 40),
        b'T' => (Tom, 57, 91),
        b't' => (Tom, 57, 62),
        b'M' => (Tom, 50, 94),
        b'm' => (Tom, 50, 64),
        b'L' => (Tom, 45, 92),
        b'l' => (Tom, 45, 67),
        b'D' => (Tom, 38, 98),
        b'R' => (Rim, 68, 85),
        b'r' => (Rim, 66, 50),
        b'B' => (Rim, 58, 79),
        b'b' => (Rim, 57, 54),
        b'C' => (Clap, 62, 94),
        b'c' => (Clap, 58, 66),
        b'X' => (Crash, 77, 92),
        b'x' => (Crash, 89, 74),
        _ => panic!("unknown drum stroke {}", char::from(mark)),
    }
}

fn lane(steps: &str) -> Node {
    let fill = steps
        .bytes()
        .find(u8::is_ascii_alphabetic)
        .expect("empty drum lane");
    row(steps
        .bytes()
        .filter(|&c| c != b' ')
        .map(|c| {
            let (voice, pitch, gain) = stroke(if c == b'.' { fill } else { c });
            let pad = note(voice, pitch, gain);
            if c == b'.' { rest(pad) } else { pad }
        })
        .collect())
}

// The accents step around the backbeat. Bar five drops the kick out
// after beat one, then the snare answers the same rhythm the kick played.
fn palm_trick(i: usize) -> Node {
    let (foot, hand, top, reply) = [
        (
            "K..k ..K. .K.k ..k.",
            "..g. S..g .g.. S.g.",
            "Hi.h h.Hi h.H. hiH.",
            "X... .... ...r C...",
        ),
        (
            "K..k ..K. .K.. k..k",
            "..g. S..s ..g. S..g",
            "H.hi .iH. hiH. hih.",
            "...r C... .r.. .BT.",
        ),
        (
            "K.k. ...k K..k ..K.",
            ".g.. S.g. ..g. S.g.",
            "H.h. hiHi H..h .iH.",
            ".... C..r .B.. ...r",
        ),
        (
            "K..k ..K. .K.. ..k.",
            "..g. S..g .gsF ...s",
            "HiH. hih. H... ...h",
            ".... ...r .... TML.",
        ),
        (
            "K... .... .... ...k",
            "...s S.g. .F.g S.s.",
            "x..i ..Hi ..h. h.H.",
            "..B. C... ..Br C...",
        ),
        (
            "K..k ..K. .K.k ..K.",
            "..g. S..g ..s. S..g",
            "H.hi h.H. .iHi h.H.",
            "...r C... B..r ...b",
        ),
        (
            "K.k. ...k K..k .k..",
            ".g.. S..g ..g. S.s.",
            "H.h. hiHi H.h. i.Hi",
            "...B C..r ...B C..r",
        ),
        (
            "K..k ..K. K... ..k.",
            "..g. S..s .F.g ...S",
            "Hih. h.H. x... ....",
            "...B C... ..T. MLD.",
        ),
    ][i];
    col(vec![lane(top), lane(hand), lane(reply), lane(foot)])
}

// A fast chopped break, cut to half time in the middle. The kick keeps
// the pickup through the cut. The bar before the turnaround trades sixteenths for triplets.
fn frame_skip(i: usize) -> Node {
    let (kick, snare, hats, cut) = [
        (
            "K.K. .... ..Kk ....",
            ".... S..g .s.. S..g",
            "X.hi H.h. H.hi H.h.",
            ".... .... .r.. ...b",
        ),
        (
            "K..k ..K. ..K. .K..",
            "..g. S..s .g.. S.s.",
            "H.h. HiH. H.hi H.h.",
            ".... .... .... .t.M",
        ),
        (
            "K.K. ...k ..Kk ....",
            "...g S..g .s.. S.gf",
            "x.hi H.h. HiH. h.h.",
            ".... .... .b.. ....",
        ),
        (
            "K... ..K. .K.. ...k",
            ".s.g S..f ..sF .Sg.",
            "H.h. h.Hi H... ...h",
            ".... .... .... T..L",
        ),
        (
            "K..k ..K. ...k ..K.",
            ".... ..gg S... ...g",
            "X... h... H..i ..h.",
            ".... .B.. C... .r..",
        ),
        (
            "K... .k.. ..K. K..k",
            "...g ..s. S.g. ..ss",
            "H..h ..hi H... h.H.",
            "..r. .b.. C... .t..",
        ),
        (
            "K..k ..K. ...k ..K.",
            ".... ..gg S..g ...s",
            "H... h... HiHi ..h.",
            "..B. ...r C... M...",
        ),
        (
            "K... .... K... ....",
            "S..s .gsF Sgsg SfsF",
            "x... ..h. H... ..h.",
            ".... .B.. .... ..LD",
        ),
        (
            "K.K. .... ..Kk ....",
            "...g S..g .s.. S.gF",
            "X.hi HiH. H.hi H.h.",
            ".... C... .... C...",
        ),
        (
            "K..k ..K. K..k ..K.",
            "..g. S.s. .g.. S..g",
            "H.h. HiH. hiH. HiH.",
            ".... .... ..r. ..B.",
        ),
        (
            "K.k ... KK. ..k",
            "..g S.g .s. Sfs",
            "H.h Hih H.h H.h",
            "x.. ... ..T .M.",
        ),
        (
            "K.K. .... ..K. ...k",
            ".g.. S..s .s.F S...",
            "H.hi H.h. H... ...h",
            ".... .... ..T. .MLD",
        ),
    ][i];
    col(vec![lane(hats), lane(snare), lane(cut), lane(kick)])
}

// Three strokes, then two. The low tom anticipates beat one. In the
// middle the sticks keep playing straight while the other hand plays in 12.
fn back_alley(i: usize) -> Node {
    let clave = if i.is_multiple_of(2) {
        "R... ..R. .... R..."
    } else {
        ".... R... R... ...."
    };
    let (skin, bell, bass) = [
        (
            "..t. M..t .l.T ..ML",
            "..B. .b.. B..b ..B.",
            "K... ..k. ..K. ...k",
        ),
        (
            ".t.M ..t. M.l. ..LD",
            "B..b ..B. ..b. B...",
            "K... ..K. ...k ..K.",
        ),
        (
            "T.t. ..tM .t.. M.LD",
            "..B. .b.. B..b ..B.",
            "K... ..k. ..K. ...k",
        ),
        (
            "..mt ..T. .tmT ML.D",
            "B.b. ..B. ...b ..B.",
            "K... ..K. ...k ..K.",
        ),
        (
            "T.m .Lt M.t .LD",
            "..B. ..B. ..B. .b..",
            "K... ..K. ..k. ..K.",
        ),
        (
            "..T m.L .tM L.D",
            "B..b ..B. ..b. ..B.",
            "K... ..k. ...k ..K.",
        ),
        (
            "..t. M..t .l.T ..ML",
            "..B. .b.. B..b ..B.",
            "K... ..k. ..K. ...k",
        ),
        (
            "Ttm. ..L. TmTL .D..",
            "B..b ..B. ..b. B...",
            "K... ..K. ..k. K...",
        ),
    ][i];
    let chorus = match i {
        0 | 6 => "x... C... .... C...",
        3 | 7 => ".... C... .... CX..",
        4 | 5 => "..h ..h ..H ..h",
        _ => ".... C... ..c. C...",
    };
    col(vec![
        lane(clave),
        lane(bell),
        lane(skin),
        lane(chorus),
        lane(bass),
    ])
}

// Seven quarter notes, first grouped 2+2+3, then 3+2+2. The cymbals
// continue in pairs while the feet switch to groups of three.
fn v_seven(i: usize) -> Node {
    let (top, hand, foot) = [
        ("X.H. H.H. H.H.H.", "..S. ..S. ..S.g.", "Kk.K K.kK K.Kk.K"),
        ("H.H. x.H. H.H.H.", "..S. ..S. .sS.TM", "Kk.K K.kK K.Kk.."),
        ("X.H.H. H.H. H.H.", "..S.g. ..S. ..S.", "Kk.K.K K.kK K.Kk"),
        ("H.H.H. x.H. H...", "..S..F ..S. TMLD", "Kk.K.K K.kK K.K."),
        (
            "X.H. H.H. H.H.H.",
            "..S. ..S. ..S.g.",
            "Kk. K.k Kk. K.k Kk. K.k Kk.",
        ),
        (
            "H.H. x.H. H.H.H.",
            "..S. .gS. .sS.TM",
            "K.k Kk. K.k Kk. K.k Kk. K.k",
        ),
        (
            "X.H.H. H.H. H.H.",
            "..S..g ..S. ..S.",
            "Kk. K.k Kk. K.k Kk. K.k Kk.",
        ),
        ("H.H.H. x... X...", "..S..F TtML D.S.", "Kk.K.K K... K.K."),
    ][i];
    col(vec![lane(top), lane(hand), lane(foot)])
}

// The lion wakes in four calls. The distance between strokes contracts
// inside the same two-beat span, with a full breath before the last charge.
fn lionheart(i: usize) -> Node {
    let (drums, sticks, feet) = [
        ("D... .mL.", "X... ...R", "K... ..k."),
        ("D.M. .tM.", "..R. ..R.", "K... ...k"),
        ("D..M L..M", "X... R..r", "K... K..."),
        ("TtML D...", ".... X...", ".... K..."),
        ("D.m L.m", "R.. R.r", "K.. K.."),
        ("MtM LtL", "R.. ..R", "K.. K.."),
        ("DtMt LtMt", "X..r R..r", "K... K..."),
        ("D.L. M.T.", "X..B ..R.", "K... K..."),
        ("TtmMt LlmMt", "R.... R..r.", "K.... K...."),
        ("TtMtML TtMtML", "X..r.. R..r..", "K..... K....."),
        ("TtmMtML TtmMtML", "R...r.. R..r...", "K...... K......"),
        ("D.......", "X.......", "K......."),
        ("D..M L..M", "R.r. R..r", "K... K..."),
        ("TtML TtML", "X..R ..B.", "K... K..."),
        ("TtMmLl TtMmLl", "R..r.. B..r..", "K..... K....."),
        ("D.L. D...", "X.R. X...", "K.k. K..."),
    ][i];
    col(vec![lane(drums), lane(sticks), lane(feet)])
}
