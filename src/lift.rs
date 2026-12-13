//! A visual overlay only. Moving the real Voice would change the note's timing.
use super::Id;
use mirui::prelude::Fixed;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Tile {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Tile {
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Flight {
    origin: Tile,
    from: Tile,
    to: Tile,
    pub front: Id,
    pub back: Id,
    pub landing: bool,
    age: u16,
    tilt: i32,
}
impl Flight {
    pub fn pick(id: Id, origin: Tile) -> Self {
        Self {
            origin,
            from: origin,
            to: origin,
            front: id,
            back: 0,
            landing: false,
            age: 0,
            tilt: 0,
        }
    }
    pub fn follow(&mut self, x: i32, y: i32, phone: bool) {
        let k = if phone { 2 } else { 1 };
        let w = (self.origin.w * 11 / 10).clamp(134 * k, 234 * k);
        let h = (self.origin.h * 11 / 10).clamp(112 * k, 182 * k);
        self.tilt = if x < self.origin.x + self.origin.w / 2 {
            -3
        } else {
            3
        };
        self.to = Tile {
            x: x - w / 2,
            y: y - h / 2 - if phone { 156 } else { 22 },
            w,
            h,
        };
    }
    pub fn land(&mut self, target: Option<(Id, Tile)>) {
        self.from = self.tile(false);
        if let Some((id, to)) = target.filter(|(id, _)| *id != self.front) {
            self.back = self.front;
            self.front = id;
            self.to = to;
        } else {
            self.to = self.origin;
        }
        self.age = 0;
        self.landing = true;
    }
    fn phase(self) -> f32 {
        (self.age as f32 / if self.landing { 230. } else { 120. }).min(1.)
    }
    pub fn tile(self, back: bool) -> Tile {
        let t = self.phase();
        if back {
            let mut r = self.to.blend(self.origin, t * t * (3. - 2. * t));
            // Pass the displaced pad beneath the lifted one without
            // covering the controls when the row fills the whole board.
            let arc = 4. * t * (1. - t);
            let inset = (r.h as f32 * 0.11 * arc) as i32;
            r.y += inset + (inset / 2);
            r.h -= 2 * inset;
            return r;
        }
        let mut r = self.from.blend(self.to, 1. - (1. - t).powi(3));
        if self.landing {
            r.y -= (14. * 4. * t * (1. - t)) as i32;
        }
        r
    }
    pub fn angle(self) -> Fixed {
        let t = self.phase();
        Fixed::from_f32(self.tilt as f32 * if self.landing { (1. - t).powi(2) } else { t })
    }
    pub fn tick(&mut self, dt: u16) -> bool {
        self.age = self.age.saturating_add(dt.min(48)).min(230);
        self.landing && self.age >= 230
    }
    pub fn hides(self, id: Id) -> bool {
        self.front == id || self.back == id
    }
}
