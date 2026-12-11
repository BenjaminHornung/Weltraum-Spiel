// Welche Koerper bleiben wach, und bewegen sie sich wirklich? Beobachtet ein Fenster von 60 Schritten.
// Aufruf: node wache_koerper.mjs <wasmDir> f4|halle <city-block.bin> <letzterSchritt>
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, cityBin, endArg] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const END = Number(endArg), FROM = END - 59;
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
let next = 0; const t = new Map();
for (let step = 1; step <= END; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  world.step(); world.take_changes().free?.();
  if (step < FROM - 1) continue;
  const snap = world.bodies(); const ids = snap.ids(), poses = snap.poses(), sl = snap.sleeping(); snap.free?.();
  for (let i = 0; i < ids.length; i++) {
    const p = Float32Array.from(poses.subarray(7 * i, 7 * i + 7)); let s = t.get(ids[i]);
    if (!s) { t.set(ids[i], s = { first: p, prev: p, awake: 0, maxLin: 0, maxAng: 0, path: 0, n: 0 }); continue; }
    const d = Math.hypot(p[0] - s.prev[0], p[1] - s.prev[1], p[2] - s.prev[2]);
    const dot = Math.min(1, Math.abs(p[3] * s.prev[3] + p[4] * s.prev[4] + p[5] * s.prev[5] + p[6] * s.prev[6]));
    s.maxLin = Math.max(s.maxLin, d); s.maxAng = Math.max(s.maxAng, 2 * Math.acos(dot)); s.path += d; s.n++; if (!sl[i]) s.awake++; s.prev = p;
  }
}
const diag = new Map(JSON.parse(world.retirement_diagnostics()).map(b => [b.bodyId, b]));
const rows = [...t].filter(([, s]) => s.awake >= 30).map(([id, s]) => ({ id, s, d: diag.get(id) })).sort((a, b) => b.s.path - a.s.path);
console.log(`Szene ${scene}, Schritte ${FROM} bis ${END}: ${t.size} Koerper, davon ${rows.length} in mindestens 30 von 60 Schritten wach`);
for (const { id, s, d } of rows) {
  const net = Math.hypot(s.prev[0] - s.first[0], s.prev[1] - s.first[1], s.prev[2] - s.first[2]);
  console.log(`   Koerper ${id}: ${d?.cells ?? "?"} Zellen, wach in ${s.awake} von ${s.n} Schritten, Weg ${(s.path * 1000).toFixed(1)} mm, Versatz am Ende ${(net * 1000).toFixed(1)} mm, groesster Schritt ${(s.maxLin * 1000).toFixed(2)} mm und ${(s.maxAng * 1000).toFixed(2)} mrad, gemeldet ${d ? d.speedMps.toFixed(4) + " m/s und " + d.rotationSpeedRadps.toFixed(4) + " rad/s" : "?"}, Mitte y ${d ? d.centerMeters[1].toFixed(2) : "?"} m, liegt auf Koerper: ${d?.supportingBody}`);
}
