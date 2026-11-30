// Metres in world space. Sample at the centre of a cell for the core heightmap.
export const lagoonWaterY = 3;
export const lagoonDefaultSeed = 17845293;
const pitch = 0.125;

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

function mound(x: number, z: number, cx: number, cz: number, rx: number, rz: number, height: number) {
  const dx = (x-cx)/rx, dz = (z-cz)/rz;
  const inland = Math.max(0, 1 - dx*dx - dz*dz);
  return height * inland * inland;
}

export function lagoonHeight(x: number, z: number, seed: number) {
  const broad = noise(x, z, 19, seed);
  const fine = noise(x, z, 3.5, seed + 97);
  const fold = noise(x, z, 8, seed + 173);
  const sx = x + (broad - 0.5)*9 + (fold - 0.5)*4;
  const sz = z + (fine - 0.5)*2.6 + (fold - 0.5)*5;
  let relief = Math.max(
    mound(sx, sz, 32, 4, 34, 28, 7.5),
    mound(sx, sz, 11, 53, 19, 17, 7.2),
    mound(sx, sz, -25, 42, 37, 39, 16),
    mound(sx, sz, 67, 92, 26, 31, 12),
    mound(sx, sz, -64, 129, 52, 36, 22));
  const distance = Math.hypot(x - 10, z - 8);
  if (distance > 75) {
    const hills = noise(x, z, 124, seed + 718) * 0.75 + noise(x, z, 48, seed + 81)*0.25;
    const ridge = Math.max(0, hills - 0.46);
    const channel = Math.min(1, Math.abs(Math.sin(x/78 + z/152 + hills))*1.6);
    relief = Math.max(relief, ridge * ridge * channel*channel * Math.min(320, (distance - 75)*0.82));
    // A broken ridge on the horizon, with narrow peaks above the forest.
    const ridgeLine = mound(x,z,155,540,225,108,108) + mound(x,z,-303,650,250,180,153);
    const spires = mound(x, z, 179, 553, 14, 22, 39) + mound(x, z, 152, 547, 8, 15, 51);
    const outerIslands = mound(x, z, -145, 995, 146, 81, 182) + mound(x, z, 291, 994, 137, 95, 210);
    relief = Math.max(relief, outerIslands * (0.46 + hills + 0.34*noise(x,z,36,seed+91)));
    relief = Math.max(relief, ridgeLine * (0.16 + 0.70*hills + 0.42*noise(x,z,17,seed+3)) + spires);
  }
  // Broken limestone shelves sit just below the water between the beaches.
  const reef = mound(sx, sz, 8, 27, 13, 5, 0.94) + mound(sx, sz, -9, 32, 7, 13, 1.08);
  const reefShelf = Math.round(reef * (0.65 + 1.45*fold) * 4) / 4;
  const sand = 0.76 + 1.1*broad + 0.42*fine + reefShelf;
  let surface = sand + relief;
  if (surface > 4) {
    // Bedding dips across each outcrop. Joints break the exposed lip into shorter ledges.
    const bedding = (broad - .5)*1.3 + (fold - .5)*.8;
    const thickness = .56 + .48*broad;
    const joint = Math.max(0, .28 - Math.abs(fine - .5)) * 2.4;
    const ledge = Math.floor((surface - 4 - bedding + .38*fine) / thickness);
    surface = Math.max(4, 4 + bedding + ledge*thickness - joint);
  }
  return Math.max(pitch, Math.round(surface/pitch)*pitch);
}

export function lagoonHeightmap(seed: number) {
  const heights = new Uint8Array(512 * 512);
  for (let z = 0; z < 512; z++) {
    for (let x = 0; x < 512; x++) {
      heights[x + z * 512] = Math.round(lagoonHeight((x+0.5)*pitch, (z+0.5)*pitch, seed)/pitch);
    }
  }
  return heights;
}
