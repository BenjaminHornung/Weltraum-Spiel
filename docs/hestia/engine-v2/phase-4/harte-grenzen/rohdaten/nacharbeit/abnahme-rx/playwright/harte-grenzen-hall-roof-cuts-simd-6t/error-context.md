# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-roof-cuts simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:118:3

# Error details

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
  397 |       separation.firstTerrainRelease >= separation.committedAt);
  398 |     const gateMeasures = followupGate && waitHistory ? {
  399 |       g1: longSteps.length === 0,
  400 |       g2: maxResidualMs <= 8,
  401 |       g3: worstAverageMs !== null && worstAverageMs <= 8,
  402 |       b: separation ? separationObservable && separation.firstTerrainRelease! - separation.offeredAt <= 120 : null,
  403 |       c: detachedTelemetryErrors.length === 0 &&
  404 |         Math.max(waitHistory.maxDetachedAge, waitHistory.maxPublishedAge, waitHistory.maxPlanAge, waitHistory.maxBodyImpactAge) <= 300 &&
  405 |         (fixture.id !== "hall-spheres" || (last.detachedWaitingCountsExact === true && (last.detachedWaitingParts ?? Infinity) <= 200)),
  406 |       d: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  407 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  408 |       e: effectSteps?.firstRelease != null ? Boolean(physicsAfterRelease && physicsAfterRelease.physicsMs <= 8) : null,
  409 |     } : undefined;
  410 |     const fraction = (row: CoreReport) => ({
  411 |       fragmentCells: row.fragmentCellsTotal, fragmentParticleCells: row.fragmentParticleCellsTotal,
  412 |       fragmentShare: row.fragmentCellsTotal ? row.fragmentParticleCellsTotal / row.fragmentCellsTotal : null,
  413 |       particleCells: row.particleCells, initialCells: row.initialCells, presentParticleShare: row.particleCells / row.initialCells,
  414 |     });
  415 |     const phaseErrors = [...new Set([...phases, ...Object.keys(phaseSamples)])]
  416 |       .filter(field => !phaseSamples[field] || phaseSamples[field].some(value =>
  417 |       typeof value !== "number" || !Number.isFinite(value) || value < 0));
  418 |     let offered = 0, accepted = 0;
  419 |     const admissionErrors = rows.filter(row => {
  420 |       if (profile === "base") return false;
  421 |       const { editsOffered, editsAccepted, editsWaiting, editsInProgress } = row;
  422 |       if (editsOffered === undefined || editsAccepted === undefined || editsWaiting === undefined || editsInProgress === undefined ||
  423 |         [editsOffered, editsAccepted, editsWaiting, editsInProgress].some(count => !Number.isSafeInteger(count) || count < 0)) return true;
  424 |       offered += editsOffered;
  425 |       accepted += editsAccepted;
  426 |       // Accepted includes the single in-progress edit. Terrain impacts share the offer queue.
  427 |       return offered !== accepted + editsWaiting || editsInProgress > 1;
  428 |     }).map(row => row.step);
  429 |     const editAdmission = profile !== "base" ? {
  430 |       offered, accepted, admissionErrors,
  431 |       external: data.steps.reduce((total, sample) => total + sample.edits.length, 0),
  432 |       firstStepOffered: rows[0].editsOffered,
  433 |       peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
  434 |       endWaiting: last.editsWaiting,
  435 |       endInProgress: last.editsInProgress,
  436 |       oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
  437 |     } : undefined;
  438 |     const summary = {
  439 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  440 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  441 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  442 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  443 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  444 |       fixedReplay: fixed.replay, endReplay: last.replay,
  445 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  446 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  447 |       gateMeasures, waitHistory, physicsAfterRelease,
  448 |       separation: separation || undefined, workKindErrors,
  449 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  450 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  451 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  452 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  453 |       longSteps,
  454 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  455 |       eventCells, eventMassKg,
  456 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  457 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  458 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  459 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  460 |       effectSteps,
  461 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  462 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  463 |     };
  464 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  465 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  466 |     expect(errors).toEqual([]);
  467 |     expect(data.fatal).toBeUndefined();
  468 |     expect(timingError).toBeUndefined();
  469 |     expect(phaseErrors).toEqual([]);
  470 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  471 |     expect(last.replay?.commands).toEqual(fixture.edits);
  472 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  473 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  474 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  475 |     if (fixture.id === "haufen800") {
  476 |       expect(last.replay?.haufenCount).toBe(800);
  477 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  478 |       expect(summary.spawnedHaufenBodies).toBe(800);
  479 |     }
  480 |     if (liveClock) {
  481 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  482 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  483 |         sample.factor === sample.steps / 60)).toBe(true);
  484 |     }
  485 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  486 |     else {
  487 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  488 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  489 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  490 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  491 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  492 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  493 |       if (fixture.id === cutControlId) {
  494 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  495 |       }
  496 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
> 497 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
      |                                                                                  ^ Error: Nacharbeit G2
  498 |       }
  499 |       if (summary.checks.worstAverageLe8 !== null) {
  500 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  501 |       }
  502 |       if (fixture.id === "sphere-burst") {
  503 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  504 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  505 |         });
  506 |       }
  507 |       if (testInfo.repeatEachIndex > 0) {
  508 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  509 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  510 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  511 |         if (!liveF4Extension || last.replay?.endStep === previous.endReplay?.endStep) {
  512 |           expect(last.replay).toEqual(previous.endReplay);
  513 |         }
  514 |       }
  515 |     }
  516 |   });
  517 | }
  518 | 
  519 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  520 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  521 |   await mkdir(out, { recursive: true });
  522 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  523 |   await page.bringToFront();
  524 |   await page.waitForFunction(step => {
  525 |     const probe = window.__engineV2;
  526 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  527 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  528 |   }, cityRestSteps, { timeout: 120_000 });
  529 |   const result = await page.evaluate(step => {
  530 |     const probe = window.__engineV2;
  531 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  532 |     return {
  533 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  534 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  535 |       hardwareConcurrency: navigator.hardwareConcurrency,
  536 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  537 |     };
  538 |   }, cityRestSteps);
  539 |   expect(result.fatal).toBeUndefined();
  540 |   expectRx7900Xtx(result.adapter);
  541 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  542 |   expect(result.core?.reason).not.toBe("address");
  543 |   expect(result.gpuFrames).toBeGreaterThan(0);
  544 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  545 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  546 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  547 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  548 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  549 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  550 |   }, null, 2) + "\n", { flag: "wx" });
  551 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  552 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  553 |     threads: result.core?.threads, simd: result.core?.simd });
  554 | });
  555 | 
```