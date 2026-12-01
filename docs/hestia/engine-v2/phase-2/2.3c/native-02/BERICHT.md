# Paket 2.3c · Messstand nach der Zusammenführung

Stand `7f4ac819`, 30.11.2026. Alle 18 nativen Läufe endeten mit Exitcode 0. Der SHA-256-Wert der lokalen EXE stimmt mit [exe.sha256](exe.sha256) überein. Drei Läufe je Fall liefern denselben Endhash und durchgehend dieselben Schrittberichte ohne Zeitfelder. Die Zell- und Massenbilanz war in allen Läufen exakt.

| Fall | Erster Körper ab Eingriff | Längster Schritt über alle Läufe | Größtes beobachtetes Zeitminimum je Schritt |
| --- | ---: | ---: | ---: |
| Haus | 8 Schritte | 11,61 ms | 8,10 ms |
| Halle | 99 Schritte | 17,15 ms | 14,44 ms |
| Turm | 53 Schritte | 12,44 ms | 7,05 ms |
| Platte | 99 Schritte | 12,24 ms | 8,53 ms |
| M | 5 Schritte | 12,71 ms | 10,81 ms |
| Zehn Kugeln | 6 Schritte nach der ersten Kugel | 27,87 ms | 16,42 ms |

Das Zeitminimum je Schritt verwendet jeweils den schnellsten gemessenen Wert der drei zustandsgleichen Wiederholungen. Es ergibt eine Untergrenze aus den Messwerten. Bei zehn Kugeln war in Lauf 2 ein Schritt länger als 25 ms. Auf die Physik entfielen dabei 27,75 ms. Bei Schritt 432 meldete der Kern 210 wache Kontaktpaare. Von 65.232 Bruchstückzellen wurden 612 zu Partikeln (0,94 %).

Das Haus erzeugte in [native-01](../native-01/haus-r1.json) erst nach 38 Schritten einen Körper. Jetzt sind es 8 Schritte (133 ms Simulationszeit), erste Bewegung nach 9 Schritten. Ab dem Ende des ersten Ruhefensters benötigte die Halle 26 Schritte bis zur dauerhaften Ruhe. Turm, Haus und zehn Kugeln waren bereits zu diesem Zeitpunkt ruhig. Die vier Läufe blieben anschließend jeweils mindestens 739 Schritte stabil. Die maximale Eindringtiefe über alle nativen Läufe lag beim Haus bei 0,1252 m.

Halle und Platte reagieren später als in [native-01](../native-01/). Die Halle brauchte zuvor 22, die Platte 21 Schritte bis zum ersten Körper. Im aktuellen Lauf beanspruchen Stand- und Zusammenhangsprüfung die ersten 26 bzw. 25 Schritte. Danach bereitet der Kern die Collider für je 100.352 Zellen gestaffelt vor und übergibt sie atomar. Dieser Abschnitt beansprucht rund drei Viertel der Wartezeit. Die Tabelle misst Simulationsschritte ab Eingriff und enthält die Wartezeit durch das Arbeitsbudget.

## WASM und Browser

Beide `wasm-smoke.mjs`-Läufe gegen die eingecheckten Scalar- und SIMD-Artefakte bestanden. M ist in beiden Varianten nach 18 Schritten vollständig frei, die Einzelkugel nach 15. Die Platte sinkt um 0,49846 m und behält alle 100.352 Zellen ohne Bruch. Die Halle bricht in 25, der Turm in 13 Fragmente.

`paket-23c-03` endete nach Anlage des ersten Fallverzeichnisses ohne `browser.json`, `raw.json` oder Fehler in der Konsolendatei. Während der Wartephase waren fremde Chrome- und Playwright-Prozesse aktiv. Die genaue Abbruchursache ist unbelegt. Die Browser-Abnahme für Schrittzeit, Zeitlupe, Lichtruhe, Lichtbudget und den Hallenvergleich steht für `7f4ac819` aus.

## Kürzere Collider-Vorbereitung

Die Vorbereitung des großen Körpers kostete in Halle, Platte und Turm im Median je Lauf 0,19–0,25 ms je ausgelastetem Arbeitsschritt. Statt vier Arbeitseinheiten berechnet der Kern dafür eine Einheit je Zelle, solange keine Körper wach sind. Er baut weiterhin nach festem Budget auf und übergibt den fertigen Collider atomar. Für die übrige Vorbereitung bleiben die bisherigen Sätze in Kraft.

Zwei SIMD-Läufe je Stand mit Eingriff in Schritt 61. Die Halle und der Turm liefen 1.200 Schritte, die Platte 300. Die Werte zeigen die Schritte vom Eingriff bis zum ersten Körper.

| Fall | Basis `7f4ac819` | Angepasster Satz | Zeit nach Anpassung (60 Schritte/s) |
| --- | ---: | ---: | ---: |
| Halle | 99 | 49 | 817 ms |
| Platte | 99 | 49 | 817 ms |
| Turm | 53 | 28 | 467 ms |

Je Stand und Szene stimmten die Endzustandshashes beider Wiederholungen überein. Halle und Platte behielten ihren Endhash auch zwischen Basis und Anpassung. Der Turm änderte seinen Ablauf. Die Eindringtiefe blieb bei höchstens 0,039 m. Die Platte blieb ungebrochen und sank um 0,49846 m. Die Schrittzeit überschritt in den Node-Diagnosen weiterhin 25 ms. Diese Läufe messen weder den Browser-Worker noch die Zeitlupe.

Der zusätzliche SIMD-Vergleich mit dem bisherigen Build lieferte beim Haus denselben Endhash `b542af9b18078517`, bei zehn Kugeln `97e8d4372b3225dc`. Auch die Ruheschritte und die übrigen zusammengefassten Zustandszähler blieben gleich. Das Haus erreicht in diesem SIMD-Lauf die Ruhe nach genau 120 Schritten.

`build.ps1 test` bestand mit 27 Kerntests und 72/72 Referenzfällen. Nativ sowie Scalar und SIMD ließen sich bauen. `wasm-smoke.mjs` und `wasm-repeat.mjs` bestanden für beide WASM-Bauarten. M bleibt bei 18 Schritten, die Einzelkugel bei 15. Die vier Wiederholungsfälle hielten die Ruhefrist von 120 Schritten ein und blieben danach mindestens 600 Schritte stabil. Zell- und Massenbilanz waren in jedem Schritt exakt.

| WASM-Artefakt | SHA-256 |
| --- | --- |
| Scalar | `cebc35eb735c2ba81c3c3e636ba13b244a9d8d390d7909e26e2e45358fc3e8c2` |
| SIMD | `f225807cd368954e8940bdfebff62b11929aba3dbe358a8d70d24256502c2a2a` |

### Browser-Smokes nach der Anpassung

Der Browser-Build inklusive R05-Prüfung und die fünf Playwright-Fälle je GPU bestanden. Der Build enthält dieselben WASM-Hashes wie die Dateien unter `public/`. Die Adaptermeldungen bestätigen RTX (`0x2db9`) und Arc (`0x7d51`).

- Auf beiden GPUs reagierten Halle und Platte nach 49 Schritten, der Turm nach 28 und das Haus nach 8 Schritten.
- Vier aufeinanderfolgende Bildvergleiche am ruhenden Haus ergaben je GPU null geänderte Pixel. Die Lichtzeit p95 lag bei 0,54 ms auf RTX und 3,91 ms auf Arc.
- Die Smokes hatten Schritte über 25 ms. Im längsten Arc-Hausschritt lagen 94,7 der 94,8 ms in der Standprüfung. Der Eingriff bis zum ersten Körper dauerte auch dort 8 Simulationsschritte.

Rohdaten und Bilder liegen unter `apps/weltraum-browser/evidence/playwright-output/23c-collider-rtx/` sowie `23c-collider-arc/`. Die Smokes liefen bei aktiven fremden Browserprozessen. Sie prüfen Funktion und Reaktion des Builds. Die vollständige vergleichbare Messreihe bleibt offen.

### Zehn Kugeln im Browser

Beide Playwright-Läufe bestanden. Über die ersten 4.127 gemeinsamen Schritte stimmen die Kernberichte ohne Zeitfelder sowie Eingriffe und Änderungsmeldungen überein. Je GPU wurde zehn Sekunden lang bei sichtbarer Seite gemessen. Es gab in diesem Ruhefenster keine Posenänderung, keine Blockmeldung und keinen neu aufgebauten Mesh. Die vier Bildvergleiche ergaben jeweils null abweichende Pixel. Der Partikelanteil betrug 0,94 %.

| GPU | Niedrigster gemessener Zeitlupenfaktor | Schritte über 25 ms | Längster Schritt |
| --- | ---: | ---: | ---: |
| RTX | 0,767 | 18 | 75,8 ms |
| Arc | 0,717 | 30 | 37,2 ms |

Die Spitzen beider Läufe traten an verschiedenen Schritten auf. Acht Schritte lagen jedoch in beiden Läufen über 25 ms. Für diese acht Schritte lag das Maximum der jeweils niedrigeren Messung bei 35,1 ms. Jeder dieser Schritte fügte fünf Körper hinzu. Die Hauptzeit entfiel in beiden Läufen auf Rapier. Die größten Ausschläge lassen sich daher von den acht wiederholt langsamen Freigabeschritten unterscheiden. Wegen der gleichzeitig laufenden fremden Browser bleiben diese Zahlen Diagnosewerte.

Rohdaten und Ruhebildpaare liegen unter `apps/weltraum-browser/evidence/playwright-output/23c-collider-repeat-rtx/` und `23c-collider-repeat-arc/`.

## Versuch mit kleineren Freigabegruppen

GPT-6.2 Astra High prüfte eine Vierergrenze ab 1.100 wachen Kontaktpunkten. Die Vorschau verwendete im Versuch dieselben Kontakt- und Teilschrittzähler wie die anschließende Freigabe. In der SIMD-Probe gingen die Fünfergruppen oberhalb der Grenze von 36 auf null zurück. Der erste zustandsgleiche Schritt mit 1.193 Kontaktpunkten gab vier statt fünf Körper frei. Seine Physikzeit sank von 12,07 auf 10,31 ms.

Im Node-Vergleich über die ersten 1.200 Schritte der zehn Kugeln stieg die Gesamtzahl der Freigabeschritte von 121 auf 147. In beiden Wiederholungen lagen 47 dieser Schritte über 25 ms. In der Basis waren es 12. M blieb in Scalar und SIMD bei 18 Schritten, die Einzelkugel verschob sich von 15 auf 16. Die Wiederholbarkeit, die Bilanzen und die Ruheprüfung bestanden in beiden Bauarten. Der unabhängige Quellreview fand keinen Korrektheitsfehler.

Der Browser-Build und die vier Playwright-Fälle bestanden. RTX und Arc bestätigten M nach 18 Schritten und pixelgleiche Ruhefenster nach zehn Kugeln. In der Basis waren 4.127 gemeinsame Schritte zustandsgleich. Im Versuch waren es 4.109. Die Zeitwerte stammen aus Läufen bei unterschiedlicher Rechnerlast.

| Zehn Kugeln | Basis | Vierergrenze |
| --- | ---: | ---: |
| Freigabeschritte | 121 | 165 |
| Summe wacher Kontaktpunkte | 1.346.874 | 1.519.706 |
| Schritte über 25 ms in beiden Browser-Läufen | 8 | 51 |
| Größtes Zeitminimum je Schritt | 35,1 ms | 51,7 ms |
| Niedrigster Zeitlupenfaktor RTX | 0,767 | 0,150 |
| Niedrigster Zeitlupenfaktor Arc | 0,717 | 0,567 |

Die über den Lauf summierten Kontaktpunkte stiegen um 12,8 %. Das ist ein Unterschied im Simulationsverlauf. Eine kleinere Gruppe spart Arbeit an einzelnen Freigabeschritten, verlängert in diesem Versuch aber die Freigabe und erhöht die gesamte Kontaktarbeit. Der Versuch wurde zurückgenommen. Der kürzere Collider-Aufbau aus dem vorherigen Abschnitt bleibt der Stand für 2.3c. Messdaten und Bilder des Versuchs liegen unter `apps/weltraum-browser/evidence/playwright-output/23c-release-rtx/` und `23c-release-arc/`.

## Rapier-Phasenmessung (P0), Release-Profil (P2) und bit-identischer Parry-Patch

### P0-Diagnose im nativen Kern

Eine temporäre Phasenmessung in `vendor/rapier-r03/src/counters/timer.rs` (anschließend vollständig zurückgesetzt) zerlegte `physics_pipeline.step()` in `sprengplatz.exe`:

| Szene | Anteil `narrow_phase` (`contact_manifolds_voxels_voxels`) | Anteil `solver` | Anteil Solver-Graph (`grp`) | Anteil `broad_phase` |
| --- | ---: | ---: | ---: | ---: |
| Zehn Kugeln (`repeat-sphere`) | 91,9 % (3.604,5 / 3.923,4 ms; Spitzenschritt 97,7 %) | 4,1–6,8 % | 0,2–0,5 % | 0,3–0,6 % |
| Halle (atomarer Bruch, Schritt 139) | 95,0 % (14,07 / 14,44 ms) | — | — | — |
| Haus | 89,6 % | — | — | — |

Damit ist belegt, dass nicht der Solver-Graph (P7) oder die Broadphase, sondern fast ausschließlich Parrys Voxel-Voxel-Kontaktberechnung (`contact_manifolds_voxels_voxels`) die Physikspitzen verursacht.

### Umgesetzte Änderungen

1. **Release-Profil (P2) in `engine/hestia-core/Cargo.toml`:** `[profile.release]` mit `lto = "fat"` und `codegen-units = 1` ergänzt (`panic = "abort"` bewusst weggelassen, damit `cargo test --release` mit `#[should_panic]`-Test weiter besteht). `Cargo.lock`, `package.json` und `package-lock.json` blieben bytegleich.
2. **Bit-identischer Parry-Patch (D6):** [parry3d-voxels-narrow-phase.patch](../../../../../../engine/hestia-core/vendor/parry3d-voxels-narrow-phase.patch), dokumentiert in [PATCHES.md](../../../../../../engine/hestia-core/vendor/PATCHES.md) (`git apply --check --reverse` bestanden). Kernpunkte: einmaliges `domain()` je Voxel-Paar, Einzel-Chunk-Schnellpfad ohne BVH-Durchlauf in `for_each_voxel_in_range` mit `VoxelState`-Vorfilterung vor `VoxelData`-Erzeugung bei exakter `(lx, ly, lz)`- und Multi-Chunk-BVH-Reihenfolge, direkter Aufruf von `contact_manifold_cuboid_cuboid` statt `dyn Shape`-Dispatch, Stack-`ArrayVec<_, 8>` statt Heap-`Vec::clone`, AABB-Vorprüfung und Distanz-Cache bei der Punktfilterung, vollständige Beibehaltung beider Schleifenrichtungen (Loop 1 + Loop 2).

| Artefakt | Größe | SHA-256 |
| --- | ---: | --- |
| Scalar (`public/` = `dist/`) | 2.806.398 B | `b32e6377c2bf46474be62a2453ce5e955a7087e048f431470a9bc2d8b6265a16` |
| SIMD (`public/` = `dist/`) | 2.926.438 B | `351686edbd22e9b4dea18dd69a40d50c620b7f8d489345223879ff39aca2f144` |
| Native `sprengplatz.exe` | 3.019.776 B | `30e66710b019eb17c9e6f1d91a9f575ebf5dadb23b82cf56439edd85bd536bd9` |

### Verifikation im Kern, in Node-WASM und nativ

- `build.ps1 test`: 27 Kerntests und 72/72 Referenzfälle bestanden (7,66 s statt zuvor 17,30 s); `build.ps1 native`, `wasm-scalar`, `wasm-simd` bestanden mit `--locked`.
- `wasm-smoke.mjs` Scalar und SIMD bestanden: M frei in 18 Schritten, Einzelkugel in 15, Halle 25 Fragmente / 3,999 m, Turm 13 Fragmente / 90,0°, Platte −0,4985 m ohne Bruch.
- **Bit-Identität in allen 4 Wiederholungsfällen (`wasm-repeat.mjs` SIMD + nativ `sprengplatz.exe <fall> repeat`):** Endzustandshashes unverändert gegenüber dem Stand vor der Optimierung (`halle` SIMD `c501a47e6b2d5ad7` / nativ `e18033786fd4f447`, `turm` `844594df491d91d8` / `313a0e977674787d`, `haus` `b542af9b18078517` / `8e2987a0be601a5c`, `repeat-sphere` `97e8d4372b3225dc` / `ccb786e1b6365974`). Alle 4 Fälle in SIMD und Scalar mit **0 Schritten über 25 ms**, 0 Weckwellen, Ruhefrist ≤ 120 Schritte, mindestens 925 stabilen Folgeschritten und exakter Zell-/Massenbilanz.
- **3×-Min-A/B-Benchmark (Node WASM-SIMD, zustandsgleich):**
  - `repeat-sphere` (1.400 Schritte): `sumTot` 4.836,2 → 3.126,7 ms (−35,3 %), `sumPhys` 3.832,1 → 2.369,4 ms (−38,2 %), `maxTot` 27,38 → 14,76 ms (−46,1 %), `maxPhys` 22,98 → 12,61 ms (−45,1 %), Schritte > 25 ms: 2 → 0, Schritte > 16,7 ms: 41 → 0.
  - `halle` (280 Schritte): `sumPhys` 99,3 → 34,1 ms (−65,7 %), `maxPhys` 15,57 → 5,43 ms (−65,1 %).
  - `haus` (600 Schritte): `sumPhys` 1.902,7 → 1.055,8 ms (−44,5 %), `maxPhys` 15,11 → 6,67 ms (−55,9 %).
- `wasm-calibrate.mjs simd haufen200 900 6 probe`: längster Schritt 11,50 ms (`0` über 25 ms), 200 Körper, `overWall=0`, `throughWall=0`, `throughFloor=0`, `balanceErrorSteps=0`, `retirementWakeWaves=0`, Höhe 4,177 m.

### Browser-Prüfung auf RTX und Arc (`23c-opt-rtx`, `23c-opt-arc`)

`npm run build` inkl. R05-Prüfung (`dist/`-WASM hashgleich mit `public/`), `tests/unit/engineV2LightBounds.test.ts` (1/1) sowie je 7 Playwright-Fälle auf RTX (`0x2db9`) und Arc (`0x7d51`) bestanden unter der Messsperre `.hestia-engine-v2-2.1-measure.lock`. Host-Hintergrundlast während des Laufs: 38,7 % vorher, 38,2 % nachher (überwiegend zwei fremde `python`-Prozesse; trotzdem Diagnose- und kein ruhiger Abnahmelauf unter 15 %).

| Fall (Browser SIMD) | Vorher (`23c-collider*`) RTX / Arc > 25 ms | Nachher (`23c-opt*`) RTX / Arc > 25 ms | Vorher Max-Schritt RTX / Arc | Nachher Max-Schritt RTX / Arc | Vorher Min-Zeitlupe RTX / Arc | Nachher Min-Zeitlupe RTX / Arc |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Zehn Kugeln (`repeat-sphere`) | 18 / 30 (8 beide) | **0 / 0 (0 beide)** | 75,8 / 37,2 ms (`maxMin` 35,1 ms) | **18,7 / 18,2 ms (`maxMin` 18,1 ms)** | 0,767 / 0,717 | **0,983 / 0,983** |
| Halle (atomarer 25-Frag.-Bruch) | 4 / 3 (Bruch 33,8 / 25,0 ms) | **0 / 0 (Bruch 10,2 / 10,8 ms)** | 45,5 / 41,8 ms | **14,9 / 16,8 ms** | 0,833 / 0,850 | **0,983 / 0,983** |
| Haus | 11 / 4 | **0 / 0** | 39,7 / 94,8 ms | **22,2 / 20,3 ms** | 0,617 / 0,667 | **0,983 / 0,983** |
| Turm | 0 / 1 | **0 / 0** | 19,8 / 28,0 ms | **14,2 / 15,5 ms** | 0,950 / 0,833 | **0,983 / 0,983** |
| Platte | 2 / 1 | **0 / 0** | 61,6 / 32,4 ms | **19,8 / 20,4 ms** | 0,800 / 0,917 | **0,983 / 0,983** |
| Granate (M) | — | **0 / 0** | — | **17,2 / 21,8 ms** | — | **0,983 / 0,983** |

- **Zustandstreue im Browser:** Bei `repeat-sphere` stimmen alle 4.169 gemeinsamen Schrittberichte (ohne Zeitfelder und zeitgestempelte `restPoseDelta`) bitgenau mit dem vorherigen Stand `23c-collider-repeat-rtx` überein (121 Freigabeschritte, 1.346.874 wache Kontaktpunkte, 0,94 % Partikelanteil, 0 Weckwellen); RTX und Arc sind über alle 4.160 gemeinsamen Schritte identisch. Die Summe der Physikzeit fiel auf RTX von 5.309,3 auf 2.926,3 ms (−44,9 %) und auf Arc von 5.415,6 auf 2.939,2 ms (−45,7 %). Im 10-Sekunden-Ruhefenster gab es je GPU 0 Posenänderungen, 0 Blockmeldungen, 0 Mesh-Neubauten und 0 geänderte Pixel über 4 Bildvergleiche.
- **Reaktionszeiten und Bilanzen:** M ist auf beiden GPUs nach 18 Schritten vollständig frei (+5 erster Körper, +17 letzte Freigabe); Halle und Platte reagieren nach 49, Turm nach 28, Haus nach 8 Schritten. Maximale Eindringtiefe über alle Fälle 0,1255 m (Haus; Grenze 0,25 m).
- **Lichtruhe Haus:** Auf beiden GPUs 0 geänderte Pixel in 4 Bildvergleichen; GPU-Lichtzeit p95 lag bei 0,539 ms auf RTX und 2,892 ms auf Arc.
- Rohdaten und Bilder liegen unter `apps/weltraum-browser/evidence/playwright-output/23c-opt-rtx/` und `23c-opt-arc/`. Die vollständige 64-Lauf-Abnahme (`run.mjs`) bei ruhigem Host (< 15 % Hintergrundlast) steht noch aus.
