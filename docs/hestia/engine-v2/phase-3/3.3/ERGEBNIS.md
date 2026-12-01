# Paket 3.3 · Stadtblock

**Die intakte S01-Welt besteht die reguläre Standregel. Von den sechs geforderten Zerstörungsfällen sind 0 von 6 nachgewiesen.**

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

## Sechs Stadtfälle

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

### Noch offen: Messung auf der RX 7900 XTX

Offen sind die fünf Bilder je Fall (vor dem Eingriff, 1, 30 und 120 Schritte danach, am Ende) und die Zeiten mit echter Grafikkarte. Die Bildlage der Kameras ist unerprobt, weil hier kein Bild entstehen konnte. Es kann sein, dass eine Kamera nachgestellt werden muss (`faelle.ts`). Ein Test für den Mausklick (`Stadtblock: normaler Mausklick setzt die normale Kugel`) ist geschrieben, lief aber ebenfalls nicht, weil er den Renderer braucht.

Ein Befehl für Windows (PowerShell, im Wurzelordner des Repos). Er baut, startet die Vorschau und misst alle sieben Läufe je Bauart in Chrome auf der RX 7900 XTX:

```powershell
cd apps/weltraum-browser; npm run build; if ($?) { $env:HESTIA_V2_GPU = "rx"; node node_modules/@playwright/test/cli.js test --config tests/engine-v2/city/playwright.config.ts stadtfaelle.spec.ts }
```

Die Ergebnisse landen in `docs/hestia/engine-v2/phase-3/3.3/faelle/<Fall>/{scalar,simd}.json` und `*.png`.

### Unit-Tests und Bau in dieser Umgebung

`npm run test` lief mit 54 fehlgeschlagenen Dateien, alle im Bereich `hvp-*` und `hestia-prototype`. Sie brauchen das Rapier-Paket unter `vendor/rapier-phy01-positive-margin-r05/dist`, das hier nicht gebaut ist. Die Tests der Engine-V2-Dateien und der neue Test `engineV2CityMaterialMesh.test.ts` bestehen. `npm run build` bricht aus demselben Grund ab (schon vor dem Umbau). Die Typprüfung meldet in den Engine-V2-Dateien keinen Fehler.
