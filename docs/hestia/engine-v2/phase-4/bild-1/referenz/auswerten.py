"""Reproduce the CPU reference and compare aligned browser captures."""

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

import numpy as np
from PIL import Image


REVISION = "868c3ae24e985b3bfb52f34a26532d2589b4248c"
ROOT = "Hestia_Strahlenlicht_2026-12-01/"
SHAPE = (720, 1280, 3)
CLASSES = ("Himmel", "Wasser", "Sonne unter Tangente", "Vollschatten",
           "Blatttransmission", "Sonnenlicht")
SHADOW = 3
LEAF_TRANSMISSION = 4


def archive(repo, name):
    data = subprocess.check_output(["git", "-C", str(repo), "show", f"{REVISION}:Hestia_{name}.zip"])
    return zipfile.ZipFile(io.BytesIO(data))


def pfm(data):
    magic, size, scale, pixels = data.split(b"\n", 3)
    if (magic, size, scale) != (b"PF", b"1280 720", b"-1.0"):
        raise ValueError(f"Unexpected PFM header: {magic!r}, {size!r}, {scale!r}")
    rgb = np.frombuffer(pixels, dtype="<f4").reshape(SHAPE)[::-1]
    if not (np.isfinite(rgb).all() and (rgb >= 0).all()):
        raise ValueError("PFM contains negative or nonfinite radiance")
    return rgb


def display(rgb, exposure):
    x = rgb.astype(np.float64) * (2**exposure)
    x = np.clip(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), 0, 1)
    return np.where(x <= 0.0031308, 12.92 * x, 1.055 * (x ** (1 / 2.4)) - 0.055)


def rgb8(mapped):
    return np.floor(mapped * 255 + 0.5).astype(np.uint8)


def png_rgb(stream):
    with Image.open(stream) as image:
        if image.format != "PNG" or image.size != SHAPE[:2][::-1]:
            raise ValueError(f"Expected 1280×720 PNG, got {image.size} {image.format}")
        if not {"R", "G", "B"} <= set(image.getbands()):
            raise ValueError(f"Expected RGB screenshot, got {image.mode}")
        if "A" in image.getbands() and image.getchannel("A").getextrema() != (255, 255):
            raise ValueError("Screenshot must be opaque")
        return np.asarray(image.convert("RGB"))


def splice(source, start, end, replacement):
    a = source.index(start)
    b = source.index(end, a + len(start))
    return source[:a] + replacement + source[b:]


def rebuild_mask(repo, camera):
    # Reuse the reference's double-precision fallback on every opaque/leaf query.
    # The geometry loader, planar-water intersections and sunlightVisibility stay as shipped.
    with archive(repo, "Quellen_und_Szene") as sources, tempfile.TemporaryDirectory() as work:
        work = Path(work)
        scene = sources.read(ROOT + "render_work_v2/scene.bin")
        if hashlib.sha256(scene).hexdigest() != camera["source_scene_sha256"]:
            raise ValueError("Scene does not match archived camera metadata")
        (work / "scene.bin").write_bytes(scene)
        (work / "reference.cfg").write_bytes(sources.read(ROOT + "render_work_v2/reference.cfg"))
        name = ROOT + "render_code/hestia_pt_v2.cpp"
        source = sources.read(name).decode().replace("\r\n", "\n")
        for member in sources.namelist():
            prefix = ROOT + "render_code/vendor/embree4/"
            if member.startswith(prefix) and member.endswith(".h"):
                destination = work / "vendor" / "embree4" / member.removeprefix(prefix)
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(sources.read(member))
        source = splice(source, "        std::string options=\"threads=", "\n    bool intersect(", """
        storage.resize(nativeToSource.size()*9);
        nativeVertices=storage.data();
        for(size_t i=0;i<nativeToSource.size();++i)
            std::memcpy(nativeVertices+i*9,triangles[nativeToSource[i]].xyz,36);
        buildNativePrecisionBVH();
    }
    std::vector<float> storage;
""")
        source = splice(source, "        struct alignas(16) RayStorage", "        for(const auto&p:waterPlanes)", """
        bool found=nativePrecisionIntersect(o,d,hit,count);
        bool chosenWater=false;
        double nearest=found?hit.t:std::numeric_limits<double>::infinity();
""")
        driver = Path(__file__).with_name("schatten.cpp").read_text(encoding="utf-8")
        (work / "schatten.cpp").write_text(source[:source.index("int main(")] + driver, encoding="utf-8")
        subprocess.run(["cl", "/nologo", "/std:c++17", "/O2", "/EHsc", "/openmp", "schatten.cpp"],
                       check=True, cwd=work)
        subprocess.run([str(work / "schatten.exe")], check=True, cwd=work)
        classes = np.frombuffer((work / "klassen.raw").read_bytes(), dtype=np.uint8).reshape(SHAPE[:2])
    return classes


def score(candidate, target, classes, steps=1):
    diff = np.abs(candidate.astype(np.float64) - target) * steps
    px = diff.mean(axis=2)
    shadow = classes == SHADOW
    # Group by receiver/visibility to describe where errors occur, without inferring their causes.
    regions = {name: float(px[classes == i].mean()) for i, name in enumerate(CLASSES) if (classes == i).any()}
    biggest = {}
    for label, selection in (("gesamt", np.ones(px.shape, dtype=bool)), ("schatten", shadow)):
        order = np.argsort(-np.where(selection, px, -1), axis=None, kind="stable")[:5]
        biggest[label] = []
        for index in order:
            y, x = np.unravel_index(index, px.shape)
            biggest[label].append({
                "xy": [int(x), int(y)], "pixel_mae": float(px[y, x]),
                "klasse": CLASSES[classes[y, x]], "ist_rgb": candidate[y, x].tolist(),
                "soll_rgb": target[y, x].tolist(),
            })
    return {"gesamt_mae": float(diff.mean()), "schatten_mae": float(diff[shadow].mean()),
            "schatten_mit_blatttransmission_mae": float(px[shadow | (classes == LEAF_TRANSMISSION)].mean()),
            "mae_nach_klasse": regions, "groesste_fehler": biggest}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True, help="Local repository with the reference revision")
    parser.add_argument("--maske-neu", action="store_true", help="Rebuild using cl in an x64 Developer Shell")
    parser.add_argument("--vorher", type=Path)
    parser.add_argument("--nachher", type=Path)
    args = parser.parse_args()
    if bool(args.vorher) != bool(args.nachher):
        parser.error("--vorher and --nachher must be supplied together")
    out = Path(__file__).resolve().parent
    with archive(args.repo, "Bilder_und_Bericht") as images, archive(args.repo, "HDR_Direkt_und_512") as hdr:
        camera_data = images.read(ROOT + "results/camera.json")
        camera = json.loads(camera_data)
        direct = pfm(hdr.read(ROOT + "hdr/direct_512spp.pfm"))
        reference = pfm(hdr.read(ROOT + "hdr/reference_512spp.pfm"))
        archived_direct = png_rgb(io.BytesIO(images.read(ROOT + "images/direct_512spp.png")))

    classes_path = out / "klassen.png"
    if args.maske_neu:
        classes = rebuild_mask(args.repo, camera)
        Image.fromarray(classes).save(classes_path)
    else:
        with Image.open(classes_path) as image:
            classes = np.asarray(image)
    population = np.bincount(classes.ravel(), minlength=len(CLASSES))
    if classes.shape != SHAPE[:2] or len(population) != len(CLASSES) or not (population[SHADOW] and population[5]):
        raise ValueError("Unexpected classes raster or empty positive/negative shadow control")
    (out / "kamera.json").write_bytes(camera_data)
    exposure = camera["exposure_stops"]
    direct_mapped, reference_mapped = (display(x, exposure) for x in (direct, reference))
    direct_png = rgb8(direct_mapped)
    if not np.array_equal(direct_png, archived_direct):
        raise ValueError("Reference transform does not reproduce the archived direct PNG")
    Image.fromarray(direct_png).save(out / "sollbild-direkt-512.png")
    Image.fromarray((classes == SHADOW).astype(np.uint8) * 255).save(out / "schattenmaske.png")
    result = {
        "revision": REVISION, "groesse": list(SHAPE[:2][::-1]), "exposure_ev": exposure,
        "maske_sha256_pixelbytes": hashlib.sha256((classes == SHADOW).tobytes()).hexdigest(),
        "pixel_nach_klasse": dict(zip(CLASSES, population.tolist())),
        "direkt_png_original_pixelidentisch": True,
        "archiv_pfad_gegen_soll_direkt_512": {
            "linear_hdr_rgb": score(reference, direct, classes),
            "srgb_float_in_8bit_schritten": score(reference_mapped, direct_mapped, classes, 255),
        },
        "browser_ab": {"status": "NOT RUN", "grund": "Vorher-/Nachher-Paar nicht übergeben"},
    }
    if args.vorher:
        comparisons = {}
        captures = {}
        masks = {}
        for label, path in (("vorher", args.vorher), ("nachher", args.nachher)):
            candidate = png_rgb(path)
            captures[label] = candidate
            comparisons[label] = {
                "datei": Path(os.path.relpath(path.resolve(), out)).as_posix(),
                "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                **score(candidate, direct_png, classes),
            }
            mask_path = path.with_stem(path.stem + "-maske")
            if mask_path.exists():
                masks[label] = png_rgb(mask_path)
                comparisons[label]["browser_maske_sha256"] = hashlib.sha256(mask_path.read_bytes()).hexdigest()
                for points in comparisons[label]["groesste_fehler"].values():
                    for point in points:
                        x, y = point["xy"]
                        point["browser_maske_rgb"] = masks[label][y, x].tolist()
                        point["soll_hdr_rgb"] = direct[y, x].tolist()
        metric_names = ("gesamt_mae", "schatten_mae", "schatten_mit_blatttransmission_mae")
        before, after = (captures[label].astype(np.int16) for label in ("vorher", "nachher"))
        delta = (np.abs(after - direct_png) - np.abs(before - direct_png)).mean(axis=2)
        extrema = {}
        for label, index in (("groesste_verbesserung", delta.argmin()), ("groesste_verschlechterung", delta.argmax())):
            y, x = np.unravel_index(index, delta.shape)
            extrema[label] = {
                "xy": [int(x), int(y)], "pixel_mae_delta": float(delta[y, x]),
                "klasse": CLASSES[classes[y, x]], "vorher_rgb": before[y, x].tolist(),
                "nachher_rgb": after[y, x].tolist(), "soll_rgb": direct_png[y, x].tolist(),
                "browser_maske_rgb": {phase: raster[y, x].tolist() for phase, raster in masks.items()},
            }
        result["browser_ab"] = {
            "status": "PASS", "einheit": "RGB8-Codewerte",
            "browser_masken_pixelidentisch": np.array_equal(masks["vorher"], masks["nachher"]) if len(masks) == 2 else None,
            "delta_nachher_minus_vorher": {
                name: comparisons["nachher"][name] - comparisons["vorher"][name]
                for name in metric_names
            },
            **extrema,
            **comparisons,
        }
    (out / "werte.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
