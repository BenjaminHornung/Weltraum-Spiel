// Misst ms je 1.000 Arbeitseinheiten je Arbeitsart (workByKind) sowie Budget- und Verwerfungsquoten.
// Aufruf: node arbeit_quantil.mjs <wasmDir> f4|halle <schritte> <city-block.bin>
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const [wasmDir, scene, stepsArg, cityBin] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();

const STEPS = Number(stepsArg);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({
  step: 1 + 10 * i,
  cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)],
}));

let next = 0;
let totalUnits = 0;
let maxUnits = 0;
let maxAvail = 0;
let over6000 = 0;
let discardedRetUnits = 0;
let discardedDepUnits = 0;
let over6msOwn = 0;
let maxOwnMs = 0;
const kinds = new Map();

for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) {
    const [x, y, z] = edits[next].cell;
    world.submit_sphere(x, y, z, 5, 2);
    next++;
  }
  const rep = JSON.parse(world.step());
  world.take_changes().free?.();

  totalUnits += rep.workUnits ?? 0;
  maxUnits = Math.max(maxUnits, rep.workUnits ?? 0);
  maxAvail = Math.max(maxAvail, rep.workAvailableUnits ?? 0);
  if ((rep.workUnits ?? 0) > 6000 || (rep.workAvailableUnits ?? 0) > 6000) over6000++;
  discardedRetUnits += rep.retirementDiscardedWorkUnits ?? 0;
  discardedDepUnits += rep.depositDiscardedWorkUnits ?? 0;

  let ownMs = 0;
  for (const [k, v] of Object.entries(rep.workByKind ?? {})) {
    if (!v || typeof v.units !== "number" || typeof v.ms !== "number") continue;
    ownMs += v.ms;
    let rec = kinds.get(k);
    if (!rec) kinds.set(k, rec = { steps: 0, units: 0, ms: 0, per1kAll: [], per1kGe100: [], maxMs: 0 });
    rec.steps++;
    rec.units += v.units;
    rec.ms += v.ms;
    rec.maxMs = Math.max(rec.maxMs, v.ms);
    if (v.units > 0) {
      const rate = (v.ms / v.units) * 1000;
      rec.per1kAll.push(rate);
      if (v.units >= 100) rec.per1kGe100.push(rate);
    }
  }
  if (ownMs > 6.0) over6msOwn++;
  maxOwnMs = Math.max(maxOwnMs, ownMs);
}

const pct = (arr, f) => {
  if (!arr.length) return 0;
  const s = [...arr].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.ceil(s.length * f) - 1)];
};

const discardedTotal = discardedRetUnits + discardedDepUnits;
const discardPct = totalUnits > 0 ? (discardedTotal / totalUnits) * 100 : 0;
console.log(`Szene ${scene}, ${STEPS} Schritte`);
console.log(`Einheiten gesamt ${totalUnits}, max workUnits ${maxUnits}, max workAvailable ${maxAvail}, Schritte >6000: ${over6000}`);
console.log(`Verworfen: Rueckfuehrung ${discardedRetUnits}, Ablagesuche ${discardedDepUnits}, zusammen ${discardedTotal} (${discardPct.toFixed(2)} %)`);
console.log(`Budget-Eigenarbeit (Summe workByKind.ms): max ${maxOwnMs.toFixed(3)} ms, Schritte >6.0 ms: ${over6msOwn}`);
for (const [k, r] of [...kinds.entries()].sort((a, b) => b[1].ms - a[1].ms)) {
  const mean1k = r.units > 0 ? (r.ms / r.units) * 1000 : 0;
  console.log(
    `  ${k.padEnd(16)} Einheiten ${String(r.units).padStart(9)} | Summe ${r.ms.toFixed(1).padStart(7)} ms | max ${r.maxMs.toFixed(2).padStart(6)} ms | Mittel ${mean1k.toFixed(3)} ms/1k | p99(>0, n=${r.per1kAll.length}) ${pct(r.per1kAll, 0.99).toFixed(3)} ms/1k | p99(>=100, n=${r.per1kGe100.length}) ${pct(r.per1kGe100, 0.99).toFixed(3)} ms/1k`
  );
}
