# K-RX-Befunde

Kandidat `ac10a7f0`, 10 Szenen × 3 Wiederholungen. Die [Material- und Kurzprüftabelle](vergleich.md) und [Maschinenausgabe](vergleich.json) wurden aus den 30 vollständigen Rohläufen erzeugt.

## Eingang und Wiederholungen

- Alle 30 Läufe binden dieselbe WASM-SHA-256: `c78b05f4a6175a6f4df387203cce74994bdf16c17bd062fc0d383f6b92f55580`. Erwarteter, Fixed- und End-Replay-Hash stimmen je Lauf überein.
- Die Befehlsarrays aller 30 Fixed Replays stimmen exakt mit den alten `87f242df`-Arrays überein; `expectedInputs` passt jeweils zur Arraylänge. `repeatDifferences` ist leer.
- F6/3 hat die vorgesehenen drei Befehle, endet mit Ruhe ab Schritt 443 und Fixed-Replay-Hash `873fa0903335c8b9` ([Rohdatei](F6/simd-6t-3.json)). Sechs gezielte Live-Eingaben stehen getrennt in `excludedLiveInputs`; der Test fing sie vor der Weitergabe an den Worker ab. Für F6/3 kamen 13 Hostproben aus [nachmessung/host.jsonl](nachmessung/host.jsonl), keine aus dem unveränderten Hauptprotokoll.

## Timing, N9 und laufende Arbeit

K-Zeitgrenzen: Gesamt-Schritt ≤ 16,7 ms, Eigenzeit p99,9 ≤ 8 ms, Eigen-Maximum ≤ 12 ms, schlechtestes 60er-Mittel ≤ 8 ms und Bildabstand p95 ≤ 16,7 ms. Von 30 Läufen verfehlten 9 die Gesamtzeit, 22 die Eigenzeit p99,9, 12 das Eigenmaximum, 9 das 60er-Mittel und 3 den Bildabstand p95. Der Phasenrest-p99,9 blieb in allen Läufen unter 0,075 ms (Grenze < 1 ms).

Alle 30 Messfenster hatten mehr als 15 % CPU-Fremdlast; die Werte sind in der Tabelle markiert. Die K-Messungen bleiben die Beobachtungen dieser Läufe, aber die Zeitüberschreitungen lassen sich damit nicht sauber allein Hestia zuschreiben.

Die folgende lose Zeit ist die tatsächlich gemessene `workByKind.loose.ms` geteilt durch die dazugehörigen aktiven Arbeitseinheiten, × 1.000. Sie ist eine aggregierte Rate über aktive lose Schritte, keine separat isolierte Laufzeit der N9-Notablagefunktion.

| Szene | Lose Einheiten je Lauf | Lose Zeit je Lauf (ms) | Tatsächliche lose Zeit (ms/1.000) |
|---|---:|---:|---:|
| F1 | 31.316 | 39,10–41,41 | 1,249–1,322 |
| F2 | 274.304 | 279,72–307,14 | 1,020–1,120 |
| F3 | 56.849 | 65,04–71,07 | 1,144–1,250 |
| F4 | 11.541.542–11.544.467 | 20.465,91–21.211,77 | 1,773–1,838 |
| F5 | 457.008 | 766,42–857,94 | 1,677–1,877 |
| F6 | 126.999 | 199,69–215,77 | 1,572–1,699 |
| Hallen-Kugelfall | 4.244.537 | 7.040,34–7.666,01 | 1,659–1,806 |
| Kugel-Salve | 325.751 | 519,80–531,32 | 1,596–1,631 |
| 600 Dachschnitte | 5.722.092 | 9.748,74–9.913,42 | 1,704–1,732 |
| Hallendach | 41.004 | 51,85–55,83 | 1,264–1,362 |

Die separate native N9-Tarifprobe nutzt einen anderen `World::step()`-Harness und eine instrumentierte Temp-Kopie; sie ist kein gleichartiger Gegenlauf zur Browser-K-Reihe. Siehe [N9-Tarifversuch](../n9-notablage-tarif.txt).

## Ruhe, Alter, N8 und Stoffbilanz

| Szene | Ruhe ab Schritt | max. Schlafalter | max. Wartealter | max. N8-Anteil |
|---|---:|---:|---:|
| F1 | 160 | 13 | 56 | 2,25 % |
| F2 | 588 | 14 | 120 | 5,37 % |
| F3 | 274 | 12 | 120 | 12,13 % |
| F4 | nicht erreicht | 1.039 | 6.706 | 53,17 % |
| F5 | 519 | 20 | 126 | 4,30 % |
| F6 | 443 | 126 | 120 | 4,81 % |
| Hallen-Kugelfall | 2.211 | 173 | 1.589 | 18,03 % |
| Kugel-Salve | 498 | 303 | 121 | 5,44 % |
| 600 Dachschnitte | 3.142 | 582 | 787 | 30,79 % |
| Hallendach | 512 | 101 | 128 | 0,21 % |

27 von 30 Läufen erreichten Ruhe. Alle drei F4-Läufe blieben bis zum Messende bei Schritt 7.204–7.207 aktiv ([F4/3](F4/simd-6t-3.json)). F4 überschritt außerdem die N8-Grenze von 10 %; das N8-Verwurfsmaximum lag dort bei 53,17 %. N8 überschritt die Grenze auch in F3, Hallen-Kugelfall und Dachschnitten (12 Läufe insgesamt). F4 hatte zugleich die höchsten Schlaf- und Wartealter; diese Messwerte korrelieren mit dem fortlaufenden Arbeitsbestand, isolieren aber keine einzelne Ursache.

Alle 30 Materialprüfungen meldeten keine Materialfehler und bestanden den Zellbestand-Abgleich. Ruhebestände waren über die drei Wiederholungen je Szene identisch. F4 ist ausdrücklich nur ein Messende: je Lauf blieben 47.855–47.858 lose Zellen, 40.196 Körperzellen und 5.693–5.696 Flugzellen; ein stabiler Endbestand ist dafür nicht belegt.

Über die Reihe traten 93 Verluste mit 1.026 Zellen ausschließlich durch `outsideWorldSide` im Hallen-Kugelfall auf (31 Ereignisse/342 Zellen je Lauf; [Lauf 1](hall-spheres/simd-6t-1.json)). `belowFloor` blieb in allen 30 Läufen bei null. Die vorherige `87f242df`-Serie in der Vergleichstabelle ist ein archivierter Browserstand, keine native Vergleichsreihe; die dokumentierten nativen Messungen bieten keinen passenden 10-Szenen-/30-Lauf-Abgleich.
