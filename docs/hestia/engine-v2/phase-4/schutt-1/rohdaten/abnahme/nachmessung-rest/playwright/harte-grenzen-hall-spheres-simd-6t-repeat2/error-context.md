# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-spheres simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:176:3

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
  624 |       picturesRequired: schuttPictures,
  625 |       material: {
  626 |         vergleich: stockSummary(rows[(fixture.id === "F4" ? 901 : fixture.steps) - 1]),
  627 |         ruhe: stockSummary(last),
  628 |       },
  629 |     } : undefined;
  630 |     const capturedPictures = schuttPictures ? await page.evaluate(() => {
  631 |       const captures = Reflect.get(window, "__schuttPictures") as { name: string; step: number; frame: number; png?: string; error?: string }[];
  632 |       return captures.map(picture => {
  633 |         const frame = window.__engineV2!.frames.find(frame => frame.frame === picture.frame);
  634 |         return { ...picture, completedAt: frame?.completedAt, gpu: frame?.gpu };
  635 |       });
  636 |     }) : [];
  637 |     const schuttImages: (Omit<typeof capturedPictures[number], "png"> & { file?: string })[] = [];
  638 |     for (const { png, ...picture } of capturedPictures) {
  639 |       const file = png && `${name}-${picture.name}-step-${picture.step}.png`;
  640 |       if (file && png) await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
  641 |       schuttImages.push({ ...picture, file });
  642 |     }
  643 |     const atMost = (value: number | null, limit: number) => value !== null && value <= limit;
  644 |     const schuttGates = schuttEvidence && {
  645 |       a: violations.length === 0 && lossProtocolErrors.length === 0 && schuttEvidence.materialErrors.length === 0,
  646 |       quiet: schuttEvidence.quiet.quiet && schuttEvidence.endQuiet,
  647 |       stepContract: schuttEvidence.stepErrors.length === 0 && unitViolations.length === 0 &&
  648 |         colliderUnitViolations.length === 0 && workKindErrors.length === 0,
  649 |       overall: atMost(schuttEvidence.timing.totalMaxMs, 16.7),
  650 |       ownP999: atMost(schuttEvidence.timing.ownP999Ms, 8),
  651 |       ownMax: atMost(schuttEvidence.timing.ownMaxMs, 12),
  652 |       worstSecond: atMost(schuttEvidence.timing.worstSecondMeanMs, 8),
  653 |       frames: atMost(schuttEvidence.timing.frameP95Ms, 16.7),
  654 |       release: separation ? separationObservable && separation.firstTerrainRelease! - separation.committedAt! <= 120 : null,
  655 |       wait: detachedTelemetryErrors.length === 0 && schuttEvidence.maxWaitSteps <= 300,
  656 |       movement: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  657 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  658 |       pictures: schuttPictures ? (last.looseCells ?? 0) > 0 && ["vorher", "mitten", "ruhe"].every(name => schuttImages.some(
  659 |         picture => picture.name === name && picture.file && picture.gpu && picture.completedAt !== undefined)) : null,
  660 |     };
  661 |     const summary = {
  662 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  663 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  664 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  665 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  666 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  667 |       fixedReplay: fixed.replay, endReplay: last.replay,
  668 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  669 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  670 |       schutt: schuttEvidence && { ...schuttEvidence, gates: schuttGates, images: schuttImages },
  671 |       gateMeasures, waitHistory, physicsAfterRelease,
  672 |       separation: separation || undefined, workKindErrors,
  673 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  674 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  675 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  676 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  677 |       longSteps,
  678 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  679 |       eventCells, eventMassKg,
  680 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  681 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  682 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  683 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  684 |       effectSteps,
  685 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  686 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  687 |     };
  688 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  689 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  690 |     expect(errors).toEqual([]);
  691 |     expect(data.fatal).toBeUndefined();
  692 |     expect(timingError).toBeUndefined();
  693 |     expect(phaseErrors).toEqual([]);
  694 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  695 |     expect(last.replay?.commands).toEqual(fixture.edits);
  696 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  697 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  698 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  699 |     if (fixture.id === "haufen800") {
  700 |       expect(last.replay?.haufenCount).toBe(800);
  701 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  702 |       expect(summary.spawnedHaufenBodies).toBe(800);
  703 |     }
  704 |     if (liveClock) {
  705 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  706 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  707 |         sample.factor === sample.steps / 60)).toBe(true);
  708 |     }
  709 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  710 |     else {
  711 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  712 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  713 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  714 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  715 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  716 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  717 |       if (fixture.id === cutControlId) {
  718 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  719 |       }
  720 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
  721 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
  722 |       }
  723 |       if (schuttGates) for (const [gate, pass] of Object.entries(schuttGates)) {
> 724 |         if (pass !== null) expect.soft(pass, `Schutt ${gate}`).toBe(true);
      |                                                                ^ Error: Schutt wait
  725 |       }
  726 |       if (summary.checks.worstAverageLe8 !== null) {
  727 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  728 |       }
  729 |       if (fixture.id === "sphere-burst") {
  730 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  731 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  732 |         });
  733 |       }
  734 |       if (testInfo.repeatEachIndex > 0) {
  735 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8").catch(error => {
  736 |           if (!priorSchuttDirs.length || error.code !== "ENOENT") throw error;
  737 |           return priorSchuttRun(fixture.id, `${lane}-1`).then(text => {
  738 |             if (text === null) throw error;
  739 |             return text;
  740 |           });
  741 |         }));
  742 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  743 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  744 |         if ((!liveF4Extension && !schutt) || last.replay?.endStep === previous.endReplay?.endStep) {
  745 |           expect(last.replay).toEqual(previous.endReplay);
  746 |         }
  747 |       }
  748 |     }
  749 |   });
  750 | }
  751 | 
  752 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  753 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  754 |   await mkdir(out, { recursive: true });
  755 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  756 |   await page.bringToFront();
  757 |   await page.waitForFunction(step => {
  758 |     const probe = window.__engineV2;
  759 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  760 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  761 |   }, cityRestSteps, { timeout: 120_000 });
  762 |   const result = await page.evaluate(step => {
  763 |     const probe = window.__engineV2;
  764 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  765 |     return {
  766 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  767 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  768 |       hardwareConcurrency: navigator.hardwareConcurrency,
  769 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  770 |     };
  771 |   }, cityRestSteps);
  772 |   expect(result.fatal).toBeUndefined();
  773 |   expectRx7900Xtx(result.adapter);
  774 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  775 |   expect(result.core?.reason).not.toBe("address");
  776 |   expect(result.gpuFrames).toBeGreaterThan(0);
  777 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  778 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  779 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  780 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  781 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  782 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  783 |   }, null, 2) + "\n", { flag: "wx" });
  784 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  785 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  786 |     threads: result.core?.threads, simd: result.core?.simd });
  787 | });
  788 | 
  789 | const hallChecks = profile === "halle-ui" ? [
  790 |   { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  791 |   { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
  792 | ] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  793 |   { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
  794 |     marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
  795 |     edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  796 |   ...(profile === "halle-sequenzen" ? [
  797 |     { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
  798 |       marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  799 |   ] : []),
  800 | ] : [];
  801 | for (const scene of hallChecks) {
  802 |   test(`Halle · ${scene.name}`, async ({ page, browser }) => {
  803 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  804 |     const folder = join(out, scene.id);
  805 |     const begin = new Date().toISOString();
  806 |     const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
  807 |       { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
  808 |     const marks = plan?.marks ?? scene.marks;
  809 |     if (plan) expect(plan.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
  810 |     await mkdir(folder, { recursive: false });
  811 |     await page.addInitScript(({ edits, marks, target }) => {
  812 |       const membership: unknown[] = [];
  813 |       Reflect.set(window, "__hallMembership", membership);
  814 |       const captures: { requested: number; step: number; frame: number; particlePixels: number; png: string }[] = [];
  815 |       Reflect.set(window, "__hallFrames", captures);
  816 |       if (marks.length) {
  817 |         let nextMark = 0;
  818 |         const raf = window.requestAnimationFrame.bind(window);
  819 |         window.requestAnimationFrame = callback => raf(time => {
  820 |           const previous = window.__engineV2?.frames.at(-1)?.frame;
  821 |           callback(time);
  822 |           const latest = window.__engineV2?.frames.at(-1);
  823 |           if (!latest || latest.frame === previous || nextMark === marks.length || latest.step < marks[nextMark]) return;
  824 |           const layers = document.querySelectorAll<HTMLCanvasElement>(".sprengplatz canvas");
```