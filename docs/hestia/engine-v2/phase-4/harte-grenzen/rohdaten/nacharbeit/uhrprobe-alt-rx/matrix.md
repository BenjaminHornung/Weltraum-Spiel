# Auswertung der sichtbaren Chrome-Läufe

2/2 Bezugsläufe mit Rohdaten.
Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei 2 von 2 Läufen wurde der Wert von 15 Prozent überschritten.

| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| F4 | simd-0t | [1](F4/simd-0t-1.json) | 1383 | 14.120 | 6.581 | 0 | – | PASS / 6000 | PASS / 816 | 30.140 (>15 %) | – |
| hall-spheres | simd-0t | [1](hall-spheres/simd-0t-1.json) | 1800 | 22.900 | 15.397 | 32 | – | PASS / 6000 | PASS / 363 | 38.885 (>15 %) | – |

## G7 · Serielle Vergleichsläufe und Haufen-Uhrläufe

Der rechnerische Faktor ist min(1, 1000 ms / größte 60er-Summe Kernzeit). Er schätzt die Zeitdehnung allein aus der Kernzeit der gemessenen Schritte.
Die seriellen Fälle und Haufen 800 verwenden die tatsächliche 60-Hz-Produkt-Uhr. Die gemessene Zeitdehnung beruht auf vollen einsekündigen Worker-Fenstern.

| Fall und Lauf | Langschritte | Rechnerischer Faktor | Produkt-Uhr min. / Mittel / volle Sekunden unter 60 Schritten | Fremdlastmax. |
|---|---:|---:|---|---|
| [F4 simd-0t-1](F4/simd-0t-1.json) | 0 | 1.000 | 0.983 / 0.999 / 2 von 23 | 30.140 % (>15 %) |
| [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) | 32 | 1.000 | 0.833 / 0.984 / 8 von 30 | 38.885 % (>15 %) |

### Laufende F4-Uhr bis zum Ruhekriterium

Der feste Vergleichshash liegt bei Schritt 900. Danach wird bei einer 30er-Grenze ohne wache Körper und ohne Freigabewarteschlange oder bei Erreichen von Schritt 3.600 ein zweiter Hash angefordert. Das tatsächliche Antwortfenster des Workers kann zwischen Wiederholungen um Schritte variieren. Der feste Hash bleibt vergleichbar.

| Bauart und Wiederholung | Ruhe-Grenze / erreicht | Hash angefordert nach | Tatsächlich gehashter Endschritt | Zusatzschritte | Zusätzliche Wandzeit (ms) |
|---|---|---:|---:|---:|---:|
| [simd-0t-1](F4/simd-0t-1.json) | 1380 / ja | 1382 | 1383 | 483 | 8070.485 |

## Langschritte über 16,7 ms

| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |
|---|---:|---:|---|---|
| hall-spheres simd-0t-1 | 32 | 22.900 | [JSON](hall-spheres/simd-0t-1.json) | [Gzip](hall-spheres/simd-0t-1.steps.json.gz) |

### Größte ausgewiesene Teilzeit je Langschritt

Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.

| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |
|---|---:|---:|---:|
| physicsStepMs | 32 | 22.900 | 20.260 |

### Phasenmaxima außerhalb der Physik

Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.

| Phase | Maximum (ms) | Lauf |
|---|---:|---|
| returnMs | 13.370 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| damageMs | 10.335 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| connectivityMs | 10.300 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| stabilityMs | 6.725 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| searchSetupMs | 6.355 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| directEditsMs | 3.455 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| invalidateReleasesMs | 3.180 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| rapierTransferMs | 3.140 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| generateMs | 3.015 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| releaseMs | 2.840 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| queueDisconnectedMs | 2.345 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| releaseColliderMs | 2.270 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| formationMs | 1.875 | [hall-spheres simd-0t-1](hall-spheres/simd-0t-1.json) |
| applyMs | 1.470 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| releasePrepareMs | 1.385 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| impactBodyPlanningMs | 0.860 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| returnColliderMs | 0.670 | [F4 simd-0t-1](F4/simd-0t-1.json) |
| impactBodyTransferMs | 0.415 | [F4 simd-0t-1](F4/simd-0t-1.json) |

## Arbeitseinheiten für Rückführungskollider

Geprüft wurden 3183 Schritte in 2 Läufen. 0 Schritte verletzten die Regel `Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: 650. Die Zähler umfassen Blockformen und Nähte.

| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |
|---|---:|---:|---:|---:|---:|---:|---:|
| F4 | 1383 | 64 | 188 | 188 | 122200 | 1463754 | 3978069 |
| hall-spheres | 1800 | 93 | 93 | 93 | 60450 | 193669 | 9105459 |

## Zeitrest nach Abzug der Rapier-Zeit

Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.

| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |
|---|---:|---:|---:|---:|---:|---|---|
| Pflichtläufe | 3183 | 0 | 13.485 | 13.500 | 0.015 | returnMs (13.370 ms) | [F4 simd-0t-1](F4/simd-0t-1.json), Schritt 1378 |

## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus

| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |
|---|---|---:|---|---|---|---|---|
