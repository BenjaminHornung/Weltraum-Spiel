# Dauereingriff, Bruch und Freigabe

Arbeitsbasis für Punkte 1, 2 und 8 ist `9aa0f08d`. Die unabhängige Gegenprüfung im Auftragsarchiv stammt vom dort bezeichneten 2.3c-Paket.

## Reproduktion

Alle folgenden CLI-Fälle verwenden Seed 17845293, 6 ms Arbeitsbudget und acht Zellen als Partikelschwelle. Die Halle hat 240 Plätze für wache Körper. Die Einzelplatzregression setzt genau einen Platz. Der separate Budgettest setzt 1,25 ms. Der Initialschnitt mit 1.152 Zellen passt in diesen Schritt, während die spätere Übergabe an mehrere Kindkörper über 1.250 Arbeitseinheiten benötigt.

| Fall im nativen Programm `sprengplatz` | Eingabe ab Schritt 1 im Modus `probe` |
|---|---|
| `halle`, `platte`, `turm` | Stützen oder Turmsockel entfernen. `firstMovingStep` ist der erste Schritt mit einem bewegten Rapier-Körper. |
| `hall-continuous` | Hallenstützen entfernen, dann die 240 wirksamen Bodenschnitte aus `wasm_audit.mjs` einreichen. |
| `hall-empty-commands` | Gleiche Abfolge, aber alle 240 Schnitte bei y=64. |
| `hall-impact-pressure` | Ab Schritt 80 bis einschließlich 361 denselben Boden schneiden. |
| `hall-roof-cuts` | 600 Schritte mit je einem Schnitt. In 28 Schnitten eine Dachreihe in x-Richtung bearbeiten, zuerst bei y=34, dann bei y=38. Nächste Reihe acht Zellen weiter in z-Richtung. Die vier Zellen breiten Streifen zwischen den Reihen bleiben als Stücke erhalten. |
| `hall-spheres` | In 1.200 Schritten alle zehn Schritte eine Kugel mit Radius fünf und Impuls 2 auf das Dach setzen. Die 120 Mittelpunkte bilden ein Raster von 12 × 10 bei y=37. Es folgen 600 Schritte ohne Eingabe. Eingabe und Nachlauf werden getrennt ausgewertet. |

`engine/hestia-core/tests/continuous_damage.rs` überprüft den vollständigen Hallendachkörper, die tatsächlichen Nachfolger beim Aufprall, die Einzelplatzübergabe und beide Bilanzen. Der bestehende Hallen-/Turmtest prüft das Arbeitsbudget jetzt in jedem Schritt bis zum Schaden an Gebäude und Boden.

## Ursache im Ausgangsstand

Jede wirksame Entfernung verwarf beide Suchzustände, die Vorbereitung des großen Colliders und alle wartenden Teile. Eine Freigabe war im selben Schritt wie eine Entfernung gesperrt. Selbst ein wirkungsloser Befehl blockierte das Einreihen des Geländeschadens aus einem Rapier-Kontakt.

Im archivierten skalaren Kontrolllauf belegte die Standprüfung rund 17 Schritte am bereits abgetrennten Dach. Die Zusammenhangssuche war in Schritt 25 noch aktiv. Im skalaren Rohbericht `scalar-hall-continuous-real-1-summary.json` steht 294 als erster Körperschritt, im Auftrag 293. Der Vergleich verwendet die Schrittindizes der Rohberichte.

| Archivierter skalarer Fall, Lauf 1 | Erster Körper | Erster Bruch mit mehreren Körpern | Erste Rückführung | Archivierter Endhash |
|---|---:|---:|---:|---|
| Kontrolle | 50 | 139 | 245 | `1ab63e866480c911` |
| 240 Fernschnitte | 294 | 383 | 504 | `0df024b43c314ffb` |
| 240 leere Befehle | 50 | 135 | 305 | `3df8469f0ad26ea4` |
| Schnitte während des Aufpralls | 50 | 393 | 505 | `3afcf86de57b5750` |
| Ein Körperplatz | 50 | – | 183 | `7eb869eeb4e307e0` |

Alle fünf Archivberichte melden eine gültige Bilanz. Beim Körperlimit eins zählen sie 24 überzählige Fragmente als Partikel. Der alte Zähler für mehrere Kindkörper erfasst diese Übergabe nicht.

## Erste native Gegenprobe im integrierten Baum

Vor der zweiten Korrektur der Kugelfolge bewegten sich Halle, Platte und Turm in Schritt 15, 14 und 9. Die 240 Fernschnitte änderten die Hallenfreigabe um null Schritte. Bei 600 Dachschnitten bewegten sich erstmals in Schritt 227 Körper, die erste Rückführung fand in Schritt 592 statt. In der Spitze gab es 118 Körper. Alle Zell- und Massenbilanzen stimmten. Die schlechtesten 60 aufeinanderfolgenden Schritte im ersten Dachschnittlauf benötigten durchschnittlich 9,068 ms. Diese native Entwicklungsdiagnose erfasste die Fremdlast nicht.

Der erste Kugellauf belegte eine weitere Blockade. Nach 120 Treffern und 1.200 Schritten waren 57.737 Zellen entfernt, aber kein Körper entstanden. Die Standprüfung verbrauchte im letzten Schritt 6.000 Einheiten. Die Bildung der neuen Fugen wartete hinter der laufenden Prüfung des ersten Lochs. Beide Wiederholungen endeten mit dem Hash `a1697d378605c071`.

In diesem Zwischenstand meldete der native Einzelplatztest in Schritt 104 den Abgang des Dachs mit 100.352 Zellen. Ein neuer Körper übernahm 6.584 Zellen, die Partikel übernahmen 93.768 Zellen. Bei 1,25 ms Arbeitsbudget bildeten sich in Schritt 251 insgesamt 25 Kindkörper mit 100.351 Zellen und ein Chip. Kein Schritt überschritt sein Budget. Die Endhashes an der jeweiligen Übergabe waren `897f0b27e626dcde` und `fcaa2d56b2bd7f3b`.

## Kugelfolge mit laufender Freigabe

Nach Priorisierung des neuen lokalen Bruchs bewegte sich der erste Körper in Schritt 2. Die erste Rückführung fand in Schritt 136 statt. Bei Ende der Eingabe in Schritt 1.200 hatte der Kern 182 von 195 Spieler- und Aufprallplänen abgeschlossen. Die 13 übrigen Pläne standen in der Warteschlange. Es gab 336 Körper. Nach 600 weiteren Schritten waren alle 228 inzwischen angenommenen Pläne abgeschlossen. Zusammenhangssuche, Freigabe und Aufprallwarteschlange waren leer. Ein Körper war noch wach. Der Endhash war `411373f7bfc4eb9c`.

Schritt 1.118 benötigte in der instrumentierten Entwicklungsprobe 51,05 ms. Davon entfielen 24,96 ms auf das Sammeln und Sortieren der Startzellen sowie 13,45 ms auf das Einreihen der gefundenen Teilstücke. Das Prüfen betroffener Warteschlangeneinträge machte davon 6,66 ms aus. Das z/y/x-geordnete Auslesen dichter Startzellen aus einer Bitmenge und ein Index der entfernten Zellen behielten den Endhash in zwei Wiederholungen bei. Der Startlistenaufbau in Schritt 1.118 sank auf 10,92 bzw. 10,19 ms. Bei den entfernten Koordinaten war die vollständige Historie nötig. Ihr Weglassen hatte den Ablauf bereits in Schritt 252 verändert.

Die schlechteste Sekunde der instrumentierten Probe lag in den Schritten 242–301 bei durchschnittlich 15,98 ms. Rapier allein benötigte davon 14,09 ms, bei 6,28 weltweiten Physikteilschritten im Mittel. Die versuchsweise Freigabe eines neuen Körpers alle acht Schritte unter hoher Bewegungslast ergab 18,00 und 17,60 ms in der schlechtesten Sekunde. Diese Taktregel wurde verworfen.

## Vergleich der nativen Zwischenstände

Jede Zeile enthält einen vollständigen Lauf der gleichen 120 Kugeln über 1.800 Schritte. „60 Schritte“ ist das teuerste gleitende Fenster aus 60 aufeinanderfolgenden Schritten. Die Fremdlast wurde hier nicht mitgemessen. Die Spalten zu Startlisten und Warteschlange zeigen jeweils das einzelne Maximum, das in unterschiedlichen Schritten liegen kann.

| Prüfstand | Längster Schritt, ms | 60 Schritte, Mittel in ms | Max. Startliste / Warteschlange / Invalidierung, ms | Schritte >25 ms | Endhash |
|---|---:|---:|---|---:|---|
| Instrumentierte Ausgangsprobe | 51,05 | 15,98 | 25,85 / 13,45 / 6,66 | 15 | `411373f7bfc4eb9c` |
| Dichte Startliste und Zellindex, vollständige Schnittmenge | 29,35 | 14,97 | 11,49 / 10,10 / 5,14 | 4 | `411373f7bfc4eb9c` |
| Versuchsweise getaktete Freigabe plus Erhalt des Elternplatzes | 39,39 | 18,00 | 11,98 / 8,69 / 7,13 | 11 | `40f1df3afa163db2` |
| Nur der wache Elternkörper gibt seinen Platz an das größte Kind weiter | 25,64 | 14,74 | 13,46 / 9,95 / 4,69 | 1 | `1a8b16f5d9daf34b` |
| Dazu direkte Boxprüfung für kleine Teile | 21,05 | 14,08 | 11,98 / 7,43 / 2,71 | 0 | `1a8b16f5d9daf34b` |

Beim globalen Aufwecken kann Rapier nach der Körperzulassung über 240 wache Körper kommen. In der instrumentierten Ausgangsprobe stieg die Zahl in Schritt 1.613 von 87 vor dem Solver auf 278 danach. In keinem Schritt mit neuer Freigabe waren schon vor dem Solver über 240 Körper wach. Die Korrektur des Elternplatzes greift beim Bruch in diesem Zustand. In den letzten beiden Tabellenzeilen blieb 110-mal ein Kind des ersetzten wachen Körpers erhalten. Beide Läufe übergaben insgesamt 75.209 Fragmentzellen, davon 29.905 an Partikel. Die Zell- und Massenbilanz stimmte auf jedem Schritt.

[NATIVE-DAUER-AB.zip](NATIVE-DAUER-AB.zip) enthält zwölf unveränderte native Rohdateien und ein Manifest mit Dateilängen und SHA-256. Alle zwölf Archivdateien wurden nach dem Packen gegen das Manifest geprüft. Das Archiv hat 3.626.922 Bytes und SHA-256 `400aa41f97bd47fa81f9ba1c1865ac1a134dae08b833079d0a5d2758acf123ae`.

## Drehbewegung und Kollisionsprüfung

Rapier berechnet `max_extent()` bei Voxelkörpern aus der Bounding Sphere des Chunk-Baums. Ein Parry-Chunk umfasst 8 × 8 × 8 Zellen. In einem teilweise belegten Chunk liegen Teile dieser Hülle im leeren Raum. Für den Weg einer rotierenden Oberfläche verwendet der Kern nun den Abstand vom tatsächlichen lokalen Massenschwerpunkt zur fernsten Ecke der belegten Voxelbox. Bei einer Drehung bleibt dieser Abstand erhalten. Die Vorhersage berücksichtigt weiterhin Translation und Drehung sowie die bisherige Grenze einer halben Zelle.

Mit vollständiger Schnittmenge, Erhalt des wachen Elternplatzes und direkter Boxprüfung benötigte die Kugelfolge 6.080 Physikteilschritte. Mit dem Radius der belegten Box waren es 3.412. Die beiden nativen Läufe endeten mit dem Hash `63ce09bc25ee1e4d`. Kein Schritt lag über 25 ms. Die schlechteste Sekunde lag bei 11,05 bzw. 11,18 ms. Im ersten Lauf entfielen in den Schritten 248–307 von durchschnittlich 11,05 ms insgesamt 10,54 ms auf die Physik. Die geforderten 8 ms wurden in dieser Entwicklungsdiagnose überschritten.

Mit diesem Radius bewegte sich das erste Stück in Schritt 2. Die erste Rückführung fand in Schritt 164 statt. Am Eingabeende in Schritt 1.200 gab es 244 Körper und insgesamt 48 Rückführungen. Der Kern hatte 137 von 208 angenommenen Frakturplänen abgeschlossen. In Schritt 1.800 waren 218 von 222 Plänen abgeschlossen. Vier Pläne, vier Teile zur Freigabe und eine Zusammenhangssuche waren noch offen. Zu diesem Zeitpunkt waren 241 der 242 Körper wach. Die Bilanz und das Arbeitsbudget stimmten auf jedem Schritt.

### Nachlauf bis zur Ruhe

Ein separater Prüfläufer verwendete die fertige Release-Rlib mit SHA-256 `7a171898af5d91cecdec13e9560d9f1b380d50643519a849af71fcd1a6ad3250`. Nach denselben 120 Eingriffen bestätigte er den Hash `63ce09bc25ee1e4d` in Schritt 1.800. In Schritt 1.963 waren die vier Wartestände erstmals gleichzeitig leer. Spätere Bewegungen lösten weitere Arbeit aus. Ab Schritt 5.982 blieben alle vier leer. Der letzte wache Körper schlief nach Schritt 6.435. In Schritt **6.524** waren alle 203 verbliebenen Körper eingeschlafen und 60 aufeinanderfolgende Ruheschritte erreicht. Der Endhash war `7c0cbeead18da9d7`. Alle 223 angenommenen Frakturpläne waren abgeschlossen. Insgesamt gab es 118 Körperrückführungen.

Am Ende verteilten sich die 147.584 Ausgangszellen auf 53.071 Geländezellen, 10.582 Körperzellen, 32.794 Partikelzellen und 51.137 entfernte Zellen. Die Summe der entsprechenden Massen betrug exakt 556.650 kg. Der Prüfer bestätigte beide Bilanzen und das Einheitenbudget in allen 6.524 Schritten.

[NATIVE-DAUER-NACHLAUF.zip](NATIVE-DAUER-NACHLAUF.zip) enthält die vollständige Schrittfolge als TSV, das Ergebnisprotokoll, den Prüfläufer, das Linkskript und den Hash der Release-Rlib. Alle fünf Dateien wurden nach dem Packen gegen das SHA-256-Manifest geprüft. Archivgröße 57.374 Bytes, SHA-256 `87cda3043f45f5b94294d53054cda6a14bd3c7bc1c57af76cf7ce00e23aecda3`.

Die bestehende Tiefenmessung zeigte im Vergleich 2,455 bzw. 2,271 m. Sie erfasst neben echten Kontaktabständen auch den senkrechten Abstand einer Körperecke zur Bodenoberkante, wenn dieselbe x/z-Spalte oben eine belegte Bodenzelle hat.

### Bodenspur

Zwei native Diagnoseläufe reproduzierten beide Spitzen. Das Programm suchte die tatsächlich tiefste Materialecke in allen Rapier-Teilschritten des jeweiligen Spitzenschritts. Ein zweites Replay verfolgte dieselbe Materialzelle und Ecke ab Entstehung. Das Hallengelände beginnt bei z=0. Beide Ecken fielen außerhalb dieses Randes. Beim späteren Spitzenwert lagen sie unter einer belegten Bodenspalte.

| Radius | Körper und Materialzelle | Durchgang durch y=0,25 / 0,125 / 0 m | Lage der gesamten Körperhülle am Spitzenwert | Gemeldete Tiefe / Rapier-Kontakttiefe |
|---|---|---|---|---|
| Chunk | Körper 80 (zuvor 4), Zelle [29,41,8], Ecke 2 | Schritte 90 / 93 / 96, jeweils bei x=20, z=−4 | Schritt 147, y=−2,205 bis −1,084 m | 2,454939 m / 0 m |
| Belegte Voxelbox | Körper 258, Zelle [135,41,14], Ecke 2 | Schritte 329 / 330 / 331, jeweils bei x=142, z=−7 | Schritt 362, y=−2,099 bis −1,013 m | 2,271125 m / 0 m |

Sowohl die Geländedaten als auch die tatsächlichen statischen Rapier-Collider waren an allen sechs Durchgängen in beiden Bodenschichten leer. Keine der beiden Ecken wurde bei einem Teilschritt innerhalb einer belegten Bodenvoxelzelle gemessen. Am Spitzenwert lag der ganze Körper bereits unterhalb der Bodenunterkante. Die Zahlen erklären die beiden größten Spitzen dieser Kugelfolge. Der vollständige Tiefenwert bleibt im Schrittbericht erhalten.

### Weitere Teilschritte

Für den Lauf mit belegter Voxelbox stimmte die unabhängig rekonstruierte Anforderung in allen 225 Teilschrittentscheidungen des teuersten 60-Schritte-Fensters mit dem produktiven Wert überein. Das Programm prüfte für überlappende Körperpaare deren Relativbewegung. Eine zweite Rechnung nutzte bei nachweislich geschlossener ebener Bodenfläche nur die maximale Normalbewegung und ließ Hindernisse sowie offene Randzellen beim ursprünglichen Wert. Beide Prüfungen senkten die weltweite Anforderung in **0 von 225** Entscheidungen. Weitere Arbeit an der 8-ms-Grenze erfordert eine Messung innerhalb des Rapier-Solvers oder eine getrennte Untersuchung von Teilschritten pro physisch unabhängiger Körpergruppe.

[NATIVE-DAUER-WINKEL.zip](NATIVE-DAUER-WINKEL.zip) enthält beide Rohberichte, die vollständige Bodenspur einschließlich der 225 Vergleichsrechnungen, den Diagnosequelltext und die Reproduktionsschritte. Alle fünf Dateien wurden nach dem Packen gegen das SHA-256-Manifest geprüft. Archivgröße 729.798 Bytes, SHA-256 `94d2507a3b689097b70f96d395809d2352b5a91afca70677b88dc77d4bfedda4`.
