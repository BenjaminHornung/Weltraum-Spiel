import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { buildLandscape } from "../../src/engine-v2/lagoonLandscape.ts";
import { encodeLagoonTerrain, lagoonDefaultSeed, lagoonTerrain } from "../../src/engine-v2/lagoonTerrain.ts";
import init, { World } from "../../public/engine-v2/simd/hestia_core.js";

const binary = new URL("../../public/engine-v2/simd/hestia_core_bg.wasm", import.meta.url);
await init({ module_or_path: await readFile(binary) });

const width = 512, height = 128, pitch = .125;
const columnCount = width * width;
const worldCenter = cell => (cell + .5) * pitch;
const columnByte = (x, y, z) => (x + width * z) * (height / 8) + (y >> 3);

function readChanges(world, volume = new Uint8Array(columnCount * height / 8)) {
  const snapshot = world.take_changes();
  try {
    const keys = snapshot.block_keys(), bits = snapshot.block_bits();
    for (let block = 0; block < keys.length / 3; block++) {
      const x0 = keys[block * 3] * 16, y0 = keys[block * 3 + 1] * 16, z0 = keys[block * 3 + 2] * 16;
      for (let z = 0; z < 16; z++) {
        for (let x = 0; x < 16; x++) {
          for (let y = 0; y < 16; y++) {
            const cell = x + 16 * (y + 16 * z);
            const bit = (bits[block * 512 + (cell >> 3)] >> (cell & 7)) & 1;
            const address = columnByte(x + x0, y + y0, z + z0);
            const shift = 1 << (y & 7);
            volume[address] = (volume[address] & ~shift) | (bit ? shift : 0);
          }
        }
      }
    }
    return volume;
  } finally {
    snapshot.free();
  }
}

function checkExteriorLedge(terrain) {
  // Use a real projecting rock on the 0.125 m collar, facing the core seam.
  let ledge;
  for (let p = 0; p < width && !ledge; p++) {
    for (const [x, z, face] of [[-1, p, 1], [width, p, 0], [p, -1, 5], [p, width, 4]]) {
      const worldX = worldCenter(x), worldZ = worldCenter(z);
      const base = terrain.baseHeight(worldX, worldZ);
      const span = terrain.rockColumn(worldX, worldZ)?.find(span => span.bottom >= base + 2 * pitch);
      if (span) {
        ledge = { x: x * pitch, z: z * pitch, base, face, ...span };
        break;
      }
    }
  }
  assert.ok(ledge, "The reference seed must project a supported rock over the exterior seam");
  const { x, z, base, face, bottom, top } = ledge;
  const landscape = buildLandscape(terrain, -5);
  const facesCore = face >= 4;
  const edgeX = face === 1 ? x + pitch : x, edgeZ = face === 5 ? z + pitch : z;
  let underside = false, lip = false, filledGap = false;
  for (const { faces } of landscape.chunks.values()) {
    for (let i = 0; i < faces.length; i += 6) {
      const px = faces[i], y = faces[i + 1], pz = faces[i + 2], direction = faces[i + 3];
      if (direction === 2 && px === x && pz === z && y === bottom) underside = true;
      if (direction !== face || px !== edgeX || pz !== edgeZ) continue;
      const rise = faces[i + (facesCore ? 5 : 4)];
      if (y === bottom && y + rise === top) lip = true;
      if (y < bottom && y + rise > base) filledGap = true;
    }
  }
  assert.ok(underside && lip, "Exterior draw and shadow buffer lost the seam ledge faces");
  assert.equal(filledGap, false, "The seam wall must leave the ledge undercut open");
}

let previous;
for (const seed of [lagoonDefaultSeed, 781346]) {
  const data = encodeLagoonTerrain(seed);
  assert.deepEqual(data, encodeLagoonTerrain(seed));
  if (previous) assert.notDeepEqual(data, previous);
  previous = data;
  const terrain = lagoonTerrain(seed);
  const world = World.lagoon(BigInt(seed), data);
  try {
    const expected = new Uint8Array(columnCount * height / 8);
    let overhang;
    for (let z = 0; z < width; z++) {
      for (let x = 0; x < width; x++) {
        const wx = worldCenter(x), wz = worldCenter(z);
        const ground = terrain.baseHeight(wx, wz) / pitch;
        for (let y = 0; y < ground; y++) expected[columnByte(x, y, z)] |= 1 << (y & 7);
        for (const span of terrain.rockColumn(wx, wz) ?? []) {
          const bottom = span.bottom / pitch, top = span.top / pitch;
          for (let y = bottom; y < top; y++) expected[columnByte(x, y, z)] |= 1 << (y & 7);
          if (!overhang && bottom >= ground + 2) overhang = [x, bottom, z];
        }
      }
    }
    const occupancy = readChanges(world);
    assert.ok(Buffer.from(occupancy.buffer, occupancy.byteOffset, occupancy.byteLength).equals(expected),
      "Core cells must match the sampled ground, rock and air");
    assert.ok(overhang, "A height-only terrain could fill every column down to the ground");
    if (seed === lagoonDefaultSeed) {
      checkExteriorLedge(terrain);
      const [x, y, z] = overhang;
      world.submit_sphere(x, y, z, 1, 0);
      world.step();
      readChanges(world, occupancy);
      assert.equal(occupancy[columnByte(x, y, z)] & (1 << (y & 7)), 0,
        "The normal edit must remove the projecting rock cell");
    }
    console.log({ seed, columns: columnCount, rockSpanBytes: data.length - columnCount });
  } finally {
    world.free();
  }
}

const legacy = new Uint8Array(columnCount);
legacy[16 + width * 16] = 2;
const legacyWorld = World.lagoon(BigInt(lagoonDefaultSeed), legacy);
try {
  assert.equal(readChanges(legacyWorld)[columnByte(16, 0, 16)], 0b11, "Bare heightmaps still load");
} finally {
  legacyWorld.free();
}
