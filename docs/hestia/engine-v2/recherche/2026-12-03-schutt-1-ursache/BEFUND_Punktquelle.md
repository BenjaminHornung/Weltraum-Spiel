# BEFUND Schuttschicht (hestia-core), Punktquelle, nativ

Stand: eigene Messung am Quelltext-Kopie `.../scratchpad/sch1k/engine/hestia-core` (nur Messzähler, kein Verhaltenseingriff).
Zeilenangaben (`ground.rs:NNN`, `rubble.rs:NNN`) beziehen sich auf die UNVERÄNDERTE Fassung (Kopien in `orig/`).

## 0. Methode und Gültigkeit

- `RubbleProbe` ist wasm-only (`lib.rs: #[cfg(target_arch="wasm32")] mod rubble_probe`). Ich habe die Schleife nativ nachgebaut (`src/diag_schutt.rs`, `run_point_source`): gleiche Konstanten (Start `[0.0625, 5, 0.0625]` m, v=0, DT=1/60, 60 Einspeiseschritte, Boden y=0, Budget 6000, `rubble.advance(...)` ohne Weltschritt).
- Einspeisung: je Schritt 166/167 Zellen = 3 Pakete (64+64+38/39) -> 180 Startpakete (nicht 157).
- Messzähler/Zeit-Timer nur unter `#[cfg(test)]`. Verhaltensgleichheit geprüft: Zustands-Hash, Schrittzahl und Einheitensumme sind mit der unveränderten Fassung identisch (2.500 und 10.000 Zellen, Budget 6000 und unbegrenzt; `hash_instrumented.txt` = `hash_pristine.txt`).
- Zell-Identität (für "je Zelle"-Zahlen): Zähler-Id wird an `Cargo` (nur Test-Build) und `Ground` gehängt, über Ablage, Sprung und Fall weitergereicht ("Lineage").
- Zeiten: Rechner dieser Sitzung, nativ release (LTO). Messoverhead: Bucket-Timer ca. +3 % (1179 vs 1141 ms); Zählmodus (Lineage-Hashmaps) deutlich mehr (ca. 1.2 s für 10k). "Saubere" Zeiten stammen aus Läufen ohne Zähler.

### Abweichung zum Herstellerbericht (wichtig)
Ich reproduziere NICHT die Herstellerzahlen:

| Größe | Hersteller | eigene Messung |
|---|---|---|
| 10.000 Zellen: Schritte bis Ruhe | letzte Landung + 499 | 892 Schritte gesamt; letzte Quell-Landung (Mehrzellpaket) Schritt 72, letzte Landung irgendeines (Ein-Zellen-)Pakets = Ruhe-Schritt 892 |
| 10.000 Zellen: Zeit nativ | 512 ms | 1098-1148 ms (unveränderte Fassung 1098, Messbau mit Zählern aus 1141-1148; Rechner vermutlich ca. 2,2x langsamer, Schrittzahl unterscheidet sich aber ebenfalls) |
| 80.000 Zellen nach 2600 Schritten | 45.664 Zellen in 13.607 Paketen | 46.836 Zellen in Paketen, 33.164 lose, `packet_count()` = 5.413, Boden noch aktiv (11.489 aktive Zellen) |

Gleiche Größenordnung/Richtung, aber nicht gleiche Zahlen: Kopie und Bericht stammen wahrscheinlich nicht vom selben Stand oder "Landung/Ruhe/Paketzahl" sind anders definiert. Alle Aussagen unten gelten für diese Kopie.

## 1. Arbeitseinheiten je am Ende abgelegter Zelle (10.000 Zellen)

Budget 6000 (Standard) - 892 Schritte, 4.623.697 Einheiten = **462,4 Einheiten/Zelle**:

| Arbeitsart | Einheiten | je Zelle | Anteil | echte Zeit (ms, 1179 gesamt) |
|---|---:|---:|---:|---:|
| Flug (1 Einheit je Paket-Pop und Schritt; inkl. Sweep-Fortsetzung) | 814.614 | 81,5 | 17,6 % | 161 (davon Direktablage 25) |
| Direktablage bei Treffer (`try_place_supported`) | 104.424 | 10,4 | 2,3 % | (in Flug enthalten) |
| Ablagesuche: Startplatz frei | 447 | 0,04 | 0,0 % | zusammen 422 |
| Ablagesuche: Edit-Prüfungen (8 Änderungen/Einheit) | 510.586 | 51,1 | 11,0 % | |
| Ablagesuche: BFS-Zellbesuche | 1.524.193 | 152,4 | 33,0 % | |
| Ground: Pop aus `active` (Wecken) | 415.535 | 41,6 | 9,0 % | 31 (Pop+Stützprüfung) |
| Ground: Rutsch-Probeneinheiten (4 Proben/Einheit) | 1.253.898 | 125,4 | 27,1 % | 181 (Probenschleife) |
| (Ground: Sprung remove+insert+Wecken) | in Einheiten oben | | | 152 |
| (Ground: Fall = remove + neues Paket) | 1 Einheit je Fall in Pops | | | 220 |
| Sonstiges | 0 | 0 | 0 % | (Rest 0) |

Die Zähler summieren exakt auf die Rückgabe von `advance` (Rest = 0).
Zeit je Art: Ablagesuche 36 %, Ground 50 % (Probenschleife 15 %, Sprung 13 %, Fall 19 %, Pop 3 %), Flug 14 %. Ein Fall kostet 1 Einheit, aber ca. 2,1 us (Hash, `BTreeMap` `FlightCells`, `PacketQueue`-Digest), ein Sprung 2,2 us: das Budget unterschätzt diese Arten (ca. 0,2 us/Einheit sonst).

Zuordnung nach Ursache (Schätzung, Suche anteilig nach Ablagen verteilt): 91 % aller Ablagen sind Wieder-Ablagen (104.276 von 114.276). Dem Wieder-Fallen zurechenbar: Fall-Pops 0,10 Mio + Flug ca. 0,80 Mio + Direktablage 0,10 Mio + 0,91 x Suche (1,86 Mio) = ca. 2,9 Mio = **ca. 62 %**. Eigentliches Rutschen (Pops + Proben der Slides): 1,57 Mio = **ca. 34 %**. Erstflug/Erstablage der 10.000 Zellen: wenige %.

Ohne Budgetgrenze (gleicher Lauf, 191 Schritte, 553 ms): 2.733.995 Einheiten = **273,4/Zelle**: Flug 11,4 (4,2 %), Direktablage 1,5, Suche 10,0 (3,7 %), Ground-Pops 49,9 (18,2 %), Rutschproben 200,7 (73,4 %). Dort dominiert das Rutschen/Wecken.

Größenverlauf Einheiten/Zelle: Budget 6000 | unbegrenzt:
2.500: 152 | 152; 10.000: 462 | 273; 40.000: 3.172 (126.887.784 Einh., 21.206 Schritte) | 450 (18.013.362; 213 Schritte); 80.000 unbegrenzt: 587 (46.970.539; 215 Schritte).

## 2. Häufigkeiten je Zelle (Lineages, 10.000 Zellen, Budget 6000)

| | Mittel | Maximum |
|---|---:|---:|
| (a) abgelegt (inkl. erster Ablage) | 11,43 | 55 |
| (b) verschoben/gerutscht | 6,96 | 22 |
| (c) wieder zu Flugpaket (Fall) | 10,43 | 54 |

- 1.708 Zellen (17 %) fallen nie wieder, 5.771 Zellen (58 %) fallen 7x oder öfter.
- Gesamt: 114.276 Ablagen, 69.554 Sprünge, 104.276 Fälle.
- Flugpakete insgesamt: 180 Start + 104.276 Fall = **104.456** (Treffer 104.456). Ein-Zellen-Pakete: **99,8 %** aller Treffer (104.276); Rest 60 Pakete à 38/39 und 120 à 64.
- Größenverlauf: 2.500 Zellen: Ablagen 1,95 (max 9), Sprünge 4,21 (max 11), Fälle 0,95 (max 8), 97,5 % Ein-Zellen. 40.000: 12,54 (max 124), 12,29 (max 33), 11,54 (max 123), 99,9 % Ein-Zellen, 462.259 Pakete.
- Unbegrenzt (10.000): Ablagen 2,46 (max 17), Sprünge 6,39 (max 18), Fälle 1,46 (max 16).

Ursache der Fälle (Budget 6000, 10.000): nach Wegrutschen der Unterlage 97.850 (93,8 %), nach Ablage an freiem, nicht unterstütztem Platz 6.426 (6,2 %). Unbegrenzt: 11.081 vs 3.469.

## 3. Ablagesuche: besuchte Zellen

Besuche (BFS-Pops) je erfolgreicher Suchablage, inklusive Wiederholung nach Neustart:

| Zellen | Mittel | Maximum | Suchablagen | Neustarts durch Änderung in "gesehener" Menge | dabei verworfene gesehene Zellen |
|---:|---:|---:|---:|---:|---:|
| 2.500 | 2,5 | 76 | 3.695 | 3 | 521 |
| 10.000 | 30,8 | 59.504 | 49.455 | 2.540 (+91 Edit-Verlauf-Überlauf) | 1,7 Mio |
| 40.000 | 605,8 | 1.227.507 | 166.202 | 36.361 (+15.171) | 116,9 Mio |
| unbegrenzt 2.500 / 10.000 / 40.000 | 2,2 / 5,2 / 17,6 | 76 / 433 / 4.816 | | 0 | 0 |

Das wächst stark mit der Haufengröße und der Zeit (10.000, je 100 Schritte): Schritt 1-500: Mittel 5-10; 501-600: 182; 601-700: **2.985**; 701-800: 2.483; danach 461. Anteil BFS an den Einheiten: 16-40 % früh, 54-62 % im Ausklingen.

Warum: `DepositSearch::find` (`ground.rs:106-134`) geht durch freie UND lose Zellen (nur feste werden übersprungen, `ground.rs:119-121`). Ist der Ursprung unter Schutt begraben, wird ein 3D-Ball (Manhattan, ca. d^3) durchsucht, bis ein freier Platz gefunden ist (`ground.rs:129-130`). Jede Entfernung (jeder Sprung/Fall ruft `remove` -> `record_search_change`, `ground.rs:332`, `400-409`) in der gesehenen Menge verwirft die ganze Suche (`ground.rs:525-536`). Im 40.000er Lauf ab Schritt 5.001 (16.200 Schritte, keine Fälle mehr): 92 % aller Einheiten gehen in BFS, 12.513 Besuche und ca. 12.900 Einheiten je neu abgelegter Zelle (Wartepakete der 64-Zellen-Quelle).

## 4. Wo entsteht "wieder Fallen"

Beides, aber zu 94 % durch Rutschen (indirekt), zu 6 % durch Ablage an nicht unterstütztem Platz:

1. Ablage ohne Stützprüfung: `Ground::deposit` setzt eine freie Startzelle direkt (`ground.rs:506-510`) und `DepositSearch::find` liefert die erste freie Zelle ohne Prüfung der Unterlage (`ground.rs:129-130`, eingefügt `ground.rs:538-541`). Nur `try_place_supported` prüft Unterstützung (`ground.rs:482-487`, genutzt bei Treffer in `rubble.rs:147`). Gemessen: 19.792 Ablagen an freiem, nicht unterstütztem Platz (von 49.455 Suchablagen); 6.426 daraus resultierende Fälle.
2. Fall im `Ground::advance`: ein aus `active` gewecktes Element ohne Unterlage wird entfernt und als `GroundChange::Falling` gemeldet (`ground.rs:565-572`), `rubble.rs:283-293` macht daraus ein Ein-Zellen-Flugpaket (`Motion::new(center(cell), [0;3])`, Start in Ruhe).
3. Auslöser: der Sprung `remove(slide.source)` (`ground.rs:658`) ruft `opened` (`ground.rs:333`), das die Zelle direkt darüber weckt (`ground.rs:440`: `enqueue(cell.offset(1, 1))`). Liegt dort lose Zelle, hat sie keine Unterlage mehr -> Fall (97.850 von 104.276). Türme entstehen, weil Direktablage nur "unterstützt" (aufgesetzt auf die Spitze) möglich ist und das Rutschen mit 1/3 Budget hinterherhinkt (Gipfel der Quelle bei Schritt 72 ca. 38 Zellen, Endhaufen nur 17).
4. Ein aus ruhender Position startendes Ein-Zellen-Paket braucht pro Zellhöhe ca. 8-10 Schritte (Festkomma-g, 1 Pop/Schritt, `flight.rs`: bleibt `Advance::Flying` innerhalb einer Zelle), d.h. Latenz je Wiederfall ca. 8 Schritte und 7,8 Flugeinheiten (814.614 / 104.456).

## 5. Rutschen

- Ein Sprung je Arbeitsgang (Slide): `Ground::advance` (`ground.rs:547-662`) nimmt eine Zelle aus `active`, scannt `run=1` über 8 Richtungen (`DIRECTIONS`), nur wenn nichts gefunden: `run=2` (Zwei-Spalten-Weg mit `intermediate_open`, `ground.rs:665-679`). Die Probe läuft in der Nachbarspalte nach unten, bis Unterlage (`ground.rs:614-621`). Gewählt wird das Ziel mit größtem `rise^2 * (2/dist^2)` (`ground.rs:627-633`), dann `remove(source)`+`insert(to)` (`ground.rs:658-659`). Weg also 1 oder 2 Spalten waagerecht, beliebig tief.
- Kosten: 1 Einheit (Pop) + 1 Einheit je 4 Proben (`SLIDE_PROBES_PER_UNIT`, `ground.rs:14`, `584-596`). Slide mit Sprung: 4,66 Einheiten (324.221/69.554); stabile Prüfung (kein Sprung): 5,16 (1.238.884/239.976); unbegrenzt 4,32 bzw. 5,28. Verhältnis stabile Prüfungen : Sprung = 3,45 : 1.
- Wecken: je Sprung gelingen im Mittel 6,0 (unbegrenzt 7,8) neue `enqueue` (`opened`, `ground.rs:433-464`: 8 Richtungen x run 1..2 x Höhen, plus Diagonalzellen), jede kostet danach ca. 5 Einheiten Prüfung. **Einheiten je Sprung inkl. Weckprüfungen: 22,5 (Budget 6000), 39,0 (unbegrenzt).**
- Sprünge je Zelle vom Gipfel bis Ruhe (10.000): Mittel 6,96 (bei Zellen, die sich bewegen: 7,5; Median 7; P90 13; P99 17; Max 22; 7 % bewegen sich nie). Wächst mit der Haufengröße: 4,2 (2.500), 7,0 (10.000), 12,3 (40.000); unbegrenzt 6,4 / 9,2 (40.000) / 10,9 (80.000), also ca. N^(1/3) (Haufenradius).

## 6. Dieselbe Arbeit ohne Budgetgrenze

| Zellen | Budget 6000: Schritte / Einheiten / Zeit | unbegrenzt: Schritte / Einheiten / saubere Zeit | Faktor Einheiten |
|---:|---|---|---:|
| 2.500 | 163 / 379.738 / 71 ms | 153 / 380.627 / 75 ms | 1,0 |
| 10.000 | 892 / 4.623.697 / 1098-1148 ms | 191 / 2.733.995 / 553 ms | 1,69 |
| 40.000 | 21.206 / 126.887.784 / 33,6 s | 213 / 18.013.362 / 3,45 s | 7,0 |
| 80.000 | nach 2.600 Schritten nicht in Ruhe | 215 / 46.970.539 / (Zählmodus mit Timern 11,8 s) | |

Zeiten: beste von 3-5 Läufen, Zähler aus, Schwankung ca. +-5-10 %. Spitzenlast unbegrenzt (10.000): max. 85.757 Einheiten in einem Schritt, 96 Schritte über 6000.

Folgerung: "zu viel Arbeit" UND "Budget wirkt verstärkend". Auch bei unendlichem Budget braucht das Verfahren 273 Einheiten/Zelle (reine Gesamtarbeit 2,73 Mio / 6000 = mindestens 456 Schritte, Ziel 300 Schritte entspräche höchstens 180 Einheiten/Zelle). Die Budgetbegrenzung macht daraus 462 Einheiten/Zelle (x1,7 bei 10k, x7 bei 40k, ca. 2x Rechenzeit), weil ausgehungerter Boden Türme, Wiederfälle und Suchneustarts erzeugt. Die ungebremste Laufzeit von 191/213 Schritten ist reine Flug-/Fallphysik (Latenz), nicht Arbeit.

## 7. Dauerhaft wartende Pakete

Ja (gemessen mit `diag_enclosed`: 3-Zellen-Paket mit Ursprung in einem vollständig festen Block, 300 Schritte): 
- `DepositSearch::find` gibt `Enclosed` zurück, wenn die Frontier leer ist (`ground.rs:114-116`). `Ground::deposit` wertet nur `Found` aus und gibt sonst `None` (`ground.rs:538-544`).
- `advance_deposits` behandelt `None` als "weiter warten": `if share == before { share -= 1 }` (`rubble.rs:386-388`), `break` (`rubble.rs:389`), Paket wird wieder hinten eingereiht (`rubble.rs:398`).
- Folge: Paket bleibt für immer in `waiting`, kostet 1 Einheit je Schritt (gemessen: Schritt 1: 7 Einheiten, danach 1/Schritt, 300 Schritte = 306), `packet_count()` bleibt 1, `oldest_packet_wait_steps` wächst (299 nach 300 Schritten), Ruhe wird nie erreicht. Kein Timeout, kein Aufgeben, kein Ereignis (`RubbleChange` kennt keinen Verzicht), die Landespalte bleibt reserviert (`land`: `reserve_landing_column`, `rubble.rs:123-132`).
- Aufgelöst wird nur durch Änderung: `terrain_changed`/`remove` (`ground.rs:332`, `337-340`, `record_search_change` `400-409`) oder `invalidate_searches` (`ground.rs:391-398`, bei `fixed_added_batch`/`terrain_removed_blocks`) -> Neustart der Suche.
- In den Punktquellen-Läufen trat `Enclosed` nie auf (0 Ereignisse), da keine festen Zellen existieren. Die Nicht-Ruhe der Punktquelle ist also NICHT dieser Fall, sondern die teure Suche (Abschnitt 3). In Szenen mit Fest-Material (Viadukt, Kugelfall) ist er ein zusätzlicher möglicher Grund, den ich dort nicht gemessen habe.

## 8. Urteil

Die Hauptursache ist nicht das Budget, sondern das Verfahren "Zelle am Apex abstellen, dann Zelle für Zelle durch Wecken/Rutschen/Fallen sortieren": Zellen stapeln sich zu einem Turm (Direktablage nur aufgesetzt), jeder Sprung entzieht der Zelle darüber die Unterlage und macht sie zu einem Ein-Zellen-Flugpaket (10,4 Wiederfälle je Zelle, 99,8 % Ein-Zellen-Pakete, ca. 62 % der Arbeit), und jede Wieder-Ablage ohne freien Direktplatz startet eine 3D-Breitensuche durch den ganzen Schutt, die bei jeder Entfernung in ihrer Menge von vorn beginnt (bei 40.000 Zellen 79 % der Einheiten, ab Schritt 5.000 92 %). Selbst ohne Budgetgrenze kostet das Hop-für-Hop-Rutschen mit Wecken ca. 270 Einheiten/Zelle (7-11 Sprünge x 22-39 Einheiten), also mehr als die 180/Zelle, die das Ziel von 300 Schritten erlaubt. Die Gegenprobe (spaltenweise, nur Endplatz schreiben) braucht 0,1-0,2 us/Zelle statt ca. 110 us (Faktor ca. 900) bei vergleichbarer Flanke. Die kleinste Änderung mit größter Wirkung (aus Messung geschlossen, nicht umgesetzt): beim Treffer die Landung als deterministischen Bergab-Lauf über Nachbarspalten bis zur Endzelle berechnen und nur diese schreiben (kein Zwischen-`remove`/`insert`, damit kein Wecken, kein Unterlagenentzug, keine Wiederfälle, keine 3D-Suche für den Normalfall); die BFS bliebe nur als Fallback für Fest-/Eingeschlossen-Fälle.

## 9. Gegenprobe (außerhalb des Kerns, `diag_gegenprobe`)

N Zellen fallen nacheinander auf (0,0) einer ebenen Fläche; Zelle auf Spalte gesetzt, Lauf zur tiefsten der 8 Nachbarspalten; nur Endplatz geschrieben; flaches `Vec<i32>`, beste von 5 Läufen.
Regel A (Höhe inkl. Zelle minus Nachbar > 1, Endneigung <= 45 Grad, entspricht der Aufgabenformulierung) ist die Hauptvariante; Regel B (Höhe ohne Zelle minus Nachbar > 1) erzeugt 63 Grad und ist nur zum Vergleich.

| N | Regel / Tie-Break | Gesamtzeit | je Zelle | mittl. Weg (Sprünge) | max Weg | Nachbarlesungen/Zelle |
|---:|---|---:|---:|---:|---:|---:|
| 10.000 | A rotierend | 1,20 ms | 0,120 us | 10,06 | 19 | 88,5 |
| 10.000 | A fest | 1,09 ms | 0,109 us | 9,83 | 19 | 86,7 |
| 10.000 | B rotierend | 0,96 ms | 0,096 us | 7,78 | 15 | 70,3 |
| 80.000 | A rotierend | 17,7 ms | 0,221 us | 19,69 | 39 | 165,5 |
| 80.000 | A fest | 17,1 ms | 0,214 us | 19,64 | 39 | 165,1 |
| 80.000 | B rotierend | 14,5 ms | 0,181 us | 15,59 | 31 | 132,7 |

Flankenneigung (Regel A, rotierend): 10.000 Zellen: Gipfel 19 Zellen; Achsen +x/-x/+z/-z je 0,889 = 41,6 Grad; Diagonalen je 0,629 = 32,2 Grad (Fest: Achsen 45,0 Grad, Diagonalen 33,8-35,3 Grad). 80.000 Zellen: Gipfel 39; Achsen 45,0 Grad, Diagonalen 35,3 Grad (tan = 1/sqrt(2)).
Kern-Haufen zum Vergleich (Budget 6000, nach Ruhe, `kern_flanken.txt`): 10.000: Gipfel 17; Achsen 38,7-41,6 Grad, Diagonalen 35,3-38,5 Grad. 40.000: Gipfel 28; Achsen 37,4-41,4 Grad, Diagonalen 35,3 Grad. Die Spaltenvariante erreicht also eine vergleichbare Haufenform (Kern etwas flacher in der Spitze und stärker auf den Achsen verschieden).
Maßstab: spaltenweise 0,12-0,22 us/Zelle (Gesamt 1-18 ms) gegen Kern ca. 110-115 us/Zelle (10.000, 1098-1148 ms) bzw. 55 us/Zelle bei unbegrenztem Budget. Einschränkungen: ebene Fläche, ein Ursprung, keine festen Zellen, keine Körper, keine Pakete/Latenz, keine Stabilitäts-/Weckverträge, andere Tie-Break-Regeln als der Kern (Böschungsrundung, Zwei-Spalten-Sprung fehlen).

## 10. Gemessen vs. gelesen

Gemessen (eigener nativer Bau, Zahlen dieser Datei):
- alle Einheiten-, Ereignis-, Lineage-, Besuchs- und Reset-Zähler (Abschnitte 1-3, 5, 6) und die Zeit je Art (Bucket-Timer, Abschnitt 1);
- Schrittzahlen bis Ruhe, unbegrenzte Läufe, 80.000-Lauf (2.600 Schritte, budgetiert; ungebremst bis Ruhe);
- Eingeschlossenes Paket (Abschnitt 7, Test `diag_enclosed`);
- Gegenprobe und Kern-Flanken;
- Verhaltensgleichheit des Messbaus gegen die unveränderte Fassung (Hash).

Nur gelesen oder daraus geschlossen:
- Zeilenangaben und Mechanismen im Quelltext (Abschnitte 3-5, 7), insbesondere "BFS durch lose Zellen", "Neustart bei Änderung in `seen`";
- Zuordnung des Aufwands nach Ursache (62 % Wiederfallen) ist eine Schätzung (Suche anteilig nach Ablagen);
- "Turm" als Ursache der Wiederfälle: aus Gipfelhöhe (ca. 38 Zellen bei Schritt 72 abgeleitet aus Quell-Landung statt Endhöhe 17) und Zähler (94 % Fall nach Unterlagenentzug) geschlossen, Höhenprofil über die Zeit nicht direkt gemessen;
- die empfohlene Änderung (Abschnitt 8) ist nicht umgesetzt und ihre Wirkung nicht gemessen; nur die Gegenprobe (Abschnitt 9) liefert einen Maßstab;
- das Szenenverhalten für Viadukt/Kugelfall und die Herstellerzahlen (nicht reproduziert, siehe Abschnitt 0).

Dateien (alle unter `.../scratchpad/work/schutt1_diag/`): `BEFUND.md`, `report_*`, `series_*.csv` (Zeitreihen je Schritt), `gegenprobe.txt`, `kern_flanken.txt`, `hash_*.txt`, `instr/` (instrumentierte `rubble.rs`/`ground.rs`), `orig/` (unveränderte Kopien); Messcode: `sch1k/engine/hestia-core/src/diag_schutt.rs` (Test-Modul, `#[cfg(test)] mod diag_schutt;` in `lib.rs`) mit `#[cfg(test)]`-Hooks in `src/rubble.rs` und `src/rubble/ground.rs`.
