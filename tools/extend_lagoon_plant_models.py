"""Add V4.1 models currently used by the lagoon to the Bildhalt 2 geometry."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZipFile

from build_lagoon_plant_models import (ACCENTS, PITCH, TREES, VINE, VINE_JOINS, attach_vine,
                                       coarsen, mesh, read_vox)


BASE_BYTES = 766178
BASE_COLORS = 29
BASE_HASH = "d859f5d6b71ad4691de664e4ce5f86379cb9b41f73c8d6ee4168af77e722d856"
CATALOG_HASH = "0b360a58ec5ca609177a932fd5c192ff6f3cf8d077e56aa0f7e9a9c8bb83c3fe"
SAPLINGS = ("P01_v04", "P02_v04", "P03_v04", "P16_v08", "P18_v04", "P19_v04")
CROWNS = ("P16_v06", "P16_v07")
V41_CROWNS = ("P05_v05", "P05_v06", "P20_v06", "P20_v07", "P22_v06", "P22_v07", "P24_v06", "P24_v07")
LEGACY_MODELS = tuple(f"P{plant:02d}_v{variant:02d}" for plant in (8, 9, 10, 11, 12, 13, 26, 28, 30)
                      for variant in (1, 2, 3))
BASE_MODELS = TREES + ACCENTS
CANOPY_MODELS = frozenset(TREES + tuple(f"P{plant:02d}_v{variant:02d}"
                                         for plant in (9, 10) for variant in (1, 2, 3)))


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
    for stride in (1, 2):
        quads = mesh(cells if stride == 1 else coarsen(cells, stride, wood, True), stride)
        if not quads:
            raise ValueError(f"No surface for {model_id} at stride {stride}")
        lods.append({"pitchMeters": PITCH * stride, "offset": len(geometry), "quads": len(quads) // 7})
        geometry.extend(quads)
    return {"source": source["color_vox"], "sourceSha256": source["color_sha256"], "originalCells": len(original),
            "anchorCells": anchor, "boundsMeters": bounds, "canopy": canopy, "colorRoles": roles,
            "lods": lods + [lods[-1], lods[-1]]}


def add_legacy_model(source, original, rgba, geometry, colors, canopy_model, vine_data=None):
    model_id = source["id"]
    ground_anchor = source["anchor_type"] == "ground"
    authored_vine_anchor = model_id == VINE and source["anchor_type"] == "top_face"
    if not (ground_anchor or authored_vine_anchor) or source["cell_m"] != PITCH:
        raise ValueError(f"Unexpected grid or anchor for {model_id}")
    anchor = source["anchor_export_fine_cells_xyz_y_up"]
    if ground_anchor and anchor[1] != 0:
        raise ValueError(f"Unexpected ground anchor for {model_id}")

    structure = set(source["structure_palette_indices"])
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

    cells = {cell: remap[color] for cell, color in original.items()}
    vine_meta = None
    if vine_data:
        vine_model, vine, vine_palette, vine_hash = vine_data
        join = VINE_JOINS[model_id]
        attached = attach_vine(original, vine, join, structure)
        for cell, color in attached.items():
            r, g, b, a = vine_palette[color - 1]
            if a != 255:
                raise ValueError(f"Transparent vine voxel in {model_id}")
            rgb = [r, g, b]
            if rgb not in colors:
                colors.append(rgb)
            target = colors.index(rgb)
            roles[str(target)] = "foliage"
            cells[cell] = target
        vine_meta = {"source": vine_model["filename"], "sourceSha256": vine_hash,
                     "sourceTop": (31, 115, 3), "crownCell": join, "addedCells": len(attached)}
    wood = {remap[color] for color in structure if color in remap}
    bounds = source["stats"]["occupied_bounds_m_xyz_y_up"]
    measured = [(max(axis) - min(axis) + 1) * PITCH for axis in zip(*original)]
    if measured != bounds:
        raise ValueError(f"Unexpected source bounds for {model_id}")
    output = {"source": source["filename"], "sourceSha256": source["binary"]["sha256"],
              "originalCells": len(original), "anchorCells": anchor, "boundsMeters": bounds,
              "colorRoles": roles, "lods": []}
    if source.get("requirement_conflicts"):
        output["sourceRequirementConflicts"] = source["requirement_conflicts"]
    if vine_meta:
        output["vine"] = vine_meta
    is_tree = bool(structure)
    if canopy_model:
        foliage = [cell for cell, color in original.items() if color not in structure]
        x, y, z = zip(*foliage)
        output["canopy"] = {"height": ((sum(y) / len(y)) + 0.5 - anchor[1]) * PITCH,
                            "radius": (max(max(x) - min(x), max(z) - min(z)) + 1) * PITCH / 2}

    for stride in (1, 2):
        occupied = cells if stride == 1 else coarsen(cells, stride, wood, is_tree,
                                                       0.14)
        quads = mesh(occupied, stride)
        if not quads:
            raise ValueError(f"No surface for {model_id} at stride {stride}")
        output["lods"].append({"pitchMeters": PITCH * stride, "offset": len(geometry), "quads": len(quads) // 7})
        geometry.extend(quads)
    output["lods"] += [output["lods"][-1]] * (2 if canopy_model else 1)
    return output


def verified_file_from_zip(archive, member, expected):
    contents = archive.read(member)
    if sha256(contents).hexdigest() != expected:
        raise ValueError(f"Source hash differs: {member}")
    return contents


def load_v3_sources(path, ids):
    root = "Hestia_Pflanzenteile_V3/"
    with ZipFile(path) as archive:
        catalog = json.loads(archive.read(root + "Hestia_Pflanzenteile_V3.json"))
        manifest = {model["id"]: model for model in catalog["models"]}
        sums = {}
        for line in archive.read(root + "SHA256SUMS.txt").decode().splitlines():
            if line:
                checksum, filename = line.split(maxsplit=1)
                sums[filename.lstrip("*")] = checksum
        result = {}
        for model_id in ids:
            source = manifest[model_id]
            vox_path = root + source["color_vox"]
            parts_path = root + source["parts_json"]
            if source["color_sha256"] != sums[source["color_vox"]]:
                raise ValueError(f"Catalog hash differs for {model_id}")
            vox = verified_file_from_zip(archive, vox_path, source["color_sha256"])
            parts_data = verified_file_from_zip(archive, parts_path, sums[source["parts_json"]])
            parts = json.loads(parts_data)
            cells, rgba = read_vox(vox)
            conflicts = source["requirement_conflicts"]
            allowed_conflicts = {"disconnected_original_model_requires_multiple_roots",
                                 "part_budget_impossible_with_fixed_geometry_and_material_purity"}
            documented_render_conflicts = (bool(conflicts) and all(item["kind"] in allowed_conflicts for item in conflicts)
                and all(item.get("root_count", source["root_count"]) == source["root_count"] for item in conflicts)
                and parts["root_count"] == source["root_count"] and not parts["structure_palette_indices"]
                and source["status"] == "verified_with_documented_requirement_conflicts")
            status_accepted = source["status"] == "verified" or documented_render_conflicts
            budget_accepted = source["part_budget_valid"] or (documented_render_conflicts
                and any(item["kind"] == "part_budget_impossible_with_fixed_geometry_and_material_purity"
                        for item in conflicts))
            anchor_accepted = (parts["anchor_type"] == "ground" and parts["anchor_cells_xyz_y_up"][1] == 0
                               or model_id == VINE and parts["anchor_type"] == "top_face")
            if (parts["id"] != model_id or not status_accepted
                    or not budget_accepted or (conflicts and not documented_render_conflicts)
                    or len(cells) != source["cell_counts"]["export_0_0625_m"]
                    or len(cells) != parts["voxel_count"] or parts["cell_m"] != PITCH
                    or not anchor_accepted
                    or parts["axes"]["conversion_json_to_vox"] != [0, 2, 1]
                    or parts["hashes"]["color_sha256"] != source["color_sha256"]):
                raise ValueError(f"Unexpected source metadata for {model_id}")
            normalized = {"id": model_id, "filename": source["color_vox"], "anchor_type": parts["anchor_type"],
                          "anchor_export_fine_cells_xyz_y_up": parts["anchor_cells_xyz_y_up"],
                          "cell_m": parts["cell_m"], "structure_palette_indices": parts["structure_palette_indices"],
                          "stats": {"occupied_bounds_m_xyz_y_up": [(max(axis) - min(axis) + 1) * PITCH
                                                                       for axis in zip(*cells)]},
                          "binary": {"sha256": source["color_sha256"]},
                          "requirement_conflicts": conflicts}
            result[model_id] = (normalized, cells, rgba, source["color_sha256"])
        return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalog", type=Path, help="Entpackter Ordner Hestia_Pflanzen_Wind_V4")
    parser.add_argument("sources", type=Path, help="Verified Hestia P01-P45 source archive")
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
    models = {}
    legacy = load_v3_sources(args.sources, set(BASE_MODELS + LEGACY_MODELS + (VINE,)))
    for model_id in dict.fromkeys(BASE_MODELS + LEGACY_MODELS):
        source, cells, rgba, _ = legacy[model_id]
        models[model_id] = add_legacy_model(source, cells, rgba, geometry, colors,
                                             model_id in CANOPY_MODELS,
                                             legacy[VINE] if model_id in VINE_JOINS else None)
    source, cells, rgba, _ = legacy[VINE]
    models[VINE] = add_legacy_model(source, cells, rgba, geometry, colors, False)
    for model_id in SAPLINGS + CROWNS:
        models[model_id] = add_model(args.catalog, roster[model_id], geometry, colors)
    for model_id in V41_CROWNS:
        models[model_id] = add_model(args.catalog, roster[model_id], geometry, colors)
    manifest.update(geometryBytes=len(geometry), geometrySha256=sha256(geometry).hexdigest(),
                    paletteRgb=colors, models=models, supplementSha256=CATALOG_HASH,
                    plantSourceSha256=sha256(args.sources.read_bytes()).hexdigest())
    binary_file.write_bytes(geometry)
    manifest_file.write_bytes((json.dumps(manifest, indent=2) + "\n").encode())
    print(f"{len(models)} models, {len(geometry)} bytes, SHA-256 {manifest['geometrySha256']}")


if __name__ == "__main__":
    main()
