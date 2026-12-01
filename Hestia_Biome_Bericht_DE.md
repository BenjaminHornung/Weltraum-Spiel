# Hestia Engine V2: sechs Biom-Testgelände

**Stand: 1. Dezember 2026.** Generatoren, echte Voxeldateien, 288 Modelle, Verteilungen und prüfbare Messwerte. Die Daten- und Geometrieprüfung ist von der visuellen Abnahme und von noch nicht ausgeführten Engine-Prüfungen getrennt.

## 1. Lieferumfang und Aussagegrenzen

Geliefert werden sechs 1-km-Höhenfelder im nativen 0,125-m-Raster, 18 aktuelle 64 × 64-m-Ausschnitte und sechs zusätzliche 64-m-Würfel. Dazu kommen 48 Vorlagen mit **288 eigenständigen Geometrien** als VOX, NPZ und Teile-JSON. Es gibt keine nachträgliche Skalierung. Weltinstanzen tragen nur Rasterposition und eine der vier erlaubten Y-Drehungen.

**Geprüft:** gespeicherte Zellen und Blockprüfsummen, Rücklesung, Achsen, native Raster, Teilkontakte, Variantenunterschiede, Höhenrelief, echte Unterhöhlungen und statische Rankenanker. **Nicht im Hestia-Kern geprüft:** Import/Materialremapping, Framezeiten, RAM-Spitzen, Windbewegung, tragendes Verhalten, dynamischer Baum- oder Kristallbruch, Flüssigkeitstransport, Dampf und dynamische Beleuchtung.

Die Landschaftsbilder sind tatsächlich aus den Exporten gerendert. Sie sind CPU-Vorschauen mit einem einfachen Beleuchtungsaufbau und einem abgeleiteten Fernbereich. Sie sind keine Screenshots der Hestia Engine und kein Beleg dafür, dass die numerischen oder künstlerischen Bildziele bereits vollständig erreicht werden.

Die Archive 00 bis 06 ergänzen denselben Ordner `hestia_biomes`. Jeder ZIP wird separat auf weniger als **30.000.000 Byte** geprüft. Die exakten Größen, Dateizahlen und SHA-256-Werte stehen im äußeren Liefermanifest. Der vollständige Bericht befindet sich auch im Codearchiv.

## 2. Gelände: gemeinsamer Vertrag, unterschiedliche Makroformen

Die native Höhenfelddatei enthält **8.001 × 8.001 = 64.016.001 Knoten**. Horizontaler Abstand und Höheneinheit sind 0,125 m. Ein Feld dekodiert zu 128.032.002 Byte, rund 122,10 MiB. Eine zusätzlich gespeicherte 1-m-Übersicht ist exakt jedes achte native Sample. Der große Bereich ist ein Höhenfeld, kein vollständig materialisiertes dreidimensionales Kilometergebiet.

Die drei Feinausschnitte bilden einen zusammenhängenden 192 × 64-m-Teststreifen bei x = 384 bis 576 m und z = 448 bis 512 m. Jeder Export ist 64 × 32 × 64 m groß. Die 32 m vertikales Exportvolumen enthalten Untergrund und Luftraum; die Grenze von 16 m bezieht sich auf den tatsächlichen Unterschied der oberen Geländegrenzen pro horizontaler Säule. Pflanzenhöhen werden separat gemessen. Der zusätzliche 64 × 64 × 64-m-Würfel umfasst den mittleren Ausschnitt und reicht 32 m tiefer.

| Biom | Kilometer-Höhenfeld | Feiner Engine-Test | Größtes Patchrelief |
| --- | --- | --- | --- |
| Wüstenebene | Vier gestufte Tafelberge/Felstürme, breite Sandebene und gerichtete Dünen | Sanddecke, Felsrelief, Unterhöhlung und Fernsicht | 11,375 m |
| Hochland-Wald | Terrassierte bewaldete Hänge und gewundene Bachtäler | Nadelbaumzahl, Gras/Unterwuchs, Wind- und Baumbruchvertrag | 9,875 m |
| Savannen-Plateau | Plateaus mit tief eingeschnittenen gewundenen Schluchten | Große instanzierte Grasfläche und Schirmbäume | 9,625 m |
| Dschungelschlucht | Zwei hohe Schluchtwände, Terrassen und Becken | Je Testpatch eine gespeicherte Wasserkaskade, Felsunterseiten, Leuchtpflanzen | 9,625 m |
| Vulkanlandschaft | Expliziter Kegel mit Krater, Basalt-/Ascheflächen | Lavarinnen, getrennte Flüssigkeitsart, Asche und Dampfquellen | 10,000 m |
| Kristallfelder | Flaches Feld mit abgesetztem Tafelberg | Kristallgruppen bis7,625 m, transparente Stoffgrenzen, spröder Bruchvertrag | 9,875 m |

**Absicht des kontrollierten Teststreifens:** Die Biome erhalten vergleichbare Felskanten, überhängende Dächer und Schnittfälle. Diese räumliche Vereinheitlichung erleichtert einen Engine-Vergleich, trifft aber die freiere Komposition der Vorlagen nicht exakt. Insbesondere der lange Klippenriegel ist als visuelle Abweichung zu beurteilen.

Die Felsvorderkante erhält echte Vor- und Rücksprünge von 0,25 bis 0,75 m. Fugen sind 0,125 m breit und reichen zusätzlich 0,625 m zurück. Offene Unterschnitte, tiefe Höhlen und einzelne Brocken bestehen aus belegten beziehungsweise ausgesparten Zellen. Die Darstellung verwendet dafür keine aufgemalten Fugen. Die regelmäßige Grundteilung bleibt in den Vorschaubildern sichtbar und wirkt geordneter als die Vorlagenfelsen.

Alle sechs Cube-/Patch-B-Überlappungen wurden zellgenau gegengeprüft. Je Biom stimmen alle 786.432 Höhenfeldsamples des Teststreifens mit den gespeicherten oberen Voxelgrenzen überein. Das Höhenfeld kann die Unterhöhlungen allein nicht darstellen; dafür sind die Blockdateien maßgeblich.

### Formatkompatibilität

Der Container ist das tatsächliche Format aus **Gelände Revision 2**: `HVPACK1\0`, 64-Byte-Header, 24-Byte-Indexeinträge, explizite Plätze für alle Blöcke einschließlich Luft, homogene Blöcke und zlib-komprimierte gemischte Blöcke, CRC32 je Block. Ein unveränderter alter Reader hat 4.194.304 neu geschriebene Prüfzellen mit IDs0 bis5 vollständig und achsenrichtig gegengelesen. Eine neue ID14 lehnt er erwartungsgemäß ab.

**Containerkompatibilität ist keine unveränderte Materialkompatibilität.** Dieses Paket nutzt den ausdrücklich benannten Namespace `hestia-biomes-v1-local`. IDs0 bis14 müssen samt der gelieferten Tabelle importiert oder ausdrücklich remappt werden. Ein stiller Import in die alte Stofftabelle wäre falsch. Byteformat, Achsen und Grenzfälle sind in `docs/terrain_format.md` beschrieben.

## 3. Stoffe, Beleuchtung und Dunst

| ID | Stoff | Dichte kg/m³ | Mechanischer Zustand |
| --- | --- | --- | --- |
| 0 | Luft | 0 | leer |
| 1 | Fels | 2.600 | fest |
| 2 | Erdboden | 1.500 | fest |
| 3 | Sand | 1.600 | lose |
| 4 | Geröll | 1.700 | lose |
| 5 | Asche | 700 | lose |
| 6 | Basalt | 2.900 | fest |
| 7 | Wasser | 1.000 | flüssig |
| 8 | Lava | 2.600 | flüssig |
| 9 | Kristall | 2.650 | fest |
| 10 | Holz | 650 | fest |
| 11 | Laub | 350 | fest |
| 12 | Gras | 200 | fest |
| 13 | Blüte | 300 | fest |
| 14 | Leuchtblüte | 300 | fest |

**Alle Dichten sind bewusst gewählte Testparameter.** Die Werte für Sand, Asche und Geröll sind Schüttdichten. Laub-/Graszellen sind belegte Zellen eines vereinfachten Stoffmodells, keine Messung der Masse einer realen Krone. Die mechanische Kennzeichnung `state: loose` bleibt maßgeblich, auch wenn ein Container diese belegten Zellen geometrisch als feste Phase zählt. Lose Stoffe und Flüssigkeiten dürfen nicht als permanente Geländeanker dienen.

Je Biom enthält `materials.json` für alle15IDs besonnte und verschattete sRGB-Farben mit Kanälen0 bis255. `materials.csv` stellt dieselben Werte als Tabelle bereit. Artspezifische Farbüberschreibungen sind in den jeweiligen Modell-JSONs festgehalten. Die Palette ist eine Vorgabe; die tatsächlichen Renderfarben entstehen zusätzlich aus Licht, Schatten, Transmission, Dunst und Belichtung.

| Biom | Himmel RGB | Sonne: Höhe/Azimut | Sonnenstärke | Umgebungsstärke | Dunstkoeffizient m⁻¹ |
| --- | --- | --- | --- | --- | --- |
| Wüstenebene | (121, 184, 218) | 48° / 135° | 2,40 | 0,55 | 0,0015 |
| Hochland-Wald | (111, 174, 211) | 48° / 135° | 2,10 | 0,48 | 0,0020 |
| Savannen-Plateau | (126, 184, 218) | 48° / 135° | 2,30 | 0,55 | 0,0018 |
| Dschungelschlucht | (98, 181, 212) | 48° / 135° | 2,30 | 0,50 | 0,0030 |
| Vulkanlandschaft | (132, 163, 187) | 48° / 135° | 1,70 | 0,50 | 0,0032 |
| Kristallfelder | (115, 180, 214) | 48° / 135° | 2,10 | 0,58 | 0,0016 |

Die Sonnenfarbe ist linear `(1,0; 0,94; 0,82)`, der Winkeldurchmesser0,53°. Dunst verwendet in der Vorschau `T(d)=exp(−k·max(0,d−80m))` als tiefenabhängige Farbmischung. Diese Parameter sind Annahmen. Die Sonnenstärke ist ein Blender-Parameter und keine kalibrierte Beleuchtungsstärke in Lux. Die Szene ist weder eine Validierung volumetrischer Streuung noch des späteren Hestia-Lichtmodells.

## 4. Pflanzen und Kleinteile

| Biom | Acht Vorlagen | Modelle | Größte Modellhöhe |
| --- | --- | --- | --- |
| Wüstenebene | Kandelabersukkulente, Gerippte Kugelsukkulente, Trockenbaum, Silberner Dornbusch, Violetter Trockenbusch, Goldene Trockenrosette, Trocken-Grashorst, Sandsteingeröll | 48 | 6,500 m |
| Hochland-Wald | Hochlandnadelbaum, Windschiefe Hochlandkiefer, Flacher Nadelbusch, Breiter Fiederfarn, Bergwiesengras, Beerenstrauch, Moospolster, Granitgeröll | 48 | 12,500 m |
| Savannen-Plateau | Savannenschirmbaum, Flaschenstammbaum, Mehrstämmige Fiederpalme, Savannengras, Bogenrispengras, Savannendornbusch, Ockerfarbene Doldenblüte, Trockenes Felsgeröll | 48 | 8,562 m |
| Dschungelschlucht | Gestaffelter Dschungelriese, Stelzwurzelbaum, Feuchter Schirmbaum, Türkiser Spiralfarn, Hängende Blattranke, Leuchtende Dschungelblüte, Türkise Blattrosette, Bemoostes Geröll | 48 | 19,875 m |
| Vulkanlandschaft | Basaltsäulengruppe, Verkohlter Baum, Glutrosette, Aschegras, Hitzeresistente Röhrenpflanze, Roter Lavabuschen, Bimsgeröll, Ascheablagerung | 48 | 6,250 m |
| Kristallfelder | Türkise Kristallgruppe, Hoher Kristallspieß, Violette Splittergruppe, Zyanfarbene Kristallrosette, Violette Kristallblüte, Silberner Kristallbusch, Kristallfeldgras, Kristallhaltiges Geröll | 48 | 7,625 m |

Insgesamt: **2.669.299 native Zellen**, **3.626.822 abgeleitete Feinvoxel** und **1.318 Teile**. Bei jeder Vorlage sind alle sechs Belegungsgeometrien verschieden, selbst wenn Farben und Teilnummern beim Vergleich entfernt werden. Die Jungen sind eigene Rezepte mit anderen Maßen und Formen. Für Steine, Asche und Kristalle bedeutet „jung“ eine eigenständige Kleinform, keine biologische Aussage.

Holz, Stein, Kristall und andere grobe Stoffe behalten0,125m als Autorität; Laub und Feines verwenden0,0625m. Für die portable `.vox`-Ansicht wird die gemeinsame0,0625m-Belegung abgeleitet. `cells_step=2` kennzeichnet grobe native Zellen, `cells_step=1` feine. Die NPZ-Datei erhält diese Unterscheidung verlustfrei. `.vox` verwendet die tatsächliche V4-Achsenpermutation und bei Bedarf einen Mehrmodell-Szenengraph, etwa für den knapp20m hohen Dschungelbaum.

Die V4-Konventionen umfassen eindeutige Teilnummern, Elternteil, Drehpunkt, tatsächliche Elternkontakt-Zellpaare und Wurzelkontaktzeugen. Bäume bleiben bei höchstens32Teilen, kleinere Vorlagen bei höchstens4. Alle Modelle haben eine zusammenhängende Wurzelkomponente; keine nicht unterstützten Feinfragmente wurden verdeckt entfernt. Ein interner Teilkontakt ist trotzdem noch kein Beweis des späteren Weltkontakts oder dynamischer Tragfähigkeit.

Der gelieferte V4-Nachtrag enthält nicht alle Abhängigkeiten seines alten Generators. Daher sind die neuen Generatoren eigenständig ausführbar. Das Paket behauptet strukturelle Übereinstimmung der ausdrücklich verglichenen Felder, keine bytegleiche Wiederholung aller historischen V4-Artefakte. Das originale V4-Modell im Codearchiv dient als echter Leserprüffall.

## 5. Verteilung und statische Platzierungsprüfung

Kandidaten haben eine stabile Weltidentität. Nach dem Jitter werden Positionen auf0,125m gerundet; Varianten und Vierteldrehungen folgen aus dem Seed. Es gibt keine Instanzskalierung. Die tatsächliche Annahme hängt von Höhe, Hang und Wasserabstand ab. Die drei Patches werden zuerst zu gemeinsamen Oberflächenfeldern zusammengeführt. Erst danach werden Gradient und Wasserabstand berechnet, sodass Nachbarwasser an einer Patchgrenze nicht verloren geht.

| Biom, mittlerer64m-Patch | Alle Instanzen | Bäume | Bodenpflanzen | Ranken | Kristallgruppen |
| --- | --- | --- | --- | --- | --- |
| Wüstenebene | 495 | 8 | 380 | 0 | 0 |
| Hochland-Wald | 2.712 | 248 | 2.311 | 0 | 0 |
| Savannen-Plateau | 4.747 | 32 | 4.619 | 0 | 0 |
| Dschungelschlucht | 1.848 | 77 | 1.719 | 7 | 0 |
| Vulkanlandschaft | 449 | 4 | 242 | 0 | 0 |
| Kristallfelder | 984 | 0 | 775 | 0 | 63 |

Beispiele für gewählte Dichten vor Geländefilterung: Hochland0,065Baumkandidaten/m² und0,60Bodenpflanzen/m²; Savanne1,20Bodenpflanzen/m² und0,008Bäume/m²; Dschungel0,025Bäume/m² und0,48Bodenpflanzen/m². Diese Dichten und Höhen-/Hangschwellen sind Annahmen. Die Tabellen mit Kandidaten, Ablehnungen und tatsächlich gesetzten Instanzen sind Messwerte.

Für Ranken genügt eine hohe Stelle am Kliffrand nicht. Der Generator sucht eine echte nach unten offene Strukturfläche, prüft jede transformierte Feinvoxelzelle auf bekannten freien Raum und verlangt einen oberen Strukturkontakt. Unbekannter Raum wird abgewiesen. So entstehen23 gültige Ranken, verteilt7/7/9 auf die drei Patches:3 adulte und20 junge. Eine unabhängige Prüfung der exportierten Instanzen kontrollierte9.219Feinvoxels mit separater Rotation und direkter HVPACK-Abfrage, ohne Kollision oder unbekannte Zelle.

Die im Paket gemessene geometrische Draufsicht-Bedeckung ist von zwei anderen Größen zu unterscheiden: dem alten Kreisscheibenproxy der Kronen und dem perspektivischen Pflanzenanteil im Referenzbild. `ground_cover_exact.json` verwendet tatsächliche Modellvoxels und Terrainverdeckung; die Bildmessung verwendet sichtbare Pixel. Beides ist keine dreidimensionale bepflanzte Oberflächenfläche.

| 192 × 64-m-Streifen | Land m² | Pflanzeninstanzen über Terrain | Inkl. Terrain-Grasnarbe | Pflanzen nach zusätzlicher Objektverdeckung | Alter Kreisproxy |
| --- | --- | --- | --- | --- | --- |
| Wüstenebene | 12.288,00 | 8,60 % | 8,60 % | 8,56 % | 20,38 % |
| Hochland-Wald | 11.944,62 | 92,84 % | 98,46 % | 92,67 % | 99,63 % |
| Savannen-Plateau | 11.808,00 | 57,19 % | 93,09 % | 56,97 % | 95,43 % |
| Dschungelschlucht | 11.005,83 | 79,07 % | 96,07 % | 78,96 % | 98,64 % |
| Vulkanlandschaft | 11.520,09 | 5,44 % | 5,44 % | 5,33 % | 11,20 % |
| Kristallfelder | 11.771,22 | 14,75 % | 14,75 % | 14,36 % | 31,70 % |

Gemessen wird die Vereinigung tatsächlicher Pflanzenvoxel auf einem gemeinsamen Raster von 1.024 × 3.072 Zellen mit 0,0625 m Kantenlänge. Die Auswertung schließt Wasser und Lava aus, berücksichtigt die Terrainhöhe und zählt über Patchgrenzen ragende Kronen auf der betroffenen Seite. Die Zusatzspalte behandelt höhere Steine/Kristalle geometrisch als verdeckend, auch wenn ein Material optisch durchscheinend ist. Eine Material-Grasnarbe ist getrennt von instanziierten Halmen ausgewiesen. Der handgerechnete Prüffall umfasst Überlappung, Vierteldrehung, Terrainverdeckung, Wasser und vorhandene Grasnarbe.

## 6. Besondere Eigenschaften als Daten und Regeln

| Biom | Vorhandener Daten-/Regelvertrag | Ausführung hier |
| --- | --- | --- |
| Wüste | Lose Sand-/Geröllschicht, Böschungswinkel, konservatives Fallen nach Auflagerentfernung, Fernsichtpfad10/50m/s | Statische Schicht geprüft; kleine Erhaltungsprobe; Hestia-Fallen offen |
| Hochland | Teilbasierter ganzzahliger Wind, Spitzenziel0,5–1m im Sturm, Schnitt am Stamm, getrennte Fragmente | Teile/Kontakte geprüft; Wind und Bruch im Kern offen |
| Savanne | Instanzierte Grasmenge, vier Feinheiten, keine Stützkanten durch dekoratives Gras | Instanzen und Geometriekosten geprüft; GPU-Kosten offen |
| Dschungel | Wasserfälle mit Quelle/Senke, Leuchtblüten und betroffene Lichtbereiche | Anfangszellen und Quellen geprüft; zeitlicher Fluss und GI offen |
| Vulkan | Eigenständige Lavaspezies, langsamere Transportparameter, lose Asche, sechs auf die Oberfläche gesetzte Dampfquellen, thermische Testregel | Daten und kleine getrennte Erhaltungsprobe; thermische/Fluid-/Dampfsimulation offen |
| Kristall | Transmission0,7, IOR1,46, Absorption jeMeter und spröde Kontaktbrüche mit Energieparameter | Geometrie/Flächengrenzen geprüft; optische und Bruchphysik im Kern offen |

Wasser und Lava dürfen in der Basisszene nicht stillschweigend dieselbe Stoffkennung oder denselben Transporttakt nutzen. Reaktion und Erstarrung sind hier deaktiviert; sie benötigen einen eigenen Masse-/Energievertrag. Die Dampfquellen sind visuelle Testemitter und ziehen keine versteckte Flüssigkeitsmasse ab. Die als hitzeresistent gestalteten Vulkanpflanzen besitzen eine ausdrücklich fiktive thermische Schwelle; dies ist keine biologische Behauptung.

Die kleinen Python-Referenzfunktionen prüfen Materialerhaltung in einer vertikalen losen Säule und getrennten eindimensionalen Flüssigkeitskanälen. Sie ersetzen keinen3D-Druck-, Auftriebs-, Wärme- oder Bruchsolver. Die maschinenlesbaren Engine-Prüfpläne stehen je Biom in `special_rules.json`.

## 7. Aus der Vorlage gemessene Abnahmeziele

**Aus einem einzelnen Perspektivbild ist die tatsächliche Pflanzenbedeckung der Landfläche nicht bestimmbar.** Verdeckter Boden, Kameraperspektive und Kronenhöhe fehlen. Daher wird ein ausdrücklich benannter sichtbarer Bildflächenproxy gemessen. Himmel, Texte und Wasser werden ausgeschlossen; Kristalle zählen nicht als Pflanzen. Die Bodenfarben und der Nachbarkontrast stammen aus124 manuell abgegrenzten Bodenpolygonen. Die Maske und ihre Grenzen sind prüfbar, ihre semantische Auswahl bleibt eine Annahme.

| Biom | Pflanzenproxy | Maskensensitivität | Dunkles Drittel RGB | Helles Drittel RGB | Mittleres \|ΔY′\| |
| --- | --- | --- | --- | --- | --- |
| Wüstenebene | 11,1 % | 7,0 bis 31,4 % | (109, 93, 77) | (253, 229, 170) | 9,06 |
| Hochland-Wald | 45,2 % | 29,1 bis 57,4 % | (35, 50, 54) | (147, 146, 107) | 12,30 |
| Savannen-Plateau | 47,1 % | 23,6 bis 60,9 % | (51, 53, 54) | (140, 139, 123) | 13,66 |
| Dschungelschlucht | 58,8 % | 40,0 bis 69,0 % | (16, 40, 38) | (71, 117, 120) | 4,92 |
| Vulkanlandschaft | 1,2 % | 1,0 bis 1,6 % | (17, 24, 33) | (65, 76, 89) | 8,95 |
| Kristallfelder | 18,8 % | 8,4 bis 32,0 % | (35, 45, 54) | (130, 140, 149) | 15,22 |

Die Zahlen oben beziehen sich auf die native Auflösung der einzelnen textfreien Vorlage. Farben sind sRGB-kodierte8-Bit-Werte. Die Sortierhelligkeit lautet `Y′=0,2126R+0,7152G+0,0722B`. Die dunkelsten und hellsten Drittel werden ausschließlich innerhalb der Bodenmaske gebildet. Nachbarkontrast ist der Mittelwert des absoluten Y′-Unterschieds aller horizontalen und vertikalen Pixelpaare, deren beide Enden in der Bodenmaske liegen. Diagonale Nachbarn und Maskenkanten fließen nicht ein.

Das Sensitivitätsband entsteht durch offengelegte Schwellenvariation und ein Pixel Erosion/Dilatation. Es ist **kein Konfidenzintervall und keine garantierte Fehlergrenze**. Die manuell gewählten Bodenstichproben sind keine zufällige Flächenstichprobe. Die Zielzahlen haben daher methodische Grenzen, trotz exakt reproduzierbarer Berechnung.

### Tatsächlicher Vergleich mit den CPU-Vorschauen

Für den Vergleich werden beide Bilder auf480Pixel Breite normalisiert. Das gleicht die horizontale Abtastung an, nicht Kamera, Bildwinkel oder Weltmeter jePixel. Die Render-Bodenmaske stammt aus dem Materialpass; die Referenzmaske aus den sichtbaren Stichproben. Vorgeschlagene Toleranzen sind Arbeitsannahmen, keine vom Bild abgeleiteten physikalischen Grenzwerte. `generated/reference/comparison.json` enthält Zahlen, Kriterien und PASS/FAIL je Messgröße; die nebeneinander angeordneten Bilder zeigen auch die Kompositionsabweichung.

| Biom | Pflanzen: Vorlage → Vorschau | RGB-Abstand dunkel | RGB-Abstand hell | Kontrastabweichung | Abnahme |
| --- | --- | --- | --- | --- | --- |
| Wüstenebene | 11,1 → 13,3 % | 60,7 | 102,3 | -38,8 % | 1/4 Startbänder erfüllt |
| Hochland-Wald | 45,2 → 89,0 % | 54,6 | 70,2 | -79,9 % | 0/4 Startbänder erfüllt |
| Savannen-Plateau | 47,2 → 77,3 % | 48,5 | 32,8 | -63,5 % | 1/4 Startbänder erfüllt |
| Dschungelschlucht | 58,8 → 78,8 % | 8,0 | 11,7 | -72,5 % | 2/4 Startbänder erfüllt |
| Vulkanlandschaft | 1,2 → 6,4 % | 12,9 | 6,6 | -63,2 % | 3/4 Startbänder erfüllt |
| Kristallfelder | 18,8 → 19,9 % | 10,8 | 32,2 | -64,2 % | 3/4 Startbänder erfüllt |

| Biom, jeweils Vorlage → Vorschau | Dunkles Bodendrittel RGB | Helles Bodendrittel RGB | Nachbarkontrast \|ΔY′\| |
| --- | --- | --- | --- |
| Wüstenebene | (111, 95, 79) → (64, 67, 53) | (253, 229, 170) → (185, 171, 120) | 11,00 → 6,73 |
| Hochland-Wald | (37, 52, 55) → (10, 20, 19) | (148, 146, 107) → (86, 119, 129) | 13,82 → 2,78 |
| Savannen-Plateau | (52, 54, 54) → (26, 29, 21) | (141, 139, 123) → (125, 129, 96) | 13,80 → 5,03 |
| Dschungelschlucht | (17, 40, 39) → (16, 48, 41) | (70, 116, 119) → (61, 110, 115) | 8,75 → 2,40 |
| Vulkanlandschaft | (17, 24, 33) → (16, 19, 22) | (65, 76, 89) → (67, 76, 83) | 8,95 → 3,29 |
| Kristallfelder | (35, 45, 54) → (25, 48, 52) | (130, 140, 149) → (110, 129, 126) | 15,33 → 5,49 |

Die verwendeten Startbänder lauten: Pflanzenanteil ±10,0 Prozentpunkte; euklidischer Abstand jedes RGB-Mittels höchstens 35,0; Kontrastabweichung höchstens 25,0 % des Referenzwerts oder 1,0 Helligkeitseinheiten, je nachdem was größer ist. Diese Werte sind Annahmen. Der Bericht weist Messungen mit veralteten Bild- oder Maskenhashes nicht als aktuell aus; der abschließende Lieferprüfer lehnt solche Vergleiche ab.

Die Bildabnahme darf nicht aus bestandenen Geometrieprüfungen abgeleitet werden. Bereits der erste Wüstenstand zeigte zu dunklen, grünlicheren Boden, geringeren Bildkontrast und einen zu dominanten geordneten Klippenriegel. Breite regelmäßige Fernstufen entstehen aus dem ausgewiesenen4-m-Vorschaulevel. Wo die finale Tabelle Grenzen verfehlt, ist das Biom visuell nach diesen Kriterien noch nicht abgenommen. Die Quellen, Masken und Renderdaten werden vollständig mitgeliefert, damit eine folgende Revision dieselbe Prüfung verwenden kann.

## 8. Gemessene Kosten

### Terrain je Ausschnitt

Jeder aktuelle Patch enthält67.108.864 mögliche Zellplätze und16.384Blockplätze. Der Zusatzwürfel enthält134.217.728Zellplätze und32.768Blöcke. Die folgende Außenflächenzahl zählt tatsächlich belegte Zellseiten gegen Luft innerhalb des Exports, einschließlich Höhlenwänden. Künstliche Abschlussflächen am endlichen Exportkasten sind getrennt gespeichert und hier nicht addiert. Materialgrenzen zwischen belegten Zellen sind ebenfalls separat ausgewiesen.

| Biom | Ausschnitt | Belegte Zellen | Gemischte Blöcke | Luftangrenzende Einzelflächen | HVPACK-Datei |
| --- | --- | --- | --- | --- | --- |
| Wüstenebene | patch_01 | 34.070.098 | 1.725 | 464.490 | 0,496 MB |
| Wüstenebene | patch_02 | 31.551.551 | 1.662 | 461.485 | 0,495 MB |
| Wüstenebene | patch_03 | 30.701.424 | 1.613 | 452.414 | 0,502 MB |
| Wüstenebene | cube_64 | 96.960.395 | 2.163 | 615.200 | 0,916 MB |
| Hochland-Wald | patch_01 | 34.175.976 | 1.727 | 452.111 | 0,502 MB |
| Hochland-Wald | patch_02 | 31.649.999 | 1.670 | 451.840 | 0,502 MB |
| Hochland-Wald | patch_03 | 30.800.737 | 1.618 | 444.796 | 0,515 MB |
| Hochland-Wald | cube_64 | 97.058.861 | 2.171 | 605.563 | 0,923 MB |
| Savannen-Plateau | patch_01 | 34.129.532 | 1.723 | 445.675 | 0,497 MB |
| Savannen-Plateau | patch_02 | 31.638.912 | 1.646 | 448.249 | 0,496 MB |
| Savannen-Plateau | patch_03 | 30.794.933 | 1.596 | 439.639 | 0,510 MB |
| Savannen-Plateau | cube_64 | 97.047.804 | 2.147 | 601.968 | 0,917 MB |
| Dschungelschlucht | patch_01 | 33.954.868 | 1.764 | 453.294 | 0,499 MB |
| Dschungelschlucht | patch_02 | 31.647.153 | 1.650 | 450.147 | 0,495 MB |
| Dschungelschlucht | patch_03 | 30.852.039 | 1.613 | 445.661 | 0,508 MB |
| Dschungelschlucht | cube_64 | 97.056.097 | 2.151 | 603.872 | 0,916 MB |
| Vulkanlandschaft | patch_01 | 34.057.800 | 1.533 | 449.767 | 0,484 MB |
| Vulkanlandschaft | patch_02 | 31.609.660 | 1.524 | 449.859 | 0,487 MB |
| Vulkanlandschaft | patch_03 | 30.756.953 | 1.489 | 441.811 | 0,490 MB |
| Vulkanlandschaft | cube_64 | 97.018.603 | 2.025 | 603.581 | 0,909 MB |
| Kristallfelder | patch_01 | 34.126.592 | 3.838 | 451.137 | 0,589 MB |
| Kristallfelder | patch_02 | 31.641.667 | 3.603 | 452.805 | 0,581 MB |
| Kristallfelder | patch_03 | 30.802.165 | 3.468 | 443.822 | 0,585 MB |
| Kristallfelder | cube_64 | 97.050.584 | 8.515 | 606.527 | 1,175 MB |

Die vollständige CSV enthält zusätzlich leere/homogene Blöcke, feste/flüssige Zellen, Materialgrenzen, Kastenabschlussflächen, Oberflächen-m², unzusammengefasste Dreiecke und Dateibytes. Ein unitäres0,125-m-Quad hat0,015625m². Ohne Zusammenfassung ergeben sich zwei Dreiecke je solcher Fläche. Dateigröße, voll dekodiertes Zellarray und späterer Engine-Arbeitsspeicher sind unterschiedliche Kosten. Diese gut komprimierbaren kontrollierten Geländeformen sind kein Worst-Case-Speicherbeleg für beliebig zerstörte Welten.

### Pflanzen in vier Feinheiten

| Raster | Externe Einzelflächen aller288 Modelle, jedes einmal |
| --- | --- |
| 0.0625 m | 1.694.760 |
| 0.125 m | 451.310 |
| 0.25 m | 132.404 |
| 0.5 m | 41.848 |

`docs/assets_costs.md` enthält die48Vorlagen, `docs/plant_costs_all_288.csv` alle288Einzelmodelle. Jeder Modell-JSON enthält vier Stufen mit externer Luftfläche, geschlossenen Hohlraumflächen, Greedy-Quads, Dreiecken, rechnerischen Vertex-/Indexbytes und zusätzlichen transparenten Stoffgrenzen. Zusammengefasst wird nur innerhalb gleicher Material- und Teilnummer. Gröbere Belegung entsteht durch belegte Zellvereinigung mit festgelegter Stoffauswahl, nicht durch Skalieren des Modells. Die Fläche in m² kann dabei wachsen, auch wenn die Anzahl der Einzelflächen sinkt.

Instanzierung teilt die Vorlagengeometrie, macht aber deren sichtbare Flächen-, Schatten- und Pixelkosten nicht kostenlos. Die tatsächlichen Instanzzahlen und eine nach Detailstufen aufsummierte geometrische Kostenrechnung stehen in `docs/instance_costs.csv`. Diese Summen sind keine GPU-Zeitmessungen und berücksichtigen keine Sichtbarkeits-/Verdeckungsreduktion.

## 9. Prüfnachweise, Annahmen und Reproduktion

Der endgültige direkte Lauf `python record_tests.py` meldet **57 Tests**, **0 Fehlerfälle**, **0 Ausführungsfehler** und **0 ausgelassene Tests**. Erfolg: `True`. Die vollständige unveränderte Ausgabe steht in `evidence/final_unittest.log`, die Laufmetadaten in `evidence/final_unittest.json`.

Die Terrainprüfung hat2.013.265.920Zellen aus491.520Blöcken vollständig gegen die erzeugten Quellen zurückgelesen. Alle288VOX-Modelle wurden mit der NPZ-Autorität verglichen. Die Testdaten enthalten auch negative Koordinaten, mehr als256Zellen pro VOX-Achse, falsche CRCs, Teilkontakte, verschiedene Varianten, nachbarschaftliches Wasser und Ranken ohne tragende Oberseite. Diese Nachweise belegen genau die jeweiligen Dateiverträge und statischen Eigenschaften.

| Ebene | Status | Was daraus nicht folgt |
| --- | --- | --- |
| Container/Geometrie/Raster | geprüft | kein eingebauter Engine-Importer |
| Materialkennungen und numerische Regeln | vorhanden, Parameterannahmen | keine Messung realer Stoffe |
| Modelle/Teilhierarchien | geprüft | keine dynamische Bruchvalidierung |
| Weltverteilung und Ranken | statisch geprüft | keine Wind- oder Kollisionsschrittprüfung |
| Referenzbildstatistik | reproduzierbar berechnet; Maskenannahmen offengelegt | keine rekonstruierte wahre Bodenfläche |
| CPU-Vorschauvergleich | gemessen, Abweichungen offengelegt | keine vollständige künstlerische Gleichheit |
| Hestia-Laufzeit/Physik/GPU | offen | keine FPS-/RAM-/Latenzzusage |

Reproduktion und Parameter sind im `README.md` beschrieben. Wichtigste Befehle:

```bash
python record_tests.py
python generate.py
python run_previews.py --biomes desert highland savanna jungle volcanic crystal
python reference_metrics.py --preview-root generated
```

### Quellen und Herkunft

Primäre Bildquellen sind die beiden vom Nutzer bereitgestellten WebP-Dateien. Die bytegleichen Kopien, exakten Ausschnitte und SHA-256-Werte stehen unter `references/` und `generated/reference/`. Die technische Ausgangsbasis waren die gefundenen Lieferungen `Hestia_Terrain_Revision_2_2026-11-30.zip`, `Hestia_Terrain_64m_Materialbloecke_2026-11-30.zip` und der Pflanzen-V4-Nachtrag. Quellhashes und Vergleichsgrenzen stehen in `docs/terrain_verification.json` und `docs/assets_contract.md`. Die neuen Geometrien sind prozedural erzeugt; es wurden keine ImageGen-Bilder als Exportnachweis eingesetzt.

Für API-Details wurden die offiziellen NumPy-Dokumentation und die Blender-Python-API über Context7 geprüft: [NumPy Dateiformate](https://numpy.org/doc/stable/reference/routines.io.html), [Blender ViewLayer-Pässe](https://docs.blender.org/api/current/bpy.types.ViewLayer.html). Konkrete Verhaltensaussagen im Paket stützen sich zusätzlich auf die hier ausgeführten Lese- und Renderläufe.
