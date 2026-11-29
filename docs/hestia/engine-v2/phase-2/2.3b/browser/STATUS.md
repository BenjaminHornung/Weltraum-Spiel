# Paket 2.3b · Browser-Zusammenführung

Die Zusammenführung verbindet den Browser-Stand 2.3 (`23bebf1f`) mit Licht und Bildausgabe aus 2.2b (`d9a8002e`). Die Änderungen am Kern für Halle, Turm und Grundplatte gehören zum folgenden Arbeitsschritt.

## Integration

1. Der Startcode verbindet die vorhandenen Szenen und ihre Eingaben mit dem neuen Renderer. Bei FPS-Limit ist die Bildwiederholung die Vorgabe. `present=standard&measure=1` wählt den direkten Pfad für Vergleichsläufe.
2. Die Standardmatrix behält die 26 Fälle aus 2.3 samt Körper-, Wartezeit- und Rückführungsmetriken. Die acht Diagnosesuites aus 2.2b behalten ihre festen Schrittlängen und zusätzlichen Mitschnitte. Der Startup-Fall verwendet in jedem Durchlauf Voxel-Körper.
3. Reguläre Messungen und Diagnosesuites schreiben nach `docs/hestia/engine-v2/phase-2/2.3b/<tag>/`. Ausführung und Auswertung verwenden dieselbe Messsperre wie die Vorgänger.

## Prüfung

- [x] Konfliktstellen in Startcode, Messläufer und Playwright-Spec fachlich zusammengeführt.
- [x] TypeScript-Prüfung für Spec und Konfiguration, Node-Syntaxcheck und Offline-Prüfung der Fallmatrizen.
- [x] `npm run build` inklusive R05. Der Build enthielt SIMD `7d5de8b80bdd049ae88020100fa97377d69ffb40f09f44b4191da38b4248110e` aus dem Merge-Index.
- [x] Vitest für `engineV2LightBounds.test.ts`: 1 Test bestanden. Der optionale Gesamtlauf wurde nach über fünf Minuten ohne Gesamtergebnis beendet.
- [x] Alle acht Playwright-Smokes aus `playwright.engine-v2.config.ts` auf der RTX PRO 500 bestanden. Dazu bestanden vier einzelne Diagnose-Smokes. Light-Parity auf der Arc Pro 140T meldete null Abweichungspixel. Der Startup-Trace erfasste 120 Schritte. Bei 20 Szenenbildern/s ohne `present`-Parameter wurden 174 Bildkopien eingereicht. Im GPU-Lasttest erschien die Änderung im zweiten Compositor-Bild.

Rohdaten, Trace und Bilder stehen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23b-merge/`. Die neue 2.3b-WASM wurde während der Prüfung im Arbeitsbaum veröffentlicht. Sie verwendet andere Trefferkoordinaten. Die Ergebnisse oben gelten für den Kernstand im Merge-Index.
