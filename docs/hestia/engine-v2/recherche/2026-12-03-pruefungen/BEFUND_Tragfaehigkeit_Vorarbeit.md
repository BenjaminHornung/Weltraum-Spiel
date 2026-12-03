# Befund: Vorarbeit „Tragfähigkeit, Stufe 1" (Kern Stand 3fed6c06)

Nur gelesen, nichts gebaut, nichts geändert, nichts ausgeführt. BELEGT = am Text gesehen (Datei:Zeile), VERMUTET = mein Schluss.
Kürzel: K = `sch1k3/engine/hestia-core/src/`, M = `sch1k2/engine/hestia-core/materials.json`, ST = `docs/hestia/engine-v2/STAND.md`, BR = `recherche/Bericht_Regel_R_2026-12-01.md`. Zahlen aus ST/BR sind Angaben anderer, nicht von mir nachgemessen.

## 1. Wie der Kern heute entscheidet

**Ablauf je Schritt (BELEGT, K/physics.rs:2935-3030, 3140-3185).**
1. Bei Gebäuden zuerst eine Vorab-Verbindungsprüfung (2956-2975): Teile ohne jeden Weg zum Boden fallen sofort.
2. Dann `StabilitySearch` (2978-3010). Sie gibt **Flächen** frei, keine Zellen.
3. Der Rest wird erneut geprüft, solange etwas gelöst wurde (3179-3181, „Wiederholung bis stabil").
4. Zuletzt die Zusammenhangssuche; was nicht mehr am Boden hängt, wird Körper oder Teilchen.

**A. Verbindung zum Boden (BELEGT).** Eine Zelle ist 1 Byte: Stoff plus Kennzeichen ROCK 0x80 und BEDROCK_COLUMN 0x40 (structure.rs:10-14); Rollen `GroundRole` (structure.rs:28, 934-943). Die Zusammenhangssuche arbeitet je 16er-Block mit Etiketten `Component{anchored, members, boundary}` (structure.rs:445-461); „anchored" heißt Zelle bei y = 0 (structure.rs:494). Die Standprüfung fragt über `GroundSearch.resolve` (stability.rs:262-317): Bedrock-Spalte ist sofort Boden, Fels wird flächenweise abgesucht. Gelöste Flächen (Bitmaske je Achse, structure.rs:419, 945-962) trennen.

**B. Aufstandsfläche und Schwerpunkt (BELEGT, stability.rs:395-446).** `Component` sammelt alle Nicht-Boden-Zellen, summiert Masse und Moment in **f64** (421-425; Masse = Dichte × 0,125³, material.rs:75). Jeder Boden-Nachbar ist ein Kontakt `(Face, Voxel)` (410-412); die Fläche wird in die Draufsicht projiziert (595-605) und baut die konvexe Hülle (613-658, ganzzahlige Ecken). Liegt der Schwerpunkt außerhalb (438-446), kippt das ganze Gebiet: `separate_tipping_component` (503-577) teilt es in Zufallskacheln (Voronoi, ab 3.000 Zellen gröber, Zeile 518) und löst die Flächen dazwischen. Die Draufsicht kennt Lage, **nicht Tragkraft**: jede Kontaktzelle zählt gleich.

**C. Kraglänge (BELEGT, stability.rs:448-499).** Je Zelle Abstand² zur Hülle gegen `(cantilever_m/0,125)²` (453-454). Zu weit entfernte Zellen bilden Regionen; Regionen mit Kontakt (`supported`) bleiben, der Rest wird abgetrennt. Fels zählt als Kontakt und umgeht die Kraglänge (ST:191, Punkt 7: dünne Felslippe trägt 20 m).

**D. Stützen (BELEGT).** Es gibt keine Stützenregel. Eine Stütze ist nur eine Reihe Kontaktzellen; ihre Dicke und Last zählt nicht (ST:147 „zwei Stützzellen tragen 11,5 t"; ST:203). „Stützgruppen" in bauwerke.rs:178-220 und `Edit::SupportGroup` (physics.rs:163) sind nur Hilfen für Prüfeingriffe.

**E. Bruch durch Aufprall (BELEGT, impact.rs).** `breaks`: Kraft > `strength_n` **und** Energie > `fracture_energy_j_kg` (57-60). `body_force` mindert die Kraft bei langen Stäben mit `compression_strength_ratio` (62-95, nur Ziegel/Mauerwerk). Bruchtiefe aus `excess = E/E_bruch − 1` und `fracture_cells` (245-260; Gelände: sprengplatz.rs:141-150, Radius 3 bis 24). Das wirkt auf Körper und Gelände, nicht auf Auflager.

**F. Lose Zellen.** BELEGT: eigene Struktur `rubble.ground`, getrennt vom `Terrain` (physics.rs:2850, 2626; Bilanz 2061-2063). VERMUTET: Weil die Standprüfung nur `Terrain` liest (stability.rs:215, 291), tragen lose Zellen schon heute nichts; das entspricht Regel (d) in ST:1060. Einen Test dafür habe ich nicht gesehen.

**Daten (BELEGT).** Zelle: Byte. Block 16³: `slots, occupancy, released_faces, occupied, material_digest, slot_revision` (structure.rs:413-421). Etiketten je Block (445-461). Suche: `GroundSearch`, `visited`, `Component` (stability.rs:229-240, 341). `StructureRegions`: je Zelle `fine`/`coarse`-Kachel (31-56). **Nicht vorhanden:** Last, Aufstandsfläche, Auflagerkraft, Bauteil-ID. „Bauteil" ist nur das Gebiet während einer Suche; danach wird es verworfen.

**Preise (BELEGT).** Budget `DEFAULT_WORK_BUDGET_MS = 6,0`, Einheiten = ms × 1000 = **6.000** (physics.rs:121, 2347); bei ≥ 80 wachen Körpern die Hälfte (2349-2353). Preise sind Brüche, aufgerundet (work.rs:57-74); `charge` bricht per `assert!` bei Überschreitung (work.rs:98-101), `try_charge` darf ablehnen. Suchen sind fortsetzbar (`Option`, Zustand in der Struktur). Standprüfung: Einrichtung 1/5, Prüfung wach 2/7, ruhig 2/5, Besuch 1/2 bzw. 5/4, wach gedeckelt auf 2.400 je Schritt; Zusammenhang 7/5 (Deckel 2.650/2.500); Geländebruch 2/9 (physics.rs:73-90, 2996-2998). Innen: 1 je besuchte Zelle (stability.rs:405), 1 je Hüllenpunkt (626), 1 je 8 Hüllenkanten (677-680), 5 je Zelle bei Trennung (471), 8 je neue Kachel (525), 1 je Kontakt (464).
VERMUTET (Preis × Besuche, nicht gemessen): ruhig etwa 0,5 bis 2,5 Einheiten je Zelle; 100.000 Zellen also grob 8 bis 40 Schritte. Gemessen (ST:280, 319): ganze Stadt beim Laden rund 1 s; Kernzeit p95 der Fälle 0,2 bis 8 ms.

## 2. Stoffwerte

Tabelle M, 15 Zeilen (BELEGT; Struktur material.rs:21-35):
| Feld | Einheit | Nutzer heute |
|---|---|---|
| densityKgM3 | kg/m³ (600 Holz bis 7.850 Stahl) | Masse → Schwerpunkt (stability.rs:421) |
| strengthN | N, eine Kraftschwelle, **kein** Pa (18.000 bis 750.000) | nur Aufprall (impact.rs:59) |
| fractureCells | Zellen [3] | Bruchmuster (impact.rs:248, 290; sprengplatz.rs:144) |
| fractureEnergyJKg | J/kg (7 bis 16) | Aufprallbruch (impact.rs:59, 247) |
| cantileverM | m | **einzige Größe der Standregel** (stability.rs:453) |
| compressionStrengthRatio | 8, nur Ziegel/Mauerwerk | nur `body_force` (impact.rs:69) |
| reposeAngleDeg | 32-40 Grad, ganzzahlig als tan²×10⁶ (material.rs:39-50) | Schuttrutsch |
| regionSlot | 1-7 | Bruchmuster, Prüfsumme (material.rs:12-19) |

Kraglängen (M): Stein 12, Dichtstein 14, Hallenmauerwerk 7, Hallenstütze 4, Hallenboden 6, Leichtstein 2, Füllstoff 1; Stadt: Beton 5, Stahl 6, Glas 2, Ziegel 3, Holz 3, Asphalt 2; Sand 0.
**Die Standregel nutzt nur Dichte und Kraglänge.** Es gibt **keine** Druck-, Zug- oder Schubfestigkeit in Pa. BR:49-52 nennt Testprofile (Stein 2.400 kg/m³, Druck 0,8 MPa, Zug 0,32; Mauerwerk 2.000, 0,6, Zug 0,004) und sagt ausdrücklich, `strengthN` sei keine Druckfestigkeit. Vorschläge in ST:659 (Stein 0,8 MPa/k 8, Mauerwerk 0,6/6, Beton 1,2/10, Stahl 10/20, Holz 0,4/12, Füllstoff 0,15/0); nur Stein und Mauerwerk sind an Bauwerken geprüft. Zellgröße (BR:66): 0,015625 m²; Beton-Zelle 4,69 kg.

## 3. Stand-Dokument und Berichte

**Regeln D und S (ST:651-667; Ergebnis negativ).**
- D = Druck je waagerechtem Schnitt, S = lichte Weite ≤ k × Dicke (Stein 8, Mauerwerk 6) (653-654).
- 27 Abbaustufen, 14 nicht standfest: D+S erkennen 6 (nur die ohne Ankerpfad), Druck allein 0, S 0 mit 1 Fehlbruch, 8 übersehen (655). Grund: Druck 0,09-0,19 MPa gegen 0,6/0,8; es versagt an Momenten und Lastverteilung (656).
- Heutige Kernregel trifft 3 von 6 genau (Stufen 2,3,3,3,1,2 gegen Referenz 2,2,2,3,1,3), D+S bessern nichts (658).
- Mängel im Code: ankerhaltige Teile werden übersprungen (hängende!), keine Ausmitte, schwere Platte auf zwei Stützen (662). Wertung zu günstig, k = 8 an der Prüfmenge eingestellt (665). Kosten D: etwa 10,7 Fugenbesuche je Zelle, volle Welt 3,6-4 × 10⁸ je Durchgang, kein Nachführen (666). Kein Enginecode, keine Kostenmessung (661).
- **Festlegung (667):** D als örtliche Prüfung, die den überlasteten Querschnitt zerdrückt (wird Schutt); S nur als Spielregel, falls der Eigentümer will (k 8 bricht die Testbrücke zu früh, k 13 nicht). ST:1031: Geschoss-für-Geschoss entsteht aus örtlichem Bruch, Fall und Aufprall, nicht aus einer Formel.

**Regel R (ST:839-855).**
- Drei Fassungen: R-Basis, R voll, Spannweite (841). 27 Stufen, richtig/Fehlbruch/übersehen: Kernregel 24/1/2, D+S 18/1/8, **R-Basis 26/1/0**, R voll 27/0/0 (842). R voll ist eine Lockerung des Referenzmodells, keine unabhängige Bestätigung (843).
- R voll übersieht 11 von 15 feinen Balken (Biegung) und 7 von 17 Stadtzuständen (844).
- Stadtgebäude, erster Eingriff mit Befund (Referenz 9/11/12): Kernregel 11/17/18, R-Basis 11/17/18, R voll 9/14/16; Kern **zu spät, nie zu früh** (845).
- Pflichtfälle: Stütze eine halbe Zelle neben der Mitte erkennt R; hängendes Teil nur R voll; zwei Stützen unter schwerer Platte laut Referenz standfest (846).
- Spannweite (24 Balken): k×Dicke 15 richtig/8 Fehlbrüche; feste Länge (6,5 m tragend, 2,5 m Mauerwerk) 22 richtig, aber an denselben Werten eingestellt (847).
- Geschoss-für-Geschoss **nicht entstanden**: 268 Fugen offen, oberer Teil fällt nicht ohne Spalt (848).
- Kosten R voll: 2,3 bis 5 s für 300.000 Zellen in Python, Löser nicht anhaltbar; für den Takt ungeeignet; R-Basis billig bis 60 Kontakte (849; BR:529-565).
- **Festlegung (851-855):** (1) Stufe 1 = R-Basis (Schwerpunktregel mit Tragkraft je Kontaktzelle) + Zug für hängende Teile; nicht für Balkone. (2) feste Spannweite je Stoff bleibt Spielregel, mit Kraglänge zusammenführen. (3) R voll nicht. (4) Überlasteter Querschnitt wird Schutt, damit ein Spalt entsteht (hängt an der Schuttschicht). (5) Mauerwerk steht auch ohne Stützen auf Wänden. Entwurf des Kernpakets: ST:1061 (zusätzlich Kraglänge auch für Fels, Aufstandsfläche nur aus Kontakten von unten, Auflage für liegenden Schutt). Schutt-Regeln (d), (f): ST:1060.

**Offen (BELEGT als Lücken):** keine Rust-Messung für R oder D; Druckfestigkeit je Stoff nicht im Kern und nicht kalibriert; Wert der Spannweite und Eigentümerentscheid (ST:1032); Zugprüfung hängender Teile ohne Kernform; Balkone/Ausmitte; Wiederholungsprüfung im Kern laut ST:145 „noch nicht gezeigt" (der Code wiederholt aber, physics.rs:3179-3181); Halle löst bei kleinem Schnitt 7.776 Zellen (ST:144); Prüfsumme hängt vom Abholen des Schnappschusses ab (ST:304, Punkt 4).

## 4. Wo eine Lastregel einhängen kann

**Einhängepunkt (VERMUTET, begründet).** In `Component::advance` (stability.rs) zwischen Schwerpunkttest (438-446) und Kraglängenmessung (448). Dort liegen schon `members`, `mass`, `moment`, `contacts` mit Fläche, `footprint`. Die Entsorgung `separate_tipping_component` (503-577) lässt sich mit anderem Anlass wiederverwenden.
- **R-Basis:** Je Kontakt Kapazität = Fläche × Druckfestigkeit; prüfen, ob Kräfte 0 ≤ f ≤ c mit Σf = W und den zwei Momenten existieren (BR:68-82). Masse, Moment, Kontakte werden bereits summiert; neu sind Stoffwert und Entscheider.
- **Zug/hängende Teile:** `Face` kennt Achse und Unterseite, die Richtung wird aber nirgends unterschieden (Kontakt von oben zählt, ST:191). Neu.
- **D je Schnitt:** braucht Durchlauf nach Höhen; `members` ist nicht nach Höhe geordnet, Ordnung heißt `order_zyx` (structure.rs:79). Höhenbuckets wären neu.
- **Überlast → Schutt:** Der Kern kennt nur `release_face` (physics.rs:3146). Zellen zu Schutt machen gehört zur Schuttschicht (ST:1060, 853).
- **Vorhandene Durchläufe:** Zellbesuch in Phase 1 (404-426); Kontaktliste (411-412); Blocketiketten `LabelBuild` (structure.rs:463-526) mit `boundary`; `anchored` je Fels-Komponente (stability.rs:238); Neustart mit `remainder` (physics.rs:3179-3181).
- **Fehlende Größen (BELEGT):** Masse über einem Schnitt, Aufstandsfläche in m² je Kontakt, Auflagerkraft, Hebelarm, Druck-/Zugfestigkeit, Bauteil-ID, Last der Geschosse darüber. Nichts davon bleibt über Schritte erhalten (Suche wird verworfen).

**Schwer mit Budget und „gleich auf jedem Rechner" (VERMUTET, begründet):**
1. **Gleitkomma:** Die heutige Prüfung nutzt f64 samt `powi` (stability.rs:346-347, 421-425, 607-710). Auf einem Rechner gleich; Bitgleichheit aller Browser ist nicht gezeigt. Neue Last sollte ganzzahlig sein (Gramm, Newton als `i64`). BR rechnet mit Brüchen und LP-Löser (BR:80-108) und ist so nicht übernehmbar.
2. **Entscheider:** exakt O(n³) oder Sweep O(n² log n) je Kontaktzahl n; 64 Kontakte = 129.024 bzw. 4.032+12.550 Schritte (BR:80-84). Ein positiver ganzzahliger Zeuge (3×3-System) ist O(n), sein Scheitern beweist aber keinen Bruch; es braucht eine feste Rückfallregel „unbekannt/offen", nie „standfest nach Zeitablauf" (BR:552-565).
3. **Fortsetzbarkeit:** Die Entscheidung muss wie die Suchen in Portionen laufen, Preis als ganzzahliger Bruch.
4. **Größe:** BR:556-560: 300.000 Zellen = 3.263 Portionen (54 s) voll, 109 (1,8 s) örtlich bei 6.000 Einheiten. Lastverlagerung reicht im Extremfall durch das ganze Gebäude (BR:545-550); für nur Basis ist das unkritisch.
5. **Ordnung/Prüfsumme:** Neue Zustände in `Serialize` nur sortiert (stability.rs:60-71, 355-361); Listen in `order_zyx`.
6. **Ohne Schuttschicht** öffnet R nur Fugen, der obere Teil fällt nicht (ST:848).

## 5. Prüfbauwerke und Erwartungswerte

**reference.rs / reference-expected.json (BELEGT).** Test `typescript_component_index_reference` prüft **nur die Zusammenhangssuche** (Status, entfernte Zellen, Bruchstücke, Masse, Schwerpunkt, Trägheit), 72 Fälle = 8 × 3 × 3 (reference.rs:115-150). Fälle laut JSON: rock-arm (64 entfernt, ein Stück à 384), mixed-u (45), diagonal-3/7/11-blocks (26/94/162) und je ein „second-anchor" ohne Stück. **Kein Stand- oder Tragtest.** `fixtures/reference-input.json` fehlt im Ordner sch1k3 (VERMUTET: nur im Vollrepo).

**bauwerke.rs (BELEGT).** Zehn Szenen (9-20): sechs alte in 4er-Würfeln (Halle 9×7×5, Turm 4×13×4, Haus 7×9×5, Brücke 15×7×3, Bogen 11×9×2, Kragarm 12×7×3; 92-106), vier neue in echter Zellgröße (Hohlturm, Hanghaus, Felsüberhang, Felsbrücke). Einziger Test: Geometrie-Fingerabdruck gegen Python (28-61), **kein Standtest**. Stand-Einheitentests in stability.rs: Sand untergraben (750), Verlust einer Stütze kippt/kleines Loch nicht (762), Felskontakte (780), seitlicher Felsvorsprung (813), Balken wirft nur überlange Regionen ab (874). Die Abnahme „Auflager n entfernt → fällt?" gegen 2,2,2,3,1,3 gibt es im Kern nicht; die Zahlen stammen aus dem Python-Nachbau (ST:658).

**Stadtfälle F1-F6 (BELEGT, ST:291-332).** Alle prüfen heute nur Zerstörung und Laufzeit.
| Fall | Eingriff | Ergebnis | Eignung |
|---|---|---|---|
| F1 Wohnhaus a | 1 Kugel R8 in Wand | steht, 0 gelöst | Gegenprobe „darf stehen" |
| F2 Wohnhaus b | 5 Kugeln R6 auf 5 von 7 Stützen | steht auf zwei Stützen und Kern | **Prüfstein** |
| F3 Kugeltank | 2 Kugeln R6 auf 2 Beine | steht auf zwei Beinen | **Prüfstein** (schwer, 470-660 t Wände, ST:633) |
| F4 Viadukt | 1 Kugel R10 durch Pfeiler | Fahrbahn fällt, 83.347 gelöst | Gegenprobe: darf nicht anders werden |
| F5 Containerstapel | 2 Kugeln R14 an 2 Ecken | steht, 0 gelöst | fraglich (Stapel auf Kanten) |
| F6 Werkhalle | 3 Kugeln R6 auf 3 Stahlstützen | steht, 0 gelöst | **Prüfstein** |
Planer (ST:332): Wohnhaus b, Tank und Halle sind die Prüffälle. Kernzeit p95 (ST:319-326): 0,3-0,5 / 2,5-2,7 / 0,2-0,3 / 7,2-8,2 / 4,9-5,4 / 2,5-3,0 ms. Ruhe-Stadt: 0 gelöst, Prüfsumme 6f76970cfcf45fd7 (ST:287).

**Geeignet für die Abnahme (VERMUTET):** (1) sechs alte Bauwerke mit Referenzstufen 2,2,2,3,1,3 – nie schlechter als heute (2,3,3,3,1,2) und nie früher als die Referenz; (2) drei Stadtgebäude, Referenz 9/11/12 gegen Kern 11/17/18; (3) F2, F3, F6 (Läufe liegen vor), dazu F4 als Gegenprobe; (4) „Ruhe": unversehrt löst nichts; (5) Pflichtfälle aus BR: Stütze halbe Zelle neben der Mitte, zwei Stützen unter schwerer Platte (standfest); (6) hängendes Mauerwerk ab 2 Zellen (ST:662).
**Fehlen:** Rust-Test mit Sollwerten für die sechs alten Bauwerke (die JSON hat nur Zusammenhang); echte Sollwerte für F1-F6 (bisher nur Messberichte); Balken 6-8 m und Mauerwerk 3 m im Kern (ST:664); Haus auf einer dünnen Stütze, Turm auf zwei Füßen (ST:657, nur Python); Wohnblock A, Werkhalle A, Wohnhaus B als Kernfälle; Balkon, langer Kragarm, Bogen ohne Widerlager; Kostenmessung großer Gebiete (≥ 100.000 Zellen) mit Last; Geschoss-für-Geschoss (ST:631, 848); Nachprüfung des Rests nach Bruch im Kern.

*Nicht gelesen:* physics.rs außerhalb der genannten Stellen, sprengplatz.rs, haufen.rs, rubble*.rs im Einzelnen, Bericht-Kapitel 4, 6.2-6.4, 7-9. Zeilennummern der BR sind ungefähr (aus Abschnittsstart abgeleitet, nicht einzeln geprüft).
