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
| Scalar | `e23dc41305e997ff496a30e32936492c5641169aff06a12da77bdb82797bcda1` |
| SIMD | `fa0f79afb76e3826643686452de2720ad4655987cea652cbdc65b0096b8bdf5d` |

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

## R03-Kopie und Vorberechnung · 30.11.2026

Die unveränderte Kopie bestand 72/72 Referenzfälle. Halle, Turm, Haus und zehn Kugeln lieferten je zwei identische Wiederholungen mit denselben Endzustandshashes wie vor dem Kopieren. Nativ und in beiden WASM-Bauarten blieben die Endzustände bitgleich. Die WASM-Dateien enthalten den neuen Quellpfad. Ihr SHA-256 änderte sich schon durch die Kopie (Scalar `e518f97aabba188c687b2d63801fdf0947a0ba1adaa4fe067de620b277a80e3c`, SIMD `edf45568eeadc7ae199d5c38d4bc4cfeef52f3e7765828c2b19fc4948b7dc6c2a`). `Cargo.lock` ist bytegleich.

| Bauart | Halle | Turm | Haus | Zehn Kugeln |
| --- | --- | --- | --- | --- |
| Nativ | `58e72b0d869e2a84` | `82088eb05a02bf04` | `04f7ad15b33e154c` | `83b8a1e314463fad` |
| Scalar | `375a753a9c4cabf3` | `99e8cbc5fc16647c` | `afff0445b8f95bfa` | `8652684b8f0dde63` |
| SIMD | `204552f1c5207594` | `cf438fc9b9de703a` | `d137918a4ea81f39` | `f98c7c93e639f194` |

Der [R03-Patch](../../../../../../engine/hestia-core/vendor/PATCHES.md) übernimmt bei der Rückführung die Weckentscheidung für die ausgetauschten Collider. Normale Schäden und Aufprallkontakte verwenden weiterhin Rapiers Weckregeln.

Die Fehlerprobe ohne Weckfilter am geänderten Collider weckt einen unbeteiligten Schläfer im selben Geländeblock. Mit Weckpatch bleibt dieser Körper schlafend. Ein Schnitt unter seiner tatsächlichen Auflage weckt ihn weiterhin. Beim Haus verkürzte allein der Weckpatch den Abstand vom Ruhefenster bis zur Ruhephase auf 12 Schritte nativ und 313 in SIMD. Scalar brauchte 87 Schritte. Die Zahl der Weckwellen sank von 4/2/2 auf 2/1/1.

### V1 · Bruchbildung

16 Zellbesuche kosten eine Arbeitseinheit. Grundlage sind die im Vorberechnungsbericht gemessenen 0,03–0,06 µs je Besuch. M und einzelne Kugel hatten je einen Schritt mit offener Bruchbildung. Die Freigabewellen dauerten 50 bzw. 48 Schritte, gegenüber 57 bzw. 64 im vorigen Smoke. Der erste Körper erschien in Schritt 33 bzw. 35. Beim Haus erschien er in Schritt 42. Damit bestimmt die Arbeit vor der Freigabewarteschlange weiterhin die Verzögerung.

72/72 Referenzfälle und 24 Tests bestanden. Halle, Turm, Haus und zehn Kugeln lieferten je zwei identische Wiederholungen innerhalb jedes Builds.

| V1 | Halle | Turm | Haus | Zehn Kugeln |
| --- | --- | --- | --- | --- |
| Nativ | `48e3053a51429bde` | `8350efff94982a38` | `e9a9b449cb62b78a` | `97e018ca72c0dd33` |
| Scalar | `7ce817f171003f37` | `0082f2aaa8d59cbf` | `79019d8076e04083` | `556affb2f7247f15` |
| SIMD | `719c9f6dd22fd6ab` | `d68588f0732735e3` | `37e826934fee1c77` | `113b6df519dcaef0` |

SHA-256 der V1-Artefakte: Scalar `04e9979bcc5c31b4a037667cc39dd8455f6829a3ab904865cbbf19d2b66f08f4`, SIMD `d74f21a70dcd3b1030d168d89612d7c105f8d9f1a524012e732448999cd728c1`.

### V4 · Geländeformen vor der Freigabe

Aus Restbudget vorbereitete Blockformen bleiben in einem begrenzten Zwischenspeicher. Der Kern übernimmt eine Form nur bei derselben Blockrevision und exakt derselben Menge entfernter Zellen. Die Fehlerprobe ohne Revisionsprüfung stellte eine separat entfernte Zelle im Collider wieder her. Der Test prüft die physische Form.

In den lokalen Diagnoseläufen wurden beim M-Fall nativ und in SIMD je 48 vorbereitete Formen übernommen, bei der Einzelkugel 47 und beim Haus 30. Zehn Kugeln übernahmen 315 Formen nativ und 347 in SIMD. Die V1-Endzustände und Freigabeschritte blieben in allen vier Fällen je Bauart gleich. Die Zeitreihen schwankten stark. Im unveränderten M-Endzustand lagen die nativen Spitzen bei 8,84 ms (V1) und 237,65 ms (V4), in SIMD bei 23,75 und 138,00 ms. Diese Einzelwerte eignen sich zur Phasendiagnose.

### V5 · Lastprognose bei der Freigabe

Die feste Tabelle für die wache Grundlast verwendet die Stützstellen 0, 32, 64, 96, 128 und 160 Körper mit 0, 2.400, 6.400, 11.200, 16.800 und 23.000 Einheiten. Grundlage sind die Körperklassen und beobachteten Kosten der Kontaktaufnahme im Vorberechnungsbericht. Die Berechnung addiert vier Einheiten je aktivem Solver-Kontaktpunkt und fünf je potenzieller Kontaktfläche neu eingesetzter Körper. Sie berücksichtigt die Teilschritte. Über 17.000 Einheiten einschließlich der Freigabearbeit darf die Prognose die Freigabe bis zu einem Alter des abgetrennten Teils von zwölf Schritten aufschieben. Danach lässt der Kern bei hoher Last höchstens einen Körper pro Schritt nach dem verbleibenden Arbeitsbudget zu. Bei geringer Last passen bis zu fünf Körper in einen Folgeschritt, beim ersten Kontaktaufbau bis zu zwei. Gemessene Zeiten beeinflussen die Zulassung nicht.

Ohne die Altersgrenze ließ der erste Versuch bei den zehn Kugeln mehrere Freigabewellen bis zu 1.572 Schritte nativ und 1.757 in SIMD warten. Die Zulassung mit Altersgrenze behält die Körperobergrenze und die bestehende Partikelschwelle bei.

Ein Versuch mit derselben Zulassung auch bei Bauwerken erzeugte im nativen Haus eine Eindringtiefe von 0,50 m in Schritt 379. Die Bauwerke verwenden deshalb weiterhin ihre bisherige Zulassung. Ein nur beim Rückführen drohender Auflagenverlust wird dadurch vermieden, dass der Kern die betreffende Stützkette schlafend belässt und den übrigen Verbund dagegen neu plant.

Wenn alle Körper schlafen, kann die Rasterung dreimal so viele Zellbesuche je Arbeitseinheit prüfen. Der Collider-Aufbau behält seinen Satz. Die ursprüngliche Prüfung mit demselben Satz auch im Leerlauf brauchte für das Scalar-Haus trotz null Weckwellen 201 Schritte.

V2 bleibt offen. Beim Haus kommt der erste Körper nach V1/V4 in Schritt 42. Blocksummen würden den ersten Durchlauf der Standprüfung verkürzen. Die danach ausgeführte zellweise Ablösung bei 28.000 betroffenen Zellen und sechs Einheiten je Zelle benötigt bei 6.000 Einheiten je Schritt allein rund 28 Schritte. Für eine Freigabe in 18 Schritten muss auch diese Phase kürzer werden.

### Zeitproben · zehn Kugeln

| Stand | Nativ längster Schritt / über 25 ms | SIMD längster Schritt / über 25 ms |
| --- | ---: | ---: |
| Vor R03-Kopie | 27,40 ms / 1 | 25,43 ms / 1 |
| V1 | 278,36 ms / 96 | 130,45 ms / 168 |
| V4 | 73,40 ms / 28 | 551,27 ms / 497 |
| V5 ohne Altersgrenze, verworfen | 55,77 ms / 53 | 1.136,81 ms / 591 |
| V5 mit Altersgrenze und schnellerer Ruherasterung | 62,78 ms / 34 | 258,20 ms / 243 |

Die Werte stammen aus kurzen lokalen Kern-Diagnosen. Bei einer Stichprobe während der Prüfung nutzte ein separater Python-Prozess rechnerisch 9,89 von 16 logischen Kernen. Auch bei identischen Endzuständen lagen die Wandzeiten weit auseinander. Die Zeiten belegen hier Ausreißer und ihre gemeldeten Teilphasen. Die Abnahme unter kontrollierter Browserlast steht aus.

### Haus · endgültiger Stand

| Bauart | Schritte bis Ruhe vorher → nachher | Weckwellen vorher → nachher | Stabile Schritte bis zum Laufende | Rückgeführt | Schlafend mit erhaltenem Collider |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nativ | 85 → 3 | 4 → 0 | 2.980 | 70 | 59 |
| Scalar | 12 → 66 | 2 → 0 | 2.824 | 42 | 78 |
| SIMD | 360 → 1 | 2 → 0 | 2.872 | 37 | 55 |

Maßgeblich ist derselbe erste Zeitraum aus 30 Schritten mit höchstens 10 mm/s Hüllrate. Die Abschlussfrist von 120 Schritten und mindestens 600 anschließende Schritte ohne Bewegung über 1 mm/s, Rückführungen oder Belegungsänderung sind in allen drei Bauarten bestätigt. Ein größerer Teil der Collider bleibt schlafend bestehen, weil der Kern unpassende Rastergeometrie und fehlende Ersatzauflagen ablehnt.

Beide WASM-Smokes melden M nach 45 und die einzelne Kugel nach 43 Schritten vollständig freigegeben. M beginnt in Schritt 33, die Kugel in Schritt 35. Die 0,3-s-Frist von 18 Schritten bleibt offen.

### Prüfstand und Wiederholungen

Auf den endgültigen Dateien liefen 25 Kerntests und 72/72 Referenzfälle. Beide WASM-Smokes bestanden. Die beiden neuen Fehlerproben erkennen das Wecken eines Schläfers außerhalb der geänderten Zellen desselben Blocks und eine alte Collider-Form nach einer anderen Änderung. Halle, Turm, Haus und zehn Kugeln lieferten zwei identische Wiederholungen je Bauart. Zellzahl und Masse waren in jedem geprüften Schritt exakt. Die größte Eindringtiefe betrug 0,1255 m. Bei zehn Kugeln wurden je Bauart 612 von 65.232 Bruchstückzellen zu Partikeln (0,94 %). Die Warteschlange war am Ende leer. Ein einzelnes abgetrenntes Stück wartete maximal 52 Schritte nativ und 54 in beiden WASM-Bauarten. Die ganze Freigabewelle kann länger dauern, weil ihre Dauer bereits mit dem Eingriff beginnt.

| Endzustand | Halle | Turm | Haus | Zehn Kugeln |
| --- | --- | --- | --- | --- |
| Nativ | `48e3053a51429bde` | `8350efff94982a38` | `72866109b2c79d24` | `67c48940e95c5791` |
| Scalar | `7ce817f171003f37` | `0082f2aaa8d59cbf` | `6d485f5e6db66b75` | `9abc9b5c23c19cb7` |
| SIMD | `719c9f6dd22fd6ab` | `d68588f0732735e3` | `809071aa38042fab` | `c648acbf66bf3bf1` |

Die native Zeitprobe für zehn Kugeln meldete 292 Entscheidungen zum Aufschub und 654 übernommene vorbereitete Blockformen. Die zehn Freigabewellen dauerten 43, 41, 51, 54, 21, 50, 76, 47, 45 und 71 Schritte. Im längsten nativen Schritt entfielen 52,28 ms auf Physik und 0,44 ms auf Freigabe. Im längsten SIMD-Schritt entfielen 256,13 ms auf Physik. Die Altersgrenze verhindert die beobachteten Rückstaus von mehr als tausend Schritten. Das 25-ms-Ziel ist in den lokalen Zeitproben weiterhin verfehlt. Der Browser-Nachweis unter kontrollierter Last bleibt offen.

## Bisektion und Schrittaufwand · 30.11.2026

Je Zwischenstand liefen zehn Kugeln, M und eine Einzelkugel nativ und in WASM-SIMD unter Node. Pro Fall gab es zwei sequenzielle Läufe mit denselben Eingaben. Die Konfiguration und die Eingabeschritte blieben fest. Die Zeitspalten zeigen jeweils den kürzeren der zwei längsten Schritte. Die Hintergrundlast wurde vor jedem Lauf und stichprobenweise währenddessen erfasst. Kein Zeitpaar erfüllt die Grenze von 15 %. Die Zeiten dienen der Eingrenzung. Die Endzustände und Arbeitszähler waren je Stand, Bauart und Fall gleich. Die JSON-Diagnosen liegen lokal in `engine/hestia-core/target/regression/`.

### Zehn Kugeln je Zwischenstand

Die Zeiten stehen als Gesamt / Physik / Freigabe / Collider-Vorschau in ms. Wache Körper zeigen den Stand des vorherigen Schritts und den des Spitzenschritts nach der Physik. Jedes Maximum fiel auf einen einzelnen Physikschritt. Kontaktpaare zählen aktive Paare mit mindestens einem wachen Körper.

| Stand | Bauart | Schritt | Zeiten in ms | Wache Körper | Kontaktpaare | Eingefügte Körper | Hintergrund max. |
| --- | --- | ---: | --- | --- | ---: | ---: | ---: |
| 1096de89 | Nativ | 295 | 51,52 / 51,26 / 0 / 0 | 65 → 65 | 328 | 0 | 85,2 % |
| 1096de89 | SIMD | 155 | 24,70 / 22,20 / 2,24 / 0 | 46 → 49 | 247 | 3 | 38,1 % |
| R03-Kopie | Nativ | 652 | 17,10 / 15,69 / 1,11 / 0 | 76 → 79 | 399 | 3 | 58,0 % |
| R03-Kopie | SIMD | 399 | 26,23 / 23,22 / 2,71 / 0 | 78 → 81 | 412 | 3 | 37,8 % |
| Weckpatch | Nativ | 758 | 20,37 / 17,35 / 2,86 / 0 | 70 → 73 | 364 | 3 | 61,2 % |
| Weckpatch | SIMD | 159 | 25,31 / 18,85 / 6,32 / 0 | 58 → 61 | 307 | 3 | 47,8 % |
| Stapel und Auflage | Nativ | 1.130 | 27,16 / 24,21 / 2,56 / 0 | 70 → 73 | 371 | 3 | 76,6 % |
| Stapel und Auflage | SIMD | 890 | 31,84 / 28,38 / 3,15 / 0 | 67 → 70 | 345 | 3 | 59,8 % |
| V1 | Nativ | 861 | 17,27 / 15,38 / 1,72 / 0 | 70 → 73 | 368 | 3 | 41,2 % |
| V1 | SIMD | 867 | 26,58 / 22,90 / 3,52 / 0 | 67 → 70 | 348 | 3 | 45,9 % |
| V4 | Nativ | 381 | 19,46 / 17,92 / 0,51 / 0,94 | 29 → 32 | 172 | 3 | 67,3 % |
| V4 | SIMD | 870 | 26,85 / 22,78 / 0,33 / 3,45 | 76 → 79 | 394 | 3 | 53,9 % |
| V5 | Nativ | 634 | 47,87 / 41,00 / 1,40 / 5,24 | 67 → 68 | 339 | 1 | 87,8 % |
| V5 | SIMD | 892 | 288,75 / 217,73 / 37,39 / 33,34 | 100 → 101 | 458 | 1 | 88,9 % |

| Stand | Arbeitseinheiten nativ / SIMD | Wache Körper × Schritte nativ / SIMD | Wache Kontaktpaare × Schritte nativ / SIMD | M: erster / letzter Freigabeschritt | Kugel: erster / letzter Freigabeschritt |
| --- | --- | --- | --- | --- | --- |
| 1096de89 | 3.256.392 / 3.006.114 | 156.823 / 98.814 | 742.278 / 479.498 | 40 / 57 | 51 / 64 |
| R03-Kopie | 3.256.392 / 3.006.114 | 156.823 / 98.814 | 742.278 / 479.498 | 40 / 57 | 51 / 64 |
| Weckpatch | 3.208.355 / 3.037.136 | 79.596 / 73.983 | 388.354 / 364.253 | 40 / 57 | 51 / 64 |
| Stapel und Auflage | 3.277.452 / 3.085.997 | 152.471 / 66.256 | 759.053 / 332.189 | 40 / 57 | 51 / 64 |
| V1 | 2.650.813 / 2.091.637 | 77.739 / 151.481 | 382.626 / 758.228 | 33 / 50 | 35 / 48 |
| V4 | 2.927.713 / 2.378.937 | 77.739 / 151.481 | 382.626 / 758.228 | 33 / 50 | 35 / 48 |
| V5 | 2.428.309 / 2.883.862 | 79.836 / 95.695 | 373.664 / 449.175 | 33 / 45 | 35 / 43 |

Alle Zehn-Kugel-Läufe haben 3.481 Physikschritte. Die Freigabeschritte von M und Einzelkugel stimmen nativ und in SIMD überein. V1 verkürzt die Arbeit vor dem ersten Körper. V4 verschiebt den Formaufbau und behält den physischen Verlauf von V1. V5 verkürzt die Freigabe dieser beiden Lastfälle weiter. Bei V5 belegen die Stand- und Zusammenhangsprüfung vor der Freigabe weiterhin 20 und 13 Schritte bei M sowie 22 und 12 bei der Kugel.

### Ursache der langen Schritte

- Beim früheren 258,20-ms-Schritt waren 256,13 ms Physik. Für genau diesen Schritt wurden keine Kontaktzähler gespeichert.
- Beim gleichartigen 288,75-ms-Schritt hatte der Solver 458 wache Kontaktpaare mit 3.336 Kontaktpunkten. Von 101 wachen Körpern waren zehn über der Bewegungsgrenze. Die Rückführung brauchte 0 ms. Der einzelne neue Körper und die unveränderte Paarzahl vom vorherigen Schritt geben keinen Hinweis auf eine gemeinsame Weckwelle. 37,17 ms der Freigabe entfielen auf die Collider-Übergabe. Weitere 33,34 ms entfielen auf die Vorbereitung.
- Der nächste Schritt brauchte mit 102 wachen Körpern und 463 wachen Paaren 20,31 ms. In einer früheren V5-Diagnose mit demselben Endhash lag das Maximum bei 25,68 ms, mit 111 wachen Körpern und 504 Paaren. Die Unterschiede zwischen diesen Spitzen lassen sich aus den Arbeitszählern allein nicht erklären. Die Fable-Auswertung zeigt denselben Befund für zustandsgleiche Browserläufe bei unterschiedlicher Hintergrundlast.

### Änderungen nach der Bisektion

- In den Bauwerksszenen fordert ein schneller Körper zusätzliche Teilschritte nur an, wenn seine um Bewegung und Rotation erweiterte Hülle belegte Geländevoxel oder die Hülle eines anderen Körpers erreicht. Bei freiem Fall bleibt es bei einem Schritt. Bei einer möglichen Kollision führt Rapier die Teilschritte weiterhin für die gemeinsame Physikwelt aus.
- Bei anhaltendem Kontakt und kleiner Geschwindigkeit samt kleiner Schwerpunktsdrift verkürzt der Kern Rapiers Schlafwartezeit auf 250 ms. Rapier entscheidet weiter über den Schlaf der Insel. Die Zulassung zählt die zu diesem Zeitpunkt tatsächlich wachen Körper und berücksichtigt die Kontaktpunkte und Teilschritte aus dem vorigen Schritt. Spätere physikalische Kontakte können weiterhin Körper wecken.
- Stand- und Zusammenhangsprüfung nutzen bei null wachen Körpern einen höheren festen Besuchssatz. Ein intakter voller Geländeblock mit durchgängiger Verbindung zu y = 0 beweist Stützung ohne weitere Blockbeschriftung. Beim Haus berechnet `World::new` beide Bruchmusterebenen für die ursprünglichen Bauwerkszellen. Bei fehlendem Eintrag oder geändertem Stoff berechnet die Standprüfung den Eintrag bei Bedarf.
- Die Kernproben lösen den Eingriff fest in Schritt 1 aus. Der Browser-Messläufer plant den Haus-Eingriff für Schritt 241. Damit hängt die Anlaufzeit des Hausfalls in beiden Läufern von der Simulation ab.

### Vorher und nachher

V5 und Endstand haben dieselben Eingaben je Fall und Bauart. Summen laufen über 240 Schritte bei M und Einzelkugel, 3.600 beim Haus und 3.481 bei zehn Kugeln. Wache Körper, ruhige wache Körper und wache Kontaktpaare sind jeweils über die Schritte summiert. Die Arbeitseinheiten enthalten die neu gewichteten Sätze. Ihr Gesamtwert umfasst auch Freigaben, Aufprall und Rückführung.

| Fall | Bauart | Arbeitseinheiten | Physikschritte inkl. Teilschritte | Wache Körper | Ruhige wache Körper | Wache Kontaktpaare | Erster / letzter Freigabeschritt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M | Nativ | 324.751 → 306.532 | 240 → 240 | 6.983 → 7.464 | 5.094 → 5.217 | 21.588 → 22.966 | 33 / 45 → 7 / 20 |
| M | SIMD | 369.473 → 154.861 | 240 → 240 | 4.439 → 7.470 | 2.686 → 5.133 | 13.618 → 23.670 | 33 / 45 → 7 / 20 |
| Kugel | Nativ | 355.973 → 201.793 | 240 → 240 | 6.724 → 6.146 | 5.380 → 4.802 | 31.842 → 29.204 | 35 / 43 → 8 / 16 |
| Kugel | SIMD | 553.568 → 119.797 | 240 → 240 | 4.765 → 3.362 | 3.646 → 2.270 | 21.254 → 15.796 | 35 / 43 → 8 / 16 |
| Haus | Nativ | 566.720 → 1.369.530 | 4.449 → 4.394 | 42.697 → 39.477 | 30.385 → 27.123 | 110.683 → 102.407 | 42 / 56 → 10 / 24 |
| Haus | SIMD | 1.496.216 → 816.341 | 4.433 → 4.407 | 49.088 → 36.372 | 35.339 → 24.724 | 113.501 → 87.010 | 42 / 56 → 10 / 24 |
| Zehn Kugeln | Nativ | 2.428.309 → 2.472.498 | 3.481 → 3.481 | 79.836 → 59.306 | 67.912 → 48.287 | 373.664 → 284.343 | 35 / 43 → 8 / 16¹ |
| Zehn Kugeln | SIMD | 2.883.862 → 2.088.697 | 3.481 → 3.481 | 95.695 → 93.846 | 83.002 → 80.583 | 449.175 → 434.067 | 35 / 43 → 8 / 16¹ |

¹ Erste Welle. Die längste Welle im Endstand dauert 64 Schritte nativ und 73 in SIMD. Die längste Wartezeit eines bereits abgetrennten Teils beträgt 46 bzw. 54 Schritte. Beide Warteschlangen leeren sich. Die maximale Zahl wacher Körper sinkt von 124 auf 88 nativ und bleibt bei 124 in SIMD.

Beim Haus liegen zwischen Eingriff und erstem Körper neun Schritte statt 41 (150 ms statt 683 ms Simulationszeit). Die Standprüfung verteilt sich beim ersten Eingriff auf sechs statt 34 Schritte. Vier statt neun Schritte enthalten Zusammenhangsarbeit. M braucht zwei Schritte mehr als die Vorgabe von 18. Die Standprüfung braucht vier Schritte. Die Zusammenhangsprüfung braucht drei, darunter einen gemeinsamen Schritt. Die Freigabe der 51 M-Körper läuft über 14 Schritte und füllt das Arbeitsbudget mehrfach aus. Die Einzelkugel ist nach 16 Schritten freigegeben. Engeres Bündeln bei M erhöht die Arbeit je Schritt. Im kürzeren SIMD-Diagnoselauf beanspruchte die Standprüfung an ihrer Spitze 29,33 ms. Die hohe Hintergrundlast lässt offen, welche Bündelung die 25-ms-Grenze einhält.

| Fall | Nativ, Minimum der zwei Maxima V5 → Endstand | SIMD, Minimum der zwei Maxima V5 → Endstand |
| --- | --- | --- |
| Haus | 93,39 → 61,21 ms | 43,07 → 34,35 ms |
| Zehn Kugeln | 47,87 → 88,30 ms | 288,75 → 61,52 ms |

Die Hintergrundlast der gewählten Läufe lag bei 85,8–88,9 %. Beim Haus enthielten die längsten Schritte des Endstands zwei bzw. fünf Teilschritte. Die Physik beanspruchte 60,98 von 61,21 ms nativ und 33,54 von 34,35 ms in SIMD. Bei zehn Kugeln entfielen im Endstand 75,53 von 88,30 ms auf einen Physikschritt mit 41 wachen Körpern und 222 wachen Paaren nativ. In SIMD waren es 49,70 von 61,52 ms bei 77 wachen Körpern und 365 Paaren. Der native Rest entfiel vor allem auf Rückführungsplanung (12,65 ms), der SIMD-Rest auf Collider-Vorschau (11,15 ms). Das Maximum von 25 ms und die Zeitlupe im Browser bleiben als Abnahme offen.

### Prüfstand und Artefakte

`build.ps1 test` meldet 26 bestandene Tests und 72/72 Referenzfälle. Die Fehlerprobe im isolierten Prüfcrate erlaubte wieder Teilschritte ohne Kollisionskandidat. Der Test meldete vier Schritte im freien Fall bei erwartetem Einzelschritt. Auf den endgültigen Dateien besteht er. Der unabhängige Opus-Review fand keine Korrektheitsregression. Die Schnittstelle kennzeichnet die unskalierten Suchzähler bereits als Werte vor der Umrechnung auf das Schrittbudget. Ein eigener Test für den Fundament-Kurzweg mit zwei gefüllten Blöcken und getrennter Auflage bleibt offen.

`build.ps1 native`, `build.ps1 wasm-scalar` und `build.ps1 wasm-simd` waren erfolgreich. Beide Aufrufe von `wasm-smoke.mjs` bestätigten M mit 51 Körpern nach 20 Schritten und die Einzelkugel mit 40 Körpern nach 16 Schritten. Halle und Turm brachen beim Dach- bzw. Schaftaufprall. Die Platte sank 0,498 m ohne Bruch.

Die vier nativen `sprengplatz.exe <Fall> repeat` und beide `wasm-repeat.mjs <Bauart>` lieferten je zwei identische Wiederholungen. Zell- und Massenbilanz waren in jedem Schritt exakt. Die höchste Eindringtiefe betrug 0,1255 m. Bei zehn Kugeln wurden 612 von 65.232 Bruchstückzellen zu Partikeln (0,94 %).

| Fall | Nativ bis Ruhe / danach stabil | Scalar bis Ruhe / danach stabil | SIMD bis Ruhe / danach stabil |
| --- | ---: | ---: | ---: |
| Halle | 26 / 1.024 | 26 / 1.027 | 26 / 1.016 |
| Turm | 0 / 858 | 0 / 798 | 0 / 900 |
| Haus | 6 / 2.883 | 46 / 2.800 | 2 / 2.993 |
| Zehn Kugeln | 3 / 2.279 | 0 / 2.234 | 0 / 1.814 |

Alle Angaben in Schritten ab Ende des ersten Ruhefensters bzw. ab Ruheabschluss. Es gab keine Weckwellen nach Rückführung. Die abschließende Hüllrate und die Geländeblockänderungen waren in allen Fällen null.

| Endzustand | Halle | Turm | Haus | Zehn Kugeln |
| --- | --- | --- | --- | --- |
| Nativ | `5939063cd5ea8253` | `d6cc8fa9f19be780` | `675b067fd8e71fa4` | `694704760b00fb33` |
| Scalar | `6875910e851df898` | `e172c1d407247352` | `7c7454eb29ea19e1` | `d265c0eaffb71462` |
| SIMD | `300b59f09dcfc586` | `b52456ed255c0697` | `283fda68b87ae5a2` | `05abb5d895b79faf` |

| WASM-Bauart | SHA-256 |
| --- | --- |
| Scalar | `b73b148fd07e08797e3aa1c417f5349799dd4264ae6225895166a0f4ce12d14f` |
| SIMD | `a779be7d5336cfdef1d45da6cf6a90a504eb17dff8ba31227226c75f58f7229a` |

### Offene Abnahmen

1. **25 ms und Zeitlupe ≥ 0,5** · 1–2 Arbeitstage Kernarbeit für kleinere Kontaktkosten oder enger auf Kontaktgruppen begrenzte Teilschritte. Die formale Browserprüfung braucht zusätzlich rund eine Stunde auf einem möglichst freien Rechner.
2. **M in höchstens 18 Schritten** · ½–1 Arbeitstag. Volle und gelöste Auflagen gezielt prüfen und Arbeit bei Zusammenhangsprüfung oder Collider-Übergabe einsparen. M braucht derzeit 20 Schritte. Die Einzelkugel erfüllt die Vorgabe.

## Physikspitzen nach `0a23ce9a` · 30.11.2026

Nach jedem notwendigen Kollisions-Teilschritt prüft der Kern die Hüllen und die Geländevoxel für den Rest des laufenden 60-Hz-Schritts erneut. Bremst der Kontakt den schnellen Körper, kann Rapier den verbleibenden Zeitraum in einem Durchlauf lösen. Die Obergrenze bleibt bei acht Teilschritten. Jeder benötigte Teilschritt löst weiterhin die Kontakte der gemeinsamen Physikwelt. Der volle Zeitschritt und der Bezugszeitraum für Aufprallkräfte bleiben gleich.

Nach anhaltendem Kontakt bei kleiner Geschwindigkeit und kleiner Schwerpunktsdrift kann eine Rapier-Insel nach 125 statt 250 ms natürlich einschlafen. Die Zahl der Schritte zur Kontaktqualifikation bleibt gleich. Der Kern schreibt Dämpfung und Schlafparameter nur bei Änderungen in den Rapier-Körper. Für die Aufprallprüfung berechnet er die Weltpunkte einmal am stärksten Kontaktimpuls eines Manifolds. Die Zulassung zählt weiterhin die tatsächlich wachen Körper und nutzt die vorhergesagte Physiklast. M-Freigabe, Zusammenhang und Collider-Übergabe liegen im parallelen Auftrag.

Der Versuch mit einer geringeren Solver-Auflösung für ruhige Kontaktgruppen wurde verworfen. In SIMD stiegen bei zehn Kugeln die Summen wacher Körper von 93.846 auf 139.188 und die wachen Kontaktpaare von 434.067 auf 685.274. Am Ende blieben 218 statt 1.814 stabile Schritte übrig. Der Endstand verwendet wieder die bisherige Solver-Auflösung.

### Arbeit je Fall

Die Zahlen vergleichen `0a23ce9a` mit dem Endstand. Summen über 3.600 Schritte für Haus und 3.481 für zehn Kugeln. Die Körper- und Paarzahlen sind jeweils über die Schritte summiert. Teilschritte zählen alle Rapier-Durchläufe einschließlich des ersten Durchlaufs je Simulationsschritt.

| Fall | Bauart | Arbeitseinheiten | Physikschritte | Wache Körper | Ruhige wache Körper | Wache Kontaktpaare |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Haus | Nativ | 1.369.530 → 800.770 | 4.394 → 4.036 | 39.477 → 16.403 | 27.123 → 10.390 | 102.407 → 39.653 |
| Haus | SIMD | 816.341 → 1.091.600 | 4.407 → 4.277 | 36.372 → 30.741 | 24.724 → 20.456 | 87.010 → 75.876 |
| Zehn Kugeln | Nativ | 2.472.498 → 1.462.217 | 3.481 → 3.481 | 59.306 → 55.799 | 48.287 → 45.853 | 284.343 → 274.234 |
| Zehn Kugeln | SIMD | 2.088.697 → 1.711.836 | 3.481 → 3.481 | 93.846 → 69.662 | 80.583 → 58.326 | 434.067 → 336.706 |

Die native Hausprobe spart 358 Physikdurchläufe. Die SIMD-Hausprobe spart 130 Durchläufe, während die Arbeit für Bruch und Rückführung insgesamt zunimmt. Bei zehn Kugeln sinkt die maximale Wachzahl nativ von 88 auf 81. In SIMD bleibt das Maximum 124, bei rund 22 % weniger wachen Kontaktpaaren über den Lauf.

### Wandzeit der abschließenden Laufpaare

Je Fall und Bauart liefen zwei kurze Kernproben nacheinander unter der gemeinsamen Messsperre. Beide Läufe lieferten denselben Endhash und dieselben Schrittberichte ohne Zeitfelder. Die Tabelle verwendet den Lauf mit dem kleineren Maximum. Die erfasste Hintergrundlast lag bei allen Läufen über 15 %. Die Zeiten bleiben Entwicklungsdiagnosen.

| Fall | Bauart | Kleinere Spitze | Physik an der Spitze | Teilschritte | Wache Körper vor Physik | Wache Kontaktpaare | Schritte über 25 ms | Hintergrundlast max. |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Haus | Nativ | 12,06 ms | 11,89 ms | 2 | 60 | 153 | 0 | 87,0 % |
| Haus | SIMD | 19,05 ms | 12,81 ms | 1 | 2 | 8 | 0 | 71,1 % |
| Zehn Kugeln | Nativ | 24,72 ms | 20,22 ms | 1 | 35 | 176 | 0 | 84,9 % |
| Zehn Kugeln | SIMD | 64,52 ms | 64,27 ms | 1 | 40 | 194 | 21 | 87,4 % |

Die SIMD-Spitze bei zehn Kugeln fiel auf Schritt 18 ohne neu eingefügten Körper und mit einem Physikschritt. Die Wachzahl und die Kontaktzahl blieben unter den Laufmaxima von 124 und 590. In der Entwicklungsprobe desselben Endstands lag das Maximum bei 24,91 ms. Davon entfielen 24,87 ms auf die Standprüfung, während noch kein Körper wach war. Die unterschiedlichen Spitzen geben bei dieser Rechnerlast keinen Nachweis für die 25-ms-Grenze.

Für 30 aufeinanderfolgende Schritte liegt das längste aufsummierte Zeitfenster im jeweils ausgewerteten Lauf bei 500,0 bis 725,6 ms. Je Schritt zählen mindestens 16,67 ms und bei Überschreitung die Kernzeit plus 1 ms. Das ist eine Untergrenze für den Worker-Takt. Nachrichten, Timer und Rendering fehlen. Die Browser-Abnahme für Zeitlupe ≥ 0,5 bleibt offen.

### Abschlussprüfungen und Artefakte

`build.ps1 test` meldet 26 bestandene Kerntests und 72/72 Referenzfälle. Die Fehlerprobe im isolierten Prüfcrate setzte die feste Teilschrittfolge aus `0a23ce9a` wieder ein. Der erweiterte Sweep-Test schlug bei der Erwartung fehl, dass ein abgebremster Körper weniger Teilschritte benötigt. Auf den Enddateien besteht der Test.

Der unabhängige Opus-Review fand keine Korrektheitsregression bei Gesamtzeit, Impulsberechnung oder Schlaf. Die Eindringgrenze bleibt bei 0,25 m. Der Kern prüft dafür auch die belegten Körperecken gegen die Geländeoberkante, unabhängig vom Zustand der Kontaktpaare.

`build.ps1 native`, `build.ps1 wasm-scalar` und `build.ps1 wasm-simd` bauten erfolgreich. Beide WASM-Smokes bestätigten den Dach- und Schaftaufprall und die ungebrochene Platte nach 0,498 m Absenkung. M und Einzelkugel lagen bei 20 und 16 Schritten.

Halle, Turm, Haus und zehn Kugeln lieferten je zwei identische Wiederholungen in allen drei Bauarten. Zellzahl und Masse waren in jedem Schritt exakt. Das größte Eindringen in Gelände betrug 0,1255 m. Die zehn Kugeln blieben bei höchstens 0,95 % Partikelzellen der Bruchstückzellen. Die Warteschlangen waren am Ende leer.

| Fall | Nativ bis Ruhe / danach stabil | Scalar bis Ruhe / danach stabil | SIMD bis Ruhe / danach stabil |
| --- | ---: | ---: | ---: |
| Halle | 26 / 1.015 | 26 / 1.023 | 26 / 1.004 |
| Turm | 0 / 918 | 0 / 1.025 | 0 / 899 |
| Haus | 0 / 3.224 | 14 / 2.956 | 11 / 3.097 |
| Zehn Kugeln | 0 / 1.985 | 0 / 2.141 | 0 / 2.190 |

| Endzustand | Halle | Turm | Haus | Zehn Kugeln |
| --- | --- | --- | --- | --- |
| Nativ | `e18033786fd4f447` | `313a0e977674787d` | `a4da50c410242e14` | `718446edf918be81` |
| Scalar | `1ab63e866480c911` | `ed4868609f296c16` | `a508f11f8d6a80cb` | `058ae958c2b2ebf9` |
| SIMD | `c501a47e6b2d5ad7` | `844594df491d91d8` | `e3cf1d42aaaff459` | `f5a8ca79e8a14aa0` |

| WASM-Bauart | SHA-256 |
| --- | --- |
| Scalar | `5d050575430321e559ddca40a59cceb8a4fec6f51c5c5c28e36b79950641a4f3` |
| SIMD | `3041448ef3d1340ffe63f566d77405899da0c9fcdc24e112b5f6541bcdfae4ef` |
