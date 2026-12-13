"""Pack the local crate, a path-dependent example host, and optional exported bars."""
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
    target = Path("dist") / version / "sdk"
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
        shutil.copyfile(root / slug / "examples/play_bar.rs", host / "src/main.rs")
        (host / "Cargo.toml").write_text(f"""[package]
name = "reflow-player"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
reflow = {{ package = "{name}", path = "../{slug}", features = ["mirvm"] }}
mirui = {{ version = "=0.61.2", default-features = false, features = ["audio", "std", "quad-aa"] }}
""", encoding="utf-8")
        for bar in bars:
            shutil.copyfile(bar, host / bar.name)
        first = bars[0].name if bars else "bar.mirx"
        (root / "START.md").write_text(f"""# Reflow {version}

在 player 目录下运行下面的命令。示例宿主运行一小节，并打印音频命令数量。它不会调用扬声器。
首次编译需要 Cargo 能读取依赖。接入实际音频设备时，将 Probe 换成自己的 AudioSink。

Run this inside the player directory. The headless example counts audio commands
for one bar. Replace Probe with an AudioSink for your device to hear the result.

```sh
cargo run -- "{first}"
```

[接入指南 / Integration guide]({slug}/CRATE.md)
""", encoding="utf-8")
        bundle(archive, {p.relative_to(root).as_posix(): p for p in sorted(root.rglob("*")) if p.is_file()})
    (target / "SHA256SUMS.txt").write_text("".join(
        f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in (archive, package)
    ), encoding="utf-8")
    print(archive)


if __name__ == "__main__":
    main()
