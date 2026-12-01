"""Compile the delivered native voxel models and all three fine-patch instance tables."""

import argparse
from collections import Counter, defaultdict
from hashlib import sha256
from io import BytesIO
from itertools import product
import json
from pathlib import Path
from zipfile import ZipFile

import numpy as np

from build_lagoon_plant_models import mesh


PREFIX = "hestia_biomes/generated/desert/"
ARCHIVE_HASH = "6e288c228910b3b3b7678b7f55e85d46b9b33274d4ade26d93a008b0ba2c5548"


def read_json(archive, path):
    return json.loads(archive.read(PREFIX + path))


def compile_mesh(archive, model, tree, palette, output):
    meta = read_json(archive, "assets/" + model["json"])
    data = archive.read(PREFIX + "assets/" + model["npz"])
    if sha256(data).hexdigest() != meta["hashes"]["npz_sha256"] or meta["anchor_m_xyz_y_up"] != [0, 0, 0]:
        raise ValueError(f"Unexpected source or anchor: {model['id']}")
    lower = [int(v) // 2 * 2 for v in meta["occupied_bounds_min_cell_xyz_y_up"]]
    with np.load(BytesIO(data), allow_pickle=False) as arrays:
        cells = {}
        for xyz, step, material, part in zip(*(arrays[k] for k in ("cells_coord", "cells_step", "cells_material", "cells_part")), strict=True):
            x, y, z = (int(value) - origin for value, origin in zip(xyz, lower))
            for dx, dy, dz in product(range(int(step)), repeat=3):
                cells[x + dx, y + dy, z + dz] = int(material), int(part)
    if len(cells) != meta["voxel_count"] or meta["cell_m"] != 0.0625:
        raise ValueError(f"Invalid native geometry: {model['id']}")
    # The delivered coarse LOD selects the dominant occupied material/part pair.
    # Align to world-zero cells; lower was rounded to the coarse pitch above.
    buckets = defaultdict(Counter)
    for (x, y, z), pair in cells.items():
        buckets[x // 2, y // 2, z // 2][pair] += 1
    coarse = {cell: min(counts, key=lambda pair: (-counts[pair], pair)) for cell, counts in buckets.items()}
    lods = []
    for stride, voxels in ((1, cells), (2, coarse)):
        expected = meta["lod_costs"][str(stride * meta["cell_m"])]
        if len(voxels) != expected["occupied_cells"]:
            raise ValueError(f"Incorrect LOD voxel count: {model['id']}")
        colors = {}
        for mat in sorted({mat for mat, _ in voxels.values()}):
            rgb = meta["color_overrides_srgb"][str(mat)]
            if rgb not in palette:
                palette.append(rgb)
            colors[mat] = palette.index(rgb)
        quads = mesh({p: colors[mat] for p, (mat, _) in voxels.items()}, stride)
        faces = sum(quads[i+3] * quads[i+4] for i in range(0, len(quads), 7)) // stride**2
        if faces != expected["exposed_faces"]:
            raise ValueError(f"Incorrect LOD exposed surface: {model['id']}")
        lods.append({"offset": len(output), "quads": len(quads) // 7})
        output.extend(quads)
    result = {"anchorCells": [-v for v in lower], "lods": lods, "sourceSha256": meta["hashes"]["npz_sha256"]}
    if tree:
        result["canopy"] = {"height": model["height_m"], "radius": model["canopy_radius_m"]}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[1] / "apps/weltraum-browser/src/engine-v2/terrains")
    args = parser.parse_args()
    if sha256(args.archive.read_bytes()).hexdigest() != ARCHIVE_HASH:
        raise ValueError("Unexpected desert archive SHA-256")
    geometry, palette, models, placements = bytearray(), [], {}, []
    with ZipFile(args.archive) as archive:
        for template in read_json(archive, "assets/catalog.json")["templates"]:
            for model in template["variants"]:
                models[model["id"]] = compile_mesh(archive, model, template["category"] == "tree", palette, geometry)
        order = list(models)
        counts = []
        for patch in (1, 2, 3):
            name = f"distribution/patch_{patch:02}_instances"
            meta = read_json(archive, name + ".json")
            if meta["position_quantum_m"] != 0.125 or meta["scale"] != 1 or meta["axes"] != "x,y,z; Y-up":
                raise ValueError(f"Unexpected placement coordinates: {name}")
            indices = [order.index(m["id"]) for m in meta["models"]]
            with np.load(BytesIO(archive.read(PREFIX + name + ".npz")), allow_pickle=False) as arrays:
                rows = list(zip(arrays["model_index"], arrays["position_cells_xyz"], arrays["yaw_quarter_turns"], strict=True))
                if len(rows) != meta["instance_count"]:
                    raise ValueError(f"Wrong instance count: {name}")
                counts.append(len(rows))
                for index, position, yaw in rows:
                    if yaw > 3:
                        raise ValueError(f"Invalid quarter turn: {yaw}")
                    placements.append([indices[int(index)], *map(int, position), int(yaw)])
    filename = "wueste-plants.bin"
    result = {"schema": "voxel-plant-instances-v1", "sourceArchiveSha256": ARCHIVE_HASH, "patchCounts": counts,
              "geometry": filename, "geometryBytes": len(geometry), "geometrySha256": sha256(geometry).hexdigest(),
              "pitchMeters": 0.0625, "paletteRgb": palette, "positionQuantumMeters": 0.125,
              "originMeters": [448, 60, 448], "modelOrder": order, "models": models}
    # Keep one placement per line so a source diff identifies individual changes.
    description = json.dumps(result, indent=2)[:-2] + ',\n  "instances": [\n'
    description += ",\n".join("    " + json.dumps(row) for row in placements) + "\n  ]\n}\n"
    (args.output / filename).write_bytes(geometry)
    (args.output / "wueste-plants.json").write_text(description, encoding="utf-8", newline="\n")
    print(f"{len(models)} models, patches {counts}, {len(palette)} colors, {len(geometry)} geometry bytes")


if __name__ == "__main__":
    main()
