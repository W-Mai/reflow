"""Pack the local crate, a path-dependent example host, and optional MIRX exports."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

from release import bundle


def main():
    bars = [Path(item).resolve() for item in sys.argv[1:]]
    if any(p.suffix != ".mirx" or not p.is_file() for p in bars):
        raise SystemExit("Pass paths to exported .mirx files")
    if len({p.name for p in bars}) != len(bars):
        raise SystemExit("Use unique sample filenames")
    os.chdir(Path(__file__).resolve().parents[1])
    crate = json.loads(subprocess.check_output([
        "cargo", "metadata", "--no-deps", "--locked", "--format-version=1",
    ]))["packages"][0]
    name, version = crate["name"], crate["version"]
    slug = f"{name}-{version}"
    target = Path(os.environ.get("REFLOW_DIST", str(Path("dist") / version))) / "sdk"
    target.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "package", "--locked"], check=True)
    package = target / f"{slug}.crate"
    shutil.copyfile(Path("target/package") / package.name, package)
    archive = target / f"Reflow-{version}-SDK.zip"
    with TemporaryDirectory() as work:
        root = Path(work)
        with tarfile.open(package) as source:
            for item in source:
                if not item.isfile() or not item.name.startswith(slug + "/") or ".." in Path(item.name).parts:
                    raise ValueError(f"Unexpected package entry {item.name}")
                path = root / item.name
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_bytes(source.extractfile(item).read())

        host = root / "player"
        (host / "src").mkdir(parents=True)
        shutil.copyfile(root / slug / "examples/play_bar/main.rs", host / "src/main.rs")
        (host / "Cargo.toml").write_text(f"""[package]
name = "reflow-player"
version = "0.1.0"
edition = "2024"
publish = false

[features]
default = ["mirvm"]
mirvm = ["reflow/mirvm"]

[dependencies]
reflow = {{ package = "{name}", path = "../{slug}", default-features = false, features = ["render"] }}
mirui = {{ version = "=0.61.2", default-features = false, features = ["audio", "std", "quad-aa"] }}
""", encoding="utf-8")
        shutil.copyfile("docs/C-to-G.rs", host / "C-to-G.rs")
        for selection, path in (("2", "bar.mirx"), ("2", "src/bar.rs"), ("all", "song.mirx")):
            subprocess.run([
                "cargo", "run", "--locked", "--example", "compile_bar", "--no-default-features", "--features", "compiler",
                "--", host / "C-to-G.rs", selection, host / path,
            ], check=True)
        # Build as a downstream project. Keep build outputs out of the SDK.
        env = dict(os.environ, CARGO_TARGET_DIR=str(Path("target/sdk").resolve()))
        def cargo(*args):
            subprocess.run(["cargo", *args], cwd=host, env=env, check=True)
        cargo("generate-lockfile")
        cargo("run", "--locked", "--", "bar.mirx", "sample.wav")
        cargo("run", "--locked", "--", "song.mirx", "song.wav")
        cargo("run", "--locked", "--no-default-features", "--", "--rust", "source.wav")
        check = host / "source.wav"
        if check.read_bytes() != (host / "sample.wav").read_bytes():
            raise RuntimeError("MIRX and Rust renders disagree")
        check.unlink()
        cargo("run", "--locked", "--no-default-features", "--", "C-to-G.rs", "rs-song.wav")
        source_song = host / "rs-song.wav"
        if source_song.read_bytes() != (host / "song.wav").read_bytes():
            raise RuntimeError("Full song differs between MIRX and RS")
        source_song.unlink()
        for bar in bars:
            (host / "extras").mkdir(exist_ok=True)
            shutil.copyfile(bar, host / "extras" / bar.name)
        guide = Path("tools/START.md").read_text(encoding="utf-8")
        (root / "START.md").write_text(guide.replace("__CRATE__", slug), encoding="utf-8")
        bundle(archive, {p.relative_to(root).as_posix(): p for p in sorted(root.rglob("*")) if p.is_file()})
    (target / "SHA256SUMS.txt").write_text("".join(
        f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in (archive, package)
    ), encoding="utf-8")
    print(archive)


if __name__ == "__main__":
    main()
