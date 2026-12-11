// Wo bleibt die Schrittzeit? Summen aller Zeitfelder des Schrittberichts, langsamste Schritte, Bericht am Ende als Datei.
import { readFile, writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, stepsArg, cityBin, dumpPath] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const STEPS = Number(stepsArg ?? 3000);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
let next = 0; const sums = new Map(); const slow = []; let total = 0, last = null;
const flat = (o, p, out) => { for (const [k, v] of Object.entries(o)) { const key = p ? `${p}.${k}` : k; if (typeof v === "number") out.push([key, v]); else if (v && typeof v === "object" && !Array.isArray(v)) flat(v, key, out); } return out; };
for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  const t = performance.now(); const raw = world.step(); const dt = performance.now() - t; total += dt;
  const rep = JSON.parse(raw); world.take_changes().free?.(); last = rep;
  const f = flat(rep, "", []).filter(([k]) => /ms$/i.test(k));
  for (const [k, v] of f) sums.set(k, (sums.get(k) ?? 0) + v);
  slow.push([dt, step, f]);
}
slow.sort((a, b) => b[0] - a[0]);
console.log(`Gesamtzeit der Schritte in Node: ${total.toFixed(0)} ms ueber ${STEPS} Schritte`);
console.log("Summen der Zeitfelder (ms), groesste zuerst:");
for (const [k, v] of [...sums.entries()].sort((a, b) => b[1] - a[1]).slice(0, 26)) console.log(`  ${k.padEnd(44)} ${v.toFixed(0)}`);
console.log("Fuenf langsamste Schritte (Node-Zeit, Schritt, groesste Felder):");
for (const [dt, step, f] of slow.slice(0, 5)) console.log(`  ${dt.toFixed(1)} ms in Schritt ${step}: ` + f.sort((a, b) => b[1] - a[1]).slice(0, 6).map(([k, v]) => `${k}=${v.toFixed(1)}`).join(" "));
if (dumpPath) await writeFile(dumpPath, JSON.stringify(last, null, 1));
