"""Compare the two fixed-camera GPU runs and record the new color references."""
import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image

root = Path(__file__).resolve().parent
stages = ("vorher", "nachher")
logs = [json.loads((root / stage / "messung.json").read_text()) for stage in stages]
for field in ("settings", "browser", "harnessSha256"):
    assert logs[0][field] == logs[1][field], field
assert all(log["status"] == "PASS" for log in logs)


def decode(stage, record):
    file = root / stage / record["path"]
    assert hashlib.sha256(file.read_bytes()).hexdigest() == record["sha256"]
    with Image.open(file) as image:
        image.load()
        return np.asarray(image.convert("RGB"))


comparison = {}
for name, before in logs[0]["views"].items():
    if before.get("reference"):
        continue
    after = logs[1]["views"][name]
    for field in ("width", "height", "seed", "pose", "adapter", "stride", "dpr"):
        assert before[field] == after[field], (name, field)
    colors = [decode(stage, view["image"]) for stage, view in zip(stages, (before, after))]
    masks = [decode(stage, view["mask"]) for stage, view in zip(stages, (before, after))]
    assert all(pic.shape == (1080, 1920, 3) for pic in colors + masks)
    land = [mask[:, :, 0] == 235 for mask in masks]
    plants = [mask[:, :, 1] == 200 for mask in masks]
    p95 = []
    for view in (before, after):
        samples = sorted(sample["frameMs"] for sample in view["samples"])
        assert len(samples) == 100 and samples[94] == view["p95GpuMs"]
        p95.append(samples[94])
    delta = p95[1] - p95[0]
    comparison[name] = {
        "p95_ms": dict(zip(stages, p95)), "delta_ms": delta, "budget": "PASS" if delta <= 0.3 else "FAIL",
        "geanderte_landpixel": int(np.count_nonzero(land[0] != land[1])),
        "geanderte_pflanzenpixel": int(np.count_nonzero(plants[0] != plants[1])),
        "geanderte_maskenpixel": int(np.any(masks[0] != masks[1], axis=2).sum()),
        "geanderte_farbpixel": int(np.any(colors[0] != colors[1], axis=2).sum()),
        "farbreferenz": after["image"],
    }

assert len(comparison) == 6
(root / "vergleich.json").write_text(json.dumps(comparison, indent=2) + "\n")
for name, result in comparison.items():
    print(name, result["p95_ms"], round(result["delta_ms"], 4), result["budget"],
          result["geanderte_maskenpixel"], result["geanderte_farbpixel"])
