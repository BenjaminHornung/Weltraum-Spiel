// Zaehlerverlauf je Fenster: warum werden ruhende Koerper nicht fest? Viadukt F4 (Stadt) oder Kugelfall (Halle).
// Aufruf: node zaehler_verlauf.mjs <wasmDir> f4|halle <schritte> <city-block.bin> [fenster]
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, stepsArg, cityBin, winArg] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const STEPS = Number(stepsArg ?? 3000), WIN = Number(winArg ?? 300);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
const SUM = ["returnedBodies", "retirementPreparationsStarted", "retirementPreparationsDiscarded", "retirementDiscardedWorkUnits", "returnWorkUnits", "looseWorkUnits", "looseSleepingBodiesWoken", "looseAwakeSleepTimersReset", "retirementWakeWaves", "looseColliderTileChanges", "depositSearchesDiscarded", "depositDiscardedWorkUnits", "returnBudgetBlockedBodies", "returnRubbleBodies", "returnRubbleCells", "workUnits"];
const MAX = ["maxSleepingBodyAgeSteps", "retirementBatchAgeSteps", "oldestPacketWaitSteps", "releaseWaitMaxSteps", "restRetainedLargeBodies", "restRetainedGeometryBodies", "quietAwakeBodies", "looseActiveCells", "maxQuietPoseDeltaMmPerSecond"];
const zero = () => ({ sum: Object.fromEntries(SUM.map(k => [k, 0])), max: Object.fromEntries(MAX.map(k => [k, 0])), reasons: {}, looseMs: 0, retMs: 0, physMs: 0, totalMs: 0, wakeups: 0, sleeps: 0, emergency: 0, awakeMin: 1e9, awakeMax: 0, sleepingMax: 0 });
let acc = zero(), next = 0; const prev = new Map();
const out = [];
for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  const rep = JSON.parse(world.step()); world.take_changes().free?.();
  for (const k of SUM) acc.sum[k] += Number(rep[k] ?? 0);
  for (const k of MAX) acc.max[k] = Math.max(acc.max[k], Number(rep[k] ?? 0));
  for (const [k, v] of Object.entries(rep.retirementDiscardsByReason ?? {})) acc.reasons[k] = (acc.reasons[k] ?? 0) + v;
  acc.looseMs += rep.workByKind?.loose?.ms ?? 0; acc.retMs += rep.workByKind?.retirement?.ms ?? 0; acc.physMs += rep.physicsStepMs ?? 0; acc.totalMs += rep.totalMs ?? 0;
  acc.emergency += (rep.emergencyDeposits ?? []).length;
  const snap = world.bodies(); const ids = snap.ids(), sl = snap.sleeping(); let awake = 0; const seen = new Set();
  for (let i = 0; i < ids.length; i++) { const id = ids[i], s = !!sl[i]; seen.add(id); if (!s) awake++; const p = prev.get(id); if (p === true && !s) acc.wakeups++; if (p === false && s) acc.sleeps++; prev.set(id, s); }
  for (const id of [...prev.keys()]) if (!seen.has(id)) prev.delete(id);
  snap.free?.();
  acc.awakeMin = Math.min(acc.awakeMin, awake); acc.awakeMax = Math.max(acc.awakeMax, awake); acc.sleepingMax = Math.max(acc.sleepingMax, ids.length - awake);
  if (step % WIN === 0 || step === STEPS) {
    out.push({ bis: step, koerper: ids.length, wachMin: acc.awakeMin, wachMax: acc.awakeMax, schlafMax: acc.sleepingMax, aufgewacht: acc.wakeups, eingeschlafen: acc.sleeps, pakete: rep.flightPackets, fest: rep.terrainCells, lose: rep.looseCells, ...acc.sum, ...acc.max, gruende: acc.reasons, notablagen: acc.emergency, looseMs: +acc.looseMs.toFixed(0), retMs: +acc.retMs.toFixed(0), physMs: +acc.physMs.toFixed(0), totalMs: +acc.totalMs.toFixed(0) });
    acc = zero();
  }
}
for (const o of out) {
  console.log(`bis ${o.bis}: Koerper ${o.koerper} wach ${o.wachMin}..${o.wachMax} schlafend hoechstens ${o.schlafMax} | aufgewacht ${o.aufgewacht}x eingeschlafen ${o.eingeschlafen}x | zurueckgefuehrt ${o.returnedBodies} (davon zu Schutt ${o.returnRubbleBodies}) | Vorbereitungen ${o.retirementPreparationsStarted} verworfen ${o.retirementPreparationsDiscarded} ${JSON.stringify(o.gruende)} verworfene Einheiten ${o.retirementDiscardedWorkUnits}`);
  console.log(`      Schlafalter max ${o.maxSleepingBodyAgeSteps} Stapelalter max ${o.retirementBatchAgeSteps} | Rueckfuehr-Einheiten ${o.returnWorkUnits} Schutt-Einheiten ${o.looseWorkUnits} von ${o.workUnits} | vom Schutt geweckt ${o.looseSleepingBodiesWoken} Schlafuhr zurueckgesetzt ${o.looseAwakeSleepTimersReset} Weckwellen ${o.retirementWakeWaves} Kachelwechsel ${o.looseColliderTileChanges} | zurueckgehalten gross ${o.restRetainedLargeBodies} Form ${o.restRetainedGeometryBodies} Budget ${o.returnBudgetBlockedBodies}`);
  console.log(`      Pakete ${o.pakete} aeltestes ${o.oldestPacketWaitSteps} aktive lose ${o.looseActiveCells} Notablagen ${o.notablagen} Ablagesuche verworfen ${o.depositSearchesDiscarded} (${o.depositDiscardedWorkUnits} Einheiten) | fest ${o.fest} lose ${o.lose} | ms: Schutt ${o.looseMs} Rueckfuehrung ${o.retMs} Physik ${o.physMs} gesamt ${o.totalMs} | ruhig-wach max ${o.quietAwakeBodies}, deren groesste Lageaenderung ${o.maxQuietPoseDeltaMmPerSecond} mm/s`);
}
