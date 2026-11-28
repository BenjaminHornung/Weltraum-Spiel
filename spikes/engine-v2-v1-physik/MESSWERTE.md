# V1 Physik unter Last

Basis: `660fa69fab70dfa9cdde0d306da73e520a20e63e`. Aktiver Solver: `rapier-0.21.0-phy01.migration2:legacy-impulse-v1`, `positive-margin-descriptor-package-r05`. WASM-SHA-256: `f26e8ca898782fc1d903971bfa5c71a4b92bd7ed4c32df05e677faee9e18d0bb`.

Rohdaten: [Hauptlauf](rohdaten-final.json), [erster vollständiger Lauf](rohdaten.json), [Pilot 1](pilot.json) und [Pilot 2](pilot-2.json). Der Hauptlauf enthält 312 Variantenläufe, davon 252 Messläufe und 60 Warmups. Hashes, Zeiten, Kontakte und Speicherwerte je Lauf stehen im JSON.

## Schritte und Lastklassen

Zeit in ms. Jede Zelle enthält p50 / p95 / Maximum aus 1080 Schritten je Variante. Perzentile verwenden den Rang ceil(p × n). Die Zeitmessung umfasst den Aufruf von World.step().
Die letzte Spalte rechnet die Änderung zur Zeit des jeweils nächsten Schritts hinzu. Die Budgetgrenzen beziehen sich auf p95.

| Klasse | Statische Blöcke | Dynamische Körper | Mesh + Quader | Voxel | p95 inkl. Änderung, Mesh / Voxel |
| --- | ---: | ---: | ---: | ---: | ---: |
| S | 8 | 1 | 0.005 / 0.014 / 0.481 | 0.005 / 0.018 / 0.537 | 0.014 / 0.018 |
| M | 1024 | 250 | 0.127 / 0.746 / 5.451 | 0.101 / 1.525 / 8.921 | 0.746 / 1.525 |
| L | 4063 | 200 | 0.303 / 1.286 / 4.288 | 0.259 / 4.511 / 12.359 | 1.322 / 4.676 |

| Statische Blöcke | Körper | Zustand | Mesh + Quader | Voxel | Kontaktpunkte max., Mesh / Voxel | RSS max. MiB, Mesh / Voxel |
| ---: | ---: | --- | ---: | ---: | ---: | ---: |
| 8 | 50 | ruhend | 0.012 / 0.023 / 1.576 | 0.012 / 0.020 / 0.662 | 670 / 730 | 253 / 253 |
| 8 | 50 | fallend | 0.012 / 0.159 / 0.832 | 0.013 / 0.213 / 0.987 | 635 / 701 | 253 / 250 |
| 8 | 200 | ruhend | 0.026 / 0.050 / 0.928 | 0.031 / 0.082 / 0.825 | 3679 / 3716 | 254 / 254 |
| 8 | 200 | fallend | 0.035 / 0.876 / 3.121 | 0.034 / 1.216 / 8.115 | 3672 / 3679 | 251 / 252 |
| 8 | 1000 | ruhend | 0.144 / 0.288 / 2.021 | 0.124 / 0.358 / 0.869 | 21221 / 20650 | 252 / 259 |
| 8 | 1000 | fallend | 0.127 / 6.409 / 14.247 | 0.117 / 13.626 / 176.385 | 20439 / 19817 | 254 / 256 |
| 1024 | 50 | ruhend | 0.083 / 0.160 / 1.452 | 0.083 / 0.194 / 1.083 | 670 / 730 | 251 / 253 |
| 1024 | 50 | fallend | 0.068 / 0.295 / 1.648 | 0.065 / 0.372 / 2.053 | 635 / 701 | 253 / 253 |
| 1024 | 200 | ruhend | 0.098 / 0.182 / 0.756 | 0.121 / 0.285 / 2.233 | 3679 / 3716 | 254 / 253 |
| 1024 | 200 | fallend | 0.133 / 0.921 / 2.991 | 0.085 / 1.407 / 10.056 | 3672 / 3679 | 251 / 254 |
| 1024 | 1000 | ruhend | 0.161 / 0.366 / 1.368 | 0.203 / 0.472 / 2.349 | 21221 / 20650 | 254 / 258 |
| 1024 | 1000 | fallend | 0.167 / 5.924 / 11.361 | 0.249 / 13.830 / 148.877 | 20422 / 19817 | 254 / 260 |
| 4063 | 50 | ruhend | 0.244 / 0.676 / 2.924 | 0.304 / 0.552 / 3.881 | 670 / 730 | 253 / 254 |
| 4063 | 50 | fallend | 0.318 / 0.652 / 5.893 | 0.318 / 0.671 / 6.325 | 635 / 701 | 256 / 255 |
| 4063 | 200 | ruhend | 0.344 / 0.802 / 4.855 | 0.238 / 0.530 / 4.251 | 3679 / 3716 | 256 / 251 |
| 4063 | 200 | fallend | 0.256 / 1.360 / 16.807 | 0.274 / 1.578 / 12.966 | 3672 / 3679 | 255 / 256 |
| 4063 | 1000 | ruhend | 0.464 / 0.962 / 2.237 | 0.455 / 0.914 / 2.864 | 21221 / 20650 | 254 / 263 |
| 4063 | 1000 | fallend | 0.438 / 6.364 / 15.638 | 0.437 / 14.558 / 179.977 | 20425 / 19817 | 254 / 261 |

## Änderungskosten

Die isolierte Änderung trifft bei jeder Weltgröße dasselbe Zellmuster in denselben lokalen Blöcken. Zusätzliche Blöcke liegen abseits. Die Zahlen messen die JS/WASM-Aufrufe und die lokale Kollisionspflege. Die Welt ist bereits aufgebaut. Die letzte Spalte enthält die Median-Mehrkosten inklusive des nächsten Physikschritts. Dazu dient der Median von zwölf unveränderten Schritten pro Lauf als Bezug.

| Zellen | Blöcke gesamt | Berührte Blöcke | Mesh + Quader ms | Voxel ms | Median inkl. zusätzlicher Schrittzeit, Mesh / Voxel |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 8 | 2 | 1.835 / 4.585 / 4.585 | 0.034 / 0.125 / 0.125 | 1.853 / 0.057 |
| 1 | 1024 | 2 | 2.759 / 3.521 / 3.521 | 0.103 / 0.142 / 0.142 | 2.825 / 0.048 |
| 1 | 4063 | 2 | 2.136 / 3.549 / 3.549 | 0.069 / 0.117 / 0.117 | 2.253 / 0.125 |
| 64 | 8 | 4 | 3.062 / 4.383 / 4.383 | 0.145 / 0.172 / 0.172 | 3.105 / 0.166 |
| 64 | 1024 | 4 | 5.312 / 7.684 / 7.684 | 0.114 / 0.273 / 0.273 | 5.292 / 0.101 |
| 64 | 4063 | 4 | 5.380 / 6.291 / 6.291 | 0.118 / 0.805 / 0.805 | 6.909 / 0.153 |
| 5000 | 8 | 8 | 12.187 / 18.515 / 18.515 | 5.074 / 7.075 / 7.075 | 12.266 / 5.156 |
| 5000 | 1024 | 8 | 12.810 / 15.462 / 15.462 | 6.605 / 9.082 / 9.082 | 12.829 / 6.737 |
| 5000 | 4063 | 8 | 12.082 / 14.927 / 14.927 | 5.346 / 13.901 / 13.901 | 12.411 / 6.128 |

Änderungen in S, M und L sind eigene Lastfälle. Die Tabelle nennt die lokale Mutationszeit.

| Klasse und Änderung | Zellen | Berührte Blöcke | Mesh + Quader ms | Voxel ms |
| --- | ---: | ---: | ---: | ---: |
| S Start | 64 | 1 | 0.711 / 0.924 / 0.924 | 0.088 / 0.232 / 0.232 |
| M Start | 5000 | 6 | 8.093 / 12.448 / 12.448 | 3.635 / 4.144 / 4.144 |
| L Start | 3200 | 120 | 39.680 / 40.781 / 40.781 | 2.820 / 4.836 / 4.836 |
| L Aufprall | 4 | 1 | 0.714 / 0.719 / 0.719 | 0.101 / 0.119 / 0.119 |

## Stabilität, Kontakte und Speicher

Ruhekriterium nach sechs Simulationssekunden: höchstens 0,05 m/s und 0,1 rad/s. Der obere Körper eines stehenden Zweierstapels muss auf mindestens 1,5 Zellhöhen bleiben. Sein horizontaler Versatz darf höchstens eine halbe Zelle betragen. Der Bodendurchfall-Grenzwert ist y < −0,125 m über den gesamten Messlauf. Masse und lokaler Schwerpunkt werden gegen die vorhandene exakte Berechnung in `preparePart` geprüft. Die Toleranzen betragen für Masse max(0,00001 kg, Masse × 0,00001) und für Schwerpunkt 0,00001 m.

| Prüfung | Mesh + Quader | Voxel |
| --- | ---: | ---: |
| Körper außerhalb der Ruhetoleranz | 0 | 0 |
| Instabile stehende Stapel | 0 | 0 |
| Körper unter Bodengrenze | 0 | 0 |
| Nicht endliche Zustände | 0 | 0 |
| Massenabweichungen | 0 | 0 |
| Schwerpunktabweichungen | 0 | 0 |
| Maximale absolute Massenabweichung in kg | 0.000e+0 | 0.000e+0 |
| Maximale Schwerpunktabweichung in m | 6.021e-9 | 6.021e-9 |
| Läufe mit Stabilitäts- oder Geometriefehlern | 0 | 0 |

Kontakte zählen die Punkte der gemeldeten Manifolds an den Stichprobenschritten 0, 15, 30, 60, 120 und 359. Die Rohdaten enthalten getrennt potenzielle Paare und Solver-Kontaktpunkte. Der Speicherwert nennt das größte beobachtete RSS / die Kapazität des linearen WASM-Speichers in MiB. Die WASM-Instanz wird wiederverwendet und gibt ihre Kapazität zwischen Szenen nicht zurück.

| Klasse | Kontaktpunkte max., Mesh / Voxel | Speicher Mesh MiB | Speicher Voxel MiB |
| --- | ---: | ---: | ---: |
| S | 8 / 4 | 250 / 142 | 250 / 142 |
| M | 1796 / 1251 | 253 / 142 | 253 / 142 |
| L | 3580 / 987 | 253 / 142 | 252 / 142 |

Höchste Speicherstichprobe der ganzen Messmatrix (RSS / WASM): 256 / 142 MiB und 263 / 142 MiB.


## Rechner und Hintergrundlast

Intel(R) Core(TM) Ultra 7 255H, 16 logische CPUs, 31.5 GiB RAM, Windows 10.0.26200, Node v22.23.5.
CPU-Gesamtlast über je zwei Sekunden vor und nach dem Lauf: 16.2 % und 20.3 %.
Geschätzte CPU-Last anderer Prozesse während der Messfälle: p50 / p95 / Maximum 11.7 / 35.4 / 50.5 %. Die Schätzung zieht die CPU-Zeit des Messprozesses von den systemweiten Zählerdifferenzen ab.
V1 lief in Node ohne Browser oder Renderer. Browserversion, GPU-Auswahl, Bildwiederholrate und der Vergleich mit 20 FPS entfallen für diesen Lauf.

## Entscheidungsregel

- Schrittbudget M/L bestanden. Voxel p95 1.525 ms / 4.511 ms gegenüber 8 ms / 16 ms.
- Stabilitätsprüfungen bestanden. 0 auffällige Voxel-Messläufe.
- Bei fester Weltgröße steigen die Medianzeiten mit der Zellzahl. Verhältnis 4.063 zu 8 Blöcken für 1/64/5.000 Zellen: 2.000 / 0.810 / 1.054. Größter zu kleinster Median über alle Weltgrößen: 3.009 / 1.270 / 1.302.
- Einschließlich der zusätzlichen Schrittzeit beträgt das Verhältnis 4.063 zu 8 Blöcken 2.192 / 0.918 / 1.188.
