"""Build the lagoon's render-only plant templates from the supplied VOX catalogs."""

import argparse
from collections import Counter, defaultdict
from hashlib import sha256
import json
import math
from pathlib import Path
import struct
from zipfile import ZipFile


BASE_MANIFEST = "Hestia_Pflanzenmodelle.json"
EXTENSION_MANIFEST = "Hestia_Vegetation_Erweiterung.json"
ARCHIVE_HASHES = {
    BASE_MANIFEST: ("d8c54209b04a20292965fadf74bee325cfe9ccc2e53f6d6918c7ad9dd11b79e6",),
    EXTENSION_MANIFEST: (
        "2054cdd4975bccbd667f1345fa2b074c40714a5a8269ba49c8f95cd49ed6782f",
        "0bc86c9f9f997b2aa81bd0048ebedbaec2c7e7759f7de1fafc242292bf09bd15",
    ),
}
EXTENSION_MANIFEST_HASH = "16ac442ffea2aacf9f78876b9772f3719ef247f2a01614cf83a859d82ffa0a36"
TREES = ("P01_v02", "P02_v03", "P03_v02", "P16_v02", "P18_v01", "P19_v01")
ACCENTS = ("P10_v01", "P09_v01", "P12_v01")
VINE = "P14_v03"
VINE_TOP = (31, 115, 3)
VINE_JOINS = {"P01_v02": (30, 108, 63), "P02_v03": (107, 111, 87)}
PITCH = 0.0625


def read_vox(data):
    if struct.unpack_from("<4si4sii", data) != (b"VOX ", 150, b"MAIN", 0, len(data) - 20):
        raise ValueError("Expected a single-model MagicaVoxel v150 file")
    chunks = {}
    offset = 20
    while offset < len(data):
        name, size, children = struct.unpack_from("<4sii", data, offset)
        offset += 12
        if size < 0 or children or name in chunks or offset + size > len(data):
            raise ValueError("Invalid VOX chunk")
        chunks[name] = data[offset:offset + size]
        offset += size
    width, depth, height = struct.unpack("<iii", chunks[b"SIZE"])
    entries = chunks[b"XYZI"]
    count, = struct.unpack_from("<I", entries)
    cells = {(x, y, z): color for x, z, y, color in struct.iter_unpack("<BBBB", entries[4:])}
    if len(cells) != count or len(entries) != 4 * (count + 1):
        raise ValueError("Invalid or duplicate voxel coordinates")
    if not all(x < width and y < height and z < depth and color for (x, y, z), color in cells.items()):
        raise ValueError("Voxel outside the model or missing palette index")
    palette = list(struct.iter_unpack("<BBBB", chunks[b"RGBA"]))
    if len(palette) != 256:
        raise ValueError("Incomplete VOX palette")
    return cells, palette


def read_source_models(read_file, manifest_bytes, ids):
    models = json.loads(manifest_bytes)["models"]
    roster = {}
    for entry in read_file("SHA256SUMS.txt").decode().splitlines():
        if entry:
            checksum, filename = entry.split(maxsplit=1)
            roster[filename.lstrip("*")] = checksum
    result = {}
    for model in models:
        if model["id"] not in ids:
            continue
        filename = model["filename"]
        contents = read_file(filename)
        checksum = sha256(contents).hexdigest()
        if checksum != model["binary"]["sha256"] or checksum != roster[filename] or model["cell_m"] != PITCH:
            raise ValueError(f"Source hash or scale differs for {filename}")
        cells, palette = read_vox(contents)
        if len(cells) != model["stats"]["occupied_cells_export_00625"]:
            raise ValueError(f"Voxel count differs for {filename}")
        for index in set(cells.values()):
            r, g, b, a = palette[index - 1]
            if a != 255 or model["palette"][str(index)]["source_hex"].upper() != f"#{r:02X}{g:02X}{b:02X}":
                raise ValueError(f"Palette differs for {filename}, index {index}")
        result[model["id"]] = (model, cells, palette, checksum)
    return result


def load_sources(path, expected_manifest, ids):
    if path.is_dir() and expected_manifest == EXTENSION_MANIFEST:
        direct = path / expected_manifest
        catalogs = [direct] if direct.is_file() else list(path.glob(f"*/{expected_manifest}"))
        if len(catalogs) != 1:
            raise ValueError(f"Expected one {expected_manifest} in {path} or its immediate subdirectory")
        catalog, = catalogs
        manifest_bytes = catalog.read_bytes()
        if sha256(manifest_bytes).hexdigest() != EXTENSION_MANIFEST_HASH:
            raise ValueError(f"Catalog SHA-256 differs for {catalog}")
        return read_source_models(lambda filename: (catalog.parent / filename).read_bytes(), manifest_bytes, ids)

    digest = sha256(path.read_bytes()).hexdigest()
    if digest not in ARCHIVE_HASHES[expected_manifest]:
        raise ValueError(f"Archive SHA-256 differs for {path.name}: {digest}")
    with ZipFile(path) as archive:
        manifest = next(name for name in archive.namelist() if name.endswith("/" + expected_manifest))
        base = manifest.removesuffix(expected_manifest)
        return read_source_models(lambda filename: archive.read(base + filename), archive.read(manifest), ids)


def neighbor(cell, axis, step):
    moved = list(cell)
    moved[axis] += step
    return tuple(moved)


def component(cells, start):
    if start not in cells:
        raise ValueError(f"Missing connected-component start at {start}")
    connected = [start]
    visited = {start}
    for cell in connected:
        for axis in range(3):
            for step in (-1, 1):
                other = neighbor(cell, axis, step)
                if other in cells and other not in visited:
                    connected.append(other)
                    visited.add(other)
    return connected


def attach_vine(cells, vine, join, structural):
    chain = component(vine, VINE_TOP)
    shift = tuple(to - source for to, source in zip(neighbor(join, 1, -1), VINE_TOP))
    if join not in cells or cells[join] in structural:
        raise ValueError(f"Vine anchor does not join foliage at {join}")
    added = {}
    for source in chain:
        target = tuple(value + delta for value, delta in zip(source, shift))
        if target in cells or min(target) < 0:
            raise ValueError(f"Vine overlaps the tree or leaves the export grid at {target}")
        if source[1] == VINE_TOP[1] and neighbor(target, 1, 1) not in cells:
            raise ValueError(f"Vine top floats below {target}")
        added[target] = vine[source]
    return added


def coarsen(cells, stride, structural, tree, minimum_fraction=0.14):
    buckets = defaultdict(Counter)
    for (x, y, z), color in cells.items():
        buckets[x // stride, y // stride, z // stride][color] += 1
    minimum = max(1, math.ceil(stride ** 3 * minimum_fraction))
    coarse = {}
    for cell, counts in buckets.items():
        color = min(counts, key=lambda color: (color not in structural, -counts[color], color))
        if color in structural or counts.total() >= minimum:
            coarse[cell] = color
    if tree:
        # Remove disconnected leaf tips from simplified trees. Every wood voxel
        # must stay connected to the lowest part of the tree.
        root = min((cell for cell in coarse if coarse[cell] in structural), key=lambda cell: (cell[1], cell))
        connected = set(component(coarse, root))
        if any(color in structural and cell not in connected for cell, color in coarse.items()):
            raise ValueError("Simplification disconnected a woody part")
        return {cell: coarse[cell] for cell in connected}
    return coarse


def mesh(cells, stride):
    masks = defaultdict(dict)
    for cell, color in cells.items():
        for axis in range(3):
            u = (axis + 1) % 3
            v = (axis + 2) % 3
            for side in (0, 1):
                if neighbor(cell, axis, side * 2 - 1) not in cells:
                    masks[axis * 2 + side, cell[axis] + side][cell[u], cell[v]] = color

    quads = bytearray()
    for (face, plane), mask in sorted(masks.items()):
        axis = face // 2
        for u, v in sorted(mask):
            color = mask.get((u, v))
            if color is None:
                continue
            width, depth = 1, 1
            while mask.get((u, v + depth)) == color:
                depth += 1
            while all(mask.get((u + width, v + j)) == color for j in range(depth)):
                width += 1
            for i in range(width):
                for j in range(depth):
                    del mask[u + i, v + j]
            origin = [0, 0, 0]
            origin[axis] = plane * stride
            origin[(axis + 1) % 3] = u * stride
            origin[(axis + 2) % 3] = v * stride
            quads.extend((*origin, width * stride, depth * stride, face, color))
    return quads


def compile_models(sources):
    geometry = bytearray()
    colors = []
    models = {}
    vine_model, vine, vine_palette, checksum = sources[VINE]
    for model_id in TREES + ACCENTS:
        model, original, palette, source_hash = sources[model_id]
        if model["anchor_type"] != "ground":
            raise ValueError(f"{model_id} requires a ground anchor")
        original_wood = set(model["structure_palette_indices"])
        roles = {}

        def use_colors(occupancy, rgba, description):
            remap = {}
            for index in sorted(set(occupancy.values())):
                rgb = rgba[index - 1][:3]
                if rgb not in colors:
                    colors.append(rgb)
                remap[index] = colors.index(rgb)
                roles[str(remap[index])] = description[str(index)]["role"]
            return {point: remap[index] for point, index in occupancy.items()}, remap

        cells, remap = use_colors(original, palette, model["palette"])
        wood = {remap[i] for i in original_wood if i in remap}
        dimensions = model["stats"]["occupied_bounds_m_xyz_y_up"]
        output = {
            "source": model["filename"],
            "sourceSha256": source_hash,
            "originalCells": len(original),
            "anchorCells": model["anchor_export_fine_cells_xyz_y_up"],
            "boundsMeters": dimensions,
            "colorRoles": roles,
            "lods": [],
        }
        if model_id in VINE_JOINS:
            join = VINE_JOINS[model_id]
            attached = attach_vine(original, vine, join, original_wood)
            added, _ = use_colors(attached, vine_palette, vine_model["palette"])
            cells.update(added)
            output["vine"] = {"source": vine_model["filename"], "sourceSha256": checksum,
                              "sourceTop": VINE_TOP, "crownCell": join, "addedCells": len(added)}
        tree = model_id in TREES
        native_lods = []
        for stride in (1, 2):
            occupied = cells if stride == 1 else coarsen(cells, stride, wood, tree)
            quads = mesh(occupied, stride)
            if not quads:
                raise ValueError(f"No surface for {model_id} at stride {stride}")
            native_lods.append({"pitchMeters": stride * PITCH, "offset": len(geometry), "quads": len(quads) // 7})
            geometry.extend(quads)
        output["lods"] = native_lods + [native_lods[-1]] * (2 if tree else 1)
        models[model_id] = output
    return geometry, {
        "format": "lagoon-voxel-plant-quads-v1",
        "geometryBytes": len(geometry),
        "geometrySha256": sha256(geometry).hexdigest(),
        "pitchMeters": PITCH,
        "paletteRgb": colors,
        "models": models,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path, help="P01-P15 ZIP")
    parser.add_argument("extension", type=Path, help="P16-P45 combined ZIP, Teil 1 ZIP, or extracted catalog directory")
    parser.add_argument("--out", type=Path, default=Path(__file__).resolve().parents[1]
                        / "apps/weltraum-browser/src/engine-v2")
    arguments = parser.parse_args()
    ids = set(TREES + ACCENTS + (VINE,))
    sources = load_sources(arguments.base, BASE_MANIFEST, ids)
    sources.update(load_sources(arguments.extension, EXTENSION_MANIFEST, ids))
    geometry, manifest = compile_models(sources)
    (arguments.out / "lagoon-plant-models.bin").write_bytes(geometry)
    (arguments.out / "lagoon-plant-models.json").write_bytes((json.dumps(manifest, indent=2) + "\n").encode())
    print(f"{len(manifest['models'])} plant models, {len(geometry):,} bytes, SHA-256 {manifest['geometrySha256']}")


if __name__ == "__main__":
    main()
