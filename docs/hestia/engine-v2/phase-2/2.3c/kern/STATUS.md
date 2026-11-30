# Kernstatus 2.3c

## Vertrag · 30.11.2026

Die Exportnamen und Berichtsfelder stehen in der [Schnittstelle](../SCHNITTSTELLE.md). Haus ist Gelände 4. Der Worker kann `submit_structure_blast()` oder `submit_house_side_blast()` für den Seiteneinsturz und `submit_house_wall_hole()` für das Wandloch verwenden. `state_hash()` ist für den Abschluss eines Vergleichslaufs vorgesehen.

Die erste WASM-Fassung mit Gelände 4, Eingaben und Hash diente der Worker-Anbindung. Die erzeugten Dateien liegen für Scalar und SIMD unter `apps/weltraum-browser/public/engine-v2/`.

## Umsetzung

1. Die Vorgabe 6 entspricht 6.000 Arbeitseinheiten. Die Generierung zählt Rasterzellen, die Suche zählt Arbeitsoperationen. Die Freigabe berechnet Kosten aus Zellzahl, Collider-Blöcken und Zahl wacher Körper. Rückführung und Aufprallteilung nutzen dasselbe Schrittbudget. Unteilbare Zellenübergaben können das Budget überschreiten. `now_ms` liefert ausschließlich Profilwerte.
2. Der Energiebruch verwendet die kinetische Energie je Masse und die Schließgeschwindigkeit am Kontakt. Der Kontakt muss auch die Materialfestigkeit überschreiten. Große Körper verwenden zuerst größere Voronoi-Regionen. Spätere Aufpralle können diese Körper mit feineren Regionen weiter teilen. Der erste große Bruch wird über mehrere Schritte vorbereitet.
3. Die Standprüfung verfolgt betroffene Komponenten oberhalb der starren Fundamentschicht. Sie prüft den massengewichteten Schwerpunkt gegen die konvexe Hülle der Kontaktflächen. Bei Kippen löst sie das Fundament und trennt größere Bauteile entlang grober Materialfugen. Bei Überlänge lösen sich Voronoi-Regionen ohne Fundamentkontakt. Das Ergebnis geht über die normale Zusammenhangssuche und Freigabe.
4. Der reguläre Partikelübergang gilt für weniger als acht Zellen. Der Notausgang verlangt ein erreichtes Körperlimit. Kleine wartende Gruppen können ab 60 Schritten zu Partikeln werden, größere ab 180. Nicht platzierbare Gruppen ab acht Zellen bei der Rückführung erscheinen im Entfernungsbestand mit eigenem Rückführungszähler.

## Ruhe der Trümmer

Die Diagnose fand im Sprengplatz Körper mit kleiner Solver-Geschwindigkeit und großen Posenkorrekturen. Ein Körper hatte im selben Schritt rund 0,014 m/s lineare Geschwindigkeit und 9,3 mm Verschiebung. Seine Kontaktpaare enthielten bis zu 82 mm Überlappung mit Körpern und bis zu 14 mm mit Gelände. Die Schwankungen lagen auch bei null Zelländerungen vor.

Der Kern berücksichtigt Korrekturbewegung in Rapiers Schlafschwelle, wenn ein Körper wiederholt geringe Geschwindigkeiten und Kontakt aufweist. Kurzzeitige Kontaktunterbrechung löscht die Beobachtung verzögert. Wache Körper behalten ihre Posen und Geschwindigkeiten. Bei der Rückführung zählt der Schlafzustand jedes Körpers. Bis zu zwölf Rückführungen können sich einen Collider-Neuaufbau teilen, sofern das Arbeitsbudget reicht.

Nur geänderte Belegungsbits erzeugen Blockpakete. Der Kern zählt unterdrückte Meldungen mit unveränderter Belegung. Die Pose-Kennzahl verwendet die Verschiebung zwischen zwei Schritten und eine obere Schranke für die Rotationsbewegung an der Körperhülle.

### Abgleich mit der Arc-Vorprüfung

Die Zwischenfassung `eeba5cb4…` meldete 30 bzw. 38 Blöcke und 90 bzw. 113 Mesh-Neuaufbauten über je zehn Sekunden. Der Höchstwert pro Sekunde lag in beiden Läufen bei 14 Blöcken und 34 Meshes. In jeder Sekunde mit Blockmeldungen änderte sich die Körperliste. Die regulären StepReports nach Schritt 1.200 zeigen in beiden Läufen 240 von 242 Blockmeldungen in Schritten mit Rückführungen. Der alte Bericht enthält keine Belegungsbytes. Er kann identische Wiederholungen einzelner Blockmeldungen daher nicht nachweisen.

In fünf bzw. vier Sekunden ohne Blockmeldung änderten sich Körperposen um mehr als 1 mm zwischen zwei Schritten. Das belegt Bewegung auch ohne Mesh-Neuaufbau. Die Aggregate erlauben keine Aussage über einen periodischen Verlauf je Körper. [Browser-Rohdatenpfade](../browser/STATUS.md)

Die SIMD-Fassung mit Platte vor der Änderung der Bauwerksphysik lief in einer ungetakteten Kernprobe mit den alten Eingaben in Schritten 61 bis 1.141. Ein Bytevergleich jeder Blockmeldung mit der zuletzt gemeldeten Belegung fand null identische Meldungen. 1.186 Meldungen betrafen erneut denselben Schlüssel mit neuer Belegung. 682 Meldungen kamen in Schritten mit Rückführung. Die letzte Posenrate über 1 mm/s lag in Schritt 2.173, die letzte Blockmeldung in Schritt 2.229. In den letzten 600 der 3.541 Schritte gab es null Körperbewegung und null Blockmeldungen. Die Warteschlange war leer.

Die Haus-Eingabe in dieser Probe entfernte im ersten Schritt 1.728 Wandzellen. Die Standprüfung löste 27.952 Zellen. Der erste Körper bewegte sich in Schritt 40. Bis Schritt 360 entstanden 133 Körper.

## Fehlerproben

| Temporärer Fehler | Beobachtung |
|---|---|
| Energieprüfung ausgelassen | Der 0,5-m-Fall beschädigte den Boden. |
| Ergebnis der Standprüfung verworfen | Der Träger blieb nach Wegfall einer Stütze stehen. Der zu lange Kragarm löste sich ebenfalls nicht. |
| Arbeitsbudget aus der gemeldeten Physikreserve abgeleitet | Die Halle lieferte bei identischer Eingabe eine andere Schadensfolge. |
| Belegungsvergleich der Blockmeldungen entfernt | Ein reiner Collider-Neuaufbau wurde als Änderung behandelt. |
| Ausgleich für Kontaktkorrektur aus der Schlafschwelle entfernt | In Schritt 3.481 der zehn Kugeln bewegten sich Posen weiter. In der letzten Sekunde gab es 38 wache Körper unter der Bewegungsgrenze und eine Posenrate von bis zu 4.134 mm/s. |

`build.ps1 test` bestand nach Wiederherstellung mit 22 Tests und 72/72 Referenzfällen.

## Bauen und prüfen

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
foreach ($mode in @('test','native','wasm-scalar','wasm-simd')) {
    & $pwsh -NoProfile -File engine/hestia-core/build.ps1 $mode
}
foreach ($case in @('halle','turm','haus','repeat-sphere')) {
    & ./engine/hestia-core/target/release/sprengplatz.exe $case repeat
}
foreach ($variant in @('scalar','simd')) {
    & $node engine/hestia-core/wasm-smoke.mjs $variant
    & $node engine/hestia-core/wasm-repeat.mjs $variant
}
```

Für die getaktete native Messung nimmt `sprengplatz.exe` anstelle von `repeat` die Schrittzahl an. `wasm-calibrate.mjs simd haus 3600` und `wasm-calibrate.mjs simd repeat-sphere 3541` liefern Messdaten ohne Renderer.

## Platte auf 0,5 m hohen Stützen

Gelände 5 ist ab der Platten-Ergänzung in beiden WASM-Bauarten verfügbar. Der Messläufer kann `?engineV2=einsturz&bauwerk=platte` über die Gelände-ID 5 und den vorhandenen Auftrag `submit_structure_blast()` anbinden. Die Kamera der Halle passt zur gleichen horizontalen Lage und Abmessung der Platte.

In beiden WASM-Smokes entfernte der Eingriff 144 Stützzellen. Die Platte sank um 0,498 m und behielt als einzelner Körper alle 100.352 Zellen. Der Kern meldete null Körper- und Bodenschadenzellen, null Aufprallfragmente und eine exakte Bilanz.

```powershell
& ./engine/hestia-core/target/release/sprengplatz.exe platte 300
& $node engine/hestia-core/wasm-calibrate.mjs simd platte 300
```

## Wiederholungsnachweis vor der Platten-Ergänzung

Alle vier Fälle liefen je zweimal pro Bauart. Die Wiederholungen hatten dieselben Körper- und Partikelzahlen, Rückführungen und Endzustands-Hashes. Die Zell- und Massenbilanz war in jedem Schritt exakt. Die Tabelle zeigt den Wert je Wiederholung.

| Bauart | Fall | Endkörper | Erzeugte Körper | Aufprallfragmente | Partikelgruppen | Rückführungen | Endzustand |
|---|---|---:|---:|---:|---:|---:|---|
| Nativ | Halle | 19 | 26 | 25 | 5 | 6 | `2404a027df97abd6` |
| Nativ | Turm | 11 | 85 | 82 | 76 | 41 | `f407f1d36c504bf0` |
| Nativ | Haus | 16 | 182 | 140 | 180 | 127 | `33623531751a6485` |
| Nativ | Zehn Kugeln | 0 | 410 | 0 | 505 | 410 | `900d4b735304b4cc` |
| Scalar | Halle | 19 | 26 | 25 | 5 | 6 | `c58f0f9bf1abf728` |
| Scalar | Turm | 12 | 85 | 83 | 65 | 42 | `51cc783aa3a65a04` |
| Scalar | Haus | 17 | 218 | 144 | 236 | 147 | `1bf9bbbffaf26def` |
| Scalar | Zehn Kugeln | 0 | 400 | 0 | 526 | 400 | `03edc5c5bed0920b` |
| SIMD | Halle | 19 | 26 | 25 | 5 | 6 | `9502480b3c5c4cfc` |
| SIMD | Turm | 10 | 73 | 71 | 50 | 34 | `bd75beff71fa56d6` |
| SIMD | Haus | 8 | 185 | 124 | 254 | 134 | `d91970538d609869` |
| SIMD | Zehn Kugeln | 0 | 377 | 0 | 549 | 377 | `3fffd669e9b5897e` |

- **Aufprall.** Das Hallendach fiel rund 4,00 m am Stück. Beim ersten Bruch entstanden 25 Körper. Der Turm traf bei 90,8° mit dem Schaft auf und teilte sich zuerst in 13 Körper. In beiden Fällen enthielt der größte Körper nach der ersten Teilung weniger als ein Drittel der Ausgangszellen. Beide Böden zeigten Schäden. Der 0,5-m-Fall blieb ohne Bruch. Die WASM-Smokes bestanden.
- **Haus.** Im nativen Test blieb das unbeschädigte Haus 3.600 Schritte unverändert stehen. Das Wandloch entfernte genau 72 Zellen und erzeugte keine Körper. Nach dem Seiteneingriff löste die Standprüfung 27.952 Zellen. Der letzte neue Körper entstand in Schritt 371. Die letzte Änderung der Geländebelegung kam in Schritt 1.696.
- **Zehn Kugeln.** Die Warteschlange war in allen Bauarten leer. Von 65.232 Bruchstückzellen wurden nativ 612 (0,94 %), in Scalar 946 (1,45 %) und in SIMD 1.563 (2,40 %) direkt zu Partikeln.
- **Ruhe.** Beim Haus lag der letzte Schritt mit einer Posenrate über 1 mm/s bei 1.637 / 2.734 / 2.281 (nativ / Scalar / SIMD). Danach blieben je mindestens 600 Schritte bis zum Ende. Bei zehn Kugeln waren es 2.044 / 2.106 / 2.208. In der letzten Sekunde meldeten alle sechs Proben 0 mm/s, 0 ruhige wache Körper und 0 geänderte Blöcke.

## Eindringtiefe bei Bauwerken

Beim alten Turmablauf lag die Spitze in Schritt 155 auf Welt-Y 0,111 m und bewegte sich mit 12,30 m/s abwärts. In Schritt 156 lag sie bei −0,098 m, bereits unter beiden Bodenschichten. Der Boden unter der Spitze blieb belegt und behielt denselben Collider. Der Körper-Collider war durchgehend aktiv. Der Schritt entfernte vier Bodenzellen am weiter unten liegenden Schaftkontakt. Die Bruchvorbereitung begann erst in Schritt 160, als die Spitze schon bei −0,950 m lag. Bis Schritt 166 erreichte sie −2,260 m. Die vorhandenen Aufwärtskontakte am Schaft bremsten die Spitze nicht. Am Kopf betrug der Weg rund 0,20 m pro Physikschritt. Der Bauwerksboden ist 0,25 m dick.

Rapier erhält in den Bauwerksszenen bis zu acht Teilschritte pro äußerem Schritt. Der Kern legt ihre Anzahl aus der geschätzten Weglänge der Körperoberfläche fest. Als Ziel gilt höchstens eine halbe Zellbreite pro Teilschritt. Der äußere Takt bleibt bei 60 Hz. Der Körper behält seinen Collider während der Planung. Die Bruchstücke übernehmen die aktuelle Pose und Geschwindigkeit bei Übergabe. Aufprallimpulse werden weiter auf den äußeren Schritt bezogen.

Der Turm traf nativ in Schritt 167 bei 90,1° auf. Seine tiefste Spitze lag bei Welt-Y 0,237 m. Ihre vertikale Geschwindigkeit wechselte auf 0,104 m/s aufwärts. Der erste schädigende Kontakt lag am oberen Schaft, 10,875 m über der Schnittfläche. In Schritt 221 entstanden 13 große Bruchstücke.

`maxTerrainPenetrationM` vergleicht die größte negative Separation aktiver Körper-Gelände-Kontakte mit einer unabhängigen geometrischen Prüfung der belegten Körpervoxelecken am Fundament. Damit erscheint auch ein Körper, dessen Spitze die Bodenschicht vollständig passiert hat, im Bericht. Die geometrische Prüfung blendet Werte bis 2 mm aus. Der Bericht nimmt das Maximum aller Teilschritte. Die Fehlerprobe mit erzwungenem Einzelschritt verletzte die Grenze in Schritt 156 mit 0,348 m.

| Szene | Nativ | Scalar | SIMD |
|---|---:|---:|---:|
| Halle | 2,41 cm | 1,48 cm | 2,28 cm |
| Turm | 2,72 cm | 12,35 cm | 7,97 cm |
| Haus | 12,51 cm | 12,52 cm | 12,51 cm |

Die Werte sind die größten Eindringtiefen aus den vollständigen Wiederholungen. Die Grenze beträgt 25 cm. Halle, Turm, Haus und zehn Kugeln lieferten je zwei identische Läufe pro Bauart einschließlich Endzustands-Hash. Beide WASM-Smokes hielten die Turmspitze bis zur Teilung auf mindestens Welt-Y 0,237 m. Die Platte sank weiterhin etwa 0,5 m ohne Bruch. 22 Kerntests, 72/72 Referenzfälle und die exakte Zell- und Massenbilanz sind auf der korrigierten Fassung bestätigt.

## Offene Abnahme

Die 25-ms-Grenze und die Überlastregel im Browser misst der Controller. Die einzelnen WASM-Smokes schließen die Freigabe von M nach 45 und die Kugel nach 51 Schritten ab. Das frühere Ziel von 18 Schritten für eine Einzelwelle bleibt offen.

## WASM-Hashes

| Bauart | SHA-256 |
|---|---|
| Scalar | `6a6f42f7352b76819755f2c124d7c0b6caa8cf6aad7b22770e39f64bac70741b` |
| SIMD | `004a11f2c049cdae7ff820b1d94b6569ebaac23bc3c843c6b9c22c4582097718` |

## Teilauftrag Ruheübergang und Schrittzeit · 30.11.2026

Schlafende Körper mit aktivem Kontakt bilden einen Verbund. Der Kern rastert ihn von unten nach oben gegen eine gemeinsame Belegung und bereitet die Collider der geänderten Blöcke budgetiert vor. Ändern sich Pose, Schlafzustand, benachbarte Körper oder Gelände in der Vorbereitung, verwirft der Kern den Plan. Körper bleiben bis zur gemeinsamen Übergabe im Besitz von Rapier. Ab 8.193 Zellen bleibt ein Körper schlafend liegen. Bei dieser Größe kann die Rasterung einer gedrehten Fläche eine sichtbare Treppe erzeugen und viel Rasterarbeit binden. Kleinere Körper bleiben ebenfalls liegen, wenn weniger als 75 % ihrer Zellen abgestützt ins Raster passen. `retirement_diagnostics()` nennt den Grund pro Körper.

Der Ruhezähler toleriert kurze Ausreißer. Die Schlafbewertung nutzt die gleitende Bewegung des Schwerpunkts und berücksichtigt Korrekturen an der Hülle bei niedriger Restgeschwindigkeit. Kontaktreibung und Dämpfung wirken über Rapier. Der Kern setzt beim Übergang weder Posen noch Geschwindigkeiten. Die neuen Berichtsfelder für Ruhefenster, Abschluss, stabile Schritte und verbliebene Körper stehen in der [Schnittstelle](../SCHNITTSTELLE.md#ruhebeobachtung--30112026).

Rapiers Weckpfad bleibt Teil der eingebundenen R03-Quelle und liegt außerhalb der Schreibgrenze für diesen Teilauftrag. Die Gruppierung reduziert die Zahl der Übergaben. Der Austausch eines Terrain-Colliders kann weiterhin Körper wecken, die denselben Block an einer anderen Stelle berühren.

Aus den 320 aufgezeichneten Browser-Schritten über 25 ms im Zehn-Kugel-Fall entfielen 309 auf Physik als größten gemeldeten Anteil. Der langsamste RTX-Schritt brauchte 83,7 ms, davon 81,8 ms Physik bei einem Teilschritt und 186 wachen Körpern. Beim Haus dominierte die Physik in 43 von 52 langen Schritten. Zwei aufeinanderfolgende Arc-Schritte brauchten 114,6 und 218,4 ms, davon 109,7 bzw. 217,5 ms in jeweils zwei Physik-Teilschritten. Beim langsamen Plattenschritt von 171,3 ms entfielen 137,7 ms auf die Freigabe mit 113.806 Arbeitseinheiten.

Der Kern berechnet die Kollision des großen Körpers und die verbleibenden Geländeformen über mehrere Schritte. Auch beim ersten Aufprall bereitet er die Bruchstück-Collider großer Körper über mehrere Schritte vor. Der Elternkörper kollidiert bis zur gemeinsamen Übergabe an seiner aktuellen Pose. Der Kern bucht neue Zusammenhangslabels nach Blockbelegung ab. In dichten Kontakten begrenzt er die Freigabe auf wenige neue Körper und reserviert die Hälfte des konfigurierten Budgets ab 80 wachen Körpern im vorherigen Schritt. Laufzeiten fließen dabei nur in die Berichte ein.

Fehlerproben. Ohne gemeinsame Stapelübergabe meldete der Stapeltest nur einen statt zwei Körper in einem Schritt. Bei absichtlich auf 600 Schritte verlängerter Wartezeit meldete der Haustest den Abschluss 1.234 Schritte nach dem ersten Ruhefenster und nur 388 stabile Schritte. Ohne gestaffelten Aufbau überschritt der Plattentest das Budget mit 113.372 statt höchstens 6.000 Arbeitseinheiten. Ohne Vorbereitung der Bruchstück-Collider meldete der Hallentest beim ersten Bruch 105.852 statt höchstens 6.000 Arbeitseinheiten. Alle Tests bestehen auf der wiederhergestellten Fassung.

Die Bauarten entstehen unter Windows mit `engine/hestia-core/build.ps1 test`, `native`, `wasm-scalar` und `wasm-simd`. `engine/hestia-core/target/release/sprengplatz.exe haus repeat` prüft die Wiederholung nativ. `node engine/hestia-core/wasm-repeat.mjs simd` prüft alle vier Fälle zweimal auf dem gleichen WASM-Build. Für Scalar steht `scalar` an derselben Stelle. `node engine/hestia-core/wasm-calibrate.mjs simd repeat-sphere 3481 6 probe` gibt Teilzeiten und Ruhemarken eines ungetakteten Diagnoselaufs aus. Die Browser-Messreihe und der Nachweis der Zeitlupe bleiben beim Controller.

| Szene | Nativ | Scalar | SIMD |
| --- | ---: | ---: | ---: |
| Halle | 97 | 96 | 101 |
| Turm | 28 | 0 | 0 |
| Haus | 85 | 12 | **360** |
| Zehn Kugeln | 0 | 0 | 0 |

Die Tabelle zählt Schritte vom Ende des ersten 30er-Ruhefensters bis zum Beginn der endgültigen Ruhephase. Ziel sind höchstens 120 Schritte. Ab dem angegebenen Abschluss blieben in allen Wiederholungen mindestens 600 weitere Schritte ohne Bewegung über 1 mm/s, Rückführung oder Belegungsänderung. Beim nativen Haus sank die Zahl der Weckwellen von 17 im alten Diagnoselauf auf vier, die Zahl der Restkörper von elf auf drei. Beim SIMD-Haus wurde die 120-Schritte-Frist weiterhin verfehlt. Nach der ersten großen Stapelübergabe blieben Körper wach, weil Rapier die unmittelbaren Kontaktpartner und deren Insel weiter aktiviert. Welcher Anteil davon tatsächlich eine geänderte Zelle berührt, ist offen.

23 Kerntests und 72/72 Referenzfälle bestanden. Halle, Turm, Haus und zehn Kugeln wurden pro Bauart zweimal mit identischen Endzuständen ausgeführt. Die Zell- und Massenbilanz blieb in jedem Schritt exakt. Die größte Eindringtiefe in den Bauwerken lag bei 0,1255 m. Im Zehn-Kugel-Fall wurden 612 von 65.232 Bruchstückzellen zu Partikeln (0,94 %). Die Freigabewarteschlangen waren zum Ende leer. Beide WASM-Smokes bestätigten den Dachfall um rund vier Meter, den Turmkontakt am Schaft und die ungebrochene Platte nach 0,498 m Absenkung. Die M-Welle war nach 57 Schritten vollständig freigegeben, die einzelne Kugel nach 64.

### Schrittzeit in kurzen Diagnoseläufen

| Szene und Bauart | Vorher, längster Schritt | Jetzt, längster Schritt | Schritte über 25 ms jetzt |
| --- | ---: | ---: | ---: |
| Platte nativ | 22,0–28,6 ms | 9,62 ms | 0 |
| Haus nativ | 14,5–28,2 ms | 7,96 ms | 0 |
| Zehn Kugeln nativ | 24,6–30,8 ms | 27,40 ms | 1 |
| Platte WASM | 44–171 ms | 21,15 ms | 0 |
| Haus WASM | bis 218 ms | 14,18 ms | 0 |
| Halle WASM | 21,6–24,3 ms | 20,16 ms | 0 |
| Turm WASM | 15,5–29,4 ms | 12,98 ms | 0 |
| Zehn Kugeln WASM | bis 84 ms | 25,43 ms | 1 |

Die Vorher-Spalten stammen aus `native-01` und den gültigen regulären Läufen in `paket-23c-02`. Die neuen Werte stammen aus je einem ungetakteten lokalen Diagnosefall, bei WASM aus Node mit SIMD. Sie messen den Kern. Der Vergleich umfasst unterschiedliche Laufumgebungen. Beim Plattenübergang fielen 3.360 Arbeitseinheiten an. Der erste Bruch der Halle belegte 4.268 Einheiten. Dort entfielen 1,68 ms auf die Übergabe und 18,35 ms auf Physik. Vor dem gestaffelten Collider-Aufbau lagen diese Anteile im Diagnosefall bei 9,41 und 19,49 ms.

Im Zehn-Kugel-Fall entfielen im längsten Schritt 25,06 ms nativ und 22,62 ms in SIMD auf je einen Physikschritt. In SIMD kamen 2,63 ms Freigabe hinzu. Die 25-ms-Grenze ist in diesem Fall weiterhin offen. Die längste Freigabewartezeit lag bei 67 Schritten nativ und 26 in SIMD. Der Nachweis für Zeitlupe ≥ 0,5 unter Browser-Last steht aus.
