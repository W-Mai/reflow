//! A pad selection is a small, independently validated one-bar score.
//! Clipboard data never carries editor handles, commands or file paths.
use super::*;
const HEADER: &str = "Reflow pads v1\n";

fn prune(node: &Node, ids: &[Id], lap: u32) -> Option<Node> {
    if node.sound().is_some() {
        return ids.contains(&node.id).then(|| node.clone());
    }
    let mut children: Vec<_> = node
        .keys(lap)
        .into_iter()
        .filter_map(|k| prune(node.find((k >> 8) as Id)?, ids, lap))
        .collect();
    match children.len() {
        0 => None,
        1 => children.pop(),
        _ => Some(Node {
            content: Content::Group {
                children,
                orbit: node.orbit(),
                column: node.column(),
            },
            id: node.id,
            degree: None,
            weight: node.weight,
        }),
    }
}
fn renumber(n: &mut Node, counter: &mut Id, ids: &mut Vec<Id>, same_chord: bool) {
    *counter += 1;
    n.id = *counter;
    if !same_chord {
        n.degree = None;
    }
    match &mut n.content {
        Content::Pad(_) => ids.push(n.id),
        Content::Group { children, .. } => {
            for child in children {
                renumber(child, counter, ids, same_chord);
            }
        }
    }
}
fn anchor(n: &Node, targets: &[Id], reverse: bool) -> Option<Id> {
    if n.sound().is_some() {
        return targets.contains(&n.id).then_some(n.id);
    }
    let hits: Vec<_> = n
        .children()
        .iter()
        .filter_map(|c| anchor(c, targets, reverse))
        .collect();
    if hits.len() == n.children().len()
        && hits
            .iter()
            .zip(n.children())
            .all(|(id, node)| *id == node.id)
    {
        return Some(n.id);
    }
    if reverse {
        hits.first().copied()
    } else {
        hits.last().copied()
    }
}

impl Score {
    pub(crate) fn clip(&self, ids: &[Id], lap: u32) -> Option<String> {
        let bar = Score {
            root: prune(self.active(), ids, lap)?,
            page: 0,
            bars: vec![],
            track: None,
            title: String::new(),
            chords: vec![self.chord()],
            bpm: self.bpm,
            beats: self.beats,
            version: 1,
            gap: self.gap,
            direction: self.direction,
        };
        Some(format!("{HEADER}{}", serde_json::to_string(&bar).ok()?))
    }

    /// Insert after the selected region in scan order. Only the scratch
    /// document is touched until every size, ID and pitch has been checked.
    pub(crate) fn with_clip(
        &self,
        text: &str,
        targets: &[Id],
    ) -> Result<(Self, Vec<Id>), &'static str> {
        let src = Score::from_json(text.strip_prefix(HEADER).ok_or("请先复制音块")?)?;
        if src.count() != 1 {
            return Err("无法识别乐谱格式");
        }
        let reverse = self.direction.reverse();
        let axis = self.direction.vertical();
        let id = anchor(self.active(), targets, reverse).ok_or("请先选中音块")?;
        let mut next = self.clone();
        let mut count = next.active().highest();
        let mut ids = Vec::new();
        let same_chord = src.chord() == self.chord();
        let mut copy = src.root;
        renumber(&mut copy, &mut count, &mut ids, same_chord);
        let parent = next.group(id).filter(|n| n.column() == axis).map(|n| n.id);
        let root = next.active_mut();
        let (group, at) = if let Some(p) = parent {
            let group = root.find_mut(p).unwrap();
            let index = group.children().iter().position(|n| n.id == id).unwrap();
            (group, index + usize::from(!reverse))
        } else {
            let here = root.find_mut(id).unwrap();
            if !here.children().is_empty() && here.column() == axis && !here.orbit() {
                let at = if reverse { 0 } else { here.children().len() };
                (here, at)
            } else {
                let mut old = here.clone();
                old.weight = 1;
                here.id = count + 1;
                here.degree = None;
                here.content = Content::Group {
                    column: axis,
                    orbit: false,
                    children: vec![old],
                };
                (here, usize::from(!reverse))
            }
        };
        if let Content::Group { children, .. } = &mut group.content {
            if !copy.children().is_empty() && copy.column() == axis && !copy.orbit() {
                if let Content::Group {
                    children: items, ..
                } = copy.content
                {
                    children.splice(at..at, items);
                }
            } else {
                children.insert(at, copy);
            }
        }
        next.validate()?;
        Ok((next, ids))
    }
}
