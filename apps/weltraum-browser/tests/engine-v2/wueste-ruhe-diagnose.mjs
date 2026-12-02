import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";
import profile from "../../src/engine-v2/terrains/wueste-profile.json" with { type: "json" };
import site from "../../src/engine-v2/terrains/wueste-site.json" with { type: "json" };
import { coreMaterialColumns, loadTerrainProfileAssets } from "../../src/engine-v2/terrains/materialTerrain.ts";

const app = fileURLToPath(new URL("../../", import.meta.url));
const root = path.resolve(app, "../..");
assert.ok(process.argv[2], "Pass a fresh output directory and optionally render");
const out = path.resolve(process.argv[2]);
const render = process.argv[3] === "render";
const git = (rev, file) => execFileSync("git", ["show", rev + ":" + file], { cwd: root, maxBuffer: 12 * 2 ** 20 });
await mkdir(out, { recursive: true });
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const binary = "apps/weltraum-browser/public/engine-v2/simd/hestia_core";
const specs = [["integration", "a78e2053"], ["abnahme", "8b33c042"]];
await loadTerrainProfileAssets(profile, async url => new Uint8Array(await readFile(url)).buffer);
const { offsets, runs } = coreMaterialColumns(profile);

function mapChecksum(map) {
  const hash = createHash("sha256");
  for (const [key, data] of [...map].sort(([a], [b]) => a.localeCompare(b))) hash.update(key).update(data);
  return hash.digest("hex");
}

const states = [];
for (const [name, revision] of specs) {
  const wasm = git(revision, binary + "_bg.wasm");
  const core = await import("data:text/javascript;base64," + git(revision, binary + ".js").toString("base64"));
  await core.default({ module_or_path: wasm });
  const palette = Uint8Array.of(0, core.World.material_id("stone"), 0, core.World.material_id("sand"));
  const world = core.World.material_columns(BigInt(site.defaultSeed), offsets, runs, palette);
  const blocks = new Map(), mats = new Map(), bodies = new Map();
  const events = [], check = [];
  function publish(step) {
    const change = world.take_changes();
    const keys = change.block_keys(), bits = change.block_bits();
    const materialKeys = change.material_block_keys(), starts = change.material_block_offsets(), values = change.material_block_values();
    const ids = change.body_ids(), origins = change.body_origins(), offsets = change.body_offsets();
    const cells = change.body_cells(), materials = change.body_materials(), removed = change.removed_ids();
    const particles = change.particle_cell_counts();
    for (let i = 0; i < keys.length / 3; i++) {
      const key = keys.subarray(i * 3, i * 3 + 3).join(",");
      const block = bits.subarray(i * 512, (i + 1) * 512);
      if (block.some(Boolean)) {
        blocks.set(key, block.slice());
      } else {
        blocks.delete(key);
        mats.delete(key);
      }
    }
    for (let i = 0; i < materialKeys.length / 3; i++) {
      mats.set(materialKeys.subarray(i * 3, i * 3 + 3).join(","), values.slice(starts[i], starts[i + 1]));
    }
    for (const id of removed) bodies.delete(id);
    for (const [i, id] of ids.entries()) {
      bodies.set(id, { origin: [...origins.subarray(i * 3, i * 3 + 3)],
        cells: [...cells.subarray(offsets[i] * 3, offsets[i + 1] * 3)],
        materials: [...materials.subarray(offsets[i], offsets[i + 1])] });
    }
    if (step && (keys.length || materialKeys.length || ids.length || removed.length || particles.length)) {
      events.push({ step, blocks: keys.length / 3, materials: materialKeys.length / 3,
        movedIn: [...ids], movedOut: [...removed], particles: [...particles] });
    }
    change.free();
  }
  publish(0);
  for (let step = 1; step <= 387; step++) {
    const report = JSON.parse(world.step());
    publish(step);
    if (![341, 342, 384, 387].includes(step)) continue;
    const snapshot = world.bodies();
    const ids = snapshot.ids(), poses = snapshot.poses(), sleeping = snapshot.sleeping();
    const bodyRows = [...ids].map((id, i) => ({
      id, pose: [...poses.subarray(i * 7, i * 7 + 7)], sleeping: sleeping[i], ...bodies.get(id),
    }));
    check.push({ step, terrain: report.terrainCells, body: report.bodyCells, particle: report.particleCells,
      lost: report.implicitLostCellsTotal, awake: report.activeBodies,
      blocks: mapChecksum(blocks), materials: mapChecksum(mats), bodyRows });
    snapshot.free();
  }
  world.free();
  states.push({ name, wasm: sha(wasm), check, events, blocks, mats });
}
const [a, b] = states;
const changed = [];
for (const key of new Set([...a.blocks.keys(), ...b.blocks.keys(), ...a.mats.keys(), ...b.mats.keys()])) {
  const before = a.blocks.get(key), after = b.blocks.get(key);
  const materialsBefore = a.mats.get(key), materialsAfter = b.mats.get(key);
  if ((before && sha(before)) === (after && sha(after)) &&
    (materialsBefore && sha(materialsBefore)) === (materialsAfter && sha(materialsAfter))) continue;
  const [x, y, z] = key.split(",").map(Number);
  for (let i = 0; i < 4096; i++) {
    const bit = 1 << (i % 8);
    const occA = Boolean(before?.[Math.floor(i / 8)] & bit), occB = Boolean(after?.[Math.floor(i / 8)] & bit);
    if (!occA && !occB) continue;
    const matA = materialsBefore?.[materialsBefore.length === 1 ? 0 : i];
    const matB = materialsAfter?.[materialsAfter.length === 1 ? 0 : i];
    if (occA !== occB || matA !== matB) {
      changed.push({ cell: [16 * x + i % 16, 16 * y + (i >> 4) % 16, 16 * z + (i >> 8)], occA, occB, matA, matB });
    }
  }
}

const write = (name, data) => writeFile(path.join(out, name), JSON.stringify(data, null, 2) + "\n", { flag: "wx" });
const require = createRequire(import.meta.url);
const { PNG } = require(path.join(path.dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
const docs = "docs/hestia/engine-v2/";
const oldCase = "wueste-Wüste-patch-02-Q2-1920x1080/";
const captures = [
  ["a78e2053", docs + "integration-2/rohdaten/wueste/" + oldCase],
  ["8b33c042", docs + "phase-4/harte-grenzen/rohdaten/referenzen/g6-abnahme/browser/" + oldCase],
];
function imageDiff(left, right) {
  const x = PNG.sync.read(left), y = PNG.sync.read(right);
  assert.deepEqual([x.width, x.height], [y.width, y.height]);
  const pixels = [];
  for (let i = 0; i < x.width * x.height; i++) {
    if (x.data.readUInt32LE(i * 4) !== y.data.readUInt32LE(i * 4)) pixels.push(i);
  }
  return pixels;
}
async function archivedPng(revision, file) {
  const blob = git(revision, file);
  const pointer = blob.toString().match(/^version https:\/\/git-lfs\.github\.com\/spec\/v1\noid sha256:([a-f0-9]{64})\nsize (\d+)\n$/);
  if (!pointer) return blob;
  const png = await readFile(path.join(root, file));
  assert.equal(sha(png), pointer[1], file);
  assert.equal(png.length, Number(pointer[2]), file);
  return png;
}
const archived = await Promise.all(captures.map(async ([rev, file]) => ({
  recording: JSON.parse(git(rev, file + "ruhe.json")),
  a: await archivedPng(rev, file + "ruhe-a.png"),
  b: await archivedPng(rev, file + "ruhe-b.png"),
})));
const archivedPixels = imageDiff(archived[0].a, archived[1].a);
assert.equal(archivedPixels.length, 176);
assert.deepEqual(archivedPixels, imageDiff(archived[0].b, archived[1].b));
assert(archived.every(({ a, b }) => imageDiff(a, b).length === 0));
await write("geometrie.json", {
  captures: archived.map(({ recording }) => ({ a: recording.a, b: recording.b })),
  scenes: states.map(({ name, wasm, check, events }) => ({ name, wasm, check, events })),
  cells: changed, historicalPixels: archivedPixels.map(i => [i % 1920, Math.floor(i / 1920)]),
});

if (render) await reproduce();

async function reproduce() {
  const wsp = execFileSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], { cwd: app, encoding: "utf8" }).trim();
  const lock = path.join(path.dirname(wsp), ".hestia-engine-v2-2.1-measure.lock");
  const guard = spawn("powershell.exe", ["-NoProfile", "-NonInteractive", "-File", path.join(app, "tests/engine-v2/host.ps1"),
    "-RunnerPid", String(process.pid), "-MainsLock", lock], { windowsHide: true });
  let server, browser, guardFailure;
  try {
    await new Promise((resolve, reject) => {
      guard.stdout.on("data", data => { if (/^AC\s*$/m.test(String(data))) resolve(); });
      guard.once("error", reject);
      guard.once("exit", code => {
        guardFailure = new Error("Host monitor exited " + code);
        reject(guardFailure);
      });
    });
    server = await createServer({ root: app, configFile: false, cacheDir: path.join(app, "node_modules/.vite-comparison"),
      optimizeDeps: { noDiscovery: true, include: ["three"] }, server: { host: "127.0.0.1", port: 0, watch: null, hmr: false } });
    await server.listen();
    browser = await chromium.launch({ executablePath: process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
      headless: false, chromiumSandbox: true, ignoreDefaultArgs: ["--enable-unsafe-swiftshader"],
      args: ["--enable-webgpu-developer-features", "--force-high-performance-gpu"] });
    const output = {};
    for (const [name, ground, bodies] of [["alt", a, a], ["neu", b, b], ["nur-koerper", a, b], ["nur-gelaende", b, a]]) {
      const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
      try {
        await page.route("**/ruhe-kontrolle", route => route.fulfill({ contentType: "text/html",
          body: "<!doctype html><style>body{margin:0}canvas{width:1920px;height:1080px;display:block}</style><canvas></canvas>" }));
        await page.goto("http://127.0.0.1:" + server.httpServer.address().port + "/ruhe-kontrolle");
        await page.bringToFront();
        const fixture = { ground: terrainPacket(ground), bodies: bodies.check.at(-1).bodyRows, seed: site.defaultSeed };
        const frame = await page.evaluate(async ({ ground, bodies, seed }) => {
          const { createRenderer } = await import("/src/engine-v2/renderer.ts");
          const { TerrainProjection } = await import("/src/engine-v2/terrain.ts");
          const { initialView } = await import("/src/engine-v2/camera.ts");
          const canvas = document.querySelector("canvas");
          let fatal;
          const renderer = await createRenderer(canvas, true, error => { fatal = error; }, "high-performance", false,
            { quality: 2, queueLimit: 2 }, seed, "wueste");
          const decode = bytes => Uint8Array.from(atob(bytes), v => v.charCodeAt(0));
          const projection = new TerrainProjection();
          const blocks = { blockKeys: new Int32Array(decode(ground.blockKeys).buffer), blockBits: decode(ground.blockBits) };
          projection.apply(blocks);
          renderer.updateTerrain(projection);
          renderer.updateMaterialBlocks({
            materialBlockKeys: new Int32Array(decode(ground.materialBlockKeys).buffer),
            materialBlockOffsets: new Uint32Array(ground.offsets),
            materialBlockValues: decode(ground.materialBlockValues),
          });
          renderer.updateBodies({ bodyIds: new Uint32Array(bodies.map(body => body.id)),
            bodyOrigins: new Int32Array(bodies.flatMap(body => body.origin)),
            bodyOffsets: new Uint32Array([0, ...bodies.map((_, i) => bodies.slice(0, i + 1).reduce((sum, body) => sum + body.cells.length / 3, 0))]),
            bodyCells: new Int32Array(bodies.flatMap(body => body.cells)),
            bodyMaterials: new Uint8Array(bodies.flatMap(body => body.materials.map(id => id === 8 ? 3 : id))),
            removedIds: new Uint32Array() });
          renderer.updatePoses({ ids: new Uint32Array(bodies.map(body => body.id)),
            poses: new Float32Array(bodies.flatMap(body => body.pose)) });
          const view = initialView("wueste", "patch_02", 1920 / 1080);
          let image;
          for (let i = 0; i < 12; i++) {
            await new Promise((resolve, reject) => requestAnimationFrame(() => {
              try {
                const frame = renderer.render(view);
                if (i === 11) image = canvas.toDataURL("image/png");
                frame.done.then(resolve, reject);
              } catch (error) { reject(error); }
            }));
          }
          if (fatal) throw new Error(fatal);
          return { image, adapter: renderer.adapterInfo, visibility: document.visibilityState };
        }, fixture);
        assert.equal(frame.visibility, "visible");
        assert.match(frame.adapter.vendor, /^(amd|0x1002)$/i);
        assert.equal(frame.adapter.device.toLowerCase(), "0x744c");
        assert.equal(frame.adapter.isFallbackAdapter, false);
        output[name] = Buffer.from(frame.image.split(",")[1], "base64");
        await writeFile(path.join(out, name + ".png"), output[name], { flag: "wx" });
        console.log(name, frame.adapter.description, output[name].length);
      } finally { await page.close(); }
    }
    if (guardFailure) throw guardFailure;
    const renderedPixels = imageDiff(output.alt, output.neu);
    const oldPixels = imageDiff(output.alt, archived[0].a);
    const newPixels = imageDiff(output.neu, archived[1].a);
    const matches = renderedPixels.filter(pixel => archivedPixels.includes(pixel));
    await write("renderer-abgleich.json", {
      chrome: browser.version(), oldAgainstArchive: oldPixels.length, newAgainstArchive: newPixels.length,
      simulatedDifference: renderedPixels.length, archivedDifference: archivedPixels.length, pixelsInBoth: matches.length,
      terrainSwapAgainstOld: imageDiff(output.alt, output["nur-gelaende"]).length,
      bodySwapAgainstOld: imageDiff(output.alt, output["nur-koerper"]).length,
      terrainSwapAgainstNew: imageDiff(output.neu, output["nur-gelaende"]).length,
      bodySwapAgainstNew: imageDiff(output.neu, output["nur-koerper"]).length,
    });
    assert.deepEqual([oldPixels.length, newPixels.length], [0, 0], "Reproduced images must match both archived controls");
    assert.deepEqual(renderedPixels, archivedPixels, "The geometry swap must reproduce the archived pixel locations");
    console.log("Historical and reproduced changed pixels", archivedPixels.length, renderedPixels.length, matches.length);
  } finally { await browser?.close(); await server?.close(); guard.kill(); }
}

function terrainPacket(state) {
  const keys = map => new Int32Array([...map.keys()].flatMap(key => key.split(",").map(Number)));
  const encode = view => Buffer.from(view.buffer, view.byteOffset, view.byteLength).toString("base64");
  const offsets = [0];
  const values = [...state.mats.values()].map(raw => raw.map(id => id === 8 ? 3 : id));
  for (const data of values) offsets.push(offsets.at(-1) + data.length);
  return { blockKeys: encode(keys(state.blocks)), blockBits: Buffer.concat([...state.blocks.values()]).toString("base64"),
    materialBlockKeys: encode(keys(state.mats)), offsets, materialBlockValues: Buffer.concat(values).toString("base64") };
}
