"""Rebuild HCIT-v1 from neutral geometry and opaquely numbered groups in the supplied archive."""
import argparse
import ast
from array import array
from collections import Counter
import hashlib
import io
import json
from pathlib import Path
import re
import struct
import sys
from zipfile import ZipFile

APP = Path(__file__).resolve().parents[3]
CITY = APP / "src/engine-v2/city"
sys.path.insert(0, str(CITY))
from vox import read_vox, voxels

HEADER = struct.Struct("<4s5H3hI")
RUN = struct.Struct("<5HB")
SCENE = "data/scene/S01_testblock/S01_testblock"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def npy(data, dtype, shape):
    if data[:8] != b"\x93NUMPY\x01\x00":
        raise ValueError("Expected NPY 1.0")
    offset = 10 + int.from_bytes(data[8:10], "little")
    header = ast.literal_eval(data[10:offset].decode("ascii").strip())
    if header != {"descr": dtype, "fortran_order": False, "shape": shape}:
        raise ValueError(f"Unexpected NPY layout: {header}")
    elements = shape[0] * shape[1] * shape[2]
    if len(data)-offset != elements * int(dtype[-1]):
        raise ValueError("Incorrect NPY payload size")
    return memoryview(data)[offset:]


def build(archive, asset=SCENE):
    prefix = "hestia_city/"
    sums = {}
    with ZipFile(archive) as source:
        for line in source.read(prefix+"SHA256SUMS.txt").decode().splitlines():
            digest, name = line.split(maxsplit=1)
            sums[name.strip()] = digest
        inputs = {}
        def verified(name):
            data = source.read(prefix+name)
            if sha(data) != sums[name]:
                raise ValueError(f"Supplier checksum mismatch: {name}")
            inputs[name] = sums[name]
            return data
        metadata = json.loads(verified(asset+".json"))
        placed = None
        if metadata["id"] == "P03_containerstapel":
            block = json.loads(verified(SCENE+".json"))
            placed, = (p for p in block["meta"]["placements"] if p["asset_id"] == metadata["id"])
            if placed["rotation_degrees_xyz"] != [0,0,0]:
                raise ValueError("Unsupported P03 instance rotation")
        scene = read_vox(verified(asset+".vox"))
        palette = json.loads(verified("data/materials.json"))["materials"]
        width, depth, height = metadata["size_cells_xyz"]
        if not (metadata["cell_m"] == .125 and metadata["axis_up"] == "Z"
                and metadata["array_order"] == "ZYX_X_FASTEST"
                and metadata["engine_xyz_from_asset_xyz"] == ["x","z","y"]):
            raise ValueError("Unsupported coordinate contract")
        if not all(0 < n <= 65535 for n in (width,depth,height)):
            raise ValueError("Dimensions cannot be represented in HCIT")
        with ZipFile(io.BytesIO(verified(asset+".npz"))) as companion:
            shape = (height,depth,width)
            material = npy(companion.read("materials.npy"), "|u1", shape)
            groups = array("H")
            groups.frombytes(npy(companion.read("groups.npy"), "<u2", shape))
            if sys.byteorder != "little":
                groups.byteswap()
    mapping = {int(k):v for k,v in metadata["palette_to_material"].items()}
    colors = {item["id"]:{"id":item["id"],"name":item["name"],"rgb":item["color"]} for item in palette}
    for index, value in mapping.items():
        if list(scene[2][4*(index-1):4*index]) != colors[value]["rgb"] + [255]:
            raise ValueError("VOX palette / source material color mismatch")
    grid = bytearray(width*depth*height)
    for x,z,y,index in voxels(scene):
        if not (0 <= x < width and 0 <= z < depth and 0 <= y < height):
            raise ValueError("Transformed cell outside declared bounds")
        address = (y*depth+z)*width+x
        if grid[address]:
            raise ValueError("Overlapping model cells")
        grid[address] = mapping[index]
    if grid != material:
        raise ValueError("Transformed model differs from companion geometry")

    encoded = bytearray(HEADER.size)
    group_counts = Counter()
    material_counts = Counter()
    for z in range(depth):
        for y in range(height):
            start = (y*depth+z)*width
            for occupied in re.finditer(rb"[^\x00]+",grid[start:start+width]):
                x, stop = occupied.span()
                while x < stop:
                    m, g = grid[start+x], groups[start+x]
                    end = x+1
                    while end < stop and grid[start+end] == m and groups[start+end] == g:
                        end += 1
                    if not g:
                        raise ValueError("Occupied cell without group")
                    encoded.extend(RUN.pack(y,z,x,end-x,g,m))
                    group_counts[g] += end-x
                    material_counts[m] += end-x
                    x = end
    expected_groups = {g["id"]:g["voxel_count"] for g in metadata["groups"] if g["voxel_count"]}
    if group_counts != expected_groups or groups.count(0)+sum(group_counts.values()) != len(grid):
        raise ValueError("Group occupancy differs from source metadata")
    runs = (len(encoded)-HEADER.size)//RUN.size
    HEADER.pack_into(encoded,0,b"HCIT",1,width,height,depth,8,0,0,0,runs)
    def y_up(values):
        return [values[0],values[2],values[1]]
    placements = [{"instance":p["instance_id"],"asset":p["asset_id"],
                   "originCells":y_up(p["origin_cells_xyz"])} for p in metadata.get("meta",{}).get("placements",[])]
    info = {"format":"HCIT-v1","sourceId":metadata["id"],"dimensionsXYZ":[width,height,depth],
            "originCellsXYZ":[0,0,0],"cellMeters":.125,"up":"Y","occupiedVoxels":sum(group_counts.values()),
            "runs":runs,"groupCount":len(group_counts),"materials":[colors[k] | {"voxels":v} for k,v in sorted(material_counts.items())],
            "placementAnchors":placements,"inputSha256":inputs,"gameDataSha256":sha(encoded)}
    if asset == SCENE:
        info["terrainGroupIds"] = sorted(g["id"] for g in metadata["groups"] if g["role"] == "terrain")
        info["attachedGroupIds"] = sorted(g["id"] for g in metadata["groups"] if not g["load_bearing"])
    if placed:
        info["cityPlacement"] = {"instance":placed["instance_id"],"originCells":y_up(placed["origin_cells_xyz"]),
            "occupiedBounds":[y_up(v) for v in placed["occupied_aabb_cells_xyz"]],
            "groupMap":placed["group_map"],"foundationGroup":placed["foundation_group_id"]}
    return encoded, info


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("archive",type=Path)
    cli.add_argument("--asset",default=SCENE)
    cli.add_argument("--output",type=Path,default=CITY/"city-block.bin")
    cli.add_argument("--check",action="store_true")
    args = cli.parse_args()
    data, info = build(args.archive, args.asset)
    manifest = (json.dumps(info,ensure_ascii=False,indent=2)+"\n").encode()
    if args.check:
        if args.output.read_bytes() != data or args.output.with_suffix(".json").read_bytes() != manifest:
            raise SystemExit("Generated game data or manifest differs")
    else:
        args.output.write_bytes(data)
        args.output.with_suffix(".json").write_bytes(manifest)
    print(info["sourceId"],info["dimensionsXYZ"],info["occupiedVoxels"],info["runs"],info["gameDataSha256"])
