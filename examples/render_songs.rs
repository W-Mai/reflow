//! Export the library as editable MIRX files and matching full-length stereo mixes.
use reflow::{render::Take, score::songs, vm};
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "target/songs".into()),
    );
    fs::create_dir_all(&out)?;
    for (index, &(zh, en)) in songs::TITLES.iter().enumerate() {
        let score = songs::song(index);
        let bytes = vm::compile_song(&score)?;
        let name = out.join(format!("{:02}-{}", index + 1, en.replace(' ', "-")));
        fs::write(name.with_extension("rs"), score.to_rust()?)?;
        fs::write(name.with_extension("mirx"), &bytes)?;
        let take = Take::from_mirx(bytes)?;
        let rust = Take::from_score(&score)?;
        if rust != take {
            return Err(format!("{en} has different Rust and MirVM timing").into());
        }
        let wav = take.wav();
        if rust.wav() != wav {
            return Err(format!("{en} has different Rust and MirVM audio").into());
        }
        println!(
            "{zh} / {en} · {} bars · {} notes",
            take.bars(),
            take.notes().len()
        );
        fs::write(name.with_extension("wav"), wav)?;
    }
    Ok(())
}
