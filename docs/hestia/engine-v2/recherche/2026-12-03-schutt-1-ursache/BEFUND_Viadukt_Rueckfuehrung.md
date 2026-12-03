# Viadukt: Rückführung und Schutt blockieren sich (eigener Lauf des Planers, 03.12.2026)

Stand: `3fed6c06` (`feature/hestia-engine-v2-schuttdarstellung`), nativ, Kern mit Threads (3 Threads), Stadt mit Saat 17845293,
Fall F4 (Kugel Radius 10 in Schritt 30 bei Zelle 238/40/266, Impuls 2,0), 3.000 Schritte. Messprogramm: `rohdaten/diag_city.rs.txt`
(als `src/diag_city.rs` mit `#[cfg(test)] mod diag_city;` einhängen; zwei Zähler in `advance_retirement` ergänzt, die das Verhalten nicht ändern).

## Verlauf

| Schritt | fest | lose (aktiv) | Körper (Zellen) | Pakete (Zellen) | ältestes Paket | Einheiten benutzt / verfügbar | davon Rückführung | davon Schutt |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 600 | 2.856.467 | 8.377 (4.335) | 163 (51.460) | 4.786 (27.988) | 245 | 2.986 / 3.000 | 0 | 2.975 |
| 1.200 | 2.848.275 | 19.263 (12.243) | 156 (51.242) | 4.841 (25.512) | 845 | 2.996 / 3.000 | 2.499 | 487 |
| 1.800 | 2.848.278 | 22.057 (9.250) | 155 (51.230) | 4.310 (22.727) | 1.445 | 2.995 / 3.000 | 2.499 | 486 |
| 2.400 | 2.848.411 | 23.779 (8.021) | 150 (51.028) | 3.955 (21.074) | 2.045 | 2.995 / 3.000 | 2.499 | 486 |
| 3.000 | 2.848.411 | 24.079 (7.272) | 150 (51.028) | 3.908 (20.774) | 2.645 | 2.995 / 3.000 | 2.499 | 486 |

Erste Bewegung Schritt 60. Bilanz in jedem Schritt geschlossen, kein Schritt über Budget. Ab Schritt 1.200 bewegt sich kein Körper mehr
(`movingBodies` 0), rund 140 Körper gelten aber als wach. Ruhe wird in 3.000 Schritten nicht erreicht. Prüfsumme am Ende `a7ba26da8b920bc0`.

## Vorbereitungen der Rückführung

| bis Schritt | begonnen | verworfen | Körper zurückgeführt |
|---:|---:|---:|---:|
| 600 | 176 | 170 | 2 |
| 1.200 | 680 | 667 | 9 |
| 1.800 | 1.230 | 1.216 | 10 |
| 2.400 | 1.766 | 1.747 | 15 |
| 3.000 | 2.331 | 2.312 | 15 |

## Ursache im Quelltext

`advance_retirement` verwirft eine laufende Vorbereitung, sobald `retirement_batch_valid` falsch ist. Diese Prüfung (physics.rs, um Zeile 5392)
schlägt an, wenn sich in irgendeinem Block im Hüllquader der Körper (plus Rand) der Stand des Geländes, des Schutts (`rubble_block_revision`)
oder der Landeplätze (`landing_block_revision`) geändert hat. Solange dort Schutt rutscht oder Pakete landen, wird fast jede Vorbereitung verworfen und
neu begonnen. Sie verbraucht dabei je Schritt rund 2.500 Einheiten; dem Schutt bleibt ein Sechstel (rund 490). Der Schutt kommt deshalb kaum voran,
bleibt aktiv und verwirft weiter die Vorbereitungen: ein Kreis.

Verfügbar sind in dieser Phase nur 3.000 der 6.000 Einheiten, weil die wachen Körper die andere Hälfte für die Physik reservieren.
