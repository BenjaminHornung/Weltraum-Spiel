import catalog from "../city/city-block.json" with { type: "json" };
import type { TerrainBlock } from "../terrain.ts";
import { blockSize, blockBytes, cellMeters, type Cell } from "../protocol.ts";

type Position = readonly [number, number, number];
interface RowRun { x: number; end: number; material: number; group: number }
export interface CitySurfaceBatch {
  materialId: number;
  rgb: readonly number[];
  /** meshVertex instances: origin in metres, face, width in metres, height in metres. */
  faces: Float32Array<ArrayBuffer>;
  groupIds: Uint16Array<ArrayBuffer>;
}
export interface CityMesh {
  lightBlocks: TerrainBlock[];
  originMeters: Position;
  dimensionsCells: Position;
  cellMeters: number;
  batches: CitySurfaceBatch[];
}

export async function fetchCityBlockBytes(): Promise<ArrayBuffer> {
  const response = await fetch(new URL("../city/city-block.bin", import.meta.url));
  if (!response.ok) throw new Error(`Stadtblock: HTTP ${response.status}`);
  return response.arrayBuffer();
}

export function buildCityMesh(bytes: ArrayBuffer, positionMeters: Position = [0, 0, 0], buildLightBlocks = false, excludedGroups?: ReadonlySet<number>): CityMesh {
  const data = new DataView(bytes);
  if (bytes.byteLength < 24 || data.getUint32(0) !== 0x48434954 || data.getUint16(4, true) !== 1) {
    throw new Error("Expected HCIT-v1");
  }
  const size: Position = [data.getUint16(6, true), data.getUint16(8, true), data.getUint16(10, true)];
  const [width, height, depth] = size;
  const cellsPerMeter = data.getUint16(12, true);
  const count = data.getUint32(20, true);
  if (!width || !height || !depth || height * depth > 512 * 128 || cellsPerMeter !== 8 ||
      bytes.byteLength !== 24 + count * 11 || !positionMeters.every(Number.isFinite)) {
    throw new Error("Invalid HCIT dimensions, placement or payload");
  }
  const pitch = 1 / cellsPerMeter;
  const origin = positionMeters.map((coord, axis) => coord + pitch * data.getInt16(14 + axis * 2, true)) as Cell;
  const gridOrigin = origin.map(coord => coord / pitch);
  if (buildLightBlocks && !gridOrigin.every(Number.isInteger)) throw new Error("City light volume must align with voxel grid");
  const lightBlocks = new Map<string,TerrainBlock>();
  const runs: RowRun[] = [];
  const rowStarts = new Uint32Array(height * depth + 1);
  let previousRow = -1;
  let previousEnd = 0;
  for (let offset = 24; offset < bytes.byteLength; offset += 11) {
    const y = data.getUint16(offset, true), z = data.getUint16(offset + 2, true);
    const x = data.getUint16(offset + 4, true), end = x + data.getUint16(offset + 6, true);
    const group = data.getUint16(offset + 8, true), material = data.getUint8(offset + 10);
    const row = z * height + y;
    if (y >= height || z >= depth || x === end || end > width || row < previousRow ||
        (row === previousRow && x < previousEnd) || !group || !catalog.materials.some(({ id }) => id === material)) {
      throw new Error(`Invalid HCIT run at byte ${offset}`);
    }
    previousRow = row;
    previousEnd = end;
    if (excludedGroups?.has(group)) continue;
    rowStarts[row + 1]++;
    runs.push({ x, end, material, group });
    if (buildLightBlocks) {
      const cy = y + gridOrigin[1], cz = z + gridOrigin[2], by = cy >> 4, bz = cz >> 4;
      const rowBit = blockSize * ((cy & 15) + blockSize * (cz & 15));
      const stop = end + gridOrigin[0];
      for (let cx = x + gridOrigin[0]; cx < stop;) {
        const bx = cx >> 4, key = [bx,by,bz].join(",");
        let block = lightBlocks.get(key);
        if (!block) {
          block = { key, coordinates:[bx,by,bz], bits:new Uint8Array(blockBytes) };
          lightBlocks.set(key, block);
        }
        const next = Math.min(stop, (bx + 1) * blockSize);
        for (; cx < next; cx++) {
          const bit = rowBit + (cx & 15);
          block.bits![bit >> 3] |= 1 << (bit & 7);
        }
      }
    }
  }
  return meshRows(size, origin, runs, rowStarts, [...lightBlocks.values()]);
}

export interface CityTerrainSnapshot {
  blockKeys: Int32Array;
  blockBits: Uint8Array;
  materialBlockKeys: Int32Array;
  materialBlockOffsets: Uint32Array;
  materialBlockValues: Uint8Array;
}

export function projectCityTerrain(snapshot: CityTerrainSnapshot, palette: Uint8Array) {
  const { blockKeys, blockBits, materialBlockKeys, materialBlockOffsets, materialBlockValues } = snapshot;
  const count = blockKeys.length / 3;
  if (!Number.isInteger(count) || count === 0 || blockBits.length !== count * blockBytes ||
      materialBlockKeys.length !== blockKeys.length || materialBlockOffsets.length !== count + 1 ||
      materialBlockOffsets[0] !== 0 || materialBlockOffsets[count] !== materialBlockValues.length) {
    throw new Error("Unvollständiger Stadt-Snapshot.");
  }
  const lightBlocks = new Map<string, TerrainBlock>();
  const min: Cell = [Infinity, Infinity, Infinity], max: Cell = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < count; i++) {
    const coordinates = blockKeys.slice(i * 3, i * 3 + 3);
    const [x,y,z] = coordinates;
    const key = coordinates.join(",");
    if (lightBlocks.has(key)) throw new Error("Doppelter Belegungsblock im Stadt-Snapshot.");
    lightBlocks.set(key, { key, coordinates:[x,y,z], bits:blockBits.subarray(i * blockBytes, (i + 1) * blockBytes) });
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis], coordinates[axis] * blockSize);
      max[axis] = Math.max(max[axis], (coordinates[axis] + 1) * blockSize);
    }
  }
  const size: Cell = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
  const [,height,depth] = size;
  const rows: RowRun[][] = Array.from({ length:height * depth }, () => []);
  const seenMaterials = new Set<string>();
  const cellsInBlock = blockSize ** 3;
  let occupiedCells = 0;
  for (let i = 0; i < count; i++) {
    const coordinates = materialBlockKeys.subarray(i * 3, i * 3 + 3);
    const key = coordinates.join(",");
    const bits = lightBlocks.get(key)?.bits;
    const start = materialBlockOffsets[i], length = materialBlockOffsets[i + 1] - start;
    if (!bits || seenMaterials.has(key) || (length !== 1 && length !== cellsInBlock)) {
      throw new Error("Ungültiger Materialblock im Stadt-Snapshot.");
    }
    seenMaterials.add(key);
    const [bx,by,bz] = coordinates.map((value, axis) => value * blockSize - min[axis]);
    for (let z = 0; z < blockSize; z++) for (let y = 0; y < blockSize; y++) {
      const row = rows[(z + bz) * height + y + by];
      let run: RowRun | undefined;
      for (let x = 0; x < blockSize; x++) {
        const index = x + blockSize * (y + blockSize * z);
        const id = materialBlockValues[start + (length === 1 ? 0 : index)];
        const material = palette[id];
        const occupied = Boolean(bits[index >> 3] & (1 << (index & 7)));
        if (occupied !== (id !== 0) || (occupied && !material)) throw new Error("Belegung und Palette des Stadt-Snapshots stimmen nicht überein.");
        if (!occupied) { run = undefined; continue; }
        occupiedCells++;
        if (run?.material === material) run.end++;
        else {
          run = { x:bx + x, end:bx + x + 1, material, group:0 };
          row.push(run);
        }
      }
    }
  }
  if (!occupiedCells) throw new Error("Leerer Stadt-Snapshot.");
  const runs: RowRun[] = [];
  const rowStarts = new Uint32Array(rows.length + 1);
  for (let i = 0; i < rows.length; i++) {
    rows[i].sort((a,b) => a.x - b.x);
    const first = runs.length;
    for (const run of rows[i]) {
      const previous = runs.length > first ? runs[runs.length - 1] : undefined;
      if (previous?.end === run.x && previous.material === run.material) previous.end = run.end;
      else runs.push(run);
    }
    rowStarts[i + 1] = runs.length - first;
  }
  const origin: Cell = [min[0] * cellMeters, min[1] * cellMeters, min[2] * cellMeters];
  return { mesh:meshRows(size, origin, runs, rowStarts, [...lightBlocks.values()]), occupiedCells };
}

function meshRows(size: Position, origin: Position, runs: RowRun[], rowStarts: Uint32Array, lightBlocks: TerrainBlock[]): CityMesh {
  const [,height,depth] = size;
  const pitch = cellMeters;
  const materials = new Map(catalog.materials.map(({ id, rgb }) => [id, { rgb, faces: [] as number[], groups: [] as number[] }]));
  for (let row = 1; row < rowStarts.length; row++) rowStarts[row] += rowStarts[row - 1];
  function face(run: RowRun, x: number, y: number, z: number, side: number, u: number, v: number) {
    const batch = materials.get(run.material)!;
    batch.faces.push(origin[0] + x * pitch, origin[1] + y * pitch, origin[2] + z * pitch, side, u * pitch, v * pitch);
    batch.groups.push(run.group);
  }
  for (let z = 0; z < depth; z++) for (let y = 0; y < height; y++) {
    const row = z * height + y, first = rowStarts[row], last = rowStarts[row + 1];
    if (first === last) continue;
    for (let i = first; i < last; i++) {
      const run = runs[i];
      if (i === first || runs[i - 1].end < run.x) face(run, run.x, y, z, 0, 1, 1);
      if (i + 1 === last || run.end < runs[i + 1].x) face(run, run.end, y, z, 1, 1, 1);
    }
    for (const side of [2, 3, 4, 5]) {
      const alongY = side < 4, shift = side % 2, delta = shift ? 1 : -1;
      const ny = y + (alongY ? delta : 0), nz = z + (alongY ? 0 : delta);
      const inside = ny >= 0 && ny < height && nz >= 0 && nz < depth;
      const neighborRow = nz * height + ny;
      let neighbor = inside ? rowStarts[neighborRow] : 0;
      const neighborLast = inside ? rowStarts[neighborRow + 1] : 0;
      for (let i = first; i < last; i++) {
        const run = runs[i];
        let x = run.x;
        // Emit only the portions of this X interval not covered by the adjacent row.
        while (x < run.end) {
          while (neighbor < neighborLast && runs[neighbor].end <= x) neighbor++;
          const end = neighbor < neighborLast ? Math.min(run.end, runs[neighbor].x) : run.end;
          if (end > x) {
            if (alongY) face(run, x, y + shift, z, side, 1, end - x);
            else face(run, x, y, z + shift, side, end - x, 1);
          }
          x = end >= run.end ? run.end : runs[neighbor].end;
        }
      }
    }
  }
  return { originMeters:origin, dimensionsCells: size, cellMeters: pitch, lightBlocks, batches: [...materials].filter(([, m]) => m.groups.length)
    .map(([materialId, m]) => ({ materialId, rgb: m.rgb, faces: Float32Array.from(m.faces), groupIds: Uint16Array.from(m.groups) })) };
}
