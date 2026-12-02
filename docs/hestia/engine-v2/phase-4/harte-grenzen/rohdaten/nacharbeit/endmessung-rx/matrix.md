# Auswertung der sichtbaren Chrome-Läufe

30/30 SIMD6-Pflichtläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 58 von 102 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | Budget / Max. Einheiten | Bilanz / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | simd-6t | [1](F1/simd-6t-1.json), [2](F1/simd-6t-2.json), [3](F1/simd-6t-3.json) | 1800 | 7.850 | 1.294 | 0 | PASS, PASS, PASS | PASS / 4141 | PASS / 0 | 20.085 (>15 %) | PASS |
| F2 | simd-6t | [1](F2/simd-6t-1.json), [2](F2/simd-6t-2.json), [3](F2/simd-6t-3.json) | 2700 | 8.410 | 1.563 | 0 | FAIL, PASS, PASS | PASS / 5298 | PASS / 0 | 28.286 (>15 %) | PASS |
| F3 | simd-6t | [1](F3/simd-6t-1.json), [2](F3/simd-6t-2.json), [3](F3/simd-6t-3.json) | 2700 | 4.685 | 0.735 | 0 | PASS, PASS, PASS | PASS / 4262 | PASS / 0 | 21.687 (>15 %) | PASS |
| F4 | simd-6t | [1](F4/simd-6t-1.json), [2](F4/simd-6t-2.json), [3](F4/simd-6t-3.json) | 2703 | 8.695 | 3.694 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 129 | 26.237 (>15 %) | PASS |
| F5 | simd-6t | [1](F5/simd-6t-1.json), [2](F5/simd-6t-2.json), [3](F5/simd-6t-3.json) | 2700 | 9.380 | 2.801 | 0 | PASS, PASS, PASS | PASS / 5871 | PASS / 0 | 20.908 (>15 %) | PASS |
| F6 | simd-6t | [1](F6/simd-6t-1.json), [2](F6/simd-6t-2.json), [3](F6/simd-6t-3.json) | 2700 | 5.360 | 1.841 | 0 | PASS, PASS, PASS | PASS / 5099 | PASS / 0 | 20.149 (>15 %) | PASS |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json), [2](hall-spheres/simd-6t-2.json), [3](hall-spheres/simd-6t-3.json) | 5400 | 15.370 | 6.687 | 0 | FAIL, PASS, PASS | PASS / 6000 | PASS / 2811 | 35.288 (>15 %) | PASS |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json), [2](hall-roof-cuts/simd-6t-2.json), [3](hall-roof-cuts/simd-6t-3.json) | 1800 | 10.255 | 3.697 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 0 | 19.054 (>15 %) | PASS |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json), [2](sphere-burst/simd-6t-2.json), [3](sphere-burst/simd-6t-3.json) | 1800 | 8.865 | 3.552 | 0 | FAIL, PASS, PASS | PASS / 6000 | PASS / 48 | 16.115 (>15 %) | PASS |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json), [2](hall-roof/simd-6t-2.json), [3](hall-roof/simd-6t-3.json) | 720 | 7.935 | 1.343 | 0 | PASS, PASS, PASS | PASS / 5998 | PASS / 0 | 10.602 | PASS |

## Nacharbeit G1–G5 und G9 je SIMD6-Pflichtlauf

G1 begrenzt den gesamten Schritt auf 16,7 ms. G2 begrenzt jeden Zeitrest nach Abzug der Rapier-Zeit auf 8 ms. G3 begrenzt das höchste 60er-Mittel auf 8 ms. G4 zeigt die Einzelmaße B–E weiter unten. Die Fremdlast wird je Lauf ausgewiesen.

| Fall und Lauf | G1 | G2 / Restmax. (ms) / Restschritte >8 | G3 / 60er-Mittel (ms) | G5 Arbeitsgrenze und Bilanz | G9 Fremdlastmax. |
|---|---|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | PASS / 5.255 / 0 | PASS / 1.232 | PASS | 20.085 % (>15 %) |
| [F1 2](F1/simd-6t-2.json) | PASS | PASS / 5.250 / 0 | PASS / 1.294 | PASS | 18.815 % (>15 %) |
| [F1 3](F1/simd-6t-3.json) | PASS | PASS / 6.115 / 0 | PASS / 1.252 | PASS | 10.489 % |
| [F2 1](F2/simd-6t-1.json) | PASS | FAIL / 8.275 / 1 | PASS / 1.563 | PASS | 28.286 % (>15 %) |
| [F2 2](F2/simd-6t-2.json) | PASS | PASS / 5.525 / 0 | PASS / 1.231 | PASS | 18.815 % (>15 %) |
| [F2 3](F2/simd-6t-3.json) | PASS | PASS / 4.430 / 0 | PASS / 1.146 | PASS | 8.401 % |
| [F3 1](F3/simd-6t-1.json) | PASS | PASS / 4.635 / 0 | PASS / 0.627 | PASS | 19.079 % (>15 %) |
| [F3 2](F3/simd-6t-2.json) | PASS | PASS / 3.690 / 0 | PASS / 0.545 | PASS | 21.687 % (>15 %) |
| [F3 3](F3/simd-6t-3.json) | PASS | PASS / 4.020 / 0 | PASS / 0.735 | PASS | 13.077 % |
| [F4 1](F4/simd-6t-1.json) | PASS | PASS / 5.650 / 0 | PASS / 3.694 | PASS | 26.237 % (>15 %) |
| [F4 2](F4/simd-6t-2.json) | PASS | PASS / 6.270 / 0 | PASS / 3.326 | PASS | 12.942 % |
| [F4 3](F4/simd-6t-3.json) | PASS | PASS / 7.840 / 0 | PASS / 3.242 | PASS | 5.478 % |
| [F5 1](F5/simd-6t-1.json) | PASS | PASS / 5.690 / 0 | PASS / 2.705 | PASS | 20.908 % (>15 %) |
| [F5 2](F5/simd-6t-2.json) | PASS | PASS / 7.775 / 0 | PASS / 2.426 | PASS | 5.023 % |
| [F5 3](F5/simd-6t-3.json) | PASS | PASS / 6.600 / 0 | PASS / 2.801 | PASS | 5.690 % |
| [F6 1](F6/simd-6t-1.json) | PASS | PASS / 5.005 / 0 | PASS / 1.841 | PASS | 20.149 % (>15 %) |
| [F6 2](F6/simd-6t-2.json) | PASS | PASS / 5.085 / 0 | PASS / 1.688 | PASS | 5.923 % |
| [F6 3](F6/simd-6t-3.json) | PASS | PASS / 4.680 / 0 | PASS / 1.477 | PASS | 8.509 % |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | FAIL / 8.110 / 1 | PASS / 6.687 | PASS | 35.288 % (>15 %) |
| [hall-spheres 2](hall-spheres/simd-6t-2.json) | PASS | PASS / 6.400 / 0 | PASS / 6.126 | PASS | 8.123 % |
| [hall-spheres 3](hall-spheres/simd-6t-3.json) | PASS | PASS / 6.235 / 0 | PASS / 5.593 | PASS | 8.465 % |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | PASS / 6.765 / 0 | PASS / 3.188 | PASS | 9.663 % |
| [hall-roof-cuts 2](hall-roof-cuts/simd-6t-2.json) | PASS | PASS / 6.300 / 0 | PASS / 3.177 | PASS | 8.645 % |
| [hall-roof-cuts 3](hall-roof-cuts/simd-6t-3.json) | PASS | PASS / 7.395 / 0 | PASS / 3.697 | PASS | 19.054 % (>15 %) |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | FAIL / 8.840 / 1 | PASS / 3.422 | PASS | 8.450 % |
| [sphere-burst 2](sphere-burst/simd-6t-2.json) | PASS | PASS / 5.690 / 0 | PASS / 3.474 | PASS | 16.115 % (>15 %) |
| [sphere-burst 3](sphere-burst/simd-6t-3.json) | PASS | PASS / 5.685 / 0 | PASS / 3.552 | PASS | 12.030 % |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | PASS / 7.085 / 0 | PASS / 1.343 | PASS | 8.322 % |
| [hall-roof 2](hall-roof/simd-6t-2.json) | PASS | PASS / 5.450 / 0 | PASS / 1.068 | PASS | 4.080 % |
| [hall-roof 3](hall-roof/simd-6t-3.json) | PASS | PASS / 7.750 / 0 | PASS / 1.133 | PASS | 10.602 % |

## B · Trennschnitt und Kontrollpräfix

Das volle Angebot enthält 600 Schnitte. Die Kontrolle wiederholt exakt dasselbe Präfix bis einschließlich Trennschnitt 112 und bietet danach keine weiteren Schnitte an. Die Übernahme stammt aus dem Belegungsbit der Schnittmitte in der Veröffentlichung des Produkt-Workers. Als erste Ablösung zählt der erste Wechsel von Gelände in den Fragmentbestand. Die Grenze von 120 Schritten gilt ab dem Angebot.

| Lauf | B | Voller Lauf Angebot / Übernahme / Ablösung | Differenz Angebot / Übernahme (Schritte) | Kontrolle Angebot / Übernahme / Ablösung | Differenz Kontrolle Angebot / Übernahme | Fremdlast Kontrolle |
|---|---|---|---|---|---|---|
| [Lauf 1](hall-roof-cuts/simd-6t-1.json) · [Kontrolle](hall-roof-cuts-control/simd-6t-1.json) | PASS | 112 / 120 / 218 | 106 / 98 | 112 / 120 / 178 | 66 / 58 | 2.912 % |
| [Lauf 2](hall-roof-cuts/simd-6t-2.json) · [Kontrolle](hall-roof-cuts-control/simd-6t-2.json) | PASS | 112 / 120 / 218 | 106 / 98 | 112 / 120 / 178 | 66 / 58 | 10.460 % |
| [Lauf 3](hall-roof-cuts/simd-6t-3.json) · [Kontrolle](hall-roof-cuts-control/simd-6t-3.json) | PASS | 112 / 120 / 218 | 106 / 98 | 112 / 120 / 178 | 66 / 58 | 12.030 % |

## C, D und E · Freigabe und Physik

C vergleicht das größte beobachtete Alter wartender und bereits freigegebener Teile sowie laufender und abgeschlossener Pläne mit 300 Schritten. Am Ende des Kugelfalls dürfen höchstens 200 Teile warten. Die Zahl ihrer Geländezellen und das Endalter werden getrennt ausgewiesen.
Für D zählt der erste gemessene Bewegungsschritt. E nennt den ersten Rapier-Aufruf ab der ersten Körperfreigabe. Die Spalte enthält die direkte Rapier-Zeit und die Dauer einschließlich Physik-Wrapper.

| Fall und Lauf | C | Peak exakt gezählter Teile / Ende | Peak gemeldeter Gelände-Zellen / Ende | Schritte mit unvollständiger Zählung | Höchstalter abgetrennt / freigegeben / Plan / Körperaufprall | Endalter abgetrennt / Plan / Körperaufprall | D / Bewegung | E / Freigabe → Physik / Rapier / Wrapper (ms) |
|---|---|---|---|---:|---|---|---|---|
| [F1 1](F1/simd-6t-1.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 0.795 / 0.890 |
| [F1 2](F1/simd-6t-2.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 1.515 / 1.610 |
| [F1 3](F1/simd-6t-3.json) | PASS | 53 / 0 | 786 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 48 | PASS / 47 → 47 / 0.820 / 0.985 |
| [F2 1](F2/simd-6t-1.json) | PASS | 34 / 0 | 347 / 0 | 0 | 4 / 5 / 1 / 0 | 0 / 0 / 0 | – / 56 | PASS / 51 → 51 / 1.355 / 1.475 |
| [F2 2](F2/simd-6t-2.json) | PASS | 34 / 0 | 347 / 0 | 0 | 4 / 5 / 1 / 0 | 0 / 0 / 0 | – / 56 | PASS / 51 → 51 / 0.850 / 1.080 |
| [F2 3](F2/simd-6t-3.json) | PASS | 34 / 0 | 347 / 0 | 0 | 4 / 5 / 1 / 0 | 0 / 0 / 0 | – / 56 | PASS / 51 → 51 / 1.770 / 1.875 |
| [F3 1](F3/simd-6t-1.json) | PASS | 33 / 0 | 298 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 0.885 / 1.085 |
| [F3 2](F3/simd-6t-2.json) | PASS | 33 / 0 | 298 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 0.770 / 0.865 |
| [F3 3](F3/simd-6t-3.json) | PASS | 33 / 0 | 298 / 0 | 0 | 3 / 4 / 1 / 0 | 0 / 0 / 0 | – / 40 | PASS / 39 → 39 / 0.780 / 0.855 |
| [F4 1](F4/simd-6t-1.json) | PASS | 125 / 0 | 84171 / 0 | 123 | 122 / 123 / 230 / 229 | 0 / 0 / 0 | PASS / 60 | PASS / 60 → 60 / 0.350 / 0.410 |
| [F4 2](F4/simd-6t-2.json) | PASS | 125 / 0 | 84171 / 0 | 123 | 122 / 123 / 230 / 229 | 0 / 0 / 0 | PASS / 60 | PASS / 60 → 60 / 0.615 / 0.675 |
| [F4 3](F4/simd-6t-3.json) | PASS | 125 / 0 | 84171 / 0 | 123 | 122 / 123 / 230 / 229 | 0 / 0 / 0 | PASS / 60 | PASS / 60 → 60 / 0.365 / 0.420 |
| [F5 1](F5/simd-6t-1.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 24 / 25 / 5 / 4 | 0 / 0 / 0 | – / 55 | PASS / 54 → 54 / 1.140 / 1.260 |
| [F5 2](F5/simd-6t-2.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 24 / 25 / 5 / 4 | 0 / 0 / 0 | – / 55 | PASS / 54 → 54 / 1.075 / 1.170 |
| [F5 3](F5/simd-6t-3.json) | PASS | 86 / 0 | 3768 / 0 | 0 | 24 / 25 / 5 / 4 | 0 / 0 / 0 | – / 55 | PASS / 54 → 54 / 0.970 / 1.050 |
| [F6 1](F6/simd-6t-1.json) | PASS | 63 / 0 | 651 / 0 | 0 | 6 / 7 / 2 / 1 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 0.905 / 1.020 |
| [F6 2](F6/simd-6t-2.json) | PASS | 63 / 0 | 651 / 0 | 0 | 6 / 7 / 2 / 1 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 0.780 / 0.870 |
| [F6 3](F6/simd-6t-3.json) | PASS | 63 / 0 | 651 / 0 | 0 | 6 / 7 / 2 / 1 | 0 / 0 / 0 | – / 52 | PASS / 51 → 51 / 1.165 / 1.270 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | PASS | 367 / 0 | 61650 / 0 | 663 | 183 / 184 / 108 / 107 | 0 / 0 / 0 | – / 3 | PASS / 3 → 3 / 0.720 / 0.805 |
| [hall-spheres 2](hall-spheres/simd-6t-2.json) | PASS | 367 / 0 | 61650 / 0 | 663 | 183 / 184 / 108 / 107 | 0 / 0 / 0 | – / 3 | PASS / 3 → 3 / 0.500 / 0.560 |
| [hall-spheres 3](hall-spheres/simd-6t-3.json) | PASS | 367 / 0 | 61650 / 0 | 663 | 183 / 184 / 108 / 107 | 0 / 0 / 0 | – / 3 | PASS / 3 → 3 / 0.650 / 0.720 |
| [hall-roof-cuts 1](hall-roof-cuts/simd-6t-1.json) | PASS | 40 / 0 | 69696 / 0 | 227 | 167 / 168 / 159 / 65 | 0 / 65 / 65 | – / 218 | PASS / 218 → 218 / 0.345 / 0.385 |
| [hall-roof-cuts 2](hall-roof-cuts/simd-6t-2.json) | PASS | 40 / 0 | 69696 / 0 | 227 | 167 / 168 / 159 / 65 | 0 / 65 / 65 | – / 218 | PASS / 218 → 218 / 0.255 / 0.295 |
| [hall-roof-cuts 3](hall-roof-cuts/simd-6t-3.json) | PASS | 40 / 0 | 69696 / 0 | 227 | 167 / 168 / 159 / 65 | 0 / 65 / 65 | – / 218 | PASS / 218 → 218 / 0.260 / 0.300 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | PASS | 466 / 0 | 3752 / 0 | 21 | 35 / 36 / 86 / 85 | 0 / 0 / 0 | – / 16 | PASS / 15 → 15 / 0.265 / 0.325 |
| [sphere-burst 2](sphere-burst/simd-6t-2.json) | PASS | 466 / 0 | 3752 / 0 | 21 | 35 / 36 / 86 / 85 | 0 / 0 / 0 | – / 16 | PASS / 15 → 15 / 0.325 / 0.395 |
| [sphere-burst 3](sphere-burst/simd-6t-3.json) | PASS | 466 / 0 | 3752 / 0 | 21 | 35 / 36 / 86 / 85 | 0 / 0 / 0 | – / 16 | PASS / 15 → 15 / 0.280 / 0.350 |
| [hall-roof 1](hall-roof/simd-6t-1.json) | PASS | 1 / 0 | 100352 / 0 | 4 | 16 / 17 / 128 / 127 | 0 / 0 / 0 | PASS / 30 | PASS / 30 → 30 / 0.095 / 0.135 |
| [hall-roof 2](hall-roof/simd-6t-2.json) | PASS | 1 / 0 | 100352 / 0 | 4 | 16 / 17 / 128 / 127 | 0 / 0 / 0 | PASS / 30 | PASS / 30 → 30 / 0.080 / 0.130 |
| [hall-roof 3](hall-roof/simd-6t-3.json) | PASS | 1 / 0 | 100352 / 0 | 4 | 16 / 17 / 128 / 127 | 0 / 0 / 0 | PASS / 30 | PASS / 30 → 30 / 0.080 / 0.125 |

## G7 · Serielle Vergleichsläufe und Haufen-Uhrläufe

Der rechnerische Faktor ist min(1, 1000 ms / größte 60er-Summe Kernzeit). Er schätzt die Zeitdehnung allein aus der Kernzeit der gemessenen Schritte.
Die seriellen Fälle und Haufen 800 verwenden die tatsächliche 60-Hz-Produkt-Uhr. Die gemessene Zeitdehnung beruht auf vollen einsekündigen Worker-Fenstern.

| Fall und Lauf | Langschritte | Rechnerischer Faktor | Produkt-Uhr min. / Mittel / volle Sekunden unter 60 Schritten | Fremdlastmax. |
|---|---:|---:|---|---|
| [F1 scalar-0t-1](F1/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.997 / 2 von 10 | 12.852 % |
| [F1 scalar-0t-2](F1/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 13.282 % |
| [F1 scalar-0t-3](F1/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 34.438 % (>15 %) |
| [F1 simd-0t-1](F1/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 23.594 % (>15 %) |
| [F1 simd-0t-2](F1/simd-0t-2.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 16.226 % (>15 %) |
| [F1 simd-0t-3](F1/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 28.951 % (>15 %) |
| [F2 scalar-0t-1](F2/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 21.999 % (>15 %) |
| [F2 scalar-0t-2](F2/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 13.034 % |
| [F2 scalar-0t-3](F2/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 42.119 % (>15 %) |
| [F2 simd-0t-1](F2/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 16.368 % (>15 %) |
| [F2 simd-0t-2](F2/simd-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 15.537 % (>15 %) |
| [F2 simd-0t-3](F2/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 30.852 % (>15 %) |
| [F3 scalar-0t-1](F3/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 11.772 % |
| [F3 scalar-0t-2](F3/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 12.760 % |
| [F3 scalar-0t-3](F3/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 38.947 % (>15 %) |
| [F3 simd-0t-1](F3/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 17.476 % (>15 %) |
| [F3 simd-0t-2](F3/simd-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 17.974 % (>15 %) |
| [F3 simd-0t-3](F3/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 33.995 % (>15 %) |
| [F4 scalar-0t-1](F4/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.998 / 4 von 22 | 14.839 % |
| [F4 scalar-0t-2](F4/scalar-0t-2.json) | 1 | 1.000 | 0.983 / 0.998 / 3 von 22 | 11.350 % |
| [F4 scalar-0t-3](F4/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.998 / 2 von 22 | 40.273 % (>15 %) |
| [F4 simd-0t-1](F4/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 17.655 % (>15 %) |
| [F4 simd-0t-2](F4/simd-0t-2.json) | 1 | 1.000 | 0.983 / 0.998 / 2 von 15 | 14.040 % |
| [F4 simd-0t-3](F4/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 43.768 % (>15 %) |
| [F5 scalar-0t-1](F5/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 24.772 % (>15 %) |
| [F5 scalar-0t-2](F5/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 16.807 % (>15 %) |
| [F5 scalar-0t-3](F5/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 31.005 % (>15 %) |
| [F5 simd-0t-1](F5/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 15.322 % (>15 %) |
| [F5 simd-0t-2](F5/simd-0t-2.json) | 1 | 1.000 | 0.983 / 0.999 / 1 von 15 | 13.675 % |
| [F5 simd-0t-3](F5/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 28.618 % (>15 %) |
| [F6 scalar-0t-1](F6/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 14.476 % |
| [F6 scalar-0t-2](F6/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 11.820 % |
| [F6 scalar-0t-3](F6/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 25.245 % (>15 %) |
| [F6 simd-0t-1](F6/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 15.685 % (>15 %) |
| [F6 simd-0t-2](F6/simd-0t-2.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 17.246 % (>15 %) |
| [F6 simd-0t-3](F6/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.999 / 1 von 15 | 38.246 % (>15 %) |
| [hall-spheres scalar-0t-1](hall-spheres/scalar-0t-1.json) | 39 | 1.000 | 0.833 / 0.982 / 8 von 30 | 21.320 % (>15 %) |
| [hall-spheres scalar-0t-2](hall-spheres/scalar-0t-2.json) | 15 | 1.000 | 0.867 / 0.989 / 10 von 30 | 13.975 % |
| [hall-spheres scalar-0t-3](hall-spheres/scalar-0t-3.json) | 53 | 1.000 | 0.800 / 0.973 / 11 von 30 | 19.292 % (>15 %) |
| [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) | 10 | 1.000 | 0.917 / 0.993 / 6 von 30 | 17.114 % (>15 %) |
| [hall-spheres simd-0t-2](hall-spheres/simd-0t-2.json) | 12 | 1.000 | 0.933 / 0.990 / 8 von 30 | 19.922 % (>15 %) |
| [hall-spheres simd-0t-3](hall-spheres/simd-0t-3.json) | 53 | 1.000 | 0.767 / 0.978 / 7 von 30 | 24.796 % (>15 %) |
| [hall-roof-cuts scalar-0t-1](hall-roof-cuts/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 15.655 % (>15 %) |
| [hall-roof-cuts scalar-0t-2](hall-roof-cuts/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 31.311 % (>15 %) |
| [hall-roof-cuts scalar-0t-3](hall-roof-cuts/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 11.542 % |
| [hall-roof-cuts simd-0t-1](hall-roof-cuts/simd-0t-1.json) | 1 | 1.000 | 0.983 / 0.997 / 2 von 10 | 13.277 % |
| [hall-roof-cuts simd-0t-2](hall-roof-cuts/simd-0t-2.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 21.277 % (>15 %) |
| [hall-roof-cuts simd-0t-3](hall-roof-cuts/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.998 / 1 von 10 | 17.134 % (>15 %) |
| [sphere-burst scalar-0t-1](sphere-burst/scalar-0t-1.json) | 3 | 1.000 | 0.967 / 0.995 / 2 von 10 | 14.337 % |
| [sphere-burst scalar-0t-2](sphere-burst/scalar-0t-2.json) | 3 | 1.000 | 0.967 / 0.995 / 2 von 10 | 12.728 % |
| [sphere-burst scalar-0t-3](sphere-burst/scalar-0t-3.json) | 1 | 1.000 | 0.983 / 0.997 / 2 von 10 | 9.404 % |
| [sphere-burst simd-0t-1](sphere-burst/simd-0t-1.json) | 1 | 1.000 | 0.983 / 0.998 / 1 von 10 | 15.532 % (>15 %) |
| [sphere-burst simd-0t-2](sphere-burst/simd-0t-2.json) | 5 | 1.000 | 0.950 / 0.993 / 3 von 10 | 12.728 % |
| [sphere-burst simd-0t-3](sphere-burst/simd-0t-3.json) | 3 | 1.000 | 0.950 / 0.993 / 2 von 10 | 19.670 % (>15 %) |
| [hall-roof scalar-0t-1](hall-roof/scalar-0t-1.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 11.071 % |
| [hall-roof scalar-0t-2](hall-roof/scalar-0t-2.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 2.919 % |
| [hall-roof scalar-0t-3](hall-roof/scalar-0t-3.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 18.544 % (>15 %) |
| [hall-roof simd-0t-1](hall-roof/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 11.956 % |
| [hall-roof simd-0t-2](hall-roof/simd-0t-2.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 8.780 % |
| [hall-roof simd-0t-3](hall-roof/simd-0t-3.json) | 0 | 1.000 | 0.983 / 0.996 / 1 von 4 | 9.011 % |
| [haufen800 scalar-0t-1](haufen800/scalar-0t-1.json) | 107 | 0.896 | 0.650 / 0.971 / 12 von 61 | 17.447 % (>15 %) |
| [haufen800 scalar-0t-2](haufen800/scalar-0t-2.json) | 372 | 0.799 | 0.600 / 0.943 / 16 von 63 | 34.770 % (>15 %) |
| [haufen800 scalar-0t-3](haufen800/scalar-0t-3.json) | 169 | 0.895 | 0.700 / 0.967 / 11 von 62 | 18.223 % (>15 %) |
| [haufen800 simd-0t-1](haufen800/simd-0t-1.json) | 37 | 1.000 | 0.833 / 0.987 / 10 von 60 | 17.104 % (>15 %) |
| [haufen800 simd-0t-2](haufen800/simd-0t-2.json) | 160 | 0.925 | 0.717 / 0.969 / 12 von 61 | 25.742 % (>15 %) |
| [haufen800 simd-0t-3](haufen800/simd-0t-3.json) | 65 | 1.000 | 0.800 / 0.979 / 11 von 61 | 28.022 % (>15 %) |
| [haufen800 simd-6t-1](haufen800/simd-6t-1.json) | 0 | 1.000 | 0.983 / 1.000 / 1 von 60 | 19.029 % (>15 %) |
| [haufen800 simd-6t-2](haufen800/simd-6t-2.json) | 0 | 1.000 | 0.983 / 1.000 / 1 von 60 | 43.887 % (>15 %) |
| [haufen800 simd-6t-3](haufen800/simd-6t-3.json) | 1 | 1.000 | 0.983 / 0.999 / 4 von 60 | 24.336 % (>15 %) |

### Laufende F4-Uhr bis zum Ruhekriterium

Der feste Vergleichshash liegt bei Schritt 900. Danach wird bei einer 30er-Grenze ohne wache Körper und ohne Freigabewarteschlange oder bei Erreichen von Schritt 3.600 ein zweiter Hash angefordert. Das tatsächliche Antwortfenster des Workers kann zwischen Wiederholungen um Schritte variieren. Der feste Hash bleibt vergleichbar.

| Bauart und Wiederholung | Ruhe-Grenze / erreicht | Hash angefordert nach | Tatsächlich gehashter Endschritt | Zusatzschritte | Zusätzliche Wandzeit (ms) |
|---|---|---:|---:|---:|---:|
| [scalar-0t-1](F4/scalar-0t-1.json) | 1320 / ja | 1320 | 1321 | 421 | 7021.600 |
| [scalar-0t-2](F4/scalar-0t-2.json) | 1320 / ja | 1321 | 1322 | 422 | 7056.430 |
| [scalar-0t-3](F4/scalar-0t-3.json) | 1320 / ja | 1321 | 1322 | 422 | 7043.985 |
| [simd-0t-1](F4/simd-0t-1.json) | 900 / ja | 901 | 902 | 2 | 35.105 |
| [simd-0t-2](F4/simd-0t-2.json) | 900 / ja | 902 | 903 | 3 | 55.860 |
| [simd-0t-3](F4/simd-0t-3.json) | 900 / ja | 901 | 902 | 2 | 35.500 |

## A · Kalibrierung je Arbeitsart

Die gemessene Gesamtzeit enthält auch Aufrufe ohne Einheiten. Die Rate teilt die gebuchten Einheiten durch die Zeit der Schritte mit Einheiten. Nullzeit trotz Einheiten kann durch die Taktauflösung entstehen.
Fenster beginnen je Szene und Arbeitsart neu, enthalten mindestens 1.000 gebuchte Einheiten und schließen gemessene Zeit ohne Einheiten zwischen den Buchungen ein. Der kurze Rest am Ende einer Szene bleibt getrennt. Das JSON enthält die einzelnen Fenster und die P50-/P99-Werte der geladenen Rohdaten.

| Bauart | Arbeitsart | Einheiten | Schritte mit Einheiten | Davon mit 0 ms | Zeit aller Schritte (ms) | Zeit der Schritte mit Einheiten (ms) | Einheiten je ms |
|---|---|---:|---:|---:|---:|---:|---:|
| scalar-0t | edit | 1213194 | 3495 | 626 | 890.010 | 833.435 | 1455.655 |
| scalar-0t | stability | 4995126 | 3660 | 15 | 3490.065 | 3490.065 | 1431.242 |
| scalar-0t | connectivity | 1398645 | 1023 | 0 | 764.455 | 764.455 | 1829.598 |
| scalar-0t | searchSetup | 504723 | 978 | 26 | 307.660 | 305.910 | 1649.907 |
| scalar-0t | bodyPlanning | 142098 | 2433 | 391 | 126.835 | 125.240 | 1134.606 |
| scalar-0t | bodyFormation | 333807 | 3294 | 121 | 278.695 | 278.450 | 1198.804 |
| scalar-0t | release | 673539 | 2190 | 8 | 404.080 | 393.740 | 1710.619 |
| scalar-0t | colliderBuild | 4118580 | 5343 | 0 | 2137.235 | 2136.205 | 1927.989 |
| scalar-0t | retirement | 14953627 | 21392 | 9090 | 6106.345 | 6104.945 | 2449.429 |
| scalar-0t | impactFracture | 666234 | 2757 | 1 | 465.210 | 464.195 | 1435.246 |
| simd-0t | edit | 1299711 | 3552 | 594 | 938.785 | 887.410 | 1464.612 |
| simd-0t | stability | 5286762 | 3885 | 12 | 3722.055 | 3722.055 | 1420.388 |
| simd-0t | connectivity | 1359603 | 1032 | 0 | 758.860 | 758.860 | 1791.639 |
| simd-0t | searchSetup | 537855 | 1047 | 29 | 327.920 | 325.850 | 1650.621 |
| simd-0t | bodyPlanning | 161535 | 2460 | 333 | 152.060 | 151.010 | 1069.697 |
| simd-0t | bodyFormation | 347355 | 3255 | 102 | 299.230 | 299.035 | 1161.586 |
| simd-0t | release | 643104 | 2232 | 10 | 369.385 | 358.815 | 1792.300 |
| simd-0t | colliderBuild | 4183794 | 3741 | 1 | 2249.625 | 2249.190 | 1860.134 |
| simd-0t | retirement | 10615098 | 21583 | 10035 | 5021.615 | 5020.620 | 2114.300 |
| simd-0t | impactFracture | 712872 | 2886 | 1 | 512.155 | 511.245 | 1394.384 |
| simd-6t | edit | 1299711 | 3552 | 1213 | 815.015 | 787.925 | 1649.536 |
| simd-6t | stability | 5286762 | 3885 | 28 | 3422.425 | 3422.425 | 1544.742 |
| simd-6t | connectivity | 1359603 | 1032 | 0 | 707.015 | 707.015 | 1923.019 |
| simd-6t | searchSetup | 537855 | 1047 | 40 | 289.455 | 288.360 | 1865.221 |
| simd-6t | bodyPlanning | 161535 | 2460 | 610 | 130.980 | 130.390 | 1238.860 |
| simd-6t | bodyFormation | 347355 | 3255 | 200 | 260.830 | 260.680 | 1332.496 |
| simd-6t | release | 643104 | 2232 | 16 | 322.095 | 314.660 | 2043.806 |
| simd-6t | colliderBuild | 4183794 | 3741 | 0 | 2030.185 | 2029.885 | 2061.099 |
| simd-6t | retirement | 10615074 | 21579 | 12336 | 4223.930 | 4223.295 | 2513.458 |
| simd-6t | impactFracture | 712872 | 2886 | 30 | 400.035 | 399.445 | 1784.656 |

Das A-Messziel für SIMD6 liegt bei 0,6–1,2 ms im P50 und höchstens 2 ms im P99 je 1.000 Einheiten.

| Bauart | Arbeitsart | Abgeschlossene Fenster | P50 / P99 (ms je 1.000) | A-Messziel | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |
|---|---|---:|---|---|---:|---:|
| scalar-0t | edit | 669 | 0.636 / 2.726 | – | 5109 | 24.940 |
| scalar-0t | stability | 3309 | 0.667 / 2.286 | – | 12030 | 5.505 |
| scalar-0t | connectivity | 684 | 0.651 / 1.543 | – | 8319 | 3.310 |
| scalar-0t | searchSetup | 327 | 0.645 / 1.178 | – | 15711 | 8.990 |
| scalar-0t | bodyPlanning | 114 | 0.825 / 1.753 | – | 18018 | 18.340 |
| scalar-0t | bodyFormation | 234 | 0.712 / 2.075 | – | 10455 | 13.265 |
| scalar-0t | release | 483 | 0.382 / 1.820 | – | 14568 | 18.365 |
| scalar-0t | colliderBuild | 1971 | 0.581 / 1.855 | – | 3483 | 3.120 |
| scalar-0t | retirement | 6017 | 0.315 / 1.047 | – | 11485 | 7.525 |
| scalar-0t | impactFracture | 375 | 0.680 / 1.935 | – | 9423 | 10.630 |
| simd-0t | edit | 723 | 0.639 / 2.691 | – | 7563 | 25.825 |
| simd-0t | stability | 3480 | 0.656 / 2.365 | – | 14364 | 8.620 |
| simd-0t | connectivity | 684 | 0.665 / 1.617 | – | 7917 | 3.640 |
| simd-0t | searchSetup | 345 | 0.655 / 1.409 | – | 14982 | 9.570 |
| simd-0t | bodyPlanning | 132 | 0.879 / 1.836 | – | 18486 | 19.690 |
| simd-0t | bodyFormation | 252 | 0.734 / 2.131 | – | 9243 | 13.545 |
| simd-0t | release | 477 | 0.377 / 1.774 | – | 11892 | 17.270 |
| simd-0t | colliderBuild | 1908 | 0.571 / 2.017 | – | 8781 | 8.100 |
| simd-0t | retirement | 4314 | 0.394 / 1.099 | – | 11583 | 7.195 |
| simd-0t | impactFracture | 417 | 0.656 / 1.935 | – | 6921 | 9.520 |
| simd-6t | edit | 723 | 0.568 / 2.314 | FAIL | 7563 | 12.095 |
| simd-6t | stability | 3480 | 0.607 / 2.161 | FAIL | 14364 | 6.930 |
| simd-6t | connectivity | 684 | 0.615 / 1.537 | PASS | 7917 | 3.215 |
| simd-6t | searchSetup | 345 | 0.581 / 1.255 | FAIL | 14982 | 8.735 |
| simd-6t | bodyPlanning | 132 | 0.795 / 1.710 | PASS | 18486 | 16.950 |
| simd-6t | bodyFormation | 252 | 0.594 / 1.727 | FAIL | 9243 | 11.285 |
| simd-6t | release | 477 | 0.309 / 1.717 | FAIL | 11892 | 15.385 |
| simd-6t | colliderBuild | 1908 | 0.525 / 1.771 | FAIL | 8781 | 7.350 |
| simd-6t | retirement | 4314 | 0.291 / 0.978 | FAIL | 11559 | 2.585 |
| simd-6t | impactFracture | 417 | 0.515 / 1.865 | FAIL | 6921 | 5.900 |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| F4 scalar-0t-2 | 1 | 24.700 | [JSON](F4/scalar-0t-2.json) | [Gzip](F4/scalar-0t-2.steps.json.gz) |
| F4 simd-0t-2 | 1 | 25.860 | [JSON](F4/simd-0t-2.json) | [Gzip](F4/simd-0t-2.steps.json.gz) |
| F5 simd-0t-2 | 1 | 16.860 | [JSON](F5/simd-0t-2.json) | [Gzip](F5/simd-0t-2.steps.json.gz) |
| hall-spheres scalar-0t-1 | 39 | 28.340 | [JSON](hall-spheres/scalar-0t-1.json) | [Gzip](hall-spheres/scalar-0t-1.steps.json.gz) |
| hall-spheres scalar-0t-2 | 15 | 22.485 | [JSON](hall-spheres/scalar-0t-2.json) | [Gzip](hall-spheres/scalar-0t-2.steps.json.gz) |
| hall-spheres scalar-0t-3 | 53 | 22.890 | [JSON](hall-spheres/scalar-0t-3.json) | [Gzip](hall-spheres/scalar-0t-3.steps.json.gz) |
| hall-spheres simd-0t-1 | 10 | 24.160 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |
| hall-spheres simd-0t-2 | 12 | 46.725 | [JSON](hall-spheres/simd-0t-2.json) | [Gzip](hall-spheres/simd-0t-2.steps.json.gz) |
| hall-spheres simd-0t-3 | 53 | 23.505 | [JSON](hall-spheres/simd-0t-3.json) | [Gzip](hall-spheres/simd-0t-3.steps.json.gz) |
| hall-roof-cuts simd-0t-1 | 1 | 23.625 | [JSON](hall-roof-cuts/simd-0t-1.json) | [Gzip](hall-roof-cuts/simd-0t-1.steps.json.gz) |
| sphere-burst scalar-0t-1 | 3 | 28.185 | [JSON](sphere-burst/scalar-0t-1.json) | [Gzip](sphere-burst/scalar-0t-1.steps.json.gz) |
| sphere-burst scalar-0t-2 | 3 | 25.055 | [JSON](sphere-burst/scalar-0t-2.json) | [Gzip](sphere-burst/scalar-0t-2.steps.json.gz) |
| sphere-burst scalar-0t-3 | 1 | 21.315 | [JSON](sphere-burst/scalar-0t-3.json) | [Gzip](sphere-burst/scalar-0t-3.steps.json.gz) |
| sphere-burst simd-0t-1 | 1 | 17.805 | [JSON](sphere-burst/simd-0t-1.json) | [Gzip](sphere-burst/simd-0t-1.steps.json.gz) |
| sphere-burst simd-0t-2 | 5 | 23.755 | [JSON](sphere-burst/simd-0t-2.json) | [Gzip](sphere-burst/simd-0t-2.steps.json.gz) |
| sphere-burst simd-0t-3 | 3 | 18.760 | [JSON](sphere-burst/simd-0t-3.json) | [Gzip](sphere-burst/simd-0t-3.steps.json.gz) |
| haufen800 scalar-0t-1 | 107 | 31.290 | [JSON](haufen800/scalar-0t-1.json) | [Gzip](haufen800/scalar-0t-1.steps.json.gz) |
| haufen800 scalar-0t-2 | 372 | 49.640 | [JSON](haufen800/scalar-0t-2.json) | [Gzip](haufen800/scalar-0t-2.steps.json.gz) |
| haufen800 scalar-0t-3 | 169 | 21.765 | [JSON](haufen800/scalar-0t-3.json) | [Gzip](haufen800/scalar-0t-3.steps.json.gz) |
| haufen800 simd-0t-1 | 37 | 20.860 | [JSON](haufen800/simd-0t-1.json) | [Gzip](haufen800/simd-0t-1.steps.json.gz) |
| haufen800 simd-0t-2 | 160 | 23.370 | [JSON](haufen800/simd-0t-2.json) | [Gzip](haufen800/simd-0t-2.steps.json.gz) |
| haufen800 simd-0t-3 | 65 | 22.810 | [JSON](haufen800/simd-0t-3.json) | [Gzip](haufen800/simd-0t-3.steps.json.gz) |
| haufen800 simd-6t-3 | 1 | 17.260 | [JSON](haufen800/simd-6t-3.json) | [Gzip](haufen800/simd-6t-3.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 1112 | 49.640 | 49.170 |
| damageMs | 1 | 32.830 | 30.595 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| damageMs | 30.595 | [hall-spheres simd-0t-2](hall-spheres/simd-0t-2.json) |
| stabilityMs | 30.590 | [hall-spheres simd-0t-2](hall-spheres/simd-0t-2.json) |
| returnMs | 12.430 | [F4 simd-0t-3](F4/simd-0t-3.json) |
| directEditsMs | 11.500 | [hall-roof simd-0t-2](hall-roof/simd-0t-2.json) |
| rapierTransferMs | 11.340 | [hall-roof simd-0t-2](hall-roof/simd-0t-2.json) |
| releaseMs | 7.655 | [F4 simd-0t-2](F4/simd-0t-2.json) |
| formationMs | 7.365 | [F4 simd-0t-2](F4/simd-0t-2.json) |
| returnColliderMs | 7.050 | [F4 simd-0t-3](F4/simd-0t-3.json) |
| releasePrepareMs | 6.195 | [F4 simd-0t-2](F4/simd-0t-2.json) |
| impactBodyPlanningMs | 5.570 | [hall-roof simd-0t-2](hall-roof/simd-0t-2.json) |
| generateMs | 5.290 | [sphere-burst scalar-0t-1](sphere-burst/scalar-0t-1.json) |
| releaseColliderMs | 5.255 | [F4 scalar-0t-3](F4/scalar-0t-3.json) |
| connectivityMs | 4.060 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| searchSetupMs | 3.695 | [sphere-burst simd-0t-2](sphere-burst/simd-0t-2.json) |
| invalidateReleasesMs | 2.740 | [hall-roof-cuts scalar-0t-3](hall-roof-cuts/scalar-0t-3.json) |
| applyMs | 2.475 | [F5 simd-0t-2](F5/simd-0t-2.json) |
| queueDisconnectedMs | 2.320 | [hall-roof scalar-0t-3](hall-roof/scalar-0t-3.json) |
| impactBodyTransferMs | 1.645 | [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 110535 Schritte in 102 Läufen. 0 Schritte verletzten die Regel `Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: 128. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 5400 | 9 | 78 | 78 | 9984 | 44838 | 476298 |
| F2 | 8100 | 108 | 492 | 492 | 62976 | 151872 | 3184698 |
| F3 | 8100 | 81 | 342 | 342 | 43776 | 98106 | 633147 |
| F4 | 9375 | 3432 | 5571 | 5571 | 713088 | 15519656 | 23332657 |
| F5 | 8100 | 42 | 396 | 396 | 50688 | 1088550 | 3128052 |
| F6 | 8100 | 348 | 1974 | 1974 | 252672 | 2041086 | 3947229 |
| hall-spheres | 16200 | 1656 | 5376 | 5376 | 688128 | 16263216 | 27447792 |
| hall-roof-cuts | 5400 | 0 | 0 | 0 | 0 | 1192674 | 10174785 |
| sphere-burst | 5400 | 318 | 1104 | 1104 | 141312 | 1356144 | 4974825 |
| hall-roof | 2160 | 0 | 0 | 0 | 0 | 0 | 1995444 |
| haufen800 | 32400 | 0 | 0 | 0 | 0 | 0 | 5096400 |
| hall-roof-cuts-control | 1800 | 9 | 108 | 108 | 13824 | 178086 | 1526292 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| SIMD6-Pflichtläufe | 25023 | 0 | 8.840 | 8.865 | 0.025 | directEditsMs (6.525 ms) | [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json), Schritt 4 |
| Serielle Vergleichsläufe | 51312 | 1 | 31.085 | 32.830 | 1.745 | damageMs (30.595 ms) | [hall-spheres simd-0t-2](hall-spheres/simd-0t-2.json), Schritt 90 |
| B-Kontrolle und Haufen-Uhrläufe | 34200 | 0 | 6.635 | 6.655 | 0.020 | directEditsMs (0.005 ms) | [haufen800 scalar-0t-3](haufen800/scalar-0t-3.json), Schritt 2070 |

### G2-Einzelschritte über 8 ms Restzeit

| SIMD6-Pflichtlauf | Schritt | Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase | Gebuchte Einheiten / verfügbar | Drei längste Arbeitsarten (ms / Einheiten) |
|---|---:|---:|---:|---:|---|---|---|
| [F2 1](F2/simd-6t-1.json) | 270 | 8.275 | 8.410 | 0.135 | damageMs 7.480 | 2710 / 6000 | stability 6.930 / 1372, colliderBuild 0.635 / 362, edit 0.605 / 863 |
| [hall-spheres 1](hall-spheres/simd-6t-1.json) | 1 | 8.110 | 8.225 | 0.115 | directEditsMs 3.355 | 3746 / 6000 | edit 2.610 / 1322, colliderBuild 1.620 / 1267, connectivity 1.545 / 980 |
| [sphere-burst 1](sphere-burst/simd-6t-1.json) | 4 | 8.840 | 8.865 | 0.025 | directEditsMs 6.525 | 3938 / 6000 | colliderBuild 5.295 / 905, edit 3.160 / 3020, release 0.310 / 13 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 110 → 60 | -50 | 900 → 900 | 18.3045 % → 19.5149 % | 1381 → 901 | 22.4404 % → 19.5149 % | 1.4178 % → 1.3434 % |
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 2](F4/simd-6t-2.json) | 110 → 60 | -50 | 900 → 900 | 18.3045 % → 19.5149 % | 1381 → 901 | 22.4404 % → 19.5149 % | 1.4178 % → 1.3434 % |
| [F4 Basis](../../performance/abnahme-rx/F4/simd-6t-1.json) → [Lauf 3](F4/simd-6t-3.json) | 110 → 60 | -50 | 900 → 900 | 18.3045 % → 19.5149 % | 1381 → 901 | 22.4404 % → 19.5149 % | 1.4178 % → 1.3434 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 3 | 1 | 1800 → 1800 | 28.5697 % → 27.8399 % | 1800 → 1800 | 28.5697 % → 27.8399 % | 3.4794 % → 26.8789 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 2](hall-spheres/simd-6t-2.json) | 2 → 3 | 1 | 1800 → 1800 | 28.5697 % → 27.8399 % | 1800 → 1800 | 28.5697 % → 27.8399 % | 3.4794 % → 26.8789 % |
| [hall-spheres Basis](../../performance/abnahme-rx/hall-spheres/simd-6t-1.json) → [Lauf 3](hall-spheres/simd-6t-3.json) | 2 → 3 | 1 | 1800 → 1800 | 28.5697 % → 27.8399 % | 1800 → 1800 | 28.5697 % → 27.8399 % | 3.4794 % → 26.8789 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 82 → 30 | -52 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 2](hall-roof/simd-6t-2.json) | 82 → 30 | -52 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |
| [hall-roof Basis](../../performance/abnahme-rx/hall-roof/simd-6t-1.json) → [Lauf 3](hall-roof/simd-6t-3.json) | 82 → 30 | -52 | 240 → 240 | 0.0000 % → 0.0005 % | 240 → 240 | 0.0000 % → 0.0005 % | 0.0163 % → 0.0169 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 60 | 60 | – | 0 |
| [F4 simd-6t-2](F4/simd-6t-2.json) | 30 | 30 | 60 | 60 | – | 0 |
| [F4 simd-6t-3](F4/simd-6t-3.json) | 30 | 30 | 60 | 60 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 3 | 3 | – | 77 |
| [hall-spheres simd-6t-2](hall-spheres/simd-6t-2.json) | 1 | 1 | 3 | 3 | – | 77 |
| [hall-spheres simd-6t-3](hall-spheres/simd-6t-3.json) | 1 | 1 | 3 | 3 | – | 77 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | 218 | 218 | – | 169 |
| [hall-roof-cuts simd-6t-2](hall-roof-cuts/simd-6t-2.json) | 1 | 1 | 218 | 218 | – | 169 |
| [hall-roof-cuts simd-6t-3](hall-roof-cuts/simd-6t-3.json) | 1 | 1 | 218 | 218 | – | 169 |
| [sphere-burst scalar-0t-1](sphere-burst/scalar-0t-1.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst scalar-0t-2](sphere-burst/scalar-0t-2.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst scalar-0t-3](sphere-burst/scalar-0t-3.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst simd-0t-1](sphere-burst/simd-0t-1.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst simd-0t-2](sphere-burst/simd-0t-2.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst simd-0t-3](sphere-burst/simd-0t-3.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst simd-6t-2](sphere-burst/simd-6t-2.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [sphere-burst simd-6t-3](sphere-burst/simd-6t-3.json) | 1 | 1 | 15 | 16 | 25 | 24 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 30 | 30 | – | 0 |
| [hall-roof simd-6t-2](hall-roof/simd-6t-2.json) | 1 | 1 | 30 | 30 | – | 0 |
| [hall-roof simd-6t-3](hall-roof/simd-6t-3.json) | 1 | 1 | 30 | 30 | – | 0 |
