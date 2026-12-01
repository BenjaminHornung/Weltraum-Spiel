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

## Sechs Stadtfälle

| Nr. | Fall | Nachweis in der Stadtwelt |
|---:|---|---|
| 1 | Eingriff im Erdgeschoss | NOT RUN |
| 2 | Hausstützen | NOT RUN |
| 3 | Tank | NOT RUN |
| 4 | Viadukt | NOT RUN |
| 5 | Containerstapel | NOT RUN |
| 6 | Abtragsserie an der Fassade | NOT RUN |

Für diese Fälle liegen keine Bildfolgen, Schrittzeitmessungen, Zellbilanzen oder Beobachtungen zum Verhalten vor. Die Ruheläufe oben belegen ausschließlich den unberührten Ausgangszustand.
