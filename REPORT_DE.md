# Hestia: Feuer, Rauch und verkohlter Schutt

**Entwurf und ausführbare Rechenreferenz, 1. Dezember 2026**

## Ergebnis und Geltungsbereich

Empfohlen wird ein gekoppeltes Modell: feine Feststoffzellen von 0,125 m, thermische Unterstruktur innerhalb dieser Zellen, gröbere Luftvolumina von zunächst 0,5 m und explizite Stoffmengen für sämtliche Reaktionsprodukte. Ein Brand entsteht aus Wärme, Brennstoff und Sauerstoff; Wind transportiert die gesamte Gasmischung samt Wärme.

Dieses Paket enthält eine ausgeführte Python-Rechenprobe, eigene Tests, Rohdaten und aus diesen Daten gerenderte Bilder. Es ist keine Änderung des Spiels und keine experimentell validierte Raumbrandprognose. Besonders Strömung, Reaktionskinetik, Strahlungsquadratur und Feststoff-Unterstruktur sind absichtlich reduziert. Die Zahlen unten beschreiben genau dieses Modell.

## Gemessene Rechenprobe

### Haus, Material und Anregung

Das Haus wurde eigens als Rechengeometrie erzeugt. Es ist kein vorhandenes Gebäude aus dem GitHub-Repository. Alle Zahlen sind aus den mitgelieferten `summary.json`, `steps.csv` und Feldzuständen berechnet.

| Größe | Wert |
|---|---:|
| Rechengebiet | 10 × 8 × 6 m |
| Feines Raster | 80 × 64 × 48 = 245.760 mögliche Zellen |
| Gasraster | 20 × 16 × 12 = 3.840 grobe Zellen |
| Haus außen, ohne zusätzliche Dachplattendicke | 6 × 4 × 3 m |
| Wand / Boden / Dach | 0,25 / 0,125 / 0,125 m |
| Öffnungen | eine Tür 1 × 2 m, zwei Fenster je 1 × 1 m |
| Holzvolumen einschließlich Balken und Holzstapel | 20,09375 m³ |
| Belegte Feststoffzellen | 10.288 |
| Trockenholz, bei gewählten 450 kg/m³ | 9.042,1875 kg |
| Wasser, 12 % auf Trockenbasis | 1.085,0625 kg |
| Feststoffmasse zu Beginn | 10.127,25 kg |
| Freies Gasvolumen / anfängliche Gasmasse | 459,90625 m³ / 551,8875 kg |
| Gekoppelte Feststoff-Luft-Flächen | 12.124 feine Flächen, zusammen 189,4375 m² |
| Windvorgabe | 0,6 m/s in +x |
| Hauptzeitschritt | 0,5 s, Transport zusätzlich adaptiv unterteilt |

Ein offener Stapel aus 48 Holzvoxeln erhält die Anregung. Im Hauptversuch liefert eine idealisierte externe Wärmequelle 80 kW für 120 s, also insgesamt 9,6 MJ. Davon gehen 75 % direkt auf den Stapel und 25 % ins angrenzende Gas. Diese idealisierte Quelle ist eine definierte Versuchsanregung und keine simulierte Streichholzflamme. Die Modellrechnung läuft anschließend bis 3.600 s weiter.

### Hauptlauf und Gegenproben

| Messgröße | Schwache Anregung | Hauptlauf | Längere, stärkere Anregung |
|---|---:|---:|---:|
| Externe Quelle | 20 kW für 120 s | 80 kW für 120 s | 240 kW für 600 s |
| Gesamte Rechenzeit | 180 s | 3.600 s | 1.800 s |
| Erste Pyrolyse / erste Gasflamme | keine | 27,0 s | 9,0 s |
| Maximale chemische Gasleistung, ohne externe Quelle | 0 kW | 138,995 kW | 138,416 kW |
| Thermisch zersetztes Trockenholz am Ende | 0 kg | 4,031124 kg | 10,529944 kg |
| Voxel mit irgendeiner Pyrolyse | 0 | 68 | 83 |
| Davon außerhalb des direkt beheizten Stapels | 0 | 20 | 35 |
| Noch anhaftende Kohle | 0 kg | 0,784211 kg | 1,888822 kg |
| Erzeugter Ruß | 0 g | 9,0064 g | 21,8789 g |
| Unverbrannt aus dem Gebiet ausgetragenes Brenngas | 0 kg | 0,206634 kg | 1,088202 kg |
| Vollständig freigegebene Feststoffzellen | 0 | 0 | 0 |
| Chemische Gasleistung am Ende | 0 kW | 0 kW | 14,520 kW |

Im Hauptlauf liegt die letzte Gasreaktion oberhalb von 1 W bei **1.804,5 s**, also etwa 30 Minuten. Nach einer Stunde liegen das heißeste Oberflächenreservoir bei 29,43 °C und das heißeste Gas-Zellmittel bei 21,56 °C. 99,955 % des trockenen Haus-Holzbestands sind noch vorhanden. Das Ergebnis ist ein örtlich begrenzter Brand mit Ausbreitung über den Zündbereich hinaus, kein Vollbrand und kein Gebäudeeinsturz.

Die stärkere Anregung pyrolysiert mehr Holz, brennt am Ende des kürzeren 30-Minuten-Laufs aber noch. Ihre geringfügig kleinere Spitzenleistung zeigt, dass diese reduzierte Kopplung keine monotone, kalibrierte Brandkurve liefert. Daraus wird keine allgemeine Aussage über die reale Wirkung einer stärkeren Zündquelle abgeleitet.

Die maximalen Oberflächenreservoir-Temperaturen betragen 1.353,7 °C im Hauptlauf und 1.565,9 °C im stärkeren Lauf. Solche lokalen Modellspitzen, die grobe Richtungsstrahlung und die unten erkennbare Schrittweitenabhängigkeit müssen vor einer quantitativen Anwendung weiter untersucht werden. Die Gas-Zellmittel erreichen im Hauptlauf höchstens 175,7 °C; sie sind räumliche Mittelwerte und keine berechneten Flammenkerntemperaturen.

![Gespeicherte Hauszustände](figures/house_sequence.png)

Die Schnittdarstellung blendet Teile der Vorderwand, rechten Wand und des Daches nur für das Bild aus. Die Simulation behält diese Bauteile. Orange Marker zeigen gespeicherte Gas-Reaktionsleistung; graue Marker Rußmassendichte. Sie sind eine Datenüberlagerung und keine fotorealistische Flammen- oder Rauchoberfläche.

![Rauch- und Temperaturschnitte](figures/smoke_sections.png)

### Ausbrennen eines Voxels und loser Rückstand

Weil im Hauptlauf keine ganze Zelle aufgezehrt wird, prüft ein separater Materialversuch den vollständigen Übergang in losen Rückstand. Ein 0,125-m-Würfel enthält 0,87890625 kg trockenes Holz und bei 12 % Feuchte zusätzlich 0,10546875 kg Wasser. Alle sechs Flächen werden mit konstant **absorbierten** 50 kW/m² beheizt, zusammen 4.687,5 W. Abstrahlung und Konvektion an 20 °C Umgebung sind als Wärmeabfluss bilanziert.

Der Versuch verwendet einen festen, endlichen Gasvorrat von 50 kg, eine ideale Pilotzündung, keinen Luftaustausch und keine Rückkopplung der Gaswärme auf die Würfeloberfläche. Sauerstoff wird niemals zurückgesetzt. Diese Anordnung isoliert die Stoff- und Energiebuchhaltung; ihre Zeiten sind keine Vorhersage für einen Würfel im Hausbrand.

| Kontrollfall | Erste Pyrolyse | Erste Gasflamme | Ganzes Restholz umgesetzt, Rückstand freigegeben | Lose Kohle | Lose Asche |
|---|---:|---:|---:|---:|---:|
| Trockenes Holz, Luft | 13,5 s | 13,5 s | 2.837,0 s | 155,322 g | 4,395 g |
| Holz mit 12 % Feuchte, Luft | 22,5 s | 22,5 s | 2.849,0 s | 155,785 g | 4,395 g |
| Holz mit 12 % Feuchte, kein O₂ | 22,5 s | keine | 2.941,5 s | 174,902 g | 4,395 g |

Der feuchte Luftfall gibt nach **47,48 Minuten** genau 155,785 g verbliebene Kohle und 4,395 g Asche samt 122,745 kJ fühlbarer Wärme an das Rückstandskonto ab. Etwa 19,117 g Kohle wurden zuvor oxidiert. Verbleibende Kohle und Ruß enthalten weiterhin chemische Energie; der Versuch endet bei der Übergabe und behauptet keine vollständige Oxidation des Rückstands.

Im sauerstofffreien Fall laufen Pyrolyse und Wasserverdampfung durch die externe Erwärmung weiter. Oxidative Wärmefreisetzung, Gasflamme und Kohleoxidation sind exakt null. 699,609 g Brenngas bleiben als Brennstoff erhalten. Das ist die wichtige Unterscheidung zwischen thermischer Zersetzung und Feuer.

![Material- und Sauerstoffproben](figures/material_controls.png)

### Mengenerhaltung und Wärme

| Maximaler absoluter Bilanzrest über den gesamten Lauf | Hauptlauf | Stärkerer Lauf | Schlechtester Material-Kontrollfall |
|---|---:|---:|---:|
| Gesamtmasse einschließlich Randkonten | 4,37 × 10⁻¹¹ kg | 5,82 × 10⁻¹¹ kg | 1,35 × 10⁻¹³ kg |
| Einzelne Elemente C/H/O/N sowie Mineralrest | 3,46 × 10⁻¹¹ kg | 4,55 × 10⁻¹¹ kg | 1,26 × 10⁻¹³ kg |
| Fühlbare Wärme mit benannten Quell-/Senkenkonten | 1,86 × 10⁻⁷ J | 7,30 × 10⁻⁷ J | 4,84 × 10⁻⁸ J |
| Zusätzlich: chemische + fühlbare Energie + Wasserreferenz | nicht als Hauslauf-Gate ausgewertet | nicht als Hauslauf-Gate ausgewertet | 1,12 × 10⁻⁷ J |

Im Hauptlauf verlassen netto 4,2387665 kg mehr Gasmasse das Gebiet als hineinströmt. Genau diesen Betrag verliert der Feststoffbestand nach Abzug der zurückbleibenden Kohle und Asche sowie unter Einbezug des verdampften Wassers. Der gesamte einströmende Luftdurchsatz beträgt etwa 115.041 kg; nur die Differenz von Ein- und Ausstrom gehört zum Materialumsatz. Ausgetragener Ruß bleibt im Randkonto und verschwindet nicht aus der Bilanz.

Die kleinen Reste zeigen konsistente Gleitkomma-Buchhaltung. Sie sind ausdrücklich kein Nachweis, dass Zündzeit, Flammengröße oder Rauchverteilung eines realen Holzhauses so vorhergesagt werden.

### Tatsächliche Arbeit je 0,5-s-Schritt

Gezählt werden **logische Besuche eines Zellpayloads** in benannten Verarbeitungspässen. Ein Payload enthält mehrere Stoffkanäle. Das ist weder ein FLOP-Zähler noch eine Messung jedes einzelnen Hardware-Speicherzugriffs. Die Referenz zählt auch die dichten Durchläufe über kalte Zellen; sie ist noch nicht auf aktive Brandzellen optimiert.

| Arbeit im Hauptlauf | Mittel | 95. Perzentil | Maximum |
|---|---:|---:|---:|
| Zellbesuche je Hauptschritt | 1.069.770 | 1.068.586 | 1.126.186 |
| Flächenbesuche je Hauptschritt, separat | 347.548 | 347.234 | 362.514 |
| Konservative Gas-Teilschritte | 3,021 | 3 | 4 |
| Direkte Drucklösungen | 1 | 1 | 1 |

Ein weiterer Gas-Teilschritt kostet hier 57.600 zusätzliche logische Zellbesuche. Flächenbesuche sind eine zweite Kennzahl und werden nicht als zusätzliche physische Voxel ausgegeben. Die vorhandenen Hestia-Arbeitsgewichte sind ebenfalls keine Zellbesuche und dürfen nicht mit diesen Zahlen gleichgesetzt werden.

Die unabhängig nachgerechnete Aufschlüsselung summiert sich exakt zum protokollierten Gesamtzähler:

| Verarbeitung | Regulärer Schritt: 3 Transportteile | Größter Schritt: 4 Transportteile |
|---|---:|---:|
| Wärmeübertragung und Wärmeleitung | 248.744 | 248.744 |
| Stoffreaktion und Stofftransfer | 239.380 | 239.380 |
| Strahlungsverteilung und Wärmeeintrag | 161.758 | 161.758 |
| Strömung und konservativer Gastransport, ohne LU-Arithmetik | 368.640 | 426.240 |
| Bilanz- und Messreduktionen | 50.064 | 50.064 |
| **Summe logischer Zellbesuche** | **1.068.586** | **1.126.186** |

Der Hauslauf enthält 7.052 reguläre und 148 größere Schritte, insgesamt 7.702.344.000 logische Zellbesuche. Die genaue Herleitung mit Anzahl der Kopplungsflächen, Feststoffbindungen und Strahlungsverbindungen ist in `results/work_breakdown.json` gespeichert. Dieser hohe Referenzzähler enthält absichtlich dichte Verarbeitung; ein späterer aktiver Satz muss dieselben Quellen und Senken erhalten, bevor seine Einsparung gemessen werden kann.

**Zusätzliche Arbeit außerhalb dieses Zählers:** Die Druckmatrix hat 24.740 Nichtnull-Einträge; ihre einmal aufgebauten LU-Faktoren haben zusammen 707.728 Einträge. Jeder Schritt benötigt die direkte Lösung und einen diagnostischen Matrix-Vektor-Durchlauf. Deren arithmetischer Aufwand steckt nicht in den ausgewiesenen Zellbesuchen. Beim Geometrieaufbau werden außerdem 99.840 Richtungsstrahlen verfolgt; die Supercover-DDA führt dabei 4.530.424 Abfragen feiner Belegungszellen aus. Diese Sichtbeziehungen bleiben bei unveränderter Geometrie gespeichert. Im Hauptlauf gab es keinen Geometrieneuaufbau. Nach einem echten Abbruch müssen betroffene Verbindungen, Flächen, Strahlen und Druckkomponenten neu aufgebaut werden; die Referenz ist dafür noch nicht inkrementell optimiert.

Die gemessenen etwa 156 s Python-Laufzeit für eine Stunde Modellzeit schließen den anfänglichen Geometrie-/Strahlungsaufbau aus und entstanden in dieser Rechenumgebung. Sie werden nicht in Ziel-FPS oder ein Browser-Millisekundenbudget umgerechnet.

![Bilanz und Arbeit](figures/balance_work.png)

### Schrittweitenvergleich: noch keine Konvergenz der Spitze

Alle drei Rechnungen verwenden denselben 80-kW-Piloten für 120 s. Verglichen werden ausschließlich die ersten 300 s, auch beim längeren Hauptlauf.

| Hauptschritt | Erste Pyrolyse | Pyrolysiertes Holz bei 300 s | Maximale Gas-Reaktionsleistung | Ruß bis 300 s |
|---|---:|---:|---:|---:|
| 0,5 s | 27,00 s | 1,813802 kg | 138,995 kW | 3,9902 g |
| 0,25 s | 26,75 s | 1,827325 kg | 126,800 kW | 3,7338 g |
| 0,125 s | 26,75 s | 1,833282 kg | 117,675 kW | 3,5293 g |

Von 0,25 auf 0,125 s ändert sich die pyrolysierte Holzmasse nur um etwa 0,33 %, die Spitzenleistung aber noch um 7,20 % und die Rußmenge um 5,48 %. Damit ist die Spitze **noch nicht zeitschrittkonvergent**. Auch eine Gitterverfeinerungsstudie und ein Abgleich mit Brandversuchen fehlen. Die 0,5-s-Schrittweite dient dieser nachvollziehbaren Rechenprobe; sie ist keine freigegebene Genauigkeitseinstellung für die endgültige Engine.

### Prüfumfang

55 automatisierte Tests bestehen. Die getrennte Ergebnisprüfung bestätigt für die fünf Hausläufe endliche Zustände, nichtnegative Stoffmengen, die festgelegten Bilanzgrenzen, ausströmende Courant-Zahlen höchstens 0,8 und die korrigierte Strahlverfolgung. Im Materialversuch bestehen außerdem die Sauerstoff- und Gesamtenergiekontrollen. Die aktuellen Prüfprotokolle stehen in `results/test_results.txt` und `results/verification.json`.

## 1. Bezug zu v2.3 und v3.1

Geprüft wurde `BenjaminHornung/Weltraum-Spiel` auf den Phase-Branches, nicht nur auf `main`:

| Paket | Commit |
|---|---|
| 2.3 | `23bebf1fe60dbb7bc306f82952a3d87c46640dc4` |
| 2.3b | `1a115d774ccbdcff30b8febc261686c26dca7d76` |
| 2.3c | `788bfde04655253db3af8183764af07a1f2c89de` |
| 2.3d | `d9a4b2dcd55a620f79827aba9d4d45d284b58749` |
| 3.1 | `73d0419fe120c6cf6d085832c26a3505fe1e00e5` |

`structure.rs` in 3.1 setzt 16³ Zellen je Block und 0,125 m je Zelle. Der Kern entspricht im Wesentlichen 2.3b plus Lagunenanbindung. Die späteren 2.3c/d-Erweiterungen für Standprüfung, energieabhängigen Bruch, offene Fugen und Replay sind nicht automatisch Bestandteil von 3.1.

Die dortigen Materialtabellen enthalten Gesteins- und Hallenstoffe, kein Holz-/Brandmodell. Sichtbares Gras, Sand und nasser Fels der Lagune sind Darstellungsmerkmale. Brennbarkeit darf nicht aus einer Shaderfarbe abgeleitet werden. Der V2-Plan verschiebt Feuer und Rauch ausdrücklich auf eigene Folgepläne. Die nötige Integration ist deshalb eine echte neue Zustands- und Bilanzdomäne.

Quellbelege: [3.1 Raster](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/engine/hestia-core/src/structure.rs), [3.1 Materialien](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/engine/hestia-core/materials.json), [3.1 Bildhalt](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/docs/hestia/engine-v2/phase-3/3.1/HALT-2.md), [2.3d Risse](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/docs/hestia/engine-v2/phase-2/2.3d/RISSE.md), [2.3d Materialmasse](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/material.rs).

## 2. Entzünden ist ein Prozess

### Stoffzustände

Ein Holzvoxel führt trockenes Restholz, Wasser, Kohle und mineralische Asche sowie Oberflächen- und Kernenergie. Ein Teil der Zelle kann bereits verkohlt sein, während der Kern kalt bleibt. `burning=true` ist lediglich eine abgeleitete Anzeige, keine ausreichende physikalische Beschreibung.

Die Reaktionsfolge lautet:

1. Wärmeleitung, Konvektion und Strahlung erwärmen die Oberfläche.
2. Wasser verdampft mit einem expliziten Enthalpiebedarf.
3. Heißes Holz pyrolysiert, also zerfällt in Brenngas, Kohle und Mineralrest.
4. Brenngas verbrennt nur bei vorhandener Zündung/Mischung und ausreichendem Sauerstoff.
5. Kohle oxidiert getrennt an der Oberfläche und kann ohne sichtbare Gasflamme glühen.
6. Nicht mehr gebundene Rückstände gehen mit ihrer vorhandenen Masse und Wärme an die Schuttdomäne.

Die Literatur liefert keine einzige allgemeingültige Holz-Zündtemperatur. Als Orientierung nennt das USDA-Holzhandbuch starke Bildung brennbarer Flüchtiger bei etwa 300–450 °C. Seine Verkohlungsraten um 0,6–0,8 mm/min beziehen sich auf Standardbrandbedingungen. Sie sind keine allgemeine Brandgeschwindigkeit. [Quelle S1]

### Regeln je Stoffgruppe

| Stoff | Vorgeschlagene Regel | Status der Referenz |
|---|---|---|
| Trockenes Bauholz | Wärmestrom erhitzt die Oberfläche, Pyrolyse erzeugt Brenngas; Flamme braucht O₂ und Zündung | implementiertes Holzsurrogat, Parameter nicht kalibriert |
| Feuchtes Holz | Wasser wird samt Verdampfungsenthalpie geführt; danach derselbe Holzpfad | mit 0 und 12 % Feuchte gerechnet |
| Gras, Blätter, dünne Rinde | Materialeigene Masse je bedeckter Fläche und thermische Dicke, eigene Pyrolyse-/Rußparameter | Ausbaukonzept; kein voller Holzvoxel je Blatt |
| Haftende oder lose Holzkohle | Sauerstofflimitierte Oberflächenoxidation; Glut braucht keine Gasflamme | haftender Char implementiert; lose Übergabe bilanziert |
| Stein, Beton, Ziegel, Sand, Glas | Im Basisprofil nicht brennbar; leiten und speichern Wärme | Materialvertrag, nicht Teil des Holzhauslaufs |
| Stahl | Eigenes thermisches Profil und temperaturabhängige Mechanik | Ausbaukonzept; keine Holz-Kohle-Umwandlung |
| Kunststoffe, Beschichtungen, organische Erde | Eigene Chemie-/Rauchprofile, keine automatische Übernahme der Holzwerte | noch nicht implementiert |

Die konkrete Holzreferenz setzt ihren energiebegrenzten Pyrolysepfad bei 300 °C an und verwendet 500 °C als Gas-Zellmittel-Auslöser, sofern weder Pilot noch fortgesetzte Untergitterflamme aktiv sind. Diese Zahlen sind benannte Rechenschalter des gewählten Modells, keine universellen Stoff-Zündtemperaturen.

### Warum thermische Unterstruktur nötig ist

Eine volle Zelle hat `0.125³ = 0.001953125 m³`. Bei der **gewählten** Trockendichte 450 kg/m³ enthält sie 0,87890625 kg trockenes Holz. Bei 12 % Feuchte auf Trockenbasis kommen 0,10546875 kg Wasser hinzu.

Die Diffusionslänge `sqrt(alpha*t)` beträgt mit der Literatur-Orientierung `alpha≈1.6e-7 m²/s` nach einer Minute ungefähr 3,1 mm und nach zehn Minuten ungefähr 9,8 mm. Sie ist keine Verkohlungstiefe, verdeutlicht aber den Auflösungsunterschied zur 125-mm-Geometriezelle. [Quelle S2]

Die Referenz verwendet deshalb eine wirksame 3-mm-Oberflächenschicht und ein zweites Wärmereservoir für den Kern. Das ist eine gewählte Reduktion. Für höhere Genauigkeit wären mehrere thermische Schichten und ein Zustand pro exponierter Fläche erforderlich.

## 3. Konkrete Reaktionsbilanz

Die Referenz verwendet ein ausdrücklich gewähltes organisches Holzsurrogat mit Massenanteilen 50 % C, 6 % H und 44 % O sowie 0,5 % mineralischem Anteil im gesamten trockenen Holz. Das ist keine universelle Analyse jeder Holzart.

Pro Kilogramm trockenen Ausgangsmaterials entstehen bei vollständiger Pyrolyse:

| Produkt | Masse |
|---|---:|
| Brenngas | 0,796 kg |
| Kohle | 0,199 kg |
| Mineralischer Rest | 0,005 kg |

Das verbleibende Gas hat dazu passend 37,5 % C, 7,5 % H und 55 % O. Mit der gewählten Rußausbeute von 0,003 kg pro kg umgesetztem Brenngas lautet die Reaktion in Massenform:

`1 kg Brenngas + 1.042 kg O2 → 1.364 kg CO2 + 0.675 kg H2O + 0.003 kg Ruß`

Beide Seiten ergeben 2,042 kg. Auch C, H und O stimmen einzeln. Für reine Kohle gilt `1 kg C + 2.6666667 kg O2 → 3.6666667 kg CO2`.

**Der Rauch darf folglich schwerer sein als das verschwundene Holz.** Er enthält zusätzlich Sauerstoff aus der Umgebung. Gesamtgas, Brenngas, Wasserdampf und sichtbarer Ruß werden getrennt geführt. Ein schwarzer visueller Rauchpartikel ist kein Kilogramm Rauchgas.

Die chemischen Modellenergien betragen 15 MJ/kg Brenngas und 32,8 MJ/kg Kohle. Nach Abzug der im Ruß verbleibenden chemischen Energie setzt die Gasreaktion 14,9016 MJ/kg umgesetztem Brenngas frei. Die Pyrolyse benötigt im Modell 0,5 MJ/kg Ausgangsholz. Daraus folgt konsistent 17,9672 MJ/kg chemische Energie des trockenen Ausgangsholzes. Die vollständige Holzenergie wird nicht zusätzlich beim Verkohlen freigesetzt.

Wird die Kohleausbeute geändert, muss auch die Elementzusammensetzung des Brenngases neu abgeleitet werden. Die Ausbeuten sind kein unabhängig verstellbarer Satz von Reglern.

## 4. Wärme, Oberflächenabbrand und Strahlung

Die grundlegende Oberflächenkopplung verwendet

`Qdot = A [ h (Tgas - Tsurface) + epsilon_eff sigma (Tgas^4 - Tsurface^4) ]`.

Temperaturen in der vierten Potenz stehen immer in Kelvin. In der Probe sind `h=15 W/(m² K)` und `epsilon_eff=0.18` gewählte lokale Austauschparameter. Ein gemeinsames Donorlimit verhindert, dass derselbe Gas- oder Feststoffvorrat über mehrere Flächen mehr Wärme abgibt, als er enthält.

Zusätzlich gehen 35 % der chemischen Gas-Wärmefreisetzung in eine **grobe Flammenstrahlungsquadratur mit 26 Richtungen**. Jeder Strahl trifft den ersten Feststoff oder verlässt den Rechenraum. Absorbierte Wärme wird der getroffenen Zelle gutgeschrieben, austretende Strahlung einem Randkonto. Exakt dieselbe Energie wird vom Gas-Quellterm abgezogen. Diese Strahlen durchdringen keine Wand. Die grobe Richtungsverteilung ist noch kein konvergierter Strahlungslöser.

Die energiebegrenzte Pyrolyse nimmt das Minimum aus vorhandenem Holz, verfügbarer Wärme und einer gewählten Referenzrate. Diese beträgt vor Char-Isolation höchstens 0,65 mm/min. Die wirksame Kohletiefe ist `m_char/(90 kg/m³ * A_exposed)`, die zusätzliche Ratenabsenkung `1/(1+d_char/0.02m)`. Beide Größen sind Modellannahmen. Die effektive Kohledichte von 90 kg/m³ passt hier nahezu zur Volumenerhaltung bei der gewählten Ausbeute; sie ist keine allgemeine Schüttdichte loser Kohle.

Die Millimeterangabe parametrisiert hier einen **flächenbezogenen äquivalenten Massenfluss**. Sechs einlaufende Abbrandfronten und deren Überlappung werden nicht geometrisch aufgelöst. Der gemeinsame Vorratsbegrenzer erhält die Masse; er beweist keine genaue Frontlage oder Ausbrandzeit. Für die Produktionsfassung beschreibt `ENGINE_INTEGRATION.md` eine Front pro Fläche und die Volumenvereinigung des verbleibenden Kerns.

Neu freigelegte Flächen übernehmen ihre Feuchte und Kernwärme. Wärmeleitung zwischen mehreren Nachbarn besitzt einen gemeinsamen Endpunktbegrenzer, sodass keine neue Temperatur oberhalb aller ursprünglichen Nachbartemperaturen entsteht.

## 5. Rauch und Luft

Das Gasraster speichert sechs extensive Massen: O2, N2, Brenngas, CO2, Wasserdampf und Ruß. Dazu kommen fühlbare Energie, freie Volumina und offene Flächen. Für jede gemeinsame Fläche wird ein einziger Upwind-Fluss berechnet, auf der einen Seite abgezogen und auf der anderen addiert.

Die gemeinsame Ausstrombedingung lautet

`dt * sum(max(outward_velocity,0) * openFaceArea) / freeVolume <= 0.8`.

Sie gilt über alle ausströmenden Flächen zusammen. Bei Bedarf teilt der Transport den Schritt. Das ist strenger und sicherer als drei unabhängig geprüfte Richtungsgrenzen.

Windrelaxation und ein reduzierter temperaturabhängiger Auftrieb liefern ein Geschwindigkeitsprädiktorfeld. Eine aperturgewichtete Druckpotential-Projektion lenkt dieses Feld um Hindernisse und hält die Volumenflüsse konsistent. Die Referenz löst **keine thermische Volumenausdehnung, keine Impulsadvektion und kein Turbulenzmodell**. In der FDS-Grundlage ist die Low-Mach-Strömung dagegen dichtevariabel und berücksichtigt thermische Expansion. Diese Differenz begrenzt quantitative Aussagen über Raumbrandströmung. [Quelle S3]

Für die Engine mit physikalisch überzeugenden Raumbränden ist eine dichtevariable Low-Mach-Erweiterung das Ziel. Gasmasse, Gasenthalpie und die Zustandsgleichung `rho = p0 * Mbar / (R * T)` müssen gemeinsam geschlossen werden. `Mbar` ist die mittlere molare Masse der Gasphase; Ruß ist separat mitgeführte Partikelmasse und kein ideales Gas. Das bisherige Brenngassurrogat benötigt dafür zusätzlich eine begründete mittlere molare Masse beziehungsweise eine geeignete Speziesaufteilung.

Aus Kontinuität und Zustandsgleichung folgt für einen lokalen Massenquellterm `S_m` in kg/(m³ s) die Divergenzvorgabe

`div(u) = (1/T) DT/Dt - (1/Mbar) D(Mbar)/Dt - (1/p0) Dp0/Dt + S_m/rho`.

Dabei bezeichnet `D/Dt` die materielle Ableitung. Eine Druckprojektion muss diese Vorgabe statt pauschal null erfüllen. In offenen Bereichen koppelt `p0` an den Umgebungsdruck; in abgeschlossenen Luftbereichen müssen thermodynamischer Druck und verfügbare Volumina konsistent entwickelt werden. Wärme- und Reaktionsquellen dürfen nicht zusätzlich als frei erfundener Rauch-Volumenzuwachs addiert werden. Diese Gleichungen beschreiben den vorgesehenen physikalischen Ausbau, nicht eine bereits in der Python-Probe implementierte Funktion.

Der aktive Flammenzustand ist eine Untergitterannahme: Eine Zelle, die im vorherigen Schritt mindestens 100 W chemische Reaktionsleistung hatte, kann bei weiter vorhandenem Brennstoff und Sauerstoff weiter reagieren, obwohl die über 0,5 m gemittelte Gastemperatur niedriger ist als die Flammenkerntemperatur. Ohne weitere Reaktionsleistung endet dieser Zustand im nächsten Schritt. Sauerstoffmangel begrenzt den Umsatz vor der gewählten Löschgrenze.

### Dünne Wände

Die freien Gasvolumina und Flächen werden aus den tatsächlichen 0,125-m-Zellen berechnet. Das Testhaus ist so ausgerichtet, dass jede teilweise belegte Gaszelle höchstens einen verbundenen Luftraum enthält. Der Generator prüft das. Ein absichtlich mittig eingelegter Wandstreifen, der zwei getrennte Luftkammern in einer Gaszelle erzeugt, wird zurückgewiesen. Für beliebige Spielgeometrie braucht die Engine mehrere Luftkomponenten pro grober Zelle oder lokale Verfeinerung.

## 6. Verkohlt und lose

Eine anhaftende Kohleschicht bleibt zunächst am Holz. Sofortiges Umwandeln in frei fallendes Granulat würde den Wärmeschutz zu früh entfernen. Untersuchungen an Holzelementen verbinden Char-Verlust unter anderem mit Rissen, Schrumpfung und Bewegung. [Quelle S4]

Die ausführbare Probe verwendet eine einfache Freigaberegel: Erst wenn der trockene Holzvorrat einer Zelle vollständig verbraucht ist, werden ihre vorhandene Kohle, Asche, Restfeuchte und Wärme genau einmal in ein Rückstandskonto übertragen. Anschließend wird die Geometrie geöffnet. Der gesonderte Ausbrandversuch prüft diesen Pfad vollständig.

Die Probe berechnet keine Fallbewegung und keinen Gebäudeeinsturz. Im Spiel muss die Übergabe an gruppierten Schutt beziehungsweise starre Körper erfolgen, einschließlich aktualisierter Masse, Schwerpunkt und Trägheit. Eine sichtbare volle Char-Zelle darf nicht automatisch wieder die Masse eines vollen Holzvoxels erhalten. Rapier addiert explizite zusätzliche Masse und Colliderbeiträge; diese dürfen nicht doppelt gebucht werden. [Quelle S5]

Ein Balken verliert außerdem durch Querschnittsabbrand Tragfähigkeit, bevor er vollständig verschwindet. Die bestehende Schwerpunkt-/Kragregel benötigt dafür Restquerschnitte und temperaturabhängige Materialparameter. Ein allgemeiner Spannungsnachweis ist weder in diesem Paket noch in dieser vorhandenen Standregel enthalten.

## 7. Bedeutung der Prüfbelege

**Belegt:** die konkret geprüften Reaktionen, Stoff-/Elementbilanzen, gemeinsame Flüsse, Wandblockierung, numerische Positivität, begrenzte Wärmeleitung, Druckprojektion und einmalige Rückstandsübergabe. Die Bilder zeigen gespeicherte Zustände dieser Läufe.

**Noch offen:** physikalische Parameterkalibrierung, Gitterkonvergenz, variable Gasdichte mit Expansion, vollständiger Strahlungstransport, CO, Kondensationsaerosole, Funkenflug, bewegte Glut und die mechanische Gebäudereaktion. Die gemessene Python-Laufzeit ist eine Diagnose dieser Rechenumgebung und keine Aussage über den Browser auf dem Ziel-PC.

Massenbilanz:

`M_initial + M_air_in = M_solid + M_gas + M_loose + M_out`.

Fühlbare Wärmebilanz:

`Q_external + Q_reactions + H_in = H_solid + H_gas + H_loose + H_out + Q_radiation_out + Q_pyrolysis + Q_evaporation_reference`.

Beim zusätzlichen Gesamtenergietest mit chemischer Energie wird die Pyrolyse nicht erneut als Verlust gezählt. Der Dampf-Enthalpiebezug ist ein benanntes separates Konto. Diese Unterscheidung ist erforderlich, um dieselbe Energie nicht zweimal abzurechnen.

## 8. Reproduktion

Getestet mit Python 3.12.14, NumPy 2.3.5, SciPy 1.17.0, matplotlib 3.10.8 und Pillow 13.0.0. Tests verwenden `unittest` und brauchen kein pytest.

```bash
python -m pip install -r requirements.txt
python -m unittest discover -s tests -v
python -m hestia_fire.experiment --seconds 3600 --dt 0.5 --heater-w 80000 --heater-s 120 --output results/house
python validation_cases.py
python render.py --input results/house --output figures
python render_controls.py
python verify_results.py
```

Die tatsächlichen Laufkonfigurationen sind jeweils in `summary.json` gespeichert. `steps.csv` enthält jeden Simulationsschritt; `state_*.npz` enthalten die auswertbaren Feldzustände. `state_peak.npz` ist der Zustand bei der höchsten gespeicherten Gas-Reaktionsleistung.

Das detaillierte Einbaukonzept, Materialgruppen, Streaming, Schuttübergabe und Produktions-Abnahmekriterien stehen in `ENGINE_INTEGRATION.md`.

## Quellen

- **S1:** Dietenberger, Hasburgh, Yedinak, *Fire Safety of Wood Construction*, USDA Wood Handbook, Kapitel 18, 2021: https://research.fs.usda.gov/download/treesearch/62268.pdf
- **S2:** Glass, Zelinka, *Moisture Relations and Physical Properties of Wood*, USDA Wood Handbook, Kapitel 4, 2021: https://research.fs.usda.gov/download/treesearch/62243.pdf
- **S3:** NIST, *Fire Dynamics Simulator, Technical Reference Guide*, Sixth Edition, Gleichungskapitel, Abruf 01.12.2026: https://github.com/firemodels/fds/blob/master/Manuals/FDS_Technical_Reference_Guide/Equation_Chapter.tex
- **S4:** Schmidt, Hadden, Fernando, *Observations and impact of char layer formation and loss for engineered timber*, Fire Safety Journal 147, 104196, 2024: https://doi.org/10.1016/j.firesaf.2024.104196
- **S5:** Rapier, *Rigid-bodies / Mass properties*, aktuelle Dokumentation über Context7 und Originalquelle, Abruf 01.12.2026: https://www.rapier.rs/docs/user_guides/templates/rigid_bodies/
- **S6:** NIST, *Test14_2woodCrib_r1*, Versuchsdatum 09.12.2019, konkrete Ruß-/Energiedaten als Orientierung, keine Kalibrierung dieses Hauses: https://www.nist.gov/el/fcd/multiple-item-transient-combustion-calorimetry/test142woodcribr1
- **S7:** Rinta-Paavola, Hostikka, *A model for the pyrolysis of two Nordic structural timbers*, online 2021, Fire and Materials 46(1), 2022: https://doi.org/10.1002/fam.2947
- **S8:** Dietenberger, *Update for Combustion Properties of Wood Components*, 2002: https://research.fs.usda.gov/download/treesearch/8568.pdf
- **S9:** NIST TN 1907, *Temperature-Dependent Material Modeling for Structural Steels*, 2016, relevant für einen späteren Stahl-Ausbau: https://doi.org/10.6028/NIST.TN.1907
