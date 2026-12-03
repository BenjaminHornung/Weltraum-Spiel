# Schutt 1 · Abnahmeauszug

RX-Rohdaten für 30/30 vorgesehene Läufe. Vergleichsbasis `c7a08a1c7ef44656f607e7792a62855f8289b341`.
K automatisch FAIL. Bildsichtung Kugelfall und Viadukt FAIL.
[J-Prüfsummen und neue Replay-Bindungen](replays/abgleich.json) · 420 Vergleiche, 410 geprüfte Produkt-Worker-Wiedergaben.
[Erstlauf bis zum Chrome-Abbruch](replays/konsole.txt) · [Fortsetzung](replays/nachlauf/konsole.txt) mit 48 weiterverwendeten Nachweisdateien.

[Separater Kontrolllauf mit 112 Schnitten](schnittkontrolle/hall-roof-cuts-control/simd-6t-1.json) · Übernahme 120, Freigabe 178. Die Hauptserie umfasst weiterhin 30 Läufe.
[Freigaben aus den Schrittrohdaten](trennschnitt-auswertung.json). Die ursprünglichen Ergebnisdateien dokumentieren die erste Auswertung mit dem Standprüfungszähler.
[Verlängerte Beobachtung F4](verlaengert/F4/simd-6t-1.json) bis Schritt 14407. Ruhe nicht erreicht, 18150 Paketzellen und 2804 offene lose Arbeitspositionen. Die Nachläufe mit Zwischenaufzeichnung sind außerhalb der Hauptserie.
[Verlängerte Beobachtung hall-roof-cuts](verlaengert/hall-roof-cuts/simd-6t-1.json) bis Schritt 14406. Ruhe nicht erreicht, 6301 Paketzellen und 1844 offene lose Arbeitspositionen. Die Nachläufe mit Zwischenaufzeichnung sind außerhalb der Hauptserie. Überlappung: Separater sichtbarer Hallenlauf d1b auf derselben RX 7900 XTX (2026-12-03T12:34:45.410Z bis 2026-12-03T12:34:48.476Z), Mögliches Überlappungsfenster der separaten F4-Bildaufnahme auf derselben RX 7900 XTX (2026-12-03T12:34:48.476Z bis 2026-12-03T12:35:40Z).

| Prüfung | Ergebnis |
|---|---|
| A | PASS |
| D | FAIL |
| J | PASS |
| K | FAIL |
| L | PASS |

## K · Alle RX-Wiederholungen

| Szene | Lauf | Ruheschritt / Replayende | Kern max. ms | Eigenzeit p99,9 / max. ms | Schlechtestes 60er-Mittel ms | Bildabstand p95 / max. ms | Max. Wartealter Schritte | Fremdlast max. % | Verfehlte K-Kriterien | Bilder |
|---|---|---|---:|---|---:|---|---:|---:|---|---|
| F1 | [1](rx/F1/simd-6t-1.json) | 632 / 633 | 6.045 | 6.000 / 6.000 | 1.255 | 33.865 / 104.445 | 4 | 13.136 | frames | – |
| F1 | [2](rx/F1/simd-6t-2.json) | 631 / 632 | 5.785 | 4.915 / 4.915 | 1.240 | 32.440 / 103.605 | 4 | 9.974 | frames | – |
| F1 | [3](nachmessung-rest/F1/simd-6t-3.json) | 631 / 632 | 6.655 | 6.605 / 6.605 | 1.287 | 33.500 / 76.600 | 4 | 23.817 | frames | – |
| F2 | [1](rx/F2/simd-6t-1.json) | 933 / 934 | 5.230 | 4.725 / 4.725 | 2.337 | 34.300 / 103.940 | 6 | 29.121 | frames | – |
| F2 | [2](rx/F2/simd-6t-2.json) | 933 / 934 | 17.830 | 5.445 / 5.445 | 2.223 | 36.415 / 1033.185 | 6 | 13.626 | overall, frames | – |
| F2 | [3](nachmessung-rest/F2/simd-6t-3.json) | 931 / 933 | 5.120 | 5.060 / 5.060 | 2.125 | 34.655 / 115.435 | 6 | 33.834 | frames | – |
| F3 | [1](rx/F3/simd-6t-1.json) | 931 / 933 | 4.310 | 4.250 / 4.250 | 0.678 | 32.160 / 98.695 | 4 | 13.800 | frames | – |
| F3 | [2](rx/F3/simd-6t-2.json) | 931 / 933 | 4.395 | 4.355 / 4.355 | 0.741 | 31.770 / 1035.635 | 4 | 24.293 | frames | – |
| F3 | [3](nachmessung-rest/F3/simd-6t-3.json) | 931 / 933 | 3.720 | 3.585 / 3.585 | 0.783 | 32.965 / 96.710 | 4 | 25.349 | frames | – |
| F4 | [1](nachmessung/F4/simd-6t-1.json) | 7200 / 7207 | 78.340 | 5.870 / 54.210 | 4.717 | 51.360 / 1053.725 | 6949 | 23.115 | quiet, overall, ownMax, frames, wait, pictures | [vorher](nachmessung/F4/simd-6t-1-vorher-step-1.png), [mitten](nachmessung/F4/simd-6t-1-mitten-step-61.png) |
| F4 | [2](nachmessung-rest/F4/simd-6t-2.json) | 7200 / 7203 | 10.135 | 5.425 / 6.870 | 5.664 | 39.900 / 90.100 | 6945 | 37.683 | quiet, frames, wait | – |
| F4 | [3](nachmessung-rest/F4/simd-6t-3.json) | 7200 / 7207 | 23.795 | 5.240 / 7.190 | 5.273 | 39.955 / 119.060 | 6949 | 26.493 | quiet, overall, frames, wait | – |
| F5 | [1](rx/F5/simd-6t-1.json) | 932 / 933 | 15.790 | 14.440 / 14.440 | 5.769 | 34.670 / 121.435 | 29 | 24.442 | ownP999, ownMax, frames | – |
| F5 | [2](nachmessung-rest/F5/simd-6t-2.json) | 932 / 933 | 15.110 | 9.645 / 9.645 | 6.130 | 34.345 / 110.185 | 29 | 30.019 | ownP999, frames | – |
| F5 | [3](nachmessung-rest/F5/simd-6t-3.json) | 932 / 934 | 12.015 | 9.480 / 9.480 | 5.886 | 34.890 / 117.310 | 29 | 18.514 | ownP999, frames | – |
| F6 | [1](rx/F6/simd-6t-1.json) | 931 / 932 | 5.700 | 5.345 / 5.345 | 2.405 | 34.170 / 103.990 | 7 | 25.080 | frames | – |
| F6 | [2](nachmessung-rest/F6/simd-6t-2.json) | 931 / 932 | 6.360 | 5.645 / 5.645 | 2.552 | 34.080 / 110.635 | 7 | 30.662 | frames | – |
| F6 | [3](nachmessung-rest/F6/simd-6t-3.json) | 932 / 933 | 8.740 | 8.715 / 8.715 | 2.535 | 34.185 / 104.380 | 7 | 18.341 | ownP999, frames | – |
| hall-spheres | [1](nachmessung/hall-spheres/simd-6t-1.json) | 7200 / 7202 | 28.715 | 7.110 / 15.380 | 8.831 | 37.685 / 1039.695 | 6608 | 15.575 | quiet, overall, ownMax, worstSecond, frames, wait, pictures | [vorher](nachmessung/hall-spheres/simd-6t-1-vorher-step-0.png), [mitten](nachmessung/hall-spheres/simd-6t-1-mitten-step-32.png) |
| hall-spheres | [2](nachmessung-rest/hall-spheres/simd-6t-2.json) | 7200 / 7206 | 13.485 | 6.925 / 11.685 | 9.405 | 36.655 / 64.310 | 6612 | 26.151 | quiet, worstSecond, frames, wait | – |
| hall-spheres | [3](nachmessung-rest/hall-spheres/simd-6t-3.json) | 7200 / 7206 | 46.785 | 6.485 / 13.375 | 8.598 | 36.950 / 82.695 | 6612 | 46.224 | quiet, overall, ownMax, worstSecond, frames, wait | – |
| sphere-burst | [1](rx/sphere-burst/simd-6t-1.json) | 632 / 633 | 8.140 | 5.775 / 5.775 | 5.212 | 33.535 / 80.400 | 137 | 11.104 | frames | – |
| sphere-burst | [2](nachmessung-rest/sphere-burst/simd-6t-2.json) | 631 / 632 | 8.225 | 7.440 / 7.440 | 5.557 | 34.210 / 96.725 | 137 | 21.254 | frames | – |
| sphere-burst | [3](nachmessung-rest/sphere-burst/simd-6t-3.json) | 631 / 632 | 9.270 | 7.825 / 7.825 | 5.676 | 33.865 / 67.730 | 137 | 14.827 | frames | – |
| hall-roof-cuts | [1](nachmessung/hall-roof-cuts/simd-6t-1.json) | 7200 / 7203 | 55.245 | 11.245 / 54.590 | 5.971 | 37.550 / 1038.665 | 6630 | 18.683 | quiet, overall, ownP999, ownMax, frames, wait | – |
| hall-roof-cuts | [2](nachmessung-rest/hall-roof-cuts/simd-6t-2.json) | 7200 / 7202 | 22.715 | 6.655 / 14.035 | 7.090 | 34.840 / 72.215 | 6629 | 30.052 | quiet, overall, ownMax, frames, wait | – |
| hall-roof-cuts | [3](nachmessung-rest/hall-roof-cuts/simd-6t-3.json) | 7200 / 7203 | 37.040 | 6.680 / 8.925 | 7.405 | 34.765 / 65.190 | 6630 | 32.013 | quiet, overall, frames, wait | – |
| hall-roof | [1](ruhe-korrektur/hall-roof/simd-6t-1.json) | 459 / 460 | 8.455 | 8.435 / 8.435 | 3.103 | 31.705 / 83.360 | 128 | 8.428 | ownP999, frames | – |
| hall-roof | [2](ruhe-korrektur/hall-roof/simd-6t-2.json) | 461 / 462 | 9.200 | 9.150 / 9.150 | 3.192 | 31.780 / 58.380 | 128 | 10.198 | ownP999, frames | – |
| hall-roof | [3](ruhe-korrektur/hall-roof/simd-6t-3.json) | 459 / 460 | 6.600 | 6.585 / 6.585 | 2.729 | 32.275 / 67.670 | 128 | 9.846 | frames | – |

- [nachmessung-rest/hall-roof-cuts/simd-6t-2.json](nachmessung-rest/hall-roof-cuts/simd-6t-2.json) überlappt Separater sichtbarer Vorschau-Kontrolllauf auf derselben RX 7900 XTX (2026-12-03T12:14:33.700Z bis 2026-12-03T12:14:37.254Z).
- [nachmessung-rest/hall-roof-cuts/simd-6t-3.json](nachmessung-rest/hall-roof-cuts/simd-6t-3.json) überlappt Separater sichtbarer Kontrolllauf zur Ruhedarstellung auf derselben RX 7900 XTX (2026-12-03T12:23:01Z bis 2026-12-03T12:23:05Z).
- [Vorläufiges Hallendach-Ende 1](rx/hall-roof/simd-6t-1.json) bei Schritt 325. In 18/30 Schritten lief noch Arbeit. Der letzte Schritt hatte 5000 Einheiten Rückgabearbeit bei 100351 Körperzellen. [Korrigierter Lauf](ruhe-korrektur/hall-roof/simd-6t-1.json) bis 460.
- [Vorläufiges Hallendach-Ende 2](nachmessung-rest/hall-roof/simd-6t-2.json) bei Schritt 326. In 19/30 Schritten lief noch Arbeit. Der letzte Schritt hatte 4999 Einheiten Rückgabearbeit bei 100351 Körperzellen. [Korrigierter Lauf](ruhe-korrektur/hall-roof/simd-6t-2.json) bis 462.
- [Vorläufiges Hallendach-Ende 3](nachmessung-rest/hall-roof/simd-6t-3.json) bei Schritt 326. In 19/30 Schritten lief noch Arbeit. Der letzte Schritt hatte 4999 Einheiten Rückgabearbeit bei 100351 Körperzellen. [Korrigierter Lauf](ruhe-korrektur/hall-roof/simd-6t-3.json) bis 460.

### Hallendach · Ursprüngliche Zeitmessungen

Die Zeitmessungen enden am ursprünglich angenommenen Ruhefenster. Seine K-Einstufung steht unverändert in den verlinkten Rohdaten. Die Tabelle oben führt den korrigierten Ruhe- und Endstand auf, sobald er vorliegt.

| Lauf | Replayende | Kern max. ms | Eigenzeit p99,9 / max. ms | Schlechtestes 60er-Mittel ms | Bildabstand p95 / max. ms | Ursprünglich verfehlte K-Kriterien |
|---|---:|---:|---|---:|---|---|
| [1](rx/hall-roof/simd-6t-1.json) | 327 | 7.640 | 6.635 / 6.635 | 1.274 | 31.795 / 59.920 | frames |
| [2](nachmessung-rest/hall-roof/simd-6t-2.json) | 327 | 7.660 | 7.535 / 7.535 | 1.553 | 31.890 / 59.470 | frames |
| [3](nachmessung-rest/hall-roof/simd-6t-3.json) | 327 | 12.100 | 12.080 / 12.080 | 1.499 | 31.685 / 68.680 | ownP999, ownMax, frames |

### Anzeigeprojektion

Die Projektion erfasst die Übertragung aus WASM einschließlich der JS-Kopien. Die Zeitwerte hier gehen nicht in die Kernzeit-Gates ein.

| Szene / Lauf | Proben | Größte Projektionen in ms @ Schritt | Größte Kernschritt-plus-Projektion in ms @ Schritt |
|---|---:|---|---|
| F1 / 1 | 633 | 0.285 @ 381, 0.260 @ 1, 0.230 @ 61 | 6.155 @ 30, 5.340 @ 48, 4.500 @ 49 |
| F1 / 2 | 632 | 0.525 @ 447, 0.515 @ 479, 0.335 @ 85 | 5.900 @ 48, 5.070 @ 30, 4.865 @ 50 |
| F1 / 3 | 632 | 0.290 @ 156, 0.270 @ 510, 0.220 @ 1 | 6.760 @ 30, 5.765 @ 48, 4.505 @ 153 |
| F2 / 1 | 934 | 0.270 @ 1, 0.185 @ 62, 0.175 @ 510 | 5.295 @ 270, 4.725 @ 31, 4.255 @ 210 |
| F2 / 2 | 934 | 0.265 @ 510, 0.215 @ 1, 0.215 @ 62 | 17.890 @ 139, 17.580 @ 142, 6.355 @ 149 |
| F2 / 3 | 933 | 0.235 @ 510, 0.210 @ 1, 0.195 @ 62 | 5.215 @ 30, 4.665 @ 217, 4.660 @ 294 |
| F3 / 1 | 933 | 0.310 @ 510, 0.185 @ 1, 0.165 @ 144 | 4.390 @ 30, 3.675 @ 32, 3.210 @ 90 |
| F3 / 2 | 933 | 0.270 @ 439, 0.240 @ 1, 0.225 @ 510 | 4.465 @ 30, 4.000 @ 1, 3.260 @ 32 |
| F3 / 3 | 933 | 0.390 @ 1, 0.280 @ 510, 0.175 @ 61 | 3.805 @ 90, 3.650 @ 32, 3.585 @ 1 |
| F4 / 1 | 7207 | 1.860 @ 721, 1.470 @ 5956, 1.435 @ 1643 | 78.475 @ 5019, 26.415 @ 3781, 22.850 @ 5263 |
| F4 / 2 | 7203 | 2.885 @ 3102, 2.515 @ 1668, 1.425 @ 725 | 10.425 @ 4062, 10.415 @ 4921, 9.830 @ 4736 |
| F4 / 3 | 7207 | 1.475 @ 3138, 1.470 @ 732, 1.430 @ 5960 | 24.340 @ 969, 13.705 @ 6783, 10.925 @ 6950 |
| F5 / 1 | 933 | 0.735 @ 518, 0.315 @ 1, 0.310 @ 510 | 15.865 @ 99, 13.705 @ 98, 11.180 @ 57 |
| F5 / 2 | 933 | 0.480 @ 518, 0.360 @ 386, 0.310 @ 398 | 15.230 @ 57, 10.615 @ 422, 10.395 @ 55 |
| F5 / 3 | 934 | 2.995 @ 58, 0.795 @ 435, 0.530 @ 518 | 12.810 @ 435, 10.025 @ 443, 9.730 @ 437 |
| F6 / 1 | 932 | 0.995 @ 902, 0.805 @ 59, 0.280 @ 58 | 5.765 @ 150, 5.475 @ 30, 5.145 @ 336 |
| F6 / 2 | 932 | 1.665 @ 755, 0.430 @ 58, 0.320 @ 510 | 6.450 @ 150, 5.535 @ 30, 5.470 @ 195 |
| F6 / 3 | 933 | 0.285 @ 510, 0.230 @ 1, 0.185 @ 527 | 8.775 @ 36, 6.005 @ 150, 5.330 @ 90 |
| hall-spheres / 1 | 7202 | 0.945 @ 5282, 0.715 @ 1, 0.645 @ 4678 | 28.880 @ 1147, 15.750 @ 4324, 15.395 @ 658 |
| hall-spheres / 2 | 7206 | 1.380 @ 4004, 0.990 @ 3028, 0.790 @ 4564 | 13.635 @ 1407, 12.945 @ 5626, 12.910 @ 663 |
| hall-spheres / 3 | 7206 | 4.050 @ 4062, 1.175 @ 4335, 1.130 @ 6765 | 46.895 @ 1693, 14.850 @ 1114, 13.975 @ 1104 |
| sphere-burst / 1 | 633 | 0.275 @ 1, 0.185 @ 102, 0.175 @ 71 | 8.185 @ 190, 7.545 @ 162, 7.355 @ 188 |
| sphere-burst / 2 | 632 | 0.295 @ 1, 0.200 @ 510, 0.200 @ 71 | 8.325 @ 91, 7.955 @ 180, 7.925 @ 275 |
| sphere-burst / 3 | 632 | 0.250 @ 1, 0.205 @ 108, 0.185 @ 71 | 9.400 @ 170, 9.125 @ 275, 9.025 @ 165 |
| hall-roof-cuts / 1 | 7203 | 1.370 @ 48, 1.140 @ 5258, 0.455 @ 999 | 55.330 @ 4883, 40.490 @ 3379, 38.375 @ 6647 |
| hall-roof-cuts / 2 | 7202 | 2.735 @ 3493, 1.215 @ 5393, 0.445 @ 625 | 22.805 @ 955, 16.035 @ 4560, 15.635 @ 6817 |
| hall-roof-cuts / 3 | 7203 | 0.365 @ 999, 0.335 @ 625, 0.310 @ 1 | 37.105 @ 5047, 33.360 @ 3153, 32.430 @ 3885 |
| hall-roof / 1 | 460 | 0.700 @ 205, 0.390 @ 215, 0.390 @ 30 | 8.490 @ 395, 7.925 @ 390, 7.590 @ 384 |
| hall-roof / 2 | 462 | 0.740 @ 50, 0.500 @ 30, 0.340 @ 215 | 9.540 @ 215, 9.225 @ 390, 8.635 @ 383 |
| hall-roof / 3 | 460 | 0.485 @ 30, 0.340 @ 215, 0.210 @ 77 | 6.625 @ 390, 6.250 @ 215, 5.875 @ 395 |

## L · Wohin ging das Material

Konten in Zellen. Die Altzeile und der Vergleichsschritt verwenden denselben Schritt. Die letzte Zeile pro Lauf zeigt den späteren tatsächlich erfassten Replaystand.

| Szene | Stand | Schritt | Anfang | Fest | Lose¹ | Körper | Partikel/Pakete | Direkt entfernt | Nicht erzeugt | Verloren |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| F1 | c7a08a1c | 600 | 2946022 | 2944742 | 0 | 596 | 72 | 612 | 0 | 0 |
| F1 | Vergleich 1 | 600 | 2946022 | 2945257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Ruhe 1 | 633 | 2946022 | 2945257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Vergleich 2 | 600 | 2946022 | 2945257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Ruhe 2 | 632 | 2946022 | 2945257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Vergleich 3 | 600 | 2946022 | 2945257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Ruhe 3 | 632 | 2946022 | 2945257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F2 | c7a08a1c | 900 | 2946022 | 2944816 | 0 | 147 | 169 | 890 | 0 | 0 |
| F2 | Vergleich 1 | 900 | 2946022 | 2944753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Ruhe 1 | 934 | 2946022 | 2944753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Vergleich 2 | 900 | 2946022 | 2944753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Ruhe 2 | 934 | 2946022 | 2944753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Vergleich 3 | 900 | 2946022 | 2944753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Ruhe 3 | 933 | 2946022 | 2944753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F3 | c7a08a1c | 900 | 2946022 | 2945183 | 0 | 0 | 63 | 776 | 0 | 0 |
| F3 | Vergleich 1 | 900 | 2946022 | 2945156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Ruhe 1 | 933 | 2946022 | 2945156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Vergleich 2 | 900 | 2946022 | 2945156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Ruhe 2 | 933 | 2946022 | 2945156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Vergleich 3 | 900 | 2946022 | 2945156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Ruhe 3 | 933 | 2946022 | 2945156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F4 | c7a08a1c | 901 | 2946022 | 2874022 | 0 | 30651 | 39576 | 1730 | 0 | 43 |
| F4 | Vergleich 1 | 901 | 2946022 | 2849719 | 17287 | 44375 | 31545 | 1730 | 0 | 1366 |
| F4 | Ende 1 | 7207 | 2946022 | 2862236 | 32682 | 28229 | 19209 | 1730 | 0 | 1936 |
| F4 | Vergleich 2 | 901 | 2946022 | 2849719 | 17287 | 44375 | 31545 | 1730 | 0 | 1366 |
| F4 | Ende 2 | 7203 | 2946022 | 2862236 | 32681 | 28229 | 19210 | 1730 | 0 | 1936 |
| F4 | Vergleich 3 | 901 | 2946022 | 2849719 | 17287 | 44375 | 31545 | 1730 | 0 | 1366 |
| F4 | Ende 3 | 7207 | 2946022 | 2862236 | 32682 | 28229 | 19209 | 1730 | 0 | 1936 |
| F5 | c7a08a1c | 900 | 2946022 | 2935590 | 0 | 4992 | 199 | 5241 | 0 | 0 |
| F5 | Vergleich 1 | 900 | 2946022 | 2937984 | 2797 | 0 | 0 | 5241 | 0 | 0 |
| F5 | Ruhe 1 | 933 | 2946022 | 2937984 | 2797 | 0 | 0 | 5241 | 0 | 0 |
| F5 | Vergleich 2 | 900 | 2946022 | 2937984 | 2797 | 0 | 0 | 5241 | 0 | 0 |
| F5 | Ruhe 2 | 933 | 2946022 | 2937984 | 2797 | 0 | 0 | 5241 | 0 | 0 |
| F5 | Vergleich 3 | 900 | 2946022 | 2937984 | 2797 | 0 | 0 | 5241 | 0 | 0 |
| F5 | Ruhe 3 | 934 | 2946022 | 2937984 | 2797 | 0 | 0 | 5241 | 0 | 0 |
| F6 | c7a08a1c | 900 | 2946022 | 2943622 | 0 | 966 | 215 | 1219 | 0 | 0 |
| F6 | Vergleich 1 | 900 | 2946022 | 2944145 | 658 | 0 | 0 | 1219 | 0 | 0 |
| F6 | Ruhe 1 | 932 | 2946022 | 2944145 | 658 | 0 | 0 | 1219 | 0 | 0 |
| F6 | Vergleich 2 | 900 | 2946022 | 2944145 | 658 | 0 | 0 | 1219 | 0 | 0 |
| F6 | Ruhe 2 | 932 | 2946022 | 2944145 | 658 | 0 | 0 | 1219 | 0 | 0 |
| F6 | Vergleich 3 | 900 | 2946022 | 2944145 | 658 | 0 | 0 | 1219 | 0 | 0 |
| F6 | Ruhe 3 | 933 | 2946022 | 2944145 | 658 | 0 | 0 | 1219 | 0 | 0 |
| hall-spheres | c7a08a1c | 1800 | 147584 | 76363 | 0 | 6760 | 39669 | 23855 | 0 | 937 |
| hall-spheres | Vergleich 1 | 1800 | 147584 | 50734 | 25057 | 29609 | 22877 | 18938 | 0 | 369 |
| hall-spheres | Ende 1 | 7202 | 147584 | 67707 | 59521 | 42 | 1007 | 18938 | 0 | 369 |
| hall-spheres | Vergleich 2 | 1800 | 147584 | 50734 | 25057 | 29609 | 22877 | 18938 | 0 | 369 |
| hall-spheres | Ende 2 | 7206 | 147584 | 67707 | 59521 | 42 | 1007 | 18938 | 0 | 369 |
| hall-spheres | Vergleich 3 | 1800 | 147584 | 50734 | 25057 | 29609 | 22877 | 18938 | 0 | 369 |
| hall-spheres | Ende 3 | 7206 | 147584 | 67707 | 59521 | 42 | 1007 | 18938 | 0 | 369 |
| sphere-burst | c7a08a1c | 600 | 147584 | 121592 | 0 | 959 | 866 | 24151 | 0 | 16 |
| sphere-burst | Vergleich 1 | 600 | 147584 | 121054 | 2379 | 0 | 0 | 24151 | 0 | 0 |
| sphere-burst | Ruhe 1 | 633 | 147584 | 121054 | 2379 | 0 | 0 | 24151 | 0 | 0 |
| sphere-burst | Vergleich 2 | 600 | 147584 | 121054 | 2379 | 0 | 0 | 24151 | 0 | 0 |
| sphere-burst | Ruhe 2 | 632 | 147584 | 121054 | 2379 | 0 | 0 | 24151 | 0 | 0 |
| sphere-burst | Vergleich 3 | 600 | 147584 | 121054 | 2379 | 0 | 0 | 24151 | 0 | 0 |
| sphere-burst | Ruhe 3 | 632 | 147584 | 121054 | 2379 | 0 | 0 | 24151 | 0 | 0 |
| hall-roof-cuts | c7a08a1c | 600 | 147584 | 45777 | 0 | 72190 | 8561 | 21056 | 0 | 0 |
| hall-roof-cuts | Vergleich 1 | 600 | 147584 | 46092 | 3921 | 71877 | 4958 | 20736 | 0 | 0 |
| hall-roof-cuts | Ende 1 | 7203 | 147584 | 59491 | 11121 | 48628 | 7608 | 20736 | 0 | 0 |
| hall-roof-cuts | Vergleich 2 | 600 | 147584 | 46092 | 3921 | 71877 | 4958 | 20736 | 0 | 0 |
| hall-roof-cuts | Ende 2 | 7202 | 147584 | 59491 | 11121 | 48628 | 7608 | 20736 | 0 | 0 |
| hall-roof-cuts | Vergleich 3 | 600 | 147584 | 46092 | 3921 | 71877 | 4958 | 20736 | 0 | 0 |
| hall-roof-cuts | Ende 3 | 7203 | 147584 | 59491 | 11121 | 48628 | 7608 | 20736 | 0 | 0 |
| hall-roof | c7a08a1c | 240 | 147584 | 46056 | 0 | 100351 | 25 | 1152 | 0 | 0 |
| hall-roof | Vergleich 1 | 240 | 147584 | 46056 | 25 | 100351 | 0 | 1152 | 0 | 0 |
| hall-roof | Ruhe 1 | 460 | 147584 | 144734 | 1698 | 0 | 0 | 1152 | 0 | 0 |
| hall-roof | Vergleich 2 | 240 | 147584 | 46056 | 25 | 100351 | 0 | 1152 | 0 | 0 |
| hall-roof | Ruhe 2 | 462 | 147584 | 144734 | 1698 | 0 | 0 | 1152 | 0 | 0 |
| hall-roof | Vergleich 3 | 240 | 147584 | 46056 | 25 | 100351 | 0 | 1152 | 0 | 0 |
| hall-roof | Ruhe 3 | 460 | 147584 | 144734 | 1698 | 0 | 0 | 1152 | 0 | 0 |

¹ Der Ausgangsstand führte kein eigenes Konto für lose Zellen. Die Altwerte stehen im versiegelten [Ausgangsbestand](../bestand/ausgangsbilanz.json).
