// Summe der Rueckfuehrung am Ende eines Laufs: wie viele Zellen wurden fest, wie viele loser Schutt.
// Aufruf: node rueckfuehr_summe.mjs <wasmDir> f4|halle <schritte> <city-block.bin>
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, stepsArg, cityBin] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const STEPS = Number(stepsArg);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
let next = 0, rep, start, onlyRubble = 0, mixed = 0, onlyTerrain = 0, emergencyCells = 0, emergencyN = 0;
for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  rep = JSON.parse(world.step()); world.take_changes().free?.();
  start ??= { fest: rep.terrainCells, lose: rep.looseCells };
  for (const t of rep.returnTransfers ?? []) { const s = JSON.stringify(t); if (step < 0) console.log(s); }
  if ((rep.returnTransfers ?? []).length && !globalThis.shown) { globalThis.shown = true; console.log("Beispiel returnTransfer:", JSON.stringify(rep.returnTransfers[0])); }
  if ((rep.emergencyDeposits ?? []).length && !globalThis.shownE) { globalThis.shownE = true; console.log("Beispiel emergencyDeposit:", JSON.stringify(rep.emergencyDeposits[0])); }
  emergencyN += (rep.emergencyDeposits ?? []).length;
}
console.log(`Start: fest ${start.fest}, lose ${start.lose}. Ende Schritt ${STEPS}: fest ${rep.terrainCells}, lose ${rep.looseCells}, Koerper ${rep.bodyCount} mit ${rep.bodyCells} Zellen, Pakete ${rep.flightPackets}, verloren ${rep.implicitLostCellsTotal}`);
console.log("returnStats:", JSON.stringify(rep.returnStats));
console.log(`Notablagen insgesamt: ${emergencyN}`);
