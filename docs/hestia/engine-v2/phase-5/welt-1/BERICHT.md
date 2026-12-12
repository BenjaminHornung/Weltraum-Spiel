# Welt, Wetter und Wasser · Welt 1

Arbeitsstand ab Bild 1 `61a05973`. [Plan und Schnittstellen](PLAN.md). Solange ein Lauf fehlt, bedeutet NICHT MESSBAR ausdrücklich keine Abnahme.

| Prüfung | Urteil | Stand und Beleg |
|---|---|---|
| A Gleichlauf | NICHT MESSBAR | 36.000 Schritte und Neustart je Ort offen |
| B Bilanzen | NICHT MESSBAR | Wasser mit Rand in jedem Schritt geprüft. Niederschlag und Luft fehlen noch. |
| C Wasser | PASS | [Ufer](node-2g.json) ruht bei 24 Zellen in Schritt 778 und erneut in 3.945. [Wandloch](becken.csv) bei vier Zellen in 4.796. |
| D Luft | PASS | [Sechs Linien](wind-final.csv) bei 2 m maximal 37,5 %, bei 8 m mindestens 96,4 %. Geschlossener Raum und Umweg im Rust-Test. [Sicht und Rückkehr](luft-3/luft.webm). |
| E Wetter | FAIL | [Sechs Serien zu je 30 Tagen](klima.csv). Mittel 11,95 % Regen, 4,66 Tage trocken, 0,81 Ereignisse pro Tag. Einzelwerte 7,66 % und 15,71 % außerhalb der Vorgabe. |
| F Umweltzeit | FAIL | [Ufer, Schritt 600](ufer-3/lauf.json) mit Prüfsumme 6,99 ms. Neue Prüfsumme [im Abendlicht](abend-4/messung.json) mit Schritt 1,36 ms. Ufer und drei Vergleichsläufe je Variante zu wiederholen. |
| G Zielbilder | NICHT MESSBAR | Urteil des Eigentümers steht aus |
| H Lagune | FAIL | [Klar](klar-1/boden.json) mit 53,25 % Pflanzen, dunkelstem Drittel Ø 67,33 und Kontrast 0,1124 von 0,13 |
| I Raster | NICHT MESSBAR | Wasser und Pflanzen in Bewegung offen |
| J GPU | NICHT MESSBAR | [Erster Durchgang](fahrten) erfüllt sechs von sechs Zeitgrenzen. Wiederholungen offen. |
| K Ruhe | PASS | [Ufer](ufer-3/lauf.json), vor dem Eingriff 60 aufeinanderfolgende Bilder mit 0 geänderten Pixeln. Nach Wettereinbau erneut prüfen. |
| L Bestand | NICHT MESSBAR | Kernvergleich offen |
| M Qualität | PASS | [Drei Stufen, Automatik und zwei Abschaltproben](grafik/vergleich.json) haben dieselbe Prüfsumme in Schritt 600. Nur auf der RX geprüft. |
| N Pakete | PASS | 527 Manifestdateien und vier Nachrechnungen mit je zwei Grenzfällen, siehe Stufe 0 |

## Paket → übernommen / geändert / verworfen

Die Tabelle dokumentiert die Verfahrenswahl vor dem Einbau. Belege für ausgeführte Funktionen folgen je Stufe. Zahlen aus Vorarbeiten sind keine eigenen Laufzeiten. Quellen sind der [Planerstand](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/2343e7980c5329a3d06b68b6e8868bab76338d26/docs/hestia/engine-v2/STAND.md) und die [Forschungspakete](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/76ae298c0b1f5342623d5fc8050ec6f0cef82a19).

| Paket | Entscheidung | Grund |
|---|---|---|
| STAND 1 und 2, E1–10, D1–8 | übernommen | Ein Kern von 64 m, 60 Hz. Grafik und Welt haben getrennte Zuständigkeiten. |
| Gemeinsames Oberflächenbudget, Bildhalt 3 | übernommen | Fünf Stufen 0,125 bis 2 m, Sicht 1.024 m. Speicher nach Auflösung. |
| Schuttschicht, SchuttAnalyse, zweite Runde | übernommen | 255 × 65.536 Teile pro Zelle vermeiden die Rundung zwischen zwei Mengeneinheiten. Kein eigener Schutt. |
| Luftraster_Rauch | übernommen | Teile in 0,5-m-Zellen erhalten dünne Wände und Durchlässe ab 0,25 m. |
| Luftraster_Wind | geändert | Sechs Windorte behalten. Eine grobe Belegung kann eine 0,125-m-Wand verlieren. |
| Luftraster_Explosion | geändert | Gas verdrängt Luft. Mehrere Schichten für die Menge, runde Front statt Gitterraute. |
| Luftraster_Windkarte | geändert | Zwei Potentialkarten über 60 Schritte mischen. Die Karte allein liefert keinen Windschatten. |
| Luftraster_Portionen | geändert | Aufgaben mit Cursor und örtliche Reste behalten. Bis 61 Schritte zwischen Besuchen, Zerfall pro Besuch verzerrt die Zeit. |
| Luftraster_Windschatten | geändert | Abschattung durch belegte Querstrahlen behalten. Alle sechs Linien bleiben in 8 m unter 70 %. |
| Windraster V5 01 und 02 | geändert | Verfahren B mit einer Rundung. A riss 37,5 cm auf, B sprang bei mehrfacher Rundung 25 cm. 171–535 % Mehrflächen müssen im Produkt geprüft werden. |
| V4 01, Nachtrag 01, Teile V3 | übernommen | V4.1 enthält die Vorgängerstruktur. 160 Modelle, 1.529 Teile mit Eltern und Drehpunkt. |
| V4 02 und Nachträge 02, 03, 04 | verworfen als Bewegung | Die vier Sekunden wiederholen nur eine Windrichtung. Das Format bleibt lesbar. |
| Nebel und Wolken, Bericht und Paket | geändert | Abschnittsformel, gemeinsame Sonne und Lichtgenerationen. Texel von 1,56 m lecken durch Wände von 0,25 m. Übergang über 256 m hinaus erforderlich. |
| Explosionen und Werkzeuge | übernommen | Nur Gas, Staub und Eingang für die Druckwelle. Die Physik bleibt im Kern. |
| Feuer und Rauch, Referenz | übernommen als Schnittstelle | Raum für sechs Gase und Wärme. Keine Verbrennung. |
| Wetterfeld | übernommen | Reine Funktion aus Modell, Startwert, Zeit und Befehlen. Sieben Werte je 250 m. |
| Wetterfeld_2 | geändert | Runde Befehle und Klimaprofile bleiben. Tagesanteile allein erlauben zu viele kurze Schauer. |
| Wetterfeld_3 | übernommen als Grundlage | In 200 Fenstern im Mittel 10,137 % Regenzeit, 6,636 Tage längste Trockenheit und 0,647 Ereignisse je Tag. |
| Wetterentwurf 30.11. | übernommen | 4.096 Säulen, bis zu 32 Gewitter. Für versetzte Wolkenschatten auch 11 km entfernt abfragen. |
| Regen | übernommen | Vier Teilstrahlen und Film in 1/32 µl zur exakten Abrechnung. |
| Regen_2 | geändert | Wandtreffer und örtlicher Umbau bleiben. Richtungswechsel über feste Karten, keine vollständige Neuberechnung. |
| Regen_3 | geändert | Richtungen und exakte Konten übernehmen. 14 von 31.462 trockenen Hausflächen werden in der Mischprobe fälschlich nass. |
| Schnee | Neuarbeit | Keine Paketvorlage. Dieselbe Mengeneinheit wie Film für Schmelzwasser. |
| Wasser-Prototyp 30.11. | geändert | Neun Referenztests für offene Säulen. Ein Intervall kann Wasser unter und über einer Decke nicht trennen. Rohre, konservative Flüsse und Ruhe übernehmen. |
| Farben_Tonwertkurve | geändert | PBR Neutral hält beim Sand 112 % der Sättigung gegenüber 76 % bei der Referenzkurve. Alte Kurve für Vergleiche. |
| Stofffarben | übernommen | Zehn Stoffe, getrennte Kennungen in Stadt und Wüste. 1,62 % Nachbarkontrast allein ersetzen kein Relief. |
| Lichtstufen WebGPU Nativ | übernommen als Rahmen | L0 bis L4. Kosten vor Einsatz messen. |
| Bilder und Bericht, HDR Referenz, HDR 1/2/4, HDR Direkt und 512, Quellen und Szene | übernommen als Maßstab | 43 % Rückstrahllicht im Schatten der Referenz. Acht Konsistenzregeln bei Bewegung und Bruch. Andere Geometrie verhindert einen direkten Bildfehlervergleich. |
| Lichtversuch 01.12. | verworfen als Messbeleg | Kein Rohmaterial. Berichtete 11,8 Stufen Fehler bei 4-m-Sonden im geschlossenen Raum. Kein doppeltes Sonnenlicht. |
| Fernsicht WebGPU | übernommen | Oberflächen in 16³-Blöcken, Auswahl nach Pixelfehler und Schattenkaskaden. |
| WebGPU Stand | übernommen | Lineares rgba16float, Zeitstempel abfragen. Keine Voraussetzung für Hardware-Strahlen oder Untergruppen. |
| Terrain Revision 2 | geändert | Gipfel 25,5–29,5 m, Sandbänke und Stufen 0,5–1,5 m. Regelmäßige Bänder vermeiden. |
| Pflanzenmodelle 45 und Vegetation Erweiterung 90 | übernommen | 45 Vorlagen mit vier Ankertypen. Kronen P16, P20, P22 und P24 zwischen dichten und offenen Varianten abstimmen. |
| Biome 00, 01 Wüste, 02 Hochland, 03 Savanne, 04 Dschungel, 05 Vulkan, 06 Kristall und Bericht | geändert | 288 Geometrien als Vorlagen. Gleiche Ausschnittform für sechs Biome als Gelände verworfen. |
| Biome R2 00, 01 Wüste, 02 Vulkan, 03 Kristall, 04 Dschungel, 05 Savanne, 06 Hochland | geändert | Wüste A mit 6,5-m-Stufe und B mit der Hälfte über 29°. Keine Gitterwelle, im Bericht bis zu einem Fünftel der Energie. |
| Biome-Konzepte Übersicht | übernommen | Gleiche Tafel wie 12464, einmal vergleichen. |
| Speicherformat und Streaming | übernommen als Ziel | Generator, Änderungsketten, Abbilder, OPFS und IndexedDB. |
| Große Welt, Bericht und Referenz | übernommen | Vier Ladezustände. Unbekannt nie als leer behandeln. Erst nach Sicherung entladen und veraltete Antworten ablehnen. |
| Stadtbaukasten v1 und Bauwerke 0125m | übernommen | S01 mit acht Bauwerken in 512 × 512 × 128 Zellen als bestehende Geometrie für Wind und Regen. |

## Stufe 0 · Ausgang

Der Änderungsstrom von Bild 1 enthält Belegungsbits und optional Stoffe, aber keine losen Mengen. Der gewünschte Zusatz ist im [Datenvertrag](PLAN.md) beschrieben. Die Messläufe von Physik und Umwelt schließen sich über denselben exklusiven Dateizugriff aus.

### Gegenrechnung vor dem Einbau

Im Checkout mit verfügbarem Forschungscommit laufen `python -B quellen.py` und `python -B gegenprobe.py` aus diesem Ordner. [Prüfsummen](quellen.json) und [Rechnung](gegenprobe.json) beziehen sich auf archivierte Daten. Die Skripte lesen ZIPs direkt und führen darin enthaltenen Code nicht aus.

* Wetterfeld 3, 67 von 67 Dateien. Die 100 gemäßigten Reihen jeweils bei 30 Tagen teilen, Regen exakt an beiden Fensterrändern abschneiden und die trockenen Lücken einschließlich Anfang und Ende zählen. Der Mittelwert erfüllt E, 68 der 200 Fenster liegen außerhalb 8–15 %. Eine einzelne Reihe belegt kein Klimaprofil.
* Regen 3, 157 von 157 Dateien. In 64.109 Schritten stimmen Eingang und Summe aus Film, Verdunstung, Speicher, Übergabe und Aufschub. Beide Mischgewichte ergeben stets 65.536. Die Spitzenlast auf dem Wartekonto beträgt 1.961.225.648 Einheiten. Auch nach Ende der drei Umbauten bleiben dort 35.908, 18.228 und 36.399 Einheiten.
* Luftraster 5, 122 von 122 Dateien. Die 16 Hauptfälle ergeben 47.340 Schrittpaare, da die drei Granaten jeweils 180 Schritte laufen. Drei separate Kontrollen liefern weitere 10.800. Alle Hashpaare stimmen und die Arbeit bleibt bei höchstens 30.000. Die Zahl 57.600 aus dem Bericht entspricht weder der ersten noch der gesamten Gruppe.
* Luftraster 6, 181 von 181 Dateien. Jeweils die beiden Zellmitten um 2 und 8 m mitteln, dann durch den Außenwert 13.107/4.096 m/s teilen. In 2 m erreicht B unten bei +Z 43,0 % und verfehlt die Grenze, die fünf übrigen liegen darunter. In 8 m bleiben alle sechs zwischen 2,97 und 50,65 %. Eine unveränderte Übernahme würde D verfehlen.

### Grenzfälle und Grenzen der Archive

Wetterfeld 3. Alle 2.681 Gewichte und Mittelpunkte aus den nativen W-Abfragen stimmen mit der unabhängigen Ganzzahlrechnung in gegenprobe.py. Am negativen inneren Rand bei −25.000 cm bleibt das Gewicht 65.536. Auf dem gedrehten äußeren Rand bei (458.000, 335.400) cm ist es genau null, obwohl der Mittelpunkt bereits auf (18.000, 5.400) cm gewandert ist. Das prüft den Eingriff, die Klimastatistik oben prüft die archivierten Zeitreihen. Ein vollständiger Rust-Port ist damit noch nicht belegt.

[Luft](luft/results.json) mit `python -B luft/check_luftraster.py`. Bei der Portionierung ergibt erst die 64. Einheit bei Teilung durch 64 einen ganzen Teil. Ein Empfänger mit Platz für neun Einheiten lehnt zehn unverändert ab, mit Platz für zehn übernimmt er alle. Beim Wind ist das Defizit am Ende der Schattenlänge null und 0,5 m davor noch 176. Eine geschlossene Wand von 0,125 m stoppt alle 16 Teilstrahlen auch bei umgekehrtem Wind. Im Kompaktarchiv sind nur eines von 77 Binärpaaren und 24 von 26 Spurpaaren tatsächlich vergleichbar.

[Regen](regen/regen3_pruefung.json) mit `python -B regen/pruefe_regen3.py`. Ein Punktkontakt sperrt den Strahl nicht, ein Abschnitt positiver Länge sperrt ihn. Die diagonale Flussgrenze liegt bei 724 von 4.096. Vier Mulden-Endstände stimmen. In einem engeren Schattenfenster werden 153 von 540 trockenen Flächen falsch nass. Nur sechs von 21 vollständigen Wiederholungspaaren sind im Archiv.

### Geländestrom und Vorherbild · 0a7bd89f

[Lagune und 12463](ausgang/tafel.jpg) · [Lagune und Abendlicht](anschluss/tafel.jpg). Die Bilder geben die Stilrichtung vor. Die Geometrie soll auch mit anderen Startwerten funktionieren. Das Vorherbild hat glatte, sehr helle Wände, zu wenig freie Wasserfläche und zu wenig Tiefe im Schatten. Beide Vergleiche zeigen denselben Tageszustand vor der Lichtarbeit.

Die neue Crate nutzt nur wasm-bindgen 0.2.130 für die Browsergrenze. Der neue Rust-Lock legt die Werkzeugabhängigkeiten fest. Weder Rapier noch Browserpakete wurden geändert. Bau mit Rust 1.97.1, `cargo test --locked --offline`, `cargo build --target wasm32-unknown-unknown --release --locked --offline` und `wasm-bindgen --target web --typescript`. Die Sicherung HENV0001 enthält Standort, Seed, Schritt, sortierte Blöcke und offene Änderungen mit Ursprungsschritt. Je belegtem Block 512 Byte Bits plus 0, 1 oder 4.096 Stoffbytes, dazu Koordinaten und Längen. FNV-1a über die kanonischen Bytes dient zum Gleichlaufvergleich. Die Ladeprüfung erfolgt vor dem Austausch. Ein Prüffall mit 160 Blöcken übernimmt 128, speichert die verbleibenden 32 und endet nach dem Laden bytegleich. Die Grenze 65.536 zählt Nutzbytes bei der Übernahme. Kopieren, Validierung und Prüfsumme sind noch keine vollständig portionierten Arbeiten. Schritt 0 ist Laden.

| Lauf | Befund |
|---|---|
| [Node](node-0.json), 660 Schritte, Lagune | Sicherung bei 300, Kugeleingriff bei 601. Belegung 7.812.126 → 7.785.269, beide Abbilder bytegleich. |
| [Chrome mit Umwelt](anschluss/messung.json), 0–600 | Alle 601 Meldungen in Reihenfolge, bei 600 wie Node `0fb2692eb76a8ffa`. Worker einschließlich Prüfzeit ab Schritt 1 im Mittel 0,014 ms, maximal 1,395 ms. Keine Wasser- oder Wetterlast. |
| [Chrome ohne Umwelt](ausgang/messung.json) und mit Umwelt | RX 7900 XTX, 1.672 × 941, Stufe 3, 100 GPU-Werte, p95 0,6124 und 0,59476 ms. Je ein Standbildlauf. CPU vor Start 16 bzw. 19 %, Netzbetrieb. Kein Nachweis für J oder eine Beschleunigung. |

Die Skripte `tests/engine-v2/welt-node.mjs` und `welt-bild.mjs` laufen aus der Browser-App über `welt-messen.ps1 <Sperrpfad> <Skript> [Zielordner Zielbild Query]`. Eine erste dynamische Einbindung über den relativen öffentlichen Pfad scheiterte in Vite. Der absolute Ursprung wie beim Rechenkern funktioniert. Die gezielte strenge TypeScript-Prüfung der Engine besteht. Die Gesamtprüfung scheitert im frischen Checkout an der nicht mitgelieferten generierten Datei `vendor/rapier-phy01-positive-margin-r05/dist/src/rapier` (TS2307). Die gelieferte Physik bleibt unberührt.

## Stufe 1 · Küste und Bildgrundlage · 5a04eb5b

[Standard](kueste-4/tafel.jpg) · [Seed 0](seed-0/tafel.jpg) · [Seed 42](seed-42/tafel.jpg) · [Großes Bild](kueste-4/bild-2.png). Die Bilder sind Stilvorgaben. Der Vergleich hält die Kamera fest, auch wenn ein Baum die Bucht verdeckt. Das Urteil über G liegt beim Eigentümer.

Das Biom liefert Felsschichten, Pflanzenarten, Farben und die Grundanordnung der Testlagune. Der Seed variiert Inselbreiten, Tiefen und Lage einschließlich der Buchten. Er erzeugt fünf bis neun äußere Inseln. Riffe erodieren unterhalb des Wasserspiegels. Die zuvor von Hand gesetzten Vordergrundpflanzungen und zwei feste Baumpositionen entfallen. Feste Profilanker für die innere Lagune und für Fernberge bestehen weiter. Ein frei zusammengesetztes Netz mehrerer Biome steht noch aus.

Die Produktkurve ist PBR Neutral mit +0,25 EV. Die Farbtafel und `kurve=referenz` verwenden den bisherigen Vergleich bei −0,5 EV. Licht, Dunst und Stofffarben kommen aus dem Standort. Die bestehende Verdeckung reagiert auf die engere Folge von Vorsprüngen. Fugen und Einschlüsse sitzen im Weltraster. Unterpixelgroße Details laufen zwischen 70 und 190 m aus. Die alten gemalten Wolken bleiben bis zur Wetterstufe. Vor allem die dunklen, regelmäßigen Baumkronen, die Fernberge und die Stufen am flachen Ufer fallen noch künstlich auf.

| Probe | Pflanzen | dunkel / hell, RGB | Kontrast | GPU p95 / max ms | CPU vor Start |
|---|---:|---|---:|---:|---:|
| [1](kueste-1/boden.json) zu flache Riffplatte | 60,23 % | 80 73 55 / 161 165 158 | 0,0584 | 0,626 / 0,828 | 29 % |
| [2](kueste-2/boden.json) Schatten zu dunkel | 56,69 % | 51 48 36 / 183 186 170 | 0,0761 | 0,598 / 0,847 | 9 % |
| [3](kueste-3/boden.json) Körnung im Fernbild | 56,69 % | 61 65 60 / 197 191 172 | 0,1006 | 0,608 / 0,856 | 23 % |
| [4](kueste-4/boden.json) übernommen | 53,25 % | 68 70 64 / 209 198 170 | 0,1065 | 0,598 / 0,874 | 17 % |
| [Seed 0](seed-0/boden.json) | 50,45 % | 65 65 59 / 187 185 173 | 0,0956 | 0,512 / 0,795 | 15 % |
| [Seed 42](seed-42/boden.json) | 66,35 % | 53 55 47 / 196 187 168 | 0,1068 | 0,600 / 0,832 | 45 % |

`welt-bild.mjs` im sichtbaren Chrome auf der RX, Netzbetrieb, 100 GPU-Werte, 1.672 × 941, Stufe 3. Jeweils `messung.json` im selben Ordner. Last ist die Systemlast unmittelbar vor dem Lauf. Diese Einzelproben dienen der Bildprüfung. Gemessen mit der Tiefenmaske und `bodenfarben.mjs`, bilinear auf 960 × 540. Bei 109.064 gültigen Ursprungspixeln fehlen 0,0235 zum Kontrastziel. Weitere Versuche sollten kleine, tatsächlich verschattete Bruchkanten prüfen. Frühe Farbprobe mit Absorption 1,05 scheiterte am zulässigen Bereich, korrigiert auf 1. Die unveränderte Typprüfung der Engine besteht nach Entfernung der beiden leeren Pflanzlisten und ihrer Leser.

[Node-Prüfung](seeds.json) über `welt-seeds.mjs` für 17845293, 0, 42 und 4294967295. Vier verschiedene Küstenmasken, 70.245 bis 87.222 trockene Spalten, 9.722 bis 13.686 Spalten mit Überhang. Der Standard-Seed liefert nach Verdrängung aus dem Cache erneut dieselben SHA-256-Werte für Gelände und Umriss.

## Stufe 2 · Wasser · cbe64d3c

[Ufer vorher](ufer-3/ufer.jpg) · [Anschnitt](ufer-3/anschnitt.jpg) · [Zulauf](ufer-3/zulauf.jpg) · [Ruhe](ufer-3/stand.jpg) · [Video](ufer-3/ufer.webm) · [Vergleich mit Bild 8](ufer-3/tafel.jpg) · [Becken im Schnitt](becken.svg)

**Bildurteil.** Der Grund ist durch das türkise Wasser sichtbar. Der helle Saum folgt den Stufen, im Krater sind die dunklen Klippen und die Spiegelung zu erkennen. Die Kamera blickt steiler hinab als in Bild 8 und zeigt einen gefüllten Krater. Für den Vergleich fehlen der tiefe Horizont, kleinteiliger Schotter und die feineren Pflanzenfarben. Die Bildtafel ist ein Stilvergleich. Die Aufnahme entstand mit der Uferkamera und einem echten Mausklick in die Bildmitte.

**Verfahren.** `hydro.rs` liest die Unterschiede der festen Kernblöcke. Je 0,125 m × 0,125 m Grundfläche gibt es beliebig viele getrennte Hohlräume innerhalb von 128 Zellen Höhe. `water.rs` führt pro Hohlraum zwei u16-Grenzen, die Menge als u64 und die Generation der Verbindung zum Meer als u32. Das Meer liegt bei 24 Zellen. Beim Laden durchläuft eine Breitensuche alle vom Rand erreichbaren Schichten unter dem Spiegel. Spätere Änderungen können eine Verbindung trennen. Dann verlieren frühere Nachweise sofort die Gültigkeit. Ein neuer Durchlauf beginnt am Rand in festen Portionen. Ein überfluteter Weg überträgt den Randdruck mit höchstens ¼ Zelle je Besuch und bucht die Änderung auf dem Randkonto. Das ist eine Näherung für den gesättigten Weg ohne eigene Laufzeit durch jede schon volle Spalte.

Bei offenen Verbindungen wird die halbe Höhendifferenz unter Beachtung von Schwelle, Vorrat und Aufnahmeraum übertragen. Die Rechnung hat keine eigene Trägheit je Rohr. Sie bewahrt den unteilbaren Rest beim Abgeber. Unter 1.024 Teilen Höhendifferenz (0,00766 mm) ruht der Austausch bis zur nächsten örtlichen Änderung. Dabei bleiben sämtliche Teile im Bestand. Verdrängtes Wasser wartet bei völlig fehlendem Platz im eigenen Konto am Ursprungsort. Beim Öffnen benachbarter Spalten wird nur die örtliche Liste aufgeweckt. Das belegt Verdrängung durch feste Zellen. Die Basis liefert keine losen Schuttmengen. Dieser Teil der Stufe bleibt **NICHT MESSBAR**.

Ein Besuch behandelt ein Paar von Hohlräumen, einen Randabschnitt oder einen Verdrängungsvorgang. Pro Schritt höchstens 8.192 Besuche, zusammen mit Blockarbeit höchstens 65.536 Einheiten. Der Suchaufwand innerhalb eines Verdrängungsvorgangs hängt von den Schichten von bis zu fünf Spalten ab. Das Alter im Bericht zählt die Schritte seit Beginn der aktuellen Aktivität. Für einzelne wartende Verbindungen gibt es noch keine garantierte Frist. `HENV0002` speichert die Wasserfolge mit Mengen, Generation, Verdrängungen, Warteschlange und Fortsetzungsstellen. Der Belegungsindex des Geländes entsteht beim Laden neu. Die konstanten Felder brauchen 4 MiB für feste Masken, 3 MiB für Fortsetzungsstellen, dazu die Hohlräume und Listen. Auf der GPU liegen weitere 4 MiB für 512² Masken mit je 128 Bits. Die sichtbare Wasserhöhe wird auf die nächste Voxelstufe gerundet. Der Renderer verfolgt Strahlen durch diese Masken bis zur ersten sichtbaren Fläche. `stroemung=0` schaltet die Bewegung an den Stufen aus, `wasser=0` zeigt die frühere feste Ebene als Kontrolle.

| Probe | Mittel / Maximum / schlechteste Sekunde in ms | Befund |
|---|---:|---|
| [Nur direkte Nachbarn](node-2.json) | 1,840 / 7,163 / 3,916 | Nach Schritt 2.400 noch 35.572 offen, Höhe 18 |
| [Randdruck](node-2b.json) | 1,285 / 6,688 / 3,617 | Nach späterer Verdrängung Höhe 29 |
| [8.192 Besuche](node-2c.json) | 4,606 / 33,012 / 12,256 | Teure Suche in allen aufgestauten Mengen |
| [Örtlicher Index](node-2d.json) | 1,177 / 4,786 / 2,915 | 6.403 offen, neue Festmaske 0x6ff statt 0x3f |
| [Druck bei Überfüllung](node-2e.json) | 1,487 / 4,273 / 2,789 | Höhe 24, 3.688 offen nach 3.600 Schritten |
| [Direkter Zugriff und Ruheschwelle](node-2f.json) | 0,262 / 1,452 / 0,835 | Gleicher Zeitraum wie vorige Zeile, 211 offen |

Die ersten vier Node-Läufe umfassen je 2.400 Schritte, einschließlich des Schritts 601 mit Radius 14. Bei den ersten drei umfasst die Zeit zusätzlich das Auslesen der Probe. Die Zeitwerte in Node enthalten keine Prüfsumme. Die ersten beiden Varianten nutzten 2.048 Besuche. Die Erweiterung auf 8.192 verkürzte die erste Füllung von 681 auf 178 Schritte.

**Sichtbarer Chrome.** [Uferlauf](ufer-3/lauf.json), RX 7900 XTX bei 240 Hz, Netzbetrieb, Systemlast vorher 26 %, Skalierung 2. 686 Schritte nach dem Aufbau, Klick in Schritt 314, 178 Schritte Wasserarbeit. Danach 37.775.031.336.960 Teile im Bestand und ebenso viele netto vom Rand. Das Video wurde in Chrome wieder dekodiert, 39.890 Farben bei 320 × 180. Vor dem Klick 145.977 Farben im ersten Prüfbild, keine Änderung über 60 Bilder. Einschließlich Prüfzeit 0,121 / 6,990 / 0,381 ms. Davon 6,975 ms allein für die vollständige Prüfsumme in Schritt 600. Ohne Prüfzeit 0,108 / 1,065 / 0,378 ms. F bleibt verfehlt. [Vorprobe](ufer-2/lauf.json) und [Kontrolle ohne Umwelt](ufer-vorher/lauf.json). Die Kontrollaufnahme hat Skalierung 1.

**Wandloch.** [Becken](becken.csv) mit 14 × 9 Spalten, 1,25 m Füllhöhe, Öffnung ab Schritt 60. Der Stand sinkt auf vier sichtbare Zellen (0,50 m). Schritt 4.796 beendet den Ausgleich, der nächste braucht 0 Besuche. Anfang 21.056.716.800 Teile, Ende 8.423.651.062, netto abgeflossen 12.633.065.738. Über dem idealen Schwellenstand verbleiben 964.342 Teile im Bestand. Der Test prüft die Bilanz und höchstens 256 Besuche in jedem Schritt. Die CSV enthält den Anfang, dann jeden 30. Schritt und das Ende.

**Langlauf.** [7.200 Schritte](node-2g.json), Systemlast vorher 4 %, Netzbetrieb. Neustart vor dem Eingriff bei 300 und erneut im Zufluss bei 615. Sämtliche Änderungsmasken stimmen überein, Abbilder am Schluss bytegleich, Prüfsumme `f4c7389037437457`. Alle Bilanzen und Arbeitsgrenzen bestanden, 0,123 / 1,431 / 0,861 ms. Die Warteschlange leert sich in 778, dann erneut in 3.945. Zuletzt 37.686.956.162.606 Teile, 24 Zellen Pegelhöhe in Spalte (90,331) und null Arbeit bis Schritt 7.200. Der zweite Ausgleich dauert rund 45 Spielsekunden. `cargo test --locked --offline` besteht mit 11 Tests. Strenge Typprüfung der Engine bestanden. Wiederholen mit `welt-node.mjs`, `cargo run --example becken --locked --release --offline`, `welt-becken.mjs <Berichtsordner>` und `welt-krater.mjs <Zielordner> 2 aktiv <Bild 8>` unter der gemeinsamen Messsperre.

## Stufe 3 · Wetter und Tageszeit · 1ad8cbc9

[Abendlicht](abend-3/tafel.jpg) · [Volle Größe](abend-3/bild-2.png) · [Bewölkt](abend-4/tafel.jpg) · [Erster Versuch](abend-1/tafel.jpg)

**Bildurteil.** Der erste Versuch verdeckte den Himmel fast vollständig. Die flachen grauen Wolken und fast schwarzen Bäume nahmen dem Bild Tiefe. Die zweite Probe öffnete die Wolkendecke und ließ die Blätter Licht durchlassen. Die heitere Variante hat klarere Farben im Vordergrund. Die silbrig hellen Wolken wirken weiterhin zu gleichförmig. Die Berge, Baumkronen und Vegetationsfarben wirken im direkten Vergleich noch zu regelmäßig. Der Seed bestimmt das Gelände auch bei festem Wetter.

**Welt.** `weather.rs` portiert die sieben W3-Kanäle einschließlich begrenzter Tangenten, Zwischenrundung und euklidischer Division. Die Gitterpunkte liegen 250 m auseinander, die zeitlichen Stützstellen eine Spielminute. Die dreitägige Großwetterlage verschiebt die Schwelle für Schauer. Der 31-Bit-Wetterseed ist der untere Teil des Weltseeds, bei gesetztem höchstem Bit XOR 0x4ab334d1. Verschiedene Weltseeds können daher dasselbe Wetter haben. Das achte Feld ist eine Temperaturannahme aus Jahres- und Tagesdreiecken. Gemäßigt, kalt und Wüste haben 15, 2 und 28 °C als Jahresmittel, Tagesamplituden 5, 4 und 12 °C und Jahresamplituden 10, 16 und 5 °C. Kalt verwendet das feuchte W3-Profil, Wüste das trockene.

`climate.rs` verwendet ausschließlich die Schrittnummer des Kerns. Startzeit in Sekunden × 60 plus Spielschritt × Zeitraffer. Der lokale Punkt liegt bei (32 m, 32 m). Bericht in der Reihenfolge Bewölkung in Basispunkten, Wolkenbasis in m, Niederschlag in µm/h, Nebelpotenzial in Basispunkten, Wind X und Z in cm/s, Gewitterpotenzial in Basispunkten, Temperatur in 0,01 °C. `commands.rs` validiert die 22 Ganzzahlen eines Befehls, ordnet nach Startschritt und Sequenz und überblendet elliptisch. Höchstens 64 Befehle. `HENV0003` sichert Zeitparameter und das kanonische Protokoll `HESTIAWC`. 24 native Tests bestanden einschließlich negativer Grenzwerte, W3-Rohvektoren, drei minutengenau segmentierter Referenzreihen mit tickgenauem Beginn und Ende des Regens, Neustart bei Schritt 116 während einer Himmelsgeneration und identischer Folge bis 128. Die strenge TypeScript-Prüfung der Engine besteht.

**Klima.** [Rohdaten](klima.csv) aus `cargo run --example klima --release --locked --offline`. Je Profil sechs Seeds, je Seed 43.200 Minutenwerte ab Tag null an derselben Stelle. Regenzeit zählt jede Minute mit positiver Rate, Ereignisse beginnen nach einer trockenen Minute. Die längsten Ereignisse im gemäßigten Klima dauern 292 bis 1.008 Minuten. Alle sechs Reihen enthalten klare und bedeckte Phasen, Nebel- und Gewitterpotenzial über 50 %. Das kalte Profil hat in allen Reihen Schnee. Die Wetterzustände sind hier Werte, noch keine Aussage über Blitz- oder Schneebilder.

| Profil | Niederschlagszeit | Ø längste Trockenzeit | Starts/Tag |
|---|---:|---:|---:|
| Gemäßigt | 11,947 % | 4,660 Tage | 0,806 |
| Kalt | 26,485 % | 0,820 Tage | 3,733 |
| Wüste | 0,730 % | 21,786 Tage | 0,056 |

Die Standardlagune hat 3.308 nasse Minuten (7,66 %), Seed 1359269906 hat 6.787 (15,71 %). Das Mittel besteht alle drei Grenzen. Die Einzelreihen erfüllen das Regenband nicht durchgehend. Das entspricht der Streuung der 200 Referenzfenster. Eine erneute Eichung muss die Verteilung ganzer 30-Tage-Fenster einbeziehen.

**Darstellung.** 4.096 Säulen mit vier i32-Werten für die Wolkendarstellung, 64 KiB im Worker und 16 KiB auf der GPU. 32 Säulen je Schritt plus Ortsprobe zu je 64 Einheiten. Eine Generation dauert 128 Schritte und hat eine einzige Bezugszeit. Die Karte deckt mit 400 m Abstand 25,6 km für den bis 11 km versetzten Schatten ab. Das Wetterfeld selbst bleibt bei 250 m Abstand. Der Höhenwind entspricht W3 mit 300 und 90 cm/s. Die optische Tiefe wird in 5 oder 12 Abschnitten integriert, das Wolkenmuster in 16- und 32-m-Stufen abgetastet. Wolkenschatten verwenden die projizierte Dichte. Die Sonne wechselt minutenweise. Alle vier Sonnenkarten werden vor demselben Bild erneuert. Diese einfache Lösung kann bei Zeitraffer teuer werden. Der frühere Himmel ist über `himmel=0` erreichbar, `wolken=0` lässt das Tageslicht aktiv. Die zusätzliche Speicherung von Feuchte in drei vertikalen Schichten aus dem Entwurf fehlt noch.

**Prüfschalter.** `?engineV2=lagune-zielbild&seed=42&wetter=heiter&uhr=16.65&zeitraffer=1`. Weitere Wetterlagen sind auto, klar, wolken, nebel, wind, regen, gewitter und schnee. Die Uhr nimmt Dezimalstunden, Zeitraffer 0 friert das Wetter ein, 1 bis 3.600 bewegt es. Die Befehle haben eine Spielminute Vorlauf und 30 Tage Haltezeit.

**Zeit.** Sichtbarer Chrome, RX 7900 XTX, 1.672 × 941, Stufe 3, Netzbetrieb. [Erster Versuch](abend-1/messung.json) p95 0,909 ms. Unter gleicher Bewölkung bei 16,65 Uhr sank die Prüfzeit von [7,630 ms](abend-2/messung.json) auf [0,970 ms](abend-4/messung.json) im Schritt 600. Systemlast vor den beiden Läufen 22 und 24 %. Der Schritt einschließlich Prüfung kostete zuletzt 1,360 ms, das Mittel 0,381 ms und die schlechteste Sekunde 0,394 ms. Die Prüfsumme liest nun die Wasserzustände und die Reihenfolge der Warteschlange direkt, ohne ein Speicherabbild zu erzeugen. Sie verwendet beim Ändern ermittelte Blockprüfsummen und schließt ausstehende Bildübertragungen aus. Der Speicherdateischutz bleibt separat. [Heiter](abend-3/messung.json) p95 0,908 ms, Maximum 1,317 ms bei 100 GPU-Werten. Die Stichproben ersetzen keine Kamerafahrt.

[Automatik bei 120-facher Zeit](wetter-auto/messung.json), CPU vor Start 13 %. In 600 Schritten vergehen 20 Spielminuten. Bewölkung 13,66 → 17,26 %, Wind (156,117) → (46,−56) cm/s. Die Sonnenkarten brauchen bis 4,611 ms. Die GPU erreicht p95 4,895 und maximal 5,993 ms. Der [Bodenkontrast](wetter-auto/boden.json) liegt bei 0,1075. H bleibt verfehlt.

## Stufe 4 · Luft und Sicht

[Vergleich mit Bild 1](nebel-3/tafel.jpg) · [Skalierung 2](nebel-3/bild-2.png) · [GPU- und Schrittwerte](nebel-3/messung.json). Gelände und Pflanzen entstehen weiter aus dem Seed. Der [erste Himmel](nebel-1/tafel.jpg) war beim Sonnenaufgang zu rosa. Beim [zweiten Versuch](nebel-2/tafel.jpg) versank auch der Vordergrund. Jetzt bleiben Ufer und Wasser dort klarer. Gegenüber der Vorgabe sind die Baumkronen einfacher, der Nebel ist gleichmäßiger und die Wolken haben weniger Zeichnung. Volumenlicht nutzt dieselbe Sonne wie der Boden und integriert Nebel, Rauch und Staub gemeinsam in höchstens 14 oder 38 Abschnitten. Der äußere Höhenverlauf wird bis 1.024 m integriert. Der Nahbereich liest die Außenverbindung mit einem ungefilterten Zellzugriff. Die Helligkeit des Umgebungslichts berücksichtigt in der hohen Stufe die Höhe der Überdeckung. Feine Lichtlecks an Kanten sind damit nicht ausgeschlossen.

**Wind.** `cargo run --example wind --release --locked --offline` mit der HCIT-Belegung des Stadtblocks. Identisch zum Datenbestand aus Luftraster 2, SHA-256 `29c4a8695e4b7f6266da0bae25956f20362fc06f9f234f4b7ab00eb15130e46c`. [Rohdaten](wind-final.csv), 320 cm/s von −X oder −Z. Vektor zwischen den beiden Zellmitten bei 1,75 und 2,25 m sowie 7,75 und 8,25 m gemittelt, dann Betrag durch 320. Die Linien liegen hinter A und B, die zusätzlichen Einzelorte aus dem Stadtversuch stehen in derselben Datei. Keine Mittelwerte über ganze Straßenflächen.

| Richtung und Ort | Anteil bei 2 m | Anteil bei 8 m |
|---|---:|---:|
| +X A, Schicht 4 | 13,3 % | 96,4 % |
| +X B, Schicht 4 | 16,5 % | 100,0 % |
| +X B, Schicht 10 | 13,0 % | 98,9 % |
| +Z A, Schicht 4 | 12,8 % | 98,6 % |
| +Z B, Schicht 4 | 37,5 % | 100,0 % |
| +Z B, Schicht 10 | 12,8 % | 98,6 % |

[Erste Abschattung](wind-1.csv) und [erste Drucklösung](wind-2.csv) ließen hinter B unten 191 bzw. 189 cm/s durch. [Versuch 3](wind-3.csv) rechnet mit acht abwechselnden Durchgängen, Überrelaxation 7/4 und quadratischer Abschwächung der verbleibenden Öffnung. In der Endfassung sperren dünne Trennwände auch innerhalb einer Luftzelle. Bei mehreren getrennten Hohlräumen einer Zelle bleibt nur der größte zusammenhängende Teil. Das kann kleine Luftwege schließen. Die Gasse erreicht in +Z nur 321 cm/s. Am offenen Messort im Haus A verbleiben in +X rund 54 cm/s. Im vollständig geschlossenen Prüfraum sind Wind und Außennebel beide null.

**Zeit und Speicher.** 128 × 32 × 128 Zellen à 0,5 m. Zwei horizontale Windvektoren mit je zwei i32 in cm/s, Belegung als u64, Öffnungen und Druckfeld, Erreichbarkeit, Suchstand und 60 Schritte Überblendung. 26.757.107 Arbeitseinheiten je vollständigem Kartenwechsel mit 16.384 Besuchen pro Schritt. Das sind 1.694 Schritte einschließlich Überblendung oder 28,23 s. Eine neue Anforderung wartet auf den Abschluss der laufenden Karte. Der Start berechnet die erste Karte beim Laden. Der langsame Wechsel bleibt offen. Der Nebellauf im sichtbaren Chrome (RX 7900 XTX, 240 Hz, Netz, 10 % CPU vor Start) brauchte 0,396 ms im Mittel, 0,425 ms in der schlechtesten Sekunde, maximal 2,800 ms einschließlich Prüfsumme. GPU bei 1.672 × 941 p95 2,924 und maximal 2,981 ms, insgesamt 788.323.516 erfasste Bytes inklusive 2 MiB Lufttextur. Diese Stichprobe ist keine Kamerafahrt.

**Ereignisse.** Eine entfernte feste Zelle gibt einen Staubteil an die zugehörige Luftzelle ab. Der Änderungsstrom unterscheidet Bruch und Übergang in einen beweglichen Körper hier nicht. Für die spätere Kopplung fehlen Bruchursache, genaue Druckquelle und Wirkungsradius. `measure=1&luftprobe=1&wetter=nebel&uhr=7.15` setzt deshalb eine explizite Prüfquelle bei (22,15,32) in Luftzellen. Schritt 240 gibt 20.000 Rauchteile ab, Schritt 420 startet die Gasfront mit 5 m Radius. Ein Teil entspricht 1/512 m³. Die Front besucht offene Nachbarn nach quadratischer Entfernung und Index. Rauch auf dem Weg zum Rand bleibt im Bestand. Im geschlossenen Restfall kommt er an den Ursprung zurück. Im [ersten Versuch](luft-1/rueckkehr.jpg) blieben von 20.000 Teilen nach Schritt 900 noch 4.824 als harter Ring sichtbar. [Messwerte](luft-1/lauf.json). Die Verteilung mit acht Teilen je Ziel und der abgeschnittene Fluss unter zwölf Teilen waren zu grob.

Beim [zweiten Versuch](luft-2/lauf.json) sank die Randdichte mit höchstens zwei Teilen je Ziel und fortgeschriebenen Flussresten. Aber 13.252 Teile blieben von Schritt 435 bis 900 stehen, weil beim Zerfall nur Besuche zählten. Spitze 4,620 ms bei 508. [Endfassung als Video](luft-3/luft.webm) · [Rauch](luft-3/rauch.jpg) · [Sichtöffnung](luft-3/gas.jpg) · [Rückkehr](luft-3/rueckkehr.jpg) · [Rohdaten](luft-3/lauf.json). Jetzt zählt das Alter in Schritten beim Besuch. Der Zerfall ist ein linearer Näherungsschritt, je Besuch begrenzt auf den Bestand. Die Front kann noch kurz als breite Schale auffallen. Rauch und Gas betragen in Schritt 435 noch 9.238 und 205.976, bei 600 noch 5.112 und 9.001, bei 900 beide null. Quelle 20.000 und 253.824, gleicher Zerfall, kein Randverlust, über 940 Schritte keine Bilanzabweichung. Ältester Gasauftrag sieben Schritte. CPU vor dem Lauf 11 %, Netz, sichtbarer Chrome, RX 7900 XTX. Mittel 0,589 ms, schlechteste Sekunde 0,848 ms, Spitze 3,310 ms inklusive Prüfung bei 600.

**Vertrag und Grenzen.** Pro Zelle drei u32 für Rauch, Staub, Gas, drei u8 Zerfallsreste, drei u16 Flussreste, letzter Besuch u32 und zwei Markierungen. Weitere Stoffe und Wärme brauchen eigene Mengen und Reste neben diesen Kanälen. Die vier Dreiergruppen in `air.balance` sind Bestand, Quelle, Zerfall und Randabfluss. HENV0004 enthält Karten, Arbeit, Front, Reserve und Restwerte. 8.192 Einheiten sind für Front und Transport reserviert, jeweils sechs Nachbarn plus zwei Verwaltungszugriffe. Änderungen und Luftkarte gehen dem Gasdurchlauf voraus. Die Front hat innerhalb dieses Durchlaufs Vorrang. Ein Dauerstrom mehrerer Explosionen kann Transport verzögern. Für extreme neue Ereignisraten fehlen eine getrennte Mindestquote und eine dauerhafte Überlaufprüfung der u32-Mengen. Beim Laden sind Bilddaten neu zu beziehen. `nebel=0` und `rauch=0` steuern nur die Ausgabe. Die Prüfung hinter der Ecke nutzt eine Wand mit freiem Umweg. Die geschlossene Kammer, die dünne Trennwand und das Laden mitten in einer Gasfront sind eigene Fälle. 35 von 35 Rust-Tests bestanden in `cargo test --release --locked --offline`, einschließlich der Bilanz und des geänderten Anteils für die Blockwarteschlange. Der gezielte TypeScript-Lauf war fehlerfrei.

## Stufe 5 · Niederschlag und Wind

**Versuchsstand 9667e8b8.** Der neue Stand HENV0005 enthält Kronen, Film, Schnee, laufende Summen und Übertragungsreste. Regen und Schnee teilen sich den Weg durch `rays.rs`. Vier Viertelstrahlen je Ort liefern den ersten Treffer mit Flächennormale. Bei senkrechtem Regen ist eine Bahn eindeutig, bei 1 zu 2 schrägem Regen sind es zwei. Je Spalte blockieren 128 Bits feste Zellen und 128 Bits Kronen. Kronen sind ruhende Scheiben aus den Hüllmaßen der Bäume. Lücken im einzelnen Blattwerk und die Bewegung einer Krone beim Schauer fehlen. Es gibt fünf feste Richtungen. Die Mischung erfolgt durch eine ganzzahlige Auswahl nach Windanteilen für Ort, Seed und Umlauf. Eine einzelne Spalte wechselt dabei sprunghaft. Fünf vollständige Trefferfelder zu vier u32 je Startort würden 20 MiB benötigen. Die Strahlen werden stattdessen direkt auf der aktuellen Belegung geprüft. Das verteilt auch den Suchaufbau nach Abriss. Bis zur Neubewertung vergehen höchstens 256 Schritte, also 4,27 s. Änderungen in diesem Zeitfenster wirken auf die gesamte seit dem letzten Besuch angesammelte Menge.

**Bilanz.** Ein Filmteil entspricht 1/32 µl. Der Zähler Q unterteilt ihn in 4.320.000 gleiche Teile, damit sowohl 1 µm/h Niederschlag als auch die linearen Raten für Trocknung und Schmelze ohne verlorene Reste darstellbar sind. Ein Voxel enthält 62.500.000 Filmteile oder 16.711.680 Wasservolumenteile. In `precipitation` stehen als Dezimalzeichenfolgen Eingang, noch unverteilte Menge, Film einschließlich Mulden, Schnee, verdunstet, außerhalb, kumulativ geschmolzen und der Rest der Konversion. Der Rest hat die Einheit Q mal 16.711.680. Die Schmelze ist eine Umbuchung. Rust und Worker prüfen in jedem Schritt die beiden Gleichungen.

```text
(Eingang − wartend − Film − Schnee − verdunstet − außerhalb) × 16.711.680
    = runoff × 62.500.000 × 4.320.000 + Rest
Wasservolumen = Nettozufluss am Rand + runoff
```

Der Film hält 65.536 Filmteile. Eine oben offene Mulde mit vier höheren Nachbarn hält zusätzlich 500.000. Überschuss läuft in den passenden freien Höhenbereich der Wassersimulation. Der Ansatz für die Schmelze entspricht 3 mm je positivem Gradtag. Schnee an einer senkrechten Wand rutscht vor der Wand auf den Boden. In der ersten Fassung konnte er innerhalb der Wand landen. Der neue Test prüft auch den äußeren Kartenrand. Auf schon sichtbarem offenem Wasser schmilzt Schnee sofort. Zu Beginn wurde auch höher gelegenes Wasser oberhalb einer geschlossenen Decke als Treffer gewertet. Jetzt zählt nur das direkt anschließende Wasser. Löcher in einer Auflage führen die Reste beim nächsten Besuch ab. Die Flächenliste braucht pro Eintrag 18 Nutzbytes im Speicherabbild, dazu acht Bytes je Spalte für Index und Länge sowie 16 Bytes Kronenmaske. Die Bildtextur umfasst 4 MiB und zeigt je Spalte eine obere, eine seitliche und eine Kronenprobe. Mehrere gleichzeitig nasse Höhlen und die vier Wandrichtungen lassen sich dort nicht vollständig unterscheiden.

**Abgelehnte Ansätze.** [Regen 1](regen-1/messung.json) mit 2.048 Startorten pro Schritt und jedem Tropfen als eigener Anstoß für das Meer brauchte bei 21 % CPU vor Start im Mittel 3,474 ms, in der schlechtesten Sekunde 3,968 und maximal 9,230 ms. [Regen 2](regen-2/messung.json) mit 1.024 Startorten und direkter Randbuchung nur für nachweislich verbundene, bereits ausgeglichene Meeresspannen unter einem Viertel Voxel Zufluss kam auf 1,303 / 1,474 / 3,605 ms bei 18 %. [Regen 3](regen-3/messung.json) erreichte 1,287 / 1,422 / 6,445 ms bei 7 %. Die Reservierung von 16.384 Einheiten preist Startspalten, keine einzelnen gelesenen Bits. Ein Viertelstrahl liest bis zu 65 Spalten. Je 8.192 Einheiten sind für Wasser und Aerosole reserviert, 16.384 für die Windkarte. Abzüglich Wetter bleibt der Rest der 65.536 Einheiten für Geometrie und Stoffe.

**[Regen auf Abriss als Video](regen-film/regen.webm)** · [Rohdaten](regen-film/lauf.json). Ein echter Klick am Ufer löste bei Schritt 369 eine Öffnung aus. Wasser reagierte im gleichen Schritt. 718 Folgeschritte bei Skalierung 2, sichtbarer Chrome am Netz und 14 % CPU vor Start. 1,582 / 2,375 / 4,510 ms einschließlich Prüfung bei 600. Diese Aufnahme vor der Wandkorrektur verfehlt F in allen drei Zeiten.

**Pflanzen.** Der Wind kommt aus zwei Höhen der Luftkarte mit 32 × 32 horizontalen Proben je Höhe alle zwölf Schritte. Die Bewegungsstärke ist eine Annahme. Der Prozessor liefert einen ungerundeten Ausschlag je Instanz, der Shader verschiebt horizontale Bänder mit einer gemeinsamen abschließenden Rundung. Das Schattenbild erhält dieselben Instanzen, auch außerhalb der Kamera. Bei hoher Stufe ergaben sich 768.836 zu 870.924 lokale Flächen mit Instanzen, also +13,28 %. Die 171 bis 535 % von Windraster V5 betreffen andere Modelle und feinere Schnitte. Die bereits zusammengefassten Exportflächen besitzen keine V4-Elternkette. Damit ist das Verfahren nur teilweise umgesetzt. Bewegliche Bänder sind 12,5 cm hoch, auf Sparsam 25 cm und nur bei Bäumen. Die Verschiebung erfolgt in Schritten von 3,125 cm. Die äußere Vegetation bleibt stehen.

**Grafikstufen.** `qualitaet=1|2|3|auto` steuert Lichtabstand 4/2/1, Schattenauflösung 1.024/2.048/4.096 und 2/4/6 Niederschlagsebenen. Sparsam verwendet acht statt 28 Nebelproben, fünf statt zwölf Wolkenproben und eine vereinfachte Himmelsspiegelung. Der längste von fünf GPU-Werten nach vier Vorlaufbildern auf Stufe 2 entscheidet. Bis 3,5 ms gilt Hoch, bis 6 ms Ausgewogen, darüber oder bei fehlenden Zeitstempeln Sparsam. Hersteller und Kernzahl sind keine Eingaben. `naesse`, `schnee`, `niederschlag`, `blitz`, `pflanzenwind` und `wellen` lassen sich jeweils mit 0 abschalten. Die Effekte für Wind, Niederschlag und Blitz verwenden getrennte Eingänge, teilen sich aber den Wetterzustand mit dem Himmel. Die Landschaft hat das vollständige Wetterbild. In der Stadt läuft die Niederschlagsrechnung ohne sichtbaren Film auf den Stadtmaterialien.

Der [erste Automatiklauf](auto-1/messung.json) konnte die Bodenmaske nach dem Vorlauf nicht lesen. Die Messanforderung wird nun bereits im Vorlauf weitergegeben. [Sparsam](spar-1/messung.json), Automatik und Regen 3 hatten zuvor in Schritt 600 jeweils `8981b60d9662136a`. In der ersten 30-s-Fahrt bei 1080p lag die GPU-Zeit bei 4,721 ms p95. Die einfachere Spiegelung und weniger Nebelproben brachten 3,773 ms auf derselben Strecke. Das sind Vorversuche auf der RX 7900 XTX. Auf einer kleineren Grafikkarte fehlen reale Messungen. Der Prüflauf mit exakter Gleichheit des Pixelfaktors scheiterte zunächst an 1,0000000298. Die Abmessungen des Renderziels werden weiterhin exakt verglichen.

### Bildhalt 5

| Situation | CPU vor Start | Umwelt Ø / schlechteste 60 / Spitze in ms | GPU p95 in ms bei 1.672 × 941 | Einschätzung |
|---|---:|---:|---:|---|
| [Regen](regen-4/tafel.jpg) · [Daten](regen-4/messung.json) | 8 % | 1,337 / 1,482 / 3,365 | 4,358 | Gut erkennbarer Schauer und nasse Steine. Lichter auf dem Grund treten zu stark hervor, das entfernte Laub wirkt zu massiv. |
| [Gewitter](gewitter-2/tafel.jpg) · [Daten](gewitter-2/messung.json) | 36 % | 2,101 / 3,096 / 6,260 | 4,472 | Blitze bei 826, 889, 908 und 1.098. Der Blitz liegt bei der Aufnahme am linken Rand. Die Decke wirkt flacher als im Beispiel. |
| [Schnee](schnee-2/tafel.jpg) · [Daten](schnee-2/messung.json) | 6 % | 1,038 / 1,161 / 2,880 | 4,325 | Schnee auf Terrassen und Wasser im Kontrast. Die Kronen bleiben zu grün und die Ferne ist noch blau. |
| [Wind](wind-6/tafel.jpg) · [Daten](wind-6/messung.json) | 21 % | 0,393 / 0,451 / 2,365 | 2,869 | Die regelmäßigen Wasserstreifen aus dem [Vorversuch](wind-5/tafel.jpg) sind aufgebrochen. Die Schaumkämme dürften deutlicher ausfallen. |
| [Automatik](auto-2/tafel.jpg) · [Daten](auto-2/messung.json) | 32 % | 1,404 / 1,619 / 4,365 | 3,747 | Ausgewogen bei maximal 4,894 ms in der Probe. Umwelt nach 600 Schritten wie Regen 4, `ac9fdb2930e232cc`. |

Jeweils sichtbarer Chrome am Netz, gemessene CPU-Gesamtlast bei Start, kein isolierter Fremdlastwert. Die Tafeln verwenden zweifache Skalierung, die Werte einfache. Gemeldete Grafikressourcen in Bytes auf Sparsam 269.064.980, Ausgewogen 383.709.076 und Hoch 795.799.028. Das sind Ressourcensummen der Szene, keine Treiber-Spitzenwerte. Die 100 GPU-Werte sind Standproben. J benötigt die gesonderten 30-s-Fahrten.

## Stufe 6 · Wüste und Skalierung

**Zwei Landschaften.** Für die Wüste zählt das Feld links oben auf Tafel 12464. Wie mit dem Eigentümer besprochen ist es eine Gestaltungsrichtung. Form, Lage und Material der äußeren Felsen entstehen je Seed. Die Lage der Testkamera und die Abstimmung des trockenen Klimas liegen beim Standort. Der unveränderte Materialexport bestimmt weiterhin den zerstörbaren 64-m-Kern. Die vorhandenen Einzelpflanzen bleiben dort erhalten. Außerhalb bekommen sie die Höhe der gezeichneten Oberfläche. Deshalb kann sich die Bildseite mit anderen Seeds ändern, ohne eine zweite feste Welt neben dem Physikkern zu bauen.

**Abgelehnte Formen und Kosten.** [Stand 1](wueste-1/tafel.jpg) blickt gegen die erste Stufe. Die entfernteren Berge verschwinden fast vollständig. [Anderer Seed](wueste-2/tafel.jpg). Im ersten Versuch suchte jede Höhenabfrage alle infrage kommenden Nachbarn. Die Liste der möglichen Formen wird jetzt einmal pro Geländekachel aufgebaut. Bei unveränderten Parametern ergaben sich für 2101, 4202 und erneut 2101 [3.321 / 3.272 / 3.490 ms](wueste-stand.json) und [962 / 867 / 850 ms](wueste-suche.json). Alle drei Außen- und Kernprüfsummen blieben identisch. Das sind Node-Zeiten für Generator und Außenflächen nach dem Einlesen. Das Laden des ganzen Spiels ist darin nicht enthalten.

Die [dichteren Berge](wueste-3/tafel.jpg) bildeten Pyramiden mit gleichmäßigen Treppen. [Seed 4202 im Wind](wueste-4/tafel.jpg). Der [Aufbau](wueste-final.json) stieg wieder auf 2.147 bis 2.624 ms. Ursache war unter anderem die 12,5-cm-Auflösung einer kompletten Kachel je Felsnadel. Diese Säulen haben keine Hohlräume. Daher reicht dieselbe Höhenabtastung wie bei den Tafelbergen. Die obere Felswand folgt jetzt örtlichen Brüchen, darunter liegt ein flacherer Fuß. Sehr dünne Nadeln können in der Ferne zwischen zwei Proben liegen.

**Staub und Niederschlag · c04f3cae.** Der eigene Wetterbefehl `wetter=staubwind` setzt 36,5 °C und Wind von 14,7 / 5,2 m/s. Ohne Befehl gilt das trockene Profil. Der Staub wird nur auf freiem Sand ohne Wasser, Auflage oder Niederschlag und bei lokal mehr als 6,5 m/s erzeugt. Die Schwelle und Menge sind Probeannahmen. Je Takt gibt es 16 über eine teilerfremde Schrittweite ausgewählte Spalten mit zusammen 128 Einheiten. Das Luftkonto erfasst einen atmosphärischen Spurenstoff. Feste Zellen werden dabei nicht abgetragen.

Senkrechter Regen prüft die höchste belegte Stelle einer Spalte. Die schrägen Viertelstrahlen lesen jeweils gemeinsam die Vereinigung ihrer Höhenintervalle. 675.840 Vergleiche mit der bisherigen Einzelverfolgung prüfen die Treffer einschließlich Normalen an Rändern und in allen Höhen. Weniger als 0,125 mm örtlicher Abfluss verbleiben bis zum nächsten Anstoß oder Überschreiten in der empfangenden Wasserspanne. Der Zugang zählt sofort vollständig zum Volumen. 45 Rust-Prüfungen im Release-Bau bestanden. [Gewitter bis Schritt 1.098](gewitter-3/messung.json) brauchte einschließlich Prüfsumme im Mittel 1,319 ms, in der schlechtesten Sekunde 1,997 und maximal 3,235 ms. Es blieben 77.269 Wasseraufträge offen. Gegenprobe aus Stufe 5 mit 114.017 offenen Aufträgen und 2,101 / 3,096 / 6,260 ms, CPU vor Start 36 % gegenüber jetzt 12 %. Der Vergleich erlaubt keine isolierte Zeitangabe für eine einzelne Änderung.

**Grafik.** Im 4K-Gewitter war die Lichtberechnung mit 5,21 ms p95 der größte gemessene Einzelposten. Der vorhandene 32-Bit-Eintrag eines Geländeblocks markiert nun 32 Teilbereiche zu 8 × 2 × 8 Zellen. Die Lichtstrahlen überspringen leere Bereiche. Ein Treffer wird weiterhin an einem einzelnen Voxel geprüft. Das braucht auf der GPU keinen zusätzlichen Blockspeicher. Die CPU hält 32.768 statt 8.192 Bytes für diese Einträge. Dunst nutzt je nach Dichte bis zu 7 / 13 / 20 Proben, lokale Gasfronten bis zu 8 / 18 / 28. Die Länge des integrierten Strahlabschnitts bleibt gleich.

| Vorversuch 4K | GPU p95 in ms | Licht p95 in ms | CPU vor Start |
|---|---:|---:|---:|
| [Gewitter vor Lichtänderung](fahrten/fahrt-gewitter-2160-q3-laufd1.json.gz) | 12,468 | 5,21 | 18 % |
| [Gewitter mit Teilbereichen](fahrten/fahrt-gewitter-2160-q3-laufe1.json.gz) | 9,623 | 1,79 | 15 % |
| [Nebel mit 28 Proben](fahrten/fahrt-nebel-2160-q3-laufe1.json.gz) | 12,039 | 1,79 | 25 % |
| [Nebel mit 20 Proben](fahrten/fahrt-nebel-2160-q3-lauff1.json.gz) | 10,847 | 1,79 | 5 % |

### Bildhalt 6 · 73ecd9d3

[Seed 2101, heißer Nachmittag](wueste-7/tafel.jpg) · [Seed 4202, Staubwind](wueste-8/tafel.jpg) · [Aufbau und Nahtprüfung](wueste-fels.json)

Die überarbeitete Außenwelt brauchte 329, 287 und 269 ms bei 7 % CPU vor Start. 243.334, 230.703 und wieder 243.334 Flächen. Alle Eckwerte auf dem 12,5-cm-Raster, maximaler Höhenunterschied an den 2.048 Randproben null. Bitgleiche Wiederholung von 2101 bei anderer Außenwelt für 4202. Die [Zwischenstände](wueste-5/tafel.jpg) und [der Windversuch](wueste-6/tafel.jpg) zeigten die harte Grenze der Pflanzendaten. Der Generator verteilt jetzt außerhalb der drei gelieferten Streifen zusätzliche trockene Pflanzen nach Sand, örtlicher Stufung und Seed. Die letzte Bildfassung zeigt gut lesbare Steilkanten, gestreiften Stein und kleinere Baumgruppen. Die Stufen im Sand sind noch zu regelmäßig, der Fernbewuchs zu dünn und der Staubwind im Standbild kaum erkennbar. Staub im Luftkonto nach 600 Schritten im Windversuch mit Abriss und Verwehung zusammen 3.585 erzeugt, 3.137 abgebaut und 448 vorhanden.

| Lauf | Stufe | Pflanzen | CPU vor Start | Umwelt Ø / schlechteste 60 / Spitze in ms | GPU p95 in ms |
|---|---|---:|---:|---|---:|
| [2101 · 37,62 °C](wueste-7/messung.json) | Hoch | 3.562 | 6 % | 0,699 / 0,804 / 3,255 | 3,326 |
| [4202 · 36,5 °C](wueste-8/messung.json) | Sparsam | 2.258 | 8 % | 0,703 / 0,849 / 3,590 | 1,970 |

Unterschiedliche Seeds und Wetter, daher kein Leistungsvergleich zwischen diesen beiden Zeilen. Sichtbarer Chrome, Netzbetrieb, RX 7900 XTX, 1.672 × 941. Beide Aufnahmen neben der Tafel wurden mit doppelter Skalierung gespeichert. Beim [klaren Blick auf die Lagune](klar-1/tafel.jpg) stieg der [örtliche Kontrast](klar-1/boden.json) auf 0,1124. Für H fehlen 0,0176.

**Grafik in derselben Regenszene.** [Prüfung mit serieller Physik bei 1.280 × 720](grafik/vergleich.json). Die 4.096 möglichen Einzelpositionen eines Geländeblocks sowie leer und voll wurden auf die zugehörigen Masken geprüft. Bei fehlenden, ungültigen oder langsamen GPU-Proben fiel die Auswahlfunktion im Test auf Stufe 1. In der realen Szene ergaben fünf Proben maximal 1,652 ms und somit Stufe 3. Die Automatik verwendet die GPU-Zeit beim Start. Eine Dauerregelung bei Wetterwechsel oder ein gemessener Nachweis für eine schwächere Karte fehlen.

| Stufe | gemeldete Ressourcen in Bytes | Umwelt nach 600 Schritten |
|---|---:|---|
| [Sparsam](grafik/stufe-1.jpg) | 193.133.364 | `ac9fdb2930e232cc` |
| [Ausgewogen](grafik/stufe-2.jpg) | 306.798.996 | `ac9fdb2930e232cc` |
| [Hoch](grafik/stufe-3.jpg) | 685.490.580 | `ac9fdb2930e232cc` |
| [Automatisch](grafik/stufe-auto.jpg) | 685.490.580 | `ac9fdb2930e232cc` |

Einzeln mit dem Wert 0 abschaltbar sind `himmel`, `wolken`, `nebel`, `rauch`, `staub`, `wasser`, `lichtmuster`, `spiegelung`, `wellen`, `schaum`, `stroemung`, `naesse`, `schnee`, `niederschlag`, `blitz` und `pflanzenwind`. Die optische Dichte und die bewegten Elemente skalieren über gemeinsame Rechenwege. Die Schalter verändern keine Wetterbefehle. Zwei Sammelproben [ohne](grafik/stufe-1-aus.jpg) und [mit Wasser](grafik/stufe-2-aus.jpg) behielten die gleiche Umwelt-Prüfsumme. Rauch und Staub wurden zusätzlich im Texturfeld getrennt geprüft. Die Versuche isolieren nicht jeden Schalter in einem eigenen Bildschirmfoto.
