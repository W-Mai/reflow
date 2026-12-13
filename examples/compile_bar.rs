//! Convert an editable score to a MirVM module or Rust source file. Bar numbers start at 1.
use reflow::score::Score;
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("Usage: score.json [all | bar number] [output.mirx | output.rs]")?;
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut score = Score::from_json(&text)?;
    let selection = args.next().unwrap_or_else(|| "1".into());
    let all = selection == "all";
    let name = if all {
        "song.mirx".into()
    } else {
        let bar: usize = selection
            .parse()
            .map_err(|_| "Expected all or a bar number")?;
        if !(1..=score.count()).contains(&bar) {
            return Err("Bar out of range".into());
        }
        score.page = bar - 1;
        format!("bar-{bar}.mirx")
    };
    let out = args.next().unwrap_or(name);
    let bytes = match std::path::Path::new(&out)
        .extension()
        .and_then(|s| s.to_str())
    {
        Some("mirx") if all => reflow::vm::compile_song(&score)?,
        Some("rs") if all => return Err("Use .mirx to export the whole song".into()),
        Some("rs") => reflow::rust_bar(&score, 0).into_bytes(),
        Some("mirx") => reflow::vm::compile(&score, 0)?,
        _ => return Err("Use an output ending in .mirx or .rs".into()),
    };
    std::fs::write(&out, bytes).map_err(|e| e.to_string())?;
    println!("Wrote {out}");
    Ok(())
}
