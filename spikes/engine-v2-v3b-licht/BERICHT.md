# Hestia Engine V2 · Vergleichstest V3b Licht

**2b und der Face-Cache erfüllen die Entscheidungsregel auf beiden GPUs bei fester und bewegter Sonne.** Beide treffen im geprüften Schattenausschnitt ab dem ersten Bild die Vollauflösungsreferenz. Der bewegte Cache erreicht p95 von 3,875 ms auf der RTX und 7,094 ms auf der Arc. Das Ergebnis gilt für die aktuelle 32 × 16 × 32 m große Szene.

## Finale 20-Sekunden-Reihe

16 Fälle mit jeweils mindestens 20 Sekunden nach Warmlauf. Die Fälle enthalten je 1.132 bis 1.138 GPU-Zeitstempelpaare. Die Regel bewertet p95 und den langsamsten der acht Blockwechsel je Fall.

| GPU | Sonne | Verfahren | GPU p50 / p95 (ms) | p95 im Budget | Blockwechsel max. (Bilder) | Höchstens 2 |
|---|---|---|---:|---|---:|---|
| RTX PRO 500 | fest | 1 | 1,930 / 4,052 | Nein | 1 | Ja |
| RTX PRO 500 | fest | 2a | 1,074 / 1,120 | Ja | 10 | Nein |
| RTX PRO 500 | fest | 2b | 1,073 / 1,117 | Ja | 1 | Ja |
| RTX PRO 500 | fest | 3 | 0,274 / 3,322 | Ja | 1 | Ja |
| RTX PRO 500 | bewegt | 1 | 2,070 / 4,190 | Nein | 1 | Ja |
| RTX PRO 500 | bewegt | 2a | 1,077 / 1,230 | Ja | 1 | Ja |
| RTX PRO 500 | bewegt | 2b | 1,076 / 1,185 | Ja | 1 | Ja |
| RTX PRO 500 | bewegt | 3 | 0,677 / 3,875 | Ja | 1 | Ja |
| Arc Pro 140T | fest | 1 | 8,833 / 12,449 | Nein | 1 | Ja |
| Arc Pro 140T | fest | 2a | 5,258 / 8,336 | Nein | 10 | Nein |
| Arc Pro 140T | fest | 2b | 4,579 / 6,331 | Ja | 1 | Ja |
| Arc Pro 140T | fest | 3 | 1,524 / 2,352 | Ja | 1 | Ja |
| Arc Pro 140T | bewegt | 1 | 8,565 / 12,638 | Nein | 1 | Ja |
| Arc Pro 140T | bewegt | 2a | 5,059 / 8,136 | Nein | 1 | Ja |
| Arc Pro 140T | bewegt | 2b | 5,563 / 7,366 | Ja | 1 | Ja |
| Arc Pro 140T | bewegt | 3 | 4,026 / 7,094 | Ja | 1 | Ja |

Für p50 erfüllen alle RTX-Fälle die 4-ms-Grenze. Auf Arc liegen beide Vollauflösungsfälle über 8 ms. Alle anderen Arc-Fälle liegen beim p50 darunter. Die Hauptreihe lief vom 28.11.2026, 10:59:45 bis 11:10:08 UTC. Basis war Commit `660fa69fab70dfa9cdde0d306da73e520a20e63e`. Node meldete 22.23.5 und Chrome 158.0.8127.89. [Rohdaten](evidence/final/raw.json)

### Blockwechsel und einzelner Sonnenwechsel

| GPU | Sonne | Verfahren | GPU des ersten Änderungsbildes p50 / max (ms) | Bis Soll-Readback p50 / max (ms) | Bis Sollbild p50 / max (Bilder) |
|---|---|---|---:|---:|---:|
| RTX PRO 500 | fest | 1 | 1,95 / 3,61 | 16,5 / 19,9 | 1 / 1 |
| RTX PRO 500 | fest | 2a | 1,09 / 1,15 | 171,9 / 180,2 | 10 / 10 |
| RTX PRO 500 | fest | 2b | 1,08 / 1,13 | 12,8 / 21,7 | 1 / 1 |
| RTX PRO 500 | fest | 3 | 0,32 / 3,38 | 15,3 / 20,6 | 1 / 1 |
| RTX PRO 500 | bewegt | 1 | 1,94 / 3,64 | 8,1 / 13,3 | 1 / 1 |
| RTX PRO 500 | bewegt | 2a | 1,06 / 1,07 | 7,0 / 14,6 | 1 / 1 |
| RTX PRO 500 | bewegt | 2b | 1,07 / 1,22 | 9,6 / 13,1 | 1 / 1 |
| RTX PRO 500 | bewegt | 3 | 0,67 / 0,67 | 10,7 / 14,1 | 1 / 1 |
| Arc Pro 140T | fest | 1 | 7,21 / 10,44 | 17,7 / 21,4 | 1 / 1 |
| Arc Pro 140T | fest | 2a | 5,14 / 6,36 | 170,8 / 176,5 | 10 / 10 |
| Arc Pro 140T | fest | 2b | 4,83 / 10,74 | 17,8 / 25,9 | 1 / 1 |
| Arc Pro 140T | fest | 3 | 2,05 / 4,38 | 16,1 / 23,4 | 1 / 1 |
| Arc Pro 140T | bewegt | 1 | 8,89 / 13,65 | 18,0 / 24,6 | 1 / 1 |
| Arc Pro 140T | bewegt | 2a | 4,97 / 7,21 | 13,8 / 17,1 | 1 / 1 |
| Arc Pro 140T | bewegt | 2b | 4,32 / 7,79 | 13,2 / 18,1 | 1 / 1 |
| Arc Pro 140T | bewegt | 3 | 3,42 / 5,58 | 14,1 / 18,4 | 1 / 1 |

Bei fester Sonne invalidierten 2b und der Face-Cache **4.549 Flächen pro Entfernen** und **5.693 pro Einfügen**. Bei bewegter Sonne berechnet der Cache in jedem Bild alle freiliegenden Flächen. Das sind nach dem Entfernen **112.090**, nach dem Einfügen **113.234**. Der separat gemessene Sonnenwechsel erneuerte bei eingesetztem Block alle **113.234** Einträge in **0,654 ms auf RTX** und **4,594 ms auf Arc**. Im Schattenausschnitt entsprach das Ergebnis pixelgenau der Referenz.

### Speicher

| Verfahren | Spike (MiB) | RTX fest ded. / get. (MiB) | RTX bewegt ded. / get. (MiB) | Arc fest ded. / get. (MiB) | Arc bewegt ded. / get. (MiB) |
|---|---:|---:|---:|---:|---:|
| 1 | 43,60 | 160,55 / 54,30 | 159,13 / 54,20 | 0,00 / 186,79 | 0,00 / 190,04 |
| 2a | 59,42 | 179,67 / 54,23 | 215,09 / 54,35 | 0,00 / 205,97 | 0,00 / 205,99 |
| 2b | 59,85 | 160,36 / 58,02 | 175,48 / 54,20 | 0,00 / 204,98 | 0,00 / 207,60 |
| 3 | 44,90 | 143,91 / 54,07 | 159,11 / 54,20 | 0,00 / 188,66 | 0,00 / 201,73 |

WDDM zeigt den Speicher des Chrome-GPU-Prozesses. Je Fall ist die Stichprobe mit höherem lokalem Verbrauch vor oder nach der Serie angegeben. Die Spike-Spalte summiert angeforderte Puffer und Texturen mit einem maximal großen Zeitstempel-Readback. Swapchain, Treiber-Padding und die späteren Bild-Readbacks kommen hinzu.

### Vollbildfehler und Bildschirmfotos

Beide GPUs meldeten **113.234 freiliegende Flächen**, davon **38.471 im Bild**. Gezählt sind Face-IDs mit mindestens einem Pixel im Positionsbild nach Tiefentest. Die Kapazität von 113.430 IDs umfasst auch Flächen, die erst nach dem Entfernen frei werden.

Der Fehler je Pixel ist die größte absolute Differenz der RGB-Kanäle auf einer Skala von 0 bis 255. Die Werte je Zelle sind **mittlerer Fehler / p95 / Anteil der Pixel mit Fehler > 10**. Das Differenz-PNG zeigt den vierfach verstärkten Fehler, begrenzt auf 255.

| GPU | Verfahren | Feste Sonne, eingeschwungen | Bewegte Sonne, Startwinkel |
|---|---|---|---|
| RTX PRO 500 | 2a | 0,184 / 0 / 0,438 % · [PNG](evidence/final/nvidia-2a-diff.png) | 0,137 / 0 / 0,274 % · [PNG](evidence/final/nvidia-2a-moving-diff.png) |
| RTX PRO 500 | 2b | 0,184 / 0 / 0,438 % · [PNG](evidence/final/nvidia-2b-diff.png) | 0,137 / 0 / 0,274 % · [PNG](evidence/final/nvidia-2b-moving-diff.png) |
| RTX PRO 500 | 3 | 0,256 / 0 / 0,429 % · [PNG](evidence/final/nvidia-3-diff.png) | 0,256 / 0 / 0,429 % · [PNG](evidence/final/nvidia-3-moving-diff.png) |
| Arc Pro 140T | 2a | 0,184 / 0 / 0,440 % · [PNG](evidence/final/intel-2a-diff.png) | 0,137 / 0 / 0,274 % · [PNG](evidence/final/intel-2a-moving-diff.png) |
| Arc Pro 140T | 2b | 0,184 / 0 / 0,440 % · [PNG](evidence/final/intel-2b-diff.png) | 0,137 / 0 / 0,274 % · [PNG](evidence/final/intel-2b-moving-diff.png) |
| Arc Pro 140T | 3 | 0,256 / 0 / 0,430 % · [PNG](evidence/final/intel-3-diff.png) | 0,256 / 0 / 0,430 % · [PNG](evidence/final/intel-3-moving-diff.png) |

Die bewegte Sonne dreht sich pro eingereichtem Bild um **0,05° im Azimut** bei konstanter Elevation. In der finalen Reihe ruft der Pfad in jedem Bild `setSun` auf. Dieser Aufruf verwirft die Historie von 2a und 2b. Beide berechnen bei bewegter Sonne daher jeweils **eine Halbauflösungsphase**. Die GPU-Kosten gehören zu diesem Profil. Die Bildqualität bei durchgehender Akkumulation unter bewegter Sonne bleibt offen. Der frühere `smoke-2` schrieb die Sonnenrichtung direkt und behielt die Historie. [Smoke-Rohdaten](evidence/smoke-2/raw.json)

Die Phasen 0 und 2 unterscheiden sich auf rund 0,59 % der Pixel bei fester Sonne und auf 0,41 % bei bewegter Sonne um mehr als 10 Stufen. Das zeigt phasenabhängige Helligkeitswechsel. Die Wahrnehmbarkeit als Flimmern am Monitor wurde nicht geprüft. Im Differenzbild zeigen sich schmale Treppen an diagonalen Schattenkanten. Beim Face-Cache folgen sie den Voxelgrenzen.

| GPU | Verfahren | Fest | Bewegt |
|---|---|---|---|
| RTX PRO 500 | 1 | [Licht an](evidence/final/nvidia-1-light.png) · [aus](evidence/final/nvidia-1-off.png) | [Licht an](evidence/final/nvidia-1-moving-light.png) · [aus](evidence/final/nvidia-1-moving-off.png) |
| RTX PRO 500 | 2a | [Licht an](evidence/final/nvidia-2a-light.png) · [aus](evidence/final/nvidia-2a-off.png) | [Licht an](evidence/final/nvidia-2a-moving-light.png) · [aus](evidence/final/nvidia-2a-moving-off.png) |
| RTX PRO 500 | 2b | [Licht an](evidence/final/nvidia-2b-light.png) · [aus](evidence/final/nvidia-2b-off.png) | [Licht an](evidence/final/nvidia-2b-moving-light.png) · [aus](evidence/final/nvidia-2b-moving-off.png) |
| RTX PRO 500 | 3 | [Licht an](evidence/final/nvidia-3-light.png) · [aus](evidence/final/nvidia-3-off.png) | [Licht an](evidence/final/nvidia-3-moving-light.png) · [aus](evidence/final/nvidia-3-moving-off.png) |
| Arc Pro 140T | 1 | [Licht an](evidence/final/intel-1-light.png) · [aus](evidence/final/intel-1-off.png) | [Licht an](evidence/final/intel-1-moving-light.png) · [aus](evidence/final/intel-1-moving-off.png) |
| Arc Pro 140T | 2a | [Licht an](evidence/final/intel-2a-light.png) · [aus](evidence/final/intel-2a-off.png) | [Licht an](evidence/final/intel-2a-moving-light.png) · [aus](evidence/final/intel-2a-moving-off.png) |
| Arc Pro 140T | 2b | [Licht an](evidence/final/intel-2b-light.png) · [aus](evidence/final/intel-2b-off.png) | [Licht an](evidence/final/intel-2b-moving-light.png) · [aus](evidence/final/intel-2b-moving-off.png) |
| Arc Pro 140T | 3 | [Licht an](evidence/final/intel-3-light.png) · [aus](evidence/final/intel-3-off.png) | [Licht an](evidence/final/intel-3-moving-light.png) · [aus](evidence/final/intel-3-moving-off.png) |

Die 32 Bildschirmbilder und zwölf Differenzbilder haben 1920 × 1080 Pixel bei DPR 1 bis auf Rundung der Browser-API. WebGPU bestätigte `0x2db9` und `0x7d51`. D3D12 war für beide Geräte der einzige in `chrome://gpu` aufgeführte Backendeintrag mit Zeitstempeln. Die Treiber waren `32.0.15.9713` und `32.0.101.8517`. Windows meldete 60 Hz bei 1920 × 1200. Der Rechner lief am Netz mit „Ausbalanciert“ und Overlay `ded574b5-45a0-4f42-8737-46345c09c238`. Vor und nach der Hauptreihe sowie vor jedem Fall meldete die Prozessprüfung keinen weiteren Chrome-, Playwright- oder Benchmark-Prozess. Die vorhandenen Edge-Hintergrundprozesse stehen in den Rohdaten.

### Auffällige Verteilungen aus dem Smoke

- **Arc 2b bei fester Sonne:** Der Smoke lag bei 9,65 / 18,51 ms (p50 / p95), die Hauptreihe bei **4,579 / 6,331 ms**. p99 liegt bei 7,794 ms. Acht von 1.136 Bildern dauerten länger als 8 ms. 2a hat in der Hauptreihe 60 von 1.132 Bildern über 8 ms und p99 von 11,361 ms. Die System-CPU-Last von 2b lag beim Smoke bei 32,4 % und in der Hauptreihe bei 6,8 %. Der hohe 2b-Wert wiederholte sich im längeren Lauf nicht. Welche Hintergrundlast, Treiberarbeit oder Taktänderung die Streuung verursachte, ist offen. Intel-GPU-Takte wurden nicht erfasst.
- **RTX-Cache bei fester Sonne:** Der Abstand aus dem Smoke wiederholt sich. p25 bis p75 liegen bei **0,273 bis 0,275 ms**. **114 von 1.132 Bildern** liegen über 2 ms, p95 bei 3,322 ms und p99 bei 3,396 ms. Beide Hälften der Serie zeigen die langen Bilder. Die Cache-Berechnung lag außerhalb dieser festen Serie. `nvidia-smi` meldete bei allen 78 zeitlich zugeordneten Stichproben keine aktive Taktbegrenzung. Der Grafiktakt lag im Median bei 502 MHz und der P-State meist bei P4. Die Taktbereiche der kurzen und langen Messfenster überlappen. Die Stichproben bestimmen die Ursache einzelner langer Bilder nicht.

## NVIDIA-Frage · Kontrollmessung mit V3b

Verfahren 1 lief auf beiden GPUs mit halber und voller Kantenlänge. Das Mesh und der Shader blieben gleich. Bei 960 × 540 gibt es ein Viertel der Bildpixel. „Ohne Frame-Limit“ bezeichnet den Chrome-Schalter `--disable-frame-rate-limit`. Bilder/s zählen Einreichungen an WebGPU.

| V3b-Verfahren 1 | RTX p50 / p95 (ms) | RTX Bilder/s | Arc p50 / p95 (ms) | Arc Bilder/s |
|---|---:|---:|---:|---:|
| 1920 × 1080 · Chrome-Standard | 1,93 / 4,06 | 56,8 | 8,50 / 8,72 | 60,0 |
| 960 × 540 · Chrome-Standard | 1,11 / 1,16 | 56,9 | 2,67 / 2,79 | 60,0 |
| 1920 × 1080 · Chrome ohne Frame-Limit | 2,03 / 2,26 | 109,2 | 5,21 / 5,51 | 109,0 |
| 960 × 540 · Chrome ohne Frame-Limit | 0,79 / 1,24 | 109,3 | 2,65 / 2,76 | 108,7 |
| 1920 × 1080 · 30-Hz-Obergrenze | 2,12 / 5,24 | 29,7 | 8,50 / 8,68 | 29,9 |

- **Auflösung:** Mit dem Standard-Limit senkt 960 × 540 p50 auf RTX von 1,93 auf 1,11 ms und auf Arc von 8,50 auf 2,67 ms. Die Zeit skaliert nicht um den Faktor vier. Der Versuch ändert auch die Größe der Raster- und Zwischentexturen. Er misst daher die auflösungsabhängige Arbeit insgesamt.
- **Kadenz:** Der Chrome-Schalter erhöht bei voller Auflösung die Einreichungsrate auf beiden GPUs auf rund 109 Bilder/s. Auf RTX sinkt p95 von 4,06 auf 2,26 ms, während p50 von 1,93 auf 2,03 ms steigt. Der Grafiktakt steigt im Median von 750 auf 1.080 MHz, die Leistungsaufnahme von 12,89 auf 17,23 W. Mit 30-Hz-Obergrenze erreicht die RTX 5,24 ms p95. Auf Arc sinkt p50 ohne Chrome-Limit von 8,50 auf 5,21 ms. Mit 30-Hz-Obergrenze liegt es erneut bei 8,50 ms.
- **Taktbegrenzung:** Bei voller Auflösung meldet die RTX im Standardfall das Software-Leistungslimit in 23 von 77 Stichproben. Ohne Chrome-Limit sind es 74 von 78. Bei halber Auflösung lag die RTX mit Standard-Limit in allen 77 Stichproben in P5 bei einem Speichertakt von 810 MHz. In den vollen Fällen lag der mediane Speichertakt bei 9.001 MHz. Das zeigt unterschiedliche Betriebszustände bei gleicher Hardware. [NVIDIA-Bedeutung von Bit 0x4](https://docs.nvidia.com/deploy/archive/R550/nvml-api/group__nvmlClocksEventReasons.html)

Die erste Arc-Kontrolle bei voller Auflösung erreichte 8,40 / 13,30 ms mit 19,85 % System-CPU-Last. Die Wiederholung erreichte 8,50 / 8,72 ms mit 19,84 %. Die Gesamt-CPU-Last erklärt diese p95-Streuung allein nicht. Der Netzmonitor stoppte den ersten Arc-Halbauflösungsfall um 11:13:52 UTC vor Abschluss. Sein Signal unterscheidet einen ausgelesenen Akkustatus nicht von einer fehlgeschlagenen Netzabfrage. Die Abfrage unmittelbar danach und drei neue Abfragen bestätigten Netzbetrieb. Der unvollständige Fall blieb erhalten. Die Arc-Matrix wurde unter eigenem Tag mit aktivem Netzmonitor neu gemessen. [RTX-Kontrollen und Abbruch](evidence/diagnostic/raw.json) · [Wiederholte Arc-Matrix](evidence/diagnostic-intel/raw.json)

### Vergleich mit V3 A, Stufe 1

Der Referenzlauf servierte die vorhandenen V3-Quellen schreibgeschützt. Die Vollauflösungs-Build-Hashes stimmen mit der ursprünglichen V3-Reihe überein. Bei 960 × 540 änderte der Runner nur die Canvas-Abmessungen im ausgelieferten HTML. Der ursprüngliche V3-Runner misst in Gruppen zu 240 Bildern. Die Kontrollreihe verwendet dieselbe Browser-Messfunktion und wertet die Zeitstempel bis zum ersten Bild ab 20 Sekunden aus. Zwischen den Gruppen kann ein zusätzlicher Bildabstand liegen. [V3-Kontrollrohdaten](evidence/diagnostic-v3/raw.json) · [Ursprüngliche V3-Reihe](../engine-v2-v3-darstellung/evidence/final/raw.json)

| V3 A, Stufe 1 | RTX p50 / p95 (ms) | RTX Bilder/s | Arc p50 / p95 (ms) | Arc Bilder/s |
|---|---:|---:|---:|---:|
| 1920 × 1080 · Chrome-Standard | 11,98 / 12,27 | 60,0 | 14,21 / 16,09 | 59,9 |
| 960 × 540 · Chrome-Standard | 5,11 / 6,16 | 60,0 | 12,98 / 16,33 | 59,9 |
| 1920 × 1080 · Chrome ohne Frame-Limit | 12,25 / 12,46 | 73,9 | 14,85 / 15,91 | 63,6 |
| 960 × 540 · Chrome ohne Frame-Limit | 4,74 / 5,10 | 109,1 | 7,08 / 8,28 | 108,1 |

| RTX-Telemetrie in V3 | Stichproben | Grafik MHz p05 / p50 / p95 | Speicher MHz p05 / p50 / p95 | Leistung p50 (W) | GPU / Speicher aktiv p50 (%) | Temperatur p50 (°C) | P-State und Zahl |
|---|---:|---:|---:|---:|---:|---:|---|
| 1920 × 1080 · Chrome-Standard | 77 | 2377 / 2400 / 2415 | 9001 / 9001 / 9001 | 40,0 | 80 / 2 | 71 | P4 77 |
| 960 × 540 · Chrome-Standard | 78 | 1612 / 1695 / 1815 | 810 / 810 / 9001 | 21,6 | 45 / 3 | 67 | P4 38, P5 40 |
| 1920 × 1080 · Chrome ohne Frame-Limit | 77 | 2565 / 2617 / 2655 | 9001 / 9001 / 9001 | 48,9 | 92 / 2 | 79 | P4 77 |
| 960 × 540 · Chrome ohne Frame-Limit | 78 | 1905 / 1957 / 2197 | 9001 / 9001 / 9001 | 31,2 | 57 / 1 | 74 | P4 78 |

**Belegt:** Der kleine Abstand aus V3 A, Stufe 1 wiederholt sich bei voller Auflösung. Der RTX-Median ist dort **16 % kürzer** als der Arc-Median. In der ursprünglichen V3-Reihe waren es **14 %** bei 15,78 ms gegenüber 18,35 ms. Bei 960 × 540 wächst der Abstand mit Standard-Limit auf **61 %**. Die größere Auflösung kostet die RTX in diesem V3-Vergleich **6,87 ms** zusätzlich, die Arc **1,24 ms**. Die unterschiedlich starke Auflösungsskalierung erklärt, warum der Abstand beim Wechsel auf volle Auflösung schrumpft.

**Ebenfalls gemessen:** Ohne Chrome-Limit steigt bei vollem V3 die RTX-Kadenz von 60,0 auf 73,9 Einreichungen/s und der mediane Grafiktakt von 2.400 auf 2.617 MHz. Die GPU-Bildzeit bleibt bei rund 12 ms. Der relative Abstand zur Arc bleibt bei rund 18 %. Die RTX meldet dabei 80 % beziehungsweise 92 % GPU-Auslastung im Median, P4, 9.001 MHz Speichertakt und in allen 154 Vollauflösungs-Stichproben Taktbegrenzungsmaske 0. WebGPU benutzte die RTX. `display_active` blieb auf RTX in allen V3- und V3b-Stichproben deaktiviert. Damit ist eine aktive RTX-Anzeige keine Voraussetzung für die gemessene Rechenarbeit.

**Offen:** Welche Anteile in V3 auf den Mesh-Pass, Speicherzugriffe oder divergierende Strahlen entfallen, lässt die Auflösungsprobe offen. Die Speicher-Auslastungsangabe von `nvidia-smi` liefert keine gemessene Bandbreite oder Wave-Divergenz. Die Zeit für Kopien zur Anzeige-GPU wurde nicht separat gemessen. Die historische V3-Reihe enthält keine Takt- und Leistungsdaten. Die aktuellen Kontrollen erklären den Auflösungseffekt im reproduzierten Fall A, Stufe 1. Eine gemeinsame Ursache für alle historischen schweren Stufen bleibt offen. Die Auswertung verwendet abgeschlossene Fälle mit bestätigtem Netzbetrieb. Ein Vergleich mit Akkubetrieb gehört nicht zu den Messdaten.

## Aufbau

Der Spike vergleicht Sonnenschatten und Umgebungsverdeckung mit fester Kamera. Die Szene enthält eine 5,75 × 2,75 × 4,75 m große Höhle mit vorgezogenem Dach und einen Voxelkörper mit 32° Gier und 18° Roll. Die Sonne steht 15,6° über dem Horizont. Der gedrehte Körper wirft Schatten auf den Boden. Die Säule vor der Höhle beschattet einen Teil seiner Oberseite.

Das Weltraster misst 32 × 16 × 32 m und enthält bei eingesetztem Edit-Block 280 belegte Blöcke. Der gedrehte Körper hat acht belegte Blöcke im eigenen Raster. V3 prüfte eine Szene mit 1 km Sichtweite. Die Kosten von Verfahren 1 und 2 hängen von der Zahl der Lichtpixel und der Länge der Strahlen ab. Beim Face-Cache hängt die Lichtarbeit von der Zahl der neu berechneten Flächen ab. Die Übertragbarkeit auf größere Szenen ist offen.

Alle Verfahren verwenden das gleiche Mesh. Das Mesh und der Cache enthalten jede freiliegende Fläche mit leerer Nachbarzelle im jeweiligen Raster. Die Kamera bestimmt erst bei der Rasterisierung, welche Flächen im Positionsbild landen. Alle Lichtstrahlen prüfen erst einen 8-m-Grobblock, dann einen 2-m-Block und zuletzt eine Zelle von 0,125 m. Nur belegte Blöcke haben ein Zellbitfeld. Im Körperraster laufen dieselben Strahlen nach einer inversen Transformation. Die Lichtfunktion verwendet einen Sonnenstrahl und vier AO-Strahlen. AO reicht bis 1,5 m.

| Verfahren | Lichtberechnung |
|---|---|
| 1 · Vollauflösung | Ein Lichtsample je Geometriepixel. |
| 2a · Halbauflösung | 960 × 540 mit vier wechselnden Subpixelphasen. Das gleitende Mittel gewichtet den neuen Wert mit 25 %. Bei geändertem Face am bisherigen Sample oder einem Oberflächenwechsel beginnt das Mittel neu. Das Upsampling berücksichtigt Normalen und Tiefe. An dünnen Silhouetten ohne passendes Sample greift die unverschattete Grundannahme. |
| 2b · Halbauflösung mit Historien-Reset | Gleicher Pfad wie 2a. Nach einem Blockwechsel prüft der Shader alle vier Subpixelpositionen eines halbauflösenden Texels gegen dieselbe Invalidierungsmenge wie der Cache. Sobald eine Position betroffen ist, ersetzt der aktuelle Lichtwert die Historie dieses Texels. |
| 3 · Face-Cache | Ein Lichtsample in der Mitte jeder freiliegenden Fläche. Der Compute-Pass läuft beim Start, nach einem Blockwechsel für betroffene Flächen und nach einem Sonnenwechsel für alle freiliegenden Flächen. |
| 0 · Licht aus | Feste Grundbeleuchtung ohne Lichtstrahlen. |

### Welche Face-Einträge verfallen

Der Blockwechsel baut die Meshes des geänderten 16³-Blocks und seiner sechs direkten Nachbarn neu. Für unveränderte Flächen bleiben die Face-IDs stabil.

Die Invalidierung erhält die Grenzen des geänderten Blocks als Parameter und nimmt jede neu freiliegende Fläche auf. Für bestehende Flächen prüft sie, ob ein Strahl vom Flächenmittelpunkt in Sonnenrichtung die erweiterte Blockbox innerhalb von 64 m schneidet. Für AO nimmt sie Flächen bis 1,5 m Abstand auf, wobei die Box in beiden Tests um den Flächenradius und den Startversatz erweitert ist, um auch die Subpixel von 2b abzudecken. Im Cache selbst gehen die Lichtstrahlen ausschließlich vom Flächenmittelpunkt mit Normalenversatz aus.

## Korrektheit des Blockwechsels

Die feste Probe liest 24 × 24 Pixel auf dem Boden. Sie liegt mit 1920 × 1080 bei `x=1119, y=765`. Zwei unabhängig gerenderte Vollauflösungsbilder liefern die Sollwerte für den vorhandenen und den entfernten Block. Die Licht-aus-Readbacks beider Zustände müssen exakt übereinstimmen. Mindestens 95 % der RGB-Werte müssen sich mit Licht um mindestens 20 Stufen ändern.

Bei bewegter Sonne rendert der Runner je Blockzustand eine eigene Vollauflösungsfolge mit 32 Winkeln. Referenz und Blocktest starten beim gleichen Winkel und folgen 0,05° pro eingereichtem Bild bis 1,55°. Jedes Änderungsbild wird nur mit dem entsprechenden Winkel verglichen. Der Lichtkontrast der Referenz wird an allen 32 Winkeln geprüft. Die feste Kamera bleibt auch in dieser Probe erhalten.

Die Toleranz beträgt im Mittel 5 und am p95 10 von 255 Stufen je RGB-Wert. Ein Wechsel zählt ab dem ersten von drei aufeinanderfolgenden Bildern innerhalb beider Grenzen. Der Runner prüft 32 eingereichte Bilder pro Wechsel und protokolliert jede Abweichung. Die Zeit beginnt vor dem lokalen Mesh-Neubau und endet mit dem erfolgreichen GPU-Readback des ersten passenden Bildes. Die Frame-Zahl schließt übersprungene Browser-Callbacks ein. Die Rohdaten enthalten zusätzlich die Zahl eingereichter Bilder. Separat misst ein GPU-Zeitstempelpaar das erste eingereichte Bild nach der Änderung einschließlich aller GPU-Pässe. Die Probe misst den Canvas bis zum Readback. Physischer Scanout am Monitor bleibt offen.

Die Fehlerprobe ließ vorübergehend die Schatteninvalidierung weg. Auf Intel scheiterten alle vier Entfernungen des Blocks an der Toleranz. Nach 32 Bildern lag die mittlere Abweichung noch bei 84,23 und das p95 bei 100 RGB-Stufen. Die vier Einfügungen passten weiterhin zum Sollbild. Der Runner endete mit Exit 1. [Rohdaten der Fehlerprobe](evidence/fault-missing-shadow-invalidation/raw.json)

Nach Wiederherstellung der Invalidierung lagen im ersten Smoke dieselben Intel-Referenzpixel vor. Der Cache bestand dort alle acht Wechsel. Die Fassung mit gleitendem Mittel ist in `smoke-2` als 2a enthalten. [Erster Smoke vor dem Review](evidence/smoke/raw.json)

## Reproduktion

Aus dem Ordner dieses Berichts mit den vorhandenen V3-Werkzeugen ausführen. Je Lauf einen neuen Tag wählen.

```powershell
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
$env:V3_NODE_MODULES = 'C:/IFI_SourceCode/Temp/Hestia/reference-660fa69f/apps/weltraum-browser/node_modules'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$runner = (Resolve-Path -LiteralPath './run.mjs').Path
& $node $runner --smoke --tag=smoke-repro
& $node $runner --measure --tag=final-repro
& $node $runner --diagnostic --tag=diagnostic-repro
& $node $runner --diagnostic --v3-reference --tag=diagnostic-v3-repro
```

Der Runner prüft vor jedem Fall den Netzbetrieb und die Prozessliste. Während der Reihe prüft ein Windows-Helfer alle 500 ms den Netzstatus. Bei erkanntem Verlust der Netzversorgung bricht der Runner die Messreihe ab. Er erfasst je Fall das Windows-Energieschema und den Overlay-Modus, WDDM-Speicher, CPU-Last und das Chrome-Backend. Sichtbares Chrome startet pro Fall mit eigenem Profil. WebGPU-Geräte-ID und DXGI-LUID müssen zur angeforderten GPU passen.

Die Zeitstempel umschließen den ersten Rasterpass bis zum Ende des Canvas-Passes. CPU-Arbeit, Bild-Readbacks und Compositor sind außerhalb dieser Zeitspanne. Statische Screenshots kommen aus Playwright. Das bewegte Lichtbild stammt aus dem Canvas-Readback bei Startwinkel und Subpixelphase 0, damit es über Verfahren und Adapter reproduzierbar bleibt.

Der Sandbox-Start stoppte mit `spawn EPERM` beim Aufruf von Git aus Node. Die Windows-Messabfrage meldete „Zugriff verweigert“. Die folgenden Smoke-Läufe liefen mit Freigabe. Die Rohdaten der Vorläufe enthalten einen zu breiten Prozessfilter, zwei WGSL-Kompilierfehler sowie die Korrekturen für den DPR-Rundungswert und den PNG-Export. [Erster Vorlauf](evidence/smoke-intel-check/raw.json) · [WGSL 1](evidence/smoke-intel/raw.json) · [WGSL 2](evidence/smoke-reference/raw.json) · [DPR](evidence/smoke-reference-v2/raw.json) · [PNG](evidence/smoke-reference-v3/raw.json)

## Entscheidungsregel

Maßgeblich ist p95 der GPU-Zeit mit höchstens 4 ms auf NVIDIA und 8 ms auf Intel. p50 dient als Zusatzwert. Alle acht Blockwechsel müssen spätestens beim zweiten Browser-Frame innerhalb der Toleranz liegen. Die Regel gilt getrennt für beide Sonnenprofile. Die Vollbildfehler dienen der Bewertung der Bildqualität.
