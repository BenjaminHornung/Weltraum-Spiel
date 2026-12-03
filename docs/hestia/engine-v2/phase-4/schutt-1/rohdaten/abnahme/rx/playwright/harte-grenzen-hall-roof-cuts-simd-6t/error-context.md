# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-roof-cuts simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:153:3

# Error details

```
Error: page.evaluate: Execution context was destroyed, most likely because of a navigation.
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Halle" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Halle" [level=1] [ref=e5]
    - button "Explosion auslösen" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X löst die Explosion aus
```

# Test source

```ts
  267 |       await writeFile(join(folder, `${name}-step-${step}.png`), await page.screenshot(), { flag: "wx" });
  268 |       pictureSteps.push(step);
  269 |     }
  270 | 
  271 |     async function advanceTo(step: number) {
  272 |       while (target < step) {
  273 |         const count = Math.min(30, step - target);
  274 |         target += count;
  275 |         await advance(page, count, target);
  276 |       }
  277 |     }
  278 |     if (liveClock) {
  279 |       target = fixture.steps;
  280 |       await page.waitForFunction(step => {
  281 |         const probe = window.__engineV2!;
  282 |         return probe.fatal || (probe.steps.at(-1)?.report.step ?? 0) >= step;
  283 |       }, target, { timeout: 180_000 });
  284 |       if (schutt) {
  285 |         const limit = schuttStepLimit;
  286 |         const checkpoint = await page.waitForFunction(({ start, limit, quietFields }) => {
  287 |           const probe = window.__engineV2!;
  288 |           if (probe.fatal) throw new Error(probe.fatal);
  289 |           const step = Math.min(probe.steps.length, limit);
  290 |           // A sustained quiet window rejects a transiently empty queue.
  291 |           if (step >= start + 29 && probe.steps.slice(step - 30, step).every(({ report }) =>
  292 |             quietFields.every(field => (report as unknown as Record<string, unknown>)[field] === 0))) {
  293 |             return { step, quiet: true, limit };
  294 |           }
  295 |           return step === limit && { step, quiet: false, limit };
  296 |         }, { start: fixture.id === "F4" ? 901 : fixture.steps, limit, quietFields }, { timeout: schuttQuietTimeout, polling: 100 })
  297 |           .then(handle => handle.jsonValue(), async error => {
  298 |             const step = await page.evaluate(() => {
  299 |               if (window.__engineV2?.fatal) throw new Error(window.__engineV2.fatal);
  300 |               return window.__engineV2?.steps.at(-1)?.report.step;
  301 |             });
  302 |             if (!step || !String(error).includes("Timeout")) throw error;
  303 |             return { step, quiet: false, limit };
  304 |           });
  305 |         if (!checkpoint) throw new Error("Missing Schutt quiet checkpoint");
  306 |         schuttStop = checkpoint;
  307 |         if (schuttPictures && checkpoint.quiet) {
  308 |           await page.evaluate(step => Reflect.set(window, "__schuttRestStep", step), checkpoint.step);
  309 |           await page.waitForFunction(() => {
  310 |             const pictures = Reflect.get(window, "__schuttPictures") as { name: string; png?: string; error?: string }[];
  311 |             return pictures.some(picture => picture.name === "ruhe" && (picture.png || picture.error));
  312 |           }, undefined, { timeout: 5000 }).catch(() => undefined);
  313 |         }
  314 |         const requestedAfter = await page.evaluate(() => {
  315 |           const step = window.__engineV2!.steps.at(-1)!.report.step;
  316 |           (Reflect.get(window, "__limitsCapture") as () => void)();
  317 |           return step;
  318 |         });
  319 |         const hash = await page.waitForFunction(after => window.__engineV2!.steps.find(({ report }) =>
  320 |           report.step > after && report.stateHash)?.report.step ?? false,
  321 |         requestedAfter, { timeout: 20_000 });
  322 |         target = Number(await hash.jsonValue());
  323 |       } else if (fixture.city === "F4") {
  324 |         const checkpoint = await page.waitForFunction(({ fixed, limit }) => {
  325 |           const probe = window.__engineV2!;
  326 |           if (probe.fatal) throw new Error(probe.fatal);
  327 |           for (let step = fixed; step <= Math.min(limit, probe.steps.length); step += 30) {
  328 |             const row = probe.steps[step - 1].report;
  329 |             if (row.activeBodies === 0 && row.releaseQueueLength === 0) return { step, quiet: true };
  330 |           }
  331 |           return probe.steps.length >= limit ? { step: limit, quiet: false } : false;
  332 |         }, { fixed: fixture.steps, limit: cityCases.F4.limitSteps }, { timeout: 180_000, polling: 50 });
  333 |         const stopped = await checkpoint.jsonValue();
  334 |         if (!stopped) throw new Error("Missing F4 quiet checkpoint");
  335 |         const requestSentAfter = await page.evaluate(() => {
  336 |           const step = window.__engineV2!.steps.at(-1)!.report.step;
  337 |           (Reflect.get(window, "__limitsCapture") as () => void)();
  338 |           return step;
  339 |         });
  340 |         const hashed = await page.waitForFunction(after => {
  341 |           const probe = window.__engineV2!;
  342 |           if (probe.fatal) throw new Error(probe.fatal);
  343 |           return probe.steps.find(({ report }) => report.step > after && report.stateHash)?.report.step ?? false;
  344 |         }, requestSentAfter, { timeout: 20_000 });
  345 |         const hashedStep = await hashed.jsonValue();
  346 |         if (typeof hashedStep !== "number") throw new Error("Missing F4 live end hash");
  347 |         target = hashedStep;
  348 |         liveCityStop = { quietCheckpoint: stopped.step, reachedQuiet: stopped.quiet, requestSentAfter };
  349 |       }
  350 |     } else {
  351 |       const initialPictureStep = fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0;
  352 |       await advanceTo(initialPictureStep);
  353 |       await picture(initialPictureStep);
  354 |       const damagePictureStep = (fixture.edits[0]?.step ?? 1) + 119;
  355 |       await advanceTo(damagePictureStep);
  356 |       await picture(damagePictureStep);
  357 |       await advanceTo(fixture.steps);
  358 |     }
  359 |     if (fixture.city === "F4" && !liveClock) {
  360 |       while (target < cityCases.F4.limitSteps) {
  361 |         const quiet = await page.evaluate(() => {
  362 |           const row = window.__engineV2!.steps.at(-1)!.report;
  363 |           return row.activeBodies === 0 && row.releaseQueueLength === 0;
  364 |         });
  365 |         if (quiet) break;
  366 |         await advanceTo(Math.min(target + 30, cityCases.F4.limitSteps));
> 367 |       }
      |                             ^ Error: page.evaluate: Execution context was destroyed, most likely because of a navigation.
  368 |       await advance(page, 1, ++target, true);
  369 |     }
  370 |     await page.waitForFunction(({ target, liveClock }) => {
  371 |       const probe = window.__engineV2!;
  372 |       return probe.fatal || probe.frames.some(frame => frame.gpu && (liveClock ? frame.step > 0 && frame.step <= target :
  373 |         frame.step === target));
  374 |     }, { target, liveClock }, { timeout: 20_000 });
  375 |     const finishedAt = new Date().toISOString();
  376 |     const data = await page.evaluate(({ target, liveClock, schutt }) => {
  377 |       const { steps, frames, fatal, timeScale } = window.__engineV2!;
  378 |       const captured = schutt ? [] : steps.slice(0, target);
  379 |       return { steps: captured, fatal, cutTrace: Reflect.get(window, "__limitsCutTrace") as CutTrace | undefined,
  380 |         frames: frames.filter(frame => frame.step <= target).map(({ frame, step, gpu, completedAt, submittedAt, cpuIntervalMs }) =>
  381 |         ({ frame, step, frameMs: gpu?.frameMs ?? null, gpu, completedAt, submittedAt, cpuIntervalMs })),
  382 |         timeScale: liveClock ? timeScale.filter(sample => sample.startAt + 1000 <= (steps[target - 1]?.endedAt ?? 0)) : undefined };
  383 |     }, { target, liveClock, schutt });
  384 |     if (schutt) {
  385 |       const readback = await collectSchuttSteps(page, target);
  386 |       data.steps = readback.steps;
  387 |       if (readback.captureError) {
  388 |         await writeFile(join(folder, `${name}.partial.steps.json.gz`),
  389 |           gzipSync(JSON.stringify({ ...data, captureError: readback.captureError })), { flag: "wx" });
  390 |         await writeFile(join(folder, `${name}.partial.json`), JSON.stringify({
  391 |           fixture: fixture.id, profile, repeat: testInfo.repeatEachIndex + 1,
  392 |           observedSteps: data.steps.length, expectedSteps: target, error: readback.captureError,
  393 |         }, null, 2) + "\n", { flag: "wx" });
  394 |         throw new Error(readback.captureError);
  395 |       }
  396 |     }
  397 |     expect(data.fatal).toBeUndefined();
  398 |     if (!liveClock) await picture(target);
  399 |     const rows = data.steps.map(({ report }) => report as CoreReport);
  400 |     const last = rows.at(-1)!;
  401 |     const fixed = rows[fixture.steps - 1];
  402 |     const liveCheckpoints = liveClock ? [...new Set([fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0,
  403 |       (fixture.edits[0]?.step ?? 1) + 119, fixture.steps, target])].map(step => {
  404 |       const observed = data.frames.filter(frame => frame.gpu).find(frame => frame.step >= step);
  405 |       return { requestedStep: step, gpuFrame: observed?.frame ?? null, observedStep: observed?.step ?? null,
  406 |         exact: observed?.step === step };
  407 |     }) : undefined;
  408 |     const liveF4Extension = liveCityStop && {
  409 |       ...liveCityStop, fixedStep: fixture.steps, capturedHashStep: target,
  410 |       furtherSteps: target - fixture.steps,
  411 |       additionalWallMs: data.steps.at(-1)!.endedAt - data.steps[fixture.steps - 1].endedAt,
  412 |     };
  413 |     const phaseSamples = Object.fromEntries([...new Set(rows.flatMap(row =>
  414 |       Object.keys(row).filter(key => key !== "totalMs" && /Ms$/.test(key))))].sort().map(key => [key, rows.map(row => row[key])]));
  415 |     const phaseMax = Object.fromEntries(Object.entries(phaseSamples).map(([field, values]) =>
  416 |       [field, values.reduce<number>((max, value) => Math.max(max, Number(value)), 0)]));
  417 |     let eventCells = 0, eventMassKg = 0;
  418 |     const balance = rows.map(row => {
  419 |       for (const event of row.implicitLosses ?? []) {
  420 |         eventCells += event.cellCount;
  421 |         eventMassKg += event.massKg;
  422 |       }
  423 |       const implicitCells = row.implicitLostCellsTotal ?? 0;
  424 |       const implicitMassKg = row.implicitLostMassKg ?? 0;
  425 |       const cells = row.initialCells - row.terrainCells - (schutt ? row.looseCells! : 0) - row.bodyCells - row.particleCells
  426 |         - row.directRemovedCellsTotal - row.unspawnedCells - implicitCells;
  427 |       const massKg = row.initialMassKg - row.terrainMassKg - (schutt ? row.looseMassKg! : 0) - row.bodyMassKg - row.particleMassKg
  428 |         - row.directRemovedMassKg - row.unspawnedMassKg - implicitMassKg;
  429 |       return { step: row.step, cells, massKg, eventCells: implicitCells - eventCells, eventMassKg: implicitMassKg - eventMassKg };
  430 |     });
  431 |     const violations = balance.filter(row => row.cells !== 0 || row.eventCells !== 0 ||
  432 |       [row.massKg, row.eventMassKg].some(kg => !Number.isFinite(kg) || Math.abs(kg) > 0.000001));
  433 |     const lossProtocolErrors = rows.filter(row => profile !== "base" && (
  434 |       !Number.isSafeInteger(row.implicitLostCellsTotal) || !Number.isFinite(row.implicitLostMassKg)
  435 |       || !Array.isArray(row.implicitLosses) || row.implicitLosses.some(event =>
  436 |         !(schutt ? event.reason === "belowFloor" : ["returnRemnant", "belowFloor"].includes(event.reason)) || !Number.isSafeInteger(event.bodyId)
  437 |         || !Array.isArray(event.positionM) || event.positionM.length !== 3 || !event.positionM.every(Number.isFinite)
  438 |         || !Number.isSafeInteger(event.materialId) || !Number.isSafeInteger(event.cellCount)
  439 |         || event.cellCount <= 0 || !Number.isFinite(event.massKg) || event.massKg <= 0))).map(row => row.step);
  440 |     const colliderUnitViolations = rows.filter(row => profile !== "base" && (
  441 |       ![row.returnColliderWorkUnits, row.returnColliderOperations, row.returnColliderFullOperations,
  442 |         row.returnWorkUnits].every(value => Number.isSafeInteger(value) && value >= 0)
  443 |       || row.returnColliderFullOperations > row.returnColliderOperations
  444 |       || returnColliderFullUnits * row.returnColliderFullOperations > row.returnColliderWorkUnits
  445 |       || row.returnColliderWorkUnits > row.returnWorkUnits || row.returnWorkUnits > row.workUnits
  446 |     )).map(row => row.step);
  447 |     const unitViolations = rows.filter(row => !Number.isSafeInteger(row.workUnits) || !Number.isSafeInteger(row.workAvailableUnits) ||
  448 |       row.workUnits < 0 || row.workUnits > row.workAvailableUnits || row.workAvailableUnits > 6000)
  449 |       .map(({ step, workUnits, workAvailableUnits }) => ({ step, workUnits, workAvailableUnits }));
  450 |     let timing, timingError;
  451 |     try {
  452 |       // The integration-base binary predates the explicit loss stock.
  453 |       timing = summarizeCityRun(rows.map(row => ({
  454 |         ...row, implicitLostCellsTotal: row.implicitLostCellsTotal ?? 0,
  455 |       })), data.frames.filter(frame => frame.step > 0), target, fixture.city ? 2_946_022 : rows[0].initialCells);
  456 |     } catch (error) {
  457 |       timingError = String(error);
  458 |     }
  459 |     const worst = timing?.worstSimulatedSecond;
  460 |     const worstAverageMs = worst ? worst.totalCoreMs / 60 : null;
  461 |     const theoreticalTimeFactor = worst ? Math.min(1, 1000 / worst.totalCoreMs) : null;
  462 |     const liveTimeScale = data.timeScale?.length ? {
  463 |       samples: data.timeScale.length,
  464 |       minimum: Math.min(...data.timeScale.map(sample => sample.factor)),
  465 |       average: data.timeScale.reduce((total, sample) => total + sample.factor, 0) / data.timeScale.length,
  466 |       minimumStepsPerSecond: Math.min(...data.timeScale.map(sample => sample.steps)),
  467 |       belowSixtySeconds: data.timeScale.filter(sample => sample.steps < 60).length,
```