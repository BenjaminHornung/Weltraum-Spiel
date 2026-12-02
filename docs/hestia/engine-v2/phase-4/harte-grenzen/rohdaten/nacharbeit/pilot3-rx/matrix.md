# Auswertung der sichtbaren Chrome-Läufe

10/10 SIMD6-Pflichtläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 7 von 11 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | simd-6t | [1](F1/simd-6t-1.json) | 600 | 14.970 | 2.502 | 0 | – | PASS / 4320 | PASS / 0 | 86.239 (>15 %) | – |
| F2 | simd-6t | [1](F2/simd-6t-1.json) | 900 | 5.530 | 1.152 | 0 | – | PASS / 5856 | PASS / 0 | 22.871 (>15 %) | – |
| F3 | simd-6t | [1](F3/simd-6t-1.json) | 900 | 4.455 | 0.647 | 0 | – | PASS / 3360 | PASS / 0 | 10.996 | – |
| F4 | simd-6t | [1](F4/simd-6t-1.json) | 901 | 8.500 | 3.390 | 0 | – | PASS / 6000 | PASS / 117 | 14.438 | – |
| F5 | simd-6t | [1](F5/simd-6t-1.json) | 900 | 9.500 | 2.517 | 0 | – | PASS / 6000 | PASS / 23 | 12.089 | – |
| F6 | simd-6t | [1](F6/simd-6t-1.json) | 900 | 4.820 | 1.605 | 0 | – | PASS / 5177 | PASS / 0 | 18.655 (>15 %) | – |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json) | 1800 | 9.875 | 6.450 | 0 | – | PASS / 6000 | PASS / 624 | 22.671 (>15 %) | – |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json) | 600 | 7.205 | 3.393 | 0 | – | PASS / 6000 | PASS / 0 | 29.608 (>15 %) | – |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json) | 600 | 9.560 | 3.760 | 0 | – | PASS / 6000 | PASS / 0 | 9.067 | – |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json) | 240 | 6.360 | 1.473 | 0 | – | PASS / 5856 | PASS / 0 | 29.608 (>15 %) | – |

## Nacharbeit G1–G5 und G9 je SIMD6-Pflichtlauf

G1 begrenzt den gesamten Schritt auf 16,7 ms. G2 begrenzt jeden Zeitrest nach Abzug der Rapier-Zeit auf 8 ms. G3 begrenzt das höchste 60er-Mittel auf 8 ms. G4 zeigt die Einzelmaße B–E weiter unten. Die Fremdlast wird je Lauf ausgewiesen.

| Fall und Lauf | G1 | G2 / Restmax. (ms) / Restschritte >8 | G3 / 60er-Mittel (ms) | G5 Arbeitsgrenze und Bilanz | G9 Fremdlastmax. |
|---|---|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | PASS / 5.845 / 0 | PASS / 2.502 | PASS | 86.239 % (>15 %) |
| [F2 1](F2/simd-6t-1.json) | PASS | PASS / 5.440 / 0 | PASS / 1.152 | PASS | 22.871 % (>15 %) |
| [F3 1](F3/simd-6t-1.json) | PASS | PASS / 4.435 / 0 | PASS / 0.647 | PASS | 10.996 % |
| [F4 1](F4/simd-6t-1.json) | PASS | PASS / 6.725 / 0 | PASS / 3.390 | PASS | 14.438 % |
| [F5 1](F5/simd-6t-1.json) | PASS | PASS / 5.775 / 0 | PASS / 2.517 | PASS | 12.089 % |
| [F6 1](F6/simd-6t-1.json) | PASS | PASS / 4.160 / 0 | PASS / 1.605 | PASS | 18.655 % (>15 %) |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | PASS / 6.690 / 0 | PASS / 6.450 | PASS | 22.671 % (>15 %) |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | PASS / 7.140 / 0 | PASS / 3.393 | PASS | 29.608 % (>15 %) |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | PASS / 5.565 / 0 | PASS / 3.760 | PASS | 9.067 % |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | PASS / 6.240 / 0 | PASS / 1.473 | PASS | 29.608 % (>15 %) |

## B · Trennschnitt und Kontrollpräfix

Das volle Angebot enthält 600 Schnitte. Die Kontrolle wiederholt exakt dasselbe Präfix bis einschließlich Trennschnitt 112 und bietet danach keine weiteren Schnitte an. Die Übernahme stammt aus dem Belegungsbit der Schnittmitte in der Veröffentlichung des Produkt-Workers. Als erste Ablösung zählt der erste Wechsel von Gelände in den Fragmentbestand. Die Grenze von 120 Schritten gilt ab dem Angebot.

| Lauf | B | Voller Lauf Angebot / Übernahme / Ablösung | Differenz Angebot / Übernahme (Schritte) | Kontrolle Angebot / Übernahme / Ablösung | Differenz Kontrolle Angebot / Übernahme | Fremdlast Kontrolle |
|---|---|---|---|---|---|---|
| [Lauf 1](hall-roof-cuts/simd-6t-1.json) · [Kontrolle](hall-roof-cuts-control/simd-6t-1.json) | PASS | 112 / 120 / 217 | 105 / 97 | 112 / 120 / 178 | 66 / 58 | 15.522 % (>15 %) |

## C, D und E · Freigabe und Physik

C vergleicht das größte beobachtete Alter wartender und bereits freigegebener Teile sowie laufender und abgeschlossener Pläne mit 300 Schritten. Am Ende des Kugelfalls dürfen höchstens 200 Teile warten. Die Zahl ihrer Geländezellen und das Endalter werden getrennt ausgewiesen.
Für D zählt der erste gemessene Bewegungsschritt. E nennt den ersten Rapier-Aufruf ab der ersten Körperfreigabe. Die Spalte enthält die direkte Rapier-Zeit und die Dauer einschließlich Physik-Wrapper.

| Fall und Lauf | C | Peak exakt gezählter Teile / Ende | Peak gemeldeter Gelände-Zellen / Ende | Schritte mit unvollständiger Zählung | Höchstalter abgetrennt / freigegeben / Plan / Körperaufprall | Endalter abgetrennt / Plan / Körperaufprall | D / Bewegung | E / Freigabe → Physik / Rapier / Wrapper (ms) |
|---|---|---|---|---:|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 1.025 / 1.115 |
| [F2 1](F2/simd-6t-1.json) | PASS | 65 / 0 | 520 / 0 | 60 | 63 / 64 / 1 / 0 | 0 / 0 / 0 | – / 56 | PASS / 51 → 51 / 0.670 / 0.765 |
| [F3 1](F3/simd-6t-1.json) | PASS | 33 / 0 | 298 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 0.870 / 1.005 |
| [F4 1](F4/simd-6t-1.json) | PASS | 125 / 0 | 84171 / 0 | 158 | 122 / 123 / 230 / 229 | 0 / 0 / 0 | PASS / 60 | PASS / 60 → 60 / 0.330 / 0.385 |
| [F5 1](F5/simd-6t-1.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 24 / 25 / 5 / 4 | 0 / 0 / 0 | – / 55 | PASS / 54 → 54 / 1.145 / 1.230 |
| [F6 1](F6/simd-6t-1.json) | PASS | 63 / 0 | 651 / 0 | 1 | 5 / 6 / 4 / 3 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 2.125 / 2.220 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | 424 / 0 | 55760 / 0 | 807 | 238 / 236 / 148 / 65 | 0 / 0 / 0 | – / 3 | PASS / 3 → 3 / 0.785 / 0.925 |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | 40 / 0 | 69888 / 0 | 215 | 167 / 168 / 159 / 63 | 0 / 63 / 63 | – / 217 | PASS / 217 → 217 / 0.330 / 0.390 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | 466 / 0 | 3752 / 0 | 15 | 34 / 35 / 90 / 89 | 0 / 0 / 0 | – / 17 | PASS / 12 → 12 / 0.360 / 0.435 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | 1 / 0 | 100352 / 0 | 4 | 16 / 17 / 128 / 127 | 0 / 0 / 0 | PASS / 30 | PASS / 30 → 30 / 0.085 / 0.135 |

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
| simd-6t | edit | 512483 | 1112 | 329 | 264.930 | 255.485 | 2005.922 |
| simd-6t | stability | 1612854 | 1197 | 7 | 1030.895 | 1030.895 | 1564.518 |
| simd-6t | connectivity | 320500 | 305 | 0 | 238.190 | 238.190 | 1345.564 |
| simd-6t | searchSetup | 179351 | 324 | 12 | 94.905 | 94.600 | 1895.888 |
| simd-6t | bodyPlanning | 56754 | 843 | 229 | 43.520 | 43.205 | 1313.598 |
| simd-6t | bodyFormation | 104880 | 1053 | 45 | 78.165 | 78.115 | 1342.636 |
| simd-6t | release | 679026 | 764 | 1 | 140.430 | 137.625 | 4933.886 |
| simd-6t | colliderBuild | 1618228 | 1597 | 0 | 736.210 | 736.110 | 2198.351 |
| simd-6t | retirement | 3152743 | 7197 | 4265 | 1276.895 | 1276.690 | 2469.466 |
| simd-6t | impactFracture | 208941 | 971 | 2 | 136.105 | 135.925 | 1537.179 |

Das A-Messziel für SIMD6 liegt bei 0,6–1,2 ms im P50 und höchstens 2 ms im P99 je 1.000 Einheiten.

| Bauart | Arbeitsart | Abgeschlossene Fenster | P50 / P99 (ms je 1.000) | A-Messziel | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |
|---|---|---:|---|---|---:|---:|
| simd-6t | edit | 270 | 0.453 / 1.933 | FAIL | 2522 | 3.580 |
| simd-6t | stability | 1068 | 0.569 / 2.172 | FAIL | 2316 | 1.175 |
| simd-6t | connectivity | 172 | 0.872 / 2.070 | FAIL | 2764 | 1.060 |
| simd-6t | searchSetup | 107 | 0.606 / 1.068 | PASS | 5983 | 3.320 |
| simd-6t | bodyPlanning | 45 | 0.836 / 1.494 | PASS | 6149 | 5.540 |
| simd-6t | bodyFormation | 73 | 0.586 / 1.728 | FAIL | 3451 | 3.795 |
| simd-6t | release | 291 | 0.112 / 1.976 | FAIL | 3443 | 4.930 |
| simd-6t | colliderBuild | 738 | 0.462 / 1.642 | FAIL | 3235 | 2.320 |
| simd-6t | retirement | 1180 | 0.323 / 0.881 | FAIL | 3133 | 0.720 |
| simd-6t | impactFracture | 122 | 0.582 / 2.030 | FAIL | 2837 | 2.860 |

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
| returnMs | 6.660 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| damageMs | 6.265 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |
| stabilityMs | 6.260 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |
| impactBodyPlanningMs | 6.200 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| releaseMs | 4.600 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| connectivityMs | 4.230 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| returnColliderMs | 4.100 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| formationMs | 4.030 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| directEditsMs | 3.990 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| rapierTransferMs | 3.930 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| generateMs | 3.260 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| releasePrepareMs | 3.025 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| releaseColliderMs | 2.555 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| searchSetupMs | 2.315 | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) |
| queueDisconnectedMs | 2.145 | [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) |
| invalidateReleasesMs | 1.845 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |
| applyMs | 0.935 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| impactBodyTransferMs | 0.180 | [hall-roof-cuts-control simd-6t-1](hall-roof-cuts-control/simd-6t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 8941 Schritte in 11 Läufen. 0 Schritte verletzten die Regel `Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: 164. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 600 | 1 | 6 | 6 | 984 | 4007 | 52627 |
| F2 | 900 | 9 | 36 | 36 | 5904 | 14614 | 344425 |
| F3 | 900 | 9 | 38 | 38 | 6232 | 12587 | 69613 |
| F4 | 901 | 263 | 768 | 768 | 125952 | 1768859 | 2693957 |
| F5 | 900 | 6 | 50 | 50 | 8200 | 66587 | 293798 |
| F6 | 900 | 41 | 200 | 200 | 32800 | 234055 | 444620 |
| hall-spheres | 1800 | 553 | 1164 | 1164 | 190896 | 1005301 | 2142880 |
| hall-roof-cuts | 600 | 0 | 0 | 0 | 0 | 87743 | 1483152 |
| sphere-burst | 600 | 44 | 149 | 149 | 24436 | 307864 | 694790 |
| hall-roof | 240 | 0 | 0 | 0 | 0 | 0 | 225898 |
| hall-roof-cuts-control | 600 | 4 | 36 | 36 | 5904 | 66564 | 551242 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| Pflichtläufe | 8341 | 0 | 7.140 | 7.205 | 0.065 | directEditsMs (3.935 ms) | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json), Schritt 257 |
| Zusätzliche Läufe | 600 | 0 | 5.395 | 5.420 | 0.025 | directEditsMs (2.775 ms) | [hall-roof-cuts-control simd-6t-1](hall-roof-cuts-control/simd-6t-1.json), Schritt 114 |

### G2-Einzelschritte über 8 ms Restzeit

| SIMD6-Pflichtlauf | Schritt | Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase | Gebuchte Einheiten / verfügbar | Drei längste Arbeitsarten (ms / Einheiten) |
|---|---:|---:|---:|---:|---|---|---|

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 110 → 60 | -50 | 900 → 900 | 18.3045 % → 19.5715 % | 1381 → 901 | 22.4404 % → 19.5715 % | 1.4178 % → 1.3394 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 3 | 1 | 1800 → 1800 | 28.5697 % → 64.9197 % | 1800 → 1800 | 28.5697 % → 64.9197 % | 3.4794 % → 41.6692 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 82 → 30 | -52 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 60 | 60 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 3 | 3 | – | 132 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | 217 | 217 | – | 172 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 1 | 12 | 17 | 24 | 22 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 30 | 30 | – | 0 |
