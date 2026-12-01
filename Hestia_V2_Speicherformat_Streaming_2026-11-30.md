**Empfehlung in fünf Sätzen**

Für Hestia empfehle ich einen unveränderlich versionierten Grundgenerator und darüber einen persistenten Zustand aus kurzen Änderungsketten und regelmäßig verdichteten Blockabbildern.
Gespeichert werden die tatsächlich entstandenen Materialien, gelösten Bindungen, Körper und offenen Simulationsaufgaben, später auch Wasser und Ablagerungen, damit beim Laden keine Explosion erneut simuliert werden muss.
Jeder 16³-Block erhält eine passende Kodierung aus Einheitwert, Palette, Lauflängen oder Rohdaten und bei ausreichendem Gewinn zusätzlich zstd, während OPFS die autoritativen Binärdaten und IndexedDB nur den Weltkatalog und ersetzbare Suchindizes hält.
Als Ausgangsprofil empfehle ich 16 Meter feine Halbausdehnung, danach die Grenzen 32, 64, 128, 256 und 512 Meter sowie einen äußeren Bereich aus 17³ Blöcken der 8-Meter-Stufe, der auch bei Kamerabewegung mindestens einen Kilometer Reichweite abdeckt.
Dieses Profil benötigt im beschriebenen dichten Rechenmodell einschließlich geometrischer Randreserven rund 214 MiB CPU-Rasterdaten und bei vollständig reservierten GPU-Rastern rund 461 MiB GPU-Rasterdaten, jeweils zusätzlich zu Physik, Meshes, Lichtpuffern und Nachladereserven.

# Hestia Engine V2: Speicherformat und Nachladen einer zerstörbaren Voxelwelt

**Stand: 30. November 2026.** Unabhängiger Architekturvorschlag auf Grundlage des beigefügten Exports bis Paket 2.3b und der unten verlinkten Primärquellen. Das Repository wurde nicht verändert. Die Tabellen wurden mit Python berechnet; neue Laufzeitmessungen auf dem Laptop, im Browser oder am Rust-Kern wurden für diesen Bericht nicht durchgeführt.

## 1. Grundlage und Aussagekraft

**Kennzeichnung:** **Belegt, Code** bezeichnet einen Befund aus dem Export; **belegt, Quelle** eine Aussage aus Dokumentation oder Spezifikation; **Modellrechnung** einen berechneten Wert unter angegebenen Voraussetzungen; **Vorschlag** eine Architekturentscheidung; **offen** eine noch erforderliche Messung oder Produktentscheidung. Alle Budget-, Profil- und Schwellenwerte dieses Dokuments sind Vorschläge, sofern sie nicht ausdrücklich als Quellenbefund markiert sind.

### 1.1 Was der vorliegende Kern tatsächlich speichert

| Befund im Export | Bedeutung für Speichern und Nachladen |
| --- | --- |
| `structure.rs:6–44`: 0,125 m Zellkante, 16³ Zellen je Block, `[i32; 3]`, euklidische Division auch für negative Koordinaten, Index `x + 16*y + 256*z` | Ein Basisblock ist 2 × 2 × 2 m groß; dieses Raster und diese Indexreihenfolge werden Teil des Dateivertrags. |
| `structure.rs:95–99`: 4.096 Materialbytes und optional weitere 4.096 Bytes für freigegebene Bindungen | Eine Belegungsmaske genügt nicht: beschädigte, noch stehende Strukturen benötigen ihren Bindungszustand. |
| `structure.rs:186–198,274–296`: Die untere Zelle besitzt die positive X-, Y- und Z-Bindung, auch über Blockgrenzen; Verschweißen löscht Freigabebits | Eine Änderung kann den Nachbarblock persistent verändern, obwohl dessen Material unverändert bleibt. |
| `material.rs:7–26`: acht Tabelleneinträge, Materialnummer `u8`, Masse aus Materialdichte und Zellvolumen | Materialnummern brauchen eine festgehaltene Zuordnung; eine umsortierte Materialtabelle darf alte Spielstände nicht umdeuten. |
| `physics.rs:150–178`: Renderänderungen enthalten Belegung, neue Körper und entfernte IDs; Körperposen enthalten keine Geschwindigkeiten | `WorldChanges` und `BodyStates` sind kein Speicherformat. Es braucht eine getrennte Erfassung persistenter Änderungen. |
| `physics.rs:209–256,425–504,648–675`: fachliche Arbeit kann über mehrere Schritte verteilt sein | Das Ende eines 60-Hz-Schritts ist noch kein Zustand ohne offene Aufgaben. |
| `physics.rs:1440–1465`: Rückführung entfernt den Körper, verschweißt Terrainzellen und bilanziert Restmaterial | Diese Vorgänge gehören in denselben gespeicherten Zustand. Große schlafende Reste können dauerhaft Körper bleiben. |
| `structure.rs:155–169,328–330,429–437`: vollständig geladenes Testgelände, Anker bei `y == 0`, unbekannte Ränder vor allem in Referenzfällen | Streaming braucht explizite Ladezustände und eine andere Behandlung unbekannter Nachbarschaft. |

**Belegt, Code:** Der Export nennt Commit `1a115d774ccbdcff30b8febc261686c26dca7d76` auf `feature/hestia-engine-v2-phase-2-3b`. Einen regional abfragbaren Kilometer-Weltgenerator oder vollständige Save-/Load-Schnittstellen enthält er noch nicht. Paket 2.4 plant diese Arbeit; der derzeitige Seed steuert unter anderem das Bruchmuster der Testszenen. Die Angaben zum öffentlichen Branch aus dem Auftrag sind daher keine Quelle für den neuen Kern. [Z1–Z5]

**Folgerung:** Der Grundgenerator ist eine noch zu bauende Voraussetzung. „Nur Seed und Änderungen speichern“ ist erst tragfähig, wenn der Generator einen einzelnen Block ohne Erzeugung aller davorliegenden Blöcke reproduzierbar liefern kann.

## 2. Vergleich der Optionen

### 2.1 Änderungsprotokoll gegen Blockabbilder

| Verfahren | Schreibaufwand und Größe | Laden und Migration | Eignung für Hestia |
| --- | --- | --- | --- |
| **Aktionsprotokoll**: Explosion, Treffer, Impuls | Wenige Ereignisbytes; sehr kompakt bei großen Wirkungen | Alle abhängigen Ereignisse erneut ausführen; Ergebnis hängt an Solver, Version, Reihenfolge und Überlastregeln | Für Diagnose zusätzlich nützlich, als einzige Speicherwahrheit ungeeignet |
| **Zustandsprotokoll**: diese Zellen und Bindungen haben danach diese Werte | Aufwand wächst mit tatsächlich geänderten Einträgen; wiederholte Änderungen derselben Zelle sammeln sich | Begrenzte Kette exakt anwenden, ohne Physik zu wiederholen; benötigt klare Basisrevision | Geeignet für kleine Änderungen und kurze Zeiträume |
| **Vollabbild jedes geänderten Blocks** | Auch ein einzelner Treffer kann 4.096 Zellen auslösen; Palette und zstd reduzieren häufig die Datei | Direkter Zugriff, Ladezeit unabhängig von der Anzahl alter Treffer; Materialmigration relativ einfach | Robuste Ausgangslösung, aber unnötige Schreiblast bei sehr kleinen Änderungen |
| **Gesamtabbild der Welt** | Wächst mit erkundeter oder erzeugter Welt; große Schreibspitzen | Einfacher Zustand, teurer Kompletttransfer | Kein regelmäßiger Autosave für eine große, unbegrenzt erweiterbare Welt |
| **Hybrid: Zustandspatches plus Blockabbilder** | Kleine Änderungen kurz protokollieren, häufig bearbeitete Blöcke verdichten | Begrenzte Wiederherstellungsarbeit; zusätzlicher Index und Kompaktion nötig | **Empfehlung**, zunächst mit Vollabbildern als korrektem Fallback |

**Belegt, Code:** Der Bericht 2.3b nennt für Hallenläufe 45 bis 278 Aufprallfragmente und für den Turm ebenfalls unterschiedliche Fragmentzahlen. Damit ist nicht belegt, dass ein Ereignisprotokoll über verschiedene Läufe denselben Weltzustand rekonstruiert. Das ist keine pauschale Aussage über Rapier, sondern eine beobachtete Eigenschaft dieses Systems einschließlich seiner zeitabhängigen Arbeitsverteilung. [Z5]

**Belegt, Quelle:** Voxel Tools trennt Generator und blockweises Speichern; standardmäßig werden dort nur veränderte Blöcke gespeichert, optional auch Generatorausgaben. Das stützt die Trennung zwischen notwendigem Änderungsbestand und ersetzbarem Generierungscache. [Q01]

**Vorschlag:** Beim Speichern die tatsächliche kodierte Größe vergleichen, statt ab einem festen Prozentsatz geänderter Zellen immer dieselbe Darstellung zu wählen. Höchstens acht Patches nach einem Abbild zulassen. Sobald Patchkette und ihre Deskriptoren größer als ein neues Abbild werden, ein Abbild schreiben. Die Acht ist eine anfängliche Begrenzung der Ladearbeit und muss gegen die gemessenen Ladezeiten geprüft werden.

### 2.2 Kompression eines 16³-Blocks

Die folgenden Größen sind **Modellrechnungen für den Materialkanal mit `u8`-Materialnummern**, ohne gemeinsamen Datensatzkopf und Kanaldeskriptoren. Die Materialpalette enthält die verwendeten globalen Materialnummern. Bindungen werden in einem eigenen Kanal kodiert.

| Kodierung | Exakte Grundgröße beziehungsweise Aufwand | Stärken | Grenzen und Entscheidung |
| --- | --- | --- | --- |
| Einheitwert | 1 Materialbyte | Luft, massiver Stein, gleichförmige Innenräume | Beste Wahl, wenn alle Werte gleich sind |
| Rohes `u8`-Array | 4.096 B | Direkter Zugriff, einfache Dekodierung | Verlässlicher Größen-Fallback |
| Palette mit `P` Werten | `P + ceil(4096 * ceil(log2(P)) / 8)` B für `P >= 2` | Kleine Materialvielfalt; Belegung kann trotzdem komplex sein | Bei zwei Werten 514 B, bei acht 1.544 B, bei 16 Werten 2.064 B; bei 256 Werten ist Rohdarstellung kleiner |
| Lauflängen, `u16 Länge + u8 Wert` | `3 * Anzahl_Läufe` B | Schichten, gleichförmige Bereiche entlang der gewählten Scanrichtung | 256 Läufe: 768 B; 4.096 Läufe: 12.288 B, daher Roh-Fallback; zerklüfteter Schutt verschlechtert RLE |
| Drei Bindungs-Bitflächen | `3 * 4096 / 8 = 1.536` B | Exakter Zustand der drei positiven Bindungen; oft viele Nullen | Nullkanal ganz weglassen; für Änderungen auch sparse Einträge prüfen |
| zstd nach Strukturkodierung | Datenabhängig, keine feste Quote | Nutzt Wiederholungen über den gesamten Datensatz | Dekodierpuffer und Codec-Zeit; muss vor CPU-Zugriff und GPU-Upload wieder entpackt werden |
| Kleine Zustandsänderungen | Zum Beispiel `u16 Index + u8 Material + u8 Bindungen = 4 B` je Eintrag | Wenige tatsächliche Änderungen | Gegen eine 514-B-Zweierpalette erreicht ein solcher Patch bereits ungefähr bei 128 Einträgen dieselbe Nutzdatengröße |

**Vorschlag für den Encoder:** Einheitwert zuerst; ansonsten Palette, RLE und Rohdarstellung als Kandidaten. Die drei Bindungs-Bitflächen separat behandeln. zstd zunächst auf niedriger Stufe ausprobieren, etwa Stufe 1 bis 3. Die komprimierte Variante nur speichern, wenn sie einschließlich Rahmen tatsächlich kleiner ist und die Einsparung die Codec-Kosten rechtfertigt. Ein anfänglicher Mindestgewinn von 64 B oder 5 % ist eine zu messende Heuristik. Nicht alle Varianten müssen für jeden häufig beschriebenen Block jedes Mal vollständig komprimiert werden; ein billiger Vorentscheid kann Kandidaten ausschließen.

**Belegt, Quelle:** zstd unterstützt unabhängige Frames, optionale Dictionaries und ein angegebenes Dekompressionsfenster. Der Decoder darf übergroße Fenster ablehnen. Die Projekt-Dokumentation beschreibt Vorteile trainierter Dictionaries besonders für verwandte kleine Datensätze. Daraus folgt keine zugesicherte Quote für zerstörtes Hestia-Gelände. [Q02], [Q03]

**Vorschlag:** Zunächst kein Dictionary. Später nur mit versionierter Dictionary-ID, Inhalts-Hash und mitgelieferten Dictionary-Bytes einführen. Unabhängig dekodierbare Frames je Block beibehalten; mehrere solcher Frames für I/O zusammenfassen. Einen ganzen 64-MiB-Bereich in einen einzigen zstd-Frame zu packen würde das gezielte Laden eines Blocks unnötig teuer machen. Roh- und Strukturkodierungen müssen auch ohne zstd lesbar bleiben. Der Codec wird als fest versionierte WASM-/Rust-Komponente eingebunden, damit Browser und spätere native Fassung denselben Vertrag verwenden.

### 2.3 OPFS, IndexedDB und unabhängiger Export

| Option | Belegte Eigenschaften | Grenzen | Empfohlene Rolle |
| --- | --- | --- | --- |
| **OPFS mit synchronem Access Handle** | Bytezugriff; synchrone Methoden im Dedicated Worker; standardmäßig exklusiver Schreibhandle pro Datei [Q04] | Kein allgemeiner Commit über mehrere Dateien; eigene Datensatzstruktur, Indizes und Recovery; Origin-Quota | Autoritative Binärsegmente und Commit-Journal |
| **IndexedDB** | Schlüssel/Wert-Daten, Indizes, atomare Transaktionen über beteiligte Object Stores derselben Datenbank [Q05] | Transaktionslebensdauer und Kopieraufwand beachten; kein gemeinsamer atomarer Commit mit OPFS | Weltkatalog und ersetzbare Indizes; alternativ vollständiges erstes Speicherbackend mit Blockdatensätzen |
| **Nutzerdatei beziehungsweise Download** | Daten lassen sich außerhalb des OPFS ablegen [Q06] | Auswahl oder Download erforderlich; Import, Versionen und Vollständigkeit selbst definieren | Unabhängige Sicherung und Übergabe an die native Fassung |

**Belegt, Quelle:** Chrome verwendet für IndexedDB seit Version 121 standardmäßig `relaxed` statt `strict`. Für unersetzbare Änderungen kann `durability: "strict"` angefordert werden; Erfolg wird am Abschluss der Transaktion festgestellt, nicht am Erfolg eines einzelnen `put`. Der Standard beschreibt die Durability-Einstellung als Hinweis an die Implementierung. [Q05], [Q07]

**Belegt, Quelle:** OPFS teilt die Speicherverwaltung der Origin und verschwindet beim Löschen der Website-Daten. Der synchrone Handle setzt einen sicheren Kontext voraus, etwa HTTPS oder vertrauenswürdiges localhost. `navigator.storage.persist()` wird aus dem Window angefordert und kann Schutz vor automatischer Verdrängung durch Speicherdruck erbitten; das boolesche Ergebnis ist zu prüfen. `estimate()` liefert Schätzwerte. Die häufig zitierte Chromium-Richtgröße von etwa 60 % der gesamten Laufwerkskapazität ist weder freier Platz noch zugesicherte Kapazität. [Q04], [Q06], [Q08], [Q09]

In einer Inkognitositzung bleiben Website-Daten nur während der Sitzung erhalten; beim Schließen aller Inkognitofenster werden sie verworfen. Ein dort heruntergeladener Export bleibt eine eigenständige Datei. Inkognito deshalb nicht als dauerhaften Weltenspeicher behandeln. [Q19]

Eine zusätzliche aktuelle Grenze: Chromium kann eine künstliche Quote `usage + min(10 GiB, auf volle GiB aufgerundete Gesamtkapazität)` melden, während die tatsächlich durchgesetzte Grenze unverändert bleibt. Die Policy-Dokumentation nennt dieses Verhalten ausdrücklich. Deshalb keine Aufnahmeentscheidung allein aus `estimate().quota - usage` ableiten. [Q10]

**Vorschlag:** Für Paket 2.4 ist ein vollständig transaktionales IndexedDB-Backend mit demselben Blockcodec ein vertretbarer, einfacherer erster Integrationsschritt. Die langfristige Empfehlung bleibt OPFS, falls Durchsatz, gezieltes Lesen großer Bestände und kontrollierte Kompaktion dies rechtfertigen. Ein OPFS-Backend ohne geprüfte Wiederherstellung wäre schlechter als ein korrektes IndexedDB-Backend. Das Format hängt deshalb nicht am Backend.

## 3. Konkreter Formatvorschlag

### 3.1 Drei getrennte Bestände

| Bestand | Inhalt | Darf bei Platzmangel verworfen werden? |
| --- | --- | --- |
| **Grundwelt** | Seed, Generatorversion, Parameter, Material- und Vorlagenzuordnung | Nur erzeugte Cache-Dateien; die zum Rekonstruieren benötigten Versionen müssen verfügbar bleiben |
| **Autoritative Änderungen** | Materialien, Bindungen, vollständige Leerüberschreibungen, Körper, Aufgaben, später Flüssigkeiten und Ablagerungen | Nein; erst nach erfolgreicher Verdichtung dürfen ersetzte Datensätze verschwinden |
| **Abgeleitete Daten** | LOD-Zusammenfassungen, Meshes, Licht-Historie, Collider, Generierungscache | Ja, mit passendem Versions-/Revisionsnachweis neu erzeugen |

`unbekannt`, `bekannt leer` und `unveränderter Generatorzustand` sind unterschiedliche Zustände. Ein fehlender RAM-Block bedeutet nicht Luft. Ein im gespeicherten Index fehlender Override bedeutet erst nach erfolgreicher Indexabfrage, dass der Generatorzustand gilt. Ein zerstörter ursprünglich massiver Block braucht `EMPTY_OVERRIDE`; ihn einfach aus der Datei zu löschen würde das Material beim nächsten Laden wiederherstellen.

### 3.2 Weltmanifest, Regionen und Identitäten

**Vorschlag:** Eine Welt erhält eine UUID, einen unveränderlichen Weltheader und ein neues unveränderliches Checkpoint-Manifest je Speichergeneration. Die menschlich lesbare Exportdarstellung kann JSON sein; 64-Bit-Ganzzahlen werden dort als Hex- oder Dezimalstrings geschrieben. Die Binärdarstellung wird feldweise und explizit little-endian kodiert, niemals durch Kopieren des Speicherlayouts eines Rust-Structs.

```text
WorldHeader {
    format_version, world_uuid,
    seed_u64,
    generator_id, generator_version, generator_content_hash,
    generator_parameters_blob, generator_parameters_hash,
    cell_size_numerator = 1, cell_size_denominator = 8,
    block_log2 = 4,
    material_registry_version, material_registry_hash,
    template_registry_hash, fracture_rule_version,
    simulation_schema_version, physics_build_id,
    world_space_definitions
}

CheckpointManifest {
    world_header_reference, world_header_hash,
    committed_epoch, committed_tick,
    block_index_root, body_table_root, pending_jobs_root,
    simulation_globals_root, next_body_id,
    previous_commit
}

BlockKey  = (world_space_id: u64, block_x: i64, block_y: i64, block_z: i64)
RegionKey = (world_space_id, floor_euclid(block_x / 16),
             floor_euclid(block_y / 16), floor_euclid(block_z / 16))
LocalBlockIndex = bx + 16*by + 256*bz
```

Eine logische Region umfasst 16³ Basisblöcke, also 32 m je Achse. Sie ist eine Indexeinheit, keine verpflichtende Ladeeinheit. Man lädt einen Block oder einen zusammenhängenden Lesebatch. Ein vollständiges Regionsarray würde schon 32 MiB für Material und byteweise Bindungen enthalten; das muss für einen einzelnen Treffer nicht dekomprimiert werden.

`i64` im Dateiformat schafft einen langfristigen Adressvertrag. Der heutige Kern akzeptiert weiterhin nur seinen geprüften `i32`-Bereich. Beim Einlesen deshalb Bereichsprüfung und später einen expliziten lokalen Ursprung vorsehen; größere Dateikoordinaten allein lösen weder Float-Präzision noch Rapier-Koordinaten. Verschiedene Planeten oder lokale Raumgebiete bekommen getrennte `world_space_id` statt eines einzigen gigantischen Float-Rasters.

Die Parameterbytes liegen kanonisch im Header oder in einem mitgelieferten unveränderlichen Blob. Gleiches gilt für benötigte Materialzuordnungen und Vorlagen. Ein Hash ohne verfügbare Daten ermöglicht nur eine Prüfung, keine Rekonstruktion. Der Weltheader wird mit dem initialen Commit veröffentlicht; ein Feld wie „aktueller Commit“ in einer zusätzlich überschriebenen Katalogdatei bleibt nur ein wiederherstellbarer Hinweis.

**Generatorvertrag:** Gleiche Version, Parameter, Koordinaten und Seed müssen gleiche Bytes erzeugen, auch unabhängig von Ladefolge und Worker-Anzahl. Koordinatengebundene Zufallswerte und stabile Material-IDs verwenden; Referenzblöcke an positiven und negativen Koordinaten mit Hashes prüfen. Einen alten Seed beim Öffnen still mit einem neuen Generator auszuwerten ist keine Migration. Falls der passende Generator fehlt, muss das Laden kontrolliert scheitern oder ein vorher erzeugter, vollständiger Export der betroffenen Regionen verwendet werden.

### 3.3 Datensatz und Kanäle

Der folgende Kopf ist ein **96-Byte-Entwurf**, kein bestehendes Hestia-Format. Die Bytebreiten sind bewusst festgelegt; zusätzliche Eigenschaften benötigen eine neue Version oder längere Kopfvariante.

| Offset | Feld | Byte |
| ---: | --- | ---: |
| 0 | Magic `HBLK` | 4 |
| 4 | Formatversion `u16`, Kopflänge `u16` | 4 |
| 8 | Datensatzart `u8`, Codec `u8`, Flags `u16` | 4 |
| 12 | Kanalmaske `u32` | 4 |
| 16 | `world_space_id` | 8 |
| 24 | Blockkoordinate, drei `i64` | 24 |
| 48 | Blockrevision | 8 |
| 56 | erwartete Basisrevision | 8 |
| 64 | Simulationsschritt | 8 |
| 72 | gespeicherte und dekodierte Länge, je `u32` | 8 |
| 80 | Nutzdaten-CRC32C, Kopf-CRC32C | 8 |
| 88 | Dictionary-ID `u32`, reserviert `u32` | 8 |

Bei Berechnung der Kopfprüfsumme wird deren eigenes Feld als null behandelt. Der Commit enthält zusätzlich Inhalts-Hashes seiner Referenzen. Prüfsummen erkennen beschädigte Bytes; sie ersetzen keine Prüfung auf gültige Längen, Materialnummern und Revisionen.

| Kanal beziehungsweise Record | Semantik |
| --- | --- |
| `MATERIAL` | Gegenwärtig `u8`, Luft 0; Kodierung trägt die ID-Breite, damit später `u16` möglich ist |
| `RELEASED_POSITIVE_FACES` | Drei Bits pro Zelle für +X/+Y/+Z; Bit 1 bedeutet gelöste Bindung |
| `SNAPSHOT` | Vollständiger Blockzustand dieser Revision; ein fehlender optionaler Kanal bedeutet seinen definierten Default |
| `PATCH` | Endwerte geänderter Einträge relativ zur angegebenen Basis; ein nicht genannter Kanal bleibt unverändert |
| `EMPTY_OVERRIDE` | Explizit leerer Zustand gegenüber der Grundwelt |
| `RESET_TO_BASE` | Explizit auf genau diese Grundgeneratorversion zurückgesetzt; der veränderte Zellpayload kann entfallen, ein Reset-Datensatz mit neuer Revision bleibt erhalten |
| Zukünftige optionale Kanäle | Wasserfüllstand, Sedimentfüllstand, stoffliche Zustände; jeweils mit eigener Semantik und Version |

Für den aktuellen Zustand kann der Eintragsteil eines Patches aus vier Bytes je geänderter Zelle bestehen: Index, Material, Bindungsmaske. Dazu kommt ein Basisdeskriptor: entweder Generator-Fingerprint plus Hash des erwarteten Grundblocks oder ein Datensatzverweis aus Segment, Offset, Länge und Inhalts-Hash. Jeder Patch verweist damit eindeutig auf seinen Vorgänger; maximal acht solcher Verweise führen bis zum Abbild beziehungsweise zur Generatorbasis. Die Basisrevision im Kopf ist eine zusätzliche Prüfung, kein Datenträger-Locator.

Ein ausschließlich an einer Fuge geänderter Nachbarblock erhält ebenfalls eine neue Revision. Beim Zurücksetzen auf die Grundwelt wird die Revision nicht auf null zurückgesetzt: Der Reset-Datensatz und ein frisches Ladeticket verhindern, dass ein alter Auftrag nach der Folge Grundwelt, Änderung, Grundwelt wieder als aktuell gilt. Erweiterte Kanäle bekommen eigene Eintragsformate. Einen Wasserfüllstand oder eine spätere Materialmischung nicht in heute unbenutzte Bindungsbits hineininterpretieren.

**Vorschlag für 256 Füllstufen:** Wenn ein Kanal später `u8` nutzt, den Vertrag `0 = leer`, `255 = voll` ausdrücklich festhalten. Das sind 256 Zustände, aber 255 gleich große Intervalle zwischen leer und voll. Mengenerhaltung muss mit einer passenden ganzzahligen Mengeneinheit und gespeicherten Resten definiert werden. Ein gerundeter LOD-Deckungsgrad ist dafür niemals die Quelle der Simulation. Die genaue Wasser-/Sedimentsemantik bleibt ein eigener Vertrag.

**Dekodierregeln:** Laufzahl beziehungsweise Laufsumme prüfen, Palette und Material-Registry validieren, doppelte Patchindizes verbieten oder kanonisch zusammenführen, Patchbasis und erwartete Revision prüfen. Für erste Blockdatensätze etwa 64 KiB dekodierte Maximallänge und 1 MiB zstd-Fenster als Formatgrenze vorsehen. Größere Körper werden in mehrere Blöcke aufgeteilt. Grenzen werden vor der großen Allokation geprüft. Ein unbekannter verpflichtender Kanal führt zum Fehler, ein ausdrücklich optionaler Darstellungs-Cache darf verworfen werden.

### 3.4 Körper und noch nicht abgeschlossene Arbeit

Ein gespeicherter Körper benötigt mindestens stabile ID, lokale Voxel inklusive Material und gegebenenfalls fortwirkender Bruchzustände, lokalen Bezugspunkt, globale Verankerung, Position, Rotation, lineare und angulare Geschwindigkeit, Schlafzustand und die für Rückführung oder Aufprallauswertung relevanten Alters- und Zustandsdaten. Der ID-Zähler wird mitgespeichert. Auch dauerhaft schlafende Körper gehören hinein. Masse, Schwerpunkt, Trägheit und Collider werden aus den versionierten Material-/Voxelwerten rekonstruiert und gegen Kontrollsummen geprüft. [Z3–Z5]

Der Checkpoint umfasst zudem bereits angenommene Commands, ausstehende Schäden, Freigaben und Impulse, ihre Reihenfolge, IDs und Fristen. Teilweise berechnete Suchdaten müssen nicht zwingend dauerhaft abgelegt werden, wenn ein kanonischer Auftrag aus dokumentierten Eingaben sicher neu begonnen werden kann. Bereits übertragene Masse oder bereits ausgelöste Impulse dürfen dabei nicht erneut angewendet werden. Genau diese Unterscheidung muss die Jobstruktur ausdrücken.

`simulation_globals_root` umfasst Simulationszeit, relevante Zufallsgeneratorzustände, Laufzeitregeln und die Massenbilanz: Ausgangsbestand, direkt entfernte, an Partikel abgegebene und gegebenenfalls noch nicht materialisierte Mengen, jeweils mit Zellzahl und Masse sowie Erzeugerfortschritt. Der Kern führt diese Bilanz ausdrücklich. Entladene, weiterhin gespeicherte Zellen zählen nicht als verlorene Masse; die sichtbaren Einzelpartikel können unabhängig davon verfallen. [Z3]

Ein Körper besitzt genau einen autoritativen Datensatz je stabiler ID und zusätzlich einen räumlichen Index seiner Welt-Ausdehnung. Alle berührten Regionen können ihn finden, auch wenn sein Ursprung außerhalb liegt. Beim Laden nach ID deduplizieren. Ortswechsel, Aufteilung und Rückführung aktualisieren Körperbestand und räumlichen Index im selben Commit.

**Offen:** Ein portabler Zustand mit neu aufgebauten Collidern verspricht keine bitidentische Fortsetzung der nächsten Physikschritte. Kontakt-Caches und numerische Details können fehlen. Falls solche Replays später nötig werden, braucht es zusätzlich einen getrennten, an eine exakte Physikversion gebundenen Warmstart-Snapshot. Der portable Weltstand bleibt die stabile Grundlage.

### 3.5 Dateien und Index

**Vorschlag:** OPFS enthält pro Welt den unveränderlichen Weltheader, versionierte Checkpoint-Manifeste, ein Commit-Journal und append-only Segmente von anfangs höchstens 64 MiB. Ein Segment enthält viele unabhängig adressierbare Block-, Körper- und Jobdatensätze. Logische Regionen vermeiden Millionen einzelne Kleinstdateien; sie sind nicht zwingend je eine physische Datei.

Ein Blockindex ordnet den neuesten bestätigten Datensatz zu; dessen Basisverweise machen die benötigte Kette auffindbar. Regionale Indexseiten sind unveränderliche Versionen; ein kleiner Wurzelindex verweist auf die gültigen Seiten. Ein vorgeschlagener voller Indexeintrag aus `segment_id:u32`, `offset:u32`, `length:u32`, `flags:u32`, `revision:u64` benötigt 24 B. Ein voller 4.096-Einträge-Regionsindex braucht 96 KiB. Die Basisdeskriptoren kommen im jeweiligen Patch hinzu. Dünn veränderte Regionen erhalten einen sortierten sparsamen Index; alle Regionen der Sichtweite als volle Indizes vorzuhalten wäre Verschwendung.

IndexedDB speichert Weltname, Vorschau, zuletzt geöffneten Commit und wiederaufbaubare Suchindizes. Diese Angaben sind Hinweise auf OPFS, keine zweite Wahrheit. Falls der Katalog fehlt, lassen sich Welten aus den OPFS-Manifesten wiederfinden. Damit hängt ein erfolgreicher Save nicht an einer vermeintlichen gemeinsamen OPFS-/IndexedDB-Transaktion.

## 4. Speichern, Laden und fortlaufendes Nachladen

### 4.1 Speichern an einem konsistenten Simulationsschritt

**Vorschlag:** Nur der Simulationskern verändert die Welt. Ein separater I/O-Worker übernimmt Lesen, Kompression und Schreiben. Das Ausfrieren einer Revision erfolgt am Ende eines vollständigen Schritts; offene fachliche Aufgaben sind Teil dieser Revision. Die Simulation wartet nicht auf Dateizugriffe.

```text
am Ende von Schritt T:
    epoch = neue monotone Speichergeneration
    freeze_root(epoch, T, Blockversionen, Körper, Jobs, globale Zustände)
    nachfolgende Änderungen erzeugen neue Blockversionen
    gefrorene Daten in begrenzten Batches für I/O bereitstellen

im I/O-Worker:
    kodierte Daten und neue Indexseiten appendieren
    kurze Writes vervollständigen; bei 0 Fortschritt oder Fehler abbrechen
    unveränderliches Checkpoint-Manifest mit allen Wurzeln schreiben
    betroffene Daten-, Index- und Manifestdateien flushen
    Commit(epoch, T, Manifestreferenz, Manifest-Hash, Vorgänger) appendieren
    Commit-Journal flushen
    lastDurableTick = T bestätigen
    Katalog aktualisieren, alte Versionen später freigeben
```

**Belegt, Quelle:** `flush()` und `close()` erfüllen unterschiedliche Aufgaben: `close()` gibt insbesondere die Sperre frei; die aktuelle Spezifikation verlangt für unmittelbares Übertragen der Änderungen ausdrücklich vorheriges `flush()`. Der Zugriff kann weniger Bytes schreiben als angefordert. Diese Rückgaben müssen geprüft werden. [Q04]

Die strikte Recovery-Regel lautet: höchster vollständig gültiger Commit, dessen Manifest, referenzierte Daten und Indexseiten gültig sind. Der Manifest-Hash liegt im Commit und wird über die eindeutig kodierten Manifestbytes berechnet, ohne selbstreferenzielles Hashfeld im Manifest. Journal-Einträge haben Magic, begrenzte Länge, Generation, Vorgängerverweis und Prüfsumme, sodass ein unvollständiges Ende erkannt wird. Unvollständige Anhänge werden nicht sichtbar. Die mindestens letzte gültige Vorgängergeneration bleibt erhalten, bis die neue veröffentlicht und geprüft ist. Dieses Vorgehen ist ein **Entwurf, noch keine getestete Crash-Garantie**. Es folgt dem etablierten Prinzip, Daten vor dem Commit-Nachweis zu sichern; SQLite dokumentiert die Bedeutung der Schreibreihenfolge und systematischer Fehlerproben. [Q11]

Save-Epochen werden in ihrer Reihenfolge veröffentlicht; überholte Aufgaben dürfen keinen jüngeren Commit zurücksetzen. Eine Bestätigung gilt nur für die konkret eingefrorenen Blockrevisionen. Hat sich ein Block inzwischen erneut geändert, bleibt seine neuere Version schmutzig und gegebenenfalls gegen Entladen gesperrt. Ein vollständig gespeicherter Commit kann nach Recovery bereits sichtbar sein, obwohl seine Bestätigung vor dem Abbruch nicht mehr beim Simulationsworker ankam.

Ein Writer pro Welt wird über eine originweite Web-Lock-Ressource koordiniert. Der exklusive OPFS-Dateihandle allein koordiniert nicht automatisch alle Segmente und das Journal. [Q12]

**Kopie bei Änderung:** Der gefrorene Blockbestand darf während des asynchronen Schreibens nicht mit verändert werden. Im aktuellen WASM-Worker lässt sich das zunächst mit versionierten Blöcken und begrenzten Kopierbatches erreichen. Rust-Zeiger oder `Arc`-Referenzen lassen sich ohne gemeinsamen Speicher nicht einfach an einen anderen Worker übergeben. Exportbatches müssen daher kontrolliert kopiert oder in übertragbare `ArrayBuffer` geschrieben werden. Ein zusätzlicher Worker erfordert für sich noch keine gemeinsame WASM-Memory.

Als Startwert alle zwei Sekunden einen Autosave anstoßen und explizites Speichern sofort anfordern. Gefährdet ist die Arbeit zwischen `lastDurableTick` und dem aktuellen Tick: unmittelbar nach einer Bestätigung fast nichts, bei langem Schreibstau oder Fehlern ohne feste zeitliche Obergrenze. Ein Dirty-Block bleibt bis zur Bestätigung seiner Revision im Speicher oder in einem eindeutig wiederherstellbaren Zwischenbestand. Bei zu viel Rückstau Arbeit begrenzen oder die Simulation sichtbar anhalten, statt ungesicherte Änderungen zu verwerfen. Speichern erst beim Schließen des Tabs ist kein ausreichender Vertrag.

### 4.2 Wiederherstellung und Kompaktion

Beim Öffnen Weltheader und kompatible Generator-/Materialversionen prüfen, den letzten gültigen Commit samt Checkpoint-Manifest bestimmen und nur die Startregionen materialisieren. Einen vorhandenen Override zuerst nachschlagen. `SNAPSHOT` und `EMPTY_OVERRIDE` brauchen keine Basisterrain-Generierung; eine auf dem Generator beruhende Patchkette, `RESET_TO_BASE` und bestätigt fehlende Overrides brauchen sie. Anschließend höchstens acht Patches anwenden. LOD-Daten und Collider entstehen aus der passenden Revision.

Vor neuen Schreibvorgängen ein unvollständiges Journalende unter Writer-Lock bis zur letzten vollständig parsebaren Grenze kürzen und flushen oder in einer klar referenzierten neuen Journalgeneration fortsetzen. Neue Commits dürfen nicht hinter einem unauffindbaren kaputten Rest verschwinden. Lässt sich für eine bereits bestehende Welt kein vollständiger Commit verifizieren, folgt ein ausdrücklicher Recoveryfehler, kein stiller Neustart aus dem Seed.

**Startzeit bei großen Welten:** Der schnelle Start geht von einem zuvor bestätigten Checkpoint mit unveränderlichen Segmentwurzeln aus. Er validiert Commit, Manifest, Indexwurzeln, seitdem neu referenzierte Datensätze sowie Indexpfade und Nutzdaten der Startregionen. Ältere Datensätze werden beim ersten Zugriff geprüft. Erst ein vollständiger Scan bestätigt die Integrität aller vom Commit erreichbaren Daten; dessen Aufwand ist `O(erreichbare Bytes)`. Ohne brauchbaren bestätigten Prüfpunkt ist dieser strikte Scan nötig. Eine versiegelte Datei ist nicht automatisch vor späteren Defekten geschützt.

Wird beim späteren Laden ein Altblock als beschädigt erkannt, bleibt die betroffene Region gesperrt. Recovery wechselt gegebenenfalls die gesamte Weltgeneration auf einen nachweislich lesbaren Vorgänger. Keinen einzelnen alten Block in den jüngeren Körper-/Terrainzustand mischen und keinen fehlerhaften Override durch den Seed ersetzen: Beides kann bereits übertragene Masse erneut erzeugen.

Bei Kompaktion aktuelle Zustände in neue Segmente schreiben, einen neuen Index publizieren und erst anschließend Segmente löschen, die von keinem aktuellen Commit, behaltenen Vorgänger oder laufenden Leser mehr referenziert werden. Die Kompaktion muss pro Segment begrenzt bleiben. Eine komplette zweite Weltkopie für jede Verdichtung wäre bei knapper Quota problematisch.

**Vorschlag für Platzreserve:** mindestens Platz für zwei neue Segmentgrößen plus laufende Schreibbatches einplanen, anfänglich also eher 128 bis 256 MiB bei 64-MiB-Segmenten. Erst ersetzbare LOD-/Generatorcaches entfernen. Reicht das nicht, Export anbieten und den Save als fehlgeschlagen melden. Die Reserve ist ein Betriebsparameter, keine Zusage des Browsers.

**Exportvertrag:** Ein `.hestia-save`-Container umfasst genau eine bestätigte Generation, den Weltheader, das Manifest und alle für deren Wiederherstellung nötigen Index-, Material-, Vorlagen-, Block-, Körper- und Jobdaten. Das Verzeichnis verwendet 64-Bit-Dateioffsets, explizite Längen und Inhalts-Hashes. Der kompatible Generator beziehungsweise ein verfügbarer, exakt identifizierter Generatorstand bleibt Voraussetzung; für einen davon unabhängigen Export müssen alle enthaltenen Regionen vollständig materialisiert werden. GPU-Caches müssen nicht mit. Import zunächst in einen neuen Weltordner, prüfen und erst danach im Katalog veröffentlichen. Der native Kern verwendet dieselben Records mit einem anderen Datei-I/O-Adapter.

### 4.3 Ladeprioritäten und Zustandsautomat

| Zustand | Voraussetzung für den nächsten Schritt |
| --- | --- |
| Nicht resident / angefordert | Passenden Read- oder Generatorauftrag mit Revision und Ticket einreihen |
| Gelesen beziehungsweise erzeugt | Dekodierung und Prüfung erfolgreich |
| Zur Aufnahme bereit | Revision, Ticket und benötigte Nachbarschaft stimmen |
| Für Simulation bereit | Voxel und Collider installiert, fachliche Aufgaben und Grenzen geklärt |
| Für Darstellung bereit | Passende Meshes, Raster und Darstellungsrevision verfügbar |
| Geändert / für Save eingefroren | Erst Bestätigung der konkreten Revision erlaubt deren Entladen |

Simulations- und Darstellungsbereitschaft sind getrennt: Ein langsamer GPU-Upload erhält keine Autorität über den Simulationszustand.

**Reihenfolge:** benötigte Feindaten für laufende Physik und Zusammenhangsprüfung zuerst, dann unmittelbar sichtbare geänderte Blöcke, dann Gelände in Bewegungsrichtung, dann grobe Ferne, zuletzt vorauseilende Generierung und Kompaktion. Große Kamerasprünge laden grob nach fein. Aufträge tragen `world_space`, Blockschlüssel, benötigte Revision und Ladegeneration. Ein verspätetes Resultat darf keinen neueren Block ersetzen; identische Requests werden zusammengelegt.

Nachladen erfolgt räumlich gebündelt, beispielsweise 64 bis 256 KiB pro Lesebatch, ohne die Einzelblock-Dekodierbarkeit aufzugeben. Die Größe ist zu messen. Nur die neu betretenen Streifen eines Rings nachladen, nicht den gesamten Ring verschieben und neu befüllen. Das Grundprinzip verschachtelter, inkrementell verschobener Fenster ist für Geometry Clipmaps dokumentiert; dessen 2D-Höhenfeldzahlen sind allerdings keine Leistungswerte für diese 3D-Welt. [Q13]

**Ladevorlauf:** `Vorlauf >= Geschwindigkeit * p95_Ladezeit + Sicherheitsabstand`. Bei 20 m/s und angenommenen 150 ms bis zur fertigen Aufnahme sind allein 3 m Bewegungsvorlauf nötig. Für den 16-m-Kern bietet ein zusätzlicher 2-m-Blockring bis nominal 18 m einen Nachbarschaftspuffer; das ersetzt keinen geschwindigkeitsabhängigen Vorlauf. Später entladen als nachladen, etwa bis 20 m behalten, um Pendeln an Grenzen zu verhindern.

**Physikgrenze:** Eine unbekannte Nachbarregion darf weder als Luft noch pauschal als dauerhafte Stütze gelten. Grenzüberschreitende Körper und laufende Zusammenhangsprüfungen pinnen benötigte Blöcke. Überschreitet die Prüfung das Budget, wartet die Freigabe oder verwendet einen nachweislich gültigen, versionierten Grenznachweis. Aktive Körper werden beim Verlassen des Kamerarings nicht einfach gelöscht. Für außerhalb liegende Körper braucht es eine explizite Politik aus Weiterrechnen, begrenzten Simulationsinseln oder eingefrorenem persistentem Zustand.

### 4.4 Änderungen in gröberen Stufen und im Licht

Die Weltwahrheit bleibt in der feinsten Auflösung. Ein grober Block repräsentiert ein größeres Gebiet, aber niemals die einzige gespeicherte Fassung zerstörter Feinheiten. Alle betroffenen Eltern werden bis L6 als veraltet markiert. Der aktuelle Commit hält die maßgebliche Feinrevision beziehungsweise einen regionalen Änderungszähler fest; eine LOD-Cache-Seite trägt den passenden Abhängigkeitsnachweis.

Für einen einzelnen geänderten, ausgerichteten L0-Block lassen sich die unmittelbaren Zusammenfassungen aus 512, 64, 8 und dann höchstens einzelnen betroffenen Elternzellen bilden. Geschwisterbeiträge müssen bereits vorhanden sein oder nachgeladen werden. Grobe Blöcke nicht für jede Änderung vollständig bis ins feinste Raster expandieren: Ein Block der 8-m-Stufe umfasst räumlich 128 × 128 × 128 m und würde bei 0,125 m bereits 1.073.741.824 feine Zellen enthalten.

Unverändertes Fernterrain braucht deshalb einen direkt grob abfragbaren Generator oder vorberechnete grobe Zusammenfassungen. Nur den Mittelpunkt einer 8-m-Zelle abzufragen ist für Höhlen, Brücken und dünne Gebäude unzuverlässig. Konservative Belegung, Materialvertreter und Deckungsgrad sind ein brauchbarer Anfang; die Auswahl muss dünne Strukturen ausdrücklich behandeln.

**Vorschlag für GPU-Zellen:** ein `u32` mit Material-ID in 16 Bits, Deckungsgrad in 8 Bits und acht Belegungsbits für die nächste feinere Unterteilung. Auf L0 gibt es keine feinere Stufe; dort ist die Kindmaske null und unbenutzt. Ab L1 entsteht sie beim Zusammenfassen der Kinder beziehungsweise bei der groben Generierung. Die Kindmaske ist ein Beschleunigungs-/Darstellungshinweis und keine vollständige Beschreibung der Oberfläche. Ein zusätzliches hierarchisches Belegungsfeld kann lange Strahlen beschleunigen. Die Kanäle für Licht dürfen gröber sein als die physische Welt.

Nach einer Zerstörung zuerst sichtbare Geometrie und Schattenbelegung der betroffenen Region aktualisieren. Zeitliche Licht-Historie dort invalidieren; Fern-LOD und ihre Übergangsflächen priorisiert nachziehen. Geometrie, Belegung und Licht müssen eine kompatible Revision tragen, damit kein bereits entferntes Dach noch lange einen Schatten wirft. Vorübergehend darf ein markierter, noch gültiger gröberer Stand dienen; unbegrenzt alte Daten bleiben kein zulässiger Dauerzustand. Übergangsränder benötigen Nachbarschaft und ein eigenes Budget.

## 5. Python-Rechnung: drei Ringaufteilungen für einen Kilometer Sichtweite

### 5.1 Definitionen und Grenzen der Rechnung

**Modellrechnung:** 1 km bedeutet Abstand von der Kamera, also ungefähr 2 km Durchmesser. Gerechnet wird in allen drei Raumrichtungen, nicht nur über einer Geländeoberfläche. Die Ringe sind Würfelschalen nach `max(abs(x), abs(y), abs(z))`; ihre Ecken reichen weiter als ihre Seiten. Für die Zählung sind die Würfel halboffen, je Achse `[-R, R)`, sodass Randzellen nicht doppelt zählen. Das ist konservativ gegenüber einem Kugelbereich mit gleichem Radius und passt zu Blockdaten.

Die zunächst ideal ausgerichteten Halbausdehnungen lauten:

| Profil | L0: 0,125 m | L1: 0,25 m | L2: 0,5 m | L3: 1 m | L4: 2 m | L5: 4 m | L6: 8 m |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Klein | 8 m | 32 m | 64 m | 128 m | 256 m | 512 m | 1.024 m |
| **Startprofil** | **16 m** | **32 m** | **64 m** | **128 m** | **256 m** | **512 m** | **1.024 m** |
| Qualität | 24 m | 32 m | 64 m | 128 m | 256 m | 512 m | 1.024 m |

Das sind nominale Halbausdehnungen um den jeweiligen Rastermittelpunkt. Sie sind nicht überall kugelförmige Entfernungsgrenzen und beim Rasten der Fenster nicht immer exakt der Abstand zur Kamera. Die notwendige Fern- und Randkorrektur wird unten separat berechnet und in die Empfehlung aufgenommen.

Für jede Schale mit Zellkante `s`, äußerer Halbausdehnung `R` und innerer `r` gilt:

```text
Zellen = (2R/s)^3 - (2r/s)^3
Blöcke = Zellen / 4096
CPU-Nutzdaten = Zellen * 2 B
GPU-Nutzdaten = Zellen * 4 B
```

Die **2 CPU-Bytes** bedeuten auf L0 Material8 plus vorsorglich ein Byte Bindungen pro Zelle, ab L1 Material8 plus Deckungsgrad8. Der heutige Kern legt das Bindungsarray nur bei Bedarf an. Die **4 GPU-Bytes** entsprechen dem oben vorgeschlagenen gepackten Datensatz. Die Kindmasken werden beim Erzeugen des Uploads bereitgestellt und nicht zusätzlich im gesamten CPU-Raster vorgehalten; eine solche dauerhafte Kopie würde im idealen 16-m-Profil über L1 bis L6 weitere 84 MiB kosten. Transiente Uploaddaten sind separat zu budgetieren. Diese Zahlen sind weder der aktuelle Prozessverbrauch noch eine Aussage über Meshspeicher. Alle Slots gelten als belegt; Luft-/Einheitwertkompression und dünne Geländeschichten sind noch nicht eingerechnet. `MiB = 2^20 B`.

### 5.2 Bytegenaue Tabellen je Stufe

#### Feine Halbausdehnung 8 m

| Stufe | Zellkante m | Schale m | 16³-Blöcke | Zellen | CPU-Nutzdaten B | GPU-Nutzdaten B |
| --- | --- | --- | --- | --- | --- | --- |
| L0 | 0,125 | 0 bis 8 | 512 | 2.097.152 | 4.194.304 | 8.388.608 |
| L1 | 0,25 | 8 bis 32 | 4.032 | 16.515.072 | 33.030.144 | 66.060.288 |
| L2 | 0,5 | 32 bis 64 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L3 | 1 | 64 bis 128 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L4 | 2 | 128 bis 256 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L5 | 4 | 256 bis 512 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L6 | 8 | 512 bis 1.024 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| Summe |  |  | 22.464 | 92.012.544 | 184.025.088 | 368.050.176 |

Summe: **175,500 MiB CPU** und **351,000 MiB GPU**, ohne Reserven.

#### Feine Halbausdehnung 16 m

| Stufe | Zellkante m | Schale m | 16³-Blöcke | Zellen | CPU-Nutzdaten B | GPU-Nutzdaten B |
| --- | --- | --- | --- | --- | --- | --- |
| L0 | 0,125 | 0 bis 16 | 4.096 | 16.777.216 | 33.554.432 | 67.108.864 |
| L1 | 0,25 | 16 bis 32 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L2 | 0,5 | 32 bis 64 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L3 | 1 | 64 bis 128 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L4 | 2 | 128 bis 256 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L5 | 4 | 256 bis 512 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L6 | 8 | 512 bis 1.024 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| Summe |  |  | 25.600 | 104.857.600 | 209.715.200 | 419.430.400 |

Summe: **200,000 MiB CPU** und **400,000 MiB GPU**, ohne Reserven.

#### Feine Halbausdehnung 24 m

| Stufe | Zellkante m | Schale m | 16³-Blöcke | Zellen | CPU-Nutzdaten B | GPU-Nutzdaten B |
| --- | --- | --- | --- | --- | --- | --- |
| L0 | 0,125 | 0 bis 24 | 13.824 | 56.623.104 | 113.246.208 | 226.492.416 |
| L1 | 0,25 | 24 bis 32 | 2.368 | 9.699.328 | 19.398.656 | 38.797.312 |
| L2 | 0,5 | 32 bis 64 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L3 | 1 | 64 bis 128 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L4 | 2 | 128 bis 256 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L5 | 4 | 256 bis 512 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| L6 | 8 | 512 bis 1.024 | 3.584 | 14.680.064 | 29.360.128 | 58.720.256 |
| Summe |  |  | 34.112 | 139.722.752 | 279.445.504 | 558.891.008 |

Summe: **266,500 MiB CPU** und **533,000 MiB GPU**, ohne Reserven.


### 5.3 Reale Abdeckung beim Bewegen und tatsächlich reservierter GPU-Speicher

Ein L6-Block ist 128 m breit. Ein nur 16 Blöcke breiter Außenwürfel kann bei auf den nächstliegenden Rasterpunkt gerastetem Zentrum um bis zu 64 m gegenüber der Kamera verschoben sein. Seine garantierte Mindestreichweite sinkt dann von 1.024 auf 960 m. **Die obigen Referenztabellen allein garantieren deshalb während Bewegung noch keinen Kilometer.**

**Vorschlag:** Auf L6 den aktuellen Kamerablock und je acht Nachbarn in jeder Achsrichtung resident halten. Das sind 17³ Außenblöcke beziehungsweise 272³ grobe Zellen. Selbst am Rand des Kamerablocks bleiben mindestens 1.024 m bis zur nächsten Außenfläche. Gegenüber 16³ Außenblöcken kostet dies zusätzlich 817 Blöcke, 3.346.432 Zellen, **6,3828125 MiB CPU** und **12,765625 MiB GPU** im dichten Modell.

Wenn sich feinere Fenster unabhängig bewegen, können grobe Blöcke den inneren Rand nur teilweise überlappen. Wird nur ein vollständig überdeckter Grobblock eingespart, sind beim 16-m-Profil konservativ bis zu `6 * (8^3 - 7^3) = 1.014` zusätzliche Randblöcke nötig. Das sind **7,921875 MiB CPU** beziehungsweise **15,84375 MiB GPU**. Voraussetzung ist, dass jedes feinere Fenster vollständig im gröberen bleibt. Geometrie, Fade-/Nahtbereiche oder weiterer Vorlauf kommen separat hinzu.

| Feiner Bereich | CPU ideal MiB | GPU ideal MiB | CPU inkl. beider Reserven MiB | GPU als ausgesparte Schalen inkl. Reserven MiB | GPU volle Fenster inkl. Fernreserve MiB |
| --- | --- | --- | --- | --- | --- |
| 8 m | 175,500 | 351,000 | 188,773 | 377,547 | 404,766 |
| 16 m | 200,000 | 400,000 | 214,305 | 428,609 | 460,766 |
| 24 m | 266,500 | 533,000 | 282,586 | 565,172 | 612,766 |

**Empfehlung für den ersten WebGPU-Ausbau:** vollständig begrenzte GPU-Raster, beim 16-m-Profil L0 bis L5 mit jeweils 256³ und L6 mit 272³ Zellen. Das sind **460,765625 MiB** für eine einzige 4-Byte-GPU-Rasterkopie. Der Gewinn einer bis an jede Innenkante ausgesparten GPU-Speicherung beträgt gegenüber den idealen Schalen mit Fernreserve nur 48 MiB. Die einfachere Allokation kann deshalb ein sinnvoller erster Schritt sein. Die CPU hält weiterhin nur benötigte Blöcke und Zusammenfassungen in begrenzten Pools.

Ein leeres Pixel oder ein im Shader ausgespartes Ringinnere reduziert eine bereits angelegte Textur nicht. Echte Einsparung bei dünner Belegung erfordert einen Brickpool mit Indirektion und einer entsprechend kleineren tatsächlich reservierten Kapazität. Diese spätere Option kann bei wenig benötigten Vollblöcken wesentlich mehr sparen als bloß die Ringinnenräume.

**Belegt, Quelle:** WebGPU-Core-Defaults nennen 256 MiB je Buffer, 128 MiB je Storage-Buffer-Binding und 2.048 Texel je Achse einer 3D-Textur. Größere Adaptergrenzen müssen passend angefordert werden; maßgeblich sind die Limits des erstellten Geräts. Diese Werte sind keine Aussage über verfügbares Gesamt-VRAM. [Q14]

Die vorgeschlagenen Texturabmessungen liegen deutlich unter 2.048. Bei einer Buffer-Implementierung den Voxelbestand in begrenzte Pools aufteilen und zugleich die Zahl der Bindings beachten; ein 461-MiB-Storage-Binding ist kein portabler Default. Eine kleinere Alternative wäre Material8 plus Deckungsgrad8 in zwei Bytes, dann aber ohne die eigenständige Kindmaske. WGSL-Bufferdaten müssen dafür passend in unterstützte Worttypen gepackt werden; ein unbedacht als `u32` abgelegter Materialindex spart keine Bytes. [Q15]

### 5.4 Dünne Belegung, geladene Blöcke und ihre Bedeutung

Die folgende Sensitivität verwendet weiterhin die **idealen Schalen ohne Bewegungsreserven**, angenommene und nicht gemessene 32 B gepackte Metadaten pro tatsächlich vorhandenem Brick sowie aufgerundete Brickzahlen je Stufe. Sie gilt für einen echten Sparse-Pool. Der Faktor ist der Anteil tatsächlich notwendiger voller Bricks, nicht der Anteil fester Zellen: Ein Brick mit nur einem Halm kann trotzdem einen vollständigen Payload benötigen.

| Feiner Bereich | Volle Bricks | Anzahl | CPU inkl. 32-B-Metadaten MiB | GPU inkl. 32-B-Metadaten MiB |
| --- | --- | --- | --- | --- |
| 8 m | 10 % | 2.251 | 17,655 | 35,241 |
| 8 m | 25 % | 5.616 | 44,046 | 87,921 |
| 8 m | 100 % | 22.464 | 176,186 | 351,686 |
| 16 m | 10 % | 2.564 | 20,109 | 40,141 |
| 16 m | 25 % | 6.400 | 50,195 | 100,195 |
| 16 m | 100 % | 25.600 | 200,781 | 400,781 |
| 24 m | 10 % | 3.415 | 26,784 | 53,464 |
| 24 m | 25 % | 8.528 | 66,885 | 133,510 |
| 24 m | 100 % | 34.112 | 267,541 | 534,041 |

Die CPU- und GPU-Anteile müssen in der Praxis nicht gleich sein. Ein dichtes Gelände kann viele massive, einfarbige Innenblöcke haben und sich gut als Einheitwerte halten lassen. Ein Wald mit vielen kleinen unterschiedlichen Oberflächen kann trotz großer Luftanteile viele volle Bricks und besonders viele Meshflächen benötigen. **10 % oder 25 % sind Szenarien, keine Prognose für eure Zielbilder.**

Ein vier Byte großer Indirektionseintrag pro idealem Brickslot kostet beim 16-m-Profil nur 100 KiB. Das ist der gepackte Eintrag allein; ein allgemeines Rust-`HashMap` oder JavaScript-Objekt pro Eintrag kostet mehr. Die Modellwerte sollten nicht als Schätzung dieses Overheads verwendet werden.

### 5.5 Speicher, der in den Rastertabellen noch fehlt

| Zusatz | Modellwert beziehungsweise Budgetvorschlag |
| --- | --- |
| L0-Lesehülle von 16 auf 18 m | Bei voller Belegung zusätzlich 7.110.656 Zellen und **13,5625 MiB CPU**; GPU nur zusätzlich, falls diese Feindaten hochgeladen werden |
| L0-Hysterese bis 20 m | Vollständige zusätzliche Hülle ab 16 m: **30,5 MiB CPU**; ersetzt nicht den geschwindigkeitsabhängigen Vorlauf |
| Ein zusätzlicher Bytekanal | Über alle idealen Schalen des 16-m-Profils **100 MiB**; nur über L0 **16 MiB**; im Sparse-Fall entsprechend weniger |
| `u16` statt `u8`-Material auf CPU | Ebenfalls ein weiteres Byte pro materialisiertem Zellslot bei getrennten Arrays; GPU-Layout hier schon mit 16 Materialbits gerechnet |
| Meshing-Nachbarschaft | Ein `18³`-Puffer bei 2 B/Zelle braucht **11.664 B pro gleichzeitigem Job**; den Halo nicht dauerhaft für jeden Brick duplizieren |
| Vollständig duplizierte Halos | `18³ / 16³ - 1 = 42,3828 %` Zusatz auf betroffene Kanäle; beim idealen 16-m-CPU-Raster **84,765625 MiB** |
| Lichtwerte im gesamten Raster | Bei weiteren 4 B je Zelle nochmals **400 MiB** für ideale Schalen; lokale Mips `8³+4³+2³+1` pro Brick zusätzlich **57,12890625 MiB** |
| Bildbasierte Lichtpuffer | Ein 960 × 540-Puffer mit vier Bytewerten braucht rund **1,98 MiB**, bei acht Bytes **3,96 MiB**; mehrere Historien, Tiefe und Normalen separat zählen |
| Meshes | Beispiel mit 4 individuellen Vertices à 16 B und 6 Indizes à 4 B: **88 B je Quad**; eine Million Quads benötigen rund **83,9 MiB** vor Allokator- und Metadatenkosten |
| Zusammenhangsdaten im heutigen Kern | `Labels.slots` allein weitere **2 B/Zelle** in analysierten Blöcken; beim vollen L0 des 16-m-Profils **32 MiB**, zuzüglich Mitglieder-/Randlisten |
| Körper, Collider, Kontakte, Jobs | Datenabhängig; aus der Zahl der Voxel allein nicht belastbar ableitbar; als getrennte Pools messen |
| Gefrorene Saves und Uploads | Alte plus neue Blockversionen, komprimierte und dekodierte Batches sowie Transfer-/Stagingpuffer gleichzeitig berücksichtigen |

**Belegt, Code:** `structure.rs:119–127,308–352` hält neben den Labelwerten vollständige Mitgliederlisten und Randdaten. Diese Struktur über sämtliche LOD-Zellen auszurollen wäre eine falsche Interpretation des 200-MiB-Modells. Zusammenhang und Rapier gehören in aktive Feindatenregionen mit begrenzten Caches. [Z2]

**Vorschlag für ein erstes Gesamtbudget auf dem Laptop:** etwa 768 MiB für den Kern und seine aktiven CPU-Pools, einen getrennten kleinen I/O-/Render-CPU-Pool sowie rund 1 GiB für alle GPU-Ressourcen als zunächst zu überprüfende Obergrenzen. Für die GPU verbleiben nach den rund 461 MiB Voxelrastern etwa 563 MiB für Meshes, Körper, Beschleunigung, Bildpuffer und Arbeitsreserven. Das sind Budgetvorgaben, keine gemessenen Verbräuche und keine Zusage, dass jede Szene hineinpasst.

Bei einer integrierten GPU können CPU- und GPU-Allokationen denselben physischen Hauptspeicher belasten. Die zwei Spalten bedeuten zwei Ressourcenbestände, nicht automatisch zwei unabhängige Speichertöpfe. Tatsächliche Residency und Browser-Overhead müssen unter Last gemessen werden.

**Belegt, Quelle:** Für einen wasm32-Speicher liegt die Adressgrenze bei 4 GiB; Wachstum kann aufgrund von Ressourcenproblemen schon früher scheitern. Diese Grenze ist kein nutzbares Zielbudget für den Kern. [Q16], [Q17]

Zum Vergleich: Ein Würfel mit 1.000 m Halbausdehnung vollständig in 0,125 m enthält **4.096.000.000.000 Zellen**. Das sind **7,45 TiB bei zwei Bytes** beziehungsweise **14,90 TiB bei vier Bytes** je Kopie. Die Kilometerwelt kann daher nicht als durchgehend feines dichtes Raster betrieben werden.

## 6. Rechenzeit, Datenträgerbedarf und sinnvolle Versuche

### 6.1 Aufwand je Vorgang

| Vorgang | Größenordnung | Konsequenz |
| --- | --- | --- |
| Einzelblock erzeugen/dekodieren | `O(4096)` plus Generator-/Codec-Kosten | Ein vollständig kodierter Block ist eine kleine, begrenzte Arbeitseinheit |
| Patch anwenden | `O(k)` für `k` Einträge, zusätzlich Prüfung der Basis | Kettenlänge begrenzen; kein Replay der gesamten Weltgeschichte |
| Abbild erzeugen | `O(4096)` pro geändertem Block | Bei großen Änderungen viele Blöcke in Hintergrundarbeit aufteilen |
| Änderungsabhängigkeiten markieren | Bis zu sechs Elternstufen je betroffenem Grundblock, danach deduplizieren | Im Änderungsschritt nur markieren und notwendige Nahdaten aktualisieren |
| Übergeordnete Zusammenfassung | Arbeit für betroffene Zellen und vorhandene Geschwister | Kein erneutes Auswerten aller Feinvoxel einer entfernten 128-m-Region |
| Nachladen bei Bewegung | Neu betretene Streifen plus Vorlauf | Aufwand wächst mit Bewegung und Oberflächenkomplexität, nicht mit der gesamten erkundeten Welt |
| Kompaktion | Lesen und Schreiben des ausgewählten lebenden Datenbestands | In getrennten, begrenzten Segmentjobs; nicht plötzlich im 60-Hz-Schritt |

Die Strukturkodierung braucht mindestens einen Durchlauf. Eine schlechte Kompressionsquote kann daher sowohl Platz als auch Zeit kosten. Incompressible Blöcke müssen auf Rohdarstellung zurückfallen. Auf dem GPU-Pfad werden die gespeicherten 500 oder 1.000 komprimierten Bytes wieder zu ihren vorgesehenen Raster-/Meshdaten; Dateikompression halbiert nicht automatisch die Grafikkartenallokation.

### 6.2 Durchsatz als Rechnung, nicht als behaupteter Benchmark

**Modellannahme:** Dekompressionsdurchsatz wird hypothetisch mit 50, 200 oder 500 MiB/s angesetzt, bezogen auf dekodierte Ausgabe. Die Tabelle dient zur Budgetierung. Welche Spalte euer WASM-Codec erreicht, ist offen.

| Dekodierte Ausgabe | 50 MiB/s | 200 MiB/s | 500 MiB/s |
| --- | --- | --- | --- |
| 2 MiB | 40,0 ms | 10,0 ms | 4,0 ms |
| 16 MiB | 320,0 ms | 80,0 ms | 32,0 ms |
| 64 MiB | 1280,0 ms | 320,0 ms | 128,0 ms |

Ein 2-MiB-Batch ist bei 200 MiB/s schon 10 ms reine Dekodierung. Er gehört deshalb nicht als ununterbrochene Zusatzarbeit in den 16,67-ms-Simulationsschritt. Die betreffende Arbeit in einem separaten Worker ausführen und die Aufnahme im Kern nach Zeit- und Mengenbudget begrenzen. I/O-Latenz, Prüfsummen, Kopien, Generierung, Meshing und Collideraufbau kommen zu dieser Tabelle hinzu.

**Bewegungsrechnung für das 16-m-Profil:** Ein neu betretenes 2-m-Stück entlang einer Achse benötigt für den vollen L0-Außenwürfel eine Fläche aus 16 × 16 Blöcken: 256 Blöcke, 1.048.576 Zellen, 2 MiB CPU- beziehungsweise 4 MiB GPU-Daten. Bei 10 m/s sind das für L0 10 beziehungsweise 20 MiB/s. Mit allen sieben vollen Außenfenstern und dem 17³-L6-Fenster entstehen überschlägig **39,73 MiB/s GPU-Rasterdaten** entlang einer Achse. Gleichzeitige Bewegung in mehreren Achsen, Nacharbeit an Ringinnenrändern und Meshing erhöhen den Bedarf; dünne Belegung und Einheitblöcke senken ihn. Das ist kein Maß für nötige Datenträgerleserate, weil unveränderte Daten auch erzeugt werden können.

**Startwerte für eine Messung:** höchstens ungefähr 0,5 bis 1 ms zusätzliche Arbeit zur Aufnahme und Snapshot-Bereitstellung pro Simulationsschritt anstreben; GPU-Uploads zunächst auf etwa 2 MiB pro Bild begrenzen; Lese-/Dekodierjobs klein halten und priorisieren. Diese Budgets müssen zusammen mit dem bereits kritischen Physikbudget geprüft werden. Wird ein Budget verfehlt, kleinere Integrationsbatches und gröbere temporäre Darstellung verwenden; nicht durch stilles Wegwerfen von Veränderungen reagieren.

### 6.3 Dauerhafter Platzbedarf

Bei Seed plus Änderungen wächst der notwendige Speicher mit den **veränderten Blöcken**, den persistenten Körpern und dem zugehörigen Zustand, nicht direkt mit der Sichtweite. Unverändertes Terrain kann als ersetzbarer Cache zusätzlich Platz belegen. Viele kleine Löcher weit auseinander können allerdings sehr viele Blöcke verändern.

**Modellrechnung:** 100.000 veränderte Basisblöcke, je ein aktueller Datensatz, 96 B Kopf und pauschal 16 B Kanaldeskriptoren; die Payloadgrößen sind hypothetische Szenarien nach Strukturkodierung und gegebenenfalls zstd.

| Mittlere Payload B/Block | 100.000 Blöcke B | 100.000 Blöcke MiB |
| --- | --- | --- |
| 256 | 36.800.000 | 35,095 |
| 1.024 | 113.600.000 | 108,337 |
| 4.096 | 420.800.000 | 401,306 |
| 8.192 | 830.400.000 | 791,931 |

Noch nicht enthalten: Index, Welt-/Körperdaten, kurze Patchketten, beibehaltene Vorgängergenerationen und Kompaktionsreserve. Ein Verhältnis „zstd komprimiert Voxel um Faktor zehn“ lässt sich aus dem aktuellen Material nicht begründen. Echte Messdatensätze sollten unberührte Landschaft, Gebäudeinnenräume, Höhlen, Vegetation sowie stark zerbrochenen und wieder eingerasterten Schutt abdecken.

### 6.4 Verifikation für die spätere Umsetzung

Die folgenden Prüfungen wurden hier **nicht ausgeführt**; sie sind gezielte Abnahmen des vorgeschlagenen Speichersystems:

1. **Roundtrip:** Material-, Bindungs- und Körperzustand vor und nach Save/Load vergleichen, einschließlich vollständig zerstörter Blöcke, negativer Koordinaten und Änderungen nur an Nachbarfugen.
2. **Rückführung atomar:** Unterbrechung zwischen Körperentfernung und Terrainänderung darf nach Wiederherstellung weder doppelte noch verlorene Masse erzeugen.
3. **Offene Arbeit:** Speichern während Bruchplanung und wartender Freigabe; Auftrag weder vergessen noch zweimal anwenden.
4. **Fehler an Schreibgrenzen:** Writer nach jedem Schritt der Daten-/Flush-/Commitfolge beenden, kurze Writes, Quota-Fehler und unvollständige Datensätze gezielt injizieren; anschließend letzter vollständiger Stand. Danach erneut speichern und erneut starten, um Recovery hinter einem früher beschädigten Journalende zu prüfen. Auch vollständig geschriebene, aber noch nicht bestätigte Commits berücksichtigen.
5. **Streaming:** Gerade, diagonal und pendelnd laufen, schnell fliegen und teleportieren; veraltete Loadergebnisse, Randstützen und gesperrte Dirty-Blöcke prüfen.
6. **Fernes Ergebnis:** Zerstören, weit weg bewegen, neu laden und aus der Ferne zurücksehen; LOD und Schatten müssen aus derselben Änderung hervorgehen.
7. **Dauerbetrieb:** Über mehrere Minuten belegte Bytes aller CPU-/GPU-Pools, WASM-Memory-High-Watermark, p50/p95/p99 für Laden, Dekodieren, Snapshot, Aufnahme und Upload aufzeichnen.

Mit Playwright einen persistenten Browserkontext beziehungsweise dasselbe Nutzerprofil über Neustarts verwenden und reguläre Save-/Load-Aktionen bedienen. Zusätzlich gezielte Fehlerpunkte über eine nur im Testmodus verfügbare Schnittstelle anbieten. Ein abgebrochener Worker prüft Anwendungs-Recovery; er simuliert keinen echten Stromausfall des Datenträgers. Auch ein erfolgreicher lokaler Dateitest belegt noch nicht Chrome-OPFS-Verhalten.

## 7. Risiken, offene Fragen und Reihenfolge

| Priorität | Risiko oder offene Frage | Konsequenz und nächster Schritt |
| --- | --- | --- |
| Sehr hoch | Persistenz erfasst nur heutige Renderänderungen | Bindungen, Körpermaterial, Geschwindigkeiten und offene Aufgaben fehlen; zunächst autoritativen Änderungsvertrag definieren |
| Sehr hoch | Grundgenerator ist noch keine vorhandene Infrastruktur | Blockweise, versionsgebundene Generierung einschließlich direkt abfragbarer Fernstufen als eigene Voraussetzung bauen |
| Sehr hoch | Unbekannte Streamingränder beeinflussen Zusammenhang und Standsicherheit | Residency und Pinning in den Kern aufnehmen, Referenzfälle mit grenzüberschreitenden Bauwerken erstellen |
| Hoch | Ungeprüftes OPFS-Journal kann nach einem Fehler falsche Generation wählen | Indizes, referenzierte Bytes und Commit gemeinsam validieren; vorherige Generation behalten |
| Hoch | Material-/Generatorupdate verändert unveränderte Weltteile | Alte Versionen verfügbar halten oder explizit migrieren; Hashprüfung allein konserviert keinen verschwundenen Generator |
| Hoch | Feinradius wird mit aktivem Physikbudget gleichgesetzt | 16 m sind ein Speicherprofil; Inselzahl, Kontakte, Radius und Zeitbudget getrennt messen |
| Hoch | Viele feine Oberflächen dominieren Meshspeicher | Sichtflächen-/Quadzahl messen, zusammenhängende Flächen zusammenfassen, Vorlagen instanzieren; Rohvoxelbudget reicht nicht |
| Hoch | GPU- und WASM-Spitzen durch Save, Upload und neue Körper fallen zusammen | Gemeinsame Budgetverwaltung mit Reserve und Rückstaugrenzen |
| Mittel | 16 m fein ist optisch zu wenig | Als Ausgangswert messen, nicht als endgültig ausreichende Qualität behaupten |
| Mittel | Autonomes Weiterlaufen außerhalb der Simulation ist unklar | Für Körper, Wasser und Wetter festlegen, was eingefroren wird und was über globale Zeit analytisch nachgeführt wird |
| Mittel | Website-Daten werden gelöscht oder die Origin wechselt | Versionierten Export/Import und Migration auf eine andere Origin anbieten |

Die visuelle Einschränkung ist konkret: Bei 1.920 Pixeln Breite und 90° horizontalem Sichtfeld entsprechen 0,125 m in 16 m Entfernung vereinfacht ungefähr 7,5 Pixeln. Das Umschalten auf 0,25 m kann daher deutlich sichtbar sein. Ein Speicherbudget allein belegt keine unauffälligen Übergänge. Nahtgeometrie, Hysterese und gegebenenfalls zusätzliche feine Objekt-/Oberflächendaten müssen gegen reale Bilder beurteilt werden. Dünne Fensterrahmen, Äste und Stützen brauchen häufig Ausnahmen von einem rein entfernungsbasierten Grobraster.

**Empfohlene Reihenfolge:** Zuerst den vollständigen Weltzustand, den Generatorvertrag und Vollabbilder korrekt roundtripfähig machen. Dann blockweises Nachladen mit unbekannten Rändern und einem begrenzten Simulationsbereich integrieren. Danach OPFS beziehungsweise IndexedDB unter realen Fehlern messen und die endgültige Backendentscheidung bestätigen. Anschließend Palette, kleine Patches, zstd und Kompaktion optimieren. Zuletzt die Fernstufen und GPU-Pools anhand von Speicher, Übergangsqualität und Zerstörungsaktualisierung ausbauen. So kann jede Optimierung gegen dieselbe autoritative Welt geprüft werden.

Die erste umsetzbare Zielkonfiguration ist damit: **16³-Blockformat, versionierte Grundwelt, Material plus Bruchbindungen, transaktionale Körper-/Terrainänderungen, 16-m-Startprofil, OPFS als Zielbackend und ein dokumentierter Exportvertrag**. Ein sparsamer GPU-Brickpool bleibt eine spätere, durch gemessene Belegung zu rechtfertigende Optimierung.

## 8. Quellen und Belege

### Export des Nutzers

- **[Z1]** `Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(5).zip`, insbesondere `LIESMICH.txt:1–21`; darin ausgewiesener Commit `1a115d774ccbdcff30b8febc261686c26dca7d76`.
- **[Z2]** `engine/hestia-core/src/structure.rs:6–44,88–100,119–161,186–198,218–237,255–296,308–352,429–437`: Raster, Material, Bindungen, Labels und Grenzen.
- **[Z3]** `engine/hestia-core/src/material.rs:7–26`, `materials.json:1–10`, `physics.rs:150–178,209–256,300–369,425–504,553–576,648–698,1440–1465,1590–1628,1647–1691`: Materialvertrag, Publikation, Aufgaben, Bilanz, Körper und Rückführung.
- **[Z4]** `docs/hestia/engine-v2/ExecPlan.md:146–157,221–233`, `Phase-2.md:114–123`, `engine/hestia-core/src/sprengplatz.rs:36–55,529–541`: Architekturabsicht und noch geplante große Welt.
- **[Z5]** `docs/hestia/engine-v2/phase-2/2.3b/BERICHT.md:20–30,44–60`: große schlafende Reste, Messaufbau, schwankende Fragmentzahl und Massenbilanz.

ZIP-SHA-256: `7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f`. Die übergeordneten Dateien `README.md`, `docs/current-mainline-state.md` und `docs/roadmap/living-master-plan.md` waren in diesem Teilexport nicht enthalten. Die Codebefunde beziehen sich auf die tatsächlich vorhandenen V2-Dateien. Die verlinkbare öffentliche Repository-Basis ist [BenjaminHornung/Weltraum-Spiel](https://github.com/BenjaminHornung/Weltraum-Spiel); dieser Link wird nicht als Nachweis für im öffentlichen Branch fehlenden V2-Code verwendet.

### Öffentliche Primärquellen

Alle Links am 30. November 2026 recherchiert. Living Standards und aktuelle Dokumentation können sich später ändern; bibliografische Titel und relevante Abschnitte stehen deshalb dabei.

- **[Q01]** Voxel Tools, *Streams*: blockweises Nachladen, Speichern veränderter Blöcke und optionaler Generatorcache.
- **[Q02]** IETF, *RFC 8878: Zstandard Compression and the application/zstd Media Type*, insbesondere Frames, Window Descriptor, Dictionary und Größenprüfung.
- **[Q03]** zstd-Projekt, *README: The case for Small Data compression*: Training und Grenzen gemeinsamer Dictionaries.
- **[Q04]** WHATWG, *File System Standard*, insbesondere `createSyncAccessHandle`, `write`, `flush`, `close`.
- **[Q05]** W3C, *Indexed Database API 3.0*, Transactions, transaction lifecycle und durability hint.
- **[Q06]** web.dev, *The origin private file system*: Abgrenzung zu Nutzerdateien, Quota, Workerzugriff.
- **[Q07]** Chrome for Developers, *A change to the default durability mode in IndexedDB*: Chrome 121 und relaxed/strict.
- **[Q08]** WHATWG, *Storage Standard*: Persistence, Quota-Schätzung und Speicherverwaltung.
- **[Q09]** web.dev, *Storage for the web*: Speichermöglichkeiten, Quota und Verdrängung; Angaben zur angezeigten Quote im Zusammenhang mit Q10 lesen.
- **[Q10]** Chromium-Quellbaum, *StaticStorageQuotaEnabled.yaml*: künstliches Reporting und unveränderte Enforcement-Quota; gelesener Blob `51f6ad82e8d2c1b9fff2cef6572fc02b10b91a4c`.
- **[Q11]** SQLite, *Atomic Commit In SQLite*: Schreibreihenfolge, Flush-Annahmen und Crash-Tests; methodische Referenz, keine Gleichsetzung mit OPFS.
- **[Q12]** W3C, *Web Locks API*: Koordination von Fenstern und Workern derselben Origin.
- **[Q13]** Asirvatham und Hoppe, *GPU Gems 2, Chapter 2: Terrain Rendering Using GPU-Based Geometry Clipmaps*: verschachtelte Fenster und inkrementelle Aktualisierung; Verfahren für Höhenfelder.
- **[Q14]** GPUWeb, *WebGPU*, Supported Limits; gelesener Entwurfsstand vom 28. November 2026.
- **[Q15]** GPUWeb, *WebGPU Shading Language*, Scalar Types und Speicherlayout.
- **[Q16]** V8, *Up to 4GB of memory in WebAssembly*: Adressgrenze von wasm32, nicht aktueller Status sämtlicher Wasm-Erweiterungen.
- **[Q17]** WebAssembly Core Specification, *Instructions: memory.grow*: Ressourcenabhängiges Scheitern von Speicherwachstum.
- **[Q18]** Voxel Tools, *Voxel block format v4* und *Region format v3*: Beispiele für versionierte Kanäle, Einheitwerte und adressierbare Regionscontainer; der hier vorgeschlagene Hestia-Vertrag ist eigenständig.
- **[Q19]** Google Chrome-Hilfe, *Browse in Incognito mode*: Lebensdauer der Sitzungsdaten und eigenständige Downloads.

[Q01]: https://voxel-tools.readthedocs.io/en/latest/streams/
[Q02]: https://www.rfc-editor.org/rfc/rfc8878.html
[Q03]: https://github.com/meta/zstd/blob/dev/README.md
[Q04]: https://fs.spec.whatwg.org/#api-filesystemsyncaccesshandle
[Q05]: https://www.w3.org/TR/IndexedDB-3/#transaction
[Q06]: https://web.dev/articles/origin-private-file-system
[Q07]: https://developer.chrome.com/blog/indexeddb-durability-mode-now-defaults-to-relaxed/
[Q08]: https://storage.spec.whatwg.org/
[Q09]: https://web.dev/articles/storage-for-the-web
[Q10]: https://chromium.googlesource.com/chromium/src/+/refs/heads/main/components/policy/resources/templates/policy_definitions/Miscellaneous/StaticStorageQuotaEnabled.yaml
[Q11]: https://www.sqlite.org/atomiccommit.html
[Q12]: https://www.w3.org/TR/web-locks/
[Q13]: https://developer.nvidia.com/gpugems/gpugems2/part-i-geometric-complexity/chapter-2-terrain-rendering-using-gpu-based-geometry
[Q14]: https://gpuweb.github.io/gpuweb/#limits
[Q15]: https://gpuweb.github.io/gpuweb/wgsl/#scalar-types
[Q16]: https://v8.dev/blog/4gb-wasm-memory
[Q17]: https://webassembly.github.io/spec/core/exec/instructions.html#exec-memory-grow
[Q18]: https://voxel-tools.readthedocs.io/en/latest/specs/block_format_v4/
[Q19]: https://support.google.com/chrome/answer/95464

Zusätzlicher Link zu Q18: [Region format v3](https://voxel-tools.readthedocs.io/en/latest/specs/region_format_v3/).

## Anhang A. Vollständiger Python-Rechner

Das folgende Skript benötigt nur die Python-Standardbibliothek. Es erzeugt die Tabellen dieses Berichts einschließlich Bewegungsreserven, Sparse-Szenarien, hypothetischer Dekodierzeiten und Datenträgerszenarien. Die Ganzzahl- und Bruchrechnung vermeidet Rundungsfehler in Zell- und Bytezahlen. Die Ausgabe nennt separat die idealen Schalen und die tatsächlich reservierten vollen GPU-Fenster.

```python
#!/usr/bin/env python3
"""Hestia: reine Modellrechnung, keine Laufzeitmessung. Python >= 3.9."""
from fractions import Fraction
from math import ceil

MIB = 1 << 20
BRICK_CELLS = 16 ** 3
CPU_B = 2
GPU_B = 4
HEADER_B = 32
OUTER_RADII = (32, 64, 128, 256, 512, 1024)
PROFILES = (8, 16, 24)
FAR_EXTRA_BRICKS = 17 ** 3 - 16 ** 3


def integer(value):
    return f"{int(value):,}".replace(",", ".")


def decimal(value, digits=3):
    return f"{float(value):.{digits}f}".replace(".", ",")


def markdown_table(headings, rows):
    lines = ["| " + " | ".join(headings) + " |",
             "| " + " | ".join("---" for _ in headings) + " |"]
    lines.extend("| " + " | ".join(map(str, row)) + " |" for row in rows)
    return "\n".join(lines)


def levels(fine_radius):
    result = []
    inner = 0
    for lod, outer in enumerate((fine_radius,) + OUTER_RADII):
        edge = Fraction(2 ** lod, 8)
        brick_edge = 16 * edge
        assert inner % brick_edge == outer % brick_edge == 0
        outer_axis = int(2 * outer / brick_edge)
        inner_axis = int(2 * inner / brick_edge)
        bricks = outer_axis ** 3 - inner_axis ** 3
        cells = bricks * BRICK_CELLS
        assert cells == (2 * outer / edge) ** 3 - (2 * inner / edge) ** 3
        result.append(dict(lod=lod, inner=inner, outer=outer, edge=edge,
                           bricks=bricks, cells=cells, inner_axis=inner_axis))
        inner = outer
    return result


def border_bricks(rows):
    # Nur vollständig von der Feinbox überdeckte Elternbricks entfallen.
    # Voraussetzung: jede Feinbox liegt vollständig in ihrer Elternbox.
    return sum(r["inner_axis"] ** 3 - (r["inner_axis"] - 1) ** 3
               for r in rows[1:])


def lod_tables():
    parts = []
    for radius in PROFILES:
        data = levels(radius)
        rows = []
        for r in data:
            rows.append((f'L{r["lod"]}',
                         decimal(r["edge"], 3).rstrip("0").rstrip(","),
                         f'{r["inner"]} bis {integer(r["outer"])}',
                         integer(r["bricks"]), integer(r["cells"]),
                         integer(r["cells"] * CPU_B),
                         integer(r["cells"] * GPU_B)))
        cells = sum(r["cells"] for r in data)
        rows.append(("Summe", "", "", integer(sum(r["bricks"] for r in data)),
                     integer(cells), integer(cells * CPU_B),
                     integer(cells * GPU_B)))
        parts.append(f'#### Feine Halbausdehnung {radius} m\n\n' + markdown_table(
            ("Stufe", "Zellkante m", "Schale m", "16³-Blöcke", "Zellen",
             "CPU-Nutzdaten B", "GPU-Nutzdaten B"), rows) +
            f'\n\nSumme: **{decimal(cells * CPU_B / MIB)} MiB CPU** und '
            f'**{decimal(cells * GPU_B / MIB)} MiB GPU**, ohne Reserven.\n')
    return "\n".join(parts)


def allocation_table():
    rows = []
    for radius in PROFILES:
        data = levels(radius)
        cells = sum(r["cells"] for r in data)
        reserved_cells = cells + (FAR_EXTRA_BRICKS + border_bricks(data)) * BRICK_CELLS
        full_gpu_cells = (16 * radius) ** 3 + 5 * 256 ** 3 + 272 ** 3
        rows.append((f'{radius} m', decimal(cells * CPU_B / MIB),
                     decimal(cells * GPU_B / MIB),
                     decimal(reserved_cells * CPU_B / MIB),
                     decimal(reserved_cells * GPU_B / MIB),
                     decimal(full_gpu_cells * GPU_B / MIB)))
    return markdown_table(("Feiner Bereich", "CPU ideal MiB", "GPU ideal MiB",
                           "CPU inkl. beider Reserven MiB",
                           "GPU als ausgesparte Schalen inkl. Reserven MiB",
                           "GPU volle Fenster inkl. Fernreserve MiB"), rows)


def sparse_table():
    rows = []
    for radius in PROFILES:
        data = levels(radius)
        for share in (Fraction(1, 10), Fraction(1, 4), Fraction(1)):
            bricks = sum(ceil(r["bricks"] * share) for r in data)
            rows.append((f'{radius} m', f'{int(100 * share)} %', integer(bricks),
                         decimal(bricks * (BRICK_CELLS * CPU_B + HEADER_B) / MIB),
                         decimal(bricks * (BRICK_CELLS * GPU_B + HEADER_B) / MIB)))
    return markdown_table(("Feiner Bereich", "Volle Bricks", "Anzahl",
                           "CPU inkl. 32-B-Metadaten MiB",
                           "GPU inkl. 32-B-Metadaten MiB"), rows)


def time_table():
    rows = [(f'{size} MiB', *(f'{decimal(1000 * size / rate, 1)} ms'
                              for rate in (50, 200, 500)))
            for size in (2, 16, 64)]
    return markdown_table(("Dekodierte Ausgabe", "50 MiB/s", "200 MiB/s",
                           "500 MiB/s"), rows)


def disk_table():
    rows = []
    for payload in (256, 1024, 4096, 8192):
        size = 100000 * (96 + 16 + payload)
        rows.append((integer(payload), integer(size), decimal(size / MIB)))
    return markdown_table(("Mittlere Payload B/Block", "100.000 Blöcke B",
                           "100.000 Blöcke MiB"), rows)


def verify():
    assert FAR_EXTRA_BRICKS == 817
    assert [sum(r["cells"] for r in levels(x)) for x in PROFILES] == [
        92012544, 104857600, 139722752]
    assert border_bricks(levels(16)) == 1014
    assert (FAR_EXTRA_BRICKS * BRICK_CELLS * GPU_B) / MIB == 12.765625
    assert (6 * 256 ** 3 + 272 ** 3) * GPU_B / MIB == 460.765625
    assert (16 ** 3 - 8 ** 3) * BRICK_CELLS == 14680064
    assert (18 ** 3 - 16 ** 3) * BRICK_CELLS * CPU_B / MIB == 13.5625
    assert sum((8 ** 3, 4 ** 3, 2 ** 3, 1)) == 585
    assert 25600 * 585 * 4 / MIB == 57.12890625


if __name__ == "__main__":
    verify()
    for title, table in (("LOD", lod_tables()), ("Allokation", allocation_table()),
                         ("Sparse", sparse_table()), ("Zeitmodell", time_table()),
                         ("Datentraeger", disk_table())):
        print(f'## {title}\n\n{table}\n')
```

**Prüfumfang dieses Berichts:** Das Skript wurde tatsächlich ausgeführt; die ausgewiesenen Summen und Geometriebedingungen wurden rechnerisch geprüft. Es erzeugt keine Welt, misst keine Codec-Leistung und belegt weder 60 Bilder pro Sekunde noch einen fertigen Speicherpfad im Browser.
