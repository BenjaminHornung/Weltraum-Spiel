import { lagoonProfile, type StratifiedTerrainProfile } from "./terrains/terrainProfile.ts";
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

type RockSettings = StratifiedTerrainProfile["rocks"];
type Height = (x: number, z: number) => number;
type Random = (x: number, z: number, salt: number) => number;

const directions = [[1, 0], [0, 1], [-1, 0], [0, -1]] as const;
const columnKey = (x: number, z: number) => x + z * keyStride;
const inCore = (x: number, z: number) => x >= 0 && x < lagoonCoreCells && z >= 0 && z < lagoonCoreCells;

function ledge(x: number, z: number, height: Height, random: Random, settings: RockSettings): RockColumn[] {
  const { ledge } = settings;
  const reach = ledge.reach;
  const start = Math.floor(random(x, z, 6121) * directions.length);
  for (let direction = 0; direction < directions.length; direction++) {
    const [dx, dz] = directions[(start + direction) % directions.length];
    const rootX = x - dx * reach, rootZ = z - dz * reach;
    const high = height(rootX, rootZ);
    const low = height(x + dx * reach, z + dz * reach);
    if (high < settings.ledgeMinHeight || high - low < ledge.minDrop) continue;

    const halfWidth = ledge.widthBase + Math.floor(ledge.widthRange * random(x, z, 6127));
    const length = ledge.lengthBase + Math.floor(ledge.lengthRange * random(x, z, 6131));
    const rise = ledge.riseBase + Math.floor(ledge.riseRange * random(x, z, 6133));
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

function boulder(x: number, z: number, height: Height, random: Random, settings: RockSettings): RockColumn[] {
  const { boulder } = settings;
  const base = height(x, z);
  if (base < settings.boulderMinHeight) return [];
  const rx = boulder.rxBase + Math.floor(boulder.rxRange * random(x, z, 6221));
  const rz = boulder.rzBase + Math.floor(boulder.rzRange * random(x, z, 6229));
  const rise = boulder.riseBase + Math.floor(boulder.riseRange * random(x, z, 6233));
  if (directions.some(([dx, dz]) => Math.abs(base - height(x + dx * rx, z + dz * rz)) > boulder.maxSlope)) return [];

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

// Keep each new ledge solid down to the old ground and every new recess open to the sky.
function wallStones(height: Height, random: Random, columns: Map<number, RockSpan[]>, tiles: Set<number>, settings: RockSettings) {
  const { wall } = settings;
  const bases = new Map<number, number>();
  const facets: { x: number; z: number; high: number; sampleKey: number; sample: number; minimum: number; maximum: number }[] = [];
  const facetCenter = (coordinate: number, salt: number) => {
    const pair = Math.floor(coordinate / 6), position = coordinate - pair * 6;
    const split = 2 + Math.floor(random(pair, 0, salt) * 3);
    return pair * 6 + (position < split ? Math.floor(split / 2) : Math.floor((split + 6) / 2));
  };
  // Process eight-metre strips to bound the height cache around the playable lagoon.
  for (let minZ = settings.wallMinZ; minZ < settings.wallMaxZ; minZ += cellsPerTile) {
    const minX = settings.wallMinX, maxX = settings.wallMaxX, maxZ = Math.min(minZ + cellsPerTile, settings.wallMaxZ);
    const stride = maxX - minX + 10;
    const heights = new Uint16Array(stride * (maxZ - minZ + 10));
    const at = (x: number, z: number) => x - minX + 5 + stride * (z - minZ + 5);
    for (let z = minZ - 5; z < maxZ + 5; z++) {
      for (let x = minX - 5; x < maxX + 5; x++) heights[at(x, z)] = height(x, z);
    }
    for (let z = minZ; z < maxZ; z++) {
      const sampleZ = facetCenter(z, 7451);
      for (let x = minX; x < maxX; x++) {
        const i = at(x, z), high = heights[i];
        // A facet shares one outline sample. Admit only changes within two
        // horizontal cells of an existing steep dry edge of the same terrace.
        const sampleX = facetCenter(x, 7457), sample = heights[at(sampleX, sampleZ)];
        let minimum = high, maximum = high;
        for (const [dx, dz] of directions) {
          const step = dx + dz * stride;
          minimum = Math.min(minimum, heights[i + step], heights[i + 2 * step]);
          maximum = Math.max(maximum, heights[i + step], heights[i + 2 * step]);
        }
        if (minimum >= settings.wallLow && maximum >= settings.wallHigh && maximum - minimum >= 6
          && inCore(x, z) === inCore(sampleX, sampleZ) && !columns.has(columnKey(x, z))) {
          facets.push({ x, z, high, sampleKey: columnKey(sampleX, sampleZ), sample, minimum, maximum });
        }
        if (high < settings.wallHigh) continue;
        for (const [dx, dz] of directions) {
          const low = heights[i + dx + dz * stride];
          if (high - low < 2) continue;
          const normalX = heights[i + 3] - heights[i - 3];
          const normalZ = heights[i + 3 * stride] - heights[i - 3 * stride];
          if (low < settings.wallLow) continue;
          const wallX = Math.abs(normalX) >= Math.abs(normalZ);
          const along = wallX ? z : x, across = wallX ? x : z;
          const band = Math.floor(high / 6) + Math.floor(across / 14) * 31;
          const shifted = along + Math.floor(random(band, 0, 7421) * 6);
          const pair = Math.floor(shifted / 8), position = shifted - pair * 8;
          const split = 2 + Math.floor(random(pair, band, 7425) * 5);
          const stone = pair * 2 + Number(position >= split);
          const kind = random(stone, band, 7427);
          if (kind > wall.stoneChance) continue;
          const outward = kind >= wall.outwardThreshold;
          const depth = kind < wall.deepChance ? 3 : 1 + Number(random(stone, band, 7429) > wall.shallowThreshold);
          const rise = wall.riseBase + Math.floor(random(stone, band, 7431) * wall.riseRange);
          const chipped = (position === 0 || position === split) && random(stone, band, 7433) > wall.chipThreshold;
          for (let n = 0; n < depth - Number(chipped && depth > 1); n++) {
            const offset = outward ? n + 1 : -n;
            const px = x + dx * offset, pz = z + dz * offset;
            const floor = heights[at(px, pz)];
            if (inCore(px, pz) !== inCore(x, z) || floor !== (outward ? low : high)) break;
            const key = columnKey(px, pz);
            if (columns.has(key)) break; // Preserve the original boulder and overhang columns exactly.
            const changed = outward ? Math.min(high, low + rise - Number(chipped))
              : Math.max(low, high - rise + Number(chipped));
            const previous = bases.get(key);
            if (previous === undefined || Math.abs(previous / cellMeters - floor) < Math.abs(changed - floor)) {
              bases.set(key, changed * cellMeters);
              tiles.add(columnKey(Math.floor(px / cellsPerTile), Math.floor(pz / cellsPerTile)));
            }
          }
        }
      }
    }
  }
  const result = new Map(bases);
  for (const { x, z, high, sampleKey, sample, minimum, maximum } of facets) {
    const surface = bases.get(sampleKey) ?? sample * cellMeters;
    const changed = Math.max(minimum * cellMeters, Math.min(maximum * cellMeters, surface));
    if (changed === high * cellMeters) {
      result.delete(columnKey(x, z));
      continue;
    }
    result.set(columnKey(x, z), changed);
    tiles.add(columnKey(Math.floor(x / cellsPerTile), Math.floor(z / cellsPerTile)));
  }
  return result;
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

export function buildLagoonRocks(baseHeight: Height, random: Random, settings: RockSettings = lagoonProfile.rocks) {
  const height = (x: number, z: number) => baseHeight((x + .5) * cellMeters, (z + .5) * cellMeters) / cellMeters;
  const spans = new Map<number, RockSpan[]>();
  const tiles = new Set<number>();
  // Sparse patches around the lagoon, including across the near/far seam.
  const spacing = settings.spacing;
  for (let row = settings.minRow; row < settings.maxRow; row++) {
    for (let column = settings.minColumn; column < settings.maxColumn; column++) {
      const x = column * spacing + Math.floor(spacing * random(column, row, 6007));
      const z = row * spacing + Math.floor(spacing * random(column, row, 6011));
      const choice = random(column, row, 6029);
      if (choice < settings.ledgeChance) registerRock(ledge(x, z, height, random, settings), height, spans, tiles);
      else if (choice > settings.boulderThreshold) registerRock(boulder(x, z, height, random, settings), height, spans, tiles);
    }
  }
  const placementTiles = new Set(tiles);
  const bases = wallStones(height, random, spans, tiles, settings);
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
    placementSurface(x: number, z: number) {
      const cx = Math.floor(x / cellMeters), cz = Math.floor(z / cellMeters);
      const column = cx >= -keyStride / 2 && cx < keyStride / 2 ? spans.get(columnKey(cx, cz)) : undefined;
      return column ? column[column.length - 1].top : baseHeight(x, z);
    },
    placementRockTile(x: number, z: number) {
      return placementTiles.has(columnKey(Math.floor(x / lagoonTileMeters), Math.floor(z / lagoonTileMeters)));
    },
    baseHeight(x: number, z: number) {
      const cx = Math.floor(x / cellMeters), cz = Math.floor(z / cellMeters);
      if (cx >= -keyStride / 2 && cx < keyStride / 2) {
        const base = bases.get(columnKey(cx, cz));
        if (base !== undefined) return base;
      }
      return baseHeight(x, z);
    },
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
