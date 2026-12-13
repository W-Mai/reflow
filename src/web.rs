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
    crate::notation::Notation, // Last view saved by the browser.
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
        let notation = editor.notation();
        Self(app, editor, clock, notation)
    }
    pub fn viewport(&self, portrait: bool, height: u16) {
        self.1.resize(portrait, i32::from(height));
        self.0
            .backend
            .set_logical_size(Some((W, self.1.viewport_height() as u16)));
    }
    pub fn reduce_motion(&self, reduced: bool) {
        self.1.reduce_motion(reduced);
    }
    pub fn light(&self) -> bool {
        self.1.light()
    }
    pub fn theme(&self, light: bool) {
        self.1.light_mode(light);
    }
    pub fn welcome(&self) {
        self.1.show(editor::Pane::Library);
    }
    #[cfg(feature = "compiler")]
    pub fn bundle(&self) -> Result<Vec<u8>, JsValue> {
        crate::vm::compile(&self.1.score(), self.2.lap()).map_err(|e| {
            self.1.notice("导出失败，请尝试更简单的小节");
            JsValue::from_str(&e)
        })
    }
    pub fn exporting_song(&self) {
        self.1.notice("正在导出整曲");
    }
    pub fn song_error(&self) {
        self.1.notice("整曲导出失败，请检查乐谱");
    }
    #[cfg(feature = "mirvm")]
    pub fn mirx_limit(&self) -> usize {
        crate::vm::MAX_MIRX_BYTES
    }
    pub fn downloaded(&self, kind: u8) {
        self.1.notice(match kind {
            3 => "把源码放入 SDK 的 player/src/bar.rs",
            4 | 6 => "拖入 MIRX 编辑，Alt 拖入试听",
            _ => "已请求下载，请查看浏览器下载列表",
        });
    }
    pub fn begin_preview(&self) {
        if self.2.running() {
            self.2.stop();
        }
    }
    pub fn rendering(&self) {
        self.1.notice("正在生成音频");
    }
    pub fn preview_error(&self) {
        self.1.notice("无法试听，请用排练导出的 MIRX");
    }
    pub fn english(&self) -> bool {
        self.1.english()
    }
    pub fn language(&self, english: bool) {
        self.1.language(english);
    }
    pub fn reading(&self) -> bool {
        self.1.reading() || self.1.tool().is_some()
    }
    pub fn take_notation_change(&mut self) -> Option<String> {
        let view = self.1.notation();
        if view == self.3 {
            return None;
        }
        self.3 = view;
        serde_json::to_string(&view).ok()
    }
    pub fn restore_notation(&mut self, json: &str) {
        use crate::notation::{Anchor, Notation};
        if let Ok(view) = serde_json::from_str::<Notation>(json)
            && !matches!(view.anchor, Anchor::Root(n) if n >= 12)
        {
            self.3 = view;
            self.1.display_notes(view);
        }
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
    pub fn title(&self) -> String {
        studio::title(&self.1)
    }
    pub fn custom_title(&self) -> String {
        self.1.score().title.clone()
    }
    pub fn bar_number(&self) -> usize {
        self.1.score().page + 1
    }
    pub fn rename(&self, title: &str) -> bool {
        self.1.rename(title);
        !title.trim().is_empty() && self.1.score().title == title.trim()
    }
    pub fn score(&self) -> String {
        self.1.json()
    }
    pub fn load(&self, text: &str) {
        self.1.load(text);
    }
    pub fn load_bar(&self, json: &str, legacy: bool) {
        if self.reading() || self.1.draft().is_some() {
            return;
        }
        let rev = self.1.revision();
        self.1.load(json);
        if self.1.revision() != rev {
            self.2.stop();
            if legacy {
                self.1.notice("旧 MIRX 已还原，和弦暂用 C，空位已静音");
            }
        }
    }
    pub fn file_error(&self) {
        self.1.notice("无法打开文件，请检查格式及大小");
    }
    pub fn copy_pads(&self) -> String {
        let d = &self.1;
        if self.reading()
            || d.draft().is_some()
            || (d.pane() == editor::Pane::Select && d.marks().is_empty())
        {
            return String::new();
        }
        d.copy_pads();
        d.clipboard()
            .map_or_else(String::new, |s| s.as_ref().clone())
    }
    pub fn paste_phrase(&self, text: &str) -> bool {
        if self.reading() {
            return false;
        }
        if text.starts_with("Reflow pads v1\n") && text.len() <= score::MAX_BYTES {
            self.1.paste_pads(text);
            return true;
        }
        if self.1.pane() != editor::Pane::Write || self.1.draft().is_some() || self.1.focus_mode() {
            return false;
        }
        self.1.paste_phrase(text);
        true
    }
    pub fn additive(&self, down: bool) {
        self.1.additive(down);
    }
    pub fn key(&mut self, key: &str) {
        // Window shortcuts arrive outside Mirui's surface event queue.
        // Forward this user gesture so keyboard-only sessions can start audio.
        self.0.notify_host_interaction();
        use crate::editor::quick::Op;
        use crate::studio::Key::*;
        if self.1.tool().is_some() {
            let k = match key {
                "escape" => Q(Op::Done(false)),
                "enter" => Q(Op::Done(true)),
                " " => Q(Op::Listen),
                _ => return,
            };
            k.activate(&self.1, &self.2);
            return;
        }
        if self.reading() {
            if matches!(key, "escape" | "l") {
                self.1.note_picker(false);
            }
            return;
        }
        if let Some(draft) = self.1.draft() {
            match key {
                "escape" => Dismiss.activate(&self.1, &self.2),
                " " => Listen(draft.listening.unwrap_or(crate::harmony::Change::Remap))
                    .activate(&self.1, &self.2),
                _ => {}
            }
            return;
        }
        use crate::editor::Pane;
        let control = match key {
            "escape" if self.1.tuning().is_some() || self.1.flight().is_some() => {
                return self.1.cancel_drag();
            }
            "escape" if self.1.box_armed() => Marquee,
            "b" => Marquee,
            "q" if !self.1.focus_mode() => Tab(Pane::Quick),
            "all" => AllPads,
            "same" => Similar,
            "v" if !self.1.focus_mode() => Tab(Pane::Select),
            "n" if !self.1.focus_mode() => Tab(Pane::Write),
            "z" if self.1.pane() == Pane::Write => Octave(-1),
            "x" if self.1.pane() == Pane::Write => Octave(1),
            "-" if self.1.pane() == Pane::Write => Lengthen,
            "i" if self.1.pane() == Pane::Write => Insertion,
            digit if digit.len() == 1 && matches!(digit.as_bytes()[0], b'0'..=b'8') => {
                Degree(digit.as_bytes()[0] - b'0')
            }
            "h" => Harmony,
            "l" => Reading,
            "semitone-up" => return self.1.tweak(score::Edit::Pitch(1)),
            "semitone-down" => return self.1.tweak(score::Edit::Pitch(-1)),
            " " => Play,
            "m" => Mute,
            "rename" => Rename,
            "undo" => Undo,
            "redo" => Redo,
            "save" => Save,
            "open" => Open,
            "f" => Focus,
            "theme" => Theme,
            "escape" if self.1.focus_mode() => Focus,
            "next" => PadBy(true),
            "prev" => PadBy(false),
            "arrowup" => Step(crate::studio::Dial::Pitch, 1),
            "arrowdown" => Step(crate::studio::Dial::Pitch, -1),
            "arrowleft" => return self.1.tweak(score::Edit::Gain(-5)),
            "arrowright" => return self.1.tweak(score::Edit::Gain(5)),
            "escape" => return self.1.show(editor::Pane::Sound),
            _ => return,
        };
        control.activate(&self.1, &self.2);
    }
    pub fn tick(&mut self) {
        self.0.step();
    }
}

/// Compile a snapshot in the worker so the audio transport can keep running.
#[cfg(feature = "compiler")]
#[wasm_bindgen]
pub fn compile_song(json: &str) -> Result<Vec<u8>, JsValue> {
    let score = score::Score::from_json(json).map_err(JsValue::from_str)?;
    crate::vm::compile_song(&score).map_err(|e| JsValue::from_str(&e))
}

/// Render only in the preview worker, independent of the editor's audio graph.
#[cfg(all(feature = "render", feature = "mirvm"))]
#[wasm_bindgen]
pub struct Audition {
    pub bpm: u16,
    pub beats: u8,
    pub bars: u32,
    pub notes: u32,
    wav: Vec<u8>,
}

#[cfg(all(feature = "render", feature = "mirvm"))]
#[wasm_bindgen]
impl Audition {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: Vec<u8>) -> Result<Self, JsValue> {
        let take =
            crate::render::Take::from_mirx(bytes).map_err(|error| JsValue::from_str(&error))?;
        Ok(Self {
            bpm: take.bpm(),
            beats: take.beats(),
            bars: take.bars() as u32,
            notes: take.notes().len() as u32,
            wav: take.wav(),
        })
    }
    pub fn wav(self) -> Vec<u8> {
        self.wav
    }
}

/// In the same isolated worker as preview. Only a checked score crosses
/// the boundary back to the editor.
#[cfg(feature = "mirvm")]
#[wasm_bindgen]
pub fn open_bar(bytes: Vec<u8>) -> Result<String, JsValue> {
    let bar = crate::vm::open_score(bytes).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&bar).map_err(|e| JsValue::from_str(&e.to_string()))
}
