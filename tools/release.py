"""Build the offline player, Pages directory and soundtrack without a network deploy."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


def bundle(path, files):
    # Keep timestamps and permissions independent of the build machine.
    with ZipFile(path, "w") as archive:
        for name, source in files.items():
            entry = ZipInfo(name)
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            archive.writestr(entry, Path(source).read_bytes(), compress_type=ZIP_DEFLATED)


def main():
    os.chdir(Path(__file__).resolve().parents[1])
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--no-deps", "--locked", "--format-version=1",
    ]))
    version = metadata["packages"][0]["version"]
    notes = Path(f"docs/release-{version}.md")
    subprocess.run(["./build.sh"], check=True)
    player = Path("target/reflow.html")
    output = Path(os.environ.get("REFLOW_DIST", "dist"))
    pages = output / "pages"
    releases = output / "releases"
    for folder in (pages, releases):
        folder.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(player, pages / "index.html")
    shutil.copyfile("docs/reflow.mp4", pages / "preview.mp4")
    (pages / "audio").mkdir(exist_ok=True)
    for recording in sorted(Path("docs/audio").glob("*.mp3")):
        shutil.copyfile(recording, pages / "audio" / recording.name)
    (pages / ".nojekyll").write_bytes(b"")

    offline = releases / f"Reflow-{version}-Offline.zip"
    music = releases / f"Reflow-{version}-Soundtrack.zip"
    trailer = releases / f"Reflow-{version}-Preview.mp4"
    shutil.copyfile("docs/reflow.mp4", trailer)
    sample = Path("target/Bar-2-G.mirx")
    song = Path("target/C-to-G.mirx")
    for selection, path in (("2", sample), ("all", song)):
        subprocess.run([
            "cargo", "run", "--locked", "--example", "compile_bar", "--no-default-features",
            "--features", "compiler", "--", "docs/C-to-G.json", selection, path,
        ], check=True)
    bundle(offline, {
        song.name: song,
        sample.name: sample,
        "Reflow.html": player,
        "C-to-G.json": "docs/C-to-G.json",
        "Start Here.md": notes,
        "Credits.txt": "target/credits.txt",
    })
    tracks = (
        "snowfall", "weightless", "redline", "after-hours",
        "lanterns", "sea-mail", "last-train", "fifth-light", "nightflight",
        "palm-trick", "frame-skip", "back-alley", "v-seven", "lionheart",
    )
    bundle(music, {
        **{f"{i:02} - {name}.mp3": f"docs/audio/{name}.mp3"
           for i, name in enumerate(tracks, 1)},
        "Credits.txt": "assets/Instruments-CC-BY.txt",
    })
    with (releases / "SHA256SUMS.txt").open("w", encoding="utf-8", newline="\n") as sums:
        for path in (offline, music, trailer):
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            sums.write(f"{digest}  {path.name}\n")
            print(path)
    print(pages / "index.html")


if __name__ == "__main__":
    main()
