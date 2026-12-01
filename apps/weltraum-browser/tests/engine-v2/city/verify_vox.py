"""Verify a rotated asymmetric instance under a translated parent."""
from pathlib import Path
import struct
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[3] / "src/engine-v2/city"))
from vox import read_vox, voxels


def ints(*values):
    return struct.pack("<"+"i"*len(values),*values)


def dictionary(entries):
    data = ints(len(entries))
    for pair in entries.items():
        for value in pair:
            data += ints(len(value)) + value.encode()
    return data


def chunk(name, content):
    return name.encode()+ints(len(content),0)+content


def transform(node, child, attrs):
    return chunk("nTRN",ints(node,0,child,-1,0,1)+dictionary(attrs))


model = chunk("SIZE",ints(4,2,2)) + chunk("XYZI",ints(2)+bytes([0,0,0,1, 3,1,1,2]))
scene = (transform(0,1,{"_t":"10 20 30"}) + chunk("nGRP",ints(1,0,1,2))
         + transform(2,3,{"_r":"17","_t":"2 3 4"}) + chunk("nSHP",ints(3,0,1,0,0)))
def file(data):
    return b"VOX "+ints(150)+b"MAIN"+ints(0,len(data))+data

assert list(voxels(read_vox(file(model)))) == [(0,0,0,1),(3,1,1,2)]
# The rotation maps (+X,+Y,+Z) to (+Y,-X,+Z) in world space.
assert list(voxels(read_vox(file(model+scene)))) == [(12,21,33,1),(11,24,34,2)]
print("PASS static single model, translated group and rotated reflected-axis instance")
