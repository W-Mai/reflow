//! Mount a Rust song directly. The playhead drives the keyed Mirui composition.
//! Durations come from the actual layout, just as in the studio and MirVM.
use crate::{
    export::INK,
    music::{self, Measure, Transport, TransportHandle, Voice},
    score::{Content, Node, Score},
};
use mirui::prelude::*;
use std::rc::Rc;

impl Score {
    /// Install playback on an app with the default systems, widgets and an audio plugin.
    pub fn mount<B: Surface, F: RendererFactory<B>>(&self, app: &mut App<B, F>) -> TransportHandle {
        let clock = music::install(app);
        let root = app.spawn_root().id();
        self.attach(app, root, &clock);
        clock.start();
        clock
    }
    /// Compose at the first downbeat, independent of the editor's selection.
    pub fn attach<B: Surface, F: RendererFactory<B>>(
        &self,
        app: &mut App<B, F>,
        parent: Entity,
        clock: &TransportHandle,
    ) {
        clock.configure(self.bpm, self.beats, self.direction);
        app.compose(parent, arrangement(Rc::new(self.clone()), clock.clone()));
    }
    fn at_lap(&self, lap: u32) -> &Node {
        match lap as usize % self.count() {
            0 => &self.root,
            i => &self.bars[i - 1],
        }
    }
}

#[compose]
fn arrangement(score: Rc<Score>, clock: model!(Transport)) -> Entity {
    ui! {
        Row (frame: (1120, 338), align: AlignItems::Stretch) [
            Measure,
        ] {
            walk ${ core::iter::once(clock.lap()) } with lap by lap {
                part (score.clone(), lap, score.at_lap(lap).id)
            }
        }
    }
}

#[compose]
fn part(score: Rc<Score>, lap: u32, id: u32) -> Entity {
    let node = score.at_lap(lap).find(id).expect("child of this measure");
    let (w, h) = node.minimum(score.gap);
    let grow = node.weight as i32;
    let gap = score.gap as i32;
    match node.content {
        Content::Pad(s) if s.muted => ui! {
            Spacer (grow: grow, min_width: w, min_height: h)
        },
        Content::Pad(s) => {
            let color = INK[s.instrument as usize];
            ui! {
                View (grow: grow, min_width: w, min_height: h, border_radius: 12, bg_color: color) [
                    Voice::new(s),
                ]
            }
        }
        Content::Group { column: false, .. } => ui! {
            Row (grow: grow, min_width: w, min_height: h, gap: gap, align: AlignItems::Stretch) {
                walk ${ score.at_lap(lap).find(id).unwrap().keys(lap) } with key by key {
                    part (score.clone(), lap, (key >> 8) as u32)
                }
            }
        },
        Content::Group { column: true, .. } => ui! {
            Column (grow: grow, min_width: w, min_height: h, gap: gap, align: AlignItems::Stretch) {
                walk ${ score.at_lap(lap).find(id).unwrap().keys(lap) } with key by key {
                    part (score.clone(), lap, (key >> 8) as u32)
                }
            }
        },
    }
}
