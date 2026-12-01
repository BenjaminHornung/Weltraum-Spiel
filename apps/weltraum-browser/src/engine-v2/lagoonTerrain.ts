import { lagoonProfiles as profiles, lagoonProfileWarpMeters, type RockProfile } from "./lagoonProfiles.ts";
import { buildLagoonRocks, lagoonCoreCells, type RockSpan } from "./lagoonRocks.ts";
import { cellMeters as pitch } from "./protocol.ts";

export const lagoonWaterY = 3;
export const lagoonDefaultSeed = 17845293;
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

function inletDepth(x: number, z: number, cut: ReturnType<typeof inlet>) {
  const dx = x - cut.x, dz = z - cut.z;
  const distance = dx * cut.dx + dz * cut.dz;
  if (distance < -cut.width || distance >= cut.length) return 0;
  const taper = 1 - smoothstep(cut.length * .25, cut.length, distance);
  const bank = Math.abs(dx * cut.dz - dz * cut.dx);
  const mouth = smoothstep(-cut.width, 0, distance);
  return cut.depth * mouth * taper * (1 - smoothstep(0, cut.width * (.5 + .5 * taper), bank));
}

function island(profile: RockProfile, x: number, z: number, rx: number, rz: number, datum = lagoonWaterY,
  inlets: readonly ReturnType<typeof inlet>[] = []) {
  return { profile, x, z, rx, rz, datum, inlets, cos: Math.cos(profile.angle), sin: Math.sin(profile.angle),
    reach: 1.7 * Math.max(rx, rz) + profile.shelf + 32 };
}

// Composition stays in the existing coordinate system. The central island lies
// beyond the shallow channel, between the two banks seen from the start view.
const islands = [
  island(profiles.easternShore, 34, 4, 16, 15, lagoonWaterY, [
    inlet(15, 27, 30, 11, 5, .38),
    inlet(9, 13, 24, 8, 4, .28),
    inlet(36, -8, 36, 16, 1.2, .58),
  ]),
  island(profiles.centralIsland, 11, 52, 11, 14, lagoonWaterY, [
    inlet(1, 48, 10, 53, 4, .36),
    inlet(25, 46, 15, 53, 4.5, .46),
    inlet(8, 71, 9, 54, 4.5, .51),
  ]),
  island(profiles.centralLobe, 17, 60, 7, 8, 2.125, [
    inlet(15, 70, 12, 57, 3.5, .4),
  ]),
  island(profiles.westernShore, -29, 44, 24, 32, lagoonWaterY, [
    inlet(-5, 43, -28, 49, 7, .5),
    inlet(-5, 65, -28, 57, 5, .39),
    inlet(-16, 17, -34, 30, 6, .32),
    inlet(-31, 34.35, -4, 35.85, 2.5, 1.2),
  ]),
  island(profiles.easternShore, -17, 32, 7, 9, 2.625),
  island(profiles.centralLobe, -18, 54, 8, 7, 2.625),
  island(profiles.easternIsland, 67, 92, 18, 19),
  island(profiles.headland, -64, 137, 47, 37, lagoonWaterY, [
    inlet(-12, 90, -47, 126, 12, .55),
    inlet(-42, 84, -53, 122, 10, .68),
    inlet(-72, 87, -63, 120, 12, .56),
  ]),
  island(profiles.westernShore, -26, 112, 13, 17, 2.75),
  island(profiles.foregroundBench, 15, 11, 4, 5, 3.375),
  island(profiles.foregroundBench, 21, 18, 5, 4, 3.25),
  island(profiles.outerBench, 14, 20, 4, 2.5, 2.875),
  island(profiles.outerBench, -8, 29, 5, 3, 3.125),
  island(profiles.outerBench, 8, 27, 12, 4, 1.25),
  island(profiles.innerBench, -9, 32, 6, 11, 1.75),
];

function horizonMound(x: number, z: number, cx: number, cz: number, rx: number, rz: number, height: number) {
  const dx = (x - cx) / rx, dz = (z - cz) / rz;
  return height * Math.max(0, 1 - dx * dx - dz * dz) ** 2;
}

function horizonHeight(x: number, z: number, seed: number, distance: number) {
  const broad = noise(x, z, 19, seed);
  const fine = noise(x, z, 3.5, seed + 97);
  const fold = noise(x, z, 8, seed + 173);
  const hills = noise(x, z, 124, seed + 718) * .75 + noise(x, z, 48, seed + 81) * .25;
  const ridge = Math.max(0, hills - .46);
  const channel = Math.min(1, Math.abs(Math.sin(x / 78 + z / 152 + hills)) * 1.6);
  const background = ridge * ridge * channel * channel * Math.min(320, (distance - 75) * .82);
  const ridgeLine = Math.max(
    horizonMound(x, z, 152, 539, 92, 64, 70),
    horizonMound(x, z, -303, 650, 116, 88, 92),
    horizonMound(x, z, 82, 490, 150, 90, 30),
    horizonMound(x, z, -265, 600, 160, 112, 34),
  );
  const spires = horizonMound(x, z, 164, 551, 12, 22, 44);
  const islands = horizonMound(x, z, -180, 936, 112, 70, 126)
    + horizonMound(x, z, 325, 976, 112, 46, 156);
  const relief = Math.max(background, islands * (.46 + hills + .34 * noise(x, z, 36, seed + 91)),
    ridgeLine * (.16 + .70 * hills + .42 * noise(x, z, 17, seed + 3)) + spires);
  const surface = .76 + 1.1 * broad + .42 * fine + relief;
  if (surface <= 4) return surface;
  const bedding = (broad - .5) * 1.3 + (fold - .5) * .8;
  const thickness = .56 + .48 * broad;
  const joint = Math.max(0, .28 - Math.abs(fine - .5)) * 2.4;
  const ledge = Math.floor((surface - 4 - bedding + .38 * fine) / thickness);
  return Math.max(4, 4 + bedding + ledge * thickness - joint);
}

function rawBaseHeight(x: number, z: number, seed: number) {
  const distanceSquared = (x - 10) ** 2 + (z - 8) ** 2;
  if (distanceSquared >= 350 ** 2) {
    return Math.round(horizonHeight(x, z, seed, Math.sqrt(distanceSquared)) / pitch) * pitch;
  }
  const wx = x + lagoonProfileWarpMeters * (2 * noise(x, z, 73, seed + 301) - 1)
    + 1.25 * (2 * noise(x, z, 17, seed + 307) - 1);
  const wz = z + lagoonProfileWarpMeters * (2 * noise(x, z, 83, seed + 503) - 1)
    + 1.25 * (2 * noise(x, z, 19, seed + 509) - 1);
  const joints = 2 * noise(wx, wz, 15, seed + 701) - 1;
  const chips = 2 * noise(wx, wz, 4.5, seed + 709) - 1;
  const shelfNoise = 2 * noise(wx, wz, 43, seed + 809) - 1;
  let surface = .875 + .75 * noise(x, z, 19, seed) + .25 * noise(x, z, 3.5, seed + 97);
  for (const { profile, x, z, rx, rz, datum, cos, sin, reach, inlets } of islands) {
    const dx = wx - x, dz = wz - z;
    if (Math.abs(dx) >= reach || Math.abs(dz) >= reach) continue;
    let across = (cos * dx + sin * dz) / rx;
    let along = (-sin * dx + cos * dz) / rz;
    across += .18 * Math.sin(2.4 * along + profile.phase);
    along += .14 * Math.sin(2.8 * across - profile.phase);
    const angle = Math.atan2(along, across);
    const main = (Math.abs(across) ** profile.power + Math.abs(along) ** profile.power) ** (1 / profile.power);
    const firstLobe = Math.hypot((across - .62) / .72, (along + .27) / .64);
    const secondLobe = Math.hypot((across + .43) / .65, (along - .55) / .66);
    let radius = Math.min(main, firstLobe, secondLobe)
      / (1 + .12 * Math.sin(3 * angle + profile.phase) + .07 * Math.cos(5 * angle - profile.phase))
      + .10 * joints + .035 * chips;
    for (const cut of inlets) radius += inletDepth(wx, wz, cut);
    const inland = 1 - radius;
    if (inland > .07) {
      // Joints offset the bedding and make the angular lobes vary across the profile.
      let layer = 0;
      while (layer < profile.thresholds.length && inland >= profile.thresholds[layer]) layer++;
      surface = Math.max(surface, datum + profile.levels[layer] * pitch);
    } else if (inland > 0) {
      surface = Math.max(surface, datum + .125 + .375 * smoothstep(0, .07, inland));
    } else {
      const distance = -inland * Math.min(rx, rz);
      const shelf = profile.shelf * (1 + .18 * shelfNoise);
      const seabed = .125 - 1.625 * smoothstep(0, shelf, distance) - 3.7 * smoothstep(shelf, shelf + 30, distance);
      surface = Math.max(surface, datum + seabed);
    }
  }
  if (distanceSquared > 250 ** 2) {
    const distance = Math.sqrt(distanceSquared);
    const blend = smoothstep(250, 350, distance);
    surface += blend * (horizonHeight(x, z, seed, distance) - surface);
  }
  return Math.round(surface / pitch) * pitch;
}

export interface LagoonTerrain {
  placementSurface(x: number, z: number): number;
  placementRockTile(x: number, z: number): boolean;
  baseHeight(x: number, z: number): number;
  rockColumn(x: number, z: number): readonly RockSpan[] | undefined;
  rockTile(tileX: number, tileZ: number): boolean;
  surface(x: number, z: number): number;
}

let cached: { seed: number; terrain: LagoonTerrain } | undefined;

export function lagoonTerrain(seed: number): LagoonTerrain {
  if (cached?.seed === seed) return cached.terrain;
  const height = (x: number, z: number) => rawBaseHeight(x, z, seed);
  const rocks = buildLagoonRocks(height, (x, z, salt) => noiseCorner(x, z, seed + salt));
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
  cached = { seed, terrain };
  return terrain;
}

export function lagoonHeight(x: number, z: number, seed: number) {
  const center = (value: number) => (Math.floor(value / pitch) + .5) * pitch;
  return lagoonTerrain(seed).surface(center(x), center(z));
}

export function encodeLagoonTerrain(seed: number) {
  const terrain = lagoonTerrain(seed);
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
