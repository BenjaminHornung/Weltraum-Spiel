# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> F2 simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:119:3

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
  - generic "Stadtblock" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Stadtblock" [level=1] [ref=e5]
    - button "Kugelexplosion" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X wechselt Modus · Linksklick ändert Gelände
```

# Test source

```ts
  398 |       separation.firstTerrainRelease >= separation.committedAt);
  399 |     const gateMeasures = followupGate && waitHistory ? {
  400 |       g1: longSteps.length === 0,
  401 |       g2: maxResidualMs <= 8,
  402 |       g3: worstAverageMs !== null && worstAverageMs <= 8,
  403 |       b: separation ? separationObservable && separation.firstTerrainRelease! - separation.offeredAt <= 120 : null,
  404 |       c: detachedTelemetryErrors.length === 0 &&
  405 |         Math.max(waitHistory.maxDetachedAge, waitHistory.maxPublishedAge, waitHistory.maxPlanAge, waitHistory.maxBodyImpactAge) <= 300 &&
  406 |         (fixture.id !== "hall-spheres" || (last.detachedWaitingCountsExact === true && (last.detachedWaitingParts ?? Infinity) <= 200)),
  407 |       d: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  408 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  409 |       e: effectSteps?.firstRelease != null ? Boolean(physicsAfterRelease && physicsAfterRelease.physicsMs <= 8) : null,
  410 |     } : undefined;
  411 |     const fraction = (row: CoreReport) => ({
  412 |       fragmentCells: row.fragmentCellsTotal, fragmentParticleCells: row.fragmentParticleCellsTotal,
  413 |       fragmentShare: row.fragmentCellsTotal ? row.fragmentParticleCellsTotal / row.fragmentCellsTotal : null,
  414 |       particleCells: row.particleCells, initialCells: row.initialCells, presentParticleShare: row.particleCells / row.initialCells,
  415 |     });
  416 |     const phaseErrors = [...new Set([...phases, ...Object.keys(phaseSamples)])]
  417 |       .filter(field => !phaseSamples[field] || phaseSamples[field].some(value =>
  418 |       typeof value !== "number" || !Number.isFinite(value) || value < 0));
  419 |     let offered = 0, accepted = 0;
  420 |     const admissionErrors = rows.filter(row => {
  421 |       if (profile === "base") return false;
  422 |       const { editsOffered, editsAccepted, editsWaiting, editsInProgress } = row;
  423 |       if (editsOffered === undefined || editsAccepted === undefined || editsWaiting === undefined || editsInProgress === undefined ||
  424 |         [editsOffered, editsAccepted, editsWaiting, editsInProgress].some(count => !Number.isSafeInteger(count) || count < 0)) return true;
  425 |       offered += editsOffered;
  426 |       accepted += editsAccepted;
  427 |       // Accepted includes the single in-progress edit. Terrain impacts share the offer queue.
  428 |       return offered !== accepted + editsWaiting || editsInProgress > 1;
  429 |     }).map(row => row.step);
  430 |     const editAdmission = profile !== "base" ? {
  431 |       offered, accepted, admissionErrors,
  432 |       external: data.steps.reduce((total, sample) => total + sample.edits.length, 0),
  433 |       firstStepOffered: rows[0].editsOffered,
  434 |       peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
  435 |       endWaiting: last.editsWaiting,
  436 |       endInProgress: last.editsInProgress,
  437 |       oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
  438 |     } : undefined;
  439 |     const summary = {
  440 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  441 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  442 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  443 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  444 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  445 |       fixedReplay: fixed.replay, endReplay: last.replay,
  446 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  447 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  448 |       gateMeasures, waitHistory, physicsAfterRelease,
  449 |       separation: separation || undefined, workKindErrors,
  450 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  451 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  452 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  453 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  454 |       longSteps,
  455 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  456 |       eventCells, eventMassKg,
  457 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  458 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  459 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  460 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  461 |       effectSteps,
  462 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  463 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  464 |     };
  465 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  466 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  467 |     expect(errors).toEqual([]);
  468 |     expect(data.fatal).toBeUndefined();
  469 |     expect(timingError).toBeUndefined();
  470 |     expect(phaseErrors).toEqual([]);
  471 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  472 |     expect(last.replay?.commands).toEqual(fixture.edits);
  473 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  474 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  475 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  476 |     if (fixture.id === "haufen800") {
  477 |       expect(last.replay?.haufenCount).toBe(800);
  478 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  479 |       expect(summary.spawnedHaufenBodies).toBe(800);
  480 |     }
  481 |     if (liveClock) {
  482 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  483 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  484 |         sample.factor === sample.steps / 60)).toBe(true);
  485 |     }
  486 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  487 |     else {
  488 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  489 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  490 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  491 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  492 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  493 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  494 |       if (fixture.id === cutControlId) {
  495 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  496 |       }
  497 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
> 498 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
      |                                                                                  ^ Error: Nacharbeit G2
  499 |       }
  500 |       if (summary.checks.worstAverageLe8 !== null) {
  501 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  502 |       }
  503 |       if (fixture.id === "sphere-burst") {
  504 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  505 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  506 |         });
  507 |       }
  508 |       if (testInfo.repeatEachIndex > 0) {
  509 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  510 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  511 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  512 |         if (!liveF4Extension || last.replay?.endStep === previous.endReplay?.endStep) {
  513 |           expect(last.replay).toEqual(previous.endReplay);
  514 |         }
  515 |       }
  516 |     }
  517 |   });
  518 | }
  519 | 
  520 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  521 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  522 |   await mkdir(out, { recursive: true });
  523 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  524 |   await page.bringToFront();
  525 |   await page.waitForFunction(step => {
  526 |     const probe = window.__engineV2;
  527 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  528 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  529 |   }, cityRestSteps, { timeout: 120_000 });
  530 |   const result = await page.evaluate(step => {
  531 |     const probe = window.__engineV2;
  532 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  533 |     return {
  534 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  535 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  536 |       hardwareConcurrency: navigator.hardwareConcurrency,
  537 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  538 |     };
  539 |   }, cityRestSteps);
  540 |   expect(result.fatal).toBeUndefined();
  541 |   expectRx7900Xtx(result.adapter);
  542 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  543 |   expect(result.core?.reason).not.toBe("address");
  544 |   expect(result.gpuFrames).toBeGreaterThan(0);
  545 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  546 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  547 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  548 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  549 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  550 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  551 |   }, null, 2) + "\n", { flag: "wx" });
  552 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  553 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  554 |     threads: result.core?.threads, simd: result.core?.simd });
  555 | });
  556 | 
  557 | const hallChecks = profile === "halle-ui" ? [
  558 |   { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  559 |   { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
  560 | ] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  561 |   { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
  562 |     marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
  563 |     edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  564 |   ...(profile === "halle-sequenzen" ? [
  565 |     { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
  566 |       marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  567 |   ] : []),
  568 | ] : [];
  569 | for (const scene of hallChecks) {
  570 |   test(`Halle · ${scene.name}`, async ({ page, browser }) => {
  571 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  572 |     const folder = join(out, scene.id);
  573 |     const begin = new Date().toISOString();
  574 |     const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
  575 |       { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
  576 |     const marks = plan?.marks ?? scene.marks;
  577 |     if (plan) expect(plan.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
  578 |     await mkdir(folder, { recursive: false });
  579 |     await page.addInitScript(({ edits, marks, target }) => {
  580 |       const membership: unknown[] = [];
  581 |       Reflect.set(window, "__hallMembership", membership);
  582 |       const captures: { requested: number; step: number; frame: number; particlePixels: number; png: string }[] = [];
  583 |       Reflect.set(window, "__hallFrames", captures);
  584 |       if (marks.length) {
  585 |         let nextMark = 0;
  586 |         const raf = window.requestAnimationFrame.bind(window);
  587 |         window.requestAnimationFrame = callback => raf(time => {
  588 |           const previous = window.__engineV2?.frames.at(-1)?.frame;
  589 |           callback(time);
  590 |           const latest = window.__engineV2?.frames.at(-1);
  591 |           if (!latest || latest.frame === previous || nextMark === marks.length || latest.step < marks[nextMark]) return;
  592 |           const layers = document.querySelectorAll<HTMLCanvasElement>(".sprengplatz canvas");
  593 |           if (layers.length !== 2) throw new Error("Expected product WebGPU and particle canvases");
  594 |           const gpu = layers[0], particles = layers[1];
  595 |           const composed = new OffscreenCanvas(gpu.width, gpu.height);
  596 |           const ctx = composed.getContext("2d")!;
  597 |           ctx.drawImage(gpu, 0, 0);
  598 |           let particlePixels = 0;
```