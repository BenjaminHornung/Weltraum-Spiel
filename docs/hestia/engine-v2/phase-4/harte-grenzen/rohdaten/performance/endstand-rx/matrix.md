# Auswertung der sichtbaren Chrome-Läufe

120/120 Pflichtläufe mit Rohdaten. Ein zusätzlicher Hallendachlauf dient dem Bewegungsvergleich.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F1 | scalar-0t | [1](F1/scalar-0t-1.json), [2](F1/scalar-0t-2.json), [3](F1/scalar-0t-3.json) | 1800 | 16.750 | 1.778 | 1 | – | PASS / 6000 | PASS / 0 | 19.249 | PASS |
| F1 | simd-0t | [1](F1/simd-0t-1.json), [2](F1/simd-0t-2.json), [3](F1/simd-0t-3.json) | 1800 | 11.885 | 1.745 | 0 | – | PASS / 6000 | PASS / 0 | 17.393 | PASS |
| F1 | scalar-6t | [1](F1/scalar-6t-1.json), [2](F1/scalar-6t-2.json), [3](F1/scalar-6t-3.json) | 1800 | 23.845 | 1.944 | 2 | – | PASS / 6000 | PASS / 0 | 17.213 | PASS |
| F1 | simd-6t | [1](F1/simd-6t-1.json), [2](F1/simd-6t-2.json), [3](F1/simd-6t-3.json) | 1800 | 17.635 | 1.964 | 1 | – | PASS / 6000 | PASS / 0 | 21.139 | PASS |
| F2 | scalar-0t | [1](F2/scalar-0t-1.json), [2](F2/scalar-0t-2.json), [3](F2/scalar-0t-3.json) | 2700 | 13.470 | 3.181 | 0 | – | PASS / 6000 | PASS / 0 | 22.277 | PASS |
| F2 | simd-0t | [1](F2/simd-0t-1.json), [2](F2/simd-0t-2.json), [3](F2/simd-0t-3.json) | 2700 | 15.655 | 2.504 | 0 | – | PASS / 6000 | PASS / 0 | 22.277 | PASS |
| F2 | scalar-6t | [1](F2/scalar-6t-1.json), [2](F2/scalar-6t-2.json), [3](F2/scalar-6t-3.json) | 2700 | 19.695 | 3.160 | 3 | – | PASS / 6000 | PASS / 0 | 17.473 | PASS |
| F2 | simd-6t | [1](F2/simd-6t-1.json), [2](F2/simd-6t-2.json), [3](F2/simd-6t-3.json) | 2700 | 14.480 | 2.503 | 0 | – | PASS / 6000 | PASS / 0 | 15.407 | PASS |
| F3 | scalar-0t | [1](F3/scalar-0t-1.json), [2](F3/scalar-0t-2.json), [3](F3/scalar-0t-3.json) | 2700 | 16.645 | 0.958 | 0 | – | PASS / 6000 | PASS / 0 | 25.513 | PASS |
| F3 | simd-0t | [1](F3/simd-0t-1.json), [2](F3/simd-0t-2.json), [3](F3/simd-0t-3.json) | 2700 | 17.850 | 1.419 | 1 | – | PASS / 6000 | PASS / 0 | 24.433 | PASS |
| F3 | scalar-6t | [1](F3/scalar-6t-1.json), [2](F3/scalar-6t-2.json), [3](F3/scalar-6t-3.json) | 2700 | 24.130 | 1.146 | 3 | – | PASS / 6000 | PASS / 0 | 21.449 | PASS |
| F3 | simd-6t | [1](F3/simd-6t-1.json), [2](F3/simd-6t-2.json), [3](F3/simd-6t-3.json) | 2700 | 17.715 | 1.441 | 1 | – | PASS / 6000 | PASS / 0 | 24.804 | PASS |
| F4 | scalar-0t | [1](F4/scalar-0t-1.json), [2](F4/scalar-0t-2.json), [3](F4/scalar-0t-3.json) | 3513 | 17.210 | 6.567 | 1 | – | PASS / 6000 | PASS / 216 | 23.381 | PASS |
| F4 | simd-0t | [1](F4/simd-0t-1.json), [2](F4/simd-0t-2.json), [3](F4/simd-0t-3.json) | 4143 | 14.960 | 6.321 | 0 | – | PASS / 6000 | PASS / 2448 | 25.124 | PASS |
| F4 | scalar-6t | [1](F4/scalar-6t-1.json), [2](F4/scalar-6t-2.json), [3](F4/scalar-6t-3.json) | 3513 | 21.345 | 3.877 | 3 | – | PASS / 6000 | PASS / 216 | 27.335 | PASS |
| F4 | simd-6t | [1](F4/simd-6t-1.json), [2](F4/simd-6t-2.json), [3](F4/simd-6t-3.json) | 4143 | 16.380 | 2.771 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 2448 | 24.796 | PASS |
| F5 | scalar-0t | [1](F5/scalar-0t-1.json), [2](F5/scalar-0t-2.json), [3](F5/scalar-0t-3.json) | 2700 | 14.395 | 5.393 | 0 | – | PASS / 6000 | PASS / 87 | 17.998 | PASS |
| F5 | simd-0t | [1](F5/simd-0t-1.json), [2](F5/simd-0t-2.json), [3](F5/simd-0t-3.json) | 2700 | 14.630 | 5.119 | 0 | – | PASS / 6000 | PASS / 0 | 20.388 | PASS |
| F5 | scalar-6t | [1](F5/scalar-6t-1.json), [2](F5/scalar-6t-2.json), [3](F5/scalar-6t-3.json) | 2700 | 19.720 | 4.322 | 2 | – | PASS / 6000 | PASS / 87 | 22.446 | PASS |
| F5 | simd-6t | [1](F5/simd-6t-1.json), [2](F5/simd-6t-2.json), [3](F5/simd-6t-3.json) | 2700 | 14.825 | 3.713 | 0 | – | PASS / 6000 | PASS / 0 | 23.406 | PASS |
| F6 | scalar-0t | [1](F6/scalar-0t-1.json), [2](F6/scalar-0t-2.json), [3](F6/scalar-0t-3.json) | 2700 | 13.005 | 2.348 | 0 | – | PASS / 6000 | PASS / 0 | 19.530 | PASS |
| F6 | simd-0t | [1](F6/simd-0t-1.json), [2](F6/simd-0t-2.json), [3](F6/simd-0t-3.json) | 2700 | 13.175 | 2.201 | 0 | – | PASS / 6000 | PASS / 0 | 21.854 | PASS |
| F6 | scalar-6t | [1](F6/scalar-6t-1.json), [2](F6/scalar-6t-2.json), [3](F6/scalar-6t-3.json) | 2700 | 18.835 | 2.449 | 2 | – | PASS / 6000 | PASS / 0 | 26.139 | PASS |
| F6 | simd-6t | [1](F6/simd-6t-1.json), [2](F6/simd-6t-2.json), [3](F6/simd-6t-3.json) | 2700 | 15.070 | 2.073 | 0 | – | PASS / 6000 | PASS / 0 | 23.284 | PASS |
| hall-spheres | scalar-0t | [1](hall-spheres/scalar-0t-1.json), [2](hall-spheres/scalar-0t-2.json), [3](hall-spheres/scalar-0t-3.json) | 5400 | 24.235 | 14.875 | 28 | – | PASS / 6000 | PASS / 555 | 23.284 | PASS |
| hall-spheres | simd-0t | [1](hall-spheres/simd-0t-1.json), [2](hall-spheres/simd-0t-2.json), [3](hall-spheres/simd-0t-3.json) | 5400 | 20.860 | 11.679 | 6 | – | PASS / 6000 | PASS / 1089 | 17.219 | PASS |
| hall-spheres | scalar-6t | [1](hall-spheres/scalar-6t-1.json), [2](hall-spheres/scalar-6t-2.json), [3](hall-spheres/scalar-6t-3.json) | 5400 | 26.325 | 8.858 | 3 | – | PASS / 6000 | PASS / 555 | 20.448 | PASS |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json), [2](hall-spheres/simd-6t-2.json), [3](hall-spheres/simd-6t-3.json) | 5400 | 21.125 | 5.760 | 3 | PASS, PASS, PASS | PASS / 6000 | PASS / 1089 | 17.235 | PASS |
| hall-roof-cuts | scalar-0t | [1](hall-roof-cuts/scalar-0t-1.json), [2](hall-roof-cuts/scalar-0t-2.json), [3](hall-roof-cuts/scalar-0t-3.json) | 1800 | 9.215 | 3.969 | 0 | – | PASS / 6000 | PASS / 0 | 21.433 | PASS |
| hall-roof-cuts | simd-0t | [1](hall-roof-cuts/simd-0t-1.json), [2](hall-roof-cuts/simd-0t-2.json), [3](hall-roof-cuts/simd-0t-3.json) | 1800 | 10.325 | 4.176 | 0 | – | PASS / 6000 | PASS / 0 | 17.569 | PASS |
| hall-roof-cuts | scalar-6t | [1](hall-roof-cuts/scalar-6t-1.json), [2](hall-roof-cuts/scalar-6t-2.json), [3](hall-roof-cuts/scalar-6t-3.json) | 1800 | 7.775 | 3.740 | 0 | – | PASS / 6000 | PASS / 0 | 16.878 | PASS |
| hall-roof-cuts | simd-6t | [1](hall-roof-cuts/simd-6t-1.json), [2](hall-roof-cuts/simd-6t-2.json), [3](hall-roof-cuts/simd-6t-3.json) | 1800 | 9.640 | 3.821 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 0 | 16.196 | PASS |
| sphere-burst | scalar-0t | [1](sphere-burst/scalar-0t-1.json), [2](sphere-burst/scalar-0t-2.json), [3](sphere-burst/scalar-0t-3.json) | 1800 | 17.310 | 8.271 | 2 | – | PASS / 6000 | PASS / 0 | 27.504 | PASS |
| sphere-burst | simd-0t | [1](sphere-burst/simd-0t-1.json), [2](sphere-burst/simd-0t-2.json), [3](sphere-burst/simd-0t-3.json) | 1800 | 18.975 | 7.358 | 1 | – | PASS / 6000 | PASS / 78 | 17.905 | PASS |
| sphere-burst | scalar-6t | [1](sphere-burst/scalar-6t-1.json), [2](sphere-burst/scalar-6t-2.json), [3](sphere-burst/scalar-6t-3.json) | 1800 | 19.125 | 5.108 | 1 | – | PASS / 6000 | PASS / 0 | 24.278 | PASS |
| sphere-burst | simd-6t | [1](sphere-burst/simd-6t-1.json), [2](sphere-burst/simd-6t-2.json), [3](sphere-burst/simd-6t-3.json) | 1800 | 13.010 | 4.245 | 0 | – | PASS / 6000 | PASS / 78 | 26.146 | PASS |
| haufen800 | scalar-0t | [1](haufen800/scalar-0t-1.json), [2](haufen800/scalar-0t-2.json), [3](haufen800/scalar-0t-3.json) | 10800 | 45.825 | 19.256 | 455 | – | PASS / 1600 | PASS / 0 | 24.523 | PASS |
| haufen800 | simd-0t | [1](haufen800/simd-0t-1.json), [2](haufen800/simd-0t-2.json), [3](haufen800/simd-0t-3.json) | 10800 | 57.910 | 15.369 | 58 | – | PASS / 1600 | PASS / 0 | 25.724 | PASS |
| haufen800 | scalar-6t | [1](haufen800/scalar-6t-1.json), [2](haufen800/scalar-6t-2.json), [3](haufen800/scalar-6t-3.json) | 10800 | 17.710 | 6.125 | 1 | – | PASS / 1600 | PASS / 0 | 26.107 | PASS |
| haufen800 | simd-6t | [1](haufen800/simd-6t-1.json), [2](haufen800/simd-6t-2.json), [3](haufen800/simd-6t-3.json) | 10800 | 13.420 | 3.909 | 0 | – | PASS / 1600 | PASS / 0 | 18.894 | PASS |
| hall-roof | scalar-0t | [1](hall-roof/scalar-0t-1.json), [2](hall-roof/scalar-0t-2.json), [3](hall-roof/scalar-0t-3.json) | 720 | 11.755 | 1.813 | 0 | – | PASS / 6000 | PASS / 0 | 15.392 | PASS |
| hall-roof | simd-0t | [1](hall-roof/simd-0t-1.json), [2](hall-roof/simd-0t-2.json), [3](hall-roof/simd-0t-3.json) | 720 | 10.130 | 1.561 | 0 | – | PASS / 6000 | PASS / 0 | 15.135 | PASS |
| hall-roof | scalar-6t | [1](hall-roof/scalar-6t-1.json), [2](hall-roof/scalar-6t-2.json), [3](hall-roof/scalar-6t-3.json) | 720 | 17.835 | 1.767 | 1 | – | PASS / 6000 | PASS / 0 | 22.092 | PASS |
| hall-roof | simd-6t | [1](hall-roof/simd-6t-1.json), [2](hall-roof/simd-6t-2.json), [3](hall-roof/simd-6t-3.json) | 720 | 14.260 | 2.027 | 0 | – | PASS / 6000 | PASS / 0 | 27.504 | PASS |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| F1 scalar-0t-2 | 1 | 16.750 | [JSON](F1/scalar-0t-2.json) | [Gzip](F1/scalar-0t-2.steps.json.gz) |
| F1 scalar-6t-1 | 1 | 19.995 | [JSON](F1/scalar-6t-1.json) | [Gzip](F1/scalar-6t-1.steps.json.gz) |
| F1 scalar-6t-2 | 1 | 23.845 | [JSON](F1/scalar-6t-2.json) | [Gzip](F1/scalar-6t-2.steps.json.gz) |
| F1 simd-6t-1 | 1 | 17.635 | [JSON](F1/simd-6t-1.json) | [Gzip](F1/simd-6t-1.steps.json.gz) |
| F2 scalar-6t-1 | 1 | 19.695 | [JSON](F2/scalar-6t-1.json) | [Gzip](F2/scalar-6t-1.steps.json.gz) |
| F2 scalar-6t-2 | 1 | 19.170 | [JSON](F2/scalar-6t-2.json) | [Gzip](F2/scalar-6t-2.steps.json.gz) |
| F2 scalar-6t-3 | 1 | 18.840 | [JSON](F2/scalar-6t-3.json) | [Gzip](F2/scalar-6t-3.steps.json.gz) |
| F3 simd-0t-3 | 1 | 17.850 | [JSON](F3/simd-0t-3.json) | [Gzip](F3/simd-0t-3.steps.json.gz) |
| F3 scalar-6t-1 | 1 | 24.055 | [JSON](F3/scalar-6t-1.json) | [Gzip](F3/scalar-6t-1.steps.json.gz) |
| F3 scalar-6t-2 | 1 | 23.230 | [JSON](F3/scalar-6t-2.json) | [Gzip](F3/scalar-6t-2.steps.json.gz) |
| F3 scalar-6t-3 | 1 | 24.130 | [JSON](F3/scalar-6t-3.json) | [Gzip](F3/scalar-6t-3.steps.json.gz) |
| F3 simd-6t-1 | 1 | 17.715 | [JSON](F3/simd-6t-1.json) | [Gzip](F3/simd-6t-1.steps.json.gz) |
| F4 scalar-0t-2 | 1 | 17.210 | [JSON](F4/scalar-0t-2.json) | [Gzip](F4/scalar-0t-2.steps.json.gz) |
| F4 scalar-6t-1 | 1 | 21.345 | [JSON](F4/scalar-6t-1.json) | [Gzip](F4/scalar-6t-1.steps.json.gz) |
| F4 scalar-6t-2 | 1 | 20.865 | [JSON](F4/scalar-6t-2.json) | [Gzip](F4/scalar-6t-2.steps.json.gz) |
| F4 scalar-6t-3 | 1 | 20.810 | [JSON](F4/scalar-6t-3.json) | [Gzip](F4/scalar-6t-3.steps.json.gz) |
| F5 scalar-6t-2 | 1 | 19.720 | [JSON](F5/scalar-6t-2.json) | [Gzip](F5/scalar-6t-2.steps.json.gz) |
| F5 scalar-6t-3 | 1 | 17.915 | [JSON](F5/scalar-6t-3.json) | [Gzip](F5/scalar-6t-3.steps.json.gz) |
| F6 scalar-6t-1 | 1 | 18.835 | [JSON](F6/scalar-6t-1.json) | [Gzip](F6/scalar-6t-1.steps.json.gz) |
| F6 scalar-6t-3 | 1 | 18.670 | [JSON](F6/scalar-6t-3.json) | [Gzip](F6/scalar-6t-3.steps.json.gz) |
| hall-spheres scalar-0t-1 | 16 | 24.235 | [JSON](hall-spheres/scalar-0t-1.json) | [Gzip](hall-spheres/scalar-0t-1.steps.json.gz) |
| hall-spheres scalar-0t-2 | 1 | 22.220 | [JSON](hall-spheres/scalar-0t-2.json) | [Gzip](hall-spheres/scalar-0t-2.steps.json.gz) |
| hall-spheres scalar-0t-3 | 11 | 24.070 | [JSON](hall-spheres/scalar-0t-3.json) | [Gzip](hall-spheres/scalar-0t-3.steps.json.gz) |
| hall-spheres simd-0t-1 | 1 | 20.595 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |
| hall-spheres simd-0t-2 | 4 | 20.860 | [JSON](hall-spheres/simd-0t-2.json) | [Gzip](hall-spheres/simd-0t-2.steps.json.gz) |
| hall-spheres simd-0t-3 | 1 | 19.420 | [JSON](hall-spheres/simd-0t-3.json) | [Gzip](hall-spheres/simd-0t-3.steps.json.gz) |
| hall-spheres scalar-6t-1 | 1 | 24.640 | [JSON](hall-spheres/scalar-6t-1.json) | [Gzip](hall-spheres/scalar-6t-1.steps.json.gz) |
| hall-spheres scalar-6t-2 | 1 | 26.325 | [JSON](hall-spheres/scalar-6t-2.json) | [Gzip](hall-spheres/scalar-6t-2.steps.json.gz) |
| hall-spheres scalar-6t-3 | 1 | 23.965 | [JSON](hall-spheres/scalar-6t-3.json) | [Gzip](hall-spheres/scalar-6t-3.steps.json.gz) |
| hall-spheres simd-6t-1 | 1 | 21.125 | [JSON](hall-spheres/simd-6t-1.json) | [Gzip](hall-spheres/simd-6t-1.steps.json.gz) |
| hall-spheres simd-6t-2 | 1 | 18.720 | [JSON](hall-spheres/simd-6t-2.json) | [Gzip](hall-spheres/simd-6t-2.steps.json.gz) |
| hall-spheres simd-6t-3 | 1 | 19.840 | [JSON](hall-spheres/simd-6t-3.json) | [Gzip](hall-spheres/simd-6t-3.steps.json.gz) |
| sphere-burst scalar-0t-2 | 1 | 17.310 | [JSON](sphere-burst/scalar-0t-2.json) | [Gzip](sphere-burst/scalar-0t-2.steps.json.gz) |
| sphere-burst scalar-0t-3 | 1 | 16.845 | [JSON](sphere-burst/scalar-0t-3.json) | [Gzip](sphere-burst/scalar-0t-3.steps.json.gz) |
| sphere-burst simd-0t-2 | 1 | 18.975 | [JSON](sphere-burst/simd-0t-2.json) | [Gzip](sphere-burst/simd-0t-2.steps.json.gz) |
| sphere-burst scalar-6t-2 | 1 | 19.125 | [JSON](sphere-burst/scalar-6t-2.json) | [Gzip](sphere-burst/scalar-6t-2.steps.json.gz) |
| haufen800 scalar-0t-1 | 101 | 23.630 | [JSON](haufen800/scalar-0t-1.json) | [Gzip](haufen800/scalar-0t-1.steps.json.gz) |
| haufen800 scalar-0t-2 | 109 | 45.825 | [JSON](haufen800/scalar-0t-2.json) | [Gzip](haufen800/scalar-0t-2.steps.json.gz) |
| haufen800 scalar-0t-3 | 245 | 25.780 | [JSON](haufen800/scalar-0t-3.json) | [Gzip](haufen800/scalar-0t-3.steps.json.gz) |
| haufen800 simd-0t-1 | 22 | 57.910 | [JSON](haufen800/simd-0t-1.json) | [Gzip](haufen800/simd-0t-1.steps.json.gz) |
| haufen800 simd-0t-2 | 12 | 18.405 | [JSON](haufen800/simd-0t-2.json) | [Gzip](haufen800/simd-0t-2.steps.json.gz) |
| haufen800 simd-0t-3 | 24 | 41.635 | [JSON](haufen800/simd-0t-3.json) | [Gzip](haufen800/simd-0t-3.steps.json.gz) |
| haufen800 scalar-6t-3 | 1 | 17.710 | [JSON](haufen800/scalar-6t-3.json) | [Gzip](haufen800/scalar-6t-3.steps.json.gz) |
| hall-roof scalar-6t-2 | 1 | 17.835 | [JSON](hall-roof/scalar-6t-2.json) | [Gzip](hall-roof/scalar-6t-2.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 578 | 57.910 | 57.335 |
| impactBodyPlanningMs | 1 | 17.835 | 17.550 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| impactBodyPlanningMs | 17.550 | [hall-roof scalar-6t-2](hall-roof/scalar-6t-2.json) |
| damageMs | 14.100 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| stabilityMs | 13.605 | [F6 simd-6t-2](F6/simd-6t-2.json) |
| returnMs | 13.555 | [F4 simd-0t-3](F4/simd-0t-3.json) |
| connectivityMs | 13.230 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| searchSetupMs | 6.520 | [hall-spheres scalar-0t-3](hall-spheres/scalar-0t-3.json) |
| generateMs | 4.380 | [hall-roof scalar-0t-3](hall-roof/scalar-0t-3.json) |
| directEditsMs | 4.325 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| rapierTransferMs | 4.235 | [hall-roof simd-6t-1](hall-roof/simd-6t-1.json) |
| invalidateReleasesMs | 4.215 | [hall-spheres scalar-0t-2](hall-spheres/scalar-0t-2.json) |
| releaseMs | 3.590 | [F5 scalar-6t-3](F5/scalar-6t-3.json) |
| releaseColliderMs | 3.095 | [F5 scalar-6t-3](F5/scalar-6t-3.json) |
| queueDisconnectedMs | 2.940 | [hall-roof scalar-0t-2](hall-roof/scalar-0t-2.json) |
| releasePrepareMs | 2.830 | [hall-spheres simd-0t-3](hall-spheres/simd-0t-3.json) |
| returnColliderMs | 1.975 | [F1 simd-0t-3](F1/simd-0t-3.json) |
| formationMs | 1.750 | [F4 simd-0t-3](F4/simd-0t-3.json) |
| applyMs | 1.585 | [F4 simd-0t-3](F4/simd-0t-3.json) |
| impactBodyTransferMs | 0.635 | [F6 scalar-6t-3](F6/scalar-6t-3.json) |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 2](F4/simd-6t-2.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 3](F4/simd-6t-3.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 2](hall-spheres/simd-6t-2.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 3](hall-spheres/simd-6t-3.json) | 2 → 2 | 0 | 1800 → 1800 | 50.3209 % → 28.5697 % | 1800 → 1800 | 50.3209 % → 28.5697 % | 23.2952 % → 3.4794 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 1](hall-roof/simd-6t-1.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 2](hall-roof/simd-6t-2.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |
| [hall-roof Basis](../base-rx/hall-roof/simd-6t-1.json) → [Lauf 3](hall-roof/simd-6t-3.json) | 15 → 82 | 67 | 240 → 240 | 0.0005 % → 0.0005 % | 240 → 240 | 0.0005 % → 0.0005 % | 0.0196 % → 0.0169 % |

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
