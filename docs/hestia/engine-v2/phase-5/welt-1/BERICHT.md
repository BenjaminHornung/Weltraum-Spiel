# Welt, Wetter und Wasser · Welt 1

Arbeitsstand ab Bild 1 `61a05973`. [Plan und Schnittstellen](PLAN.md). Solange ein Lauf fehlt, bedeutet NICHT MESSBAR ausdrücklich keine Abnahme.

| Prüfung | Urteil | Stand und Beleg |
|---|---|---|
| A Gleichlauf | NICHT MESSBAR | 36.000 Schritte und Neustart je Ort offen |
| B Bilanzen | NICHT MESSBAR | Sieben Konten offen |
| C Wasser | NICHT MESSBAR | Krater und Wandloch offen |
| D Luft | NICHT MESSBAR | Sechs Windorte und Raumprüfungen offen |
| E Wetter | NICHT MESSBAR | 30 Tage im Produkt offen |
| F Umweltzeit | NICHT MESSBAR | Drei Vergleichsläufe je Variante offen |
| G Zielbilder | NICHT MESSBAR | Urteil des Eigentümers steht aus |
| H Lagune | NICHT MESSBAR | Messbild offen |
| I Raster | NICHT MESSBAR | Wasser und Pflanzen in Bewegung offen |
| J GPU | NICHT MESSBAR | Neun Fahrten mit Wetter offen |
| K Ruhe | NICHT MESSBAR | 60 Bilder offen |
| L Bestand | NICHT MESSBAR | Kernvergleich offen |
| M Qualität | NICHT MESSBAR | Einzelabschaltung und Zeitwahl offen |
| N Pakete | NICHT MESSBAR | Vier unabhängige Nachrechnungen in Arbeit |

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
| Luftraster_Portionen | Prüfung offen | Besuchte Verbindungen einschließlich Ereignissen zählen. |
| Luftraster_Windschatten | Prüfung offen | In 2 m höchstens 40 %, in 8 m mindestens 70 % des Außenwinds. |
| Windraster V5 01 und 02 | geändert | Verfahren B mit einer Rundung. A riss 37,5 cm auf, B sprang bei mehrfacher Rundung 25 cm. 171–535 % Mehrflächen müssen im Produkt geprüft werden. |
| V4 01, Nachtrag 01, Teile V3 | übernommen | V4.1 enthält die Vorgängerstruktur. 160 Modelle, 1.529 Teile mit Eltern und Drehpunkt. |
| V4 02 und Nachträge 02, 03, 04 | verworfen als Bewegung | Die vier Sekunden wiederholen nur eine Windrichtung. Das Format bleibt lesbar. |
| Nebel und Wolken, Bericht und Paket | geändert | Abschnittsformel, gemeinsame Sonne und Lichtgenerationen. Texel von 1,56 m lecken durch Wände von 0,25 m. Übergang über 256 m hinaus erforderlich. |
| Explosionen und Werkzeuge | übernommen | Nur Gas, Staub und Eingang für die Druckwelle. Die Physik bleibt im Kern. |
| Feuer und Rauch, Referenz | übernommen als Schnittstelle | Raum für sechs Gase und Wärme. Keine Verbrennung. |
| Wetterfeld | übernommen | Reine Funktion aus Modell, Startwert, Zeit und Befehlen. Sieben Werte je 250 m. |
| Wetterfeld_2 | geändert | Runde Befehle und Klimaprofile bleiben. Tagesanteile allein erlauben zu viele kurze Schauer. |
| Wetterfeld_3 | Prüfung offen | Dauer, Trockenzeiten und Übergänge prüfen. |
| Wetterentwurf 30.11. | übernommen | 4.096 Säulen, bis zu 32 Gewitter. Für versetzte Wolkenschatten auch 11 km entfernt abfragen. |
| Regen | übernommen | Vier Teilstrahlen und Film in 1/32 µl zur exakten Abrechnung. |
| Regen_2 | geändert | Wandtreffer und örtlicher Umbau bleiben. Richtungswechsel über feste Karten, keine vollständige Neuberechnung. |
| Regen_3 | Prüfung offen | Abgleich mit den Eingaben und Umbauten der Referenz. |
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
