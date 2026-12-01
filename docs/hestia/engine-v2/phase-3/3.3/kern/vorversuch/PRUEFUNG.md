# Stadtszene und Spielkisten

Der Rust-Import liest den HCIT-v1-Block S01 mit 512 × 128 × 512 möglichen Rasterzellen bei 0,125 m Zellkante. 2.946.022 Zellen sind belegt. Alle sieben gelieferten Stoff-IDs und alle 286 Gruppen bleiben als Eigenschaften erhalten. Der Reader weist unter anderem unvollständige Dateien, überlappende Läufe und unbelegte Gruppen- oder Material-IDs zurück.

Die Ladeprüfung verfolgt Flächennachbarschaften bis zur Bodenebene. Sie besteht für den gesamten Block sowie für die separat aus dem Lieferarchiv konvertierten 14 Gebäudemodelle und 11 Props. Eine Testzelle mit ausschließlich diagonaler Verbindung zum Boden wird abgewiesen. Die mechanische Standfestigkeit der Gebäude wurde nicht bestimmt.

Zwei offene Spielkisten aus jeweils 41 Zellen stehen anfangs in Kontakt. Der Kern erzeugt sie mit dem Spielmaterial `Holz`. Eine einmalige seitliche Eingabe bewegt die obere Kiste. Beide Körper verwenden dieselbe lokale Spielfläche und behalten ihre Geometrie, wenn Rapier sie schlafen legt. Der Browser erhält lokale Zellen und Posen aus der Simulation.

| Node/WASM auf dem Buildrechner | Scalar | SIMD |
|---|---:|---:|
| Gekippte Kisten | 1 von 2 | 1 von 2 |
| Schritte mit Bewegung | 39 | 39 |
| Schritte bis zur Ruhe | 66 | 66 |
| Als Partikel abgegebene Zellen | 0 von 82 | 0 von 82 |
| 95. Perzentil der Kernschrittzeit im protokollierten Lauf | 0,414 ms | 0,351 ms |

Je WASM-Variante erzeugten zwei Durchläufe dieselbe Folge von Posen. Die Gleitkommafolgen von Scalar und SIMD unterscheiden sich. Die Rohwerte, Varianten-SHA-256 und Pose-Hashes stehen in [stadt.ndjson](stadt.ndjson). Die Zeitmessung umfasst `World::step()` auf der CPU. Browser und GPU haben eigene Messungen.

Der Prüfbefehl vom Repository-Stamm ist `node engine/hestia-core/wasm-city.mjs`. Ein optionales Verzeichnis mit den 25 einzeln konvertierten HCIT-Dateien prüft alle Einzelvarianten mit. Die drei nativen Cargo-Testfilter heißen `voxel_scene`, `toy_container` und `city_material_ids`.

Die 3.2-Wüste erreicht mit beiden neuen WASM-Dateien denselben Anfangszustand wie zuvor (`0ca8b2ab8fec1525`). Auch ihre jeweiligen Endhashes stimmen überein, Scalar `89b7dc4ab4845b3e` und SIMD `eb2555f9b0e92f2a`. Die kleine Heightfield-Probe behält die beiden Zustände `a319495cf568ba13` und `323d38e9e0723a8a` in beiden Varianten. Die ursprüngliche Negativkontrolle für Material-ID 9 schlug zunächst fehl, da 3.3 dieser ID ein Spielmaterial zuordnet. Die aktualisierte Kontrolle prüft die unregistrierte ID 255. [Wüste](wueste.ndjson) · [Heightfield](heightfield.ndjson)
