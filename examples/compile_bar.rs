//! Convert an editable score to a MirVM module or Rust source file. Bar numbers start at 1.
use reflow::score::Score;
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("Pass a score JSON file and optional bar number")?;
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut score = Score::from_json(&text)?;
    let bar: usize = args
        .next()
        .unwrap_or_else(|| "1".into())
        .parse()
        .map_err(|_| "Invalid bar number")?;
    if !(1..=score.count()).contains(&bar) {
        return Err("Bar out of range".into());
    }
    score.page = bar - 1;
    let out = args.next().unwrap_or_else(|| format!("bar-{bar}.mirx"));
    let bytes = match std::path::Path::new(&out)
        .extension()
        .and_then(|s| s.to_str())
    {
        Some("rs") => reflow::rust_bar(&score, 0).into_bytes(),
        Some("mirx") => reflow::vm::compile(&score, 0)?,
        _ => return Err("Use an output ending in .mirx or .rs".into()),
    };
    std::fs::write(&out, bytes).map_err(|e| e.to_string())?;
    println!("Wrote {out}");
    Ok(())
}
