import { cellMeters } from "../protocol.ts";
import type { MaterialBlockProfile, TerrainProfile } from "./terrainProfile.ts";
import type { LagoonTerrain } from "../lagoonTerrain.ts";
import { lagoonCoreCells, lagoonTileMeters, type RockSpan } from "../lagoonRocks.ts";

interface MaterialAtlas {
  originCells: [number, number, number];
  width: number;
  height: number;
  depth: number;
  offsets: Uint32Array;
  runs: Uint32Array;
}

interface Raster {
  atlas: MaterialAtlas;
  width: number;
  depth: number;
  rowOffsets: Uint32Array;
  heights: Uint32Array;
}
const prepared = new WeakMap<MaterialBlockProfile, Raster>();
const loading = new WeakMap<MaterialBlockProfile, Promise<void>>();

async function fetchAsset(url: URL) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Terrain asset ${url.pathname}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

export async function loadTerrainProfileAssets(profile: TerrainProfile, read = fetchAsset) {
  if (profile.kind !== "material-blocks" || prepared.has(profile)) return;
  let task = loading.get(profile);
  if (!task) {
    task = (async () => {
      const packed = await read(new URL(`./${profile.asset}.bin`, import.meta.url));
      const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
      const data = new Uint32Array(await new Response(stream).arrayBuffer());
      const [magic, width, depth, nx, ny, nz, ox, oy, oz, nRows, nHeightRuns, nColumns, nMaterialRuns] = data;
      if (magic !== 0x31524654 || width < 2 || width > 65535 || depth < 2 || nRows !== depth + 1 ||
          nx * nz + 1 !== nColumns || ny < 1 || data.length !== 13 + nRows + nHeightRuns + nColumns + nMaterialRuns) {
        throw new Error("Invalid material terrain header");
      }
      let pos = 13;
      const take = (n: number) => data.subarray(pos, pos += n);
      const rowOffsets = take(nRows), heights = take(nHeightRuns), offsets = take(nColumns), runs = take(nMaterialRuns);
      if (rowOffsets[0] !== 0 || rowOffsets[depth] !== heights.length || offsets[0] !== 0 || offsets[nx * nz] !== runs.length) {
        throw new Error("Invalid material terrain indices");
      }
      const [px, py, pz] = profile.worldOriginMeters;
      const originCells: [number, number, number] = [ox - px / cellMeters, oy - py / cellMeters, oz - pz / cellMeters];
      prepared.set(profile, { width, depth, rowOffsets, heights, atlas: { width: nx, height: ny, depth: nz, originCells, offsets, runs } });
    })();
    loading.set(profile, task);
  }
  try { await task; } finally { loading.delete(profile); }
}

function raster(profile: MaterialBlockProfile) {
  const result = prepared.get(profile);
  if (!result) throw new Error("Material terrain must be loaded before sampling");
  return result;
}

export function blockTerrainAtlas(profile: TerrainProfile) {
  return profile.kind === "material-blocks" ? raster(profile).atlas : undefined;
}

export function terrainBounds(profile: TerrainProfile) {
  if (profile.kind !== "material-blocks") return undefined;
  const { width, depth } = raster(profile);
  const minX = profile.heightfieldOriginMeters[0] - profile.worldOriginMeters[0];
  const minZ = profile.heightfieldOriginMeters[1] - profile.worldOriginMeters[2];
  return { minX, minZ, maxX: minX + (width - 1) * cellMeters, maxZ: minZ + (depth - 1) * cellMeters };
}

function columnIndex(atlas: MaterialAtlas, x: number, z: number) {
  const cx = x - atlas.originCells[0], cz = z - atlas.originCells[2];
  return cx >= 0 && cz >= 0 && cx < atlas.width && cz < atlas.depth ? cx + cz * atlas.width : -1;
}

export function coreMaterialColumns(profile: TerrainProfile) {
  if (profile.kind !== "material-blocks") throw new Error("Material columns require a block profile");
  const { atlas } = raster(profile), offsets = new Uint32Array(lagoonCoreCells ** 2 + 1);
  const runs: number[] = [];
  for (let z = 0; z < lagoonCoreCells; z++) for (let x = 0; x < lagoonCoreCells; x++) {
    const col = columnIndex(atlas, x, z);
    if (col < 0 || atlas.originCells[1] > 0) throw new Error("Core outside material volume");
    let end = 0;
    for (let i = atlas.offsets[col]; i < atlas.offsets[col + 1] && end < 128; i++) {
      const packed = atlas.runs[i], id = packed & 255;
      const stop = Math.min(128, (packed >>> 8) + atlas.originCells[1]);
      if (stop <= 0) continue;
      if (id === 255) throw new Error("Unknown material inside core");
      runs.push(stop * 256 + id);
      end = stop;
    }
    if (end !== 128) throw new Error("Incomplete material core column");
    offsets[1 + x + z * lagoonCoreCells] = runs.length;
  }
  return { offsets, runs: Uint32Array.from(runs) };
}

export function createBlockTerrain(profile: MaterialBlockProfile): LagoonTerrain {
  const data = raster(profile), { atlas } = data;
  const bounds = terrainBounds(profile)!;
  function surface(x: number, z: number) {
    if (x < bounds.minX || z < bounds.minZ || x > bounds.maxX || z > bounds.maxZ) return Number.NaN;
    const cx = Math.floor((x - bounds.minX) / cellMeters), cz = Math.floor((z - bounds.minZ) / cellMeters);
    let lo = data.rowOffsets[cz], hi = data.rowOffsets[cz + 1];
    while (lo < hi) {
      const mid = (lo + hi) >>> 1;
      if ((data.heights[mid] >>> 16) <= cx) lo = mid + 1;
      else hi = mid;
    }
    return (data.heights[lo] & 65535) * cellMeters - profile.worldOriginMeters[1];
  }

  // The mesher's base column and disconnected upper intervals describe the union of solid materials.
  // Keep the material boundaries themselves in the atlas for surface shading and the editable core.
  const rockTiles = new Set<number>();
  const tileCells = lagoonTileMeters / cellMeters;
  const tilesWide = Math.ceil(atlas.width / tileCells) + 1;
  const tileKey = (cx: number, cz: number) => Math.floor(cx / tileCells) + tilesWide * Math.floor(cz / tileCells);
  const solid = new Set(profile.solidIds);
  const tops = new Float32Array(atlas.width * atlas.depth);
  const extra = new Map<number, RockSpan[]>();
  for (let col = 0; col < tops.length; col++) {
    let lower = atlas.originCells[1], bottom: number | undefined, first = true;
    for (let i = atlas.offsets[col]; i < atlas.offsets[col + 1]; i++) {
      const run = atlas.runs[i], upper = (run >>> 8) + atlas.originCells[1];
      if (solid.has(run & 255)) {
        bottom ??= lower;
      } else if (bottom !== undefined) {
        if (first) { tops[col] = lower * cellMeters; first = false; }
        else {
          const spans = extra.get(col) ?? [];
          spans.push({ bottom: bottom * cellMeters, top: lower * cellMeters });
          extra.set(col, spans);
          rockTiles.add(tileKey(col % atlas.width, Math.floor(col / atlas.width)));
        }
        bottom = undefined;
      }
      lower = upper;
    }
    if (bottom !== undefined) throw new Error("Material export ends inside solid terrain");
  }
  function at(x: number, z: number) {
    return columnIndex(atlas, Math.floor(x / cellMeters), Math.floor(z / cellMeters));
  }
  function rockTile(x: number, z: number) {
    const cx = Math.floor(x / cellMeters) - atlas.originCells[0], cz = Math.floor(z / cellMeters) - atlas.originCells[2];
    return cx >= 0 && cz >= 0 && cx < atlas.width && cz < atlas.depth && rockTiles.has(tileKey(cx, cz));
  }
  return {
    surface, placementSurface: surface, placementRockTile: rockTile, rockTile,
    baseHeight(x, z) { const i = at(x, z); return i < 0 ? surface(x, z) : tops[i]; },
    rockColumn(x, z) { return extra.get(at(x, z)); },
    materialAt(x, y, z) {
      const col = at(x, z), cy = Math.floor(y / cellMeters) - atlas.originCells[1];
      if (col >= 0 && cy >= 0 && cy < atlas.height) {
        for (let i = atlas.offsets[col]; i < atlas.offsets[col + 1]; i++) {
          const run = atlas.runs[i];
          if (cy < (run >>> 8)) return (run & 255) === 255 ? undefined : run & 255;
        }
      }
      return undefined;
    },
  };
}
