# Hestia Engine V2: Große Welt

## Ausführbare Referenz, Messbericht und Weltvertrag

Dateiverweise auf Code, Tests und Rohdaten beziehen sich auf die Verzeichnisstruktur des begleitenden Referenz-ZIP. Der Bericht liegt dort zusätzlich als `REPORT.md` mit passenden relativen Verweisen.

**Stand: 1. Dezember 2026.** Python-Referenz mit originalen Terrain-Revision-2-Daten und anhand von GitHub-Quellen aus V2.3 bis V2.3d sowie V3 geprüften Integrationsannahmen.

## Ergebnis

Der Weltvertrag ist als eigenständige Referenz implementiert: kanonische 0,125-m-Zellen, 16³-Blöcke, ausdrücklich unbekannte Residenz, bewegte Entfernungsstufen, versionierter Grundgenerator mit tatsächlichen Änderungen und verdichteten Abbildern, Undo, kompakter Zusammenhang, suspendierbare Jobs und atomare Fragmentübergabe. Alle drei Originalgelände überstehen den Krater-Versuch nach Verdichtung und neu geöffnetem Speicher bytegenau. Die alten expliziten Mitglieder- und Randlisten sind für einen vollen zusammenhängenden Block nicht erforderlich.

**Die Leistungsabnahme fällt differenziert aus.** Der Code erzwingt die 640-MiB-Zulassung und verweigert nicht passenden Bedarf. Ein Linux-Launcher setzt zusätzlich eine echte Prozessgrenze. Die vollständige Python-Ausgangsmessung der Kamerafahrten ist jedoch deutlich langsamer als Echtzeit. Vorsorglich aufgebaute Zusammenhangslabels sprengen zudem ihren Teilpool. Unkomprimierte vier Byte große Fernstufenzellen würden im Modell selbst nach Begrenzung der Labels den Gesamthaushalt überschreiten. Die endgültige Referenz erzeugt Labels deshalb bei Bedarf und hält Fernstufen nach tatsächlichem zlib/Rohdaten-Größenvergleich. Ein vollständiger nativer Engine-Nachweis einschließlich konservativer 1-km-Hierarchie, Physik und Renderer wird aus diesen Teilmessungen ausdrücklich nicht abgeleitet.

### Bedeutung der Evidenzangaben

| Kennzeichnung | Bedeutung in diesem Bericht |
| --- | --- |
| **Belegt** | In gepinntem Originalcode gelesen, an vollständigen Originaldaten geprüft oder in diesem Python-Lauf gemessen. Der jeweilige Umfang steht dabei. |
| **Gerechnet** | Aus ausdrücklich genannten Bytezahlen, Typgrößen oder Messwerten abgeleitet; keine zusätzliche Messung. |
| **Annahme / Entscheidung** | Gewählter Vertragsparameter, Poolzuschnitt oder künftig notwendige Integrationsregel. |

Zeiten stammen von einem geteilten Linux-Ausführungssystem mit Intel Xeon Platinum 8370C, Python 3.12.14, NumPy 2.3.5 und SciPy 1.17.0. Sie sind keine Messungen auf Bennis Rechner, im Browser oder in WASM. Die Hostlast wechselte zwischen den Fällen; insbesondere darf man die kürzere Rechenzeit des 50-m/s-Falls nicht als Geschwindigkeitsvorteil interpretieren. Die Rohdateien enthalten Umgebung, Uhren, Quellhashes und Stichproben. [Messprovenienz](raw/terrain_measurements.json)

## 1. Quellen und Abgrenzung zum heutigen Kern

**Belegt:** Die Quellenprüfung hat 22 Originaldateien heruntergeladen und deren Inhalt gegen den jeweiligen Git-Blob-Hash geprüft. Maßgeblicher Simulationsstand ist V2.3d, Commit `d9a4b2dcd55a620f79827aba9d4d45d284b58749`. V2.3 und V2.3c wurden zum Vergleich gelesen. Das V3-Archiv wurde lokalisiert; der V3-Bericht und die zugehörigen Darstellungsquellen wurden direkt aus dem gepinnten Repository beschafft. Die archivierte Git-LFS-ZIP wurde nicht als vollständig ausgechecktes Produkt getestet. [Quellenprüfung und genaue Pins](docs/SOURCES.md)

Im aktuellen `structure.rs` bedeutet ein fehlender Terrain-Map-Eintrag noch unbelegt. Die testweise unbekannte Grenze ist von der produktiven Annahme eines vollständig geladenen Sprengplatzes getrennt. Der Physikpfad schließt `UnknownBoundary` sogar durch ein Assert aus. Das Entfernen eines Blocks aus der heutigen Map wäre deshalb kein korrektes Streaming. Die neue Residenzsemantik muss vor Kollisions-, Stand- und Zusammenhangsabfragen liegen. [V2.3d Structure](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/structure.rs), [V2.3d Physics](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/physics.rs)

V3 liefert eine Darstellungsreferenz mit festen Terrassen, Spalten/Spans und Entfernungswahl. Daraus folgen keine bereits gelöste bewegte Residenz, beliebige 3D-Änderungen oder beständige leere Overrides. Auch der ursprüngliche V3-Bericht und die spätere Auswahl von Meshflächen in Phase 2 sind unterschiedliche Belege. [V3-Bericht](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/spikes/engine-v2-v3-darstellung/BERICHT.md), [angenommener Phase-2-Plan](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/docs/hestia/engine-v2/Phase-2.md)

Eine relevante Importgrenze ist ausdrücklich behandelt: V2.3d benutzt zusätzlich Herkunftsbits `0x80` und `0x40` in seinen Slots. Die Terrain-R2-Nummern 0 bis 5 sind dagegen ein eigener Materialnamensraum. Die Referenz trennt `material`, `bonds` und `ground` als drei kanonische Bytekanäle mit gemeinsamer Blockrevision. Die Originaldaten liefern für die Zusatzkanäle standardmäßig null. Sie beweisen keine bereits vorhandene geologische Verankerung. [Quellenprüfung](docs/SOURCES.md), [Weltvertrag](docs/CONTRACT.md)

## 2. Ladezustände und unbekannte Grenzen

**Entscheidung:** Ein kanonischer Block misst 2 × 2 × 2 m. Zellindex ist `x + 16*y + 256*z`. Koordinaten benutzen Bodendivision, auch links und unterhalb des Ursprungs. Persistente Adressen sind vorzeichenbehaftete 64-Bit-Blockkoordinaten. Ein Speicher gehört zu genau einer Generatoridentität und einem Seed.

| Zustand | Gesicherte Aussage | Residente Materialbytes |
| --- | --- | ---: |
| Nicht geladen | Keine zugelassene kanonische Aussage für diese Revision | 0 |
| Bekannt leer | Alle 4096 Zellen sind Luft | Einheitwert im Descriptor |
| Bekannt voll | Alle Zellen haben dasselbe Material ungleich Luft | Einheitwert im Descriptor |
| Geladen gemischt | Unterschiedliche Materialwerte | 4096 |

Diese Definition von „voll“ ist bewusst materialbezogen. Ein voller Wasserblock hat keine Festkörperkomponente. Ein lückenlos fester Block mit mehreren Materialien ist als Materialdaten gemischt, kann aber eine einzige implizite Zusammenhangskomponente besitzen.

**Vertrag an einer unbekannten Grenze:**

| Verbraucher | Ergebnis und notwendige Reaktion |
| --- | --- |
| Physik | `DEFER`; gesamten überstrichenen Kollisionsbereich mit Kontaktrand anfordern. Den betroffenen Körper an der letzten geprüften Pose zurückhalten. Keine neue Wand, Reibung oder Auflage erfinden. |
| Standprüfung | Prüfung offen halten. Unbekannte Zellen liefern weder einen Tragfähigkeitsnachweis noch die Erlaubnis zum Fallenlassen. |
| Zusammenhangssuche | Erreichbare offene Portale ins Unbekannte speichern. Ohne positiven Ankernachweis keine abschließende Abtrennung. |
| Sichtbarkeit | Vorige gültige Darstellung bis zum vollständig verfügbaren, revisionsrichtigen Ersatz behalten. |

`physics_guard=READY` autorisiert lediglich die eigentliche Kollisionsprüfung. Es besagt nicht, dass die Bewegung kollisionsfrei ist. `stability_guard` ist ebenfalls eine Datenverfügbarkeitsschranke. Die Referenz implementiert weder einen vollständigen Statiksolver noch einen Rapier-Zeitschritt.

Ein ausdrücklich erreichter Anker beweist Zusammenhang, auch wenn ein anderer Ast noch unbekannt ist. Dieser Beweis sagt nichts über Biegung oder Lastverteilung. Ohne Anker und ohne offene unbekannte Fortsetzung kann eine vollständig untersuchte Komponente als abgetrennt gelten. Ein voller Block ist nicht allein durch seine Füllung verankert. Suchraum- oder Speicherabbruch liefert überhaupt kein Abschlussurteil. [Implementierung](hestia_world/runtime.py), [Regressionstests](tests/test_runtime.py)

## 3. Mitwandernde Stufen und Vorlauf bei 10 / 50 m/s

Die Vorgabe „64 m um die Kamera“ wird wie im vorausgehenden Oberflächenbudget als horizontale Halbweite behandelt: feinste Breite 128 m. Die Fenster sind quadratisch. Eine Halbweite von 1024 m auf L4 deckt den geforderten Kreis bis 1000 m ab; der Vorlauf reicht darüber hinaus. Die vertikale Datenmenge kommt aus dem tatsächlich benötigten Gelände-/Arbeitsband, nicht aus einem pauschal vollständig allokierten Kilometerwürfel. Diese Form des Fensters ist eine **Entscheidung** und explizit konfigurierbar.

| Stufe | Zelle | Blockkante | Nominale Halbweite | Halbweite mit vier Vorlaufblöcken im Stillstand |
| --- | ---: | ---: | ---: | ---: |
| L0 | 0,125 m | 2 m | 64 m | 72 m |
| L1 | 0,25 m | 4 m | 128 m | 144 m |
| L2 | 0,5 m | 8 m | 256 m | 288 m |
| L3 | 1 m | 16 m | 512 m | 576 m |
| L4 | 2 m | 32 m | 1024 m | 1152 m |

**Annahme:** Zur vier Blöcke breiten Reserve kommt eine Sekunde vorausgesagter Kamerafahrt. Am Gitterursprung, Fahrt nach +X, erhält L0 bei 10 m/s X = −72 bis +82 m, bei 50 m/s X = −72 bis +122 m. Z bleibt −72 bis +72 m. Bei geänderter Richtung wandert die zusätzliche Reserve entsprechend. Eine Sekunde ist kein aus einem Browserbenchmark gewonnener optimaler Wert.

Die Reihenfolge ist deterministisch:

1. Fehlende kanonische Blöcke für überstrichene Kollisionsbereiche und ausdrücklich eingereihte Job-Abhängigkeiten.
2. Noch fehlender aktueller Feinbereich.
3. Fehlende aktuelle Fernabdeckung, innerhalb dieser Klasse zuerst gröbere Stufen.
4. Vorlauf mit frühestem erwarteten Eintritt, dann Stufe, Entfernung und stabiler Adresse.

Die Zeitpriorität berücksichtigt die Bewegungsrichtung. Zurückbleibende oder nur tangierte Spalten erhalten keinen falschen Eintrittstermin. Der Planer fordert keine schon residenten Spalten erneut an. Zwei zusätzliche Blockspalten Hysterese verhindern sofortiges Entladen bei kleiner Gegenbewegung. Der eigentliche Entladeentscheid muss außerdem alle Jobs und die Ersatzabdeckung prüfen. [Planer](hestia_world/streaming.py), [Tests für Grenzen und beide Geschwindigkeiten](tests/test_streaming.py)

Die Innenlöcher werden nur ausgespart, wenn ein grober Block vollständig durch die feinere Stufe bedeckt ist. Das verhindert Löcher durch unabhängig gerundete Stufenzentren. Die `Coverage`-Referenz wechselt erst auf vier bereitstehende horizontale Kinder beziehungsweise den bereitstehenden gröberen Elternbereich. Nahtgeometrie bleibt Aufgabe des Rendereradapters.

### Abgeleitete Daten und Änderungen

`aggregate_children` bildet aus acht bekannten 3D-Kindblöcken Material16, Coverage8 und Kindbelegungsmaske8. Ein vorhandener Einzelvoxel behält auch nach vier Vergröberungen eine positive Coverage. Ein fehlendes Kind ist kein leeres Kind. Die Wahl des Mehrheitsmaterials bleibt eine visuelle Näherung; keine Fernstufe autorisiert Physik oder Statik.

Der Quelltoken enthält Weltidentität und sortierte Kindrevisionen. Änderungen invalidieren sämtliche vier Vorfahren. Der Cache speichert die tatsächliche kleinere Variante aus zlib-6 und Rohbytes und teilt seinen Pool mit kanonischen Materialdaten. Dekodierte Daten werden nur über einen reservierten Benutzungskontext bereitgestellt. Unkomprimierbare Daten müssen ebenfalls in den Pool passen oder werden verweigert. [LOD-Code](hestia_world/lod.py), [LOD-Tests](tests/test_lod.py)

**Wichtige Messgrenze:** Die kilometerweiten Kamerafahrten benutzen für L1–L4 die ursprüngliche feinste R2-Zelle am groben Mittelpunkt. Das ist ein ausdrücklich getrenntes Generatorlastmodell. Es ist nicht identisch mit der konservativen Aggregation aller Kinder. Die zusätzlich gemessene Cachekompression dieser Mittelpunktdaten ist deshalb ebenfalls kein kompletter Nachweis der endgültigen 1-km-Hierarchie.

## 4. Änderungsketten, Verdichten und Undo

Der versionierte Grundgenerator liefert unveränderte Blöcke. Geschrieben werden tatsächliche Vorher-/Nachher-Werte mit Kanal- und Zellindex. Ein Krater wird beim Laden nicht aus einem Explosionsereignis erneut simuliert. Ein komplett abgetragener Block bleibt ein leerer Override, selbst wenn der Generator dort Fels liefert.

Die Python-Referenz benutzt SQLite-WAL mit `synchronous=FULL` als atomare Speichergrenze. Eine Transaktion prüft alle veränderten Blöcke und zusätzlich reine Leseabhängigkeiten. Bei einem Konflikt wird nichts davon veröffentlicht. Mehrfach zugestellte identische Operations-IDs erhalten denselben Erfolgsbeleg; eine anders gebundene Wiederverwendung wird verweigert.

**Entscheidung, implementiert:** Spätestens nach acht Patches seit dem letzten Abbild wird verdichtet. Schon früher kann verdichtet werden, wenn die komprimierten Patch-Blobs größer als das neue Abbild sind. Das Abbild enthält alle drei Kanäle. Der normale Ladepfad liest dieses Abbild und seinen kurzen Nachlauf. Die ältere Historie bleibt auf dem Datenträger für Undo erhalten; sie wird nicht vollständig in den Weltcache geladen.

Undo ist eine neue Transaktion mit monoton steigenden Revisionen. Spätere Änderungen an anderen Zellen bleiben erhalten. Spätere Änderungen an denselben Kanal-/Zellpaaren führen zu einem Konflikt, selbst wenn der Wert zwischendurch wieder zum alten Wert zurückgewechselt ist. Dieser ABA-Fall darf nicht stillschweigend spätere Arbeit überschreiben. [Speicherimplementierung](hestia_world/storage.py), [Absturz-, Konflikt- und Undo-Tests](tests/test_storage.py)

Zusätzlich ist der im vorigen Speicherbericht vorgeschlagene portable 96-Byte-HBLK-Kopf implementiert: Version, Welt-ID, i64-Koordinaten, Revisionen, Längen und CRC32C. Der Kanalcodec vergleicht Einheitwert, Rohdaten, RLE und Palette nach wirklicher Länge; äußere zlib-/optionale zstd-Kompression wird nur bei Gewinn benutzt. Decoderlängen und Dekompressionsfenster sind begrenzt. SQLite-Transaktionen und HBLK sind getrennte Adapter desselben Zustandsvertrags, keine Behauptung, dass SQLite bereits OPFS oder die bisherigen Engine-Dateien ersetzt. [Codec](hestia_world/codec.py), [Codec-Tests](tests/test_codec.py)

### Krater auf allen drei Originalgeländen

**Belegt:** Ein ganzzahlig ausgewerteter Kugelkrater mit Radius 12 Zellen, also 1,5 m, entfernt vorhandenen Feststoff. Die betroffenen Blöcke werden verdichtet, der Store geschlossen und neu geöffnet. Anschließend erfolgt Undo in einer neuen Transaktion.

| Originalvariante | Veränderte Blöcke | Entfernte Zellen | Nach Neustart identisch | Nach Undo originalgetreu |
| --- | ---: | ---: | --- | --- |
| lagoon | 9 | 5388 | Ja, vollständiger Bytevergleich | Ja |
| river | 8 | 5573 | Ja, vollständiger Bytevergleich | Ja |
| archipelago | 8 | 5497 | Ja, vollständiger Bytevergleich | Ja |

Die Gleichheit wird nicht nur anhand eines kurzen Hashpräfixes angenommen: Der Test vergleicht die kompletten Blockbytes. Zusätzlich dokumentieren Gesamt- und Einzelblock-SHA-256 die Ergebnisse. Die drei SQLite-Dateien sind zum Nachprüfen enthalten. [Krater-Rohdaten](raw/crater_roundtrip.jsonl), [ausführbares Szenario](hestia_world/scenarios.py), [Integrationstest](tests/test_integration.py)

Das beweist kanonischen Zustand nach Reload. Die heutige vollständige Engine-Replay-Prüfsumme erfasst auch Cachevorbereitung, Warteschlangen, Körper und Suchfortschritt. Gleiches Gelände nach Reload ist deshalb nicht automatisch derselbe vollständige Physikverlauf. Ein kompletter Spielstand muss unter anderem Körperzustände, Geschwindigkeiten und Simulationszeit ergänzen. [V2.3d Replay](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/docs/hestia/engine-v2/phase-2/2.3d/REPLAY.md)

## 5. Zusammenhang über Blockgrenzen

### Warum die rund 118 KiB vermieden werden können

**Gerechnet aus V2.3d-Typen für wasm32:** 4 KiB Materialslots + 8 KiB Labels + 4096 × 16 B explizite Voxelmitglieder + 1536 × 28 B Randpaare = 120.832 B = 118 KiB. Davon gehören 114 KiB zu Labels/Mitgliedern/Rändern. Map-Buckets, reservierte Vektorkapazität, Allokator und optionaler Fugenkanal fehlen in dieser Rechnung. Rust-ABI-Größen wurden hier nicht frisch kompiliert. Die 118 KiB sind somit ein nachvollziehbares Nutzdatenmodell, keine neue RSS-Messung. [Typprüfung](docs/SOURCES.md)

**Implementierter Ersatz:** Ein 64-Byte-Kopf beschreibt leer beziehungsweise genau eine volle zusammenhängende Komponente implizit. Nur teilweise feste oder intern getrennte Blöcke brauchen 4096 uint16-Labels. Für gelöste Bindungen auf positiven Blockflächen kommen je 32 B hinzu, höchstens 96 B. Es gibt keine dauerhafte Zellmitgliederliste pro Komponente und keine Liste aller Randvoxel. Eine Summary besitzt genau ein unveränderliches Byteobjekt.

| Fall | Exakt kodierte Zusammenhangsdaten | Gemessene Python-Eigentumsgröße der Summary samt Byteobjekt |
| --- | ---: | ---: |
| Leer oder voller, verbundener Feststoffblock | 64 B | 137 B |
| Voll, drei positive Flächenmasken | 160 B | 233 B |
| Gelabelt, keine Flächenmasken | 8256 B | 8329 B |
| Gelabelt, drei Flächenmasken | 8352 B | 8425 B |

Diese Werte schließen Materialdaten, Residenzdescriptor, Suchfrontier, Physik und Meshes nicht ein. Der Vergleich 118 KiB gegen 64 B wäre ohne diese Klarstellung irreführend. Die **Zusammenhangsnutzdaten** des vollen verbundenen Falls sinken von gerechnet 114 KiB auf gemessen 64 B, also Faktor 1824. Ein homogener Materialblock braucht daneben nur seinen Einheitwert und seine Residenzmetadaten. [Messdatei](raw/connectivity_measurements.json)

Die sechs Flächen werden aus der vorhandenen Darstellung abgeleitet. Nur gegenüberliegende, deckungsgleiche belegte Zellen mit ungelöster Bindung verbinden Komponenten. Ecken und Kanten genügen nicht. Der untere Block besitzt die positive Bindung. Deshalb kann eine vollständig gesperrte positive Fläche einen Ausgang ohne Nachbarwissen schließen; an einer negativen Fläche muss gegebenenfalls der unbekannte Nachbar als Bindungseigentümer nachgeladen werden. Mehrere verschiedene Komponenten auf derselben Fläche werden nicht pauschal vereinigt.

### Gemessene Kosten der Darstellung

Je synthetischem Fall wurden nach fünf Warmläufen 100 Konstruktionen gemessen. Die folgende Auswahl zeigt Median und p95; vollständige Einzelwerte und zusätzliche Fälle stehen in CSV/JSON.

| Fall | Komponenten | Konstruktion Median | Konstruktion p95 |
| --- | ---: | ---: | ---: |
| Voll, verbunden | 1 | 0,0170 ms | 0,0191 ms |
| Halb gefüllt | 1 | 7,263 ms | 10,586 ms |
| Gemischt, Seed 196417 | 135 | 4,883 ms | 7,481 ms |
| Schachbrett | 2048 | 4,596 ms | 6,376 ms |
| Voll, innere X-Trennfläche | 2 | 12,641 ms | 15,778 ms |
| Alle Bindungen gelöst | 4096 | 7,128 ms | 10,154 ms |

Die vollständig feste schnelle Darstellung gilt auch bei mehreren festen Materialien. Interne Fugen erzwingen die expliziten Labels. Ein unabhängiger globaler Zell-Floodfill prüft die Blockgraph-Ergebnisse über vier Blöcke, einschließlich negativer Adressen, Wasser, Fragmentierung und Bindungslösungen. [Einzelmessungen](raw/connectivity_timings.csv), [unabhängige Orakeltests](tests/test_connectivity.py)

Für die endgültige Runtime gilt zusätzlich: Materialresidenz erzeugt bei gemischten Blöcken noch keine Labels. `ensure_summary` baut sie für konkrete Fragen auf. Verdrängbare Summaries werden ohne Änderung kanonischer Bytes oder Revisionen ersetzt. Gelingt die Zulassung nicht, bleibt die Frage offen. Die Eager-Kamerafahrt liefert den konkreten Grund für diese Trennung.

## 6. Laufende Arbeit beim Entladen

Ein Job besitzt eine eindeutige ID, seine fachliche Absicht, einen begrenzten Cursor und einen vollständigen Lesesatz aus Revisionen und Residenzgenerationen. Alle aktiven Abhängigkeiten sind gepinnt. Eine neue Anlage darf einen pausierten Auftrag gleicher ID nicht überschreiben. Resume und Neuanlage sind getrennte Operationen.

Die Entladereihenfolge ist verbindlich:

1. Ohne Checkpoint bleibt ein gepinnter Block resident.
2. Mit Checkpoint werden zuerst alle von diesem Block abhängigen Jobs beständig gespeichert.
3. Erst nach Erfolg aller Schreibvorgänge werden Pins und residente Bytes freigegeben.
4. Nach Reload werden sämtliche Abhängigkeiten erneut zugelassen und ihre Revisionen verglichen.
5. Bei unveränderten Revisionen kann der Cursor weiterlaufen. Andernfalls bleibt die ursprüngliche Absicht erhalten, während der abgeleitete Zwischenstand verworfen und neu berechnet wird.
6. Jeder Workerabschluss muss sein Session-/Generation-Ticket und den vollständigen Revisionssatz vorweisen. Veraltete Ergebnisse dürfen nicht veröffentlichen.

Ein Checkpointfehler hält den ursprünglichen Speicher und die Pins fest. Ein schon geschriebener Teilcheckpoint ist ungefährlich, weil der nächste Start erneut revalidiert. Eingaben werden paginiert beziehungsweise über eine einzelne Job-ID geladen, statt alle historisch gespeicherten Jobs ungeprüft in RAM zu sammeln. [Job- und Entladevertrag](docs/CONTRACT.md), [Fehlerpfadtests](tests/test_runtime.py)

### Wartende Bruchstücke dürfen weder verschwinden noch doppelt entstehen

Zellabtragung, Material-/Fugendaten des Bruchstücks, Erfolgsbeleg, Jobabschluss und Outboxeintrag sind eine einzige Speichertransaktion. Nach einem Prozessabbruch bleibt entweder der unveränderte Weltzustand oder die abgeschlossene Abtragung mit beständiger Übergabe erhalten. Die externe Physik übernimmt anhand einer stabilen Entity-ID und quittiert erst nach ihrer eigenen beständigen Sicherung. Bestätigte IDs bleiben belegt.

Der Payload enthält tatsächliche Materialzellen, vorhandene Bindungsschäden, Materialanzahlen und anfängliche Zustandsdaten aus der Jobabsicht. Terrainherkunft wird am entfernten Ort gelöscht und nicht als festes Auflager auf das bewegte Bruchstück übertragen. Ein generisches Undo dieser Übergabe ist bis zu einem ausdrücklichen Kompensationsprotokoll gesperrt: Sonst könnten zurückgesetzte Weltzellen und der bereits übergebene Körper dieselbe Masse zweimal darstellen.

Diese Referenz implementiert das dauerhafte Übergabeprotokoll und seine Absturz-/Wiederholungsfälle. Der Physikadapter selbst bleibt eine Integrationsstelle. Die Aussage „genau einmal“ bezieht sich auf stabile Identität und idempotente Bestätigung; sie behauptet keine verteilte Transaktion mit einem nicht implementierten Solver.

## 7. Speicherobergrenze und Aufnahmeverweigerung

**Annahme / gewählter Poolzuschnitt:** Die Teilbudgets sind eine überprüfbare Aufteilung der vorgegebenen Obergrenze. Sie sind keine aus dem existierenden Browserprozess gemessenen Optimalwerte.

| Pool | Obergrenze |
| --- | ---: |
| Kanonische Materialresidenz und abgeleitete LOD-Payloads gemeinsam | 352 MiB |
| Zusammenhangsdaten | 64 MiB |
| Jobs und Suchcursor | 24 MiB |
| Laden, Mutation, Kompression und Übergabe-Scratch | 32 MiB |
| Physikreserve | 80 MiB |
| CPU-Meshreserve | 48 MiB |
| Runtime-/Metadatenreserve | 40 MiB |
| **Summe** | **640 MiB = 671.088.640 B** |

Alle Pools gehören zu derselben Zulassung. Die letzten drei Reserven sind von Beginn an belegt. Ein separater abgeleiteter Cache darf keine zusätzlichen ungezählten 64 MiB mitbringen. Kompressions-/Mutationsscratch wird vor der Arbeit reserviert. Der Dekodierkontext hält seine Reservierung über die gesamte Benutzung, auch wenn der Cacheeintrag zwischenzeitlich invalidiert wird.

Das Referenzmodell begrenzt standardmäßig 128 aktive Jobs, 4096 Nachladeanforderungen, 4096 Scan-Knoten und höchstens 4096 gelesene Blöcke, 64 veränderte Blöcke je Storage-Transaktion sowie 4096 zusätzliche reine Revisionsabhängigkeiten. Die Suchfrontier ist dedupliziert und wird vor dem Einreihen begrenzt. Ein Budgetabbruch mitten in einer Iteration sättigt den Cursor dauerhaft, damit eine bereits geleerte Queue niemals fälschlich ein Abtrennungsurteil erzeugt.

**Gerechnet:** Ein 128-m-Würfel vollständig gemischter feinster Zellen hätte 64³ = 262.144 Blöcke. Allein deren Materialbytes belegen 1 GiB. Damit können beliebige 3D-Geometrie, immer vollständig residente 64-m-Umgebung und 640 MiB nicht zugleich bedingungslos garantiert werden. Der Vertrag garantiert stattdessen eine harte Grenze und korrekten Rückstau. Bei nicht erfüllbarem Bedarf muss Darstellung ersetzt oder betroffene Bewegung zurückgehalten werden; ungespeicherte Änderungen und aktive Fragmente dürfen nicht verworfen werden.

### Drei verschiedene Speicherzahlen

1. **Kodierte Nutzdaten** sind exakte Längen der vorgehaltenen Bytes.
2. **Zulassungsgebühren** sind konservativ gewählte Python-/Engine-Reservierungen inklusive Metadaten und Scratch. Sie werden tatsächlich geprüft, sind aber kein universeller Allokatorbeweis.
3. **Prozess-RSS beziehungsweise RLIMIT_AS** messen oder begrenzen den wirklichen Python-Prozess einschließlich Bibliotheken. Sie sagen nichts über später hinzukommende Renderer-/WASM-Allokationen aus.

### Endgültige Runtime auf den vollständigen Originalpacks

**Belegt:** Der endgültige Runtime-Pfad wurde zusätzlich in drei frischen, nacheinander gestarteten Prozessen mit tatsächlich gesetztem `RLIMIT_AS = 640 MiB` ausgeführt. Jeder hält sein gesamtes endliches Originalpack resident. Die rekonstruierte Materialfolge stimmt jeweils vollständig mit dem Original-SHA überein. Pro Variante werden anschließend 16 tatsächlich noch fehlende gemischte Summaries aufgebaut. Je ein echter konservativer L1-Elternblock wird aus acht kanonischen Kindern erzeugt, komprimiert und innerhalb seiner Scratchlease bytegleich zurückgelesen.

| Variante | Gleichzeitig residente Blöcke | Tatsächlicher Fallprozess-Peak-RSS | Höchste Zulassungsgebühr einschließlich 168 MiB externer Reserven | `WorldRuntime.load` p50 / p95 |
| --- | ---: | ---: | ---: | ---: |
| lagoon | 9216 | 30,79 MiB | 187,38 MiB | 0,384 / 0,856 ms |
| river | 5120 | 26,32 MiB | 180,54 MiB | 0,411 / 0,895 ms |
| archipelago | 9216 | 31,23 MiB | 187,60 MiB | 0,393 / 0,806 ms |

Der Launcherbeleg erfasst einschließlich des übergeordneten Messprozesses 33,61 MiB Peak-RSS und Exitcode 0. Die gesamte Messung dauerte 23,82 s; Hash-, CSV- und RSS-Erfassung sind nicht in den ausgewiesenen Einzelblock-Ladezeiten enthalten. `bonds` und `ground` bleiben hier null, passend zur fehlenden Information in den ursprünglichen Materialpacks. Alle Scratchreservierungen wurden freigegeben. [Endgültige Runtime-Messung](raw/runtime_measurements.json), [Prozessgrenzenbeleg](raw/bounded_runtime.json)

Dieser Versuch belegt die finale Implementierung auf den vollständigen vorhandenen 64-m-Exporten. Er ist keine verkleinerte Darstellung der kilometerweiten Fahrt und keine Messung ihres vollständigen residenten Satzes. Die niedrigen RSS-Zahlen dürfen daher nicht als direktes Verhältnis zur Eager-Kamerafahrt interpretiert werden.


## 8. Messungen an Gelände Revision 2

### Datenherkunft und vollständige Übereinstimmung

**Belegt:** Das ursprüngliche Paket `Hestia_Terrain_Revision_2_2026-11-30.zip` hat SHA-256 `6d9258b92591d1d722ded60d0fe0ca4538a63354e61743ee2f0545898befa61c`. Der unveränderte Generator ist über seinen vollständigen Quellhash und alle Parameter identifiziert. Alle 23.552 exportierten Blöcke wurden unabhängig gegen ursprünglichen BlockReader, Cropdaten und den dekodierten Sequenzhash geprüft. Die vollständigen neu erzeugten Höhen-, Wasser- und Materialfelder stimmen in allen drei Varianten mit den Original-Crops überein. Außerhalb eines endlichen Packs liefert dessen Leser unbekannt, niemals stillschweigend Luft. [Herkunftsmanifest](fixtures/terrain_revision2/SOURCE_MANIFEST.json), [Terrain-Tests](tests/test_terrain.py)

| R2-Variante | Blöcke | Luft / homogen voll / gemischt | Originalpack auf Datenträger | Dekodierte Materialbytes bei dichter Ablage |
| --- | ---: | --- | ---: | ---: |
| lagoon | 9216 | 4345 / 3161 / 1710 | 360.705 B | 37.748.736 B |
| river | 5120 | 1946 / 1838 / 1336 | 220.892 B | 20.971.520 B |
| archipelago | 9216 | 5352 / 2089 / 1775 | 369.305 B | 37.748.736 B |
| **Gesamt** | **23.552** | | **950.902 B** | **96.468.992 B** |

Die Packgrößen sind die ursprünglichen Terrain-Dateien, kein neu behaupteter kompletter Weltspielstand. Die kleine Datei entsteht aus homogenen Blöcken und real komprimierten Materialpayloads; sie enthält weder alle späteren Jobs noch Physikkörper oder Undo-Historie.

### Zeit je Block

| R2-Variante | Pack-Dekodieren und Klassifizieren p50 / p95 | Exakte Zusammenhangssummary p50 / p95 |
| --- | ---: | ---: |
| lagoon | 0,0071 / 0,1569 ms | 0,0168 / 10,5094 ms |
| river | 0,0078 / 0,1609 ms | 0,0177 / 14,3777 ms |
| archipelago | 0,0078 / 0,1344 ms | 0,0143 / 5,7005 ms |

Die niedrigen Mediane entstehen durch viele implizite Luft-/Vollfälle; sie dürfen nicht als Preis eines beliebigen Oberflächenblocks gelesen werden. Die p95-Werte zeigen den Aufwand der gemischten Fälle und der geteilten CPU. Jede Blockmessung steht als eigene Zeile in den Rohdaten. [Lagoon](raw/terrain_export_lagoon.json), [River](raw/terrain_export_river.json), [Archipelago](raw/terrain_export_archipelago.json)

Die einzelne Originalgenerator-Abfrage ist ein anderer Arbeitsgang. Für 24 erste Blockabfragen und 72 Wiederholungen pro Variante lagen die warmen Mediane/p95 bei 27,29/61,71 ms für lagoon, 51,08/74,24 ms für river und 46,86/75,07 ms für archipelago. Die Kamera-Messung nutzt dagegen Spaltenbatches von 64, wodurch wiederholte Feldberechnung anders verteilt wird. Diese Zahlen sind deshalb nicht direkt austauschbar. „Erst“ und „warm“ bezeichnen die jeweilige Prozesssequenz; ein kalter Betriebssystem-Dateicache wurde nicht erzwungen. [Generator-Einzelwerte](raw/terrain_generator_lagoon_timing_samples.csv), [River](raw/terrain_generator_river_timing_samples.csv), [Archipelago](raw/terrain_generator_archipelago_timing_samples.csv)

### Kamerafahrt: Datenbedarf und CPU-Zeit getrennt

Beide Fahrten gehen in der lagoon-Formel von (500, 500) nach (600, 500), 100 m in Schritten zu 2 m. Das ergibt 51 Zustände einschließlich Start. Der Startaufbau wird nicht in den laufenden Bytes/s versteckt. Die ausgewiesene Frame-0-Pipeline beginnt nach Konstruktion des Generatorobjekts; `total_case_wall_s` erfasst dessen Vorbereitung zusätzlich. L0 ist kanonisch; L1–L4 sind die oben beschriebenen Mittelpunktstichproben. Der ursprüngliche visuell ausgearbeitete Bereich umfasst 0 bis 1000 m in X/Z. Äußere Spalten der 1-km-Umgebung liegen teilweise außerhalb und werden von der Originalformel erzeugt, häufig als offene See. Die Messung repräsentiert deshalb keinen ringsum detailliert ausgearbeiteten Kilometer mit Gebäuden, Höhlen und Vegetation.

| Messgröße | 10 m/s | 50 m/s |
| --- | ---: | ---: |
| Vorgesehene Dauer der 100-m-Fahrt | 10 s | 2 s |
| Startaufbau, reale Python-Zeit | 235,793 s | 294,524 s |
| Neue Spalten während der Fahrt | 8435 | 8435 |
| Neue 3D-Blöcke während der Fahrt | 16.343 | 16.923 |
| Dekodierte logische Bytes pro simulierter Sekunde, alle Stufen | 6.694.092,8 B/s | 34.658.304 B/s |
| Davon kanonisch L0 | 2.849.177,6 B/s | 14.827.520 B/s |
| Davon L1–L4-Mittelpunktdaten | 3.844.915,2 B/s | 19.830.784 B/s |
| Tatsächlich kodierte Record-Äquivalente pro simulierter Sekunde | 156.566,2 B/s | 725.484,5 B/s |
| Laufende reale Python-Zeit, ohne Start | 175,734 s | 123,868 s |
| Davon Generator | 49,696 s | 35,048 s |
| Davon vorsorglicher L0-Zusammenhangsaufbau | 65,426 s | 43,194 s |
| Davon Kodieren und Rückvergleich | 9,534 s | 6,788 s |
| Gemessenes Peak-RSS der Eager-Prozesse | 334,39 MiB | 374,96 MiB |

**Messdefinition:** Die Record-Äquivalente wurden tatsächlich mit zlib-9 kodiert und um 24 B Indexeintrag je Block ergänzt, wie im Originalpack. Es handelt sich nicht um gemessenen Netzwerkverkehr, SQLite-WAL-Verkehr oder den 96-Byte-HBLK-Export. Ein unveränderter, lokal generierbarer Block benötigt keinen gespeicherten Materialdownload; dafür entstehen die gemessenen Generierungskosten. Uniforme Blöcke zählen in den logischen dekodierten Bytes mit 4096 B, obwohl der residente Payload nur einen impliziten Wert benötigt. [Fahrt 10](raw/terrain_drive_10.json), [Fahrt 50](raw/terrain_drive_50.json)

**Folgerung:** Die serielle Python-Eager-Variante verfehlt Echtzeit deutlich. Die gemessene laufende Arbeit entspricht rund 17,6-facher beziehungsweise 61,9-facher verfügbarer Fahrzeit. Das ist ein belastbarer Gegenbeleg gegen einen unmittelbaren Echtzeitanspruch dieser Referenz, aber kein Leistungsurteil über eine noch nicht gemessene Rust-/WASM-Implementierung. Die Terminüberschreitungen des seriellen Modells sind ebenfalls kein direkter Beweis sichtbarer Löcher: Eine korrekte Darstellung behält alte Abdeckung, und Physik kann Bewegung anhalten.

### Was das Speichermodell widerlegt

Die gemessenen Prozesse halten echte Materialpayloads und vorsorglich aufgebaute L0-Summaries. Ihr RSS bleibt unter 640 MiB. Trotzdem ist die entsprechende Engine-Poolrechnung ungültig: Die Summary-Gebühren erreichen nach Entladebereinigung etwa 142,40 MiB bei 10 m/s und 174,37 MiB bei 50 m/s statt der erlaubten 64 MiB. Ein kleiner Gesamtprozesswert darf diesen Teilpoolverstoß nicht verdecken.

**Gerechnet aus den aufgezeichneten Frames:** Ersetzt man bei L1–L4 nur die gemischten 1-Byte-Mittelpunktpayloads durch unkomprimierte 4-Byte-Summary32-Payloads, steigt die Eager-Gesamtrechnung nach Eviction auf 834,68 beziehungsweise 906,91 MiB. Selbst mit auf 64 MiB begrenztem Zusammenhangspool ergeben sich 756,28 beziehungsweise 796,87 MiB. Homogene Fernblöcke sind dabei bereits implizit gerechnet. Diese Zahlen sind konservativ gegenüber einer dichten Ablage aller Fernzellen, aber keine exakte Hierarchiemessung.

Die Haupt-Frame-Dateien erfassen ihre Poolprojektion nach dem Entladen. Während des Ladens vor der Eviction können alte und neue Daten gleichzeitig leben. Eine ergänzende Auswertung rekonstruiert diesen Handover-Peak aus den neuen Block-/Payload-/Summarymengen und dem vorigen Frame, ohne die Generatorfahrt erneut auszuführen. Er darf nicht mit dem bereinigten Peak verwechselt werden. Für den endgültigen Koordinator gilt weiterhin Zulassung vor dem Laden; fehlender Handoverplatz bedeutet Rückstau.

### Tatsächlich komprimierter Ferncache und konservative Neubewertung

**Belegt, separater Messfall:** Der Endzustand der 50-m/s-Fahrt enthält 20.728 grobe Spalten und 40.495 L1–L4-Blöcke. Ihre synthetischen Summary32-Mittelpunktbytes ergeben dicht 663.470.080 B, also 632,73 MiB. Der tatsächlich ausgeführte zlib-6/Rohdaten-Größenvergleich speichert 4.397.042 B Payload, also 4,19 MiB. Alle 40.495 vollständigen Roundtrips sind bytegleich; alle Scratchleases werden freigegeben. Für diesen Datensatz gewann zlib bei jedem Block. Die unkomprimierbare Rückfallvariante wird separat getestet. [Snapshot-Rohdaten](raw/terrain_lod_midpoint_snapshot_50.json), [Einzelblöcke](raw/terrain_lod_midpoint_snapshot_50.csv)

Die gemessene Cachefassung berechnete einschließlich 512 B Grundmetadaten je Eintrag 27.722.162 B. Eine anschließende Eigentumsgrößenprüfung zeigte, dass die ersten Python-Dataclass-Instanzen größere Dictionaries besitzen. Der endgültige Code berechnet deshalb 1024 B Grundmetadaten zuzüglich Token und Payload; ein Regressionstest prüft die tatsächlichen Einzelobjektgrößen auf diesem Host. **Gerechnet:** Für denselben bereits gemessenen Datensatz sind das exakt 48.455.602 B, also 46,21 MiB. Payloads, Kompression und Gleichheitsbelege bleiben unverändert. Die alte gemessene Cachefassung ist archiviert; die neue Gebühr wird nicht nachträglich als damalige Messung ausgegeben. [Neubewertung](raw/terrain_lod_midpoint_snapshot_50_recost.json)

Der separate Snapshotlauf benötigte 60,44 s für den Generator, 12,14 s für Cacheeinträge und 4,64 s für Materialisierung samt Vergleich; gesamter Lauf 102,76 s. Diese Zeit wird nicht in die bereits abgeschlossenen Kamerafahrten eingerechnet.

**Gerechnet, nur Endzustand:** 64,12 MiB kanonische L0-Gebühren plus 46,21 MiB endgültige grobe Cachegebühren plus vollständig reservierte 288 MiB aller übrigen Pools ergeben 398,33 MiB. Das ist eine nachvollziehbare Momentaufnahme dieses synthetischen Datensatzes. Sie zertifiziert weder jeden Übergabezeitpunkt der Fahrt noch die tatsächliche konservative Fernhierarchie oder deren Kompressionsrate. Der gültige allgemeine Schutz bleibt die gemeinsame Aufnahmeprüfung mit Rückstau. [Gesamtauswertung samt Formeln](raw/measurement_overview.json)

Die vor dem Entladen rekonstruierten Eager-Projektionen betragen 551,86 beziehungsweise 605,66 MiB; darin überschreiten die Zusammenhangsgebühren mit 143,93 beziehungsweise 175,96 MiB weiterhin den vorgesehenen 64-MiB-Pool. [Handover 10](raw/terrain_drive_10_handover.json), [Handover 50](raw/terrain_drive_50_handover.json)


## 9. Tests, Prüfung und Reproduktion

**Abschließender Beleg:** 157 Tests bestanden, keine Fehler, Laufzeit 28.824 s. Der Kindprozess lief tatsächlich unter `RLIMIT_AS = 671.088.640 B`, also 640 MiB; Exitcode 0. Gemessenes Kindprozess-Peak-RSS: 157.77 MiB. Der Test der Betriebssystemschranke versucht zusätzlich eine 700-MiB-Allokation und verlangt deren Verweigerung. [Endgültiges Testlog](raw/final_tests.log), [Prozessbeleg](raw/bounded_tests.json), [Limit-Tests](tests/test_limits.py)

Die Tests verteilen sich auf Storage, Codec, Zusammenhang, Runtime/Jobs, Streaming, LOD, Terrain, realen Krater und Prozessgrenze. Die endgültige Cachegebühr ist in diesem Lauf bereits enthalten. Ein vorheriger 156-Test-Lauf bleibt als historischer Beleg erhalten, ist aber nicht der Endstatus.


Die unabhängige Prüfung konzentrierte sich auf inkonsistente Zustände und Speicherlücken. Sie fand eine überschreibbare pausierte Job-ID, eine nur teilweise begrenzte Suchfrontier, einen ursprünglich getrennten LOD-Pool sowie fehlende Mutationsscratch-Zulassung. Alle wurden korrigiert und mit Regressionstests abgesichert. Die Nachprüfung fand zusätzlich den oben beschriebenen falschen Abschluss nach verweigertem Lazy-Summary-Aufbau; auch dieser Fehler ist korrigiert. [Prüfakte](docs/REVIEW.md)

Die wichtigsten Belege sind unabhängig vom jeweiligen Happy Path: globaler Zell-Floodfill gegen Blockgraph, Originalpack und Original-Crop gegen neuen Adapter, tatsächliche Prozessabbrüche vor und nach Commits, absichtlich korrupte Datensätze, negative Koordinaten, verschwundene/stale Abhängigkeiten, volle Teilbudgets, ABA-Undo und mehrfach zugestellte Übergaben.

### Start und eigener Lauf

```bash
python -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
python -m unittest discover -v
python scripts/demo.py --output eigener-kraterlauf
```

Der Krater-Ausgabeordner muss frisch sein. Unter Linux beziehungsweise WSL ist die echte Prozessgrenze reproduzierbar:

```bash
python scripts/run_bounded.py --receipt eigener-testbeleg.json -- -m unittest discover -v
python scripts/run_bounded.py --receipt eigener-runtimebeleg.json -- scripts/benchmark_runtime.py --out eigene-runtimewerte
python scripts/benchmark_terrain.py --out eigene-werte --only exports
python scripts/benchmark_terrain.py --out eigene-werte --only drives
python scripts/benchmark_terrain.py --out eigene-werte --only supplements
```

Die letzten beiden Befehle sind ausführliche Messungen und benötigen mehrere Minuten. Die exakte bei den fünf Hauptfällen gemessene Skriptfassung ist zusätzlich unter `raw/terrain_benchmark_drive_measured.py` archiviert; ihre SHA stimmt mit den ursprünglichen Messbelegen überein. Spätere Nachauswertungen und der endgültige Runtime-Code haben eigene Hashes. Historische Rot-/Grün-Logs dokumentieren Zwischenstände; für den endgültigen Teststatus gilt ausschließlich das Abschlusslog.

### Inhalt der Lieferung

| Bereich | Dateien |
| --- | --- |
| Ergebnis und Vertrag | `REPORT.md`, `README.md`, `docs/CONTRACT.md` |
| Implementierung | `hestia_world/` |
| Unit-, Fehler-, Absturz- und Integrationstests | `tests/` |
| Reproduktion | `scripts/`, `requirements.txt` |
| Originale R2-Quellen und Datenausschnitte | `fixtures/terrain_revision2/` |
| Einzelblock-, Spalten-, Frame- und Timing-Rohdaten | `raw/` |
| GitHub-Pins und Originalquellen | `docs/SOURCES.md`, `reference_sources/` |
| Integritätsnachweis der Lieferung | `SHA256SUMS.json` |

## 10. Konkrete Integrationsentscheidungen für das Engine-Paket

Für den Produktadapter ergeben sich aus der Referenz fünf notwendige Regeln. Erstens muss die kanonische Residenz vor jede bisher implizit vollständig geladene Terrainabfrage geschaltet werden. Zweitens sind Material-IDs, Herkunft und Fugen getrennt zu importieren. Drittens benötigt der Worker einen eindeutig verantwortlichen Commitkoordinator mit Tickets, Revisionsprüfung und dauerhaftem Übergabeprotokoll. Viertens dürfen Komponentenlabels und Fernstufen keine eigenen ungeprüften Nebenpools besitzen. Fünftens müssen physikalische Freigaben an begrenzter Arbeit oder unbekannten Nachbarn anhalten.

Die noch offene Produktabnahme ist genau benennbar: konservative gesamte Fernhierarchie über 1 km während Fahrt und Änderungen, sichtbare LOD-Nähte, echte Physik-/Mesh-/Runtime-Allokationen, OPFS-Adapter und Zielhardwarezeiten. Diese Aufgaben ändern den hier geprüften Weltvertrag nicht; sie bestimmen, ob die gewählten Reichweiten und Geschwindigkeiten unter dem tatsächlichen Engine-Gesamthaushalt ohne sichtbare Verzögerung erreichbar sind.
