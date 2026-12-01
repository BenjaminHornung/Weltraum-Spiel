# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sprengplatz.spec.ts >> Messfall haus-unbeschaedigt
- Location: tests\engine-v2\sprengplatz.spec.ts:116:1

# Error details

```
Error: unchanged scene across all four light phases

expect(received).toEqual(expected) // deep equality

- Expected  - 1
+ Received  + 1

  Array [
    0,
    0,
-   0,
+   2,
    0,
  ]
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Haus" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Haus" [level=1] [ref=e5]
    - button "Erdgeschossseite sprengen" [ref=e6] [cursor=pointer]
    - button "Wandloch sprengen" [ref=e7] [cursor=pointer]
    - paragraph [ref=e8]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X sprengt eine Erdgeschossseite
```

# Test source

```ts
  242 |       const requestedAt = await page.evaluate(() => performance.timeOrigin + performance.now());
  243 |       await page.screenshot({ path: testInfo.outputPath(`${kind}-during.png`) });
  244 |       const finishedAt = await page.evaluate(() => performance.timeOrigin + performance.now());
  245 |       duringCapture = { shownStep, requestedAt, finishedAt };
  246 |     } else if (houseHole && !scheduledStructureEdit) {
  247 |       await page.getByRole("button", { name: "Wandloch sprengen" }).click();
  248 |     } else if (!pile && !repeatedSpheres && !unedited && !houseHole) {
  249 |       await page.getByLabel("Sprengplatz", { exact: true }).click({ position });
  250 |     }
  251 |     const end = await page.waitForFunction(({ kind, structure, unedited, editKind, count, minimumSteps,
  252 |       minimumObservationMs, maxObservationMs, smoke, endStep, fixedSteps }) => {
  253 |       const probe = window.__engineV2!;
  254 |       if (probe.fatal) throw new Error(probe.fatal);
  255 |       const start = kind === "haufen" || unedited || endStep !== undefined ? probe.steps[0] :
  256 |         probe.steps.find(sample => editKind !== undefined && sample.edits.includes(editKind));
  257 |       const last = probe.steps.at(-1);
  258 |       if (!start || !last || probe.timeScale.length === 0) return false;
  259 |       const stepCount = last.report.step - start.report.step + 1;
  260 |       const elapsedMs = last.endedAt - start.startedAt;
  261 |       const targetStep = endStep ?? (fixedSteps === undefined ? undefined : start.report.step + fixedSteps - 1);
  262 |       if (targetStep !== undefined) {
  263 |         const complete = last.report.step >= targetStep;
  264 |         if (!complete && elapsedMs < maxObservationMs) return false;
  265 |         return { firstStep: start.report.step, stepCount: complete ? targetStep - start.report.step + 1 : stepCount,
  266 |           settled: null, observationLimitReached: !complete };
  267 |       }
  268 |       const observed = stepCount >= minimumSteps && elapsedMs >= minimumObservationMs;
  269 |       const spawned = count === undefined || last.report.spawnedHaufenBodies === count;
  270 |       const quiet = stepCount >= 120 && probe.steps.slice(-120).every(({ report }) => report.movingBodies === 0 &&
  271 |         report.generationPending === 0 && report.connectivityPending === 0 &&
  272 |         report.releaseQueueLength === 0 && report.impactPending === 0);
  273 |       const longScene = kind === "haufen" || structure;
  274 |       const fullSeconds = probe.timeScale.slice(-3);
  275 |       const realTime = fullSeconds.length === 3 && fullSeconds.every(sample => sample.steps >= 59);
  276 |       const recovered = !longScene || unedited || smoke || (quiet && realTime);
  277 |       if (elapsedMs >= maxObservationMs || (observed && spawned && recovered)) {
  278 |         return { firstStep: start.report.step, stepCount, settled: longScene ? spawned && quiet : null,
  279 |           observationLimitReached: elapsedMs >= maxObservationMs };
  280 |       }
  281 |       return false;
  282 |     }, { kind, structure, unedited, editKind, count, minimumSteps, minimumObservationMs, maxObservationMs, smoke, fixedSteps: caseFixedSteps,
  283 |       endStep: repeatedSpheres ? repeatedSpheresEndStep : undefined }, { polling: 250, timeout: maxObservationMs + 15_000 });
  284 |     observation = await end.jsonValue() as
  285 |       { firstStep: number; stepCount: number; settled: boolean | null; observationLimitReached: boolean };
  286 |     await page.waitForFunction(step => window.__engineV2!.frames.slice(-12)
  287 |       .some(frame => frame.step >= step && frame.completedAt !== undefined),
  288 |     observation.firstStep + observation.stepCount - 1, { polling: 100, timeout: 8000 });
  289 |   } finally {
  290 |     if (stopTrace) await stopTrace(testInfo.outputPath("chrome-trace.json.gz"));
  291 |     if (stopCapture) compositorFrames = await stopCapture();
  292 |   }
  293 |   const { firstStep, stepCount } = observation;
  294 |   if (scheduledStructureEdit) expect(firstStep).toBe(structureEditStep);
  295 |   const after = await page.screenshot({ path: testInfo.outputPath(pile ? "haufen.png" : `${kind}-after.png`) });
  296 |   // A collapsing building can leave the center crop entirely. Exclude the controls from the wider comparison.
  297 |   const controls = structure ? await page.locator(".sprengplatz-controls").boundingBox() : undefined;
  298 |   const belowControls = controls ? Math.ceil(controls.y + controls.height) : 0;
  299 |   const region = structure ? { x: 0, y: belowControls, width, height: height - belowControls }
  300 |     : { x: position.x - 60, y: position.y - 60, width: 120, height: 120 };
  301 |   const pixels = before ? await changedPixels(page, before, after, region) : null;
  302 |   let parityImage = after;
  303 |   if (process.env.HESTIA_V2_DARK_COVER === "1") {
  304 |     await assertDarkCover(page);
  305 |     if (lightParity) {
  306 |       await armSceneFrameReadback(page);
  307 |       const { images } = await readSceneFrameDifferences(page, true);
  308 |       parityImage = Buffer.from(images![0], "base64");
  309 |     }
  310 |   }
  311 |   const parity = lightParity ? await countParityPixels(page, parityImage) : undefined;
  312 |   const rest = restObservation ? await observeRest(page, [testInfo.outputPath(`${kind}-ruhe-1.png`),
  313 |     testInfo.outputPath(`${kind}-ruhe-2.png`)]) : undefined;
  314 |   const measurements = await page.evaluate(() => window.__engineV2!);
  315 |   const pageVisibility = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  316 |   if (fps && present !== "standard") expect(measurements.repeatedPresents?.length).toBeGreaterThan(0);
  317 |   if (gpuTrace || pauseVariant) await writeFile(testInfo.outputPath("gpu-trace.json"), JSON.stringify(await readGpuTrace(page), null, 2));
  318 |   const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  319 |   const impact = structureBlast ? steps.find(({ report }) => report.impactBodyFragments > 0) : undefined;
  320 |   const plateHeights = kind === "platte" ? steps.flatMap(({ report }) => report.plateHeightM ?? []) : [];
  321 |   const plateDropM = plateHeights.length ? plateHeights[0] - Math.min(...plateHeights) : undefined;
  322 |   const nearHorizontal = kind === "turm" ? steps.find(({ report }) =>
  323 |     (report.towerTiltDegrees ?? 0) >= towerNearHorizontalDegrees) : undefined;
  324 |   const duringCollapse = duringCapture && { ...duringCapture, impactStep: impact?.report.step,
  325 |     nearHorizontalStep: nearHorizontal?.report.step };
  326 |   const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames,
  327 |     steps[0].endedAt, position);
  328 |   // Save evidence before assertions so an acceptance miss retains its trace.
  329 |   await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, fps, gpu, present, pauseVariant,
  330 |     lightProfile, gpuLoad, queueLimit, canvasSize, pageVisibility, parity, compositor,
  331 |     workerCpu: cpuProof ? await cpuProof.finish(workerCpu!) : undefined,
  332 |     runs: [{ kind, count, ...observation, duringCollapse, plateDropM,
  333 |       sphereSchedule: repeatedSpheres ? sphereSchedule : undefined,
  334 |       stationaryRefreshMs: refresh, measurements, changedPixels: pixels, rest }] }, null, 2));
  335 | 
  336 |   const staticRest = rest?.continuousRest && rest.pageVisible && rest.seconds.every(second => second.poseSamples === second.steps &&
  337 |     second.maxTranslationPerStepMm === 0 && second.maxRotationPerStepDegrees === 0 && second.bodyMembershipChanges === 0 &&
  338 |     second.blockMessages === 0 && second.meshBuilds === 0);
  339 |   if (smoke && requiredRestObservation) expect(staticRest, "complete quiet window for the light comparison").toBe(true);
  340 |   if (rest && staticRest) {
  341 |     expect(rest.pixels.comparisons.map(sample => sample.changed), "unchanged scene across all four light phases")
> 342 |       .toEqual([0, 0, 0, 0]);
      |        ^ Error: unchanged scene across all four light phases
  343 |   }
  344 |   if (compositor) expect(compositor.framesToChange, "edit visible in a compositor capture").not.toBeNull();
  345 |   if (parity) {
  346 |     expect(parity.mismatches, "pixels where the BVH and the linear scan disagree").toBe(0);
  347 |     expect(parity.bodyHits, "pixels with a body occluder in the linear scan").toBeGreaterThan(0);
  348 |   }
  349 |   expect(steps).toHaveLength(stepCount);
  350 |   expect(measurements.queueLimit).toBe(queueLimit ?? 2);
  351 |   if (caseFixedSteps !== undefined) expect(stepCount).toBe(caseFixedSteps);
  352 |   if (!unedited && !houseHole) expect(steps.some(({ report }) => report.movingBodies > 0)).toBe(true);
  353 |   expect(steps.every(({ report }) => Number.isFinite(report.maxTerrainPenetrationM) && report.maxTerrainPenetrationM >= 0)).toBe(true);
  354 |   if (structure && smoke) expect(Math.max(...steps.map(({ report }) => report.maxTerrainPenetrationM))).toBeLessThanOrEqual(0.25);
  355 |   expect(steps.every(({ report }) => Number.isFinite(report.workUnits) && report.workBudgetUnits > 0)).toBe(true);
  356 |   expect(steps.every(({ report, changes }) => changes.removedBodies >= report.returnedBodies + report.escapedDebrisBodies &&
  357 |     (!report.returnTransfers.some(transfer => transfer.terrainCells > 0) || changes.blocks > 0))).toBe(true);
  358 |   expect(steps.every(({ report }) => report.initialCells === report.terrainCells + report.bodyCells + report.particleCells +
  359 |     report.directRemovedCellsTotal + report.unspawnedCells)).toBe(true);
  360 |   expect(steps.every(({ report }) => Math.abs(report.initialMassKg - report.terrainMassKg - report.bodyMassKg -
  361 |     report.particleMassKg - report.directRemovedMassKg - report.unspawnedMassKg) <= report.initialMassKg * 1e-6)).toBe(true);
  362 |   if (pile) {
  363 |     const spawned = Math.max(...steps.map(({ report }) => report.spawnedHaufenBodies));
  364 |     expect(spawned).toBeGreaterThan(0);
  365 |     if (fixedSteps === undefined || fixedSteps >= 600) expect(spawned).toBe(count);
  366 |     if (smoke || fixedSteps !== undefined) {
  367 |       expect(Math.max(...steps.map(({ report }) => report.escapedOverWall))).toBe(0);
  368 |       expect(Math.max(...steps.map(({ report }) => report.escapedThroughWall))).toBe(0);
  369 |       expect(Math.max(...steps.map(({ report }) => report.escapedThroughFloor))).toBe(0);
  370 |     }
  371 |   } else if (repeatedSpheres) {
  372 |     expect(firstStep).toBe(1);
  373 |     expect(steps.filter(sample => sample.edits.includes("sphere")).map(({ report }) => report.step))
  374 |       .toEqual(sphereSchedule.map(({ step }) => step));
  375 |     expect(steps.filter(sample => sample.edits.includes("sphere")).every(({ report }) => report.removedCells > 0))
  376 |       .toBe(true);
  377 |     expect(steps.at(-1)!.report.step).toBe(repeatedSpheresEndStep);
  378 |     expect(steps.every(({ report }) => [report.bodyCount, report.releaseWaitMaxSteps, report.releaseWaitMeanSteps,
  379 |       report.oldestQueuedWaitSteps, report.overloadParticleFragments, report.escapedDebrisBodies,
  380 |       report.escapedDebrisCells].every(Number.isFinite))).toBe(true);
  381 |     const last = steps.at(-1)!.report;
  382 |     expect(last.fragmentCellsTotal).toBeGreaterThan(0);
  383 |     expect(last.fragmentParticleCellsTotal).toBeGreaterThanOrEqual(0);
  384 |     expect(last.fragmentParticleCellsTotal).toBeLessThanOrEqual(last.fragmentCellsTotal);
  385 |     expect(steps.every(({ report }) => report.returnTransfers.length === report.returnedBodies)).toBe(true);
  386 |     const returns = steps.flatMap(({ report }) => report.returnTransfers);
  387 |     expect(returns).toHaveLength(last.returnStats.bodies);
  388 |     expect(returns.filter(transfer => transfer.terrainCells > 0)).toHaveLength(last.returnStats.terrainBodies);
  389 |     expect(returns.every(transfer => transfer.beforeCells === transfer.terrainCells + transfer.particleCells + transfer.removedCells &&
  390 |       Math.abs(transfer.beforeMassKg - transfer.terrainMassKg - transfer.particleMassKg - transfer.removedMassKg) <=
  391 |         transfer.beforeMassKg * 1e-6)).toBe(true);
  392 |     if (smoke) {
  393 |       expect(last.releaseQueueLength).toBe(0);
  394 |       expect(last.bodyCount).toBeLessThan(Math.max(...steps.map(({ report }) => report.bodyCount)));
  395 |     }
  396 |   } else if (unedited) {
  397 |     expect(measurements.inputs).toHaveLength(0);
  398 |     expect(observation.observationLimitReached).toBe(false);
  399 |     expect(steps.at(-1)!.endedAt - steps[0].startedAt).toBeGreaterThanOrEqual(minimumObservationMs);
  400 |     expect(steps.every(({ report }) => report.terrainCells === report.initialCells && report.bodyCount === 0 &&
  401 |       report.stabilityReleasedCells === 0)).toBe(true);
  402 |   } else if (houseHole) {
  403 |     expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["house-wall-hole"]);
  404 |     expect(steps.reduce((sum, { report }) => sum + report.removedCells, 0)).toBe(72);
  405 |     expect(steps.every(({ report }) => report.stabilityReleasedCells === 0 && report.movingBodies === 0)).toBe(true);
  406 |   } else if (structureBlast) {
  407 |     expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["structure-blast"]);
  408 |     if (deterministicHall) {
  409 |       expect(steps.at(-1)!.report.stateHash).toMatch(/^[0-9a-f]{16}$/i);
  410 |     }
  411 |     const removed = steps.reduce((sum, { report }) => sum + report.removedCells, 0);
  412 |     if (kind === "haus") {
  413 |       expect(removed).toBeGreaterThan(0);
  414 |       expect(steps.some(({ report }) => report.stabilityReleasedCells > 0)).toBe(true);
  415 |     } else if (kind === "platte") {
  416 |       expect(removed).toBe(144);
  417 |       expect(steps.every(({ report }) => report.impactBodyFragments === 0 && report.impactBodyCells === 0 &&
  418 |         report.impactTerrainCells === 0 && report.particleCells === 0)).toBe(true);
  419 |       const plate = steps.filter(({ report }) => report.bodyCount > 0);
  420 |       expect(plate.length).toBeGreaterThan(0);
  421 |       expect(plate.every(({ report }) => report.bodyCount === 1 && report.bodyCells === 100352)).toBe(true);
  422 |       expect(steps.at(-1)!.report.bodyCells).toBe(100352);
  423 |       expect(plateDropM).toBeGreaterThan(0.49);
  424 |       expect(plateDropM).toBeLessThan(0.53);
  425 |     } else {
  426 |       expect(removed).toBe(kind === "halle" ? 1152 : 4608);
  427 |       expect(impact).toBeDefined();
  428 |       expect(steps.some(({ report }) => report.impactTerrainCells > 0)).toBe(true);
  429 |     }
  430 |     expect(duringCollapse).toBeDefined();
  431 |     if (kind === "turm") {
  432 |       expect(nearHorizontal, "intact tower reaches a near-horizontal pose").toBeDefined();
  433 |       expect(impact!.report.step).toBeGreaterThan(nearHorizontal!.report.step);
  434 |       expect(steps.find(({ report }) => report.step === duringCapture!.shownStep)?.report.bodyCount).toBe(1);
  435 |       expect(duringCapture!.finishedAt, "tower screenshot completed before the intact tower reaches 89 degrees")
  436 |         .toBeLessThan(nearHorizontal!.startedAt);
  437 |     }
  438 |     expect(pixels).toBeGreaterThan(100);
  439 |   } else {
  440 |     expect(measurements.inputs).toHaveLength(1);
  441 |     expect(measurements.inputs[0]).toMatchObject({ kind, cell: referenceHit });
  442 |     const removed = steps.reduce((count, { report }) => count + report.removedCells, 0);
```