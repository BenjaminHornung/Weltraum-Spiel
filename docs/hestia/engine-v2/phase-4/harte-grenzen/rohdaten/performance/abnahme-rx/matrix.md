# Auswertung der sichtbaren Chrome-Läufe

120/120 Pflichtläufe mit Rohdaten. Ein zusätzlicher Hallendachlauf dient dem Bewegungsvergleich.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | scalar-0t | [1](F1/scalar-0t-1.json), [2](F1/scalar-0t-2.json), [3](F1/scalar-0t-3.json) | 1800 | 18.475 | 1.784 | 1 | – | PASS / 6000 | PASS / 0 | 22.215 | PASS |
| F1 | simd-0t | [1](F1/simd-0t-1.json), [2](F1/simd-0t-2.json), [3](F1/simd-0t-3.json) | 1800 | 16.425 | 1.786 | 0 | – | PASS / 6000 | PASS / 0 | 22.215 | PASS |
| F1 | scalar-6t | [1](F1/scalar-6t-1.json), [2](F1/scalar-6t-2.json), [3](F1/scalar-6t-3.json) | 1800 | 23.940 | 2.095 | 3 | – | PASS / 6000 | PASS / 0 | 28.956 | PASS |
| F1 | simd-6t | [1](F1/simd-6t-1.json), [2](F1/simd-6t-2.json), [3](F1/simd-6t-3.json) | 1800 | 18.310 | 1.888 | 2 | – | PASS / 6000 | PASS / 0 | 24.054 | PASS |
| F2 | scalar-0t | [1](F2/scalar-0t-1.json), [2](F2/scalar-0t-2.json), [3](F2/scalar-0t-3.json) | 2700 | 17.630 | 3.307 | 1 | – | PASS / 6000 | PASS / 0 | 28.102 | PASS |
| F2 | simd-0t | [1](F2/simd-0t-1.json), [2](F2/simd-0t-2.json), [3](F2/simd-0t-3.json) | 2700 | 16.775 | 2.554 | 1 | – | PASS / 6000 | PASS / 0 | 29.858 | PASS |
| F2 | scalar-6t | [1](F2/scalar-6t-1.json), [2](F2/scalar-6t-2.json), [3](F2/scalar-6t-3.json) | 2700 | 19.110 | 3.096 | 2 | – | PASS / 6000 | PASS / 0 | 20.195 | PASS |
| F2 | simd-6t | [1](F2/simd-6t-1.json), [2](F2/simd-6t-2.json), [3](F2/simd-6t-3.json) | 2700 | 14.955 | 2.510 | 0 | – | PASS / 6000 | PASS / 0 | 25.706 | PASS |
| F3 | scalar-0t | [1](F3/scalar-0t-1.json), [2](F3/scalar-0t-2.json), [3](F3/scalar-0t-3.json) | 2700 | 17.990 | 1.069 | 1 | – | PASS / 6000 | PASS / 0 | 28.958 | PASS |
| F3 | simd-0t | [1](F3/simd-0t-1.json), [2](F3/simd-0t-2.json), [3](F3/simd-0t-3.json) | 2700 | 16.580 | 1.330 | 0 | – | PASS / 6000 | PASS / 0 | 27.015 | PASS |
| F3 | scalar-6t | [1](F3/scalar-6t-1.json), [2](F3/scalar-6t-2.json), [3](F3/scalar-6t-3.json) | 2700 | 22.745 | 1.148 | 3 | – | PASS / 6000 | PASS / 0 | 20.725 | PASS |
| F3 | simd-6t | [1](F3/simd-6t-1.json), [2](F3/simd-6t-2.json), [3](F3/simd-6t-3.json) | 2700 | 17.120 | 1.357 | 1 | – | PASS / 6000 | PASS / 0 | 19.980 | PASS |
| F4 | scalar-0t | [1](F4/scalar-0t-1.json), [2](F4/scalar-0t-2.json), [3](F4/scalar-0t-3.json) | 3333 | 20.390 | 7.308 | 2 | – | PASS / 6000 | PASS / 216 | 28.595 | PASS |
| F4 | simd-0t | [1](F4/simd-0t-1.json), [2](F4/simd-0t-2.json), [3](F4/simd-0t-3.json) | 4143 | 16.785 | 6.966 | 1 | – | PASS / 6000 | PASS / 2448 | 31.731 | PASS |
| F4 | scalar-6t | [1](F4/scalar-6t-1.json), [2](F4/scalar-6t-2.json), [3](F4/scalar-6t-3.json) | 3333 | 24.325 | 4.363 | 3 | – | PASS / 6000 | PASS / 216 | 33.474 | PASS |
| F4 | simd-6t | [1](F4/simd-6t-1.json), [2](F4/simd-6t-2.json), [3](F4/simd-6t-3.json) | 4143 | 18.285 | 3.039 | 2 | PASS, PASS, PASS | PASS / 6000 | PASS / 2448 | 26.749 | PASS |
| F5 | scalar-0t | [1](F5/scalar-0t-1.json), [2](F5/scalar-0t-2.json), [3](F5/scalar-0t-3.json) | 2700 | 18.115 | 6.682 | 2 | – | PASS / 6000 | PASS / 87 | 28.488 | PASS |
| F5 | simd-0t | [1](F5/simd-0t-1.json), [2](F5/simd-0t-2.json), [3](F5/simd-0t-3.json) | 2700 | 16.480 | 5.748 | 0 | – | PASS / 6000 | PASS / 0 | 34.158 | PASS |
| F5 | scalar-6t | [1](F5/scalar-6t-1.json), [2](F5/scalar-6t-2.json), [3](F5/scalar-6t-3.json) | 2700 | 21.095 | 5.000 | 2 | – | PASS / 6000 | PASS / 87 | 42.601 | PASS |
| F5 | simd-6t | [1](F5/simd-6t-1.json), [2](F5/simd-6t-2.json), [3](F5/simd-6t-3.json) | 2700 | 14.720 | 4.495 | 0 | – | PASS / 6000 | PASS / 0 | 46.503 | PASS |
| F6 | scalar-0t | [1](F6/scalar-0t-1.json), [2](F6/scalar-0t-2.json), [3](F6/scalar-0t-3.json) | 2700 | 16.560 | 2.641 | 0 | – | PASS / 6000 | PASS / 0 | 47.544 | PASS |
| F6 | simd-0t | [1](F6/simd-0t-1.json), [2](F6/simd-0t-2.json), [3](F6/simd-0t-3.json) | 2700 | 14.110 | 2.377 | 0 | – | PASS / 6000 | PASS / 0 | 22.958 | PASS |
| F6 | scalar-6t | [1](F6/scalar-6t-1.json), [2](F6/scalar-6t-2.json), [3](F6/scalar-6t-3.json) | 2700 | 21.110 | 2.437 | 2 | – | PASS / 6000 | PASS / 0 | 23.185 | PASS |
| F6 | simd-6t | [1](F6/simd-6t-1.json), [2](F6/simd-6t-2.json), [3](F6/simd-6t-3.json) | 2700 | 22.115 | 2.418 | 1 | – | PASS / 6000 | PASS / 0 | 28.935 | PASS |
| hall-spheres | scalar-0t | [1](hall-spheres/scalar-0t-1.json), [2](hall-spheres/scalar-0t-2.json), [3](hall-spheres/scalar-0t-3.json) | 5400 | 36.465 | 15.784 | 80 | – | PASS / 6000 | PASS / 555 | 28.935 | PASS |
| hall-spheres | simd-0t | [1](hall-spheres/simd-0t-1.json), [2](hall-spheres/simd-0t-2.json), [3](hall-spheres/simd-0t-3.json) | 5400 | 22.635 | 13.955 | 32 | – | PASS / 6000 | PASS / 1089 | 18.401 | PASS |
| hall-spheres | scalar-6t | [1](hall-spheres/scalar-6t-1.json), [2](hall-spheres/scalar-6t-2.json), [3](hall-spheres/scalar-6t-3.json) | 5400 | 28.305 | 8.188 | 3 | – | PASS / 6000 | PASS / 555 | 34.958 | PASS |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json), [2](hall-spheres/simd-6t-2.json), [3](hall-spheres/simd-6t-3.json) | 5400 | 23.820 | 7.185 | 3 | PASS, PASS, PASS | PASS / 6000 | PASS / 1089 | 28.325 | PASS |
| hall-roof-cuts | scalar-0t | [1](hall-roof-cuts/scalar-0t-1.json), [2](hall-roof-cuts/scalar-0t-2.json), [3](hall-roof-cuts/scalar-0t-3.json) | 1800 | 9.280 | 4.409 | 0 | – | PASS / 6000 | PASS / 0 | 25.566 | PASS |
| hall-roof-cuts | simd-0t | [1](hall-roof-cuts/simd-0t-1.json), [2](hall-roof-cuts/simd-0t-2.json), [3](hall-roof-cuts/simd-0t-3.json) | 1800 | 10.830 | 4.199 | 0 | – | PASS / 6000 | PASS / 0 | 27.522 | PASS |
| hall-roof-cuts | scalar-6t | [1](hall-roof-cuts/scalar-6t-1.json), [2](hall-roof-cuts/scalar-6t-2.json), [3](hall-roof-cuts/scalar-6t-3.json) | 1800 | 9.340 | 4.196 | 0 | – | PASS / 6000 | PASS / 0 | 27.522 | PASS |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json), [2](hall-roof-cuts/simd-6t-2.json), [3](hall-roof-cuts/simd-6t-3.json) | 1800 | 9.080 | 4.056 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 0 | 23.581 | PASS |
| sphere-burst | scalar-0t | [1](sphere-burst/scalar-0t-1.json), [2](sphere-burst/scalar-0t-2.json), [3](sphere-burst/scalar-0t-3.json) | 1800 | 18.980 | 8.771 | 3 | – | PASS / 6000 | PASS / 0 | 23.721 | PASS |
| sphere-burst | simd-0t | [1](sphere-burst/simd-0t-1.json), [2](sphere-burst/simd-0t-2.json), [3](sphere-burst/simd-0t-3.json) | 1800 | 21.950 | 7.793 | 3 | – | PASS / 6000 | PASS / 78 | 23.707 | PASS |
| sphere-burst | scalar-6t | [1](sphere-burst/scalar-6t-1.json), [2](sphere-burst/scalar-6t-2.json), [3](sphere-burst/scalar-6t-3.json) | 1800 | 14.595 | 4.807 | 0 | – | PASS / 6000 | PASS / 0 | 21.603 | PASS |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json), [2](sphere-burst/simd-6t-2.json), [3](sphere-burst/simd-6t-3.json) | 1800 | 13.180 | 3.896 | 0 | – | PASS / 6000 | PASS / 78 | 22.461 | PASS |
| haufen800 | scalar-0t | [1](haufen800/scalar-0t-1.json), [2](haufen800/scalar-0t-2.json), [3](haufen800/scalar-0t-3.json) | 10800 | 26.520 | 21.791 | 872 | – | PASS / 1600 | PASS / 0 | 30.460 | PASS |
| haufen800 | simd-0t | [1](haufen800/simd-0t-1.json), [2](haufen800/simd-0t-2.json), [3](haufen800/simd-0t-3.json) | 10800 | 26.045 | 17.887 | 295 | – | PASS / 1600 | PASS / 0 | 24.895 | PASS |
| haufen800 | scalar-6t | [1](haufen800/scalar-6t-1.json), [2](haufen800/scalar-6t-2.json), [3](haufen800/scalar-6t-3.json) | 10800 | 17.670 | 6.888 | 1 | – | PASS / 1600 | PASS / 0 | 22.770 | PASS |
| haufen800 | simd-6t | [1](haufen800/simd-6t-1.json), [2](haufen800/simd-6t-2.json), [3](haufen800/simd-6t-3.json) | 10800 | 28.715 | 5.515 | 1 | – | PASS / 1600 | PASS / 0 | 22.414 | PASS |
| hall-roof | scalar-0t | [1](hall-roof/scalar-0t-1.json), [2](hall-roof/scalar-0t-2.json), [3](hall-roof/scalar-0t-3.json) | 720 | 10.470 | 1.735 | 0 | – | PASS / 6000 | PASS / 0 | 24.675 | PASS |
| hall-roof | simd-0t | [1](hall-roof/simd-0t-1.json), [2](hall-roof/simd-0t-2.json), [3](hall-roof/simd-0t-3.json) | 720 | 11.650 | 1.694 | 0 | – | PASS / 6000 | PASS / 0 | 26.788 | PASS |
| hall-roof | scalar-6t | [1](hall-roof/scalar-6t-1.json), [2](hall-roof/scalar-6t-2.json), [3](hall-roof/scalar-6t-3.json) | 720 | 12.575 | 1.756 | 0 | – | PASS / 6000 | PASS / 0 | 26.788 | PASS |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json), [2](hall-roof/simd-6t-2.json), [3](hall-roof/simd-6t-3.json) | 720 | 12.035 | 1.740 | 0 | – | PASS / 6000 | PASS / 0 | 25.016 | PASS |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| F1 scalar-0t-2 | 1 | 18.475 | [JSON](F1/scalar-0t-2.json) | [Gzip](F1/scalar-0t-2.steps.json.gz) |
| F1 scalar-6t-1 | 1 | 23.940 | [JSON](F1/scalar-6t-1.json) | [Gzip](F1/scalar-6t-1.steps.json.gz) |
| F1 scalar-6t-2 | 1 | 22.125 | [JSON](F1/scalar-6t-2.json) | [Gzip](F1/scalar-6t-2.steps.json.gz) |
| F1 scalar-6t-3 | 1 | 19.745 | [JSON](F1/scalar-6t-3.json) | [Gzip](F1/scalar-6t-3.steps.json.gz) |
| F1 simd-6t-1 | 1 | 18.310 | [JSON](F1/simd-6t-1.json) | [Gzip](F1/simd-6t-1.steps.json.gz) |
| F1 simd-6t-2 | 1 | 18.190 | [JSON](F1/simd-6t-2.json) | [Gzip](F1/simd-6t-2.steps.json.gz) |
| F2 scalar-0t-1 | 1 | 17.630 | [JSON](F2/scalar-0t-1.json) | [Gzip](F2/scalar-0t-1.steps.json.gz) |
| F2 simd-0t-2 | 1 | 16.775 | [JSON](F2/simd-0t-2.json) | [Gzip](F2/simd-0t-2.steps.json.gz) |
| F2 scalar-6t-1 | 1 | 19.110 | [JSON](F2/scalar-6t-1.json) | [Gzip](F2/scalar-6t-1.steps.json.gz) |
| F2 scalar-6t-2 | 1 | 17.345 | [JSON](F2/scalar-6t-2.json) | [Gzip](F2/scalar-6t-2.steps.json.gz) |
| F3 scalar-0t-1 | 1 | 17.990 | [JSON](F3/scalar-0t-1.json) | [Gzip](F3/scalar-0t-1.steps.json.gz) |
| F3 scalar-6t-1 | 1 | 22.300 | [JSON](F3/scalar-6t-1.json) | [Gzip](F3/scalar-6t-1.steps.json.gz) |
| F3 scalar-6t-2 | 1 | 22.745 | [JSON](F3/scalar-6t-2.json) | [Gzip](F3/scalar-6t-2.steps.json.gz) |
| F3 scalar-6t-3 | 1 | 21.630 | [JSON](F3/scalar-6t-3.json) | [Gzip](F3/scalar-6t-3.steps.json.gz) |
| F3 simd-6t-2 | 1 | 17.120 | [JSON](F3/simd-6t-2.json) | [Gzip](F3/simd-6t-2.steps.json.gz) |
| F4 scalar-0t-1 | 1 | 20.390 | [JSON](F4/scalar-0t-1.json) | [Gzip](F4/scalar-0t-1.steps.json.gz) |
| F4 scalar-0t-2 | 1 | 19.010 | [JSON](F4/scalar-0t-2.json) | [Gzip](F4/scalar-0t-2.steps.json.gz) |
| F4 simd-0t-1 | 1 | 16.785 | [JSON](F4/simd-0t-1.json) | [Gzip](F4/simd-0t-1.steps.json.gz) |
| F4 scalar-6t-1 | 1 | 20.910 | [JSON](F4/scalar-6t-1.json) | [Gzip](F4/scalar-6t-1.steps.json.gz) |
| F4 scalar-6t-2 | 1 | 19.925 | [JSON](F4/scalar-6t-2.json) | [Gzip](F4/scalar-6t-2.steps.json.gz) |
| F4 scalar-6t-3 | 1 | 24.325 | [JSON](F4/scalar-6t-3.json) | [Gzip](F4/scalar-6t-3.steps.json.gz) |
| F4 simd-6t-1 | 1 | 17.410 | [JSON](F4/simd-6t-1.json) | [Gzip](F4/simd-6t-1.steps.json.gz) |
| F4 simd-6t-2 | 1 | 18.285 | [JSON](F4/simd-6t-2.json) | [Gzip](F4/simd-6t-2.steps.json.gz) |
| F5 scalar-0t-1 | 1 | 16.710 | [JSON](F5/scalar-0t-1.json) | [Gzip](F5/scalar-0t-1.steps.json.gz) |
| F5 scalar-0t-2 | 1 | 18.115 | [JSON](F5/scalar-0t-2.json) | [Gzip](F5/scalar-0t-2.steps.json.gz) |
| F5 scalar-6t-1 | 1 | 20.275 | [JSON](F5/scalar-6t-1.json) | [Gzip](F5/scalar-6t-1.steps.json.gz) |
| F5 scalar-6t-3 | 1 | 21.095 | [JSON](F5/scalar-6t-3.json) | [Gzip](F5/scalar-6t-3.steps.json.gz) |
| F6 scalar-6t-1 | 1 | 21.110 | [JSON](F6/scalar-6t-1.json) | [Gzip](F6/scalar-6t-1.steps.json.gz) |
| F6 scalar-6t-2 | 1 | 19.180 | [JSON](F6/scalar-6t-2.json) | [Gzip](F6/scalar-6t-2.steps.json.gz) |
| F6 simd-6t-2 | 1 | 22.115 | [JSON](F6/simd-6t-2.json) | [Gzip](F6/simd-6t-2.steps.json.gz) |
| hall-spheres scalar-0t-1 | 27 | 20.835 | [JSON](hall-spheres/scalar-0t-1.json) | [Gzip](hall-spheres/scalar-0t-1.steps.json.gz) |
| hall-spheres scalar-0t-2 | 37 | 36.465 | [JSON](hall-spheres/scalar-0t-2.json) | [Gzip](hall-spheres/scalar-0t-2.steps.json.gz) |
| hall-spheres scalar-0t-3 | 16 | 22.940 | [JSON](hall-spheres/scalar-0t-3.json) | [Gzip](hall-spheres/scalar-0t-3.steps.json.gz) |
| hall-spheres simd-0t-1 | 3 | 22.635 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |
| hall-spheres simd-0t-2 | 15 | 21.745 | [JSON](hall-spheres/simd-0t-2.json) | [Gzip](hall-spheres/simd-0t-2.steps.json.gz) |
| hall-spheres simd-0t-3 | 14 | 19.685 | [JSON](hall-spheres/simd-0t-3.json) | [Gzip](hall-spheres/simd-0t-3.steps.json.gz) |
| hall-spheres scalar-6t-1 | 1 | 28.055 | [JSON](hall-spheres/scalar-6t-1.json) | [Gzip](hall-spheres/scalar-6t-1.steps.json.gz) |
| hall-spheres scalar-6t-2 | 1 | 21.565 | [JSON](hall-spheres/scalar-6t-2.json) | [Gzip](hall-spheres/scalar-6t-2.steps.json.gz) |
| hall-spheres scalar-6t-3 | 1 | 28.305 | [JSON](hall-spheres/scalar-6t-3.json) | [Gzip](hall-spheres/scalar-6t-3.steps.json.gz) |
| hall-spheres simd-6t-1 | 1 | 23.820 | [JSON](hall-spheres/simd-6t-1.json) | [Gzip](hall-spheres/simd-6t-1.steps.json.gz) |
| hall-spheres simd-6t-2 | 1 | 20.410 | [JSON](hall-spheres/simd-6t-2.json) | [Gzip](hall-spheres/simd-6t-2.steps.json.gz) |
| hall-spheres simd-6t-3 | 1 | 19.600 | [JSON](hall-spheres/simd-6t-3.json) | [Gzip](hall-spheres/simd-6t-3.steps.json.gz) |
| sphere-burst scalar-0t-2 | 3 | 18.980 | [JSON](sphere-burst/scalar-0t-2.json) | [Gzip](sphere-burst/scalar-0t-2.steps.json.gz) |
| sphere-burst simd-0t-2 | 3 | 21.950 | [JSON](sphere-burst/simd-0t-2.json) | [Gzip](sphere-burst/simd-0t-2.steps.json.gz) |
| haufen800 scalar-0t-1 | 300 | 24.155 | [JSON](haufen800/scalar-0t-1.json) | [Gzip](haufen800/scalar-0t-1.steps.json.gz) |
| haufen800 scalar-0t-2 | 265 | 23.510 | [JSON](haufen800/scalar-0t-2.json) | [Gzip](haufen800/scalar-0t-2.steps.json.gz) |
| haufen800 scalar-0t-3 | 307 | 26.520 | [JSON](haufen800/scalar-0t-3.json) | [Gzip](haufen800/scalar-0t-3.steps.json.gz) |
| haufen800 simd-0t-1 | 140 | 26.045 | [JSON](haufen800/simd-0t-1.json) | [Gzip](haufen800/simd-0t-1.steps.json.gz) |
| haufen800 simd-0t-2 | 92 | 20.685 | [JSON](haufen800/simd-0t-2.json) | [Gzip](haufen800/simd-0t-2.steps.json.gz) |
| haufen800 simd-0t-3 | 63 | 20.505 | [JSON](haufen800/simd-0t-3.json) | [Gzip](haufen800/simd-0t-3.steps.json.gz) |
| haufen800 scalar-6t-1 | 1 | 17.670 | [JSON](haufen800/scalar-6t-1.json) | [Gzip](haufen800/scalar-6t-1.steps.json.gz) |
| haufen800 simd-6t-2 | 1 | 28.715 | [JSON](haufen800/simd-6t-2.json) | [Gzip](haufen800/simd-6t-2.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 1323 | 36.465 | 35.725 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| damageMs | 13.140 | [F3 simd-6t-2](F3/simd-6t-2.json) |
| returnMs | 12.905 | [F4 simd-6t-2](F4/simd-6t-2.json) |
| connectivityMs | 12.650 | [F3 simd-6t-2](F3/simd-6t-2.json) |
| stabilityMs | 11.845 | [F5 simd-6t-2](F5/simd-6t-2.json) |
| impactBodyPlanningMs | 9.245 | [hall-roof simd-0t-1](hall-roof/simd-0t-1.json) |
| searchSetupMs | 7.660 | [hall-spheres scalar-0t-1](hall-spheres/scalar-0t-1.json) |
| releaseMs | 7.305 | [F4 simd-6t-3](F4/simd-6t-3.json) |
| rapierTransferMs | 6.770 | [F4 simd-6t-3](F4/simd-6t-3.json) |
| releaseColliderMs | 6.660 | [F4 simd-6t-3](F4/simd-6t-3.json) |
| directEditsMs | 5.950 | [hall-spheres simd-6t-3](hall-spheres/simd-6t-3.json) |
| invalidateReleasesMs | 4.705 | [hall-spheres scalar-0t-2](hall-spheres/scalar-0t-2.json) |
| generateMs | 4.665 | [F5 scalar-6t-3](F5/scalar-6t-3.json) |
| releasePrepareMs | 3.790 | [F5 simd-0t-3](F5/simd-0t-3.json) |
| queueDisconnectedMs | 2.815 | [hall-roof scalar-0t-2](hall-roof/scalar-0t-2.json) |
| formationMs | 2.605 | [F6 simd-6t-2](F6/simd-6t-2.json) |
| returnColliderMs | 2.110 | [F5 scalar-0t-1](F5/scalar-0t-1.json) |
| applyMs | 1.770 | [F5 scalar-6t-3](F5/scalar-6t-3.json) |
| impactBodyTransferMs | 1.265 | [F6 scalar-6t-2](F6/scalar-6t-2.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 147432 Schritte in 132 Läufen. 0 Schritte verletzten die Regel `650 × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 7200 | 18 | 120 | 120 | 78000 | 126840 | 1427004 |
| F2 | 10800 | 450 | 672 | 672 | 436800 | 573906 | 13722744 |
| F3 | 10800 | 768 | 4992 | 4992 | 3244800 | 4042482 | 5837868 |
| F4 | 14952 | 516 | 1446 | 1446 | 939900 | 12986940 | 43707066 |
| F5 | 10800 | 918 | 3162 | 3162 | 2055300 | 3183150 | 12214992 |
| F6 | 10800 | 462 | 942 | 942 | 612300 | 2667264 | 9726084 |
| hall-spheres | 21600 | 1338 | 1338 | 1338 | 869700 | 2488770 | 109154784 |
| hall-roof-cuts | 7200 | 0 | 0 | 0 | 0 | 0 | 43200000 |
| sphere-burst | 7200 | 450 | 1122 | 1122 | 729300 | 2359140 | 19142442 |
| haufen800 | 43200 | 0 | 0 | 0 | 0 | 0 | 20757600 |
| hall-roof | 2880 | 0 | 0 | 0 | 0 | 0 | 10701756 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| Pflichtläufe | 144552 | 0 | 13.150 | 13.170 | 0.020 | damageMs (13.140 ms) | [F3 simd-6t-2](F3/simd-6t-2.json), Schritt 36 |
| Zusätzliche Hallendachläufe | 2880 | 0 | 11.945 | 12.035 | 0.090 | damageMs (11.930 ms) | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json), Schritt 15 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 2](F4/simd-6t-2.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 3](F4/simd-6t-3.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 2](hall-spheres/simd-6t-2.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 3](hall-spheres/simd-6t-3.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0000 % | 240 → 240 | 0.0005 % → 0.0000 % | 0.0196 % → 0.0163 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 2](hall-roof/simd-6t-2.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0000 % | 240 → 240 | 0.0005 % → 0.0000 % | 0.0196 % → 0.0163 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 3](hall-roof/simd-6t-3.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0000 % | 240 → 240 | 0.0005 % → 0.0000 % | 0.0196 % → 0.0163 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 100 | 110 | – | 0 |
| [F4 simd-6t-2](F4/simd-6t-2.json) | 30 | 30 | 100 | 110 | – | 0 |
| [F4 simd-6t-3](F4/simd-6t-3.json) | 30 | 30 | 100 | 110 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 2 | 2 | – | 50 |
| [hall-spheres simd-6t-2](hall-spheres/simd-6t-2.json) | 1 | 1 | 2 | 2 | – | 50 |
| [hall-spheres simd-6t-3](hall-spheres/simd-6t-3.json) | 1 | 1 | 2 | 2 | – | 50 |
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
