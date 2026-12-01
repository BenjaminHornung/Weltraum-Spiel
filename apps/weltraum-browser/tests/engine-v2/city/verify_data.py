"""Independently unpack every HCIT row into the supplier's dense array order."""
from array import array
import io
import json
from pathlib import Path
import struct
import sys
from zipfile import ZipFile

root = Path(__file__).resolve().parents[3] / "src/engine-v2/city"
raw = (root / "city-block.bin").read_bytes()
magic, version, w, h, d, pitch, ox, oy, oz, count = struct.unpack_from("<4s5H3hI", raw)
assert (magic, version, w, h, d, pitch, ox, oy, oz) == (b"HCIT", 1, 512, 128, 512, 8, 0, 0, 0)
assert len(raw) == 24 + count*11
materials, groups = bytearray(w*h*d), array("H", [0]) * (w*h*d)
for y,z,x,n,g,m in struct.iter_unpack("<5HB", memoryview(raw)[24:]):
    begin = x + w*(z+d*y)
    assert 0 < n <= w-x and y<h and z<d and not any(materials[begin:begin+n])
    materials[begin:begin+n] = bytes([m])*n
    groups[begin:begin+n] = array("H", [g])*n
if sys.byteorder != "little":
    groups.byteswap()
prefix = "hestia_city/data/scene/S01_testblock/S01_testblock"
with ZipFile(sys.argv[1]) as source, ZipFile(io.BytesIO(source.read(prefix+".npz"))) as companion:
    for name, actual in (("materials", materials), ("groups", memoryview(groups).cast("B"))):
        npy = companion.read(name+".npy")
        offset = 10 + int.from_bytes(npy[8:10], "little")
        assert actual == memoryview(npy)[offset:], name
    meta = json.loads(source.read(prefix+".json"))
    catalog = json.loads((root / "city-block.json").read_bytes())
    terrain = catalog["terrainGroupIds"]
    assert terrain == [1] and len(terrain) == len(set(terrain))
    assert all((g["id"] in terrain) == (g["role"] == "terrain") for g in meta["groups"])
    attached = set(catalog["attachedGroupIds"])
    assert len(attached) == 37 and attached.isdisjoint(terrain)
    assert all((g["id"] in attached) == (not g["load_bearing"]) for g in meta["groups"])
    assert len(catalog["placementAnchors"]) == len(meta["meta"]["placements"])
    for anchor, original in zip(catalog["placementAnchors"], meta["meta"]["placements"]):
        x,z,y = original["origin_m_xyz"]
        assert [x,y,z] == [p/pitch for p in anchor["originCells"]]
placement, = (p for p in meta["meta"]["placements"] if p["instance_id"]=="TB_P03")
dynamic = set(placement["group_map"].values())
foundation = placement["foundation_group_id"]
(left,front),(right,back) = placement["plot_cells_xy"]
heights = {}
for z in range(front,back):
    for x in range(left,right):
        column = x+w*z
        top = next(y for y in reversed(range(h)) if materials[column+w*d*y] and groups[column+w*d*y] not in dynamic)
        floor = groups[column+w*d*top]
        assert (top+1,floor) in ((10,1),(12,foundation))
        heights[top+1] = heights.get(top+1,0)+1
assert heights == {10:10304,12:3840}
print(f"PASS {w*h*d} material bytes and group IDs, {len(catalog['placementAnchors'])} placement anchors; TB_P03 plot floor columns by top cell: {heights}")
