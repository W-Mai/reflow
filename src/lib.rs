//! Reflow • arrange a Mirui interface and play its geometry.
mod board;
pub mod editor;
mod export;
mod font;
mod glyph;
pub mod harmony;
pub mod music;
mod print;
pub mod score;
mod studio;
mod theme;
#[cfg(feature = "mirvm")]
pub mod vm;
mod words;
pub use export::rust_bar;
#[cfg(target_arch = "wasm32")]
mod output;
#[cfg(any(target_arch = "wasm32", test))]
mod synth;
#[cfg(target_arch = "wasm32")]
mod web;
use editor::{Editor, EditorHandle};
use mirui::audio::AudioBank;
use mirui::prelude::*;
use music::TransportHandle;
pub const W: u16 = 1200;
pub const H: u16 = 750;
pub const BANK: AudioBank = AudioBank::new(&[]);

/// Installs the full instrument. The host supplies its clock and audio sink.
pub fn install<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
) -> (EditorHandle, TransportHandle) {
    use mirui::core::cache::MaxSize;
    use mirui::render::font::{Font, FontManager, FontToken};
    let fonts = FontManager::new(MaxSize::Count(4), Font::default());
    let font = Font::from_mirx(
        "Geist",
        16,
        include_bytes!("../assets/ui_geist.mirx"),
        &mirx::reader::PayloadLimits::HOST,
    )
    .unwrap();
    fonts.add_static(FontToken::Default, font);
    fonts.add_static(FontToken::FALLBACK, font::chinese());
    app.with_fonts(fonts)
        .with_default_widgets()
        .with_default_systems();
    let d = app.add_model(Editor::default()).finish();
    let t = music::install(app);
    let player = t.clone();
    if let Some(audio) = app.audio() {
        d.on_effect(move |note: &music::Sound| {
            player.play_sound(&audio, *note, editor::PREVIEW_MS, music::Attack::Preview)
        })
        .unwrap();
    }
    app.with_widget(glyph::symbol::view());
    app.with_widget(print::ornament::view().with_systems([
        editor::bind::system(d.clone(), t.clone()),
        editor::turn_page::system(d.clone(), t.clone()),
    ]));
    let root = app.spawn_root().id();
    app.compose(root, studio::studio(d.clone(), t.clone()));
    (d, t)
}
