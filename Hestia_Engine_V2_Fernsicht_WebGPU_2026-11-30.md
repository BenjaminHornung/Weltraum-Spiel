# Empfehlung in fünf Sätzen

1. Für Hestia empfehle ich eine dünn besetzte Hierarchie aus 16³-Voxelblöcken mit rasterisierten Oberflächenmeshes, während das 0,125-m-Raster alleinige Grundlage für Simulation, Zerstörung und Speicherung bleibt.
2. Sechs Darstellungsstufen von 0,125 bis 4 Metern sollen zunächst einen Sichtradius von 2.048 Metern abdecken; kamerazentrierte, gekachelte Clipmaps begrenzen den residenten Speicher, und ein Höhenfeld dient höchstens als zusätzlicher Horizont für geeignetes Gelände.
3. Gegen sichtbare Übergänge braucht ihr eine Auswahl nach projiziertem Formfehler, feinere Ausnahmen für erkennbare Öffnungen und Silhouetten sowie gemeinsame Nahtflächen; ein begrenzter Dither-Übergang kann den Wechsel abschwächen, aber für beliebige grobe Würfelformen keine Unsichtbarkeit garantieren.
4. Sonnenschatten sollten aus stabilisierten Schattenkaskaden für den gesamten Sichtbereich kommen, ergänzt durch kurze voxelgenaue Kontaktschatten und nahes AO, während grobe Himmelsverdeckung in einem getrennten Cache liegt.
5. Das unten vollständig aufgeschlüsselte Startprofil reserviert rund 492 MiB GPU-Speicher und 448 MiB für unkomprimierte CPU-Zellaggregate zuzüglich Metadaten und Arbeitskopien; diese Zahlen sind berechnete Startbudgets, deren Qualität, Abdeckung und Bildrate erst an realen Szenen nachzuweisen sind.

---

# Hestia Engine V2: Fernsicht mit 0,125-m-Voxeln in WebGPU

**Stand:** 30. November 2026. **Auftrag:** Recherche und Architekturvorschlag, keine Repositoryänderung. **Zielprofil:** Chrome, WebGPU ohne Hardware-Raytracing, 1.920 × 1.080 Pixel, zunächst 60 Bilder/s, Sichtweite mindestens ein Kilometer.

## 1. Aussagekraft und geprüfter Hestia-Stand

Die Kennzeichnungen im Bericht bedeuten:

- **Belegt:** im beigefügten Quellstand oder in einer verlinkten Primärquelle nachgelesen.
- **Berechnet:** aus ausdrücklich angegebenen Größen hergeleitet, ohne Laufzeitmessung.
- **Vorschlag:** meine Entscheidung für Hestia, noch nicht implementiert oder auf dem Laptop gemessen.
- **Offen:** mit den verfügbaren Quellen beziehungsweise ohne einen Hestia-Prototyp nicht belastbar beantwortbar.

Grundlage ist die beigefügte ZIP `Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(4).zip`, nicht der ältere öffentliche Branch. Ihr SHA-256 lautet `7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f`. Der Bericht aus Paket 2.3b nennt den Messcommit `08c57483`. Seine Laufzeitwerte werden hier als vorhandene Projektevidence übernommen; ich habe diese Messungen nicht erneut ausgeführt.

### Was bereits vorhanden ist

| Befund aus der ZIP | Fundstelle | Bedeutung für die Fernsicht |
|---|---|---|
| 16³ Zellen je Block, Zellkante 0,125 m | `engine/hestia-core/src/structure.rs:6`, `:8` | Ein Basisblock misst 2 × 2 × 2 m. |
| Sparse Blockmap, aber Materialslots innerhalb eines Blocks dicht | `structure.rs:95`, `:157` | Bestehende Blockidentitäten können Ausgangspunkt der Hierarchie sein. Es ist noch kein Fernrenderer. |
| Greedy-Mesh-Erzeugung und Remeshing der sechs Nachbarn | `apps/weltraum-browser/src/engine-v2/terrain.ts:40`, `:53`, `:104` | Geeigneter Nahpfad, dessen Arbeit bei vielen Edits begrenzt und ausgelagert werden muss. |
| Ein instanziertes Quad benötigt derzeit 24 Byte | `renderer.ts:29`, `:170` | Gute Ausgangsbasis; die spätere Rechnung reserviert 32 Byte mit Material- und LOD-Metadaten. |
| Festes Lichtgitter aus 32 × 8 × 32 Basisblöcken | `voxelLighting.ts:7`, `:27`, `:45` | Tatsächliche Abdeckung 64 × 16 × 64 m, außerhalb davon wird ein Terrainblock für das Licht verworfen. |
| Belegungssuche überspringt leere 64³- und 16³-Zellgruppen | `shaders.ts:127`, `:139` | Beschleunigung innerhalb derselben Auflösung, keine sichtbare Geometrie-LOD. |
| AO-Radius 1,5 m, Sonnenstrahlreichweite 64 m | `shaders.ts:48` | Das Hochsetzen einer Konstante erzeugt noch kein kilometertaugliches Lichtsystem. |
| Terrain wird als ein Bundle über alle vorhandenen Meshes gezeichnet | `renderer.ts:183`, `:192` | Für Fernsicht fehlen in diesem Pfad sichtbarkeitsabhängige Auswahl und begrenzte Residenthaltung. |
| Terrain-Remeshing läuft in `updateTerrain` | `renderer.ts:202` | Die Funktion erstellt Meshes und GPU-Puffer unmittelbar; lange Fernaufgaben dürfen diesen Pfad nicht blockieren. |

**Belegt:** `Phase-2.md:14` bezeichnet Kilometerlicht ausdrücklich als ungemessen; `ExecPlan.md:227` verlangt für Phase 3 Entfernungsstufen und geänderte Blöcke innerhalb von höchstens zwei Bildern. Paket 2.3b berichtet Licht-p95 von 0,59 bis 3,04 ms auf der RTX und 1,32 bis 3,50 ms auf der Arc in den dortigen Lastfällen. Daraus lässt sich keine Laufzeit für einen Wald mit zwei Kilometern Sichtradius ableiten. Die Grenze von etwa 265 bis 274 bewegten Fragmenten betrifft zudem den Simulationsschritt, nicht unmittelbar die Ferngeometrie.

### Warum vollständige Feinauflösung ausscheidet

**Berechnet:** Ein Würfel mit **einem Kilometer Kantenlänge**, nicht einem Kilometer Sichtradius, enthält bei 0,125 m Zellkante:

```text
(1.000 / 0,125)³ = 8.000³ = 512.000.000.000 Zellen
4 Byte je Zelle  = 2.048.000.000.000 Byte = 1,86 TiB
1 Bit je Zelle   = 64.000.000.000 Byte    = 59,60 GiB
```

Die Lösung besteht aus mehreren unabhängigen Einsparungen: leere und homogene Regionen zusammenfassen, nur benötigte Daten laden, entfernte Oberfläche vereinfachen und Licht in passender Auflösung berechnen. Ein Octree allein beseitigt weder zu viele sichtbare Oberflächen noch die Kosten langer Schattenstrahlen.

## 2. Vergleich der Verfahren

Die Spalte „Bewertung“ ist eine Ableitung für Hestia. Die angegebenen Grundverfahren sind durch die Quellen belegt.

| Verfahren | Gespeicherte beziehungsweise dargestellte Information | Übergang beim Würfel-Look | Änderung nach Zerstörung | Bewertung für Hestia |
|---|---|---|---|---|
| **Gröbere 3D-Voxelstufen** | Pro Stufe verdoppelte Zellkante, Oberflächenmesh oder Strahlsuche | Rasterkanten bleiben möglich; Form, kleine Löcher und Materialgrenzen können springen | Betroffene Zellen und Vorfahren neu aggregieren; angrenzende Meshes aktualisieren | Primärer Fernpfad, mit Formfehlerprüfung und feinen Ausnahmen |
| **Einfaches Höhenfeld** | Eine Höhe und wenige Attribute je horizontaler Position | Sehr günstig; beim Wechsel von Höhlen und Überhängen entstehen falsche Flächen | Betroffene Höhenproben aktualisieren; Topologie unter der obersten Fläche fehlt | Nur zusätzlicher Horizont oder nachweislich höhenfeldtaugliche Gebiete [Q01] |
| **Mehrere Höhenintervalle je Säule** | Mehrere belegte Y-Intervalle je X/Z, horizontal gröber werdend | Erhält mehr 3D-Struktur als ein Höhenfeld; begrenzte Intervallzahl verliert Details | Betroffene Säulen und deren horizontale Eltern aktualisieren | Gute optionale Kompression für Landschaft, weniger universell für beliebig gedrehte Objekte [Q09], [Q11] |
| **Geometry Clipmaps** | Verschachtelte, kamerazentrierte Höhenraster | Kontinuierliche Übergänge für das zugrunde liegende Höhenfeld möglich | Neue Streifen beim Bewegen und lokale Änderungen nachladen | Organisation für ein Höhenfeld, keine allgemeine Lösung für Höhlen [Q01] |
| **3D-Clipmaps beziehungsweise gekachelte Voxel-Kaskaden** | Gleich viele logische Zellen oder Seiten je Stufe, wachsende Weltabdeckung | Lösen Datenhaltung und Abdeckung; die Nahtregel bleibt zusätzlich nötig | Nur neue Streifen und betroffene Seiten aktualisieren | Geeignet als GPU-Cache; Geometrie, Belegung und Licht getrennt dimensionieren [Q08], [Q21] |
| **Sparse Voxel Octree oder breiterer Baum** | Leere und homogene Bereiche als kompakte Knoten; Details nur bei Bedarf | Baumtiefe kann LOD bestimmen; Silhouettenwechsel bleiben ein eigenes Problem | Lokaler Pfad und betroffene Teilbäume ändern sich | Sinnvoll für Auswahl, Streaming und Strahlsuche; kein Anlass, den gemessenen Mesh-Nahpfad sofort zu ersetzen [Q02], [Q05] |
| **Sparse Voxel DAG** | Zusätzlich gemeinsam gespeicherte identische Teilbäume | Wie beim Baum, oft stärker komprimiert | Änderungen brauchen Trennung beziehungsweise Wiederverwendung von Teilstrukturen und Speicherverwaltung | Später für unveränderte Assets oder Fernpakete prüfen; kein erster globaler Editierspeicher [Q03], [Q04] |
| **POP-/Vertex-Clustering-LOD** | Nach Detailstufe geordnete Meshprimitive, quantisierte Eckpunkte | Geomorphing kann Übergänge kontinuierlich machen; währenddessen verändern sich Form und Position | Geänderte Meshbereiche und LOD-Anordnung erneuern | Vergleichskandidat, falls sichtbare Formbewegung akzeptabel ist; nicht automatisch passend zu strikt rasterfesten Würfeln [Q06] |

**Wichtig:** Clipmap und Octree sind keine gegenseitigen Alternativen. Ein CPU-Baum kann die Welt verwalten, während die GPU dessen aktuell benötigte Seiten in Clipmaps hält. Ebenso kann ein Sparse-Baum Meshes auswählen, ohne Primärstrahlen durch den Baum zu verfolgen.

Ein DAG ist auch nicht grundsätzlich unveränderlich: Molenaar und Eisemann zeigen 2024 GPU-seitige Änderungen mit dynamischen Hashtabellen. Die offene Frage für Hestia ist der Aufwand einer robusten, budgetierten WebGPU-Implementierung mit Materialien und häufigen Brüchen, nicht die theoretische Machbarkeit. [Q04]

## 3. Was die genannten Spiele und Entwickler tatsächlich zeigen

### 3.1 Vergleich mit klaren Beweisgrenzen

| Referenz | Belegt | Nicht daraus ableitbar | Übertragbarer Teil |
|---|---|---|---|
| **Distant Horizons** | Horizontal wachsende Detailstufen, variable Listen vertikaler Intervalle; Greedy-Flächen auch über beziehungsweise unter Luftlücken; dokumentiertes Fading zwischen Minecraft und DH; priorisierte lokale Updates | Kein Beleg, dass jede interne Fernstufengrenze unsichtbar ist oder Standardschatten jede Fernbaute abdecken | Säulenkompression, Hintergrundaufbau, Übergangsüberlappung und Änderungspriorität [Q09], [Q10], [Q11], [Q12] |
| **Teardown** | Bewegliche lokale Voxelvolumen; Bounding-Box-Rasterisierung mit lokalem Raymarching; separate binäre Belegung für Schatten/AO; Belegungsmips und lokale Teilupdates im veröffentlichten Vorläufer | Keine nachgewiesene Kilometer-Geometrie-LOD aus den Schattenmips | Objektlokale Trümmerdaten und getrennte Lichtstruktur [Q15], [Q16] |
| **Enshrouded** | Eigenes dynamisches SDF-basiertes GI; seit dem 2026 dokumentierten Brick Renderer mehr Ferngeometrie für Terrain und Gebäude | Unveröffentlichte Brickgröße, genaue harte Nahtregel, garantierte Fernschattenreichweite oder Edit-Latenz | Große Landschaft und Gebäude gemeinsam als Ferngeometrie behandeln; GI separat skalieren [Q13], [Q14] |
| **John Lin** | Crystal Islands nennt `256K³` effektive Weltgröße, LOD-Schwellwert, veränderbare Objekte und fünf Lichtreflexionen | Keine metrische Sichtweite, kein offengelegter vollständiger LOD-/Nahtalgorithmus; Demoangaben sind kein Laptopbenchmark | Unterschiedliche Datenformate je Aufgabe, visuelle Referenz für Dichte und Licht [Q18], [Q19] |
| **Gabe Rundlett** | GVOX-Quellcode mit 8³-Bricks und Belegungsmaske; Geometrieskalierung vorbereitet; unabhängige Lichtkaskaden | Der geprüfte Stand setzt `CHUNK_LEVELS = 1`, belegt also keine aktivierte mehrstufige Kilometer-Geometrie | Kompakte Bricks und getrennte Lichtkaskaden; Vulkan-/RT-Code nicht direkt mit WebGPU gleichsetzen [Q20] |
| **Douglas Dwyer** | Octo-Releaseprotokoll: erst Greedy Meshes mit LOD, später Compute-Raymarching mit LOD und editierbarem Terrain; Rust, WASM und WebGPU | Das öffentliche Releasearchiv ist kein vollständiger aktueller Rendererquellcode; kein belastbarer metrischer Sichtweitenvergleich mit Hestia | Browsernachweis für kombinierbare Voxel-LOD, Änderungen und Beleuchtung, aber mit anderer Primärdarstellung [Q22] |

### 3.2 Die entscheidenden Unterschiede

**Distant Horizons ist mehr als eine Höhenkarte.** Die API liefert pro X/Z unterschiedlich viele Intervalle. Der Core beschreibt ausdrücklich Luftlücken durch Bäume und Höhlen sowie mehrere obere und untere Flächen in einer Säule. Himmels- und Blocklicht sind eigene Daten. Ein eigener Höhenkartenmodus und konfigurierbare vertikale Qualität zeigen zugleich, dass nicht jede Einstellung dieselbe Struktur erhält. Die dokumentierte Nah/Fern-Überblendung ist hilfreich, aber kein allgemeiner Nachweis für fehlerfreie Übergänge jeder Fernstufe. [Q09], [Q10], [Q11], [Q12], [Q26]

**Bei Teardown muss man drei Ebenen trennen.** Lokale Objektgitter liefern die sichtbaren Oberflächen; eine andere Struktur beantwortet Lichtabfragen; deren Belegungsmips überspringen leeren Raum. Der von Gustafsson 2018 beschriebene Schattenprototyp hatte 100 × 100 × 25 m Weltabdeckung bei 5 cm Auflösung. Seine 2024 vorgestellte neue Engine entfernt das globale Schattenvolumen und verwendet stark Hardware-Raytracing; sie ist deshalb kein unveränderter Teardown- oder Browserbauplan. [Q15], [Q16], [Q17]

**Enshrouded hat einen gröberen Ausgangsmaßstab.** Im Entwickler-AMA werden für Terrain und Bauten 0,5 m Zellkante genannt. Hestia hat damit für dasselbe dichte Volumen rechnerisch 64-mal so viele Basiszellen. Der offizielle Changelog vom 14. Oktober 2026 bestätigt verbessertes Brick Rendering für entfernte Bauten und Gelände sowie verfeinerte GI, verrät aber nicht deren komplette Datenstruktur. Aus solchen Veröffentlichungen leite ich keine erfundenen Terrain-Octreegrößen ab. [Q13], [Q25]

**Die Entwicklerprojekte sind versionsabhängig.** Bei GVOX wurde der öffentliche Commit `e8e47157372839aa6843a2d521bdf4a72f2956b0` geprüft: `src/voxels/defs.inl:4` definiert 8³-Bricks, `src/voxels/voxel_world.cpp:62` nur eine aktive Geometriestufe, und `src/renderer/kajiya/ircache.cpp:189` unabhängig davon mehrere Lichtkaskaden. Dwyers öffentliches Octo-Archiv beschreibt eine Version vom August 2024 und kennzeichnet sie selbst als veraltet. Lins Architekturartikel empfiehlt aufgabengerechte Formate, legt aber damit noch nicht den gesamten Crystal-Islands-Fernpfad offen. [Q19], [Q20], [Q22]

**Ein expliziter Kilometervergleich:** José Romaguera beschreibt für Silver Engine drei Wege: nahe Greedy Meshes, volumetrisches GPU-Raymarching über mehrere Kilometer mit Gebäuden und Licht bei einer Genauigkeit von drei Blöcken sowie einen viel ferneren Höhenfeldhorizont in 5 × 5-km-Kacheln. Die beworbenen 100 km bedeuten deshalb keine durchgehend fein aufgelösten, zerstörbaren Gebäude. Das unterstützt einen Hybridansatz, ohne einen Leistungsbeweis für Hestia zu liefern. [Q27]

## 4. Konkreter Aufbau für Hestia

Alles in diesem Abschnitt ist **Vorschlag**, soweit nicht ausdrücklich auf den Bestand verwiesen wird.

### 4.1 Drei getrennte Zuständigkeiten

| Ebene | Verantwortung | Daten |
|---|---|---|
| **Autoritativer Rust-Kern** | Zerstörung, Materialien, Masse, Kollision, ruhende Trümmer, Save | Bestehende 0,125-m-Zellen und lokale Objektgitter |
| **Darstellungsaufbereitung in einem eigenen Worker** | Aggregate, Meshes, Nähte, Streaming und Priorisierung | Versionierte Kopien oder unveränderliche Snapshots betroffener Blöcke |
| **WebGPU-Renderer** | Residenthaltung, Sichtauswahl, Rasterisierung und Licht | Kompakte Quadpuffer, Belegungsseiten, Deskriptoren, Schattenkarten, optionale Himmelsprobes |

Der Aufbereitungsworker erhält ein eigenes Arbeitsbudget. Er darf den 60-Hz-Schritt weder durch synchrones Meshing noch durch Warten auf GPU-Daten verlängern. Ein zusätzlich gestarteter Worker macht den Simulationskern nicht automatisch parallel und benötigt für sich noch kein `SharedArrayBuffer`.

Die Rendererprojektion darf feinere Daten verwerfen, aber keine Simulationsmasse, gespeicherten Materialien oder Weltänderungen. Eine entfernte LOD-Zelle ist niemals ein Ersatz für einen Rapier-Kollisionskörper.

### 4.2 Datenstrukturen

```text
SourceBlockKey = (sector, bx, by, bz)
SourceBlock    = sourceRevision, materialCells[16³], existing simulation data

RenderPageKey  = (level, bx, by, bz)
RenderPage    = dependencyRevision, state, errorInfo, childRefs,
                optional Summary32[16³], meshRef, boundaryRefs

Summary32     = materialId:16, visualCoverage:8, childOccupancyMask:8

GpuPageEntry  = tagged u32
                EMPTY | UNIFORM_OPAQUE | RESIDENT(index) | UNAVAILABLE
GpuPageDesc   = worldKey/tag, generation, revision, occupancyOffset,
                meshOffset/count, flags, error parameters  [64 bytes budget]

Quad32        = current 24-byte quad payload + 8 bytes material/LOD metadata
EditNotice    = changed source blocks, old/new bounds, source revision
RenderJob     = dependency token, page key, priority, estimated cost
```

`Summary32` ist ein vorgeschlagenes Darstellungsformat. Der Bestand verwendet Material-IDs mit acht Bit; die 16 Bit im Vorschlag sind Reserve, keine erforderliche sofortige Änderung des Kerns. Der Acht-Bit-Füllwert ist eine visuelle Näherung und darf nicht in eine Mengenbilanz zurückfließen.

Eine Elternzelle bündelt 2 × 2 × 2 Kinder. Der Belegungsmaskenwert bleibt auch dann gesetzt, wenn eine sehr geringe Belegung beim Runden des Deckungswerts verschwände. Für Geometrie ist weder „irgendein Kind belegt“ noch „Mehrheit belegt“ universell richtig: Ersteres verdickt Äste und schließt Öffnungen, Letzteres löscht dünne Wände. Deshalb braucht der Datensatz zusätzlich seitenweise Formfehler- und Strukturinformationen, gegebenenfalls eine erzwungene Verfeinerung.

`UNAVAILABLE` ist ausdrücklich **nicht leer**. Es löst einen Rückfall auf einen verfügbaren, aktuellen Elternknoten aus, sofern dabei eine gültige gemeinsame Nachbarauswahl erhalten bleibt. Fehlt ein solcher Vorfahr, liegt ein Abdeckungsfehler vor. Auch vollständig belegte Seiten dürfen nur für binäre Lichtabfragen ohne Materialpayload auskommen; nach Freilegung müssen die richtigen Oberflächenmaterialien aus der Quelle verfügbar sein.

### 4.3 Weltverzeichnis und GPU-Cache

Auf CPU-Seite verwaltet ein Sparse-Baum oder eine Blockhierarchie die vorhandenen Renderseiten. Unveränderte Aggregate können persistent zusammen mit einem Generator-/Materialversionsschlüssel zwischengespeichert werden. Edits bleiben in der autoritativen Welt beziehungsweise ihrem Änderungsprotokoll.

Auf der GPU liegt je Stufe ein toroidal adressiertes Seitenraster. Es wird blockweise um die Kamera verschoben. Ein Weltkoordinaten-Tag und eine Generation verhindern, dass ein alter physischer Cacheplatz als neuer Weltblock gelesen wird. Beim Verschieben werden nur neue Streifen und deren tatsächliche Payloads bearbeitet.

Die sechs Stufen haben nominal folgende Bereiche:

| Stufe | Zellkante | Seitenkante bei 16³ Zellen | Nominaler Sichtbereich | Nutzabdeckung des Cachewürfels |
|---|---:|---:|---:|---:|
| L0 | 0,125 m | 2 m | 0 bis 64 m | 128 m |
| L1 | 0,25 m | 4 m | 64 bis 128 m | 256 m |
| L2 | 0,5 m | 8 m | 128 bis 256 m | 512 m |
| L3 | 1 m | 16 m | 256 bis 512 m | 1.024 m |
| L4 | 2 m | 32 m | 512 bis 1.024 m | 2.048 m |
| L5 | 4 m | 64 m | 1.024 bis 2.048 m | 4.096 m |

Dies sind **Cache- und Prioritätsbereiche, keine festen Umschaltabstände**. Verfeinerte Einzelbereiche dürfen außerhalb des nominalen Bereichs liegen und werden über das Sparse-Verzeichnis beziehungsweise einen Ausnahmepool adressiert. Sie verbrauchen dieselben begrenzten Seiten- und Meshbudgets; die Tabelle behauptet keine kostenlose Feinauflösung ferner Türme.

Das Nutzraster umfasst 64³ logische Seiten je Stufe. Vier zusätzliche Seiten an jeder Seite ergeben ein physisches Tabellenraster von 72³ und schützen gegen Rundung, Vorladen und kurze Kamerabewegungen. Für L0 wächst die physische Abdeckung dadurch von 128 auf 144 m. Der zusätzliche Rand ist keine Garantie gegen Teleports oder beliebige Fluggeschwindigkeiten.

Große Weltpositionen bleiben auf CPU-Seite ganzzahlig mit Sektorbezug. Die GPU erhält kamerarelative Koordinaten. Eine Verschiebung des Renderursprungs darf nicht die Simulationsposition oder persistente Identität ändern.

### 4.4 Auswahl nach Bildfehler

Für die Vorprüfung gilt bei vertikalem Blickwinkel \(\theta\), Bildhöhe \(H\), positiver Tiefe im Kameraraum \(d\) und geometrischem Fehler \(E\):

\[
e_\text{px} \approx \frac{H}{2\tan(\theta/2)}\frac{E}{d}.
\]

**Berechnet:** Bei 1.080 Pixeln und 60° vertikalem Blickwinkel beträgt der Faktor etwa 935,3. In einem Kilometer Tiefe auf der Blickachse projiziert eine bildparallele Zellkante von 0,125 m auf 0,117 Pixel, 1 m auf 0,935 Pixel, 2 m auf 1,871 Pixel und 4 m auf 3,741 Pixel. Die Pixelgröße einer Zelle ist dabei nicht automatisch der Fehler der daraus erzeugten Oberfläche. Für große oder randnahe Seiten muss die Prüfung die nächste positive Tiefe ihrer Bounds beziehungsweise deren vollständige Projektion mit Nahclip berücksichtigen; die euklidische Entfernung zum Seitenzentrum kann den Bildfehler unterschätzen.

Als Startregel:

- Verfeinern, sobald der geschätzte beziehungsweise konservativ begrenzte Formfehler über 1 Pixel liegt.
- Erst unter 0,7 Pixel wieder gröber werden; das vermeidet ständiges Umschalten am Grenzwert.
- Bei sichtbaren Portalen, dünnen Silhouetten, sehr kontrastreichen Materialgrenzen und frisch zerstörten Bereichen eine feinere Darstellung bevorzugen.
- Wenn kein belastbarer Formfehler vorliegt, die Seite nicht als garantiert unter einem Pixel einstufen.
- Wenn das Budget keine ausreichende Verfeinerung erlaubt und ein aktueller, gültiger gröberer Seitensatz verfügbar ist, auf diesen zurückfallen und `qualityDegraded` protokollieren.

**Grenze des Sechs-Stufen-Profils:** Bei überfüllter L5, Kaltstart, Teleport oder noch veralteten Vorfahren ist ein solcher Rückfall nicht garantiert. Dafür wird `coverageUnavailable` separat erfasst; das ist ein Abnahmefehler, keine erfolgreiche Qualitätsreduktion. Für einen produktiven Ausbau ohne solche Abdeckungslücken wäre zusätzlich eine vorab erzeugte gröbste Ersatzdarstellung mit eigenem Revisions- und Speicherbudget erforderlich. Sie ist in der vorliegenden Rechnung nicht als kostenlose siebte Stufe versteckt. Bei den ersten festgelegten Testszenen muss die grobe Basis vor Start des Sichtweitenversuchs geladen sein.

Ein reines Zellmaß liefert keine hinreichende Fehlergrenze für Topologie. Ein durch Aggregation geschlossener Tunnel kann eine große Fehlfläche erzeugen. Der erste Prototyp braucht daher konservative Sonderregeln und Bildvergleiche; ein mathematisch abgesicherter Formfehler für jede beliebige zerstörte Welt ist ein eigener Entwicklungsgegenstand.

### 4.5 Übergänge mit harten Würfelkanten

**Räumliche Naht und zeitlicher Wechsel sind zwei verschiedene Probleme.**

Für die räumliche Naht schlage ich eine klar definierte Oberfläche des zusammengesetzten feinen/groben Volumens vor:

1. Benachbarte Blätter der sichtbaren Hierarchie unterscheiden sich zunächst um höchstens eine Stufe, einschließlich relevanter Kanten- und Ecknachbarn; auch ein Speicher-Fallback darf nur einen gemeinsam gültigen Seitensatz veröffentlichen und muss nötigenfalls Nachbarn mitvergröbern.
2. Beide Seiten verwenden dieselbe ganzzahlige Welt-Grenzebene und dieselbe feinere Unterteilung dieser Ebene.
3. Die normalen Mesher lassen diese Besitzebene aus; ein gemeinsamer Nahtmesher erzeugt sie genau einmal.
4. Pro Teilfläche wird nur dann eine Oberfläche erzeugt, wenn genau eine Seite belegt ist; Material und Normale stammen von der belegten Seite.
5. Unterschiedliche opake Materialien auf zwei belegten Seiten erzeugen keine Innenfläche; lange Greedy-Kanten müssen mit den Grenzunterteilungen verträglich sein.

Diese Regel vermeidet offene Spalten im **gewählten hybriden Volumen**. Sie beseitigt weder einen groben Absatz noch ein zugemauertes Portal. Eine feinere Portal-Ausnahme muss deshalb auch die dahinterliegenden beziehungsweise angrenzenden Seiten umfassen. Pauschale Skirts sind dafür ungeeignet, weil sie Öffnungen verdecken können.

Für den zeitlichen Wechsel bleiben alte und neue LOD kurz gleichzeitig resident, mit derselben Quellrevision. Ein gemeinsamer Dither-Schwellwert im Bildschirmraum wählt pro Sample genau eine Variante. Der Test muss vor wirksamer Tiefenschreibung geschehen und in Tiefenpass, G-Buffer und Bewegungsdaten gleich ausfallen. Nahtflächen und angrenzende Wechselbereiche gehören zur selben Übergangsgruppe. Als zu prüfender Startwert eignen sich 6 bis 12 Bilder, abhängig von Bewegung und Bildrate.

**Grenze:** Wo die Silhouetten verschieden sind, zeigt das Muster zeitweise den Hintergrund. Ohne geeignete zeitliche Rekonstruktion kann es rauschen, mit ihr kann es nachziehen. Der heutige Licht-History-Pfad ist noch keine vollständige Geometrie-TAA. Deshalb erst Naht und Hysterese korrekt bauen, dann Dithering separat beurteilen; „ohne sichtbaren Sprung“ bleibt ein Bildabnahmekriterium.

POP-Geomorphing nach Lysenko ist ein sinnvoller Gegenversuch. Es verändert jedoch zwischen den Endzuständen Eckpositionen und kann bei ortsabhängigen Gewichten vom streng rasterfesten Erscheinungsbild abweichen. Transvoxel behandelt wiederum triangulierte Isoflächen nach Marching Cubes, nicht unmittelbar Hestias freiliegende Würfelseiten. Beide Verfahren sind deshalb keine austauschbaren fertigen Nahtmodule. [Q06], [Q07]

## 5. Licht und Schatten über einen Kilometer

### 5.1 Direktes Sonnenlicht

**Vorschlag:** Drei stabilisierte Sonnen-Schattenkaskaden mit zunächst 2.048² Tiefenwerten, Empfängerbereichen bis ungefähr 128, 512 und 2.048 m, einschließlich überlappender Übergangszonen. Die Auswahl der Kaskade richtet sich nach dem Empfänger. Das zugrunde liegende CSM-Verfahren und die Behandlung von Übergangsbändern sind dokumentiert. [Q23]

Die Schattenwerfer werden im **Lichtraum** ausgewählt, auch außerhalb des Kamerafrustums. Ihr Geometrie-LOD richtet sich nach dem Fehler in Schattenkarten-Texeln. Ein weit entfernter Turm kann einen großen Schatten auf einen nahen Boden werfen; seine Entfernung zur Kamera darf ihn nicht automatisch als Schattenwerfer aussortieren.

Den vorhandenen DDA-Pfad zunächst für lokale Kontaktschatten und AO erhalten. Für den neuen Aufbau sind kurze zusätzliche Sonnenabfragen, beispielsweise 8 bis 16 m, zu testen. Ihre gültige Strecke endet spätestens am tatsächlichen Austritt aus dem residenten Volumen. Ein Miss außerhalb dieser Daten ist kein Beweis für freie Sicht zur Sonne.

Für binäre Sonnenverdeckung genügt die logische Vereinigung der Verdeckungen aus CSM und lokalem DDA. Zwei unabhängig weichgefilterte Resultate blind zu multiplizieren kann den gleichen Schatten unnötig abdunkeln. Bias und Übergang zur exakten Nahverdeckung gehören in einen eigenen Vergleichstest.

### 5.2 AO und indirekter Anteil

Der lokale AO-Radius bleibt zunächst bei 1,5 m. In der Ferne wird dieser kleinräumige Bereich durch wenige Bildpunkte repräsentiert, deshalb muss dort nicht jeder sichtbare Pixel weiterhin vier feine Suchläufe auslösen.

Als erste Fernstufe empfehle ich **Himmelsverdeckungs-Probes**, keine behauptete vollständige GI: sechs grobe Richtungswerte, Gültigkeit und Aktualisierungszustand in acht Byte je Probe. Je LOD sind 64³ Probes mit Rasterabständen von 2, 4, 8, 16, 32 und 64 m ein möglicher Start. Diese liefern einen günstigen Umgebungsanteil mit sichtbaren Formnormalen und aktuellen Himmelsfarben.

Die Probes dürfen nicht ungeprüft durch dünne Wände interpolieren. In problematischen Zellen lieber einen lokalen AO-Wert oder einen konservativen Umgebungswert verwenden. Nach Zerstörung wird zuerst die direkte Verdeckung korrigiert; eine weichere Umgebungsapproximation kann zeitlich geglättet werden, muss aber eine messbare Altersgrenze besitzen.

Für spätere echte GI können Lichtkaskaden oder DDGI-Probes untersucht werden. Q-Games zeigt die Trennung zwischen groben, zeitlich verteilten Lichtdaten und hochaufgelösten Material-/Normaldaten. Das begründet die Architekturentscheidung, liefert jedoch keine übertragbare Millisekundenzahl für eure GPUs. [Q08]

### 5.3 Drei Fälle, die häufig übersehen werden

- **Tiefe Sonne:** Ein 100 m hoher Werfer erzeugt bei 5° Sonnenhöhe rechnerisch etwa 1.143 m Schattenlänge; ein 1 km hoher Berg etwa 11,4 km. Eine Sichtweite von 2 km legt deshalb die nötige Schattenwerfer-Reichweite nicht vollständig fest.
- **Bewegtes Fragment:** Sein lokales Voxelgitter bleibt instanziert; es wird nicht bei jeder Poseänderung in alle Welt-LOD-Stufen gerastert. Alte und neue Bounds invalidieren aber Schatten und lokale Historie.
- **Abriss eines Werfers:** Nicht nur dessen Block, sondern auch sein projizierter Schattenbereich wird ungültig. Für den ersten Stand darf die gesamte betroffene Schattenkaskade neu gerendert werden; komplizierte Schattenkachel-Caches sind eine spätere Optimierung.

Sehr ferne Bergverdeckung kann später aus einem groben Horizont-/Höhenfeld stammen, sofern dessen Grenzen ausdrücklich akzeptiert werden. Offene Raumstationen, große Bögen oder schwebende Inseln verlangen auch dort 3D-Ausnahmen.

## 6. Aktualisierung nach einer Zerstörung

### 6.1 Versionen statt globaler Neuaufbau

Ein Edit erzeugt eine Liste geänderter Basisblöcke sowie alte und neue Bounds. Daraus werden nur die betroffenen Elternzellen, Meshes, Nähte und Lichtregionen abgeleitet. Mehrere Edits derselben Seite werden zusammengeführt.

Ein globaler Zähler allein reicht nicht: Eine Änderung am anderen Ende der Welt darf nicht jeden fertigen Meshjob entwerten. Jede Seite benötigt eine Versionsmarke ihrer tatsächlichen Abhängigkeiten, beispielsweise eine durchgereichte lokale Revisionsnummer beziehungsweise einen deterministischen Abhängigkeitsschlüssel. Ein verspätetes Ergebnis darf erst nach Vergleich dieser Marke veröffentlicht werden.

```text
on_source_commit(edit):
    update_authoritative_source(edit)
    dirty = changed_leaf_blocks(edit)
    mark_mesh_and_boundary_dependencies(dirty)

    for level in [1, 2, 3, 4, 5]:
        parents = deduplicated_affected_parent_cells(dirty)
        reduce_from_valid_children_or_persistent_summaries(parents)
        mark_render_pages_and_neighbors(parents)
        dirty = parents

    invalidate_old_and_new_shadow_caster_bounds(edit)
    invalidate_affected_AO_and_reprojection_history(edit)
    invalidate_previous_occlusion_culling_in_affected_view_regions(edit)
    enqueue_visible_changed_pages_before_prefetch()

prepare_render_batch(budget):
    while budget_remaining():
        job = take_highest_priority_job_or_continuation()
        result = advance_build(job.snapshot, bounded_work_quantum)
        if result.is_incomplete:
            requeue_continuation(job)
            continue
        if dependency_token_is_current(result):
            stage_GPU_upload(result)
        else:
            discard_or_reschedule(result)

publish_ready_group():
    require_current_dependencies_and_balanced_neighbor_selection()
    require_GPU_upload_order_is_complete()
    switch_page_mapping_and_draw_selection_at_frame_boundary()
    retire_old_allocations_after_last_GPU_use()
```

Fehlende Geschwister dürfen bei der Aggregation niemals als leer behandelt werden. Für den Fernbereich braucht ihr gespeicherte Aggregate oder gezielte Nachlieferung. Die GPU-Pagetabelle, ihre Deskriptoren und der ausgewählte Meshsatz müssen zusammenpassen; Ressourcen dürfen erst nach ihrem letzten GPU-Einsatz wiederverwendet werden. Große Jobs müssen fortsetzbar sein, damit eine Aufgabe oberhalb des gesamten Worker-Kontingents nicht dauerhaft die Warteschlange blockiert. Auch das Vorfahren-Update im Pseudocode muss budgetiert fortsetzbar sein; es darf nicht unbeschränkt im Simulationsschritt laufen.

### 6.2 Die Zwei-Bilder-Vorgabe ist eine harte offene Stelle

Der ExecPlan fordert Änderungen in höchstens zwei Bildern. Ein allgemeines Verfahren mit begrenzter Rechenzeit garantiert dies für eine beliebig große Explosion nicht automatisch.

Für den ersten Ausbau sollten sichtbare Geometrieänderungen und direkt betroffene Sonnenschatten oberste Priorität erhalten. Abgrenzbare kleine Edits können innerhalb des Budgets vollständig aufbereitet werden. Bei einem großen Einsturz braucht der Renderer entweder eine ausreichend schnelle sofortige lokale Korrekturdarstellung oder er verfehlt die Vorgabe. Ein kleiner, begrenzter Voxel-Raymarch-Patch wäre eine mögliche spätere Korrekturdarstellung, müsste aber einschließlich seiner Maskierung gegen alte grobe Meshes entwickelt und gemessen werden.

Es wäre fachlich falsch, ohne Abstimmung stattdessen mehrere hundert Millisekunden veraltete Ferngeometrie als erfüllt zu melden. Bis zum Nachweis müssen `sourceRevision`, `visibleGeometryRevision`, `shadowRevision` und die tatsächliche Bildlatenz getrennt protokolliert werden. Ein LOD-Übergang darf verschiedene Darstellungen **derselben** Weltversion überblenden; ein abgerissener Turm darf dadurch nicht künstlich weiterleben.

### 6.3 Aufwand je Änderung

Mit \(k\) geänderten Basisblöcken, \(m\) geänderten Basiszellen, \(L\) Stufen und \(q\) neu erzeugten Quads:

| Arbeit | Erwartete Größenordnung | Wichtige Einschränkung |
|---|---|---|
| Basisdaten lesen/aktualisieren | \(O(k\cdot16^3)\) bei vollständigen Blockänderungen | Kleinere Zell-Deltas können billiger sein |
| Elternaggregate aktualisieren | Pro geänderter Zelle höchstens ein Vorfahr je Stufe, also \(O(mL)\) | Batchweise Zusammenfassung reduziert Wiederholungen |
| Meshes und Nähte bauen | Betroffene Seitenvolumen plus \(O(q)\) Ausgabe | Oberfläche und Materialwechsel bestimmen den Aufwand |
| Upload | Proportional zu geänderten Belegungsdaten, Quads und Deskriptoren | Viele winzige Transfers bündeln |
| Schatten | Betroffene Kaskaden oder Lichtkacheln neu rendern | Kann weit über den lokalen Editbereich hinausreichen |

**Berechnetes Beispiel:** 32 vollständig geänderte Basisblöcke enthalten 131.072 Zellen. Bei bereits vorliegenden Geschwisteraggregaten, blockweise zusammengefassten Elternzellen und vor der Deduplizierung zwischen Basisblöcken entstehen höchstens `32 × (512 + 64 + 8 + 1 + 1) = 18.752` betroffene Elternzellen über L1 bis L5. Das ist ein Mengenmaß für Aggregation, kein Zeitwert und keine Obergrenze für Remeshing, Nahtausgabe oder Schatten.

Ruhende Trümmer, die der Kern ins Raster zurückführt, laufen durch genau diesen Änderungsweg. Noch bewegte Trümmer behalten ihre lokalen Darstellungsdaten und nur ihre Transformationsupdates.

## 7. Speicherrechnung

**Alle Werte sind berechnete Nutzdaten beziehungsweise vorgeschlagene Reserven.** Ein MiB sind 1.048.576 Byte. Treiberinterne Allokationen, Browserprozesse und herstellerspezifische Texturbelegung können den tatsächlichen Verbrauch erhöhen.

### 7.1 Was pro Seite tatsächlich auf der GPU liegt

Der Vorschlag hält dort nicht dauerhaft vier Byte Material-/Aggregatdaten für jede logische Zelle. Der GPU-Geometriepfad liest bereits erzeugte Quads mit Materialreferenzen. Die Voxelstruktur dient den lokalen Belegungsabfragen.

```text
Belegung eines 16³-Blocks:                       512 Byte
Belegungsmips 8³, 4³, 2³, 1³, auf u32 gerundet:  80 Byte
Seitendeskriptor, budgetiert:                     64 Byte
Summe je residenter Belegungsseite:             656 Byte

Zwei Seitentabellen je Stufe:
72³ Einträge × 4 Byte × 2 = 2.985.984 Byte = 2,847656 MiB

Optionale Himmelsprobes je Stufe:
64³ × 8 Byte × 2 Versionen = 4 MiB
```

Die 64-Byte-Deskriptorreserve ist kein bereits festgelegtes Rust-/WGSL-ABI. Sollte dessen tatsächliches Layout größer werden, muss die Rechnung angepasst werden. Die beiden Seitentabellen werden über Deltas konsistent gehalten; ihr Vorhandensein verlangt keine vollständige Tabellenkopie pro Bild.

### 7.2 Budget je Stufe

| Stufe | Maximal residente Payload-Seiten | Belegung einschließlich Deskriptoren | Zwei Seitentabellen | Quadcache, 32 Byte/Quad | Optionale Probes, doppelt | Summe |
|---|---:|---:|---:|---:|---:|---:|
| L0 | 8.192 | 5,125 MiB | 2,848 MiB | 32 MiB | 4 MiB | **43,973 MiB** |
| L1 | 4.096 | 2,563 MiB | 2,848 MiB | 24 MiB | 4 MiB | **33,410 MiB** |
| L2 | 4.096 | 2,563 MiB | 2,848 MiB | 16 MiB | 4 MiB | **25,410 MiB** |
| L3 | 4.096 | 2,563 MiB | 2,848 MiB | 12 MiB | 4 MiB | **21,410 MiB** |
| L4 | 4.096 | 2,563 MiB | 2,848 MiB | 8 MiB | 4 MiB | **17,410 MiB** |
| L5 | 4.096 | 2,563 MiB | 2,848 MiB | 6 MiB | 4 MiB | **15,410 MiB** |
| **Summe** | **28.672** | **17,938 MiB** | **17,086 MiB** | **98 MiB** | **24 MiB** | **157,023 MiB** |

Die Quadbudgets enthalten zusammen maximal 3.211.264 residente Quads. Das ist **kein** Ziel, diese alle pro Bild zu zeichnen. Ein anfängliches sichtbares Arbeitsziel von beispielsweise 200.000 bis 600.000 Quads muss separat vermessen werden. Nahtmeshes, feine Ausnahmen und temporär alte LOD-Meshes benötigen ebenfalls Platz.

Die Seitenzahlen sind plausibel für oberflächenbetonte Szenen, aber keine Garantie für beliebige Geometrie: Eine horizontale Fläche schneidet im L0-Nutzquadrat bereits 64² = 4.096 Seiten. Eine entsprechende grobe quadratische Ringfläche umfasst 64² minus 32² = 3.072 Seiten. Mehrere Höhlenlagen, viele senkrechte Flächen und Bewuchs können die Budgets überschreiten. Vollständig belegte oder leere Innenräume sind kompakt markierbar; jede zusätzliche gemischte Oberfläche kostet dagegen Seiten.

### 7.3 Gesamtbudget bei 1080p

| Bestandteil | Budget |
|---|---:|
| Sechs Stufen einschließlich optionaler Probes | 157,02 MiB |
| Zusätzliche alte Meshversionen, Nähte und feinere Ausnahmen | 32 MiB |
| Bewegte Körper: Geometrie, Belegung und Metadaten | 24 MiB |
| Bildpuffer des vorhandenen Renderers, nominal | 118,65 MiB |
| Drei Sonnen-Schattenkarten 2.048² × 4 Byte | 48 MiB |
| Upload-/Arbeitsreserve | 32 MiB |
| Bewuchs-Assets und Instanzen, Reserve | 32 MiB |
| Wasser/Wetter, Reserve | 32 MiB |
| Zusätzliche Präsentationsziele, Reserve | 16 MiB |
| **Gesamt** | **491,68 MiB** |

Die vorhandenen Bildpuffer ergeben sich aus `renderer.ts:34` und `:48`: zweimal Position mit 16 Byte/Pixel, zweimal Normale mit 8 Byte/Pixel, zweimal Licht in halber Breite und Höhe mit 16 Byte/Pixel, dazu nominell vier Byte Tiefe. Das sind ungefähr 60 Byte pro Vollauflösungspixel beziehungsweise 118,65 MiB. Bei `depth24plus` ist die tatsächliche physische Speicherbelegung implementationsabhängig.

Das ist eine relevante bestehende Kostenstelle. Eine spätere Rekonstruktion der Position aus Tiefe und kompaktere Normal-/Lichtformate könnten Speicher und Bandbreite senken. Diese Einsparung ist hier bewusst noch nicht in das Budget eingerechnet.

Die Reserven für Trümmer, Bewuchs und Wasser sind Annahmen, keine anhand fertiger Assets berechneten Obergrenzen. Ebenso kann der zusätzliche Bedarf an Schattenwerferdaten außerhalb des Sichtwürfels die Cachebudgets unter Druck setzen. Der erste belastbare Zielwert lautet daher **ungefähr 0,5 GiB verwaltete GPU-Nutzdaten**, mit Telemetrie und explizitem Überlaufverhalten.

### 7.4 CPU-/WASM-Speicher und Erweiterung

Würden alle 28.672 zugelassenen Seiten ihren kompletten `Summary32`-Inhalt gleichzeitig auf CPU-Seite halten, ergäbe das:

```text
28.672 × 16³ × 4 Byte = 448 MiB
L0: 128 MiB; L1 bis L5: je 64 MiB
```

Das betrifft **nur die zugelassenen Payload-Seiten**, nicht sechs vollständig dichte Clipmapvolumen. Allein sechs dichte Nutzraster mit jeweils 1.024³ Zellen zu vier Byte würden 24 GiB benötigen. Das wäre für diesen Plan ungeeignet.

Die 448 MiB lassen sich durch Wiederverwendung der L0-Quelle, Palette/RLE und Verwerfen bereits vermeshter ferner Payloads verringern. Dazu kommen weiterhin autoritative Welt, Rapier, Assets und temporäre Jobs. CPU- und GPU-Speicher sind getrennt zu erfassen; bei einer integrierten GPU belasten sie letztlich denselben physischen Arbeitsspeicher.

Eine zusätzliche L6 mit 8-m-Zellen und 4.096 m nominalem Sichtradius würde bei 4.096 Payload-Seiten, 4 MiB Quadcache und denselben übrigen Ansätzen **13,41 MiB GPU-Cache** hinzufügen, optional 64 MiB unkomprimierte CPU-Aggregate. Mehr Sichtweite bleibt aber nur dann günstig, wenn genug Details entfallen dürfen; sie garantiert keine gleichbleibende Silhouettenqualität.

### 7.5 WebGPU-Grenzen berücksichtigen

Die aktuelle Spezifikation nennt für die normalen Standardlimits unter anderem 128 MiB pro Storage-Buffer-Bindung und 256 MiB maximale Buffergröße. Adapter und Gerät müssen vor Allokationen abgefragt werden; mehr verfügbares Gesamt-VRAM bedeutet nicht automatisch größere erlaubte Einzelressourcen. [Q24]

Deshalb Daten in überschaubare Pools teilen, Tabellen nach Möglichkeit zusammenfassen und nicht jede LOD-Stufe als zusätzliche Storage-Bindung behandeln. Das Budget lässt sich mit wenigen gepackten Buffern und Texturen abbilden. Es setzt keine Sparse-Texture-Residency, Hardware-Raytracing, Meshshader oder unbeschränkte Bindless-Ressourcen voraus.

## 8. Rechenzeit: belastbare Grenzen und zu messende Ziele

Eine seriöse Millisekundenprognose benötigt Szenengeometrie, Materialwechsel, Sichtbarkeit, Browser-/Treiberstand und den tatsächlichen Updatepfad. Literaturzahlen anderer Renderer sind dafür keine Kalibrierung. Die folgende Tabelle ist **ein Versuchsbudget**, keine behauptete Laptopmessung.

| Arbeit | Startbudget beziehungsweise Ziel | Begründung und Prüfung |
|---|---|---|
| Hauptthread: Auswahl und Einreichen | etwa 0,2 bis 0,8 ms/Bild | Jobs und Transfers bündeln; keine vollständige Fern-Mesherzeugung hier |
| Aufbereitungsworker | zunächst 1 bis 2 ms Arbeitskontingent je Renderintervall | Getrennt vom Simulationsschritt; Rückstand und Edit-Latenz messen |
| GPU-Sichtauswahl und Listenaufbau | etwa 0,1 bis 0,5 ms/Bild | Erst Frustum, später konservatives Occlusion Culling |
| Rasterisierung sichtbarer Gelände-/Objektflächen | etwa 1,5 bis 3,5 ms/Bild | Stark abhängig von Quadzahl, Überzeichnung, Materialaufteilung und Auflösung |
| Lokales Licht einschließlich Komposition | Ziel zunächst 1 bis 3,5 ms/Bild | Bestandswerte geben nur eine Orientierung, keine Fernsichtprognose |
| Sonnen-Schattenkaskaden | etwa 0,5 bis 2,5 ms/Bild im Mittel | Gleichzeitige Aktualisierung aller Kaskaden kann deutlich teurer sein |
| Probe-/Cachepflege | etwa 0,2 bis 0,8 ms/Bild amortisiert | Striktes Kontingent, räumliche Invalidierung, sichtbares Alter messen |

Die GPU-Positionen ergeben als angesetzte Spanne ungefähr **3,3 bis 10,8 ms**, zuzüglich Wasser, Wetter, dichter Vegetation und anderer noch nicht gemessener Effekte. Die Obergrenze ist deshalb kein vollständiges 60-fps-Versprechen. Seltene Spitzen werden nicht durch den Durchschnitt legitimiert.

Ein unveränderter Blick auf eine bereits geladene Welt soll nahezu keine Aggregat- oder Meshingarbeit verursachen. Kosten entstehen hauptsächlich durch neue Sichtbereiche, Edits, bewegte Instanzen und Lichtänderungen. Bei 60 Bildern/s sind selbst 1 MiB Upload pro Bild bereits 60 MiB/s; entscheidend sind daneben Transferanzahl, Kopien und Synchronisation.

Ein Cache-Scroll um eine Seite betrifft an einer Achse zunächst 72² = 5.184 Tabellenplätze statt 72³. Wie viele reale Payloads daraus entstehen, hängt von der Geometrie ab. Teleports sind ein anderer Lastfall: Die grobe Basis für den neuen Sichtbereich muss zuerst geladen werden, danach folgen feinere Seiten. War sie nicht vorbereitet, gehört die entstehende Lücke beziehungsweise Ladezeit als `coverageUnavailable` in die Messung.

**Der Simulationsengpass bleibt eigenständig.** Dieser Aufbau reduziert keine Rapier-Kontakte zwischen 270 Fragmenten. Er verhindert lediglich, dass eine größere Sichtweite zwangsläufig auch mehr aktive Physik, voll aufgelöste Voxellichtabfragen und Hauptthread-Meshing erzeugt.

## 9. Risiken, offene Fragen und Abnahme

### 9.1 Priorisierte Risiken

| Priorität | Risiko | Konsequenz / Gegenmaßnahme |
|---|---|---|
| **1** | Grobe Stufe verschließt Öffnungen oder löscht dünne Struktur | Formfehler und Strukturregeln; feine Ausnahmen über Seitengrenzen hinweg; Portaltest gegen Referenz |
| **1** | Zwei-Bilder-Ziel bei großem Bruch nicht erreichbar | Sichtbare Edits priorisieren; end-to-end messen; keine stillschweigende Verlängerung der Vorgabe |
| **1** | Alte Elternseite oder verspäteter Job überschreibt neue Welt | Abhängigkeitsrevisionen, gültige Fallbacks, konsistente Veröffentlichung |
| **1** | Keine aktuelle gröbste Darstellung bei L5-Überlauf oder Teleport | Vorbereitete grobe Basis; Abdeckungsfehler ausdrücklich zählen; zusätzlicher garantierter Root-Proxy benötigt einen eigenen Entwurf und Budget |
| **1** | Schattenphantome nach Abriss | Alte/neue Werferbounds und projizierten Schatten invalidieren, auch außerhalb des Bildes |
| **2** | Budget reicht in Höhlen, Städten oder dichtem Bewuchs nicht | Explizite Kapazitäten, Instanzen, Parent-Fallback und Qualitätszähler; keine Gleichsetzung von „sparse“ mit „klein“ |
| **2** | Nähte sind formal geschlossen, zeigen aber Absätze oder Flimmern | Räumlichen Nahtfehler und zeitlichen LOD-Fehler getrennt messen |
| **2** | Alte Occlusion-Culling-Daten verdecken frisch freigelegte Welt | Betroffene Regionen nach Edit vorübergehend sichtbar behandeln und Tiefenhierarchie erneuern |
| **2** | Probes lecken durch dünne Wände | Sichtbarkeits-/Gültigkeitsprüfung, lokaler Fallback, keine unbedingte trilineare Mischung |
| **2** | Kamerafahrt erzeugt mehr Daten als der Worker liefert | Vorladen nach Geschwindigkeit, gröbste Abdeckung zuerst, Rückstand und Elternnutzung protokollieren |
| **3** | Materialmischung erzeugt Farbwechsel trotz stabiler Form | Materialwahl und Coverage ebenfalls zeitlich/visuell prüfen; bei Greedy Merge keine fremden Materialgrenzen verschlucken |

### 9.2 Offene Entscheidungen

1. **Was bedeutet „kein sichtbarer Sprung“ genau?** Empfohlen ist eine definierte Pixel-/Sequenzabnahme bei 1080p und festgelegtem FOV. Eine uneingeschränkte Garantie bei jedem Zoom und jeder Bildschirmauflösung ist mit festen Speicherbudgets nicht belastbar.
2. **Wie strikt ist der Würfel-Look während eines Übergangs?** Dithering erhält diskrete Endgeometrien, kann aber rauschen; Geomorphing bewegt die Form. Für den vorgeschlagenen Standard bleiben die Würfelgeometrien diskret.
3. **Welche Höhen und Geschwindigkeiten muss Phase 3 zeigen?** Spaziergang, schneller Flug und Blick von hoch über dem Wald unterscheiden sich stark in Arbeitsmenge und Sichtbarkeit.
4. **Welche Schattenreichweite gilt bei tief stehender Sonne?** Dafür sind Maximalhöhe der Welt und die erlaubte Fernapproximation entscheidend.
5. **Wie viele gleichzeitig sichtbare Ausnahmebereiche sind nötig?** Türme, Brücken, Höhlenportale und Bäume können das geplante Feinbudget aufbrauchen.
6. **Welcher Browser-/GPU-Speicherrahmen ist Mindestziel?** Das vorgeschlagene 0,5-GiB-Profil ist ein Startpunkt; tatsächlicher Gesamtverbrauch auf der Arc muss separat erfasst werden.

Diese Fragen verhindern die Recherche nicht. Die im Bericht verwendeten Annahmen sind ausdrücklich meine Startkonfiguration, keine bereits vom Projekt freigegebenen Qualitätsabsenkungen.

### 9.3 Sinnvolle Reihenfolge der Versuche

**Versuch A: Geometrie ohne neues Licht.** Ein Kilometer Terrassen, senkrechte Wände, Torbogen und schlanker Turm; zwei angrenzende Stufen; Quellrevision, Naht und Hysterese prüfen. Danach auf sechs Stufen und zwei Kilometer erweitern. Ein reines Höhenfeld dient als günstige Kontrollvariante, nicht als Referenzwahrheit für Höhlen.

**Versuch B: Bewegung und LOD-Übergang.** Langsame Fahrt über jede Grenze, schneller Flug, abrupte Drehung, Teleport und Zoom. Dithering gegen harten Wechsel mit Hysterese vergleichen. POP-Geomorphing nur als getrennte Variante. Einzelbilder allein reichen für sichtbares Springen nicht aus.

**Versuch C: Fernschatten und Abriss.** Einen 100 m hohen Turm mit 900 m horizontalem Abstand zum nahen Empfänger bei 5° Sonnenhöhe zerstören, mit passend ausgerichteter Schattenrichtung auf ebenem Boden; denselben Versuch mit dem Turm außerhalb des Kamerabildes wiederholen. Bei 20° und 60° beträgt seine Schattenlänge nur ungefähr 275 beziehungsweise 58 m, sodass derselbe nahe Empfänger als Negativkontrolle unbeschattet bleiben muss. Danach einen Höhleneingang öffnen und prüfen, ob Geometrie, Schatten, AO und Occlusion Culling aktualisieren.

**Versuch D: Dichte und Speichergrenzen.** Wald mit vielen Instanzen, mehrere Höhlenlagen, Stadtfassaden mit vielen Materialien und ein künstliches Schachbrettvolumen. Die letzte Szene soll Überlastregeln auslösen und ist kein realistischer Performancebenchmark. Wichtig sind kontrollierte Degradation und keine Abstürze; fehlende Abdeckung ist ein ausdrücklicher Fehler und darf nicht als gültiger Fallback gezählt werden.

Anschließend folgen die drei im ExecPlan vorgesehenen Integrationsszenen **Lagune, Waldinsel und Plateau** mit Vergleich zu den Zielbildern. Die isolierten Techniktests ersetzen diese Abnahme nicht.

### 9.4 Playwright und Messgrößen

Die Szenen können deterministisch über den bestehenden Engine-V2-Harness gestartet und per Playwright bedient werden. Jeder Lauf muss den tatsächlichen GPU-Adapter melden; ein erfolgreicher SwiftShader-Lauf ersetzt keine Messung auf RTX beziehungsweise Arc.

Erfassen:

- CPU- und GPU-p50/p95/p99, längste Einzelbilder und Simulationsschrittzeit;
- pro Stufe residente Seiten, Quads, angeforderte Seiten, Fallbacks und Qualitätsverletzungen;
- Uploadbytes und Transferanzahl je Bild, Warteschlangenalter und verworfene veraltete Jobs;
- Commit bis eingereichte und tatsächlich präsentierte Geometrie-/Schattenrevision;
- Übergangsvideos oder Bildfolgen sowie Silhouetten-/Tiefenvergleich zur feinen Referenz;
- helle Nahtpixel, falsche Portalverdeckung und fortbestehende Schatten nach Edit;
- Peak-Speicher bei Bewegung, Explosion und doppelter Übergangsresidenthaltung.

GPU-Zeitmessung verwendet das optionale `timestamp-query`-Feature, soweit verfügbar. Das ersetzt keine Messung der Präsentationslatenz. Auch `onSubmittedWorkDone` beweist keine Anzeige auf dem Bildschirm. Für die Zwei-Bilder-Abnahme gehört ein sichtbarer Revisionsmarker in dasselbe Ausgabebild und wird mit der präsentierten Bildfolge beziehungsweise vorhandenem Compositor-Feedback korreliert. Ein Render-Readback belegt den Bildinhalt, aber nicht allein die physische Ausgabe. Der vorhandene Bericht über ein oder zwei eingereihte Bilder zeigt bereits, warum GPU-Einreichung und sichtbares Ergebnis getrennt werden müssen. [Q24]

## 10. Quellen und Einordnung

Alle Webquellen wurden am 30. November 2026 geprüft. Primärquellen sind Forschungsarbeiten, Originalcode, Herstellerangaben oder Aussagen der jeweiligen Entwickler. Eine Demo ist als Selbstauskunft eingeordnet, nicht als unabhängig reproduzierter Benchmark.

| Kennung | Quelle | Verwendet für |
|---|---|---|
| Q01 | [Losasso / Hoppe: Geometry clipmaps, SIGGRAPH 2004], [Q01] | Verschachtelte Höhenraster, inkrementelle Aktualisierung |
| Q02 | [Laine / Karras: Efficient Sparse Voxel Octrees, 2010], [Q02] | Kompakte SVO-Darstellung und GPU-Traversierung |
| Q03 | [Kämpe et al.: High Resolution Sparse Voxel DAGs, 2013], [Q03] | Gemeinsam gespeicherte identische Teilbäume |
| Q04 | [Molenaar / Eisemann: Editing Compact Voxel Representations on the GPU, 2024, PDF], [Q04] | Dynamische GPU-Änderungen an DAGs |
| Q05 | [Crassin et al.: GigaVoxels, 2009], [Q05] | Sicht-/strahlabhängiges Streaming und Auflösungswahl |
| Q06 | [Mikola Lysenko: A level of detail method for blocky voxels, 2018], [Q06] | POP-artige Mesh-LOD, Geomorphing, Nahtbehandlung |
| Q07 | [Eric Lengyel: The Transvoxel Algorithm], [Q07] | Übergangszellen für Marching-Cubes-Isoflächen |
| Q08 | [James McLaren, Q-Games: Cascaded voxel cone tracing in The Tomorrow Children, 2016], [Q08] | Eigenständige Lichtkaskaden, zeitlich verteilte Aktualisierung |
| Q09 | [Distant Horizons: IDhApiTerrainDataRepo], [Q09] | Säulenlisten und horizontale Detailstufen |
| Q10 | [Distant Horizons API 2.0.0: offizieller Changelog], [Q10] | Getrennte Block-/Himmelslichtwerte |
| Q11 | [Distant Horizons Core: Merge Request 83], [Q11] | Luftintervalle, obere/untere Flächen, Greedy Meshing und Updatequeues |
| Q12 | [Distant Horizons 2.3.0: offizieller Changelog], [Q12] | Nah/Fern-Fading, Quadtree- und Updatepriorisierung |
| Q13 | [Keen Games: Enshrouded 1.0-Changelog, 14.10.2026], [Q13] | Fernes Brick Rendering, Beleuchtungsverbesserungen |
| Q14 | [Jakub Kolesik / GPC 2024: Realtime Global Illumination in Enshrouded], [Q14] | Eigene SDF-Strahlen anstelle des früheren Vulkan-RT-Ansatzes |
| Q15 | [Dennis Gustafsson: From screen space to voxel space, 17.10.2018], [Q15] | Schattenvolumen, Belegungsmips, lokale Updates |
| Q16 | [GDC-Interview mit Dennis Gustafsson: What powers Teardown's voxels], [Q16] | Lokale Objektgitter und primäres Bounding-Box-Raymarching; verwendet werden seine technischen Aussagen |
| Q17 | [Dennis Gustafsson: Year summary, 29.12.2024], [Q17] | Abgrenzung der neuen Hardware-RT-Engine von Teardown |
| Q18 | [John Lin: Crystal Islands Experiment, 2021], [Q18] | Vom Autor genannte Weltauflösung, LOD und Beleuchtung |
| Q19 | [John Lin: The Perfect Voxel Engine], [Q19] | Aufgabenspezifische Datenformate, Grenzen der Übertragbarkeit |
| Q20 | [Gabe Rundlett: GVOX Engine, geprüfter Commit], [Q20] | Öffentlicher Implementierungsstand |
| Q21 | [Simon Ekström: January 2026], [Q21] | Konkrete Verbindung aus Bricks, GPU-Baum, Clipmaps und Resident-Fallback; Änderungen dort auf LOD 0 begrenzt |
| Q22 | [Douglas Dwyer: Octo Releasearchiv], [Q22] | WebGPU/WASM, LOD und Versionswechsel zwischen Meshing und Raymarching |
| Q23 | [Microsoft: Cascaded Shadow Maps], [Q23] | Empfängerbereiche, Kaskadenübergänge und Schattenprobleme |
| Q24 | [W3C: WebGPU, Candidate Recommendation Draft 16.11.2026], [Q24] | Bufferlimits, optionale Zeitmessung und API-Rahmen |
| Q25 | [Keen Games: Entwickler-AMA, Antwort von Jonas], [Q25] | 0,5-m-Voxelmaß für Terrain und Bauten; Primäraussage des Studios |
| Q26 | [Distant Horizons API: Index, Vertical Quality], [Q26] | Eigenständiger Höhenkartenmodus und vertikales Detailbudget |
| Q27 | [José Romaguera: Voxel Game / Silver Engine], [Q27] | Explizite Kilometer-Fernansicht und anderer Detailumfang des 100-km-Horizonts |

**GVOX-Codebelege:** [Brickdefinition][G01], [aktive Geometriestufen][G02], [Lichtkaskaden][G03], [Sonnenschattenpfad][G04]. Die Aussagen beziehen sich auf den angegebenen Commit, nicht auf jedes frühere Video oder den späteren kommerziellen Renderer.

**Interne Quellen aus der ZIP:** `docs/hestia/engine-v2/ExecPlan.md`, `Phase-2.md`, `phase-2/2.3b/BERICHT.md` und die in Abschnitt 1 genannten Quelldateien. Für diese noch nicht veröffentlichten Dateien werden keine GitHub-Links auf den älteren Branch als scheinbarer Nachweis ausgegeben.

[Q01]: https://hhoppe.com/proj/geomclipmap/
[Q02]: https://research.nvidia.com/publication/2010-02_efficient-sparse-voxel-octrees
[Q03]: https://research.chalmers.se/en/publication/182658
[Q04]: https://pure.tudelft.nl/ws/portalfiles/portal/245990783/pg20241310.pdf
[Q05]: https://www.icare3d.org/research-cat/publications/gigavoxels-ray-guided-streaming-for-efficient-and-detailed-voxel-rendering.html
[Q06]: https://0fps.net/2018/03/03/a-level-of-detail-method-for-blocky-voxels/
[Q07]: https://transvoxel.org/
[Q08]: https://www.gamedeveloper.com/programming/graphics-deep-dive-cascaded-voxel-cone-tracing-in-i-the-tomorrow-children-i-
[Q09]: https://distant-horizons-team.gitlab.io/distant-horizons/com/seibel/distanthorizons/api/interfaces/data/IDhApiTerrainDataRepo.html
[Q10]: https://modrinth.com/project/Xs0XTOVv/version/VjqkMlBF
[Q11]: https://gitlab.com/distant-horizons-team/distant-horizons-core/-/merge_requests/83
[Q12]: https://modrinth.com/mod/distanthorizons/version/nVT5sVYS
[Q13]: https://enshrouded.com/en-US/news/release-trailer-changelog-everything-you-need-to-wait-for-tomorrow
[Q14]: https://www.youtube.com/watch?v=57F1ezwH7Mk
[Q15]: https://blog.voxagon.se/2018/10/17/from-screen-space-to-voxel-space.html
[Q16]: https://www.gamedeveloper.com/design/how-beautiful-voxels-laid-the-way-for-i-teardown-s-i-heist-y-framework
[Q17]: https://blog.voxagon.se/2024/12/29/year-summary.html
[Q18]: https://www.youtube.com/watch?v=8ptH79R53c0
[Q19]: https://voxely.net/blog/the-perfect-voxel-engine/
[Q20]: https://github.com/GabeRundlett/gvox_engine/tree/e8e47157372839aa6843a2d521bdf4a72f2956b0
[Q21]: https://simonekstrom.se/2026/01/25/jan-2026.html
[Q22]: https://github.com/DouglasDwyer/octo-release
[Q23]: https://learn.microsoft.com/en-us/windows/win32/dxtecharts/cascaded-shadow-maps
[Q24]: https://www.w3.org/TR/2026/CRD-webgpu-20261116/
[Q25]: https://www.reddit.com/r/Enshrouded/comments/1hbvfl5/comment/m2on0iw/?context=1
[Q26]: https://distant-horizons-team.gitlab.io/distant-horizons/index-all.html
[Q27]: https://joseromaguera.com/voxel_game/voxel_game.html#render-distance
[G01]: https://github.com/GabeRundlett/gvox_engine/blob/e8e47157372839aa6843a2d521bdf4a72f2956b0/src/voxels/defs.inl#L4
[G02]: https://github.com/GabeRundlett/gvox_engine/blob/e8e47157372839aa6843a2d521bdf4a72f2956b0/src/voxels/voxel_world.cpp#L62
[G03]: https://github.com/GabeRundlett/gvox_engine/blob/e8e47157372839aa6843a2d521bdf4a72f2956b0/src/renderer/kajiya/ircache.cpp#L189
[G04]: https://github.com/GabeRundlett/gvox_engine/blob/e8e47157372839aa6843a2d521bdf4a72f2956b0/src/renderer/trace_shadow.rt.glsl#L66
