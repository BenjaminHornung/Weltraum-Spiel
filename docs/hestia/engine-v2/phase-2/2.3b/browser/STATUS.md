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

## Bauwerke und Abnahme

Das Engine-V2-Startmodul lädt Halle (Kernszene 2) und Turm (Kernszene 3) mit eigenen Kameras. Die Schaltfläche **Explosion auslösen** und X senden genau einen Auftrag an `submit_structure_blast()`. Die Messfälle prüfen die neuen Trefferhöhen im Sprengplatz und erfassen bei den Bauwerken das Startbild, ein Zwischenbild und das Endbild. Bei der Halle entsteht das Zwischenbild beim ersten Aufprall mit Bauwerksbruch. Beim Turm beginnt die Aufnahme ab einem fertigen Szenenbild mindestens 130 Schritte nach dem Explosionsauftrag. Der Test prüft am zugehörigen Kernbericht, dass der Turm ein Körper ist und die Aufnahme vor dem Schaftkontakt endet. Die Rohdaten enthalten den Bildschritt, die Aufnahmezeiten sowie die Schritte für Schaftkontakt und Fragmentfreigabe.

### Kurzprüfung gegen die aktuelle WASM

Build inklusive R05, der Lichttest und sieben Playwright-Smokes auf der RTX bestanden. Zwei weitere WebGPU-Proben prüften Halle und Turm mit Bildschirmfotos und exakter Zellen- und Massenbilanz. Die Halle nutzte den bestehenden Einstieg `?engineV2=einsturz`. Die Turm-Probe erweiterte die Zulassungsliste nur in der an den Testbrowser ausgelieferten JavaScript-Antwort. In `src/main.ts` fehlt weiterhin die Zulassung der beiden direkten Routen. Sie liegt außerhalb der freigegebenen Dateien und blockiert die regulären Bauwerks-Smokes sowie die Endmessung.

Im Hallen-Kurzlauf auf der Arc bei 20 Szenenbildern/s wurden über 1.200 Schritte im Mittel 20,01 Bilder/s fertig. Das Minimum pro voller Sekunde lag bei 20, die längste Abschlusslücke bei 71,2 ms. Der Einbruch aus 2.3 trat in diesem Kurzlauf nicht auf. Die Nachweise liegen in `apps/weltraum-browser/evidence/playwright-output/engine-v2-23b-structures/`.

Der aktualisierte Turm-Smoke bestand auf der RTX mit SIMD und Scalar sowie auf der Arc mit SIMD bei 20 Bildern/s. Die Aufnahmen endeten 68–84 ms vor dem Schaftkontakt. Der Browser zählte relativ zum Explosionsauftrag den Schaftkontakt bei +143 und die erste Fragmentfreigabe bei +145. Der Hallen-Smoke bestand ebenfalls. Die Smokes ergänzten die fehlende Routenfreigabe nur in der Browser-Antwort. Eine um 13 Schritte verspätete Aufnahme scheiterte im gezielten Fehlertest an der Zeitprüfung. Der erneute RTX-Smoke mit dem unveränderten Test bestand. Die Nachweise liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23b-tower-preimpact/`.

### Warteschlange bei GPU-Last

Die Kurzprüfungen verwenden M mit 240 und Haufen 200 mit 600 Simulationsschritten, ungedrosselt in sichtbarem Chrome bei 1920 × 1080. Pro Adapter blieb die Compute-Last gleich (RTX 23.000, Arc 10.300 Schleifen). Die GPU-Zeitspanne von Geometrie bis Komposition einschließlich Compute-Last, geteilt durch die Beobachtungsdauer, schätzt den Anteil der Szene an der GPU-Zeit. Sie entspricht nicht einem geräteweiten Auslastungszähler. Die Windows-Hintergrundlast schwankte zwischen den Proben.

| GPU und Szene | Fertige Bilder/s, 2 → 1 | GPU-Anteil, 2 → 1 | Größte Abschlusslücke, 2 → 1 | Änderungen nach mehr als 2 fertigen Bildern, 2 → 1 |
| --- | ---: | ---: | ---: | ---: |
| RTX, M | 21,38 → 16,05 | 97,3 % → 72,3 % | 50,1 → 80,5 ms | 18 → 0 |
| RTX, Haufen | 21,11 → 17,05 | 98,8 % → 77,4 % | 53,8 → 69,5 ms | 158 → 0 |
| Arc, M | 19,92 → 14,55 | 94,9 % → 72,8 % | 54,1 → 106,4 ms | 13 → 0 |
| Arc, Haufen | 20,76 → 15,41 | 96,6 % → 74,4 % | 52,1 → 75,7 ms | 163 → 0 |

Das Nachreichen nach GPU-Abschluss hob die Bildrate auf 17,84–19,85 Bilder/s. In der letzten gepaarten Probe lag auf jeder GPU beim Haufen je eine von 200 Änderungen erst im dritten fertigen Bild. Beim direkten Nachreichen begann der Renderer im beobachteten Arc-Fall mit dem nächsten Bild, bevor der zugehörige Worker-Zustand auf dem Hauptthread eintraf. Das verzögerte Nachreichen über einen Timer beseitigte die Überschreitungen ebenfalls nicht zuverlässig.

Im normalen Betrieb bleiben zwei eingereihte GPU-Arbeiten die Vorgabe. Ein eingereihtes Bild beim regulären RAF senkte die Bildrate um 19–27 % und verursachte bei M auf der Arc eine zusätzliche Lücke über 100 ms. Die GPU-Lastfälle der Endmessung wählen gezielt ein Bild. Rohdaten der Kurzprüfungen liegen in `apps/weltraum-browser/evidence/playwright-output/engine-v2-23b-queue/`, `engine-v2-23b-queue-ready/` und `engine-v2-23b-queue-final/` unter demselben Evidence-Verzeichnis.

### Endmessung

Pro GPU gibt es acht Fälle. Halle und Turm laufen je ungedrosselt und bei 20 Szenenbildern/s. Haufen 800 und zehn Kugeln laufen ungedrosselt. Dazu kommen M und Haufen 200 unter GPU-Last mit einem eingereihten Bild. Die Matrix enthält 16 Fälle pro Runde und 48 Läufe bei drei Wiederholungen. Die unteren Beobachtungsgrenzen ergeben rund 21 Minuten bei Echtzeit. Mit Browserstarts und Abklingen sind 35–55 Minuten plausibel. Fälle am Beobachtungslimit können die Dauer erhöhen.

Die Auswertung meldet für jede volle Sekunde neue und fertige Szenenbilder sowie den Zeitlupenfaktor. Die Zusammenfassung enthält das Minimum der Bildrate, die längste Submit- und Abschlusslücke, CPU-Schrittwerte, GPU- und Lichtzeiten, Körper- und Freigabezähler, Aufprallfragmente, Bodenschäden und die Bilanz. Die Kennzahlen erkennen den historischen Arc-Einbruch in Runde 3 aus 2.3. Dort gab es in vollen Sekunden keine Bilder, die längste Abschlusslücke betrug 1.020,2 ms. In den beiden übrigen historischen Runden lag das Minimum bei 20.

Aus `apps/weltraum-browser` mit Node 22 und gebautem Browser starten.

```powershell
& $node ./tests/engine-v2/run.mjs --tag=paket-23b-01 --repeats=3
```

Ein gezielter Vergleich der Lastfälle kann das Limit mit `--suite=gpu-load --queue-limit=2` überschreiben.
