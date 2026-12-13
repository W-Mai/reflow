//! Reflow source is one Rust macro invocation. The reader accepts just that
//! grammar. It never expands a user macro, compiles a file or evaluates a call.
use crate::{
    harmony::{Chord, Degree, Quality},
    music::{Direction, Instrument, Sound},
    score::{Content, MAX_BARS, MAX_BYTES, Node, Score},
};
use std::{collections::BTreeSet, fmt::Write};
use syn::{
    Ident, LitBool, LitInt, LitStr, Token, braced, parenthesized,
    parse::{Parse, ParseStream, Result},
};

/// Define a module's `score()` from the same declarations the studio reads.
/// For untrusted text use [Score::from_rust] to receive an error instead.
#[macro_export]
macro_rules! song {
    ($($body:tt)*) => {
        pub fn score() -> $crate::score::Score {
            $crate::score::Score::from_rust(concat!("reflow::song! {", stringify!($($body)*), "}"))
                .expect("invalid Reflow song declaration")
        }
    };
}

const NAMES: [&str; 12] = [
    "C", "Cs", "D", "Eb", "E", "F", "Fs", "G", "Ab", "A", "Bb", "B",
];

impl Score {
    /// All measures, starting at bar one. Playback position is deliberately transient.
    pub fn to_rust(&self) -> std::result::Result<String, &'static str> {
        self.validate()?;
        let mut out = String::from("reflow::song! {\n");
        write!(
            out,
            "    Song({:?}, bpm: {}, beats: {}, gap: {}, direction: {:?}",
            self.title, self.bpm, self.beats, self.gap, self.direction
        )
        .unwrap();
        if let Some(track) = self.track {
            write!(out, ", track: {track}").unwrap();
        }
        out.push_str(") {\n");
        for (node, chord) in std::iter::once(&self.root)
            .chain(&self.bars)
            .zip(&self.chords)
        {
            writeln!(
                out,
                "        Bar({}, {:?}) {{",
                NAMES[chord.root as usize], chord.quality
            )
            .unwrap();
            emit(node, 3, &mut out);
            out.push_str("        }\n");
        }
        out.push_str("    }\n}\n");
        if out.len() > MAX_BYTES {
            return Err("文件过大");
        }
        Ok(out)
    }

    /// Parse a single declarative Rust song. No arbitrary Rust is executed.
    pub fn from_rust(text: &str) -> std::result::Result<Self, String> {
        if text.len() > MAX_BYTES {
            return Err("文件过大".into());
        }
        let Song(s) = syn::parse_str::<Song>(text.trim_start_matches('\u{feff}'))
            .map_err(|e| e.to_string())?;
        s.validate().map_err(str::to_owned)?;
        Ok(s)
    }
}

fn emit(node: &Node, depth: usize, out: &mut String) {
    let indent = "    ".repeat(depth);
    out.push_str(&indent);
    match &node.content {
        Content::Group { column, .. } => out.push_str(if *column { "Column(" } else { "Row(" }),
        Content::Pad(s) => {
            let name = if s.muted { "Rest" } else { "Note" };
            write!(
                out,
                "{name}({}{}, {:?}, ",
                NAMES[(s.pitch % 12) as usize],
                s.pitch / 12 - 1,
                s.instrument
            )
            .unwrap();
        }
    }
    write!(out, "id: {}", node.id).unwrap();
    if node.weight != 1 {
        write!(out, ", grow: {}", node.weight).unwrap();
    }
    match &node.content {
        Content::Group {
            children, orbit, ..
        } => {
            if *orbit {
                out.push_str(", orbit: true");
            }
            out.push_str(") {\n");
            for child in children {
                emit(child, depth + 1, out);
            }
            writeln!(out, "{indent}}}").unwrap();
        }
        Content::Pad(s) => {
            write!(out, ", gain: {}", s.gain).unwrap();
            if let Some(d) = node.degree {
                write!(out, ", degree: ({}, {})", d.step, d.alteration).unwrap();
            }
            if s.feel.swing != 0 {
                write!(out, ", swing: {}", s.feel.swing).unwrap();
            }
            if s.feel.human != 0 {
                write!(out, ", human: {}", s.feel.human).unwrap();
            }
            if s.feel.repeats != 1 {
                write!(out, ", ratchet: {}", s.feel.repeats).unwrap();
            }
            out.push_str(")\n");
        }
    }
}

fn word(input: ParseStream, name: &str) -> Result<()> {
    let id: Ident = input.parse()?;
    if id != name {
        return Err(syn::Error::new(id.span(), format!("expected {name}")));
    }
    Ok(())
}

fn number<T: std::str::FromStr>(input: ParseStream) -> Result<T>
where
    T::Err: std::fmt::Display,
{
    let lit: LitInt = input.parse()?;
    if !lit.suffix().is_empty() {
        return Err(input.error("expected an integer without a suffix"));
    }
    lit.base10_parse()
}

fn choice<T: Copy + std::fmt::Debug>(input: ParseStream, items: &[T]) -> Result<T> {
    let name: Ident = input.parse()?;
    items
        .iter()
        .copied()
        .find(|x| name == format!("{x:?}"))
        .ok_or_else(|| input.error(format!("unknown name {name}")))
}

fn pitch_class(name: &str) -> Option<u8> {
    match name {
        "Db" => Some(1),
        "Ds" => Some(3),
        "Gb" => Some(6),
        "Gs" => Some(8),
        "As" => Some(10),
        _ => NAMES.iter().position(|&n| name == n).map(|i| i as u8),
    }
}

fn pitch(input: ParseStream) -> Result<u8> {
    if input.peek(LitInt) {
        return number(input);
    }
    let name = input.parse::<Ident>()?.to_string();
    let (note, octave) = name.split_at(
        name.find(|c: char| c.is_ascii_digit())
            .unwrap_or(name.len()),
    );
    let midi = pitch_class(note)
        .zip(octave.parse::<u8>().ok())
        .map(|(n, o)| (u16::from(o) + 1) * 12 + u16::from(n));
    midi.and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| input.error("expected a note like C4, Fs4 or Bb3"))
}

// Properties can be reordered. Reject misspellings and duplicates, including
// properties that only make sense on a different kind of layout node.
fn fields(input: ParseStream, mut read: impl FnMut(&str) -> Result<()>) -> Result<()> {
    let mut seen = BTreeSet::new();
    while !input.is_empty() {
        let name = input.parse::<Ident>()?.to_string();
        input.parse::<Token![:]>()?;
        if !seen.insert(name.clone()) {
            return Err(input.error(format!("duplicate {name}")));
        }
        read(&name)?;
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
    }
    Ok(())
}
fn comma(input: ParseStream) -> Result<()> {
    if !input.is_empty() {
        input.parse::<Token![,]>()?;
    }
    Ok(())
}
struct Song(Score);
impl Parse for Song {
    fn parse(input: ParseStream) -> Result<Self> {
        word(input, "reflow")?;
        input.parse::<Token![::]>()?;
        word(input, "song")?;
        input.parse::<Token![!]>()?;
        let body;
        braced!(body in input);
        word(&body, "Song")?;
        let args;
        parenthesized!(args in body);
        let title = args.parse::<LitStr>()?.value();
        comma(&args)?;
        let (mut bpm, mut beats, mut gap, mut direction, mut track) =
            (108, 4, 8, Direction::Right, None);
        fields(&args, |k| {
            match k {
                "bpm" => bpm = number(&args)?,
                "beats" => beats = number(&args)?,
                "gap" => gap = number(&args)?,
                "direction" => {
                    direction = choice(
                        &args,
                        &[
                            Direction::Right,
                            Direction::Down,
                            Direction::Left,
                            Direction::Up,
                        ],
                    )?
                }
                "track" => track = Some(number(&args)?),
                _ => return Err(args.error(format!("unknown song property {k}"))),
            }
            Ok(())
        })?;
        let bars;
        braced!(bars in body);
        let mut roots = vec![];
        let mut chords = vec![];
        while !bars.is_empty() {
            if roots.len() >= MAX_BARS {
                return Err(bars.error("too many bars"));
            }
            word(&bars, "Bar")?;
            let spec;
            parenthesized!(spec in bars);
            let root = pitch_class(&spec.parse::<Ident>()?.to_string())
                .ok_or_else(|| spec.error("invalid root"))?;
            spec.parse::<Token![,]>()?;
            let quality = choice(&spec, &Quality::ALL)?;
            let layout;
            braced!(layout in bars);
            let mut used = BTreeSet::new();
            let mut node = read_node(&layout, 0, &mut 0, &mut used)?;
            assign_ids(&mut node, &mut used, &mut 1);
            roots.push(node);
            chords.push(Chord::new(root, quality));
        }
        if roots.is_empty() {
            return Err(bars.error("expected a bar"));
        }
        let root = roots.remove(0);
        Ok(Self(Score {
            title,
            track,
            bpm,
            beats,
            gap,
            direction,
            root,
            bars: roots,
            chords,
            page: 0,
        }))
    }
}

fn assign_ids(node: &mut Node, used: &mut BTreeSet<u32>, next: &mut u32) {
    if node.id == 0 {
        while used.contains(next) {
            *next += 1;
        }
        node.id = *next;
        *next += 1;
    }
    if let Content::Group { children, .. } = &mut node.content {
        for child in children {
            assign_ids(child, used, next);
        }
    }
}

fn read_node(
    input: ParseStream,
    depth: usize,
    count: &mut usize,
    used: &mut BTreeSet<u32>,
) -> Result<Node> {
    if depth > 10 || *count >= 127 {
        return Err(input.error("layout limit exceeded"));
    }
    *count += 1;
    let name = input.parse::<Ident>()?.to_string();
    let args;
    parenthesized!(args in input);
    let mut pad = match name.as_str() {
        "Row" | "Column" => None,
        "Note" | "Rest" => {
            let pitch = pitch(&args)?;
            args.parse::<Token![,]>()?;
            let mut sound = Sound::new(choice(&args, &Instrument::ALL)?, pitch);
            sound.muted = name == "Rest";
            comma(&args)?;
            Some(sound)
        }
        _ => return Err(input.error("expected Row, Column, Note or Rest")),
    };
    let (mut id, mut weight, mut orbit, mut degree) = (0, 1, false, None);
    fields(&args, |key| {
        match (key, pad.as_mut()) {
            ("id", _) => {
                id = number(&args)?;
                if id == 0 || !used.insert(id) {
                    return Err(args.error("invalid or duplicate id"));
                }
            }
            ("grow", _) => weight = number(&args)?,
            ("orbit", None) => orbit = args.parse::<LitBool>()?.value,
            ("gain", Some(s)) => s.gain = number(&args)?,
            ("swing", Some(s)) => s.feel.swing = number(&args)?,
            ("human", Some(s)) => s.feel.human = number(&args)?,
            ("ratchet", Some(s)) => s.feel.repeats = number(&args)?,
            ("degree", Some(_)) => {
                let d;
                parenthesized!(d in args);
                let step = number(&d)?;
                d.parse::<Token![,]>()?;
                degree = Some(Degree {
                    step,
                    alteration: number(&d)?,
                });
            }
            _ => return Err(args.error(format!("unknown {name} property {key}"))),
        }
        Ok(())
    })?;
    let content = if let Some(sound) = pad {
        Content::Pad(sound)
    } else {
        let group;
        braced!(group in input);
        let mut children = vec![];
        while !group.is_empty() {
            children.push(read_node(&group, depth + 1, count, used)?);
        }
        Content::Group {
            column: name == "Column",
            orbit,
            children,
        }
    };
    Ok(Node {
        id,
        weight,
        degree,
        content,
    })
}
impl Score {
    /// Capture the selected measure in its current playback order.
    pub fn snapshot(&self, lap: u32) -> Score {
        let score = self;
        fn order(n: &mut Node, lap: u32) {
            if let Content::Group {
                children, orbit, ..
            } = &mut n.content
            {
                if *orbit {
                    let amount = lap as usize % children.len();
                    children.rotate_left(amount);
                }
                for child in children {
                    order(child, lap);
                }
            }
        }
        let mut bar = Score {
            root: score.active().clone(),
            bars: vec![],
            chords: vec![score.chord()],
            track: None,
            title: score.title.clone(),
            page: 0,
            bpm: score.bpm,
            beats: score.beats,
            gap: score.gap,
            direction: score.direction,
        };
        order(&mut bar.root, lap);
        bar
    }
}
