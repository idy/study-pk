"""Writes manifest.json and CHECKSUMS into a package folder and zips it as a .gzl.

Usage: pack.py APP_DIR TARGET. Adapted from gizlet/overeaten (MIT).
"""

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib
import zipfile


app = Path(sys.argv[1])
target = sys.argv[2]
spec = tomllib.loads(Path("gizlet.toml").read_text(encoding="utf-8"))
matches = [p for p in spec["packages"] if p["target"] == target]
if len(matches) != 1:
    sys.exit(f"gizlet.toml must declare exactly one package for {target}")
package = matches[0]

manifest = {"schema": 1}
for key in ("id", "name", "names", "version", "description", "descriptions", "runtime", "color"):
    if key in spec:
        manifest[key] = spec[key]
for key in ("target", "tier", "entry"):
    manifest[key] = package[key]
if not (app / package["entry"]).is_file():
    sys.exit(f"entry {package['entry']} is missing from {app}")
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--offline", "--format-version=1", "--filter-platform", target,
]))
rayui = next(Path(pkg["manifest_path"]).parent for pkg in metadata["packages"] if pkg["name"] == "rayui")
device_input = next(
    Path(pkg["manifest_path"]).parent for pkg in metadata["packages"] if pkg["name"] == "gizlet-device-input"
)
shutil.copyfile(rayui / "LICENSE", app / "licenses/rayui-MIT.txt")
shutil.copyfile(device_input / "LICENSE", app / "licenses/gizlet-device-input-MIT.txt")
for notice in ("Inter-OFL.txt", "SpaceGrotesk-OFL.txt", "DroidSansFallback-LICENSE.txt"):
    shutil.copyfile(rayui / "fonts" / notice, app / "licenses" / notice)
manifest["icon"] = "icon.png"
shutil.copyfile(spec["icon"], app / manifest["icon"])
(app / "manifest.json").write_text(
    json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n"
)

output = app.parent / "{id}-{version}-{target}-{tier}.gzl".format(**manifest)
checksum_path = app / "CHECKSUMS"
paths = sorted(path for path in app.rglob("*") if path.is_file() and path != checksum_path)
checksums = []
for path in paths:
    with path.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    checksums.append(f"{digest}  {path.relative_to(app).as_posix()}\n")
checksum_path.write_text("".join(checksums), encoding="utf-8", newline="\n")
with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED, allowZip64=False) as archive:
    for path in [*paths, checksum_path]:
        info = zipfile.ZipInfo.from_file(path, path.relative_to(app).as_posix())
        if path.relative_to(app).as_posix() == package["entry"]:
            info.external_attr = (0o100755 << 16)
        else:
            info.external_attr = (0o100644 << 16)
        info.compress_type = zipfile.ZIP_DEFLATED
        archive.writestr(info, path.read_bytes())
print(output)
