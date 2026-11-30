import { cellMeters } from "./protocol.ts";

// All shape coordinates use the same integer lattice as the destructible core.
export const lagoonTileMeters = 8;
export const lagoonCoreCells = 512;
export const lagoonCoreMeters = lagoonCoreCells * cellMeters;
const coreCeiling = 128;
const cellsPerTile = lagoonTileMeters / cellMeters;
const keyStride = 4096;

export interface RockSpan {
  bottom: number;
  top: number;
}

interface RockColumn extends RockSpan {
  x: number;
  z: number;
}

type Height = (x: number, z: number) => number;
type Random = (x: number, z: number, salt: number) => number;

const directions = [[1, 0], [0, 1], [-1, 0], [0, -1]] as const;
const columnKey = (x: number, z: number) => x + z * keyStride;
const inCore = (x: number, z: number) => x >= 0 && x < lagoonCoreCells && z >= 0 && z < lagoonCoreCells;

function ledge(x: number, z: number, height: Height, random: Random): RockColumn[] {
  const reach = 6;
  const start = Math.floor(random(x, z, 6121) * directions.length);
  for (let direction = 0; direction < directions.length; direction++) {
    const [dx, dz] = directions[(start + direction) % directions.length];
    const rootX = x - dx * reach, rootZ = z - dz * reach;
    const high = height(rootX, rootZ);
    const low = height(x + dx * reach, z + dz * reach);
    if (high < 30 || high - low < 4) continue;

    const halfWidth = 6 + Math.floor(7 * random(x, z, 6127));
    const length = 10 + Math.floor(6 * random(x, z, 6131));
    const rise = 2 + Math.floor(4 * random(x, z, 6133));
    const columns: RockColumn[] = [];
    let hasUndercut = false;
    for (let forward = -3; forward <= length; forward++) {
      for (let side = -halfWidth; side <= halfWidth; side++) {
        // Straight fracture planes cut both ends of the otherwise flat slab.
        const bevel = Math.max(0, forward - length + 3, -forward);
        if (Math.abs(side) + bevel > halfWidth) continue;
        const px = rootX + dx * forward - dz * side;
        const pz = rootZ + dz * forward + dx * side;
        const bottom = high - 2 + Number(forward > length - 3);
        const top = high + rise - Number(Math.abs(side) + bevel >= halfWidth - 1);
        columns.push({ x: px, z: pz, bottom, top });
        hasUndercut ||= bottom - height(px, pz) >= 2;
      }
    }
    if (hasUndercut) return columns;
  }
  return [];
}

function boulder(x: number, z: number, height: Height, random: Random): RockColumn[] {
  const base = height(x, z);
  if (base < 29) return [];
  const rx = 3 + Math.floor(4 * random(x, z, 6221));
  const rz = 3 + Math.floor(5 * random(x, z, 6229));
  const rise = 4 + Math.floor(9 * random(x, z, 6233));
  if (directions.some(([dx, dz]) => Math.abs(base - height(x + dx * rx, z + dz * rz)) > 2)) return [];

  const columns: RockColumn[] = [];
  for (let v = -rz; v <= rz; v++) {
    for (let u = -rx; u <= rx; u++) {
      if (Math.abs(u) + Math.abs(v) > rx + rz - 2) continue;
      const bevel = Math.max(0, Math.abs(u) - rx + 2, Math.abs(v) - rz + 2);
      columns.push({ x: x + u, z: z + v, bottom: base - 2, top: base + rise - bevel });
    }
  }
  return columns;
}

function registerRock(shape: RockColumn[], height: Height, columns: Map<number, RockSpan[]>, tiles: Set<number>) {
  const candidates = new Map<number, RockColumn>();
  const attached: RockColumn[] = [];
  for (const column of shape) {
    const { x, z, bottom } = column;
    const key = columnKey(x, z);
    if (inCore(x, z)) column.top = Math.min(column.top, coreCeiling);
    if (bottom >= column.top) continue;
    if (bottom <= height(x, z)) attached.push(column);
    else candidates.set(key, column);
  }
  // A projection across the core seam may still overlap the other side in
  // world space. Each half must have support in its own terrain.
  for (let next = 0; next < attached.length; next++) {
    const { x, z, bottom, top } = attached[next];
    const clippedBottom = Math.max(height(x, z), bottom);
    if (clippedBottom < top) {
      const key = columnKey(x, z);
      const span = { bottom: clippedBottom * cellMeters, top: top * cellMeters };
      const column = columns.get(key);
      if (column) column.push(span);
      else {
        columns.set(key, [span]);
        tiles.add(columnKey(Math.floor(x / cellsPerTile), Math.floor(z / cellsPerTile)));
      }
    }
    for (const [dx, dz] of directions) {
      const key = columnKey(x + dx, z + dz);
      const neighbour = candidates.get(key);
      if (!neighbour || inCore(x, z) !== inCore(neighbour.x, neighbour.z)
        || neighbour.top <= bottom || top <= neighbour.bottom) continue;
      candidates.delete(key);
      attached.push(neighbour);
    }
  }
}

export function buildLagoonRocks(baseHeight: Height, random: Random) {
  const height = (x: number, z: number) => baseHeight((x + .5) * cellMeters, (z + .5) * cellMeters) / cellMeters;
  const spans = new Map<number, RockSpan[]>();
  const tiles = new Set<number>();
  // Sparse patches around the lagoon, including across the near/far seam.
  const spacing = 28;
  for (let row = -5; row < 25; row++) {
    for (let column = -6; column < 25; column++) {
      const x = column * spacing + Math.floor(spacing * random(column, row, 6007));
      const z = row * spacing + Math.floor(spacing * random(column, row, 6011));
      const choice = random(column, row, 6029);
      if (choice < .60) registerRock(ledge(x, z, height, random), height, spans, tiles);
      else if (choice > .85) registerRock(boulder(x, z, height, random), height, spans, tiles);
    }
  }
  for (const column of spans.values()) {
    column.sort((a, b) => a.bottom - b.bottom);
    let end = 0;
    for (const span of column) {
      const previous = column[end - 1];
      if (previous && span.bottom <= previous.top) previous.top = Math.max(previous.top, span.top);
      else column[end++] = span;
    }
    column.length = end;
  }
  return {
    column(x: number, z: number) {
      const cx = Math.floor(x / cellMeters), cz = Math.floor(z / cellMeters);
      if (cx < -keyStride / 2 || cx >= keyStride / 2) return undefined;
      return spans.get(columnKey(cx, cz));
    },
    tile(x: number, z: number) {
      return tiles.has(columnKey(Math.floor(x / lagoonTileMeters), Math.floor(z / lagoonTileMeters)));
    },
  };
}
