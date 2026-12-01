# Paket 2.3d · Abschlussbericht

Der Eigentümer hat Paket 2.3d fachlich abgenommen. **Sechs von acht nativen Szenarien hielten in beiden Messreihen alle Zeitvorgaben ein.** Für `hall-roof-cuts` und `hall-spheres` geht die Zeitabnahme als Ziel in das nächste Kernpaket. Bei 600 Dachschnitten dauerte der längste Schritt 37,14 bzw. 34,64 ms (Grenze 25 ms). Bei der Kugelfolge blieben alle Einzelschritte unter 25 ms. Das Mittel der schlechtesten Sekunde lag in beiden Reihen bei 13,36 ms (Ziel höchstens 8 ms). Alle acht Endhashes stimmten je Szenario zwischen den beiden Reihen überein. [Messwerte und Prüfsummen je Fall](ZEITMESSUNG.md)

Arbeitsbasis ist der veröffentlichte 2.3c-Commit `9aa0f08d5c8a394df19582b8f39a9615df6b7e21`. Der Rust-Kern, die Engine-V2-Browserquellen und die öffentlichen WASM-Dateien dieser Basis stimmen mit dem veröffentlichten 2.3c-Abschluss `788bfde04655253db3af8183764af07a1f2c89de` überein. 2.3c enthält 64 gültige Hauptläufe und vier gültige Halbtaktläufe. Die verbliebenen Zeitüberschreitungen sind im Abschlussbericht festgehalten.

Der Kandidat mit belegter Voxelbox bestand 40 native Kerntests, die 72 Referenzfälle und alle drei Integrationstests für Dauereingriffe. Der neue Test für einen gedrehten asymmetrischen Körper maß einen Rapier-Radius von 1,5233 m, einen Abstand von 0,3584 m zur entferntesten belegten Ecke und eine konservative Hülle von 0,3940 m. Beide WASM-Bauarten bestanden den Smoke und zwei Wiederholungen von Halle, Turm, Haus und zehn Kugeln. Die Wiederholungen ergaben je Fall und Bauart denselben Endhash. Bei den dokumentierten Wiederholungsläufen gab es keinen Schritt über 25 ms.

| Kandidat | SHA-256 |
|---|---|
| WASM Scalar | `524350e76a65701cda7ecfbcc001153880160aff0e8b1bb6222ce6710b7a09f1` |
| WASM SIMD | `61cc6c09f8ee9c0076264bb30bb436bd121bcd8286901596d332d361a1ea0e2e` |
| Native Diagnose-EXE | `633b14220dbfbc56fb5aaec783948bec881072ac8ccc0b8ecff3df1706856ea0` |

| Punkt | Prüffall | Beobachtung |
|---|---|---|
| 1 | Fernschnitte und Leerbefehle | Das Dach mit 100.352 Zellen wurde nativ in Schritt 15 zum Körper. Ohne weitere Befehle, mit 240 Leerbefehlen und mit 240 wirksamen fernen Schnitten war der Schritt gleich. In der Kontrolle und bei Leerbefehlen erfolgte der Aufprallbruch in Schritt 104. |
| 1 | 600 Dachschnitte und Kugeln alle zehn Schritte | Im finalen Lauf entstanden bei den Dachschnitten 88 Körper, davon maximal 59 gleichzeitig. Die erste Bewegung trat in Schritt 173 auf, die erste Rückführung in Schritt 340. Die Kugelfolge setzte bereits im zweiten Eingabeschritt Körper in Bewegung. Im separaten langen Prüflauf mit Eingabe ab Schritt 1 waren zuletzt 223 von 223 Plänen abgeschlossen. In Schritt 6.524 waren über 60 Schritte durchgehend alle Arbeitslisten leer und alle Körper ruhig. |
| 2 | Bruch an der Körpergrenze, Bruch unter engem Arbeitsbudget | Bei einem verfügbaren Platz entstand aus dem Dach ein kleinerer Körper mit 6.584 Zellen. Mit 1.250 Arbeitseinheiten pro Schritt entstanden 25 Körper. Beide Tests prüfen Zell- und Massenbilanz sowie ihre jeweiligen Grenzen. |
| 3 | Bestehende innere Fuge und Lage des Bruchmusters | Ring und Folgebruch im Kindkörper bestanden. Der Materialtest erkennt die Verschiebung um eine Zelle in Y. |
| 4 | Erneuter Schnitt nach Rückführung | Die gegenüberliegende Ecke des zurückgerasterten Schutts löste sich in Schritt 62. |
| 5 | Haus am Hang, Felsüberhang und Felsbrücke | Jeder Ausgangszustand bestand die Regel. Im Browser setzte das Entfernen der ersten Auflagergruppe jeweils eine Bewegung in Gang. Die nativen Tests prüfen erhöhte und seitlich verbundene Geländeauflagen. |
| 6 | Sechs Regel-A-Bauwerke | Die Geometrie und alle Auflager stimmen mit den sechs Referenzprüfsummen überein. Ab welchem Auflager das Bauwerk fällt, steht in der Tabelle unten. |
| 7 | Hohlturm und Massivturm | Beim Hohlturm waren beim ersten Bewegen in Schritt 30 vier Körper vorhanden. Der erste Aufprallschaden trat in Schritt 203 auf. In Schritt 206 entstanden acht Bruchstücke. Das größte verbliebene Stück mit 4.868 Zellen erreichte in Schritt 230 eine Neigung von 10°. Der massive Turm kippte zunächst als ein Körper mit 50.688 Zellen. In Schritt 173 brach er in 13 Stücke. |
| 8 | Erste Bewegung großer Körper | In beiden Zeitreihen erfolgte der Eingriff in Schritt 61. Die erste Bewegung folgte bei Halle, Platte und Turm in Schritt 75, 74 und 68. Das sind 14, 13 und 7 Schritte Verzögerung. Alle Einzelschritte blieben für diese drei Fälle unter 25 ms, alle Sekundenmittel unter 8 ms. |
| 9 | Vollprüfung der Ausgangsgeometrie und lokales Hallenloch | Die Säulenpositionen wurden so gewählt, dass die unveränderte Materialgrenze von 7 m ausreicht. Das Loch bei [80,38,64] entfernte genau 64 Zellen. Alle Dachecken blieben stehen. |
| 10 | Überhang mit kippendem Rest | Nach den ersten vier Zellen erfasste die Standprüfung den Rest aus 17 Zellen. Die publizierten Teile enthielten 1, 3, 8 und 9 Zellen. |
| 11 | Gedrehte Zwölf-Voxel-Stütze unter schlafendem Balken | Die neue Rasterlage hätte mehr als 10 cm tragende Höhe verloren. Der Kern erhielt die ursprüngliche Stütze. |
| 12 | Prüfsumme und Worker-Aufzeichnung | In allen elf Browser-Bildfolgen ergab ein frischer Worker aus denselben Eingaben denselben Endhash. Der Test prüft die WASM-Prüfsumme, Befehle, Schritte und Übereinstimmung mit dem letzten Bild. |
| 13 | Kontaktvergleich und Patch-Rückbau | Unter Windows waren alle 12 Kontaktbilder mit insgesamt 45 Kontakten bitgleich. Der Rückbau beider Patches gelang mit Git auf LF-Dateien bei `core.autocrlf=false`. Der Planer bestätigte den Kontaktvergleich und beide Rückbauten auch unter Linux. |

Die unveränderte WASM-Prüfvorlage der unabhängigen Gegenprüfung lief insgesamt 20-mal, je zweimal für fünf Fälle in Scalar und SIMD. Alle zehn Paare ergaben denselben Endhash und Hash der Schrittfolge. Die Originaldaten stehen im [Prüfbericht der Gegenprobe](WASM-GEGENPROBE.md).

## Linux-Gegenprobe des Planers

Unter Linux bestanden alle 40 Kerntests und alle drei Dauereingriffstests. `compare_voxel_contacts.py` ergab vor und nach dem Parry-Patch 12 identische Kontaktbilder mit insgesamt 45 Kontakten. Der geordnete Kontaktstrom hatte auf Linux und Windows dieselbe SHA-256-Prüfsumme `d4aceead769dc87021daf53c3374bae45b154a3964310a90d1a770947dd1f784`. Der Planer konnte beide Physikpatches unter Linux zurücknehmen.

## Offene fachliche Befunde

- **Erster Aufprallbruch.** Im Kontrollfall brach das Dach erstmals in Schritt 104. Bei `hall-continuous` geschah das in Schritt 182 (78 Schritte später), bei `hall-impact-pressure` in Schritt 178 (74 Schritte später).
- **Partikelanteil bei `hall-spheres`.** 45 % der Bruchstückzellen wurden zu Partikeln. Bezogen auf alle zu Beginn vorhandenen Zellen lagen am Ende des Laufs 22 % als Partikel vor.

## Auflager der Referenzbauwerke

Der Browser entfernte ein Auflager nach dem anderen. Die Gruppen sind ab eins nummeriert. Die Tabelle nennt die Gruppe, nach deren Entfernung erstmals eine Bewegung sichtbar wurde. Frühere Gruppen waren zu diesem Zeitpunkt bereits entfernt.

| Bauwerk | Auslösendes Auflager | Eingriff in Schritt | Erste Bewegung in Schritt |
|---|---:|---:|---:|
| Halle auf vier Säulen | 2 | 4 | 11 |
| Turm | 3 | 10 | 24 |
| Zweigeschossiges Haus | 3 | 10 | 24 |
| Brücke | 3 | 9 | 21 |
| Treppenbogen | 1 | 2 | 9 |
| Überhang mit Hilfsstützen | 2 | 4 | 12 |

Die genannten Browserfolgen gehören zur SIMD-WASM mit SHA-256-Präfix `61cc6c09f8ee9c00`. [Hohlturm](bildfolgen/reference-scenes-Bildfolge-hohlturm/bildfolge.md) · [Massivturm](bildfolgen/reference-scenes-Bildfolge-turm/bildfolge.md) · [Geometrie und Standregel](BAUWERKE.md) · [Dauereingriff](DAUEREINGRIFF.md) · [Architekturvergleich und Rohdaten](ARCHITEKTUR-DAUEREINGRIFF.md) · [Risse und Rückführung](RISSE.md) · [Replay](REPLAY.md) · [Kontaktvergleich](KONTAKTVERGLEICH.md)
