# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sprengplatz.spec.ts >> Messfall haus-wandloch
- Location: tests\engine-v2\sprengplatz.spec.ts:113:1

# Error details

```
Error: expect(received).toEqual(expected) // deep equality

- Expected  - 1
+ Received  + 3

- Array []
+ Array [
+   "house-wall-hole",
+ ]
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Haus" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Haus" [level=1] [ref=e5]
    - button "Erdgeschossseite sprengen" [disabled] [ref=e6] [cursor=pointer]
    - button "Wandloch sprengen" [disabled] [ref=e7] [cursor=pointer]
    - paragraph [ref=e8]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X sprengt eine Erdgeschossseite
```

# Test source

```ts
  287 |   if (scheduledStructureEdit) expect(firstStep).toBe(structureEditStep);
  288 |   const after = await page.screenshot({ path: testInfo.outputPath(pile ? "haufen.png" : `${kind}-after.png`) });
  289 |   // A collapsing building can leave the center crop entirely. Exclude the controls from the wider comparison.
  290 |   const controls = structure ? await page.locator(".sprengplatz-controls").boundingBox() : undefined;
  291 |   const belowControls = controls ? Math.ceil(controls.y + controls.height) : 0;
  292 |   const region = structure ? { x: 0, y: belowControls, width, height: height - belowControls }
  293 |     : { x: position.x - 60, y: position.y - 60, width: 120, height: 120 };
  294 |   const pixels = before ? await changedPixels(page, before, after, region) : null;
  295 |   const parity = lightParity ? await countParityPixels(page, after) : undefined;
  296 |   const rest = restObservation ? await observeRest(page, [testInfo.outputPath(`${kind}-ruhe-1.png`),
  297 |     testInfo.outputPath(`${kind}-ruhe-2.png`)]) : undefined;
  298 |   const measurements = await page.evaluate(() => window.__engineV2!);
  299 |   const pageVisibility = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  300 |   if (fps && present !== "standard") expect(measurements.repeatedPresents?.length).toBeGreaterThan(0);
  301 |   if (gpuTrace || pauseVariant) await writeFile(testInfo.outputPath("gpu-trace.json"), JSON.stringify(await readGpuTrace(page), null, 2));
  302 |   const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  303 |   const impact = structureBlast ? steps.find(({ report }) => report.impactBodyFragments > 0) : undefined;
  304 |   const plateHeights = kind === "platte" ? steps.flatMap(({ report }) => report.plateHeightM ?? []) : [];
  305 |   const plateDropM = plateHeights.length ? plateHeights[0] - Math.min(...plateHeights) : undefined;
  306 |   const nearHorizontal = kind === "turm" ? steps.find(({ report }) =>
  307 |     (report.towerTiltDegrees ?? 0) >= towerNearHorizontalDegrees) : undefined;
  308 |   const duringCollapse = duringCapture && { ...duringCapture, impactStep: impact?.report.step,
  309 |     nearHorizontalStep: nearHorizontal?.report.step };
  310 |   const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames,
  311 |     steps[0].endedAt, position);
  312 |   // Save evidence before assertions so an acceptance miss retains its trace.
  313 |   await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, fps, gpu, present, pauseVariant,
  314 |     lightProfile, gpuLoad, queueLimit, canvasSize, pageVisibility, parity, compositor,
  315 |     workerCpu: cpuProof ? await cpuProof.finish(workerCpu!) : undefined,
  316 |     runs: [{ kind, count, ...observation, duringCollapse, plateDropM,
  317 |       sphereSchedule: repeatedSpheres ? sphereSchedule : undefined,
  318 |       stationaryRefreshMs: refresh, measurements, changedPixels: pixels, rest }] }, null, 2));
  319 | 
  320 |   const staticRest = rest?.continuousRest && rest.pageVisible && rest.seconds.every(second => second.poseSamples === second.steps &&
  321 |     second.maxTranslationPerStepMm === 0 && second.maxRotationPerStepDegrees === 0 && second.bodyMembershipChanges === 0 &&
  322 |     second.blockMessages === 0 && second.meshBuilds === 0);
  323 |   if (smoke && requiredRestObservation) expect(staticRest, "complete quiet window for the light comparison").toBe(true);
  324 |   if (rest && staticRest) {
  325 |     expect(rest.pixels.comparisons.map(sample => sample.changed), "unchanged scene across all four light phases")
  326 |       .toEqual([0, 0, 0, 0]);
  327 |   }
  328 |   if (compositor) expect(compositor.framesToChange, "edit visible in a compositor capture").not.toBeNull();
  329 |   if (parity) {
  330 |     expect(parity.mismatches, "pixels where the BVH and the linear scan disagree").toBe(0);
  331 |     expect(parity.bodyHits, "pixels with a body occluder in the linear scan").toBeGreaterThan(0);
  332 |   }
  333 |   expect(steps).toHaveLength(stepCount);
  334 |   expect(measurements.queueLimit).toBe(queueLimit ?? 2);
  335 |   if (caseFixedSteps !== undefined) expect(stepCount).toBe(caseFixedSteps);
  336 |   if (!unedited && !houseHole) expect(steps.some(({ report }) => report.movingBodies > 0)).toBe(true);
  337 |   expect(steps.every(({ report }) => Number.isFinite(report.maxTerrainPenetrationM) && report.maxTerrainPenetrationM >= 0)).toBe(true);
  338 |   if (structure && smoke) expect(Math.max(...steps.map(({ report }) => report.maxTerrainPenetrationM))).toBeLessThanOrEqual(0.25);
  339 |   expect(steps.every(({ report }) => Number.isFinite(report.workUnits) && report.workBudgetUnits > 0)).toBe(true);
  340 |   expect(steps.every(({ report, changes }) => changes.removedBodies >= report.returnedBodies + report.escapedDebrisBodies &&
  341 |     (!report.returnTransfers.some(transfer => transfer.terrainCells > 0) || changes.blocks > 0))).toBe(true);
  342 |   expect(steps.every(({ report }) => report.initialCells === report.terrainCells + report.bodyCells + report.particleCells +
  343 |     report.directRemovedCellsTotal + report.unspawnedCells)).toBe(true);
  344 |   expect(steps.every(({ report }) => Math.abs(report.initialMassKg - report.terrainMassKg - report.bodyMassKg -
  345 |     report.particleMassKg - report.directRemovedMassKg - report.unspawnedMassKg) <= report.initialMassKg * 1e-6)).toBe(true);
  346 |   if (pile) {
  347 |     const spawned = Math.max(...steps.map(({ report }) => report.spawnedHaufenBodies));
  348 |     expect(spawned).toBeGreaterThan(0);
  349 |     if (fixedSteps === undefined || fixedSteps >= 600) expect(spawned).toBe(count);
  350 |     if (smoke || fixedSteps !== undefined) {
  351 |       expect(Math.max(...steps.map(({ report }) => report.escapedOverWall))).toBe(0);
  352 |       expect(Math.max(...steps.map(({ report }) => report.escapedThroughWall))).toBe(0);
  353 |       expect(Math.max(...steps.map(({ report }) => report.escapedThroughFloor))).toBe(0);
  354 |     }
  355 |   } else if (repeatedSpheres) {
  356 |     expect(firstStep).toBe(1);
  357 |     expect(steps.filter(sample => sample.edits.includes("sphere")).map(({ report }) => report.step))
  358 |       .toEqual(sphereSchedule.map(({ step }) => step));
  359 |     expect(steps.filter(sample => sample.edits.includes("sphere")).every(({ report }) => report.removedCells > 0))
  360 |       .toBe(true);
  361 |     expect(steps.at(-1)!.report.step).toBe(repeatedSpheresEndStep);
  362 |     expect(steps.every(({ report }) => [report.bodyCount, report.releaseWaitMaxSteps, report.releaseWaitMeanSteps,
  363 |       report.oldestQueuedWaitSteps, report.overloadParticleFragments, report.escapedDebrisBodies,
  364 |       report.escapedDebrisCells].every(Number.isFinite))).toBe(true);
  365 |     const last = steps.at(-1)!.report;
  366 |     expect(last.fragmentCellsTotal).toBeGreaterThan(0);
  367 |     expect(last.fragmentParticleCellsTotal).toBeGreaterThanOrEqual(0);
  368 |     expect(last.fragmentParticleCellsTotal).toBeLessThanOrEqual(last.fragmentCellsTotal);
  369 |     expect(steps.every(({ report }) => report.returnTransfers.length === report.returnedBodies)).toBe(true);
  370 |     const returns = steps.flatMap(({ report }) => report.returnTransfers);
  371 |     expect(returns).toHaveLength(last.returnStats.bodies);
  372 |     expect(returns.filter(transfer => transfer.terrainCells > 0)).toHaveLength(last.returnStats.terrainBodies);
  373 |     expect(returns.every(transfer => transfer.beforeCells === transfer.terrainCells + transfer.particleCells + transfer.removedCells &&
  374 |       Math.abs(transfer.beforeMassKg - transfer.terrainMassKg - transfer.particleMassKg - transfer.removedMassKg) <=
  375 |         transfer.beforeMassKg * 1e-6)).toBe(true);
  376 |     if (smoke) {
  377 |       expect(last.releaseQueueLength).toBe(0);
  378 |       expect(last.bodyCount).toBeLessThan(Math.max(...steps.map(({ report }) => report.bodyCount)));
  379 |     }
  380 |   } else if (unedited) {
  381 |     expect(measurements.inputs).toHaveLength(0);
  382 |     expect(observation.observationLimitReached).toBe(false);
  383 |     expect(steps.at(-1)!.endedAt - steps[0].startedAt).toBeGreaterThanOrEqual(minimumObservationMs);
  384 |     expect(steps.every(({ report }) => report.terrainCells === report.initialCells && report.bodyCount === 0 &&
  385 |       report.stabilityReleasedCells === 0)).toBe(true);
  386 |   } else if (houseHole) {
> 387 |     expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["house-wall-hole"]);
      |                                                          ^ Error: expect(received).toEqual(expected) // deep equality
  388 |     expect(steps.reduce((sum, { report }) => sum + report.removedCells, 0)).toBe(72);
  389 |     expect(steps.every(({ report }) => report.stabilityReleasedCells === 0 && report.movingBodies === 0)).toBe(true);
  390 |   } else if (structureBlast) {
  391 |     expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["structure-blast"]);
  392 |     if (deterministicHall) {
  393 |       expect(steps.at(-1)!.report.stateHash).toMatch(/^[0-9a-f]{16}$/i);
  394 |     }
  395 |     const removed = steps.reduce((sum, { report }) => sum + report.removedCells, 0);
  396 |     if (kind === "haus") {
  397 |       expect(removed).toBeGreaterThan(0);
  398 |       expect(steps.some(({ report }) => report.stabilityReleasedCells > 0)).toBe(true);
  399 |     } else if (kind === "platte") {
  400 |       expect(removed).toBe(144);
  401 |       expect(steps.every(({ report }) => report.impactBodyFragments === 0 && report.impactBodyCells === 0 &&
  402 |         report.impactTerrainCells === 0 && report.particleCells === 0)).toBe(true);
  403 |       const plate = steps.filter(({ report }) => report.bodyCount > 0);
  404 |       expect(plate.length).toBeGreaterThan(0);
  405 |       expect(plate.every(({ report }) => report.bodyCount === 1 && report.bodyCells === 100352)).toBe(true);
  406 |       expect(steps.at(-1)!.report.bodyCells).toBe(100352);
  407 |       expect(plateDropM).toBeGreaterThan(0.49);
  408 |       expect(plateDropM).toBeLessThan(0.53);
  409 |     } else {
  410 |       expect(removed).toBe(kind === "halle" ? 1152 : 4608);
  411 |       expect(impact).toBeDefined();
  412 |       expect(steps.some(({ report }) => report.impactTerrainCells > 0)).toBe(true);
  413 |     }
  414 |     expect(duringCollapse).toBeDefined();
  415 |     if (kind === "turm") {
  416 |       expect(nearHorizontal, "intact tower reaches a near-horizontal pose").toBeDefined();
  417 |       expect(impact!.report.step).toBeGreaterThan(nearHorizontal!.report.step);
  418 |       expect(steps.find(({ report }) => report.step === duringCapture!.shownStep)?.report.bodyCount).toBe(1);
  419 |       expect(duringCapture!.finishedAt, "tower screenshot completed before the intact tower reaches 89 degrees")
  420 |         .toBeLessThan(nearHorizontal!.startedAt);
  421 |     }
  422 |     expect(pixels).toBeGreaterThan(100);
  423 |   } else {
  424 |     expect(measurements.inputs).toHaveLength(1);
  425 |     expect(measurements.inputs[0]).toMatchObject({ kind, cell: referenceHit });
  426 |     const removed = steps.reduce((count, { report }) => count + report.removedCells, 0);
  427 |     if (kind === "grenade") expect(removed).toBe(5000);
  428 |     else expect(removed).toBeGreaterThan(0);
  429 |     expect(pixels).toBeGreaterThan(100);
  430 |   }
  431 |   if (!repeatedSpheres && !unedited) {
  432 |     const changed = steps.find(({ changes, report }) => pile ? changes.createdBodies > 0 : report.removedCells > 0)!;
  433 |     const frame = measurements.frames.find(item => item.changedSteps.includes(changed.report.step))!;
  434 |     const visibility = frame.shown.find(sample => sample.step === changed.report.step)!;
  435 |     expect(visibility.framesToSubmit).toBeLessThanOrEqual(2);
  436 |     expect(visibility.toDoneMs).toBeGreaterThanOrEqual(0);
  437 |   }
  438 |   if (gpuLoad) {
  439 |     expect(fps).toBe("");
  440 |     expect(measurements.repeatedPresents).toBeUndefined();
  441 |     expect(measurements.frames.every(frame => frame.skipped.throttle === 0)).toBe(true);
  442 |     expect(measurements.frames.some(frame => (frame.gpu?.loadMs ?? 0) > 0)).toBe(true);
  443 |   }
  444 |   if (adapter?.timestampQuery) {
  445 |     expect(measurements.frames.some(({ step, gpu: timings }) => step >= firstStep && timings &&
  446 |       timings.rasterMs > 0 && timings.halfLightMs > 0 && timings.composeMs > 0)).toBe(true);
  447 |   }
  448 | });
  449 | }
  450 | 
  451 | test("Bisherige Startpfade und Messschalter", async ({ page }, testInfo) => {
  452 |   test.skip(!smoke, "Bestehende Routen gehören zum Funktions-Smoke.");
  453 |   await page.goto("/");
  454 |   await expect(page.locator("body")).toHaveAttribute("data-graphics-settings-ready", "true");
  455 |   await expect(page.locator("#debug-scene")).toBeVisible();
  456 |   await page.screenshot({ path: testInfo.outputPath("normal.png") });
  457 |   await page.goto("/?hestiaPrototype=1");
  458 |   await expect(page.locator("body")).toHaveAttribute("data-hestia-prototype-state", "Ready", { timeout: 30_000 });
  459 |   await page.screenshot({ path: testInfo.outputPath("hestia-prototype.png") });
  460 |   await page.goto("/?surfaceLab=1");
  461 |   await expect(page.locator("body")).toHaveAttribute("data-surface-lab-state", "Ready", { timeout: 30_000 });
  462 |   await page.screenshot({ path: testInfo.outputPath("surface-lab.png") });
  463 |   await page.goto("/?engineV2=sprengplatz");
  464 |   await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 35_000 });
  465 |   expect(await page.evaluate(() => "__engineV2" in window)).toBe(false);
  466 | });
  467 | 
```