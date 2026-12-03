# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-roof-cuts simd-6t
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

```
Error: Schutt release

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
  624 |         waitHistory.maxBodyImpactAge, ...rows.map(row => row.oldestPacketWaitSteps ?? Infinity)),
  625 |       picturesRequired: schuttPictures,
  626 |       material: {
  627 |         vergleich: stockSummary(rows[(fixture.id === "F4" ? 901 : fixture.steps) - 1]),
  628 |         ruhe: stockSummary(last),
  629 |       },
  630 |     } : undefined;
  631 |     const capturedPictures = schuttPictures ? await page.evaluate(() => {
  632 |       const captures = Reflect.get(window, "__schuttPictures") as { name: string; step: number; frame: number; png?: string; error?: string }[];
  633 |       return captures.map(picture => {
  634 |         const frame = window.__engineV2!.frames.find(frame => frame.frame === picture.frame);
  635 |         return { ...picture, completedAt: frame?.completedAt, gpu: frame?.gpu };
  636 |       });
  637 |     }) : [];
  638 |     const schuttImages: (Omit<typeof capturedPictures[number], "png"> & { file?: string })[] = [];
  639 |     for (const { png, ...picture } of capturedPictures) {
  640 |       const file = png && `${name}-${picture.name}-step-${picture.step}.png`;
  641 |       if (file && png) await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
  642 |       schuttImages.push({ ...picture, file });
  643 |     }
  644 |     const atMost = (value: number | null, limit: number) => value !== null && value <= limit;
  645 |     const schuttGates = schuttEvidence && {
  646 |       a: violations.length === 0 && lossProtocolErrors.length === 0 && schuttEvidence.materialErrors.length === 0,
  647 |       quiet: schuttEvidence.quiet.quiet && schuttEvidence.endQuiet,
  648 |       stepContract: schuttEvidence.stepErrors.length === 0 && unitViolations.length === 0 &&
  649 |         colliderUnitViolations.length === 0 && workKindErrors.length === 0,
  650 |       overall: atMost(schuttEvidence.timing.totalMaxMs, 16.7),
  651 |       ownP999: atMost(schuttEvidence.timing.ownP999Ms, 8),
  652 |       ownMax: atMost(schuttEvidence.timing.ownMaxMs, 12),
  653 |       worstSecond: atMost(schuttEvidence.timing.worstSecondMeanMs, 8),
  654 |       frames: atMost(schuttEvidence.timing.frameP95Ms, 16.7),
  655 |       release: separation ? separationObservable && separation.firstTerrainRelease! - separation.committedAt! <= 120 : null,
  656 |       wait: detachedTelemetryErrors.length === 0 && schuttEvidence.maxWaitSteps <= 300,
  657 |       movement: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  658 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  659 |       pictures: schuttPictures ? (last.looseCells ?? 0) > 0 && ["vorher", "mitten", "ruhe"].every(name => schuttImages.some(
  660 |         picture => picture.name === name && picture.file && picture.gpu && picture.completedAt !== undefined)) : null,
  661 |     };
  662 |     const summary = {
  663 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  664 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  665 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  666 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  667 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  668 |       fixedReplay: fixed.replay, endReplay: last.replay,
  669 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  670 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  671 |       schutt: schuttEvidence && { ...schuttEvidence, gates: schuttGates, images: schuttImages },
  672 |       gateMeasures, waitHistory, physicsAfterRelease,
  673 |       separation: separation || undefined, workKindErrors,
  674 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  675 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  676 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  677 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  678 |       longSteps,
  679 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  680 |       eventCells, eventMassKg,
  681 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  682 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  683 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  684 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  685 |       effectSteps,
  686 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  687 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  688 |     };
  689 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  690 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  691 |     expect(errors).toEqual([]);
  692 |     expect(data.fatal).toBeUndefined();
  693 |     expect(timingError).toBeUndefined();
  694 |     expect(phaseErrors).toEqual([]);
  695 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  696 |     expect(last.replay?.commands).toEqual(fixture.edits);
  697 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  698 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  699 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  700 |     if (fixture.id === "haufen800") {
  701 |       expect(last.replay?.haufenCount).toBe(800);
  702 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  703 |       expect(summary.spawnedHaufenBodies).toBe(800);
  704 |     }
  705 |     if (liveClock) {
  706 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  707 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  708 |         sample.factor === sample.steps / 60)).toBe(true);
  709 |     }
  710 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  711 |     else {
  712 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  713 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  714 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  715 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  716 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  717 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  718 |       if (fixture.id === cutControlId) {
  719 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  720 |       }
  721 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
  722 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
  723 |       }
> 724 |       if (schuttGates) for (const [gate, pass] of Object.entries(schuttGates)) {
      |                                                                ^ Error: Schutt wait
  725 |         if (pass !== null) expect.soft(pass, `Schutt ${gate}`).toBe(true);
  726 |       }
  727 |       if (summary.checks.worstAverageLe8 !== null) {
  728 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  729 |       }
  730 |       if (fixture.id === "sphere-burst") {
  731 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  732 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  733 |         });
  734 |       }
  735 |       if (testInfo.repeatEachIndex > 0) {
  736 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8").catch(error => {
  737 |           if (!priorSchuttDirs.length || error.code !== "ENOENT") throw error;
  738 |           return priorSchuttRun(fixture.id, `${lane}-1`).then(text => {
  739 |             if (text === null) throw error;
  740 |             return text;
  741 |           });
  742 |         }));
  743 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  744 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  745 |         if ((!liveF4Extension && !schutt) || last.replay?.endStep === previous.endReplay?.endStep) {
  746 |           expect(last.replay).toEqual(previous.endReplay);
  747 |         }
  748 |       }
  749 |     }
  750 |   });
  751 | }
  752 | 
  753 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  754 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  755 |   await mkdir(out, { recursive: true });
  756 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  757 |   await page.bringToFront();
  758 |   await page.waitForFunction(step => {
  759 |     const probe = window.__engineV2;
  760 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  761 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  762 |   }, cityRestSteps, { timeout: 120_000 });
  763 |   const result = await page.evaluate(step => {
  764 |     const probe = window.__engineV2;
  765 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  766 |     return {
  767 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  768 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  769 |       hardwareConcurrency: navigator.hardwareConcurrency,
  770 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  771 |     };
  772 |   }, cityRestSteps);
  773 |   expect(result.fatal).toBeUndefined();
  774 |   expectRx7900Xtx(result.adapter);
  775 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  776 |   expect(result.core?.reason).not.toBe("address");
  777 |   expect(result.gpuFrames).toBeGreaterThan(0);
  778 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  779 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  780 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  781 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  782 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  783 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  784 |   }, null, 2) + "\n", { flag: "wx" });
  785 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  786 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  787 |     threads: result.core?.threads, simd: result.core?.simd });
  788 | });
  789 | 
  790 | const hallChecks = profile === "halle-ui" ? [
  791 |   { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  792 |   { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
  793 | ] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  794 |   { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
  795 |     marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
  796 |     edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  797 |   ...(profile === "halle-sequenzen" ? [
  798 |     { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
  799 |       marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  800 |   ] : []),
  801 | ] : [];
  802 | for (const scene of hallChecks) {
  803 |   test(`Halle · ${scene.name}`, async ({ page, browser }) => {
  804 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  805 |     const folder = join(out, scene.id);
  806 |     const begin = new Date().toISOString();
  807 |     const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
  808 |       { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
  809 |     const marks = plan?.marks ?? scene.marks;
  810 |     if (plan) expect(plan.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
  811 |     await mkdir(folder, { recursive: false });
  812 |     await page.addInitScript(({ edits, marks, target }) => {
  813 |       const membership: unknown[] = [];
  814 |       Reflect.set(window, "__hallMembership", membership);
  815 |       const captures: { requested: number; step: number; frame: number; particlePixels: number; png: string }[] = [];
  816 |       Reflect.set(window, "__hallFrames", captures);
  817 |       if (marks.length) {
  818 |         let nextMark = 0;
  819 |         const raf = window.requestAnimationFrame.bind(window);
  820 |         window.requestAnimationFrame = callback => raf(time => {
  821 |           const previous = window.__engineV2?.frames.at(-1)?.frame;
  822 |           callback(time);
  823 |           const latest = window.__engineV2?.frames.at(-1);
  824 |           if (!latest || latest.frame === previous || nextMark === marks.length || latest.step < marks[nextMark]) return;
```