# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> hall-spheres simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:80:3

# Error details

```
Error: G2 schlechteste Sekunde höchstens 8 ms je Schritt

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
  189 |         || !Array.isArray(event.positionM) || event.positionM.length !== 3 || !event.positionM.every(Number.isFinite)
  190 |         || !Number.isSafeInteger(event.materialId) || !Number.isSafeInteger(event.cellCount)
  191 |         || event.cellCount <= 0 || !Number.isFinite(event.massKg) || event.massKg <= 0))).map(row => row.step);
  192 |     const unitViolations = rows.filter(row => !Number.isSafeInteger(row.workUnits) || !Number.isSafeInteger(row.workAvailableUnits) ||
  193 |       row.workUnits < 0 || row.workUnits > row.workAvailableUnits || row.workAvailableUnits > 6000)
  194 |       .map(({ step, workUnits, workAvailableUnits }) => ({ step, workUnits, workAvailableUnits }));
  195 |     let timing, timingError;
  196 |     try {
  197 |       // The integration-base binary predates the explicit loss stock.
  198 |       timing = summarizeCityRun(rows.map(row => ({
  199 |         ...row, implicitLostCellsTotal: row.implicitLostCellsTotal ?? 0,
  200 |       })), data.frames.filter(frame => frame.step > 0), target, fixture.city ? 2_946_022 : rows[0].initialCells);
  201 |     } catch (error) {
  202 |       timingError = String(error);
  203 |     }
  204 |     const worst = timing?.worstSimulatedSecond;
  205 |     const worstAverageMs = worst ? worst.totalCoreMs / 60 : null;
  206 |     const inputStep = fixture.edits[0]?.step ?? 0;
  207 |     const firstMovement = rows.find(row => row.step >= inputStep && row.movingBodies > 0)?.step ?? null;
  208 |     const effectSteps = inputStep ? {
  209 |       input: inputStep,
  210 |       firstRemoval: rows.find(row => row.step >= inputStep && row.removedCells > 0)?.step ?? null,
  211 |       firstRelease: rows.find(row => row.step >= inputStep && row.releasedBodies > 0)?.step ?? null,
  212 |       firstBurstDrain: fixture.id === "sphere-burst" ? rows.find(row => row.step >= inputStep &&
  213 |         row.editsWaiting === 0 && row.editsInProgress === 0)?.step ?? null : null,
  214 |     } : undefined;
  215 |     const fraction = (row: CoreReport) => ({
  216 |       fragmentCells: row.fragmentCellsTotal, fragmentParticleCells: row.fragmentParticleCellsTotal,
  217 |       fragmentShare: row.fragmentCellsTotal ? row.fragmentParticleCellsTotal / row.fragmentCellsTotal : null,
  218 |       particleCells: row.particleCells, initialCells: row.initialCells, presentParticleShare: row.particleCells / row.initialCells,
  219 |     });
  220 |     const phaseErrors = [...new Set([...phases, ...Object.keys(phaseSamples)])]
  221 |       .filter(field => !phaseSamples[field] || phaseSamples[field].some(value =>
  222 |       typeof value !== "number" || !Number.isFinite(value) || value < 0));
  223 |     let offered = 0, accepted = 0;
  224 |     const admissionErrors = rows.filter(row => {
  225 |       if (profile === "base") return false;
  226 |       const { editsOffered, editsAccepted, editsWaiting, editsInProgress } = row;
  227 |       if (editsOffered === undefined || editsAccepted === undefined || editsWaiting === undefined || editsInProgress === undefined ||
  228 |         [editsOffered, editsAccepted, editsWaiting, editsInProgress].some(count => !Number.isSafeInteger(count) || count < 0)) return true;
  229 |       offered += editsOffered;
  230 |       accepted += editsAccepted;
  231 |       // Accepted includes the single in-progress edit. Terrain impacts share the offer queue.
  232 |       return offered !== accepted + editsWaiting || editsInProgress > 1;
  233 |     }).map(row => row.step);
  234 |     const editAdmission = profile === "candidate" ? {
  235 |       offered, accepted, admissionErrors,
  236 |       external: data.steps.reduce((total, sample) => total + sample.edits.length, 0),
  237 |       firstStepOffered: rows[0].editsOffered,
  238 |       peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
  239 |       endWaiting: last.editsWaiting,
  240 |       endInProgress: last.editsInProgress,
  241 |       oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
  242 |     } : undefined;
  243 |     const summary = {
  244 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  245 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  246 |       mode: "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  247 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256,
  248 |       fixedReplay: fixed.replay, endReplay: last.replay,
  249 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  250 |       checks: { worstAverageLe8: simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  251 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  252 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  253 |         workBudget: unitViolations.length === 0 },
  254 |       longSteps: rows.filter(row => row.totalMs > 16.7).map(row => ({
  255 |         step: row.step, totalMs: row.totalMs, phases: Object.fromEntries(Object.keys(phaseSamples).map(key => [key, row[key]])),
  256 |       })),
  257 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, violations, lossProtocolErrors,
  258 |       eventCells, eventMassKg,
  259 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  260 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  261 |       peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
  262 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  263 |       effectSteps,
  264 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  265 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  266 |     };
  267 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  268 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  269 |     expect(errors).toEqual([]);
  270 |     expect(data.fatal).toBeUndefined();
  271 |     expect(timingError).toBeUndefined();
  272 |     expect(phaseErrors).toEqual([]);
  273 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  274 |     expect(last.replay?.commands).toEqual(fixture.edits);
  275 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  276 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  277 |     if (fixture.id === "haufen800") {
  278 |       expect(last.replay?.haufenCount).toBe(800);
  279 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  280 |       expect(summary.spawnedHaufenBodies).toBe(800);
  281 |     }
  282 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  283 |     else {
  284 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  285 |       expect.soft(summary.checks.workBudget, "G3 Arbeitsgrenze je Schritt").toBe(true);
  286 |       expect.soft(summary.checks.cellAndMassBalance, "G4 Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  287 |       expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
  288 |       if (summary.checks.worstAverageLe8 !== null) {
> 289 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
      |                                                                                                          ^ Error: G2 schlechteste Sekunde höchstens 8 ms je Schritt
  290 |       }
  291 |       if (fixture.id === "sphere-burst") {
  292 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
  293 |           external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
  294 |         });
  295 |       }
  296 |       if (testInfo.repeatEachIndex > 0) {
  297 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  298 |         expect(last.replay).toEqual(previous.endReplay);
  299 |       }
  300 |     }
  301 |   });
  302 | }
  303 | 
```