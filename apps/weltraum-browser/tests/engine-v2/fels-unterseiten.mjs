import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { World, initSync } from "../../public/engine-v2/simd/hestia_core.js";
import { encodeLagoonTerrain, lagoonDefaultSeed } from "../../src/engine-v2/lagoonTerrain.ts";

const [basisPath, rejectedPath] = process.argv.slice(2);
assert(basisPath, "Aufruf: node fels-unterseiten.mjs BASIS.bin [VERWORFEN.bin]");
initSync({ module: await readFile(new URL("../../public/engine-v2/simd/hestia_core_bg.wasm", import.meta.url)) });
const width = 512, height = 128;

// A downward-facing voxel face is a solid cell directly above air.
// Ignore y=0, where the underside of the entire world is exposed.
function inspect(data, basis) {
  const occupied = new Uint8Array(width * width * height);
  const world = World.lagoon(BigInt(lagoonDefaultSeed), data);
  const changes = world.take_changes();
  try {
    const keys = changes.block_keys(), bits = changes.block_bits();
    for (let b = 0; b < keys.length / 3; b++) {
      const [bx, by, bz] = keys.subarray(b * 3, b * 3 + 3);
      for (let z = 0; z < 16; z++) for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
        const index = x + 16 * (y + 16 * z);
        if (bits[b * 512 + (index >> 3)] & (1 << (index & 7))) {
          occupied[((bz * 16 + z) * width + bx * 16 + x) * height + by * 16 + y] = 1;
        }
      }
    }
  } finally { changes.free(); world.free(); }
  return measure(data, occupied, basis);
}

function measure(data, occupied, basis) {
  const faces = new Set(), columns = new Set();
  for (let column = 0; column < width * width; column++) {
    for (let y = 1; y < height; y++) {
      const i = column * height + y;
      if (occupied[i] && !occupied[i - 1]) { faces.add(i); columns.add(column); }
    }
  }
  return { faces, stats: { sha256: createHash("sha256").update(data).digest("hex"),
    columns: columns.size, downwardVoxelFaces: faces.size, squareMeters: faces.size * .125 ** 2,
    addedFacesSinceBasis: basis ? [...faces].filter(i => !basis.has(i)).length : 0 } };
}

const basis = inspect(await readFile(basisPath));
const current = inspect(encodeLagoonTerrain(lagoonDefaultSeed), basis.faces);
let rejected;
if (rejectedPath) {
  // The rejected archive includes floating rock. Read its column heights and
  // spans directly so the regression can measure geometry excluded by admission.
  const data = await readFile(rejectedPath);
  const columns = width * width;
  assert.equal(data.subarray(columns, columns + 4).toString("hex"), "4c474e01");
  assert.equal((data.length - columns - 4) % 6, 0);
  const occupied = new Uint8Array(columns * height);
  for (let column = 0; column < columns; column++) {
    assert.ok(data[column] <= height);
    occupied.fill(1, column * height, column * height + data[column]);
  }
  for (let offset = columns + 4; offset < data.length; offset += 6) {
    const column = data.readUInt32LE(offset), bottom = data[offset + 4], top = data[offset + 5];
    assert.ok(column < columns && data[column] <= bottom && bottom < top && top <= height);
    occupied.fill(1, column * height + bottom, column * height + top);
  }
  rejected = measure(data, occupied, basis.faces);
  assert.equal(rejected.stats.downwardVoxelFaces, 15924, "Archived rejected rock face count");
  assert.equal(rejected.stats.addedFacesSinceBasis, 10940, "Archived rejected additions");
  assert.throws(() => World.lagoon(BigInt(lagoonDefaultSeed), data).free(), /unstable initial geometry/);
}
console.log(JSON.stringify({ seed: lagoonDefaultSeed, basis: basis.stats, rejected: rejected?.stats, current: current.stats }, null, 2));
assert.equal(current.stats.addedFacesSinceBasis, 0, "Das Relief hat zusätzliche Unterseiten über Luft erzeugt.");
