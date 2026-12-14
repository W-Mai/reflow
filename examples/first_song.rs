//! Run in an empty directory to write a two-bar RS score, a MIRX and a stereo WAV.
use reflow::{render::Take, score::Score, vm};
use std::fs;

reflow::song! {
    Song("C to G", bpm: 108) {
        Bar(C, Major) { Row() { Note(C4, Bell) Note(E4, Bell) Note(G4, Bell) } }
        Bar(G, Major) { Row() { Note(G4, Bell) Note(B4, Bell) Note(D5, Bell) } }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = score().to_rust()?;
    let song = Score::from_rust(&source)?;
    let bytes = vm::compile_song(&song)?;
    assert_eq!(vm::open_score(bytes.clone())?, song);
    let native = Take::from_score(&song)?;
    let played = Take::from_mirx(bytes.clone())?;
    assert_eq!(native, played);
    let wav = played.wav();
    assert!(wav == native.wav());

    fs::write("song.rs", source)?;
    fs::write("song.mirx", bytes)?;
    fs::write("song.wav", wav)?;
    println!(
        "{} bars · {} notes · {} BPM · {} frames · Rust and MirVM match",
        played.bars(),
        played.notes().len(),
        played.bpm(),
        played.frames()
    );
    Ok(())
}
