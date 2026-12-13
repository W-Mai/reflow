//! A score stores structure, weights and sounds, never x coordinates or note times.
#[cfg(feature = "studio")]
#[path = "clipboard.rs"]
mod clipboard;
use crate::harmony::{Change, Chord, Degree};
use crate::music::{Direction, Instrument, Sound};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub type Id = u32;

pub const BOARD: (i32, i32) = (1120, 338);
pub const MAX_BYTES: usize = 512 * 1024;
pub const MAX_BARS: usize = 16;
pub const MAX_TITLE: usize = 64;
pub const PRESETS: [&str; 7] = ["Bloom", "Orbit", "Weave", "Row", "Column", "Pairs", "Blank"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub version: u8,
    pub bpm: u16,
    pub beats: u8,
    pub gap: u8,
    pub direction: Direction,
    pub root: Node,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<Node>,
    #[serde(default)]
    pub chords: Vec<Chord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<usize>,
    /// Only user-supplied names are saved. Empty uses the localized label.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    // The playhead is transient. Keeping the first tree at root lets v1 files
    // with a single bar load unchanged.
    #[serde(skip)]
    pub page: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub id: Id,
    pub weight: u8,
    pub content: Content,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degree: Option<Degree>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Content {
    Pad(Sound),
    Group {
        column: bool,
        orbit: bool,
        children: Vec<Node>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    Split(bool),
    /// Enter a note (or a rest), replacing the cursor or inserting in scan order.
    Enter {
        pitch: Option<u8>,
        insert: bool,
    },
    Turn,
    Orbit,
    Delete,
    Swap(Id),
    Mute,
    Instrument(i8),
    Pitch(i8),
    Gain(i8),
    Weight(i8),
    Gap(i8),
    Tempo(i16),
    Beats,
    Rotate,
    Preset(usize),
    Step(i8),
    Reharmonize(Chord, Change),
    CopyBar,
    RemoveBar,
}

impl Node {
    pub fn children(&self) -> &[Node] {
        match &self.content {
            Content::Pad(_) => &[],
            Content::Group { children, .. } => children,
        }
    }
    pub fn find(&self, id: Id) -> Option<&Self> {
        if self.id == id {
            Some(self)
        } else {
            self.children().iter().find_map(|child| child.find(id))
        }
    }
    fn find_mut(&mut self, id: Id) -> Option<&mut Self> {
        if self.id == id {
            return Some(self);
        }
        if let Content::Group { children, .. } = &mut self.content {
            return children.iter_mut().find_map(|child| child.find_mut(id));
        }
        None
    }
    pub fn parent(&self, id: Id) -> Option<Id> {
        if self.children().iter().any(|c| c.id == id) {
            return Some(self.id);
        }
        self.children().iter().find_map(|c| c.parent(id))
    }
    pub fn first(&self) -> Id {
        self.children().first().map_or(self.id, Self::first)
    }
    pub fn first_audible(&self) -> Option<Id> {
        match &self.content {
            Content::Group { children, .. } => children.iter().find_map(Node::first_audible),
            Content::Pad(s) => (!s.muted && s.gain > 0).then_some(self.id),
        }
    }
    pub fn focus(&self) -> Id {
        self.first_audible().unwrap_or_else(|| self.first())
    }
    pub fn sound(&self) -> Option<Sound> {
        if let Content::Pad(s) = self.content {
            Some(s)
        } else {
            None
        }
    }
    pub fn orbit(&self) -> bool {
        matches!(self.content, Content::Group { orbit: true, .. })
    }
    pub fn column(&self) -> bool {
        matches!(self.content, Content::Group { column: true, .. })
    }
    // A change of container type rebuilds just that branch. Sibling reordering
    // preserves the keyed entities (including focus, effects and animation).
    pub fn key(&self) -> u64 {
        (u64::from(self.id) << 8)
            | (u64::from(self.weight) << 2)
            | match self.content {
                Content::Pad(_) => 0,
                Content::Group { column: false, .. } => 1,
                _ => 2,
            }
    }
    pub fn keys(&self, lap: u32) -> Vec<u64> {
        let mut keys: Vec<_> = self.children().iter().map(Self::key).collect();
        if self.orbit() && !keys.is_empty() {
            let offset = lap as usize % keys.len();
            keys.rotate_left(offset);
        }
        keys
    }
    fn highest(&self) -> Id {
        self.children()
            .iter()
            .map(Self::highest)
            .fold(self.id, Id::max)
    }
    pub fn minimum(&self, gap: u8) -> (i32, i32) {
        if self.children().is_empty() {
            return (46, 34);
        }
        let (mut w, mut h) = (0, 0);
        let gap = gap as i32;
        for child in self.children() {
            let (x, y) = child.minimum(gap as u8);
            if self.column() {
                w = w.max(x);
                h += y + gap;
            } else {
                w += x + gap;
                h = h.max(y);
            }
        }
        if self.column() {
            (w, h - gap)
        } else {
            (w - gap, h)
        }
    }
    fn check(&self, ids: &mut BTreeSet<Id>, depth: u8, chord: Chord) -> Result<(), &'static str> {
        if depth > 10 || ids.len() >= 127 {
            return Err("分组过深或音块过多");
        }
        if self.id == 0
            || self.id > 1_000_000
            || !ids.insert(self.id)
            || !(1..=8).contains(&self.weight)
        {
            return Err("音块编号或大小有误");
        }
        if let Some(degree) = self.degree
            && !self.sound().is_some_and(|s| chord.valid(degree, s))
        {
            return Err("和弦设置有误");
        }
        match &self.content {
            Content::Pad(s) => {
                if !(24..=96).contains(&s.pitch) || s.gain > 100 || !s.feel.valid() {
                    return Err("声音参数有误");
                }
            }
            Content::Group { children, .. } => {
                if children.len() < 2 {
                    return Err("每组至少需要两个音块");
                }
                for child in children {
                    child.check(ids, depth + 1, chord)?;
                }
            }
        }
        Ok(())
    }
}

impl Score {
    fn valid_title(title: &str) -> bool {
        title.chars().count() <= MAX_TITLE
            && !title.chars().any(|c| {
                c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
    }
    /// Rename this copy of the score without changing the playhead or the library.
    pub fn rename(&mut self, name: &str) -> Result<(), &'static str> {
        let name = name.trim();
        if name.is_empty() || !Self::valid_title(name) {
            return Err("请输入 1 至 64 个字符的曲名");
        }
        self.title = name.to_owned();
        Ok(())
    }
    pub fn chord(&self) -> Chord {
        self.chords.get(self.page).copied().unwrap_or_default()
    }
    pub fn count(&self) -> usize {
        self.bars.len() + 1
    }
    pub fn active(&self) -> &Node {
        if self.page == 0 {
            &self.root
        } else {
            &self.bars[self.page - 1]
        }
    }
    fn active_mut(&mut self) -> &mut Node {
        if self.page == 0 {
            &mut self.root
        } else {
            &mut self.bars[self.page - 1]
        }
    }

    pub fn from_json(json: &str) -> Result<Self, &'static str> {
        if json.len() > MAX_BYTES {
            return Err("文件过大");
        }
        let mut s: Self = serde_json::from_str(json).map_err(|_| "无法识别乐谱格式")?;
        // Pre-harmony scores have absolute pitches only. Keep every note.
        if s.chords.is_empty() {
            s.chords = vec![Chord::default(); s.count()];
        }
        s.title = s.title.trim().to_owned();
        s.validate()?;
        Ok(s)
    }
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if !Self::valid_title(&self.title) {
            return Err("请输入 1 至 64 个字符的曲名");
        }
        if self.track.is_some_and(|i| i >= songs::TITLES.len())
            || self.version != 1
            || !(45..=200).contains(&self.bpm)
            || !(1..=12).contains(&self.beats)
            || !(2..=24).contains(&self.gap)
        {
            return Err("乐谱设置有误");
        }
        if self.count() > MAX_BARS {
            return Err("最多支持十六小节");
        }
        if self.chords.len() != self.count() || self.chords.iter().any(|c| c.root >= 12) {
            return Err("和弦设置有误");
        }
        for (bar, &chord) in std::iter::once(&self.root)
            .chain(&self.bars)
            .zip(&self.chords)
        {
            bar.check(&mut BTreeSet::new(), 0, chord)?;
            let (w, h) = bar.minimum(self.gap);
            if w > BOARD.0 || h > BOARD.1 {
                return Err("空间不足，请调小间距或切换行列");
            }
        }
        Ok(())
    }
    pub fn sound(&self, id: Id) -> Option<Sound> {
        self.active().find(id)?.sound()
    }
    pub fn group(&self, id: Id) -> Option<&Node> {
        self.active().find(self.active().parent(id)?)
    }
    pub fn node(&self, id: Id) -> &Node {
        self.active().find(id).unwrap_or(self.active())
    }
    /// Insert a numeric phrase as a single transaction. Each explicit barline
    /// creates a fresh measure with the same chord, leaving later bars intact.
    pub fn write_phrase(
        &mut self,
        id: Id,
        insert: bool,
        octave: u8,
        text: &str,
    ) -> Result<Id, &'static str> {
        const INVALID: &str = "请用 0-8 写音，- 延长，| 分节";
        if text.len() > 2048 {
            return Err("文件过大");
        }
        let mut score = self.clone();
        let mut cursor = id;
        let mut append = insert;
        let mut has_note = false;
        for ch in text.chars().filter(|c| !c.is_whitespace()) {
            match ch {
                '0'..='8' => {
                    let pitch = score.chord().degree_pitch(octave, ch as u8 - b'0');
                    cursor = score.apply(
                        cursor,
                        Edit::Enter {
                            pitch,
                            insert: append,
                        },
                    )?;
                    append = true;
                    has_note = true;
                }
                '-' if has_note && score.node(cursor).weight < 8 => {
                    score.apply(cursor, Edit::Weight(1))?;
                }
                '|' if has_note => {
                    let mut first = score.node(cursor).clone();
                    first.weight = 1;
                    score.apply(cursor, Edit::CopyBar)?;
                    *score.active_mut() = first;
                    has_note = false;
                    append = false;
                }
                _ => return Err(INVALID),
            }
        }
        if !has_note {
            return Err(INVALID);
        }
        *self = score;
        Ok(cursor)
    }
    #[cfg(feature = "studio")]
    pub(crate) fn permute(&mut self, moves: &[(Id, Id)]) {
        let sounds: Vec<_> = moves
            .iter()
            .map(|&(from, to)| {
                let n = self.node(from);
                (to, n.content.clone(), n.degree)
            })
            .collect();
        for (to, content, degree) in sounds {
            let n = self.active_mut().find_mut(to).unwrap();
            n.content = content;
            n.degree = degree;
        }
    }
    pub fn apply(&mut self, id: Id, edit: Edit) -> Result<Id, &'static str> {
        use Edit::*;
        // Also accept legacy scores deserialized directly by a host.
        if self.chords.is_empty() {
            self.chords.resize(self.count(), Chord::default());
        }
        if self.page >= self.count() || self.chords.len() != self.count() {
            return Err("和弦设置有误");
        }
        let mut selected = id;
        let chord = self.chord();
        let mut sound = self.sound(id).ok_or("请先选中音块")?;
        match edit {
            Preset(i) => {
                *self = preset(i);
                selected = self.active().focus();
            }
            Reharmonize(next, mode) => {
                if next.root >= 12 {
                    return Err("和弦设置有误");
                }
                if next != chord {
                    self.active_mut().reharmonize(chord, next, mode);
                    self.chords[self.page] = next;
                }
            }
            CopyBar => {
                if self.count() >= MAX_BARS {
                    return Err("最多支持十六小节");
                }
                self.bars.insert(self.page, self.active().clone());
                self.page += 1;
                self.chords.insert(self.page, chord);
            }
            RemoveBar => {
                if !self.bars.is_empty() {
                    self.chords.remove(self.page);
                    if self.page == 0 {
                        self.root = self.bars.remove(0);
                    } else {
                        self.bars.remove(self.page - 1);
                        self.page = self.page.min(self.bars.len());
                    }
                    selected = self.active().focus();
                }
            }
            Rotate => self.direction = self.direction.turn(),
            Beats => self.beats = self.beats % 12 + 1,
            Tempo(by) => self.bpm = self.bpm.saturating_add_signed(by).clamp(45, 200),
            Gap(by) => self.gap = self.gap.saturating_add_signed(by).clamp(2, 24),
            Weight(by) => {
                let n = self.active_mut().find_mut(id).unwrap();
                n.weight = n.weight.saturating_add_signed(by).clamp(1, 8);
            }
            Turn | Orbit | Delete => {
                let parent = self.active().parent(id).ok_or("请先拆分音块")?;
                let p = self.active_mut().find_mut(parent).unwrap();
                let Content::Group {
                    column,
                    orbit,
                    children,
                } = &mut p.content
                else {
                    unreachable!()
                };
                match edit {
                    Turn => *column = !*column,
                    Orbit => *orbit = !*orbit,
                    _ => {
                        let index = children.iter().position(|c| c.id == id).unwrap();
                        children.remove(index);
                        selected = children[index.min(children.len() - 1)].first();
                        if children.len() == 1 {
                            let mut last = children.pop().unwrap();
                            last.weight = p.weight;
                            *p = last;
                        }
                    }
                }
            }
            Enter { pitch, insert } => {
                if let Some(note) = pitch {
                    if !(24..=96).contains(&note) {
                        return Err("声音参数有误");
                    }
                    sound.pitch = note;
                    if !sound.instrument.pitched() {
                        sound.instrument = crate::music::Instrument::Bell;
                    }
                    if sound.gain == 0 {
                        sound.gain = 75;
                    }
                }
                sound.muted = pitch.is_none();
                if insert {
                    let new = self.apply(id, Split(self.direction.vertical()))?;
                    // Split places a pad after the cursor in tree order. For a
                    // reverse scan, move it before its neighbour instead.
                    if self.direction.reverse() {
                        let group = self.active().parent(new).unwrap();
                        let parent = self.active_mut().find_mut(group).unwrap();
                        if let Content::Group { children, .. } = &mut parent.content {
                            let at = children.iter().position(|c| c.id == new).unwrap();
                            children.swap(at - 1, at);
                        }
                    }
                    selected = new;
                }
                let node = self.active_mut().find_mut(selected).unwrap();
                node.degree = None;
                node.content = Content::Pad(sound);
            }
            Split(column) => {
                let next = self.active().highest() + 1;
                let mut extra = sound;
                let mut degree = self.node(id).degree;
                if column != self.direction.vertical() && extra.instrument.pitched() {
                    extra.pitch = chord.fifth(extra);
                    degree = None;
                }
                extra.muted = false;
                let new = Node {
                    id: next,
                    degree,
                    weight: 1,
                    content: Content::Pad(extra),
                };
                if let Some(parent) = self.active().parent(id)
                    && let Some(Node {
                        content:
                            Content::Group {
                                column: axis,
                                children,
                                ..
                            },
                        ..
                    }) = self.active_mut().find_mut(parent)
                    && *axis == column
                {
                    let at = children.iter().position(|n| n.id == id).unwrap();
                    children.insert(at + 1, new);
                } else {
                    let old = self.active_mut().find_mut(id).unwrap();
                    let mut first = old.clone();
                    first.weight = 1;
                    old.id = next + 1;
                    old.degree = None;
                    old.content = Content::Group {
                        column,
                        orbit: false,
                        children: vec![first, new],
                    };
                }
                selected = next;
            }
            Swap(other) => {
                let second = self.sound(other).ok_or("请拖到另一个音块上")?;
                let (a, b) = (self.node(id).degree, self.node(other).degree);
                self.active_mut().find_mut(id).unwrap().degree = b;
                self.active_mut().find_mut(other).unwrap().degree = a;
                self.active_mut().find_mut(id).unwrap().content = Content::Pad(second);
                self.active_mut().find_mut(other).unwrap().content = Content::Pad(sound);
                selected = other;
            }
            _ => {
                match edit {
                    Instrument(by) => {
                        let all = crate::music::Instrument::ALL;
                        sound.instrument =
                            all[(sound.instrument as i8 + by).rem_euclid(all.len() as i8) as usize];
                    }
                    Step(by) => sound.pitch = chord.step(sound, by),
                    Pitch(by) => sound.pitch = sound.pitch.saturating_add_signed(by).clamp(24, 96),
                    Mute => sound.muted = !sound.muted,
                    Gain(by) => sound.gain = sound.gain.saturating_add_signed(by).clamp(0, 100),
                    _ => unreachable!(),
                }
                let n = self.active_mut().find_mut(id).unwrap();
                if !sound.instrument.pitched()
                    || n.sound().is_some_and(|old| old.pitch != sound.pitch)
                {
                    n.degree = None;
                }
                n.content = Content::Pad(sound);
            }
        }
        self.validate()?;
        Ok(selected)
    }
}

// Presets use exactly the same document format as user arrangements.
fn pad(inst: Instrument, pitch: u8) -> Node {
    note_at_gain(inst, pitch, 75)
}
fn note_at_gain(inst: Instrument, pitch: u8, gain: u8) -> Node {
    Node {
        id: 0,
        degree: None,
        weight: 1,
        content: Content::Pad(Sound {
            gain,
            ..Sound::new(inst, pitch)
        }),
    }
}
fn group(column: bool, orbit: bool, children: Vec<Node>) -> Node {
    Node {
        id: 0,
        degree: None,
        weight: 1,
        content: Content::Group {
            column,
            orbit,
            children,
        },
    }
}
fn row(c: Vec<Node>) -> Node {
    group(false, false, c)
}
fn col(c: Vec<Node>) -> Node {
    group(true, false, c)
}
fn rest(mut n: Node) -> Node {
    if let Content::Pad(sound) = &mut n.content {
        sound.muted = true;
    }
    n
}
fn wide(mut n: Node, w: u8) -> Node {
    n.weight = w;
    n
}
fn kit() -> Node {
    use Instrument::*;
    row(vec![
        pad(Kick, 34),
        rest(pad(Hat, 87)),
        pad(Snare, 50),
        pad(Hat, 84),
        pad(Kick, 34),
        rest(pad(Hat, 87)),
        pad(Snare, 50),
        pad(Hat, 87),
    ])
}
fn number(n: &mut Node, current: &mut Id) {
    *current += 1;
    n.id = *current;
    if let Content::Group { children, .. } = &mut n.content {
        for c in children {
            number(c, current);
        }
    }
}

#[path = "pattern.rs"]
pub mod pattern;
#[path = "songs.rs"]
pub mod songs;
pub fn preset(i: usize) -> Score {
    if (songs::FIRST..songs::FIRST + songs::TITLES.len()).contains(&i) {
        return songs::song(i - songs::FIRST);
    }
    use Instrument::*;
    let (bpm, beats, mut root) = match i {
        0 => (
            104,
            4,
            col(vec![
                wide(
                    row(vec![
                        wide(note_at_gain(Bell, 50, 88), 2),
                        col(vec![
                            note_at_gain(Pluck, 57, 66),
                            note_at_gain(Glass, 65, 83),
                        ]),
                        wide(
                            row(vec![
                                note_at_gain(Reed, 60, 68),
                                col(vec![
                                    note_at_gain(Glass, 64, 79),
                                    note_at_gain(Pluck, 69, 56),
                                ]),
                            ]),
                            2,
                        ),
                        note_at_gain(Bell, 57, 62),
                    ]),
                    4,
                ),
                kit(),
            ]),
        ),
        1 => (
            108,
            4,
            col(vec![
                wide(
                    group(
                        false,
                        true,
                        vec![
                            pad(Bell, 50),
                            pad(Pluck, 57),
                            rest(pad(Glass, 62)),
                            pad(Reed, 60),
                            pad(Glass, 65),
                        ],
                    ),
                    4,
                ),
                kit(),
            ]),
        ),
        2 => (
            126,
            6,
            col(vec![
                wide(
                    group(
                        false,
                        true,
                        vec![
                            pad(Glass, 74),
                            pad(Pluck, 69),
                            rest(pad(Bell, 65)),
                            pad(Bell, 62),
                            pad(Reed, 64),
                        ],
                    ),
                    2,
                ),
                wide(row(vec![pad(Bass, 38), pad(Bass, 41), pad(Bass, 36)]), 2),
                group(
                    false,
                    true,
                    vec![
                        pad(Kick, 33),
                        rest(pad(Hat, 75)),
                        pad(Hat, 83),
                        pad(Snare, 51),
                        pad(Hat, 82),
                        rest(pad(Hat, 75)),
                        pad(Kick, 35),
                    ],
                ),
            ]),
        ),
        6 => (108, 4, pad(Bell, 60)),
        _ => {
            let (a, b, c, d) = (pad(Bell, 50), pad(Pluck, 57), pad(Reed, 60), pad(Glass, 65));
            let keys = match i {
                3 => row(vec![a, b, c, d]),
                4 => col(vec![a, b, c, d]),
                _ => row(vec![col(vec![a, b]), col(vec![c, d])]),
            };
            (108, 4, col(vec![wide(keys, 4), kit()]))
        }
    };
    number(&mut root, &mut 0);
    Score {
        track: None,
        title: String::new(),
        chords: vec![Chord::default()],
        bars: vec![],
        page: 0,
        version: 1,
        bpm,
        beats,
        gap: 8,
        direction: Direction::Right,
        root,
    }
}
