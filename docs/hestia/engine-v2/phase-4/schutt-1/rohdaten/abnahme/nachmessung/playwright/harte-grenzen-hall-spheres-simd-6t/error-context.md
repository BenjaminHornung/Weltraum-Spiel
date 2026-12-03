# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-spheres simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:161:3

# Error details

```
Error: Schutt quiet

expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

```
Error: Schutt overall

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
Error: Schutt worstSecond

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

```
Error: Schutt wait

expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

```
Error: Schutt pictures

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
  616 |       picturesRequired: schuttPictures,
  617 |       material: {
  618 |         vergleich: stockSummary(rows[(fixture.id === "F4" ? 901 : fixture.steps) - 1]),
  619 |         ruhe: stockSummary(last),
  620 |       },
  621 |     } : undefined;
  622 |     const capturedPictures = schuttPictures ? await page.evaluate(() => {
  623 |       const captures = Reflect.get(window, "__schuttPictures") as { name: string; step: number; frame: number; png?: string; error?: string }[];
  624 |       return captures.map(picture => {
  625 |         const frame = window.__engineV2!.frames.find(frame => frame.frame === picture.frame);
  626 |         return { ...picture, completedAt: frame?.completedAt, gpu: frame?.gpu };
  627 |       });
  628 |     }) : [];
  629 |     const schuttImages: (Omit<typeof capturedPictures[number], "png"> & { file?: string })[] = [];
  630 |     for (const { png, ...picture } of capturedPictures) {
  631 |       const file = png && `${name}-${picture.name}-step-${picture.step}.png`;
  632 |       if (file && png) await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
  633 |       schuttImages.push({ ...picture, file });
  634 |     }
  635 |     const atMost = (value: number | null, limit: number) => value !== null && value <= limit;
  636 |     const schuttGates = schuttEvidence && {
  637 |       a: violations.length === 0 && lossProtocolErrors.length === 0 && schuttEvidence.materialErrors.length === 0,
  638 |       quiet: schuttEvidence.quiet.quiet && schuttEvidence.endQuiet,
  639 |       stepContract: schuttEvidence.stepErrors.length === 0 && unitViolations.length === 0 &&
  640 |         colliderUnitViolations.length === 0 && workKindErrors.length === 0,
  641 |       overall: atMost(schuttEvidence.timing.totalMaxMs, 16.7),
  642 |       ownP999: atMost(schuttEvidence.timing.ownP999Ms, 8),
  643 |       ownMax: atMost(schuttEvidence.timing.ownMaxMs, 12),
  644 |       worstSecond: atMost(schuttEvidence.timing.worstSecondMeanMs, 8),
  645 |       frames: atMost(schuttEvidence.timing.frameP95Ms, 16.7),
  646 |       release: separation ? separationObservable && separation.firstTerrainRelease! - separation.committedAt! <= 120 : null,
  647 |       wait: detachedTelemetryErrors.length === 0 && schuttEvidence.maxWaitSteps <= 300,
  648 |       movement: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  649 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  650 |       pictures: schuttPictures ? (last.looseCells ?? 0) > 0 && ["vorher", "mitten", "ruhe"].every(name => schuttImages.some(
  651 |         picture => picture.name === name && picture.file && picture.gpu && picture.completedAt !== undefined)) : null,
  652 |     };
  653 |     const summary = {
  654 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  655 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  656 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  657 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  658 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  659 |       fixedReplay: fixed.replay, endReplay: last.replay,
  660 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  661 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  662 |       schutt: schuttEvidence && { ...schuttEvidence, gates: schuttGates, images: schuttImages },
  663 |       gateMeasures, waitHistory, physicsAfterRelease,
  664 |       separation: separation || undefined, workKindErrors,
  665 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  666 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  667 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  668 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  669 |       longSteps,
  670 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  671 |       eventCells, eventMassKg,
  672 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  673 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  674 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  675 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  676 |       effectSteps,
  677 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  678 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  679 |     };
  680 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  681 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  682 |     expect(errors).toEqual([]);
  683 |     expect(data.fatal).toBeUndefined();
  684 |     expect(timingError).toBeUndefined();
  685 |     expect(phaseErrors).toEqual([]);
  686 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  687 |     expect(last.replay?.commands).toEqual(fixture.edits);
  688 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  689 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  690 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  691 |     if (fixture.id === "haufen800") {
  692 |       expect(last.replay?.haufenCount).toBe(800);
  693 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  694 |       expect(summary.spawnedHaufenBodies).toBe(800);
  695 |     }
  696 |     if (liveClock) {
  697 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  698 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  699 |         sample.factor === sample.steps / 60)).toBe(true);
  700 |     }
  701 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  702 |     else {
  703 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  704 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  705 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  706 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  707 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  708 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  709 |       if (fixture.id === cutControlId) {
  710 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  711 |       }
  712 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
  713 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
  714 |       }
  715 |       if (schuttGates) for (const [gate, pass] of Object.entries(schuttGates)) {
> 716 |         if (pass !== null) expect.soft(pass, `Schutt ${gate}`).toBe(true);
      |                                                                ^ Error: Schutt pictures
  717 |       }
  718 |       if (summary.checks.worstAverageLe8 !== null) {
  719 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  720 |       }
  721 |       if (fixture.id === "sphere-burst") {
  722 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  723 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  724 |         });
  725 |       }
  726 |       if (testInfo.repeatEachIndex > 0) {
  727 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8").catch(error => {
  728 |           if (!priorSchuttOut || error.code !== "ENOENT") throw error;
  729 |           return readFile(join(priorSchuttOut, fixture.id, `${lane}-1.json`), "utf8");
  730 |         }));
  731 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  732 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  733 |         if ((!liveF4Extension && !schutt) || last.replay?.endStep === previous.endReplay?.endStep) {
  734 |           expect(last.replay).toEqual(previous.endReplay);
  735 |         }
  736 |       }
  737 |     }
  738 |   });
  739 | }
  740 | 
  741 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  742 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  743 |   await mkdir(out, { recursive: true });
  744 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  745 |   await page.bringToFront();
  746 |   await page.waitForFunction(step => {
  747 |     const probe = window.__engineV2;
  748 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  749 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  750 |   }, cityRestSteps, { timeout: 120_000 });
  751 |   const result = await page.evaluate(step => {
  752 |     const probe = window.__engineV2;
  753 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  754 |     return {
  755 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  756 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  757 |       hardwareConcurrency: navigator.hardwareConcurrency,
  758 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  759 |     };
  760 |   }, cityRestSteps);
  761 |   expect(result.fatal).toBeUndefined();
  762 |   expectRx7900Xtx(result.adapter);
  763 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  764 |   expect(result.core?.reason).not.toBe("address");
  765 |   expect(result.gpuFrames).toBeGreaterThan(0);
  766 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  767 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  768 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  769 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  770 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  771 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  772 |   }, null, 2) + "\n", { flag: "wx" });
  773 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  774 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  775 |     threads: result.core?.threads, simd: result.core?.simd });
  776 | });
  777 | 
  778 | const hallChecks = profile === "halle-ui" ? [
  779 |   { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  780 |   { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
  781 | ] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  782 |   { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
  783 |     marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
  784 |     edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  785 |   ...(profile === "halle-sequenzen" ? [
  786 |     { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
  787 |       marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  788 |   ] : []),
  789 | ] : [];
  790 | for (const scene of hallChecks) {
  791 |   test(`Halle · ${scene.name}`, async ({ page, browser }) => {
  792 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  793 |     const folder = join(out, scene.id);
  794 |     const begin = new Date().toISOString();
  795 |     const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
  796 |       { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
  797 |     const marks = plan?.marks ?? scene.marks;
  798 |     if (plan) expect(plan.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
  799 |     await mkdir(folder, { recursive: false });
  800 |     await page.addInitScript(({ edits, marks, target }) => {
  801 |       const membership: unknown[] = [];
  802 |       Reflect.set(window, "__hallMembership", membership);
  803 |       const captures: { requested: number; step: number; frame: number; particlePixels: number; png: string }[] = [];
  804 |       Reflect.set(window, "__hallFrames", captures);
  805 |       if (marks.length) {
  806 |         let nextMark = 0;
  807 |         const raf = window.requestAnimationFrame.bind(window);
  808 |         window.requestAnimationFrame = callback => raf(time => {
  809 |           const previous = window.__engineV2?.frames.at(-1)?.frame;
  810 |           callback(time);
  811 |           const latest = window.__engineV2?.frames.at(-1);
  812 |           if (!latest || latest.frame === previous || nextMark === marks.length || latest.step < marks[nextMark]) return;
  813 |           const layers = document.querySelectorAll<HTMLCanvasElement>(".sprengplatz canvas");
  814 |           if (layers.length !== 2) throw new Error("Expected product WebGPU and particle canvases");
  815 |           const gpu = layers[0], particles = layers[1];
  816 |           const composed = new OffscreenCanvas(gpu.width, gpu.height);
```