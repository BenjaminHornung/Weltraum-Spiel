# Paket 2.3b · Zusammenführung, echtes Bauwerk, Kapazität · Bericht

Stand: 30.11.2026 · Branch `feature/hestia-engine-v2-phase-2-3b` · Messcommit `08c57483` · Laptop (Core Ultra 7 255H, RTX PRO 500, Arc Pro 140T), Netzbetrieb.

Schreibbereich: `engine/hestia-core/`, `apps/weltraum-browser/src/engine-v2/` und die zugehörigen Tests. `src/main.ts`, Paket- und Lockdateien sowie Vite- und TS-Konfiguration sind unverändert (SHA-256 bzw. `git diff`).

## Was gemacht ist

0. **Zusammenführung.** Paket 2.2b (`d9a8002e`) ist in den Stand von 2.3 (`23bebf1f`) übernommen (Merge `c91f683a`). Konflikte gab es in `index.ts`, `run.mjs` und `sprengplatz.spec.ts`. Erhalten sind die Routen, Fälle und Metriken aus 2.3 und die Licht-Suchstruktur, die Bildwiederholung und die Diagnose-Suites aus 2.2b. Die 17 `raw.json` des 2.2b-Berichts, die dort nicht committet waren, sind übernommen.
1. **Fortschrittsprotokoll.** 2.2b und 2.3 sind als abgenommen eingetragen, 2.3 mit Vorbehalt zur Einsturz-Geometrie. Licht über die Suchstruktur, Bildwiederholung bei Limit und Freigabe höchstens 0,3 s bei 6 ms Budget sind festgehalten.
3. **Bauwerke** über die bestehende Route: `/?engineV2=einsturz&bauwerk=halle|turm` (Vorgabe Halle).
   - **Halle:** durchgehende Dachplatte mit 100.352 Zellen, Unterkante 4 m über dem Boden, liegt nur auf Stützen auf. Eine Explosion räumt die 1.152 Stützzellen. Mit Boden hat die Szene 147.584 Zellen.
   - **Turm:** 3 × 3 × 12 m, also 55.296 Zellen. Mehr ist bei dieser Grundfläche nicht möglich; die Vorgabe 100.000–200.000 ist damit nicht erreichbar. Die Explosion entfernt 4.608 Fußzellen und gibt dem Rest (50.688 Zellen) einen horizontalen Impuls am Fuß. Mit Boden hat die Szene 108.544 Zellen.
   - Es gibt keine vorgeschnittenen Felder. Bruch entsteht nur über das Voronoi-Bruchmuster des Stoffs, ausgelöst durch die Explosion und durch Kontaktkräfte über der Festigkeit.
   - Zwei allgemeine Regeln wurden geändert, keine davon nur für den Turm:
     - Bei schlanken Körpern wird Drucklast an Stirnflächen auf den Materialquerschnitt verteilt.
     - Große Körper verlieren weniger Drehbewegung durch Dämpfung.

     Ohne diese Änderungen brach der Turm schon bei 17° Neigung am Fuß.
4. **Kern-Grenzen im Sprengplatz:**
   - höchstens 150 wache Körper
   - Notausgang nach höchstens 60 Schritten, kleinste und entfernteste Teile zuerst
   - Grundplatte 4 m dick, Trefferstellen angepasst
   - Neu: Bruchstücke werden schon ab 32 Warteschritten zu Partikeln, wenn das Schrittbudget es erlaubt, auch unterhalb des Körperlimits. Damit verschwanden die Spitzen über 16,7 ms bei den zehn Kugeln.
5. **Warteschlange bei Grafiklast:** In den Lastfällen ist höchstens **ein** eingereihtes Bild erlaubt (Schalter `--queue-limit`). Die Vorgabe im Normalbetrieb bleibt zwei. Den Preis siehe unten.
- **Korrektur nach der ersten Messreihe:** In `paket-23b-01` liefen Halle und Turm in einem Teil der Läufe dauerhaft mit 40–80 ms je Schritt; die Zeitlupe fiel auf 0,17–0,38. Ursachen:
  1. Der Kern rasterte große schlafende Restkörper immer wieder neu und verwarf das Ergebnis nach der Budgetprüfung (73,4 ms je Schritt, 0 ms Rapier). Jetzt prüft er das Budget vor dem Rastern; zu große Körper bleiben schlafende Voxel-Körper.
  2. Die Reihenfolge von Boden- und Körperschaden hing an der Parität der Schrittnummer; dadurch entstanden Folgebrüche. Die Reihenfolge ist jetzt fest.

  Vorbereitung und Übergabe großer Brüche laufen in getrennten Schritten. Die erste Reihe bleibt als Beleg erhalten: [paket-23b-01](paket-23b-01/raw.json).

## Prüfung

- **Kern:** 17 Tests und 72/72 Referenzfälle. Fehlerproben schlugen gezielt fehl für: Bruch nur durch Aufprall, Turm als ein Körper bis zum Schaftaufprall, Notausgang-Reihenfolge, Schadensfolge unabhängig vom Startschritt und Partikelschwelle 32.
- **WASM:** Beide Bauarten habe ich als Controller ein zweites Mal gebaut, die Hashes waren gleich. Ohne SIMD `e555279bc184b2e0e07146dc5f532172ae0aa4f55f9411b7c934eac3f7da4488`, mit SIMD `769b2f708767e429328525a5732a192e31780136e69ee2a55d57ddd228269a64`.
- **Browser:**
  - `npm run build` mit R05-Prüfung grün, das R05-WASM des alten Pfads unverändert `f26e8ca8…`.
  - Licht-Unit-Test grün.
  - Alle 9 Playwright-Smokes grün: Kugel, M, zehn Kugeln, Haufen 200/400/800, Halle, Turm und die bisherigen Startpfade `/`, `?hestiaPrototype=1`, `?surfaceLab=1`.
- **Vitest gesamt:** 3.445 bestanden und 49 fehlgeschlagen, verteilt auf 15 Dateien (`hvp-*`, `phy01-source-binding`, `structuralPgTragwerkF7`). Dieselben Dateien schlagen auf dem unveränderten Ausgangsstand `660fa69f` genauso fehl (49 von 264). Diese Fehler bestehen also schon vorher und betreffen nicht Engine V2. [Lauf 2.3b](pruefung/vitest-2.3b.json) · [Basis](pruefung/vitest-basis-660fa69f-gleiche-dateien.json)

## Messaufbau

- **Browser** `paket-23b-02`: 29.11.2026 23:22 bis 30.11.2026 00:04 UTC, 3 Runden × 16 Fälle in versetzter Reihenfolge, je Fall ein frischer sichtbarer Chrome 158, SIMD. Alle 48 Fälle waren gültig. Der Adapter wurde je Fall gegen DXGI geprüft. Netzbetrieb, Prozessliste und Hintergrundlast wurden vor, während und nach jedem Fall erfasst, die gemeinsame Sperrdatei war aktiv. Werte unten als Median [Min–Max] über 3 Runden. [Rohdaten](paket-23b-02/raw.json)
- **Nativ** `native-02`: vorher und allein, 3 Runden × 4 Fälle, Netzbetrieb in allen Stichproben, kein Chrome-, Cargo- oder Rustc-Prozess, CPU 1–43 %. [Zusammenfassung](native-02/summary.txt)

## Ergebnis je Abnahmepunkt

| Abnahmepunkt | Ergebnis |
|---|---|
| Zusammengeführter Stand baut, alle Tests bestehen | **Erfüllt für Engine V2:** Kern, 72 Referenzfälle, Build, Licht-Test und Playwright-Smokes bestehen. Die 49 Vitest-Fehler im alten Pfad gab es schon im Ausgangsstand (siehe Prüfung). |
| Licht höchstens 4 ms RTX / 8 ms Arc in Einsturz, Haufen 800, zehn Kugeln | **Erfüllt (p95):** RTX 0,59–3,04 ms, Arc 1,32–3,50 ms. Ein einzelnes Bild auf der RTX lag bei 6,57 ms (Turm, 20 Bilder/s, Maximum, nicht p95). |
| Dach fällt 4 m und zerbricht beim Aufprall in nicht vorgegebene Bruchstücke | **Erfüllt mit Einschränkung.** Das Dach fällt am Stück 3,99 m und zerbricht erst beim Bodenkontakt. Im Browser entstehen 45–278 Aufprallfragmente; die Zahl schwankt zwischen den Läufen. Die Bilder zeigen aber: Der Bruch bleibt auf die Ränder beschränkt, die Platte liegt danach weitgehend als ein großes Stück. |
| Turm kippt als Ganzes und zerbricht beim Aufprall | **Erfüllt mit Einschränkung.** Der Turm bleibt bis zum Aufschlag des Schafts bei 90,2° ein Körper und teilt sich dann in 103 Körper (ein Lauf 131). Auch hier bricht vor allem das Aufschlagende; der Schaft bleibt weitgehend ganz. |
| Boden zeigt in beiden Fällen Schäden | **Erfüllt:** Halle 222–502 Geländezellen, Turm 424–442. |
| Massebilanz exakt | **Erfüllt:** Abweichung 0 Zellen und 0,000 kg in allen 48 Läufen und in jedem Schritt. |
| Überlastregel eingehalten | **Erfüllt:** Zeitlupe nie unter der Untergrenze 0,5, in keinem Lauf eine Sekunde darunter. Werte in der Tabelle unten. |
| Zehn Kugeln ohne hängende Teile | **Erfüllt:** 0 wartende Teile am Ende in allen Läufen. |
| Längste Wartezeit höchstens 1 s | **Erfüllt:** 39–60 Schritte (0,65–1,0 s). |
| Kein Schritt über 16,7 ms (zehn Kugeln) | **Knapp verfehlt:** je Lauf 0–2 Schritte darüber, längster 21,0 ms; Median 1 Schritt, Median des längsten 17,5–17,7 ms. Nativ 0–1 Schritte, längster 17,5 ms. |

### Überlast, Zeit und Darstellung (Browser, ungedrosselt)

| Fall | GPU | Schritte > 16,7 ms | Längster Schritt | Schlechteste Sekunde Ø | Zeitlupe min. | Bewegte Körper max. | Echtzeit wieder nach |
|---|---|---|---|---|---|---|---|
| Halle | RTX | 16 [16–17] | 37,9 ms | 11,5 ms | 0,833 | 105 | 9,3 s |
| Halle | Arc | 17 [16–25] | 38,3 ms | 11,3 ms | 0,800–0,833 | 105–169 | 9,3–21,3 s |
| Turm | RTX | 7 | 52,6 ms | 8,9 ms | 0,867 | 103 | 6,3 s |
| Turm | Arc | 7 | 52,8 ms | 8,8 ms | 0,867 | 103 | 6,2 s |
| Haufen 800 | RTX | 425 [398–428] | 26,7 ms | 23,1 ms | 0,517–0,533 | 371–390 | 20,0 s |
| Haufen 800 | Arc | 408 [399–430] | 26,5 ms | 22,2 ms | 0,550–0,583 | 388–421 | 19,0–20,0 s |
| Zehn Kugeln | RTX | 1 [0–2] | 17,5 [15,0–18,0] ms | 10,0 ms | 0,983–1,000 | 53–59 | – |
| Zehn Kugeln | Arc | 1 [0–2] | 17,7 [15,1–21,0] ms | 9,3 ms | 0,983–1,000 | 40–56 | – |

Bei Halle und Turm sind die langen Schritte die Aufprall- und Bruchschritte: 34–53 ms im Browser, nativ 31–40 ms. Vorbereitung und Übergabe des großen Bruchs liegen in getrennten Schritten, trotzdem bleibt je eine Spitze. Im Haufen mit 800 Körpern reißt das Budget ab 265–274 bewegten Körpern. Mit 20 Bildern/s liefen Halle und Turm mit Zeitlupe 0,80–0,95 und längstem Schritt 33–44 ms.

### Grafikkartenzeit, Licht und Bilder pro Sekunde

| Fall | RTX GPU-Bild p95 / Licht p95 / Bilder/s | Arc GPU-Bild p95 / Licht p95 / Bilder/s |
|---|---|---|
| Halle | 0,76 / 0,61 ms / 60,0 | 3,23 / 1,48 ms / 60,0 |
| Halle, 20 Bilder/s | 3,69 / 1,85 ms / 20,0 | 3,93 / 3,31 ms / 20,0 |
| Turm | 1,25 / 0,97 ms / 60,0 | 5,76 / 3,49 ms / 60,0 |
| Turm, 20 Bilder/s | 5,66 / 3,04 ms / 20,0 | 5,30 / 3,50 ms / 20,0 |
| Haufen 800 | 2,10 / 1,67 ms / 60,0 | 5,03 / 2,60 ms / 60,0 |
| Zehn Kugeln | 1,41 / 0,85 ms / 60,0 | 5,45 / 2,72 ms / 59,9 |

**Der Einbruch auf 3,4 Bilder/s aus Paket 2.3 ist nicht wieder aufgetreten.** In allen 6 Läufen mit 20 Bildern/s (Halle und Turm auf der Arc) lag die geringste Bildrate einer Sekunde bei 20,0. Es gab keine GPU-Abschluss-Lücke über 100 ms, die längste war 62–69 ms. In der ersten Reihe vom 29.11. war es ebenso. Auf der RTX hat sich gegenüber 2.3 der Haufen mit 800 Körpern deutlich verbessert: GPU-Bild 2,1 statt 35,8 ms, 60 statt 32–40 Bilder/s.

### Warteschlange bei echter Grafiklast (Punkt 5)

Die zusätzliche Rechenlast stammt aus der Lastmessung von 2.2b (RTX 23.000, Arc 10.300 Schleifen); dabei sind 72–88 % der GPU-Zeit belegt.

| Fall | Änderungen mit mehr als 2 fertigen Bildern bis zur Ausgabe | Fertige Bilder/s |
|---|---|---|
| 2.2b, zwei eingereihte Bilder | RTX M 98 von 108, RTX Haufen 333 von 400, Arc M 88 von 108, Arc Haufen 326 von 400 | RTX 19,9 / 18,8, Arc 18,7–19,5 / 19,7–20,0 |
| 2.3b, ein eingereihtes Bild | **0** in allen Läufen außer einem (1), höchstens 3 Bilder | RTX M 17,0–17,9, RTX Haufen 17,9–18,4, Arc M 14,9–15,0, Arc Haufen 17,2–17,6 |

Mit nur einem eingereihten Bild ist eine Änderung auch unter echter Grafiklast nach höchstens zwei fertigen Bildern sichtbar. Der Preis: rund 2–24 % weniger Bilder pro Sekunde, am stärksten bei M auf der Arc (−20 bis −24 %). In den kurzen Vorprüfungen des Agenten waren es 19–27 % weniger und auf der Arc eine zusätzliche Lücke über 100 ms. Deshalb bleibt die Vorgabe zwei eingereihte Bilder. Ob unter Last auf eines umgeschaltet wird, entscheidet der Eigentümer.

### Punkt 6 · Kern mit mehreren Threads

**Nicht versucht**, weil es den Schreibbereich und die vorhandene Toolchain verlässt.

Dafür nötig wäre:
- **Toolchain:** Rust nightly mit `-Z build-std=panic_abort,std` und `+atomics,+bulk-memory`. Unter `C:/IFI_SourceCode/Utils/Rust` ist nur Stable installiert.
- **Bibliotheken:** eine Thread-Pool-Anbindung für WASM (z. B. `wasm-bindgen-rayon`) und Rapiers Feature `parallel`.
- **Serverkopfzeilen:** `Cross-Origin-Opener-Policy: same-origin` und `Cross-Origin-Embedder-Policy: require-corp` (oder `credentialless`), damit `SharedArrayBuffer` verfügbar ist. Das betrifft:
  - `vite.config.ts` und `vite preview`, außerhalb des Schreibbereichs
  - die Playwright-Webserver für alle Tests, auch die bisherige Hestia-Ansicht
  - jeden späteren Auslieferungsserver

  Fremd geladene Ressourcen brauchen dann CORP- bzw. CORS-Kopfzeilen.

Ohne diese Kopfzeilen startet ein Thread-Kern gar nicht. Ein Messvergleich Haufen 400/800 gegen einen Thread liegt deshalb nicht vor.

## Bildschirmfotos (RTX, Runde 1, ungedrosselt)

| | Vorher | Während | Nachher |
|---|---|---|---|
| Halle | ![](halle-before.png) | ![](halle-during.png) | ![](halle-after.png) |
| Turm | ![](turm-before.png) | ![](turm-during.png) | ![](turm-after.png) |

Das Halle-Zwischenbild stammt vom ersten Aufprall mit Bruch, das Turm-Zwischenbild entstand kurz vor dem Schaftaufprall (Turm fast waagerecht, noch ungeteilt). Körper sind orange eingefärbt, Bodenbruchstücke grau.

## Gemessen und vermutet

Gemessen ist alles in den Tabellen, mit Quellen in den Rohdaten.

Vermutet, nicht belegt:

- Die schwankende Fragmentzahl der Halle im Browser (45–278) kommt daher, dass Freigabe und Aufprallschaden weiterhin vom gemessenen Zeitbudget abhängen. Nativ war sie stabil bei 45 Primärfragmenten (115 über den ganzen Lauf). Zur Halle ist die Ursache nicht belegt. Beim Turm war die schwankende Schadensreihenfolge die belegte Ursache der zusätzlichen Fragmente.
- Dass Dach und Turm nur am Aufschlagbereich brechen, liegt an der Schadenszone um den Kontaktpunkt. Ein Bruch quer durch das ganze Bauwerk bräuchte eine Lastverteilung im Körper, also eine Art Statik; die ist im ExecPlan ausdrücklich ausgeschlossen.
- Die verbleibenden 0–2 Schritte über 16,7 ms bei den zehn Kugeln stammen aus Physikspitzen zusammen mit Zusammenhangsprüfung oder Aufprallersatz, wie in der Kerndiagnose. Nicht für jeden Lauf einzeln belegt.

## Offen für den Eigentümer

1. Sollen Halle und Turm durchgehend zerbrechen? Dafür bräuchte es eine Lastverteilung im Körper, und Statik ist im ExecPlan bisher ausgeschlossen.
2. Zehn Kugeln: 0–2 Schritte bis 21 ms. Gilt das als Spitze unter der Überlastregel, oder ist eine weitere Runde gewünscht?
3. Warteschlange unter Grafiklast auf ein Bild umschalten (Sichtbarkeit nach 2 Bildern gegen 2–24 % Bildrate)?
4. Threads: Freigabe für Rust nightly und für die COOP/COEP-Kopfzeilen in der Vite-Konfiguration?
5. Die neue Partikelregel ab 32 Warteschritten macht im Sprengplatz mehr Bruchstücke zu Partikeln (bei zehn Kugeln 124–249 je Lauf). Ist das gewollt?

## Baubefehle

Aus der Worktree-Wurzel (Rust 1.97.1, wasm-bindgen 0.2.130 unter `C:/IFI_SourceCode/Utils/Rust`, `--locked`):

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 test         # 72/72 Referenzfälle, 17 Tests
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 native
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-scalar
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-simd
# nativ: engine/hestia-core/target/release/sprengplatz.exe <halle|turm> 1200 · repeat-sphere 3541 · haufen800 3600
```

Browser, aus `apps/weltraum-browser`:

```powershell
$toolchain = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $toolchain 'node.exe'
$env:Path = "$toolchain;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
$env:WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') ci --offline --cache C:/IFI_SourceCode/Temp/Hestia/npm-reference-cache
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vitest/vitest.mjs run tests/unit/engineV2LightBounds.test.ts
& $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
# http://127.0.0.1:5188/?engineV2=einsturz&bauwerk=halle   …&bauwerk=turm   ?engineV2=haufen&count=800   ?engineV2=sprengplatz
# Messreihe: & $node ./tests/engine-v2/run.mjs --tag=<neuer-tag> --repeats=3
```

Einzelheiten: [Kern](kern/STATUS.md), [Turm-Kontaktfolge](kern/TURM-KONTAKT.json), [Browser](browser/STATUS.md), [Arbeitsvertrag](SCHNITTSTELLE.md), [2.2b-Bericht](../2.2b/BERICHT.md).
