// Status je Koerper aus retirement_diagnostics() an ausgewaehlten Schritten. Viadukt F4 oder Kugelfall.
// Aufruf: node koerper_status.mjs <wasmDir> f4|halle <city-block.bin> <schritt,schritt,...>
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, cityBin, list] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const at = list.split(",").map(Number); const STEPS = Math.max(...at);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
let next = 0;
for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  const rep = JSON.parse(world.step()); world.take_changes().free?.();
  if (!at.includes(step)) continue;
  const d = JSON.parse(world.retirement_diagnostics());
  const by = {};
  for (const b of d) { const s = by[b.status] ??= { n: 0, cells: 0, maxSleep: 0, attempts: 0, terrain: 0, noRoom: 0, unsupported: 0, big: 0, minCells: 1e9, maxCells: 0, planned: 0 }; s.n++; s.cells += b.cells; s.maxSleep = Math.max(s.maxSleep, b.sleepingSteps); s.attempts += b.returnAttempts; s.terrain += b.placementTerrainCells; s.noRoom += b.placementNoRoomCells; s.unsupported += b.placementUnsupportedCells; s.minCells = Math.min(s.minCells, b.cells); s.maxCells = Math.max(s.maxCells, b.cells); if (b.placementTerrainCells + b.placementNoRoomCells + b.placementUnsupportedCells > 0) s.planned++; }
  console.log(`Schritt ${step}: ${d.length} Koerper, Pakete ${rep.flightPackets}, aktive lose ${rep.looseActiveCells}, Stapelalter ${rep.retirementBatchAgeSteps}`);
  for (const [k, s] of Object.entries(by).sort()) console.log(`   ${k.padEnd(26)} ${String(s.n).padStart(4)} Koerper ${String(s.cells).padStart(6)} Zellen (kleinster ${s.minCells}, groesster ${s.maxCells}) | laengster Schlaf ${s.maxSleep} Schritte | Versuche ${s.attempts} | Probeablage: ${s.terrain} fest, ${s.unsupported} ohne Auflage, ${s.noRoom} ohne Platz`);
  if (step === STEPS) { const big = [...d].sort((a, b) => b.cells - a.cells).slice(0, 8); for (const b of big) console.log(`   groesste: Koerper ${b.bodyId} ${b.cells} Zellen ${b.status} schlaeft ${b.sleepingSteps} Versuche ${b.returnAttempts} Mitte y ${b.centerMeters[1].toFixed(2)} m Tempo ${b.speedMps.toFixed(3)} m/s auf Koerper ${b.supportingBody}`); }
}
