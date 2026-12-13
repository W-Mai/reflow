// Reflow 0.5 / Mirui 0.61.2. A frozen bar, including the current orbit phase.
// Install default widgets, default systems and an AudioPlugin before calling mount.
use mirui::prelude::*;
use reflow::music::{self, Direction, Measure, TransportHandle};
#[allow(unused_imports)]
use reflow::music::{Instrument, Voice};

pub fn mount<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {
    let clock = music::install(app);
    clock.configure(104, 4, Direction::Right);
    let root = app.spawn_root().id();
    app.compose(root, bar());
    clock.start();
    clock
}

#[compose]
fn bar() {
    ui! {
        Row (frame: (1120, 338), align: AlignItems::Stretch) [Measure] {
            Column (grow: 1, min_width: 424, min_height: 118, gap: 8, align: AlignItems::Stretch) {
                Row (grow: 4, min_width: 262, min_height: 76, gap: 8, align: AlignItems::Stretch) {
                    View (grow: 2, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(105, 218, 255)) [
                        Voice::instrument(Instrument::Bell, 50, 88),
                    ]
                    Column (grow: 1, min_width: 46, min_height: 76, gap: 8, align: AlignItems::Stretch) {
                        View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                              bg_color: Color::rgb(174, 148, 255)) [
                            Voice::instrument(Instrument::Pluck, 57, 66),
                        ]
                        View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                              bg_color: Color::rgb(114, 170, 255)) [
                            Voice::instrument(Instrument::Glass, 65, 83),
                        ]
                    }
                    Row (grow: 2, min_width: 100, min_height: 76, gap: 8, align: AlignItems::Stretch) {
                        View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                              bg_color: Color::rgb(246, 134, 227)) [
                            Voice::instrument(Instrument::Reed, 60, 68),
                        ]
                        Column (grow: 1, min_width: 46, min_height: 76, gap: 8, align: AlignItems::Stretch) {
                            View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                                  bg_color: Color::rgb(114, 170, 255)) [
                                Voice::instrument(Instrument::Glass, 64, 79),
                            ]
                            View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                                  bg_color: Color::rgb(174, 148, 255)) [
                                Voice::instrument(Instrument::Pluck, 69, 56),
                            ]
                        }
                    }
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(105, 218, 255)) [
                        Voice::instrument(Instrument::Bell, 57, 62),
                    ]
                }
                Row (grow: 1, min_width: 424, min_height: 34, gap: 8, align: AlignItems::Stretch) {
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(240, 148, 179)) [
                        Voice::instrument(Instrument::Kick, 34, 75),
                    ]
                    Spacer (grow: 1, min_width: 46, min_height: 34)
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(194, 174, 255)) [
                        Voice::instrument(Instrument::Snare, 50, 75),
                    ]
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(160, 208, 252)) [
                        Voice::instrument(Instrument::Hat, 84, 75),
                    ]
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(240, 148, 179)) [
                        Voice::instrument(Instrument::Kick, 34, 75),
                    ]
                    Spacer (grow: 1, min_width: 46, min_height: 34)
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(194, 174, 255)) [
                        Voice::instrument(Instrument::Snare, 50, 75),
                    ]
                    View (grow: 1, min_width: 46, min_height: 34, border_radius: 12,
                          bg_color: Color::rgb(160, 208, 252)) [
                        Voice::instrument(Instrument::Hat, 87, 75),
                    ]
                }
            }
        }
    };
}
