//! Each editor owns its appearance. Theme changes never modify score data.
use crate::{
    editor::EditorHandle,
    music::{Instrument, Sound},
    print::mix,
};
use mirui::prelude::Color;

pub(crate) struct Palette {
    pub canvas: Color,
    pub surface: Color,
    pub control: Color,
    pub line: Color,
    pub text: Color,
    pub secondary: Color,
    pub disabled: Color,
    pub selected: Color,
    pub primary: Color,
    pub violet: Color,
    pub pink: Color,
    pub coral: Color,
    pub blue: Color,
    voices: [Color; 9],
}

const fn rgb(hex: u32) -> Color {
    Color::rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub(crate) const NIGHT: Palette = Palette {
    canvas: rgb(0x090c16),
    surface: rgb(0x121828),
    control: rgb(0x202a40),
    line: rgb(0x364665),
    text: rgb(0xf1f5ff),
    secondary: rgb(0xb0bedb),
    disabled: rgb(0x7887a2),
    selected: rgb(0x183851),
    primary: rgb(0x69daff),
    violet: rgb(0xb59bff),
    pink: rgb(0xf586e3),
    coral: rgb(0xff84a1),
    blue: rgb(0x83a8ff),
    voices: [
        rgb(0x69daff),
        rgb(0xae94ff),
        rgb(0x72aaff),
        rgb(0x829aff),
        rgb(0xf686e3),
        rgb(0xff84a1),
        rgb(0xf094b3),
        rgb(0xc2aeff),
        rgb(0xa0d0fc),
    ],
};
const DAY: Palette = Palette {
    canvas: rgb(0xf2f5fc),
    surface: rgb(0xffffff),
    control: rgb(0xe7ecf7),
    line: rgb(0xc5cee4),
    text: rgb(0x15203e),
    secondary: rgb(0x4c5c7b),
    disabled: rgb(0x7b88a3),
    selected: rgb(0xdce8ff),
    primary: rgb(0x224fc8),
    violet: rgb(0x603bb7),
    pink: rgb(0x962779),
    coral: rgb(0xb52851),
    blue: rgb(0x3b57c7),
    voices: [
        rgb(0x1956bf),
        rgb(0x6031b5),
        rgb(0x105e91),
        rgb(0x3c42ab),
        rgb(0x982477),
        rgb(0xac2245),
        rgb(0xa12359),
        rgb(0x6536a3),
        rgb(0x135980),
    ],
};
pub(crate) fn colors(light: bool) -> &'static Palette {
    if light { &DAY } else { &NIGHT }
}
pub(crate) fn palette(d: &EditorHandle) -> &'static Palette {
    colors(d.light())
}
impl Palette {
    pub fn voice(&self, instrument: Instrument) -> Color {
        self.voices[instrument as usize]
    }
    pub fn pad(&self, sound: Sound, active: bool) -> Color {
        if sound.muted {
            return mix(self.canvas, self.secondary, 12);
        }
        mix(
            self.surface,
            self.voice(sound.instrument),
            if active { 45 } else { 12 },
        )
    }
}
