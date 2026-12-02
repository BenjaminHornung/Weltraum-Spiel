# Auswertung der sichtbaren Chrome-Läufe

6/120 Pflichtläufe mit Rohdaten. Ein zusätzlicher Hallendachlauf dient dem Bewegungsvergleich.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F4 | simd-6t | [1](F4/simd-6t-1.json), [2](F4/simd-6t-2.json), [3](F4/simd-6t-3.json) | 4143 | 16.265 | 2.614 | 0 | PASS, PASS, PASS | PASS / 6000 | PASS / 2448 | 28.632 | PASS |
| hall-spheres | simd-6t | [1](hall-spheres/simd-6t-1.json), [2](hall-spheres/simd-6t-2.json), [3](hall-spheres/simd-6t-3.json) | 5400 | 17.265 | 8.226 | 1 | FAIL, PASS, PASS | PASS / 6000 | PASS / 402 | 24.022 | PASS |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| hall-spheres simd-6t-1 | 1 | 17.265 | [JSON](hall-spheres/simd-6t-1.json) | [Gzip](hall-spheres/simd-6t-1.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 1 | 17.265 | 15.985 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 1](F4/simd-6t-1.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 2](F4/simd-6t-2.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [F4 Basis](../base-rx/F4/simd-6t-1.json) → [Lauf 3](F4/simd-6t-3.json) | 49 → 110 | 61 | 900 → 900 | 14.7266 % → 18.3045 % | 1111 → 1381 | 14.7266 % → 22.4404 % | 0.9872 % → 1.4178 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 1](hall-spheres/simd-6t-1.json) | 2 → 3 | 1 | 1800 → 1800 | 50.3209 % → 62.3082 % | 1800 → 1800 | 50.3209 % → 62.3082 % | 23.2952 % → 14.9312 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 2](hall-spheres/simd-6t-2.json) | 2 → 3 | 1 | 1800 → 1800 | 50.3209 % → 62.3082 % | 1800 → 1800 | 50.3209 % → 62.3082 % | 23.2952 % → 14.9312 % |
| [hall-spheres Basis](../base-rx/hall-spheres/simd-6t-1.json) → [Lauf 3](hall-spheres/simd-6t-3.json) | 2 → 3 | 1 | 1800 → 1800 | 50.3209 % → 62.3082 % | 1800 → 1800 | 50.3209 % → 62.3082 % | 23.2952 % → 14.9312 % |

## Beginn und Abarbeitung der Wirkung

| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |
|---|---:|---:|---:|---:|---:|---:|
| [F4 simd-6t-1](F4/simd-6t-1.json) | 30 | 30 | 100 | 110 | – | 0 |
| [F4 simd-6t-2](F4/simd-6t-2.json) | 30 | 30 | 100 | 110 | – | 0 |
| [F4 simd-6t-3](F4/simd-6t-3.json) | 30 | 30 | 100 | 110 | – | 0 |
| [hall-spheres simd-6t-1](hall-spheres/simd-6t-1.json) | 1 | 1 | 3 | 3 | – | 39 |
| [hall-spheres simd-6t-2](hall-spheres/simd-6t-2.json) | 1 | 1 | 3 | 3 | – | 39 |
| [hall-spheres simd-6t-3](hall-spheres/simd-6t-3.json) | 1 | 1 | 3 | 3 | – | 39 |

## Fehlende Pflichtläufe

- F1: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- F2: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- F3: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- F4: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3
- F5: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- F6: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- hall-spheres: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3
- hall-roof-cuts: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- sphere-burst: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
- haufen800: scalar-0t-1, scalar-0t-2, scalar-0t-3, simd-0t-1, simd-0t-2, simd-0t-3, scalar-6t-1, scalar-6t-2, scalar-6t-3, simd-6t-1, simd-6t-2, simd-6t-3
