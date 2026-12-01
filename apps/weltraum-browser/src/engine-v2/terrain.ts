import { Box3, Vector3 } from "three";
import { blockBytes, blockSize, cellMeters, type Cell, type Changes } from "./protocol";

const blockKey = (x: number, y: number, z: number) => `${x},${y},${z}`;
const neighbors: Cell[] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

export interface TerrainBlock {
  key: string;
  coordinates: Cell;
  bits?: Uint8Array;
}

const filled = (bits: Uint8Array, x: number, y: number, z: number) => {
  const index = x + 16 * (y + 16 * z);
  return (bits[index >> 3] & (1 << (index & 7))) !== 0;
};

export class TerrainProjection {
  private readonly blocks = new Map<string, TerrainBlock>();
  private readonly changed = new Map<string, TerrainBlock>();
  /** Per-block material IDs (one ID for a uniform block, else 4096 IDs), kept only when materials are tracked. */
  private readonly materials = new Map<string, number | Uint8Array>();

  /** With `trackMaterials` the faces carry their material ID so the shader can colour them. */
  constructor(private readonly trackMaterials = false) {}

  apply({ blockKeys, blockBits, materialBlockKeys, materialBlockOffsets, materialBlockValues }: Changes) {
    if (this.trackMaterials && materialBlockKeys && materialBlockOffsets && materialBlockValues) {
      for (let index = 0; index < materialBlockKeys.length / 3; index++) {
        const key = blockKey(materialBlockKeys[3 * index], materialBlockKeys[3 * index + 1], materialBlockKeys[3 * index + 2]);
        const [start, end] = [materialBlockOffsets[index], materialBlockOffsets[index + 1]];
        this.materials.set(key, end - start === 1 ? materialBlockValues[start] : materialBlockValues.slice(start, end));
        const block = this.blocks.get(key);
        if (block) this.changed.set(key, block);
      }
    }
    for (let index = 0; index < blockKeys.length; index += 3) {
      const coordinates: Cell = [blockKeys[index], blockKeys[index + 1], blockKeys[index + 2]];
      const key = blockKey(...coordinates);
      const offset = index / 3 * blockBytes;
      const bits = blockBits.subarray(offset, offset + blockBytes);
      const block = { key, coordinates, bits: bits.some(Boolean) ? bits : undefined };
      if (block.bits) this.blocks.set(key, block);
      else {
        this.blocks.delete(key);
        this.materials.delete(key);
      }
      this.changed.set(key, block);
    }
  }

  occupied(x: number, y: number, z: number) {
    const block = this.blocks.get(blockKey(x >> 4, y >> 4, z >> 4));
    return block?.bits !== undefined && filled(block.bits, x & 15, y & 15, z & 15);
  }

  drain() {
    const changed = [...this.changed.values()];
    const remesh = new Map(this.changed);
    for (const { coordinates: [x, y, z] } of changed) {
      for (const [dx, dy, dz] of neighbors) {
        const neighbor = this.blocks.get(blockKey(x + dx, y + dy, z + dz));
        if (neighbor) remesh.set(neighbor.key, neighbor);
      }
    }
    this.changed.clear();
    return { changed, remesh: remesh.values() };
  }

  invalidate() {
    for (const [key, block] of this.blocks) this.changed.set(key, block);
  }

  mesh(block: TerrainBlock) {
    if (!block.bits) return new Float32Array();
    const { bits, coordinates: [bx, by, bz] } = block;
    const origin: Cell = [bx * blockSize, by * blockSize, bz * blockSize];
    const stored = this.trackMaterials ? this.materials.get(block.key) : undefined;
    return meshVolume([blockSize, blockSize, blockSize], origin, (x, y, z) => {
      if (x >= 0 && x < 16 && y >= 0 && y < 16 && z >= 0 && z < 16) return filled(bits, x, y, z);
      return this.occupied(x + origin[0], y + origin[1], z + origin[2]);
    }, this.trackMaterials ? (x, y, z) => typeof stored === "number" ? stored : stored?.[x + 16 * (y + 16 * z)] ?? 0 : undefined);
  }

  pick(origin: Vector3, direction: Vector3): Cell | undefined {
    const position = origin.toArray().map(value => value / cellMeters);
    const ray = direction.toArray();
    const cell = position.map(Math.floor) as Cell;
    const sign = ray.map(Math.sign);
    const delta = ray.map(value => Math.abs(1 / value));
    const crossing = ray.map((value, axis) => value === 0 ? Infinity :
      (cell[axis] + Number(value > 0) - position[axis]) / value);
    let distance = 0;
    while (distance * cellMeters <= 160) {
      if (this.occupied(...cell)) return cell;
      const axis = crossing[0] <= crossing[1] && crossing[0] <= crossing[2] ? 0 : crossing[1] <= crossing[2] ? 1 : 2;
      distance = crossing[axis];
      cell[axis] += sign[axis];
      crossing[axis] += delta[axis];
    }
  }
}

export function bodyMesh(cells: Int32Array, materials?: Uint8Array) {
  const minimum: Cell = [Infinity, Infinity, Infinity];
  const maximum: Cell = [-Infinity, -Infinity, -Infinity];
  for (let index = 0; index < cells.length; index++) {
    const axis = index % 3;
    minimum[axis] = Math.min(minimum[axis], cells[index]);
    maximum[axis] = Math.max(maximum[axis], cells[index]);
  }
  const size = maximum.map((value, axis) => value - minimum[axis] + 1) as Cell;
  const bits = new Uint32Array(Math.ceil(size[0] * size[1] * size[2] / 32));
  for (let index = 0; index < cells.length; index += 3) {
    const x = cells[index] - minimum[0], y = cells[index + 1] - minimum[1], z = cells[index + 2] - minimum[2];
    const bit = x + size[0] * (y + size[1] * z);
    bits[bit >> 5] |= 1 << (bit & 31);
  }
  let cellMaterial: Uint8Array | undefined;
  if (materials) {
    cellMaterial = new Uint8Array(size[0] * size[1] * size[2]);
    for (let index = 0; index < cells.length; index += 3) {
      cellMaterial[cells[index] - minimum[0] + size[0] * (cells[index + 1] - minimum[1] + size[1] * (cells[index + 2] - minimum[2]))] =
        materials[index / 3];
    }
  }
  const faces = meshVolume(size, minimum, (x, y, z) => {
    if (x < 0 || x >= size[0] || y < 0 || y >= size[1] || z < 0 || z >= size[2]) return false;
    const bit = x + size[0] * (y + size[1] * z);
    return (bits[bit >> 5] & (1 << (bit & 31))) !== 0;
  }, cellMaterial && ((x, y, z) => cellMaterial![x + size[0] * (y + size[1] * z)]));
  const bounds = new Box3(new Vector3(...minimum).multiplyScalar(cellMeters),
    new Vector3(...maximum).addScalar(1).multiplyScalar(cellMeters));
  return { faces, bounds, bits, size };
}

// Each visible rectangle becomes an instance. The shader expands it to two triangles.
// With `material`, rectangles merge only within one material and the ID goes into the face word above bit 3.
function meshVolume(size: Cell, origin: Cell, occupied: (x: number, y: number, z: number) => boolean,
  material?: (x: number, y: number, z: number) => number) {
  const faces: number[] = [];
  const cell: Cell = [0, 0, 0];
  for (let axis = 0; axis < 3; axis++) {
    const u = (axis + 1) % 3, v = (axis + 2) % 3;
    const width = size[u], height = size[v];
    const mask = new Int8Array(width * height);
    const ids = material ? new Uint8Array(width * height) : undefined;
    for (let slice = 0; slice < size[axis]; slice++) {
      for (let row = 0; row < height; row++) {
        for (let column = 0; column < width; column++) {
          cell[axis] = slice;
          cell[u] = column;
          cell[v] = row;
          if (!occupied(...cell)) continue;
          if (ids) ids[row * width + column] = material!(...cell);
          ++cell[axis];
          const positive = !occupied(...cell);
          cell[axis] -= 2;
          if (!occupied(...cell)) mask[row * width + column] |= 1;
          if (positive) mask[row * width + column] |= 2;
        }
      }
      for (let side = 0; side < 2; side++) {
        const flag = 1 << side;
        for (let row = 0; row < height; row++) {
          for (let column = 0; column < width; column++) {
            if (!(mask[row * width + column] & flag)) continue;
            const id = ids?.[row * width + column] ?? 0;
            let span = 1;
            while (column + span < width && (mask[row * width + column + span] & flag) &&
              (!ids || ids[row * width + column + span] === id)) span++;
            let rows = 1;
            extend: while (row + rows < height) {
              for (let x = 0; x < span; x++) {
                if (!(mask[(row + rows) * width + column + x] & flag) ||
                  (ids && ids[(row + rows) * width + column + x] !== id)) break extend;
              }
              rows++;
            }
            for (let y = 0; y < rows; y++) {
              for (let x = 0; x < span; x++) mask[(row + y) * width + column + x] &= ~flag;
            }
            cell[axis] = slice + side;
            cell[u] = column;
            cell[v] = row;
            faces.push((cell[0] + origin[0]) * cellMeters, (cell[1] + origin[1]) * cellMeters,
              (cell[2] + origin[2]) * cellMeters, axis * 2 + side + 8 * id, span * cellMeters, rows * cellMeters);
          }
        }
      }
    }
  }
  return new Float32Array(faces);
}
