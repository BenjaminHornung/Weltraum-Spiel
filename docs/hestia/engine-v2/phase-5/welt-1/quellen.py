"""Run inside the checkout with the research commit available. Read archives as data only."""
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import subprocess
from zipfile import ZipFile

REV = "76ae298c0b1f5342623d5fc8050ec6f0cef82a19"
PACKAGES = ["Wetterfeld_3", "Regen_3", "Luftraster_Portionen", "Luftraster_Windschatten"]

def git(*args):
    return subprocess.check_output(["git", *args])

def verify(data):
    with ZipFile(io.BytesIO(data)) as archive:
        manifest, = (n for n in archive.namelist() if PurePosixPath(n).name.lower() in ("manifest.sha256", "manifest.json"))
        base = PurePosixPath(manifest).parent
        raw = archive.read(manifest).decode()
        if manifest.endswith(".sha256"):
            rows = {name: digest for digest, name in (line.split(None, 1) for line in raw.splitlines())}
        else:
            doc = json.loads(raw)
            entries = doc.get("files", doc)
            if isinstance(entries, list):
                entries = {item["path"]: item for item in entries}
            rows = {name: item["sha256"] for name, item in entries.items()}
        for name, expected in rows.items():
            value = hashlib.sha256(archive.read(str(base / name))).hexdigest()
            if value != expected:
                raise ValueError(f"{name} {value} != {expected}")
        return {"sha256": hashlib.sha256(data).hexdigest(), "checked": len(rows)}

if __name__ == "__main__":
    paths = git("ls-tree", "-r", "--name-only", REV, *PACKAGES).decode().splitlines()
    result = {name: verify(git("show", REV + ":" + name)) for name in paths if name.endswith(".zip")}
    if len(result) != len(PACKAGES):
        raise ValueError("archive count")
    print(json.dumps(result, indent=2))
