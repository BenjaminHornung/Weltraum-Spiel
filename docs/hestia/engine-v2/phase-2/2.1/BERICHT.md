# Paket 2.1 · Durchstich „Sprengplatz" · Bericht

Stand: 28.11.2026 · Branch `feature/hestia-engine-v2-phase-2-1` · Messcommit `6222fbba` · Laptop (Core Ultra 7 255H, RTX PRO 500), Netzbetrieb.

## Was im Browser läuft

Adresse `http://127.0.0.1:5188/?engineV2=sprengplatz` nach `npm run build` und `vite preview --config vite.build.config.mjs --port 5188` (Befehle unten). Schalter: `simd=0|1` (Vorgabe 1), `shape=compound|voxels` (Vorgabe compound, D2), `fps=20`, `measure=1`.

- Rust-Kern `engine/hestia-core` als WASM in einem eigenen Worker mit festem Takt (dt 1/60 s) und eigener Uhr. Der Worker wartet nie auf den Hauptthread. Der Hauptthread reicht Klicks weiter und zeichnet den jeweils neuesten Zustand.
- Testgelände 64 × 16 × 64 m (512 × 128 × 512 Zellen), 3,34 Mio. Steinzellen, Voronoi-Bruchmuster aus Startwert `17845293` (D5). Gelände als Rapier-Voxel-Form mit einem Collider je belegtem 16³-Block (1.077 Collider).
- WebGPU: Meshes je geändertem Block, Körper-Meshes mit Lage aus dem Kern, Licht nach Verfahren 2b (halbe Auflösung, vier Subpixelphasen, Sonnenstrahl und vier AO-Strahlen durch Gelände- und Körperraster, gezieltes Zurücksetzen über geänderte Blöcke und alte/neue Körper-AABB).
- Kamera frei (WASD, Leertaste/Umschalt, rechts ziehen). Linksklick setzt an der getroffenen Zelle eine Granate (M) oder mit X umgeschaltet einen Einzelschnitt (S).
- Die bisherige Hestia-Ansicht (`?hestiaPrototype=1`), `/` und `?surfaceLab=1` starten unverändert (Bildschirmfotos unter `browser/smoke-2b-simd-compound/…Bisherige-Startpfade…`). `package.json` und `package-lock.json` sind unverändert (SHA-256 vor und nach geprüft). Das R05-Physik-WASM des alten Pfads hat nach dem Build weiterhin `f26e8ca8…`.

| Vor der Granate | Nach der Granate |
|---|---|
| ![vorher](granate-vorher.png) | ![nachher](granate-nachher.png) |

Bilder aus Messlauf `sprengplatz-rtx-02`, Runde 1, SIMD, Quaderverbund, ohne Drosselung, 1920 × 1080. Die Körper sind orange eingefärbt.

## Messaufbau

- Browser: `sprengplatz-rtx-02`, 28.11.2026 16:49–16:57 UTC, 3 Runden × 8 Fälle (SIMD 0/1 × Quaderverbund/Voxel × ungedrosselt/20 Bilder/s), Reihenfolge je Runde versetzt, jeder Fall in frischem sichtbaren Chrome 158.0.8127.89. WebGPU-Adapter in allen Fällen RTX PRO 500 (`0x2db9`) mit GPU-Zeitstempeln. Ausgewertet je Änderung 180 Schritte ab dem Änderungsschritt. Werte als Median [Min–Max] über 3 Runden. [Rohdaten](sprengplatz-rtx-02/raw.json)
- Host: 192 Stichproben vor, während und nach den Fällen, alle bei Netzbetrieb; CPU gesamt 0–30 %, Hintergrund 0,6–40 % (Spitzen einzelner Stichproben, Top-Prozesse in den Rohdaten); kein fremder Chrome-, Playwright- oder Messprozess. Ein Netzwächter prüfte alle 500 ms, eine Sperrdatei schloss parallele Messläufe aus.
- Anzeige: Die Arc Pro 140T treibt den Bildschirm (1920 × 1200, 60 Hz), die RTX rechnet ohne Anzeige. Chrome lieferte im Leerlauf 56,8–57,1 Bilder/s, nicht 60.
- Nativ: `native-01`, danach allein, 3 Runden × S/M × beide Formen, `sprengplatz.exe <S|M> <shape> 361`. [Zusammenfassung](native-01/summary.txt), Host-Stichproben in `native-01/host.csv` (Netzbetrieb, CPU 0–51 %; fünf ruhende Node-Helferprozesse von Codex liefen mit).
- Fehlversuch: `sprengplatz-rtx-01` brach in Fall 18 ab. Die Testbedingung verlangte ein Bild mit GPU-Zeitstempel genau während der Bewegung des einen S-Körpers; bei 20 Bildern/s fiel keines hinein. Die Bedingung wurde auf „ab dem Änderungsschritt" gelockert, die Reihe vollständig wiederholt. Die Rohdaten des Abbruchs bleiben erhalten.

Lastfälle: S bei Zelle `[34,12,34]` (Überhang klein), 64 Zellen entfernt, 1 Bruchstück mit 384 Zellen. M bei `[112,31,80]` (Überhang groß), 5.000 Zellen entfernt, 54 Bruchstücke und 26 Einzelzellen, zusammen 80 Körper, die alle fallen und einschlafen.

## Ergebnis je Abnahmepunkt

| Abnahmepunkt | Ergebnis |
|---|---|
| Einzelschnitt und Granate laufen im Browser und sind sichtbar | **Erfüllt.** In allen 24 Fällen: S entfernt 64 Zellen und bewegt 1 Körper, M entfernt 5.000 Zellen und bewegt 80 Körper; Bildausschnitt ändert sich (S 5.756, M rund 11.200 Pixel). |
| Lastklasse S: kein Schritt über 16,7 ms | **Erfüllt.** 0 Schritte über 16,7 ms in allen 24 Läufen. Längster Schritt 5,5–11,4 ms. |
| Lastklasse M: Messwerte berichtet | **Berichtet**, Tabelle unten. Die Grenze 16,7 ms wird verfehlt (längster Schritt 39–55 ms); sie ist erst in Paket 2.2 fällig. |
| Läufe mit 20 Bildern/s, Abweichung der Schrittzeiten | **Berichtet.** Mittel je Schritt weicht −2,9 bis +5,2 % ab, Mittel der schlechtesten Sekunde −10,7 bis +4,1 %. Alle acht Vergleiche liegen beim Mittel innerhalb 10 %, bei der schlechtesten Sekunde zwei knapp darunter (−10,7 % und −10,1 %, jeweils kürzer gedrosselt). |
| Zeit vom Simulationsschritt bis zum eingereichten Bild | **Berichtet.** Ungedrosselt p95 16,1–17,4 ms; Änderungsschritt bis Submit 8,6–27,0 ms (Median), höchstens 30,1 ms, also innerhalb von 2 Bildern. Gedrosselt siehe unten, mit vier Ausreißern. |
| Vergleich WASM mit und ohne SIMD; Nachmessung Voxel-Form gegen Quaderverbund | **Berichtet**, Abschnitte unten. |

### Lastklasse M im Browser

| Bauart | Form | Drosselung | Schlechteste Sekunde Ø ms | Schritte > 16,7 ms | Längster Schritt ms | Mittel ms | Schritte/s |
|---|---|---|---|---|---|---|---|
| ohne SIMD | Quader | – | 4,66 [4,63–4,71] | 5 [4–5] | 42,5 [40,2–42,8] | 2,56 | 59,2 |
| ohne SIMD | Quader | 20 | 4,85 [4,67–5,03] | 4 [4–6] | 39,5 [39,0–40,0] | 2,61 | 59,4 |
| mit SIMD | Quader | – | 4,02 [3,99–4,15] | 3 | 40,0 [39,8–43,6] | 1,70 | 59,5 |
| mit SIMD | Quader | 20 | 4,04 [3,99–4,14] | 3 | 40,5 [39,0–43,4] | 1,73 | 59,5 |
| ohne SIMD | Voxel | – | 4,40 [4,30–4,42] | 1 | 53,5 [50,8–53,7] | 2,34 | 59,5 |
| ohne SIMD | Voxel | 20 | 3,93 [3,82–4,26] | 1 | 50,2 [47,3–50,8] | 2,28 | 59,6 |
| mit SIMD | Voxel | – | 3,10 [3,01–3,25] | 1 | 52,3 [49,5–54,8] | 1,73 | 59,5 |
| mit SIMD | Voxel | 20 | 3,23 [3,19–3,37] | 1 | 49,6 [47,5–50,2] | 1,82 | 59,6 |

Teilzeiten des Änderungsschritts im Browser (ms, ungedrosselt, Spannweite über 6 Läufe je Form): Erzeugen 3,4–5,7 · Anwenden 0,6–1,5 · Zusammenhang 10,4–14,9 · Bruchstücke bilden 2,9–5,2 (Quader) bzw. 1,2–1,4 (Voxel) · Übergabe an Rapier 6,9–7,6 · Physik 12,9–15,5 (Quader) bzw. 25,5–30,2 (Voxel).

Beim Quaderverbund folgen 16 bis 19 Schritte nach der Granate zwei bis vier weitere Schritte mit 17–27 ms, die vollständig Physik sind (Aufprall der Stücke auf der Grundfläche). Bei der Voxel-Form liegt nur der Änderungsschritt über 16,7 ms.

Die Simulation lief nach der Granate mit 59,2–59,6 statt 60 Schritten pro Sekunde: Der Worker holt nach einem überlangen Schritt die verlorene Zeit nicht nach.

### Nativ (zum Vergleich)

| Last | Form | Schlechteste Sekunde Ø ms | Längster Schritt ms | Schritte > 16,7 ms | Welt anlegen ms |
|---|---|---|---|---|---|
| S | Quader | 0,09 [0,07–0,10] | 1,34 [0,93–1,56] | 0 | 377 [370–387] |
| S | Voxel | 0,09 [0,08–0,10] | 1,55 [1,55–2,54] | 0 | 379 [377–387] |
| M | Quader | 2,85 [2,84–2,86] | 20,7 [20,7–21,8] | 2 | 380 [379–386] |
| M | Voxel | 2,73 [2,45–2,80] | 27,0 [25,6–27,7] | 1 | 379 [377–385] |

Nativer Änderungsschritt M (Runde 1): Quader 18,3 ms (Physik 3,5), Voxel 26,9 ms (Physik 12,4).

### SIMD

Vergleich der Mediane, mit gegen ohne SIMD (`+simd128`; Rapier 0.36.0 aus den R03-Quellen kennt kein Feature `simd-stable`, sein Vier-Lane-Pfad über `wide` ist immer aktiv):

| Last | Form | Drosselung | Mittel je Schritt | Schlechteste Sekunde | Längster Schritt |
|---|---|---|---|---|---|
| M | Quader | – | −33 % | −14 % | −6 % |
| M | Quader | 20 | −34 % | −17 % | +3 % |
| M | Voxel | – | −26 % | −30 % | −2 % |
| M | Voxel | 20 | −20 % | −18 % | −1 % |
| S | beide | beide | −1 bis −12 % | −6 bis +6 % | +18 bis +32 % |

SIMD verkürzt bei M die laufenden Physikschritte deutlich, den Änderungsschritt kaum. Bei S sind die Werte unter 0,3 ms im Mittel; die Änderung des längsten Schritts betrifft Einzelwerte von 6–11 ms.

### Nachmessung Voxel-Form gegen Quaderverbund (mit SIMD, ungedrosselt)

| Größe | Quader | Voxel |
|---|---|---|
| Schlechteste Sekunde Ø | 4,02 ms | 3,10 ms |
| Mittel je Schritt | 1,70 ms | 1,73 ms |
| Längster Schritt (Änderungsschritt) | 40,0 ms | 52,3 ms |
| Schritte > 16,7 ms | 3 | 1 |
| Physik im Änderungsschritt | 12,9–14,7 ms | 25,5–27,9 ms |

Kein klarer Sieger, wie in V2: Der Quaderverbund hat den kürzeren Änderungsschritt, die Voxel-Form die niedrigere schlechteste Sekunde und nur einen Schritt über der Grenze, weil die Aufprallschritte billiger sind. Welche Form für Paket 2.2 günstiger ist, hängt davon ab, ob die gestaffelte Freigabe den Kontakt beim Einfügen (zugunsten Voxel) oder den Aufprall (zugunsten Quader) besser verteilt. D2 bleibt bis zur Entscheidung des Eigentümers unverändert.

### Darstellung und Licht (RTX PRO 500, 1920 × 1080)

| Fall | GPU-Bild p95 | davon Licht und Compose p95 |
|---|---|---|
| ungedrosselt, S | 1,25–1,35 ms | 0,74–0,75 ms |
| ungedrosselt, M (80 bewegte Körper) | 3,03–3,06 ms | 2,42–2,53 ms |
| 20 Bilder/s, M | 11,5–18,9 ms (Median der Runden) | 5,9–10,1 ms |

Ungedrosselt hält das Licht die Grenze von 4 ms. Mit 20 Bildern/s steigen dieselben GPU-Zeiten auf das Drei- bis Sechsfache.

Änderungsschritt bis eingereichtes Bild bei 20 Bildern/s: Median je Fall 32–60 ms. In 20 von 24 Ereignissen lag der Submit bei höchstens 65 ms und der GPU-Abschluss bei höchstens 84 ms, also 1–2 Bilder zu je 50 ms. Vier Ereignisse lagen bei 375–503 ms: zweimal M ohne SIMD mit Voxel-Form (Submit 376 und 473 ms), zweimal S mit SIMD (Submit 33 und 51 ms, GPU-Abschluss 501 und 504 ms).

## Gemessen und vermutet

Gemessen ist alles in den Tabellen oben, mit Quellen in den Rohdaten.

Vermutet, nicht belegt:

- Die höheren GPU-Zeiten bei 20 Bildern/s kommen von abgesenkten Takten der RTX bei geringer Last (V3b sah dasselbe Muster). Takte wurden in dieser Reihe nicht erfasst.
- Die vier Ausreißer von 375–503 ms bis zum Bild bei 20 Bildern/s hängen mit der Drosselung und der Abfrage von `onSubmittedWorkDone` zusammen, nicht mit dem Kern. Die zugehörigen Schritt- und Bildzeiten wurden nicht einzeln untersucht; die Ursache ist offen.
- Der Hauptanteil des Änderungsschritts ist Rapier beim Einfügen von 80 sich berührenden Körpern (Physik 13–30 ms) und die Zusammenhangsprüfung (10–15 ms). Das deckt sich mit V2 und ist Aufgabe der gestaffelten Freigabe in Paket 2.2.
- Leerlauf-Bildrate 56,8 statt 60 Bilder/s: vermutlich Folge der Ausgabe über die Arc bei Berechnung auf der RTX.

## Abweichungen und Befunde während der Arbeit

- Der erste Browser-Entwurf rechnete den Sonnenschatten über eine Schattenkarte. Das ist nicht Verfahren 2b; er wurde vor der Messung auf Strahlen durch das Voxelraster umgestellt.
- Der erste M-Referenzpunkt lag in der Grundfläche (`[256,11,256]`, heute Fall `M-floor`). Dort lagen die Stücke in der Mulde auf; mit Voxel-Form bewegte sich keines schneller als 2,8 mm/s. M liegt deshalb am großen Überhang, wo die Stücke frei fallen.
- Beim Leeren eines internen Voxel-Teilblocks stürzte Parry ab. Der Kern baut betroffene Gelände-Collider deshalb aus der aktuellen Belegung neu auf, statt Zellen einzeln umzuschalten. Das ist im Änderungsschritt enthalten.
- Trifft eine Granate auf zu wenig Material, ergänzt der Kern nahe belegte Zellen bis 5.000. Das hält die Lastklasse fest, ist aber keine physikalische Sprengwirkung.
- Einzelzellen werden in 2.1 als dynamische Körper geführt. Partikel, Schlafen-und-Rückführen und eine Obergrenze gehören zu Paket 2.2.
- Nicht übernommen: die Übergabe-ZIPs der Spikes und die Zeilenende-Änderungen unter `spikes/wxg-07-grid-dynamics/`, die in jedem Worktree des Repositorys schon beim Auschecken entstehen. Diese vier Dateien erscheinen in `git status` weiter als geändert.

## Baubefehle

Aus der Worktree-Wurzel (Rust 1.97.1, wasm-bindgen 0.2.130 unter `C:/IFI_SourceCode/Utils/Rust`, `--locked`):

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 test         # 72/72 Referenzfälle, 4 Tests
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 native       # target/release/sprengplatz.exe
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-scalar  # -> apps/weltraum-browser/public/engine-v2/scalar/
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-simd    # -> apps/weltraum-browser/public/engine-v2/simd/
& $node engine/hestia-core/wasm-smoke.mjs scalar
& $node engine/hestia-core/wasm-smoke.mjs simd
```

WASM SHA-256 (in diesem Worktree zweimal gleich gebaut): ohne SIMD `a392482788ddf38bc5a14da86734e19b3ebefe1f487f6e3b739c7ecc2ad23120`, mit SIMD `94bfe900acd9d25b4f2121e6d69dbf580e85bd1fc62e7bb279435603d9018c6e`.

Browser, aus `apps/weltraum-browser`:

```powershell
$toolchain = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $toolchain 'node.exe'
$env:Path = "$toolchain;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
$env:WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') ci --offline --cache C:/IFI_SourceCode/Temp/Hestia/npm-reference-cache
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
# Test:      & $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
# Messreihe: & $node ./tests/engine-v2/run.mjs --tag=<neuer-tag> --repeats=3
```

Einzelheiten: [Kern](kern/STATUS.md), [Browser](browser/README.md), [Arbeitsvertrag](SCHNITTSTELLE.md).
