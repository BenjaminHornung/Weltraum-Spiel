# Paket 2.3 · Arbeitsvertrag Kern ↔ Worker/Tests

Stand: 2026-11-29 · Erweitert [2.2/SCHNITTSTELLE.md](../2.2/SCHNITTSTELLE.md) für Paket 2.3 aus [Phase-2.md](../../Phase-2.md) und die Nacharbeit aus 2.2 (ExecPlan-Fortschrittsprotokoll). Was hier nicht geändert ist, gilt weiter. Der Kern-Agent trägt Namen und Felder mit Datum ein.

## Schreibgrenzen

| Wer | Schreibt nur in |
|---|---|
| Kern | `engine/hestia-core/`, `docs/hestia/engine-v2/phase-2/2.3/kern/`, Bauartefakte in `apps/weltraum-browser/public/engine-v2/` |
| Worker/Tests | `apps/weltraum-browser/src/engine-v2/simulation.worker.ts`, `protocol.ts`, `terrain.ts` (Geländedefinition und -projektion), in `index.ts` nur Routen-, Gelände- und Kamerastartwahl sowie das Entfernen des Schalters `shape`, die Routing-Zeile in `src/main.ts`, `apps/weltraum-browser/tests/engine-v2/`, `playwright.engine-v2.config.ts`, `docs/hestia/engine-v2/phase-2/2.3/browser/` |
| Nicht in diesem Auftrag | `renderer.ts`, `shaders.ts`, `voxelLighting.ts`, `particles.ts`, `camera.ts` und die Zeichenschleife in `index.ts` gehören dem zweiten Auftrag (Renderer, Shader, Licht). Wird dort eine Änderung nötig: anhalten und melden. |

Paket- und Lockdateien, Vite-/TS-Konfiguration und der alte Schnittpfad bleiben unverändert.

## Fachliche Regeln

1. **D2 endgültig.** Bruchstücke sind Voxel-Körper. `FragmentShape`, der Konstruktorparameter `shape` und `shape=` in der Adresse entfallen. Die Quaderberechnung (`exact_boxes` o. ä.) bleibt nur, soweit die 72 Referenzfälle sie prüfen.
2. **Freigabe nach Zeitbudget (2a).** Statt höchstens eines Körpers je Schritt werden so viele Bruchstücke freigegeben, wie das Schrittbudget erlaubt, nahe am Änderungszentrum zuerst. Ziel: alle Bruchstücke von Kugelexplosion und M innerhalb von 0,2 s (12 Schritte) frei, ohne Schritt über 16,7 ms. Geht beides nicht: Zusammenhang Freigabedauer ↔ längster Schritt messen und berichten (mehrere Budgets).
3. **Überlast (2b).** Haufen mit 400 und 800 Bruchstücken (Obergrenzen entsprechend). Gemessen wird, ab wie vielen bewegten Körpern das Budget reißt, dass die Zeitlupe greift (Untergrenze 0,5 aus 2.2), dass die Darstellung stabil bleibt und dass die Simulation danach wieder Echtzeit erreicht. Die Mulde muss die größeren Haufen fassen (Wände deutlich höher als der Haufen); Austritte werden weiter gezählt.
4. **Stofftabelle.** Stoffe als Daten (Datei im Kern, z. B. JSON/RON, mit Dichte, Festigkeit, Größe des Bruchmusters je Stoff), nicht als Konstanten im Code. Jede Zelle trägt einen Stoff.
5. **Aufprallschäden.** Kontaktkräfte aus Rapier erzeugen Änderungen an Körper und Gelände, wenn sie die Festigkeit überschreiten: Fugen in der Schadenszone lösen sich, Kleinteile entstehen. Diese Änderungen laufen durch denselben Änderungsweg wie Schnitt und Explosion.
6. **Einsturz.** Testgelände `einsturz`, Adresse `/?engineV2=einsturz`: einfache Halle mit rund 200.000 Zellen auf Boden. Eine Eingabe entfernt die Stützen. Die Halle stürzt ein, Boden und Halle zeigen Schäden. Masse bleibt bis auf entfernte Kleinteile erhalten (Bilanz im Kern prüfbar: Zellen Gelände + Körper + Partikel + direkt entfernt). Budgets gelten nach der Überlastregel aus 2.2.

## Kern-Schnittstelle vom 29.11.2026

- `new World(seed: bigint, terrain = 0, haufenCount = 200)`. Gelände 0 ist Sprengplatz, 1 Haufen, 2 Einsturz. Haufen akzeptiert 200, 400 und 800. Die Außenmaße der Mulde sind 12 × 9 × 12 m, 16 × 12 × 16 m bzw. 20 × 13 × 20 m. Der frühere Parameter `shape` entfällt.
- `submit_remove_supports()` reiht den Einsturz-Edit ein. `submit`, `submit_sphere`, `step`, `bodies` und `take_changes` bleiben. `configure_work(workBudgetMs, particleThreshold, activeLimit)` gilt vor dem ersten Schritt und akzeptiert 0,25 bis 12 ms sowie ein Aufnahmelimit von bis zu 800 wachen Körpern. Haufen wählt sein Limit standardmäßig aus `haufenCount`.
- `StepReport` ergänzt `initialCells`, `terrainCells`, `bodyCells`, `particleCells`, `directRemovedCellsTotal` sowie `initialMassKg`, `terrainMassKg`, `bodyMassKg`, `particleMassKg`, `directRemovedMassKg`. Die Felder sind Zahlen und die abgetragenen Mengen kumulativ. Haufen enthält den Zellvorrat vor Freigabe zusätzlich als `unspawnedCells` und `unspawnedMassKg`.
- `StepReport` ergänzt `impactTerrainCells` und `impactBodyCells` für in diesem Schritt durch einen Aufprall abgesplitterte Zellen sowie `impactPending` für wartende Aufprallarbeit. Aufprallsplitter gehen ins Partikelkonto. `removedCells` und `directRemovedCellsTotal` zählen direkte Eingaben wie Schnitt, Explosion und Stützenentfernung. Beim Ersetzen eines beschädigten Körpers erscheinen die alte ID in `removed_ids()` und die neuen IDs in `body_ids()`.

## Ergänzung 2c vom 29.11.2026

- Das Körperlimit in `configure_work` begrenzt die Aufnahme neuer wacher Körper. Rapier kann durch Kontakt weitere Körper aufwecken. `activeBodies` meldet die wachen und `bodyCount` alle aktuell vorhandenen Physikkörper.
- `StepReport` ergänzt `releaseWaitMaxSteps`, `releaseWaitMeanSteps` (kumulativ ab festgestellter Abtrennung), `oldestQueuedWaitSteps` und `overloadParticleFragments` (davon in diesem Schritt unter Überlast zu Partikeln freigegeben).
- Bleibt das Aufnahmelimit erreicht, kann ein abgetrenntes Fragment ab 240 Warteschritten im nächsten verfügbaren Arbeitsbudget als Partikel freigegeben werden. Ein neuer Treffer bewahrt das Alter der noch wartenden Zellen.
- `returnTransfer` ist `null` oder der Rückführungsbeleg des Schritts. Felder sind `bodyId`, `beforeCells`, `terrainCells`, `particleCells`, `beforeMassKg`, `terrainMassKg` und `particleMassKg`. `returnStats` enthält diese Summen ohne ID, `bodies`, `lostCells`, `gainedCells`, `lostMassKg`, `gainedMassKg`, `maxCellDeviation`, `meanCellDeviation`, `maxMassDeviationKg` und `meanMassDeviationKg`. Die Abweichung vergleicht den Körper vor der Rückführung mit seinem Geländeanteil danach. Der Rest geht ins Partikelkonto.
- Abnahmefall `repeat-sphere` im Sprengplatz mit Seed `17845293`. Ab Simulationsschritt 61 vor dem jeweiligen Schritt im Abstand von 120 Schritten `submit_sphere(x,y,z,14,2)` aufrufen. Zellfolge `[112,31,80]`, `[184,11,136]`, `[256,11,136]`, `[328,11,136]`, `[184,11,208]`, `[256,11,208]`, `[328,11,208]`, `[184,11,280]`, `[256,11,280]`, `[328,11,280]`. Nach dem letzten Treffer weitere 2.400 Schritte laufen lassen, bis einschließlich Schritt 3.541.

### Rückführung von Trümmerhaufen vom 29.11.2026

- Sobald Geländeanalyse und Freigabewarteschlange leer sind, prüft der Kern seit mindestens 30 Schritten schlafende Körper von unten nach oben. Ein Körper, der noch auf einem anderen Körper aufliegt und keine direkte Geländeauflage hat, wartet. Die neue Lage der Zellen und die entfernten Körper-IDs erscheinen in `take_changes()`.
- `returnTransfers` enthält alle Rückführungsbelege des Schritts. `returnTransfer` bleibt als letzter Beleg oder `null` verfügbar. `returnStats.terrainBodies` zählt zurückgeführte Körper mit mindestens einer Zelle im Gelände. Abnahmeziel sind mindestens 80 % Gelände-Rückführungen unter den zurückgeführten und am Ende noch vorhandenen Körpern, leere Warteschlange, exakte Zell- und Massenbilanz und höchstens 16,7 ms je Browserschritt.
- `retirement_diagnostics(): string` liefert auf Anforderung nach der Probe JSON je Restkörper. Enthalten sind Körper-ID, Zellzahl, Schwerpunkt, Schlafdauer, Schlafbereitschaft, Geschwindigkeit, Versuche, Auflage auf anderen Körpern und das Ergebnis einer unverbindlichen Rasterprobe. Der Aufruf gehört außerhalb des getakteten Messabschnitts.

### Schrittbudget und wartende Fragmente vom 29.11.2026

- `physicsReserveMs` meldet die zu Beginn angesetzte Physikreserve. `releaseColliderMs` und `returnColliderMs` messen den jeweiligen Neubau und sind in `releaseMs` bzw. `returnMs` enthalten.
- Die Freigabe berücksichtigt die Zahl wacher Körper und die betroffenen Geländeblöcke einschließlich der zu erneuernden Nachbarn. Kleine Partikelgruppen können am Körperlimit an wartenden Körpern vorbeiziehen. Bei erneutem Treffer halten alte Fragmente ihren Vorrang. Innerhalb derselben Freigabewelle bleibt die Nähe zum Änderungszentrum maßgeblich.
- Am Körperlimit kann die Rückführung nach der üblichen Ruhefrist auch bei gefüllter Warteschlange stattfinden. Die betroffenen Blöcke müssen abseits der wartenden Fragmente liegen. Vollständig unter y = −1 m fallende Trümmer verlassen in Sprengplatz und Einsturz die Physikwelt. Der Kern überträgt ihre Zellen und Masse ins Partikelkonto und meldet `escapedDebrisBodies` und `escapedDebrisCells`. `overloadParticleFragments` zählt weiterhin ausschließlich Freigaben über den 240-Schritt-Notausgang.

## Messung

Endgültige Zahlen nur aus Messreihen des Controllers, nie parallel zu anderen Messläufen (auch nicht zu Messläufen des zweiten Auftrags: gemeinsame Sperrdatei `.hestia-engine-v2-2.1-measure.lock` neben dem gemeinsamen Git-Verzeichnis), bei Netzbetrieb, mit erfasster Hintergrundlast.
