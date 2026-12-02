# Auswertung der sichtbaren Chrome-Läufe

114/120 Pflichtläufe mit Rohdaten. Ein zusätzlicher Hallendachlauf dient dem Bewegungsvergleich.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | scalar-0t | [1](F1/scalar-0t-1.json), [2](F1/scalar-0t-2.json), [3](F1/scalar-0t-3.json) | 1800 | 21.280 | 2.048 | 6 | – | PASS / 6000 | PASS / 0 | 27.840 | PASS |
| F1 | simd-0t | [1](F1/simd-0t-1.json), [2](F1/simd-0t-2.json), [3](F1/simd-0t-3.json) | 1800 | 20.245 | 1.857 | 6 | – | PASS / 6000 | PASS / 0 | 21.808 | PASS |
| F1 | scalar-6t | [1](F1/scalar-6t-1.json), [2](F1/scalar-6t-2.json), [3](F1/scalar-6t-3.json) | 1800 | 25.200 | 2.249 | 6 | – | PASS / 6000 | PASS / 0 | 28.173 | PASS |
| F1 | simd-6t | [1](F1/simd-6t-1.json), [2](F1/simd-6t-2.json), [3](F1/simd-6t-3.json) | 1800 | 23.135 | 2.089 | 6 | – | PASS / 6000 | PASS / 0 | 26.420 | PASS |
| F2 | scalar-0t | [1](F2/scalar-0t-1.json), [2](F2/scalar-0t-2.json), [3](F2/scalar-0t-3.json) | 2700 | 26.165 | 2.160 | 10 | – | PASS / 6000 | PASS / 0 | 25.293 | PASS |
| F2 | simd-0t | [1](F2/simd-0t-1.json), [2](F2/simd-0t-2.json), [3](F2/simd-0t-3.json) | 2700 | 22.465 | 2.129 | 8 | – | PASS / 6000 | PASS / 0 | 25.469 | PASS |
| F2 | scalar-6t | [1](F2/scalar-6t-1.json), [2](F2/scalar-6t-2.json), [3](F2/scalar-6t-3.json) | 2700 | 21.670 | 2.092 | 12 | – | PASS / 6000 | PASS / 0 | 24.790 | PASS |
| F2 | simd-6t | [1](F2/simd-6t-1.json), [2](F2/simd-6t-2.json), [3](F2/simd-6t-3.json) | 2700 | 22.055 | 2.205 | 9 | – | PASS / 6000 | PASS / 0 | 24.017 | PASS |
| F3 | scalar-0t | [1](F3/scalar-0t-1.json), [2](F3/scalar-0t-2.json), [3](F3/scalar-0t-3.json) | 2700 | 25.365 | 1.135 | 3 | – | PASS / 6000 | PASS / 0 | 21.579 | PASS |
| F3 | simd-0t | [1](F3/simd-0t-1.json), [2](F3/simd-0t-2.json), [3](F3/simd-0t-3.json) | 2700 | 30.515 | 1.499 | 3 | – | PASS / 6000 | PASS / 0 | 24.449 | PASS |
| F3 | scalar-6t | [1](F3/scalar-6t-1.json), [2](F3/scalar-6t-2.json), [3](F3/scalar-6t-3.json) | 2700 | 32.160 | 1.442 | 3 | – | PASS / 6000 | PASS / 0 | 27.134 | PASS |
| F3 | simd-6t | [1](F3/simd-6t-1.json), [2](F3/simd-6t-2.json), [3](F3/simd-6t-3.json) | 2700 | 24.115 | 1.374 | 3 | – | PASS / 6000 | PASS / 0 | 21.344 | PASS |
| F4 | scalar-0t | [1](F4/scalar-0t-1.json), [2](F4/scalar-0t-2.json), [3](F4/scalar-0t-3.json) | 2973 | 19.415 | 6.139 | 1 | – | PASS / 6000 | PASS / 216 | 27.662 | PASS |
| F4 | simd-0t | [1](F4/simd-0t-1.json), [2](F4/simd-0t-2.json), [3](F4/simd-0t-3.json) | 3693 | 18.610 | 8.218 | 1 | – | PASS / 6000 | PASS / 2853 | 39.479 | PASS |
| F4 | scalar-6t | [1](F4/scalar-6t-1.json), [2](F4/scalar-6t-2.json), [3](F4/scalar-6t-3.json) | 2973 | 21.020 | 3.857 | 6 | – | PASS / 6000 | PASS / 216 | 30.497 | PASS |
| F4 | simd-6t | [1](F4/simd-6t-1.json), [2](F4/simd-6t-2.json), [3](F4/simd-6t-3.json) | 3693 | 20.455 | 4.101 | 2 | PASS, PASS, PASS | PASS / 6000 | PASS / 2853 | 44.938 | PASS |
| F5 | scalar-0t | [1](F5/scalar-0t-1.json), [2](F5/scalar-0t-2.json), [3](F5/scalar-0t-3.json) | 2700 | 25.670 | 6.409 | 10 | – | PASS / 6000 | PASS / 135 | 34.341 | PASS |
| F5 | simd-0t | [1](F5/simd-0t-1.json), [2](F5/simd-0t-2.json), [3](F5/simd-0t-3.json) | 2700 | 21.525 | 5.996 | 8 | – | PASS / 6000 | PASS / 30 | 29.450 | PASS |
| F5 | scalar-6t | [1](F5/scalar-6t-1.json), [2](F5/scalar-6t-2.json), [3](F5/scalar-6t-3.json) | 2700 | 22.970 | 5.064 | 10 | – | PASS / 6000 | PASS / 135 | 33.192 | PASS |
| F5 | simd-6t | [1](F5/simd-6t-1.json), [2](F5/simd-6t-2.json), [3](F5/simd-6t-3.json) | 2700 | 23.505 | 4.871 | 10 | – | PASS / 6000 | PASS / 30 | 44.603 | PASS |
| F6 | scalar-0t | [1](F6/scalar-0t-1.json), [2](F6/scalar-0t-2.json), [3](F6/scalar-0t-3.json) | 2700 | 22.030 | 2.536 | 6 | – | PASS / 6000 | PASS / 0 | 36.569 | PASS |
| F6 | simd-0t | [1](F6/simd-0t-1.json), [2](F6/simd-0t-2.json), [3](F6/simd-0t-3.json) | 2700 | 22.285 | 2.550 | 7 | – | PASS / 6000 | PASS / 0 | 36.786 | PASS |
| F6 | scalar-6t | [1](F6/scalar-6t-1.json), [2](F6/scalar-6t-2.json), [3](F6/scalar-6t-3.json) | 2700 | 24.510 | 2.572 | 8 | – | PASS / 6000 | PASS / 0 | 32.396 | PASS |
| F6 | simd-6t | [1](F6/simd-6t-1.json), [2](F6/simd-6t-2.json), [3](F6/simd-6t-3.json) | 2700 | 21.715 | 2.184 | 8 | – | PASS / 6000 | PASS / 0 | 26.288 | PASS |
| hall-spheres | scalar-0t | [1](hall-spheres/scalar-0t-1.json), [2](hall-spheres/scalar-0t-2.json), [3](hall-spheres/scalar-0t-3.json) | 5400 | 24.885 | 14.405 | 53 | – | PASS / 6000 | PASS / 555 | 44.720 | PASS |
| hall-spheres | simd-0t | [1](hall-spheres/simd-0t-1.json), [2](hall-spheres/simd-0t-2.json), [3](hall-spheres/simd-0t-3.json) | 5400 | 24.450 | 13.511 | 31 | – | PASS / 6000 | PASS / 1089 | 32.018 | PASS |
| hall-spheres | scalar-6t | [1](hall-spheres/scalar-6t-1.json), [2](hall-spheres/scalar-6t-2.json), [3](hall-spheres/scalar-6t-3.json) | 5400 | 26.920 | 10.235 | 4 | – | PASS / 6000 | PASS / 555 | 38.040 | PASS |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json), [2](hall-spheres/simd-6t-2.json), [3](hall-spheres/simd-6t-3.json) | 5400 | 18.850 | 7.355 | 3 | PASS, PASS, PASS | PASS / 6000 | PASS / 1089 | 38.649 | PASS |
| hall-roof-cuts | scalar-0t | [1](hall-roof-cuts/scalar-0t-1.json), [2](hall-roof-cuts/scalar-0t-2.json), [3](hall-roof-cuts/scalar-0t-3.json) | 1800 | 11.175 | 4.375 | 0 | – | PASS / 6000 | PASS / 0 | 31.564 | PASS |
| hall-roof-cuts | simd-0t | [1](hall-roof-cuts/simd-0t-1.json), [2](hall-roof-cuts/simd-0t-2.json), [3](hall-roof-cuts/simd-0t-3.json) | 1800 | 11.325 | 4.299 | 0 | – | PASS / 6000 | PASS / 0 | 33.637 | PASS |
| hall-roof-cuts | scalar-6t | [1](hall-roof-cuts/scalar-6t-1.json), [2](hall-roof-cuts/scalar-6t-2.json), [3](hall-roof-cuts/scalar-6t-3.json) | 1800 | 9.375 | 4.275 | 0 | – | PASS / 6000 | PASS / 0 | 32.144 | PASS |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json), [2](hall-roof-cuts/simd-6t-2.json), [3](hall-roof-cuts/simd-6t-3.json) | 1800 | 10.925 | 4.029 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 0 | 30.404 | PASS |
| sphere-burst | scalar-0t | [1](sphere-burst/scalar-0t-1.json), [2](sphere-burst/scalar-0t-2.json), [3](sphere-burst/scalar-0t-3.json) | 1800 | 21.375 | 9.161 | 11 | – | PASS / 6000 | PASS / 0 | 41.781 | PASS |
| sphere-burst | scalar-6t | [1](sphere-burst/scalar-6t-1.json), [2](sphere-burst/scalar-6t-2.json), [3](sphere-burst/scalar-6t-3.json) | 1800 | 17.095 | 6.118 | 1 | – | PASS / 6000 | PASS / 0 | 38.271 | PASS |
| haufen800 | scalar-0t | [1](haufen800/scalar-0t-1.json), [2](haufen800/scalar-0t-2.json), [3](haufen800/scalar-0t-3.json) | 10800 | 31.550 | 21.510 | 821 | – | PASS / 1600 | PASS / 0 | 40.409 | PASS |
| haufen800 | simd-0t | [1](haufen800/simd-0t-1.json), [2](haufen800/simd-0t-2.json), [3](haufen800/simd-0t-3.json) | 10800 | 27.265 | 18.055 | 279 | – | PASS / 1600 | PASS / 0 | 44.228 | PASS |
| haufen800 | scalar-6t | [1](haufen800/scalar-6t-1.json), [2](haufen800/scalar-6t-2.json), [3](haufen800/scalar-6t-3.json) | 10800 | 18.450 | 6.464 | 2 | – | PASS / 1600 | PASS / 0 | 27.718 | PASS |
| haufen800 | simd-6t | [1](haufen800/simd-6t-1.json), [2](haufen800/simd-6t-2.json), [3](haufen800/simd-6t-3.json) | 10800 | 11.900 | 5.113 | 0 | – | PASS / 1600 | PASS / 0 | 32.186 | PASS |
| hall-roof | scalar-0t | [1](hall-roof/scalar-0t-1.json), [2](hall-roof/scalar-0t-2.json), [3](hall-roof/scalar-0t-3.json) | 720 | 13.835 | 1.906 | 0 | – | PASS / 6000 | PASS / 0 | 42.464 | PASS |
| hall-roof | simd-0t | [1](hall-roof/simd-0t-1.json), [2](hall-roof/simd-0t-2.json), [3](hall-roof/simd-0t-3.json) | 720 | 11.840 | 1.813 | 0 | – | PASS / 6000 | PASS / 0 | 34.873 | PASS |
| hall-roof | scalar-6t | [1](hall-roof/scalar-6t-1.json), [2](hall-roof/scalar-6t-2.json), [3](hall-roof/scalar-6t-3.json) | 720 | 14.725 | 2.008 | 0 | – | PASS / 6000 | PASS / 0 | 28.942 | PASS |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json), [2](hall-roof/simd-6t-2.json), [3](hall-roof/simd-6t-3.json) | 720 | 11.720 | 1.835 | 0 | – | PASS / 6000 | PASS / 0 | 41.781 | PASS |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| F1 scalar-0t-1 | 2 | 17.870 | [JSON](F1/scalar-0t-1.json) | [Gzip](F1/scalar-0t-1.steps.json.gz) |
| F1 scalar-0t-2 | 2 | 21.280 | [JSON](F1/scalar-0t-2.json) | [Gzip](F1/scalar-0t-2.steps.json.gz) |
| F1 scalar-0t-3 | 2 | 20.400 | [JSON](F1/scalar-0t-3.json) | [Gzip](F1/scalar-0t-3.steps.json.gz) |
| F1 simd-0t-1 | 2 | 20.245 | [JSON](F1/simd-0t-1.json) | [Gzip](F1/simd-0t-1.steps.json.gz) |
| F1 simd-0t-2 | 2 | 20.035 | [JSON](F1/simd-0t-2.json) | [Gzip](F1/simd-0t-2.steps.json.gz) |
| F1 simd-0t-3 | 2 | 18.720 | [JSON](F1/simd-0t-3.json) | [Gzip](F1/simd-0t-3.steps.json.gz) |
| F1 scalar-6t-1 | 2 | 20.675 | [JSON](F1/scalar-6t-1.json) | [Gzip](F1/scalar-6t-1.steps.json.gz) |
| F1 scalar-6t-2 | 2 | 25.200 | [JSON](F1/scalar-6t-2.json) | [Gzip](F1/scalar-6t-2.steps.json.gz) |
| F1 scalar-6t-3 | 2 | 22.480 | [JSON](F1/scalar-6t-3.json) | [Gzip](F1/scalar-6t-3.steps.json.gz) |
| F1 simd-6t-1 | 2 | 23.135 | [JSON](F1/simd-6t-1.json) | [Gzip](F1/simd-6t-1.steps.json.gz) |
| F1 simd-6t-2 | 2 | 21.510 | [JSON](F1/simd-6t-2.json) | [Gzip](F1/simd-6t-2.steps.json.gz) |
| F1 simd-6t-3 | 2 | 21.230 | [JSON](F1/simd-6t-3.json) | [Gzip](F1/simd-6t-3.steps.json.gz) |
| F2 scalar-0t-1 | 4 | 26.165 | [JSON](F2/scalar-0t-1.json) | [Gzip](F2/scalar-0t-1.steps.json.gz) |
| F2 scalar-0t-2 | 3 | 21.240 | [JSON](F2/scalar-0t-2.json) | [Gzip](F2/scalar-0t-2.steps.json.gz) |
| F2 scalar-0t-3 | 3 | 21.040 | [JSON](F2/scalar-0t-3.json) | [Gzip](F2/scalar-0t-3.steps.json.gz) |
| F2 simd-0t-1 | 2 | 20.435 | [JSON](F2/simd-0t-1.json) | [Gzip](F2/simd-0t-1.steps.json.gz) |
| F2 simd-0t-2 | 3 | 21.050 | [JSON](F2/simd-0t-2.json) | [Gzip](F2/simd-0t-2.steps.json.gz) |
| F2 simd-0t-3 | 3 | 22.465 | [JSON](F2/simd-0t-3.json) | [Gzip](F2/simd-0t-3.steps.json.gz) |
| F2 scalar-6t-1 | 4 | 18.775 | [JSON](F2/scalar-6t-1.json) | [Gzip](F2/scalar-6t-1.steps.json.gz) |
| F2 scalar-6t-2 | 4 | 21.670 | [JSON](F2/scalar-6t-2.json) | [Gzip](F2/scalar-6t-2.steps.json.gz) |
| F2 scalar-6t-3 | 4 | 20.630 | [JSON](F2/scalar-6t-3.json) | [Gzip](F2/scalar-6t-3.steps.json.gz) |
| F2 simd-6t-1 | 3 | 20.310 | [JSON](F2/simd-6t-1.json) | [Gzip](F2/simd-6t-1.steps.json.gz) |
| F2 simd-6t-2 | 4 | 21.040 | [JSON](F2/simd-6t-2.json) | [Gzip](F2/simd-6t-2.steps.json.gz) |
| F2 simd-6t-3 | 2 | 22.055 | [JSON](F2/simd-6t-3.json) | [Gzip](F2/simd-6t-3.steps.json.gz) |
| F3 scalar-0t-1 | 1 | 24.680 | [JSON](F3/scalar-0t-1.json) | [Gzip](F3/scalar-0t-1.steps.json.gz) |
| F3 scalar-0t-2 | 1 | 21.445 | [JSON](F3/scalar-0t-2.json) | [Gzip](F3/scalar-0t-2.steps.json.gz) |
| F3 scalar-0t-3 | 1 | 25.365 | [JSON](F3/scalar-0t-3.json) | [Gzip](F3/scalar-0t-3.steps.json.gz) |
| F3 simd-0t-1 | 1 | 19.655 | [JSON](F3/simd-0t-1.json) | [Gzip](F3/simd-0t-1.steps.json.gz) |
| F3 simd-0t-2 | 1 | 30.515 | [JSON](F3/simd-0t-2.json) | [Gzip](F3/simd-0t-2.steps.json.gz) |
| F3 simd-0t-3 | 1 | 25.705 | [JSON](F3/simd-0t-3.json) | [Gzip](F3/simd-0t-3.steps.json.gz) |
| F3 scalar-6t-1 | 1 | 30.230 | [JSON](F3/scalar-6t-1.json) | [Gzip](F3/scalar-6t-1.steps.json.gz) |
| F3 scalar-6t-2 | 1 | 32.160 | [JSON](F3/scalar-6t-2.json) | [Gzip](F3/scalar-6t-2.steps.json.gz) |
| F3 scalar-6t-3 | 1 | 31.335 | [JSON](F3/scalar-6t-3.json) | [Gzip](F3/scalar-6t-3.steps.json.gz) |
| F3 simd-6t-1 | 1 | 19.480 | [JSON](F3/simd-6t-1.json) | [Gzip](F3/simd-6t-1.steps.json.gz) |
| F3 simd-6t-2 | 1 | 24.115 | [JSON](F3/simd-6t-2.json) | [Gzip](F3/simd-6t-2.steps.json.gz) |
| F3 simd-6t-3 | 1 | 17.510 | [JSON](F3/simd-6t-3.json) | [Gzip](F3/simd-6t-3.steps.json.gz) |
| F4 scalar-0t-2 | 1 | 19.415 | [JSON](F4/scalar-0t-2.json) | [Gzip](F4/scalar-0t-2.steps.json.gz) |
| F4 simd-0t-1 | 1 | 18.610 | [JSON](F4/simd-0t-1.json) | [Gzip](F4/simd-0t-1.steps.json.gz) |
| F4 scalar-6t-1 | 1 | 17.895 | [JSON](F4/scalar-6t-1.json) | [Gzip](F4/scalar-6t-1.steps.json.gz) |
| F4 scalar-6t-2 | 3 | 19.480 | [JSON](F4/scalar-6t-2.json) | [Gzip](F4/scalar-6t-2.steps.json.gz) |
| F4 scalar-6t-3 | 2 | 21.020 | [JSON](F4/scalar-6t-3.json) | [Gzip](F4/scalar-6t-3.steps.json.gz) |
| F4 simd-6t-2 | 1 | 19.190 | [JSON](F4/simd-6t-2.json) | [Gzip](F4/simd-6t-2.steps.json.gz) |
| F4 simd-6t-3 | 1 | 20.455 | [JSON](F4/simd-6t-3.json) | [Gzip](F4/simd-6t-3.steps.json.gz) |
| F5 scalar-0t-1 | 3 | 25.670 | [JSON](F5/scalar-0t-1.json) | [Gzip](F5/scalar-0t-1.steps.json.gz) |
| F5 scalar-0t-2 | 3 | 22.210 | [JSON](F5/scalar-0t-2.json) | [Gzip](F5/scalar-0t-2.steps.json.gz) |
| F5 scalar-0t-3 | 4 | 21.190 | [JSON](F5/scalar-0t-3.json) | [Gzip](F5/scalar-0t-3.steps.json.gz) |
| F5 simd-0t-1 | 3 | 18.930 | [JSON](F5/simd-0t-1.json) | [Gzip](F5/simd-0t-1.steps.json.gz) |
| F5 simd-0t-2 | 3 | 21.525 | [JSON](F5/simd-0t-2.json) | [Gzip](F5/simd-0t-2.steps.json.gz) |
| F5 simd-0t-3 | 2 | 17.730 | [JSON](F5/simd-0t-3.json) | [Gzip](F5/simd-0t-3.steps.json.gz) |
| F5 scalar-6t-1 | 4 | 22.970 | [JSON](F5/scalar-6t-1.json) | [Gzip](F5/scalar-6t-1.steps.json.gz) |
| F5 scalar-6t-2 | 2 | 19.360 | [JSON](F5/scalar-6t-2.json) | [Gzip](F5/scalar-6t-2.steps.json.gz) |
| F5 scalar-6t-3 | 4 | 21.330 | [JSON](F5/scalar-6t-3.json) | [Gzip](F5/scalar-6t-3.steps.json.gz) |
| F5 simd-6t-1 | 3 | 21.525 | [JSON](F5/simd-6t-1.json) | [Gzip](F5/simd-6t-1.steps.json.gz) |
| F5 simd-6t-2 | 4 | 23.505 | [JSON](F5/simd-6t-2.json) | [Gzip](F5/simd-6t-2.steps.json.gz) |
| F5 simd-6t-3 | 3 | 22.045 | [JSON](F5/simd-6t-3.json) | [Gzip](F5/simd-6t-3.steps.json.gz) |
| F6 scalar-0t-1 | 1 | 17.260 | [JSON](F6/scalar-0t-1.json) | [Gzip](F6/scalar-0t-1.steps.json.gz) |
| F6 scalar-0t-2 | 3 | 22.030 | [JSON](F6/scalar-0t-2.json) | [Gzip](F6/scalar-0t-2.steps.json.gz) |
| F6 scalar-0t-3 | 2 | 20.175 | [JSON](F6/scalar-0t-3.json) | [Gzip](F6/scalar-0t-3.steps.json.gz) |
| F6 simd-0t-1 | 2 | 21.585 | [JSON](F6/simd-0t-1.json) | [Gzip](F6/simd-0t-1.steps.json.gz) |
| F6 simd-0t-2 | 3 | 21.830 | [JSON](F6/simd-0t-2.json) | [Gzip](F6/simd-0t-2.steps.json.gz) |
| F6 simd-0t-3 | 2 | 22.285 | [JSON](F6/simd-0t-3.json) | [Gzip](F6/simd-0t-3.steps.json.gz) |
| F6 scalar-6t-1 | 2 | 19.250 | [JSON](F6/scalar-6t-1.json) | [Gzip](F6/scalar-6t-1.steps.json.gz) |
| F6 scalar-6t-2 | 3 | 23.915 | [JSON](F6/scalar-6t-2.json) | [Gzip](F6/scalar-6t-2.steps.json.gz) |
| F6 scalar-6t-3 | 3 | 24.510 | [JSON](F6/scalar-6t-3.json) | [Gzip](F6/scalar-6t-3.steps.json.gz) |
| F6 simd-6t-1 | 3 | 20.530 | [JSON](F6/simd-6t-1.json) | [Gzip](F6/simd-6t-1.steps.json.gz) |
| F6 simd-6t-2 | 3 | 21.715 | [JSON](F6/simd-6t-2.json) | [Gzip](F6/simd-6t-2.steps.json.gz) |
| F6 simd-6t-3 | 2 | 19.895 | [JSON](F6/simd-6t-3.json) | [Gzip](F6/simd-6t-3.steps.json.gz) |
| hall-spheres scalar-0t-1 | 11 | 24.885 | [JSON](hall-spheres/scalar-0t-1.json) | [Gzip](hall-spheres/scalar-0t-1.steps.json.gz) |
| hall-spheres scalar-0t-2 | 28 | 23.180 | [JSON](hall-spheres/scalar-0t-2.json) | [Gzip](hall-spheres/scalar-0t-2.steps.json.gz) |
| hall-spheres scalar-0t-3 | 14 | 21.350 | [JSON](hall-spheres/scalar-0t-3.json) | [Gzip](hall-spheres/scalar-0t-3.steps.json.gz) |
| hall-spheres simd-0t-1 | 7 | 21.885 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |
| hall-spheres simd-0t-2 | 10 | 21.690 | [JSON](hall-spheres/simd-0t-2.json) | [Gzip](hall-spheres/simd-0t-2.steps.json.gz) |
| hall-spheres simd-0t-3 | 14 | 24.450 | [JSON](hall-spheres/simd-0t-3.json) | [Gzip](hall-spheres/simd-0t-3.steps.json.gz) |
| hall-spheres scalar-6t-1 | 1 | 26.105 | [JSON](hall-spheres/scalar-6t-1.json) | [Gzip](hall-spheres/scalar-6t-1.steps.json.gz) |
| hall-spheres scalar-6t-2 | 1 | 26.920 | [JSON](hall-spheres/scalar-6t-2.json) | [Gzip](hall-spheres/scalar-6t-2.steps.json.gz) |
| hall-spheres scalar-6t-3 | 2 | 24.565 | [JSON](hall-spheres/scalar-6t-3.json) | [Gzip](hall-spheres/scalar-6t-3.steps.json.gz) |
| hall-spheres simd-6t-1 | 1 | 17.990 | [JSON](hall-spheres/simd-6t-1.json) | [Gzip](hall-spheres/simd-6t-1.steps.json.gz) |
| hall-spheres simd-6t-2 | 1 | 18.850 | [JSON](hall-spheres/simd-6t-2.json) | [Gzip](hall-spheres/simd-6t-2.steps.json.gz) |
| hall-spheres simd-6t-3 | 1 | 17.415 | [JSON](hall-spheres/simd-6t-3.json) | [Gzip](hall-spheres/simd-6t-3.steps.json.gz) |
| sphere-burst scalar-0t-1 | 7 | 21.375 | [JSON](sphere-burst/scalar-0t-1.json) | [Gzip](sphere-burst/scalar-0t-1.steps.json.gz) |
| sphere-burst scalar-0t-2 | 4 | 17.325 | [JSON](sphere-burst/scalar-0t-2.json) | [Gzip](sphere-burst/scalar-0t-2.steps.json.gz) |
| sphere-burst scalar-6t-3 | 1 | 17.095 | [JSON](sphere-burst/scalar-6t-3.json) | [Gzip](sphere-burst/scalar-6t-3.steps.json.gz) |
| haufen800 scalar-0t-1 | 291 | 24.885 | [JSON](haufen800/scalar-0t-1.json) | [Gzip](haufen800/scalar-0t-1.steps.json.gz) |
| haufen800 scalar-0t-2 | 228 | 31.550 | [JSON](haufen800/scalar-0t-2.json) | [Gzip](haufen800/scalar-0t-2.steps.json.gz) |
| haufen800 scalar-0t-3 | 302 | 27.450 | [JSON](haufen800/scalar-0t-3.json) | [Gzip](haufen800/scalar-0t-3.steps.json.gz) |
| haufen800 simd-0t-1 | 102 | 24.485 | [JSON](haufen800/simd-0t-1.json) | [Gzip](haufen800/simd-0t-1.steps.json.gz) |
| haufen800 simd-0t-2 | 66 | 23.075 | [JSON](haufen800/simd-0t-2.json) | [Gzip](haufen800/simd-0t-2.steps.json.gz) |
| haufen800 simd-0t-3 | 111 | 27.265 | [JSON](haufen800/simd-0t-3.json) | [Gzip](haufen800/simd-0t-3.steps.json.gz) |
| haufen800 scalar-6t-1 | 1 | 17.610 | [JSON](haufen800/scalar-6t-1.json) | [Gzip](haufen800/scalar-6t-1.steps.json.gz) |
| haufen800 scalar-6t-3 | 1 | 18.450 | [JSON](haufen800/scalar-6t-3.json) | [Gzip](haufen800/scalar-6t-3.steps.json.gz) |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 49 → 74 | 25 | 900 → 900 | 14.7266 % → 22.1316 % | 1111 → 1231 | 14.7266 % → 22.1316 % | 0.9872 % → 1.3666 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 2](F4/simd-6t-2.json) | 49 → 74 | 25 | 900 → 900 | 14.7266 % → 22.1316 % | 1111 → 1231 | 14.7266 % → 22.1316 % | 0.9872 % → 1.3666 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 3](F4/simd-6t-3.json) | 49 → 74 | 25 | 900 → 900 | 14.7266 % → 22.1316 % | 1111 → 1231 | 14.7266 % → 22.1316 % | 0.9872 % → 1.3666 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 2](hall-spheres/simd-6t-2.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 3](hall-spheres/simd-6t-3.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 2](hall-roof/simd-6t-2.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 3](hall-roof/simd-6t-3.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |

## Fehlende Pflichtläufe

- sphere-burst: simd-0t-1, simd-0t-2, simd-0t-3, simd-6t-1, simd-6t-2, simd-6t-3
