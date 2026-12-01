"""Reproduce the supplied desert image metrics for the reference and the product ID masks."""
import argparse
import json
import zipfile
from pathlib import Path

import numpy as np
from PIL import Image


def measure(rgb, labels):
    y = rgb @ np.array([.2126, .7152, .0722])
    soil = labels == 1
    pixels = rgb[soil]
    ordered = np.argsort(y[soil], kind="stable")
    k = len(ordered) // 3
    dx = np.abs(np.diff(y, axis=1))[soil[:, 1:] & soil[:, :-1]]
    dy = np.abs(np.diff(y, axis=0))[soil[1:] & soil[:-1]]
    pairs = len(dx) + len(dy)
    land = int(np.isin(labels, [1, 2, 6]).sum())
    plants = int((labels == 2).sum())
    assert k and pairs and land
    return dict(width=rgb.shape[1], height=rgb.shape[0], land=land, plants=plants,
                plant_percent=100 * plants / land, soil=len(pixels), pairs=pairs,
                dark=pixels[ordered[:k]].mean(axis=0).tolist(),
                bright=pixels[ordered[-k:]].mean(axis=0).tolist(),
                contrast=float((dx.sum() + dy.sum()) / pairs))


def both(image, mask):
    rgb = np.asarray(image.convert("RGB"))
    labels = np.asarray(mask.convert("L"))
    assert labels.shape == rgb.shape[:2]
    size = (480, round(rgb.shape[0] * 480 / rgb.shape[1]))
    small_rgb = np.asarray(image.convert("RGB").resize(size, Image.Resampling.BOX))
    small_mask = np.array(mask.convert("L").resize(size, Image.Resampling.NEAREST))
    occupancy = np.asarray(Image.fromarray((labels == 1).astype("uint8") * 255).resize(size, Image.Resampling.BOX))
    small_mask[(small_mask == 1) & (occupancy < 255)] = 6
    return {"native": measure(rgb, labels), "normalized": measure(small_rgb, small_mask)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("reference", type=Path)
    parser.add_argument("--product", type=Path)
    parser.add_argument("--delivery", type=Path, help="Supplied Hestia_Biome_01_Wuestenebene.zip with three Cycles previews")
    args = parser.parse_args()
    ref = args.reference
    supplied = json.loads((ref / "metrics.json").read_text(encoding="utf-8"))
    source = Image.open(ref / "biome_overview.webp").convert("RGB")
    crop = source.crop(supplied["source"]["crop_xyxy_exclusive"])
    assert np.array_equal(np.asarray(crop), np.asarray(Image.open(ref / "crop.png").convert("RGB")))
    reference = both(crop, Image.open(ref / "labels.png"))
    for scale, values in reference.items():
        known = supplied[scale]
        assert np.isclose(values["plant_percent"], known["plant_fraction_of_land_percent"])
        for key, expected in [("dark", "darkest_third_rgb"), ("bright", "brightest_third_rgb"),
                              ("contrast", "neighbor_abs_luma_mean"), ("pairs", "neighbor_pairs")]:
            assert np.allclose(values[key], known["bare_ground"][expected]), (scale, key)
    result = {"reference": reference, "source_crop_matches": True, "cases": {}}
    if args.delivery:
        cases = {}
        with zipfile.ZipFile(args.delivery) as archive:
            root = "hestia_biomes/generated/desert/previews/"
            for name in ["patch_01", "patch_02", "patch_03"]:
                rgb = "scene.png" if name == "patch_02" else name + ".png"
                labels = "labels.png" if name == "patch_02" else name + "_labels.png"
                with archive.open(root + rgb) as picture, archive.open(root + labels) as ids:
                    cases[name] = both(Image.open(picture), Image.open(ids))
        result["supplied_cycles"] = cases
    if args.product:
        masks = sorted(args.product.rglob("*-labels.png"))
        assert len(masks) == 6, f"Expected three cameras at two quality levels, got {len(masks)}"
        for mask in masks:
            name = mask.name.removesuffix("-labels.png")
            sample = both(Image.open(mask.with_name(name + ".png")), Image.open(mask))
            v, r = sample["normalized"], reference["normalized"]
            sample["delta_width480"] = {"plant_pp": v["plant_percent"] - r["plant_percent"],
                "dark_rgb": (np.array(v["dark"]) - r["dark"]).tolist(), "bright_rgb": (np.array(v["bright"]) - r["bright"]).tolist(),
                "contrast": v["contrast"] - r["contrast"]}
            if args.delivery:
                camera = name.split("-")[0]
                matched = result["supplied_cycles"][camera]["normalized"]
                sample["delta_cycles_width480"] = {"plant_pp": v["plant_percent"] - matched["plant_percent"],
                    "dark_rgb": (np.array(v["dark"]) - matched["dark"]).tolist(),
                    "bright_rgb": (np.array(v["bright"]) - matched["bright"]).tolist(),
                    "contrast": v["contrast"] - matched["contrast"]}
            result["cases"][name] = sample
        timing = {}
        for file in sorted(args.product.rglob("zeiten.json")):
            data = json.loads(file.read_text(encoding="utf-8"))
            key = f'{data["width"]}x{data["height"]}-q{data["quality"]}'
            timing[key] = {}
            for mode in ["fixed", "travel"]:
                sample = data[mode]
                frames, steps = sample["frames"], sample["steps"]
                def stats(values):
                    return {"n": len(values), "p50": float(np.percentile(values, 50, method="inverted_cdf")),
                            "p95": float(np.percentile(values, 95, method="inverted_cdf")), "max": max(values)}
                timing[key][mode] = {"eye_start": sample["start"]["eye"], "eye_end": sample["eye"],
                    "frame_cpu_ms": stats([f["cpuWorkMs"] for f in frames]),
                    "frame_interval_ms": stats([f["cpuIntervalMs"] for f in frames if f.get("cpuIntervalMs") is not None]),
                    "core_ms": stats([s["totalMs"] for s in steps]), "gpu_ms": {
                        k: stats([f["gpu"][k] for f in frames if f["gpu"].get(k) is not None])
                        for k in sorted({k for f in frames for k,v in f["gpu"].items() if k.endswith("Ms") and v is not None})}}
        assert len(timing) == 4
        result["timing"] = timing
        still = next(args.product.rglob("ruhe.json"))
        changes = np.abs(np.asarray(Image.open(still.with_name("ruhe-a.png")).convert("RGB"), dtype="int16")
                         - np.asarray(Image.open(still.with_name("ruhe-b.png")).convert("RGB"), dtype="int16"))
        def summarize(region):
            return {"pixels": region.shape[0] * region.shape[1], "changed": int(np.any(region, axis=2).sum()),
                    "max_channel_delta": int(region.max()), "mean_channel_delta": float(region.mean())}
        result["still"] = {"full_image": summarize(changes), "middle_half": summarize(changes[270:810,480:1440]),
                           "window": json.loads(still.read_text(encoding="utf-8"))}
        peak = changes.max(axis=2)
        ys, xs = np.where(peak > 0)
        result["still"]["changed_bounds_inclusive"] = [int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())] if len(xs) else None
        result["still"]["pixels_above_channel_delta"] = {str(n): int((peak > n).sum()) for n in (1, 2, 4, 8, 16, 32)}
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
