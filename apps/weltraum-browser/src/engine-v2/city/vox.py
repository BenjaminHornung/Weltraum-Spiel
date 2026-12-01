"""Static MagicaVoxel 150 scene reader. Voxel coordinates refer to cell minima."""
import struct


class Cursor:
    def __init__(self, data):
        self.data = memoryview(data)
        self.at = 0

    def take(self, n):
        if n < 0 or self.at + n > len(self.data):
            raise ValueError("Invalid VOX chunk length")
        self.at += n
        return self.data[self.at - n:self.at]

    def integer(self):
        return struct.unpack("<i", self.take(4))[0]

    def string(self):
        return bytes(self.take(self.integer())).decode("utf-8")

    def dictionary(self):
        count = self.integer()
        if count < 0:
            raise ValueError("Invalid VOX dictionary")
        return {self.string(): self.string() for _ in range(count)}


def rotation(code):
    a, b = code & 3, (code >> 2) & 3
    if not 0 <= code <= 127 or a > 2 or b > 2 or a == b:
        raise ValueError("Invalid VOX rotation")
    return tuple((axis, -1 if code & (16 << n) else 1)
                 for n, axis in enumerate((a, b, 3-a-b)))


def read_vox(data):
    src = Cursor(data)
    if bytes(src.take(4)) != b"VOX " or src.integer() != 150 or bytes(src.take(4)) != b"MAIN":
        raise ValueError("Expected VOX 150 MAIN")
    if src.integer() != 0 or src.integer() != len(data)-20:
        raise ValueError("Incorrect MAIN size")
    models, nodes, children = [], {}, set()
    model_size = palette = pack = None
    while src.at < len(data):
        tag = bytes(src.take(4))
        length, nested = src.integer(), src.integer()
        chunk = Cursor(src.take(length))
        if nested:
            raise ValueError("Unsupported nested extension chunk")
        if tag == b"SIZE":
            model_size = struct.unpack("<3i", chunk.take(12))
            if any(not 1 <= size <= 256 for size in model_size):
                raise ValueError("Invalid model dimensions")
        elif tag == b"XYZI":
            if model_size is None:
                raise ValueError("Missing model SIZE")
            models.append((model_size, chunk.take(4 * chunk.integer())))
            model_size = None
        elif tag == b"PACK":
            pack = chunk.integer()
        elif tag == b"RGBA":
            palette = bytes(chunk.take(1024))
        elif tag in (b"nTRN", b"nGRP", b"nSHP"):
            node = chunk.integer()
            chunk.dictionary()
            if node in nodes:
                raise ValueError("Duplicate scene node")
            if tag == b"nTRN":
                child = chunk.integer()
                chunk.take(8)  # reserved and layer
                if chunk.integer() != 1:
                    raise ValueError("Animated VOX transforms are unsupported")
                frame = chunk.dictionary()
                offset = tuple(map(int, frame.get("_t", "0 0 0").split()))
                if len(offset) != 3:
                    raise ValueError("Invalid transform translation")
                nodes[node] = (tag, child, rotation(int(frame.get("_r", "4"))), offset)
                children.add(child)
            elif tag == b"nGRP":
                count = chunk.integer()
                if count < 0:
                    raise ValueError("Invalid child count")
                entries = [chunk.integer() for _ in range(count)]
                nodes[node] = (tag, entries)
                children.update(entries)
            else:
                if chunk.integer() != 1:
                    raise ValueError("Animated VOX shapes are unsupported")
                nodes[node] = (tag, chunk.integer())
                chunk.dictionary()
        else:
            continue
        if chunk.at != len(chunk.data):
            raise ValueError(f"Trailing data in {tag!r}")
    if not models or model_size is not None or (pack is not None and pack != len(models)):
        raise ValueError("Incomplete VOX model set")
    identity = rotation(4)
    instances = []

    def visit(node, axes, offset, active):
        if node in active or node not in nodes:
            raise ValueError("Invalid VOX scene graph")
        active = active | {node}
        tag, *entry = nodes[node]
        if tag == b"nTRN":
            child, local, pos = entry
            visit(child, tuple((local[a][0], sign*local[a][1]) for a,sign in axes),
                  tuple(offset[i]+sign*pos[a] for i,(a,sign) in enumerate(axes)), active)
        elif tag == b"nGRP":
            for child in entry[0]:
                visit(child, axes, offset, active)
        else:
            model = entry[0]
            if not 0 <= model < len(models):
                raise ValueError("Missing VOX model")
            instances.append((model, axes, offset))

    if nodes:
        roots = nodes.keys() - children
        if not roots:
            raise ValueError("Missing scene root")
        for root in sorted(roots):
            visit(root, identity, (0,0,0), set())
    elif len(models) == 1:
        instances.append((0,identity,tuple(s//2 for s in models[0][0])))
    else:
        raise ValueError("Multiple models without a placement graph")
    return models, instances, palette


def voxels(scene):
    models, instances, _ = scene
    for model, axes, offset in instances:
        size, rows = models[model]
        # A reflected unit cell occupies [-x-1, -x); the pivot is the model centre.
        shifts = tuple(offset[i]-s*(size[a]//2)-(s<0) for i,(a,s) in enumerate(axes))
        (a,sa),(b,sb),(c,sc) = axes
        for row in struct.iter_unpack("4B", rows):
            if row[3] == 0 or any(row[i]>=size[i] for i in range(3)):
                raise ValueError("Invalid VOX model cell")
            yield (shifts[0]+sa*row[a], shifts[1]+sb*row[b], shifts[2]+sc*row[c], row[3])
