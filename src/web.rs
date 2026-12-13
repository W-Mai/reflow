use super::*;
use mirui::app::plugins::{AudioPlugin, StdInstantClockPlugin};

use mirui::render::web_canvas::WebCanvasRendererFactory;
use mirui::surface::web_canvas::WebCanvasSurface;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_failure(s: &str);
}

#[wasm_bindgen]
pub struct Reflow(
    App<WebCanvasSurface, WebCanvasRendererFactory>,
    EditorHandle,
    TransportHandle,
);

#[wasm_bindgen]
impl Reflow {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement) -> Self {
        std::panic::set_hook(Box::new(|info| log_failure(&info.to_string())));
        let surface = WebCanvasSurface::new(canvas);
        surface.set_logical_size(Some((W, H)));
        let mut app = App::with_factory(surface, WebCanvasRendererFactory::new());
        let (sink, player) = output::studio_output();
        app.add_plugin(StdInstantClockPlugin)
            .add_plugin(AudioPlugin::<_, 128>::with_capacity(sink, &BANK));
        let (editor, clock) = install(&mut app);
        clock.set_player(player);
        Self(app, editor, clock)
    }
    pub fn english(&self) -> bool {
        self.1.english()
    }
    pub fn language(&self, english: bool) {
        self.1.language(english);
    }
    pub fn take_request(&self) -> u8 {
        let cmd = self.1.command();
        if cmd != 0 {
            self.1.complete();
        }
        cmd
    }
    pub fn revision(&self) -> u32 {
        self.1.revision()
    }
    pub fn rust(&self) -> String {
        rust_bar(&self.1.score(), self.2.lap())
    }
    pub fn score(&self) -> String {
        self.1.json()
    }
    pub fn load(&self, text: &str) {
        self.1.load(text);
    }
    pub fn file_error(&self) {
        self.1.notice("无法打开文件，请检查格式及大小");
    }
    pub fn key(&self, key: &str) {
        use crate::editor::Action::*;
        match key {
            " " => {
                if self.2.running() {
                    self.2.stop()
                } else {
                    self.2.start()
                }
            }
            "arrowup" => self.1.tweak(score::Edit::Pitch(1)),
            "arrowdown" => self.1.tweak(score::Edit::Pitch(-1)),
            "arrowleft" => self.1.tweak(score::Edit::Gain(-5)),
            "arrowright" => self.1.tweak(score::Edit::Gain(5)),
            "m" => self.1.action(Edit(score::Edit::Mute)),
            "undo" => self.1.action(Undo),
            "redo" => self.1.action(Redo),
            "save" => self.1.action(Save),
            _ => {}
        }
    }
    pub fn tick(&mut self) {
        self.0.step();
    }
}
