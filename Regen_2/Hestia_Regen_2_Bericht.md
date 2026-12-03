# Hestia · Regen 2: Wandtreffer, Neigungen und verteilte Arbeit

[Belegt] 03.12.2026. Kennzeichnung je Absatz/Tabelle: **Belegt** = Quelle, **Gerechnet** = Rechnung/Messung, **Annahme** = Modellregel.

## 1. Ergebnis

[Gerechnet] **Wandstreifen behoben, Mengen erhalten, örtliche Ergebnisse bytegleich. Das Zeit-Ziel beim Windwechsel ist nicht bestanden.** Die beiden örtlichen Abrissfälle bleiben in den gemessenen Regen- und Muldenportionen unter 1 ms. Der vollständige Richtungsaufbau überschreitet die Grenze auch mit kleinerer Portion. Der laufende Nässetakt kostet ebenfalls teilweise mehr als 1 ms. Die Probe ist deshalb keine Einbaufreigabe.

[Belegt] Zuerst gelesen: [STAND.md, E9 und „Regen“][Q1], danach [Regen/][Q2]. Übernommen: HCIT-Einleser, Flächenschlüssel, Stoffwerte und Muldenreferenz. Herkunft und Prüfsummen: `quellen.json`.

[Gerechnet] Stadt: 512 × 128 × 512 Zellen, 125 mm Kante, 2.946.022 feste Zellen. Eingabe-SHA-256: `29c4a8695e4b7f6266da0bae25956f20362fc06f9f234f4b7ab00eb15130e46c`. Zwei Abrisse: ursprünglicher Dachquader mit 17.536 Zellen; außerdem genau 80.000 feste Zellen. Für letzteren werden in x=32..255, z=32..159, y=12..127 die ersten belegten Zellen in Z/Y/X-Reihenfolge entfernt. Zelllisten: `daten/run1/basin/*/changes.csv`.

## 2. Wand vorher und nachher

[Gerechnet] Der alte Strahl durch die Feldmitte erzeugt an der Wand `0,0,32,0` wiederholt. Neu teilen vier Strahlen das Feld gleichmäßig. Startstellen: `(p+1/2)/4`, p=0..3. Jeder trägt Gewicht 8 und sucht seinen eigenen ersten festen Treffer. So erhält keine verdeckte Nachbarfläche umverteiltes Wasser.

[Gerechnet] Prüfwändchen: 12 × 32 Flächenzellen, 1,5 m breit und 4 m hoch. Vorher erhalten 96 Zellen Gewicht 32, nachher alle 384 Zellen Gewicht 8. Summe vorher und nachher: **3.072**. Bei einer Dosis von 1 µl je waagerechtem Feld sind das in beiden Bildern 96 µl. Bei 1:2 erhält jede Wandlage Gewicht 16. Bei senkrechtem Regen trifft der seitliche Regenfluss keine Wand.

[Belegt] Das Bild mit gemeinsamer Farbskala liegt im ZIP unter **`bilder/wand_vorher_nachher.png`**. Rohwerte: `daten/run1/rain/wall.csv`; Zeichenskript: `render_wall.py`.

[Gerechnet] Diagonal kann zwischen zwei Voxeln eine Restfläche von 1/32 sichtbar bleiben; vier Strahlen würden dort 1/4 liefern. Deshalb: q² Quadrate, die q Quadrate auf der Diagonalen nochmals in Dreiecke teilen. Das ergibt 20 Strahlen bei q=4 und 6 bei q=2, insgesamt Gewicht 32. Begründung und Gegenprobe: `phasen_beweis.txt`, `src/rain2_extra_tests.cpp`.

## 3. Drei Neigungen und acht Richtungen

[Annahme] Es sind **Raster-Achsneigungen**: senkrecht `(0,-1,0)` sowie `(sx,-q,sz)` mit q=4 oder 2. sx/sz folgen den acht Himmelsrichtungen. West bedeutet Bewegung nach +X, Nord nach +Z. Diagonal steht in beiden Achsen derselbe seitliche Wert. **Die räumliche Gesamtneigung ist diagonal daher √2/q, nicht 1/q.** Gleiche physische Winkel in allen Richtungen sind damit nicht geliefert; diese Grenze gehört zur Bewertung der drei Profile.

[Gerechnet] 24 Kombinationen gemessen; die acht senkrechten Karten sind bytegleich: 17 verschiedene Profile. Pro Startfeld: senkrecht 1 Strahl, achsparallel 4 beziehungsweise 2, diagonal 20 beziehungsweise 6. Seitlicher Zufluss wird mitgeführt; Strahlen, die den Kern niemals betreten, zählen nicht als Eingang. Ohne festen Treffer bleibt der eingetretene Anteil als Außenabfluss erhalten.

[Gerechnet] **Kosten je Kombination:** Summe der gemessenen Kartenportionen in ms, Bereich beider Läufe, auf ganze ms gerundet; dahinter Zahl der Schritte bis Freigabe. Gemeinsames Profil: höchstens 32.768 Such-/Verwaltungseinheiten je Suchschritt. Die Tabelle misst den ersten Treffer je Strahl, keine Luft-Regenmaske. Laden, Reservieren, Export und Kontroll-Neuaufbau sind nicht enthalten.

| Wind kommt aus | Senkrecht: ms / Schritte | 1:4: ms / Schritte | 1:2: ms / Schritte |
|---|---:|---:|---:|
| W | 85..97 / 914 | 447..616 / 4.855 | 345..353 / 3.088 |
| NW | 89..91 / 914 | 3189..3436 / 30.950 | 1346..1577 / 13.915 |
| N | 90..119 / 914 | 458..535 / 4.847 | 377..537 / 3.078 |
| NE | 94..128 / 914 | 3200..3231 / 30.963 | 1418..1562 / 13.924 |
| E | 86..124 / 914 | 440..531 / 4.857 | 362..362 / 3.090 |
| SE | 93..131 / 914 | 3265..3573 / 30.954 | 1479..1550 / 13.912 |
| S | 83..96 / 914 | 528..568 / 4.845 | 392..475 / 3.074 |
| SW | 83..147 / 914 | 3039..3364 / 30.939 | 1346..1567 / 13.901 |

[Gerechnet] Bei 60 Hz entspricht das bis zur neuen Karte: senkrecht 15,23 s; achsparallel 1:4 etwa 80,75..80,95 s; diagonal 1:4 etwa 515,65..516,05 s; achsparallel 1:2 etwa 51,23..51,50 s; diagonal 1:2 etwa 231,68..232,07 s. Das sind aus Schrittzahlen berechnete Weltzeiten, keine gemessenen Wartezeiten eines Browsers. Die Prozesse rechnen ohne Echtzeitpausen.

## 4. Feste Portionen und Umschalten

[Annahme] E9: festes Weltprofil, keine Uhrentscheidung. Reihenfolge: Puffer kopieren, Änderungen anwenden und Strahlen markieren, Strahlen abarbeiten, ganze Karte freigeben. Auch mitten im Strahl kann unterbrochen werden. Kopien und Markierung haben feste Grenzen. Ein Auftrag zur Zeit.

[Belegt] `rain2.cpp`: je Schritt höchstens 32.768 kopierte u32-Einträge, 128 geänderte Zellen samt Rückprojektion oder 32.768 Sucheinheiten; Freigabe durch Puffertausch. `basin2.cpp`: 1.024 Einheiten, einschließlich Warteschlangen und Aufräumen.

[Gerechnet] Die alte Regenkarte bleibt bis zum Tausch unverändert. Der kleine Windtest vergleicht ihre Bytes nach jeder Portion. Der Stadtwechsel West 1:4 → Nordwest 1:4 prüft den erhaltenen alten Puffer und die neue Karte gegen den Neuaufbau. Mit nur **8.192** Einheiten kostet er **123.797 Schritte = 2.063,28 s** bei 60 Hz. Größter Schritt: **8,485 ms** in Lauf 1 und **1,814 ms** in Lauf 2; 20 beziehungsweise 3 Überschreitungen. Die kleinere Portion rettet die 1-ms-Grenze nicht. Beim normalen Profil beträgt die größte beobachtete Spitze über alle Kombinationen **14,687 ms**. Die Ursache der Spitzen ist nicht bestimmt.

[Gerechnet] Örtliches Regenupdate bei West 1:4, einschließlich Kopieren, Änderungen, Markieren, Suchen und Veröffentlichung; Zeitbereich umfasst beide Läufe:

| Abriss | Markierte Teilstrahlen | Gesamte Rechenzeit | Größte Portion | Schritte / Weltzeit |
|---|---:|---:|---:|---:|
| 17.536 Zellen | 12.672 | 4,773..9,335 ms | 0,390 ms | 216 / 3,60 s |
| 80.000 Zellen | 20.199 | 9,910..11,185 ms | 0,844 ms | 751 / 12,52 s |

[Gerechnet] Beide örtlichen Regenkarten sind bytegleich zum Neuaufbau; alle gemessenen Portionen dieser beiden Fälle bleiben unter 1 ms. Gemessen wurde hier West 1:4.

[Annahme] Die vorgesehene Weltregel hält beim Abriss auch die alte Geometrierevision gültig, bis die neue Revision zusammen mit ihren Karten bereitsteht. So regnet es nicht auf bereits entfernte Flächen. Das verzögert den sichtbaren Abriss bewusst. Die Regen-, Mulden- und Nässeprobe testen ihre jeweiligen Übergänge; ein gemeinsamer Engine-Takt aller drei ist noch nicht umgesetzt.

[Gerechnet] **Ladekosten sind nicht versteckt im 1-ms-Ergebnis enthalten:** Der neue Windpuffer wird vor den Portionen reserviert; dafür wurden 6,139 und 62,888 ms gemessen. Der Mulden-Doppelpuffer wird beim Laden aufgebaut. Die Nässeprobe kennt beide Trefferkarten beim Laden und reserviert dort mögliche Empfänger. Ihr Metadatenaufbau kostet 45,864..56,195 ms zusätzlich zum Einlesen. Eine bereits geladene Pufferreserve ist deshalb Voraussetzung der kleinen Portionen, keine hier gelöste spontane Speicherbeschaffung.

## 5. Muldenindex örtlich erneuern

[Belegt] Die Beckenregel bleibt aus der ersten Lieferung erhalten: zusammenhängende freie XZ-Fläche einer Y-Ebene, überall fester Boden, kein Randkontakt. Die Kennung ist der kleinste Boden-Flächenschlüssel. Der vollständige alte Suchlauf bleibt als unabhängige Vergleichsfunktion erhalten.

[Gerechnet] Suchanfänge: geänderte Zelle, vier seitliche Nachbarn und darüber. Betroffene alte Becken vollständig zurücknehmen, von dort neu suchen. Rand oder Bodenloch erlaubt frühen Abbruch als „offen“. Keine feste Entfernungsgrenze: Große geschlossene Becken können große Suchen erfordern. Unberührte Becken bleiben stehen; nur geänderte Speicherseiten werden zurückkopiert.

[Gerechnet] Ergebnis und Kosten beider Läufe; Freigabe zählt die anfängliche Begin-Portion mit:

| Abriss | Becken vorher → nachher | Neu besuchte Luftzellen | Lokale Gesamtzeit | Größte Portion | Freigabe nach Portionen |
|---|---:|---:|---:|---:|---:|
| Dach | 11 → 10 | 23.765 | 18,494..20,184 ms | 0,399 ms | 296 = 4,93 s |
| 80.000 Zellen | 11 → 9 | 122.663 | 88,721..94,797 ms | 0,425 ms | 1.381 = 23,02 s |

[Gerechnet] Mit Aufräumen: 308 beziehungsweise 1.404 Portionen; nur 11.264 beziehungsweise 22.528 u32-Zellen zurückkopiert. Vollständiger Vergleichsaufbau: 249..286 ms. **Bodenflächen und Beckenkennungen stimmen bytegenau überein.** Zehn gezählte Fälle und 240 aufeinanderfolgende Änderungen bestehen ebenfalls, einschließlich Teilung, Vereinigung und eines 253 Zellen langen Beckens.

## 6. Nässe über den Abriss

[Annahme] Wassereinheit jetzt **1/32 µl**. Alte Filmkapazitäten, Muldenkapazität und Trocknungsraten werden mit 32 multipliziert. Die Regenhöhe behält die frühere Restrechnung: `Q, r = divmod(r + 20*15625, 216000)`. Eine Teilfläche mit Gewicht w erhält `Q*w` Einheiten. Deshalb gehen beim Teilen keine Bruchteile verloren. Der gemeinsame Regenrest bleibt gespeichert; er ist erst beim Ausschütten Wasserinput.

[Annahme] Film einer entfernten Fläche fällt in derselben X/Z-Spalte zur ersten festen Oberseite der endgültigen Geometrie darunter. Bereits nasser Empfänger: addieren, Filmgrenze einhalten, Überschuss in Mulde oder Wasserübergabe. Ohne Boden: eigenes Außenkonto. Unveränderte Flächen behalten Film und Trocknungsrest. Stabile Beckenkennungen behalten Wasser bis zur neuen Kapazität; verschwindende Becken geben ihr Volumen ausdrücklich an die Wasserübergabe ab.

[Gerechnet] Ablauf: 3.600 Regenschritte, Abriss anfordern, 1.258 echte Warteschritte mit weiterlaufendem Regen und Abtrocknen, Abriss freigeben, weitere 3.600 Regenschritte, 3.600 Trockenphasen-Schritte. Insgesamt **12.058 Schritte**. Pro Warteschritt werden höchstens 64 Vorbereitungseinheiten gerechnet. Umschalten bei Schritt 4.858, also 20,97 s nach Anforderung. Der letzte Schritt überträgt den dann aktuellen Film, nicht einen alten Schnappschuss.

[Gerechnet] 3.624 entfernte nasse Flächen geben **578.426.840 Einheiten = 18.075.838,75 µl** an Flächen darunter ab. Davon bleiben 201.325.112 Einheiten im Film, 377.101.728 werden ordnungsgemäß Überlauf. Kein Abrisswasser verlässt in diesem Stadtfall den unteren Rand. Der atomare Transfer kostet 0,106..0,111 ms. Seine Arbeit ist von der Zahl der betroffenen Flächen abhängig; sie hat keine eigene feste Mengengrenze.

[Gerechnet] Bilanz nach jedem Wetter-Schritt und nach jeder Transfer-Entnahme und -Gutschrift:

`Eingang = Film + verdunstet + Mulden + Wasserübergabe + Regen-Außenabfluss + Abriss-Außenabfluss + unterwegs`.

[Gerechnet] Zusätzlich gelten `Überlauf = Mulden + Wasserübergabe` und `Abrissentnahme = unten abgegeben + Abriss-Außenabfluss + unterwegs`. **Alle Restfehler sind 0.** Endstand in 1/32 µl:

`109.058.195.456 = 55.852.488.050 + 3.329.198.244 + 2.984.321.304 + 40.989.149.906 + 5.903.037.952 + 0 + 0`.

[Gerechnet] Die vollständige Nässe kostet in den beiden Läufen zusammen über alle Schritte jeweils 12,664 und 14,110 s gemessene Rechenzeit. Größter einzelner Schritt: 19,262 beziehungsweise 17,921 ms. Schlechtestes 60-Schritt-Fenster: 1,997 beziehungsweise 2,182 ms je Schritt im Mittel. **Der gesamte Nässetakt erfüllt 1 ms nicht**, obwohl Vorbereitung und Filmübergabe einzeln darunter bleiben.

## 7. Wiederholung, Speicher und Lieferung

[Gerechnet] Messung: Cloud-Linux, AMD EPYC 9V74, g++ 14.2.0, C++17, `-O3`, ein Thread. Programme und Compiler liefen nacheinander. Rechnerdaten und Lastzähler vor/nach jedem Prozess: `daten/execution.json`. Keine Übertragung der Zeiten auf Ryzen, Laptop oder Browser. Uhren beeinflussen kein Rechenergebnis.

[Gerechnet] Zwei getrennte Prozessfolgen vergleichen **27 deterministische Dateien mit 302.048.213 Bytes direkt**, nicht nur ihre Prüfsummen. Alle sind gleich: vollständige Trefferkarten aller 24 Profile, beide lokalen Änderungen, Windwechsel, Mulden und fünf vollständige Nässezustände samt Bilanzzeilen. Zusätzlich stimmen vier Arbeitsabläufe ohne Uhrspalten überein. `daten/repeatability.json` enthält Dateiliste und SHA-256. Die zusätzliche Geometrieprüfung besteht 13.184 Prüfungen, darunter 312 Vergleiche gegen die volle Dreiecksteilung und 2.496 Spiegel-/Achstauschfälle.

[Gerechnet] Speicher, MiB = 1.048.576 Bytes:

| Teilprobe | Arrays einschließlich zugehöriger Szene | Höchster gemessener Prozessspeicher |
|---|---:|---:|
| Regen, ohne Kontrolllöser und Exportpuffer | 77,53 MiB | 92,81 MiB |
| Mulden, zwei Karten + Reserve + Szene + Änderungsliste | 295,15 MiB | 298,98 MiB |
| Nässe, obere Arraygrenze mit Lade-Arbeitsbereich | 59,60 MiB | 58,52 MiB |

[Gerechnet] Der Muldenindex allein verbraucht **256 MiB** für seine zwei dichten Karten. Er spart Arbeit, nicht Speicher. Getrennte Prozesse, kein gemessener Engine-Gesamtspeicher. Die Nässe-Arraygrenze addiert auch nicht gleichzeitig lebende Arbeitsbereiche.

[Belegt] ZIP: Quellen, Eingabe, Vertrag, Wandbild, Rohzeiten, Bilanzen, ausgewählte Zustände und Vergleiche. Große Regenkarten werden beim Wiederholen neu erzeugt: `python3 run_experiment.py --out reproduziert`. Erwartet: `all_equal: true`. Das Wandbild braucht zusätzlich NumPy und Matplotlib.

[Annahme] Vor Einbau: Richtungsaufbau, Nässetakt und Muldenspeicher verbessern; feste Arbeitsmengen beibehalten.

## Quellen

[Belegt] Fachliche Basis: [Projektstand][Q1] und [Regenlieferung][Q2]. Neue Zahlen: mitgelieferte Rechenläufe. Neuer Vertrag: `datenvertrag.json`.

[Q1]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/c58ba96fe732c12e2ee3eea1e654b04ba7eb9a69/docs/hestia/engine-v2/STAND.md
[Q2]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/35712c1737fa0ed7296dc92e63607d093fd16096/Regen

## Nicht gemacht

[Belegt] Kein Engine-Einbau, kein Rust-/WASM-/Browserlauf und keine Zielgerätemessung. Keine eingehaltene 1-ms-Grenze für vollständige Windwechsel oder den ganzen Nässetakt. Keine gleichen räumlichen Neigungswinkel in allen acht Richtungen. Kein gemeinsamer Echtzeittakt aller drei Bausteine, keine weiteren Eingriffe während eines laufenden Auftrags und keine spontane Aufbereitung unbekannter Nässemetadaten. Keine neue Luft-Regenmaske, Tropfenflugzeit, Spritzer, gebogenen Fallwege, bewegten Trümmer, Versickerung oder allgemeine Wasserströmung. Keine örtliche Strömung bei Becken-Teilung/-Vereinigung und keine neue Kopplung an Rauch, Staub, Feuer oder Nebel.
