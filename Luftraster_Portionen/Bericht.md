# Hestia · Luftraster 5 · Verdrängung in Portionen

**B:** 03.12.2026. Eigenständige C++20-Rechenprobe auf dem originalen Stadtblock, kein Engineeinbau. Grundlage: E9 sowie Luftraster 3/4 und Planerauswertung [Q1]; Code und Vertrag aus [Q2]. Paket: `Luftraster_Portionen.zip`.

**B:** Kennzeichnung: **B = belegt** durch Vorgabe, Quelle oder Quelltext; **G = gerechnet**, einschließlich Messungen; **A = Annahme**, einschließlich gewählter Spielregeln. Eine Kennzeichnung vor einer Tabelle gilt für die ganze Tabelle.

## 1. Antwort

**G:** In allen neun Grundfällen fällt die größte Rauchdichte auf höchstens 256, genau das Doppelte des Hintergrunds 128. Alle geprüften Ereignisportionen erhalten die Mengen. Die neue Front ist im freien Feld deutlich runder. Kein gemessener Schritt überschreitet 30.000 besuchte Verbindungen; sogar Verbindungen plus gebuchte Knoten-, Heap- und Cursorarbeit bleiben darunter.

**G:** Ein anhaltender Rückgang ist in den drei 4-m³-Fällen sichtbar. Nach 60 s sind ohne aktive Arbeit: Straße 4, Tür 4. Bei den größeren Fällen wächst die aktive Menge im langfristigen Verlauf noch; das vollständige Ruhen ist dort nicht belegt. Alle Restmengen bleiben örtlich sichtbar.

**A:** Für einen Einbau noch nicht freigeben: Last verlangsamt Ausgleich und Zerfall, größere Fälle ruhen noch nicht. Die größte native Zeitspitze beträgt 359,858 ms. Eine physikalische Explosion oder 60-Hz-Freigabe ist nicht belegt.

## 2. Unveränderte Belegung und neue Verteilung

**G:** Belegung und Stadt bleiben bytegleich: 490.243 Luftteile, 1.435.881 Verbindungen, 30.071.013 Anteile zu 1/512 m³. Bisherige Quellen als Feinwürfelursprung XYZ: Straße `(137,17,73)`, Raum `(61,17,65)`, Tür `(51,17,50)`. Beleg: `geometry.json`, `data/provenance.json`, `reference/`.

**A:** „Umgebung vor dem Ereignis“ bedeutet hier: der Teil selbst und alle durch eine offene Kante direkt verbundenen Nachbarn, nach wirksamem Volumen gewichtet. Die Referenz wird beim Einreichen der ganzen Ereignisgruppe eingefroren. Für jeden verdrängten Stoff gilt der ganzzahlige Mengendeckel:

```text
Deckel(i) = floor(2 × v(i) × Summe(alte Menge der Umgebung)
                 / Summe(Volumen der Umgebung))
```

**B:** Gleichzeitige Explosionen teilen Referenz und Empfängerkapazität. Der Deckel gilt während und am Ende der Verdrängung, nicht für neue Granatenmenge oder späteren Ausgleich. Der Gasmarker zählt Quellmenge, keinen Druck, und ist vom Rauch-Dichtedeckel ausgenommen.

**B:** Die Front benutzt echte Verbindungen. Schlüssel: das kleinste entlang eines Luftwegs erreichbare Maximum der quadrierten Entfernung zur Quelle; Gleichstand nach Teilindex. Alle Entscheidungen sind ganzzahlig. Im Freien wachsen Kugelschalen, an Wänden folgt die Front den Öffnungen. Keine neuen Diagonalkanten.

**A:** Füllregel ohne Druck/Laufzeit, Rasterabstand `r²=Σ(8c+3−2s)²`. Radiale Zielauswahl, Überträge in Indexfolge. Zwischenportionen müssen noch nicht rund sein.

**B:** Zuerst wird ohne Mengenänderung genügend Platz außerhalb des Lochs gesucht. Entnommen wird exakt `floor(Menge × Füllanteil / Teilvolumen)`. Der Rauch bleibt an seiner Quelle, bis der gespeicherte Weg zum Empfänger vollständig über echte Kanten geprüft ist. Dann werden Abzug und Zugang gemeinsam verbucht. Es gibt kein unsichtbares Zwischenkonto und keinen Zwischenstapel. Fehlt insgesamt Platz, wird der Auftrag ausdrücklich ohne Verdrängung abgewiesen.

**A:** In einem abgeschlossenen, gleichmäßig gefüllten Raum kann bei doppelter Höchstdichte höchstens die Hälfte vollständig freigeräumt werden. Der Deckel kann fehlenden Platz nicht ersetzen.

## 3. Neun Fälle: Dichte, Form und Dauer

**G:** Dichte in Mengeneinheiten je wirksamem Volumenanteil, nach dem alten Ereignis beziehungsweise nach Abschluss des neuen Auftrags. Ausgangsdichte jeweils 128. Die größte alte Spitze war 1.892,58-fach, jetzt höchstens 2-fach. Alle Tabellenwerte kommen aus `reference/baseline_metrics.json` und `results/*_metrics.csv`.

| Ort, m³ | Dichte alt | Dichte neu | Weite/r alt | Weite/r neu | Schritte |
|---|---|---|---|---|---|
| Straße 4 | 353,06 | 256,00 | 1,44 | 1,33 | 1 |
| Straße 30 | 1.229,66 | 256,00 | 1,53 | 1,25 | 1 |
| Straße 250 | 8.228,46 | 256,00 | 1,68 | 1,23 | 10 |
| Raum 4 | 550,96 | 256,00 | 1,51 | 1,39 | 1 |
| Raum 30 | 8.190,38 | 256,00 | 1,77 | 1,40 | 2 |
| Raum 250 | 8.446,53 | 256,00 | 2,14 | 1,37 | 14 |
| Tür 4 | 443,22 | 256,00 | 1,65 | 1,41 | 1 |
| Tür 30 | 2.182,31 | 256,00 | 1,73 | 1,32 | 1 |
| Tür 250 | 242.250,67 | 256,00 | 1,79 | 1,34 | 11 |

**A:** Wie zuvor: Loch = mit der Quelle verbundene Luftteile mit weniger als halber Kontrollmenge. `r=(3V/(4π))^(1/3)` ist der Radius der gleich großen Kugel. „Weite“ ist der größte Abstand eines enthaltenen Prüf-Würfelmittelpunkts zur Quelle. Wurzeln und Dezimalwerte entstehen nur bei der Auswertung. Ein Verhältnis 1 wäre ideal kugelförmig; Boden, Wand und Tür begrenzen die neun Stadtfälle.

**G:** Freier Bereich derselben Stadt bei `(301,65,177)`: Alle 1.061.208 Feinvoxel einer 12,75-m-Box sind leer, auch die alte Front liegt darin (`free_field_clearance.json`). Alt und neu ergeben:

| Freies Feld, m³ | Weite/r alt | Weite/r neu | Schritte |
|---|---|---|---|
| 4 | 1,432 | 1,331 | 1 |
| 30 | 1,457 | 1,147 | 1 |
| 250 | 1,463 | 1,082 | 6 |

**G:** Gegenproben: 0,125-m-Wand dicht, 0,125-m-Öffnung gesperrt, 0,25-m-Tür offen. Eckenweg: 29 Feinschritte, 3,625 m über die Tür; direkte 1,875 m durch die Wand blockiert. Raumgranate am alten Ziel `(61,17,50)`: Dichte 1.024. Belege: `tests/portion_test.cpp`, `portion_tests.json`, `corner_smoke.json`.

## 4. Feste Arbeit und mehrere Ereignisse

**A:** Weltprofil: höchstens 30.000 Arbeitseinheiten je 1/60 s. Jeder gelesene Nachbarschafts- oder Pfadanschluss zählt, auch Doppelbesuche und erfolglose Prüfungen. Zusätzlich zählen Heap-/Knoten-/Cursorarbeit und vorbereitete Mengen- und Schlaf-Übernahmen. Eine Einheit ist keine CPU-Instruktion. Baum- und Heapoperationen sowie Speicherverwaltung haben eigene Laufzeitkosten.

**B:** Der Auftrag behält Front, Pfade, Kapazitäten und Cursor zwischen den Schritten. Während einer Ereignisgruppe pausieren Ausgleich und Zerfall. Danach bedient eine umlaufende Liste einen begrenzten Teil der aktiven Verbindungen, mit der bisherigen gleichzeitigen Ausgleichsformel. Anschließend folgen Zerfall und Ruheprüfung. Die Uhr entscheidet nichts. Neue Ereignisplanung liegt innerhalb der gemessenen Portionen; Stadtaufbau, Zustandspuffer und leere Auftragshüllen werden getrennt angelegt.

**G:** Explosionen benötigen 1 bis 14 Schritte. Die drei Granaten brauchen in Reihenfolge Straße/Raum/Tür [60, 60, 60] Schritte; jede emittiert genau 60 m³ und 31.457.280 Raucheinheiten. Drei gleichzeitig eingereichte 30-m³-Explosionen an den drei alten Orten werden in Schritt 1, 2, 3 fertig. Ihr gemeinsamer Dichtedeckel hält. Explosionen in den fertigen Wolken brauchen [2, 4, 2] Schritte. Jeweils zwei unabhängig aufgebaute Zustände liefern gleiche Arbeit und Zustandsprüfsummen.

**B:** Höchstens drei Aufträge je Ereignis-Engine; der vierte wird vor Änderung abgewiesen. Fertige Daten bleiben Messhistorie, ohne dauerhafte Verwaltung oder portionierte Freigabe.

## 5. Aktive Arbeit und örtliches Restkonto

**A:** Ruheschwelle: höchstens 4 Mengeneinheiten Abweichung vom Hintergrund je Volumenanteil für Nebel/Rauch/Staub, 128 für den Gasmarker. Solche kleinen Abweichungen dürfen vorerst ruhen. Zusätzlich schlafen Teile mit vollständig im selben Schritt geprüftem Nullfluss, wenn kein Rauchzerfall mehr ansteht. Mit ausgeschalteter Mengenschwelle müssen geänderte Teile bis zu einem erneuten vollständigen Nachbarscan wach bleiben.

**B:** Schlaf setzt das Arbeitsfeld auf Hintergrund. Die Differenz bleibt als örtlicher Rest je Stoff. `value()` zählt sie für Dichte, Durchblick, Ereignisse und Bilanz mit; Wecken übernimmt sie vollständig. Kein globales Sammelkonto.

**A:** Die Mengenschwelle ist eine Näherung: kleine Reste bewegen und verdünnen sich im Schlaf nicht weiter. Bei hoher Last erhält ein aktiver Teil seltener einen Ausgleichs- und Zerfallsbesuch. Der alte Zerfall mit Nenner 4096 wird je Besuch gerechnet, ohne nachgeholte Schritte. Die zeitliche Entwicklung entspricht daher nicht mehr überall einem vollständigen alten Rasterlauf bei 60 Hz.

**G:** Aktiv ab Auftrag. Granaten laufen nach Entfaltung als Kontrollen weiter. „Wolke“: 30-m³-Explosion nach fertiger Granate plus zwei Sekunden. Örtliche Reste bleiben vorhanden; Arbeit und alle abweichenden Teile sind in Rohdaten und `aktive_luftteile.png` getrennt.

| Fall | 0,1 s | 1 s | 3 s | 10 s | 60 s | Maximum |
|---|---|---|---|---|---|---|
| Straße 4 | 144 | 371 | 597 | 699 | 0 | 717 |
| Straße 30 | 823 | 1.644 | 2.252 | 4.005 | 6.285 | 6.292 |
| Straße 250 | 2.513 | 6.837 | 8.890 | 12.820 | 17.746 | 21.075 |
| Raum 4 | 157 | 315 | 434 | 654 | 770 | 989 |
| Raum 30 | 823 | 1.534 | 1.955 | 2.405 | 3.821 | 3.879 |
| Raum 250 | 2.269 | 7.075 | 10.249 | 12.715 | 18.357 | 20.950 |
| Tür 4 | 164 | 375 | 629 | 819 | 0 | 832 |
| Tür 30 | 855 | 1.623 | 2.144 | 3.798 | 5.849 | 5.930 |
| Tür 250 | 2.726 | 6.909 | 8.789 | 10.548 | 15.335 | 16.589 |
| Granate Straße | 51 | 518 | 4.088 | 7.953 | 16.623 | 19.807 |
| Granate Raum | 58 | 683 | 3.048 | 5.989 | 9.693 | 10.589 |
| Granate Tür | 60 | 582 | 3.997 | 7.413 | 13.086 | 13.896 |
| Wolke Straße | 4.098 | 4.934 | 6.243 | 9.518 | 17.387 | 20.247 |
| Wolke Raum | 2.950 | 3.771 | 4.927 | 7.146 | 10.745 | 11.778 |
| Wolke Tür | 4.037 | 4.818 | 6.012 | 8.370 | 14.454 | 14.523 |
| Drei × 30 | 1.928 | 3.753 | 4.800 | 7.699 | 12.356 | 13.969 |

## 6. Durchblick, Bilanz und Wiederholung

**A:** Wie Luftraster 3: integrierte Rauchdichte auf derselben freien 2-m-Linie durch den Ereignisort entlang Z, 16 Prüfpositionen. Angegeben ist die verbleibende Linienmenge gegenüber der gleichzeitig weiterlaufenden Wolke ohne Explosion. Keine optisch kalibrierte Transparenz.

**G:** Zuerst ab Einreichen des Auftrags, also einschließlich seiner Verzögerung:

| Wolke | 0,1 s | 1 s | 3 s | 10 s |
|---|---|---|---|---|
| Straße | 0,00 % | 9,99 % | 42,99 % | 73,75 % |
| Raum | 0,00 % | 3,01 % | 20,80 % | 41,76 % |
| Tür | 0,00 % | 7,44 % | 39,44 % | 74,44 % |

**G:** Für den Vergleich mit dem früher sofort fertigen Ereignis zusätzlich ab Auftragsende, weiterhin gegen den gleichzeitigen Kontrollzustand:

| Wolke, ab Auftragsende | 0,1 s | 1 s | 3 s | 10 s |
|---|---|---|---|---|
| Straße | 0,01 % | 11,25 % | 43,16 % | 73,64 % |
| Raum | 0,00 % | 3,65 % | 21,21 % | 41,85 % |
| Tür | 0,00 % | 7,89 % | 39,60 % | 74,44 % |

**G:** Bilanzfehler 0: `Anfang + eingespeist = Menge im Arbeitsfeld + örtliche Reste + ausgedünnt`. Die neun Grundfälle behalten je 3.849.089.664 Einheiten Nebel und Rauch. Explosionsgas wird exakt hinzugefügt. Jede Ereignisportion erhält eine vollständige Feldprüfung; danach alle 60 Schritte und am Ende. Die laufenden Konten werden in jedem Schritt geprüft.

**G:** 57.600 Schrittpaare mit gleichen Zustandsprüfsummen; Mengen, Reste, Arbeitsfelder und aktive Listen zusätzlich direkt verglichen. 16 Endzustandspaare bytegleich, SHA-256 in `summary.json`. Uhren sind ausgeschlossen; geprüft ist dieselbe native Bauart.

**G:** Neue Gegenproben: 19.200 Mengenvergleiche gegen den alten Ausgleich, weitere 240 gegen zu frühes Schlafen, exakte Teilfüllung, Wiederwecken, fehlende Kapazität ohne Änderung, gemeinsame Kappung bei drei Ereignissen und Eckenbeleg. Die unveränderten alten Referenzprogramme bestehen ebenfalls. Alte BFS-Formen und die konkrete 12:9-Randablagerung sind Sollwerte der ersetzten Regel; sie werden nicht als neue Endverteilung behauptet.

## 7. Native Kosten und Speicher

**B:** INTEL(R) XEON(R) PLATINUM 8573C, Linux, g++ 14.2.0, `-O3`, ein Thread; A/B abwechselnd. Zeit enthält Planung, laufende Allokationen und rollende Prüfsumme, ohne Feldprüfung, Vergleich, Auswertung und Dateien. Geteilter Rechner; Hostlast in `environment.json`, keine Zielgerätemessung.

**G:** Ø und Maximum über beide Wiederholungen; schlechteste Sekunde = größtes Mittel von 60 aufeinanderfolgenden Schritten eines einzelnen Laufs, ms je Schritt. Granatenwerte umfassen Entfaltung und Kontrollfortsetzung bis 60 s. Keine Spitze wurde entfernt.

| Fall | Kanten Ø / max. | ms Ø | ms max. | schlechteste Sekunde |
|---|---|---|---|---|
| Straße 4 | 916 / 4.171 | 0,043 | 8,468 | 0,328 |
| Straße 30 | 15.034 / 15.961 | 1,438 | 27,481 | 2,376 |
| Straße 250 | 14.298 / 15.980 | 2,345 | 95,721 | 4,923 |
| Raum 4 | 4.377 / 5.297 | 0,189 | 3,954 | 0,325 |
| Raum 30 | 14.604 / 15.797 | 0,775 | 5,840 | 1,012 |
| Raum 250 | 14.171 / 15.784 | 2,156 | 309,187 | 11,294 |
| Tür 4 | 2.021 / 4.598 | 0,106 | 8,529 | 0,520 |
| Tür 30 | 15.010 / 15.825 | 1,144 | 92,954 | 2,859 |
| Tür 250 | 14.522 / 15.875 | 1,941 | 107,122 | 6,988 |
| Granate Straße | 14.577 / 15.967 | 1,757 | 81,092 | 3,310 |
| Granate Raum | 14.914 / 15.790 | 2,143 | 324,371 | 15,698 |
| Granate Tür | 14.836 / 15.816 | 2,581 | 359,858 | 18,706 |
| Wolke Straße | 14.795 / 15.893 | 1,766 | 31,217 | 2,605 |
| Wolke Raum | 15.205 / 15.731 | 2,289 | 324,402 | 14,564 |
| Wolke Tür | 15.112 / 15.778 | 2,466 | 242,794 | 15,522 |
| Drei × 30 | 14.729 / 15.683 | 1,609 | 43,545 | 2,945 |

**G:** Höchstens 15.980 tatsächliche Verbindungsbesuche und 30.000 gebuchte Arbeitseinheiten je Schritt. Geometrie: 104,86 MiB reservierte Nutzdaten. Ein Simulationszustand: 80,98 MiB. Ereignisnutzdaten maximal 0,60 MiB, im Wolkenfall Granate plus Explosion; Baum-/Allocator-Verwaltung nicht enthalten. Gemessener Prozesshöchststand: 437,57 MiB RSS, einschließlich Wiederholungs- und Kontrollzuständen. Diese Größen sind keine sparsame WASM-Auslegung.

## 8. Lieferung und Quellen

**B:** ZIP enthält Quelltext, Originalstadt, Gegenproben, Rohdaten, Auswertung und Anleitung. Wiederholen: `bash run.sh`. Große vollständige Zustände werden dabei neu erzeugt; geliefert werden ihre Prüfsummen. `MANIFEST.json` bindet alle enthaltenen Dateien.

**B:** [Q1] [STAND, 9d88bb5f](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5ff48ef24d61619cd8dd5a1711b6a7dfe1/docs/hestia/engine-v2/STAND.md), E9 und Planerauswertung. [Q2] [Luftraster 3, 105efb7e](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/105efb7e8c016d30890e9f57565acb812af82886/Luftraster_Explosion), Belegung, Code, alter Bericht und Mengenvertrag. Eigene Belege: `results/summary.json`, CSVs und `tests/`.

## Nicht gemacht

**B:** Kein Engine-/WASM-/WebGPU-Einbau oder Gerätevergleich. Keine physikalische Druck-/Wärme-/Strömungsrechnung, kein Wandbruch, Wind oder optische Sichtweite. Keine Speicheroptimierung oder dauerhafte Auftragsverwaltung. Keine Prüfung beliebig großer 64-Bit-Mengen. Keine unveränderte Zerfallszeit unter Last, kein weiterer Zerfall schlafender Reste. Große Fälle ruhen nach 60 s noch nicht vollständig. Ursachen der Zeitspitzen nicht getrennt gemessen; keine 60-Hz-Freigabe.
