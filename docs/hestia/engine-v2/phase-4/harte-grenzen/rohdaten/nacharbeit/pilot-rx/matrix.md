# Auswertung der sichtbaren Chrome-Läufe

10/10 SIMD6-Pflichtläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 7 von 11 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | simd-6t | [1](F1/simd-6t-1.json) | 600 | 6.915 | 1.292 | 0 | – | PASS / 6000 | PASS / 0 | 23.938 (>15 %) | – |
| F2 | simd-6t | [1](F2/simd-6t-1.json) | 900 | 8.215 | 1.336 | 0 | – | PASS / 6000 | PASS / 0 | 50.983 (>15 %) | – |
| F3 | simd-6t | [1](F3/simd-6t-1.json) | 900 | 5.470 | 0.744 | 0 | – | PASS / 6000 | PASS / 0 | 26.908 (>15 %) | – |
| F4 | simd-6t | [1](F4/simd-6t-1.json) | 2161 | 12.065 | 3.310 | 0 | – | PASS / 6000 | PASS / 160 | 26.136 (>15 %) | – |
| F5 | simd-6t | [1](F5/simd-6t-1.json) | 900 | 7.730 | 3.473 | 0 | – | PASS / 6000 | PASS / 17 | 8.882 | – |
| F6 | simd-6t | [1](F6/simd-6t-1.json) | 900 | 5.730 | 1.447 | 0 | – | PASS / 6000 | PASS / 0 | 13.984 | – |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json) | 1800 | 13.565 | 6.215 | 0 | – | PASS / 6000 | PASS / 623 | 9.305 | – |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json) | 600 | 7.435 | 3.486 | 0 | – | PASS / 6000 | PASS / 224 | 9.384 | – |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json) | 600 | 9.910 | 3.833 | 0 | – | PASS / 6000 | PASS / 0 | 15.647 (>15 %) | – |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json) | 240 | 24.955 | 1.692 | 1 | – | PASS / 6000 | PASS / 0 | 15.576 (>15 %) | – |

## Nacharbeit G1–G5 und G9 je SIMD6-Pflichtlauf

G1 begrenzt den gesamten Schritt auf 16,7 ms. G2 begrenzt jeden Zeitrest nach Abzug der Rapier-Zeit auf 8 ms. G3 begrenzt das höchste 60er-Mittel auf 8 ms. G4 zeigt die Einzelmaße B–E weiter unten. Die Fremdlast wird je Lauf ausgewiesen.

| Fall und Lauf | G1 | G2 / Restmax. (ms) / Restschritte >8 | G3 / 60er-Mittel (ms) | G5 Arbeitsgrenze und Bilanz | G9 Fremdlastmax. |
|---|---|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | PASS / 6.845 / 0 | PASS / 1.292 | PASS | 23.938 % (>15 %) |
| [F2 1](F2/simd-6t-1.json) | PASS | FAIL / 8.185 / 1 | PASS / 1.336 | PASS | 50.983 % (>15 %) |
| [F3 1](F3/simd-6t-1.json) | PASS | PASS / 5.310 / 0 | PASS / 0.744 | PASS | 26.908 % (>15 %) |
| [F4 1](F4/simd-6t-1.json) | PASS | FAIL / 12.050 / 1 | PASS / 3.310 | PASS | 26.136 % (>15 %) |
| [F5 1](F5/simd-6t-1.json) | PASS | PASS / 7.715 / 0 | PASS / 3.473 | PASS | 8.882 % |
| [F6 1](F6/simd-6t-1.json) | PASS | PASS / 4.695 / 0 | PASS / 1.447 | PASS | 13.984 % |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | FAIL / 11.420 / 1 | PASS / 6.215 | PASS | 9.305 % |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | PASS / 7.410 / 0 | PASS / 3.486 | PASS | 9.384 % |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | FAIL / 9.775 / 1 | PASS / 3.833 | PASS | 15.647 % (>15 %) |
| [hall-roof 1](hall-roof/simd-6t-1.json) | FAIL | FAIL / 24.895 / 4 | PASS / 1.692 | PASS | 15.576 % (>15 %) |

## B · Trennschnitt und Kontrollpräfix

Das volle Angebot enthält 600 Schnitte. Die Kontrolle wiederholt exakt dasselbe Präfix bis einschließlich Trennschnitt 112 und bietet danach keine weiteren Schnitte an. Die Übernahme stammt aus dem Belegungsbit der Schnittmitte in der Veröffentlichung des Produkt-Workers. Als erste Ablösung zählt der erste Wechsel von Gelände in den Fragmentbestand. Die Grenze von 120 Schritten gilt ab dem Angebot.

| Lauf | B | Voller Lauf Angebot / Übernahme / Ablösung | Differenz Angebot / Übernahme (Schritte) | Kontrolle Angebot / Übernahme / Ablösung | Differenz Kontrolle Angebot / Übernahme | Fremdlast Kontrolle |
|---|---|---|---|---|---|---|
| [Lauf 1](hall-roof-cuts/simd-6t-1.json) · [Kontrolle](hall-roof-cuts-control/simd-6t-1.json) | PASS | 112 / 124 / 179 | 67 / 55 | 112 / 124 / 175 | 63 / 51 | 17.457 % (>15 %) |

## C, D und E · Freigabe und Physik

C vergleicht das größte beobachtete Alter wartender und bereits freigegebener Teile sowie laufender und abgeschlossener Pläne mit 300 Schritten. Am Ende des Kugelfalls dürfen höchstens 200 Teile warten. Die Zahl ihrer Geländezellen und das Endalter werden getrennt ausgewiesen.
Für D zählt der erste gemessene Bewegungsschritt. E nennt den ersten Rapier-Aufruf ab der ersten Körperfreigabe. Die Spalte enthält die direkte Rapier-Zeit und die Dauer einschließlich Physik-Wrapper.

| Fall und Lauf | C | Wartende Teile max. / Ende | Noch Gelände-Zellen max. / Ende | Schritte mit unvollständiger Zählung | Höchstalter abgetrennt / freigegeben / Plan / Körperaufprall | Endalter abgetrennt / Plan / Körperaufprall | D / Bewegung | E / Freigabe → Physik / Rapier / Wrapper (ms) |
|---|---|---|---|---:|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 1.025 / 1.145 |
| [F2 1](F2/simd-6t-1.json) | PASS | 34 / 0 | 347 / 0 | 0 | 1 / 2 / 1 / 0 | 0 / 0 / 0 | – / 56 | PASS / 51 → 51 / 0.665 / 0.760 |
| [F3 1](F3/simd-6t-1.json) | PASS | 33 / 0 | 298 / 0 | 0 | 1 / 2 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 0.575 / 0.675 |
| [F4 1](F4/simd-6t-1.json) | PASS | 125 / 0 | 84171 / 0 | 119 | 180 / 181 / 231 / 230 | 0 / 0 / 0 | PASS / 55 | PASS / 55 → 55 / 0.460 / 0.545 |
| [F5 1](F5/simd-6t-1.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 22 / 23 / 23 / 3 | 0 / 0 / 0 | – / 73 | PASS / 72 → 72 / 1.180 / 1.270 |
| [F6 1](F6/simd-6t-1.json) | PASS | 63 / 0 | 651 / 0 | 0 | 5 / 6 / 4 / 3 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 0.600 / 0.690 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | 883 / 0 | 59421 / 0 | 750 | 226 / 227 / 184 / 146 | 0 / 0 / 0 | – / 2 | PASS / 2 → 2 / 1.595 / 1.680 |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | 37 / 0 | 67008 / 0 | 177 | 167 / 168 / 155 / 79 | 0 / 79 / 79 | – / 179 | PASS / 179 → 179 / 0.260 / 0.310 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | 449 / 0 | 3607 / 0 | 68 | 56 / 57 / 78 / 77 | 0 / 0 / 0 | – / 80 | PASS / 79 → 79 / 1.015 / 1.115 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | 1 / 0 | 100352 / 0 | 1 | 11 / 12 / 93 / 92 | 0 / 0 / 0 | PASS / 18 | PASS / 18 → 18 / 0.090 / 0.145 |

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
| simd-6t | edit | 720432 | 1160 | 403 | 382.535 | 373.120 | 1930.832 |
| simd-6t | stability | 4403923 | 1158 | 6 | 1344.840 | 1344.840 | 3274.682 |
| simd-6t | connectivity | 377087 | 284 | 0 | 354.550 | 354.550 | 1063.565 |
| simd-6t | searchSetup | 347612 | 350 | 15 | 103.930 | 103.655 | 3353.548 |
| simd-6t | bodyPlanning | 53521 | 881 | 246 | 43.580 | 43.105 | 1241.642 |
| simd-6t | bodyFormation | 161923 | 1152 | 74 | 84.145 | 84.105 | 1925.248 |
| simd-6t | release | 1307338 | 762 | 5 | 170.810 | 167.510 | 7804.537 |
| simd-6t | colliderBuild | 1424609 | 1442 | 0 | 572.670 | 572.515 | 2488.335 |
| simd-6t | retirement | 7601234 | 8418 | 3933 | 2806.395 | 2806.210 | 2708.719 |
| simd-6t | impactFracture | 254583 | 1039 | 13 | 154.890 | 154.630 | 1646.401 |

| Bauart | Arbeitsart | Abgeschlossene Fenster | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |
|---|---|---:|---:|---:|
| simd-6t | edit | 318 | 1908 | 3.930 |
| simd-6t | stability | 1054 | 2179 | 0.770 |
| simd-6t | connectivity | 168 | 2174 | 3.620 |
| simd-6t | searchSetup | 166 | 3812 | 0.935 |
| simd-6t | bodyPlanning | 43 | 6111 | 5.950 |
| simd-6t | bodyFormation | 128 | 4738 | 3.435 |
| simd-6t | release | 399 | 6613 | 5.875 |
| simd-6t | colliderBuild | 639 | 1888 | 1.180 |
| simd-6t | retirement | 2699 | 4398 | 1.155 |
| simd-6t | impactFracture | 153 | 2591 | 2.810 |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| hall-roof simd-6t-1 | 1 | 24.955 | [JSON](hall-roof/simd-6t-1.json) | [Gzip](hall-roof/simd-6t-1.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| damageMs | 1 | 24.955 | 24.880 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| damageMs | 24.880 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| connectivityMs | 24.870 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| directEditsMs | 9.510 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| rapierTransferMs | 8.015 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| impactBodyPlanningMs | 7.785 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| returnMs | 7.665 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| queueDisconnectedMs | 7.370 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| stabilityMs | 6.825 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| releaseMs | 4.330 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| releaseColliderMs | 3.925 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| formationMs | 3.860 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| generateMs | 3.315 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| invalidateReleasesMs | 3.030 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| searchSetupMs | 2.900 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| returnColliderMs | 2.860 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| releasePrepareMs | 2.500 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| applyMs | 0.885 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| impactBodyTransferMs | 0.405 | [hall-roof-cuts-control simd-6t-1](hall-roof-cuts-control/simd-6t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 10201 Schritte in 11 Läufen. 0 Schritte verletzten die Regel `Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: 164. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 600 | 1 | 6 | 6 | 984 | 4084 | 117500 |
| F2 | 900 | 11 | 48 | 48 | 7872 | 16803 | 636399 |
| F3 | 900 | 9 | 38 | 38 | 6232 | 13120 | 119406 |
| F4 | 2161 | 247 | 336 | 336 | 55104 | 4583252 | 5965713 |
| F5 | 900 | 3 | 42 | 42 | 6888 | 77536 | 626514 |
| F6 | 900 | 21 | 88 | 88 | 14432 | 299058 | 676884 |
| hall-spheres | 1800 | 352 | 803 | 803 | 131692 | 2170358 | 4257480 |
| hall-roof-cuts | 600 | 20 | 41 | 41 | 6724 | 110293 | 2754172 |
| sphere-burst | 600 | 35 | 126 | 126 | 20664 | 515690 | 1259162 |
| hall-roof | 240 | 0 | 0 | 0 | 0 | 0 | 239032 |
| hall-roof-cuts-control | 600 | 4 | 36 | 36 | 5904 | 67763 | 1207635 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| Pflichtläufe | 9601 | 1 | 24.895 | 24.955 | 0.060 | damageMs (24.880 ms) | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json), Schritt 5 |
| Zusätzliche Läufe | 600 | 0 | 8.320 | 8.345 | 0.025 | damageMs (5.465 ms) | [hall-roof-cuts-control simd-6t-1](hall-roof-cuts-control/simd-6t-1.json), Schritt 1 |

### G2-Einzelschritte über 8 ms Restzeit

| SIMD6-Pflichtlauf | Schritt | Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase | Gebuchte Einheiten / verfügbar | Drei längste Arbeitsarten (ms / Einheiten) |
|---|---:|---:|---:|---:|---|---|---|
| [F2 1](F2/simd-6t-1.json) | 94 | 8.185 | 8.215 | 0.030 | returnMs 4.965 | 6000 / 6000 | retirement 4.180 / 495, stability 3.190 / 5013, colliderBuild 0.785 / 492 |
| [F4 1](F4/simd-6t-1.json) | 51 | 12.050 | 12.065 | 0.015 | connectivityMs 12.040 | 6000 / 6000 | connectivity 12.040 / 6000, edit 0.000 / 0, stability 0.000 / 0 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | 1 | 11.420 | 11.525 | 0.105 | damageMs 7.105 | 6000 / 6000 | connectivity 5.630 / 3030, edit 2.860 / 1785, colliderBuild 1.040 / 1008 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | 1 | 9.775 | 9.910 | 0.135 | directEditsMs 6.900 | 6000 / 6000 | edit 5.660 / 4357, colliderBuild 1.240 / 1152, connectivity 0.735 / 149 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | 1 | 11.275 | 11.670 | 0.395 | directEditsMs 9.510 | 6000 / 6000 | edit 5.130 / 618, colliderBuild 4.380 / 5382, stability 0.000 / 0 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | 4 | 10.630 | 10.735 | 0.105 | damageMs 6.895 | 6000 / 6000 | connectivity 6.660 / 3656, colliderBuild 2.580 / 1957, edit 1.130 / 324 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | 5 | 24.895 | 24.955 | 0.060 | damageMs 24.880 | 6000 / 6000 | connectivity 24.870 / 6000, release 0.005 / 0, edit 0.000 / 0 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | 6 | 11.185 | 11.210 | 0.025 | damageMs 11.175 | 6000 / 6000 | release 5.550 / 4114, connectivity 5.270 / 1886, edit 0.000 / 0 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 110 → 55 | -55 | 900 → 900 | 18.3045 % → 24.9567 % | 1381 → 2161 | 22.4404 % → 24.9567 % | 1.4178 % → 1.7544 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 2 | 0 | 1800 → 1800 | 28.5697 % → 39.6037 % | 1800 → 1800 | 28.5697 % → 39.6037 % | 3.4794 % → 36.9952 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 82 → 18 | -64 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 55 | 55 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 2 | 2 | – | 164 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | 179 | 179 | – | 173 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 1 | 79 | 80 | 28 | 26 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 18 | 18 | – | 0 |
