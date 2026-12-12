"""Bundle the license texts available in this Windows build's Cargo sources."""
import json
from pathlib import Path
import subprocess
import sys

data = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", "x86_64-pc-windows-msvc",
]))
with Path(sys.argv[1]).open("w", encoding="utf-8") as out:
    print("Lucent Avatar - unofficial fork by uvetal555-ux\n", file=out)
    for name in ("LICENSE", "CREDITS.md", "LUCIDE-LICENSE.txt",
                 "crates/lucent-render/fonts/Inter-LICENSE.txt", "vendor/glyphon/LICENSE-MIT"):
        print(Path(name).read_text(encoding="utf-8"), file=out)
    for pkg in sorted(data["packages"], key=lambda item: item["name"]):
        if not pkg["source"]:
            continue
        print("\n---", pkg["name"], pkg["version"], pkg["license"], "---", file=out)
        print("https://crates.io/crates/{}/{}".format(pkg["name"], pkg["version"]), file=out)
        root = Path(pkg["manifest_path"]).parent
        for path in sorted(root.iterdir()):
            if path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")) and path.is_file():
                print(path.read_text(encoding="utf-8", errors="replace"), file=out)
