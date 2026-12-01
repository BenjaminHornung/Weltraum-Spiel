# Hestia Engine V2: gemeinsames Oberflächenbudget für 64 m Feinbereich und 1 km Sichtweite

## Empfehlung in fünf Sätzen

1. Verwende für die oberflächenbetonte Welt einen Feinbereich von **64 m** und die fünf Zellgrößen **0,125 / 0,25 / 0,5 / 1 / 2 m** bis zu einer nominalen äußeren Halbweite von **1.024 m**.
2. Halte homogene Innenbereiche als kompakte Zustände und materialisiere vollständige 16³-Payloads nur für gemischte oder individuell veränderte Blöcke, während intakte Bäume gemeinsame Vorlagen verwenden.
3. Die hier in Python gezählten Szenarien benötigen einschließlich vier Blockspalten Vorlauf **320 bis 358 MiB CPU-Weltdaten** und **41 bis 50 MiB GPU-Weltdaten**, wobei Bildpuffer und Arbeitsbudgets gesondert hinzukommen.
4. Setze zunächst **640 MiB für die ausgewiesenen CPU-Pools** und **512 MiB für die ausgewiesenen GPU-Pools** als Obergrenzen an, denn die vollständigen Bemessungssummen liegen im Modell bei **496 bis 534 MiB CPU** und **365 bis 375 MiB GPU**.
5. Behalte 64 m als Darstellungs- und Datenbereich bei, begrenze aktive Physik und Neuvermeschung unabhängig davon und prüfe insbesondere Waldzerstörung, Wasservolumen und schnelle Kamerafahrten mit echten Hestia-Szenen.

**Stand:** 30. November 2026. **Auftrag:** Widerspruch zwischen Speicherbericht und Fernsichtbericht auflösen und ein gemeinsames, oberflächenbezogenes Budget für Lagune, Terrassenhang und dichten Wald berechnen. Am Repository wurde nichts geändert.

## 1. Was sich gegenüber den beiden Berichten ändert

**Die frühere 16-m-Empfehlung übernehme ich für dieses gemeinsame Budget nicht.** Der Speicherbericht verwendete überwiegend vollständig belegte räumliche Ringraster. Der Fernsichtbericht verwendete sparse Seitenpools, 64 m Feinbereich und eine zusätzliche Fernstufe bis 2.048 m. Damit unterschieden sich sowohl Geometrieannahme als auch Speicherlayout und Sichtweite. Die Tabellen waren keine zwei Schätzungen derselben Konfiguration. [S1], [S2]

| Punkt | Speicherbericht | Fernsichtbericht | Gemeinsamer Vertrag dieses Berichts |
| --- | --- | --- | --- |
| Feiner Bereich | 16 m als Startprofil | 64 m | **64 m** |
| Äußere Reichweite | ungefähr 1 km | sechs Stufen bis 2.048 m | **1 km gefordert, 1.024 m nominal** |
| Geometrieannahme | räumliche Raster vollständig gezählt | Seitenkapazitäten als Ansatz | **Oberflächen und gemischte Blöcke aus drei definierten Geometrien gezählt** |
| Homogener Innenraum | Teil des dichten Rasters | implizite Zustände möglich | **FULL/EMPTY beziehungsweise Generatorzustand, kein dichter Zellpayload** |
| CPU-Zelllayout | häufig 2 B pro Zelle | Summary32, 4 B pro Zelle | **L0: 2 B, L1 bis L4: 4 B, nur materialisierte gemischte Blöcke** |
| GPU-Zelllayout | 4 B pro logischer Zelle | binäre Belegung und kompakte Meshes | **592 B Belegung einschließlich Bitmips je gemischter Belegungsseite** |
| Meshlayout | unter anderem Beispiel mit 88 B je Quad | 32 B je instanziertem Quad | **32 B je Quad; heutiger Export verwendet 24 B** |
| Vegetation | kein vollständig gemeinsamer Ansatz | gesonderte Reserve | **Vorlagen einmal, Standort- und LOD-Verweise je Instanz, Schäden zusätzlich** |
| Vorlauf | andere Raster- und Randannahmen | vier zusätzliche Seiten je Richtung | **vier Blockspalten je Außenkante, zusätzlich geometrisch gezählt** |

Der 88-B-Ansatz beschrieb ein anderes Meshformat und darf nicht auf den vorhandenen instanzierten Renderer übertragen werden. In `renderer.ts` sind sechs `float32` je Quadinstanz mit 24 B Stride belegt. Die hier verwendeten 32 B sind ein Entwurf mit 8 B zusätzlicher Material-/LOD-Information. [S2], [S3]

### Status der Aussagen

- **Belegt:** aus den beiden vorliegenden Berichten und dem übergebenen Quellstand gelesen, zum Beispiel Blockgröße, Materialslots und heutiger Quad-Stride.
- **Berechnet:** aus vollständig offengelegten Szenen, Zählalgorithmen und Byteansätzen in Python ermittelt.
- **Annahme:** Geometrie, Pflanzdichte, künftige Datenlayouts und Reservekapazitäten, die für diese Rechnung gewählt wurden.
- **Offen:** Speicherverbrauch und Laufzeit einer tatsächlich implementierten Hestia-Welt, einschließlich Treiber, Browser und physikalisch aktiver Szenen.

**Alle neuen Szenenzahlen sind Modellrechnungen, keine Messungen der Zielengine.** Die exakten ganzen Bytezahlen dienen der Nachprüfbarkeit des Modells. Sie behaupten keine entsprechende Vorhersagegenauigkeit für eine reale Landschaft. Der vollständige Python-Code steht in Anhang B.

## 2. Ein gemeinsamer geometrischer Maßstab

### 2.1 Ringaufteilung

„1 km Sichtweite“ wird als mindestens 1.000 m horizontale Reichweite um die Kamera verstanden. Die Cachefenster sind quadratisch in X/Z und enthalten den entsprechenden Kreis. Ein Quadrat mit 1.024 m Halbweite reicht in seinen Ecken weiter als 1 km, deshalb ist diese Rechnung konservativer als ein auf den Kreis beschnittener oder nur nach vorn gerichteter Cache.

Die Szene wird für eine Kamera in Geländenähe betrachtet. Ein großer vertikaler Flug, hohe Gebäudeschichten und ein frei durchfliegbarer Asteroid sind andere Geometriefälle.

| Stufe | Zellkante | Kante eines 16³-Blocks | Nominaler horizontaler Bereich | Außenhalbweite einschließlich Vorlauf | X/Z-Blockspalten nominal | X/Z-Blockspalten mit Vorlauf |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| L0 | 0,125 m | 2 m | 0 bis 64 m | 72 m | 4.096 | 5.184 |
| L1 | 0,25 m | 4 m | 64 bis 128 m | 144 m | 3.072 | 4.160 |
| L2 | 0,5 m | 8 m | 128 bis 256 m | 288 m | 3.072 | 4.160 |
| L3 | 1 m | 16 m | 256 bis 512 m | 576 m | 3.072 | 4.160 |
| L4 | 2 m | 32 m | 512 bis 1.024 m | 1.152 m | 3.072 | 4.160 |
| **Summe** | | | | | **16.384** | **21.824** |

Für den nominalen feinen Bereich gilt `64² = 4.096` Blockspalten. Jeder äußere Ring hat `64² − 32² = 3.072` Blockspalten. Mit vier zusätzlichen Spalten je Außenkante werden daraus `72² = 5.184` beziehungsweise `72² − 32² = 4.160`. Das sind Spalten über dem Grundriss, noch keine vollständigen 3D-Blöcke.

**4-m- und 8-m-Zellen werden in diesem Profil nicht als weitere sichtbare Terrainringe belegt.** Bei fortgesetzter Verdopplung würden sie über die geforderte Sichtweite hinausführen. Sie bleiben mögliche zusätzliche Licht- oder Fernmodelle mit eigenem Budget. Eine bewusste gröbere Darstellung des Waldes innerhalb von 1 km wäre ebenfalls ein anderer Qualitätsmodus.

Beim Vorlauf bleibt das Innenloch jeder Stufe unverändert. Dadurch werden nahe der Übergänge mehrere Auflösungen gleichzeitig vorgehalten. Die Zählung enthält diese Überlappung ausdrücklich. Gerendert wird an einem Ort jeweils die gewählte Stufe, ergänzt um eine Übergangsnaht.

Die Zentren werden unabhängig je Stufe auf den nächsten Blockgitterpunkt in X/Z gerundet, also auf einen Schnitt von Blockgrenzen. Die L0-Abdeckung reicht damit selbst bei maximal 1 m Versatz noch mindestens 71 m weit, also über die geforderten 64 m hinaus. L4 deckt nominal schon mindestens `1.024 − 16 = 1.008 m` und mit Vorlauf mindestens 1.136 m ab. Vorlauf ist keine Garantie für unbegrenzte Geschwindigkeit oder Teleports.

### 2.2 Was „nur Oberfläche“ hier genau bedeutet

Die Rechnung unterscheidet drei Fälle:

1. **Luft und Festmaterial im selben Block:** vollständiger CPU-Zellpayload, GPU-Belegungsseite und gegebenenfalls Mesh.
2. **Vollständig gefüllter Block mit Materialwechsel oder individueller innerer Änderung:** vollständige oder verlustfrei kodierte CPU-Daten; für rein binäre GPU-Verdeckung kann ein FULL-Tag genügen.
3. **Homogener Block mit exponierter Außenfläche:** kein dichter Zellpayload erforderlich, aber Mesh und dessen Deskriptor werden gezählt.

Ein einziges Blatt oder Voxel kann einen gemischten 16³-Block auslösen. Daher werden **4.096 Zellplätze pro materialisiertem Block** gerechnet, einschließlich seiner leeren Plätze. Umgekehrt kann eine plane, exakt auf einer Blockgrenze liegende Oberfläche vollständig aus FULL/EMPTY-Nachbarschaften erzeugt werden. „Oberflächenfläche geteilt durch Zellfläche“ allein wäre deshalb ebenfalls ein falsches Speichermaß.

Homogene Innenräume verschwinden nicht aus der Welt. Generator, Materialzustand und sämtliche Änderungen müssen sie weiterhin korrekt beantworten. Die geplanten GPU- und CPU-Seitentabellen enthalten ihre kompakten Zustände. Diese Tags werden nicht noch einmal als separate Vollblöcke addiert.

## 3. Die drei angenommenen Landschaften

| Szenario | Für die Rechnung definierte Geometrie | Zusätzlich gezählt | Nicht als vorhanden unterstellt |
| --- | --- | --- | --- |
| **Flache Lagune** | Leicht gewelltes Bett um −2,2 m; breite, niedrige Inseln; Höhen ungefähr −2,75 bis +7,65 m; Sand, Erde und Fels | Unterwasserboden, Uferseiten und separate Wasserfläche bei 0 m | Simuliertes Wasser in jeder 12,5-cm-Volumenzelle |
| **Terrassenhang** | Wiederkehrender Hang zwischen 5 und 30 m; unregelmäßig verteilte Höhenstufen von 0,5 bis 1,5 m; Erde/Fels/Sand | Vertikale Stufenseiten und blockbündige, homogene Klippenflächen | Höhlensysteme, Überhänge und beliebig hohe Felswände |
| **Dichter Wald** | Welliger Boden um 7,5 m, maximal etwa ±2,5 m; 400 Stämme/ha auf einem versetzten 5-m-Raster; drei Baumformen bis 12 m Höhe mit ungefähr 6 m Kronendurchmesser | Boden, gemeinsame Baumvorlagen, Instanzen, Vorlauf und zwei GPU-Sichtbarkeitslisten | Individuelle Blätter, transparentes Laub, Gras und feinstes Unterholz |

Die analytischen Höhenfunktionen werden an jeder LOD-Zellmitte ausgewertet und auf die nächste Zellhöhe gerundet. Eine von Fels abweichende oberste Materiallage belegt eine Zelle der jeweiligen Stufe. **Dies sind geometrische Testszenen, keine exakte Aggregation eines einzigen fein aufgelösten Materialrasters.** Ein produktiver Eltern-aus-Kindern-Generator kann zusätzliche Materialheterogenität und feine Ausnahmen erzeugen. Das wird später gemessen und im begrenzten Arbeits- beziehungsweise Ausnahmepool aufgenommen.

Für den Wald wird ein fester Hash-Seed `0x4711` verwendet. Die drei Kronenformen sind rund, schmal und zweilappig, jeweils mit Stamm und vier Stützästen. Im 128 × 128 m großen feinen Testausschnitt bedecken ihre projizierten Laubspalten **89,25 %** der Grundfläche; **16,30 %** liegen unter mehreren Kronen. Einragende Nachbarbäume sind in dieser Deckungsprobe enthalten. Damit ist der Test ein dichter Bestand, aber die undurchsichtigen Kronenvolumen bilden keine echte Blattstruktur ab.

### Zählergebnis vor den Byteansätzen

| Szenario / Zustand | Luft/Fest gemischt | Voll, Materialwechsel | Homogen, exponiert | Terrain-Quads | Wasser-Quads |
| --- | ---: | ---: | ---: | ---: | ---: |
| Flache Lagune nominal | 17.912 | 953 | 12 | 419.700 | 24.994 |
| Flache Lagune mit Vorlauf | 23.892 | 1.211 | 16 | 562.375 | 33.253 |
| Terrassenhang nominal | 16.461 | 514 | 756 | 303.224 | 0 |
| Terrassenhang mit Vorlauf | 21.956 | 652 | 917 | 414.130 | 0 |
| Waldboden ohne Baeume nominal | 16.045 | 865 | 9 | 241.399 | 0 |
| Waldboden ohne Baeume mit Vorlauf | 21.322 | 1.246 | 21 | 324.738 | 0 |

„Voll, Materialwechsel“ kostet CPU-Daten, aber keine binär gemischte GPU-Seite. „Homogen, exponiert“ kostet Meshdaten und Deskriptoren. Die Waldbodenzeilen enthalten hier ausdrücklich noch keine Baumvorlagen.

Die Terrassen liefern in diesem Modell trotz stärkerem Relief weniger Quads als die Lagune: Ihre größeren ebenen Stufen lassen sich gut zusammenfassen, während gekrümmte Inselufer viele verschiedene Höhenläufe erzeugen. Das ist ein Ergebnis dieser Szenen, keine allgemeine Rangfolge der Landschaftstypen.

## 4. Gemeinsamer Datenvertrag und Formeln

### 4.1 CPU

| Daten | Ansatz | Bedeutung |
| --- | ---: | --- |
| L0-Zellpayload | 4.096 × 2 B = **8.192 B je Mixed-Block** | Material-ID8 plus ein Byte für gelöste Bindungen; das zweite Byte wird vorsorglich mitgerechnet |
| L1 bis L4-Zellpayload | 4.096 × 4 B = **16.384 B je Mixed-Block** | `Summary32`: Material16, visuelle Coverage8, Kindbelegung8 |
| Residenter Block-/Meshdeskriptor | **64 B** | Vereinigt Daten- und Meshverwaltung; homogene Meshseiten und Wasser bekommen ebenfalls einen Eintrag |
| CPU-Seitentabellen | 5 × 72³ × 4 B = **7.290 KiB = 7,119 MiB** | Eine Kopie der aktuellen Fenster; enthält auch EMPTY/FULL-Zustände |
| Baumstandort | **64 B je eindeutiger Instanz** | Transformationsdaten, stabile ID, Variante, Änderungsreferenz und Verwaltung |

Die Tabellen enthalten sämtliche groben Mixed-Payloads gleichzeitig. Ein später begrenzter CPU-LRU-Cache oder das Verwerfen bereits vermeshter Fernpayloads könnte diese Kosten senken. Diese Optimierung wird hier nicht vorweggenommen. Paletten und zstd werden ebenfalls nicht als garantierter RAM-Rabatt angesetzt.

Für Terrain gilt mit `N_m,l` als Anzahl materialisierter Mixed-Blöcke einer Stufe:

```text
CPU-Zellbytes = 8.192 × N_m,0 + 16.384 × (N_m,1 + N_m,2 + N_m,3 + N_m,4)
CPU-Welt     = CPU-Zellbytes + CPU-Deskriptoren + CPU-Seitentabellen
               + gegebenenfalls Baumvorlagen und eindeutige Baumstandorte
```

Auch die Baumvorlagen folgen derselben Regel: L0 2 B je Zellplatz, grobe Stufen 4 B. Eine Vorlage wird unabhängig von der Zahl ihrer Instanzen einmal gehalten.

### 4.2 GPU

| Daten | Ansatz | Bedeutung |
| --- | ---: | --- |
| Binäre 16³-Belegung | **512 B** | Ein Bit je Zelle |
| Vier OR-Bitmips | **80 B** | 64 + 8 + 4 + 4 B, letzte Stufen auf 32-Bit-Wörter gerundet |
| Deskriptor je Daten-/Meshseite | **64 B** | Einmal je Vereinigung von Belegungs- und Meshseiten; Wasser separat |
| Instanziertes Quad | **32 B** | Kompakter Quad-Record, kein gespeicherter Vollvertexsatz |
| GPU-Seitentabellen | 5 × 72³ × 4 B × 2 = **14,238 MiB** | Zwei Versionen für Sichtumschaltung und Upload |
| Baum-Lodverweis | **48 B** | Transformation, Variante/LOD und Bounds; Überlappung im Vorlauf wird bewusst mehrfach gehalten |
| Sichtbarkeitslisten für Bäume | **2 × 4 B je residentem LOD-Verweis** | Zwei GPU-Listen; Befehlsreserve separat |

Für eine gemischte Belegungsseite mit Deskriptor sind das `512 + 80 + 64 = 656 B`. Die präzisere Gesamtformel ist:

```text
GPU-Terrain = 592 × N_belegung
            + 64 × (N_daten_oder_mesh + N_wassermesh)
            + 32 × (Q_terrain + Q_wasser)

GPU-Welt    = GPU-Terrain + 14.929.920 B Seitentabellen
            + gegebenenfalls Baumvorlagen, LOD-Verweise und Sichtbarkeitslisten
```

Die 80 B Bitmips werden nicht nochmals als Schatten- oder Hierarchiekosten addiert. Meshdaten können für Kamera und Sonnenpass wiederverwendet werden. Separate Schattenkarten benötigen dagegen eigene Texturen.

**Voraussetzung dieser kleinen GPU-Zahlen:** Material steckt im Mesh beziehungsweise im passenden Materialindex; der Renderer hält keine zusätzliche vollständige 4-B-GPU-Kopie aller logischen Zellplätze. Die binäre Belegung repräsentiert opakes Gelände. Semitransparentes Laub, farbiger Lichttransport und volumetrisches Wasser benötigen weitere Zustände.

## 5. Neu berechnetes gemeinsames Budget

### 5.1 Szenenvergleich

„CPU/GPU Welt“ enthält die modellierten residenten Weltdaten, sämtliche zugehörigen Deskriptoren und Seitentabellen. Beim Wald sind die Baumvorlagen und Instanzen enthalten, bei der Lagune die Wasseroberfläche. **„Mit Vorlauf“ enthält bereits den Nominalbestand und wird nicht zu ihm addiert.**

| Szenario | CPU Welt nominal | CPU Welt mit Vorlauf | GPU Welt nominal | GPU Welt mit Vorlauf | GPU inkl. fester Ansätze | CPU inkl. Arbeitsbudgets |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Flache Lagune | 269,08 MiB | 358,11 MiB | 39,91 MiB | 48,55 MiB | 373,20 MiB | 534,11 MiB |
| Terrassenhang | 240,50 MiB | 319,84 MiB | 33,87 MiB | 40,71 MiB | 365,36 MiB | 495,84 MiB |
| Dichter Wald | 251,31 MiB | 333,80 MiB | 41,36 MiB | 50,37 MiB | 375,03 MiB | 509,80 MiB |

Die beiden letzten Spalten addieren fest benannte Ansätze aus Abschnitt 7. Sie sind **Bemessungssummen aus gezählten Daten und gewählten Kapazitäten**, keine gemessene Prozess- oder VRAM-Belegung. Die Reserven sind bei allen drei Szenen identisch, damit der Vergleich ein gemeinsames Engineprofil beschreibt.

### 5.2 Zellen und Bytes je Stufe, einschließlich Vorlauf

Die folgenden drei Tabellen sind die empfohlene Grundlage für die tatsächliche Vorhaltung. Sie zeigen im CPU-Feld nur Zellpayloads; die CPU-Deskriptoren stehen als gleich große Byteposition in der letzten Spalte und werden in der Gesamtbilanz auch auf der CPU berücksichtigt. Die 7,119 MiB CPU- und 14,238 MiB GPU-Seitentabellen werden einmal pro Welt, nicht pro Tabellenzeile, addiert.

#### Flache Lagune

| LOD / Zellkante | Mixed-Bricks CPU | Zellplätze CPU | CPU Zellen | GPU Belegung | Quads inkl. Wasser | GPU Mesh | GPU Deskriptoren |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| L0 / 0,125 m | 5.618 | 23.011.328 | 43,89 MiB | 2,80 MiB | 125.164 | 3,82 MiB | 0,60 MiB |
| L1 / 0,25 m | 4.500 | 18.432.000 | 70,31 MiB | 2,49 MiB | 121.723 | 3,71 MiB | 0,47 MiB |
| L2 / 0,5 m | 4.566 | 18.702.336 | 71,34 MiB | 2,53 MiB | 117.590 | 3,59 MiB | 0,49 MiB |
| L3 / 1 m | 4.913 | 20.123.648 | 76,77 MiB | 2,69 MiB | 115.599 | 3,53 MiB | 0,52 MiB |
| L4 / 2 m | 5.506 | 22.552.576 | 86,03 MiB | 2,99 MiB | 115.552 | 3,53 MiB | 0,57 MiB |

Die Lagune materialisiert **102.821.888 Zellplätze**. Die Payloads belegen **348,344 MiB CPU**. GPU-seitig benötigen Belegung, Deskriptoren sowie Terrain- und Wassermeshes zusammen **34,310 MiB**, dazu kommen die GPU-Seitentabellen. Die Wasserfläche selbst hat mit Vorlauf **33.253 Quads und 18.197 Meshdeskriptoren**; sie wird nicht als opakes Gelände in die Belegung geschrieben.

#### Terrassenhang

| LOD / Zellkante | Mixed-Bricks CPU | Zellplätze CPU | CPU Zellen | GPU Belegung | Quads inkl. Wasser | GPU Mesh | GPU Deskriptoren |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| L0 / 0,125 m | 5.372 | 22.003.712 | 41,97 MiB | 2,79 MiB | 55.290 | 1,69 MiB | 0,36 MiB |
| L1 / 0,25 m | 4.395 | 18.001.920 | 68,67 MiB | 2,44 MiB | 40.546 | 1,24 MiB | 0,28 MiB |
| L2 / 0,5 m | 4.289 | 17.567.744 | 67,02 MiB | 2,42 MiB | 75.717 | 2,31 MiB | 0,28 MiB |
| L3 / 1 m | 4.392 | 17.989.632 | 68,62 MiB | 2,40 MiB | 116.498 | 3,56 MiB | 0,27 MiB |
| L4 / 2 m | 4.160 | 17.039.360 | 65,00 MiB | 2,35 MiB | 126.079 | 3,85 MiB | 0,25 MiB |

Der Terrassenhang materialisiert **92.602.368 Zellplätze** und benötigt **311,281 MiB CPU-Zellpayloads**. Belegung, Deskriptoren und Meshes benötigen zusammen **26,470 MiB GPU**. Hinzu kommen jeweils die Tabellen. Die **917 homogenen, aber exponierten Blöcke** mit Vorlauf sind im Meshbudget enthalten, ohne als vollständiger CPU- oder GPU-Zellpayload gezählt zu werden.

#### Dichter Wald: Boden

| LOD / Zellkante | Mixed-Bricks CPU | Zellplätze CPU | CPU Zellen | GPU Belegung | Quads inkl. Wasser | GPU Mesh | GPU Deskriptoren |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| L0 / 0,125 m | 5.389 | 22.073.344 | 42,10 MiB | 2,85 MiB | 72.444 | 2,21 MiB | 0,33 MiB |
| L1 / 0,25 m | 4.343 | 17.788.928 | 67,86 MiB | 2,26 MiB | 62.045 | 1,89 MiB | 0,27 MiB |
| L2 / 0,5 m | 4.516 | 18.497.536 | 70,56 MiB | 2,23 MiB | 61.324 | 1,87 MiB | 0,28 MiB |
| L3 / 1 m | 4.160 | 17.039.360 | 65,00 MiB | 2,35 MiB | 64.753 | 1,98 MiB | 0,25 MiB |
| L4 / 2 m | 4.160 | 17.039.360 | 65,00 MiB | 2,35 MiB | 64.172 | 1,96 MiB | 0,25 MiB |

Der Boden materialisiert **92.438.528 Zellplätze** und belegt **310,523 MiB CPU-Zellpayloads**. Belegung, Deskriptoren und Bodenmeshes belegen **23,327 MiB GPU**. Die Bäume kommen gemäß Abschnitt 6 hinzu.

Die Zellplätze dieser Tabellen dürfen nicht als gleich große physische Voxelmengen addiert werden: Ein L4-Platz beschreibt einen anderen Raum als ein L0-Platz. Ihre Summe ist eine Speichergröße für das gemischte Auflösungssystem.

## 6. Der Wald muss als gemeinsamer Vorlagenbestand gerechnet werden

### 6.1 Intakte Bäume

| LOD | Instanzen nominal | LOD-Verweise mit Vorlauf | Vorlagen-Bricks | Vorlagen-Quads | Quads pro Pass ohne Culling |
| --- | ---: | ---: | ---: | ---: | ---: |
| L0 | 676 | 809 | 138 | 13.960 | 3.135.606 |
| L1 | 1.981 | 2.688 | 36 | 3.709 | 2.449.120 |
| L2 | 7.747 | 10.675 | 6 | 818 | 2.114.900 |
| L3 | 31.415 | 42.496 | 3 | 202 | 2.114.332 |
| L4 | 126.281 | 170.239 | 3 | 108 | 4.545.528 |

Nominal sind **168.100 Bäume** im quadratischen Bereich enthalten. Der Vorlauf umfasst **212.058 eindeutige Baumstandorte**, aber durch die überlappenden Stufen **226.907 GPU-LOD-Verweise**. Die drei Varianten benötigen über alle Stufen zusammen nur **186 Vorlagenblöcke und 18.797 gespeicherte Quads**.

Mit dem gemeinsamen CPU-Format aus Abschnitt 4 ergibt das für den Wald zusätzlich zum Boden:

| Baumposition mit Vorlauf | Speicher |
| --- | ---: |
| CPU: gemeinsame Vorlagenpayloads und Vorlagendeskriptoren | **1,839 MiB** |
| CPU: 212.058 eindeutige Standortrecords | **12,943 MiB** |
| **CPU-Bäume gesamt** | **14,782 MiB** |
| GPU: gemeinsame Vorlagen einschließlich Belegung, Mesh und Deskriptoren | **0,690 MiB** |
| GPU: 226.907 LOD-Verweise | **10,387 MiB** |
| GPU: zwei Sichtbarkeitslisten | **1,731 MiB** |
| **GPU-Bäume gesamt** | **12,808 MiB** |

Die gemeinsame Reserve für Draw-/Culling-Kommandos aus Abschnitt 7 kommt nur einmal hinzu. Die Bäume werden nicht noch einmal in den Terrainpayload eingebrannt. Eine solche gemeinsame Weltvoxelisierung wäre ein anderer Ansatz mit anderer Kosten- und Lichtbilanz.

**Die Speicherersparnis durch Vorlagen beseitigt keine Renderarbeit.** Würden alle nominalen Bäume ohne Frustum-, Verdeckungs- oder Hierarchieprüfung eingereicht, entstünden **14.359.486 Quads pro Pass**. Vorlagen teilen ihre gespeicherten Quads, doch jede eingereichte Instanz erzeugt erneut Vertex- und Rasterarbeit. Schattenpässe können weitere Durchläufe verursachen.

Deshalb gehören Sichtbarkeitsprüfung in räumlichen Gruppen und gröbere gemeinsame Waldmodelle ab einer zu messenden Entfernung zum Architekturvorschlag. Ein Startversuch ist eine Zusammenfassung ab 128 bis 256 m. Die zusätzliche HLOD-Geometrie muss innerhalb des GPU-Gesamtlimits budgetiert werden; ihr Qualitäts- und Laufzeitgewinn ist hier nicht gemessen. Eine reine Reduktion der Zahl der Draw-Aufrufe reicht nicht aus.

### 6.2 Beschädigte Bäume sind ein eigener Lastfall

Bei einer Änderung wird nur die betroffene Instanz zur privaten Form. Unveränderte Bäume behalten ihre gemeinsame Vorlage. Für **32 vollständig privat materialisierte L0-Bäume** des Testmodells ergibt sich:

| Lastfall | Zusätzlicher CPU-Zellpayload | Zusätzliche GPU-Daten |
| --- | ---: | ---: |
| Kopie der ursprünglichen L0-Slots und ursprünglichen Form | höchstens **13,00 MiB** | höchstens **5,91 MiB** |
| Beliebig stark perforiert, ausschließlich Materialentnahme, gleiche ursprüngliche Slots | höchstens **13,00 MiB** | konservative obere Schranke **315,47 MiB** |

Die zweite Zeile ist keine erwartete Sprengungsgröße. Sie begrenzt neu freigelegte Flächen mit `min(6 × ursprünglich belegte Zellen, 12.288 × ursprüngliche Blockslots)` je Baumvorlage und 32 B je Quad. Es wird konservativ ohne Greedy-Ersparnis gerechnet. CPU-Verwaltung und physikalische Bruchstücke sind zusätzliche Positionen, weshalb „13 MiB“ hier ausdrücklich nur den Zellpayload bezeichnet.

Dieses Beispiel zeigt die maßgebliche Grenze der neuen Rechnung: Eine oberflächenbetonte Welt kann durch Zerstörung viele zusätzliche Oberflächen bekommen. **32 Bäume sind keine brauchbare harte GPU-Budgetgrenze.** Maßgeblich sind Bytes, Quads, neue Mixed-Seiten und aktive Körper. Das konservative 315-MiB-Schadensbild passt nicht zusätzlich in das vorgeschlagene normale 512-MiB-GPU-Profil.

## 7. Feste Kosten, Arbeitsbudgets und gemeinsame Obergrenzen

### 7.1 GPU-Ansätze bei 1.920 × 1.080

| Position zusätzlich zu „GPU Welt“ | Ansatz | Status und Abgrenzung |
| --- | ---: | --- |
| Bildpuffer des vorliegenden Renderers | **118,652 MiB** | Aus zwei Position-, Normalen- und Halbauflösungs-Lichtsets plus nominell 4 B Tiefe berechnet; physisches `depth24plus` kann abweichen [S3] |
| Drei Sonnen-Schattenkarten à 2.048² und 4 B | **48 MiB** | Gewähltes Fernschattenprofil, keine zweite Kopie der Weltmeshes |
| Fünf Stufen Himmelsverdeckungs-Probes | **20 MiB** | Optionales Profil aus S2, hier für alle Szenen aktiviert |
| Upload und GPU-Arbeitspuffer | **32 MiB** | Kapazitätsansatz, kein zusätzlicher vollständiger Weltklon |
| Nähte, ältere Meshversionen, feine Ausnahmen | **32 MiB** | Gemeinsame begrenzte Reserve |
| Bewegte Körper | **24 MiB** | Gemeinsame Geometrie-/Belegungsreserve, keine Zusage für 270 Körper |
| Wasser und Wetter | **32 MiB** | Zusätzliche Zustände und Effekte; Lagunenoberfläche bereits gezählt |
| Präsentationsreserve | **16 MiB** | Zusätzliche Ziele und Darstellung |
| Draw- und Culling-Kommandos | **2 MiB** | Separate Befehlsreserve; die zwei Wald-ID-Listen sind schon in „GPU Welt“ |
| **Summe der festen Ansätze** | **324,652 MiB** | Bei allen Szenen identisch |

Der nominelle Bildpufferansatz folgt direkt aus `1.920 × 1.080 × 60 B`. Physische Texturallokation, Browserkomposition und Treiberverwaltung sind damit nicht vollständig gemessen. Die 48 MiB Schattenkarten und 20 MiB Probes werden nur benötigt, wenn diese konkreten Verfahren aktiviert sind; sie werden hier absichtlich in jedem Szenario gleich angesetzt.

### 7.2 CPU-Arbeitsbudgets

| Position zusätzlich zu „CPU Welt“ | Ansatz | Abgrenzung |
| --- | ---: | --- |
| Meshing, Connectivity-Labels, Kopien und Arbeitsdaten | **64 MiB** | Begrenzte Jobpakete und Arbeitskopien; keine vollständige zweite Welt |
| Aktive Physik und bewegte Körper | **64 MiB** | Zu messende Poolgrenze, keine belegte Rapier-Bedarfszahl |
| Aktives Wasser und Wetter | **32 MiB** | Begrenztes Simulationsmodell erforderlich |
| Journal, aktueller Änderungsindex und I/O-Puffer | **16 MiB** | Begrenzter aktueller Cache; nicht der gesamte jemals veränderte Weltindex |
| **Summe** | **176 MiB** | Gewählte Arbeitskapazitäten |

Der gesamte Browserprozess, JavaScript-/WASM-Runtime, Code, sonstige Assets und Treiberzustände kommen außerhalb dieser definierten Welt- und Arbeitspools hinzu. Bei integrierter Grafik belasten CPU- und GPU-Allokationen zudem denselben physischen Hauptspeicher. „640 MiB CPU“ ist keine Aussage über den vollständigen Chrome-Prozess.

### 7.3 Entscheidung über die Zielbudgets

Ich empfehle **640 MiB CPU und 512 MiB GPU für diese ausdrücklich aufgelisteten Pools**. Die größte Bemessungssumme beträgt **534,11 MiB CPU** in der Lagune und **375,03 MiB GPU** im Wald. Damit bleiben rechnerisch mindestens **105,89 MiB CPU** und **136,97 MiB GPU** innerhalb der gesetzten Grenzen für zusätzliche belegte Kapazität und noch zu vermessende Ausnahmen.

Das ist ein Arbeitsprofil für die angegebenen Laptopklassen, keine nachgewiesene Verfügbarkeit auf jedem Browsergerät. Wenn ein Pool fest mit 512 MiB allokiert wird, sind 512 MiB reserviert, auch wenn die Tabelle nur 375 MiB belegte beziehungsweise verplante Daten erklärt. Allokierte Kapazität, belegte Nutzdaten und gleichzeitig lebende Revisionen sollten getrennte Zähler bekommen.

## 8. Rechenzeit und Nachladen

### 8.1 Einmaliges Erzeugen und langfristiges Scrollen

Eine vollständige Bereitstellung einschließlich Vorlauf verarbeitet je Szene **21.824 horizontale Blockspalten** und mindestens **5.586.944 Höhen-/Materialproben** über die fünf Stufen. Die gezählten CPU-Payloads materialisieren rund **92 bis 103 Millionen Terrain-Zellplätze**. Deren Erzeugen oder Kopieren kann wesentlich teurer sein als die reine Bestimmung der Oberfläche. Initialisierung gehört daher in gestaffelte Worker-Jobs und beginnt bei groben, schnell sichtbaren Stufen.

Für eine gleichmäßige Kamerafahrt entlang X oder Z kann der langfristige Zustrom horizontaler Blockspalten pro Meter so abgeschätzt werden:

```text
Spalten pro Meter je Ring = 2 × (Außenhalbweite_mit_Vorlauf + Innenhalbweite) / Blockkante²
Summe L0 bis L4           = 84,75 Spalten pro Meter
```

Der innere Term zählt die Fläche, die beim Verschieben aus dem Innenloch in den gröberen Ring nachrückt. Die folgende **Hochrechnung** multipliziert diesen geometrischen Zustrom mit den mittleren Datenmengen pro Spalte der Testszenen. Sie ist keine simulierte Fahrstrecke und keine Messung der Datenträgerbandbreite.

| Szenario | Mixed-Bricks/s bei 10 m/s | CPU-Zulauf bei 10 m/s | GPU-Zulauf bei 10 m/s | GPU-Zulauf bei 50 m/s |
| --- | ---: | ---: | ---: | ---: |
| Flache Lagune | 934 | 11,64 MiB/s | 1,29 MiB/s | 6,43 MiB/s |
| Terrassenhang | 883 | 10,94 MiB/s | 0,89 MiB/s | 4,44 MiB/s |
| Waldboden ohne Baeume | 884 | 10,95 MiB/s | 0,89 MiB/s | 4,47 MiB/s |

Die Waldzeile zählt nur den Boden. Im gewählten Pflanzraster kommen bei 10 m/s im Mittel ungefähr **0,056 MiB/s CPU-Standorte und 0,117 MiB/s GPU-Instanzrecords** hinzu, sofern neue Records übertragen werden. Die gemeinsamen Baumvorlagen müssen dafür nicht erneut geladen werden. GPU-Sichtlisten werden lokal erzeugt.

Bei diagonaler Fahrt wächst die langfristige Flächenrate für gleiche Geschwindigkeit um bis zu Faktor √2. Rasterverschiebungen treten blockweise und damit in kurzen Spitzen auf. Höhenflug, Teleports, Änderungen, neue Schattenwerfer außerhalb des Sichtbereichs, Tabellenupdates und Wiederverwendung schon geladener Daten sind in dieser einfachen Scrollrechnung nicht enthalten.

### 8.2 Was daraus über Millisekunden folgt

**Ohne Hestia-Messung folgt keine feste Millisekundenzahl.** Als nachvollziehbare Sensitivität: Die Lagune erzeugt bei 10 m/s rechnerisch rund 934 neue Mixed-Blöcke pro Sekunde. Bei hypothetischen **50 µs pro Blockjob** wären das im Mittel **0,78 ms pro 60-Hz-Schritt**, bei **500 µs** bereits **7,78 ms**. Bei 50 m/s steigen diese Werte auf etwa **3,89 ms beziehungsweise 38,9 ms**. Darin sind die Kosten weiterer Simulationsarbeit noch nicht enthalten.

Die gemessene Grenze bei ungefähr 270 gleichzeitig bewegten Bruchstücken und die bisherigen 1 bis 3,5 ms Lichtkosten stammen aus dem Projektkontext. Sie belegen weder die Kosten dieser neuen Welt noch eine Skalierung auf einen Kilometer. Ein großes ruhendes Weltfenster und eine große gleichzeitig aktive Bruchsimulation sind getrennte Lasten.

L0 besitzt beim Runden auf den nächsten 2-m-Blockgitterpunkt ungefähr 7 m garantierten zusätzlichen Rand. Das entspricht bei 10 m/s etwa 0,7 s und bei 50 m/s etwa 0,14 s verbleibender Vorladezeit. Bleibt ein Job länger aus, braucht die Engine einen gröberen gültigen Darstellungsfallback und einen sichtbaren Telemetriezähler für fehlende Feinabdeckung.

## 9. Umsetzung der Speicherannahmen im Kern

Die Oberfläche darf der **residente Ausbauzustand** sein, während Generator und Änderungsdaten die vollständige autoritative Welt erhalten. Die beiden Ebenen sind miteinander vereinbar:

```text
PageState:
  UNAVAILABLE                      noch nicht aufgelöst
  EMPTY                            bekannt leer
  FULL(material, generatorVersion)  bekannter homogener Innenraum
  MIXED(cpuPayloadHandle)           Material-/Geometriemischung
  MODIFIED(overrideHandle)          auch unsichtbare innere Änderungen erhalten

L0Payload:     material8[4096], releasedFaces8[4096] bei Bedarf
CoarsePayload: Summary32[4096] nur bei Bedarf
GpuOccupancy:  bits[512 B], orMips[80 B]
GpuDescriptor: 64 B, genau einmal je verwalteter Daten-/Meshseite
GpuQuad:       32 B
TreeInstance:  Vorlage + Transform + stabile ID + optional private Änderung
```

Der zweite L0-Kanal wird in der Bytebilanz stets reserviert, auch wenn er im bestehenden Kern erst nach Bedarf angelegt wird. `FULL` muss für Kollision und Schatten als gefüllt beantwortet werden. `UNAVAILABLE` darf nicht versehentlich als leere Welt behandelt werden.

Beim Nachladen wird zunächst Generator plus kompaktierte Änderung aufgelöst. Homogene unveränderte Blöcke bleiben implizit. Mixed-Blöcke und exponierte Seiten erzeugen nur die benötigten Payloads und Meshes. Bei einer Zerstörung werden die berührten Blöcke und nötigen Nachbarn materialisiert; interne Materialwechsel und gelöste Bindungen bleiben auch ohne sichtbare Außenfläche erhalten. Grobe Aggregate und Meshes bekommen Revisionen und werden erst nach vollständiger Bereitstellung umgeschaltet. Alte Versionen und Nahtgeometrie müssen innerhalb ihrer reservierten Kapazität bleiben.

**Der vorhandene Kern erfüllt die implizite Darstellung noch nicht automatisch.** `Block` enthält heute einen dichten Materialslot je Zelle und optional einen zweiten dichten Kanal für gelöste Flächen. Eine halb mit Boden gefüllte 128-m-Box hätte bei 2-m-Blöcken bereits `64 × 32 × 64 = 131.072` bestehende Blöcke und **512 MiB Materialslots allein**, vor Fugen, Labels, Meshes oder Physik. Ein reiner Rendererumbau würde diesen CPU-Verbrauch nicht beseitigen. [S3]

Für Frakturerkennung muss die Verbindung durch implizite volle Nachbarn korrekt bleiben. Ein nicht materialisierter Innenbereich darf weder Masse verlieren noch als bereits abgetrennt gelten. Das ist eine notwendige Änderung am Datenzugriff und an den Kollisions-/Connectivity-Abfragen, keine reine Cacheeinstellung.

Der zuvor empfohlene persistente Vertrag bleibt brauchbar: Seed und festgeschriebener Generatorstand, aufgelöste Änderungen, kompaktierte Blockabbilder, eindeutige Revisionen und gesonderte dynamische Zustände. Die aktuelle Zahl sichtbarer Oberflächen ist **keine Obergrenze der dauerhaften Änderungsdaten**. Eine vollständig abgetragene Region benötigt weiterhin eine Information, dass dort das generierte Material entfernt wurde. [S1]

## 10. Grenzen und offene Messfragen

| Risiko | Auswirkung auf dieses Budget | Nächster konkreter Nachweis |
| --- | --- | --- |
| Höhlen, Überhänge, Gebäudeschichten | Mehrere Oberflächen je Grundrissspalte; die Höhenfeldszenen unterschätzen solche Bereiche | Oberflächen-, Mixed- und Meshzähler in einer echten Höhlen-/Gebäudeszene |
| Großflächige Zerstörung | Neue Mixed-Blöcke und Innenflächen; scharf steigende Meshgröße auch bei kleiner Restmasse | Kontrollierte Sprengfolge, Bytes und Quads nach jedem Schritt, einschließlich privater Baumformen |
| Echte Blattstruktur und Unterholz | Viel mehr kleine Flächen, Transparenz und ungleichmäßige Schattenlast | Densestress mit tatsächlichen Vegetationsassets statt undurchsichtiger Kronenproxies |
| Konservative Elternaggregate | Mehr feine Ausnahmen, dickere Silhouetten oder zusätzliche Materialseiten | Dieselbe Welt einmal fein erzeugen und mit dem endgültigen Reduktionsverfahren aggregieren |
| LOD-Nähte und laufende Revisionen | Zusätzliche Geometrie und gleichzeitig alte/neue Buffers | Clipmapfahrt mit Änderungen genau auf Ring- und Blockgrenzen |
| Richtungsabhängiger Schattenvorlauf | Zusätzliche Werfer außerhalb des sichtbaren Fensters | Flache Sonne, hohe Vegetation und Blick entlang langer Schatten |
| Wasser als 3D-Simulation | Oberflächenbudget beschreibt keine Volumenfelder | Gewähltes Wassermodell, aktive Auflösung, Zustandsbytes und Pufferanzahl festlegen |
| Browser-/Treiberallokation | Physisch belegter Speicher kann über der Summe der Nutzdaten liegen | Allokierte Buffer-/Texturgrößen und beobachtete High-Water-Marken je Zielgerät |

**Wasserbeispiel:** Schon `128 m × 128 m × 2 m` Wasser mit 0,125-m-Zellen enthält **16.777.216 Volumenzellen**. Bei angenommenen 8 B Zustand pro Zelle sind das **128 MiB je Zustandskopie**, bei zwei Kopien **256 MiB**. Das passt nicht in den hier gewählten 32-MiB-Wasserarbeitsbereich. Ein flaches Höhen-/Flussmodell oder ein gröberes, räumlich begrenztes Flüssigkeitsraster braucht eine eigenständige Festlegung. Die niedrige Speicherzahl der sichtbaren Wasserfläche darf dafür nicht als Beleg verwendet werden.

Für Playwright sollte die Engine mindestens `residentMixedL0…L4`, `residentUniformTags`, `residentQuadBytes`, `treeTemplateBytes`, `treeInstanceBytes`, `cowBytes`, `allocatedCpuPoolBytes`, `allocatedGpuBytes`, `pendingUploadBytes`, `coverageUnavailable`, `oldRevisionBytes` und die tatsächlichen Tick-/Frametimes exportieren. Eine deterministische Fahrt durch alle drei Szenen, ein Richtungswechsel an einer Ringgrenze und eine wiederholbare Zerstörungsfolge prüfen dann genau die hier angenommenen Größen. Die Modellskripte ersetzen diese Browserprüfung nicht.

## Anhang A: Exakte Bytebilanz und Prüfung

| Szenario mit Vorlauf | CPU Welt in Byte | GPU Welt in Byte | CPU inkl. Arbeitsbudgets in Byte | GPU inkl. fester Ansätze in Byte |
| --- | ---: | ---: | ---: | ---: |
| Flache Lagune | 375.502.080 | 50.906.304 | 560.051.456 | 391.328.960 |
| Terrassenhang | 335.372.608 | 42.685.632 | 519.921.984 | 383.108.288 |
| Dichter Wald | 350.018.624 | 52.820.168 | 534.568.000 | 393.242.824 |

Ein MiB entspricht 1.048.576 B. Alle Summen werden vor der Ausgabe in ganzen Byte gebildet; Unterschiede beim Addieren gerundeter Tabellenzellen sind daher möglich.

Die Terrainzählung wurde zusätzlich an kleinen explizit enumerierten Voxel- und Face-Mengen kontrolliert, einschließlich blockbündiger homogener Klippen und Materialwechsel. Die Quadzählung wurde an einfachen Körpern und Blocknähten geprüft. Die Gesamtbilanz wurde unabhängig aus den Rohzählern rekonstruiert; die drei CPU- und GPU-Summen stimmen exakt überein. Diese Prüfung belegt die Rechen- und Implementierungskonsistenz des Modells, nicht seine Eignung für jede reale Szene.

## Anhang B: Vollständige Python-Rechnung

Die folgenden drei Codeblöcke als `terrain_counts.py`, `vegetation_budget.py` und `common_budget.py` im selben Verzeichnis speichern. Die Geometrieskripte benötigen Python und NumPy; die Auswertung benötigt nur die Standardbibliothek. Für diese Rechnung wurde NumPy 2.3.5 verwendet.

```bash
python3 terrain_counts.py --guard 4 > terrain_counts.json
python3 vegetation_budget.py > vegetation_budget.json
python3 common_budget.py
```

`common_budget.py` schreibt zusätzlich `common_budget.json` mit vollständigen Bytezahlen und `budget_tables.json` mit den Tabellen. Die Landschaften verwenden deterministische trigonometrische Funktionen; für langfristig bitidentische Referenzen sollten Python-/NumPy-Version und erzeugte JSONs festgeschrieben werden.

### B.1 Terrainzähler

```python
#!/usr/bin/env python3
"""Hestia Scenario Geometry. Python 3 and NumPy. Output JSON to stdout.

For binary half-open columns [floor,H), compare a one-sample neighbor halo, including
through the inner/outer ring boundaries. Terrain material is rock except for an
optional top voxel of sand/soil. No skirts, world-edge walls, bottom cap or trees. Each coarse LOD samples the
analytic height and uses a one-voxel top coat; it is not an exact downsampling
of the fine terrain. Optional guarded windows keep the nominal inner hole.
"""
import json
import numpy as np

BRICK = 16
FLOOR_M = -32
ROCK, SAND, SOIL = 1, 2, 3
CELL_M = (.125, .25, .5, 1., 2.)
RADII_M = (64, 128, 256, 512, 1024)


def sample(scene, x, z):
    """x,z denote physical centers of texels. Returns y in m and top material."""
    if scene == 'lagune':
        u = ((x-59+12*np.sin(z/65)+90) % 180)-90
        v = ((z-11+8*np.sin(x/71)+75) % 150)-75
        bump = np.maximum(1-(u/68)**2-(v/55)**2, 0)**2
        floor = -2.2 + .3*np.sin(x/48) + .25*np.cos(z/52)
        y = floor + (8.7 + .6*np.sin(z/180))*bump
        material = np.where(y<2.5, SAND, np.where(y<5.6, SOIL, ROCK))
    elif scene == 'terrasse':
        t = np.clip(12.5+11.5*np.sin((x+60)/115+.45*np.sin(z/85))
                    +1.0*np.sin(z/48+x/96),0,25)
        period = np.floor(t/5)
        step = np.searchsorted([.75,2.,2.5,3.75], t-5*period, side='right')
        y = 5+5*period+np.array([0.,.5,1.5,2.5,4.])[step]
        material = np.where(y<7,SAND,np.where((step==3)|(y>=24),ROCK,SOIL))
    elif scene == 'waldboden':
        y = (7.5 + 1.45*np.sin(x/43+.3*np.sin(z/56)) + .7*np.cos(z/27)
             + .35*np.sin(x/18+z/39))
        material = np.where(np.sin(x/23)+np.cos(z/31)>1.65,ROCK,SOIL)
    else:
        raise ValueError(scene)
    return y, material.astype(np.int8)


def in_bricks(fields):
    n, m = fields.shape
    return fields.reshape(n//BRICK, BRICK, m//BRICK, BRICK)


def block_any(field):
    return np.any(in_bricks(field),axis=(1,3))


def top_quads(key, active):
    """Row-run greedy within each 16x16 brick footprint, equal keys only.
    Runs extend along x. Equal runs merge across z; no claim of optimality.
    The key includes top height (and hence its y-brick) and material.
    """
    left = active.copy()
    left[:,1:] &= ~active[:,:-1] | (key[:,1:] != key[:,:-1])
    left[:,::BRICK] = active[:,::BRICK]
    right = active.copy()
    right[:,:-1] &= ~active[:,1:] | (key[:,:-1] != key[:,1:])
    right[:,BRICK-1::BRICK] = active[:,BRICK-1::BRICK]
    start = np.flatnonzero(left)
    end = np.flatnonzero(right)
    assert len(start) == len(end)
    width = np.zeros(key.shape, dtype=np.int8)
    width.flat[start] = end-start+1
    assert int(np.sum(width, dtype=np.int64))==np.count_nonzero(active)
    continues = left[1:] & (width[1:] == width[:-1]) & (key[1:] == key[:-1])
    continues[BRICK-1::BRICK] = False
    return int(len(start)-np.count_nonzero(continues))


def side_faces(h, neighbor, mat, active, normal_axis):
    """One oriented vertical face family. Runs along y then equal adjacent runs
    merge in the horizontal tangent direction. Never merge across brick edges.
    Validate sum of all rectangle-generating interval areas against face count.
    """
    z,x = np.nonzero(active & (h>neighbor))
    if len(z)==0:
        return 0, 0
    lo, hi, top_mat = neighbor[z,x], h[z,x], mat[z,x]
    face_count = int(np.sum(hi-lo,dtype=np.int64))
    plane, tangent = (x,z) if normal_axis=='x' else (z,x)
    coat = top_mat!=ROCK
    def intervals(lower, upper, materials, selected):
        lo0, hi0 = lower[selected], upper[selected]
        lo_br, hi_br = lo0//BRICK, (hi0-1)//BRICK
        num = hi_br-lo_br+1
        owner = np.repeat(np.arange(len(num)),num)
        k = np.arange(len(owner))-np.repeat(np.cumsum(num)-num,num)
        by = lo_br[owner]+k
        start = np.maximum(lo0[owner],by*BRICK)
        stop = np.minimum(hi0[owner],(by+1)*BRICK)
        return (plane[selected][owner],tangent[selected][owner],start,stop,
                materials[selected][owner])
    base_hi = hi-coat
    base = intervals(lo,base_hi,np.full_like(top_mat,ROCK),base_hi>lo)
    coating = intervals(hi-1,hi,top_mat,coat)
    pl,tan,start,stop,material = (np.concatenate(pair) for pair in zip(base,coating))
    assert np.sum(stop-start,dtype=np.int64)==face_count
    # Lexicographic order: plane, start, stop, material, horizontal tangent.
    order = np.lexsort((tan,material,stop,start,pl))
    pl,tan,start,stop,material = (value[order] for value in (pl,tan,start,stop,material))
    merge = ((pl[1:]==pl[:-1]) & (tan[1:]==tan[:-1]+1) & (tan[1:]%BRICK!=0)
             & (start[1:]==start[:-1]) & (stop[1:]==stop[:-1])
             & (material[1:]==material[:-1]))
    return face_count, int(len(order)-np.count_nonzero(merge))


def analyze(scene,lod,guard=0):
    cell = CELL_M[lod]
    radius = RADII_M[lod]+guard*BRICK*cell
    inner = RADII_M[lod-1] if lod else 0
    assert inner % (BRICK*cell) == radius % (BRICK*cell) == 0
    axis = (np.arange(-int(radius/cell)-1,int(radius/cell)+1)+.5)*cell
    continuous, mat_all = sample(scene,axis[None,:],axis[:,None])
    grid = np.floor(continuous/cell+.5).astype(np.int16)
    h = grid[1:-1,1:-1]
    mat = mat_all[1:-1,1:-1]
    p = np.abs(axis[1:-1])>=inner
    active = p[:,None] | p[None,:]
    columns = active[::BRICK,::BRICK]
    assert np.count_nonzero(active) == BRICK**2*np.count_nonzero(columns)
    neighbors = (grid[1:-1,2:],grid[1:-1,:-2],grid[2:,1:-1],grid[:-2,1:-1])
    near_min = np.minimum.reduce(neighbors)
    hbrick = in_bricks(h)
    hmin, hmax = np.min(hbrick,axis=(1,3)),np.max(hbrick,axis=(1,3))
    nonrock_min = np.min(in_bricks(np.where(mat!=ROCK,h,32767)),axis=(1,3))
    stats = {k:0 for k in ('mixed_air_solid','mixed_fully_solid_material',
                             'uniform_exposed','uniform_interior','mixed_unexposed')}
    bottom_cell = int(FLOOR_M/cell)
    assert bottom_cell % BRICK==0 and bottom_cell<h.min()
    for by in range(bottom_cell//BRICK,int((h.max()-1)//BRICK)+1):
        y0 = by*BRICK
        y1 = y0+BRICK
        partial = (hmax>y0) & (hmin<y1)
        full = hmin>=y1
        varied = full & (nonrock_min==y1)
        has_top = block_any((h>y0)&(h<=y1))
        has_side = block_any(np.minimum(h,y1)>np.maximum(near_min,y0))
        exposed = has_top | has_side
        mixed = partial | varied
        uniform = full & ~varied
        for k,condition in (('mixed_air_solid',partial),('mixed_fully_solid_material',varied),
                            ('uniform_exposed',uniform&exposed),('uniform_interior',uniform&~exposed),
                            ('mixed_unexposed',mixed&~exposed)):
            stats[k] += int(np.count_nonzero(condition & columns))
        assert not np.any(exposed & ~(uniform|mixed) & columns)
    mixed = stats['mixed_air_solid']+stats['mixed_fully_solid_material']
    stats['terrain_surface_bricks'] = mixed-stats['mixed_unexposed']+stats['uniform_exposed']
    stats['terrain_mixed_bricks'] = mixed
    stats['uniform_solid_tags'] = stats['uniform_exposed']+stats['uniform_interior']
    top_faces = int(np.count_nonzero(active))
    quads = top_quads(h.astype(np.int32)*8+mat,active)
    side_counts = [side_faces(h,nb,mat,active,axis) for nb,axis in zip(neighbors,('x','x','z','z'))]
    side_cell_faces = sum(a for a,b in side_counts)
    side_rectangles = sum(b for a,b in side_counts)
    wet = active & (h<0) if scene=='lagune' else np.zeros_like(active)
    return dict(lod=lod,cell_m=cell,inner_radius_m=inner,outer_radius_m=radius,
                horizontal_brick_columns=int(np.count_nonzero(columns)),
                top_cell_faces=top_faces,side_cell_faces=side_cell_faces,
                terrain_exposed_cell_faces=top_faces+side_cell_faces,
                top_quads=quads,side_quads=side_rectangles,terrain_quads=quads+side_rectangles,
                water_top_cells=int(np.count_nonzero(wet)),water_mesh_bricks=int(np.count_nonzero(block_any(wet))),
                water_quads=top_quads(np.zeros_like(h),wet),**stats)


def run(guard=4):
    if guard < 0 or int(guard) != guard:
        raise ValueError("guard must be a nonnegative integer number of brick columns")
    rows = {scene:[analyze(scene,i) for i in range(len(CELL_M))]
            for scene in ('lagune','terrasse','waldboden')}
    guarded = ({scene:[analyze(scene,i,guard) for i in range(len(CELL_M))] for scene in rows}
               if guard else rows)
    def totals(groups):
        metadata = ('lod','cell_m','inner_radius_m','outer_radius_m')
        return {name:{key:sum(row[key] for row in levels) for key in levels[0] if key not in metadata}
                for name,levels in groups.items()}
    return dict(parameters=dict(brick_edge_voxels=BRICK,cell_edges_m=CELL_M,
                outer_half_widths_m=RADII_M,guard_brick_columns_per_side=guard,uniform_tagging_floor_m=FLOOR_M,
                material_ids=dict(rock=ROCK,sand=SAND,soil=SOIL),height_quantization='floor(y/cell+0.5)'),
                totals=totals(rows),per_lod=rows,guard_totals=totals(guarded),guard_per_lod=guarded)

if __name__=='__main__':
    from argparse import ArgumentParser
    parser = ArgumentParser()
    parser.add_argument('--guard', type=int, default=4,
                        help='Extra outer brick columns per side; inner hole stays unchanged')
    print(json.dumps(run(parser.parse_args().guard),indent=2))
```

### B.2 Vegetationszähler

```python
"""Reproduzierbares Szenario für Hestia. Python 3.9+, NumPy; Ausgabe JSON.
Kein Laufzeittest. Maße in m, Bytes ohne Treiber-/Allokator-Overhead.
"""
import json
from collections import Counter
from math import ceil

import numpy as np

RADII = (64, 128, 256, 512, 1024)
EDGES = (0.125, 0.25, 0.5, 1., 2.)
GUARD_RADII = tuple(r + 4 * 16 * s for r, s in zip(RADII, EDGES))
NAMES = ("rund", "schmal", "zweilappig")
CPU_INSTANCE = 64
GPU_INSTANCE = 48
GPU_BRICK = 656
GPU_QUAD = 32
CELLS = 16 ** 3
MASK = (1 << 64) - 1


def mix(bits):
    bits = (bits + 0x9e3779b97f4a7c15) & MASK
    bits = ((bits ^ (bits >> 30)) * 0xbf58476d1ce4e5b9) & MASK
    bits = ((bits ^ (bits >> 27)) * 0x94d049bb133111eb) & MASK
    return bits ^ (bits >> 31)


def lattice_tree(ix, iz):
    key = ((ix & 0xffffffff) << 32) | (iz & 0xffffffff)
    bits = mix(key ^ 0x4711)
    # Je Achse +/-1 m Jitter um das Zentrum jeder 5x5-m-Zelle.
    x = (ix + .5) * 5 + 2 * (bits & 65535) / 65535 - 1
    z = (iz + .5) * 5 + 2 * ((bits >> 16) & 65535) / 65535 - 1
    return x, z, NAMES[(bits >> 32) % 3]


def footprint_sample(footprints):
    # Nominale 128x128-m-Stichprobe. Kronen außerhalb einbeziehen. Zentren
    # auf 0.125-m-Abtastraster runden, keine Rotation. Nur Laubspalten zählen.
    side = 1024
    hits = np.zeros((side, side), dtype=np.uint8)
    for ix in range(-15, 15):
        for iz in range(-15, 15):
            x, z, name = lattice_tree(ix, iz)
            dx = round(8*(x+64))-32
            dz = round(8*(z+64))-32
            x0, z0 = max(0, dx), max(0, dz)
            x1, z1 = min(side, dx+64), min(side, dz+64)
            if x0 < x1 and z0 < z1:
                hits[x0:x1, z0:z1] += footprints[name][x0-dx:x1-dx, z0-dz:z1-dz]
    return dict(coverage=float(np.mean(hits>0)), multiple=float(np.mean(hits>=2)),
                projected_m2={k: float(np.sum(v))/64 for k,v in footprints.items()})


def instance_counts():
    rows = [Counter() for _ in RADII]
    guard_rows = [Counter() for _ in RADII]
    guard_unique = 0
    limit = ceil(GUARD_RADII[-1] / 5) + 1
    for ix in range(-limit, limit + 1):
        for iz in range(-limit, limit + 1):
            x, z, name = lattice_tree(ix, iz)
            distance = max(abs(x), abs(z))
            if distance < GUARD_RADII[-1]:
                guard_unique += 1
            for lod, guarded_outer in enumerate(GUARD_RADII):
                inner = 0 if lod == 0 else RADII[lod-1]
                if inner <= distance < guarded_outer:
                    guard_rows[lod][name] += 1
            for lod, radius in enumerate(RADII):
                if distance < radius:
                    rows[lod][name] += 1
                    break
    return rows, guard_rows, guard_unique


def tree(variant):
    # 8 x 16 x 8 m gemeinsames lokales Raster, Achsen X,Y,Z.
    ix, iy, iz = np.ogrid[:64, :128, :64]
    x, y, z = (ix + .5) / 8 - 4, (iy + .5) / 8, (iz + .5) / 8 - 4
    trunk_top = (9.5, 11.0, 9.75)[variant]
    trunk_radius = (.25, .20, .27)[variant]
    timber = ((x*x + z*z <= trunk_radius**2) & (y <= trunk_top))
    for j, (dx, dz) in enumerate(((1, 0), (-1, 0), (0, 1), (0, -1))):
        y0 = 4.5 + j * .55 + .25 * variant
        vx, vy, vz = 1.25 * dx, 2., 1.25 * dz
        t = np.clip((x*vx + (y-y0)*vy + z*vz) / (vx*vx + vy*vy + vz*vz), 0, 1)
        timber |= (x-t*vx)**2 + (y-y0-t*vy)**2 + (z-t*vz)**2 <= .13**2

    def ellipsoid(cx, cy, cz, rx, ry, rz):
        return ((x-cx)/rx)**2 + ((y-cy)/ry)**2 + ((z-cz)/rz)**2 <= 1

    if variant == 0:
        canopy = ellipsoid(0, 8.75, 0, 3., 2.75, 3.)
    elif variant == 1:
        radius = 2.9 * (12-y) / (12-5.)
        canopy = (y >= 5.) & (y < 12.) & (x*x + z*z <= radius**2)
    else:
        canopy = (ellipsoid(-.8, 8., 0, 2.2, 2.35, 2.5)
                  | ellipsoid(.8, 9.25, 0, 2.2, 2.6, 2.5))
    return np.where(timber, 1, np.where(canopy, 2, 0)).astype(np.uint8)


def coarsen(volume):
    nx, ny, nz = volume.shape
    groups = volume.reshape(nx//2, 2, ny//2, 2, nz//2, 2)
    wood = (groups == 1).sum(axis=(1, 3, 5))
    leaf = (groups == 2).sum(axis=(1, 3, 5))
    return np.where(wood + leaf == 0, 0, np.where(wood >= leaf, 1, 2)).astype(np.uint8)


def greedy_quads(mask):
    """Deterministisch: zeilenweise erstes Feld, maximale Breite, dann Höhe."""
    total = 0
    height, width = mask.shape
    for row in range(height):
        for col in np.flatnonzero(mask[row]):
            material = mask[row, col]
            if material == 0:
                continue
            end = col + 1
            while end < width and mask[row, end] == material:
                end += 1
            bottom = row + 1
            while bottom < height and np.all(mask[bottom, col:end] == material):
                bottom += 1
            mask[row:bottom, col:end] = 0
            total += 1
    return total


def inventory(volume):
    active = np.argwhere(volume)
    bricks = np.unique(active // 16, axis=0)
    quads = 0
    unit_faces = 0
    # Meshing unabhängig je 16er-Brick mit echtem Nachbarn im Außenhalo.
    # Leere Bereiche können durch Greedy-Merging nicht überbrückt werden.
    for axis in range(3):
        items = np.moveaxis(volume, axis, 0)
        for direction in (-1, 1):
            neighbors = np.roll(items, -direction, axis=0)
            neighbors[0 if direction == -1 else -1] = 0
            faces = np.where(neighbors == 0, items, 0)
            unit_faces += int(np.count_nonzero(faces))
            for plane in faces:
                if not np.any(plane):
                    continue
                for y in range(0, plane.shape[0], 16):
                    for x in range(0, plane.shape[1], 16):
                        tile = plane[y:y+16, x:x+16]
                        if np.any(tile):
                            quads += greedy_quads(tile)
    return dict(bricks=len(bricks), voxels=len(active), unit_faces=unit_faces, quads=quads)


def budget(bricks, quads):
    return dict(cpu1=bricks * CELLS, cpu2=bricks * CELLS * 2,
                gpu_bricks=bricks * GPU_BRICK, gpu_mesh=quads * GPU_QUAD,
                gpu_both=bricks * GPU_BRICK + quads * GPU_QUAD)


def compute():
    instances, guard_counts, guard_unique = instance_counts()
    variants = []
    footprints = {}
    for index in range(3):
        volume = tree(index)
        footprints[NAMES[index]] = (volume == 2).any(axis=1)
        rows = []
        for lod in range(len(RADII)):
            row = inventory(volume)
            rows.append(row)
            if lod < len(RADII)-1:
                volume = coarsen(volume)
        variants.append(rows)

    templates = []
    for lod, (edge, outer, counts) in enumerate(zip(EDGES, RADII, instances)):
        tier = {name: variants[i][lod] for i, name in enumerate(NAMES)}
        bricks = sum(r['bricks'] for r in tier.values())
        quads = sum(r['quads'] for r in tier.values())
        n = sum(counts.values())
        guarded = sum(guard_counts[lod].values())
        draw_quads = sum(counts[name] * tier[name]['quads'] for name in NAMES)
        templates.append(dict(lod=lod, edge=edge, inner=RADII[lod-1] if lod else 0,
                              outer=outer, variants=tier, instances=dict(counts),
                              count=n, cpu_placements=n*CPU_INSTANCE, gpu_placements=n*GPU_INSTANCE,
                              guard_outer=GUARD_RADII[lod], guard_refs=guarded,
                              guard_variants=dict(guard_counts[lod]),
                              guard_gpu_placements=guarded*GPU_INSTANCE,
                              one_visible_id_buffer=guarded*4, pre_cull_quads=draw_quads,
                              shared=budget(bricks, quads)))
    n = sum(row['count'] for row in templates)
    total = {key: sum(row['shared'][key] for row in templates) for key in templates[0]['shared']}
    # Reiner Vergleich: gleiche lokalen Vollbrick-Slots je Exemplar kopieren.
    # Gemeinsame Weltbricks, Occlusion und globale Remeshing-Fusion sind hier NICHT modelliert.
    repeated_bricks = sum(instances[l][name] * variants[v][l]['bricks']
                         for l in range(len(RADII)) for v, name in enumerate(NAMES))
    repeated_quads = sum(instances[l][name] * variants[v][l]['quads']
                        for l in range(len(RADII)) for v, name in enumerate(NAMES))
    drawn_quads = repeated_quads
    # COW-Schadensgrenze: 32 Bäume, nur Entnahme; max. originale
    # Slots pro Baum je Variante; max 6 Außenflächen pro ursprünglich belegter Zelle.
    # Weiterer universeller Deckel: je Achse und 16er-Zeile höchstens 16 Flächen.
    damaged = {}
    for scope, lods in (('L0', range(1)), ('L0_L4', range(len(RADII)))):
        scenarios = {}
        for name, v in zip(NAMES, variants):
            subset = [v[l] for l in lods]
            b = sum(r['bricks'] for r in subset)
            q = sum(r['quads'] for r in subset)
            upper = sum(min(6*r['voxels'], 3*CELLS*r['bricks']) for r in subset)
            scenarios[name] = dict(original_clones_32=budget(32*b, 32*q),
                                   damaged_bound_32=budget(32*b, 32*upper))
        damaged[scope] = {k:{m:max(s[k][m] for s in scenarios.values())
                            for m in total} for k in ('original_clones_32','damaged_bound_32')}

    guard_refs = sum(row['guard_refs'] for row in templates)
    guard_cpu = guard_unique * CPU_INSTANCE
    guard_gpu = guard_refs * GPU_INSTANCE
    # Two GPU lists, one 32-bit ID per resident reference per list. The indirect
    # command budget is external, so callers can distinguish capacity from actual bytes.
    double_list = guard_refs * 4 * 2
    return dict(canopy_sample=footprint_sample(footprints), guard_unique=guard_unique, guard_refs=guard_refs, guard_cpu_placements=guard_cpu,
                guard_gpu_placements=guard_gpu, guard_gpu_double_visible_ids=double_list,
                guard_cpu_total2=guard_cpu + total['cpu2'],
                guard_gpu_total_with_double_ids=guard_gpu + double_list + total['gpu_both'],
                per_lod=templates, count=n, cpu_placements=n*CPU_INSTANCE,
                gpu_placements=n*GPU_INSTANCE, shared_total=total,
                cpu_total2=total['cpu2']+n*CPU_INSTANCE,
                gpu_total=total['gpu_both']+n*GPU_INSTANCE,
                copied_slot_scenario=budget(repeated_bricks, repeated_quads),
                pre_cull_quads=drawn_quads, damaged_32=damaged)


if __name__ == '__main__':
    print(json.dumps(compute(), indent=2, ensure_ascii=False))
```

### B.3 Gemeinsame Bytebilanz

```python
"""Einheitliche Bytebilanz aus terrain_counts.json und vegetation_budget.json.

Python 3.9+, keine Zusatzmodule. Die Geometrieskripte benötigen NumPy.
Alle Kapazitätsansätze stehen explizit unten, keine Kompressionsannahme.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MIB = 1024 ** 2
CELLS = 16 ** 3
CPU_TABLES = 5 * 72 ** 3 * 4
GPU_TABLES = CPU_TABLES * 2
GPU_FIXED = {
    "1080p_Bildpuffer_nominal": 1920 * 1080 * 60,
    "Sonnenschatten_3x2048x2048x4": 3 * 2048 ** 2 * 4,
    "Probes_optional_5x4MiB": 20 * MIB,
    "Upload_Arbeitsbereich": 32 * MIB,
    "Naehte_alte_Meshes_Feinausnahmen": 32 * MIB,
    "Bewegte_Koerper": 24 * MIB,
    "Wasser_Wetter_Zustand_und_Effekte": 32 * MIB,
    "Praesentationsreserve": 16 * MIB,
    "Draw_Culling_Kommandos": 2 * MIB,
}
CPU_RESERVE = {
    "Jobs_Label_Kopie_Zwischenmeshes": 64 * MIB,
    "Aktive_Physik_Koerper": 64 * MIB,
    "Wasser_Wetter_aktive_Zustaende": 32 * MIB,
    "Journal_Index_IO_Puffer": 16 * MIB,
}


def terrain_row(row):
    mixed = row["terrain_mixed_bricks"]
    occ = row["mixed_air_solid"]
    union = row["terrain_surface_bricks"] + row["mixed_unexposed"]
    water = row["water_mesh_bricks"]
    cell_slots = mixed * CELLS
    cpu_vox = cell_slots * (2 if row["lod"] == 0 else 4)
    cpu_meta = 64 * (union + water)
    gpu_occ = 592 * occ
    gpu_meta = 64 * (union + water)
    gpu_mesh = 32 * (row["terrain_quads"] + row["water_quads"])
    return dict(lod=row["lod"], cpu_cell_slots=cell_slots,
                mixed=mixed, occupancy_pages=occ, terrain_descriptors=union,
                water_descriptors=water, cpu_voxel_bytes=cpu_vox,
                cpu_metadata_bytes=cpu_meta, cpu_scene_bytes=cpu_vox + cpu_meta,
                gpu_occupancy_bytes=gpu_occ, gpu_metadata_bytes=gpu_meta,
                gpu_mesh_bytes=gpu_mesh,
                gpu_scene_bytes=gpu_occ + gpu_meta + gpu_mesh,
                quads=row["terrain_quads"] + row["water_quads"])


def vegetation(v, guard):
    template_cells = sum(sum(x['bricks'] for x in row['variants'].values()) * CELLS
                         for row in v['per_lod'])
    template_cpu = sum(sum(x['bricks'] for x in row['variants'].values()) * CELLS
                       * (2 if row['lod'] == 0 else 4) for row in v['per_lod'])
    template_meta = template_cells // CELLS * 64
    refs = v['guard_refs'] if guard else v['count']
    unique = v['guard_unique'] if guard else v['count']
    return dict(cpu_cell_slots=template_cells,
                cpu_scene_bytes=template_cpu + template_meta + unique * 64,
                gpu_scene_bytes=v['shared_total']['gpu_both'] + refs * (48 + 2*4),
                gpu_visible_lists=refs*8, instance_refs=refs, unique_instances=unique)


def calculate(t, v):
    out = dict(constants=dict(MiB=MIB, cpu_tables=CPU_TABLES, gpu_tables=GPU_TABLES,
                              gpu_fixed=GPU_FIXED, cpu_reserve=CPU_RESERVE),
               scenarios={})
    for guard, group in ((False, 'per_lod'), (True, 'guard_per_lod')):
        scenarios = {}
        for name, levels in t[group].items():
            rows = [terrain_row(row) for row in levels]
            totals = {k:sum(row[k] for row in rows) for k in rows[0] if k != 'lod'}
            trees = vegetation(v, guard) if name == 'waldboden' else None
            total_cpu = totals['cpu_scene_bytes'] + CPU_TABLES
            total_gpu = totals['gpu_scene_bytes'] + GPU_TABLES
            if trees:
                total_cpu += trees['cpu_scene_bytes']
                total_gpu += trees['gpu_scene_bytes']
            scenarios[name] = dict(rows=rows, terrain_totals=totals, vegetation=trees,
                                   cpu_world_bytes=total_cpu, gpu_world_bytes=total_gpu,
                                   cpu_with_reserve_bytes=total_cpu+sum(CPU_RESERVE.values()),
                                   gpu_with_reserve_bytes=total_gpu+sum(GPU_FIXED.values()))
        out['scenarios']['guard' if guard else 'nominal'] = scenarios
    # Kosten einer neuen, bislang impliziten vollständig materialisierten L0-Seite.
    out['damage_per_new_l0_page'] = dict(cpu_voxel=8192, cpu_descriptor=64,
                                       gpu_occ_and_descriptor=656,
                                       gpu_mesh_per_quad=32,
                                       extreme_checkerboard_mesh=12288*32)
    # Hypothetisches gleichmäßiges Scrollen: Außenkante + nachrückender Innenrand.
    # Der Szenenmittelwert ersetzt hier eine noch nicht gemessene echte Fahrstrecke.
    streams = {}
    for name, levels in t['guard_per_lod'].items():
        rows = out['scenarios']['guard'][name]['rows']
        coeff = []
        for row, data in zip(levels, rows):
            brick_m = 16*row['cell_m']
            col_per_meter = 2*(row['outer_radius_m']+row['inner_radius_m']) / brick_m**2
            density = row['horizontal_brick_columns']
            coeff.append(dict(columns_per_m=col_per_meter,
                              mixed_per_m=col_per_meter*data['mixed']/density,
                              cpu_bytes_per_m=col_per_meter*data['cpu_scene_bytes']/density,
                              gpu_bytes_per_m=col_per_meter*data['gpu_scene_bytes']/density))
        streams[name] = {k:sum(row[k] for row in coeff) for k in coeff[0]}
    out['scroll_estimate_per_meter'] = streams
    return out


def de(x, digits=0):
    return f'{x:,.{digits}f}'.replace(',', 'X').replace('.', ',').replace('X', '.')


def table(headers, rows):
    return '\n'.join(['| '+' | '.join(headers)+' |',
                      '| '+' | '.join('---' if i == 0 else '---:' for i in range(len(headers)))+' |']
                     + ['| '+' | '.join(map(str, row))+' |' for row in rows])


def render(t, v, out):
    names = {'lagune':'Flache Lagune', 'terrasse':'Terrassenhang', 'waldboden':'Dichter Wald'}
    parts = {}
    parts['summary'] = table(
        ['Szenario', 'CPU Welt nominal', 'CPU Welt mit Vorlauf', 'GPU Welt nominal',
         'GPU Welt mit Vorlauf', 'GPU inkl. fester Ansätze', 'CPU inkl. Arbeitsbudgets'],
        [[names[name]] + [de(x/MIB,2)+' MiB' for x in (
            out['scenarios']['nominal'][name]['cpu_world_bytes'],
            out['scenarios']['guard'][name]['cpu_world_bytes'],
            out['scenarios']['nominal'][name]['gpu_world_bytes'],
            out['scenarios']['guard'][name]['gpu_world_bytes'],
            out['scenarios']['guard'][name]['gpu_with_reserve_bytes'],
            out['scenarios']['guard'][name]['cpu_with_reserve_bytes'])] for name in names])
    for name in names:
        for group in ('nominal', 'guard'):
            src = t['per_lod' if group == 'nominal' else 'guard_per_lod'][name]
            data = out['scenarios'][group][name]['rows']
            parts[f'{name}_{group}'] = table(
                ['LOD / Zellkante', 'Mixed-Bricks CPU', 'Zellplätze CPU', 'CPU Zellen',
                 'GPU Belegung', 'Quads inkl. Wasser', 'GPU Mesh', 'GPU Deskriptoren'],
                [[f"L{a['lod']} / {de(a['cell_m'],3).rstrip('0').rstrip(',')} m",
                  de(b['mixed']), de(b['cpu_cell_slots']), de(b['cpu_voxel_bytes']/MIB,2)+' MiB',
                  de(b['gpu_occupancy_bytes']/MIB,2)+' MiB', de(b['quads']),
                  de(b['gpu_mesh_bytes']/MIB,2)+' MiB',de(b['gpu_metadata_bytes']/MIB,2)+' MiB']
                 for a,b in zip(src,data)])
    parts['geometry'] = table(
        ['Szenario / Zustand', 'Luft/Fest gemischt', 'Voll, Materialwechsel',
         'Homogen, exponiert', 'Terrain-Quads', 'Wasser-Quads'],
        [[('Waldboden ohne Baeume' if name == 'waldboden' else names[name])
          + (' nominal' if key == 'totals' else ' mit Vorlauf')]
         + [de(t[key][name][k]) for k in ('mixed_air_solid','mixed_fully_solid_material',
                 'uniform_exposed','terrain_quads','water_quads')]
         for name in names for key in ('totals','guard_totals')])
    parts['trees'] = table(
        ['LOD', 'Instanzen nominal', 'LOD-Verweise mit Vorlauf', 'Vorlagen-Bricks',
         'Vorlagen-Quads', 'Quads pro Pass ohne Culling'],
        [[f"L{row['lod']}",de(row['count']),de(row['guard_refs']),
          de(sum(x['bricks'] for x in row['variants'].values())),
          de(sum(x['quads'] for x in row['variants'].values())),de(row['pre_cull_quads'])]
         for row in v['per_lod']])
    parts['bytes'] = table(
        ['Szenario mit Vorlauf', 'CPU Welt in Byte', 'GPU Welt in Byte',
         'CPU inkl. Arbeitsbudgets in Byte', 'GPU inkl. fester Ansätze in Byte'],
        [[names[name]]+[de(out['scenarios']['guard'][name][k]) for k in (
            'cpu_world_bytes','gpu_world_bytes','cpu_with_reserve_bytes','gpu_with_reserve_bytes')]
         for name in names])
    parts['scroll'] = table(
        ['Szenario', 'Mixed-Bricks/s bei 10 m/s', 'CPU-Zulauf bei 10 m/s',
         'GPU-Zulauf bei 10 m/s', 'GPU-Zulauf bei 50 m/s'],
        [[('Waldboden ohne Baeume' if name == 'waldboden' else names[name]),de(row['mixed_per_m']*10),
          de(row['cpu_bytes_per_m']*10/MIB,2)+' MiB/s',
          de(row['gpu_bytes_per_m']*10/MIB,2)+' MiB/s',
          de(row['gpu_bytes_per_m']*50/MIB,2)+' MiB/s']
         for name,row in out['scroll_estimate_per_meter'].items()])
    return parts


if __name__ == '__main__':
    terrain = json.loads((ROOT/'terrain_counts.json').read_text())
    trees = json.loads((ROOT/'vegetation_budget.json').read_text())
    result = calculate(terrain, trees)
    (ROOT/'common_budget.json').write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n')
    fragments = render(terrain, trees, result)
    (ROOT/'budget_tables.json').write_text(json.dumps(fragments,indent=2,ensure_ascii=False)+'\n')
    print(fragments['summary'])
    print('\n'+fragments['bytes'])
```

## Quellen und Eingaben

- **[S1] Hestia V2 Speicherformat und Streaming, 30. November 2026:** [vorheriger Speicherbericht](https://chatgpt.com/library?file_id=libfile_fde3_f-c4e3b6c2eea48191bcfb613616e9ed63_85d48a295cd48191910a57a5794afbfb&account_id=personal), insbesondere bisherige Ringrechnung, Persistenzvertrag und Speicherannahmen.
- **[S2] Hestia Engine V2 Fernsicht und WebGPU, 30. November 2026:** [Fernsichtbericht](https://chatgpt.com/library?file_id=libfile_fde3_f-e008792734008191aa22503725e1c6d5_85d48a295cd48191910a57a5794afbfb&account_id=personal), insbesondere 64-m-Feinbereich, 72³-Tabellen, Quad32 und vorheriges GPU-Profil.
- **[S3] Übergebener Quellstand:** `Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(5).zip`; laut `LIESMICH.txt` Branch `feature/hestia-engine-v2-phase-2-3b`, Commit `1a115d774ccbdcff30b8febc261686c26dca7d76`; SHA-256 des ZIPs `7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f`; geprüft wurden [structure.rs](sandbox:/workspace/scratch/a0af250a9844/source_snapshot/engine/hestia-core/src/structure.rs) und [renderer.ts](sandbox:/workspace/scratch/a0af250a9844/source_snapshot/apps/weltraum-browser/src/engine-v2/renderer.ts).
- **[S4] Neue Berechnung:** die vollständigen Skripte in Anhang B; sämtliche neuen Landschafts-, Vegetations-, Byte- und Scrollzahlen stammen daraus beziehungsweise aus explizit angegebenen Formeln.
- **[S5] Projektvorgaben:** Nutzerangaben zu 0,125-m-Zellen, 16³-Blöcken, 60-Hz-Rust/WASM-Kern, WebGPU, Hardware und bisherigen Zeitmessungen; öffentliches [Projekt-Repository](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/codex/hestia-cut-publication-followup-2026-11-22) als Projektbezug, nicht als Nachweis des noch nicht veröffentlichten neuen Kerns.

Für diese Neuberechnung wurden keine externen Kompressionsraten, keine behaupteten WebGPU-Durchsätze und keine typischen Waldwerte als Messdaten übernommen. Die Pflanzdichte, Formen, Speicherlayouts und Kapazitäten sind offengelegte Szenario- und Entwurfsannahmen.
