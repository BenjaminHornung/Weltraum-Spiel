# Auswertung der sichtbaren Chrome-Läufe

10/30 SIMD6-Pflichtläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 25 von 30 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | Budget / Max. Einheiten | Bilanz / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | simd-6t | [1](F1/simd-6t-1.json) | 600 | 5.205 | 1.039 | 0 | PASS | PASS / 4320 | PASS / 0 | 31.906 (>15 %) | – |
| F2 | simd-6t | [1](F2/simd-6t-1.json) | 900 | 5.480 | 1.366 | 0 | PASS | PASS / 5856 | PASS / 0 | 21.885 (>15 %) | – |
| F3 | simd-6t | [1](F3/simd-6t-1.json) | 900 | 10.460 | 0.952 | 0 | PASS | PASS / 3359 | PASS / 0 | 6.949 | – |
| F4 | simd-6t | [1](F4/simd-6t-1.json) | 901 | 5.895 | 3.341 | 0 | PASS | PASS / 6000 | PASS / 85 | 12.779 | – |
| F5 | simd-6t | [1](F5/simd-6t-1.json) | 900 | 8.150 | 2.606 | 0 | PASS | PASS / 6000 | PASS / 23 | 9.422 | – |
| F6 | simd-6t | [1](F6/simd-6t-1.json) | 900 | 5.055 | 1.818 | 0 | PASS | PASS / 5170 | PASS / 0 | 23.762 (>15 %) | – |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json) | 1800 | 10.095 | 6.317 | 0 | FAIL | PASS / 6000 | PASS / 719 | 17.744 (>15 %) | – |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json) | 600 | 8.465 | 3.907 | 0 | FAIL | PASS / 6000 | PASS / 0 | 21.874 (>15 %) | – |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json) | 600 | 8.205 | 3.572 | 0 | PASS | PASS / 6000 | PASS / 0 | 18.170 (>15 %) | – |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json) | 240 | 5.705 | 1.242 | 0 | PASS | PASS / 5856 | PASS / 0 | 16.391 (>15 %) | – |

## Nacharbeit G1–G5 und G9 je SIMD6-Pflichtlauf

G1 begrenzt den gesamten Schritt auf 16,7 ms. G2 begrenzt jeden Zeitrest nach Abzug der Rapier-Zeit auf 8 ms. G3 begrenzt das höchste 60er-Mittel auf 8 ms. G4 zeigt die Einzelmaße B–E weiter unten. Die Fremdlast wird je Lauf ausgewiesen.

| Fall und Lauf | G1 | G2 / Restmax. (ms) / Restschritte >8 | G3 / 60er-Mittel (ms) | G5 Arbeitsgrenze und Bilanz | G9 Fremdlastmax. |
|---|---|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | PASS / 4.655 / 0 | PASS / 1.039 | PASS | 31.906 % (>15 %) |
| [F2 1](F2/simd-6t-1.json) | PASS | PASS / 5.435 / 0 | PASS / 1.366 | PASS | 21.885 % (>15 %) |
| [F3 1](F3/simd-6t-1.json) | PASS | PASS / 4.245 / 0 | PASS / 0.952 | PASS | 6.949 % |
| [F4 1](F4/simd-6t-1.json) | PASS | PASS / 5.530 / 0 | PASS / 3.341 | PASS | 12.779 % |
| [F5 1](F5/simd-6t-1.json) | PASS | PASS / 5.835 / 0 | PASS / 2.606 | PASS | 9.422 % |
| [F6 1](F6/simd-6t-1.json) | PASS | PASS / 5.030 / 0 | PASS / 1.818 | PASS | 23.762 % (>15 %) |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | FAIL / 8.165 / 1 | PASS / 6.317 | PASS | 17.744 % (>15 %) |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | FAIL / 8.425 / 1 | PASS / 3.907 | PASS | 21.874 % (>15 %) |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | PASS / 5.490 / 0 | PASS / 3.572 | PASS | 18.170 % (>15 %) |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | PASS / 5.700 / 0 | PASS / 1.242 | PASS | 16.391 % (>15 %) |

## B · Trennschnitt und Kontrollpräfix

Das volle Angebot enthält 600 Schnitte. Die Kontrolle wiederholt exakt dasselbe Präfix bis einschließlich Trennschnitt 112 und bietet danach keine weiteren Schnitte an. Die Übernahme stammt aus dem Belegungsbit der Schnittmitte in der Veröffentlichung des Produkt-Workers. Als erste Ablösung zählt der erste Wechsel von Gelände in den Fragmentbestand. Die Grenze von 120 Schritten gilt ab dem Angebot.

| Lauf | B | Voller Lauf Angebot / Übernahme / Ablösung | Differenz Angebot / Übernahme (Schritte) | Kontrolle Angebot / Übernahme / Ablösung | Differenz Kontrolle Angebot / Übernahme | Fremdlast Kontrolle |
|---|---|---|---|---|---|---|
| [Lauf 1](hall-roof-cuts/simd-6t-1.json) · Kontrolle fehlt | – | 112 / 120 / 219 | 107 / 99 | – | – | – % |

## C, D und E · Freigabe und Physik

C vergleicht das größte beobachtete Alter wartender und bereits freigegebener Teile sowie laufender und abgeschlossener Pläne mit 300 Schritten. Am Ende des Kugelfalls dürfen höchstens 200 Teile warten. Die Zahl ihrer Geländezellen und das Endalter werden getrennt ausgewiesen.
Für D zählt der erste gemessene Bewegungsschritt. E nennt den ersten Rapier-Aufruf ab der ersten Körperfreigabe. Die Spalte enthält die direkte Rapier-Zeit und die Dauer einschließlich Physik-Wrapper.

| Fall und Lauf | C | Peak exakt gezählter Teile / Ende | Peak gemeldeter Gelände-Zellen / Ende | Schritte mit unvollständiger Zählung | Höchstalter abgetrennt / freigegeben / Plan / Körperaufprall | Endalter abgetrennt / Plan / Körperaufprall | D / Bewegung | E / Freigabe → Physik / Rapier / Wrapper (ms) |
|---|---|---|---|---:|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 0.985 / 1.060 |
| [F2 1](F2/simd-6t-1.json) | PASS | 65 / 0 | 520 / 0 | 60 | 63 / 64 / 1 / 0 | 0 / 0 / 0 | – / 56 | PASS / 51 → 51 / 0.720 / 0.825 |
| [F3 1](F3/simd-6t-1.json) | PASS | 33 / 0 | 298 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 1.570 / 1.660 |
| [F4 1](F4/simd-6t-1.json) | PASS | 125 / 0 | 84171 / 0 | 218 | 183 / 184 / 230 / 229 | 0 / 0 / 0 | PASS / 60 | PASS / 60 → 60 / 0.415 / 0.505 |
| [F5 1](F5/simd-6t-1.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 24 / 25 / 5 / 4 | 0 / 0 / 0 | – / 55 | PASS / 54 → 54 / 1.415 / 1.520 |
| [F6 1](F6/simd-6t-1.json) | PASS | 63 / 0 | 651 / 0 | 0 | 5 / 6 / 2 / 1 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 1.660 / 2.195 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | 354 / 0 | 58764 / 0 | 855 | 254 / 255 / 163 / 61 | 0 / 0 / 0 | – / 3 | PASS / 3 → 3 / 0.760 / 0.850 |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | 40 / 0 | 69696 / 0 | 234 | 185 / 186 / 173 / 47 | 0 / 47 / 47 | – / 219 | PASS / 219 → 219 / 0.295 / 0.350 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | 466 / 0 | 3752 / 0 | 15 | 35 / 36 / 73 / 72 | 0 / 0 / 0 | – / 17 | PASS / 12 → 12 / 0.250 / 0.315 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | 1 / 0 | 100352 / 0 | 4 | 16 / 17 / 128 / 127 | 0 / 0 / 0 | PASS / 30 | PASS / 30 → 30 / 0.075 / 0.130 |

## G7 · Serielle Vergleichsläufe und Haufen-Uhrläufe

Der rechnerische Faktor ist min(1, 1000 ms / größte 60er-Summe Kernzeit). Er schätzt die Zeitdehnung allein aus der Kernzeit der gemessenen Schritte.
Die seriellen Fälle und Haufen 800 verwenden die tatsächliche 60-Hz-Produkt-Uhr. Die gemessene Zeitdehnung beruht auf vollen einsekündigen Worker-Fenstern.

| Fall und Lauf | Langschritte | Rechnerischer Faktor | Produkt-Uhr min. / Mittel / volle Sekunden unter 60 Schritten | Fremdlastmax. |
|---|---:|---:|---|---|
| [F1 scalar-0t-1](F1/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 22.747 % (>15 %) |
| [F1 simd-0t-1](F1/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 27.450 % (>15 %) |
| [F2 scalar-0t-1](F2/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 26.470 % (>15 %) |
| [F2 simd-0t-1](F2/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 37.484 % (>15 %) |
| [F3 scalar-0t-1](F3/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 22.648 % (>15 %) |
| [F3 simd-0t-1](F3/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 14.577 % |
| [F4 scalar-0t-1](F4/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 4 von 24 | 27.196 % (>15 %) |
| [F4 simd-0t-1](F4/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 13.462 % |
| [F5 scalar-0t-1](F5/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 16.166 % (>15 %) |
| [F5 simd-0t-1](F5/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 18.797 % (>15 %) |
| [F6 scalar-0t-1](F6/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 25.587 % (>15 %) |
| [F6 simd-0t-1](F6/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 42.733 % (>15 %) |
| [hall-spheres scalar-0t-1](hall-spheres/scalar-0t-1.json) | 128 | 0.852 | 0.667 / 0.948 / 11 von 31 | 28.493 % (>15 %) |
| [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) | 38 | 1.000 | 0.833 / 0.982 / 6 von 30 | 27.411 % (>15 %) |
| [hall-roof-cuts scalar-0t-1](hall-roof-cuts/scalar-0t-1.json) | 0 | 1.000 | 0.950 / 0.990 / 3 von 10 | 25.493 % (>15 %) |
| [hall-roof-cuts simd-0t-1](hall-roof-cuts/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 22.096 % (>15 %) |
| [sphere-burst scalar-0t-1](sphere-burst/scalar-0t-1.json) | 2 | 1.000 | 0.967 / 0.997 / 2 von 10 | 30.137 % (>15 %) |
| [sphere-burst simd-0t-1](sphere-burst/simd-0t-1.json) | 2 | 1.000 | 0.983 / 0.997 / 2 von 10 | 20.090 % (>15 %) |
| [hall-roof scalar-0t-1](hall-roof/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 26.917 % (>15 %) |
| [hall-roof simd-0t-1](hall-roof/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 25.269 % (>15 %) |

### Laufende F4-Uhr bis zum Ruhekriterium

Der feste Vergleichshash liegt bei Schritt 900. Danach wird bei einer 30er-Grenze ohne wache Körper und ohne Freigabewarteschlange oder bei Erreichen von Schritt 3.600 ein zweiter Hash angefordert. Das tatsächliche Antwortfenster des Workers kann zwischen Wiederholungen um Schritte variieren. Der feste Hash bleibt vergleichbar.

| Bauart und Wiederholung | Ruhe-Grenze / erreicht | Hash angefordert nach | Tatsächlich gehashter Endschritt | Zusatzschritte | Zusätzliche Wandzeit (ms) |
|---|---|---:|---:|---:|---:|
| [scalar-0t-1](F4/scalar-0t-1.json) | 1440 / ja | 1440 | 1442 | 542 | 9050.370 |
| [simd-0t-1](F4/simd-0t-1.json) | 900 / ja | 901 | 903 | 3 | 55.810 |

## A · Kalibrierung je Arbeitsart

Die gemessene Gesamtzeit enthält auch Aufrufe ohne Einheiten. Die Rate teilt die gebuchten Einheiten durch die Zeit der Schritte mit Einheiten. Nullzeit trotz Einheiten kann durch die Taktauflösung entstehen.
Fenster beginnen je Szene und Arbeitsart neu, enthalten mindestens 1.000 gebuchte Einheiten und schließen gemessene Zeit ohne Einheiten zwischen den Buchungen ein. Der kurze Rest am Ende einer Szene bleibt getrennt. Das JSON enthält die einzelnen Fenster und die P50-/P99-Werte der geladenen Rohdaten.

| Bauart | Arbeitsart | Einheiten | Schritte mit Einheiten | Davon mit 0 ms | Zeit aller Schritte (ms) | Zeit der Schritte mit Einheiten (ms) | Einheiten je ms |
|---|---|---:|---:|---:|---:|---:|---:|
| scalar-0t | edit | 463567 | 1093 | 157 | 280.305 | 258.680 | 1792.048 |
| scalar-0t | stability | 1561053 | 1121 | 7 | 1068.070 | 1068.070 | 1461.564 |
| scalar-0t | connectivity | 336264 | 287 | 0 | 233.265 | 233.265 | 1441.554 |
| scalar-0t | searchSetup | 162637 | 297 | 15 | 97.115 | 96.455 | 1686.144 |
| scalar-0t | bodyPlanning | 46915 | 807 | 75 | 39.455 | 38.705 | 1212.117 |
| scalar-0t | bodyFormation | 99302 | 1077 | 54 | 84.160 | 84.095 | 1180.831 |
| scalar-0t | release | 187632 | 683 | 1 | 113.385 | 106.315 | 1764.869 |
| scalar-0t | colliderBuild | 1328822 | 1200 | 0 | 636.540 | 636.150 | 2088.850 |
| scalar-0t | retirement | 3898423 | 7709 | 3578 | 933.435 | 932.875 | 4178.934 |
| scalar-0t | impactFracture | 200445 | 961 | 0 | 148.515 | 148.140 | 1353.078 |
| simd-0t | edit | 512709 | 1111 | 119 | 300.035 | 281.305 | 1822.609 |
| simd-0t | stability | 1776034 | 1293 | 3 | 1210.795 | 1210.795 | 1466.833 |
| simd-0t | connectivity | 327970 | 282 | 0 | 250.870 | 250.870 | 1307.330 |
| simd-0t | searchSetup | 217544 | 344 | 5 | 131.725 | 130.930 | 1661.529 |
| simd-0t | bodyPlanning | 54458 | 821 | 105 | 47.295 | 46.420 | 1173.158 |
| simd-0t | bodyFormation | 96767 | 1058 | 37 | 84.200 | 84.130 | 1150.208 |
| simd-0t | release | 210578 | 790 | 4 | 119.835 | 115.630 | 1821.136 |
| simd-0t | colliderBuild | 1566497 | 1613 | 0 | 791.570 | 791.445 | 1979.287 |
| simd-0t | retirement | 2927595 | 7197 | 3201 | 1431.855 | 1431.595 | 2044.988 |
| simd-0t | impactFracture | 201555 | 975 | 0 | 151.295 | 150.995 | 1334.846 |
| simd-6t | edit | 512709 | 1111 | 328 | 268.640 | 258.540 | 1983.094 |
| simd-6t | stability | 1776034 | 1293 | 2 | 1169.455 | 1169.455 | 1518.685 |
| simd-6t | connectivity | 327970 | 282 | 0 | 249.040 | 249.040 | 1316.937 |
| simd-6t | searchSetup | 217544 | 344 | 11 | 118.665 | 118.255 | 1839.618 |
| simd-6t | bodyPlanning | 54458 | 821 | 196 | 41.870 | 41.350 | 1317.001 |
| simd-6t | bodyFormation | 96767 | 1058 | 81 | 79.755 | 79.720 | 1213.836 |
| simd-6t | release | 210578 | 790 | 4 | 110.575 | 107.925 | 1951.151 |
| simd-6t | colliderBuild | 1566497 | 1613 | 0 | 753.615 | 753.525 | 2078.892 |
| simd-6t | retirement | 2915595 | 7195 | 4158 | 1308.380 | 1308.175 | 2228.750 |
| simd-6t | impactFracture | 201555 | 975 | 9 | 125.210 | 125.050 | 1611.795 |

Das A-Messziel für SIMD6 liegt bei 0,6–1,2 ms im P50 und höchstens 2 ms im P99 je 1.000 Einheiten.

| Bauart | Arbeitsart | Abgeschlossene Fenster | P50 / P99 (ms je 1.000) | A-Messziel | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |
|---|---|---:|---|---|---:|---:|
| scalar-0t | edit | 240 | 0.509 / 2.507 | – | 1412 | 7.480 |
| scalar-0t | stability | 1018 | 0.623 / 2.385 | – | 2250 | 1.140 |
| scalar-0t | connectivity | 173 | 0.877 / 1.682 | – | 2929 | 2.065 |
| scalar-0t | searchSetup | 101 | 0.666 / 1.174 | – | 4392 | 2.910 |
| scalar-0t | bodyPlanning | 37 | 0.859 / 1.573 | – | 5548 | 6.425 |
| scalar-0t | bodyFormation | 69 | 0.722 / 2.250 | – | 2922 | 4.145 |
| scalar-0t | release | 141 | 0.411 / 2.388 | – | 3239 | 5.825 |
| scalar-0t | colliderBuild | 588 | 0.482 / 1.859 | – | 2285 | 1.545 |
| scalar-0t | retirement | 1624 | 0.167 / 0.945 | – | 4692 | 2.895 |
| scalar-0t | impactFracture | 113 | 0.735 / 1.895 | – | 2893 | 3.105 |
| simd-0t | edit | 268 | 0.483 / 2.564 | – | 2944 | 8.225 |
| simd-0t | stability | 1185 | 0.532 / 2.362 | – | 3751 | 1.805 |
| simd-0t | connectivity | 174 | 0.907 / 2.014 | – | 1835 | 0.740 |
| simd-0t | searchSetup | 130 | 0.669 / 1.139 | – | 5277 | 3.175 |
| simd-0t | bodyPlanning | 43 | 0.920 / 1.752 | – | 5855 | 6.095 |
| simd-0t | bodyFormation | 67 | 0.712 / 2.284 | – | 4435 | 5.795 |
| simd-0t | release | 165 | 0.363 / 2.293 | – | 3520 | 6.130 |
| simd-0t | colliderBuild | 736 | 0.492 / 1.655 | – | 2036 | 1.685 |
| simd-0t | retirement | 1140 | 0.398 / 1.036 | – | 3444 | 1.800 |
| simd-0t | impactFracture | 117 | 0.690 / 1.940 | – | 3112 | 3.370 |
| simd-6t | edit | 268 | 0.471 / 1.941 | FAIL | 2944 | 3.590 |
| simd-6t | stability | 1185 | 0.475 / 2.135 | FAIL | 3751 | 1.730 |
| simd-6t | connectivity | 174 | 0.885 / 2.535 | FAIL | 1835 | 0.800 |
| simd-6t | searchSetup | 130 | 0.611 / 1.193 | PASS | 5277 | 2.685 |
| simd-6t | bodyPlanning | 43 | 0.791 / 1.709 | PASS | 5855 | 5.325 |
| simd-6t | bodyFormation | 67 | 0.712 / 1.811 | PASS | 4435 | 4.780 |
| simd-6t | release | 165 | 0.303 / 2.179 | FAIL | 3520 | 5.845 |
| simd-6t | colliderBuild | 736 | 0.466 / 1.694 | FAIL | 2036 | 1.550 |
| simd-6t | retirement | 1138 | 0.270 / 0.970 | FAIL | 3444 | 0.730 |
| simd-6t | impactFracture | 117 | 0.605 / 1.870 | PASS | 3112 | 2.420 |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| hall-spheres scalar-0t-1 | 128 | 33.225 | [JSON](hall-spheres/scalar-0t-1.json) | [Gzip](hall-spheres/scalar-0t-1.steps.json.gz) |
| hall-spheres simd-0t-1 | 38 | 24.345 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |
| sphere-burst scalar-0t-1 | 2 | 25.860 | [JSON](sphere-burst/scalar-0t-1.json) | [Gzip](sphere-burst/scalar-0t-1.steps.json.gz) |
| sphere-burst simd-0t-1 | 2 | 20.305 | [JSON](sphere-burst/simd-0t-1.json) | [Gzip](sphere-burst/simd-0t-1.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 170 | 33.225 | 31.950 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| returnMs | 8.960 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| damageMs | 8.205 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| stabilityMs | 6.790 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| directEditsMs | 5.390 | [F5 simd-0t-1](F5/simd-0t-1.json) |
| returnColliderMs | 5.235 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| releaseMs | 5.155 | [F4 scalar-0t-1](F4/scalar-0t-1.json) |
| connectivityMs | 4.815 | [F4 scalar-0t-1](F4/scalar-0t-1.json) |
| formationMs | 4.555 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| impactBodyPlanningMs | 4.320 | [hall-roof scalar-0t-1](hall-roof/scalar-0t-1.json) |
| rapierTransferMs | 4.240 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |
| generateMs | 3.835 | [F5 simd-0t-1](F5/simd-0t-1.json) |
| releaseColliderMs | 3.785 | [F4 scalar-0t-1](F4/scalar-0t-1.json) |
| releasePrepareMs | 2.935 | [F5 simd-6t-1](F5/simd-6t-1.json) |
| queueDisconnectedMs | 2.435 | [F4 simd-6t-1](F4/simd-6t-1.json) |
| searchSetupMs | 2.430 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| invalidateReleasesMs | 2.145 | [hall-roof-cuts simd-0t-1](hall-roof-cuts/simd-0t-1.json) |
| applyMs | 1.260 | [F4 scalar-0t-1](F4/scalar-0t-1.json) |
| impactBodyTransferMs | 0.265 | [hall-roof-cuts simd-0t-1](hall-roof-cuts/simd-0t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 25566 Schritte in 30 Läufen. 0 Schritte verletzten die Regel `Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: 164. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 1800 | 3 | 26 | 26 | 4264 | 16071 | 162141 |
| F2 | 2700 | 34 | 132 | 132 | 21648 | 48715 | 1041531 |
| F3 | 2700 | 27 | 114 | 114 | 18696 | 37186 | 209803 |
| F4 | 3246 | 741 | 1888 | 1888 | 309632 | 4849253 | 7630411 |
| F5 | 2700 | 22 | 176 | 176 | 28864 | 206983 | 891193 |
| F6 | 2700 | 116 | 572 | 572 | 93808 | 753635 | 1387321 |
| hall-spheres | 5400 | 1219 | 2464 | 2464 | 404096 | 3633949 | 6955723 |
| hall-roof-cuts | 1800 | 44 | 104 | 104 | 17056 | 231872 | 3170364 |
| sphere-burst | 1800 | 120 | 389 | 389 | 63796 | 786109 | 1952448 |
| hall-roof | 720 | 0 | 0 | 0 | 0 | 0 | 655539 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| SIMD6-Pflichtläufe | 8341 | 0 | 8.425 | 8.465 | 0.040 | directEditsMs (4.480 ms) | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json), Schritt 258 |
| Serielle Vergleichsläufe | 17225 | 0 | 10.270 | 10.295 | 0.025 | damageMs (8.205 ms) | [F4 simd-0t-1](F4/simd-0t-1.json), Schritt 31 |

### G2-Einzelschritte über 8 ms Restzeit

| SIMD6-Pflichtlauf | Schritt | Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase | Gebuchte Einheiten / verfügbar | Drei längste Arbeitsarten (ms / Einheiten) |
|---|---:|---:|---:|---:|---|---|---|
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | 1419 | 8.165 | 8.190 | 0.025 | returnMs 7.850 | 6000 / 6000 | retirement 7.855 / 6000, edit 0.000 / 0, stability 0.000 / 0 |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | 258 | 8.425 | 8.465 | 0.040 | directEditsMs 4.480 | 5246 / 6000 | colliderBuild 4.155 / 2230, release 1.565 / 449, connectivity 1.235 / 870 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 110 → 60 | -50 | 900 → 900 | 18.3045 % → 18.8693 % | 1381 → 901 | 22.4404 % → 18.8693 % | 1.4178 % → 1.2959 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 3 | 1 | 1800 → 1800 | 28.5697 % → 71.5327 % | 1800 → 1800 | 28.5697 % → 71.5327 % | 3.4794 % → 42.0181 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 82 → 30 | -52 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 60 | 60 | – | 11 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 3 | 3 | – | 134 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | 219 | 219 | – | 187 |
| [sphere-burst scalar-0t-1](sphere-burst/scalar-0t-1.json) | 1 | 1 | 12 | 17 | 24 | 22 |
| [sphere-burst simd-0t-1](sphere-burst/simd-0t-1.json) | 1 | 1 | 12 | 17 | 24 | 22 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 1 | 12 | 17 | 24 | 22 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 30 | 30 | – | 0 |

## Fehlende Läufe

- F1: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- F2: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- F3: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- F4: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- F5: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- F6: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- hall-spheres: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- hall-roof-cuts: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- sphere-burst: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- hall-roof: scalar-0t-2, scalar-0t-3, simd-0t-2, simd-0t-3, simd-6t-2, simd-6t-3
- haufen800: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, simd-6t-1, simd-6t-2, simd-6t-3
- hall-roof-cuts-control: simd-6t-1, simd-6t-2, simd-6t-3
