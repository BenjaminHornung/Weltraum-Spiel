"""Compare real contact streams before and after Hestia's Parry patch."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


core = Path(__file__).resolve().parents[1]
root = core.parents[1]
git = os.environ.get("GIT", "git")
cargo = os.environ.get("CARGO", "cargo")


def contacts(parry):
    override = f'patch.crates-io.parry3d.path="{parry.as_posix()}"'
    result = subprocess.run(
        [cargo, "--config", override, "run", "--locked", "--release", "--example", "voxel_contacts"],
        cwd=core, stdout=subprocess.PIPE, check=True,
    )
    return [json.loads(line) for line in result.stdout.splitlines()]


def main():
    target = core / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="parry-compare-", dir=target) as temp:
        scratch = Path(temp)
        subprocess.run([git, "init", "--quiet"], cwd=scratch, check=True)
        vendor = scratch / "engine/hestia-core/vendor"
        shutil.copytree(core / "vendor/parry3d", vendor / "parry3d")
        for patch_name in ("rapier-r03-wake.patch", "parry3d-voxels-narrow-phase.patch"):
            patch = core / "vendor" / patch_name
            patch_bytes = patch.read_bytes()
            if b"\r" in patch_bytes:
                raise ValueError(f"CR in {patch.name}")
            paths = [line[6:] for line in patch_bytes.decode().splitlines() if line.startswith("+++ b/")]
            if not paths:
                raise ValueError(f"No patch targets in {patch.name}")
            for name in paths:
                source = (root / name).resolve()
                if not source.is_relative_to(core / "vendor"):
                    raise ValueError(f"Unexpected patch target: {name}")
                if b"\r" in source.read_bytes():
                    raise ValueError(f"CR in {name}")
                copy = scratch / name
                copy.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, copy)
            apply = [git, "-c", "core.autocrlf=false", "apply"]
            subprocess.run([*apply, "--reverse", str(patch)], cwd=scratch, check=True)
            subprocess.run([*apply, "--check", str(patch)], cwd=scratch, check=True)

        original = contacts(vendor / "parry3d")
        patched = contacts(core / "vendor/parry3d")
        if original != patched or len(original) != 12:
            raise AssertionError("Contact streams differ or fixture was incomplete")
        digest = hashlib.sha256(json.dumps(patched, separators=(",", ":")).encode()).hexdigest()
        print(f"{len(patched)} matching frames, {sum(row[2] for row in patched)} contacts, SHA-256 {digest}")


if __name__ == "__main__":
    main()
