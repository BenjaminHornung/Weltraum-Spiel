# Hestia · Luftraster 3 · Gas verdrängt Rauch

**Belegt:** 03.12.2026. Eigenständige C++20-Rechenprobe auf dem originalen Stadtblock. Grundlage: E9 und die Luftraster-Auswertung in [Q1], Code und Vertrag aus [Q2], Ausgangsbefund aus [Q3]. Kein Einbau in die Engine. Paket: `Luftraster_Explosion.zip`.

**Kennzeichnung:** **B = belegt** durch Vorgabe, Quelle oder enthaltenen Code; **G = gerechnet**, einschließlich Messungen dieses Versuchs; **A = Annahme**, einschließlich Modellwahl und Empfehlung. Eine Kennzeichnung vor einer Tabelle gilt für die ganze Tabelle.

## 1. Antwort

**G:** Ein festes Gasvolumen erzeugt ein deutliches Loch, erhält Rauch und Nebel exakt und lässt das Loch durch den bisherigen Nachbarausgleich wieder zulaufen. Wände bleiben dicht; vorhandene Durchgänge werden benutzt. Die Rauchgranate entfaltet ihre gesamte Quellmenge in genau 60 Schritten und erreicht nachweislich einen Ort hinter einer Wandecke.

**G:** Das Zulaufen hängt stark vom Ort ab: 250 m³ im Raum brauchen 118,88 s. Hohe Randdichten und Zeitspitzen verhindern eine 60-Hz-Freigabe.

**A:** Empfehlung: Gasvolumen und Mengenkonten behalten; Randverdichtung und ungeteilte Ereignisarbeit vor dem Einbau überarbeiten. Keine physikalische Explosion behauptet.

## 2. Gleiche Belegung, neue Quellregel

**B:** `geometry.hpp` bleibt bytegleich zu [Q2]: 128 × 32 × 128 Zellen von 0,5 m über 512 × 128 × 512 Feinvoxeln. Getrennte Luftteile halten dünne Wände dicht; freie 2×2×2-Prüfwürfel erhalten Öffnungen ab 0,25 m. Glas bleibt fest.

**G:** Unverändert 490.243 Luftteile, 1.435.881 Verbindungen, 59 Grobzellen mit zwei Teilen. Wirksames Volumen: 30.071.013 Anteile, 1,756 % weniger als physisch frei. Quelle: `results/geometry.json`.

**A:** Ein wirksamer Anteil zählt wie zuvor als 1/512 m³. 4 / 30 / 250 m³ sind exakt 2.048 / 15.360 / 128.000 Anteile. Modellvolumen und enger Durchsatz sind nicht physikalisch kalibriert.

**A:** Die Front füllt Abstandsschichten nach durchquerten Graphkanten, dann Teilindex. Eine feste Folge einzelner Volumenanteile verteilt die letzte Schicht monoton und exakt; Regel in `README.md`. Das Raster mit sechs Nachbarn erzeugt sichtbare Rautenformen.

**B:** Ein Teil verliert `floor(M×f/v)` seiner alten Menge M, mit Volumen v und gefülltem Anteil f. Diese Menge wandert über echte Kanten auf kürzesten Wegen zum ungefüllten Rand, nach offener Fläche verteilt. Abzug und Zugang sind gleich, auch für vorhandenes Quellgas. Danach kommt das neue Gaskonto hinzu.

**A:** Umlagerung sofort, ohne Druck, Temperatur, Geschwindigkeit oder Dichteobergrenze. Das Gaskonto zählt freigesetzte Modellmenge in 1/(512×4096) m³, kein lokales Volumen bei festem Druck. Eine zu kleine abgeschlossene Komponente oder ein fehlender ganz ungefüllter Empfänger wird vor jeder Zustandsänderung ausdrücklich abgewiesen.

**B:** Danach gilt ausschließlich die alte gleichzeitige Ausgleichsformel:

```text
q = floor(a × abs(Mi×vj − Mj×vi) / (8×vi×vj))
```

**B:** a zählt offene Feinverbindungen. Entscheidungen, Reste und Überträge sind ganzzahlig; Uhren liefern nur Messdaten. Gespeichert sind absolute Mengen. Aktiv: Abweichung vom Hintergrund, Zerfallsrest oder Gasmarker. Die Kantenrechnung prüft tatsächliche aktive Mitgliedschaft statt bloß positiver Menge.

**A:** Für die neun Hauptfälle beginnen Nebel und Rauch überall mit 128 Einheiten je wirksamem Anteil. Kein Wind, kein Zerfall, geschlossener Weltrand. Der unveränderte Kontrollzustand bleibt analytisch konstant: alle Dichteunterschiede sind null. Nebel und Rauch entwickeln sich in diesen Fällen identisch. Orte als Ursprung des Prüf-Würfels; sein Mittelpunkt liegt bei `(XYZ+1)/8 m`:

| Ort | Ursprung XYZ | Mittelpunkt in m |
|---|---|---|
| Straße zwischen A und B | (137,17,73) | (17,25; 2,25; 9,25) |
| Vorderer Raum in Haus A | (61,17,65) | (7,75; 2,25; 8,25) |
| Unmittelbar vor der Haustür | (51,17,50) | (6,50; 2,25; 6,375) |

**G:** Quellen frei; vorhandene Tür 1 × 2 m, Wanddicke 0,25 m. Der Raum ist über sie mit außen verbunden. „Straße“ meint den echten Stadtort.

## 3. Lochgröße und Zulaufen

**A:** Loch: mit der Quelle zusammenhängende Luftteile mit `2×M < Kontrollmenge`. Volumen ist die Summe ihrer wirksamen Anteile. „Radius“ ist der Radius einer gleich großen Kugel, `r = (3V/(4π))^(1/3)`, keine gemessene runde Kante. „Weite“ ist der größte Abstand eines enthaltenen Prüf-Würfelmittelpunkts zur Quelle. Wurzeln werden nur zur Auswertung berechnet.

**A:** Der ursprüngliche Lochbereich bleibt fest. Defizit: `Summe max(0, Kontrolle − Menge)`, ohne Ausgleich durch örtliche Überdichte. 90 %: höchstens ein Zehntel Defizit zur gleichzeitigen Kontrolle, 60 Schritte hintereinander. Angegeben ist der Beginn; bestätigt 59 Schritte später. Die Quelldichte wird getrennt geprüft.

**G:** Werte direkt nach der Verdrängung, vor dem ersten Ausgleich. Messdauer 60 s; ausschließlich 250 m³ im Raum auf 180 s verlängert. Rohdaten: `results/explosion_*.csv`; alte 60-s-Daten dieses Raumfalls bleiben in `results/initial_60s/`.

| Ort | Gas m³ | 50-%-Loch m³ | Radius m | Weite m | 90 % Bereich, s | 90 % Quelle, s |
|---|---:|---:|---:|---:|---:|---:|
| Straße | 4 | 3,06 | 0,90 | 1,30 | 0,80 | 1,05 |
| Straße | 30 | 24,94 | 1,81 | 2,77 | 2,75 | 4,07 |
| Straße | 250 | 272,60 | 4,02 | 6,76 | 9,42 | 18,85 |
| Raum | 4 | 2,66 | 0,86 | 1,30 | 0,92 | 1,18 |
| Raum | 30 | 27,79 | 1,88 | 3,32 | 10,13 | 13,48 |
| Raum | 250 | 237,45 | 3,84 | 8,21 | 118,88 | >180 |
| Tür | 4 | 2,67 | 0,86 | 1,42 | 1,00 | 1,27 |
| Tür | 30 | 31,80 | 1,97 | 3,39 | 2,33 | 4,33 |
| Tür | 250 | 227,86 | 3,79 | 6,77 | 10,85 | 21,58 |

**G:** Die Quelle im großen Raumfall erreicht nach 180 s erst 83,70 %. Der verlängerte Lauf stimmt im alten Zeitfenster in allen protokollierten Zustandskennzahlen überein; seine fünf Momentaufnahmen sind bytegleich.

**G:** Die 250-m³-Löcher bei Raum und Tür berühren bereits nach 0,1 s die geschlossene Grenze des Kerngebiets bei 0 m. Ihre Werte gelten für diesen Testblock. Ein offener oder größerer Außenraum wurde nicht gegengerechnet.

**A:** Der 50-%-Schwellwert zählt ganze Luftteile. Daher unterscheiden sich Loch und eingespeistes Volumen; das Gaskonto bleibt exakt. Ein Ausläufer durch eine Tür ist keine Kugel.

**G:** Größte örtliche Verdichtung in den gleichmäßigen Fällen: 1892,6-fache Ausgangsdichte bei 250 m³ vor der Tür, sofort nach dem Ereignis. Im 30-m³-Raumfall sind es 64,0-fach. Kleine Randteile nehmen dabei viel verdrängte Menge auf. Diese Spitzen sind in den CSVs enthalten; die Übersichtsfarben enden bei der doppelten Ausgangsdichte und kennzeichnen höhere Werte am Skalenende.

## 4. Rauchgranate und Ecken

**A:** Genau 60 m³ werden in 60 Schritten entfaltet: je Schritt 512 Volumenanteile, Zieldichte 1.024 Raucheinheiten je Anteil. Während dieser einen Sekunde arbeitet nur die Quellfront, ohne Ausgleich oder Zerfall. Ab Schritt 61 gelten Nachbarausgleich und der ursprüngliche Rauchzerfall mit Nenner 4096, Restzähler und Verlustkonto. Es gibt keinen späteren Neuaufbau der Wolke nach Abstand.

**G:** Nach einer Sekunde sind an jedem Ort genau 31.457.280 Raucheinheiten und 60 m³ markiertes Quellgas eingespeist. Unterschiedliche Schwellwertvolumen entstehen durch die gemischte letzte Frontschicht:

| Ort | Volumen ≥50 % Zieldichte, m³ | Volumen ≥90 %, m³ | Höchste Dichte |
|---|---:|---:|---:|
| Straße | 57,44 | 57,44 | 1024 |
| Raum | 64,70 | 52,12 | 1024 |
| Tür | 65,51 | 46,84 | 1024 |

**G:** Im Raum erreichen nach 1 s 70,89 % der Rauchmenge die vorab festgelegte EG-Kern-Messbox, nicht den gesamten Raum. Die Schnitte zeigen gefüllte Innenbereiche, Durchgänge und an Wänden begrenzte Wolken.

**G:** Konkreter Eckenbeleg: Vom Ursprung `(61,17,65)` erreicht die Raumwolke nach 1 s den Punkt `(61,17,50)` mit Dichte 1.024. Die 1,875 m lange direkte Verbindung trifft feste Originalvoxel in der Vorderwand. Ein vollständig geprüfter Luftweg führt über `(54,17,65)` und `(54,17,50)` durch die vorhandene Tür zum Ziel: 29 Fein-Schritte, 3,625 m. Jede 2×2×2-Prüfbox dieses Wegs ist frei. Nachweis mit Wandkoordinaten und Wegpunkten: `grenade_snapshot_metrics.room_around_corner_witness` in `results/summary.json`.

**A:** Dieser Beleg zeigt das räumliche Verhalten der Quellregel. Die eine Sekunde ist eingestellt, keine vorhergesagte Durchflusszeit.

## 5. Explosion in der fertigen Wolke und Durchblick

**A:** Nach einer Sekunde Entfaltung und zwei Sekunden normaler Entwicklung folgt eine 30-m³-Explosion. Derselbe Ausgangszustand läuft parallel ohne Explosion weiter. Bei der Lochmessung zählen nur Teile, die vor dem Ereignis mindestens 10 % der Zieldichte enthalten; der zulässige Bereich bleibt fest. Auch die 90-%-Messung verwendet die gleichzeitig dünner werdende Kontrolle.

**G:** Ergebnisse der drei Rauchwolken, je 60 s nach der Explosion:

| Ort | Anfänglicher Lochradius m | 90 % Bereich, s | 90 % Quelle, s |
|---|---:|---:|---:|
| Straße | 1,81 | 4,88 | 5,95 |
| Raum | 1,88 | 17,37 | 19,80 |
| Tür | 1,97 | 3,93 | 5,65 |

**A:** Als Durchblick-Maß dient die integrierte Rauchdichte auf einer freien, 2 m langen Linie durch den Ereignisort entlang Z: 16 Prüf-Ursprünge, Summe `(M/v)×0,125 m`. Das ist ein Mengenvergleich, keine optisch kalibrierte Transparenz oder Sichtweite.

**G:** Verbleibender Anteil dieser Sichtlinienmenge gegenüber der gleichzeitigen Wolke ohne Explosion:

| Ort | Nach 0,1 s | Nach 1 s | Nach 3 s | Nach 10 s |
|---|---:|---:|---:|---:|
| Straße | 0,03 % | 39,09 % | 78,18 % | 95,21 % |
| Raum | 0,00 % | 10,15 % | 58,49 % | 84,29 % |
| Tür | 0,01 % | 35,90 % | 78,55 % | 96,08 % |

**G:** Fünf PNGs im Archiv: `explosionen_0_1s.png`, `rauchgranate_verlauf.png`, `wolke_outdoor.png`, `wolke_room.png`, `wolke_door.png`. Die drei Wolkenbilder zeigen jeweils mit/ohne Explosion, waagerecht/senkrecht, nach 0,1 / 1 / 3 / 10 s. Alle verwenden dieselbe lineare Rauchskala. Es sind Datenschnitte, keine Enginebilder. Werte über 1.024 liegen am Skalenende; die größte Wolkenspitze beträgt 60,3-mal die Granatenzieldichte.

## 6. Bilanz, Wiederholung und Aufwand

**G:** In allen Schritten gilt je Art exakt `Anfang + eingespeist = lebend + ausgedünnt`, Fehler 0. Die Explosion erzeugt oder löscht keine alten Rauch-, Nebel-, Staub- oder Gasanteile. Jede Hauptmessung enthält anfangs je 3.849.089.664 Einheiten Nebel und Rauch; diese bleiben ohne Zerfall unverändert. Nur das neue Gaskonto wächst um 4 / 30 / 250 m³. Beim Wolkenversuch wächst es von 60 auf 90 m³.

**G:** Alle Laufpaare sind nach jedem Schritt exakt gleich: Mengen, Reste, aktive Reihenfolge, Konten, Tick, Konfiguration und Arbeitsfelder. Ereignispläne werden getrennt aufgebaut. Vollständige Summen prüfen alle 600 Schritte und an Ereignisgrenzen den aktiven Summenweg. Endhashes und Vergleichszahlen stehen in den JSONs.

**G:** Gezielte Gegenproben bestanden: 831.600 Mengenvergleiche gegen den Originalsolver, 1.200 Transportschritte und 2.000 Zerfallsschritte; handgerechnete Umlagerung über zwei Kanten; Flächenaufteilung 12:9; umgekehrte Nachbarreihenfolge; 111 monotone Quellpräfixe; Teilfüllung; 0,125-m-Wand innerhalb einer Grobzelle; 0,25-m-Tür; Überfüllung und Überlauf ohne Zustandsänderung. Native Wiederholung ist belegt, ein Vergleich zwischen verschiedenen Geräten oder WASM nicht.

**B:** Geteilter AMD EPYC 9V74, Linux, g++ 14.2.0, `-O3`, ein Thread; zwei Zustände abwechselnd. Gemessen: Simulation, bei Ereignissen auch Plan, Umlagerung und aktive Liste. Ohne Bilanzprüfung, Zustandsvergleich, räumliche Auswertung, Schreiben und Bilder. Keine Zielgerätehochrechnung.

**G:** Mittel über normale Schritte beider Wiederholungen; schlechteste Sekunde als größtes Mittel von 60 aufeinanderfolgenden Schritten eines einzelnen Laufs, einschließlich Ereignis. Maximum ebenfalls einschließlich Ereignis. Aktiv zählt die gemeinsame Arbeit für Nebel, Rauch, Staub und Gasmarker:

| Fall | Mittel ms | Schlechteste Sekunde ms/Schritt | Maximum ms | Aktive Teile maximal |
|---|---:|---:|---:|---:|
| Straße, 4 m³ | 2,09 | 4,62 | 75,07 | 29.467 |
| Straße, 30 m³ | 5,12 | 9,43 | 69,67 | 85.627 |
| Straße, 250 m³ | 8,42 | 13,41 | 147,13 | 142.688 |
| Raum, 4 m³ | 0,76 | 1,81 | 42,34 | 13.928 |
| Raum, 30 m³ | 1,61 | 3,77 | 74,78 | 33.453 |
| Raum, 250 m³ | 7,66 | 17,52 | 290,70 | 144.751 |
| Tür, 4 m³ | 1,22 | 2,17 | 64,02 | 21.769 |
| Tür, 30 m³ | 2,61 | 5,87 | 80,12 | 48.215 |
| Tür, 250 m³ | 4,54 | 8,23 | 173,83 | 81.533 |
| Rauchwolke Straße, 30 m³ | 6,81 | 13,90 | 164,36 | 116.452 |
| Rauchwolke Raum, 30 m³ | 3,46 | 6,06 | 109,90 | 50.187 |
| Rauchwolke Tür, 30 m³ | 4,14 | 8,11 | 135,19 | 64.089 |

**G:** Die einmaligen Explosionsereignisse kosten 8,07 bis 92,04 ms. Die Granatenentfaltung kostet je nach Ort und Wiederholung im Mittel 0,38 bis 0,78 ms je Schritt der ersten Sekunde; längster Schritt 5,55 ms, einschließlich Frontaufbau. Der einmalige Stadtgraph braucht 449,20 ms im Hauptlauf. Alle Spitzen sind enthalten; Betriebssystemanteile wurden nicht getrennt gemessen.

**A:** Kein Nachweis für das 16,67-ms-Budget. Vor dem Einbau müssen insbesondere Kopien über das ganze Raster und ungeteilte Ereignisarbeit begrenzt werden. Der hier mitgeführte Gasmarker vergrößert die aktive Menge; Zeiten ohne dieses zusätzliche Feld sind nicht gemessen.

## 7. Lieferung und Quellen

**B:** ZIP: Code, Originalstadt, Rohdaten, Ergebnisse, Schnitte, fünf Bilder und `README.md`. Wiederholung: `bash run.sh`, einschließlich Raumverlängerung. Prüfsummen: `MANIFEST.json`; Herkunft: `data/provenance.json`. Große Zwischenzustände und Programme werden neu erzeugt.

**B:** Quellen der übernommenen Vorgaben und Daten:

- [Q1] [STAND.md, Commit c58ba96f](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/c58ba96fe732c12e2ee3eea1e654b04ba7eb9a69/docs/hestia/engine-v2/STAND.md): E9, Luftraster 1/2, Schlussfolgerungen des Planers.
- [Q2] [Rauchreferenz, Stand 35712c17](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/35712c1737fa0ed7296dc92e63607d093fd16096/Luftraster_Rauch): Belegung, Mengenvertrag, Ausgleich, Zerfall und HCIT.
- [Q3] [Windreferenz, gleicher Stand](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/35712c1737fa0ed7296dc92e63607d093fd16096/Luftraster_Wind): Druckstoßbefund und Ortsangaben. Ihre gröbere Belegung wird nicht verwendet.

## Nicht gemacht

**B:** Kein Rust-/WASM-/WebGPU-Einbau, Browser- oder Zielgerätetest. Keine optische Sichtweitenmessung, Druck-, Wärme-, Auftriebs-, Turbulenz- oder Chemiesimulation. Kein Wandbruch, Geometrieumbau, Wind oder offener Wetterrand. Keine Dichtebegrenzung, verteilte Ereignisarbeit, Ereignisgruppen, Zustandsübergabe oder Gerätevergleiche. Keine Enginefreigabe.
