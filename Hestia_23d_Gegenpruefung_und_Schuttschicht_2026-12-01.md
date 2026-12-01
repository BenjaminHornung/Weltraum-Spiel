# Hestia Engine V2: Gegenprüfung 2.3c / 2.3d und berechnete Schuttschicht

**Prüfdatum: 1. Dezember 2026.** Gegenstand sind die verfügbare 2.3c-Übergabe, der auf GitHub veröffentlichte 2.3d-Quellstand, dessen veröffentlichte Binärdateien und Prüfarchive sowie die früheren Schutt- und Wasserprototypen. Es wurden keine Änderungen in das Produktrepository gepusht.

## Ergebnis und Abnahmegrenze

**Der veröffentlichte 2.3d-Stand ist als ausführbare Lieferung inkonsistent.** Der Branch enthält die neuen Quellen und neue Replay-Aufrufe, aber weiterhin beide WASM-Dateien der 2.3c-Basis. Die im 2.3d-Bericht genannten anderen Binärdateien stehen in den verfügbaren Dateien nicht zur Verfügung. Die eigene Ausführung der neuen 2.3d-Logik bleibt deshalb offen. Die vier nachgeladenen Prüfarchive enthalten Messungen, keine passenden ausführbaren Module.

Trotz dieser Grenze konnten die Quellen überprüft, die Archivdaten unabhängig nachgerechnet, die tatsächlich veröffentlichten Binaries unter Node ausgeführt und ein vollständiger realer Partikelstrom in einen selbst kompilierten C++-Schuttsolver übernommen werden. Kein Kontrolllauf mit dem alten Binary wird hier als 2.3d-Messung bezeichnet.

Die wichtigsten Ergebnisse sind:

1. **Standprüfung:** Abgetrennter Fels und erneut instabile Restkomponenten werden im neuen Quelltext besser erfasst. Eine beliebig lange, dünne Felsverbindung zum Boden gilt weiterhin als ausreichend tragfähig. Druckkontakt, Zugverbund und Bodenmarkierung brauchen getrennte Verträge.
2. **Dauereingriff:** Die Dachfreigabe in Schritt 15 ist in den archivierten 2.3d-Läufen nachvollziehbar. Der spätere Bruch in 182 statt 104 folgt aus der Bedienung der Körperbruchplanung nur jeden vierten Schritt. Andere Aufträge warten nachweislich noch deutlich länger.
3. **Drehkollision:** Der neue Radius ist um den Massenschwerpunkt geometrisch konservativ. Die Kappung auf acht Teilschritte und die Halbzellheuristik liefern trotzdem keinen allgemeinen Durchschlagschutz.
4. **Partikel:** Die 45,775 % sind ein Anteil an Bruchstücktransfers. Bezogen auf den ursprünglichen Zellbestand sind es im untersuchten 2.3d-Archiv 22,114 %. Der größte Partikelposten entsteht durch Körperplatzmangel.
5. **Weitere Materiallöschung:** Größere nicht platzierbare Rückführungsreste werden unmittelbar als entfernt gebucht und fehlen vollständig im Partikel-ABI. Im archivierten finalen Hallen-Kontrolllauf betrifft das 1.224 Zellen.
6. **Schutt:** Der C++-Prototyp erhält alle tatsächlich übernommenen Mengen exakt und setzt einen aktiven Zwischenstand bitgleich fort. Bei 4.096 Zellbesuchen je Schritt sind nach 30 Simulationssekunden aber erst 48,03 % des angenommenen Schüttvolumens abgelagert. Der Rest bleibt in räumlich zugeordneten Konten und Paketen. Das ist ein konservativer Forschungsstand, keine abgeschlossene Produktionsintegration und keine 60-Hz-Freigabe.

## Kennzeichnung der Belege

| Kennzeichnung | Bedeutung |
|---|---|
| **Quelltextbelegt** | Im gepinnten Quelltext selbst geprüft; kein Ausführungsnachweis des neuen Binaries |
| **Selbst ausgeführt** | Eigener Node-, Python- oder C++-Lauf; die verwendete Version wird genannt |
| **Archiv nachgerechnet** | Originale fremde Rohdaten neu ausgewertet; fremde Laufzeitmessungen bleiben fremde Messungen |
| **Gerechnet** | Nachvollziehbare Geometrie, Mengenrechnung oder explizit abgegrenztes Modell |
| **Annahme / Vorschlag** | Gewählte Modellparameter oder noch nicht implementierter Integrationsvertrag |
| **Offen / Vermutung** | Mit den verfügbaren Artefakten nicht ausgeführt oder nicht bewiesen |

## 1. Paket- und GitHub-Abgleich

### Gepinnte Stände

| Bestandteil | Stand |
|---|---|
| 2.3c-Basisbranch | `788bfde04655253db3af8183764af07a1f2c89de` |
| 2.3d-Branch | `d9a4b2dcd55a620f79827aba9d4d45d284b58749` |
| Commitzeit 2.3d | 1.12.2026, 09:00:52 MEZ |
| Separat vorgefundenes `main` | `e40592c113b72a8dc93725187f92cf948e07f44d` |
| 2.3c-ZIP, SHA-256 | `9030700fa93e224562cecf95e88615ad103d1d2d609bc8b2ab61a029ab1bbb12` |

**Selbst geprüft:** Alle 958 Einträge des Basis-Manifests stimmen. Von den 783 Kern-Dateien des gepinnten 2.3c-GitHub-Baums stimmen 18 direkt und 765 nach CRLF/LF-Normalisierung mit der Übergabe überein. Im 2.3d-Kernbaum stehen 791 Dateien: 15 sind gegenüber der Basis geändert, acht hinzugekommen, 768 inhaltlich unverändert. Die 32 tatsächlich heruntergeladenen Kerndateien und die 759 unveränderten Basisdateien wurden nochmals gegen die Git-Blob-IDs des 2.3d-Baums geprüft: **791 geprüft, null fehlend, null abweichend**. Ein beim Materialisieren hinzugefügter letzter Zeilenumbruch wurde nur dort entfernt, wo die resultierenden Bytes exakt den Git-Blob-Hash herstellen. Dieser Transportvorgang ist separat protokolliert.

Belege: `provenance/baseline_integrity.json`, `base_vs_github23c.json`, `base_vs_github23d.json`, `downloaded_source_integrity.json` und `verify_sources.py`. Die Änderungen betreffen unter anderem Bodenrollen, Stand-Fixpunkt, Arbeitssteuerung, Fugenbesitz, Rückführung, belegte Körperbox, neue Szenen und Hash-/Replay-Verträge. Der mitgelieferte Rapier-/Parry-Code ist gegenüber der Basis unverändert; neu sind dort Dokumentation beziehungsweise Zeilenendregeln.

### Entscheidend: Quellen und Binaries passen nicht zusammen

| Variante | Tatsächlich auf 2.3d veröffentlicht und selbst ausgeführt | Im 2.3d-Bericht genannter Kandidat |
|---|---|---|
| Scalar | `b32e6377c2bf46474be62a2453ce5e955a7087e048f431470a9bc2d8b6265a16` | `524350e76a65701cda7ecfbcc001153880160aff0e8b1bb6222ce6710b7a09f1` |
| SIMD | `351686edbd22e9b4dea18dd69a40d50c620b7f8d489345223879ff39aca2f144` | `61cc6c09f8ee9c0076264bb30bb436bd121bcd8286901596d332d361a1ea0e2e` |

Die Kandidatenkennungen sind im Reproduktionsharness als Prüfwerte hinterlegt. Beide tatsächlich veröffentlichten Dateien sind byteidentisch mit der Basis; Scalar hat 2.806.398 und SIMD 2.926.438 Bytes. Belege: `provenance/wasm_github_vs_base.json` und `audit_replay/published_abi_hash_probe.json`.

**Selbst ausgeführt:** Der neue mitgelieferte Replay-Aufruf scheitert mit `TypeError: world.scene_version is not a function`. Den veröffentlichten Modulen fehlen außerdem `material_version` und `work_limits`. Eine neue Szene mit ID 14 wird bereits vom alten Konstruktor zurückgewiesen. Das ist ein reproduzierbarer Lieferfehler und nicht bloß eine abweichende Dokumentationsnummer.

Die vier geprüften Archive heißen `WASM-GEGENPROBE`, `NATIVE-DAUER-AB`, `NATIVE-DAUER-WINKEL` und `NATIVE-DAUER-NACHLAUF`. Ihre Dateihashes stimmen mit den veröffentlichten LFS-Objekten. Das sichert die Identität der Rohdaten, beweist aber weder ihre Entstehung auf diesem Rechner noch eine Verfügbarkeit der zugehörigen Binaries.

## 2. Standregel, Felsgruppen, Höhlen und zurückgeführter Schutt

### Was die neue Regel tatsächlich entscheidet

**Quelltextbelegt:** Die alte szenenweite Fundamenthöhe wurde durch Markierungen für ursprünglichen Fels und einen nachgewiesenen vertikalen Bodenpfad ersetzt. Wird ein tragender Säulenvoxel entfernt oder eine vertikale Fuge geöffnet, werden darüberliegende Säulenmarkierungen entwertet. Seitlich angebundener Fels wird über intakte Flächen bis zu einem nachgewiesenen Bodenpfad verfolgt. Abgetrennter Fels fließt mit seiner Masse in die Strukturprüfung ein. Die besondere Verankerung bei `y=0` bleibt bestehen. Sie ist eine Weltrandannahme, keine vollständig von der Weltgeometrie unabhängige Gründungsregel. [Quelle S2]

**Selbst ausgeführtes Modell:** Alle 490 Belegungs-/Fugenkombinationen einer 3×2×1-Felswelt wurden gegen einen unabhängigen Boden-BFS geprüft. 9.024 Abfragen mit variierter Reihenfolge und Arbeitsportion ergaben keine Abweichung. Das untersucht die Graphentscheidung bei unveränderter Geometrie während einer Suche.

### Gefundene Grenzen

**Gerechnet:** Eine 160 Zellen beziehungsweise 20 m lange Felslippe von einer Zelle Dicke bleibt durch genau eine seitliche Felsfuge am Boden fest und kann am Ende weiter eine Strukturzelle tragen. Dieselbe Geometrie mit denselben Massen, aber der Rolle „Struktur“, kippt. Die Markierung umgeht damit die für Strukturzellen geltende Last-/Überhangprüfung. 20 m überschreitet auch sämtliche eingetragenen `cantileverM`-Werte der aktuellen Materialtabelle, deren Maximum 14 m ist. Das ist ein nachgewiesener Unterschied der Regeln, kein eigener Bruchversuch an realem Gestein.

Öffnet die letzte Felsfuge, werden im Modell alle 160 Felszellen korrekt zur beweglichen Masse. Mit einer zusätzlichen rechten Stütze umfasst die kippende Gruppe 163 Zellen; ihr Schwerpunkt liegt bei x=82,463 Zellkanten, während die verbliebene Auflage nur [160,161] umfasst. Der neue Pfad behebt somit den alten Fehler, abgetrennten markierten Fels pauschal als unbeweglichen Grund zu behandeln.

**Quelltextbelegt und Modell:** Die Auflagehülle projiziert Kontaktflächen auf X/Z. Sie unterscheidet damit keine Zug- von Druckrichtung und ersetzt keinen lokalen Lastpfad. Auch ein Kontakt oberhalb einer hängenden Zelle kann in der Projektion „tragen“. Die Materialfestigkeit einzelner tragender Felsverbindungen wird in diesem Bodenpfad nicht geprüft.

### Eigene WASM-Gegenprobe

**Selbst ausgeführt, 2.3c-Kontrollbinary:** Vier Schnitte an der Sprengplatzecke entfernen 256 Zellen und schaffen eine Höhle unter einer seitlich verbundenen 4×8×4-Gruppe. Sie bleibt über 110 geprüfte Schritte Terrain. Der fünfte Schnitt öffnet die letzte Brücke. Unter normalem Budget erscheinen alle 128 erwarteten Zellen gemeinsam im dritten Schritt als Körper. Dieser Test bestätigt den Zusammenhangspfad des verfügbaren Binaries; er führt die neue 2.3d-Felsrolle nicht aus.

### Zurückgeführtes Material als Auflager

**Quelltextbelegt:** 2.3d trägt an den Kontakten zurückgerasterter Körper zu vorhandenem Gelände offene Fugen ein und erhält Binnenfugen über Kinder hinweg. Oberhalb von y=0 bekommen zurückgeführte Zellen die Strukturrolle. Bei y=0 erzeugt `insert` wieder `ROCK` und `BEDROCK_COLUMN`, unabhängig von offenen Außenfugen. Diese Ausnahme muss beim späteren Welt-/Schuttvertrag ausdrücklich behandelt werden.

Zwölf flach aufliegende Modellzellen mit offenen äußeren Fugen sind graphisch vom Boden getrennt, obwohl physisch ein Druckauflager vorhanden ist. Eine spätere Zusammenhangsprüfung kann sie deshalb erneut als dynamisch behandeln. Ein dauerhaftes Hin-und-her zwischen Raster und Körper ist eine **Vermutung**, kein hier ausgeführter 2.3d-Lauf. Die Unterscheidung zwischen zugfestem Verbund und belastbarem Druckkontakt fehlt weiterhin als allgemeiner Vertrag.

**Selbst ausgeführt, 2.3c:** Eine 384-Zellen-Gruppe wird in Schritt 60 zurückgeführt. Nach Eckenschnitt in 61 wird bis 170 keine ihrer verbliebenen Zellen erneut dynamisch. Der neue native 2.3d-Test verlangt einen anderen Verlauf. Seine tatsächlichen Koordinaten sind gegenüber `RISSE.md` um eine Zelle in X/Z verschoben; der Bericht wurde deshalb nicht ungeprüft als Geometriequelle übernommen. Details und Rohdaten: `audit_stability/TEILBERICHT.md`, `raw/ground_model.json`, `raw/*corner*`, `raw/*single_cut_return*`.

## 3. Wiederholte Standprüfung, Kettenreaktionen und Budget

**Quelltextbelegt:** Die Wiederholung startet nur, wenn tatsächlich mindestens eine neue Fuge geöffnet wurde und Restseeds existieren. Ohne neue Eingriffe, Einbauten oder Rückführungen ist die Menge noch geschlossener Fugen in einer endlichen Welt streng abnehmend. Eine unendliche Folge dieser Standwiederholungen ist unter diesen Voraussetzungen ausgeschlossen. Das ist ein Terminierungsargument für einen unveränderten endlichen Zustand, keine garantierte Latenz bei weiterem Beschuss. [S2]

**Selbst ausgeführte Modelle:** Der frühere 21-Zellen-Fall liefert zuerst vier Überhangzellen und danach 17 kippende Restzellen, mit Fragmentgrößen 1, 3, 8 und 9. Eine neu konstruierte Kette aus zwei verbundenen Balken ergibt **24 → 29 → 17**, zusammen 70 Zellen in 13 Teilen. Teilbudgets 6, 16 und 250 ändern das Ergebnis nicht. Die kleinen Werte 6 und 16 sind Modellportionen; die öffentliche WASM-Konfiguration erlaubt mindestens 250 Einheiten.

**Das Arbeitsbudget ist dennoch keine strikte Kostenobergrenze.** Kontaktpunktaufbau, Sortierung und konvexe Hülle, die Anwendung sämtlicher Fugen und die Aufbereitung aller Restseeds bleiben atomar. Eine Hüllenabfrage kann pro gezählter Zelle viele Hüllenkanten prüfen. Wiederholungen können im ungünstigen Fall große Reste mehrfach lesen; aus endlich vielen Fugen folgt keine kleine Gesamtarbeit. Auch die Bauwerkskonstruktion führt initiale Standarbeit mit unbeschränktem Budget aus.

**Selbst ausgeführt, alte veröffentlichte WASM:** Bei vier wirksamen 4³-Schnitten im selben Schritt wurden 256 Einheiten bei einem zulässigen Budget von 250 gemeldet. Später meldet der alte Übergabepfad 548/250. **Nur die erste Überschreitung ist aus dem neuen Quellpfad weiterhin ableitbar:** Bereits ausgeführte Direktentfernung wird mit `work.charge(...)` ohne Kappung abgebucht. Die 548er-Übergabe ist kein neuer 2.3d-Nachweis, weil dieser Pfad inzwischen Teilzahlungen verwendet.

**Vorschlag:** Die Physikregeln benötigen neben Zellbesuchen getrennte Budgets für Kontakt-/Hüllenarbeit, Colliderbau und atomare Veröffentlichung. Eine begrenzte Eingangsaufnahme muss wartende Arbeit sichtbar halten. „Einheiten“ dürfen nicht mit tatsächlich besuchten Zellen oder Millisekunden gleichgesetzt werden. Belege: `audit_stability/raw/fixed_point_model.json`, `src/work.rs`, `src/stability.rs`, `src/physics.rs:915ff,1533ff`.

## 4. Warum der Bruch von Schritt 104 auf 182 wandert

**Archiv nachgerechnet:** Alle 20 finalen WASM-Zeitreihen wurden ausgewertet. Wiederholungen desselben Falls besitzen identische semantische Schrittfolgen. Für Scalar gilt:

| Ereignis | Ohne Fernschnitte | Mit 240 wirksamen Fernschnitten |
|---|---:|---:|
| Dachkörper mit 100.352 Zellen | 15 | 15 |
| Aufprallauftrag vorgemerkt | 72 | 72 |
| Erster Terrainaufprallschaden | 73 | 73 |
| Erste Körperbruchplanung | 74 | 74 |
| Zahl Schritte mit Bruchplanung | 27 | 27 |
| Übergabe an 25 Kindkörper | 104 | 182 |
| Erste Rückführung | 229 | 313 |

**Quelltextbelegt:** Bei konkurrierendem Schaden bedient der Scheduler Rückführung in Schritten mit `step % 4 == 0` und Körperaufprall in Schritten mit `step % 4 == 2`. Der zusätzliche spätere Arbeitszweig verlangt unter anderem ausbleibende Direktänderungen und freie Aufgabenlisten. [S3]

Die tatsächlich gemeldeten Planungstakte sind mit Fernschnitten **74, 78, 82, …, 178**, anschließend Übergabe in 182. Die Kontrolle plant in 74, 76, 78 und dann in jedem Schritt von 80 bis 103. Die Differenz von 78 Schritten entspricht **1,30 Simulationssekunden**. Die Zahl der Planungsaufrufe ist gleich; daraus folgt keine Gleichheit ihrer CPU-Zeit. Die Anfangskollision ist nicht 78 Schritte später.

**Weitere nachgerechnete Wartezeit:** Im nativen 2.3d-Kugelarchiv sind bei Schritt 1.200 bereits 208 Pläne angenommen und 137 fertig, also 71 offen. Mindestens ein offener Plan ist dann mindestens 639 Schritte alt. Die größte beweisbare Altersuntergrenze beträgt **848 Schritte bei Schritt 1.419**, also 14,13 Sekunden. `oldestQueuedWaitSteps` meldet dort null, weil es diese Frakturpläne nicht allgemein erfasst. Das Argument benötigt keine Annahme über FIFO: Bis zum betreffenden früheren Tick waren mehr Pläne angenommen als insgesamt abgeschlossen.

Von 1.459 bis 1.730 ist mindestens ein Plan offen, ohne dass ein einziger Plan abgeschlossen wird. Die lange Ruheprobe verarbeitet schließlich alle 223 Pläne; alle Wartelisten sind dauerhaft ab 5.982 leer, 60 Ruheschritte werden in 6.524 erreicht. Diese endlichen Daten beweisen starke Benachteiligung und lange Nacharbeit, keine unendliche Blockade.

**Quelltextbelegt:** Zusätzlich hängt das Erzeugen neuer Haufenkörper ausdrücklich an `!had_direct_changes`. Bei lückenlos wirksamen Eingriffen fehlt dort ein Spawn-Zeitfenster. Dieser separate Fall wurde nicht als eigene Haufenserie ausgeführt.

**Selbst ausgeführte 2.3c-Kontrollen:** Standard/Fernschnitt/Leerbefehle/Aufpralldruck liefern Dachfreigaben 50/294/50/50 und Brüche 139/383/135/393. Der Unterschied zu den neuen Archivwerten bestätigt praktisch die Binärzuordnung. Details: `audit_scheduler/BERICHT.md`, `archiv/fernvergleiche.json`, `native_fallvergleich.json`, `nachlauf.json`.

## 5. Drehradius und Durchschlagen

**Quelltextbelegt und gerechnet:** Für eine belegte lokale Box `[0,size]` und lokalen Massenschwerpunkt `c` verwendet der Kern

\[
r=\sqrt{\sum_i\max(|c_i|,|size_i-c_i|)^2}.
\]

Jede belegte Voxelecke liegt innerhalb dieser Kugel. Eine Rotation erhält ihren Abstand vom Schwerpunkt. Die Schranke `|ω| r` ist deshalb konservativ; das Ersetzen der gröberen Chunkhülle durch diese Box macht den Radius nicht an sich unsicher. Ein einfaches Halbieren der Boxdiagonale wäre bei versetztem Massenschwerpunkt falsch, wird aber gerade nicht verwendet. [S4]

**Selbst ausgeführte Geometrieprüfung:** 177.568 belegte Ecken aus 800 deterministisch erzeugten zusammenhängenden Formen verletzten die Schranke nicht. Die unzulässige halbe Boxdiagonale unterschätzte dagegen 129 dieser Formen. Das ist eine Float64-Modellprüfung, kein formaler Nachweis jeder Float32-Rundung.

| Gerechneter Gegenfall | Ergebnis |
|---|---|
| 8-m-Stab rotiert mit 12 rad/s um seine Längsachse | Boxradius 4,001 m statt tatsächlichem Achsenradius 0,0884 m; 13 angeforderte, acht erlaubte Teile, obwohl für den maximalen Eckweg ein Teil genügt |
| 96 m/s nahe Terrain | 26 Teile nach Halbzellregel, auf acht gekappt; 0,2 m Weg je Teil statt höchstens 0,0625 m |
| 8-m-Stab rotiert mit 100 rad/s um Querachse | 107 angeforderte, acht erlaubte Teile; rund 0,834 m Bogenwegbound pro Teil |

Der letzte Fall wurde mit einem konkreten Rasterhindernis nachgerechnet. Eine Verschiebung des Aufbaus um (8;5;0,0625) m legt den Terrainwürfel in Zelle `[93,43,0]`. Alle neun Endposen über einen Tick sind überlappungsfrei. Zwischen den ersten beiden Endposen, bei 0,104167 rad, überlappt der Stab den Würfel; die kleinste Überdeckung der vier 2D-Trennachsen beträgt rund 0,07945 m. Beide Körper überlappen auch in Z.

**Grenze des Befunds:** Diese Rechnung widerlegt die allgemeine geometrische Garantie einer bloßen Endposenprüfung mit acht Teilen. Sie ist kein beobachteter Rapier-Durchschlag und behauptet nicht, dass die Hallenbedienung genau diesen 100-rad/s-Zustand erzeugt. Spekulative Kontakte könnten den konkreten Fall zusätzlich abfangen. Strukturszenen aktivieren im geprüften Insertionspfad nicht Rapiers Körper-CCD; dessen Aktivierung ist auf den Haufenpfad begrenzt.

Auch zwei diagonal gegeneinander bewegte Voxel können bei je 0,04243 m Einzelweg, jeweils unter einer halben Zelle, zwischen freien Endposen 10 mm überlappen. Relativbewegung und Streifkontakte gehören deshalb in zusätzliche echte CCD-Abnahmetests.

Das Diagnosearchiv mit 225 Teilschrittentscheidungen liefert hierfür keinen Gegenbeweis: Seine Vergleichsroutine prüft nur bereits mehrteilig behandelte Paare und klemmt alternative Anforderungen auf die bestehende Zahl. Eine notwendige Erhöhung kann sie so konstruktionsbedingt nicht finden. Belege: `audit_stability/raw/radius_model.json`, `raw/angular_archive_check.json`, `audit_replay/angular_counterexample.py/.json`.

## 6. 120 Kugeln: Ursachen, Nenner und vermeidbare Partikel

### Die 45-%-Zahl richtig einordnen

**Archiv nachgerechnet:** Die native 2.3d-Winkelprobe beginnt in Schritt 1, trifft im 12×10-Raster alle zehn Schritte und endet nach 1.800 Schritten. Die formale Zeitabnahme mit Start in 61 ist eine andere Zeitreihe und wird nicht vermischt.

| Quelle | Gruppen | Partikelzellen |
|---|---:|---:|
| Körperfähige Stücke ohne freien Platz | 773 | 23.698 |
| Gewöhnliche Fragmente unter acht Zellen | 4.968 | 8.174 |
| Einzelchips beim Körperbruch | 173 | 173 |
| Terrainchips beim Aufprall | 102 | 567 |
| Kleine Rückführungsreste | 11 | 25 |
| **Gesamt** | **6.027** | **32.637** |

Die **32.045 / 70.005 = 45,775 %** beziehen sich auf Bruchstücktransferzellen. Dieselbe Ursprungszelle kann bei Terrainfreigabe und späterem Körperbruch erneut im Transfernenner vorkommen. Alle Partikelquellen zusammen entsprechen **32.637 / 147.584 = 22,114 %** der anfänglichen einmaligen Zellmenge. Nach Schritt 1.200 waren erst 4.426 Partikelzellen entstanden; **28.211 entstehen erst im zehnsekündigen Nachlauf**.

### Regeln, die diese Mengen erzeugen

**Quelltextbelegt:** Kleine Fragmente unter der Schwelle acht werden Partikel. Bei ausgeschöpfter Körperzulassung und ausreichendem Wartealter können auch größere Stücke umgewandelt werden: bei 8 bis 63 Zellen nach 60 Schritten, ab 64 Zellen nach 180. Unter den berechtigten Terrainkandidaten werden kleine Stücke bevorzugt ausgesondert, bei Gleichstand weiter entfernte. Bei freien Plätzen zählen Alter, Entfernung und deterministische Koordinatenreihenfolge. Der Körperbruch behält bei Überzeichnung bereits die größten erlaubten Kinder und nutzt den frei werdenden Elternplatz. Ein Limit von 240 ist daher eine Zulassungsregel, keine garantierte Obergrenze aller durch Kontakte wieder erwachten Körper. [S3]

Aus Zellflüssen je Tick sind mindestens 21.023 der 23.698 Überlastzellen der Terrainfreigabe und mindestens 2.566 dem Körperbruch zuzuordnen. Nur 109 bleiben zwischen diesen Untergrenzen offen.

### Wie viel ist durch eine andere Reihenfolge vermeidbar?

Eine einzelne belastbare Zahl für den finalen 2.3d-Scheduler liegt nicht vor. Die folgenden drei Rechnungen beantworten unterschiedliche Fragen:

| Versuch | Ergebnis | Aussagegrenze |
|---|---:|---|
| Archivierter 2.3d-Zwischenstand: gebremste Zulassung gegenüber `intersect` | 38.305 → 32.793 Bruchpartikelzellen, also 5.512 weniger | Geänderter Zwischenstand; teuerstes 60-Tick-Mittel steigt von 14,97/14,68 auf 18,00/17,60 ms |
| Eigener 2.3c-Ereignisstrom, größte Stücke zuerst unter gleichen beobachteten Kandidaten desselben Ticks oder fester 60-Tick-Fenster | **0 zusätzliche Zellen** | Eingefrorene Ausgabekandidaten, keine Liste aller noch wartenden Kandidaten |
| Derselbe Strom mit Kenntnis aller zukünftigen Kandidaten | Obergrenze **15.607 Zellen** in 196 Tauschen | Unrealistische Voraussicht; Kontakte, Folgeschäden und Platzverfügbarkeit werden künstlich unverändert gehalten |

Die 23.698 Überlastzellen sind deshalb keine nachgewiesene Einsparung durch bloßes Umsortieren. In eigenen echten 2.3c-Läufen ändern umgekehrte beziehungsweise zeilenweise wechselnde Trefferfolgen das Gesamtaufkommen von 35.123 auf 34.958 beziehungsweise 35.265 Zellen. Ein Limit von 800 liefert bis 1.800 nur 2.710 Partikelzellen, lässt jedoch 470 wache Körper und 3.875 Freigaben offen. Diese Rechnung wäre als dauerhafte Partikelvermeidung irreführend.

### Material, das gar kein Partikel wird

**Quelltextbelegt und Archiv nachgerechnet:** Bei mindestens acht nicht platzierbaren Zellen eines rückgeführten Körpers verbucht der Kern den gesamten Rest als direkt entfernt. Im finalen Scalar-Hallen-Baselinearchiv sind das **1.224 Zellen / 4.303,125 kg bei zwölf von 25 Rückführungen**. Mit Fernschnitten sind es **151 Zellen / 530,859375 kg bei fünf Rückführungen**. In der nativen Winkelprobe tritt dieser spezielle Fall nicht auf; der Befund wird nicht in deren Partikelzerlegung hineingerechnet.

Eine vollständige Schuttschicht muss auch vor dieser Ausbuchung ansetzen. Nur `particle_positions`, `particle_velocities` und `particle_cell_counts` abzufangen genügt nicht. Rohdaten und Berechnung: `audit_scheduler/archiv/23d_native_particle_ticks.csv`, `reihenfolge_modell_23c.json`, `rueckfuehrverluste.json`.

## 7. Zustandsprüfsumme, Aufzeichnung und bitgleiche Fortsetzung

**Quelltextbelegt:** Die neue Hashroutine erfasst jetzt unter anderem Konfiguration, Arbeitslimits, Geschwindigkeiten, Kräfte, Schlafzeiten, interne Fugen, viele Kontakt-/Warmstartdaten und fortsetzbare Hestia-Arbeitszustände. Das ist eine erhebliche Erweiterung gegenüber 2.3c. Die Browseraufzeichnung bindet Tickbefehle an Seed, Szene, Materialversion, Limits und tatsächlichen WASM-SHA-256. [S5]

**Trotzdem fehlt ein vollständiger Ladepfad.** Das neue Replay erzeugt eine frische Welt und spielt alle Ticks erneut ab. Ein beliebiger gespeicherter Zwischenstand wird nicht importiert. Für direkte Fortsetzung fehlen insbesondere:

- Ein vollständiger Hestia-Snapshot samt dokumentierter Schritt-/Ausgabegrenze und noch nicht eingereichten Worker-Eingaben.
- Der vollständige fortsetzungsrelevante Rapier-Zustand oder ein nachweislich gleichwertiger kanonischer Wiederaufbau. Dazu gehören Arena-Freilisten und Generationen, Insel-/Broadphase-/Narrowphasezustand, Collider und die persistenten Solver-/Kontaktstrukturen.
- Eine versionierte Material-/Geometrie- und Arbeitszustandsserialisierung sowie der spätere Schutt-/Wasserzustand mit Paketen, Resten, Schlafdaten und Ereignisbestätigungen.
- Laufende Save/Load-Gegenproben mit identischen Folgeeingaben, nicht nur ein Endhash nach einem Replay ab Ursprung.

Die vendorte Rapier-Quelle dokumentiert ausdrücklich, warum das Weglassen von Solverkontakten schlafender Körper nach dem Laden einen Schritt ohne Kontaktauflösung verursachen kann. Hestia aktiviert ihr `serde-serialize`-Feature im geprüften Cargo-Vertrag nicht. FNV-1a mit 64 Bit ist eine Abweichungsprüfung, keine Zustandsdatei und kein Kollisionsfreiheitsbeweis.

**Selbst ausgeführt am veröffentlichten alten Binary:** Zwei Welten mit unterschiedlichen ausstehenden Schnitten besitzen denselben Hash `b40733c97c38a0aa`. Nach dem ersten Schritt werden daraus `5d8a91df5ce50394` und `f564593dc066cc18`. Das belegt die alte Hashlücke im ausgelieferten Artefakt. Es widerlegt nicht die erweiterte neue Hashquelle.

`take_changes` leert Puffer und verändert den veröffentlichten Terrainzustand. Seine Abholfrequenz gehört deshalb in den Vertrag, insbesondere weil diese Puffer jetzt mitgehasht werden. Der vollständige Teilbericht mit Primärquellen steht in `audit_replay/REPORT.md`.

## 8. Status der zehn alten Befunde

Die Nummerierung folgt dem tatsächlichen früheren unabhängigen Gutachten und der 2.3c-Gegenprüfung. „Im Quellpfad behoben“ bedeutet hier ausdrücklich keine neue eigene 2.3d-WASM-Ausführung.

| Nr. | Alter Befund | Status am 2.3d-Quellstand und vorhandener Nachweis |
|---:|---|---|
| 1 | Entfernte Dauereingriffe blockieren Freigabe und fördern Partikelverlust | **Teilweise behoben.** Dachfreigabe 15 im Archiv, Leerbefehle neutral; Aufprallbruch weiterhin 104 → 182, andere Arbeit wartet bis mindestens 848 Schritte. |
| 2 | Gemessene Wandzeit beeinflusst den Kernzustand | **Der beschriebene Kernfehler bleibt im Quellpfad behoben.** Zulassung hängt an Zustands-/Einheitenwerten; gemessene Zeiten sind Berichtsgrößen. Neue eigene 2.3d-Uhrenvariation offen. Live-Eingang muss weiterhin Ticks erhalten. |
| 3 | Körperlimit eins blockiert den Aufprallbruch | **Blockade im Archiv behoben, räumlicher Erhalt offen.** Bruch 104; ein Kind mit 6.584 Zellen bleibt, 93.768 Zellen werden Partikel. |
| 4 | Atomare Brucharbeit und allgemeine 270-Körper-Annahme | **Teilweise behoben.** Fortschrittscursor und Teilzahlungen verbessert; Hülle, Sortierung, mehrere Übergaben und Direktedits bleiben nicht streng begrenzt. Zulassungsgrenze ist kein Echtzeitbeweis. |
| 5 | Verlorene Binnenrisse und verschobene Materialkoordinaten | **Die beschriebenen Besitz-/Koordinatenpfade sind in der Quelle korrigiert.** Fugen gehen an Kinder und zurück ins Terrain. Native Testquellen vorhanden; eigener neuer Rust-/WASM-Nachweis fehlt. |
| 6 | Speichervervielfachung im Zusammenhangsindex | **Offen.** Materialslots, optionale Fugenslots, Labels, Mitglieder und Randlisten sowie Cache ohne allgemeinen Verdrängungsvertrag bleiben bestehen. Keine neue Produktionsspeicherzahl behauptet. |
| 7 | Ungeladen, bekannte Luft und persistente Zwischenjobs nicht getrennt | **Offen.** Produktpfad schließt `UnknownBoundary` weiterhin aus; vollständiger Streaming-/Ladevertrag fehlt. |
| 8 | Zusammenhang als Tragfähigkeit; Schutt verschweißt | **Teilweise behoben.** Felsrollen, Restprüfung und äußere Fugen verbessern konkrete Fälle. Bodenrollen umgehen weiter lokale Tragfähigkeit, Druckauflager sind nicht Zugfugen, y=0 bleibt Sonderfall. |
| 9 | Summenbilanz statt räumlichem Materialbestand | **Offen und zusätzlich konkretisiert.** Partikel verschwinden visuell nach 36 Schritten; Material/Geometrie fehlen im ABI; größere Rückführungsreste werden sogar ohne Partikel ausgebucht. Der C++-Versuch ist separat. |
| 10 | GPU-/Tickmessung als sichtbare Wandzeitgarantie | **Nicht unabhängig geschlossen.** Verbesserte Messdokumentation ersetzt weder tatsächlichen Präsentationszeitpunkt noch eigenen Browser-/GPU-Test. In diesem Auftrag wurden Node- und C++-Läufe ausgeführt. |

### Status der fünf Folgerungen aus der 2.3c-Gegenprüfung

| Folgerung | Neuer Status |
|---|---|
| 1. Fortschritt auch bei Daueränderungen, lokale Abhängigkeiten und feste Übergabekontingente | **Teilweise umgesetzt.** Dachfreigabe verbessert; Taktbenachteiligung, Rückstau und unvollständige Altersmetrik bleiben. |
| 2. Nach eigener Trennung den verbleibenden Rest erneut prüfen | **Im Quellpfad umgesetzt; Modelle bestätigen 4 → 17 und 24 → 29 → 17.** Eigene neue 2.3d-WASM-Ausführung offen. |
| 3. Zwölf-Voxel-Auflage und teilweisen Stützverlust als echten Rapier-Test absichern | **Konkreter nativer Test und konservative Rückstellungslogik vorhanden.** Berichtsangaben sind fremde Ausführung; eigener Lauf und umfassende Seitenreibungsfälle bleiben offen. |
| 4. Parry-Kontaktbitnachweis enger formulieren und direkt prüfen | **Verbessert.** Vertrag auf 0,125 m und Standard-Dispatcher begrenzt; echter Vorher-/Nachher-Kontaktvergleich als Quelltest vorhanden. Bericht nennt 12 Frames/45 Kontakte; hier ohne Rust-Toolchain nicht neu ausgeführt. Keine allgemeine Freigabe anderer Zellgrößen/Dispatcher. |
| 5. Besitzer-, Lade-, Material- und vollständige Speicherverträge vor großer Welt | **Teilweise erledigt.** Binnenfugen und Hashumfang verbessert. Räumlicher Materialtransfer, ungeladene Bereiche und vollständiger Engine-Checkpoint bleiben offen. |

## 9. Gemeinsame Mengeneinheit für Schutt und Wasser

**Entscheidung:** Intern wird eine volle 0,125-m-Zelle durch

\[
Q=\operatorname{kgV}(255,65536)=16\,711\,680
\]

Volumenquanten beschrieben. Beide alten Nenner sind teilerfremd. Ein Quantum hat das Volumen `1/(512·Q)` m³, rund `1,16872·10^-10` m³. Die hohe Auflösung dient exakter Migration und Buchhaltung; sie behauptet keine physikalische Genauigkeit im Nanometerbereich.

| Altes Format | Exakte Migration |
|---|---|
| Loser Füllwert `d` von 0 bis 255 | `q = d · 65.536` |
| Wasserfüllwert `w` von 0 bis 65.536 | `q = w · 255` |

Ein u16 kann den vollen Wasserwert 65.536 nicht darstellen. Q passt einschließlich Vollzustand in 24 Bit, praktisch wird u32 verwendet. Gegenüber einem bereits nötigen u32-Wasserkanal entstehen durch die gemeinsame Einheit keine weiteren Bytes je Kanal. Konten und Pakete nutzen u64; Überläufe der Mengenaddition/-multiplikation werden geprüft. Eine spätere Rückprojektion auf ein altes Format muss Teilbarkeitsreste behalten und ist für beliebige neue Verteilungen nicht automatisch verlustfrei.

**Reichweitengrenze der Zähler:** Ein einzelnes u64-Volumenkonto in dieser feinen Einheit reicht für rund 2,156 km³. Das Stoffkonto mit Faktor b=3 reicht für rund 0,719 km³ kompakten Feststoff. Für einen Block und die gemessene Szene ist das ausreichend; ein weltweites Planeteninventar sollte hierarchische Konten und u128-Summen benutzen. Der Referenzsolver bricht bei Mengenüberlauf ab, er wickelt den Zähler nicht still um.

### Auflockerung ohne Stoffverlust

Für Stoff m gelte die **angenommene**, rationale Dichtebeziehung `ρ_bulk / ρ_solid = a_m / b_m`. Eine ursprüngliche Festzelle führt `Q·b_m` Stoffeinheiten, ein loses Volumenquant `a_m` Stoffeinheiten. Für `n` Festzellen und vorhandenen Rest `r`:

\[
q=\left\lfloor\frac{nQb_m+r}{a_m}\right\rfloor,\qquad
r'=(nQb_m+r)\bmod a_m.
\]

Damit gilt exakt `nQb_m+r = a_m q+r'`. Bei `a/b=2/3` werden aus einer Festzelle 1,5 Schüttzellen; der Quotient ist mit Q exakt. Der Test mit `7/9` prüft ausdrücklich einen nicht verschwindenden Rest. Reste besitzen Material und Ort. Der Prototyp bewegt subquantisierte Reste noch nicht mit einer Explosion; im realen Kontrollstrom mit 2/3 ist der Rest durchgehend null.

Pro Stoff und Schritt wird geprüft:

\[
I_m=a_m(G_m+P_m+W_m+X_m)+R_m.
\]

`I` ist Eingang in Stoffeinheiten, `G` Raster, `P` aktive Pakete, `W` örtliche Wartepakete, `X` räumliches Randkonto und `R` Rest. Wasser besitzt parallel ein Volumenkonto mit Faktor eins. Jede Umlagerung zieht einmal ab und addiert einmal; Explosion und Verdrängung sind Besitzerwechsel, keine Löschung.

## 10. Datenvertrag je Zelle und Block

Der ausführbare Referenzsolver führt echte dreidimensionale 16³-Blöcke. Der lokale Index ist wie in Hestia `x+16y+256z`; negative Weltkoordinaten benutzen Floor-Division. Ein Block hat 2 m Kantenlänge und 8 m³ geometrisches Volumen.

| Feld im C++-Referenzdatensatz | Typ / Semantik |
|---|---|
| `solid` | int; 0 ist freie Zelle, sonst Eingangs-Material-ID plus eins |
| `loose[8]` | Acht u32-Mengen, jede modellierte Stoffart bleibt separat erhalten |
| `water` | u32-Wassermenge |
| Zellinvariante | Fest belegt genau die Zelle; sonst Summe aus losen Mengen und Wasser ≤ Q |
| Paket | Position, Material, u64-Menge, diskreter Startvektor, Ursprung und angenommene Reichweite |
| Block/Solver | Sparse-Zellen, geordnete aktive Queue, Dedup-Index, Edit-/Paketlisten, lokale Wartekonten |
| Persistenz | Mengen, Reihenfolgen, Schlaf-/Wartezustand, Ursprung, Cursor und Tick |

Im Partikeladapter bedeutet Material-ID 0 ausdrücklich **unbekannt**. Das darf nicht mit Hestias Material 0 „air“ verwechselt werden. Der Adapter führt den unbekannten Stoff in einem eigenen belegten Kanal. Das ABI liefert keine Stoffzusammensetzung. Daher sind exakte ursprüngliche Kilogramm pro abgelagerter Gruppe nicht rekonstruierbar, obwohl die Engine die globale Partikelmasse getrennt meldet.

### Speicherrechnung

| Layout | Zellpayload | Payload je 16³-Block | Status |
|---|---:|---:|---|
| Nur ein u32-Mengenkanal | 4 B | 16 KiB | Rechenbasis |
| Kompakter Hauptstoff: Fest-ID, Los-ID, zwei Flags/Reservebytes, lose Menge, Wasser | 12 B | 48 KiB | Produktionsvorschlag; echte Mischungen brauchen zusätzlichen Seitenspeicher |
| Ausführbare Referenz: Festcode, acht Mengen, Wasser | 40 B | 160 KiB bei dichter Belegung | Gemessenes `sizeof(Cell)`; tatsächlicher Code benutzt Sparse-Baumknoten |

Zum kompakten Vorschlag kämen beispielsweise zwei 4.096-Bit-Masken mit zusammen 1 KiB und ein angenommener 64-B-Header: 50.240 B je dichtem Block, vor Mischungen, Queues und Randpaketen. Das ist eine Layoutrechnung, keine implementierte Produktionsmessung. Einen Hauptstoff beim Vermischen einfach zu überschreiben würde Material vernichten und ist ausgeschlossen.

**Selbst gemessen:** Der Endzustand des Referenzlaufs umfasst 197 Sparse-Blöcke und 76.502 gespeicherte Zellen. Ein separater glibc-Prozess benötigt nach Laden 14.356.496 zusätzliche Heap-Bytes. Eine reine Terrainkopie im selben Containertyp belegt 4.506.880 B. Die Differenz 9.849.616 B umfasst Schutt, Pakete, Queues und Indizes. Das ist kein Peak-RSS und kein Produktions-Rust-/WASM-Speicherwert.

### Wassergrenze

Die Referenz prüft gemeinsame Kapazität, Ablage und Verdrängung. Sie implementiert keinen vollständigen Wasserfluss, kein Porenwasser und keinen Drucksolver. Insbesondere fällt bereits abgelegtes reines Wasser nach späterem Bodenverlust nicht durch die trockene Relaxationsroutine. In der Referenz belegt Schüttvolumen einschließlich Poren exklusiven Raum.

**Produktionsvorschlag:** Bei porösem Schutt sollten Kornvolumen, Schüttvolumen und Porenwasser getrennt interpretiert werden. Bei Dichteverhältnis 2/3 könnte eine volle Schüttzelle zusätzlich bis zu Q/3 Wasser in Poren aufnehmen. Diese Annahme verlangt Stoff- und Porositätsparameter sowie einen Austauschvertrag mit dem vorhandenen Wasserprototyp; sie ist nicht bereits im gelieferten trockenen Solver umgesetzt.

## 11. Ablagern, Rutschen, Nachrutschen, Verdrängen und Explosion

**Implementiert und getestet:** Ein Partikelereignis wird genau einmal als Menge übernommen. Seine Weltposition wird in Zellkoordinaten überführt. Der Startvektor rundet `v·8/60` auf ganze Zellen und begrenzt jede Achse auf ±4. Danach folgen lokale, budgetierte Fall- und Umlagerungsschritte. Das ist ein vereinfachter Transportansatz; Flugzeit und Ablage hängen vom Arbeitsbudget ab und bilden keine gemessene reale Ballistik ab.

Für große Gruppen fehlt im ABI die Form. Der Referenzsolver nimmt deshalb eine anfängliche Ausdehnung `r=ceil(cuberoot(Schüttvolumen in Zellen))` an. Mengen teilen sich deterministisch über erreichbare offene Seitenflächen auf. Alle Tochterpakete behalten Ursprung und Reichweite. Horizontal und nach oben wird diese Annahme nicht überschritten; nach unten darf das Material fallen. Fehlende erreichbare Kapazität führt in ein positionsgebundenes, schlafendes Wartekonto. Mengen werden nicht durch feste Decken teleportiert.

Eine zuerst getestete Regel stapelte Überschuss senkrecht. Die reale Gruppe von **8.364 Festzellen an einem Schwerpunkt** erzeugte damit eine **1.568,5 m hohe Säule**, trotz exakter Bilanz. Diese Regel wurde verworfen und ihre Rohmessung unter `rubble_cpp/rejected/` erhalten. Die korrigierte Ausgabe erreicht im vollständigen Kontrolllauf eine maximale Oberkante von 5,358918 m. Die ursprüngliche Fragmentform bleibt auch nach der Korrektur unbekannt.

Die trockene Relaxation lässt Material zuerst nach unten und dann über offene Seiten bis eine Ebene tiefer fließen. Die maximale axiale Höhendifferenz eines homogenen Haufens wird konservativ mit `floor(Q·tan(θ)/sqrt(2))` gewählt. Damit bleibt auch eine aus zwei axialen Neigungen aufgebaute Dreiecksfläche unter dem Nennwinkel. Die 30°, 35° und 40° sind Testannahmen. Die geprüften kleinen, ausgeregelten Haufen erreichen maximal 28,6152°, 34,2596° und 40,0°. Unterschiedliche feste Höhen, Mischungen und noch aktive Zwischenstände besitzen dadurch keine globale Schüttwinkelgarantie.

Ein neuer Hohlraum weckt direkt abhängige Nachbarzellen. Höhlenboden und Höhlendach liegen auf getrennten 3D-Ebenen; eine einzige globale Höhenkarte ist nicht der Simulationszustand. Neu belegte Festzellen überführen vorhandenen Schutt und Wasser in Pakete. Eine Spielbürste mobilisiert vorhandenes loses Material und lässt es erneut ablagern. Eingeschlossene Mengen schlafen, bis sich eine erreichbare Nachbarfläche ändert.

**Offene Kopplungsgrenze:** Bewegte Rapier-Körper sind im gemessenen Replay nicht als fortlaufendes verdrängendes Volumen enthalten. Die Verdrängung ist für diskrete Geometrie-Edits und synthetische Körpertests belegt. Bei großem Edit-Rückstau kann ein Paket noch gegen veraltete Terrainbelegung entscheiden. Eine später geschlossene Wand kann diese frühere Durchquerung nicht rückgängig machen. Eine Produktionseinbindung muss daher Terrainrevision und Materialbewegung pro Bereich transaktional koppeln oder betroffene Bereiche bis zum konsistenten Stand sperren. Der faire Scheduler allein löst diese zeitliche Geometriefrage nicht.

## 12. Rechenprobe mit echten WASM-Ereignissen

**Selbst ausgeführt:** Node 24.22.3 hat 120 wirksame Kugelbefehle in 1.200 Schritten und 600 Nachlaufschritte verarbeitet. Verwendet wurde das tatsächlich veröffentlichte, als 2.3c identifizierte Scalar-Modul. Exportiert wurden jede neue Partikelgruppe mit Position, Geschwindigkeit und Zellzahl, die Anfangsbelegung und jede Terrainänderung. Gruppenanzahl, kumulierte Partikelzellen und Terrainbestand stimmen in jedem Schritt mit den Engine-Berichten überein.

Der Strom enthält **5.685 Gruppen mit 35.123 Festzellen**. Alle entstehen erst ab Schritt 1.237. Im 2.3d-Archiv entstehen schon ab Schritt 3 Partikel. Deshalb sind sowohl die Zeitverteilung als auch die räumlichen Kontrollbilder keine Prognose des neuen 2.3d-Laufs.

Unter der angenommenen Auflockerung 1,5 entsprechen 35.123 Festzellen genau **68,599609375 m³ kompaktem Volumen** und **102,8994140625 m³ Schüttvolumen**.

| Besitzer nach Schritt 1.800 | Quanten | m³ | Anteil |
|---|---:|---:|---:|
| Abgelagertes Raster | 422.881.166.323 | 49,422905 | 48,0303 % |
| Aktive Materialpakete | 451.083.988.642 | 52,719021 | 51,2335 % |
| Örtlich wartend | 3.654.236.312 | 0,427077 | 0,4150 % |
| Räumliches Randkonto unterhalb des Untersuchungsbereichs | 2.827.113.683 | 0,330410 | 0,3211 % |
| **Gesamt** | **880.446.504.960** | **102,899414** | **100 %** |

Die Stoffgleichung lautet hier exakt `2 · 880.446.504.960 = 35.123 · 3 · 16.711.680 = 1.760.893.009.920`. Alle **1.800** Schrittbilanzen sind exakt. Die Engine meldet getrennt **123.898,828125 kg** Partikelmasse. Eine stoffgenaue räumliche Kilogrammverteilung wird mangels Materialdaten nicht behauptet.

Höhenkarten und vollständige Checkpoints liegen für Schritte 1.200, 1.500 und 1.800 vor. Das Höhen-CSV enthält sowohl die höchste Oberfläche als auch die über alle Höhenlagen aufsummierte Menge. Beide Größen sind verschieden. Nach 1.800 Schritten sind 29.665 Zellen mit Schutt und 12.300 X/Z-Säulen belegt. Der Zustand ist noch nicht zur Ruhe gekommen.

## 13. Arbeitsbudget, Schlaf, Wiederholbarkeit und Zeit

Die C++-Routine bedient Edit-, Paket- und Relaxationsarbeit mit einem gespeicherten Round-Robin-Cursor. Für eine atomare Aufgabe werden höchstens 2, 7 oder 12 Zellzugriffe reserviert. Jeder tatsächliche Zell-Lese- und Schreibzugriff wird gezählt. Zusätzlich begrenzt ein Auftragszähler auch Aufgaben, die keinen Zellzugriff brauchen. Ein Bereich ohne Änderung und ohne offene Aufgabe verursacht im Solver null Besuche.

**Selbst ausgeführt:** Der Kontrolllauf verwendet **höchstens 4.096 Zellbesuche je Schritt**, insgesamt 2.502.543. 1.116 Ticks haben null Solverbesuche. Es bleiben am Ende **87.939 aktive Prüfpositionen und 2.918 aktive Pakete**; die Spitzen betragen 92.976 beziehungsweise 2.918. Die Terrainqueue erreicht zwischenzeitlich 8.372 Einträge und ist am Ende leer. Die Zellgrenze verhindert somit einen einzelnen unbeschränkt langen Scan, garantiert aber keine beschränkte Wartezeit oder kleine Rückstände.

| Native Solverzeit in ms | Lauf A, -O3 | Lauf B, -O3 | Unabhängiger Neubau, -O2 |
|---|---:|---:|---:|
| p95 über alle 1.800 Ticks | 4,131 | 8,707 | 6,966 |
| p95 ab erstem Partikel | 5,816 | 17,572 | 14,595 |
| Maximum | 24,764 | 70,000 | 104,663 |
| Höchstes gleitendes Mittel über 60 Schritte | 4,489 | 12,137 | 17,543 |

Gemessen wurde auf einem gemeinsam genutzten Intel Xeon Platinum 8370C mit g++ 14.2.0. Die Streuung ist erheblich. Die Zeiten enthalten den Solver, nicht Rapier, Voll-Audit, Meshing, Browserübergänge und Rendering. Der absichtliche Voll-Audit benötigt zusätzlich in Lauf A/B p95 6,413/20,056 ms. Die registrierte Eingabezeit und Auditzeit stehen pro Schritt getrennt im CSV. Ein Erfolg „60 Hz eingehalten“ lässt sich aus diesen Daten nicht ableiten.

**Wiederholbarkeit:** Zwei vollständige -O3-Läufe, ein unabhängiger -O2-Neubau und die Fortsetzung ab aktivem Checkpoint 1.500 liefern dieselben nichtzeitlichen Messspalten und dieselben Endzustandsbytes. End-SHA-256:

`b626e1c6e2a3781f0eb91f97f76ea40618c0aec275036022c8c2f6ba86a57494`

FNV-1a-64: `011bfd6ff78dd7eb`. Der frische unabhängige Build mit `-Wall -Wextra -Wpedantic` erzeugte keine Warnungen und alle ausführbaren Tests liefen erfolgreich. Belege: `root_verification/fresh_cpp_verification.json`, `independent_cpp_verification.json`, `rubble_cpp/verification23c.json`.

Die Zusage gilt für identische Eingaben, Materialparameter und Budgetfolge. Der Checkpoint speichert die vollständigen lokalen Warteschlangen, prüft aber noch keinen eingebetteten Fingerprint der externen Ereignisdatei oder sämtlicher Materialparameter. Die gelieferten Auswertungsmanifeste binden diese Dateien per SHA-256. Ein gehärteter Produktlader muss diese Bindung direkt erzwingen und alle Eingabewerte validieren.

## 14. Sichtbare Fläche und Kosten

**Vorschlag auf Basis des implementierten Zellvertrags:** Eine lose Teilzelle wird zunächst als Quader mit Höhe `0,125·loose_q/Q` dargestellt. Nur freie Ober-, Unter- und Seitenteilflächen werden erzeugt. Benachbarte gleichartige, koplanare Flächen können blocklokal zusammengefasst werden. Mehrere Oberflächen in einer Höhle bleiben getrennt. Wasser benötigt einen eigenen Oberflächenpfad und darf nicht als voller Festvoxel beschattet werden.

Für diese erste Darstellung braucht der Renderer keine neue Starrkörperinstanz je Körnchen. Der kanonische Materialzustand bleibt im Solver; das Mesh ist ein ableitbarer Cache mit Blockrevisionen. Glättung darf weder Hohlräume schließen noch eine andere Kollisionshöhe verbergen. Eine glatt interpolierte Fläche wäre eine weitere Darstellung mit eigenem Volumen-/Kollisionsfehler, nicht automatisch dieselbe Geometrie.

**Aus dem realen Kontrollendzustand gezählt:**

| Unverschmolzene freie Fläche | Quads |
|---|---:|
| Oberseiten | 16.545 |
| Seiten | 35.729 |
| Unterseiten | 4.412 |
| **Gesamt** | **56.686** |
| Entsprechende Dreiecke | **113.372** |

Die Offlinezählung benötigt sechs Nachbarabfragen je belegter Schuttzelle, also **177.990** Zugriffe. Ohne Nachbarverdeckung wären es bis zu 177.990 Quads. Bei angenommenen vier Vertices à 32 B und sechs u32-Indizes pro Quad wären 56.686 Quads rund **8,22 MiB** ungepackte Meshdaten. Das ist eine Speicherrechnung, keine gemessene Upload- oder GPU-Zeit. Vertexteilung, Greedy-Meshing und kleinere Attribute können sie verringern.

Ein eigener Mesh-/Uploadetat ist erforderlich. Wenn die Simulation 4.096 Zellbesuche begrenzt, aber die Darstellung anschließend 177.990 Nachbarabfragen am Stück ausführt, ist das Gesamtframe nicht budgetiert. Schlafende Blöcke behalten ihr Mesh; Änderungen markieren nur betroffene Flächen und Nachbarblockränder. Zusammenhängende Flächen dürfen erst nach einer konsistenten Geometrie-/Materialrevision veröffentlicht werden.

## 15. Konkrete nächste Integrationsstufe

Die folgenden Schritte sind **Vorschläge**, keine erledigten Produktänderungen:

1. **Auslieferung korrigieren:** Passende 2.3d-WASM samt Glue, Quellcommit und SHA-256 zusammen ausliefern; die hier vorbereiteten Node-Harnesses anschließend unverändert gegen diese Hashes ausführen.
2. **Materialtransfer vor jeder Löschentscheidung:** Eindeutige Sequenz, Ursache, Stoffmengen und räumliche Ausgangsdaten exportieren. Dazu gehören Überlastpartikel, kleine Chips und größere nicht rasterbare Rückführungsreste. Große Gruppen benötigen Geometriereferenz oder begrenzte räumliche Stützpunkte.
3. **Terrain und Schutt gemeinsam versionieren:** Körper-/Terrainverdrängung atomar veröffentlichen oder betroffene Bereiche während einer offenen Revision sperren. Mengen bleiben in Besitzerkonten, bis sichere Kapazität verfügbar ist.
4. **Oberflächenarbeit beschleunigen:** Zusammenhängende ruhige Füllsäulen und freie Oberflächen komprimieren; volumetrische 3D-Arbeit für Höhlen, Durchbrüche und lokale Verdrängung erhalten. Die gemessenen 51,23 % aktiven Paketvolumens bei Tick 1.800 sind ein konkreter Lastfall für diese Stufe.
5. **Fairness und Speicher prüfen:** Altersmetriken je Auftragsklasse, feste Fortschrittsquoten, vollständiger Snapshot und Save/Load-Gegenprobe mit laufender Arbeit. Ein höheres Körperlimit verschiebt das Problem in den Kontaktlöser und ist keine nachgewiesene Gesamtlösung.

## Lieferumfang und Reproduktion

Das Begleitarchiv enthält alle eigenen Node-/Python-/C++-Programme, synthetischen Tests, die vollständigen eigenen Kontrollreihen, abgeleitete 2.3d-Archivtabellen, die Originalprüfarchive zur erneuten Nachrechnung, Checkpoints, Höhenkarten und Bilder. Die ursprünglichen Produktbinaries werden nicht als neue Lieferung ausgegeben. Der C++-Teil läuft vollständig offline mit den enthaltenen CSVs. Für einen frischen Node-Lauf wird die bekannte 2.3c-Übergabe oder die noch fehlende passende 2.3d-Lieferung benötigt.

Die Einstiege sind `README_Reproduktion.md` und `run_cpp.sh`. `SHA256SUMS` sichert den Archivinhalt. Vertiefende Teilberichte liegen unter `audit_stability/TEILBERICHT.md`, `audit_stability/CPP_REVIEW.md`, `audit_scheduler/BERICHT.md`, `audit_replay/REPORT.md` und `rubble_cpp/README.md`.

### Primärquellen

- **S1:** [Gepinnter 2.3d-Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/commit/d9a4b2dcd55a620f79827aba9d4d45d284b58749), Basis-/Quellen-/Binärmanifeste im Begleitarchiv.
- **S2:** [Terrain und Fugen](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/structure.rs), [Standprüfung](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/stability.rs), [Rückführung](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/retirement.rs).
- **S3:** [Arbeitssteuerung, Freigabe, Körperbruch und Rückführung](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/physics.rs).
- **S4:** [Belegte Fragmentbox und Masse](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/fragment.rs), Geometrieskripte und Eckprüfungen im Begleitarchiv.
- **S5:** [Neue Zustandsprüfsumme](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/physics/state_hash.rs), [Worker-Replay](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/apps/weltraum-browser/src/engine-v2/simulation.worker.ts).
- **S6:** [Öffentliche 2.3d-Prüfberichte und Roharchive](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/d9a4b2dcd55a620f79827aba9d4d45d284b58749/docs/hestia/engine-v2/phase-2/2.3d).
- **S7:** Frühere eigene 2.3c-Gegenprüfung sowie Schutt-/Wasserprototyp vom 30.11.2026; im Auftrag bereitgestellte Ausgangsdateien. Aussagen daraus wurden hier nur als Vorgeschichte benutzt, neue Urteile sind oben mit eigenem Nachweistyp gekennzeichnet.
