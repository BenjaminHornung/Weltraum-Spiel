import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { buildLandscape } from "../../src/engine-v2/lagoonLandscape.ts";
import { encodeLagoonTerrain, lagoonDefaultSeed, lagoonTerrain, lagoonWaterY } from "../../src/engine-v2/lagoonTerrain.ts";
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

function checkTerraceRun(terrain, name, axis, fixed, from, to) {
  const heightAt = value => axis === "x" ? terrain.surface(value, fixed) : terrain.surface(fixed, value);
  let runStart = from, previous = heightAt(from), maxRun = 0;
  for (let value = from + pitch; value <= to; value += pitch) {
    const height = heightAt(value);
    if (height !== previous) {
      maxRun = Math.max(maxRun, value - runStart);
      runStart = value;
      previous = height;
    }
  }
  maxRun = Math.max(maxRun, to + pitch - runStart);
  assert.ok(maxRun <= 12, `${name} has a continuous terrace ${maxRun.toFixed(3)} m long`);
  return { name, axis, fixed, maxFlatRunMeters: maxRun };
}

function checkFarRelief(terrain) {
  const samples = {
    rightRidge: terrain.baseHeight(164, 551),
    leftRidge: terrain.baseHeight(-303, 650),
    ridgeSaddle: terrain.baseHeight(-75, 595),
    rightBench: terrain.baseHeight(82, 490),
    leftBench: terrain.baseHeight(-265, 600),
    farLeftIsland: terrain.baseHeight(-180, 936),
    farRightIsland: terrain.baseHeight(325, 976),
    farSaddle: terrain.baseHeight(60, 956),
  };
  assert.ok(samples.rightRidge > samples.ridgeSaddle + 50, "The right ridge must stay a separate depth shape");
  assert.ok(samples.leftRidge > samples.ridgeSaddle + 40, "The left ridge must stay a separate depth shape");
  assert.ok(samples.rightBench > samples.ridgeSaddle + 20 && samples.rightBench < samples.rightRidge,
    "The right ridge needs a lower lofted bench");
  assert.ok(samples.leftBench > samples.ridgeSaddle + 10 && samples.leftBench < samples.leftRidge,
    "The left ridge needs a lower lofted bench");
  assert.ok(samples.farLeftIsland > samples.farSaddle + 100, "The far-left island must remain separated behind the ridge");
  assert.ok(samples.farRightIsland > samples.farSaddle + 100, "The far-right island must remain separated behind the ridge");
  return samples;
}

// Counts and exact air intervals from the accepted ground package. Its default
// seed reconstructs the archived 326306-byte occupancy packet byte-for-byte.
function checkOriginalOverhangs(terrain, seed) {
  const regions = { near: 0, right: 0, middle: 0, core: 0 };
  const digest = createHash("sha256");
  for (let z = -128; z < 768; z++) {
    for (let x = -320; x < 800; x++) {
      const wx = worldCenter(x), wz = worldCenter(z);
      const spans = terrain.rockColumn(wx, wz);
      if (!spans) continue;
      let top = terrain.baseHeight(wx, wz) / pitch, hasGap = false;
      for (const span of spans) {
        const bottom = span.bottom / pitch;
        if (top < bottom) {
          digest.update(`${x},${z},${top},${bottom};`);
          hasGap = true;
        }
        top = span.top / pitch;
      }
      if (!hasGap) continue;
      regions.near++;
      if (x >= -200 && x < -64 && z >= 272 && z < 304) regions.right++;
      if (x >= 40 && x < 168 && z >= 384 && z < 432) regions.middle++;
      if (x >= 0 && x < width && z >= 0 && z < width) regions.core++;
    }
  }
  const reference = seed === lagoonDefaultSeed;
  assert.deepEqual(regions, reference ? { near: 14259, right: 45, middle: 93, core: 5481 }
    : { near: 15210, right: 373, middle: 104, core: 6000 });
  assert.equal(digest.digest("hex"), reference ? "e41bd9550bb0e714484adfbb9c0f8e158e27e62e51c7c21c95a1d8813c0b7cae"
    : "e0945af3228ab6cfe2057b06a5270c6d2d66fac8b9980cff83a440fdafd7b173", "A historical gap moved or changed depth");
  return regions;
}

function checkWallOutline(terrain, x0, x1, z0, z1, elevation) {
  function isolatedFaces(surface) {
    const filled = (x, z) => surface(worldCenter(x), worldCenter(z)) > elevation;
    let count = 0;
    for (let z = z0; z < z1; z++) {
      for (let x = x0; x < x1; x++) {
        for (const [dx, dz] of [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
          const face = (px, pz) => filled(px, pz) && !filled(px + dx, pz + dz);
          if (face(x, z) && !face(x + dz, z + dx) && !face(x - dz, z - dx)) count++;
        }
      }
    }
    return count;
  }
  const original = isolatedFaces(terrain.placementSurface), current = isolatedFaces(terrain.surface);
  assert.ok(current < original, "Single-voxel risers should merge into wider cliff faces");
  return { elevation, original, current };
}

function checkCentralWall(terrain, world, occupancy, seed) {
  const reference = seed === lagoonDefaultSeed, z = 48.0625;
  const [x, oldGround, top] = reference ? [11.6875, 7.875, 8.125] : [19.0625, 5.75, 7.125];
  const [cutX, oldLip, lip] = reference ? [18.0625, 7.125, 5.75] : [7.8125, 8.125, 7.875];
  const cell = meters => Math.floor(meters / pitch);
  const solid = (wx, y) => Boolean(occupancy[columnByte(cell(wx), y, cell(z))] & (1 << (y & 7)));
  assert.equal(terrain.placementSurface(x, z), oldGround);
  assert.equal(terrain.placementSurface(cutX, z), oldLip);
  assert.equal(terrain.surface(x, z), top);
  assert.equal(terrain.surface(cutX, z), lip);
  for (let y = cell(oldGround); y < cell(top); y++) assert.ok(solid(x, y), "The new ledge must be filled from below");
  assert.ok(solid(cutX, cell(lip) - 1));
  for (let y = cell(lip); y < height; y++) assert.ok(!solid(cutX, y), "The new cut must open to the sky");
  const y = cell(top) - 1;
  world.submit_sphere(cell(x), y, cell(z), 1, 0);
  world.step();
  readChanges(world, occupancy);
  assert.equal(solid(x, y), false, "A normal blast must remove the grounded stone");
  return [cell(x), y, cell(z)];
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
    let terraceProfiles;
    let farRelief;
    const reliefBlastCell = checkCentralWall(terrain, world, occupancy, seed);
    const overhangColumns = checkOriginalOverhangs(terrain, seed);
    if (seed === lagoonDefaultSeed) {
      console.log({ rightWallOutline: checkWallOutline(terrain, -200, -64, 272, 304, 9),
        middleWallOutline: checkWallOutline(terrain, 40, 168, 384, 432, 6.25) });
      terraceProfiles = [
        checkTerraceRun(terrain, "east shore", "x", 4.0625, .0625, 69.9375),
        checkTerraceRun(terrain, "camera-hit right wall", "x", 35.9375, -15.9375, -5.0625),
        checkTerraceRun(terrain, "upper right wall", "x", 36.4375, -28.9375, -5.0625),
        checkTerraceRun(terrain, "screen-right shelf", "z", -17.8125, 24.0625, 46.9375),
        checkTerraceRun(terrain, "middle island", "x", 52.0625, -19.9375, 41.9375),
      ];
      for (const z of [50.0625, 52.0625]) {
        for (let x = 5.0625; x <= 21.0625; x += pitch) {
          assert.ok(terrain.surface(x, z) >= lagoonWaterY + 2, `The middle shelf has a deep cut at ${x}, ${z}`);
        }
      }
      farRelief = checkFarRelief(terrain);
      checkExteriorLedge(terrain);
      const [x, y, z] = overhang;
      world.submit_sphere(x, y, z, 1, 0);
      world.step();
      readChanges(world, occupancy);
      assert.equal(occupancy[columnByte(x, y, z)] & (1 << (y & 7)), 0,
        "The normal edit must remove the projecting rock cell");
    }
    console.log({ seed, columns: columnCount, rockSpanBytes: data.length - columnCount, overhangColumns, terraceProfiles, farRelief, reliefBlastCell });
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
