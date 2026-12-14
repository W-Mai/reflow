"""Bundle Reflow licenses and third-party notices from the exact crates selected by Cargo.lock."""
import json
import subprocess
from pathlib import Path


def notices():
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version=1",
        "--filter-platform", "wasm32-unknown-unknown", "--features", "compiler,render",
    ]))
    groups = {}

    def include(name, path):
        body = path.read_text(encoding="utf-8").strip()
        groups.setdefault(body, []).append(name)

    for asset in sorted(Path("assets").glob("*.txt")):
        include(asset.stem, asset)

    for crate in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if crate["id"] == metadata["resolve"]["root"]:
            continue
        root = Path(crate["manifest_path"]).parent
        name = f'{crate["name"]} {crate["version"]}'
        for filename in ("LICENSE-MIT", "LICENSE-MIT.md", "LICENSE", "LICENSE.txt", "LICENSE-ZLIB.md"):
            if (root / filename).is_file():
                include(name, root / filename)
                break
        else:
            # These sibling crates declare MIT and share the Mirui author's notice.
            if crate["license"] != "MIT" or crate["repository"] not in (
                "https://github.com/W-Mai/mirui", "https://github.com/W-Mai/xrune"
            ):
                raise RuntimeError(f"Missing license text for {name}")
            include(name, Path("assets/Mirui-LICENSE.txt"))
        if (root / "LICENSE-UNICODE").is_file():
            include(name, root / "LICENSE-UNICODE")

    licenses = "\n".join(Path(f"LICENSE-{kind}").read_text(encoding="utf-8") for kind in ("MIT", "APACHE"))
    return "Reflow · MIT OR Apache-2.0\n\n" + licenses + "\nReflow · Third-party notices\n" + "".join(
        "\n" + ", ".join(names) + "\n\n" + body + "\n" for body, names in groups.items()
    )
