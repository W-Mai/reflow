//! Render a song or bar through its actual Mirui layout. Open the result in any WAV player.
use reflow::render::{RATE, Take};
use std::{ffi::OsStr, path::PathBuf};

#[rustfmt::skip]
mod bar;

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let input = args
        .next()
        .ok_or("Usage: <song.rs | song.mirx | --rust> [output.wav]")?;
    let out = PathBuf::from(args.next().unwrap_or_else(|| "bar.wav".into()));
    if args.next().is_some() || out.extension() != Some(OsStr::new("wav")) {
        return Err("Usage: <song.rs | song.mirx | --rust> [output.wav]".into());
    }
    let take = if input == "--rust" {
        Take::from_score(&bar::score())?
    } else if std::path::Path::new(&input).extension() == Some(OsStr::new("rs")) {
        let text = std::fs::read_to_string(&input).map_err(|e| e.to_string())?;
        Take::from_score(&reflow::score::Score::from_rust(&text)?)?
    } else {
        #[cfg(not(feature = "mirvm"))]
        return Err("Enable the mirvm feature to play MIRX files".into());
        #[cfg(feature = "mirvm")]
        {
            let file = PathBuf::from(input);
            if file.extension() != Some(OsStr::new("mirx")) {
                return Err("Pass a Reflow .rs or .mirx file".into());
            }
            let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            Take::from_mirx(bytes)?
        }
    };
    std::fs::write(&out, take.wav()).map_err(|e| format!("{}: {e}", out.display()))?;
    println!(
        "{} · {} BPM · {}/4 · {} bar(s) · {} notes · {:.3} s · stereo WAV",
        out.display(),
        take.bpm(),
        take.beats(),
        take.bars(),
        take.notes().len(),
        take.frames() as f64 / RATE as f64
    );
    Ok(())
}
