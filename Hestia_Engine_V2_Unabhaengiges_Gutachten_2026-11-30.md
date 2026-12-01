# Empfehlung in fünf Sätzen

Ich empfehle, vor dem Ausbau zur großen Welt einen eigenen Abschnitt für Korrektheit, Arbeitsplanung und Persistenz einzuschieben.
Der aktuelle Kern kann bei fortlaufenden Eingaben abgetrennte Bauwerke in Darstellungspartikel verwandeln, gültige Aufprallschäden dauerhaft zurückstellen und bei identischen Eingaben abhängig von der Uhr unterschiedliche Weltzustände erzeugen.
Rust/WASM, Rapier und WebGPU sollten für diese Reparaturen zunächst bestehen bleiben, weil die nachgewiesenen Ursachen überwiegend in Hestias Zustandsübergängen und Arbeitsplanung liegen.
Die Aussage „das Budget trägt ungefähr 270 bewegte Körper“ ist als allgemeine Planungsgrundlage ungeeignet, und die versprochene Sichtbarkeit innerhalb zweier Bilder ist mit den vorhandenen Messungen nicht durchgehend belegt.
Die nächste Abnahme sollte deshalb Fortschritt unter dauernden Änderungen, wiederholbare Zustandsübergänge, erhaltene Bruchinformationen und korrektes Verhalten an Ladegrenzen prüfen, bevor zusätzliche Threads oder eine andere Physikbibliothek bewertet werden.

---

# Unabhängiges Gutachten: Hestia Engine V2

**Datum:** 30.11.2026. **Gegenstand:** Plan, Berichte und Kern bis Paket 2.3b. **Änderungen am Repository:** keine.

## 1. Prüfgrundlage und Aussagegrenzen

Maßgeblich ist die beigefügte ZIP `Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(3).zip`. Laut `LIESMICH.txt:1–2` stammt sie vom Branch `feature/hestia-engine-v2-phase-2-3b`, Commit `1a115d774ccbdcff30b8febc261686c26dca7d76`. Das ist eine Herkunftsangabe des Exports, keine hier unabhängig überprüfte Git-Historie. Der im Auftrag genannte öffentliche Branch wurde nicht als Ersatz für den neueren ZIP-Kern verwendet.

**SHA-256 der geprüften ZIP:**

```text
7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f
```

Gelesen wurden `docs/hestia/engine-v2/ExecPlan.md`, `Phase-2.md`, alle neun `BERICHT.md` sowie sämtliche 13 Rust-Dateien unter `engine/hestia-core/src`, zusammen 5.273 Zeilen. Für Schnittstellen und Abnahmebehauptungen wurden außerdem die betreffenden Worker-, Darstellungs- und Messläuferstellen sowie ausgewählte Rohdaten geprüft. Die neun Berichte sind im Quellenverzeichnis einzeln aufgeführt. Alle folgenden Datei- und Zeilenangaben beziehen sich auf die unverändert entpackte ZIP, nicht auf den öffentlichen Branch.

Bei verkürzten Pfaden stehen Rust-Dateien unter `engine/hestia-core/src/`, Browserdateien unter `apps/weltraum-browser/src/engine-v2/` und Paketberichte unter `docs/hestia/engine-v2/`.

### Nachweisarten

| Kennzeichnung | Bedeutung |
|---|---|
| **Ausgeführt** | Eigene funktionale Gegenprobe mit einer unveränderten, mitgelieferten WASM-Datei unter Node 24.22.3. |
| **Quellbeleg** | Kontrollfluss oder Datenverlust ist unmittelbar im angegebenen Code nachvollziehbar. |
| **Archivmessung** | Messwert aus den mitgelieferten Berichten beziehungsweise Rohdaten; keine neue Laptopmessung. |
| **Berechnet** | Rechnung aus Zellgröße, Abmessungen oder Datenstrukturen, mit angegebenen Annahmen. |
| **Entwurfsrisiko** | Folgerung für die geplante Erweiterung; kein schon ausgeführter Fehlerfall der noch fehlenden Funktion. |

Die vorhandenen Smoke-Programme für Granate, Kugel, Halle und Turm liefen mit Scalar- und SIMD-WASM erfolgreich durch. Zusätzlich wurden die unten beschriebenen Gegenproben ausgeführt. Ein bestandener Smoke widerspricht einem Fehler bei einer anderen Eingabefolge nicht.

**Ein Neubau aus dieser ZIP war nicht möglich:** `engine/hestia-core/Cargo.toml:11,19` referenziert angepasste Rapier-/Parry-Verzeichnisse unter `handoff/`, die der Export nicht enthält. Außerdem fehlen das Browser-Paketmanifest und hier eine Rust-Toolchain. `build.ps1:8–16` setzt lokale Windows-Werkzeugpfade voraus. Ein Cargo-Lockfile ersetzt fehlende lokale Pfadquellen nicht [R2]. Der Bericht zu 2.3b dokumentiert dagegen zwei identische Builds im vollständigen ursprünglichen Checkout (`BERICHT.md:34–35`). Aus dem unvollständigen Export folgt daher kein Beweis, dass dort D6 verletzt wurde.

Die tatsächlich geprüften Binärdateien stimmen mit den im Bericht angegebenen Hashes überein:

| Variante | SHA-256 |
|---|---|
| Scalar | `e555279bc184b2e0e07146dc5f532172ae0aa4f55f9411b7c934eac3f7da4488` |
| SIMD | `769b2f708767e429328525a5732a192e31780136e69ee2a55d57ddd228269a64` |

**Nicht behauptet:** ein eigener Browser-/GPU-Benchmark, erneut ausgeführte Rust-Tests oder die unabhängige Übereinstimmung eines neu kompilierten Kerns mit diesen Binärdateien. Die neu ausgeführten Tests prüfen Funktionen, keine Leistungsprognose für Bennis Laptop.

## 2. Die zehn wichtigsten Befunde nach Schwere

**P1** bedeutet: vor einer Erweiterung der betroffenen Kernmechanik beheben. **P2** bedeutet: vor der dazugehörigen Welt-, Material- oder Abnahmeerweiterung ausdrücklich lösen. Innerhalb dieser Gruppen steht der folgenreichere Befund zuerst. Ein neuer Absturz im gewöhnlichen Bedienpfad wurde nicht belegt; deshalb enthält die Liste keinen erfundenen Absturzbefund.

| Rang | Priorität | Befund | Nachweis |
|---:|---|---|---|
| 1 | P1 | Dauernde entfernte Edits blockieren Freigaben und können ein ganzes Dach zu Partikeln machen. | Ausgeführt, Quellbeleg |
| 2 | P1 | Wandzeit steuert den Weltzustand; gleicher Seed und feste Schrittweite reichen nicht für Wiederholbarkeit. | Ausgeführt mit kontrollierter Uhr, Quellbeleg |
| 3 | P1 | Ein gültiges Körperlimit kann einen Aufprallbruch dauerhaft blockieren. | Ausgeführt, Quellbeleg |
| 4 | P1 | Wesentliche Bruchoperationen sind nicht unterbrechbar; die 270-Körper-Annahme verdeckt diese Last. | Quellbeleg, Archivmessung |
| 5 | P1 | Beim Besitzerwechsel gehen innere Risse verloren und das Materialbruchmuster verschiebt sich. | Quellbeleg, unabhängige Nachrechnung |
| 6 | P2 | Der Zusammenhangsindex vervielfacht die Zelldaten; dünn besetzte Chunk-Verwaltung reicht für dichte Welten nicht. | Quellbeleg, Berechnung, Speichermessung |
| 7 | P2 | Nicht geladene Welt, bekannte Luft und persistenter Zwischenzustand haben noch keinen brauchbaren Vertrag. | Quellbeleg, Entwurfsrisiko für Paket 2.4 |
| 8 | P2 | Zusammenhang wird mit Tragfähigkeit gleichgesetzt; ruhender Schutt wird wieder fest verschweißt. | Ausgeführt, Quellbeleg, bewusste Modellgrenze |
| 9 | P2 | Die Massenbilanz bewahrt ein Summenkonto, aber keinen räumlichen Materialbestand. | Quellbeleg, bewusste Modellgrenze |
| 10 | P2 | Die Abnahme misst GPU-Abschlüsse und Simulationsschritte, formuliert daraus aber weitergehende Sichtbarkeits- und Zeitversprechen. | Archivmessung, Quellbeleg |

### 1. Fortlaufende Änderungen verhindern auch überfällige Freigaben

**Dateien:** `engine/hestia-core/src/physics.rs:449–465,648–674,755–786,887–890`; Einreichung über `apps/weltraum-browser/src/engine-v2/simulation.worker.ts:104–113,148–150`. Vertrag: `docs/hestia/engine-v2/phase-2/2.3b/BERICHT.md:20–24,58–59`.

**Belegt:** `!had_direct_changes` sperrt die gesamte Freigabe, einschließlich des Falls `expires_now`. Jeder wirksame neue Edit setzt die Zusammenhangssuche zurück und entleert die vorhandene Freigabewarteschlange zurück in die globale Suche. Ob der neue Schnitt den wartenden Körper räumlich berührt, wird dabei nicht unterschieden. Sobald die Suche fertig ist und ein freier Schritt die Freigabe erreicht, klassifiziert die Überlastregel überalterte Teile als Partikel, unabhängig davon, ob gerade Körperkapazität frei ist.

**Gegenprobe mit Standardlimits:** Zuerst der normale Schnitt bei `[34,32,34]`, danach 120 Schritte lang je ein räumlich entfernter Bodenschnitt. Jeder Bodenschnitt entfernt tatsächlich 64 Zellen. Bis Schritt 121 entsteht kein Körper. Im ersten änderungsfreien Schritt 122 wird der 384-Zellen-Felsarm vollständig zu einer Partikelgruppe. Gemeldet werden 117 Warteschritte mit SIMD und 102 mit Scalar, obwohl die Grenze 60 beträgt. Der Unterschied des erkannten Ablösezeitpunkts passt zu Befund 2. Die Blockade tritt in beiden Varianten auf.

Eine zusätzliche Hallenprobe mit 80 entfernten Bodenschnitten ersetzt das **100.352-Zellen-Dach** nach 81 Warteschritten durch eine einzelne Partikelgruppe. Die Zahlengleichheit der Massenbilanz bleibt dabei erhalten. Freie Plätze verhindern den Fehler nicht.

**Warum schwerwiegend:** Ein stetiger Strom von Änderungen ist für Explosionen, Aufprallfolgen, Erosion und Wetter gerade der künftige Normalfall. Ein globaler Eingangsstrom darf unabhängig vorbereitete Weltänderungen nicht beliebig lange blockieren.

**Vorschlag:** Jobs an ihre gelesenen Geometrie-, Komponenten-, Portal- und Ankerrevisionen binden. Nur bei geänderten Abhängigkeiten neu prüfen; unabhängige Freigaben und ihr Alter behalten. Räumlicher Abstand der Treffer allein beweist keine Unabhängigkeit: Auch eine weit entfernte Stütze kann dieselbe Brücke tragen. Pro Tick ein festes Kontingent für bereits geprüfte Freigaben reservieren. Überfällige große Bauteile behalten eine physische Repräsentation; eine Wartefrist allein darf sie nicht zu Staub machen. Abnahmetest: derselbe Schnittstrom bei freier Körperkapazität, inklusive Zellbesitz und nachweislich erzeugtem Körper.

### 2. Die Uhr ist ein versteckter Eingang der Simulation

**Dateien:** `physics.rs:425–448,455–491,498–503,755–838,1337–1403`; `structure.rs:439–442`; `sprengplatz.rs:258–277`; `wasm.rs:6–10`. Vorhandener engerer Regressionstest: `physics.rs:2116–2169`.

**Belegt:** `now_ms()` entscheidet, wie viel Brucharbeit fertig wird, wann Körper erscheinen und wann schlafende Körper wieder Terrain werden. Die gemessene Physikzeit beeinflusst sogar das Budget des nächsten Schritts. Diese Entscheidungen verändern die Kontaktfolge und später auch die Geometrie. Ein festes `dt = 1/60` macht diese Übergänge nicht zeitunabhängig. Rapier verlangt für deterministische Vergleiche insbesondere dieselbe Erzeugungs-/Entfernungsreihenfolge und dieselben Anfangszustände [R1].

**Kontrollierte Gegenprobe:** Ein unverändertes SIMD-WASM, Seed `17845293`, eine Granate bei `[112,51,80]`, Standardkonfiguration, 180 Schritte. Nur der Import `performance.now()` wurde durch eine monotone Testuhr ersetzt. Sie steigt pro Aufruf um 0,0001 beziehungsweise 0,01 ms. Beide Varianten wurden jeweils zweimal wiederholt.

| Zustand nach Schritt 180 | Uhr A, beide Wiederholungen | Uhr B, beide Wiederholungen |
|---|---:|---:|
| Verbleibende Starrkörper | 46 | 47 |
| Aktive Starrkörper | 46 | 0 |
| Zellen in Starrkörpern | 9.578 | 9.604 |
| Zellen im Terrain | 8.609.015 | 8.608.989 |
| Partikelzellen | 27 | 27 |
| Hash der Körper-IDs, Posen und Schlafzustände, Präfix | `a416c3753ea6` | `85982994cd94` |

Innerhalb jeder Uhr stimmen die vollständigen geprüften Zustände und Hashes überein. Zwischen den Uhren unterscheiden sie sich. Das ist ein Nachweis der Zeitabhängigkeit, **keine Messung eines realen Hardwarefaktors**. Er beweist auch nicht die genaue Ursache aller 45–278 Hallenfragmente aus dem Browserbericht.

**Vorschlag:** Simulationsrelevante Arbeitsmengen und Reihenfolgen aus Ticknummer, stabilen IDs und einer versionierten Konfiguration bestimmen. Die Wandzeit misst und steuert die Ausführungsgeschwindigkeit, nicht die Wahl der verbleibenden Weltgeometrie. Falls adaptive Qualitätsentscheidungen die Physik ändern sollen, müssen sie explizite, mitgespeicherte Befehle sein. Abnahme: gleiche Befehlsfolge mit unterschiedlichen Uhren, CPU-Lasten und Darstellungsraten; Vergleich kanonischer Zustände an gleichen Ticks. Plattformübergreifende bitgenaue Physik ist ein zusätzlicher, separat zu prüfender Anspruch.

### 3. Ein zulässiges Körperlimit kann einen Bruchauftrag dauerhaft blockieren

**Dateien:** `physics.rs:412–417,482–486,1182–1200`; öffentliche WASM-Konfiguration `wasm.rs:85–98`.

**Belegt:** Ein Körperlimit von 1 ist erlaubt. Benötigt ein Bruch mehr Kinder als zugelassene Plätze, wird derselbe Aufprall wieder hinten eingereiht. Es gibt für grundsätzlich unzulässige Pläne keinen alternativen Abschluss. In Hallen-/Turmszenen verhindert eine nicht leere Aufprallwarteschlange zusätzlich den normalen Rückführungszweig.

**Gegenprobe in Scalar und SIMD:** Halle, Seed `17845293`, `configure_work(6, 8, 1)`, dann `submit_structure_blast()`. Der erste schädigende Kontakt tritt in Schritt 59 auf. In den Schritten 120, 360 und 630 verbleiben ein wartender Aufprall und ein schlafender Körper mit 100.352 Dachzellen. Die Zahl aktiver Körper ist null, der kumulierte Körperschaden ebenfalls null; 216 Bodenzellen wurden beschädigt. Mit Limit 240 entstehen im Vergleichslauf bis Schritt 120 45 Körper. Dass der Fall dauerhaft stecken bleibt, folgt aus `child_count > active_limit`, nicht allein aus der Länge des Versuchs.

**Vorschlag:** Vorübergehend fehlende Plätze und einen prinzipiell zu großen Plan unterscheiden. Einen zu großen Plan deterministisch gröber darstellen, Kinder zusammenfassen oder einen festgelegten Ersatzplan mit vollständiger Materialbilanz wählen. Eine gestaffelte Übergabe braucht eindeutigen Eltern-/Kinderbesitz und eine vollständige Kollisionsrepräsentation in jedem Zwischenzustand. Bloß längeres Warten löst diesen Fall nicht. Testmatrix: Limits 1, 2 und Standard sowie kurzfristig belegte, später frei werdende Plätze.

### 4. Der Arbeitszeitregler umfasst nicht die teuersten unteilbaren Operationen

**Dateien:** `physics.rs:444–448,503–507,1069–1109,1122–1145,1219–1235`; `structure.rs:308–353,439–456,478–485`; `physics.rs:714–738,1803–1814`. Messung: `docs/hestia/engine-v2/phase-2/2.3b/BERICHT.md:64–75`.

**Belegt:** Für Bauwerksszenen setzt der Kern `damage_deadline = f64::INFINITY`. Ein großer Körper wird für den Aufprall vollständig in ein temporäres Raster kopiert; Bruchmuster und Zusammenhang werden ohne Zeitgrenze ausgewertet. Später entstehen sämtliche Kindcollider in einer weiteren ungeteilten Übergabe. Auch außerhalb dieses Sonderfalls sind der Labelbau eines Chunks, das Sammeln/Sortieren einer großen Komponente und die Distanzrechnung zu allen ausstehenden Änderungszentren nicht innerhalb der Operation unterbrechbar.

Der Plan verspricht, Kosten hingen von der Änderung statt von der Weltgröße ab (`ExecPlan.md:31–32,146–147`). Das benötigt eine präzisere Definition: Vier entfernte Stützzellen können einen Körper mit hunderttausend Zellen auslösen. Schon dessen explizite Materialisierung benötigt Arbeit proportional zur Ausgabegröße. Bei `C` Fragmentzellen und `E` Änderungszentren kostet die aktuelle Prioritätsberechnung zudem `O(C × E)`.

**Archivmessung:** Hallen-/Turmbruch braucht im Browser 34–53 ms, trotz Verteilung von Vorbereitung und Übergabe auf zwei Schritte. Das sind etwa 2,0–3,2 Zeitbudgets zu je 16,67 ms. Die Halle erreicht im RTX-Lauf höchstens 105 bewegte Körper, der Turm 103. Ein anderes Körperlimit behebt diese Einzelspitzen nicht automatisch.

**Korrektur der 270-Annahme:** `tests/engine-v2/run.mjs:171–188` unterscheidet den *ersten zeitlichen* Überlauf vom Überlauf bei der *kleinsten Körperzahl*. Die aktuelle Rohdatei `phase-2/2.3b/paket-23b-02/raw.json:414907–414918,419519–419530` enthält 265–274 für den ersten, aber 156–180 für den zweiten Wert. Der Haufen deaktiviert außerdem Aufprallschäden (`physics.rs:961–979`) und verwendet andere CCD-/Dämpfungsregeln (`1725–1745`). Eine sichere, szenenübergreifende Kapazität ist damit nicht gemessen.

**Vorschlag:** Labelbau, Komponentensammlung, Materialisierung und Collider-Vorbereitung in fortsetzbare Arbeit mit klaren Mengengrenzen zerlegen. Fertige Änderungen nur nach Versionsprüfung kurz übernehmen. Kontakte, neu eingefügte Collider, Körperoberfläche und betroffene Zellen zusätzlich zu Körperzahlen messen. Als kleiner Vorabgewinn lassen sich doppelte Bounds-/Masse-/Trägheitsberechnungen im Kinderpfad entfernen (`physics.rs:1219–1233,1817–1820` gegenüber `280–295`); ein bestimmter Millisekundengewinn ist dafür noch nicht belegt.

### 5. Bruchzustand und Materialkoordinaten überleben die Ablösung nicht vollständig

**Dateien:** `structure.rs:88–99,118–128,478–485`; `physics.rs:209–219,1075–1114`; `sprengplatz.rs:282–308,410–445`. Vorgabe D5: `Phase-2.md:39`.

**Belegt:** Das Terrain speichert gelöste Flächen zusätzlich zur Belegung. Ein abgelöster Körper bekommt dagegen nur `Vec<Voxel>`, also Zellposition und Material. Eine bereits getrennte innere Fuge, deren Seiten noch über einen anderen Weg verbunden sind, ist darin nicht mehr repräsentiert. Beim nächsten Aufprall wird ein frisches Terrain aufgebaut.

Zusätzlich verschiebt `prepare_body_impact` Zellen und Treffer um eine Zelle in Y, um die Verankerung bei `y=0` zu umgehen. Genau diese Koordinaten bestimmen aber die Voronoi-Zuordnung. Der feste Materialpunkt bekommt somit ein um 12,5 cm versetztes Muster.

**Unabhängige Nachrechnung der vorhandenen Hash-/Tile-Regeln:** Beim Standardseed und Hallenmaterial `[7,6,7]` gehören `(71,36,69)` und `(72,36,69)` im Terrain zu den unterschiedlichen Keimkacheln `(10,5,10)` und `(10,6,10)`. Nach dem internen Y-Versatz gehören beide zu `(10,6,9)`. Das belegt den Musterwechsel. Die Nachrechnung ist kein vollständiger physikalischer Folgetreffertest; der Verlust bereits gespeicherter Fugen folgt unmittelbar aus den Datentypen und dem Neuaufbau.

**Vorschlag:** `AnchorPolicy` getrennt von Materialkoordinaten modellieren, beispielsweise `Bedrock`, `ExternalSupport` und `None`. Jeder Körper erhält einen festen Materialrahmen und die noch relevanten offenen Binnenfugen. Auch Körper→Kinder muss diese Daten übernehmen. Abnahme: vorgeschädigter Ring mit Alternativpfad, Abtrennung und zweiter Schnitt; derselbe Materialpunkt behält seine Fugen. Die bei der Rückführung implementierte allseitige Verschweißung ist eine andere Modellentscheidung, siehe Befund 8.

### 6. Der Zusammenhangsindex ist für große dichte Gebiete zu speicherintensiv

**Dateien:** `structure.rs:95–128,308–353`; `physics.rs:348–371`. Ziel: `Phase-2.md:114–123`.

**Belegt:** Pro belegtem Chunk existieren 4.096 Materialbytes. Bei Bedarf kommen 4.096 Fugenbytes, 8.192 Labelbytes, eine zweite Sammlung aller Zellen als `Voxel` und eine Liste der Grenznachbarschaften hinzu. Der Labelcache wird beim Edit eines Blocks invalidiert, besitzt aber keine räumliche oder mengenmäßige Verdrängungsregel. Beim Weltaufbau bekommt jeder belegte Chunk einen statischen Collider.

**Berechnung für einen vollständig gefüllten, gelabelten 16³-Chunk auf wasm32:**

| Bestandteil | Nutzdaten |
|---|---:|
| Materialien | 4 KiB |
| Lokale Labels, `u16` | 8 KiB |
| 4.096 kopierte `Voxel`, angenommen 16 Byte je Eintrag | 64 KiB |
| 6 × 16² Grenzpaare, angenommen 28 Byte je `(Cell, Face)` | 42 KiB |
| Summe ohne Fugen, Vektorreserve, Hashverwaltung und Physik | **118 KiB** |

Die Strukturgrößen sind eine Rechnung für das übliche wasm32-Layout, keine hier ausgeführte Rust-`size_of`-Messung. Schon ohne die Grenzpaare sind es 76 KiB. Viele kleine Komponenten können zusätzliche Verwaltungsdaten benötigen.

Eine 1 km × 1 km große, nur 4 m dicke homogene Schicht braucht bei voller 0,125-m-Auflösung **1,91 GiB allein für die Materialslots**. Eine 16 m dicke Schicht benötigt dafür 7,63 GiB. Diese Zahlen unterstellen absichtlich keine Kompression oder Entfernungsstufen; sie zeigen, weshalb die heutige Repräsentation nicht einfach auf die Zielwelt vergrößert werden kann.

**Eigene Speichermessung:** Der aktuelle Sprengplatz mit 2.138 belegten Chunks reserviert im frischen SIMD-Prozess nach Aufbau 23,06 MiB WASM-Linearspeicher und nach dem ersten Snapshot 25,25 MiB. Das ist kein vollständig gelabelter Kilometerfall und auch kein Gesamtverbrauch von Browser, JavaScript und GPU.

**Vorschlag:** `Uniform(material)` für homogene Chunks, Palette oder dichte Seiten erst bei Bedarf, lokale Indizes statt vollständiger Weltkoordinaten pro Mitglied, kompakte Grenzportale und begrenzter Labelcache. Collider nur für den physikalisch aktiven Bereich vorhalten. Die geplanten Entfernungsstufen sind notwendig, aber ein fernes Render-LOD darf nicht die letzte Kopie einer feinen dauerhaften Weltänderung ersetzen.

### 7. Streaming und Speichern benötigen einen expliziten Grenz- und Zwischenzustandsvertrag

**Dateien:** `structure.rs:155–171,230–237,429–437,498–509`; `physics.rs:703–710,160–177,1606–1619`; `reference.rs:125–149`; `sprengplatz.rs:6,156–165`; `retirement.rs:142–156`. Plan: `Phase-2.md:114–123`.

**Belegt:** Die Produktionswelt unterscheidet einen fehlenden Chunk nicht von bekannter Luft. Die begrenzte Testwelt kann `UnknownBoundary` erzeugen; `World::advance_damage` würde bei diesem Status durch seine Assertion abbrechen und im WASM einen Trap auslösen. Dieser Pfad ist im jetzigen Produktionsaufbau unerreichbar. Die als `streamed` bezeichnete Referenzprüfung baut dieselbe vollständige Fixture auf und wärmt ihre Labels vor. Die 72 Durchläufe sind acht Geometrien in drei Zuständen und drei Wiederholungen; sie testen kein tatsächliches Entladen eines tragenden Nachbarchunks.

Hinzu kommen feste Sprengplatzgrenzen von 512 × 128 × 512 Zellen in Kugeländerung und Rückführung. Der Renderdelta enthält Belegung und Geometrie, aber keinen vollständigen Spielstand mit Materialien, Fugen, Geschwindigkeiten und offenen Aufträgen.

**Einordnung:** Paket 2.4 ist noch nicht umgesetzt. Das Fehlen fertigen Streamings ist daher kein gebrochener Implementierungsauftrag. Der Befund ist, dass die jetzige Abnahme „1 km durchlaufen, speichern/laden, Speicher berichten“ die kritischen Semantiken nicht festlegt. Ein naives Einhängen von LOD/IO in die vorhandenen Abfragen würde unbekannte Stützen als Luft behandeln oder einen bislang unmöglichen Assert-Pfad öffnen.

**Vorschlag:** Mindestens `Unloaded`, `KnownEmpty` und `Resident` unterscheiden. Strukturverbindungen zu kalten Regionen als versionierte Portale/Summaries erhalten. Solange eine entscheidende Nachbarinformation fehlt, ist das Ergebnis `PendingBoundary`, kein bestätigter Einsturz. Save-Checkpoints müssen Besitzer, Material, Fugen, Jobs, Tick, IDs, Generatorversion und Physikzustand einschließen. Rapier dokumentiert hierfür als Upstream-Option die Serialisierung mit `serde-serialize` [R3]. Ob die lokale Abspaltung den für einen fortsetzungsgleichen Wiederanlauf nötigen Zustand erhält, muss ein eigener Speichern-/Laden-/Weiterrechnen-Test prüfen. Eine solche API des gelieferten WASM ist damit noch nicht belegt.

**Abnahme:** Eine Brücke und ein Damm über einer Ladegrenze, Kamerafahrt weg und zurück, Save während eines offenen Bruchjobs und Wiederaufnahme nach Prozessneustart. Den Zustand mit einer durchgehend residenten Referenz vergleichen. Ein Grenzvertrag für Wasser muss Ein-/Ausfluss ebenso erhalten wie Festmaterial und Unterstützung.

### 8. Ein Pfad zum Boden ist keine hinreichende Standprüfung

**Dateien:** `structure.rs:325–346,488–511`; `retirement.rs:82–107`; `physics.rs:1449–1453`; `structure.rs:186–197`. Bewusste Einschränkung: `ExecPlan.md:135–138`.

**Ausgeführt:** Drei Hallenstützen wurden unten getrennt, die vierte über vier Höhenlagen auf eine einzige Zelle Querschnitt verjüngt. Das Dach bleibt weitere 180 Schritte statisch, ohne wartende Fragmente oder aktive Körper. Erst das Entfernen der letzten vier Stegzellen löst im Folgeschritt einen Körper mit 101.306 Zellen einschließlich Stützenresten aus. Das Dach allein wiegt nach Materialtabelle und Zellzahl **352,8 t**. Ohne weitere Änderungen bleibt es nach der implementierten Regel auf einem Querschnitt von 12,5 × 12,5 cm verankert.

Die Schnittfolge in der Hallenszene: in Schritt 1 `[72,2,56]`, `[72,2,70]`, `[86,2,56]`; in Schritt 2 `[87,8,70]` und `[86,8,71]`; 180 Leerschritte; in Schritt 183 `[86,8,70]`. Der letzte Schnitt entfernt vier Zellen, Schritt 184 erzeugt den genannten Körper.

Das ist keine falsche Ausführung des Plans: Der Plan schließt Traglast ausdrücklich aus. Es ist eine für glaubwürdigen großflächigen Einsturz relevante **falsche Modellannahme**, wenn „Zusammenhang“ als ausreichend betrachtet wird. Der Turmtest gibt außerdem einen zusätzlichen Impuls am Fuß (`einsturz.rs:56–61`, `physics.rs:865–882`); er belegt Fallen und Aufprall, keine allgemeine Standprüfung bei asymmetrischem Resttragwerk.

Bei der Rückführung gilt jede der sechs Nachbarschaften zu Terrain als Unterstützung. `weld_insert` schließt anschließend alle angrenzenden Fugen. So kann loser Schutt strukturelle Zugverbindungen bilden. Dass ein solcher Haufen nach Entfernen seiner ursprünglichen Auflage seitlich kleben kann, ist eine Codefolgerung; die ausgeführte Gegenprobe prüft den Hallensteg.

**Vorschlag:** Eine einfache, materialabhängige Stützheuristik mit Eigenlast, tragendem Querschnitt, Hebelarm und begrenzter Zug-/Scherkapazität prüfen. Neben Komponenten-/Portalverbindungen muss sie lokale Engstellen innerhalb eines Chunks erfassen. Die aktuellen `strengthN`-Aufprallschwellen sind dafür nicht automatisch passend und müssen getrennt kalibriert werden. Losen Schutt als drucktragende Ablagerung kennzeichnen; starre Kohäsion benötigt eine eigene Materialregel. Vollständige Statik oder FEM ist für diesen nächsten Schritt nicht erforderlich, und die Heuristik muss als solche getestet werden.

### 9. „Masse erhalten“ bedeutet derzeit teilweise nur „Masse ausgebucht“

**Dateien:** `physics.rs:180–184,945–958,1449–1456`; `material.rs:29–46`; `apps/weltraum-browser/src/engine-v2/particles.ts:15,19–25,41–58`. Vorgabe: `Phase-2.md:94–99,112`.

**Belegt:** `particle_stock` bewahrt eine globale Zellzahl und Gesamtmasse. Die veröffentlichte Partikelgruppe enthält Schwerpunkt, Geschwindigkeit und Zellzahl, aber weder Materialzusammensetzung noch räumliche Zellverteilung. Die Darstellung entfernt den Effekt nach 36 Simulationsschritten. Die Masse existiert danach in der Bilanz, nicht als kollidierbarer oder später wieder ablagerbarer Weltbestand. Schon die gleich dichten Materialien `stone` und `denseStone` lassen sich aus dem Summenkonto nicht rekonstruieren.

Auch das ist eine ausdrücklich vorgesehene Vereinfachung. Sie wird problematisch, sobald Schutt Wasser verdrängen, Dämme bilden, vom Wind bewegt oder als Sediment erhalten bleiben soll. Die Überlastregel kann inzwischen größere Teile in diesen Pfad schicken; Befund 1 zeigt als Extremfall ein vollständiges Dach. Eine Bilanz mit Fehler null ist daher kein Nachweis räumlicher oder materieller Erhaltung.

**Vorschlag:** Bilanzierte Weltmaterie und kurzlebige Effekte getrennt modellieren. Kleine Bruchstücke übertragen ihre Menge pro Stoff in ein räumliches Ablagerungs-/Sedimentkonto. Der visuelle Staub liest diesen Vorgang, besitzt die Menge aber nicht. Für bewusst vernichtetes Material einen ausdrücklich benannten Sink führen. Materialmengen als Integer-Quanten zählen, damit Rückführung und Flüssigkeiten eine gemeinsame überprüfbare Mengenbasis bekommen. Tests müssen Zusammensetzung und Ort zusätzlich zur Gesamtsumme vergleichen.

### 10. Abnahme und formuliertes Produktversprechen sind nicht deckungsgleich

**Dateien:** `docs/hestia/engine-v2/phase-2/2.2b/BERICHT.md:62–75`; `phase-2/2.3b/BERICHT.md:25,59,94–99`; `phase-2/2.3b/paket-23b-02/raw.json:412160–412279,414805–414816,419417–419428`; `apps/weltraum-browser/tests/engine-v2/run.mjs:261–263,268–295`; `simulation.worker.ts:115–140`. Soll: `Phase-2.md:47–52`.

**Archivmessung:** Bei zwei eingereihten Bildern überschreiten in 2.2b unter künstlicher GPU-Last 845 von 1.016 Änderungen zwei GPU-Abschlüsse. Mit Queue-Tiefe eins nennt 2.3b einen verbliebenen Fall mit drei Abschlüssen und 2–24 % weniger Durchsatz, behauptet direkt danach trotzdem „höchstens zwei“. Im normalen 800er-Haufen von 2.3b, ohne den zusätzlichen GPU-Lastpass, gibt es pro Lauf 2–3 solche Überschreitungen auf RTX und 18–32 auf Arc. Die Standardkonfiguration bleibt Queue-Tiefe zwei.

Ein GPU-Abschluss belegt fertige eingereichte Arbeit. Er belegt nicht den Zeitpunkt der physischen Bildschirmausgabe; das sagt der 2.2b-Bericht selbst und entspricht der WebGPU-Definition [R4]. Die vorhandenen Compositorproben zeigen die Änderung in aufgezeichneten Bildern, garantieren aber keine lückenlose Bildschirmmessung. Deshalb ist die korrekte Aussage: **Die harte Zwei-Bilder-Zusage ist nicht durchgehend nachgewiesen; schon ihr verwendeter GPU-Proxy wird überschritten.**

Zusätzlich ist die „schlechteste Sekunde“ ein Fenster aus 60 Simulationsschritten. Der kleinste gemessene Zeitfaktor beträgt 0,517; bliebe dieser Faktor über ein ganzes 60-Schritt-Fenster konstant, entspräche dieses rund 1,93 s Wandzeit. Die Daten belegen nicht, dass gerade das teuerste 60-Schritt-Fenster diesen konstanten Faktor hatte. Die Freigabegrenze „1 s“ wird ebenfalls als 60 Schritte geprüft. Export von Zuständen und Änderungen sowie Versand liegen nach dem Ende von `report.totalMs`. Diese Metriken sind für Kernanalysen sinnvoll, aber verschieden von realer Reaktionszeit.

Auch die Vorgabe, dass die Drosselung der Darstellung auf 20 Bilder/s die Simulationskosten um höchstens 10 % verändert, ist nicht durchgehend erfüllt. In allen sechs gepaarten Hallenvergleichen weicht bereits das Mittel des teuersten 60-Schritt-Fensters absolut um mehr als 10 % ab, mit Änderungen von −65,04 bis +16,14 %. Beim Turm bleiben alle sechs entsprechenden Vergleiche innerhalb der Vorgabe. Unterschiedliche Bruchverläufe und Geräte-/Lasteinflüsse sind in diesen Archivdaten nicht kausal getrennt. Das ist eine offene Abnahme, kein isolierter Nachweis eines bestimmten Grafikfehlers.

**Vorschlag:** Je Änderung Tick, Ende des Kernschritts, Publish, Eingang im Renderer, Submit und GPU-Abschluss erfassen. Für sichtbare Stichproben dieselbe Revision im Bild identifizieren. Simulationsschritte und reale Millisekunden getrennt begrenzen. Für ein hartes Produktziel zählen alle Änderungen und das Maximum; soll ein Perzentil gelten, muss der Vertrag das ausdrücklich sagen. Den Queue-Kompromiss anhand dieser Definition auswählen.

## 3. Vergleich der Handlungsoptionen

Die Tabelle bewertet den Nutzen für die nachgewiesenen Probleme. Sie behauptet keinen noch ungemessenen Durchsatzgewinn.

| Option | Welche Probleme sie löst | Verbleibende Probleme / Preis | Urteil |
|---|---|---|---|
| Bestehenden Ablauf nur weiter kalibrieren, Limits und Wartefristen anpassen | Kann einzelne bekannte Szenen glätten. | Globale Blockade, prinzipiell unmögliche Brüche, Verlust von Fugen und Uhrabhängigkeit bleiben; die Ergebnisse hängen weiter von Kalibrierung und Gerät ab. | Als Hauptweg ungeeignet. |
| **Bestehenden Rust-Kern gezielt reparieren und um regionale Arbeitszustände ergänzen** | Adressiert die tatsächlichen Ursachen der Befunde 1–7 und ermöglicht gezielte Material-/Stützregeln. | Zusätzliche Zustände und Tests; Grenz- und Persistenzverträge müssen vor Implementierung feststehen. | **Empfohlener nächster Schritt.** |
| Mehr Threads im gleichen Kern | Kann parallelisierbare Vorbereitungs- oder Physikarbeit beschleunigen. | Behebt keine falschen Zustandsübergänge; Reihenfolge und Commit bleiben zu definieren. Browserintegration und Synchronisation kosten Zeit und Speicher. | Danach als isolierter Vergleich, mit identischen Zustandsprüfungen. |
| Physikbibliothek austauschen | Könnte Kontakt-/Solverkosten für die konkrete Last senken. | Zellbesitz, Freigabefehler, Voronoi-Rahmen, Streaming und Materialkonto liegen außerhalb des Solvers und bleiben Aufgabe der Engine. Neue Schnittstelle und neue Verifikation. | Erst nach einem belastbaren, solverneutralen Vergleich der bereinigten Last. |
| Nativen Betrieb vorziehen | Liefert eine zweite Ausführungsumgebung für denselben Kern. | Erfüllt allein die Browserpflicht nicht; die Quellfehler bleiben. | Späterer zusätzlicher Zielbau, keine Lösung der aktuellen Befunde. |

Eine theoretische Parallelrechnung verdeutlicht die Grenze: Wenn 60 % einer Schrittzeit perfekt auf vier Threads teilbar wären, läge der maximale Gewinn ohne Synchronisationskosten bei `1 / (0,4 + 0,6/4) = 1,82`. Das ist eine Rechenannahme, keine Schätzung des tatsächlichen Hestia-Anteils. Der V2-Spike enthält bereits getrennte Narrowphase-/Solver-Profile (`spikes/engine-v2-v2-kern/BERICHT.md:50–62`). Für eine konkrete Erwartung braucht es diese Aufteilung zusammen mit Zusammenhang, Materialisierung und Übernahme erneut am aktuellen 2.3b-Stand und an der geplanten kombinierten Last.

## 4. Konkreter Vorschlag für Hestias Randbedingungen

### 4.1 Datenmodell und Zuständigkeiten

Der Rust-Kern besitzt weiterhin die kanonische Welt. Browserdarstellung und native Darstellung konsumieren Revisionen und Ereignisse. Die folgenden Strukturen beschreiben den nötigen Vertrag, keine hier implementierte API:

| Struktur | Wesentlicher Inhalt | Zweck |
|---|---|---|
| `ChunkKey` | Globale ganzzahlige Koordinate, getrennt von lokaler Physikposition | Lokale `f32`-Physik bleibt von großer Weltkoordinate unabhängig. |
| `ChunkRecord` | Revision, `Unloaded / KnownEmpty / Uniform / Palette / Dense`, Materialseite | Fehlende Daten haben eine andere Bedeutung als Luft; homogene Regionen brauchen keine 4.096 Einzelbytes. |
| `DamageState` | Positive X-/Y-/Z-Fugen, optional 3 Bit je Zelle; fester Materialrahmen | Derselbe Riss überlebt Besitzerwechsel und Folgetreffer. |
| `ComponentSummary` | Zellzahl, Masse/Moment, Grenzen, Ankerstatus, Grenzportale, optional Tragkapazität | Lokale Prüfung, kompakte Weitergabe von Unterstützung und Erkennen großer Ausgabegrößen. |
| `WorldJob` | Stabile ID, Befehl/Tick, gelesene Geometrie-/Komponenten-/Ankerrevisionen, Cursor, Fortschritt, geplante Besitzerwechsel | Arbeit kann fortgesetzt und gespeichert werden; nur geänderte Abhängigkeiten invalidieren sie. |
| `BodyRecord` | Stabile ID, Geometrierevision, Materialrahmen, Zellen/Fugen, Masse/Trägheit, Pose/Geschwindigkeiten | Körper besitzen alle für erneuten Bruch relevanten Daten. |
| `LooseMaterial` | Räumliche Menge je Stoff, Füllstand und Restmenge | Schutt/Staub kann physikalisch vereinfacht und trotzdem dauerhaft erhalten werden. |
| `WorldCheckpoint` | Tick, Konfiguration, Generatorversion, Chunks, Bodies, offene Jobs, Mengen-/Randflusskonten, Physikzustand | Speichern mitten in einer mehrschrittigen Arbeit wird eindeutig. |

**Besitzregel:** Jede materielle Einheit hat genau einen autoritativen Besitzer: Terrain, Starrkörper, loses Material, expliziter Sink oder externer Randfluss. Ein vorbereiteter Bruchjob besitzt nur einen Plan. Bis zur Übernahme bleibt das Material beim bisherigen Besitzer. Dieselbe Zelle darf nicht gleichzeitig im alten Collider und als Kind kollidieren.

Entfernungsstufen sind abgeleitete Darstellungen beziehungsweise begründete grobe Simulationen. Persistente feine Änderungen bleiben als Daten oder Änderungsfolge erhalten. Beim Wegfahren dürfen sie nicht aus einer später vergrößerten groben Ansicht rekonstruiert werden müssen.

### 4.2 Ablauf pro festem Tick

```text
1. Befehle mit Ziel-Tick und stabiler Sequenznummer übernehmen.
2. Betroffene Chunks und Revisionen feststellen; unbekannte Nachbarn kennzeichnen.
3. Nur Jobs mit geänderten Lese-/Schreibabhängigkeiten invalidieren oder neu basieren.
4. Ein festes Arbeitskontingent für ältere, unabhängige Jobs und Freigaben ausführen.
5. Weitere Jobs in stabiler Reihenfolge um definierte Arbeitseinheiten fortsetzen:
   Raster, Fugen, Labels, Komponenten, Masse, Collider-Vorbereitung.
6. Fertige Pläne gegen Geometrierevisionen und Kapazität prüfen.
7. Zulässige Besitzer-/Collider-Änderungen an einer Schrittgrenze übernehmen.
8. Physik mit dt = 1/60 ausführen.
9. Kontaktfolgen als versionierte Aufträge für kommende Ticks erfassen.
10. Revision, Mengenbilanz und Darstellungssnapshot veröffentlichen.
```

Die Einheiten können beispielsweise begrenzte Zellspannen, eine Anzahl Grenzportale oder vorbereitete Körper sein. Es genügt nicht, nur vor einer potentiell beliebig großen Operation auf die Uhr zu sehen. Der größte atomare Commit muss selbst begrenzt sein. Kann ein vorbereiteter Colliderwechsel das nicht erfüllen, braucht dieser Größenfall einen gröberen Ersatz oder ein anderes Übergabeprotokoll.

Die Abhängigkeiten umfassen auch gelesene Stützpfade und Portalsummaries. Zwei weit auseinanderliegende Treffer können dieselbe tragende Komponente verändern. Ein vorbereitetes Ergebnis bleibt nur gültig, wenn seine relevanten Revisionen unverändert sind.

Bei einem inzwischen bewegten Elternkörper wird die Bruchgeometrie im Materialrahmen vorbereitet. Kinderpose und Schwerpunktgeschwindigkeit entstehen erst bei der Übernahme aus dem dann aktuellen Elternzustand: `v_kind = v_eltern + omega × (x_kind_COM − x_eltern_COM)`. Den Elternzustand vom alten Kontakttick ungeprüft wiederzuverwenden würde einen Sprung verursachen. Der heutige direkte Pfad berücksichtigt die aktuelle Pose und Drehbewegung bereits (`physics.rs:1206–1234`); die gestaffelte Variante muss diese Eigenschaft erhalten.

**Wichtiger Zielkonflikt:** Identische Ergebnisse, beliebig große Eingabemengen und garantierte 60 Echtzeitschritte auf beliebig langsamer Hardware lassen sich nicht gleichzeitig zusagen. Meine Empfehlung ist eine versionierte deterministische Simulationsqualität mit klarer Arbeitszulassung. Überlast ändert zunächst die verstrichene Echtzeit; eine fachliche Vereinfachung erfolgt nur nach einer definierten, reproduzierbaren Regel. Ein neuer Zeitregler allein macht den seriellen Rapier-Schritt nicht hart begrenzt.

### 4.3 Einfache Standprüfung und Aufpralltiefe

Als nächsten Schritt empfehle ich, eine grobe Unterstützungsebene über lokalen Komponenten und ihren Verbindungen zu prüfen. Sie betrachtet Material, tragende Kontaktfläche, Gewicht und Hebel. Ein Knoten je verbundener Chunk-Komponente mit ausschließlich äußeren Grenzportalen reicht dafür nicht: Ein dünner Steg kann vollständig innerhalb eines Chunks liegen. Ergänzend braucht es lokale Kandidaten für Bruchquerschnitte oder einen gröberen Stützgraphen unterhalb der Chunkgröße. Derselbe Reststeg muss mitten im Chunk und an der Chunknaht gleich reagieren. Ob diese Heuristik für die gewünschte Einsturzqualität ausreicht, ist eine offene Abnahme. Nicht bekannte Außenstützen bleiben unentschieden; drucktragende lose Ablagerung bekommt keine automatische Zugfestigkeit.

Die Aufprallregel sollte zunächst einen festen Schaden-/Energiebetrag auf einen lokalen Bruchgraphen verteilen und nur so viele Ebenen verfeinern, wie dieser Betrag und die definierte Simulationsqualität zulassen. Der konkrete Energiewert und seine Umsetzung sind zu kalibrieren. Die heutige Kraftschwelle und begrenzte Kontaktzone belegen keine realistische Bruchtiefe im ganzen Körper. Große Reststücke können als Körper bestehen bleiben; Teilungstiefe und aktiver Körperplatzbedarf werden vor der Übernahme geprüft.

### 4.4 Speicherung, Wasser und Wetter bereits im Vertrag berücksichtigen

Ein Checkpoint an einer Schrittgrenze ist sinnvoll, aber die Schrittgrenze beseitigt keine offenen Jobs. Diese müssen mitgespeichert oder nach einem dokumentierten Verfahren bis zu einem echten konsistenten Checkpoint abgearbeitet werden. Der kanonische Zustand enthält Material und Fugen, nicht nur den Renderdelta. Für exakt fortsetzbare Physik muss auch der benötigte Rapier-Zustand erhalten bleiben. Die dokumentierte Upstream-Serialisierung mit `serde-serialize` ist dafür ein Kandidat [R3]. Den lokalen Build einschließlich nachfolgender Kontakte, Schlafzustände und Einfüge-/Entfernungsreihenfolgen mit Speichern, Prozessneustart, Laden und Weiterrechnen gegen einen ununterbrochenen Lauf vergleichen; die Dokumentation allein beweist diese Eigenschaft nicht.

Für 256 Füllstufen kann `0..255` mit `255 = volle Zelle` als eindeutige Mengenbasis dienen. Eine volle 0,125-m-Zelle enthält 1,953125 Liter, ein Quantum dann ungefähr 7,659 mL. Globale und regionale Mengen werden als Integer-Quanten plus gespeicherte Restmengen geführt. Beispielhaft liefern 10 mm/h Regen auf eine Zelloberfläche nur 0,0434 mL/s. Rundung jedes 60-Hz-Ticks auf ein Füllquantum würde diesen Regen auslöschen; der Rest muss erhalten bleiben. Das ist eine Anforderung für die geplante Wasser-/Wettersimulation, kein Fehler einer schon vorhandenen Wasserimplementierung.

Der Plan weist außerdem der GPU-Lichtstruktur die Regenschutzabfrage zu (`ExecPlan.md:154`), während Grafikqualität die Welt nicht ändern darf (`:157`). Die wirksame Dach-/Expositionsabfrage gehört deshalb in den Kern oder in einen unabhängig von Darstellungsqualität definierten und gegengeprüften Simulationsbackend. Licht, sichtbarer Regen und Spritzer dürfen daraus frei vereinfachte Bilder erzeugen.

## 5. Kostenabschätzung: Rechenzeit und Speicher

### 5.1 Vorhandene Kosten und belastbare Folgerungen

| Größe | Zahl | Herkunft / Grenze der Aussage |
|---|---:|---|
| Fester Tick bei 60 Hz | 16,667 ms | Rechnung aus Takt. |
| Hallen-/Turmaufprall und Bruch | 34–53 ms Browser, 31–40 ms nativ | Archiv 2.3b, keine neue Messreihe. |
| Haufen 800, schlechtestes 60-Schritt-Fenster | 22,2–23,1 ms im Mittel | Archiv 2.3b; kein universeller Preis von 800 gleichzeitig aktiven Körpern. |
| Aktueller Sprengplatz nach Aufbau | 23,06 MiB WASM-Linearspeicher | Eigene Funktionsprobe mit 2.138 Chunks; keine gesamte Browserbilanz. |
| Aktueller Sprengplatz nach erstem Snapshot | 25,25 MiB | Gleicher Prozess; Speicher ist reservierter linearer Speicher. |
| Nur Material einer dichten Schicht 1.000 × 1.000 × 4 m | 1,91 GiB | Berechnet, ein Byte je Zelle, keine Kompression. |
| Nur Material bei 1.000 × 1.000 × 16 m | 7,63 GiB | Berechnet; daran scheitert pauschale Vollauflösung schon vor Physik und Rendering. |

**Komplexität:** Der heutige Labelaufbau kostet `O(4096 × besuchte Chunks)`. Die Komponentensuche kann bis in entfernte verbundene Bereiche laufen. Die explizite Ausgabe eines abgelösten Körpers kostet mindestens `Ω(Zellen dieses Körpers)`. Zusätzlich kommt derzeit `O(Fragmentzellen × Änderungszentren)` für die Distanzpriorität hinzu. Ein regionaler Graph reduziert Such- und Kopierarbeit, beseitigt aber die notwendige Arbeit für eine große tatsächlich ausgegebene Geometrie nicht.

### 5.2 Zielbudget als Messraster

Die folgende Aufteilung ist **ein vorgeschlagenes Budget**, keine Prognose, dass der heutige Kern diese Werte nach einer bestimmten Änderung erreicht. Sie gilt für eine noch festzulegende zulässige Arbeitslast.

| Anteil einschließlich Worker-Ausgabe | Ziel je Tick |
|---|---:|
| Befehlseinordnung, Revisionen, Bilanz | 0,25 ms |
| Raster-/Fugenarbeit und lokale Labels | 0,75 ms |
| Unterstützung, Komponenten, Fragmentvorbereitung | 0,75 ms |
| Übernahme vorbereiteter Änderungen | 0,75 ms |
| Kontaktgenerierung und Physik | 4,00 ms |
| Snapshot/Export | 0,50 ms |
| Reserve innerhalb des 8-ms-Ziels | 1,00 ms |
| **Summe** | **8,00 ms** |

Vor jedem Leistungsversprechen ist zu messen, welcher Anteil die Grenze zuerst verletzt. Bei einem großen Bruch kann das die Materialisierung sein, bei dichtem Schutt die Kontaktarbeit. Wenn ein atomarer Wechsel bereits mehrere Millisekunden braucht, trägt die Zeile „0,75 ms“ nur eine offene Anforderung, keine gelöste Architektur.

### 5.3 Größenordnung einer kompakteren Repräsentation

Für die Belegungs-/Zusammenhangsdaten eines dichten, zusammenhängenden Chunks veranschlage ich 4 KiB Material, optional 1,5 KiB für drei Fugenbits je Zelle, 8 KiB temporäre Labels und 3 KiB für sechs Grenzflächen mit je 256 `u16`-Labels, zuzüglich Komponentenmetadaten. Bei gleichem Fugenbestand lautet der Vergleich **118 zu 15 KiB ohne Fugen** beziehungsweise **122 zu 16,5 KiB mit Fugen**. Das entspricht rechnerisch Faktoren von 7,87 beziehungsweise 7,39 für genau diese Daten und diesen Geometriefall, keinem gemessenen Gesamtspeichergewinn. Bei tausenden kleinen Komponenten steigt die Metadatenmenge; ein zusätzlicher Stützgraph aus Abschnitt 4.3 ist hier noch nicht eingerechnet.

Beispiel für 10.000 tatsächlich dichte Chunks: 39,06 MiB Materialien, 14,65 MiB optionale kompakte Fugen und 29,30 MiB unkomprimierte Grenzlabels. Ein begrenzter Cache für 1.024 lokale Labelseiten addiert 8 MiB. Das sind rund **91 MiB vor Verzeichnissen, Jobs, Körperdaten, Rapier, JavaScript und GPU**. Homogene Chunks sollten weit billiger sein; stark fragmentierte Chunks können mehr benötigen. Das Beispiel setzt keinen optimalen Simulationsradius fest.

Ein zusätzliches aktives Wasserfenster von 32 × 32 × 8 m enthält 4.194.304 Zellen. Ein Füllbyte braucht 4 MiB; zwei Stände 8 MiB. Drei optional gespeicherte `i16`-Flussfelder würden weitere 24 MiB kosten. Ein Wetterraster mit 16 m Spalten über 1 km² und vier `f32`-Feldern braucht dagegen etwa 62 KiB. Für Wasser sollte deshalb Aktivität und räumliche Auflösung separat von der Fernsicht budgetiert werden.

GPU-Geometrie, Körpervoxel, Collider-BVHs und Kontaktcaches müssen in der nächsten Messung ausdrücklich getrennt erfasst werden. Die vorhandenen Daten erlauben keinen belastbaren pauschalen RAM- oder VRAM-Gesamtwert für die Zielwelt.

## 6. Empfohlene Reihenfolge und Abnahmekriterien

| Schritt | Konkretes Ergebnis | Abnahme |
|---|---|---|
| 1. Fortschritt und Wiederholbarkeit | Regionale Invalidierung, garantierter Jobfortschritt, definierte Arbeitsmengen und Umgang mit unmöglichen Körperlimits | Kontinuierliche entfernte Schnitte; Körperlimit 1/2; unterschiedliche Testuhren; identischer kanonischer Zustand bei gleicher Tick-Befehlsfolge. |
| 2. Bruch- und Materialidentität | Fester Materialrahmen, übertragene Risse, explizite Besitzer und räumliche Mengen | Vorgeschädigter Ring, wiederholter Treffer, Rückführung, Stoffbilanz und Ort vor/nach Save. |
| 3. Lastspitzen begrenzen | Fortsetzbare Vorbereitung, begrenzte atomare Übernahme, Profile je Arbeitsart | Ein riesiges Einzelteil, viele kleine Kontaktteile und dauernde Eingaben gemeinsam; alle Schritte und die reale Reaktionszeit messen. |
| 4. Weltvertrag für Paket 2.4 | Homogene Chunks, begrenzte Caches, bekannte/unbekannte Nachbarn, persistente feine Änderungen | Brücke/Damm über Ladegrenze, Wegfahren/Wiederkommen, Prozessneustart während offener Arbeit. |
| 5. Modellgrenzen entscheiden | Einfache Tragregel und Erhalt von losem Material | Dünner Reststeg, seitlich anliegender Schutt, Wasserverdrängung und Niederschlagsbilanz bei ausgeschalteter Darstellung. |
| 6. Durchsatz vergleichen | Bereinigter Referenzfall mit identischer Semantik | Erst jetzt mehr Threads beziehungsweise alternative Physik gegen denselben Last-/Zustandsvertrag messen. |

Die bestehenden Referenzfälle bleiben erhalten. Ergänzungen prüfen die bislang nicht abgedeckten Wechselwirkungen. Es ist nicht erforderlich, den gesamten Kern gleichzeitig umzuschreiben.

## 7. Risiken und offene Fragen

1. **Welche Wiederholbarkeit ist verbindlich?** Gleiche Ergebnisse auf derselben WASM-Datei, nach Save/Load, zwischen Scalar/SIMD oder zusätzlich nativ? Diese Ansprüche unterscheiden sich. Schon der erste wird aktuell durch die Uhr verletzt; plattformübergreifende Garantien verlangen zusätzliche Prüfung [R1].
2. **Welche Vereinfachung darf Materie verändern?** Ein Körper darf gröber kollidieren, ohne dass seine Materialmenge verschwindet. Ob Schutt dauerhaft Raum belegt und Wasser verdrängt, muss vor der entsprechenden Persistenz feststehen.
3. **Wie groß darf ein einzelner Körper sein?** Das aktuelle Hallendach zeigt, dass eine kleine direkte Änderung eine große unteilbare Folgearbeit auslösen kann. Ein reines Körperanzahllimit reicht nicht.
4. **Wie werden unbekannte Stützen und Flüsse behandelt?** Warten, auf eine grobe konservative Repräsentation zurückgreifen oder Nachbarregionen anfordern sind unterschiedliche Semantiken. Sie müssen beim Speichern identisch fortgesetzt werden.
5. **Welche Rückführungsfehler sind zulässig?** Rundung kann Form, Schwerpunkt und Tragwirkung ändern. Bisher belegt die Bilanz Mengen, keine Grenze für Form- oder Schwerpunktabweichung. Ruhende große Restkörper bleiben ausdrücklich Körper (`physics.rs:1369–1371`); ihre Zahl und ihr Speicher brauchen eine Langzeitmessung.
6. **Welche Teile des Zielbilds sind bereits integriert?** Der 1-km-Fernsichttest ist ein separater V3-Spike. Der integrierte Lichtatlas besitzt noch 64 × 16 × 64 m Grenzen (`voxelLighting.ts:7,27,45–55`). Eine lokale Terrainänderung nimmt das Renderbundle über alle residenten Terrainmeshes neu auf (`renderer.ts:183–188,202–216`); Körperänderungen packen die Körperbitfelder neu (`voxelLighting.ts:63–79`). Diese Skalierung muss zusammen mit Paket 2.4/Phase 3 gemessen werden.
7. **Was gilt als sichtbares Ergebnis?** Submit, GPU-Abschluss und korrektes Compositorbild beantworten verschiedene Fragen. Zwei Bilder bei 20 Bildern/s entsprechen außerdem einer anderen Echtzeit als bei 60 Bildern/s. Der Auftrag braucht beide Größen.
8. **Ist der Export reproduzierbar übergebbar?** Für den nächsten unabhängigen Bau werden die tatsächlichen angepassten Abhängigkeiten, Toolchain-/Featurefestlegung und Browsermanifeste benötigt. Der vorhandene Bericht über gleiche Buildhashes ist ein historischer Beleg, kein Ersatz für diesen vollständigen Satz.

### Geprüfte Verdachtsfälle, die nicht als aktueller Defekt gewertet wurden

Der bekannte Parry-BVH-Panic beim Leeren interner Voxelchunks wird im Kern durch vollständigen Shape-Neuaufbau umgangen (`physics.rs:1647–1668`) und mit einem gezielten Test dokumentiert (`1909–1920`). Er wurde nicht erneut als unbehandelter Produktionsfehler gelistet. Vier isolierte Proben mit endlichen Kugelimpulsen von 100, 1.000, 10⁶ und 10²⁰ liefen jeweils 75 Schritte ohne WASM-Trap und mit endlichen ausgegebenen Posen. Daraus folgt weder allgemeine numerische Sicherheit noch ein belegter Durchtritt durch intakte Flächen. Bei sehr großen Impulsen greift teilweise der bekannte Filter für Körper unter der Welt.

## 8. Reproduktion der zentralen Gegenbeispiele

Die Beispiele laufen gegen die unveränderten Binärdateien aus der ZIP. Je Beispiel eine eigene `.mjs`-Datei an der Wurzel einer entpackten Arbeitskopie anlegen, zuerst den gemeinsamen Ladeblock und danach genau eines der Beispiele A, B oder C einfügen. Beispielsweise `node repro-a.mjs` ausführen. Die Beispiele nicht gemeinsam in dieselbe Datei kopieren, weil sie jeweils ihre eigenen Variablen deklarieren. Sie ändern keine Rust-Quelle.

### Gemeinsames Laden

```javascript
import { readFile } from "node:fs/promises";
const variant = "simd"; // ebenso mit "scalar" prüfen
const dir = new URL(`./apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
```

### A. Dauernde entfernte Schnitte

```javascript
const w = new World(17845293n);
w.take_changes().free();
w.submit(0, 34, 32, 34);
for (let tick = 1; tick <= 122; tick++) {
  if (tick >= 2 && tick <= 121) {
    const j = tick - 2;
    w.submit(0, 190 + (j % 15) * 8, 28, 190 + Math.floor(j / 15) * 8);
  }
  const r = JSON.parse(w.step());
  const changes = w.take_changes();
  if (tick === 121 || tick === 122) {
    console.log(tick, r.activeBodies, r.releaseQueueLength,
      r.oldestQueuedWaitSteps, r.releaseWaitMaxSteps,
      Array.from(changes.particle_cell_counts()));
  }
  changes.free();
}
w.free();
```

Der genaue Ablöse-/Wartezähler hängt aktuell von der Uhr ab. Die entscheidende Invariante ist: Trotz freier Körperplätze verhindert der Editstrom die Freigabe. In den ausgeführten Läufen gab Schritt 122 den 384-Zellen-Arm als Partikel aus. Falls die Zusammenhangssuche bei einer anderen Uhr dann noch offen ist, weitere freie Schritte bis zu ihrem Abschluss ausführen; die Ausgabe gerade im ersten freien Schritt ist keine allgemeine Garantie.

### B. Grundsätzlich unerreichbarer Körperplatzbedarf

```javascript
const w = new World(17845293n, 2, 200);
w.configure_work(6, 8, 1);
w.take_changes().free();
w.submit_structure_blast();
let bodyDamage = 0;
for (let tick = 1; tick <= 630; tick++) {
  const r = JSON.parse(w.step());
  bodyDamage += r.impactBodyCells;
  w.take_changes().free();
  if ([120, 360, 630].includes(tick)) {
    console.log(tick, r.bodyCells, r.activeBodies, r.impactPending, bodyDamage);
  }
}
w.free();
```

Beobachtete Werte an allen drei Prüfpunkten: `bodyCells=100352`, `activeBodies=0`, `impactPending=1`, `bodyDamage=0`. Zum Vergleich den ansonsten identischen Lauf mit Limit 240 verwenden.

### C. Uhrabhängigkeit

Vor dem Erzeugen jeder neuen Welt den Zeitimport kontrollieren, sonst dieselbe Granate und dieselben 180 Ticks verwenden:

```javascript
let clock = 0;
const increment = 0.0001; // zweiter Lauf 0.01; jede Variante zweimal
Object.defineProperty(globalThis, "performance", {
  configurable: true,
  value: { now: () => (clock += increment) }
});
const w = new World(17845293n, 0, 200);
w.take_changes().free();
w.submit(1, 112, 51, 80);
for (let tick = 1; tick <= 180; tick++) {
  const r = JSON.parse(w.step());
  w.take_changes().free();
  if (tick === 180) console.log(r.bodyCount, r.activeBodies, r.bodyCells, r.terrainCells);
}
w.free();
```

Der Test verändert die externe monotone Uhr, nicht Seed, Eingaben, Physikschrittweite oder Körperlimit. Die vollständigen erwarteten Prüfzahlen stehen bei Befund 2.

## 9. Quellen und Links

### Gelieferte Primärquelle

- **[Original-ZIP öffnen](https://chatgpt.com/library?file_id=libfile_fde3_f-8d818e001e6c81919137c5c260670cbf_85d48a295cd48191910a57a5794afbfb&account_id=personal).** Sämtliche Code-/Berichtsbelege dieses Gutachtens beziehen sich auf die darin genannten relativen Pfade und Zeilen. Der SHA-256 steht in Abschnitt 1.
- [Öffentliches Repository](https://github.com/BenjaminHornung/Weltraum-Spiel), [im Auftrag genannter Branch](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/codex/hestia-cut-publication-followup-2026-11-22). Nur Projektzuordnung; kein Nachweis, dass dort bereits der ZIP-Kern liegt.

### Vollständig gelesene Pläne und Berichte in der ZIP

| Dokument | Rolle in der Prüfung |
|---|---|
| `docs/hestia/engine-v2/ExecPlan.md` | Ziele, Nichtziele, Architektur, Fortschrittsentscheidungen |
| `docs/hestia/engine-v2/Phase-2.md` | Verbindlichere Budgets und Paketfolge |
| `docs/hestia/engine-v2/phase-2/2.1/BERICHT.md` | Erster Durchstich und Physikvergleich |
| `docs/hestia/engine-v2/phase-2/2.2/BERICHT.md` | Staffelung, Überlast und Rückführung |
| `docs/hestia/engine-v2/phase-2/2.2b/BERICHT.md` | Licht, GPU-Last, Bildabschluss und Compositorprobe |
| `docs/hestia/engine-v2/phase-2/2.3/BERICHT.md` | Aufprallschäden und frühere Einsturzszene |
| `docs/hestia/engine-v2/phase-2/2.3b/BERICHT.md` | Zusammengeführter Stand, große Bauwerke, letzte Messreihe |
| `spikes/engine-v2-v1-physik/BERICHT.md` | Frühe Form-/Änderungskosten |
| `spikes/engine-v2-v2-kern/BERICHT.md` | Rust-/WASM-Durchstich, Referenzfälle |
| `spikes/engine-v2-v3-darstellung/BERICHT.md` | Separater Fernsicht-/Darstellungstest |
| `spikes/engine-v2-v3b-licht/BERICHT.md` | Licht auf echter Voxelstruktur |

Weitere unmittelbar verwendete Primärdaten: `engine/hestia-core/src/**`, `Cargo.toml`, `Cargo.lock`, `materials.json`, `wasm-smoke.mjs`, `fixtures/reference-input.json`, `spikes/engine-v2-v2-kern/reference-expected.json`, die angegebenen Worker-/Renderer-/Messläuferstellen und `docs/hestia/engine-v2/phase-2/2.3b/paket-23b-02/raw.json`.

### Externe Primärdokumentation, geprüft am 30.11.2026

- **R1: [Rapier, Determinism](https://rapier.rs/docs/user_guides/templates/determinism/).** Gleiche Initialisierung und gleiche Einfüge-/Entfernungsreihenfolge als Voraussetzung; zusätzliche Bedingungen für plattformübergreifende Gleichheit. Hier keine Behauptung über unüberprüfte Features der nicht mitgelieferten Abspaltung.
- **R2: [Cargo Book, Specifying path dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-path-dependencies).** Bedeutung lokaler Pfadabhängigkeiten und ihrer relativen Position zum Manifest.
- **R3: [Rapier, Serialization](https://rapier.rs/docs/user_guides/templates/serialization/).** Upstream-Option mit `serde-serialize`; die Eignung des lokalen Builds für einen fortsetzungsgleichen Wiederanlauf benötigt einen eigenen Test.
- **R4: [WebGPU-Spezifikation, GPUQueue.onSubmittedWorkDone](https://www.w3.org/TR/webgpu/#dom-gpuqueue-onsubmittedworkdone).** Abschluss eingereichter GPU-Arbeit und seine Abgrenzung von einer Bildschirmpräsentationsmessung.

Die Architekturvorschläge, Zielbudgets und Kostenmodelle sind gutachterliche Empfehlungen. Sie sind jeweils von ausgeführten Gegenproben, historischen Messungen und unmittelbar nachprüfbaren Quellbefunden getrennt.
