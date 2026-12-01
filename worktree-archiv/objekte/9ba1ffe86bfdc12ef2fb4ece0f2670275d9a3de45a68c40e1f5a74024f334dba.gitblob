# Bericht zu V1: Physik unter Last

**Die Entscheidungsregel ist noch nicht vollständig belegt.** Das aktive Voxelprofil hält die p95-Budgets für M und L. Beide Varianten bestehen die Stabilitätsprüfungen. Der Versuch zeigt steigende Kosten mit der Zahl geänderter Zellen. Die Unabhängigkeit von der Weltgröße bleibt offen.

## Gemessen

- Die Voxel-Form erreicht p95 von 1,525 ms für M und 4,511 ms für L. Mit Änderungen im jeweils nächsten Schritt sind es 1,525 ms und 4,676 ms.
- In allen neun isolierten Änderungsszenen ist der Voxel-Median niedriger als der Median mit Mesh-Neuaufbau. Bei 5.000 Zellen liegt der Voxel-Median zwischen 5,074 und 6,605 ms. Bei 4.063 Blöcken beträgt er 5,346 ms. Diese Reihe wächst zwischen den drei Weltgrößen nicht durchgehend.
- Bei 1.000 gleichzeitig fallenden Körpern erreicht der längste Voxel-Schritt 179,977 ms. Der p95 reicht je nach Blockzahl von 13,626 bis 14,558 ms. Diese Stressszenen gehören zur Messmatrix und liegen außerhalb der Lastklassen M und L.
- Beide Varianten bestehen die Ruhe-, Stapel-, Bodengrenz-, Masse- und Schwerpunktprüfungen. Bei L fiel der zuvor abgestützte Prüfkörper ab. Danach löste sein Bodenkontakt die Entfernung von vier Zellen aus. Bei den isolierten Änderungen war die entfernte Prüfzelle nach dem nächsten Schritt aus der Weltabfrage verschwunden.
- Die CPU-Gesamtlast außerhalb des Messfensters lag bei 16,2 % davor und 20,3 % danach. Während der Variantenläufe lag die geschätzte CPU-Last anderer Prozesse bei p50 11,7 %, p95 35,4 % und maximal 50,5 %.

Alle Szenenzeiten, Änderungskosten, Kontakte und Speicherwerte stehen in den [Messwerten](MESSWERTE.md). Die [Rohdaten des Hauptlaufs](rohdaten-final.json) enthalten die Einzelschritte.

## Einordnung

Mit 4.063 Blöcken kostete eine einzelne Zelländerung im Median 0,069 ms. Mit acht Blöcken waren es 0,034 ms. Der absolute Unterschied beträgt rund 0,035 ms. Einschließlich der zusätzlichen Schrittzeit waren es 0,125 ms und 0,057 ms. Bei 64 Zellen war die größere Welt schneller. Bei 5.000 Zellen lag sie dazwischen. Aus diesen Stichproben lässt sich die Abhängigkeit von der Weltgröße nicht zuverlässig bestimmen. Der Plan gibt dafür keine numerische Toleranz vor. Systemlast, Timer, Cache und Solver-Effekte sind mögliche Einflüsse. Der Lauf weist ihnen keinen Anteil zu.

Der Laptop zeigte messbare Hintergrundlast. Eine unbeaufsichtigte, exklusive Nutzung des Geräts ist für den Lauf nicht belegt. Die Messung endet bei Node und WASM. Eine Browserfreigabe oder ein Nachweis bei gedrosselter Darstellung folgt daraus nicht.

## Aufbau

Getestet wurde das aktive Hestia-Profil `rapier-0.21.0-phy01.migration2:legacy-impulse-v1` aus dem Paket `positive-margin-descriptor-package-r05`. Die [Vorprüfung](VORPRUEFUNG.md) bestätigt Voxel-Form, Zelländerung und WASM-Identität für dieses Paket.

Beide Varianten lesen dieselben [Lastklassen](../../docs/hestia/engine-v2/lastklassen/) mit Zellen von 0,125 m und 16³-Zellblöcken. Die erste Variante verwendet den vorhandenen Kollisionsmesher und die exakten Quader. Die zweite lädt Voxel-Collider für Gelände und Bruchstücke und hält die Blockgrenzen bei Zelländerungen mit der vorhandenen Rapier-API aktuell. Die M-Szene enthält 50 vorgegebene Bruchstücke und 200 dynamische Kleinteile. L verwendet ein synthetisches Bauwerk aus 200 Körpern mit insgesamt 200.000 Zellen. Die Messung belastet die Physik mit diesen vorgegebenen Teilen. Sie führt den bisherigen Schnittpfad und die Zusammenhangsprüfung nicht aus.

Im ersten Pilot mit randnaher Aufstellung fiel in beiden Varianten je ein Körper unter die Bodengrenze. Der zweite zeigt, dass anfangs schwebende, gemeinsam fallende Zweierstapel in beiden Varianten kippen können. Der Hauptlauf setzt die Körper mit Abstand vom äußeren Rand auf. Er prüft bereits stehende Stapel und fallende Einzelkörper jeweils in eigenen Szenen. Der erste vollständige Lauf enthält bei den isolierten Änderungen noch den initialen Weltaufbau im ersten Schritt. Der Hauptlauf verwendet für diese Fälle eine bereits laufende Welt. [Pilot 1](pilot.json), [Pilot 2](pilot-2.json), [erster vollständiger Lauf](rohdaten.json).

## Wiederholen

Aus der Wurzel des V1-Worktrees ausführen. `HESTIA_R05_BUILD` zeigt auf das unveränderte, bereits gebaute R05-Paket aus dem lokalen Referenzcheckout auf demselben Commit. Der Läufer prüft die WASM-Bytes gegen die Datei im Worktree und das Paketprofil. Einen neuen Ausgabedateinamen verwenden.

```powershell
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$env:HESTIA_R05_BUILD = 'C:/IFI_SourceCode/Temp/Hestia/reference-660fa69f/apps/weltraum-browser/vendor/rapier-phy01-positive-margin-r05/dist/src'
& $node --experimental-transform-types --expose-gc './spikes/engine-v2-v1-physik/run.mjs' wiederholung.json
& $node './spikes/engine-v2-v1-physik/auswerten.mjs' wiederholung.json
```
