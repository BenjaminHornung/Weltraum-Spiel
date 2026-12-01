# Paket 2.3c · Arbeitsvertrag Kern ↔ Worker/Tests

Stand: 2026-11-30 · Erweitert [2.3b/SCHNITTSTELLE.md](../2.3b/SCHNITTSTELLE.md) für Paket 2.3c (Fortschrittsprotokoll im ExecPlan). Was hier nicht geändert ist, gilt weiter. Der Kern-Agent trägt neue Namen und Felder mit Datum ein.

## Schreibgrenzen

| Wer | Schreibt nur in |
|---|---|
| Kern | `engine/hestia-core/` (inkl. `materials.json`, Bauwerksdefinitionen), `docs/hestia/engine-v2/phase-2/2.3c/kern/`, Bauartefakte in `apps/weltraum-browser/public/engine-v2/` |
| Worker/Tests | `apps/weltraum-browser/src/engine-v2/simulation.worker.ts`, `protocol.ts`, in `index.ts` nur Gelände-, Bauwerks- und Kamerastartwahl, `apps/weltraum-browser/tests/engine-v2/`, `playwright.engine-v2.config.ts`, `docs/hestia/engine-v2/phase-2/2.3c/browser/` |
| Nicht in diesem Auftrag | `renderer.ts`, `shaders.ts`, `voxelLighting.ts`, `lightBounds.ts`, `particles.ts`, `gpuLoad.ts`, `camera.ts`, die Zeichenschleife in `index.ts`, `src/main.ts`. Wird dort eine Änderung nötig: anhalten und melden. |

Paket- und Lockdateien, Vite- und TS-Konfiguration und der alte Schnittpfad bleiben unverändert.

## Exporte und Berichtsfelder · 30.11.2026

- `new World(seed, 4)` lädt das Haus. Der Browser nutzt `?engineV2=einsturz&bauwerk=haus`. Die IDs 0 bis 3 bleiben gültig.
- `new World(seed, 5)` lädt dieselbe Platte wie bei der Halle auf 0,5 m hohen Stützen. Vorgesehene Browserroute ist `?engineV2=einsturz&bauwerk=platte`. Der Worker kann die Kameraposition der Halle übernehmen.
- Bei Gelände 5 entfernt `world.submit_structure_blast()` die vier Stützen mit insgesamt 144 Zellen. Die Platte behält 100.352 Zellen. Der Messfall erwartet etwa 0,5 m Absenkung, jeweils null für `impactBodyFragments`, `impactBodyCells` und `impactTerrainCells` sowie eine exakte Bilanz.
- `world.submit_structure_blast()` entfernt beim Haus eine Erdgeschosswand. Der gleichwertige Aufruf `world.submit_house_side_blast()` und der alternative Aufruf `world.submit_house_wall_hole()` erwarten keine Argumente. Die beiden hausbezogenen Aufrufe wirken nur in Gelände 4. Der nächste Simulationsschritt verarbeitet die Eingabe.
- `world.state_hash(): string` berechnet bei Bedarf einen hexadezimalen 64-Bit-Hash über Gelände, Körpergeometrie und Körperposen. Vergleiche den Wert am gleichen Simulationsschritt im gleichen Build. Der Aufruf gehört außerhalb der Schrittzeitmessung.
- `world.configure_work(6, 8, 150)` verwendet denselben Aufruf wie bisher. Der erste Wert stellt das deterministische Arbeitsbudget ein. Der zweite Wert ist fest 8. Schrittzeiten im Bericht dienen dem Worker als Messwerte.
- `StepReport.workUnits` meldet geleistete Arbeitseinheiten im Schritt. `workBudgetUnits` meldet das konfigurierte Budget. `workAvailableUnits` meldet die nach Physikreserve verfügbaren Einheiten. Ab 80 wachen Körpern im vorherigen Schritt reserviert der Kern die Hälfte des Budgets für laufende Kontakte. Die Haufenkalibrierung behält ihr konfiguriertes Budget.
- 30.11.2026, Vorberechnung. `releasePrepareMs` misst die vorgezogene Collider-Erzeugung. `releasePreparedBlocks` zählt die in diesem Schritt tatsächlich übernommenen vorbereiteten Blockformen. `releasePredictedPhysicsUnits` meldet die letzte Lastschätzung für einen Kandidaten. `releaseDeferredSteps` ist 1, wenn die Lastschätzung eine Freigabe in diesem Schritt zurückgestellt hat, sonst 0.
- `StepReport.stabilityMs` misst die Laufzeit der Standprüfung. `returnTransfers[].removedCells`, `removedMassKg` sowie die gleichnamigen Summen in `returnStats` erfassen Zellen ohne Platz bei der Rückführung. Diese Zellen sind in `directRemovedCellsTotal` und `directRemovedMassKg` enthalten.
- `StepReport.maxTerrainPenetrationM` meldet die größte Eindringtiefe in Metern über alle Physik-Teilschritte eines Bauwerksschritts. Der Wert berücksichtigt aktive Körper-Gelände-Kontakte und prüft belegte Körperecken zusätzlich gegen den Fundamentboden. Für Halle, Turm, Haus und Platte gilt höchstens 0,25 m. `StepReport.physicsSubsteps` meldet die Anzahl der Physik-Teilschritte. Der äußere Takt bleibt bei 60 Hz.
- `StepReport.fragmentCellsTotal` und `fragmentParticleCellsTotal` zählen kumulativ freigegebene Bruchstückzellen und deren Teilmenge mit direktem Übergang in Partikel. Direkt entfernte Zellen und Partikel aus der späteren Rückführung zählen darin nicht. Der Quotient aus beiden Feldern ergibt den Partikelanteil.
- `StepReport.stabilityReleasedCells` zählt in diesem Schritt durch die Standprüfung abgetrennte Zellen.
- 30.11.2026, Arbeitsdiagnose. `stabilityWorkUnits` und `connectivityWorkUnits` zählen die Arbeit der beiden Suchphasen vor der Umrechnung auf das Schrittbudget. `activeBodiesBeforePhysics` zählt wache Körper direkt vor der Physik. `activeBodies` zählt sie danach. `contactPairs` zählt aktive Kontaktpaare nach dem letzten Teilschritt. `awakeContactPairs` und `awakeContactPoints` zählen daraus Paare und Solver-Kontaktpunkte mit mindestens einem wachen dynamischen Körper.
- `StepReport.quietAwakeBodies` zählt wache Körper unter der Bewegungsgrenze des Berichts. `maxQuietPoseDeltaMmPerSecond` gibt die auf eine Sekunde hochgerechnete maximale Posenänderung ruhiger oder schlafender Körper zwischen zwei Schritten an. `maxPoseDeltaMmPerSecond` erfasst alle Körper. `changedTerrainBlocks` und `unchangedDirtyBlocksSuppressed` zählen Blöcke mit sichtbarer Belegungsänderung bzw. unterdrückte Meldungen ohne Änderung.

### Ruhebeobachtung · 30.11.2026

- `restQuietWindowEndStep` ist der letzte Schritt des ersten Fensters aus 30 Schritten mit höchstens 10 mm/s Hüllrate. Neue Edits und neue Bruchkörper starten die Beobachtung erneut. Solange Brucharbeit offen ist, beginnt kein Fenster.
- `restSettledStep` ist der erste Schritt der laufenden Ruhephase ohne wache Körper, Rückführungen oder geänderte Geländeblöcke und mit höchstens 1 mm/s Hüllrate. `restStableSteps` zählt aufeinanderfolgende Schritte dieser Phase. Beide Schrittmarken sind bis zum ersten Treffer `null`.
- `retirementWakeWaves` zählt Rückführungsschritte, in denen die Zahl wacher Körper von null auf einen positiven Wert steigt. `restRetainedLargeBodies` und `restRetainedGeometryBodies` zählen schlafende Körper, die wegen ihrer Größe oder wegen der beim Rastern verlorenen bzw. nicht abgestützten Geometrie liegen bleiben. `retirement_diagnostics()` liefert den Grund je Körper.

## Fachliche Regeln

1. **Wiederholbarkeit.** Gleiche Eingaben (Startwert, Gelände, Eingaben je Simulationsschritt) liefern im selben Build dasselbe Ergebnis: gleiche Körper, Bruchstücke, Partikel, Rückführungen und Endlagen. Freigabe, Bruch und Rückführung planen nach einem Kostenmodell in Arbeitseinheiten. Gemessene Zeit steuert nur die Überlastregel im Worker (Zeitlupe), nie Simulationsergebnisse.
2. **Aufprallbruch nach Energie.** Bruchtiefe aus Aufprallenergie je Masse gegen die Festigkeit des Stoffs. Große Körper brechen zuerst in große Stücke (gröbere Ebene des Bruchmusters), die bei weiteren Aufprallen weiter zerfallen.
3. **Standprüfung** nach jeder Änderung, nur für betroffene zusammenhängende Teile: (a) Schwerpunkt nicht über der Aufstandsfläche (konvexe Hülle der tragenden Kontaktzellen) → Teil löst sich entlang des Bruchmusters und wird Körper; (b) Auskragung länger als die Kraglänge des Stoffs → Abbruch entlang des Bruchmusters. Kraglänge je Stoff in `materials.json`. Keine allgemeine Spannungsberechnung.
4. **Partikel** nur für Teile unter 8 Zellen und als Notausgang bei erreichter Grenze wacher Körper. Die Regel ab 32 Warteschritten entfällt.
5. **Haus** unter `/?engineV2=einsturz&bauwerk=haus`: hohl, zwei Geschosse, Wände, Decken, Dach, Tür- und Fensteröffnungen. Eingaben: Sprengung der Erdgeschosswände einer Seite; einzelnes Wandloch.

Das Haus beginnt bei Zelle `[64,2,48]` und misst `[64,48,48]` Zellen. Die X−-Fassade trägt zusammen mit der gegenüberliegenden Fassade. Die beiden seitlichen Füllwände beginnen zwei Zellen über dem Boden. Der Seiteneingriff entfernt die X−-Fassade im Erdgeschoss bis zur Unterkante der Zwischendecke. Das Wandloch ist 6 × 6 Zellen groß und durchdringt die zwei Zellen dicke Wand.

Bei erreichter Körpergrenze gehen die kleinsten und bei gleicher Größe die entfernteren wartenden Teile vor. Der Notausgang ist ab 60 Warteschritten für Teile unter 64 Zellen verfügbar. Ab 64 Zellen wartet der Kern vor dem Notausgang 180 Schritte auf einen Platz für den Körper.

## Messung

Endgültige Zahlen nur aus Messreihen des Controllers, nie parallel zu anderen Messläufen (gemeinsame Sperrdatei neben dem gemeinsamen Git-Verzeichnis), bei Netzbetrieb, mit erfasster Hintergrundlast. Einzelschritte bis 25 ms sind zulässige Spitzen.
