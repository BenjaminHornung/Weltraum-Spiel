# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> F4 simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:153:3

# Error details

```
Error: page.evaluate: Execution context was destroyed, most likely because of a navigation.
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Stadtblock" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Stadtblock" [level=1] [ref=e5]
    - button "Kugelexplosion" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X wechselt Modus · Linksklick ändert Gelände
```

# Test source

```ts
  267 |       }
  268 |     }
  269 |     if (liveClock) {
  270 |       target = fixture.steps;
  271 |       await page.waitForFunction(step => {
  272 |         const probe = window.__engineV2!;
  273 |         return probe.fatal || (probe.steps.at(-1)?.report.step ?? 0) >= step;
  274 |       }, target, { timeout: 180_000 });
  275 |       if (schutt) {
  276 |         const limit = schuttStepLimit;
  277 |         const checkpoint = await page.waitForFunction(({ start, limit, quietFields }) => {
  278 |           const probe = window.__engineV2!;
  279 |           if (probe.fatal) throw new Error(probe.fatal);
  280 |           const step = Math.min(probe.steps.length, limit);
  281 |           // A sustained quiet window rejects a transiently empty queue.
  282 |           if (step >= start + 29 && probe.steps.slice(step - 30, step).every(({ report }) =>
  283 |             quietFields.every(field => (report as unknown as Record<string, unknown>)[field] === 0))) {
  284 |             return { step, quiet: true, limit };
  285 |           }
  286 |           return step === limit && { step, quiet: false, limit };
  287 |         }, { start: fixture.id === "F4" ? 901 : fixture.steps, limit, quietFields }, { timeout: schuttQuietTimeout, polling: 100 })
  288 |           .then(handle => handle.jsonValue(), async error => {
  289 |             const step = await page.evaluate(() => {
  290 |               if (window.__engineV2?.fatal) throw new Error(window.__engineV2.fatal);
  291 |               return window.__engineV2?.steps.at(-1)?.report.step;
  292 |             });
  293 |             if (!step || !String(error).includes("Timeout")) throw error;
  294 |             return { step, quiet: false, limit };
  295 |           });
  296 |         if (!checkpoint) throw new Error("Missing Schutt quiet checkpoint");
  297 |         schuttStop = checkpoint;
  298 |         if (schuttPictures && checkpoint.quiet) {
  299 |           await page.evaluate(step => Reflect.set(window, "__schuttRestStep", step), checkpoint.step);
  300 |           await page.waitForFunction(() => {
  301 |             const pictures = Reflect.get(window, "__schuttPictures") as { name: string; png?: string; error?: string }[];
  302 |             return pictures.some(picture => picture.name === "ruhe" && (picture.png || picture.error));
  303 |           }, undefined, { timeout: 5000 }).catch(() => undefined);
  304 |         }
  305 |         const requestedAfter = await page.evaluate(() => {
  306 |           const step = window.__engineV2!.steps.at(-1)!.report.step;
  307 |           (Reflect.get(window, "__limitsCapture") as () => void)();
  308 |           return step;
  309 |         });
  310 |         const hash = await page.waitForFunction(after => window.__engineV2!.steps.find(({ report }) =>
  311 |           report.step > after && report.stateHash)?.report.step ?? false,
  312 |         requestedAfter, { timeout: 20_000 });
  313 |         target = Number(await hash.jsonValue());
  314 |       } else if (fixture.city === "F4") {
  315 |         const checkpoint = await page.waitForFunction(({ fixed, limit }) => {
  316 |           const probe = window.__engineV2!;
  317 |           if (probe.fatal) throw new Error(probe.fatal);
  318 |           for (let step = fixed; step <= Math.min(limit, probe.steps.length); step += 30) {
  319 |             const row = probe.steps[step - 1].report;
  320 |             if (row.activeBodies === 0 && row.releaseQueueLength === 0) return { step, quiet: true };
  321 |           }
  322 |           return probe.steps.length >= limit ? { step: limit, quiet: false } : false;
  323 |         }, { fixed: fixture.steps, limit: cityCases.F4.limitSteps }, { timeout: 180_000, polling: 50 });
  324 |         const stopped = await checkpoint.jsonValue();
  325 |         if (!stopped) throw new Error("Missing F4 quiet checkpoint");
  326 |         const requestSentAfter = await page.evaluate(() => {
  327 |           const step = window.__engineV2!.steps.at(-1)!.report.step;
  328 |           (Reflect.get(window, "__limitsCapture") as () => void)();
  329 |           return step;
  330 |         });
  331 |         const hashed = await page.waitForFunction(after => {
  332 |           const probe = window.__engineV2!;
  333 |           if (probe.fatal) throw new Error(probe.fatal);
  334 |           return probe.steps.find(({ report }) => report.step > after && report.stateHash)?.report.step ?? false;
  335 |         }, requestSentAfter, { timeout: 20_000 });
  336 |         const hashedStep = await hashed.jsonValue();
  337 |         if (typeof hashedStep !== "number") throw new Error("Missing F4 live end hash");
  338 |         target = hashedStep;
  339 |         liveCityStop = { quietCheckpoint: stopped.step, reachedQuiet: stopped.quiet, requestSentAfter };
  340 |       }
  341 |     } else {
  342 |       const initialPictureStep = fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0;
  343 |       await advanceTo(initialPictureStep);
  344 |       await picture(initialPictureStep);
  345 |       const damagePictureStep = (fixture.edits[0]?.step ?? 1) + 119;
  346 |       await advanceTo(damagePictureStep);
  347 |       await picture(damagePictureStep);
  348 |       await advanceTo(fixture.steps);
  349 |     }
  350 |     if (fixture.city === "F4" && !liveClock) {
  351 |       while (target < cityCases.F4.limitSteps) {
  352 |         const quiet = await page.evaluate(() => {
  353 |           const row = window.__engineV2!.steps.at(-1)!.report;
  354 |           return row.activeBodies === 0 && row.releaseQueueLength === 0;
  355 |         });
  356 |         if (quiet) break;
  357 |         await advanceTo(Math.min(target + 30, cityCases.F4.limitSteps));
  358 |       }
  359 |       await advance(page, 1, ++target, true);
  360 |     }
  361 |     await page.waitForFunction(({ target, liveClock }) => {
  362 |       const probe = window.__engineV2!;
  363 |       return probe.fatal || probe.frames.some(frame => frame.gpu && (liveClock ? frame.step > 0 && frame.step <= target :
  364 |         frame.step === target));
  365 |     }, { target, liveClock }, { timeout: 20_000 });
  366 |     const finishedAt = new Date().toISOString();
> 367 |     const data = await page.evaluate(({ target, liveClock }) => {
      |                             ^ Error: page.evaluate: Execution context was destroyed, most likely because of a navigation.
  368 |       const { steps, frames, fatal, timeScale } = window.__engineV2!;
  369 |       const captured = steps.slice(0, target);
  370 |       return { steps: captured, fatal, cutTrace: Reflect.get(window, "__limitsCutTrace") as CutTrace | undefined,
  371 |         frames: frames.filter(frame => frame.step <= target).map(({ frame, step, gpu, completedAt, submittedAt, cpuIntervalMs }) =>
  372 |         ({ frame, step, frameMs: gpu?.frameMs ?? null, gpu, completedAt, submittedAt, cpuIntervalMs })),
  373 |       timeScale: liveClock ? timeScale.filter(sample => sample.startAt + 1000 <= (captured.at(-1)?.endedAt ?? 0)) : undefined };
  374 |     }, { target, liveClock });
  375 |     expect(data.fatal).toBeUndefined();
  376 |     if (!liveClock) await picture(target);
  377 |     const rows = data.steps.map(({ report }) => report as CoreReport);
  378 |     const last = rows.at(-1)!;
  379 |     const fixed = rows[fixture.steps - 1];
  380 |     const liveCheckpoints = liveClock ? [...new Set([fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0,
  381 |       (fixture.edits[0]?.step ?? 1) + 119, fixture.steps, target])].map(step => {
  382 |       const observed = data.frames.filter(frame => frame.gpu).find(frame => frame.step >= step);
  383 |       return { requestedStep: step, gpuFrame: observed?.frame ?? null, observedStep: observed?.step ?? null,
  384 |         exact: observed?.step === step };
  385 |     }) : undefined;
  386 |     const liveF4Extension = liveCityStop && {
  387 |       ...liveCityStop, fixedStep: fixture.steps, capturedHashStep: target,
  388 |       furtherSteps: target - fixture.steps,
  389 |       additionalWallMs: data.steps.at(-1)!.endedAt - data.steps[fixture.steps - 1].endedAt,
  390 |     };
  391 |     const phaseSamples = Object.fromEntries([...new Set(rows.flatMap(row =>
  392 |       Object.keys(row).filter(key => key !== "totalMs" && /Ms$/.test(key))))].sort().map(key => [key, rows.map(row => row[key])]));
  393 |     const phaseMax = Object.fromEntries(Object.entries(phaseSamples).map(([field, values]) =>
  394 |       [field, values.reduce<number>((max, value) => Math.max(max, Number(value)), 0)]));
  395 |     let eventCells = 0, eventMassKg = 0;
  396 |     const balance = rows.map(row => {
  397 |       for (const event of row.implicitLosses ?? []) {
  398 |         eventCells += event.cellCount;
  399 |         eventMassKg += event.massKg;
  400 |       }
  401 |       const implicitCells = row.implicitLostCellsTotal ?? 0;
  402 |       const implicitMassKg = row.implicitLostMassKg ?? 0;
  403 |       const cells = row.initialCells - row.terrainCells - (schutt ? row.looseCells! : 0) - row.bodyCells - row.particleCells
  404 |         - row.directRemovedCellsTotal - row.unspawnedCells - implicitCells;
  405 |       const massKg = row.initialMassKg - row.terrainMassKg - (schutt ? row.looseMassKg! : 0) - row.bodyMassKg - row.particleMassKg
  406 |         - row.directRemovedMassKg - row.unspawnedMassKg - implicitMassKg;
  407 |       return { step: row.step, cells, massKg, eventCells: implicitCells - eventCells, eventMassKg: implicitMassKg - eventMassKg };
  408 |     });
  409 |     const violations = balance.filter(row => row.cells !== 0 || row.eventCells !== 0 ||
  410 |       [row.massKg, row.eventMassKg].some(kg => !Number.isFinite(kg) || Math.abs(kg) > 0.000001));
  411 |     const lossProtocolErrors = rows.filter(row => profile !== "base" && (
  412 |       !Number.isSafeInteger(row.implicitLostCellsTotal) || !Number.isFinite(row.implicitLostMassKg)
  413 |       || !Array.isArray(row.implicitLosses) || row.implicitLosses.some(event =>
  414 |         !(schutt ? event.reason === "belowFloor" : ["returnRemnant", "belowFloor"].includes(event.reason)) || !Number.isSafeInteger(event.bodyId)
  415 |         || !Array.isArray(event.positionM) || event.positionM.length !== 3 || !event.positionM.every(Number.isFinite)
  416 |         || !Number.isSafeInteger(event.materialId) || !Number.isSafeInteger(event.cellCount)
  417 |         || event.cellCount <= 0 || !Number.isFinite(event.massKg) || event.massKg <= 0))).map(row => row.step);
  418 |     const colliderUnitViolations = rows.filter(row => profile !== "base" && (
  419 |       ![row.returnColliderWorkUnits, row.returnColliderOperations, row.returnColliderFullOperations,
  420 |         row.returnWorkUnits].every(value => Number.isSafeInteger(value) && value >= 0)
  421 |       || row.returnColliderFullOperations > row.returnColliderOperations
  422 |       || returnColliderFullUnits * row.returnColliderFullOperations > row.returnColliderWorkUnits
  423 |       || row.returnColliderWorkUnits > row.returnWorkUnits || row.returnWorkUnits > row.workUnits
  424 |     )).map(row => row.step);
  425 |     const unitViolations = rows.filter(row => !Number.isSafeInteger(row.workUnits) || !Number.isSafeInteger(row.workAvailableUnits) ||
  426 |       row.workUnits < 0 || row.workUnits > row.workAvailableUnits || row.workAvailableUnits > 6000)
  427 |       .map(({ step, workUnits, workAvailableUnits }) => ({ step, workUnits, workAvailableUnits }));
  428 |     let timing, timingError;
  429 |     try {
  430 |       // The integration-base binary predates the explicit loss stock.
  431 |       timing = summarizeCityRun(rows.map(row => ({
  432 |         ...row, implicitLostCellsTotal: row.implicitLostCellsTotal ?? 0,
  433 |       })), data.frames.filter(frame => frame.step > 0), target, fixture.city ? 2_946_022 : rows[0].initialCells);
  434 |     } catch (error) {
  435 |       timingError = String(error);
  436 |     }
  437 |     const worst = timing?.worstSimulatedSecond;
  438 |     const worstAverageMs = worst ? worst.totalCoreMs / 60 : null;
  439 |     const theoreticalTimeFactor = worst ? Math.min(1, 1000 / worst.totalCoreMs) : null;
  440 |     const liveTimeScale = data.timeScale?.length ? {
  441 |       samples: data.timeScale.length,
  442 |       minimum: Math.min(...data.timeScale.map(sample => sample.factor)),
  443 |       average: data.timeScale.reduce((total, sample) => total + sample.factor, 0) / data.timeScale.length,
  444 |       minimumStepsPerSecond: Math.min(...data.timeScale.map(sample => sample.steps)),
  445 |       belowSixtySeconds: data.timeScale.filter(sample => sample.steps < 60).length,
  446 |       elapsedFirstToLastMs: data.steps.at(-1)!.endedAt - data.steps[0].startedAt,
  447 |     } : undefined;
  448 |     const inputStep = fixture.edits[0]?.step ?? 0;
  449 |     const firstMovement = rows.find(row => row.step >= inputStep && row.movingBodies > 0)?.step ?? null;
  450 |     const effectSteps = inputStep ? {
  451 |       input: inputStep,
  452 |       firstRemoval: rows.find(row => row.step >= inputStep && row.removedCells > 0)?.step ?? null,
  453 |       firstRelease: rows.find(row => row.step >= inputStep && row.releasedBodies > 0)?.step ?? null,
  454 |       firstBurstDrain: fixture.id === "sphere-burst" ? rows.find(row => row.step >= inputStep &&
  455 |         row.editsWaiting === 0 && row.editsInProgress === 0)?.step ?? null : null,
  456 |     } : undefined;
  457 |     const firstPostReleasePhysics = effectSteps?.firstRelease == null ? undefined : rows.find(row =>
  458 |       row.step >= effectSteps.firstRelease! && row.physicsSubsteps > 0);
  459 |     const physicsAfterRelease = firstPostReleasePhysics && {
  460 |       releasedAt: effectSteps!.firstRelease, physicsAt: firstPostReleasePhysics.step,
  461 |       physicsMs: firstPostReleasePhysics.physicsMs, physicsStepMs: firstPostReleasePhysics.physicsStepMs,
  462 |       totalMs: firstPostReleasePhysics.totalMs,
  463 |     };
  464 |     const detachedTelemetryErrors = followup || schutt ? rows.filter(row =>
  465 |       ![row.detachedWaitingCells, row.detachedWaitingParts, row.oldestDetachedWaitSteps, row.oldestBodyImpactWaitSteps, row.completedPlanAgeSteps,
  466 |         row.oldestPlanWaitSteps, row.releaseWaitMaxSteps]
  467 |         .every(value => value !== undefined && Number.isSafeInteger(value) && value >= 0)
```