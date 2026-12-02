# Auswertung der sichtbaren Chrome-Läufe

120/120 Pflichtläufe mit Rohdaten. Ein zusätzlicher Hallendachlauf dient dem Bewegungsvergleich.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | scalar-0t | [1](F1/scalar-0t-1.json), [2](F1/scalar-0t-2.json), [3](F1/scalar-0t-3.json) | 1800 | 18.075 | 1.794 | 2 | – | PASS / 6000 | PASS / 0 | 28.247 | PASS |
| F1 | simd-0t | [1](F1/simd-0t-1.json), [2](F1/simd-0t-2.json), [3](F1/simd-0t-3.json) | 1800 | 15.345 | 1.739 | 0 | – | PASS / 6000 | PASS / 0 | 24.016 | PASS |
| F1 | scalar-6t | [1](F1/scalar-6t-1.json), [2](F1/scalar-6t-2.json), [3](F1/scalar-6t-3.json) | 1800 | 23.520 | 2.014 | 3 | – | PASS / 6000 | PASS / 0 | 26.397 | PASS |
| F1 | simd-6t | [1](F1/simd-6t-1.json), [2](F1/simd-6t-2.json), [3](F1/simd-6t-3.json) | 1800 | 19.255 | 1.825 | 3 | – | PASS / 6000 | PASS / 0 | 23.901 | PASS |
| F2 | scalar-0t | [1](F2/scalar-0t-1.json), [2](F2/scalar-0t-2.json), [3](F2/scalar-0t-3.json) | 2700 | 16.265 | 3.281 | 0 | – | PASS / 6000 | PASS / 0 | 22.324 | PASS |
| F2 | simd-0t | [1](F2/simd-0t-1.json), [2](F2/simd-0t-2.json), [3](F2/simd-0t-3.json) | 2700 | 14.100 | 2.456 | 0 | – | PASS / 6000 | PASS / 0 | 31.002 | PASS |
| F2 | scalar-6t | [1](F2/scalar-6t-1.json), [2](F2/scalar-6t-2.json), [3](F2/scalar-6t-3.json) | 2700 | 20.695 | 3.218 | 2 | – | PASS / 6000 | PASS / 0 | 31.002 | PASS |
| F2 | simd-6t | [1](F2/simd-6t-1.json), [2](F2/simd-6t-2.json), [3](F2/simd-6t-3.json) | 2700 | 17.180 | 2.786 | 1 | – | PASS / 6000 | PASS / 0 | 29.184 | PASS |
| F3 | scalar-0t | [1](F3/scalar-0t-1.json), [2](F3/scalar-0t-2.json), [3](F3/scalar-0t-3.json) | 2700 | 17.255 | 0.966 | 1 | – | PASS / 6000 | PASS / 0 | 33.355 | PASS |
| F3 | simd-0t | [1](F3/simd-0t-1.json), [2](F3/simd-0t-2.json), [3](F3/simd-0t-3.json) | 2700 | 17.835 | 0.952 | 2 | – | PASS / 6000 | PASS / 0 | 38.892 | PASS |
| F3 | scalar-6t | [1](F3/scalar-6t-1.json), [2](F3/scalar-6t-2.json), [3](F3/scalar-6t-3.json) | 2700 | 24.385 | 1.254 | 3 | – | PASS / 6000 | PASS / 0 | 31.983 | PASS |
| F3 | simd-6t | [1](F3/simd-6t-1.json), [2](F3/simd-6t-2.json), [3](F3/simd-6t-3.json) | 2700 | 14.675 | 0.954 | 0 | – | PASS / 6000 | PASS / 0 | 28.903 | PASS |
| F4 | scalar-0t | [1](F4/scalar-0t-1.json), [2](F4/scalar-0t-2.json), [3](F4/scalar-0t-3.json) | 4503 | 18.600 | 7.093 | 1 | – | PASS / 6000 | PASS / 216 | 31.219 | PASS |
| F4 | simd-0t | [1](F4/simd-0t-1.json), [2](F4/simd-0t-2.json), [3](F4/simd-0t-3.json) | 3603 | 18.205 | 8.052 | 3 | – | PASS / 6000 | PASS / 2448 | 28.553 | PASS |
| F4 | scalar-6t | [1](F4/scalar-6t-1.json), [2](F4/scalar-6t-2.json), [3](F4/scalar-6t-3.json) | 4503 | 22.360 | 3.974 | 5 | – | PASS / 6000 | PASS / 216 | 26.867 | PASS |
| F4 | simd-6t | [1](F4/simd-6t-1.json), [2](F4/simd-6t-2.json), [3](F4/simd-6t-3.json) | 3603 | 18.415 | 3.020 | 2 | PASS, PASS, PASS | PASS / 6000 | PASS / 2448 | 23.810 | PASS |
| F5 | scalar-0t | [1](F5/scalar-0t-1.json), [2](F5/scalar-0t-2.json), [3](F5/scalar-0t-3.json) | 2700 | 17.135 | 6.134 | 2 | – | PASS / 6000 | PASS / 87 | 37.714 | PASS |
| F5 | simd-0t | [1](F5/simd-0t-1.json), [2](F5/simd-0t-2.json), [3](F5/simd-0t-3.json) | 2700 | 16.355 | 5.638 | 0 | – | PASS / 6000 | PASS / 0 | 31.977 | PASS |
| F5 | scalar-6t | [1](F5/scalar-6t-1.json), [2](F5/scalar-6t-2.json), [3](F5/scalar-6t-3.json) | 2700 | 19.825 | 4.759 | 3 | – | PASS / 6000 | PASS / 87 | 31.648 | PASS |
| F5 | simd-6t | [1](F5/simd-6t-1.json), [2](F5/simd-6t-2.json), [3](F5/simd-6t-3.json) | 2700 | 18.630 | 4.070 | 1 | – | PASS / 6000 | PASS / 0 | 33.431 | PASS |
| F6 | scalar-0t | [1](F6/scalar-0t-1.json), [2](F6/scalar-0t-2.json), [3](F6/scalar-0t-3.json) | 2700 | 14.495 | 2.728 | 0 | – | PASS / 6000 | PASS / 0 | 33.431 | PASS |
| F6 | simd-0t | [1](F6/simd-0t-1.json), [2](F6/simd-0t-2.json), [3](F6/simd-0t-3.json) | 2700 | 17.855 | 2.439 | 1 | – | PASS / 6000 | PASS / 0 | 25.462 | PASS |
| F6 | scalar-6t | [1](F6/scalar-6t-1.json), [2](F6/scalar-6t-2.json), [3](F6/scalar-6t-3.json) | 2700 | 19.335 | 2.555 | 3 | – | PASS / 6000 | PASS / 0 | 27.565 | PASS |
| F6 | simd-6t | [1](F6/simd-6t-1.json), [2](F6/simd-6t-2.json), [3](F6/simd-6t-3.json) | 2700 | 17.065 | 2.212 | 1 | – | PASS / 6000 | PASS / 0 | 29.573 | PASS |
| hall-spheres | scalar-0t | [1](hall-spheres/scalar-0t-1.json), [2](hall-spheres/scalar-0t-2.json), [3](hall-spheres/scalar-0t-3.json) | 5400 | 23.400 | 14.689 | 82 | – | PASS / 6000 | PASS / 114 | 34.412 | PASS |
| hall-spheres | simd-0t | [1](hall-spheres/simd-0t-1.json), [2](hall-spheres/simd-0t-2.json), [3](hall-spheres/simd-0t-3.json) | 5400 | 51.000 | 16.642 | 104 | – | PASS / 6000 | PASS / 384 | 25.556 | PASS |
| hall-spheres | scalar-6t | [1](hall-spheres/scalar-6t-1.json), [2](hall-spheres/scalar-6t-2.json), [3](hall-spheres/scalar-6t-3.json) | 5400 | 21.270 | 9.334 | 3 | – | PASS / 6000 | PASS / 114 | 24.780 | PASS |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json), [2](hall-spheres/simd-6t-2.json), [3](hall-spheres/simd-6t-3.json) | 5400 | 17.315 | 8.400 | 1 | FAIL, PASS, PASS | PASS / 6000 | PASS / 384 | 26.664 | PASS |
| hall-roof-cuts | scalar-0t | [1](hall-roof-cuts/scalar-0t-1.json), [2](hall-roof-cuts/scalar-0t-2.json), [3](hall-roof-cuts/scalar-0t-3.json) | 1800 | 9.725 | 4.114 | 0 | – | PASS / 6000 | PASS / 0 | 35.286 | PASS |
| hall-roof-cuts | simd-0t | [1](hall-roof-cuts/simd-0t-1.json), [2](hall-roof-cuts/simd-0t-2.json), [3](hall-roof-cuts/simd-0t-3.json) | 1800 | 23.630 | 4.242 | 1 | – | PASS / 6000 | PASS / 0 | 29.885 | PASS |
| hall-roof-cuts | scalar-6t | [1](hall-roof-cuts/scalar-6t-1.json), [2](hall-roof-cuts/scalar-6t-2.json), [3](hall-roof-cuts/scalar-6t-3.json) | 1800 | 10.085 | 4.196 | 0 | – | PASS / 6000 | PASS / 0 | 25.423 | PASS |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json), [2](hall-roof-cuts/simd-6t-2.json), [3](hall-roof-cuts/simd-6t-3.json) | 1800 | 8.840 | 4.026 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 0 | 41.417 | PASS |
| sphere-burst | scalar-0t | [1](sphere-burst/scalar-0t-1.json), [2](sphere-burst/scalar-0t-2.json), [3](sphere-burst/scalar-0t-3.json) | 1800 | 18.830 | 8.668 | 8 | – | PASS / 6000 | PASS / 0 | 32.305 | PASS |
| sphere-burst | simd-0t | [1](sphere-burst/simd-0t-1.json), [2](sphere-burst/simd-0t-2.json), [3](sphere-burst/simd-0t-3.json) | 1800 | 18.030 | 7.235 | 1 | – | PASS / 6000 | PASS / 78 | 32.305 | PASS |
| sphere-burst | scalar-6t | [1](sphere-burst/scalar-6t-1.json), [2](sphere-burst/scalar-6t-2.json), [3](sphere-burst/scalar-6t-3.json) | 1800 | 16.300 | 4.685 | 0 | – | PASS / 6000 | PASS / 0 | 20.533 | PASS |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json), [2](sphere-burst/simd-6t-2.json), [3](sphere-burst/simd-6t-3.json) | 1800 | 12.375 | 3.880 | 0 | – | PASS / 6000 | PASS / 78 | 20.533 | PASS |
| haufen800 | scalar-0t | [1](haufen800/scalar-0t-1.json), [2](haufen800/scalar-0t-2.json), [3](haufen800/scalar-0t-3.json) | 10800 | 68.885 | 21.463 | 771 | – | PASS / 1600 | PASS / 0 | 33.496 | PASS |
| haufen800 | simd-0t | [1](haufen800/simd-0t-1.json), [2](haufen800/simd-0t-2.json), [3](haufen800/simd-0t-3.json) | 10800 | 21.925 | 17.337 | 270 | – | PASS / 1600 | PASS / 0 | 28.354 | PASS |
| haufen800 | scalar-6t | [1](haufen800/scalar-6t-1.json), [2](haufen800/scalar-6t-2.json), [3](haufen800/scalar-6t-3.json) | 10800 | 16.565 | 6.798 | 0 | – | PASS / 1600 | PASS / 0 | 31.033 | PASS |
| haufen800 | simd-6t | [1](haufen800/simd-6t-1.json), [2](haufen800/simd-6t-2.json), [3](haufen800/simd-6t-3.json) | 10800 | 10.670 | 4.864 | 0 | – | PASS / 1600 | PASS / 0 | 23.562 | PASS |
| hall-roof | scalar-0t | [1](hall-roof/scalar-0t-1.json), [2](hall-roof/scalar-0t-2.json), [3](hall-roof/scalar-0t-3.json) | 720 | 14.830 | 1.777 | 0 | – | PASS / 6000 | PASS / 0 | 22.362 | PASS |
| hall-roof | simd-0t | [1](hall-roof/simd-0t-1.json), [2](hall-roof/simd-0t-2.json), [3](hall-roof/simd-0t-3.json) | 720 | 10.370 | 1.790 | 0 | – | PASS / 6000 | PASS / 0 | 22.819 | PASS |
| hall-roof | scalar-6t | [1](hall-roof/scalar-6t-1.json), [2](hall-roof/scalar-6t-2.json), [3](hall-roof/scalar-6t-3.json) | 720 | 14.635 | 2.425 | 0 | – | PASS / 6000 | PASS / 0 | 23.580 | PASS |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json), [2](hall-roof/simd-6t-2.json), [3](hall-roof/simd-6t-3.json) | 720 | 13.530 | 2.120 | 0 | – | PASS / 6000 | PASS / 0 | 22.491 | PASS |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| F1 scalar-0t-1 | 1 | 18.075 | [JSON](F1/scalar-0t-1.json) | [Gzip](F1/scalar-0t-1.steps.json.gz) |
| F1 scalar-0t-3 | 1 | 17.465 | [JSON](F1/scalar-0t-3.json) | [Gzip](F1/scalar-0t-3.steps.json.gz) |
| F1 scalar-6t-1 | 1 | 23.520 | [JSON](F1/scalar-6t-1.json) | [Gzip](F1/scalar-6t-1.steps.json.gz) |
| F1 scalar-6t-2 | 1 | 17.805 | [JSON](F1/scalar-6t-2.json) | [Gzip](F1/scalar-6t-2.steps.json.gz) |
| F1 scalar-6t-3 | 1 | 19.060 | [JSON](F1/scalar-6t-3.json) | [Gzip](F1/scalar-6t-3.steps.json.gz) |
| F1 simd-6t-1 | 1 | 17.980 | [JSON](F1/simd-6t-1.json) | [Gzip](F1/simd-6t-1.steps.json.gz) |
| F1 simd-6t-2 | 1 | 17.100 | [JSON](F1/simd-6t-2.json) | [Gzip](F1/simd-6t-2.steps.json.gz) |
| F1 simd-6t-3 | 1 | 19.255 | [JSON](F1/simd-6t-3.json) | [Gzip](F1/simd-6t-3.steps.json.gz) |
| F2 scalar-6t-1 | 1 | 20.695 | [JSON](F2/scalar-6t-1.json) | [Gzip](F2/scalar-6t-1.steps.json.gz) |
| F2 scalar-6t-2 | 1 | 18.080 | [JSON](F2/scalar-6t-2.json) | [Gzip](F2/scalar-6t-2.steps.json.gz) |
| F2 simd-6t-2 | 1 | 17.180 | [JSON](F2/simd-6t-2.json) | [Gzip](F2/simd-6t-2.steps.json.gz) |
| F3 scalar-0t-2 | 1 | 17.255 | [JSON](F3/scalar-0t-2.json) | [Gzip](F3/scalar-0t-2.steps.json.gz) |
| F3 simd-0t-1 | 1 | 17.115 | [JSON](F3/simd-0t-1.json) | [Gzip](F3/simd-0t-1.steps.json.gz) |
| F3 simd-0t-2 | 1 | 17.835 | [JSON](F3/simd-0t-2.json) | [Gzip](F3/simd-0t-2.steps.json.gz) |
| F3 scalar-6t-1 | 1 | 24.385 | [JSON](F3/scalar-6t-1.json) | [Gzip](F3/scalar-6t-1.steps.json.gz) |
| F3 scalar-6t-2 | 1 | 20.130 | [JSON](F3/scalar-6t-2.json) | [Gzip](F3/scalar-6t-2.steps.json.gz) |
| F3 scalar-6t-3 | 1 | 23.750 | [JSON](F3/scalar-6t-3.json) | [Gzip](F3/scalar-6t-3.steps.json.gz) |
| F4 scalar-0t-2 | 1 | 18.600 | [JSON](F4/scalar-0t-2.json) | [Gzip](F4/scalar-0t-2.steps.json.gz) |
| F4 simd-0t-1 | 1 | 18.205 | [JSON](F4/simd-0t-1.json) | [Gzip](F4/simd-0t-1.steps.json.gz) |
| F4 simd-0t-2 | 1 | 17.955 | [JSON](F4/simd-0t-2.json) | [Gzip](F4/simd-0t-2.steps.json.gz) |
| F4 simd-0t-3 | 1 | 17.190 | [JSON](F4/simd-0t-3.json) | [Gzip](F4/simd-0t-3.steps.json.gz) |
| F4 scalar-6t-1 | 1 | 21.620 | [JSON](F4/scalar-6t-1.json) | [Gzip](F4/scalar-6t-1.steps.json.gz) |
| F4 scalar-6t-2 | 2 | 22.360 | [JSON](F4/scalar-6t-2.json) | [Gzip](F4/scalar-6t-2.steps.json.gz) |
| F4 scalar-6t-3 | 2 | 19.940 | [JSON](F4/scalar-6t-3.json) | [Gzip](F4/scalar-6t-3.steps.json.gz) |
| F4 simd-6t-1 | 1 | 17.590 | [JSON](F4/simd-6t-1.json) | [Gzip](F4/simd-6t-1.steps.json.gz) |
| F4 simd-6t-2 | 1 | 18.415 | [JSON](F4/simd-6t-2.json) | [Gzip](F4/simd-6t-2.steps.json.gz) |
| F5 scalar-0t-1 | 1 | 17.115 | [JSON](F5/scalar-0t-1.json) | [Gzip](F5/scalar-0t-1.steps.json.gz) |
| F5 scalar-0t-2 | 1 | 17.135 | [JSON](F5/scalar-0t-2.json) | [Gzip](F5/scalar-0t-2.steps.json.gz) |
| F5 scalar-6t-1 | 1 | 19.255 | [JSON](F5/scalar-6t-1.json) | [Gzip](F5/scalar-6t-1.steps.json.gz) |
| F5 scalar-6t-2 | 1 | 19.825 | [JSON](F5/scalar-6t-2.json) | [Gzip](F5/scalar-6t-2.steps.json.gz) |
| F5 scalar-6t-3 | 1 | 18.075 | [JSON](F5/scalar-6t-3.json) | [Gzip](F5/scalar-6t-3.steps.json.gz) |
| F5 simd-6t-2 | 1 | 18.630 | [JSON](F5/simd-6t-2.json) | [Gzip](F5/simd-6t-2.steps.json.gz) |
| F6 simd-0t-1 | 1 | 17.855 | [JSON](F6/simd-0t-1.json) | [Gzip](F6/simd-0t-1.steps.json.gz) |
| F6 scalar-6t-1 | 1 | 19.335 | [JSON](F6/scalar-6t-1.json) | [Gzip](F6/scalar-6t-1.steps.json.gz) |
| F6 scalar-6t-2 | 1 | 17.405 | [JSON](F6/scalar-6t-2.json) | [Gzip](F6/scalar-6t-2.steps.json.gz) |
| F6 scalar-6t-3 | 1 | 16.730 | [JSON](F6/scalar-6t-3.json) | [Gzip](F6/scalar-6t-3.steps.json.gz) |
| F6 simd-6t-3 | 1 | 17.065 | [JSON](F6/simd-6t-3.json) | [Gzip](F6/simd-6t-3.steps.json.gz) |
| hall-spheres scalar-0t-1 | 32 | 23.050 | [JSON](hall-spheres/scalar-0t-1.json) | [Gzip](hall-spheres/scalar-0t-1.steps.json.gz) |
| hall-spheres scalar-0t-2 | 31 | 21.890 | [JSON](hall-spheres/scalar-0t-2.json) | [Gzip](hall-spheres/scalar-0t-2.steps.json.gz) |
| hall-spheres scalar-0t-3 | 19 | 23.400 | [JSON](hall-spheres/scalar-0t-3.json) | [Gzip](hall-spheres/scalar-0t-3.steps.json.gz) |
| hall-spheres simd-0t-1 | 48 | 23.510 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |
| hall-spheres simd-0t-2 | 33 | 51.000 | [JSON](hall-spheres/simd-0t-2.json) | [Gzip](hall-spheres/simd-0t-2.steps.json.gz) |
| hall-spheres simd-0t-3 | 23 | 24.300 | [JSON](hall-spheres/simd-0t-3.json) | [Gzip](hall-spheres/simd-0t-3.steps.json.gz) |
| hall-spheres scalar-6t-1 | 1 | 21.270 | [JSON](hall-spheres/scalar-6t-1.json) | [Gzip](hall-spheres/scalar-6t-1.steps.json.gz) |
| hall-spheres scalar-6t-2 | 1 | 19.305 | [JSON](hall-spheres/scalar-6t-2.json) | [Gzip](hall-spheres/scalar-6t-2.steps.json.gz) |
| hall-spheres scalar-6t-3 | 1 | 19.180 | [JSON](hall-spheres/scalar-6t-3.json) | [Gzip](hall-spheres/scalar-6t-3.steps.json.gz) |
| hall-spheres simd-6t-2 | 1 | 17.315 | [JSON](hall-spheres/simd-6t-2.json) | [Gzip](hall-spheres/simd-6t-2.steps.json.gz) |
| hall-roof-cuts simd-0t-2 | 1 | 23.630 | [JSON](hall-roof-cuts/simd-0t-2.json) | [Gzip](hall-roof-cuts/simd-0t-2.steps.json.gz) |
| sphere-burst scalar-0t-1 | 6 | 17.580 | [JSON](sphere-burst/scalar-0t-1.json) | [Gzip](sphere-burst/scalar-0t-1.steps.json.gz) |
| sphere-burst scalar-0t-3 | 2 | 18.830 | [JSON](sphere-burst/scalar-0t-3.json) | [Gzip](sphere-burst/scalar-0t-3.steps.json.gz) |
| sphere-burst simd-0t-1 | 1 | 18.030 | [JSON](sphere-burst/simd-0t-1.json) | [Gzip](sphere-burst/simd-0t-1.steps.json.gz) |
| haufen800 scalar-0t-1 | 288 | 22.935 | [JSON](haufen800/scalar-0t-1.json) | [Gzip](haufen800/scalar-0t-1.steps.json.gz) |
| haufen800 scalar-0t-2 | 159 | 68.885 | [JSON](haufen800/scalar-0t-2.json) | [Gzip](haufen800/scalar-0t-2.steps.json.gz) |
| haufen800 scalar-0t-3 | 324 | 34.220 | [JSON](haufen800/scalar-0t-3.json) | [Gzip](haufen800/scalar-0t-3.steps.json.gz) |
| haufen800 simd-0t-1 | 113 | 21.065 | [JSON](haufen800/simd-0t-1.json) | [Gzip](haufen800/simd-0t-1.steps.json.gz) |
| haufen800 simd-0t-2 | 136 | 21.925 | [JSON](haufen800/simd-0t-2.json) | [Gzip](haufen800/simd-0t-2.steps.json.gz) |
| haufen800 simd-0t-3 | 21 | 19.490 | [JSON](haufen800/simd-0t-3.json) | [Gzip](haufen800/simd-0t-3.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 1273 | 68.885 | 67.820 |
| damageMs | 7 | 23.630 | 23.030 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 49 → 107 | 58 | 900 → 900 | 14.7266 % → 15.1871 % | 1111 → 1201 | 14.7266 % → 20.2702 % | 0.9872 % → 1.2620 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 2](F4/simd-6t-2.json) | 49 → 107 | 58 | 900 → 900 | 14.7266 % → 15.1871 % | 1111 → 1201 | 14.7266 % → 20.2702 % | 0.9872 % → 1.2620 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 3](F4/simd-6t-3.json) | 49 → 107 | 58 | 900 → 900 | 14.7266 % → 15.1871 % | 1111 → 1201 | 14.7266 % → 20.2702 % | 0.9872 % → 1.2620 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 3 | 1 | 1800 → 1800 | 50.3209 % → 66.6077 % | 1800 → 1800 | 50.3209 % → 66.6077 % | 23.2952 % → 16.0261 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 2](hall-spheres/simd-6t-2.json) | 2 → 3 | 1 | 1800 → 1800 | 50.3209 % → 66.6077 % | 1800 → 1800 | 50.3209 % → 66.6077 % | 23.2952 % → 16.0261 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 3](hall-spheres/simd-6t-3.json) | 2 → 3 | 1 | 1800 → 1800 | 50.3209 % → 66.6077 % | 1800 → 1800 | 50.3209 % → 66.6077 % | 23.2952 % → 16.0261 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 2](hall-roof/simd-6t-2.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 3](hall-roof/simd-6t-3.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 97 | 107 | – | 0 |
| [F4 simd-6t-2](F4/simd-6t-2.json) | 30 | 30 | 97 | 107 | – | 0 |
| [F4 simd-6t-3](F4/simd-6t-3.json) | 30 | 30 | 97 | 107 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 3 | 3 | – | 32 |
| [hall-spheres simd-6t-2](hall-spheres/simd-6t-2.json) | 1 | 1 | 3 | 3 | – | 32 |
| [hall-spheres simd-6t-3](hall-spheres/simd-6t-3.json) | 1 | 1 | 3 | 3 | – | 32 |
| [hall-roof-cuts simd-6t-1](hall-roof-cuts/simd-6t-1.json) | 1 | 1 | – | – | – | 0 |
| [hall-roof-cuts simd-6t-2](hall-roof-cuts/simd-6t-2.json) | 1 | 1 | – | – | – | 0 |
| [hall-roof-cuts simd-6t-3](hall-roof-cuts/simd-6t-3.json) | 1 | 1 | – | – | – | 0 |
| [sphere-burst scalar-0t-1](sphere-burst/scalar-0t-1.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst scalar-0t-2](sphere-burst/scalar-0t-2.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst scalar-0t-3](sphere-burst/scalar-0t-3.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst simd-0t-1](sphere-burst/simd-0t-1.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst simd-0t-2](sphere-burst/simd-0t-2.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst simd-0t-3](sphere-burst/simd-0t-3.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst scalar-6t-1](sphere-burst/scalar-6t-1.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst scalar-6t-2](sphere-burst/scalar-6t-2.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst scalar-6t-3](sphere-burst/scalar-6t-3.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst simd-6t-1](sphere-burst/simd-6t-1.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst simd-6t-2](sphere-burst/simd-6t-2.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [sphere-burst simd-6t-3](sphere-burst/simd-6t-3.json) | 1 | 2 | 105 | 106 | 41 | 38 |
| [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) | 1 | 1 | 82 | 82 | – | 0 |
| [hall-roof simd-6t-2](hall-roof/simd-6t-2.json) | 1 | 1 | 82 | 82 | – | 0 |
| [hall-roof simd-6t-3](hall-roof/simd-6t-3.json) | 1 | 1 | 82 | 82 | – | 0 |
