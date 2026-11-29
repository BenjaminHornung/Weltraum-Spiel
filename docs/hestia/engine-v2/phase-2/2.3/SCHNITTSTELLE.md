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

## Messung

Endgültige Zahlen nur aus Messreihen des Controllers, nie parallel zu anderen Messläufen (auch nicht zu Messläufen des zweiten Auftrags: gemeinsame Sperrdatei `.hestia-engine-v2-2.1-measure.lock` neben dem gemeinsamen Git-Verzeichnis), bei Netzbetrieb, mit erfasster Hintergrundlast.
