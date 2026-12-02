# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-roof simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:113:3

# Error details

```
Error: Nacharbeit G1

expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

```
Error: Nacharbeit G2

expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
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
  349 |     const separationObservable = Boolean(separation && separation.initiallyOccupied && separation.committedAt !== null &&
  350 |       separation.committedAt >= separation.offeredAt && separation.firstTerrainRelease !== null &&
  351 |       separation.firstTerrainRelease >= separation.committedAt);
  352 |     const gateMeasures = followupGate && waitHistory ? {
  353 |       g1: longSteps.length === 0,
  354 |       g2: maxResidualMs <= 8,
  355 |       g3: worstAverageMs !== null && worstAverageMs <= 8,
  356 |       b: separation ? separationObservable && separation.firstTerrainRelease! - separation.offeredAt <= 120 : null,
  357 |       c: detachedTelemetryErrors.length === 0 &&
  358 |         Math.max(waitHistory.maxDetachedAge, waitHistory.maxPublishedAge, waitHistory.maxPlanAge, waitHistory.maxBodyImpactAge) <= 300 &&
  359 |         (fixture.id !== "hall-spheres" || (last.detachedWaitingCountsExact === true && (last.detachedWaitingParts ?? Infinity) <= 200)),
  360 |       d: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  361 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  362 |       e: effectSteps?.firstRelease != null ? Boolean(physicsAfterRelease && physicsAfterRelease.physicsMs <= 8) : null,
  363 |     } : undefined;
  364 |     const fraction = (row: CoreReport) => ({
  365 |       fragmentCells: row.fragmentCellsTotal, fragmentParticleCells: row.fragmentParticleCellsTotal,
  366 |       fragmentShare: row.fragmentCellsTotal ? row.fragmentParticleCellsTotal / row.fragmentCellsTotal : null,
  367 |       particleCells: row.particleCells, initialCells: row.initialCells, presentParticleShare: row.particleCells / row.initialCells,
  368 |     });
  369 |     const phaseErrors = [...new Set([...phases, ...Object.keys(phaseSamples)])]
  370 |       .filter(field => !phaseSamples[field] || phaseSamples[field].some(value =>
  371 |       typeof value !== "number" || !Number.isFinite(value) || value < 0));
  372 |     let offered = 0, accepted = 0;
  373 |     const admissionErrors = rows.filter(row => {
  374 |       if (profile === "base") return false;
  375 |       const { editsOffered, editsAccepted, editsWaiting, editsInProgress } = row;
  376 |       if (editsOffered === undefined || editsAccepted === undefined || editsWaiting === undefined || editsInProgress === undefined ||
  377 |         [editsOffered, editsAccepted, editsWaiting, editsInProgress].some(count => !Number.isSafeInteger(count) || count < 0)) return true;
  378 |       offered += editsOffered;
  379 |       accepted += editsAccepted;
  380 |       // Accepted includes the single in-progress edit. Terrain impacts share the offer queue.
  381 |       return offered !== accepted + editsWaiting || editsInProgress > 1;
  382 |     }).map(row => row.step);
  383 |     const editAdmission = profile !== "base" ? {
  384 |       offered, accepted, admissionErrors,
  385 |       external: data.steps.reduce((total, sample) => total + sample.edits.length, 0),
  386 |       firstStepOffered: rows[0].editsOffered,
  387 |       peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
  388 |       endWaiting: last.editsWaiting,
  389 |       endInProgress: last.editsInProgress,
  390 |       oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
  391 |     } : undefined;
  392 |     const summary = {
  393 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  394 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  395 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  396 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  397 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  398 |       fixedReplay: fixed.replay, endReplay: last.replay,
  399 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  400 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, gateMeasures, waitHistory, physicsAfterRelease,
  401 |       separation: separation || undefined, workKindErrors,
  402 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  403 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  404 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  405 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  406 |       longSteps,
  407 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  408 |       eventCells, eventMassKg,
  409 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  410 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  411 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  412 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  413 |       effectSteps,
  414 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  415 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  416 |     };
  417 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  418 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  419 |     expect(errors).toEqual([]);
  420 |     expect(data.fatal).toBeUndefined();
  421 |     expect(timingError).toBeUndefined();
  422 |     expect(phaseErrors).toEqual([]);
  423 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  424 |     expect(last.replay?.commands).toEqual(fixture.edits);
  425 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  426 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  427 |     if (fixture.id === "haufen800") {
  428 |       expect(last.replay?.haufenCount).toBe(800);
  429 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  430 |       expect(summary.spawnedHaufenBodies).toBe(800);
  431 |     }
  432 |     if (liveClock) {
  433 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  434 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  435 |         sample.factor === sample.steps / 60)).toBe(true);
  436 |     }
  437 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  438 |     else {
  439 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  440 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  441 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  442 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  443 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  444 |       expect.soft(detachedTelemetryErrors, "C Bestand und Alter abgetrennter Geländezellen").toEqual([]);
  445 |       if (fixture.id === cutControlId) {
  446 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  447 |       }
  448 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
> 449 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
      |                                                                                  ^ Error: Nacharbeit G2
  450 |       }
  451 |       if (summary.checks.worstAverageLe8 !== null) {
  452 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  453 |       }
  454 |       if (fixture.id === "sphere-burst") {
  455 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  456 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  457 |         });
  458 |       }
  459 |       if (testInfo.repeatEachIndex > 0) {
  460 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  461 |         expect(last.replay).toEqual(previous.endReplay);
  462 |       }
  463 |     }
  464 |   });
  465 | }
  466 | 
```