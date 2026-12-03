# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> F5 simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:153:3

# Error details

```
Error: Schutt ownP999

expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

```
Error: Schutt ownMax

expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

```
Error: Schutt frames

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
  579 |       picturesRequired: schuttPictures,
  580 |       material: {
  581 |         vergleich: stockSummary(rows[(fixture.id === "F4" ? 901 : fixture.steps) - 1]),
  582 |         ruhe: stockSummary(last),
  583 |       },
  584 |     } : undefined;
  585 |     const capturedPictures = schuttPictures ? await page.evaluate(() => {
  586 |       const captures = Reflect.get(window, "__schuttPictures") as { name: string; step: number; frame: number; png?: string; error?: string }[];
  587 |       return captures.map(picture => {
  588 |         const frame = window.__engineV2!.frames.find(frame => frame.frame === picture.frame);
  589 |         return { ...picture, completedAt: frame?.completedAt, gpu: frame?.gpu };
  590 |       });
  591 |     }) : [];
  592 |     const schuttImages: (Omit<typeof capturedPictures[number], "png"> & { file?: string })[] = [];
  593 |     for (const { png, ...picture } of capturedPictures) {
  594 |       const file = png && `${name}-${picture.name}-step-${picture.step}.png`;
  595 |       if (file && png) await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
  596 |       schuttImages.push({ ...picture, file });
  597 |     }
  598 |     const atMost = (value: number | null, limit: number) => value !== null && value <= limit;
  599 |     const schuttGates = schuttEvidence && {
  600 |       a: violations.length === 0 && lossProtocolErrors.length === 0 && schuttEvidence.materialErrors.length === 0,
  601 |       quiet: schuttEvidence.quiet.quiet && schuttEvidence.endQuiet,
  602 |       stepContract: schuttEvidence.stepErrors.length === 0 && unitViolations.length === 0 &&
  603 |         colliderUnitViolations.length === 0 && workKindErrors.length === 0,
  604 |       overall: atMost(schuttEvidence.timing.totalMaxMs, 16.7),
  605 |       ownP999: atMost(schuttEvidence.timing.ownP999Ms, 8),
  606 |       ownMax: atMost(schuttEvidence.timing.ownMaxMs, 12),
  607 |       worstSecond: atMost(schuttEvidence.timing.worstSecondMeanMs, 8),
  608 |       frames: atMost(schuttEvidence.timing.frameP95Ms, 16.7),
  609 |       release: separation ? separationObservable && separation.firstTerrainRelease! - separation.committedAt! <= 120 : null,
  610 |       wait: detachedTelemetryErrors.length === 0 && schuttEvidence.maxWaitSteps <= 300,
  611 |       movement: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  612 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  613 |       pictures: schuttPictures ? (last.looseCells ?? 0) > 0 && ["vorher", "mitten", "ruhe"].every(name => schuttImages.some(
  614 |         picture => picture.name === name && picture.file && picture.gpu && picture.completedAt !== undefined)) : null,
  615 |     };
  616 |     const summary = {
  617 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  618 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  619 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  620 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  621 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  622 |       fixedReplay: fixed.replay, endReplay: last.replay,
  623 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  624 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  625 |       schutt: schuttEvidence && { ...schuttEvidence, gates: schuttGates, images: schuttImages },
  626 |       gateMeasures, waitHistory, physicsAfterRelease,
  627 |       separation: separation || undefined, workKindErrors,
  628 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  629 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  630 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  631 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  632 |       longSteps,
  633 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  634 |       eventCells, eventMassKg,
  635 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  636 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  637 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  638 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  639 |       effectSteps,
  640 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  641 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  642 |     };
  643 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  644 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  645 |     expect(errors).toEqual([]);
  646 |     expect(data.fatal).toBeUndefined();
  647 |     expect(timingError).toBeUndefined();
  648 |     expect(phaseErrors).toEqual([]);
  649 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  650 |     expect(last.replay?.commands).toEqual(fixture.edits);
  651 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  652 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  653 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  654 |     if (fixture.id === "haufen800") {
  655 |       expect(last.replay?.haufenCount).toBe(800);
  656 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  657 |       expect(summary.spawnedHaufenBodies).toBe(800);
  658 |     }
  659 |     if (liveClock) {
  660 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  661 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  662 |         sample.factor === sample.steps / 60)).toBe(true);
  663 |     }
  664 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  665 |     else {
  666 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  667 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  668 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  669 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  670 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  671 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  672 |       if (fixture.id === cutControlId) {
  673 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  674 |       }
  675 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
  676 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
  677 |       }
  678 |       if (schuttGates) for (const [gate, pass] of Object.entries(schuttGates)) {
> 679 |         if (pass !== null) expect.soft(pass, `Schutt ${gate}`).toBe(true);
      |                                                                ^ Error: Schutt frames
  680 |       }
  681 |       if (summary.checks.worstAverageLe8 !== null) {
  682 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  683 |       }
  684 |       if (fixture.id === "sphere-burst") {
  685 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  686 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  687 |         });
  688 |       }
  689 |       if (testInfo.repeatEachIndex > 0) {
  690 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  691 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  692 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  693 |         if ((!liveF4Extension && !schutt) || last.replay?.endStep === previous.endReplay?.endStep) {
  694 |           expect(last.replay).toEqual(previous.endReplay);
  695 |         }
  696 |       }
  697 |     }
  698 |   });
  699 | }
  700 | 
  701 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  702 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  703 |   await mkdir(out, { recursive: true });
  704 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  705 |   await page.bringToFront();
  706 |   await page.waitForFunction(step => {
  707 |     const probe = window.__engineV2;
  708 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  709 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  710 |   }, cityRestSteps, { timeout: 120_000 });
  711 |   const result = await page.evaluate(step => {
  712 |     const probe = window.__engineV2;
  713 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  714 |     return {
  715 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  716 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  717 |       hardwareConcurrency: navigator.hardwareConcurrency,
  718 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  719 |     };
  720 |   }, cityRestSteps);
  721 |   expect(result.fatal).toBeUndefined();
  722 |   expectRx7900Xtx(result.adapter);
  723 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  724 |   expect(result.core?.reason).not.toBe("address");
  725 |   expect(result.gpuFrames).toBeGreaterThan(0);
  726 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  727 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  728 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  729 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  730 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  731 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  732 |   }, null, 2) + "\n", { flag: "wx" });
  733 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  734 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  735 |     threads: result.core?.threads, simd: result.core?.simd });
  736 | });
  737 | 
  738 | const hallChecks = profile === "halle-ui" ? [
  739 |   { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  740 |   { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
  741 | ] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  742 |   { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
  743 |     marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
  744 |     edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  745 |   ...(profile === "halle-sequenzen" ? [
  746 |     { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
  747 |       marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  748 |   ] : []),
  749 | ] : [];
  750 | for (const scene of hallChecks) {
  751 |   test(`Halle · ${scene.name}`, async ({ page, browser }) => {
  752 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  753 |     const folder = join(out, scene.id);
  754 |     const begin = new Date().toISOString();
  755 |     const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
  756 |       { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
  757 |     const marks = plan?.marks ?? scene.marks;
  758 |     if (plan) expect(plan.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
  759 |     await mkdir(folder, { recursive: false });
  760 |     await page.addInitScript(({ edits, marks, target }) => {
  761 |       const membership: unknown[] = [];
  762 |       Reflect.set(window, "__hallMembership", membership);
  763 |       const captures: { requested: number; step: number; frame: number; particlePixels: number; png: string }[] = [];
  764 |       Reflect.set(window, "__hallFrames", captures);
  765 |       if (marks.length) {
  766 |         let nextMark = 0;
  767 |         const raf = window.requestAnimationFrame.bind(window);
  768 |         window.requestAnimationFrame = callback => raf(time => {
  769 |           const previous = window.__engineV2?.frames.at(-1)?.frame;
  770 |           callback(time);
  771 |           const latest = window.__engineV2?.frames.at(-1);
  772 |           if (!latest || latest.frame === previous || nextMark === marks.length || latest.step < marks[nextMark]) return;
  773 |           const layers = document.querySelectorAll<HTMLCanvasElement>(".sprengplatz canvas");
  774 |           if (layers.length !== 2) throw new Error("Expected product WebGPU and particle canvases");
  775 |           const gpu = layers[0], particles = layers[1];
  776 |           const composed = new OffscreenCanvas(gpu.width, gpu.height);
  777 |           const ctx = composed.getContext("2d")!;
  778 |           ctx.drawImage(gpu, 0, 0);
  779 |           let particlePixels = 0;
```