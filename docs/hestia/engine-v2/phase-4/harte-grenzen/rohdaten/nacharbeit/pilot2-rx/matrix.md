# Auswertung der sichtbaren Chrome-Läufe

10/10 SIMD6-Pflichtläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 10 von 11 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | simd-6t | [1](F1/simd-6t-1.json) | 600 | 8.730 | 1.536 | 0 | – | PASS / 4568 | PASS / 0 | 29.801 (>15 %) | – |
| F2 | simd-6t | [1](F2/simd-6t-1.json) | 900 | 6.180 | 1.757 | 0 | – | PASS / 6000 | PASS / 0 | 21.733 (>15 %) | – |
| F3 | simd-6t | [1](F3/simd-6t-1.json) | 900 | 3.885 | 0.529 | 0 | – | PASS / 4276 | PASS / 0 | 21.254 (>15 %) | – |
| F4 | simd-6t | [1](F4/simd-6t-1.json) | 901 | 7.110 | 3.912 | 0 | – | PASS / 6000 | PASS / 1407 | 25.831 (>15 %) | – |
| F5 | simd-6t | [1](F5/simd-6t-1.json) | 900 | 7.855 | 3.384 | 0 | – | PASS / 6000 | PASS / 23 | 21.225 (>15 %) | – |
| F6 | simd-6t | [1](F6/simd-6t-1.json) | 900 | 6.000 | 1.663 | 0 | – | PASS / 5508 | PASS / 0 | 16.936 (>15 %) | – |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json) | 1800 | 14.080 | 8.073 | 0 | – | PASS / 6000 | PASS / 302 | 26.156 (>15 %) | – |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json) | 600 | 10.610 | 4.575 | 0 | – | PASS / 6000 | PASS / 0 | 22.792 (>15 %) | – |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json) | 600 | 11.105 | 3.529 | 0 | – | PASS / 5999 | PASS / 0 | 13.900 | – |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json) | 240 | 8.615 | 1.384 | 0 | – | PASS / 5856 | PASS / 0 | 25.420 (>15 %) | – |

## Nacharbeit G1–G5 und G9 je SIMD6-Pflichtlauf

G1 begrenzt den gesamten Schritt auf 16,7 ms. G2 begrenzt jeden Zeitrest nach Abzug der Rapier-Zeit auf 8 ms. G3 begrenzt das höchste 60er-Mittel auf 8 ms. G4 zeigt die Einzelmaße B–E weiter unten. Die Fremdlast wird je Lauf ausgewiesen.

| Fall und Lauf | G1 | G2 / Restmax. (ms) / Restschritte >8 | G3 / 60er-Mittel (ms) | G5 Arbeitsgrenze und Bilanz | G9 Fremdlastmax. |
|---|---|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | PASS / 5.375 / 0 | PASS / 1.536 | PASS | 29.801 % (>15 %) |
| [F2 1](F2/simd-6t-1.json) | PASS | PASS / 5.810 / 0 | PASS / 1.757 | PASS | 21.733 % (>15 %) |
| [F3 1](F3/simd-6t-1.json) | PASS | PASS / 3.670 / 0 | PASS / 0.529 | PASS | 21.254 % (>15 %) |
| [F4 1](F4/simd-6t-1.json) | PASS | PASS / 6.860 / 0 | PASS / 3.912 | PASS | 25.831 % (>15 %) |
| [F5 1](F5/simd-6t-1.json) | PASS | PASS / 7.650 / 0 | PASS / 3.384 | PASS | 21.225 % (>15 %) |
| [F6 1](F6/simd-6t-1.json) | PASS | PASS / 5.425 / 0 | PASS / 1.663 | PASS | 16.936 % (>15 %) |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | PASS / 7.515 / 0 | FAIL / 8.073 | PASS | 26.156 % (>15 %) |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | FAIL / 9.955 / 1 | PASS / 4.575 | PASS | 22.792 % (>15 %) |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | FAIL / 9.625 / 1 | PASS / 3.529 | PASS | 13.900 % |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | FAIL / 8.295 / 2 | PASS / 1.384 | PASS | 25.420 % (>15 %) |

## B · Trennschnitt und Kontrollpräfix

Das volle Angebot enthält 600 Schnitte. Die Kontrolle wiederholt exakt dasselbe Präfix bis einschließlich Trennschnitt 112 und bietet danach keine weiteren Schnitte an. Die Übernahme stammt aus dem Belegungsbit der Schnittmitte in der Veröffentlichung des Produkt-Workers. Als erste Ablösung zählt der erste Wechsel von Gelände in den Fragmentbestand. Die Grenze von 120 Schritten gilt ab dem Angebot.

| Lauf | B | Voller Lauf Angebot / Übernahme / Ablösung | Differenz Angebot / Übernahme (Schritte) | Kontrolle Angebot / Übernahme / Ablösung | Differenz Kontrolle Angebot / Übernahme | Fremdlast Kontrolle |
|---|---|---|---|---|---|---|
| [Lauf 1](hall-roof-cuts/simd-6t-1.json) · [Kontrolle](hall-roof-cuts-control/simd-6t-1.json) | PASS | 112 / 119 / 214 | 102 / 95 | 112 / 119 / 177 | 65 / 58 | 15.094 % (>15 %) |

## C, D und E · Freigabe und Physik

C vergleicht das größte beobachtete Alter wartender und bereits freigegebener Teile sowie laufender und abgeschlossener Pläne mit 300 Schritten. Am Ende des Kugelfalls dürfen höchstens 200 Teile warten. Die Zahl ihrer Geländezellen und das Endalter werden getrennt ausgewiesen.
Für D zählt der erste gemessene Bewegungsschritt. E nennt den ersten Rapier-Aufruf ab der ersten Körperfreigabe. Die Spalte enthält die direkte Rapier-Zeit und die Dauer einschließlich Physik-Wrapper.

| Fall und Lauf | C | Peak exakt gezählter Teile / Ende | Peak gemeldeter Gelände-Zellen / Ende | Schritte mit unvollständiger Zählung | Höchstalter abgetrennt / freigegeben / Plan / Körperaufprall | Endalter abgetrennt / Plan / Körperaufprall | D / Bewegung | E / Freigabe → Physik / Rapier / Wrapper (ms) |
|---|---|---|---|---:|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 2.530 / 2.615 |
| [F2 1](F2/simd-6t-1.json) | PASS | 34 / 0 | 347 / 0 | 0 | 4 / 5 / 1 / 0 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 1.825 / 2.070 |
| [F3 1](F3/simd-6t-1.json) | PASS | 33 / 0 | 298 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 0.685 / 0.795 |
| [F4 1](F4/simd-6t-1.json) | PASS | 81 / 0 | 83759 / 0 | 183 | 179 / 180 / 229 / 228 | 0 / 0 / 0 | PASS / 64 | PASS / 61 → 61 / 1.890 / 1.980 |
| [F5 1](F5/simd-6t-1.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 22 / 23 / 23 / 5 | 0 / 0 / 0 | – / 74 | PASS / 73 → 73 / 1.150 / 1.230 |
| [F6 1](F6/simd-6t-1.json) | PASS | 63 / 0 | 651 / 0 | 1 | 5 / 6 / 2 / 1 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 2.360 / 2.495 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | 538 / 0 | 29065 / 0 | 1149 | 216 / 216 / 232 / 79 | 0 / 0 / 0 | – / 3 | PASS / 3 → 3 / 0.655 / 0.725 |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | 14 / 50178 (unvollständig) | 66816 / 4121 (unvollständig) | 375 | 177 / 128 / 106 / 99 | 47 / 99 / 99 | – / 214 | PASS / 214 → 214 / 0.260 / 0.300 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | 367 / 0 | 3061 / 0 | 73 | 47 / 30 / 71 / 62 | 0 / 0 / 0 | – / 67 | PASS / 66 → 66 / 0.980 / 1.085 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | 1 / 0 | 100352 / 0 | 5 | 13 / 14 / 93 / 92 | 0 / 0 / 0 | PASS / 28 | PASS / 28 → 28 / 0.085 / 0.125 |

Die Aufnahme beanstandete 1832 weitere Schritte, in denen eine unvollständige Zählung gemeldet wurde. Die Rohdaten wurden mit der Bestandsregel für exakte Zählungen erneut ausgewertet. Das ursprüngliche Aufnahmeurteil bleibt im Einzelergebnis und Konsolenprotokoll erhalten.

## G7 · Serielle Vergleichsläufe und Haufen-Uhrläufe

Der rechnerische Faktor ist min(1, 1000 ms / größte 60er-Summe Kernzeit). Er schätzt die Zeitdehnung allein aus der Kernzeit der gemessenen Schritte.
Für Haufen 800 wird zusätzlich die tatsächliche 60-Hz-Produkt-Uhr ausgewiesen. Die Werte beruhen auf vollen einsekündigen Worker-Fenstern.

| Fall und Lauf | Langschritte | Rechnerischer Faktor | Produkt-Uhr min. / Mittel / volle Sekunden unter 60 Schritten | Fremdlastmax. |
|---|---:|---:|---|---|

## A · Kalibrierung je Arbeitsart

Die gemessene Gesamtzeit enthält auch Aufrufe ohne Einheiten. Die Rate teilt die gebuchten Einheiten durch die Zeit der Schritte mit Einheiten. Nullzeit trotz Einheiten kann durch die Taktauflösung entstehen.
Fenster beginnen je Szene und Arbeitsart neu, enthalten mindestens 1.000 gebuchte Einheiten und schließen gemessene Zeit ohne Einheiten zwischen den Buchungen ein. Der kurze Rest am Ende einer Szene bleibt getrennt. Das JSON enthält die einzelnen Fenster und die P50-/P99-Werte der geladenen Rohdaten.

| Bauart | Arbeitsart | Einheiten | Schritte mit Einheiten | Davon mit 0 ms | Zeit aller Schritte (ms) | Zeit der Schritte mit Einheiten (ms) | Einheiten je ms |
|---|---|---:|---:|---:|---:|---:|---:|
| simd-6t | edit | 674190 | 1254 | 388 | 331.185 | 322.125 | 2092.945 |
| simd-6t | stability | 2264387 | 1133 | 3 | 1435.905 | 1435.905 | 1576.975 |
| simd-6t | connectivity | 373795 | 328 | 0 | 311.915 | 311.915 | 1198.387 |
| simd-6t | searchSetup | 271183 | 419 | 15 | 168.155 | 167.745 | 1616.638 |
| simd-6t | bodyPlanning | 62544 | 1039 | 293 | 50.205 | 49.630 | 1260.206 |
| simd-6t | bodyFormation | 129299 | 1190 | 68 | 78.200 | 78.165 | 1654.180 |
| simd-6t | release | 1027004 | 1169 | 10 | 287.625 | 284.925 | 3604.471 |
| simd-6t | colliderBuild | 1544308 | 1741 | 0 | 827.680 | 827.530 | 1866.166 |
| simd-6t | retirement | 3686512 | 7136 | 3909 | 1355.595 | 1355.340 | 2719.991 |
| simd-6t | impactFracture | 197740 | 1185 | 4 | 135.380 | 135.170 | 1462.899 |

| Bauart | Arbeitsart | Abgeschlossene Fenster | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |
|---|---|---:|---:|---:|
| simd-6t | edit | 344 | 2040 | 3.615 |
| simd-6t | stability | 1035 | 1831 | 0.870 |
| simd-6t | connectivity | 204 | 2276 | 1.435 |
| simd-6t | searchSetup | 161 | 4457 | 3.295 |
| simd-6t | bodyPlanning | 52 | 5671 | 5.515 |
| simd-6t | bodyFormation | 98 | 3699 | 5.535 |
| simd-6t | release | 487 | 3850 | 5.685 |
| simd-6t | colliderBuild | 751 | 1076 | 0.850 |
| simd-6t | retirement | 1441 | 3446 | 1.055 |
| simd-6t | impactFracture | 105 | 3586 | 3.405 |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| damageMs | 9.630 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |
| queueDisconnectedMs | 9.625 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |
| stabilityMs | 9.560 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| impactBodyPlanningMs | 8.255 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| connectivityMs | 6.850 | [hall-roof-cuts-control simd-6t-1](hall-roof-cuts-control/simd-6t-1.json) |
| returnMs | 6.805 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| directEditsMs | 6.375 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| generateMs | 5.625 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| rapierTransferMs | 5.595 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| invalidateReleasesMs | 5.160 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| searchSetupMs | 4.475 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| releaseMs | 4.420 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| formationMs | 4.030 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| returnColliderMs | 3.985 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| releaseColliderMs | 2.820 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| releasePrepareMs | 2.725 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| applyMs | 1.325 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| impactBodyTransferMs | 0.585 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 8941 Schritte in 11 Läufen. 0 Schritte verletzten die Regel `Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: 164. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 600 | 1 | 6 | 6 | 984 | 4007 | 60741 |
| F2 | 900 | 11 | 52 | 52 | 8528 | 24335 | 415573 |
| F3 | 900 | 9 | 44 | 44 | 7216 | 14083 | 75417 |
| F4 | 901 | 153 | 306 | 306 | 50184 | 823844 | 1838721 |
| F5 | 900 | 9 | 64 | 64 | 10496 | 73551 | 420529 |
| F6 | 900 | 21 | 95 | 95 | 15580 | 142728 | 366870 |
| hall-spheres | 1800 | 613 | 776 | 776 | 127264 | 1908418 | 3771693 |
| hall-roof-cuts | 600 | 95 | 131 | 131 | 21484 | 107787 | 1742090 |
| sphere-burst | 600 | 36 | 136 | 136 | 22304 | 795993 | 1293700 |
| hall-roof | 240 | 0 | 0 | 0 | 0 | 0 | 245628 |
| hall-roof-cuts-control | 600 | 4 | 36 | 36 | 5904 | 66576 | 612311 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| Pflichtläufe | 8341 | 0 | 9.955 | 10.610 | 0.655 | damageMs (9.630 ms) | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json), Schritt 405 |
| Zusätzliche Läufe | 600 | 0 | 8.755 | 8.780 | 0.025 | damageMs (8.315 ms) | [hall-roof-cuts-control simd-6t-1](hall-roof-cuts-control/simd-6t-1.json), Schritt 14 |

### G2-Einzelschritte über 8 ms Restzeit

| SIMD6-Pflichtlauf | Schritt | Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase | Gebuchte Einheiten / verfügbar | Drei längste Arbeitsarten (ms / Einheiten) |
|---|---:|---:|---:|---:|---|---|---|
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | 405 | 9.955 | 10.610 | 0.655 | damageMs 9.630 | 4450 / 6000 | release 9.625 / 3200, retirement 0.185 / 1004, impactFracture 0.040 / 246 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | 78 | 9.625 | 11.105 | 1.480 | damageMs 9.570 | 3429 / 6000 | stability 9.560 / 3428, edit 0.005 / 0, searchSetup 0.005 / 0 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | 1 | 8.075 | 8.615 | 0.540 | directEditsMs 4.675 | 3608 / 6000 | colliderBuild 2.440 / 2614, edit 2.235 / 293, connectivity 1.305 / 673 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | 92 | 8.295 | 8.410 | 0.115 | impactBodyPlanningMs 8.255 | 4001 / 6000 | impactFracture 8.260 / 4000, edit 0.000 / 0, stability 0.000 / 0 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 110 → 64 | -46 | 900 → 900 | 18.3045 % → 26.1623 % | 1381 → 901 | 22.4404 % → 26.1623 % | 1.4178 % → 1.7037 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 3 | 1 | 1800 → 1800 | 28.5697 % → 53.9972 % | 1800 → 1800 | 28.5697 % → 53.9972 % | 3.4794 % → 27.0815 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 82 → 28 | -54 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 61 | 64 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 3 | 3 | – | 124 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | 214 | 214 | – | 75 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 1 | 66 | 67 | 60 | 58 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 28 | 28 | – | 0 |
