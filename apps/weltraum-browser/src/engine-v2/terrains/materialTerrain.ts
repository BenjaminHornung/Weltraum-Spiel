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

const noiseUnit = 1 << 16;

export function terrainHash(seed: number, x: number, z: number, salt: number) {
  let hash = (seed >>> 0) ^ Math.imul(x, 0x9e3779b1) ^ Math.imul(z, 0x85ebca6b) ^ salt;
  hash = Math.imul(hash ^ (hash >>> 16), 0x7feb352d);
  hash = Math.imul(hash ^ (hash >>> 15), 0x846ca68b);
  return (hash ^ (hash >>> 16)) >>> 0;
}

function noiseFade(value: number, scale: number) {
  const t = Math.floor(value * noiseUnit / scale);
  return Math.floor(t * t * (3 * noiseUnit - 2 * t) / (noiseUnit * noiseUnit));
}

function noiseLerp(a: number, b: number, t: number) {
  return a + Math.trunc((b - a) * t / noiseUnit);
}

function terrainNoise(x: number, z: number, scaleX: number, scaleZ: number, seed: number, salt: number) {
  const gx = Math.floor(x / scaleX), gz = Math.floor(z / scaleZ);
  const tx = noiseFade(x - gx * scaleX, scaleX), tz = noiseFade(z - gz * scaleZ, scaleZ);
  const a = terrainHash(seed, gx, gz, salt) & 0xffff, b = terrainHash(seed, gx + 1, gz, salt) & 0xffff;
  const c = terrainHash(seed, gx, gz + 1, salt) & 0xffff, d = terrainHash(seed, gx + 1, gz + 1, salt) & 0xffff;
  return noiseLerp(noiseLerp(a, b, tx), noiseLerp(c, d, tx), tz);
}

function noiseOffsetCells(value: number, amplitude: number) {
  return Math.trunc((value - 32768) * amplitude / 32768);
}

function octagonalDistance(dx: number, dz: number) {
  const x = Math.abs(dx), z = Math.abs(dz);
  return Math.max(x, z) + Math.floor(Math.min(x, z) * 3 / 8);
}

function seededDesert(profile: MaterialBlockProfile, seed: number, bounds: NonNullable<ReturnType<typeof terrainBounds>>,
  assetSurface: (x: number, z: number) => number) {
  const data = profile.seedTerrain!;
  const cells = (meters: number) => Math.round(meters / cellMeters);
  const coreCells = cells(data.coreMeters), blendCells = cells(data.blendMeters), floorCells = cells(data.floorMeters);
  const sandDepthCells = cells(data.sandDepthMeters), duneScale = cells(data.duneScaleMeters);
  const duneAmplitude = cells(data.duneAmplitudeMeters), rippleScale = cells(data.rippleScaleMeters);
  const rippleAmplitude = cells(data.rippleAmplitudeMeters), mesaSpacing = cells(data.mesaSpacingMeters);
  const mesaMinRadius = cells(data.mesaRadiusMeters[0]), mesaMaxRadius = cells(data.mesaRadiusMeters[1]);
  const mesaMinHeight = cells(data.mesaHeightMeters[0]), mesaMaxHeight = cells(data.mesaHeightMeters[1]);
  const mesaStep = cells(data.mesaStepMeters), mesaBand = cells(data.mesaBandMeters);
  const spireSpacing = cells(data.spireSpacingMeters), spireMinRadius = cells(data.spireRadiusMeters[0]);
  const spireMaxRadius = cells(data.spireRadiusMeters[1]), spireMinHeight = cells(data.spireHeightMeters[0]);
  const spireMaxHeight = cells(data.spireHeightMeters[1]);
  const originX = profile.worldOriginMeters[0] / cellMeters, originZ = profile.worldOriginMeters[2] / cellMeters;
  // Bin landforms once per tile. The same candidate lists feed terrain,
  // vegetation, material selection and the stepped terrain.
  const tileCells = lagoonTileMeters / cellMeters;
  const minX = Math.floor(bounds.minX / cellMeters), maxX = Math.ceil(bounds.maxX / cellMeters);
  const minZ = Math.floor(bounds.minZ / cellMeters), maxZ = Math.ceil(bounds.maxZ / cellMeters);
  const stride = 2 + Math.ceil((maxX - minX) / tileCells);
  const tileKey = (x:number,z:number) => Math.floor(x/tileCells) + stride*Math.floor(z/tileCells);
  type Feature = {x:number; z:number; radius:number; height:number};
  function bin(spacing:number, salt:number, skip:number, minRadius:number, maxRadius:number,
               minHeight:number, maxHeight:number, rock:boolean) {
    const cells = new Map<number, Feature[]>();
    const reach = (h:number) => rock ? Math.ceil(h/mesaStep)*mesaBand+36 : 0;
    const extent=maxRadius+reach(maxHeight);
    const x0=Math.floor((originX+minX-extent)/spacing), x1=Math.floor((originX+maxX+extent)/spacing);
    const z0=Math.floor((originZ+minZ-extent)/spacing), z1=Math.floor((originZ+maxZ+extent)/spacing);
    for(let gz=z0;gz<=z1;gz++)for(let gx=x0;gx<=x1;gx++){
      const random=(i:number)=>terrainHash(seed,gx,gz,salt+i);
      if(random(0)%skip===0)continue;
      const feature={
        x:gx*spacing+random(1)%spacing, z:gz*spacing+random(2)%spacing,
        radius:minRadius+random(3)%(maxRadius-minRadius+1),
        height:minHeight+random(4)%(maxHeight-minHeight+1),
      };
      const r=feature.radius+reach(feature.height);
      const x=feature.x-originX, z=feature.z-originZ;
      if(x+r<minX || x-r>maxX || z+r<minZ || z-r>maxZ)continue;
      for(let j=Math.floor(Math.max(minZ,z-r)/tileCells);j<=Math.floor(Math.min(maxZ,z+r)/tileCells);j++){
        for(let i=Math.floor(Math.max(minX,x-r)/tileCells);i<=Math.floor(Math.min(maxX,x+r)/tileCells);i++){
          const key=i+stride*j;
          const list=cells.get(key);
          if(list)list.push(feature);else cells.set(key,[feature]);
        }
      }
    }
    return cells;
  }
  const mesas=bin(mesaSpacing,0x4d455341,4,mesaMinRadius,mesaMaxRadius,mesaMinHeight,mesaMaxHeight,true);
  const spires=bin(spireSpacing,0x53504952,3,spireMinRadius,spireMaxRadius,spireMinHeight,spireMaxHeight,false);
  const empty:Feature[]=[];

  const west = new Int32Array(coreCells), east = new Int32Array(coreCells);
  const north = new Int32Array(coreCells), south = new Int32Array(coreCells);
  for (let cell = 0; cell < coreCells; cell++) {
    const center = (cell + .5) * cellMeters;
    west[cell] = Math.round(assetSurface(cellMeters / 2, center) / cellMeters);
    east[cell] = Math.round(assetSurface((coreCells - .5) * cellMeters, center) / cellMeters);
    north[cell] = Math.round(assetSurface(center, cellMeters / 2) / cellMeters);
    south[cell] = Math.round(assetSurface(center, (coreCells - .5) * cellMeters) / cellMeters);
  }

  function duneHeight(x: number, z: number) {
    const broad = terrainNoise(x, z, duneScale, duneScale, seed, 0x44554e45);
    const warpX = noiseOffsetCells(terrainNoise(x, z, duneScale * 2, duneScale * 2, seed, 0x57415250), 96);
    const warpZ = noiseOffsetCells(terrainNoise(z, x, duneScale * 2, duneScale * 2, seed, 0x57415251), 64);
    const u = x + Math.floor(z / 3) + warpX;
    const v = z - Math.floor(x / 3) + warpZ;
    const ridge = terrainNoise(u, v, duneScale, rippleScale, seed, 0x52494447);
    const ripple = terrainNoise(u, v, rippleScale, Math.max(1, Math.floor(rippleScale / 3)), seed, 0x52495050);
    const height = floorCells + noiseOffsetCells(broad, Math.max(1, Math.floor(duneAmplitude / 2)))
      + noiseOffsetCells(ridge, duneAmplitude) + noiseOffsetCells(ripple, rippleAmplitude);
    return Math.max(floorCells, Math.floor(height / 2) * 2);
  }

  function landforms(x: number, z: number, dunes: number) {
    let mesa = floorCells;
    const key=tileKey(x-originX,z-originZ);
    for (const feature of mesas.get(key) ?? empty) {
      // Fractured cap rock above a gentler talus. Vary the scarp in
      // world cells, so adjacent tiles share the same strata and cracks.
      const joint = terrainHash(seed, Math.floor(x / 19), Math.floor(z / 21), 0x45444745);
      const rough = noiseOffsetCells(terrainNoise(x,z,45,57,seed,0x524f434b),28) + joint%17-8;
      const plateauDetail = noiseOffsetCells(terrainNoise(x, z, 48, 48, seed, 0x544f5053), 8);
      const distance = octagonalDistance(x - feature.x, z - feature.z) + rough;
      let height = 0;
      if (distance <= feature.radius) {
        height = feature.height + plateauDetail;
      } else {
        const step = Math.floor((distance - feature.radius) / mesaBand);
        const cliff = 2 + ((joint >>> 9) % 4);
        height = feature.height - Math.min(step,cliff)*mesaStep*3 - Math.max(0,step-cliff)*mesaStep;
      }
      if (height > 0 && floorCells + height > mesa) mesa = floorCells + height;
    }

    let spire = dunes;
    for (const feature of spires.get(key) ?? empty) {
      const distance = octagonalDistance(x - feature.x, z - feature.z);
      if (distance >= feature.radius) continue;
      const taperStart = Math.max(1, Math.floor(feature.radius / 4));
      const rise = distance <= taperStart ? feature.height
        : Math.floor(feature.height * (feature.radius - distance) / (feature.radius - taperStart));
      spire = Math.max(spire, floorCells + rise);
    }
    return { dunes, mesa, base: Math.max(dunes, mesa), spire };
  }

  function boundaryHeight(x: number, z: number) {
    const bx = Math.max(0, Math.min(coreCells - 1, x));
    const bz = Math.max(0, Math.min(coreCells - 1, z));
    const dx = Math.max(0, -x, x - (coreCells - 1)), dz = Math.max(0, -z, z - (coreCells - 1));
    if (dx >= dz) return dx === 0 ? west[bz] : x < 0 ? west[bz] : east[bz];
    return z < 0 ? north[bx] : south[bx];
  }

  function sample(x: number, z: number) {
    if (x < bounds.minX || z < bounds.minZ || x > bounds.maxX || z > bounds.maxZ) return undefined;
    const cellX = Math.floor(x / cellMeters), cellZ = Math.floor(z / cellMeters);
    const worldX = cellX + originX, worldZ = cellZ + originZ;
    const duneBase = duneHeight(worldX, worldZ), raw = landforms(worldX, worldZ, duneBase);
    const edge = boundaryHeight(cellX, cellZ);
    const distance = Math.max(0, -cellX, cellX - (coreCells - 1), -cellZ, cellZ - (coreCells - 1));
    const t = noiseFade(Math.min(blendCells, distance), blendCells);
    const dunes = noiseLerp(edge, raw.dunes, t), base = noiseLerp(edge, raw.base, t);
    const spire = noiseLerp(edge, raw.spire, t), top = Math.max(base, spire);
    return { base, spire: top, top, rock: (raw.mesa > raw.dunes && base > dunes) || top > base };
  }

  return {
    sample,
    materialAt(x: number, y: number, z: number) {
      const value = sample(x, z);
      if (!value) return undefined;
      const height = Math.floor(y / cellMeters);
      // Larger LOD cells can extend beyond the local fine sample.
      // Always use the generated substrate here, never the old exterior atlas.
      return value.rock || value.top - height > sandDepthCells ? data.rockMaterialId : data.sandMaterialId;
    },
  };
}

export function createBlockTerrain(profile: MaterialBlockProfile, seed = 0): LagoonTerrain {
  const data = raster(profile), { atlas } = data;
  const bounds = terrainBounds(profile)!;
  function assetSurface(x: number, z: number) {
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

  const desert = profile.seedTerrain ? seededDesert(profile, seed, bounds, assetSurface) : undefined;
  function fixedCore(x: number, z: number) {
    const coreMeters = profile.seedTerrain?.coreMeters ?? lagoonCoreCells * cellMeters;
    return x >= 0 && z >= 0 && x < coreMeters && z < coreMeters;
  }
  function terrainSurface(x: number, z: number) {
    if (!desert || fixedCore(x, z)) return assetSurface(x, z);
    const value = desert.sample(x, z);
    return value ? value.top * cellMeters : Number.NaN;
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
    // Generated needles are solid all the way down. They need no extra
    // overhang intervals or fine mesh across an entire distant tile.
    if (desert && !fixedCore(x, z)) return false;
    const cx = Math.floor(x / cellMeters) - atlas.originCells[0], cz = Math.floor(z / cellMeters) - atlas.originCells[2];
    return cx >= 0 && cz >= 0 && cx < atlas.width && cz < atlas.depth && rockTiles.has(tileKey(cx, cz));
  }
  function materialAt(x: number, y: number, z: number) {
    if (desert && !fixedCore(x, z)) return desert.materialAt(x, y, z);
    const col = at(x, z), cy = Math.floor(y / cellMeters) - atlas.originCells[1];
    if (col >= 0 && cy >= 0 && cy < atlas.height) {
      for (let i = atlas.offsets[col]; i < atlas.offsets[col + 1]; i++) {
        const run = atlas.runs[i];
        if (cy < (run >>> 8)) return (run & 255) === 255 ? undefined : run & 255;
      }
    }
    return undefined;
  }
  function rockColumn(x: number, z: number) {
    if (desert && !fixedCore(x, z)) return undefined;
    return extra.get(at(x, z));
  }
  return {
    surface: terrainSurface, placementSurface: terrainSurface, placementRockTile: rockTile, rockTile,
    baseHeight(x, z) {
      if (desert && !fixedCore(x, z)) return terrainSurface(x, z);
      const i = at(x, z); return i < 0 ? assetSurface(x, z) : tops[i];
    },
    rockColumn,
    materialAt: desert ? materialAt : undefined,
  };
}
