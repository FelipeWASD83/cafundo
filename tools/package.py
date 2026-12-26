"""Puts together what is installed: the program, its data and the texts about sources.

    python tools/package.py          target/release/cafundo.exe -> target/pacote/
    python tools/package.py zip      also target/Cafundo-X.Y.Z.zip, for a GitHub release

tools/install.ps1 copies it out of target, so cleaning the build never breaks the shortcut.
"""
import re
import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target/pacote"


def main():
    exe = ROOT / "target/release/cafundo.exe"
    if not exe.exists():
        sys.exit("cargo build --release -p cafundo first")
    OUT.mkdir(exist_ok=True)
    shutil.copy2(exe, OUT / "Cafundo.exe")
    for name in ("data", "fontes"):
        shutil.rmtree(OUT / name, ignore_errors=True)
    shutil.copytree(ROOT / "data", OUT / "data")
    (OUT / "fontes").mkdir()
    shutil.copy2(ROOT / "assets/fonts/OFL.txt", OUT / "fontes/OFL.txt")
    shutil.copy2(ROOT / "FONTES.md", OUT / "FONTES.md")
    shutil.copy2(ROOT / "LICENSE", OUT / "LICENSE")
    print(OUT, f"{sum(f.stat().st_size for f in OUT.rglob('*') if f.is_file()) / 1e6:.1f} MB")
    if "zip" in sys.argv[1:]:
        version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
        path = ROOT / f"target/Cafundo-{version}.zip"
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
            for f in sorted(OUT.rglob("*")):
                if f.is_file():
                    z.write(f, f.relative_to(OUT))
        print(path)


if __name__ == "__main__":
    main()
