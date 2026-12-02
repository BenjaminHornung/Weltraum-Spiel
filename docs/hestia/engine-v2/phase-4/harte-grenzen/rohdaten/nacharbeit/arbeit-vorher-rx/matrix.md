# Auswertung der sichtbaren Chrome-Läufe

10/10 Bezugsläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 10 von 10 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | simd-6t | [1](F1/simd-6t-1.json) | 600 | 12.910 | 1.544 | 0 | – | PASS / 6000 | PASS / 0 | 31.949 (>15 %) | – |
| F2 | simd-6t | [1](F2/simd-6t-1.json) | 900 | 14.755 | 2.491 | 0 | – | PASS / 6000 | PASS / 0 | 32.988 (>15 %) | – |
| F3 | simd-6t | [1](F3/simd-6t-1.json) | 900 | 12.765 | 1.268 | 0 | – | PASS / 6000 | PASS / 0 | 34.974 (>15 %) | – |
| F4 | simd-6t | [1](F4/simd-6t-1.json) | 1381 | 14.125 | 2.804 | 0 | – | PASS / 6000 | PASS / 816 | 24.741 (>15 %) | – |
| F5 | simd-6t | [1](F5/simd-6t-1.json) | 900 | 14.965 | 4.095 | 0 | – | PASS / 6000 | PASS / 0 | 34.781 (>15 %) | – |
| F6 | simd-6t | [1](F6/simd-6t-1.json) | 900 | 14.140 | 2.242 | 0 | – | PASS / 6000 | PASS / 0 | 28.691 (>15 %) | – |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json) | 1800 | 20.725 | 5.367 | 1 | – | PASS / 6000 | PASS / 363 | 22.338 (>15 %) | – |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json) | 600 | 8.285 | 3.531 | 0 | – | PASS / 6000 | PASS / 0 | 20.262 (>15 %) | – |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json) | 600 | 11.035 | 3.933 | 0 | – | PASS / 6000 | PASS / 26 | 23.165 (>15 %) | – |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json) | 240 | 12.195 | 1.754 | 0 | – | PASS / 6000 | PASS / 0 | 20.262 (>15 %) | – |

## A · Kalibrierung je Arbeitsart

Die gemessene Gesamtzeit enthält auch Aufrufe ohne Einheiten. Die Rate teilt die gebuchten Einheiten durch die Zeit der Schritte mit Einheiten. Nullzeit trotz Einheiten kann durch die Taktauflösung entstehen.
Fenster beginnen je Szene und Arbeitsart neu, enthalten mindestens 1.000 gebuchte Einheiten und schließen gemessene Zeit ohne Einheiten zwischen den Buchungen ein. Der kurze Rest am Ende einer Szene bleibt getrennt. Das JSON enthält die einzelnen Fenster und die P50-/P99-Werte der geladenen Rohdaten.

| Bauart | Arbeitsart | Einheiten | Schritte mit Einheiten | Davon mit 0 ms | Zeit aller Schritte (ms) | Zeit der Schritte mit Einheiten (ms) | Einheiten je ms |
|---|---|---:|---:|---:|---:|---:|---:|
| simd-6t | edit | 903666 | 1086 | 0 | 410.565 | 401.680 | 2249.716 |
| simd-6t | stability | 4530838 | 1073 | 0 | 1621.255 | 1621.255 | 2794.649 |
| simd-6t | connectivity | 4240462 | 1150 | 0 | 2059.025 | 2059.025 | 2059.451 |
| simd-6t | searchSetup | 5142114 | 1445 | 1 | 2190.205 | 2189.795 | 2348.217 |
| simd-6t | bodyPlanning | 74278 | 847 | 176 | 31.990 | 31.575 | 2352.431 |
| simd-6t | bodyFormation | 1097363 | 1237 | 171 | 65.925 | 65.915 | 16648.153 |
| simd-6t | release | 2265576 | 972 | 12 | 192.790 | 192.030 | 11798.032 |
| simd-6t | colliderBuild | 2299911 | 1778 | 2 | 664.285 | 663.700 | 3465.287 |
| simd-6t | retirement | 1940859 | 7104 | 4270 | 801.840 | 801.445 | 2421.700 |
| simd-6t | impactFracture | 198317 | 726 | 3 | 107.080 | 106.805 | 1856.814 |

| Bauart | Arbeitsart | Abgeschlossene Fenster | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |
|---|---|---:|---:|---:|
| simd-6t | edit | 343 | 845 | 2.540 |
| simd-6t | stability | 1050 | 2019 | 0.235 |
| simd-6t | connectivity | 1036 | 2084 | 1.080 |
| simd-6t | searchSetup | 1281 | 1552 | 0.285 |
| simd-6t | bodyPlanning | 59 | 2546 | 3.915 |
| simd-6t | bodyFormation | 425 | 4511 | 1.535 |
| simd-6t | release | 819 | 1304 | 1.240 |
| simd-6t | colliderBuild | 1033 | 576 | 0.245 |
| simd-6t | retirement | 959 | 3987 | 1.780 |
| simd-6t | impactFracture | 118 | 1456 | 2.345 |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| hall-spheres simd-6t-1 | 1 | 20.725 | [JSON](hall-spheres/simd-6t-1.json) | [Gzip](hall-spheres/simd-6t-1.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 1 | 20.725 | 13.590 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| damageMs | 14.720 | [F2 simd-6t-1](F2/simd-6t-1.json) |
| stabilityMs | 14.720 | [F2 simd-6t-1](F2/simd-6t-1.json) |
| connectivityMs | 11.015 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| returnMs | 10.835 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| impactBodyPlanningMs | 6.410 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| searchSetupMs | 6.085 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| directEditsMs | 3.875 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| releaseMs | 3.785 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| rapierTransferMs | 3.700 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| releaseColliderMs | 3.225 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| generateMs | 3.035 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| queueDisconnectedMs | 2.675 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| invalidateReleasesMs | 2.430 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| releasePrepareMs | 2.195 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| returnColliderMs | 1.675 | [F6 simd-6t-1](F6/simd-6t-1.json) |
| formationMs | 1.645 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| applyMs | 1.045 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| impactBodyTransferMs | 0.395 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 8821 Schritte in 10 Läufen. 0 Schritte verletzten die Regel `650 × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 600 | 1 | 6 | 6 | 3900 | 6547 | 114894 |
| F2 | 900 | 36 | 56 | 56 | 36400 | 52384 | 1187284 |
| F3 | 900 | 79 | 521 | 521 | 338650 | 421951 | 571580 |
| F4 | 1381 | 64 | 188 | 188 | 122200 | 1451778 | 3966069 |
| F5 | 900 | 7 | 42 | 42 | 27300 | 95126 | 852584 |
| F6 | 900 | 44 | 94 | 94 | 61100 | 148186 | 736576 |
| hall-spheres | 1800 | 93 | 93 | 93 | 60450 | 193669 | 9105459 |
| hall-roof-cuts | 600 | 0 | 0 | 0 | 0 | 0 | 3600000 |
| sphere-burst | 600 | 33 | 84 | 84 | 54600 | 245493 | 1667125 |
| hall-roof | 240 | 0 | 0 | 0 | 0 | 0 | 891813 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| Pflichtläufe | 8821 | 0 | 16.250 | 16.520 | 0.270 | damageMs (3.955 ms) | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json), Schritt 1 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 100 | 110 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 2 | 2 | – | 50 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | – | – | – | 0 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 82 | 82 | – | 0 |
