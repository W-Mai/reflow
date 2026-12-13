//! Pointer motion is visual only. Commit one permutation on drop so the
//! scanner never sees a half-moved voice, even with overlapping selections.
use super::Id;
use mirui::prelude::Fixed;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Tile {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Tile {
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn intersects(self, b: Self) -> bool {
        self.x < b.x + b.w && self.x + self.w > b.x && self.y < b.y + b.h && self.y + self.h > b.y
    }
    fn center(self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    fn blend(self, b: Self, t: f32) -> Self {
        let lerp = |a: i32, b: i32| a + ((b - a) as f32 * t).round() as i32;
        Self {
            x: lerp(self.x, b.x),
            y: lerp(self.y, b.y),
            w: lerp(self.w, b.w).max(1),
            h: lerp(self.h, b.h).max(1),
        }
    }
}
fn rect(tiles: &[(Id, Tile)], id: Id) -> Option<Tile> {
    tiles.iter().find(|v| v.0 == id).map(|v| v.1)
}
/// Project the selected pad centres onto the real Mirui layout. No wrapping
/// across rows, partial moves or two sources in a single destination.
fn plan(tiles: &[(Id, Tile)], ids: &[Id], anchor: Id, hit: Id) -> Option<Vec<(Id, Id)>> {
    if hit == anchor || hit == 0 {
        return None;
    }
    let (ax, ay) = rect(tiles, anchor)?.center();
    let (bx, by) = rect(tiles, hit)?.center();
    let mut moves = Vec::new();
    for &id in ids {
        let (x, y) = rect(tiles, id)?.center();
        let &(dst, _) = tiles
            .iter()
            .find(|(_, r)| r.contains(x + bx - ax, y + by - ay))?;
        if moves.iter().any(|&(_, d)| d == dst) {
            return None;
        }
        moves.push((id, dst));
    }
    // Close each open chain. For A,B -> B,C this moves C into A,
    // instead of swapping A and B first and destroying B's original value.
    for i in 0..ids.len() {
        let (mut dest, source) = moves[i];
        if ids.contains(&source) {
            continue;
        }
        while let Some(&(prev, _)) = moves[..ids.len()].iter().find(|p| p.1 == dest) {
            dest = prev;
        }
        moves.push((source, dest));
    }
    Some(moves)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Card {
    id: Id,
    from: Tile,
    to: Tile,
    back: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Flight {
    cards: Vec<Card>,
    pub moves: Vec<(Id, Id)>,
    pub landing: bool,
    age: u16,
    tilt: i32,
    pub grab: Option<(i32, i32)>,
}
impl Flight {
    pub fn follow(
        &mut self,
        tiles: &[(Id, Tile)],
        ids: &[Id],
        anchor: Id,
        pointer: (i32, i32),
        hit: Id,
        phone: bool,
    ) {
        let Some(origin) = rect(tiles, anchor) else {
            return;
        };
        let (cx, cy) = origin.center();
        let (ax, ay) = self.grab.unwrap_or((cx, cy));
        let (x, y) = (cx + pointer.0 - ax, cy + pointer.1 - ay);
        let k = if phone { 2 } else { 1 };
        self.tilt = if x < cx { -3 } else { 3 };
        self.moves = plan(tiles, ids, anchor, hit).unwrap_or_default();
        self.cards.clear();
        for &id in ids {
            let Some(from) = rect(tiles, id) else {
                continue;
            };
            let (px, py) = from.center();
            let (w, h) = if ids.len() == 1 {
                (
                    (from.w * 11 / 10).clamp(134 * k, 234 * k),
                    (from.h * 11 / 10).clamp(112 * k, 182 * k),
                )
            } else {
                (from.w * 9 / 10, from.h * 9 / 10)
            };
            let to = Tile {
                x: x + px - cx - w / 2,
                y: y + py - cy - h / 2 - if phone { 120 } else { 18 },
                w,
                h,
            };
            self.cards.push(Card {
                id,
                from,
                to,
                back: false,
            });
        }
    }
    pub fn land(&mut self, tiles: &[(Id, Tile)], commit: bool) {
        let mut cards = Vec::new();
        if !commit {
            self.moves.clear();
        }
        for &(src, dst) in &self.moves {
            if !self.hides(src)
                && let (Some(from), Some(to)) = (rect(tiles, src), rect(tiles, dst))
            {
                cards.push(Card {
                    id: dst,
                    from,
                    to,
                    back: true,
                });
            }
        }
        for c in &self.cards {
            let id = self
                .moves
                .iter()
                .find(|p| p.0 == c.id)
                .map_or(c.id, |p| p.1);
            cards.push(Card {
                id,
                from: self.position(c),
                to: rect(tiles, id).unwrap_or(c.from),
                back: false,
            });
        }
        self.cards = cards;
        self.age = 0;
        self.landing = true;
    }
    pub fn keys(&self) -> Vec<u64> {
        self.cards
            .iter()
            .map(|c| u64::from(c.id) * 2 + u64::from(c.back))
            .collect()
    }
    pub fn tile(&self, id: Id) -> Tile {
        self.cards
            .iter()
            .find(|c| c.id == id)
            .map(|c| self.position(c))
            .unwrap_or_default()
    }
    fn phase(&self) -> f32 {
        (self.age as f32 / if self.landing { 230. } else { 120. }).min(1.)
    }
    fn position(&self, card: &Card) -> Tile {
        let t = self.phase();
        if card.back {
            let mut r = card.from.blend(card.to, t * t * (3. - 2. * t));
            let inset = (r.h as f32 * 0.11 * 4. * t * (1. - t)) as i32;
            r.y += inset + inset / 2;
            r.h -= 2 * inset;
            return r;
        }
        let mut r = card.from.blend(card.to, 1. - (1. - t).powi(3));
        if self.landing {
            r.y -= (14. * 4. * t * (1. - t)) as i32;
        }
        r
    }
    pub fn angle(&self) -> Fixed {
        let t = self.phase();
        Fixed::from_f32(self.tilt as f32 * if self.landing { (1. - t).powi(2) } else { t })
    }
    pub fn tick(&mut self, dt: u16) -> bool {
        self.age = self.age.saturating_add(dt.min(48)).min(230);
        self.landing && self.age >= 230
    }
    pub fn hides(&self, id: Id) -> bool {
        self.cards.iter().any(|c| c.id == id)
    }
    pub fn target(&self, id: Id) -> bool {
        !self.landing
            && self
                .moves
                .iter()
                .take(self.cards.len())
                .any(|&(_, dst)| dst == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{Action, Editor, Pane};
    use crate::score::Edit;
    fn row() -> (Editor, Vec<(Id, Tile)>) {
        let mut d = Editor::default();
        d.action(Action::Edit(Edit::Preset(6)));
        for i in 1..=6 {
            d.enter_note(i);
        }
        d.show(Pane::Select);
        let tiles = d
            .score
            .active()
            .children()
            .iter()
            .enumerate()
            .map(|(i, n)| {
                (
                    n.id,
                    Tile {
                        x: i as i32 * 100,
                        y: 0,
                        w: 92,
                        h: 96,
                    },
                )
            })
            .collect();
        (d, tiles)
    }

    #[test]
    fn backwards_box_add_cancel_then_overlapping_group_move_and_undo() {
        let (mut d, tiles) = row();
        let ids: Vec<_> = tiles.iter().map(|p| p.0).collect();
        let original = d.source().unwrap();
        let rev = d.revision;
        d.box_mode();
        d.begin_box(182, 80);
        d.drop_tiles(tiles.clone(), 5, 8);
        assert_eq!(d.marks, ids[..2]);
        d.additive(true);
        d.box_mode();
        d.begin_box(330, 20);
        d.box_move(tiles.clone(), 475, 40);
        assert_eq!(d.marks, vec![ids[0], ids[1], ids[3], ids[4]]);
        d.cancel_drag();
        assert_eq!(d.marks, ids[..2]);
        d.end_box();
        d.additive(false);
        d.drag(ids[0]);
        d.carry(tiles.clone(), 130, 30, ids[1]);
        assert_eq!(d.source().unwrap(), original);
        d.drop_tiles(tiles, 130, 30);
        assert_eq!(d.marks, ids[1..3]);
        assert_eq!(d.revision, rev + 1);
        assert_eq!(
            ids.iter()
                .map(|&id| d.score.sound(id).unwrap().pitch)
                .collect::<Vec<_>>(),
            [64, 60, 62, 65, 67, 69]
        );
        d.action(Action::Undo);
        assert_eq!(d.source().unwrap(), original);
        assert_eq!(d.marks, ids[..2]);
        d.action(Action::Redo);
        assert_eq!(d.marks, ids[1..3]);
    }

    #[test]
    fn out_of_bounds_group_returns_without_a_partial_move() {
        let (mut d, tiles) = row();
        d.tap(tiles[0].0);
        d.tap(tiles[2].0);
        let before = d.source().unwrap();
        let rev = d.revision;
        d.drag(tiles[0].0);
        d.drop_tiles(tiles, 453, 30);
        assert_eq!(d.source().unwrap(), before);
        assert_eq!(d.revision, rev);
        assert_eq!(d.marks.len(), 2);
        assert!(d.flight.as_ref().unwrap().landing);
        for _ in 0..16 {
            d.feedback(16);
        }
        assert!(d.flight.is_none());
    }
    #[test]
    fn projecting_two_rows_preserves_the_grid_and_rejects_collisions() {
        let mut tiles: Vec<_> = (0..6)
            .map(|n| {
                (
                    n + 1,
                    Tile {
                        x: (n as i32 % 3) * 100,
                        y: (n as i32 / 3) * 100,
                        w: 92,
                        h: 92,
                    },
                )
            })
            .collect();
        assert_eq!(
            plan(&tiles, &[1, 4], 1, 2).unwrap(),
            vec![(1, 2), (4, 5), (2, 1), (5, 4)]
        );
        tiles[1].1.w = 260;
        assert!(plan(&tiles, &[1, 2], 1, 2).is_none());
    }
}
