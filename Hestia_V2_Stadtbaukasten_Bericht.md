# Hestia Engine V2: Stadt-Baukasten als Zerstörungstest

**Abschlussbericht, 1. Dezember 2026.** Reproduzierbare Rastergeometrie mit getrennten Konstruktionsgruppen, prüfbaren Exporten und drei unabhängigen Stand-Rechenproben. Die gelieferten Referenzbilder bestimmen die Richtung: Industrie und Raumhafen, Gartenstadt mit Kanälen sowie gestaffelte Hochhäuser. Sie werden nicht als Beleg für die erzeugte Geometrie verwendet.

## 1. Ergebnis und Aussagegrenze

Geliefert werden **14 vollständig ausgeführte Gebäude**, **elf Spezialmodelle**, **neun parametrisierte Bauteilbeispiele** und **ein vollständig voxelisierter Testblock**. Das sind 35 gemessene Datensätze. Hinzu kommen vier große Gebäude ausschließlich als Entwürfe und ein Lageplan für 256 × 256 m. Der Testblock verwendet fünf der vorhandenen Gebäude; seine Zellen sind keine zusätzlichen unabhängigen Gebäudemodelle.

Die ausgeführten Gebäude erfüllen die vorgegebenen Zellbudgets. Alle 35 Datensätze wurden nach Schreiben ihrer `.vox`, Zell-JSON- und NumPy-Dateien wieder eingelesen. Materialzellen und Bauteilzuordnungen stimmen überein. Alle 14 Gebäude sind innen hohl, über echte Zellflächen verbunden und bestehen die definierte geometrische Standregel im unbeschädigten Zustand. Der präzise Unterschied zwischen dieser Aussage und statischer Tragfähigkeit wird in Abschnitt 8 behandelt.

**Geprüft:** diskrete Geometrie, Materialmengen, Wanddicke, Innenraum-/Treppenproben, Auflagerkontakte, Zusammenhang, Datenrücklesen, reale Fugen und Oberflächen in vier Feinheiten. **Annahmen:** Materialfestigkeiten, zulässige Kraglängen, starre Bauteile, feste Fugen sowie die Befestigung nichttragender Teile. **Nicht geprüft:** Import in den Hestia-Browserkern, GPU-Aufwand, reale Bausicherheit, dynamischer Fall und Aufprallfolge. Die Lieferung ist ein Engine-Testpaket, kein kalibrierter Bauphysik- oder Echtzeitnachweis.

## 2. Aufbau, Raster und wiederverwendbare Regeln

Eine Zelle misst exakt **0,125 m**, ihr Volumen ist 0,001953125 m³. Wände und rechtwinklige Schalen sind mindestens zwei Zellen beziehungsweise 0,25 m stark. Alle Schnitte, Anbauten und Platzierungen arbeiten mit ganzen Zellen. In Python sind die Arrays `materials[z,y,x]` und `groups[z,y,x]`, Geometriekoordinaten verwenden Z als Höhe. Der Transform nach Hestias bisherigem Y-up-Schema ist in den Asset-Metadaten angegeben: `(x,y,z)_engine=(x,z,y)_asset`.

`rules.py` stellt die öffentlichen Regeln `column`, `beam`, `slab`, `wall_panel`, `stair_flight`, `window` und `roof` bereit. Parameter sind Zellkoordinaten, Stoff-ID und gegebenenfalls Geschoss. Unzulässig dünne Wände, Trägerquerschnitte und Decken werden zurückgewiesen. Die neun R01–R09-Beispiele enthalten Stütze, Träger, Decke, Wandtafel, Treppenlauf, Fenster sowie Flach-, Sattel- und Sheddach. Die Dachneigungen werden als echte, flächenverbundene Rasterstufen erzeugt.

Gebäudegruppen sind konstruktive Einheiten: Fundament, einzelne Stützen, Unterzüge, Decken, Außen-/Innenwände, Treppenkern, einzelne Treppenläufe, Podeste, Glasfelder und Dachsubstrat. Geschosse tragen eigene Namen und Zellhöhenbereiche. Eine Gruppe ist nicht mit einem globalen Physikkörper gleichzusetzen. Nach einem Schnitt wird ihr sechsfacher Zusammenhang erneut geprüft; getrennte Reste werden in der Vergleichsrechnung getrennte Körper.

## 3. Stofftabelle

Die folgenden Werte sind bewusst einfache **Testannahmen**, keine Norm- oder Bemessungswerte. Druck, Zug und Schub werden getrennt geführt. Für die geometrische Prüfung gibt es außerdem eine maximale lokale horizontale Reichweite. Diese Grenze ist keine aus der Festigkeit berechnete reale Kragarmtragfähigkeit.

| ID | Stoff | Dichte kg/m³ | Druck MPa | Zug MPa | Schub MPa | Verhalten | Kraglänge m |
|---:|---|---:|---:|---:|---:|---|---:|

| 1 | Beton | 2.400 | 25,00 | 2,00 | 1,50 | spröde | 3,000 |

| 2 | Stahl | 7.850 | 235,00 | 235,00 | 135,00 | zäh | 6,000 |

| 3 | Glas | 2.500 | 50,00 | 5,00 | 3,00 | spröde | 0,250 |

| 4 | Ziegel | 1.800 | 12,00 | 0,25 | 0,40 | spröde | 1,000 |

| 5 | Holz | 550 | 20,00 | 12,00 | 3,00 | zäh | 3,000 |

| 6 | Asphalt | 2.300 | 3,00 | 0,30 | 0,20 | zäh | 0,250 |

| 7 | Erde | 1.600 | 0,15 | 0,00 | 0,04 | spröde | 0,125 |

Je belegter Zelle existiert genau eine dieser Stoff-IDs. Glas ersetzt Wandzellen und kommt nicht als überlagerte zweite Schicht vor. Beton enthält keine implizite Bewehrung, Holz ist isotrop, Knicken fehlt. Erde wird für diesen Test vereinfachend als sprödes, drucktragendes Material ohne Zugfestigkeit behandelt. Ihre grüne Vorschaufarbe kennzeichnet Dachsubstrat und begrünbare Flächen; ein weiteres Blatt- oder Grasmaterial wird nicht behauptet.

Die gekrümmten Tankschalen und der Schornstein verwenden drei Zellen, also 0,375 m, als Rasterreserve. Dadurch sind insbesondere Stahlbehälter wesentlich schwerer als dünne reale Blechbehälter gleicher Abmessungen. Die Massen sind vollständig aus diesen Testzellen gerechnet und werden nicht auf ein realistischeres Gewicht nachkorrigiert.

## 4. Die 14 ausgeführten Gebäude

Maße sind die Rasterhüllen einschließlich Dachaufbauten und eventuell leerem oberem Rand. Zellzahlen zählen ausschließlich belegte Zellen, nicht die Luft im Innenraum. Die Hallen besitzen tatsächliche Galeriedecken und große Luftvolumen; sie bleiben Rahmenbauten mit Unterzügen, keine frei von Tragwerk durchgehenden Hangars.

| ID | Modell | Geschosse | Hülle X × Y × Z in m | Belegte Zellen |
|---|---|---:|---|---:|

| B01_wohnhaus_a | Wohnhaus A · Gartenhof | 2 | 8,00 × 6,00 × 7,25 | 61.920 |

| B01_wohnhaus_b | Wohnhaus B · Terrassen auf Pilotis | 3 | 8,00 × 7,00 × 10,25 | 79.616 |

| B02_laden_a | Laden A · Nachbarschaftspavillon | 1 | 9,00 × 7,00 × 4,25 | 37.776 |

| B02_laden_b | Laden B · Laden und Atelier | 2 | 10,00 × 7,00 × 7,25 | 75.800 |

| B03_werkhalle_a | Werkhalle A · Stahlhalle mit Galerie | 2 | 10,50 × 7,00 × 7,25 | 77.984 |

| B03_werkhalle_b | Werkhalle B · Zwei Lichtbänder | 2 | 10,00 × 7,50 × 7,25 | 78.984 |

| B04_schuppen_a | Schuppen A · Holzwerkstatt | 1 | 8,00 × 6,00 × 4,25 | 30.768 |

| B04_schuppen_b | Schuppen B · Geräteschuppen mit Oberlicht | 1 | 9,00 × 6,00 × 4,25 | 34.512 |

| B05_wohnblock_a | Wohnblock A · Fünf Gartenterrassen | 5 | 14,00 × 10,00 × 16,25 | 274.992 |

| B05_wohnblock_b | Wohnblock B · Siebenstufiger Gartenblock | 7 | 16,00 × 11,00 × 22,25 | 428.712 |

| B06_buero_a | Bürohaus A · Glas und Beton | 4 | 13,00 × 10,00 × 13,25 | 214.576 |

| B06_buero_b | Bürohaus B · Gartenbüro auf Pilotis | 6 | 14,00 × 11,00 × 19,25 | 323.752 |

| B07_fertigung_a | Fertigung A · Viergeschossige Werkfabrik | 4 | 15,00 × 12,00 × 13,25 | 260.032 |

| B07_fertigung_b | Fertigung B · Gestapelte Hallen | 6 | 16,00 × 12,00 × 19,25 | 372.960 |

Alle acht kleinen Gebäude liegen zwischen 20.000 und 80.000 Zellen und besitzen höchstens drei Geschosse. Die sechs mittleren Gebäude besitzen vier bis sieben Geschosse und bleiben unter 500.000 Zellen. A und B unterscheiden sich in Geometrie, Geschosszahl, Grundriss, Terrassen, Galerien oder Dachformen. Es sind keine bloßen Farbvarianten.

Der Wohnblock besitzt begrünbare Dachflächen und zurückgesetzte obere Geschosse. Die Wohnhausvariante auf Pilotis bietet einen bewusst gut untersuchbaren Stützenverlustfall. Die Werkhalle kombiniert Stahlrahmen, Galerie, Treppenkern und Mauerwerk; nach Entfernen der Stützen bleiben daher echte zusätzliche Wandauflager vorhanden. Genau diese Redundanz wird in der Stand-Rechenprobe berücksichtigt.

### Gemessene innere Geometrie

Die zusätzliche lesende Wandprüfung untersucht **383 Wandregeln und 503.388 belegte Normalenstrahlen** an der endgültigen Materialmaske. Das Minimum beträgt überall zwei Zellen; es bleiben keine einzelligen Wandreste. **4.037 Raumluftproben und 768 Treppenluftproben** liegen in Luft und sind innerhalb der definierten Innenraumzonen eines Gebäudes miteinander verbunden. Ein Weg außen um das Haus herum reicht für diesen Test ausdrücklich nicht aus.

Es gibt **32 Geschossübergänge** mit realen Bodenanschlüssen. Die erste Stufe hat jeweils acht materielle Kontaktflächen zur Platte, die letzte 16 zu Platte beziehungsweise Randträger. **897 registrierte Körperfreiräume** sind leer und mindestens 1,875 m hoch. Die Treppenläufe sind 1 m breit; die Galerieprüfungen kontrollieren ebenfalls 1 m freie Breite und den tatsächlichen Boden darunter. Das sind Raster- und Körperfreiraumprüfungen, kein vollständiger Avatar- oder Navigationsmesh-Test.

### Zellzahl je Stoff

| ID | Beton | Stahl | Glas | Ziegel | Holz | Asphalt | Erde |
|---|---:|---:|---:|---:|---:|---:|---:|

| B01_wohnhaus_a | 52.632 | 0 | 4.808 | 0 | 0 | 0 | 4.480 |

| B01_wohnhaus_b | 69.880 | 0 | 4.576 | 0 | 0 | 0 | 5.160 |

| B02_laden_a | 22.592 | 0 | 2.552 | 12.632 | 0 | 0 | 0 |

| B02_laden_b | 63.480 | 0 | 5.688 | 0 | 0 | 0 | 6.632 |

| B03_werkhalle_a | 30.192 | 17.776 | 5.780 | 24.236 | 0 | 0 | 0 |

| B03_werkhalle_b | 53.604 | 18.320 | 7.060 | 0 | 0 | 0 | 0 |

| B04_schuppen_a | 6.144 | 0 | 2.168 | 0 | 22.456 | 0 | 0 |

| B04_schuppen_b | 6.912 | 0 | 2.744 | 11.640 | 13.216 | 0 | 0 |

| B05_wohnblock_a | 241.112 | 0 | 19.944 | 0 | 0 | 0 | 13.936 |

| B05_wohnblock_b | 379.352 | 0 | 31.912 | 0 | 0 | 0 | 17.448 |

| B06_buero_a | 196.056 | 0 | 18.520 | 0 | 0 | 0 | 0 |

| B06_buero_b | 284.872 | 0 | 23.232 | 0 | 0 | 0 | 15.648 |

| B07_fertigung_a | 114.128 | 48.848 | 20.436 | 76.620 | 0 | 0 | 0 |

| B07_fertigung_b | 264.972 | 77.824 | 30.164 | 0 | 0 | 0 | 0 |

Alle Modelle einschließlich Spezialobjekten und Testblock stehen zusätzlich mit Masse und Stoffzahlen in `evidence/material_counts.csv`. Die Masse lautet exakt `Summe(Zellzahl_Stoff × Dichte_Stoff × 0,125³)` für das festgelegte Testmodell.

## 5. Spezialbauwerke und vorgesehene Bruchbilder

| Modell | Belegte Zellen | Testschwerpunkt |
|---|---:|---|

| Kugeltank mit vier Stützen | 31.650 | Dünne geschlossene Kugelschale, vier Füße, Öffnung und Schalenriss |

| Stehtank mit dünner Zylinderschale | 44.814 | Zylinderschale, Deckel und Fußring, seitliches Aufschlitzen |

| Fünf hohle Container, zwei bis drei Lagen | 74.240 | Fünf hohle Container in zwei bis drei Lagen, Kontaktverlust und Stapelbewegung |

| Portalkran mit Achsenfachwerk | 55.496 | Portalstützen, Querträger und Anschlussverlust |

| Hochbahnviadukt mit freiem Mittelfeld | 87.936 | Deck, Pfeiler, Geländer und Gleiskörper, lokaler Pfeilerverlust |

| Fußgängerbrücke mit Holzbelag | 28.032 | Schmaler Überbau und Geländer, asymmetrisches Auflager |

| Hohler Ziegelschornstein | 36.224 | Hohe hohle Ziegelschale, Fußschnitt und Schalenrest |

| Startturm mit verbundenem Rasterfachwerk | 65.072 | Fachwerk mit echt flächenverbundenen gerasterten Diagonalen |

| Straßenlaterne | 987 | Schlanker Mast und exzentrischer Kopf |

| Einfacher Stadtwagen | 8.576 | Einfacher Fahrzeugkörper mit Hohlraum, unterschiedliche Stoffe |

| Einfacher Werkstatttransporter | 16.040 | Zweiter, geometrisch veränderter Fahrzeugkörper |

Alle elf Spezialobjekte bilden im gelieferten Ausgangszustand jeweils eine flächenverbundene Komponente. Die Container bleiben getrennte benannte Bauteile; ihr Stapel berührt sich tatsächlich. Die fünf protokollierten Containerkontakte besitzen jeweils 1.920 Zellflächen. Ein sichtbarer Kontakt wird nicht nur aus sich schneidenden Begrenzungsboxen abgeleitet. Tanks und Schornstein werden zusätzlich als Schnittbilder gezeigt, damit die hohle Schale sichtbar überprüfbar ist.

## 6. Testblock und späterer Bezirk

Der Testblock besitzt eine Hülle von **64 × 64 × 16 m**, entsprechend **512 × 512 × 128 Zellen**. Davon sind **2.946.022 Zellen belegt**. Es sind nicht 33.554.432 massive Zellen. Die gespeicherten Vollarrays besitzen auch Luftzellen; JSON, NPZ und ZIP komprimieren diese Leerräume.

Er enthält Wohnhaus A, Wohnhaus B, Laden A, Werkhalle A und Schuppen A, dazu ein Hochbahn-Viaduktstück, einen Kugeltank und einen Containerstapel. Straße und Gehwege liegen auf einer Erdschicht. Der Kanal ist acht Meter breit, hat eine Sohle und Ufermauern. Seine Wasserregion ist Metadatum und bleibt im Materialarray leer. Die Viaduktfundamente liegen auf beiden Ufern und erhalten keine versteckte durchgehende Platte über den Kanal.

Die acht Instanzen werden ausschließlich mit ganzzahligen Verschiebungen eingesetzt. Jeder Gruppenindex wird eindeutig neu zugeordnet. Die Auslieferungsprüfung vergleicht jeden gesetzten Material- und Gruppenwert erneut mit dem jeweiligen Einzelmodell. Zusätzlich sind belegte Zellen, AABBs und Höhen kontrolliert. Der vollständige Testblock bildet zusammen mit dem Boden einen Zusammenhang; daraus wird keine statische Tragfähigkeit seines Bodens oder seiner Bauwerke abgeleitet.

Der Lageplan deckt 256 × 256 m ab und weist drei Bereiche aus: Gartenstadt mit Kanälen, Industrie/Raumhafen und Hochhausbereich. Der dichte Testblock liegt exakt im Feld von 32 bis 96 m in beiden horizontalen Achsen. Der übrige Bezirk enthält nur Plantrassen und Bauflächen. Der SVG-/PNG-Plan ist für A3 im Maßstab 1:1000 eingerichtet. Hochhaus-Aliasse L01/L02 verweisen auf die folgenden kanonischen B08-Entwürfe.

### Große Gebäude ausschließlich als Entwurf

| Entwurf | Geschosse | Hülle in m | Zellansatz |
|---|---:|---|---:|

| Hochhaus A · 24-geschossiger Gartenturm | 24 | 20,00 × 16,00 × 73,25 | 2.578.752 |

| Hochhaus B · 32-geschossiger Terrassenturm | 32 | 24,00 × 18,00 × 97,25 | 3.931.584 |

| Montagehalle A · 40-m-Halle mit Galerie | 2 | 40,00 × 24,00 × 17,50 | 1.163.860 |

| Montagehalle B · 48-m-Doppelhalle | 3 | 48,00 × 32,00 × 21,50 | 1.857.088 |

Diese Zellzahlen sind nachvollziehbare Bruttoansätze aus Decken, Schalen, Stützen, Trägern, Kernen, Treppen und Öffnungsabzügen. Sie sind keine gemessenen Voxelunionen. Bauteilüberschneidungen sind noch nicht vollständig bereinigt, erforderliche Aussteifung und Detailplanung können den Bedarf erhöhen. Für diese vier Bauten existiert absichtlich weder ein behaupteter VOX-Export noch ein bestandener Statiktest.

## 7. Geometrische Standregel und Oberflächen

Die Ausgangsprüfung berechnet die stoffgewichtete Gesamtmasse und ihren Schwerpunkt. Die horizontale Projektion muss in der konvexen Hülle der wirklichen untersten Zellflächen liegen. Hinzu kommt eine lokale Auflagerprüfung pro tragendem Bauteil: Bodengruppen sind Wurzeln; ein neues Teil darf nur über tatsächliche Unterseiten- oder fest verbundene Seitenkontakte an bereits akzeptierte Teile angeschlossen werden. Seine horizontale Reichweite zu diesen Kontakten muss innerhalb des Materiallimits bleiben. Ein geschlossener, aber frei schwebender Kreis von Teilen kann sich dadurch nicht selbst als gestützt erklären.

Die Regel ist bewusst geometrisch. Sie summiert keine aufgestapelten Geschosslasten, löst keine Biegung und setzt die lokale Reichweite an Bauteilgrenzen zurück. Eine Kette aus vielen kurzen Teilen kann deshalb zu günstig beurteilt werden. Ein nur von oben hängender Stützenrest wird umgekehrt als ungestützt eingestuft, obwohl feste Anschlussmomente ihn halten könnten. Diese Grenzen sind Teil der Testaussage.

### Vier Feinheiten

Für jedes Modell sind 0,125 / 0,25 / 0,5 / 1 m ausgewertet. Gezählt werden erstens alle Material-Luft-Zellflächen und zweitens die von außen über Luft erreichbaren Flächen. Der Unterschied sind geschlossene innere Hohlräume. Die zusammengefassten Rechtecke bilden sämtliche Material-Luft-Flächen zellgenau ab. Ihre Flächensumme wird gegen eine unabhängige Zählung geprüft; ein zusätzlicher Test expandiert die Rechtecke wieder in orientierte Einzelzellflächen.

| Modell | Feinheit m | Material-Luft-Flächen | Außen erreichbar | Zusammengefasste Rechtecke | Ersatzvolumen/Fine |
|---|---:|---:|---:|---:|---:|

| B05_wohnblock_a | 0,125 | 207.000 | 207.000 | 1.846 | 1,000 |

| B05_wohnblock_a | 0,250 | 51.742 | 51.742 | 1.597 | 1,006 |

| B05_wohnblock_a | 0,500 | 11.746 | 11.746 | 1.163 | 1,618 |

| B05_wohnblock_a | 1,000 | 2.324 | 1.234 | 538 | 2,724 |

| S01_testblock | 0,125 | 856.490 | 814.234 | 12.206 | 1,000 |

| S01_testblock | 0,250 | 214.340 | 203.900 | 5.033 | 1,005 |

| S01_testblock | 0,500 | 51.214 | 49.228 | 2.618 | 1,251 |

| S01_testblock | 1,000 | 12.234 | 11.540 | 1.048 | 1,721 |

Die Grobstufen verwenden ANY-Belegung und den häufigsten nichtleeren Stoff. Dadurch bleiben dünne Teile sichtbar, Öffnungen können aber zufallen. Beim Wohnblock entspricht die 1-m-Stufe etwa dem 2,72-fachen belegten Volumen. Solche Daten sind für Sicht- und Flächenlasttests geeignet; sie dürfen nicht die feine Masse oder Standgeometrie ersetzen. Vollständige Tabellen stehen in `evidence/surface_counts.csv`, tatsächliche Rechtecke in den vier `.surfaces.npz` je Modell.

## 8. Drei Rechenproben mit dem Originalvergleich

Verwendet wird bytegleich die Datei `reference.py` aus der Regel-A-Probe vom 30. November 2026, hier `vendored_reference.py`. Ihr SHA-256 lautet `606bab3f42be64f0793668554bb4d9d0a1de123d50e626951bfd6528db6e537e`. Die Adaption baut aus den tatsächlichen Voxeln starre, flächenzusammenhängende Bauteilreste. Jede freie Gruppe erhält drei Kräfte- und drei Momentengleichungen. Massen, Schwerpunkte, Fugenflächen und Fugenlagen stammen aus den finalen exportierten Arrays.

Die Fugen besitzen begrenzte Druck-, Zug-, Schub- und Momentenkapazitäten. Für die Momentengrenze wird die kleinere Druck-/Zugfestigkeit mit dem kleineren Flächenwiderstandsmoment der wirklichen Fuge multipliziert; dieselbe skalare Grenze wird vereinfachend auch für Torsion verwendet. Nichttragende Teile behalten ihre volle Masse und werden über eine echte Kontaktfläche an genau einen Elternteil gekoppelt, damit beispielsweise Glas nicht versehentlich als zusätzlicher steifer Rahmen wirkt. Diese Starrkörper- und Fugenabbildung ist eine neue, ausdrücklich deklarierte Annahme.

Der Originalsolver schließt den euklidischen Kapazitätsbereich durch innere L1- und äußere L∞-Programme ein: `λ_unten ≤ λ_euklidisch ≤ λ_oben`. Ein gültiger unterer Zeuge ab 1 belegt Gleichgewicht bei Eigengewicht. Eine geprüfte obere Grenze unter 1 schließt es aus. Eine Schrankenlücke mit λ_unten < 1 ≤ λ_oben bleibt offen, sofern kein zusätzlicher zulässiger Zeuge bei λ=1 vorliegt. Ein ungeklärter numerischer Lauf bleibt ebenfalls offen. „Exakt“ bedeutet hier dieselben Gleichgewichtsbedingungen und geprüfte numerische Zertifikate wie in der früheren Probe, nicht exakt berechnete reale Gebäudestatik.

Die Vergleichsankerpunkte sind fest eingespannt und dürfen Kräfte sowie Momente aufnehmen. Die reine Schwerpunktregel benutzt dagegen echte nach oben gerichtete Aufstandsflächen; seitliche Fundamentfugen vergrößern ihre Aufstandshülle nicht. Daher sind manche Unterschiede bereits Folgen verschiedener erlaubter Randbedingungen. Der Bericht benennt sie ausdrücklich, statt jede Abweichung als Fehler eines der beiden Rechenverfahren auszugeben.

### Eingriffsfolge und Ergebnisübersicht

Die Folge ist vorab geometrisch festgelegt: zuerst die Stützenfüße, sortiert nach Y und dann X, danach die weiteren realen tragenden Fundamentkontakte. Pro Eingriff verschwinden die unteren zwei Zellschichten des benannten Teils. Der verbleibende Schaft bleibt als Last vorhanden. Jeder Zustand wird aus der ursprünglichen Geometrie und der kumulierten Schnittliste neu aufgebaut. Zwischen den Zeilen findet keine erfundene Fallbewegung statt. „Kein Gleichgewicht“ ist ein statischer Befund; die tatsächliche Einsturzbahn ist nicht simuliert.

| Gebäude | Stützenfüße zuerst | Erster COM-Ausschlag | Erster COM+Kraglänge-Ausschlag | Erstes zertifiziert fehlendes Gleichgewicht | Offene Schritte |
|---|---:|---:|---:|---:|---|

| Wohnhaus B · Terrassen auf Pilotis | 7 | 6 | 1 | 9 | keine |

| Werkhalle A · Stahlhalle mit Galerie | 7 | 14 | 14 | 11 | keine |

| Wohnblock A · Fünf Gartenterrassen | 8 | 15 | 9 | 12 | keine |

### Wohnhaus B · Terrassen auf Pilotis

Die benannten Schnitte und beide Regeln im direkten Vergleich:

| Schritt | Neu entfernter Fuß/Auflagerbereich | COM steht | COM+Krag steht | Referenz | λ unten | λ oben |
|---:|---|---|---|---|---:|---:|

| 0 | Unbeschädigt | ja | ja | feasible | 21,947070 | 22,507427 |

| 1 | F00 · Stütze 01 (Gruppe 5) | ja | nein | feasible | 15,810489 | 16,035654 |

| 2 | F00 · Stütze 04 (Gruppe 8) | ja | nein | feasible | 9,629699 | 10,080860 |

| 3 | F00 · Stütze 07 (Gruppe 11) | ja | nein | feasible | 8,171432 | 8,301951 |

| 4 | F00 · Stütze 02 (Gruppe 6) | ja | nein | feasible | 4,896057 | 4,932072 |

| 5 | F00 · Stütze 05 (Gruppe 9) | ja | nein | feasible | 2,255603 | 2,295259 |

| 6 | F00 · Stütze 03 (Gruppe 7) | nein | nein | feasible | 2,228887 | 2,263233 |

| 7 | F00 · Stütze 06 (Gruppe 10) | nein | nein | feasible | 1,953754 | 2,049140 |

| 8 | F00 · Treppenlauf A (Gruppe 69) | nein | nein | feasible | 1,364589 | 1,365529 |

| 9 | F00 · Treppenkern West (Gruppe 60) | nein | nein | infeasible | 0,011753 | 0,018730 |

| 10 | F00 · Treppenkern Ost (Gruppe 61) | nein | nein | infeasible | 0,003657 | 0,006284 |

| 11 | F00 · Treppenkern Nord (Gruppe 62) | nein | nein | infeasible | 0,000000 | 0,000000 |

Gesicherte Unterschiede der reinen Schwerpunktregel: fälschlich stehen im Kapazitätsmodell bei Schritten **keinen**; fälschlich fallen gegenüber dem Modell fester Fugen bei **6, 7, 8**. Für COM plus lokale Kraglänge lauten die entsprechenden Listen **keine** und **1, 2, 3, 4, 5, 6, 7, 8**.

Nach Entfernen aller 7 Stützenfüße lautet die Vergleichsaussage **feasible**. Spätere Zeilen schneiden ausdrücklich Wände, Treppenteile oder Kernanschlüsse. Sie dürfen nicht als zusätzliche Stützenentnahme beschrieben werden.

### Werkhalle A · Stahlhalle mit Galerie

Die benannten Schnitte und beide Regeln im direkten Vergleich:

| Schritt | Neu entfernter Fuß/Auflagerbereich | COM steht | COM+Krag steht | Referenz | λ unten | λ oben |
|---:|---|---|---|---|---:|---:|

| 0 | Unbeschädigt | ja | ja | feasible | 3,702029 | 3,702029 |

| 1 | F00 · Stütze 01 (Gruppe 13) | ja | ja | feasible | 3,702029 | 3,702029 |

| 2 | F00 · Stütze 04 (Gruppe 16) | ja | ja | feasible | 3,702029 | 3,702029 |

| 3 | F00 · Stütze 07 (Gruppe 19) | ja | ja | feasible | 3,702029 | 3,702029 |

| 4 | F00 · Stütze 02 (Gruppe 14) | ja | ja | feasible | 3,702029 | 3,702029 |

| 5 | F00 · Stütze 05 (Gruppe 17) | ja | ja | feasible | 3,702029 | 3,702029 |

| 6 | F00 · Stütze 03 (Gruppe 15) | ja | ja | feasible | 1,000000 | 3,702029 |

| 7 | F00 · Stütze 06 (Gruppe 18) | ja | ja | feasible | 3,702029 | 3,702029 |

| 8 | F00 · Außenwand Süd (Gruppe 5) | ja | ja | feasible | 3,702029 | 3,702029 |

| 9 | F00 · Innenwand Arbeits-/Wohnraum (Gruppe 26) | ja | ja | feasible | 3,702029 | 3,702029 |

| 10 | F00 · Außenwand West (Gruppe 9) | ja | ja | feasible | 1,109300 | 1,168450 |

| 11 | F00 · Außenwand Ost (Gruppe 11) | ja | ja | infeasible | 0,950201 | 0,996944 |

| 12 | F00 · Treppenlauf A (Gruppe 57) | ja | ja | infeasible | 0,781173 | 0,783472 |

| 13 | F00 · Treppenkern West (Gruppe 51) | ja | ja | infeasible | 0,000000 | 0,462994 |

| 14 | F00 · Treppenkern Ost (Gruppe 52) | nein | nein | infeasible | 0,073619 | 0,074951 |

| 15 | F00 · Innenwand Nebenraum (Gruppe 27) | nein | nein | infeasible | 0,000000 | 0,005813 |

| 16 | F00 · Treppenkern Nord (Gruppe 53) | nein | nein | infeasible | 0,000000 | 0,001765 |

| 17 | F00 · Außenwand Nord (Gruppe 7) | nein | nein | infeasible | 0,000000 | 0,000000 |

Gesicherte Unterschiede der reinen Schwerpunktregel: fälschlich stehen im Kapazitätsmodell bei Schritten **11, 12, 13**; fälschlich fallen gegenüber dem Modell fester Fugen bei **keinen**. Für COM plus lokale Kraglänge lauten die entsprechenden Listen **11, 12, 13** und **keine**.

Nach Entfernen aller 7 Stützenfüße lautet die Vergleichsaussage **feasible**. Spätere Zeilen schneiden ausdrücklich Wände, Treppenteile oder Kernanschlüsse. Sie dürfen nicht als zusätzliche Stützenentnahme beschrieben werden.

### Wohnblock A · Fünf Gartenterrassen

Die benannten Schnitte und beide Regeln im direkten Vergleich:

| Schritt | Neu entfernter Fuß/Auflagerbereich | COM steht | COM+Krag steht | Referenz | λ unten | λ oben |
|---:|---|---|---|---|---:|---:|

| 0 | Unbeschädigt | ja | ja | feasible | 27,959808 | 37,638203 |

| 1 | F00 · Stütze 01 (Gruppe 15) | ja | ja | feasible | 27,959808 | 37,638203 |

| 2 | F00 · Stütze 04 (Gruppe 18) | ja | ja | feasible | 27,959808 | 37,638203 |

| 3 | F00 · Stütze 07 (Gruppe 21) | ja | ja | feasible | 27,959808 | 36,832246 |

| 4 | F00 · Stütze 08 (Gruppe 22) | ja | ja | feasible | 27,959808 | 36,297130 |

| 5 | F00 · Stütze 02 (Gruppe 16) | ja | ja | feasible | 27,959808 | 35,405547 |

| 6 | F00 · Stütze 05 (Gruppe 19) | ja | ja | feasible | 27,959808 | 35,278161 |

| 7 | F00 · Stütze 03 (Gruppe 17) | ja | ja | feasible | 27,959808 | 35,037552 |

| 8 | F00 · Stütze 06 (Gruppe 20) | ja | ja | feasible | 27,959808 | 38,226300 |

| 9 | F00 · Außenwand Süd (Gruppe 7) | ja | nein | feasible | 1,000000 | 38,226300 |

| 10 | F00 · Außenwand West (Gruppe 11) | ja | nein | feasible | 1,000000 | 38,226300 |

| 11 | F00 · Außenwand Ost (Gruppe 13) | ja | nein | feasible | 1,000000 | 38,226300 |

| 12 | F00 · Innenwand Arbeits-/Wohnraum (Gruppe 29) | ja | nein | infeasible | 0,748981 | 0,771949 |

| 13 | F00 · Treppenlauf A (Gruppe 141) | ja | nein | infeasible | 0,693764 | 0,693999 |

| 14 | F00 · Treppenkern West (Gruppe 126) | ja | nein | infeasible | 0,656422 | 0,656594 |

| 15 | F00 · Treppenkern Ost (Gruppe 127) | nein | nein | infeasible | 0,353570 | 0,354307 |

| 16 | F00 · Innenwand Nebenraum (Gruppe 30) | nein | nein | infeasible | 0,006880 | 0,007200 |

| 17 | F00 · Treppenkern Nord (Gruppe 128) | nein | nein | infeasible | 0,005210 | 0,005724 |

| 18 | F00 · Außenwand Nord (Gruppe 9) | nein | nein | infeasible | 0,000000 | 0,000000 |

Gesicherte Unterschiede der reinen Schwerpunktregel: fälschlich stehen im Kapazitätsmodell bei Schritten **12, 13, 14**; fälschlich fallen gegenüber dem Modell fester Fugen bei **keinen**. Für COM plus lokale Kraglänge lauten die entsprechenden Listen **keine** und **9, 10, 11**.

Nach Entfernen aller 8 Stützenfüße lautet die Vergleichsaussage **feasible**. Spätere Zeilen schneiden ausdrücklich Wände, Treppenteile oder Kernanschlüsse. Sie dürfen nicht als zusätzliche Stützenentnahme beschrieben werden.

### Was die Schwerpunktregel konkret übersieht

Eine günstige Lage der Gesamtmasse verteilt die Last nicht automatisch innerhalb der zulässigen Kräfte und Momente auf die verbleibenden Auflager. Die Werkhalle liefert dafür ein konkretes Gegenbeispiel. Umgekehrt darf eine starre, fest verankerte Kernverbindung auch ein Moment aufnehmen; ein reiner Schwerpunktvergleich mit drucktragender Aufstandsfläche lässt diese Möglichkeit weg und kann das Pilotishaus zu früh zum Fallen freigeben. Die zusätzliche lokale Kraglängenprüfung behebt das nicht vollständig: Sie kann einen aufgehängten Stützenrest schon beim ersten Fußschnitt als ungestützt markieren, obwohl der Rest des Hauses noch trägt.

Auch ein Ergebnis `unknown` ist relevant. Es wird nicht durch einen Optimiererstatus ersetzt. Gespeicherte innere Kräfte und Momente werden gegen Gleichgewicht und Kapazitäten zurückgerechnet; obere Schranken werden aus ihren Zertifikaten rekonstruiert. Gezielte Nachläufe mit festem λ=1 oder einem anderen dokumentierten HiGHS-Verfahren ändern weder Materialparameter noch Toleranzen. Die unveränderten ersten Versuche bleiben als Diagnose dokumentiert.

## 9. Kleinste Erweiterung für geschossweises Versagen

Die kleinste sinnvolle Ergänzung ist ein Lastkonto pro Deckenabschnitt plus begrenzte Auflagerreaktionen. Ein Gebäude besitzt bereits die dafür nötigen Geschoss-, Decken- und Stützgruppen. Nach einem Schnitt wird nicht sofort der ganze zusammenhängende Bau als ein Objekt freigegeben. Zuerst werden die betroffenen Deckenabschnitte geprüft, danach ihre Nachbarn und darüberliegenden Lasten.

Für einen starren Deckenabschnitt mit Gewicht W, Schwerpunkt `(xc,yc)` und Auflagern `(xi,yi)` genügt als erste Ergänzung ein kleines lineares Zulässigkeitsproblem:

```text
Summe(Ri)      = W
Summe(xi·Ri)   = xc·W
Summe(yi·Ri)   = yc·W
0 <= Ri <= Ci
```

`Ci` ist die deklarierte Druck- beziehungsweise Anschlusskapazität des Auflagers. Obergeschosslasten werden zusätzlich zum Eigengewicht angesetzt und auf die tragenden Teile darunter weitergegeben. Zuganker und Kernmomente dürfen nur bei ausdrücklich entsprechenden Anschlüssen mit eigenen Grenzen hinzukommen. Diese drei Gleichungen pro Deckenabschnitt sind wesentlich kleiner als der vollständige Sechs-Gleichungen-Vergleich für jedes Bauteil, berücksichtigen aber bereits Lastkonzentrationen und den Verlust einer inneren Stütze.

```text
nach_geometrie_commit(revision, geaenderte_gruppen):
    queue.fuege_eindeutig_hinzu(betroffene_decken, revision)

pro_schritt(arbeitsbudget):
    solange budget_verbleibt und queue_nicht_leer:
        decke = queue.entnehme()
        wenn revision_veraltet: neu_einplanen; weiter
        last = eigengewicht(decke) + aktuelle_lasten_von_oben(decke)
        kontakte = echte_verbleibende_auflager(decke)
        ergebnis = begrenzte_reaktionen(last, kontakte)
        wenn ergebnis_ungeklaert: spaeter_wiederholen; weiter
        wenn ergebnis_unzulaessig:
            bruch_der_betroffenen_fugen_vorbereiten(decke)
            nach_erfolgreichem_commit:
                angrenzende_und_obere_abschnitte_eindeutig_einplanen()
```

So kann zunächst ein einzelnes Geschoss oder Deckenfeld versagen. Ein späterer Aufprall ist ein neuer, energieabhängiger Eingriff. Er darf nicht vorab als statische Kaskade ausgegeben werden. Für seitliche Wände, Biegung innerhalb einer Platte, Knicken und realistische Lastverteilung bleibt diese Erweiterung eine Näherung. Der Vorschlag ist hier fachlich hergeleitet, noch kein gemessener Rapier-Einsturzlauf.

## 10. Prüfbelege, Reproduktion und bewusste Grenzen

`evidence/catalog.json`, `material_counts.csv` und `surface_counts.csv` enthalten alle Messwerte. `delivery_verification.json` belegt Transportgleichheit, reale Fugenquadrate und den exakten Szenenzusammenbau. `unittest.log` enthält die vollständige zuletzt ausgeführte Testsuite mit 52 bestandenen Tests. Zusätzlich sind 13 ursprüngliche Referenztests und alle 49 gespeicherten Schnittzustände im unabhängigen Replay bestanden. Der Originalreferenzlauf besitzt einen eigenen Beleg. Die statischen Graphen, Schritte und Zeugen liegen unter `evidence/stability/`; Ausgangshashes binden sie an die gelieferten Geometriedateien.

Die Tests sind nicht nur Aufrufe des Generators: Ein zweiter Decoder liest den VOX-Szenengraph unabhängig, ein eigener RLE-Decoder prüft Gruppen-IDs über 255, und ein Brute-Force-Abgleich rekonstruiert orientierte Zellflächen aller vier Feinheiten. Gezielt geprüft sind außerdem ein frei schwebender Stützzyklus, seitlich angebundene Träger, eingeschlossene Hohlräume, ungültige Gruppen-IDs und zu große VOX-Kacheln. Bei der unabhängigen Prüfung gefundene Grenzfehler wurden vor Auslieferung korrigiert.

Die Vorschauen sind CPU-Rasterungen der tatsächlichen Materialzellen mit Tiefenpuffer, keine KI-generierten Nachbilder. Schnitte blenden nur für die Vorschau einen genau bezeichneten Bereich aus; die Exportdaten bleiben vollständig. Für Glas wird eine Stofffarbe verwendet, keine physikalisch berechnete Transmission. Pflanzenbewegung, Brandschutzdetails, Rohrleitungen, befahrbare Fahrzeugmechanik und sonstiger Spielinhalt werden nicht behauptet.

Quellen und Vertrag: `docs/reference_method.md` dokumentiert Originalsolver, Fugenmodell und numerische Nachprüfung. `docs/formats.md` beschreibt VOX, Achsen, RLE und Flächenrechtecke. Die veröffentlichten MagicaVoxel-Spezifikationen und die SciPy-Dokumentation sind dort verlinkt; Context7 wurde zur Schnittstellenprüfung verwendet. `docs/final_requirements_review.md` hält die unabhängige Anforderungsprüfung fest.

### Reproduktionsbefehle

```bash
python -m pip install -r requirements.txt
PYTHONPATH=src python -m hestia_city.build --out .
PYTHONPATH=src python -m unittest discover -s tests -v
PYTHONPATH=src python -m hestia_city.verify --root .
PYTHONPATH=src python -m hestia_city.stability_probe --output evidence/stability
PYTHONPATH=src python -m hestia_city.stability_recheck evidence/stability --time-limit 40
PYTHONPATH=src python -m hestia_city.stability_verify evidence/stability
PYTHONPATH=src python -m hestia_city.stability_report evidence/stability/stability_results.json
PYTHONPATH=src python -m hestia_city.report --root .
```

Die exakt verwendeten Python-Bibliotheksversionen stehen zusätzlich in `requirements-tested.txt` und `evidence/run_environment.json`. Die Geometrie ist deterministisch. Laufzeiten hängen von Rechner und Bibliotheksversion ab; numerische Schranken können sich im letzten Dezimalbereich verändern. Ein Zeitlimit ist keine Aussage, dass das Modell steht oder fällt.
