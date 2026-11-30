# Paket 2.3c · Arbeitsvertrag Kern ↔ Worker/Tests

Stand: 2026-11-30 · Erweitert [2.3b/SCHNITTSTELLE.md](../2.3b/SCHNITTSTELLE.md) für Paket 2.3c (Fortschrittsprotokoll im ExecPlan). Was hier nicht geändert ist, gilt weiter. Der Kern-Agent trägt neue Namen und Felder mit Datum ein.

## Schreibgrenzen

| Wer | Schreibt nur in |
|---|---|
| Kern | `engine/hestia-core/` (inkl. `materials.json`, Bauwerksdefinitionen), `docs/hestia/engine-v2/phase-2/2.3c/kern/`, Bauartefakte in `apps/weltraum-browser/public/engine-v2/` |
| Worker/Tests | `apps/weltraum-browser/src/engine-v2/simulation.worker.ts`, `protocol.ts`, in `index.ts` nur Gelände-, Bauwerks- und Kamerastartwahl, `apps/weltraum-browser/tests/engine-v2/`, `playwright.engine-v2.config.ts`, `docs/hestia/engine-v2/phase-2/2.3c/browser/` |
| Nicht in diesem Auftrag | `renderer.ts`, `shaders.ts`, `voxelLighting.ts`, `lightBounds.ts`, `particles.ts`, `gpuLoad.ts`, `camera.ts`, die Zeichenschleife in `index.ts`, `src/main.ts`. Wird dort eine Änderung nötig: anhalten und melden. |

Paket- und Lockdateien, Vite- und TS-Konfiguration und der alte Schnittpfad bleiben unverändert.

## Fachliche Regeln

1. **Wiederholbarkeit.** Gleiche Eingaben (Startwert, Gelände, Eingaben je Simulationsschritt) liefern im selben Build dasselbe Ergebnis: gleiche Körper, Bruchstücke, Partikel, Rückführungen und Endlagen. Freigabe, Bruch und Rückführung planen nach einem Kostenmodell in Arbeitseinheiten. Gemessene Zeit steuert nur die Überlastregel im Worker (Zeitlupe), nie Simulationsergebnisse.
2. **Aufprallbruch nach Energie.** Bruchtiefe aus Aufprallenergie je Masse gegen die Festigkeit des Stoffs. Große Körper brechen zuerst in große Stücke (gröbere Ebene des Bruchmusters), die bei weiteren Aufprallen weiter zerfallen.
3. **Standprüfung** nach jeder Änderung, nur für betroffene zusammenhängende Teile: (a) Schwerpunkt nicht über der Aufstandsfläche (konvexe Hülle der tragenden Kontaktzellen) → Teil löst sich entlang des Bruchmusters und wird Körper; (b) Auskragung länger als die Kraglänge des Stoffs → Abbruch entlang des Bruchmusters. Kraglänge je Stoff in `materials.json`. Keine allgemeine Spannungsberechnung.
4. **Partikel** nur für Teile unter 8 Zellen und als Notausgang bei erreichter Grenze wacher Körper. Die Regel ab 32 Warteschritten entfällt.
5. **Haus** unter `/?engineV2=einsturz&bauwerk=haus`: hohl, zwei Geschosse, Wände, Decken, Dach, Tür- und Fensteröffnungen. Eingaben: Sprengung der Erdgeschosswände einer Seite; einzelnes Wandloch.

## Messung

Endgültige Zahlen nur aus Messreihen des Controllers, nie parallel zu anderen Messläufen (gemeinsame Sperrdatei neben dem gemeinsamen Git-Verzeichnis), bei Netzbetrieb, mit erfasster Hintergrundlast. Einzelschritte bis 25 ms sind zulässige Spitzen.
