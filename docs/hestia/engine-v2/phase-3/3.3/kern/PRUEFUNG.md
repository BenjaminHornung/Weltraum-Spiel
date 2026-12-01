# Stadtszene und Containerstapel

Der Rust-Import liest den HCIT-v1-Block S01 mit 512 × 128 × 512 möglichen Rasterzellen bei 0,125 m Zellkante. 2.946.022 Zellen sind belegt. Alle sieben gelieferten Stoff-IDs und alle 286 Gruppen bleiben als Eigenschaften erhalten. Der Reader weist unter anderem unvollständige Dateien, überlappende Läufe und unbelegte Gruppen- oder Material-IDs zurück.

Die Zusammenhangsprüfung verfolgt Flächennachbarschaften bis zur Bodenebene. Sie besteht für den gesamten Block sowie für die separat aus dem Lieferarchiv konvertierten 14 Gebäudemodelle und 11 Props. Eine Testzelle mit ausschließlich diagonaler Verbindung zum Boden wird abgewiesen.

**Standregel der gesamten Stadt: FAIL.** Die Route prüft beim Laden zusätzlich den vollständigen intakten S01-Block mit der mechanischen Anfangsprüfung des Spielkerns aus 2.3d. Sie verwendet den Standard-Seed und die Materialnamen des Imports. Die einzige als `terrain` ausgewiesene Gruppe ist Erde. Sie erhält das bestehende Kernprofil für festen Boden. Das Ergebnis gilt für diese Spielwerte. Die Geometrievorschau und der unabhängige P03-Versuch bleiben bedienbar. Die 25 Einzelvarianten wurden ausschließlich auf Bodenverbindung geprüft.

Für den unveränderten S01-Block gilt **Bodenverbindung PASS; mechanische Standregel 2.3d NICHT GEPRÜFT**. Das Liefermanifest kennzeichnet Gruppe 1 mit der Rolle `terrain`. Diese Zuordnung liefert für sich kein Ergebnis der mechanischen Standprüfung.

Die Stadtroute verwendet den gelieferten Containerstapel P03. Der Kern liest alle fünf Gruppen aus dem HCIT-Payload. Jede Gruppe enthält 14.848 Voxel. Der native Regressionstest rekonstruiert aus den veröffentlichten lokalen Koordinaten und Anfangsposen alle 74.240 Zellpositionen und vergleicht ihre Stoff-IDs mit der Quelle.

Rapier simuliert jede Gruppe als einen starren Körper mit einer rechteckigen Hüllbox und gleicher fiktiver Spielmasse. Die Darstellung verwendet die originalen besetzten Voxel. Der Maßstab beträgt durchgängig 0,125 m pro Zelle. Der flache Sockel liegt auf dem geprüften P03-Fußabdruck. Der umliegende Boden liegt zwei Zellen tiefer. Der Spielbefehl startet für alle Gruppen dieselbe seitliche und rollende Bewegung. Kontakte und Posen berechnet Rapier mit 60 festen Schritten pro Simulationssekunde. Die starren Körper bleiben vollständig erhalten, Partikelbildung ist in diesem Spielmodus ausgeschlossen.

Die Endlagen werden anhand der lokalen Hochachse geprüft. Ein Container zählt als dauerhaft gekippt, wenn deren Y-Komponente in Ruhe unter 0,3 liegt. Die maximale Neigung während der Bewegung und die genaue Zahl der Schritte stehen getrennt im [abschließenden Kernlauf](standregel/wasm-city.ndjson). Die Schrittzeit erfasst ausschließlich den Kern auf der CPU. Browser und GPU haben eigene Messungen.

| P03 im finalen WASM, zwei Durchläufe je Variante | Scalar | SIMD |
|---|---:|---:|
| Dauerhaft gekippt | 0 von 5 | 0 von 5 |
| Maximale beobachtete Neigung | 12,106° | 12,105° |
| Schritte mit Bewegung | 173 | 156 |
| Schritte bis alle fünf Körper schlafen | 208 | 189 |
| 95. Perzentil der Kernschrittzeit im protokollierten Lauf | 0,102 ms | 0,084 ms |

Der Schubs bewegt den Stapel. Alle fünf Container kommen wieder aufrecht zur Ruhe. Die Wiederholungen lieferten innerhalb jeder WASM-Variante identische Posefolgen. Die beiden Varianten erreichen den Ruhezustand zu unterschiedlichen Schritten.

Der [Vorversuch mit zwei kleinen Spielkisten](vorversuch/PRUEFUNG.md) bleibt separat erhalten.

Der Abschlusslauf mit der zusätzlichen Standprüfung bestand alle 50 Bibliothekstests und drei Integrationstests. Bei den vier bestehenden Wiederholungsfällen stimmten alle acht Endprüfsummen mit dem Integrationsstand überein. Scalar und SIMD lieferten für die unveränderte Stadt jeweils `standingRulePassed: false`. Der Browsertest verlangt daher den sichtbaren Vorschauhinweis. [Nativer Lauf](standregel/native.txt) · [Scalar-Replays](standregel/replay-scalar.ndjson) · [SIMD-Replays](standregel/replay-simd.ndjson) · [Erster Abnahmelauf der Standregel](standregel/erstlauf.txt)

Der Prüfbefehl vom Repository-Stamm ist `node engine/hestia-core/wasm-city.mjs`. Ein optionales Verzeichnis mit den 25 einzeln konvertierten HCIT-Dateien prüft alle Einzelvarianten mit. Die drei nativen Cargo-Testfilter heißen `voxel_scene`, `toy_container` und `city_material_ids`.

Die 3.2-Wüste erreicht mit beiden neuen WASM-Dateien denselben Anfangszustand wie zuvor (`0ca8b2ab8fec1525`). Auch ihre jeweiligen Endhashes stimmen überein, Scalar `89b7dc4ab4845b3e` und SIMD `eb2555f9b0e92f2a`. Die kleine Heightfield-Probe behält die beiden Zustände `a319495cf568ba13` und `323d38e9e0723a8a` in beiden Varianten. Die ursprüngliche Negativkontrolle für Material-ID 9 schlug zunächst fehl, da 3.3 dieser ID ein Spielmaterial zuordnet. Die aktualisierte Kontrolle prüft die unregistrierte ID 255. [Wüste](wueste.ndjson) · [Heightfield](heightfield.ndjson)
