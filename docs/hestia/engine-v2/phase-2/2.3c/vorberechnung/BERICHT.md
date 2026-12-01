# Hestia Engine V2 · Paket 2.3c · Vorberechnung statt Laufzeitarbeit

Stand 30.11.2026. Reine Lese- und Auswertungsarbeit, kein Build, kein Mess- oder Browserlauf, keine Änderung im Repository.

**Grundlage**
- Worktree `C:/IFI_SourceCode/Temp/Hestia/.worktrees/hestia-engine-v2-phase-2-3c`, Branch `feature/hestia-engine-v2-phase-2-3c`, HEAD `5dd816da`. Die Kernnacharbeit liegt **unversioniert** im Arbeitsbaum (`physics.rs`, `retirement.rs`, `structure.rs`, `work.rs`). Quellverweise beziehen sich auf diesen Arbeitsstand. `sprengplatz.rs`, `stability.rs` und `impact.rs` sind gegenüber HEAD unverändert.
- Browser-Basis `paket-23c-02`: `raw.json` und die 55 gültigen Fälle unter `repeat-01..03/*/browser.json` mit Phasenzeiten je Schritt. Commit der Messung `6e80b172`, also **vor** der Kernnacharbeit.
- Native Reihe `native-01/*.json` (je Schritt ein StepReport), ebenfalls `6e80b172`.
- Nach der Nacharbeit gibt es nur die Zahlen in `kern/STATUS.md` (je ein ungetakteter Diagnoselauf). Rohdateien dazu liegen nicht im Repository.
- Auswerteskripte: `C:/IFI_SourceCode/Temp/Hestia/vorberechnung/analyse/*.mjs` (Node 22 aus `node22-toolchain`). Sie lesen nur.

Kennzeichnung: **[belegt]** heißt aus Rohdaten oder Quelltext abgeleitet. **[vermutet]** heißt plausibel, aber ohne direkte Messung. **[Rechnung]** heißt aus Größen im Code berechnet.

## Kurzfassung

1. **Die verbleibenden langen Schritte sind Rapier-Physik.** In der Browser-Basis lagen 84 % der Zeit aller Kugelschritte über 25 ms in der Physik (309 von 320 Schritten physikdominiert). Nach der Nacharbeit bestand der längste SIMD-Schritt aus 22,62 ms Physik und 2,63 ms Freigabe. Nativ brauchte allein der Physikschritt 25,06 ms. Vorberechnung kann die Arbeit von Rapier zur Laufzeit nicht übernehmen (Kontaktaufbau, Löser). Sie kann höchstens die rund 2,6 ms Nicht-Physik aus dem kritischen Schritt entfernen. **[belegt]**
2. **Der größte Hebel für Vorabarbeit ist die Wartezeit, nicht die Spitze.** Die Bruchbildung bucht 1 Arbeitseinheit je Zelle und Durchgang. Real kostet eine solche Einheit im Browser 0,03–0,06 µs statt der angesetzten 1 µs. Deshalb blockiert die Erzeugung je Kugel 17 Schritte, mehr als die Hälfte der Freigabewelle von 29–33 Schritten. Die Standprüfung nach einem Bauwerkseingriff dauert 11–34 Schritte (Haus: 0,57 s, bevor etwas fällt). Beides lässt sich durch richtige Kostensätze und vorberechnete Block- und Regionssummen auf wenige Schritte drücken. **[belegt / Gewinn vermutet]**
3. **Der Ruheübergang ist kein Rechenproblem.** Die Weckwellen entstehen, wenn ein Geländecollider getauscht wird und Rapier Kontaktpartner samt Insel weckt. Die Rasterung bei der Rückführung hängt von der Endpose ab und lässt sich nicht vorab berechnen. Vorberechnung verkürzt hier nur die Vorbereitungsschritte. Die Ursache bleibt. **[belegt laut STATUS, Astra, Gemini; Rest vermutet]**
4. **Empfehlung für 2.3c:** Kostensatz der Bruchbildung kalibrieren (V1), Geländeformen für wartende Bruchstücke vorbereiten (V4), Physiklast bei der Zulassung deterministisch vorhersagen (V5). Optional Blocksummen für die Standprüfung (V2). Für 2.4 gehören Regions- und Fugentabellen als begrenzter Zwischenspeicher, Regionsdaten je Bauwerk, einheitliche Blöcke mit gemeinsamen Collider-Vorlagen und die Teilschrittwahl nach Kontaktnähe.

---

## 1. Wo die Zeit heute steckt

### 1.1 Browser-Basis: Schritte über 25 ms nach Phase [belegt]

Quelle: alle `paket-23c-02/repeat-0*/*/browser.json`, RTX und Arc zusammen, Skript `b4.mjs`. Die Phasen sind disjunkt. „Rest" ist die Gesamtzeit minus Summe der Phasen.

| Szene | Schritte > 25 ms | Physik | Freigabe (Bildung + Übergabe) | davon Geländecollider | Rückführung | Zusammenhang | Standprüfung | Körperteilung | Rest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Zehn Kugeln | 320 | **84,3 %** | 4,9 % | 4,5 % | 5,4 % | 1,7 % | – | – | 3,4 % |
| Haus | 52 | **73,7 %** | 3,1 % | 1,8 % | 4,6 % | 0,2 % | – | 0,5 % | 17,5 % |
| Platte | 9 | 12,8 % | **56,6 %** | 12,6 % | – | 16,2 % | 9,8 % | – | 4,7 % |
| Turm | 5 | 34,5 % | 28,8 % | 4,7 % | – | 18,3 % | 0,1 % | 15,5 % | 2,8 % |
| Halle | 2 | 34,8 % | 46,0 % | 2,1 % | – | – | – | 14,9 % | 4,3 % |

- **Zehn Kugeln:** Alle 320 Schritte liefen mit einem Physik-Teilschritt. Wache Körper: Median 156, Maximum 241. Der längste Schritt (RTX, Schritt 1.392) brauchte 83,7 ms, davon 81,8 ms Physik bei 186 wachen Körpern und null Freigabe.
- **Haus:** 44 von 52 langen Schritten hatten mehr als einen Physik-Teilschritt. Der längste (Arc, 218,4 ms) bestand aus 217,5 ms Physik in zwei Teilschritten bei 74 wachen Körpern und 17 Arbeitseinheiten.
- **Platte, Halle, Turm:** Hier dominierte vor der Nacharbeit die Freigabe großer Körper (Platte RTX 171,3 ms, davon 86,1 ms Bildung und 51,6 ms Übergabe bei 113.806 Einheiten). Die Nacharbeit hat das gestaffelt. Nach `kern/STATUS.md` liegen Platte WASM jetzt bei 21,15 ms und Halle WASM bei 20,16 ms.

### 1.2 Was die Physik teuer macht [belegt]

Physikzeit je Teilschritt nach wachen Körpern, Zehn Kugeln RTX (Skript `b5.mjs`, n = Schritte):

| Wache Körper | n | Median | p95 |
|---|---:|---:|---:|
| 40–79 | 1.188 | 1,7 ms | 16,4 ms |
| 80–119 | 984 | 4,3 ms | 14,5 ms |
| 120–159 | 1.410 | 6,8 ms | 19,2 ms |
| 160–199 | 990 | 9,4 ms | 19,6 ms |
| 200–239 | 270 | 12,4 ms | 25,5 ms |
| ≥ 240 | 81 | 19,0 ms | 29,8 ms |

Bei mindestens 100 wachen Körpern ist die Physik in Freigabeschritten etwa doppelt so teuer: Median **15,9 ms** gegenüber **7,3 ms** ohne Ereignis (RTX; Arc 14,8 gegenüber 6,4 ms). Im Schritt nach einer Freigabe liegt der Median bei 20,5 ms (n = 33), nach einer Rückführung bei 8,7 ms. Das ist der Kontaktaufbau von Rapier für neu eingefügte, sich berührende Körper.

Auslöser der 320 langen Kugelschritte (Skript `b6.mjs`):

| Lage | Schritte | Anteil | Wache Körper (Median) |
|---|---:|---:|---:|
| Freigabe im selben Schritt | 116 | 36 % | 133 |
| Freigabe in einem der zwei Schritte davor | 53 | 17 % | 182 |
| Rückführung im selben oder in den zwei Schritten davor | 42 | 13 % | 212 |
| Ohne Ereignis, nur Last durch wache Körper | 109 | 34 % | 208 |

Nach der Nacharbeit (`kern/STATUS.md`, kein Rohdatensatz): Der längste SIMD-Schritt der zehn Kugeln brauchte 25,43 ms, davon 22,62 ms in einem Physikschritt und 2,63 ms Freigabe. Nativ waren es 27,40 ms, davon 25,06 ms Physik. Beim ersten Hallenbruch fielen 18,35 ms Physik an, als 25 Geschwister-Bruchstücke gleichzeitig eingefügt wurden, und 1,68 ms Übergabe.

Über ganze native Läufe (`native-01`, Skript `n2.mjs`) entfallen bei den zehn Kugeln 8.235 von 9.526 ms auf die Physik (86 %), beim Haus 2.406 von 3.055 ms (79 %).

**Folgerung:** Vorberechnung erreicht höchstens den Nicht-Physik-Anteil. Im kritischen SIMD-Schritt sind das 2,8 von 25,4 ms (etwa 11 %). Nativ bleibt der Schritt allein durch die Physik über 25 ms.

### 1.3 Zusammensetzung von Freigabe und Rückführung [belegt]

Mittelwerte je Schritt mit Freigabe bzw. Rückführung im Browser (Skript `b8.mjs`):

| Fall | Freigabe je Schritt | davon Bildung | davon Geländecollider | Rückführung je Schritt | davon Collider |
|---|---:|---:|---:|---:|---:|
| Kugeln RTX | 3,02 ms (3,85 Körper) | 0,22 ms | **2,69 ms** | 4,89 ms | 2,40 ms |
| Kugeln Arc | 2,62 ms | 0,20 ms | **2,31 ms** | 4,20 ms | 1,98 ms |
| Haus Arc | 1,26 ms | 0,49 ms | 0,67 ms | 3,35 ms | 0,82 ms |

Etwa 89 % der Freigabezeit bei den Kugeln entfallen auf den Neuaufbau der betroffenen 16³-Geländeblöcke (`physics.rs:1329` → `rebuild_terrain_colliders` → `terrain_shape_from_cells`, `physics.rs:2601`). Der Voxel-Collider eines Bruchstücks selbst kostet wenig.

### 1.4 Echte Kosten je Arbeitseinheit [belegt]

Gezählt wurden nur Schritte, in denen genau eine Planungsphase lief (Skript `b7.mjs`). Nennwert der Rechnung: 6.000 Einheiten entsprechen 6 ms, also 1 µs je Einheit.

| Phase | Kugeln RTX | Kugeln Arc | Haus Arc | Halle RTX | Platte RTX |
|---|---:|---:|---:|---:|---:|
| Bruchbildung (`sprengplatz.rs:282`) | **0,059 µs** | **0,053 µs** | **0,036 µs** | **0,027 µs** | – |
| Standprüfung | 0,30 µs | 0,36 µs | 0,31 µs | 0,43 µs | 1,02 µs |
| Zusammenhang | 1,14 µs | 0,98 µs | 0,33 µs | 0,43 µs | 1,12 µs |
| Freigabe | 0,66 µs | 0,57 µs | 0,75 µs | 0,15 µs | – |
| Rückführung | 1,03 µs | 0,88 µs | 1,12 µs | 0,60 µs | – |
| Körperteilung | – | – | 0,45 µs | 0,29 µs | – |

Die Bruchbildung ist um den Faktor 17–37 zu teuer gebucht. Ein voller Schritt Bruchbildung kostet real 0,16–0,35 ms.

### 1.5 Wartezeit je Eingriff [belegt, native-01]

Je Kugel (`repeat-sphere-r1`, Skript `n4.mjs`):

- **Bruchbildung: 17 Schritte.** Der Schadensquader misst 37³ = 50.653 Zellen und wird zweimal durchlaufen. Das ergibt 101.306 Einheiten, bei 6.000 je Schritt also 17 Schritte.
- Standprüfung und Zusammenhang: 4 Schritte. Bei der ersten Kugel dauerte die Standprüfung 21 Schritte (28,8 ms), weil sie den Felsblock oberhalb von y = 32 zellweise flutet.
- Freigabe: 8–9 Schritte.
- Freigabewellen: 51, 30, 29, 32, 33, 48, 33, 57, 34 und 78 Schritte. Das Ziel von 0,3 s entspricht 18 Schritten.

Standprüfung nach dem Bauwerkseingriff (Skript `n5.mjs`): Halle 18 Schritte (44,0 ms), Turm 11 (27,6 ms), Haus **34** (40,9 ms), Platte 17 (40,6 ms). Beim Haus kam der erste Körper 38 Schritte nach dem Eingriff.

Planung der Körperteilung beim ersten Aufprall: Halle 11 Schritte mit 63.237 Einheiten (45,5 ms), Turm 6 Schritte mit 32.901 Einheiten (21,9 ms). Diese Werte stammen aus der Zeit vor der Nacharbeit. Die Klassifikation in `impact.rs:265–343` ist unverändert.

### 1.6 Ruheübergang [belegt aus vorhandenen Berichten]

- Die Halle (`native-01`, vor der Nacharbeit) zeigt fünf Weckwellen im genauen Takt 30 + 30 Schritte, ohne einen bewegten Körper (Gemini, U1). Beim Haus fallen 17 von 17 Wechseln von null auf mindestens einen wachen Körper auf einen Rückführungsschritt (Astra, Gemini).
- Nach der Nacharbeit (`kern/STATUS.md`) lauten die Werte für das Haus nativ 85, Scalar 12 und SIMD 360 Schritte. Ursache laut STATUS: Rapier aktiviert nach der ersten großen Stapelübergabe die unmittelbaren Kontaktpartner und deren Insel.
- Rückführungsschritte kosten 2,2–4,9 ms, davon 0,6–2,4 ms Collider (1.3). Sie verlängern den Ruheübergang nicht durch Rechenzeit, sondern durch das Wecken.

---

## 2. Vorschläge, geordnet nach Gewinn, Aufwand und Risiko

Speicherbasis Sprengplatz [Rechnung]: 512 × 128 × 512 = 33,55 Mio. Zellplätze in 8.192 Blöcken. Belegt sind 8.623.620 Zellen (`initialCells`) in etwa 2.160 Blöcken (Schätzung aus `sprengplatz.rs:36–56`). Die Belegung kostet heute 4 KiB je Block, zusammen 8,4 MiB. Die Bauwerke haben 85.000 Zellen (Haus) bis 148.000 Zellen (Halle) in je etwa 30–60 Blöcken.

### Übersicht

| Nr. | Vorschlag | Zeitpunkt | Speicher | Wirkung | Aufwand | Risiko | Paket |
|---|---|---|---|---|---|---|---|
| V1 | Kostensatz Bruchbildung kalibrieren | entfällt (Konstante) | 0 | Freigabewelle Kugel −15 bis −16 Schritte | sehr klein | klein | 2.3c |
| V4 | Geländeformen für wartende Bruchstücke vorbereiten | im Budget der Warteschritte | < 1 MiB | Freigabeschritt −2,3 bis −2,7 ms | mittel | mittel | 2.3c |
| V5 | Physiklast bei der Zulassung vorhersagen (Kostentabelle als Daten) | offline kalibriert, Laufzeit nur Nachschlagen | 0 | trifft 53 % der langen Kugelschritte | mittel | mittel | 2.3c |
| V2 | Blocksummen für die Standprüfung | beim Labelaufbau, für Bauwerke beim Laden | 0,3–0,8 MiB | Standprüfung 11–34 → 1–3 Schritte | mittel | mittel | 2.3c optional, sonst 2.4 |
| V3 | Regions- und Fugentabelle je Block als Zwischenspeicher | bei erster Berührung, deterministisch | 12–13,5 KiB je berührtem Block | Standprüfung und Teilung schneller, Bruchbildung kaum | mittel | klein | 2.4 |
| V6 | Regionsdaten je Bauwerk, Hierarchie 4 → 2 → 1 | beim Bauwerksaufbau | 0,5–2 MiB je Bauwerk | Teilung 6–11 → 1–2 Schritte | groß | mittel bis hoch | 2.4 |
| V7 | Teilschritte nur bei Kontaktnähe (grobe Belegungspyramide) | beim Laden und bei Blockänderung | < 0,1 MiB | Haus: 44/52 lange Schritte mit > 1 Teilschritt betroffen | mittel | hoch | 2.4 |
| V8 | Einheitliche Blöcke und gemeinsame Collider-Vorlagen | Erzeugung und Streaming | spart Speicher | Ladezeit und Speicher, Schrittzeit 0 | mittel | klein | 2.4 |
| V9 | Spekulation im Leerlauf | zwischen Schritten | wie Zwischenspeicher | nur Wandzeit, kleine Gewinne | groß | Determinismusfalle | nicht in 2.3c |

### V1 · Kostensatz der Bruchbildung kalibrieren (Voraussetzung für alle Vorschläge)

- **Befund [belegt]:** `FracturePlan::advance` bucht 1 Einheit je Zelle und Durchgang (`sprengplatz.rs:282`). Real kostet das 0,03–0,06 µs (1.4). Die Bruchbildung blockiert dadurch 17 Schritte je Kugel (1.5).
- **Änderung:** 1 Einheit je 16 Zellen und Durchgang, oder der gemessene Satz als Konstante. Keine Vorberechnung nötig.
- **Gewinn [Rechnung]:** Bruchbildung 17 → 1–2 Schritte. Typische Freigabewelle 29–33 → etwa 14–17 Schritte. Damit wäre das Ziel von 0,3 s (18 Schritte) erreichbar. Die Schrittzeit steigt im Bruchbildungsschritt um höchstens etwa 0,35 ms.
- **Warum vorrangig:** Solange die Kostensätze nicht der realen Arbeit folgen, verkürzt keine Vorberechnung eine Wartezeit. Das Budget gibt Schritte erst frei, wenn die Buchung sinkt.
- **Grenzen:** Jede geänderte Konstante verschiebt die Freigabezeitpunkte. Körper, Hashes und Endlagen ändern sich deshalb gegenüber dem bisherigen Build. Die Wiederholbarkeit im selben Build bleibt erhalten. Referenzwerte in STATUS und Messfällen müssen neu aufgenommen werden.
- **D1–D7 und AGENTS.md:** verträglich. Regel 1 bleibt erfüllt, weil die Kosten Konstanten sind und keine gemessenen Zeiten.

### V4 · Geländeformen für wartende Bruchstücke vorbereiten

- **Befund [belegt]:** 89 % der Freigabezeit sind Neuaufbau der Blockcollider (1.3). Die Freigabe fällt mit dem teuersten Physikschritt zusammen (1.2). Die Bruchstücke warten ohnehin mehrere Schritte in der Warteschlange.
- **Datenstruktur:** Je Block ein Revisionszähler in `Terrain` (`structure.rs`), erhöht bei `insert`, `remove` und `apply`. Je Eintrag der Warteschlange `Vec<(Cell, revision, Option<SharedShape>)>` für die Form „Block ohne dieses und alle davor eingereihten Bruchstücke". Vorbild ist die gestaffelte Vorbereitung in `LargeRelease` (`physics.rs:1220–1262`) und in `RetirementBatch.prepared_shapes`.
- **Zeitpunkt:** in Warteschritten mit Restbudget, in Reihenfolge der Warteschlange, gebucht mit `STAGED_COLLIDER_BLOCK_UNITS`. Bei der Freigabe gilt eine Form nur, wenn die Blockrevision stimmt und dieselben Bruchstücke im selben Schritt freigegeben werden. Sonst folgt der heutige Neuaufbau.
- **Speicher [Rechnung]:** höchstens ein vorbereiteter Voxel-Collider je betroffenem Block. Eine Kugel betrifft 27–64 Blöcke, zusammen unter 1 MiB.
- **Gewinn [vermutet]:** Der Freigabeschritt wird um 2,3–2,7 ms kürzer. Im kritischen SIMD-Schritt nach der Nacharbeit (22,62 + 2,63 ms) würde der Schritt auf etwa 23 ms sinken, wenn die 2,63 ms wie in der Basis zu rund 89 % Collider sind. Das ist nicht nachgemessen.
- **Grenzen:** Mehrere Bruchstücke teilen sich Blöcke. Wenn die Zulassung anders auswählt als vorbereitet, ist die Vorbereitung verloren. Der Kontaktaufbau in Rapier bleibt unverändert. Die Parry-Einschränkung (`physics.rs:2302–2303`, leerer innerer Teilblock) bleibt gewahrt, weil weiterhin aus der Endbelegung neu gebaut wird.
- **D1–D7 und AGENTS.md:** verträglich. Keine Posen- oder Geschwindigkeitseingriffe.

### V5 · Physiklast bei der Zulassung vorhersagen

- **Befund [belegt]:** 53 % der langen Kugelschritte liegen im oder kurz nach einem Freigabeschritt (1.2). Freigabeschritte verdoppeln den Physikmedian. Heute begrenzen nur `RELEASE_BODIES_PER_STEP = 3` (`physics.rs:47`) und die halbe Reserve ab 80 wachen Körpern (`physics.rs:699`).
- **Datenstruktur:** eine kleine Kostentabelle als Daten, offline aus den vorhandenen Schrittdaten kalibriert:
  - Physik-Einheiten = a × wache Körper × Teilschritte + b × Kontaktflächen neuer Körper.
  - Die Kontaktfläche eines Bruchstücks ist die Zahl seiner Zellflächen zu Gelände, wachen Körpern und Geschwistern. Für Geländebruchstücke ergibt sie sich aus `Component.boundary`, die der Zusammenhang schon aufzählt (`structure.rs:119–124`). Für Bauwerke kommt sie aus V6.
- **Zeitpunkt:** Die Koeffizienten werden offline bestimmt. Zur Laufzeit läuft nur eine Summe über den bekannten Zustand. Freigabe, Teilung und Rückführung werden nur zugelassen, wenn Vorhersage plus Arbeit unter einer festen Grenze bleibt.
- **Gewinn [vermutet]:** Freigaben fallen nicht mehr auf Schritte mit hoher Grundlast. Die 25,4 ms im kritischen SIMD-Schritt wären vermieden worden. Für die 34 % ereignisfreien Lastschritte wirkt V5 nicht.
- **Grenzen:** Die Freigabewelle wird länger. Das braucht V1 als Ausgleich. Wenn mehr Teile warten, greift der Notausgang öfter, und die Grenze von 10 % Partikelzellen bei zehn Kugeln wird enger. Die Koeffizienten unterscheiden sich zwischen Bauart und Rechner. Sie dürfen nur als feste Konstanten wirken, nie aus Messungen nachgeführt werden (Regel 1, Fehlerprobe „Budget aus Physikreserve" in STATUS).
- **D1–D7 und AGENTS.md:** verträglich.

### V2 · Blocksummen für die Standprüfung

- **Befund [belegt]:** `StabilitySearch` flutet jede betroffene Komponente zellweise mit `HashSet<Cell>` und bucht 1 Einheit je Zelle für Masse und Moment und 1 Einheit je Zelle für die Kraglänge (`stability.rs:142`, `187`). Das ergibt 11–34 Schritte und 27–44 ms je Eingriff (1.5). Der Zusammenhang nutzt dagegen schon einen Graphen aus Block-Komponenten (`structure.rs:338`, `ConnectivitySearch`).
- **Datenstruktur:** Die Block-Komponente (`Component` in `structure.rs`) erhält:
  - Masse, Σm·x und Σm·z,
  - die Zahl der Zellen,
  - die Kontaktflächen zum Fundament als Eckpunkte für die Hülle,
  - die Grundrissbox der Zellen.
  Die Standprüfung läuft dann über Komponentenknoten statt über Zellen. Zellweise prüft sie nur Knoten, deren Grundrissbox über Hülle plus Kraglänge hinausragt.
- **Zeitpunkt:** beim Labelaufbau, der heute ohnehin flutet. Für Bauwerke deterministisch einmal beim Laden.
- **Speicher [Rechnung]:** etwa 100 B je Komponente. Die Labels selbst brauchen 8 KiB je Block (u16). Heute speichert `Component.members` jede Zelle als `Voxel` mit 16 B, dazu kommt die Randliste. Das sind rund 130 KiB je vollem Block. Vorwärmen beim Laden setzt deshalb eine kompakte Darstellung voraus: Mitglieder aus den Labelslots lesen statt kopieren. Haus mit etwa 40 Blöcken: 0,3 MiB. Sprengplatz, nur Blöcke über dem Fundament (etwa 100): 0,8 MiB.
- **Gewinn [vermutet]:** Kipp- und Kragprüfung 11–34 → 1–3 Schritte. Das Haus beginnt bis zu 0,5 s früher zu fallen. Die Ablösung beim Kippen (`separate_tipping_component`, 6 Einheiten je Zelle) bleibt zellweise. Dort hilft V3.
- **Grenzen:** Das Ergebnis muss genau dem heutigen Verfahren entsprechen. Die vorhandenen Fehlerproben (Träger bleibt stehen, Kragarm) und die Wiederholungsläufe prüfen das. Ein Labelwechsel nach jeder Rückführung macht die Summen des Blocks ungültig. Das ist billig, weil der Block ohnehin neu gelabelt wird.
- **D1–D7 und AGENTS.md:** verträglich. Die Regel „keine allgemeine Spannungsberechnung" bleibt erhalten.

### V3 · Regions- und Fugentabelle je Block als Zwischenspeicher

- **Befund [belegt]:** `material_region` und `Voronoi::region` werten je Zelle 27 Kachelkeime mit Hash und Abstand aus (`sprengplatz.rs:457`, `476`). Die Funktion hängt nur von Startwert, Stoff, Zelle und Maßstab ab. Sie ist rein und in Weltkoordinaten verankert. Bruchbildung, Standprüfung (`Region::at`) und Körperteilung (`impact.rs`) rechnen sie unabhängig voneinander neu.
- **Datenstruktur:** je Block und Maßstab (1, 2, 4) ein lokaler Regionsindex als u8 (≤ 150 Regionen je Block bei 10 × 7 × 10, 4 KiB) und eine Fugenmaske mit 3 Bit je Zelle (1,5 KiB). Bruchstücke behalten ihre Gitterzellen, deshalb gilt die Tabelle auch für Körper.
- **Zeitpunkt:** bei erster Berührung eines Blocks, im Budget und mit fester Buchung (siehe V9). Freigabe nach LRU mit fester Größe.
- **Speicher [Rechnung]:** Alle Blöcke des Sprengplatzes in drei Maßstäben brauchen 2.160 × 13,5 KiB = 28 MiB. Das ist zu viel für Vorrat. Nur berührte Blöcke: 27–64 je Kugel, also 0,4–0,9 MiB. Bauwerke: unter 1 MiB.
- **Gewinn [vermutet]:** Die Bruchbildung kostet real nur etwa 6 ms je Kugel (1.4). Dort ist der Gewinn klein. Spürbar wird er in der Ablösung der Standprüfung und in der Körperteilung, wo je Zelle mehrfach `Region::at` läuft.
- **Grenzen:** Die Wiederholbarkeit verlangt bitgleiche Ergebnisse mit und ohne Tabelle. Ein Hash-Vergleich am gleichen Schritt mit und ohne Tabelle ist dafür der eine wertvolle neue Test.
- **D5:** genau erfüllt. Es ist dieselbe Funktion, nur zwischengespeichert.

### V6 · Regionsdaten je Bauwerk (Hierarchie grob → fein)

- **Befund [belegt]:** Die Teilung großer Körper klassifiziert jede Zelle per `HashMap`, flutet je Region und baut danach Collider. Das kostet 6–11 Schritte (1.5). Die Muster für die Maßstäbe 4, 2 und 1 stehen beim Bauwerksaufbau fest, weil Zellen ihre Gitterkoordinaten behalten.
- **Datenstruktur:** je Region und Maßstab:
  - Zellzahl und Box,
  - additive Massenmomente (Σm, Σm·r, Σm·r⊗r als 10 f64). Masse, Schwerpunkt und Trägheit jeder Vereinigung von Regionen ergeben sich aus Summen, wie `mass_from_cells` (`fragment.rs`) sie zellweise bildet.
  - Nachbarregionen mit Zahl der gemeinsamen Flächen (Kontaktmaß für V5),
  - ein Voxel-Collider als Vorlage in Regionskoordinaten.
- **Zeitpunkt:** `World::new` für die Gelände 1–5, deterministisch.
- **Speicher [Rechnung, grob]:** Haus mit etwa 290 Regionen bei Maßstab 1 (hallMasonry 7 × 6 × 7 = 294 Zellen je Kachel), etwa 330 über alle Maßstäbe, rund 200 B je Region. Mit Collider-Vorlagen sind es 0,5–2 MiB je Bauwerk. Für 1 km taugt das nur für platzierte Bauwerke und Vorlagen (ExecPlan Grundsatz 7).
- **Gewinn [vermutet]:** Teilung 6–11 → 1–2 Schritte, und der Bruch erscheint zeitnäher am Aufprall. Die Spitzen-ms bleiben gleich, denn der Hallenbruch kostet 18,35 ms Physik (STATUS).
- **Grenzen:**
  - Heute schneidet die Bruchtiefe Regionen zellgenau ab (`depth_squared` in `impact.rs`). Volles Nachschlagen verlangt die Regel „ganze Region, wenn ihr Keim innerhalb der Bruchtiefe liegt". Das ist eine fachliche Änderung und braucht eine Entscheidung des Eigentümers. Sie ist mit D5 vereinbar, weil weiterhin nur das Muster bricht.
  - Ohne diese Regel bleibt ein Teilgewinn: ganze Regionen aus Summen, angeschnittene zellweise.
  - Nach Abtrag (Splitter, Aufprallschäden) gelten Summen nur nach Abzug der entfernten Zellen.
  - Der Kontaktaufbau der Geschwister bleibt in Rapier.
- **D2:** Die Vorlagen bleiben Voxel-Form. Quader oder konvexe Ersatzformen scheiden aus.

### V7 · Teilschritte nur bei Kontaktnähe

- **Befund [belegt]:** `step_physics` wählt bis zu acht weltweite Teilschritte nach der schnellsten Körperoberfläche (`physics.rs:858`). Im Haus hatten 44 von 52 langen Browser-Schritten mehr als einen Teilschritt. Nativ waren es 547 von 3.600 Hausschritten und 194 Turmschritte.
- **Datenstruktur:** eine grobe Belegungspyramide (2 m je Block, belegt ja/nein, aus `Block.occupied`) und die Broadphase-Paare von Rapier. Teilschritte gibt es nur, wenn die gefegte Box eines schnellen Körpers im Schritt belegte Blöcke oder andere Körper erreichen kann.
- **Gewinn [vermutet]:** Schritte im freien Fall laufen mit einem Teilschritt.
- **Risiko hoch:** Die Eindringgrenze von 0,25 m ist hart. Die Fehlerprobe mit erzwungenem Einzelschritt ergab 0,348 m. Die Prüfung muss konservativ sein, mit Vorhersagedistanz und Rotation an der Hülle. Gehört nach 2.4 mit eigenem Nachweis.

### V8 · Einheitliche Blöcke und gemeinsame Collider-Vorlagen (2.4)

- Voll belegte Innenblöcke eines Stoffs brauchen keine Slots, keine Labels (eine Komponente) und keine eigene Form. Ihre Voxel-Form samt Nahtflächen ist identisch. Sie kann als `SharedShape` (Arc) geteilt und erst bei Änderung kopiert werden, wie Grundsatz 7 des ExecPlans es für Vorlagen vorsieht.
- Wirkung: Speicher und Ladezeit. Die Schrittzeit bleibt gleich, denn geänderte Blöcke werden weiter neu gebaut.
- Achtung: `join_rebuilt_to_unchanged` verändert heute die Form des unveränderten Nachbarn per `make_mut` (`physics.rs:2355`). Mit geteilten Vorlagen erzeugt das eine Kopie. Das ist korrekt, kostet aber einmal Speicher.

### V9 · Spekulation im Leerlauf und Zwischenspeicher dank Determinismus

- Die meisten Schritte brauchen 1–3 ms, es bleibt also reichlich Leerlauf. Ergebnisse dürfen davon aber nicht abhängen.
- **Determinismusfalle [belegt]:** `pay_for_labels` bucht nur, wenn die Labels fehlen (`structure.rs:392`). Wärmt der Worker Labels im Leerlauf vor, ändern sich die Buchungen, damit die Freigabezeitpunkte und damit die Ergebnisse. Das verletzt Regel 1 der Schnittstelle.
- **Regel für jeden Zwischenspeicher:** gleiche Buchung mit und ohne Treffer, oder Füllen nur zu festen Zeitpunkten (Laden, im Budget). Dann gewinnt man nur Wandzeit, keine Wartezeit.
- Der Worker ist einfädig. Vorabarbeit muss in kurzen Stücken laufen und darf den nächsten Schritt nicht verzögern. Ein zweiter Worker kann nur Rohdaten wie Zelllisten und Tabellen liefern, keine Rapier-Formen. Threads im Kern brauchen laut 2.3b eine nightly-Toolchain und COOP/COEP-Kopfzeilen.
- Empfehlung: nicht in 2.3c.

### Ausgeschlossen

| Idee | Grund |
|---|---|
| Aufgezeichneten Ablauf wiedergeben statt rechnen (Replay als Vorberechnung) | Fake-Progression nach AGENTS.md. Die Messfälle würden nicht mehr den Kern messen. |
| Kontaktmannigfaltigkeiten oder Inseln vorab an Rapier übergeben | Keine API. Ein Eingriff in die R03-Quellen widerspricht D6 und der Schreibgrenze. |
| Vereinfachte Kollisionsformen (Quader, konvex) für Bruchstücke | D2 legt die Voxel-Form endgültig fest. |
| Rückführungsraster vorab | Das Raster hängt von der Endpose ab. Vorab steht nur die Zellliste fest. |
| Ruhe durch `rigid.sleep()`, Geschwindigkeit null oder Posenkorrektur | AGENTS.md. Laut Astra setzt der lokale Fork in `sleep()` die Geschwindigkeiten auf null. |

### Zum Ruheübergang (Problem 2)

- Vorberechnung verkürzt nur die Vorbereitung eines Verbunds: Rasterung mit 2–4 Einheiten je Zelle und Collider mit 650 Einheiten je Block. Die Weckwellen selbst bleiben. **[vermutet]** Die Daten enthalten keine Planungsdauer je Verbund. Deshalb lässt sich der Anteil an den 360 SIMD-Schritten nicht beziffern.
- Den deterministischen Teil, den man vorab prüfen kann, kennt der Kern schon: welche schlafenden Körper außerhalb des Verbunds einen zu ändernden Block berühren (Kontaktgraph). Wer den Tausch zurückstellt oder diese Körper in den Verbund aufnimmt, greift die Ursache an. Das ist keine Vorberechnung im engeren Sinn und deckt sich mit Astra Punkt 1.
- Die Alternative „lagegetreu statischer Voxelverbund statt Rasterung" (Astra Punkt 2) bleibt eine Produktentscheidung. Ob Rapier beim Wechsel eines Körpers auf `Fixed` Nachbarn weckt, ist ungeprüft.

---

## 3. Empfehlung

### In 2.3c sinnvoll

1. **V1 Kostensatz der Bruchbildung kalibrieren.** Kleinste Änderung mit dem größten belegten Hebel auf die Freigabewelle. Danach Referenzen und Hashes neu aufnehmen.
2. **V4 Geländeformen für wartende Bruchstücke vorbereiten.** Zielt direkt auf die 2,63 ms Nicht-Physik im kritischen SIMD-Schritt.
3. **V5 Physiklast bei der Zulassung vorhersagen**, zunächst einfach: wache Körper × Teilschritte plus Kontaktflächen neuer Körper, feste Koeffizienten. Zielt auf das Zusammentreffen von Freigabe und Physikspitze.
4. **Optional V2**, wenn die sichtbare Verzögerung von bis zu 0,57 s zwischen Sprengung und Einsturz beim Haus stört.

**Realistische Erwartung [vermutet]:** SIMD-Spitze bei zehn Kugeln von 25,4 auf etwa 22–23 ms. Nativ und im Browser unter Last bleiben Spitzen über 25 ms möglich, solange ein Physikschritt bei 150–240 wachen Körpern 20–30 ms braucht. Vorberechnung ersetzt dort nicht die Begrenzung wacher Körper und Kontakte.

**Nachweis mit vorhandenen Mitteln:**
- `sprengplatz.exe <fall> repeat` und `wasm-repeat.mjs` für die Wiederholbarkeit,
- 72 Referenzfälle,
- die Fehlerproben aus STATUS,
- `wasm-calibrate.mjs … probe` für Teilzeiten.

Neue Tests nur dort, wo ein Fehler sonst unentdeckt bliebe. Für V3 ist das der Hash-Gleichstand mit und ohne Tabelle. Für V4 ist es eine Fehlerprobe, bei der eine veraltete vorbereitete Form ohne Revisionsprüfung verwendet wird.

### In 2.4 (große Welt)

- **V3** als begrenzter Zwischenspeicher je berührtem Block. Für 1 km gilt: Die Muster sind reine Funktionen und werden nicht gespeichert. Gespeichert werden nur Änderungen.
- **V6** für platzierte Bauwerke und Vorlagen.
- **V8** einheitliche Blöcke und gemeinsame Collider-Vorlagen.
- **V7** mit eigenem Eindringnachweis.
- **V2** in kompakter Labelform.

**Speicherrahmen für 1 km [Rechnung]:**
- Die Feinstufe allein für 4 m Boden ergibt 8.000 × 32 × 8.000 = 2,05 Mrd. Zellen in 500.000 Blöcken, also 2 GiB nur für Belegung. Fein gerechnet wird deshalb nur im Simulationsbereich.
- Bei 64 m Radius sind das etwa 6.400–9.700 Blöcke mit 25–38 MiB Belegung.
- Volle Regionstabellen für diesen Bereich kämen auf 85–130 MiB. Sie sind nur für berührte Blöcke tragbar.
- Einheitliche Innenblöcke halbieren die Belegung etwa.
- Wichtig für Speichern und Laden an Schrittgrenzen: Kein Zwischenspeicher darf in `state_hash` oder in die Ergebnisse eingehen. Alles muss aus Startwert und Änderungen gleich wieder entstehen.

---

## Anhang · Auswertung nachvollziehen

```powershell
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$d = 'C:/IFI_SourceCode/Temp/Hestia/.worktrees/hestia-engine-v2-phase-2-3c/docs/hestia/engine-v2/phase-2/2.3c'
Set-Location 'C:/IFI_SourceCode/Temp/Hestia/vorberechnung/analyse'
& $node b4.mjs "$d/paket-23c-02" 25                                  # Phasenanteile > 25 ms
& $node b5.mjs "$d/paket-23c-02" rtx-repeat-sphere-uncapped           # Physik nach wachen Körpern
& $node b6.mjs "$d/paket-23c-02" repeat-sphere 25                     # Auslöser langer Schritte
& $node b7.mjs "$d/paket-23c-02" rtx-repeat-sphere-uncapped           # µs je Arbeitseinheit
& $node b8.mjs "$d/paket-23c-02" rtx-repeat-sphere-uncapped           # Freigabe/Rückführung aufgeteilt
& $node n4.mjs "$d/native-01/repeat-sphere-r1.json"                   # Wartezeit je Kugel
& $node n5.mjs "$d/native-01/halle-r2.json" "$d/native-01/haus-r1.json" # Standprüfung, Teilung
```

Bei `b5.mjs`, `b7.mjs` und `b8.mjs` ist der Fallname ein exakter Ordnername. `b4.mjs` und `b6.mjs` fassen RTX und Arc zusammen.
