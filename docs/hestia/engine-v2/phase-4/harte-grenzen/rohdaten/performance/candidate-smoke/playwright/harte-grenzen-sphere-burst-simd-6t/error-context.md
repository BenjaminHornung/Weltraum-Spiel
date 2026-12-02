# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> sphere-burst simd-6t
- Location: tests\engine-v2\harte-grenzen.spec.ts:80:3

# Error details

```
Error: A1 alle 20 Eingaben ohne Verlust

expect(received).toMatchObject(expected)

- Expected  - 2
+ Received  + 2

  Object {
-   "accepted": 20,
+   "accepted": 65,
    "endInProgress": 0,
    "endWaiting": 0,
    "firstStepOffered": 20,
-   "offered": 20,
+   "offered": 65,
  }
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
  171 |       for (const event of row.implicitLosses ?? []) {
  172 |         eventCells += event.cellCount;
  173 |         eventMassKg += event.massKg;
  174 |       }
  175 |       const implicitCells = row.implicitLostCellsTotal ?? 0;
  176 |       const implicitMassKg = row.implicitLostMassKg ?? 0;
  177 |       const cells = row.initialCells - row.terrainCells - row.bodyCells - row.particleCells
  178 |         - row.directRemovedCellsTotal - row.unspawnedCells - implicitCells;
  179 |       const massKg = row.initialMassKg - row.terrainMassKg - row.bodyMassKg - row.particleMassKg
  180 |         - row.directRemovedMassKg - row.unspawnedMassKg - implicitMassKg;
  181 |       return { step: row.step, cells, massKg, eventCells: implicitCells - eventCells, eventMassKg: implicitMassKg - eventMassKg };
  182 |     });
  183 |     const violations = balance.filter(row => row.cells !== 0 || row.eventCells !== 0 ||
  184 |       [row.massKg, row.eventMassKg].some(kg => !Number.isFinite(kg) || Math.abs(kg) > 0.000001));
  185 |     const lossProtocolErrors = rows.filter(row => profile === "candidate" && (
  186 |       !Number.isSafeInteger(row.implicitLostCellsTotal) || !Number.isFinite(row.implicitLostMassKg)
  187 |       || !Array.isArray(row.implicitLosses) || row.implicitLosses.some(event =>
  188 |         !["returnRemnant", "belowFloor"].includes(event.reason) || !Number.isSafeInteger(event.bodyId)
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
  208 |     const fraction = (row: CoreReport) => ({
  209 |       fragmentCells: row.fragmentCellsTotal, fragmentParticleCells: row.fragmentParticleCellsTotal,
  210 |       fragmentShare: row.fragmentCellsTotal ? row.fragmentParticleCellsTotal / row.fragmentCellsTotal : null,
  211 |       particleCells: row.particleCells, initialCells: row.initialCells, presentParticleShare: row.particleCells / row.initialCells,
  212 |     });
  213 |     const phaseErrors = [...new Set([...phases, ...Object.keys(phaseSamples)])]
  214 |       .filter(field => !phaseSamples[field] || phaseSamples[field].some(value =>
  215 |       typeof value !== "number" || !Number.isFinite(value) || value < 0));
  216 |     const editAdmission = rows[0].editsOffered !== undefined ? {
  217 |       offered: rows.reduce((total, row) => total + (row.editsOffered ?? 0), 0),
  218 |       accepted: rows.reduce((total, row) => total + (row.editsAccepted ?? 0), 0),
  219 |       firstStepOffered: rows[0].editsOffered,
  220 |       peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
  221 |       endWaiting: last.editsWaiting,
  222 |       endInProgress: last.editsInProgress,
  223 |       oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
  224 |     } : undefined;
  225 |     const summary = {
  226 |       profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
  227 |       chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
  228 |       mode: "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
  229 |       pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256,
  230 |       fixedReplay: fixed.replay, endReplay: last.replay,
  231 |       timing, timingError, phaseErrors, phaseMax, worstAverageMs,
  232 |       checks: { worstAverageLe8: simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
  233 |         ? worstAverageMs !== null && worstAverageMs <= 8 : null,
  234 |         cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
  235 |         workBudget: unitViolations.length === 0 },
  236 |       longSteps: rows.filter(row => row.totalMs > 16.7).map(row => ({
  237 |         step: row.step, totalMs: row.totalMs, phases: Object.fromEntries(Object.keys(phaseSamples).map(key => [key, row[key]])),
  238 |       })),
  239 |       workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, violations, lossProtocolErrors,
  240 |       eventCells, eventMassKg,
  241 |       peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
  242 |       peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
  243 |       spawnedHaufenBodies: last.spawnedHaufenBodies,
  244 |       firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
  245 |       particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
  246 |     };
  247 |     await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
  248 |     await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
  249 |     expect(errors).toEqual([]);
  250 |     expect(data.fatal).toBeUndefined();
  251 |     expect(timingError).toBeUndefined();
  252 |     expect(phaseErrors).toEqual([]);
  253 |     expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
  254 |     expect(last.replay?.commands).toEqual(fixture.edits);
  255 |     expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
  256 |     expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
  257 |     if (fixture.id === "haufen800") {
  258 |       expect(last.replay?.haufenCount).toBe(800);
  259 |       expect(last.replay?.workLimits.activeLimit).toBe(800);
  260 |       expect(summary.spawnedHaufenBodies).toBe(800);
  261 |     }
  262 |     if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
  263 |     else {
  264 |       expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
  265 |       expect.soft(summary.checks.workBudget, "G3 Arbeitsgrenze je Schritt").toBe(true);
  266 |       expect.soft(summary.checks.cellAndMassBalance, "G4 Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
  267 |       if (summary.checks.worstAverageLe8 !== null) {
  268 |         expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
  269 |       }
  270 |       if (fixture.id === "sphere-burst") {
> 271 |         expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
      |                                                                        ^ Error: A1 alle 20 Eingaben ohne Verlust
  272 |           offered: 20, firstStepOffered: 20, accepted: 20, endWaiting: 0, endInProgress: 0,
  273 |         });
  274 |       }
  275 |       if (testInfo.repeatEachIndex > 0) {
  276 |         const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
  277 |         expect(last.replay).toEqual(previous.endReplay);
  278 |       }
  279 |     }
  280 |   });
  281 | }
  282 | 
```