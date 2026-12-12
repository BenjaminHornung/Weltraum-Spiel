import sites from "./terrains/sites.json" with { type: "json" };
import { createBlockTerrain } from "./terrains/materialTerrain.ts";
import { lagoonProfile, type TerrainProfile, type StratifiedTerrainProfile, type RockProfile } from "./terrains/terrainProfile.ts";
import { buildLagoonRocks, lagoonCoreCells, type RockSpan } from "./lagoonRocks.ts";
import { cellMeters as pitch } from "./protocol.ts";

export const lagoonWaterY = sites.lagune.water.levelMeters;
export const lagoonDefaultSeed = sites.lagune.defaultSeed;
const rockSpansVersion = [0x4c, 0x47, 0x4e, 1]; // LGN version 1

function noiseCorner(x: number, z: number, seed: number) {
  let hash = seed ^ Math.imul(x, 0x27d4eb2d) ^ Math.imul(z, 0x165667b1);
  hash = Math.imul(hash ^ (hash >>> 15), 0x85ebca6b);
  return ((hash ^ (hash >>> 13)) >>> 0) / 4294967296;
}

function noise(x: number, z: number, scale: number, seed: number) {
  const gx = x / scale, gz = z / scale;
  const ix = Math.floor(gx), iz = Math.floor(gz);
  let u = gx - ix, v = gz - iz;
  u *= u * (3 - 2 * u);
  v *= v * (3 - 2 * v);
  const a = noiseCorner(ix, iz, seed), b = noiseCorner(ix + 1, iz, seed);
  const c = noiseCorner(ix, iz + 1, seed), d = noiseCorner(ix + 1, iz + 1, seed);
  return a + (b-a)*u + ((c-a) + (a-b-c+d)*u)*v;
}

function smoothstep(from: number, to: number, value: number) {
  const t = Math.max(0, Math.min(1, (value - from) / (to - from)));
  return t * t * (3 - 2 * t);
}

function inlet(mouthX: number, mouthZ: number, tipX: number, tipZ: number, width: number, depth: number) {
  const dx = tipX - mouthX, dz = tipZ - mouthZ;
  const length = Math.hypot(dx, dz);
  return { x: mouthX, z: mouthZ, dx: dx / length, dz: dz / length, length, width, depth };
}

type IslandShape = StratifiedTerrainProfile["near"]["shape"];

function inletDepth(x: number, z: number, cut: ReturnType<typeof inlet>, shape: IslandShape) {
  const dx = x - cut.x, dz = z - cut.z;
  const distance = dx * cut.dx + dz * cut.dz;
  if (distance < -cut.width || distance >= cut.length) return 0;
  const taper = 1 - smoothstep(cut.length * shape.inletTaperStart, cut.length, distance);
  const bank = Math.abs(dx * cut.dz - dz * cut.dx);
  const mouth = smoothstep(-cut.width, 0, distance);
  return cut.depth * mouth * taper * (1 - smoothstep(0, cut.width * (shape.inletTipWidth + (1 - shape.inletTipWidth) * taper), bank));
}

function island(profile: RockProfile, x: number, z: number, rx: number, rz: number, datum: number, shape: IslandShape,
  inlets: readonly ReturnType<typeof inlet>[] = []) {
  return { profile, x, z, rx, rz, datum, inlets, cos: Math.cos(profile.angle), sin: Math.sin(profile.angle),
    reach: shape.reachMultiplier * Math.max(rx, rz) + profile.shelf + shape.reachMargin };
}

function compileIslands(data: StratifiedTerrainProfile, seed: number) {
  const islands = data.islands.map(({ profile, x, z, rx, rz, datum, inlets }) => {
    // Keep coves attached when a seed moves an island. Quantise the outline anchors to cells.
    const variation = (salt: number) => noiseCorner(x, z, seed + salt) - .5;
    const dx = Math.round(variation(451) * rx * 2) * pitch;
    const dz = Math.round(variation(457) * rz * 2) * pitch;
    const width = Math.max(1, Math.round(rx * (.9 + .28 * variation(461)) / pitch)) * pitch;
    const depth = Math.max(1, Math.round(rz * (.9 + .28 * variation(463)) / pitch)) * pitch;
    return island(data.profiles[profile], x + dx, z + dz, width, depth, datum, data.near.shape, inlets.map(cut =>
      inlet(cut.mouthX + dx, cut.mouthZ + dz, cut.tipX + dx, cut.tipZ + dz, cut.width, cut.depth)));
  });
  // The outer islands inherit geology from the biome, without a list of world positions.
  const { near } = data;
  const count = 5 + Math.floor(5 * noiseCorner(0, 0, seed + 479));
  for (let i = 0; i < count && data.islands.length; i++) {
    const rand = (salt: number) => noiseCorner(i, salt, seed);
    const parent = data.islands[Math.floor(rand(481) * data.islands.length)];
    const angle = 2 * Math.PI * (i + rand(487)) / count;
    const distance = near.blendStart * (.67 + .20 * rand(491));
    const x = Math.round(near.centerX + distance * Math.cos(angle));
    const z = Math.round(near.centerZ + distance * Math.sin(angle));
    const rx = 10 + Math.floor(16 * rand(499)), rz = 8 + Math.floor(17 * rand(503));
    const profile = { ...data.profiles[parent.profile], angle: angle + rand(509) };
    islands.push(island(profile, x, z, rx, rz, parent.datum, near.shape));
  }
  return islands;
}

function horizonMound(x: number, z: number, { x: cx, z: cz, rx, rz, height }: StratifiedTerrainProfile["horizon"]["ridges"][number]) {
  const dx = (x - cx) / rx, dz = (z - cz) / rz;
  return height * Math.max(0, 1 - dx * dx - dz * dz) ** 2;
}

function horizonHeight(x: number, z: number, seed: number, distance: number, h: StratifiedTerrainProfile["horizon"]) {
  const broad = noise(x, z, h.broad.scale, seed + h.broad.salt);
  const fine = noise(x, z, h.fine.scale, seed + h.fine.salt);
  const fold = noise(x, z, h.fold.scale, seed + h.fold.salt);
  const hills = noise(x, z, h.hillBroad.scale, seed + h.hillBroad.salt) * h.hillBroad.weight
    + noise(x, z, h.hillFine.scale, seed + h.hillFine.salt) * h.hillFine.weight;
  const ridge = Math.max(0, hills - h.hillThreshold);
  const channel = Math.min(1, Math.abs(Math.sin(x / h.channelX + z / h.channelZ + hills)) * h.channelGain);
  const background = ridge * ridge * channel * channel * Math.min(h.maxRelief, (distance - h.reliefStart) * h.reliefSlope);
  let ridgeLine = 0, spires = 0, peaks = 0;
  for (const mound of h.ridges) ridgeLine = Math.max(ridgeLine, horizonMound(x, z, mound));
  for (const mound of h.spires) spires += horizonMound(x, z, mound);
  for (const mound of h.peaks) peaks += horizonMound(x, z, mound);
  const relief = Math.max(background, peaks * (h.peakBias + hills + h.peakNoise.weight * noise(x, z, h.peakNoise.scale, seed + h.peakNoise.salt)),
    ridgeLine * (h.ridgeBias + h.ridgeGain * hills + h.ridgeNoise.weight * noise(x, z, h.ridgeNoise.scale, seed + h.ridgeNoise.salt)) + spires);
  const surface = h.floor + h.broad.weight * broad + h.fine.weight * fine + relief;
  if (surface <= h.ledgeFloor) return surface;
  const bedding = (broad - .5) * h.bedding + (fold - .5) * h.fold.weight;
  const thickness = h.bedThickness + h.bedVariation * broad;
  const joint = Math.max(0, h.jointWidth - Math.abs(fine - .5)) * h.jointDepth;
  const ledge = Math.floor((surface - h.ledgeFloor - bedding + h.ledgeVariation * fine) / thickness);
  return Math.max(h.ledgeFloor, h.ledgeFloor + bedding + ledge * thickness - joint);
}

function rawBaseHeight(x: number, z: number, seed: number, data: StratifiedTerrainProfile, islands: ReturnType<typeof compileIslands>) {
  const n = data.near, shape = n.shape;
  const distanceSquared = (x - n.centerX) ** 2 + (z - n.centerZ) ** 2;
  if (distanceSquared >= n.blendEnd ** 2) {
    return Math.round(horizonHeight(x, z, seed, Math.sqrt(distanceSquared), data.horizon) / pitch) * pitch;
  }
  const wx = x + n.warpMeters * (2 * noise(x, z, n.warpX.scale, seed + n.warpX.salt) - 1)
    + n.warpFineMeters * (2 * noise(x, z, n.warpFineX.scale, seed + n.warpFineX.salt) - 1);
  const wz = z + n.warpMeters * (2 * noise(x, z, n.warpZ.scale, seed + n.warpZ.salt) - 1)
    + n.warpFineMeters * (2 * noise(x, z, n.warpFineZ.scale, seed + n.warpFineZ.salt) - 1);
  const joints = 2 * noise(wx, wz, n.joints.scale, seed + n.joints.salt) - 1;
  const chips = 2 * noise(wx, wz, n.chips.scale, seed + n.chips.salt) - 1;
  const shelfNoise = 2 * noise(wx, wz, n.shelf.scale, seed + n.shelf.salt) - 1;
  let surface = n.floor + n.broad.weight * noise(x, z, n.broad.scale, seed + n.broad.salt)
    + n.fine.weight * noise(x, z, n.fine.scale, seed + n.fine.salt);
  for (const { profile, x, z, rx, rz, datum, cos, sin, reach, inlets } of islands) {
    const dx = wx - x, dz = wz - z;
    if (Math.abs(dx) >= reach || Math.abs(dz) >= reach) continue;
    let across = (cos * dx + sin * dz) / rx;
    let along = (-sin * dx + cos * dz) / rz;
    across += shape.bendAcross * Math.sin(shape.frequencyAcross * along + profile.phase);
    along += shape.bendAlong * Math.sin(shape.frequencyAlong * across - profile.phase);
    const angle = Math.atan2(along, across);
    const main = (Math.abs(across) ** profile.power + Math.abs(along) ** profile.power) ** (1 / profile.power);
    const firstLobe = Math.hypot((across - shape.firstLobe.x) / shape.firstLobe.rx, (along - shape.firstLobe.z) / shape.firstLobe.rz);
    const secondLobe = Math.hypot((across - shape.secondLobe.x) / shape.secondLobe.rx, (along - shape.secondLobe.z) / shape.secondLobe.rz);
    let radius = Math.min(main, firstLobe, secondLobe)
      / (1 + shape.radiusSin * Math.sin(shape.sinFrequency * angle + profile.phase) + shape.radiusCos * Math.cos(shape.cosFrequency * angle - profile.phase))
      + n.joints.weight * joints + n.chips.weight * chips;
    for (const cut of inlets) radius += inletDepth(wx, wz, cut, shape);
    const inland = 1 - radius;
    if (inland > n.shoreThreshold) {
      // Joints offset the bedding and make the angular lobes vary across the profile.
      let layer = 0;
      while (layer < profile.thresholds.length && inland >= profile.thresholds[layer]) layer++;
      // Eroded shoals break into small reefs below the intertidal zone.
      const top = datum + profile.levels[layer] * pitch;
      const erosion = 1 - smoothstep(lagoonWaterY - 4 * pitch, lagoonWaterY, datum);
      surface = Math.max(surface, top - erosion * (.62 + .48 * chips + .22 * joints));
    } else if (inland > 0) {
      surface = Math.max(surface, datum + n.shoreLip + n.shoreRise * smoothstep(0, n.shoreThreshold, inland));
    } else {
      const distance = -inland * Math.min(rx, rz);
      const shelf = profile.shelf * (1 + n.shelf.weight * shelfNoise);
      const seabed = n.shoreLip - n.shelfDrop * smoothstep(0, shelf, distance) - n.deepDrop * smoothstep(shelf, shelf + n.deepWidth, distance);
      surface = Math.max(surface, datum + seabed);
    }
  }
  if (distanceSquared > n.blendStart ** 2) {
    const distance = Math.sqrt(distanceSquared);
    const blend = smoothstep(n.blendStart, n.blendEnd, distance);
    surface += blend * (horizonHeight(x, z, seed, distance, data.horizon) - surface);
  }
  return Math.round(surface / pitch) * pitch;
}

export interface LagoonTerrain {
  materialAt?(x: number, y: number, z: number): number | undefined;
  placementSurface(x: number, z: number): number;
  placementRockTile(x: number, z: number): boolean;
  baseHeight(x: number, z: number): number;
  rockColumn(x: number, z: number): readonly RockSpan[] | undefined;
  rockTile(tileX: number, tileZ: number): boolean;
  surface(x: number, z: number): number;
}

let cached: { seed: number; profile: TerrainProfile; terrain: LagoonTerrain } | undefined;

export function terrainForProfile(seed: number, profile: TerrainProfile): LagoonTerrain {
  if (cached?.seed === seed && cached.profile === profile) return cached.terrain;
  if (profile.kind === "material-blocks") {
    const terrain = createBlockTerrain(profile, seed);
    cached = { seed, profile, terrain };
    return terrain;
  }
  if (profile.kind === "plane") {
    const height = () => profile.heightMeters;
    return { baseHeight: height, surface: height, placementSurface: height, placementRockTile: () => false,
      rockColumn: () => undefined, rockTile: () => false };
  }
  const islands = compileIslands(profile, seed);
  const height = (x: number, z: number) => rawBaseHeight(x, z, seed, profile, islands);
  const rocks = buildLagoonRocks(height, (x, z, salt) => noiseCorner(x, z, seed + salt), profile.rocks);
  const terrain = {
    baseHeight: rocks.baseHeight,
    placementSurface: rocks.placementSurface,
    placementRockTile: rocks.placementRockTile,
    rockColumn: rocks.column,
    rockTile: rocks.tile,
    surface(x: number, z: number) {
      const column = rocks.column(x, z);
      return column ? column[column.length - 1].top : rocks.baseHeight(x, z);
    },
  };
  cached = { seed, profile, terrain };
  return terrain;
}

export function lagoonTerrain(seed: number) {
  return terrainForProfile(seed, lagoonProfile);
}

export function lagoonHeight(x: number, z: number, seed: number) {
  const center = (value: number) => (Math.floor(value / pitch) + .5) * pitch;
  return lagoonTerrain(seed).surface(center(x), center(z));
}

export function encodeLagoonTerrain(seed: number) {
  return encodeTerrainForProfile(seed, lagoonProfile);
}

export function encodeTerrainForProfile(seed: number, profile: TerrainProfile) {
  if (profile.kind === "material-blocks") throw new Error("Use coreMaterialColumns for a material block terrain");
  const terrain = terrainForProfile(seed, profile);
  const heights = new Uint8Array(lagoonCoreCells ** 2);
  const records: [column: number, bottom: number, top: number][] = [];
  for (let z = 0; z < lagoonCoreCells; z++) {
    for (let x = 0; x < lagoonCoreCells; x++) {
      const worldX = (x + .5) * pitch, worldZ = (z + .5) * pitch;
      const column = x + z * lagoonCoreCells;
      const base = terrain.baseHeight(worldX, worldZ);
      heights[column] = base / pitch;
      for (const span of terrain.rockColumn(worldX, worldZ) ?? []) {
        records.push([column, span.bottom / pitch, span.top / pitch]);
      }
    }
  }

  // The original heightmap stays at the front. Each optional record contains
  // a little-endian column index and a half-open vertical range in cells.
  const data = new Uint8Array(heights.length + rockSpansVersion.length + records.length * 6);
  const view = new DataView(data.buffer);
  data.set(heights);
  data.set(rockSpansVersion, heights.length);
  let offset = heights.length + rockSpansVersion.length;
  for (const [column, bottom, top] of records) {
    view.setUint32(offset, column, true);
    view.setUint8(offset + 4, bottom);
    view.setUint8(offset + 5, top);
    offset += 6;
  }
  return data;
}
