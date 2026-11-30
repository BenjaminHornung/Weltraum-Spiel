"""Add V4.1 models currently used by the lagoon to the Bildhalt 2 geometry."""

import argparse
from hashlib import sha256
import json
from pathlib import Path

from build_lagoon_plant_models import ACCENTS, PITCH, TREES, coarsen, mesh, read_vox


BASE_BYTES = 766178
BASE_COLORS = 29
BASE_HASH = "d859f5d6b71ad4691de664e4ce5f86379cb9b41f73c8d6ee4168af77e722d856"
CATALOG_HASH = "0b360a58ec5ca609177a932fd5c192ff6f3cf8d077e56aa0f7e9a9c8bb83c3fe"
SAPLINGS = ("P01_v04", "P02_v04", "P03_v04", "P16_v08", "P18_v04", "P19_v04")
CROWNS = ("P16_v06", "P16_v07")


def verified_file(path, expected):
    contents = path.read_bytes()
    if sha256(contents).hexdigest() != expected:
        raise ValueError(f"Source hash differs: {path}")
    return contents


def add_model(folder, source, geometry, colors):
    model_id = source["id"]
    parts = json.loads(verified_file(folder / source["parts_json"], source["parts_json_sha256"]))
    original, rgba = read_vox(verified_file(folder / source["color_vox"], source["color_sha256"]))
    if parts["id"] != model_id or len(original) != parts["voxel_count"] or len(original) != source["voxel_count"]:
        raise ValueError(f"VOX metadata differs for {model_id}")
    anchor = parts["anchor_cells_xyz_y_up"]
    if (parts["cell_m"] != PITCH or parts["anchor_type"] != "ground" or anchor[1] != 0
            or parts["axes"]["conversion_json_to_vox"] != [0, 2, 1]
            or [value * PITCH for value in anchor] != parts["anchor_m_xyz_y_up"]):
        raise ValueError(f"Unexpected grid or ground anchor for {model_id}")

    bounds = [(max(axis) - min(axis) + 1) * PITCH for axis in zip(*original)]
    if bounds[1] != source["height_m"] or (model_id in SAPLINGS and not 2.75 <= bounds[1] <= 3.75):
        raise ValueError(f"Unexpected native height for {model_id}: {bounds[1]} m")

    structure = set(parts["structure_palette_indices"])
    remap, roles = {}, {}
    for index in sorted(set(original.values())):
        r, g, b, a = rgba[index - 1]
        if a != 255:
            raise ValueError(f"Transparent occupied cell in {model_id}")
        rgb = [r, g, b]
        if rgb not in colors:
            colors.append(rgb)
        target = colors.index(rgb)
        role = "structure" if index in structure else "foliage"
        if roles.setdefault(str(target), role) != role:
            raise ValueError(f"A color has conflicting roles in {model_id}")
        remap[index] = target

    foliage = [cell for cell, color in original.items() if color not in structure]
    x, y, z = zip(*foliage)
    canopy = {"height": ((sum(y) / len(y)) + 0.5 - anchor[1]) * PITCH,
              "radius": (max(max(x) - min(x), max(z) - min(z)) + 1) * PITCH / 2}
    cells = {cell: remap[color] for cell, color in original.items()}
    wood = {remap[color] for color in structure if color in remap}
    lods = []
    for stride in (1, 4, 8, 16):
        quads = mesh(cells if stride == 1 else coarsen(cells, stride, wood, True), stride)
        if not quads:
            raise ValueError(f"No surface for {model_id} at stride {stride}")
        lods.append({"pitchMeters": PITCH * stride, "offset": len(geometry), "quads": len(quads) // 7})
        geometry.extend(quads)
    return {"source": source["color_vox"], "sourceSha256": source["color_sha256"], "originalCells": len(original),
            "anchorCells": anchor, "boundsMeters": bounds, "canopy": canopy, "colorRoles": roles, "lods": lods}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalog", type=Path, help="Entpackter Ordner Hestia_Pflanzen_Wind_V4")
    parser.add_argument("--out", type=Path, default=Path(__file__).resolve().parents[1]
                        / "apps/weltraum-browser/src/engine-v2")
    args = parser.parse_args()
    catalog = json.loads(verified_file(args.catalog / "Hestia_V4_Nachtrag.json", CATALOG_HASH))
    if catalog["cell_m"] != PITCH or catalog["axes"] != "X,Y up,Z; VOX stores X,Z,Y":
        raise ValueError("Unexpected catalog grid")
    roster = {source["id"]: source for source in catalog["new_models"]}
    binary_file = args.out / "lagoon-plant-models.bin"
    manifest_file = args.out / "lagoon-plant-models.json"
    manifest = json.loads(manifest_file.read_bytes())
    geometry = bytearray(binary_file.read_bytes()[:BASE_BYTES])
    if sha256(geometry).hexdigest() != BASE_HASH or manifest["pitchMeters"] != PITCH:
        raise ValueError("Expected the binary prefix from Bildhalt 2")
    colors = manifest["paletteRgb"][:BASE_COLORS]
    models = {model_id: manifest["models"][model_id] for model_id in TREES + ACCENTS}
    for model_id in SAPLINGS + CROWNS:
        models[model_id] = add_model(args.catalog, roster[model_id], geometry, colors)
    manifest.update(geometryBytes=len(geometry), geometrySha256=sha256(geometry).hexdigest(),
                    paletteRgb=colors, models=models, supplementSha256=CATALOG_HASH)
    binary_file.write_bytes(geometry)
    manifest_file.write_bytes((json.dumps(manifest, indent=2) + "\n").encode())
    print(f"{len(models)} models, {len(geometry)} bytes, SHA-256 {manifest['geometrySha256']}")


if __name__ == "__main__":
    main()
