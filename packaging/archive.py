"""Create a portable CLI archive and SHA-256 file for a Cargo target."""
import hashlib
import os
from pathlib import Path
import re
import zipfile

target = os.environ["PAD_TARGET"]
if not re.fullmatch(r"[a-zA-Z0-9_]+(?:-[a-zA-Z0-9_]+)+", target):
    raise ValueError("Invalid Rust target triple")

binary = "pad.exe" if "windows" in target.split("-") else "pad"
source = Path("target", target, "release", binary)
dist = Path("dist")
dist.mkdir(exist_ok=True)
archive = dist / f"pad-{target}.zip"
entry = zipfile.ZipInfo(binary, date_time=(1980, 1, 1, 0, 0, 0))
entry.create_system = 3
entry.external_attr = 0o100755 << 16
with zipfile.ZipFile(archive, "w") as output:
    output.writestr(entry, source.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
digest = hashlib.sha256(archive.read_bytes()).hexdigest()
archive.with_suffix(".zip.sha256").write_text(f"{digest}  {archive.name}\n", encoding="ascii")
