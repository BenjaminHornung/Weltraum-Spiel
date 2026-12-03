# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> F2 simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:153:3

# Error details

```
Error: Schutt overall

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
  579 |     const schuttEvidence = schutt && schuttStop && waitHistory ? {
  580 |       latestComparableStep: fixture.id === "F4" ? 901 : fixture.steps,
  581 |       quiet: schuttStop,
  582 |       readback: { stepChunk: 120, checkpointsDuringRun: diagnostics },
  583 |       endQuiet: isSchuttQuiet(last),
  584 |       timing: timingSummary(rows, data.frames.filter(frame => frame.step > 0)),
  585 |       materialErrors: rows.flatMap(row => {
  586 |         const errors = auditMaterials(row, rows[0].materialBalance);
  587 |         return errors.length ? [{ step: row.step, errors }] : [];
  588 |       }),
  589 |       stepErrors: rows.flatMap(row => {
  590 |         const errors = auditSchuttStep(row);
  591 |         return errors.length ? [{ step: row.step, errors }] : [];
  592 |       }),
  593 |       progress: rows.filter((row, i) => row.step === fixture.steps || row.step % 600 === 0 || i === rows.length - 1)
  594 |         .map(row => ({
  595 |           step: row.step, looseCells: row.looseCells, particleCells: row.particleCells,
  596 |           flightPackets: row.flightPackets, looseActiveCells: row.looseActiveCells,
  597 |           depositedCellsTotal: row.depositedCellsTotal, oldestPacketWaitSteps: row.oldestPacketWaitSteps,
  598 |           looseWorkUnits: row.looseWorkUnits, activeBodies: row.activeBodies, releaseQueueLength: row.releaseQueueLength,
  599 |         })),
  600 |       maxWaitSteps: Math.max(waitHistory.maxDetachedAge, waitHistory.maxPublishedAge, waitHistory.maxPlanAge,
  601 |         waitHistory.maxBodyImpactAge, ...rows.map(row => row.oldestPacketWaitSteps ?? Infinity)),
  602 |       picturesRequired: schuttPictures,
  603 |       material: {
  604 |         vergleich: stockSummary(rows[(fixture.id === "F4" ? 901 : fixture.steps) - 1]),
  605 |         ruhe: stockSummary(last),
  606 |       },
  607 |     } : undefined;
  608 |     const capturedPictures = schuttPictures ? await page.evaluate(() => {
  609 |       const captures = Reflect.get(window, "__schuttPictures") as { name: string; step: number; frame: number; png?: string; error?: string }[];
  610 |       return captures.map(picture => {
  611 |         const frame = window.__engineV2!.frames.find(frame => frame.frame === picture.frame);
  612 |         return { ...picture, completedAt: frame?.completedAt, gpu: frame?.gpu };
  613 |       });
  614 |     }) : [];
  615 |     const schuttImages: (Omit<typeof capturedPictures[number], "png"> & { file?: string })[] = [];
  616 |     for (const { png, ...picture } of capturedPictures) {
  617 |       const file = png && `${name}-${picture.name}-step-${picture.step}.png`;
  618 |       if (file && png) await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
  619 |       schuttImages.push({ ...picture, file });
  620 |     }
  621 |     const atMost = (value: number | null, limit: number) => value !== null && value <= limit;
  622 |     const schuttGates = schuttEvidence && {
  623 |       a: violations.length === 0 && lossProtocolErrors.length === 0 && schuttEvidence.materialErrors.length === 0,
  624 |       quiet: schuttEvidence.quiet.quiet && schuttEvidence.endQuiet,
  625 |       stepContract: schuttEvidence.stepErrors.length === 0 && unitViolations.length === 0 &&
  626 |         colliderUnitViolations.length === 0 && workKindErrors.length === 0,
  627 |       overall: atMost(schuttEvidence.timing.totalMaxMs, 16.7),
  628 |       ownP999: atMost(schuttEvidence.timing.ownP999Ms, 8),
  629 |       ownMax: atMost(schuttEvidence.timing.ownMaxMs, 12),
  630 |       worstSecond: atMost(schuttEvidence.timing.worstSecondMeanMs, 8),
  631 |       frames: atMost(schuttEvidence.timing.frameP95Ms, 16.7),
  632 |       release: separation ? separationObservable && separation.firstTerrainRelease! - separation.committedAt! <= 120 : null,
  633 |       wait: detachedTelemetryErrors.length === 0 && schuttEvidence.maxWaitSteps <= 300,
  634 |       movement: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
  635 |         firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
  636 |       pictures: schuttPictures ? (last.looseCells ?? 0) > 0 && ["vorher", "mitten", "ruhe"].every(name => schuttImages.some(
  637 |         picture => picture.name === name && picture.file && picture.gpu && picture.completedAt !== undefined)) : null,
  638 |     };
  639 |     const summary = {
  640 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  641 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  642 |       mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
  643 |         "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  644 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
  645 |       fixedReplay: fixed.replay, endReplay: last.replay,
  646 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  647 |       maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
  648 |       schutt: schuttEvidence && { ...schuttEvidence, gates: schuttGates, images: schuttImages },
  649 |       gateMeasures, waitHistory, physicsAfterRelease,
  650 |       separation: separation || undefined, workKindErrors,
  651 |       checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  652 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  653 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  654 |         workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
  655 |       longSteps,
  656 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
  657 |       eventCells, eventMassKg,
  658 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  659 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  660 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  661 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  662 |       effectSteps,
  663 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  664 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  665 |     };
  666 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  667 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  668 |     expect(errors).toEqual([]);
  669 |     expect(data.fatal).toBeUndefined();
  670 |     expect(timingError).toBeUndefined();
  671 |     expect(phaseErrors).toEqual([]);
  672 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  673 |     expect(last.replay?.commands).toEqual(fixture.edits);
  674 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  675 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  676 |     expect(fixed.replay?.endStep).toBe(fixture.steps);
  677 |     if (fixture.id === "haufen800") {
  678 |       expect(last.replay?.haufenCount).toBe(800);
> 679 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
      |                                                                ^ Error: Schutt frames
  680 |       expect(summary.spawnedHaufenBodies).toBe(800);
  681 |     }
  682 |     if (liveClock) {
  683 |       expect(liveTimeScale?.samples).toBeGreaterThan(0);
  684 |       expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
  685 |         sample.factor === sample.steps / 60)).toBe(true);
  686 |     }
  687 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  688 |     else {
  689 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  690 |       expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
  691 |       expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  692 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  693 |       expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
  694 |       expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
  695 |       if (fixture.id === cutControlId) {
  696 |         expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
  697 |       }
  698 |       if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
  699 |         if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
  700 |       }
  701 |       if (schuttGates) for (const [gate, pass] of Object.entries(schuttGates)) {
  702 |         if (pass !== null) expect.soft(pass, `Schutt ${gate}`).toBe(true);
  703 |       }
  704 |       if (summary.checks.worstAverageLe8 !== null) {
  705 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  706 |       }
  707 |       if (fixture.id === "sphere-burst") {
  708 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  709 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  710 |         });
  711 |       }
  712 |       if (testInfo.repeatEachIndex > 0) {
  713 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  714 |         expect(fixed.replay).toEqual(previous.fixedReplay);
  715 |         // A live capture can arrive at a different later step even when the fixed state agrees.
  716 |         if ((!liveF4Extension && !schutt) || last.replay?.endStep === previous.endReplay?.endStep) {
  717 |           expect(last.replay).toEqual(previous.endReplay);
  718 |         }
  719 |       }
  720 |     }
  721 |   });
  722 | }
  723 | 
  724 | if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  725 |   if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  726 |   await mkdir(out, { recursive: true });
  727 |   await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  728 |   await page.bringToFront();
  729 |   await page.waitForFunction(step => {
  730 |     const probe = window.__engineV2;
  731 |     return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
  732 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  733 |   }, cityRestSteps, { timeout: 120_000 });
  734 |   const result = await page.evaluate(step => {
  735 |     const probe = window.__engineV2;
  736 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  737 |     return {
  738 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  739 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  740 |       hardwareConcurrency: navigator.hardwareConcurrency,
  741 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  742 |     };
  743 |   }, cityRestSteps);
  744 |   expect(result.fatal).toBeUndefined();
  745 |   expectRx7900Xtx(result.adapter);
  746 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  747 |   expect(result.core?.reason).not.toBe("address");
  748 |   expect(result.gpuFrames).toBeGreaterThan(0);
  749 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  750 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  751 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  752 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  753 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  754 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  755 |   }, null, 2) + "\n", { flag: "wx" });
  756 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  757 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  758 |     threads: result.core?.threads, simd: result.core?.simd });
  759 | });
  760 | 
  761 | const hallChecks = profile === "halle-ui" ? [
  762 |   { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  763 |   { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
  764 | ] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  765 |   { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
  766 |     marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
  767 |     edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  768 |   ...(profile === "halle-sequenzen" ? [
  769 |     { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
  770 |       marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  771 |   ] : []),
  772 | ] : [];
  773 | for (const scene of hallChecks) {
  774 |   test(`Halle · ${scene.name}`, async ({ page, browser }) => {
  775 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  776 |     const folder = join(out, scene.id);
  777 |     const begin = new Date().toISOString();
  778 |     const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
  779 |       { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
```