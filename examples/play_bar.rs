//! Headless MirVM host. Replace Probe with your own device's AudioSink.
use mirui::app::plugins::AudioPlugin;
use mirui::audio::{AudioBank, AudioCommand, AudioSink};
use mirui::prelude::*;
use std::{cell::Cell, convert::Infallible, rc::Rc};

struct Probe(Rc<Cell<usize>>);
impl AudioSink for Probe {
    type Error = Infallible;
    fn start(&mut self, _: &'static AudioBank) -> Result<(), Self::Error> {
        Ok(())
    }
    fn submit(&mut self, command: AudioCommand) -> Result<(), Self::Error> {
        if matches!(command, AudioCommand::Tone(_)) {
            self.0.set(self.0.get() + 1);
        }
        Ok(())
    }
}

fn main() -> Result<(), String> {
    let file = std::env::args_os().nth(1).ok_or("Pass a bar.mirx file")?;
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let tones = Rc::new(Cell::new(0));
    let mut app = App::headless(1120, 338);
    app.with_default_widgets().with_default_systems();
    app.add_plugin(AudioPlugin::new(Probe(tones.clone()), &reflow::BANK));
    let clock = reflow::vm::install(&mut app);
    let parent = app.spawn_root().id();
    let _bar = reflow::vm::mount(&mut app, parent, bytes).map_err(|e| format!("{e:?}"))?;
    clock.start();
    for _ in 0..1050 {
        app.advance_ms(16);
        if clock.lap() > 0 {
            break;
        }
    }
    if clock.lap() == 0 {
        return Err("No playable measure".into());
    }
    println!("First bar complete. {} tone commands.", tones.get());
    Ok(())
}
