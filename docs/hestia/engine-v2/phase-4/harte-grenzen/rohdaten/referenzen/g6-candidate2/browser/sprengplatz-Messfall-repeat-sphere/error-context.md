# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sprengplatz.spec.ts >> Messfall repeat-sphere
- Location: tests\engine-v2\sprengplatz.spec.ts:111:1

# Error details

```
Error: expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Sprengplatz" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Sprengplatz" [level=1] [ref=e5]
    - button "Granate (M)" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X wechselt Modus · Linksklick ändert Gelände
```

# Test source

```ts
  262 |       const observed = stepCount >= minimumSteps && elapsedMs >= minimumObservationMs;
  263 |       const spawned = count === undefined || last.report.spawnedHaufenBodies === count;
  264 |       const quiet = stepCount >= 120 && probe.steps.slice(-120).every(({ report }) => report.movingBodies === 0 &&
  265 |         report.generationPending === 0 && report.connectivityPending === 0 &&
  266 |         report.releaseQueueLength === 0 && report.impactPending === 0);
  267 |       const longScene = kind === "haufen" || structure;
  268 |       const fullSeconds = probe.timeScale.slice(-3);
  269 |       const realTime = fullSeconds.length === 3 && fullSeconds.every(sample => sample.steps >= 59);
  270 |       const recovered = !longScene || unedited || smoke || (quiet && realTime);
  271 |       if (elapsedMs >= maxObservationMs || (observed && spawned && recovered)) {
  272 |         return { firstStep: start.report.step, stepCount, settled: longScene ? spawned && quiet : null,
  273 |           observationLimitReached: elapsedMs >= maxObservationMs };
  274 |       }
  275 |       return false;
  276 |     }, { kind, structure, unedited, editKind, count, minimumSteps, minimumObservationMs, maxObservationMs, smoke, fixedSteps: caseFixedSteps,
  277 |       endStep: repeatedSpheres ? repeatedSpheresEndStep : undefined }, { polling: 250, timeout: maxObservationMs + 15_000 });
  278 |     observation = await end.jsonValue() as
  279 |       { firstStep: number; stepCount: number; settled: boolean | null; observationLimitReached: boolean };
  280 |     await page.waitForFunction(step => window.__engineV2!.frames.slice(-12)
  281 |       .some(frame => frame.step >= step && frame.completedAt !== undefined),
  282 |     observation.firstStep + observation.stepCount - 1, { polling: 100, timeout: 8000 });
  283 |   } finally {
  284 |     if (stopTrace) await stopTrace(testInfo.outputPath("chrome-trace.json.gz"));
  285 |     if (stopCapture) compositorFrames = await stopCapture();
  286 |   }
  287 |   const { firstStep, stepCount } = observation;
  288 |   if (scheduledStructureEdit) expect(firstStep).toBe(structureEditStep);
  289 |   const after = await saveProductImage(page, testInfo.outputPath(pile ? "haufen.png" : `${kind}-after.png`));
  290 |   // A collapsing building can leave the center crop entirely. Exclude the controls from the wider comparison.
  291 |   const controls = structure ? await page.locator(".sprengplatz-controls").boundingBox() : undefined;
  292 |   const belowControls = controls ? Math.ceil(controls.y + controls.height) : 0;
  293 |   const region = structure ? { x: 0, y: belowControls, width, height: height - belowControls }
  294 |     : { x: position.x - 60, y: position.y - 60, width: 120, height: 120 };
  295 |   const pixels = before ? await changedPixels(page, before, after, region) : null;
  296 |   if (process.env.HESTIA_V2_DARK_COVER === "1") await assertDarkCover(page);
  297 |   const parity = lightParity ? await countParityPixels(page, after) : undefined;
  298 |   const rest = restObservation ? await observeRest(page, [testInfo.outputPath(`${kind}-ruhe-1.png`),
  299 |     testInfo.outputPath(`${kind}-ruhe-2.png`)]) : undefined;
  300 |   const measurements = await page.evaluate(() => window.__engineV2!);
  301 |   const pageVisibility = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  302 |   if (fps && present !== "standard") expect(measurements.repeatedPresents?.length).toBeGreaterThan(0);
  303 |   if (gpuTrace || pauseVariant) await writeFile(testInfo.outputPath("gpu-trace.json"), JSON.stringify(await readGpuTrace(page), null, 2));
  304 |   const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  305 |   const impact = structureBlast ? steps.find(({ report }) => report.impactBodyFragments > 0) : undefined;
  306 |   const plateHeights = kind === "platte" ? steps.flatMap(({ report }) => report.plateHeightM ?? []) : [];
  307 |   const plateDropM = plateHeights.length ? plateHeights[0] - Math.min(...plateHeights) : undefined;
  308 |   const nearHorizontal = kind === "turm" ? steps.find(({ report }) =>
  309 |     (report.towerTiltDegrees ?? 0) >= towerNearHorizontalDegrees) : undefined;
  310 |   const duringCollapse = duringCapture && { ...duringCapture, impactStep: impact?.report.step,
  311 |     nearHorizontalStep: nearHorizontal?.report.step };
  312 |   const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames,
  313 |     steps[0].endedAt, position);
  314 |   // Save evidence before assertions so an acceptance miss retains its trace.
  315 |   await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, fps, gpu, present, pauseVariant,
  316 |     lightProfile, gpuLoad, queueLimit, canvasSize, pageVisibility, parity, compositor,
  317 |     workerCpu: cpuProof ? await cpuProof.finish(workerCpu!) : undefined,
  318 |     runs: [{ kind, count, ...observation, duringCollapse, plateDropM,
  319 |       sphereSchedule: repeatedSpheres ? sphereSchedule : undefined,
  320 |       stationaryRefreshMs: refresh, measurements, changedPixels: pixels, rest }] }, null, 2));
  321 | 
  322 |   const staticRest = rest?.continuousRest && rest.pageVisible && rest.seconds.every(second => second.poseSamples === second.steps &&
  323 |     second.maxTranslationPerStepMm === 0 && second.maxRotationPerStepDegrees === 0 && second.bodyMembershipChanges === 0 &&
  324 |     second.blockMessages === 0 && second.meshBuilds === 0);
  325 |   if (smoke && requiredRestObservation) expect(staticRest, "complete quiet window for the light comparison").toBe(true);
  326 |   if (rest && staticRest) {
  327 |     expect(rest.pixels.comparisons.map(sample => sample.changed), "unchanged scene across all four light phases")
  328 |       .toEqual([0, 0, 0, 0]);
  329 |   }
  330 |   if (compositor) expect(compositor.framesToChange, "edit visible in a compositor capture").not.toBeNull();
  331 |   if (parity) {
  332 |     expect(parity.mismatches, "pixels where the BVH and the linear scan disagree").toBe(0);
  333 |     expect(parity.bodyHits, "pixels with a body occluder in the linear scan").toBeGreaterThan(0);
  334 |   }
  335 |   expect(steps).toHaveLength(stepCount);
  336 |   expect(measurements.queueLimit).toBe(queueLimit ?? 2);
  337 |   if (caseFixedSteps !== undefined) expect(stepCount).toBe(caseFixedSteps);
  338 |   if (!unedited && !houseHole) expect(steps.some(({ report }) => report.movingBodies > 0)).toBe(true);
  339 |   expect(steps.every(({ report }) => Number.isFinite(report.maxTerrainPenetrationM) && report.maxTerrainPenetrationM >= 0)).toBe(true);
  340 |   if (structure && smoke) expect(Math.max(...steps.map(({ report }) => report.maxTerrainPenetrationM))).toBeLessThanOrEqual(0.25);
  341 |   expect(steps.every(({ report }) => Number.isFinite(report.workUnits) && report.workBudgetUnits > 0)).toBe(true);
  342 |   expect(steps.every(({ report, changes }) => changes.removedBodies >= report.returnedBodies + report.escapedDebrisBodies &&
  343 |     (!report.returnTransfers.some(transfer => transfer.terrainCells > 0) || changes.blocks > 0))).toBe(true);
  344 |   expect(steps.every(({ report }) => report.initialCells === report.terrainCells + report.bodyCells + report.particleCells +
  345 |     report.directRemovedCellsTotal + report.implicitLostCellsTotal + report.unspawnedCells)).toBe(true);
  346 |   expect(steps.every(({ report }) => Math.abs(report.initialMassKg - report.terrainMassKg - report.bodyMassKg -
  347 |     report.particleMassKg - report.directRemovedMassKg - report.implicitLostMassKg - report.unspawnedMassKg) <= report.initialMassKg * 1e-6)).toBe(true);
  348 |   if (pile) {
  349 |     const spawned = Math.max(...steps.map(({ report }) => report.spawnedHaufenBodies));
  350 |     expect(spawned).toBeGreaterThan(0);
  351 |     if (fixedSteps === undefined || fixedSteps >= 600) expect(spawned).toBe(count);
  352 |     if (smoke || fixedSteps !== undefined) {
  353 |       expect(Math.max(...steps.map(({ report }) => report.escapedOverWall))).toBe(0);
  354 |       expect(Math.max(...steps.map(({ report }) => report.escapedThroughWall))).toBe(0);
  355 |       expect(Math.max(...steps.map(({ report }) => report.escapedThroughFloor))).toBe(0);
  356 |     }
  357 |   } else if (repeatedSpheres) {
  358 |     expect(firstStep).toBe(1);
  359 |     expect(steps.filter(sample => sample.edits.includes("sphere")).map(({ report }) => report.step))
  360 |       .toEqual(sphereSchedule.map(({ step }) => step));
  361 |     expect(steps.filter(sample => sample.edits.includes("sphere")).every(({ report }) => report.removedCells > 0))
> 362 |       .toBe(true);
      |        ^ Error: expect(received).toBe(expected) // Object.is equality
  363 |     expect(steps.at(-1)!.report.step).toBe(repeatedSpheresEndStep);
  364 |     expect(steps.every(({ report }) => [report.bodyCount, report.releaseWaitMaxSteps, report.releaseWaitMeanSteps,
  365 |       report.oldestQueuedWaitSteps, report.overloadParticleFragments, report.escapedDebrisBodies,
  366 |       report.escapedDebrisCells].every(Number.isFinite))).toBe(true);
  367 |     const last = steps.at(-1)!.report;
  368 |     expect(last.fragmentCellsTotal).toBeGreaterThan(0);
  369 |     expect(last.fragmentParticleCellsTotal).toBeGreaterThanOrEqual(0);
  370 |     expect(last.fragmentParticleCellsTotal).toBeLessThanOrEqual(last.fragmentCellsTotal);
  371 |     expect(steps.every(({ report }) => report.returnTransfers.length === report.returnedBodies)).toBe(true);
  372 |     const returns = steps.flatMap(({ report }) => report.returnTransfers);
  373 |     expect(returns).toHaveLength(last.returnStats.bodies);
  374 |     expect(returns.filter(transfer => transfer.terrainCells > 0)).toHaveLength(last.returnStats.terrainBodies);
  375 |     expect(returns.every(transfer => transfer.beforeCells === transfer.terrainCells + transfer.particleCells + transfer.removedCells &&
  376 |       Math.abs(transfer.beforeMassKg - transfer.terrainMassKg - transfer.particleMassKg - transfer.removedMassKg) <=
  377 |         transfer.beforeMassKg * 1e-6)).toBe(true);
  378 |     if (smoke) {
  379 |       expect(last.releaseQueueLength).toBe(0);
  380 |       expect(last.bodyCount).toBeLessThan(Math.max(...steps.map(({ report }) => report.bodyCount)));
  381 |     }
  382 |   } else if (unedited) {
  383 |     expect(measurements.inputs).toHaveLength(0);
  384 |     expect(observation.observationLimitReached).toBe(false);
  385 |     expect(steps.at(-1)!.endedAt - steps[0].startedAt).toBeGreaterThanOrEqual(minimumObservationMs);
  386 |     expect(steps.every(({ report }) => report.terrainCells === report.initialCells && report.bodyCount === 0 &&
  387 |       report.stabilityReleasedCells === 0)).toBe(true);
  388 |   } else if (houseHole) {
  389 |     expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["house-wall-hole"]);
  390 |     expect(steps.reduce((sum, { report }) => sum + report.removedCells, 0)).toBe(72);
  391 |     expect(steps.every(({ report }) => report.stabilityReleasedCells === 0 && report.movingBodies === 0)).toBe(true);
  392 |   } else if (structureBlast) {
  393 |     expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["structure-blast"]);
  394 |     if (deterministicHall) {
  395 |       expect(steps.at(-1)!.report.stateHash).toMatch(/^[0-9a-f]{16}$/i);
  396 |     }
  397 |     const removed = steps.reduce((sum, { report }) => sum + report.removedCells, 0);
  398 |     if (kind === "haus") {
  399 |       expect(removed).toBeGreaterThan(0);
  400 |       expect(steps.some(({ report }) => report.stabilityReleasedCells > 0)).toBe(true);
  401 |     } else if (kind === "platte") {
  402 |       expect(removed).toBe(144);
  403 |       expect(steps.every(({ report }) => report.impactBodyFragments === 0 && report.impactBodyCells === 0 &&
  404 |         report.impactTerrainCells === 0 && report.particleCells === 0)).toBe(true);
  405 |       const plate = steps.filter(({ report }) => report.bodyCount > 0);
  406 |       expect(plate.length).toBeGreaterThan(0);
  407 |       expect(plate.every(({ report }) => report.bodyCount === 1 && report.bodyCells === 100352)).toBe(true);
  408 |       expect(steps.at(-1)!.report.bodyCells).toBe(100352);
  409 |       expect(plateDropM).toBeGreaterThan(0.49);
  410 |       expect(plateDropM).toBeLessThan(0.53);
  411 |     } else {
  412 |       expect(removed).toBe(kind === "halle" ? 1152 : 4608);
  413 |       expect(impact).toBeDefined();
  414 |       expect(steps.some(({ report }) => report.impactTerrainCells > 0)).toBe(true);
  415 |     }
  416 |     expect(duringCollapse).toBeDefined();
  417 |     if (kind === "turm") {
  418 |       expect(nearHorizontal, "intact tower reaches a near-horizontal pose").toBeDefined();
  419 |       expect(impact!.report.step).toBeGreaterThan(nearHorizontal!.report.step);
  420 |       expect(steps.find(({ report }) => report.step === duringCapture!.shownStep)?.report.bodyCount).toBe(1);
  421 |       expect(duringCapture!.finishedAt, "tower screenshot completed before the intact tower reaches 89 degrees")
  422 |         .toBeLessThan(nearHorizontal!.startedAt);
  423 |     }
  424 |     expect(pixels).toBeGreaterThan(100);
  425 |   } else {
  426 |     expect(measurements.inputs).toHaveLength(1);
  427 |     expect(measurements.inputs[0]).toMatchObject({ kind, cell: referenceHit });
  428 |     const removed = steps.reduce((count, { report }) => count + report.removedCells, 0);
  429 |     if (kind === "grenade") expect(removed).toBe(5000);
  430 |     else expect(removed).toBeGreaterThan(0);
  431 |     expect(pixels).toBeGreaterThan(100);
  432 |   }
  433 |   if (!repeatedSpheres && !unedited) {
  434 |     const changed = steps.find(({ changes, report }) => pile ? changes.createdBodies > 0 : report.removedCells > 0)!;
  435 |     const frame = measurements.frames.find(item => item.changedSteps.includes(changed.report.step))!;
  436 |     const visibility = frame.shown.find(sample => sample.step === changed.report.step)!;
  437 |     expect(visibility.framesToSubmit).toBeLessThanOrEqual(2);
  438 |     expect(visibility.toDoneMs).toBeGreaterThanOrEqual(0);
  439 |   }
  440 |   if (gpuLoad) {
  441 |     expect(fps).toBe("");
  442 |     expect(measurements.repeatedPresents).toBeUndefined();
  443 |     expect(measurements.frames.every(frame => frame.skipped.throttle === 0)).toBe(true);
  444 |     expect(measurements.frames.some(frame => (frame.gpu?.loadMs ?? 0) > 0)).toBe(true);
  445 |   }
  446 |   if (adapter?.timestampQuery) {
  447 |     expect(measurements.frames.some(({ step, gpu: timings }) => step >= firstStep && timings &&
  448 |       timings.rasterMs > 0 && timings.halfLightMs > 0 && timings.composeMs > 0)).toBe(true);
  449 |   }
  450 |   testInfo.setTimeout(testInfo.timeout + 120_000);
  451 |   await verifyWorkerReplay(page, testInfo);
  452 | });
  453 | }
  454 | 
  455 | test("Bisherige Startpfade und Messschalter", async ({ page }, testInfo) => {
  456 |   test.skip(!smoke, "Bestehende Routen gehören zum Funktions-Smoke.");
  457 |   await page.goto("/");
  458 |   await expect(page.locator("body")).toHaveAttribute("data-graphics-settings-ready", "true");
  459 |   await expect(page.locator("#debug-scene")).toBeVisible();
  460 |   await saveProductImage(page, testInfo.outputPath("normal.png"), "#debug-scene");
  461 |   await page.goto("/?hestiaPrototype=1");
  462 |   await expect(page.locator("body")).toHaveAttribute("data-hestia-prototype-state", "Ready", { timeout: 30_000 });
```