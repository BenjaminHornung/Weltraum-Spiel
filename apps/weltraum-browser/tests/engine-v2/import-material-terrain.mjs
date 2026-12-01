// Usage: node tests/engine-v2/import-material-terrain.mjs path/to/Hestia_Biome_01_Wuestenebene.zip
// Reads only archive data. The conversion retains each native height and every supplied material transition.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { crc32, gzipSync, inflateRawSync, inflateSync } from "node:zlib";

function entry(zip, name) {
  const end = zip.lastIndexOf(Buffer.from([0x50, 0x4b, 5, 6]));
  assert.ok(end >= 0);
  let p = zip.readUInt32LE(end + 16);
  while (zip.readUInt32LE(p) === 0x02014b50) {
    const n = zip.readUInt16LE(p + 28);
    if (zip.toString("utf8", p + 46, p + 46 + n) === name) {
      const header = zip.readUInt32LE(p + 42), method = zip.readUInt16LE(p + 10);
      const start = header + 30 + zip.readUInt16LE(header + 26) + zip.readUInt16LE(header + 28);
      const packed = zip.subarray(start, start + zip.readUInt32LE(p + 20));
      assert.ok(method === 8 || method === 0);
      const raw = method === 8 ? inflateRawSync(packed) : packed;
      assert.equal(raw.length, zip.readUInt32LE(p + 24));
      assert.equal(crc32(raw), zip.readUInt32LE(p + 16));
      return raw;
    }
    p += 46 + n + zip.readUInt16LE(p + 30) + zip.readUInt16LE(p + 32);
  }
  throw Error("Archive entry missing: " + name);
}

const zip = readFileSync(process.argv[2]);
const read = name => entry(zip, "hestia_biomes/generated/desert/terrain/" + name);
const digest = data => createHash("sha256").update(data).digest("hex");
const native = read("heightfield_0125m.npz");
const manifest = JSON.parse(read("terrain_manifest.json"));
assert.equal(digest(native), manifest.native_heightfield.file_sha256);
const heightFile = entry(native, "height_q.npy");
const header = heightFile.toString("ascii", 10, 10 + heightFile.readUInt16LE(8));
assert.match(header, /'descr': '<u2'/);
assert.match(header, /'fortran_order': False/);
const [rows, width] = manifest.native_heightfield.shape_zx;
assert.ok(header.includes(`(${rows}, ${width})`));
const heights = heightFile.subarray(10 + heightFile.readUInt16LE(8));
assert.equal(heights.length, width * rows * 2);
assert.ok(width <= 65535);
const rowOffsets = [0], heightRuns = [];
for (let z = 0; z < rows; z++) {
  for (let x = 0; x < width; x++) {
    const i = 2 * (z * width + x), h = heights.readUInt16LE(i);
    if (x + 1 === width || heights.readUInt16LE(i + 2) !== h) heightRuns.push(((x + 1) << 16 | h) >>> 0);
  }
  rowOffsets.push(heightRuns.length);
}

const manifests = ["patch_01", "cube_64", "patch_02", "patch_03"].map(n => JSON.parse(read(n + ".manifest.json")));
const minimum = [0, 1, 2].map(a => Math.min(...manifests.map(m => m.origin_cell_xyz[a])));
const maximum = [0, 1, 2].map(a => Math.max(...manifests.map(m => m.origin_cell_xyz[a] + m.dimensions_cells_xyz[a])));
const [nx, ny, nz] = maximum.map((v, a) => v - minimum[a]);
const unknown = 255, columns = Buffer.alloc(nx * ny * nz, unknown);
for (const m of manifests) {
  const pack = read(m.pack_file), [bxCount, byCount, bzCount] = m.block_grid_xyz;
  assert.equal(digest(pack), m.pack_sha256);
  assert.equal(pack.toString("ascii", 0, 8), "HVPACK1\0");
  assert.equal(pack.readUInt16LE(8), 1);
  assert.equal(pack.readUInt16LE(10), 16);
  assert.equal(pack.readUInt32LE(12), 24);
  assert.equal(pack.readDoubleLE(16), .125);
  assert.deepEqual([24, 28, 32].map(i => pack.readInt32LE(i)), m.origin_cell_xyz);
  assert.deepEqual([36, 40, 44].map(i => pack.readUInt32LE(i)), m.block_grid_xyz);
  const [ox, oy, oz] = m.origin_cell_xyz.map((v, a) => v - minimum[a]);
  const denseDigest = createHash("sha256"), solids = new Map();
  for (let bz = 0; bz < bzCount; bz++) for (let by = 0; by < byCount; by++) for (let bx = 0; bx < bxCount; bx++) {
    const rec = 64 + 24 * (bx + bxCount * (by + byCount * bz));
    const offset = Number(pack.readBigUInt64LE(rec)), size = pack.readUInt32LE(rec + 8);
    const codec = pack[rec + 12], id = pack[rec + 13];
    assert.ok(codec === 0 || codec === 1);
    let block;
    if (codec === 1) block = inflateSync(pack.subarray(offset, offset + size), { maxOutputLength: 4096 });
    else {
      if (!solids.has(id)) solids.set(id, Buffer.alloc(4096, id));
      block = solids.get(id);
    }
    assert.equal(block.length, 4096);
    assert.equal(crc32(block), pack.readUInt32LE(rec + 16));
    denseDigest.update(block);
    for (let z = 0; z < 16; z++) for (let x = 0; x < 16; x++) {
      const col = ny * (ox + bx * 16 + x + nx * (oz + bz * 16 + z)) + oy + by * 16;
      for (let y = 0; y < 16; y++) {
        const mat = block[x + 16 * y + 256 * z];
        if (mat !== 0 && mat !== 1 && mat !== 3) throw Error("Unmapped source material " + mat);
        if (columns[col + y] !== unknown && columns[col + y] !== mat) throw Error("Conflicting overlapping blocks");
        columns[col + y] = mat;
      }
    }
  }
  assert.equal(denseDigest.digest("hex"), m.dense_block_sequence_sha256);
}
const offsets = [0], runs = [];
for (let col = 0; col < nx * nz; col++) {
  let top = -1;
  for (let y = 0; y < ny; y++) {
    const id = columns[col * ny + y];
    if (id !== unknown && id !== 0) top = y + 1;
    if (y + 1 === ny || columns[col * ny + y + 1] !== id) runs.push((y + 1) * 256 + id);
  }
  offsets.push(runs.length);
  const x = minimum[0] + col % nx, z = minimum[2] + Math.floor(col / nx);
  assert.equal(heights.readUInt16LE(2 * (x + width * z)), minimum[1] + top);
}

// Header and four uint32 little-endian arrays; geometry and coordinate units are in the profile.
const words = [0x31524654, width, rows, nx, ny, nz, ...minimum, rowOffsets.length, heightRuns.length, offsets.length, runs.length];
const parts = [words, rowOffsets, heightRuns, offsets, runs].map(a => {
  const buf = Buffer.alloc(a.length * 4);
  for (let i = 0; i < a.length; i++) buf.writeUInt32LE(a[i], i * 4);
  return buf;
});
const output = gzipSync(Buffer.concat(parts), { level: 9 });
const target = process.argv[3] ?? new URL("../../src/engine-v2/terrains/wueste-blocks.bin", import.meta.url);
writeFileSync(target, output);
console.log({ sha256: digest(output), fileBytes: output.length, heightRuns: heightRuns.length, materialRuns: runs.length, minimum, maximum });
