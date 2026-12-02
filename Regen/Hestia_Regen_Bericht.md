# Hestia · Regen: Regenschatten, Nässe und Wechselwirkungen

[Belegt] Stand 02.12.2026. Kennzeichnung je Absatz oder Tabelle: **Belegt** = Quelle, **Gerechnet** = Rechnung/Messung, **Annahme** = Modellwahl/Empfehlung.

## 1. Empfehlung und Grundlage

[Annahme] Empfehlung für E9: gerichtete Strahlspalten auf dem feinen Voxelraster, gespeicherter erster Treffer und ganzzahlige Wassermengen je Fläche. Nur betroffene Spalten erneuern. Bildnässe daraus ableiten. Grafikqualität und Uhr dürfen Wasser- und Brandzustand nicht ändern.

[Gerechnet] Auf dem ganzen Stadtblock betrifft der Dachabriss 3.168 beziehungsweise 3.200 von 278.528 Strahlspalten. Das lokale Ergebnis entspricht dem vollständigen Neuaufbau. Zwei getrennte Läufe liefern dieselben Zustandsbytes. Gemessen wurde eine native C++-Referenz.

[Belegt] Zuerst gelesen: [STAND.md, E9](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md). Szene und [HCIT-Einleser](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/engine/hestia-core/src/structure/voxel_scene.rs) stammen aus `a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf`. HCIT v1: 24-Byte-Kopf, 11-Byte-X-Läufe in Z/Y/X-Reihenfolge. Quellpfade, Git-Blobnummern und Links: `quellen.json`.

[Gerechnet] Eingabe: 512 × 128 × 512 Zellen, Zellkante 125 mm, 78.055 Läufe, 2.946.022 feste Zellen. SHA-256 der Stadtdatei: `29c4a8695e4b7f6266da0bae25956f20362fc06f9f234f4b7ab00eb15130e46c`. Der verlangte Abriss entfernt 17.536 belegte Zellen in x 40..103, z 52..99, y 56..127. Auch Balken und obere Wandteile im Quader werden entfernt.

## 2. Wo Regen ankommt

[Annahme] Fallrichtungen: West `(1,-4,0)`, Nord `(0,-4,1)`. Vier Zellen Fall verschieben Regen um eine Zelle. Start je Feldmitte an y = 128, dazu 32 Startspalten auf der Windseite für seitlichen Zufluss. Außerhalb der Testszene gilt freie Luft. In der späteren Welt muss dieser vorgelagerte Bereich geladen sein; unbekannt darf nicht frei heißen.

[Gerechnet] Die ganzzahlige Gitterdurchquerung endet am ersten festen Voxel, auch an Glas. Dach, Wand und Fahrbahn stammen aus derselben 3D-Belegung. Eine senkrechte Höhenkarte genügt für diese schrägen Fallwege nicht. Höchstens 192 vorberechnete Zellprüfungen je Strahl.

[Annahme] Exakte Gitterkante: zuerst seitliche Berührung, dann untere Berührung, dann diagonal betretene Zelle. Feste Punktkontakte stoppen; freie erhalten kein Wasser. Diese konservative Rasterregel ersetzt keine Tropfenrechnung. Ein Strahl je Feld erfasst keine Teilflächenabdeckung.

[Gerechnet] `rain_count.raw`: freie Zellen auf positiven Wegstücken, hier stets 0 oder 1. `cache.bin`: Treffer und Stoppnummer. `hits.bin`: Strahlzahl je Fläche. Nie getroffene trockene Flächen haben implizit Nässe 0.

## 3. Änderung: nur betroffene Strahlspalten

[Gerechnet] Je geänderter Zelle liefert eine Tabelle alle Versätze ihrer Höhe, einschließlich Kantenkontakte. `Start = Zellposition - Versatz` bestimmt die Strahl-IDs. Bitfeld, danach aufsteigende IDs: alten Pfad bis vor dem gespeicherten Treffer zurücknehmen, denselben Strahl neu verfolgen. Kein Vollscan der Weltspalten. Ein Windwechsel erfordert den vollständigen Neuaufbau.

[Gerechnet] Kosten aus Lauf 1; Zellprüfungen enthalten auch den offenen Außenraum. Die Sortierarbeit und die Auswahl des Abrissquaders stehen gesondert daneben.

| Größe | West | Nord |
|---|---:|---:|
| Strahlspalten insgesamt | 278.528 | 278.528 |
| Markierte Kandidaten nach Abriss | 3.168 | 3.200 |
| Tatsächlich geänderte erste Treffer | 3.168 | 3.200 |
| Vollaufbau vorher: Zellprüfungen | 47.291.291 | 47.212.424 |
| Rücknahme alter Pfade | 305.724 | 308.924 |
| Neue Pfade | 415.482 | 423.778 |
| Geänderte Zellen + Rückprojektionskandidaten | 43.840 | 43.840 |
| Sortiervergleiche der betroffenen IDs | 45.483 | 43.611 |

[Gerechnet] Die Abrissauswahl liest zusätzlich 221.184 Quaderzellen; eine vorhandene Änderungsliste kann sie ersetzen. Markierte Spalten sind allgemein eine sichere Obermenge. Nur bei diesem Abriss ändern alle ihren Treffer.

[Annahme] Im Kern Flächenzähler durch alte/neue Treffer örtlich ändern. Die Referenz sortiert die komplette Trefferliste nur für den Export, außerhalb der Schattenzeit. Die örtliche Erneuerung gilt ausschließlich für den Regencache; der Muldenindex wird hier vollständig aufgebaut.

## 4. Ergebnis der Karten

[Gerechnet] Zählgröße: freie Luftzellen einer Schnittebene, keine nassen Quadratmeter. Oberes und unteres Geschoss: x 42..101, z 54..97 bei y = 38 beziehungsweise y = 14. Viaduktkern: x 280..359, z 266..275 bei y = 14. Alle Bereiche und Karten sind in `bilder/` nachrechenbar.

| Bereich | Freie Zellen | West vorher → nachher | Nord vorher → nachher |
|---|---:|---:|---:|
| Wohnhaus, oberes Geschoss | 2.328 | 0 → 1.976 | 0 → 1.944 |
| Wohnhaus, unteres Geschoss | 2.296 | 0 → 82 | 8 → 48 |
| Geschützter Viaduktkern | 800 | 0 → 0 | 0 → 0 |

[Gerechnet] Oben schützt das intakte Dach vollständig. Nach dem Abriss bleiben Schatten hinter Wandresten. Die Zwischendecke schützt unten; durch Öffnungen gelangt örtlich Regen hinein, bei Nordwind schon vorher. Der Schnitt zeigt den offenen Treppenbereich.

[Gerechnet] Unter dem ganzen Viaduktgrundriss sind 5.952 Zellen der Ebene frei. Davon erreicht Westregen 468, Nordregen 2.520. Der Abriss am Wohnhaus ändert dort nichts. Der innere Prüfkern bleibt trocken; offene Randstreifen unter einer Überdeckung werden bei schrägem Regen teilweise nass. „Unter jedem Dachpunkt immer trocken“ wäre für diese Fallrichtung eine andere Regel als ein freier Fallweg durch die Voxelwelt.

[Belegt] Fünf Karten in `bilder/`: Stadtblock, Wohnhaus vorher/nachher, Viadukt/Schnitt, Nässe/Abtrocknen, Pfützenkonten. Keine WebGPU-Aufnahmen.

## 5. Nässe und Wasserbilanz

[Annahme] Ein Strahl vertritt 15.625 mm² horizontale Fläche. Wassereinheit: 1 µl = 1 mm³. Vier Fälle, jeweils trockener Start, 3.600 Schritte mit 20 mm/h, danach 3.600 trockene Schritte. Gleiche Dosis vorher/nachher; vorhandene Nässe wird nicht über den Abriss fortgeführt.

[Gerechnet] Pro Schritt und Strahl gilt `q, rest = divmod(rest + 20*15625, 216000)`. Eine Fläche erhält `q * Trefferzahl`. Der gemeinsame Regenrest genügt bei gleicher Intensität und Phase aller Strahlen. Nach 60 Sekunden sind das 5.208 µl je Trefferstrahl und Rest 72.000 von 216.000. Es werden keine Bruchteile weggeworfen. Die folgenden Konten zählen ganze µl; der noch nicht ausgeschüttete Rest bleibt separat im Zustand.

[Annahme] Reihenfolge: Zufluss, Filmkapazität/Überlauf, Abtrocknen. `e, trockenrest = divmod(trockenrest + rate, 60)` entfernt höchstens den Film. Unbrauchbare ganze Ansprüche verfallen, Bruchreste bleiben. Trockene Flächen pausieren den Zähler. Die Tabelle enthält frei gewählte Startwerte, keine Materialmessungen.

| Stoff | Filmkapazität µl | Abtrocknen µl/s | Abdunklung Q16 | Rauheit trocken/nass Q16 |
|---|---:|---:|---:|---:|
| Beton | 2.048 | 4 | 16.384 | 50.000 / 14.000 |
| Stahl | 256 | 8 | 5.243 | 26.000 / 8.000 |
| Glas | 128 | 8 | 0 | 6.000 / 4.000 |
| Ziegel | 4.096 | 4 | 16.384 | 55.000 / 16.000 |
| Holz | 4.096 | 3 | 19.661 | 45.000 / 13.000 |
| Asphalt | 512 | 2 | 22.937 | 50.000 / 10.000 |
| Erde | 8.192 | 1 | 19.661 | 59.000 / 17.000 |

[Annahme] Bildwerte: `W = film*65535/cap`, `dunkel = 65535-W*Abdunklung/65535`; Rauheit mit W zwischen Tabellenwerten mischen. Divisionen runden ab. Lineare Grundfarbe mit `dunkel/65535` multiplizieren; Metallart/Transparenz beibehalten. Dunkler und glatter ist hier ein Startmodell, keine geprüfte Nass-BRDF.

[Gerechnet] Erkannte Mulde: zusammenhängende freie Zellen einer Y-Ebene, seitlich geschlossen, kein Weltrand, fester Boden unter jeder Zelle. Treppenlöcher bleiben Abflüsse. Kapazität einer 125-mm-Schicht: 1.953.125 µl je Bodenfeld. Vorher 11 Mulden/18.236 Böden, nachher 10/17.836. Nur Überlauf auf diesen Böden füllt ihre Konten. Übriger Überlauf bleibt Wasserübergabe.

[Annahme] Innerhalb einer Mulde sofort sammeln, ab voller Kapazität weiterreichen. Noch keine Strömung oder Versickerung. Nur der Film trocknet; Pfützenkonten bleiben stehen. Die Mengenprojektion ist keine Wasseroberfläche.

[Gerechnet] Beispiel Westwind nach Abriss, nach 60 Sekunden Regen, alle Mengen in µl:

`1.373.245.440 Eingang = 1.127.455.645 Film + 26.473.440 verdunstet + 24.399.672 Mulden + 194.916.683 Wasserübergabe`.

[Gerechnet] Diese Gleichung und `Überlauf = Mulden + Wasserübergabe` werden nach jedem der 7.200 Schritte je Fall geprüft. Fehler: 0. Mengen und Bildwerte: `daten/naesse/`.

## 6. Rauch, Staub, Feuer und Nebel

[Belegt] Niederschlag trägt Rauchbestandteile zur Oberfläche [Q1]. Regenproben belegen stoff- und ereignisabhängige Aufnahme von Aerosolen und Mineralstaub [Q2]. Bei den untersuchten Holzbränden ist Kühlung ein zentraler Löschmechanismus [Q3]. Daraus folgt keine allgemeine Löschschwelle für Regen.

[Belegt] Verdunstender Regen kann Luft befeuchten und abkühlen und damit Nebelbildung fördern [Q4]. Erwärmung und Einmischen ungesättigter Luft können Nebel auflösen [Q5]. Regen darf deshalb nicht pauschal als Nebel-Löschsignal behandelt werden.

[Annahme] Reihenfolge: Fallweg/Abschirmung, begrenzte Luftverdunstung, Partikelaufnahme durch restliches Wasser, Ablagerung am ersten festen Treffer, Kontaktkühlung. Wasser nur einmal am Eintritt zuführen und Verdunstung einmal als Dampf buchen. Partikelfracht ablagern; bei vollständiger Verdunstung vor dem Auftreffen wieder freisetzen.

[Annahme] Danach Dampf gegen eine ganzzahlige äußere Sättigungskapazität prüfen: begrenzt kondensieren oder Nebelwasser verdunsten, nie beides im selben Schritt. Brennstoffwärme sinkt nur bei Kontaktwasser. Raten und Wärmegrößen bleiben Spielwerte, keine örtlich gerechnete Thermodynamik.

[Gerechnet] `interactions.py` zeigt drei lokale Fälle mit fiktiven ganzen Einheiten: geschützt, nass mit Brandkontakt und nass bei trockener Luft. Nach zwei Schritten fängt die Abdeckung im ersten Fall fünf Wassereinheiten ab. Im zweiten werden vier Rauch- und zwei Staubeinheiten abgelagert; die Brennstoffwärme fällt von 8 auf 2. Im dritten verdunsten fünf Regen- und vier Nebelwassereinheiten. Alle sechs Wasser- und Partikelbilanzen stimmen. Diese Beispiele sind nicht in den Stadtblocklauf eingekoppelt.

[Annahme] Das gemeinsame Luftraster kann 500 mm verwenden. Die 125-mm-Abschirmung muss jedoch pro Fallweg erhalten bleiben. Ein einziger gemittelter Regenwert für eine grobe Zelle, die zugleich Innenraum und Außenluft enthält, darf kein Wasser durch ihre Wand übertragen.

## 7. Datenvertrag und Messung

[Annahme] Vertrag: `datenvertrag.json`. Zustandskennung für die Engine: Weltbereich, Geometrierevision, Wetterprofil, Schritt. Änderungen in fester Reihenfolge vor Wetterverbrauch abschließen. Reicht Echtzeit nicht, wartet der logische Schritt; kein ausgelassener Regen oder veralteter Dachzustand. Portionierte Arbeitswarteschlangen fehlen in der Probe.

[Belegt] Ausgeliefertes Format: Zellindex `x+512*(y+128*z)`, Fläche `6*Zellindex+Seite`; Seiten `+Y,-X,+X,-Z,+Z,-Y`. Regenmaske u8, Strahlstopp zweimal u32, Film im RAM u16, in Dateien u32, Reste u32, Mengen u64. Binärfelder sind ausdrücklich Little Endian. `WETS` speichert Schritt, Regenrest, alle Konten sowie Film, Trocknungsrest und Überlauf je Fläche und Volumen je Mulde. Unveränderte Eingaben und das feste Profil gehören zur Wiedergabe. Uhren und Bildberechnung gehören nicht zum Weltzustand.

[Annahme] Beim späteren Abriss nasser Flächen Wasser örtlich an Wasser/Schutt übergeben. Unveränderte Flächen behalten ihren Zustand, neue erhalten eine neue Generation. Dieser Übergang wurde hier nicht ausgeführt.

[Gerechnet] Messrechner: Cloud-Linux, AMD EPYC 9V74, g++ 14.2.0, `-O3`, ein Thread. Zwei getrennte Prozesse je Programm, nacheinander. Zeiten in µs; Bereiche zeigen beide Läufe. Dateiausgabe und Kontroll-Neuaufbau sind von den Schattenzeiten getrennt.

| Arbeit | West | Nord |
|---|---:|---:|
| Erster Regencache, einschließlich Nullung | 210.835..235.876 | 125.526..130.173 |
| Abriss auswählen und Material ändern | 756..847 | 700..727 |
| Regencache örtlich ändern, mit Markierung | 1.966..1.969 | 2.025..2.457 |
| Voller Regencache nach Abriss | 214.546..223.907 | 136.832..137.523 |

[Gerechnet] Nässe je 7.200-Schritt-Fall: 5.027.386..5.953.152 µs Rechenzeit. Größter einzelner Schritt: 13.881 µs. Schlechtestes Fenster aus 60 Schritten: zusammen 99.595 µs, also aufgerundet 1.660 µs je Schritt. Der vollständige Muldenaufbau kostet zusätzlich 211.858..243.436 µs. Er ist nicht Teil des örtlichen Regenupdates. Diese Zeiten sind keine Zusage für WASM, Chrome, Edge oder die Zielrechner. Hintergrund-Zähler der Nässeprozesse sind gespeichert; für die früheren Geometrieläufe wurden sie nicht erfasst.

[Gerechnet] Speicher: Materialkopie 33.554.432 Bytes; ein Regenzustand einschließlich Maske, Cache, Markierungsbits und Pfadtabelle 35.825.408 Bytes. Der Prüfprozess mit zusätzlichem Kontrolllöser erreicht 108.240.896 Bytes RSS. Die Nässeprobe benötigt höchstens 41.709.198 Arraybytes einschließlich Materialkopie; ihr RSS erreicht 43.618.304 Bytes. Diese getrennten Prozesswerte sind keine Messung des Gesamtspeichers der Engine.

[Gerechnet] 41 deterministische Dateien sind zwischen Lauf 1 und 2 bytegleich, darunter alle Regenmasken, Treffer, Stoppcaches und vollständigen Nässezustände. Vergleichslisten und SHA-256 stehen in `daten/wiederholbarkeit.json`. Zeiten sind ausgeschlossen. Kleine Fälle prüfen Dach, Glas, dünne Wand, Öffnung, zweite Decke, Randzufluss, Voxeladdition/-entfernung, Windwechsel, Bilanz und Muldenüberlauf. Der Nachweis gilt für die ausgeführten Fälle, nicht alle künftigen Welten.

## Quellen

[Belegt] Qualitative Belege, keine Quelle der frei gewählten Stoffparameter:

- [Q1: Ponette-González u. a., 2026](https://onlinelibrary.wiley.com/doi/10.1111/gcb.71050), Rauch und nasse Ablagerung.
- [Q2: Audoux u. a., 2023](https://acp.copernicus.org/articles/23/13485/2023/), Messungen zur Aerosol-Auswaschung.
- [Q3: NISTIR 6191, 1998](https://www.nist.gov/publications/class-fire-suppression-experiments-nistir-6191), Versuchsbrände und Kühlung.
- [Q4: Koračin u. a., 2024](https://rmets.onlinelibrary.wiley.com/doi/10.1002/qj.4843), Regenverdunstung und Nebelbildung.
- [Q5: Wærsted u. a., 2019](https://rmets.onlinelibrary.wiley.com/doi/10.1002/qj.3465), Nebelauflösung.

## Nicht gemacht

[Belegt] Keine Änderung am Engine-Code. Kein Rust-/WASM-/WebGPU-Lauf, keine Messung auf den Zielgeräten, kein getestetes Laden der Zustandsdateien. Keine bewegten Trümmer, gebogenen Fallwege, weiteren Windwinkel, Tropfenflugzeiten, Spritzer, Versickerung oder allgemeine Wasserströmung. Keine lokale Erneuerung des Muldenindex, keine Fortführung eines nassen Zustands über den Abriss. Kein gemeinsamer Stadtlauf mit Rauch, Staub, Feuer und Nebel; dafür liegen Regeln und kleine Bilanzbeispiele vor.
