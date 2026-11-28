# Paket 2.2 · Gestaffelte Freigabe und Überlastregel · Bericht

Stand: 28.11.2026 · Branch `feature/hestia-engine-v2-phase-2-2` · Messcommit `7c9bb512` · Laptop (Core Ultra 7 255H, RTX PRO 500, Arc Pro 140T), Netzbetrieb.

## Was gebaut ist

- **Freigabewarteschlange** (`engine/hestia-core`): Direkt entfernte Zellen und die betroffenen Gelände-Collider ändern sich im Änderungsschritt. Abgetrennte Teile bleiben Gelände, bis sie freigegeben werden. Pro Schritt werden höchstens ein Körper und vier Partikel freigegeben. Zusammenhang und Bruchplanung laufen mit einem Zeitbudget von 3,5 ms je Schritt weiter, das bei wenig Spielraum zur Grenze von 16,7 ms schrumpft. Die Besitzregel (jede Zelle hat genau einen Besitzer) prüft ein Test.
- **Kugelexplosion** `submit_sphere(x,y,z,radius,impulse)`: entfernt genau die belegten Zellen in der Kugel, ohne Auffüllen. Bruchstücke bekommen radial bis 2 m/s, linear abnehmend bis 4 Zellen hinter dem Rand. Messfall: Radius 14 Zellen (1,75 m) an `[112,31,80]`, 4.992 Zellen entfernt, 45 Körper, 38 Partikelgruppen. Die feste Lastklasse M (Granate, 5.000 Zellen) bleibt eigener Messfall, mit 52 Körpern und 28 Partikelgruppen.
- **Trümmerregeln:** Teile unter 8 Zellen werden reine Darstellungspartikel. Ruhende Körper schlafen. Nach 120 Schlafschritten wird ein Körper wieder Gelände, wenn seine Zellen eindeutig auf freie, gestützte Rasterzellen fallen. Die Obergrenze vorhandener Körper liegt bei 96 im Sprengplatz und 200 im Haufen.
- **Überlast- und Zeitregel (Worker):** Nach einem überlangen Schritt wird **keine Zeit nachgeholt**. Die Simulation läuft kurz langsamer als Echtzeit. Die Untergrenze ist Faktor 0,5 (30 Schritte je Sekunde). Begründung: Nachholen legt zusätzliche Schritte in ein ohnehin volles Zeitfenster. Bei Lasten wie dem V2-Haufen (schlechteste Sekunde 17–22 ms je Schritt) könnte die Simulation dann nicht mehr aufholen und verdrängt dabei die Darstellung. In 2.1 kostete der Verzicht auf Nachholen 0,4–0,8 Schritte pro Sekunde.
- **Haufen** `/?engineV2=haufen`: 200 unregelmäßige Bruchstücke aus dem Bruchmuster fallen in eine geschlossene Mulde (12 × 12 m, Wände 8 m hoch und 1 m stark, CCD aktiv). Der Kern zählt Austritte über die Wand, durch die Wand und durch den Boden getrennt.
- **Parry-Absturz:** Der Test `pinned_parry_panics_when_two_internal_chunks_are_emptied` leert über `set_voxel` zwei interne 8³-Teilblöcke und erwartet den Absturz `Bvh::remove: key not present` der archivierten Parry-Version. Ändert sich Parry, schlägt der Test an. Der Kern baut die Blöcke weiter neu auf.
- **Vorgabe** `shape=voxels` (D2 geändert). Die bisherige Hestia-Ansicht, `/` und `?surfaceLab=1` starten unverändert, belegt durch Bildschirmfotos unter `browser/smoke-rtx-aktuell/`. `package.json` und `package-lock.json` sind unverändert, per SHA-256 geprüft. Das R05-WASM des alten Pfads hat weiter `f26e8ca8…`.

| Kugelexplosion vorher | Kugelexplosion nachher | Haufen nach 30 s |
|---|---|---|
| ![vorher](explosion-vorher.png) | ![nachher](explosion-nachher.png) | ![Haufen](haufen.png) |

Die Bilder stammen aus Messlauf `phase-22-01`, Runde 1, RTX, Voxel-Form, ungedrosselt, 1920 × 1080. Die Körper sind orange eingefärbt.

## Messaufbau

- **Browser** `phase-22-01`: 28.11.2026 18:18–18:53 UTC, 3 Runden × 30 Fälle in versetzter Reihenfolge, jeder Fall in frischem sichtbarem Chrome 158. Die Fälle umfassen Kugel, M und Haufen, beide Formen, alle mit SIMD, ungedrosselt und mit 20 Bildern/s, auf RTX PRO 500 und Arc Pro 140T. Dazu kommt je Szene und Grafikkarte der Fall Voxel/20 Bilder/s mit `present=every-vsync`. Jeder Fall prüft den Adapter gegen DXGI; alle 90 Fälle waren gültig. Netzbetrieb, Prozessliste und CPU-Last wurden vor, während und nach jedem Fall erfasst; ein Netzwächter prüfte alle 500 ms; eine Sperrdatei verhinderte parallele Messläufe. Werte unten als Median [Min–Max] über 3 Runden. [Rohdaten](phase-22-01/raw.json)
- **Nativ** `native-01`: vorher und allein, 3 Runden × 6 Fälle. Netzbetrieb in allen 36 Stichproben, kein Chrome-, Cargo- oder Rustc-Prozess, CPU 0–40 %. [Zusammenfassung](native-01/summary.txt)
- Ausgewertet werden je Änderung die Schritte ab dem Änderungsschritt; beim Haufen der ganze Lauf von 30 s.

## Ergebnis je Abnahmepunkt

| Abnahmepunkt | Ergebnis |
|---|---|
| M und Kugelexplosion ohne Schritt über 16,7 ms im Browser | **Erfüllt mit Voxel-Form** (Vorgabe): 0 Schritte über 16,7 ms in allen 30 Läufen (beide Grafikkarten, ungedrosselt, 20 Bilder/s, Blit). Längster Schritt 6,4–14,0 ms. **Mit Quaderverbund verfehlt:** Kugel 3–12 Schritte über 16,7 ms (längster 19,7–25,9 ms), M in einem von 12 Läufen 2 Schritte. |
| Haufen mit stabiler Bildrate | **Ungedrosselt erfüllt:** 55,8–56,7 Bilder/s auf beiden Grafikkarten (Leerlauf-Takt der Anzeige 56,5). In 3 von 12 Läufen gab es eine einzelne Lücke von 409–433 ms rund 0,43 s nach dem Start. **Bei 20 Bildern/s ohne Blit nicht erfüllt:** 6–21 Lücken von 400–520 ms je Lauf. Mit Blit (`present=every-vsync`) 0–2 Lücken je Lauf: auf der Arc keine, auf der RTX je eine rund 0,5 s nach dem Start und in einem Lauf eine weitere nach 18,8 s (531 ms). |
| Dokumentierte Obergrenze aktiver Körper | **Festgelegt:** 200 im Haufen, 96 im Sprengplatz. Mit Voxel-Form trug das Budget alle 200 Körper, davon höchstens 163 gleichzeitig bewegt: schlechteste Sekunde 8,2–8,4 ms je Schritt, längster Schritt 11,6–14,9 ms, kein Schritt über 16,7 ms. Wo das Budget reißt, ist **nicht gemessen**, weil die Last über 163 bewegte Körper nicht hinausging. |
| Dokumentierter Zeitlupenfaktor | **Festgelegt:** Untergrenze 0,5. **Gemessen:** Voxel-Form in allen Läufen mindestens 0,967 in der schlechtesten Sekunde (Mittel 0,999–1,000). Quaderverbund mindestens 0,883 (Kugel, Arc). Die Untergrenze wurde nie erreicht. |
| Kein Körper verlässt die geschlossene Mulde | **Erfüllt:** 0 über die Wand, 0 durch die Wand, 0 durch den Boden in allen 30 Haufen-Läufen im Browser und 6 nativen Läufen. Wandhöhe 8 m; der fertige Haufen ist 4,18 m (Voxel) bzw. 3,93 m (Quader) hoch. |
| Änderung bei 20 Bildern/s nach höchstens 2 Bildern sichtbar | **Erfüllt, gezählt in Bildern:** In allen 60 gedrosselten Läufen lag die Änderung im 1. oder 2. eingereichten Bild, nach 30–76 ms. Einschränkung: Die Pausen von 400–520 ms (nächster Abschnitt) treten im selben Lauf zu anderen Zeitpunkten auf. Fällt eine Änderung in so eine Pause, bleibt es zwar beim 2. Bild, aber zeitlich kommt sie zu spät. Mit Blit gibt es diese Pausen in Kugel und M nicht mehr. |
| Entscheidung Voxel-Form oder Quaderverbund | **Voxel-Form**, Zahlen unten. |

### Lastfälle im Browser (SIMD, ungedrosselt)

| Grafikkarte | Fall | Form | Schritte > 16,7 ms | Längster ms | Schlechteste Sekunde Ø ms | Bewegte Körper max. |
|---|---|---|---|---|---|---|
| RTX | Kugel | Voxel | 0 | 9,4 [9,3–10,7] | 5,41 | 37 |
| RTX | Kugel | Quader | 5 [5–7] | 20,7 [20,0–21,7] | 10,62 | 38 |
| RTX | M | Voxel | 0 | 6,9 [6,4–7,6] | 3,84 | 45 |
| RTX | M | Quader | 0 [0–2] | 13,5 [13,2–20,2] | 6,65 | 48 |
| RTX | Haufen | Voxel | 0 | 12,1 [11,7–12,5] | 8,37 | 163 |
| RTX | Haufen | Quader | 0 [0–1] | 14,5 [14,1–17,4] | 10,79 | 163 |
| Arc | Kugel | Voxel | 0 | 10,6 [9,0–12,3] | 5,40 | 37 |
| Arc | Kugel | Quader | 10 [9–12] | 22,0 [21,8–22,3] | 11,00 | 40 |
| Arc | M | Voxel | 0 | 8,1 [6,7–8,1] | 3,97 | 45 |
| Arc | M | Quader | 0 | 14,5 [14,0–14,5] | 6,20 | 48 |
| Arc | Haufen | Voxel | 0 | 11,7 [10,9–12,7] | 8,42 | 163 |
| Arc | Haufen | Quader | 0 | 14,5 [13,6–16,4] | 10,70 | 163 |

Nativ (Voxel / Quader): Kugel längster Schritt 8,9 / 18,7 ms, mit 0 / 3–4 Schritten über 16,7 ms. M 6,9 / 11,6 ms. Haufen 11,7 / 13,1 ms. Schlechteste Sekunde im Haufen 7,30 / 8,04 ms.

Freigabedauer bei der Staffelung: Die 52 Körper von M wurden in den Schritten 64–115 freigegeben, die 45 der Kugel in den Schritten 65–112. Bis zur Freigabe hängen sie noch als Gelände, längstens rund 0,8 s nach dem Klick. Der Haufen wirft seine 200 Körper über die Schritte 1–503 (8,4 s) ein.

### Entscheidung Voxel-Form gegen Quaderverbund

| Größe (Browser, SIMD, ungedrosselt) | Voxel | Quader |
|---|---|---|
| Kugel: Schritte über 16,7 ms | 0 | 5–12 |
| Kugel: schlechteste Sekunde | 5,4 ms | 10,6–11,0 ms |
| M: längster Schritt | 6,4–8,1 ms | 13,2–20,2 ms |
| Haufen: schlechteste Sekunde | 8,2–8,4 ms | 10,3–10,8 ms |
| Haufen: wache Körper nach 30 s | 0 | 199 (2–19 bewegt) |
| Mittel je Schritt (alle Fälle) | 1,2–1,8 ms | 2,2–3,0 ms |

Die Voxel-Form ist in jedem Fall schneller. Mit Quaderverbund verfehlt die Kugel die Abnahme, und der Haufen kommt im Browser nicht zur Ruhe; nativ schläft er dagegen nach rund 800 Schritten ein. **Empfehlung:** Bruchstücke endgültig als Voxel-Form. Der Haufen ist jetzt mit SIMD in beiden Formen gemessen, damit ist die Bedingung des Eigentümers für den Schalter `shape` erfüllt. Ob der Schalter entfernt wird, entscheidet der Eigentümer; in diesem Paket ist er noch vorhanden.

### Drosselung auf 20 Bilder/s

Schrittzeiten gedrosselt gegen ungedrosselt (Mediane): Mit Voxel-Form liegt das Mittel je Schritt bei −8,0 bis +9,8 % und die schlechteste Sekunde bei −2,6 bis +6,6 %, also innerhalb von 10 %. Mit Quaderverbund liegt das Mittel bei −10,9 bis +11,4 % (Kugel auf der Arc, Haufen auf der Arc) und die schlechteste Sekunde bei −6,5 bis +2,2 %.

### Die Bildpausen bei 20 Bildern/s (Auftrag c)

**Gemessen:**
- Die Pausen treten auf der RTX und auf der Arc auf, mit 400–520 ms Länge. Die vier Fälle aus 2.1 teilen sich in zwei späte Submits und zwei späte Abschlüsse der GPU-Warteschlange.
- Der Chrome-Trace zeigt: Chromes GPU-Hauptthread blockiert in `DXGISwapChainImageBacking::Present` (441 und 419 ms). Währenddessen laufen VSync und Worker weiter, und Worker-Nachrichten kommen nach weniger als 1 ms an. Der Renderer bekommt aber keine BeginFrames und damit keine `requestAnimationFrame`-Aufrufe.
- Folgendes ist ausgeschlossen: Energiezustand der RTX (Pausen auch bei P4 und 2.220 MHz), Zeitstempel-Abfrage (Pause auch ohne `mapAsync`), Pipeline-Aufbau (alle Pipelines vor dem ersten Bild fertig) und Pufferanlage (höchstens 0,4 ms). Eine Timer-Drossel, Läufe ohne Körper und Partikel und ein Pufferpool änderten nichts.
- Ohne DirectComposition blockierte stattdessen `Present1` bis 467 ms.
- Ungedrosselt war die längste Lücke 25 ms. Bringt der Renderer bei 20 Bildern/s in jedem Monitortakt das letzte Bild erneut auf den Canvas (Blit), verschwinden die Pausen bei Kugel und M (längste Lücke 56–64 ms). Beim Haufen bleiben auf der RTX 1–2 Lücken je Lauf, meist rund 0,5 s nach dem Start.

**Vermutet:** Chrome bzw. DWM wartet bei seltenem Präsentieren an einer internen Bildwechsel-Synchronisation. Worauf genau, ist offen.

**Folge:** Die Ursache liegt nicht in Kern oder Worker. Der Blit ist eine mögliche Produktregel („bei langsamer Darstellung das letzte Bild je Monitortakt erneut präsentieren“). Er ist als `present=every-vsync` zuschaltbar, aber **nicht Vorgabe**. Ob er Vorgabe wird, entscheidet der Eigentümer.

### Grafikkartenzeit (1920 × 1080, SIMD)

| Fall | RTX Bild p95 / Licht p95 | Arc Bild p95 / Licht p95 |
|---|---|---|
| Kugel, Voxel, ungedrosselt | 1,84 / 1,21 ms | 9,35 / 5,20 ms |
| M, Voxel, ungedrosselt | 3,02 / 2,49 ms | 8,92 / 6,25 ms |
| Haufen, Voxel, ungedrosselt | 11,11 / 10,84 ms | 12,56 / 11,65 ms |
| Haufen, Voxel, 20 Bilder/s | 13,84 / 12,28 ms | 23,24 / 22,10 ms |

Bei Kugel und M bleibt das Licht ungedrosselt unter der Grenze (RTX unter 4 ms, Arc unter 8 ms). **Beim Haufen mit 200 Körpern überschreitet das Licht die Grenze deutlich**, auf der RTX fast um das Dreifache. Gedrosselt steigen die GPU-Zeiten weiter.

## Gemessen und vermutet

Gemessen ist alles in den Tabellen und im Abschnitt „Gemessen“ zu den Bildpausen, mit Quellen in den Rohdaten.

Vermutet, nicht belegt:

- Die Lichtkosten im Haufen wachsen mit der Zahl der Körper, weil jeder Strahl die Körper-AABBs einzeln prüft. Die Kosten des Licht-Shaders sind nicht nach Körperzahl aufgeschlüsselt. Das ist der offene Punkt „Licht bei vielen bewegten Körpern“ für Phase 3.
- Dass der Quaderverbund-Haufen im Browser wach bleibt und nativ einschläft, kommt von kleinen Unterschieden zwischen WASM und nativer Fließkommarechnung in einem knapp stabilen Stapel. Nicht untersucht.
- Die höheren GPU-Zeiten bei 20 Bildern/s kommen von abgesenkten Takten (wie in V3b und 2.1).
- Die einzelne Lücke von rund 430 ms kurz nach dem Start des Haufens hängt mit dem Anlauf (Einwurf, erste Körper) zusammen. Nicht untersucht.

## Offen für den Eigentümer

1. Schalter `shape` entfernen und Voxel-Form festschreiben?
2. Blit bei gedrosselter Darstellung (`present=every-vsync`) zur Vorgabe machen?
3. Die tragbare Zahl bewegter Körper oberhalb von 163 ist nicht ermittelt; dafür bräuchte es eine Szene mit mehr als 200 gleichzeitig bewegten Körpern.
4. Das Licht verfehlt beim Haufen die Grenze auf beiden Grafikkarten.

## Baubefehle

Aus der Worktree-Wurzel (Rust 1.97.1, wasm-bindgen 0.2.130 unter `C:/IFI_SourceCode/Utils/Rust`, `--locked`):

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 test         # 72/72 Referenzfälle, 6 Tests
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 native
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-scalar
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-simd
& $node engine/hestia-core/wasm-smoke.mjs simd voxels
```

WASM SHA-256 (im Controller-Lauf erneut gleich gebaut): ohne SIMD `fef787d949425b7fbae6b7bb3fe6e3bbbfbf0577e73e88da85589da30ab7d6f2`, mit SIMD `748ecc73bfc6d28e97390af0d6cbfaa8997c21d5be7dcec4f837e0fac06fd6fb`.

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
# Adressen: http://127.0.0.1:5188/?engineV2=sprengplatz   http://127.0.0.1:5188/?engineV2=haufen
# Test:      & $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
# Messreihe: & $node ./tests/engine-v2/run.mjs --tag=<neuer-tag> --repeats=3
```

Nativ: `engine/hestia-core/target/release/sprengplatz.exe <M|sphere|haufen> <voxels|compound> <schritte> [körperlimit]`.

Einzelheiten: [Kern](kern/STATUS.md), [Browser](browser/README.md), [Bildpausen](browser/BILDPAUSEN.md), [Arbeitsvertrag](SCHNITTSTELLE.md).
