# Paket 3.3 · Stadtblock

**Die sieben festen Fälle sind im sichtbaren Chrome auf der AMD Radeon RX 7900 XTX abgenommen.** 28 Messläufe mit 21.364 bilanzierten Kernschritten, 1.121 WebGPU-Zeitstempeln und 140 Bildern. Die Wiederholungen jeder WASM-Bauart haben dieselben Endprüfsummen. [RX-Messung](#rx-messung-am-1-dezember-2026)

## Berichtigung zum Stand fa771297

Die damalige Ladeprüfung konnte eine Stadt mit gelösten Flächen akzeptieren. Sie prüfte Schwerpunkt, ungestützte Zellen und eine zusätzliche Gruppenregel. Die Aussage „Standregel bestanden“ im früheren Bericht war deshalb falsch. Laut nativem Befund des Planers war die vom Vorlagenstoff geerbte Kraglänge von 1 m für Holz die Ursache des ursprünglichen Fehlers. Der vollständige Stoffeintrag für Holz verwendet jetzt die vorgegebenen 3 m. Alle sechs Stadtstoffe haben eigene Spielwerte. Die Geometrie, die alten Stoffeinträge und die Logik in `stability.rs` blieben gleich.

Der damalige Greiferversuch bewegte fünf separat aufgebaute Körper. Seine Bildfolgen und Messwerte dokumentieren diesen Zusatzversuch. Fall 5 verlangte die Reaktion des Containerstapels im Stadtblock auf einen Eingriff im Kern.

## Ladeprüfung und Ruhelauf

Der Import verwendet die gelieferten Stoffnamen und Geländerollen. Die Welt wird mit `settle = false` aufgebaut. Schon eine gelöste Fläche oder eine ungestützte Zelle verhindert den Start. Für S01 waren beide Zähler null. Jede Messung umfasst 120 reguläre Kernschritte mit 2.946.022 Geländezellen, null Körpern, null Partikeln und null gelösten Zellen in jedem Schritt.

| Ausführung | Aufbau Lauf 1 / 2 | Erfasster Speicher | Zustandsprüfsumme nach Schritt 120, beide Läufe |
|---|---:|---:|---|
| Nativ, Release | 830 / 745 ms | 45.305.856 Byte | `6f76970cfcf45fd7` |
| WASM Scalar, Node | 1.135 / 1.310 ms | 51.314.688 Byte | `6f76970cfcf45fd7` |
| WASM SIMD, Node | 1.060 / 995 ms | 51.314.688 Byte | `6f76970cfcf45fd7` |

Nativ ist der beobachtete Spitzenwert des Windows-Arbeitssatzes im eigenen Testprozess angegeben. Bei WASM ist es die Größe des linearen Speichers nach dem Ruhelauf. Die Aufbauzeit umfasst den Aufruf des Weltkonstruktors. [Native Rohdaten](nachpruefung/s01-nativ.txt) · [WASM-Rohdaten](nachpruefung/s01-ruhe.ndjson)

Die native Release-Suite bestand mit 52 Bibliotheks- und drei Integrationstests. Der Lauf `node engine/hestia-core/wasm-city.mjs` prüft beide neuen Stadtmodule. Alle acht historischen Replay-Endprüfsummen für Halle, Turm, Haus und wiederholten Kugelabtrag stimmen mit dem bisherigen Stand überein. Je Fall und Variante liefen zwei Wiederholungen mit identischen Schrittdaten. Die strikte Gleichheit der historischen Replay-Metadaten schlägt beim Vergleich der Materialversion fehl. Die neuen Werte ändern den Hash der Stoffdatei von `5ac004c466f38062` auf `b5e1e31ca5d9c56b`. [Replay-Vergleich](nachpruefung/s01-replays.json)

## Stadtansicht im sichtbaren Chrome

Unter `/?engineV2=stadtblock` lädt der Worker die Welt und liefert Belegung und Stoffe mit `take_changes()` an den Renderer. Während der Ansicht bleibt die Welt im Worker und läuft in festen Simulationsschritten weiter. Die freie Kamera ist währenddessen bedienbar. Das Messprotokoll hält die ersten 120 Schritte fest. Der separate Greiferversuch ist über `&greifer=1` erreichbar.

Im sichtbaren Chrome bestanden Stadtstart, Kamerawechsel und Kamerabewegung jeweils mit Scalar und SIMD. Beide Läufe meldeten die AMD Radeon RX 7900 XTX (`0x744c`) und 2.946.022 Zellen. Die drei Browserprüfungen für den Stadtstart und das optionale Exponat einschließlich Schatten bestanden ebenfalls. [Startbild Scalar](browser/s01-start-scalar/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.png) · [Startbild SIMD](browser/s01-start-simd/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.png) · [Adapter und Zellzahl](browser/s01-start-simd/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.json)

### Fortlaufende Welt im sichtbaren Chrome

Vier unabhängige Starts auf der RX 7900 XTX durchliefen je 120 geprüfte Ruheschritte mit exakt 2.946.022 Geländezellen. Die Prüfsumme in Schritt 120 war in jedem Lauf `6f76970cfcf45fd7`. Anschließend bestätigte der gerenderte Schritt, dass die Welt auch nach Ende des Messfensters weiterlief.

| Variante und Lauf | Gesamt p95 / max. (ms) | Physik p95 / max. (ms) | Gerenderter Schritt beim Abschluss | Rohdaten |
|---|---:|---:|---:|---|
| Scalar 1 | 0,1 / 2,3 | 0,1 / 0,1 | 122 | [Einzelschritte](browser/s01-live-scalar/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.json) |
| Scalar 2 | 0,1 / 2,8 | 0,1 / 0,1 | 121 | [Einzelschritte](browser/s01-live-scalar/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg-repeat1/stadtansicht.json) |
| SIMD 1 | 0,1 / 3,2 | 0,1 / 0,4 | 121 | [Einzelschritte](browser/s01-live-simd/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.json) |
| SIMD 2 | 0,2 / 2,6 | 0,1 / 0,1 | 121 | [Einzelschritte](browser/s01-live-simd/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg-repeat1/stadtansicht.json) |

Die Zeiten stammen aus dem WASM-Kern im Browser-Worker. Das p95 ist der aufsteigend sortierte 114. Messwert von 120. Die Zellbilanz und die Ruhebedingungen wurden bei jedem Schritt geprüft.

### Native Gegenmessung zum Leerlauf (D3)

Die Windows-Release-Messung am Kernstand `9d953026` reproduziert die Größenordnung von 4,4 ms, wenn der erste Gelände-Snapshot aussteht. In zwei Läufen blieb er bis einschließlich Schritt 60 im Kern. In jedem dieser Schritte prüfte `World::step()` die Belegungsmasken aller 1.534 ausstehenden Blöcke erneut. Dieser Aufwand steckt in `totalMs`, außerhalb der Physik-Teilzeit. Das p95 lag bei 4,432 und 4,597 ms. Nach dem einmaligen `take_changes()` sank es in denselben Welten für die Schritte 61–120 auf 0,0012 und 0,0008 ms. Der Browser holt die Anfangsblöcke schon vor Schritt 1 ab. Zwei native Kontrollläufe mit dieser Reihenfolge ergaben die reguläre Endprüfsumme `6f76970cfcf45fd7`. In beiden verzögerten Läufen blieb die Zellbilanz exakt, die Ruheerkennung registrierte den stabilen Zustand jedoch erst in Schritt 61 statt 30 und ging damit anders in die Prüfsumme ein (`72feb2719bf25c51`). Ob der Linux-Lauf des Planers den Snapshot ebenfalls ausstehen ließ, geht aus seinem Vergleichswert allein nicht hervor. [480 native Einzelmessungen](nachpruefung/s01-leerlauf-handoff.ndjson)

Wiederholbar im Ordner `engine/hestia-core` mit `cargo test --release --locked --lib structure::voxel_scene::tests::measure_idle_snapshot_handoff -- --exact --ignored --nocapture`. Die äußere Wanduhr umschließt nur `world.step()`. Die Abholung des ersten Snapshots dauerte separat 6,17 bis 7,38 ms.

### Prüfung der Messwerterfassung

Bei fester Übersichtskamera im sichtbaren Chrome auf der RX 7900 XTX wurde die vollständige Zellbilanz in allen 480 aufgezeichneten Ruheschritten geprüft. Die vier Läufe endeten jeweils mit `6f76970cfcf45fd7`. Für alle 256 gerenderten Bilder im Messfenster lag eine WebGPU-Zeitstempelabfrage vor. Das Messfenster umfasst die Simulationsschritte 1 bis 120. Das Startbild vor Schritt 1 ist ausgenommen. Ein Kameratest folgte nach Abschluss des Messfensters.

| Ausführung | Kern p95 / max. (ms) | GPU p95 / max. (ms) | Höchste Summe über 60 aufeinanderfolgende Schritte (ms) |
|---|---:|---:|---:|
| [Scalar 1](browser/s01-messung-scalar/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.json) | 0,1 / 1,7 | 0,201 / 0,202 | 2,5 |
| [Scalar 2](browser/s01-messung-scalar/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg-repeat1/stadtansicht.json) | 0,1 / 1,9 | 0,201 / 0,207 | 2,9 |
| [SIMD 1](browser/s01-messung-simd/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg/stadtansicht.json) | 0,1 / 3,0 | 0,200 / 0,204 | 4,1 |
| [SIMD 2](browser/s01-messung-simd/stadtblock-Stadtblock-Kern-803a0-Kamera-im-normalen-Einstieg-repeat1/stadtansicht.json) | 0,1 / 2,7 | 0,201 / 0,207 | 3,7 |

Die Rohdaten enthalten p50, p95, p99 und Maximum, Schritte über 16,7 ms, GPU-Messlücken sowie Belegung und Körperzahlen je Simulationsschritt. Ein negativer Kontrollversuch mit Kopien der Messdaten bestätigte, dass die Auswertung einen doppelten Schritt und eine fehlende Zelle zurückweist. Fehlende GPU-Zeitstempel bleiben als fehlende Werte sichtbar.

## Umbau: Stadt in der normalen Engine-Route

Stand der Umsetzung: Die Stadt läuft jetzt über denselben Simulationsworker und denselben Renderer wie Lagune und Wüste. Die frühere Sonderroute mit eigenem Worker (`cityView.worker.ts`) ist entfernt. Die Ruhelauf-Prüfung der Sonderroute (Ergebnisse oben) stammt noch aus dieser Zeit. Der Ruhelauf läuft jetzt über die neue Route (`stadtfall=ruhe`), siehe unten.

- **Kern:** `World.voxel_scene(seed, bytes)` an der normalen Welt, `CityViewWorld` entfällt. Beide WASM-Bauten wurden unter Linux neu gebaut und liegen in `apps/weltraum-browser/src/engine-v2/city/`. Die Dateien unter `public/engine-v2/` blieben unberührt. `node engine/hestia-core/wasm-city.mjs` besteht mit der Ruhe-Prüfsumme `6f76970cfcf45fd7` für Scalar und SIMD.
- **Route:** `/?engineV2=stadtblock` startet die normale Engine. Der Mausklick setzt die normale Kugel (Radius 14, Impuls 2). Entfernte Zellen, Trümmer und Partikel werden wie in der Lagune gezeichnet. Der Greiferversuch mit `&greifer=1` behält seine eigene Route.
- **Farben:** Jede Fläche trägt die Stoffnummer aus `city-block.json` (Beton, Stahl, Glas, Ziegel, Holz, Asphalt, Erde). Das gilt für Gelände und Trümmer. Dafür wurde der Flächenmesher so erweitert, dass er nur gleiche Stoffe zusammenfasst. Der Shader liest die Stoffnummer nur in der Stadt aus. Lagune, Wüste und Sprengplatz bleiben im Verhalten gleich.
- **Messläufe:** `stadtfall=F1` bis `F6` und `stadtfall=ruhe` gelten nur mit `measure=1`. Sie legen die feste Liste der Eingriffe (Impuls immer 2) in den Worker.

## Sechs Stadtfälle ohne Bild auf Linux

Die Messung mit Bild auf der RX 7900 XTX ist **noch nicht gelaufen**. Hier liegen nur Läufe ohne Bild aus einem Linux-Container (Chromium kopflos, WASM im normalen Simulationsworker). Der Software-Renderer (SwiftShader) bricht schon bei der bisherigen Sprengplatz-Route nach zwei Bildern mit „A valid external Instance reference no longer exists“ ab. Deshalb gibt es keine Bilder. Die Zeiten sind kein Beleg für die RX 7900 XTX und kein Beleg für Windows. Die Schritte liefen von Hand hintereinander, nicht im 60-Hz-Takt.

In jedem Lauf und in jedem Schritt stimmte die Zellbilanz (Anfang = Gelände + Körper + Partikel + direkt entfernt + nicht erzeugt). Rohdaten: `faelle/<Fall>/software-bildlos/{scalar,simd}.json`.

| Fall | Direkt entfernt (Scalar / SIMD, Planer) | Durch Standregel gelöst (Scalar / SIMD, Planer) | Körper am Ende, Höchstwert gleichzeitig (Scalar / SIMD) | Schrittzeit p95 ms (Scalar / SIMD, Planer nativ) | Schritte über 16,7 ms (Scalar / SIMD) | Kein Körper wach ab Schritt (Scalar / SIMD) |
|---|---|---|---|---|---|---|
| F1 Wohnhaus a | 612 / 612 (612) | 0 / 0 | 0, 14 / 0, 14 | 7,3 / 5,7 (0,4) | 4 / 3 | 122 / 121 |
| F2 Wohnhaus b | 890 / 890 (890) | 0 / 0 | 1, 8 / 3, 7 | 9,2 / 7,8 (3,1) | 7 / 7 | 377 / 392 |
| F3 Kugeltank | 776 / 776 (776) | 0 / 0 | 0, 12 / 1, 12 | 4,5 / 5,5 (0,3) | 2 / 2 | 284 / 301 |
| F4 Viadukt | 1.738 / 1.730 (1.730) | 83.347 / 83.347 (83.516) | 161, 182 / 181, 192 | 18,4 / 19,0 (18,0) | 13 / 12 | 919 / 1.107 |
| F5 Containerstapel | 5.241 / 5.328 (5.241) | 0 / 0 | 86, 90 / 30, 88 | 8,5 / 8,4 (7,7) | 12 / 7 | nicht erreicht / 319 |
| F6 Werkhalle | 1.219 / 1.219 (1.219) | 0 / 0 | 25, 58 / 14, 56 | 8,1 / 7,7 (2,5) | 4 / 4 | 385 / 375 |

Prüfsummen am festen Schritt (900, F1 600): siehe `pruefsumme` in den JSON-Dateien. Sie unterscheiden sich zwischen Scalar und SIMD, sobald etwas fällt. Beim Ruhelauf sind sie gleich.

Was die Zahlen sagen:

- Bei F1, F2, F3 und F6 bleibt das Objekt stehen. Es werden nur die Zellen der Kugeln entfernt, die Standregel löst nichts. Nur im Viadukt fällt die Fahrbahn: rund 83.300 Zellen werden gelöst, bis zu 192 Körper liegen gleichzeitig, bis zu rund 84.100 Zellen stecken in Körpern, bis zu rund 36.500 in Partikeln.
- Die „direkt entfernten“ Zellen stimmen mit dem Planer überein, wo nichts fällt. Bei F4 (Scalar) und F5 (SIMD) weichen sie ab, weil sich Scalar und SIMD nach den ersten Einschlägen unterschiedlich verhalten. Der Planer hat beides nur einmal nativ gerechnet.
- Die gelösten Zellen im Viadukt liegen 169 unter dem Wert des Planers (83.347 statt 83.516). Ich habe nicht nachgeprüft, ob der Planer anders zählt. Ich summiere `stabilityReleasedCells` über alle Schritte.
- Die Schrittzeiten im Browser sind höher als die nativen Werte des Planers. Das ist auf diesem Rechner nicht anders zu erwarten. Aussagekräftig ist erst der Lauf auf der RX-Maschine.
- „Kein Körper wach“ heißt: ab diesem Schritt ist durchgehend kein Körper wach und die Freigabe-Warteschlange leer. Die Werte des Planers (215, 393, 382, nicht in 900, 339, 354) zählen offenbar anders und passen nicht zu meinen. Partikelzellen bleiben in allen Fällen bestehen und zählen nicht mit.
- F4 lief über Schritt 900 hinaus bis kein Körper mehr wach war (Scalar Schritt 931, SIMD Schritt 1.111). Die Prüfsumme am Ende steht in `pruefsummeEnde`.

**Nicht im Browser geprüft:** Die Seite `/?engineV2=stadtblock` mit Renderer, die neuen Stoff-Farben im Shader und das Zeichnen von Trümmern und Partikeln sind hier nie gelaufen, weil der Renderer auf dem Software-Treiber nicht startet. Geprüft sind nur die Typen und ein Unit-Test des Meshers. Die Läufe ohne Bild treiben den normalen Simulationsworker mit dem neuen WASM direkt.

### Ruhelauf in der neuen Route

120 Schritte ohne Eingriff: alle 2.946.022 Zellen im Gelände, keine Körper, keine Partikel, Zellbilanz in jedem Schritt in Ordnung. Prüfsumme in Schritt 120 bei Scalar und SIMD `6f76970cfcf45fd7`, wie bisher im Browser und wie im Linux-Bau.

### Unit-Tests und Bau im Linux-Vorlauf

`npm run test` lief mit 54 fehlgeschlagenen Dateien, alle im Bereich `hvp-*` und `hestia-prototype`. Sie brauchen das Rapier-Paket unter `vendor/rapier-phy01-positive-margin-r05/dist`, das hier nicht gebaut ist. Die Tests der Engine-V2-Dateien und der neue Test `engineV2CityMaterialMesh.test.ts` bestehen. `npm run build` bricht aus demselben Grund ab (schon vor dem Umbau). Die Typprüfung meldet in den Engine-V2-Dateien keinen Fehler.

## RX-Messung am 1. Dezember 2026

Windows, sichtbarer Chrome 158.0.8127.37, 1.920 × 1.080 Pixel, AMD Radeon RX 7900 XTX (`0x744c`, RDNA 3, kein Fallback). Die sieben Szenen liefen im regulären Engine-Worker und Renderer aus dem Produktbuild. Playwright meldete 30 bestandene Prüfungen, darunter die 28 festen Läufe und zwei unabhängige Mausklicks. Die Zellbilanz bestand in jedem Schritt. Die festen Prüf- und Endprüfsummen stimmen für beide Wiederholungen je WASM-Bauart mit den bildlosen Linux-Läufen überein.

Die Zahlenpaare bedeuten jeweils **Scalar 1 / 2 · SIMD 1 / 2**. Die beiden ersten Zahlenspalten zeigen wegen identischer Wiederholungen jeweils **Scalar / SIMD**. Die Referenzwerte für den direkten Abtrag sind die vorgegebenen Werte. Beim Viadukt übernehmen wir 83.347 freigegebene Zellen als Bildlos-Referenz. Die frühere native Planung hatte 83.516 ausgewiesen.

| Fall | Direkt entfernt, RX (Referenz) | Standregel, RX (Referenz) | Kern p95 in ms | GPU p95 in ms | Durchgehend kein Körper wach ab Schritt |
|---|---:|---:|---:|---:|---:|
| Ruhe | 0 / 0 (0) | 0 / 0 (0) | 0,1 / 0,1 · 0,1 / 0,1 | 0,187 / 0,308 · 0,309 / 0,312 | 1 / 1 · 1 / 1 |
| F1 Wohnhaus a | 612 / 612 (612) | 0 / 0 (0) | 0,5 / 0,5 · 0,3 / 0,3 | 1,415 / 1,439 · 1,444 / 1,460 | 122 / 122 · 121 / 121 |
| F2 Wohnhaus b | 890 / 890 (890) | 0 / 0 (0) | 2,6 / 2,5 · 2,7 / 2,6 | 1,671 / 1,733 · 1,517 / 1,578 | 377 / 377 · 392 / 392 |
| F3 Kugeltank | 776 / 776 (776) | 0 / 0 (0) | 0,3 / 0,3 · 0,2 / 0,2 | 1,888 / 2,427 · 1,871 / 2,139 | 284 / 284 · 301 / 301 |
| F4 Viadukt | 1.738 / 1.730 (1.730) | 83.347 / 83.347 (83.347) | 8,2 / 8,2 · 7,3 / 7,2 | 2,674 / 2,692 · 2,588 / 2,610 | 919 / 919 · 1.107 / 1.107 |
| F5 Containerstapel | 5.241 / 5.328 (5.241) | 0 / 0 (0) | 4,9 / 5,4 · 5,0 / 5,4 | 2,889 / 2,895 · 2,894 / 2,575 | offen / offen · 319 / 319 |
| F6 Werkhalle | 1.219 / 1.219 (1.219) | 0 / 0 (0) | 3,0 / 2,8 · 2,5 / 2,6 | 1,969 / 1,949 · 2,025 / 1,921 | 385 / 385 · 375 / 375 |

Die Abweichungen zur vorgegebenen Abtragszahl sind +8 Zellen in F4 Scalar und +87 in F5 SIMD. Beide sind identisch zum jeweiligen bildlosen Linux-Lauf. Die Spalte verwendet in allen Läufen den bilanzierten Endwert `directRemovedCellsTotal`. Der Containerstapel löste in keiner Bauart Zellen durch die Standregel. Scalar meldete beim vorgesehenen Ende in Schritt 900 noch wache Körper. Die Prüfsumme der Ruhe beträgt `6f76970cfcf45fd7` in allen vier Läufen.

### Einzeldaten und Bildfolgen

Jede JSON-Datei enthält alle Summanden der Zellbilanz, Körper, wache Körper, Partikelzellen, Warteschlange und Kernzeit pro Schritt. Enthalten sind p50, p95, p99, Maximum, die Zahl der Schritte über 16,7 ms, die teuersten 60 aufeinanderfolgenden Schritte, GPU-Zeitstempel sowie beide Prüfsummen bei verlängertem F4. Der Ordner jeder Zeile enthält die fünf PNGs pro Lauf. Die Bilder nach 1, 30 und 120 Schritten zählen den Schritt mit dem ersten Eingriff mit. Im Ruhelauf sind die fünf Bilder bei 0, 1, 30, 119 und 120.

| Fall | Rohdaten Scalar | Rohdaten SIMD | Bildfolgen |
|---|---|---|---|
| Ruhe | [1](faelle/ruhe/rx/scalar-1.json) · [2](faelle/ruhe/rx/scalar-2.json) | [1](faelle/ruhe/rx/simd-1.json) · [2](faelle/ruhe/rx/simd-2.json) | [Ordner](faelle/ruhe/rx/) · [Start](faelle/ruhe/rx/simd-1-start.png) |
| F1 | [1](faelle/F1/rx/scalar-1.json) · [2](faelle/F1/rx/scalar-2.json) | [1](faelle/F1/rx/simd-1.json) · [2](faelle/F1/rx/simd-2.json) | [Ordner](faelle/F1/rx/) · [Vorher](faelle/F1/rx/simd-1-vorher.png) |
| F2 | [1](faelle/F2/rx/scalar-1.json) · [2](faelle/F2/rx/scalar-2.json) | [1](faelle/F2/rx/simd-1.json) · [2](faelle/F2/rx/simd-2.json) | [Ordner](faelle/F2/rx/) · [Vorher](faelle/F2/rx/simd-1-vorher.png) |
| F3 | [1](faelle/F3/rx/scalar-1.json) · [2](faelle/F3/rx/scalar-2.json) | [1](faelle/F3/rx/simd-1.json) · [2](faelle/F3/rx/simd-2.json) | [Ordner](faelle/F3/rx/) · [Vorher](faelle/F3/rx/simd-1-vorher.png) |
| F4 | [1](faelle/F4/rx/scalar-1.json) · [2](faelle/F4/rx/scalar-2.json) | [1](faelle/F4/rx/simd-1.json) · [2](faelle/F4/rx/simd-2.json) | [Ordner](faelle/F4/rx/) · [Vorher](faelle/F4/rx/simd-1-vorher.png) · [Nach 120](faelle/F4/rx/simd-1-nach-120.png) · [Ende](faelle/F4/rx/simd-1-ende.png) |
| F5 | [1](faelle/F5/rx/scalar-1.json) · [2](faelle/F5/rx/scalar-2.json) | [1](faelle/F5/rx/simd-1.json) · [2](faelle/F5/rx/simd-2.json) | [Ordner](faelle/F5/rx/) · [Vorher](faelle/F5/rx/simd-1-vorher.png) |
| F6 | [1](faelle/F6/rx/scalar-1.json) · [2](faelle/F6/rx/scalar-2.json) | [1](faelle/F6/rx/simd-1.json) · [2](faelle/F6/rx/simd-2.json) | [Ordner](faelle/F6/rx/) · [Vorher](faelle/F6/rx/simd-1-vorher.png) |

Der Worker wurde in Folgen bis zu 30 Einzelschritten angestoßen. Er hielt für die Bilder am vorgegebenen Schritt. Die GPU-Auswertung nimmt pro tatsächlich gerendertem Kernschritt das erste Bild mit Zeitstempel. Sie enthält daher 4–5 GPU-Messwerte je Ruhelauf, 131–147 je F4 und insgesamt 1.121 gültige Messwerte. Die Kernstatistik erfasst jeden ausgeführten Schritt. Die Zeitwerte messen Kernarbeit und GPU-Pässe unter diesem Ablauf. Für den regulären 60-Hz-Spielbetrieb wurde keine durchgehende Zeitreihe erhoben.

### F4 · Teilzeiten des Viadukts

In Scalar waren höchstens 182 Körper gleichzeitig vorhanden, in SIMD 192. Das unterscheidet sich von den über 300 Körpern der nativen Planung. Scalar endete in Schritt 931 bei `ee13dc00ec2d9393`, SIMD in Schritt 1.111 bei `e3f714c2ae4ca55e`.

| Lauf | Kern p50 / p95 / p99 / Max. in ms | Über 16,7 ms | Teuerste 60 Schritte und Summe | Rapier darin | Körperbildung / Freigabe darin |
|---|---:|---:|---|---:|---:|
| Scalar 1 | 3,4 / 8,2 / 11,6 / 18,2 | 3 | 145–204, 465,4 ms | 372,4 ms | 0,0 / 0,0 ms |
| Scalar 2 | 3,5 / 8,2 / 12,2 / 18,2 | 3 | 154–213, 438,7 ms | 355,8 ms | 0,0 / 0,0 ms |
| SIMD 1 | 3,4 / 7,3 / 10,7 / 15,4 | 0 | 47–106, 396,7 ms | 132,9 ms | 131,8 / 159,8 ms |
| SIMD 2 | 3,3 / 7,2 / 11,1 / 18,9 | 1 | 47–106, 406,7 ms | 139,9 ms | 132,4 / 162,7 ms |

Rapier liegt bei p95 zwischen 5,5 und 6,3 ms. In den teuersten Scalar-Fenstern entfallen rund 80 Prozent der Kernzeit auf Rapier. Die teuersten SIMD-Fenster liegen früher und enthalten zusätzlich die Körperbildung und Freigabe. Die Freigabezeit enthält weitere Teilzeiten. `teilzeiten` weist unter anderem Standregel, Zusammenhangsuche, Körperbildung, Freigabe, Rückführung, Rapier-Transfer, Rapier-Schritthülle, Sweep und Stoßbeobachtung je Schritt aus. Verschachtelte Zeitfelder können sich überlappen. Das native Vergleichs-p95 beträgt 18 ms. An den Arbeitsgrenzen oder an der Physik wurde für diese Messung nichts optimiert.

### Darstellung und normaler Linksklick

Der volle Stadtblock, der Boden und die acht Objekte waren sichtbar. Die Oberflächen nutzen die sieben Einträge aus `city-block.json`. Die RGB-Werte sind die Grundfarben vor Schatten, Beleuchtung und Entfernungsmischung. Die Stadt verwendet die gemeinsame Beleuchtung und Schattenverfolgung des Sprengplatzes. Die Fallkameras richten sich nach den belegten Objektgrenzen. Insbesondere liegen beim Tank und Stapel keine Nachbarobjekte mehr vor dem Ziel, und beide Viaduktstützen sind im Bild. Die festen Kugeln behalten Zelle, Radius und Schritt.

Ein belegter Stadtblock erhält jetzt auch bei einem reinen Materialwechsel ein neues Mesh. Der erweiterte Unit-Test scheiterte zuvor mit einer leeren Remesh-Liste und prüft nach der Korrektur beide Flächenstoffe. Maßgeblich für die Trümmerfarben sind weiterhin die vom Kern gelieferten Stoff-IDs der Körperzellen.

Der normale Linksklick auf Wohnhaus a traf `(72, 24, 52)` und entfernte in Schritt 48 genau 2.161 Zellen. Innerhalb des erfassten Verlaufs erschienen bis zu 36 Körper und 45 Partikelzellen. [Vor dem Klick](browser/stadt-route-rx/stadt-vor-linksklick.png) · [Nach dem Klick](browser/stadt-route-rx/stadt-nach-linksklick.png) · [Trümmerbild](browser/stadt-route-rx/stadt-truemmer.png) · [Kernverlauf](browser/stadt-route-rx/stadt-linksklick.json)

**Offen bleibt die Stofffarbe der Partikel.** Der Kern liefert Stoffe für Trümmerkörper und Gelände. Für Partikel enthält die unveränderte WASM-Ausgabe nur Position, Geschwindigkeit und Zellzahl. Der Canvas zeichnet die Partikel deshalb weiterhin in seiner bestehenden Einheitsfarbe. Eine eindeutige Stoffzuordnung erfordert zusätzliche Daten aus dem Kern.

Wiederholung aus `apps/weltraum-browser` in PowerShell:

```powershell
npm run build
if ($LASTEXITCODE -eq 0) {
    $env:HESTIA_V2_GPU = 'rx'
    node node_modules/@playwright/test/cli.js test --config tests/engine-v2/city/playwright.config.ts stadtfaelle.spec.ts --repeat-each=2
}
```

## Gegenprüfung der bestehenden Routen

### Build und Unit-Tests

- **PASS** `npm ci` und `npm run build` in `apps/weltraum-browser`. Der Build erzeugte `engine-v2-DNGRPOhA.js` mit SHA-256 `363e3be0cf2606327a53c8bb4cab7fdf9cfa6067143a6dea84783744fa568d3f`.
- **PASS** `npm run test -- tests/unit/engineV2CityMaterialMesh.test.ts tests/unit/engineV2LightBounds.test.ts tests/unit/site-plants.test.ts`. Sechs Tests bestanden.
- **FAIL** `npm run test -- --maxWorkers=4 --reporter=default`. 3.454 Tests bestanden, 51 schlugen fehl und 24 wurden übersprungen. Die Fehler betreffen unter anderem die HVP-Save-Sperre, die R05-Quellbindung, Windows-Pfadannahmen in HVP-Prüfwerkzeugen und den Tragwerk-Dichtepfad. Die gezielte Gegenprüfung auf `058f2437` reproduzierte 16 der Fehler in sieben Testdateien. Für die übrigen Unit-Fehler liegt hier keine separate Basis-Reproduktion vor.

### Lagune

PASS. Der bestehende Vergleich mit drei Kameras, zwei Qualitätsstufen und zwei Auflösungen absolvierte alle zwölf GPU-Messungen. In den sechs 1080p-Bildpaaren und Landmasken unterscheiden sich **0 von 12.441.600 Pixeln** vom Paket-3.2-Abschlusslauf. GPU-p95 lag bei 0,539–0,707 ms in 1080p und 2,215–2,749 ms in 4K. Die Differenzen zum Referenz-p95 lagen zwischen −0,085 und −0,001 ms. [Bild- und Zeitvergleich](gegenpruefung/lagune-bild-und-zeit.json) · [Messdaten](gegenpruefung/lagune-messung.json)

### Wüste

PASS. Alle zehn Produktfälle liefen auf der RX. Der normale Mausklick traf dieselbe Sandzelle `(213, 41, 180)`, entfernte 6.213 Zellen und änderte im Bildausschnitt dieselben 1.455 Pixel gemäß der bisherigen Vergleichsschwelle. Alle sechs Pflanzen- und Landmasken sind pixelgleich. Vier frühe Farbbilder wichen vom 3.2-Archiv um 18, 34, 28 und 17 Pixel ab. Der Gegenlauf mit dem Produktbuild vor dem Stadtumbau (`058f2437`) und demselben öffentlichen SIMD-WASM zeigte im selben frühen Messfenster 23, 33, 32 und 18 abweichende Pixel zum Archiv. Nach nachgewiesener Kernruhe stimmen aktuelle und frühere Produktbilder in Q2/1080p **in allen 2.073.600 Pixeln** überein. Das frühe Aufnahmefenster weicht damit auch beim Kontrollbuild ab. Der stabile Vergleich belegt die Bildgleichheit der geprüften Ruhepose.

Die GPU-p95 bei fester Kamera lagen in allen vier Fällen unter dem 3.2-Archiv. In der Fahrt sank Q2/4K von 9,206 auf 8,619 ms. Q3 stieg von 2,396 auf 2,535 ms in 1080p und von 7,875 auf 8,315 ms in 4K. Die Fahrmessungen verwenden 100 Frames bei gehaltener Taste. In Q3 lagen die gemessenen Endpositionen rund 0,19 m bzw. 0,56 m vor denen des Archivs. Pro Konfiguration liegt eine Fahrtmessung vor. [Bildvergleich, Eingriff und Zeitwerte](gegenpruefung/wueste.json)

### Sprengplatz

PASS. Kugel, Granate, wiederholte Kugeln, unberührter Sprengplatz und drei Lichtkontrollen bestanden. Alle vier Wiederholungen im frischen Worker bestätigten ihre aufgezeichnete Endprüfsumme. Die Kugel änderte 6.681 Pixel, die Granate 6.156 und der unberührte Lauf 0. Das entspricht dem bisherigen Vergleich. Alle drei Lichtkontrollen meldeten `[0,0,0,0]` geänderte Pixel. Der erste Start scheiterte beim Laden der Testdatei, weil Playwright den Vite-spezifischen Kameraimport nicht auswerten konnte. Der Test verwendet jetzt dieselbe projizierte Klickposition und prüft nach wie vor die getroffene Kernzelle. [Wiederholungen und Lichtmesswerte](gegenpruefung/sprengplatz.json)
