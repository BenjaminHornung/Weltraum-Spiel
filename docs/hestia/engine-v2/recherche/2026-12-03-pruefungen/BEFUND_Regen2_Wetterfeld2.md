# BEFUND Regen 2 und Wetterfeld 2 (Prüfung, 03.12.2026)

Eigene Skripte/Ausgaben: dieses Verzeichnis. Entpackt in in_c4x/regen2, in_c4x/wetter2 (unberührt), in_c4x/wetter2_run (Nachlauf).
Zeiten nur Größenordnung (4 Kerne, Last durch andere Aufgaben; Xeon 2,3 GHz, g++ 13.3 statt EPYC/g++ 14.2 im Bericht).

## REGEN 2

| Auftragspunkt | Urteil | Beleg |
|---|---|---|
| 1 Wandtreffer gleichmäßig, Menge gleich, Bild vorher/nachher | erfüllt | wall.csv selbst summiert: q=4 alt 3072 (nur 8 Lagen à 32), neu 3072 (alle 32 Lagen à 8); Bild gesehen, stimmt. Eigene Probe: Wand mittig und am Szenenrand, je Lage exakt gleich. |
| 2 Drei Neigungen × 8 Richtungen, Kosten | erfüllt mit Einschränkung | 24 Kombinationen selbst gelaufen, Arbeitszahlen identisch zum Bericht (z. B. 1:4 achsparallel 159,0 Mio Einheiten/4855 Schritte; diagonal 1:4 1.014 Mio/30.950). Neigung diagonal real √2/q (Bericht sagt es selbst). Nur q=1,2,4 diagonal (siehe Zusatzprobe 1). |
| 3 Winddrehung/80.000 Zellen in Portionen ≤1 ms; Wechseldauer | teilweise | Örtliche Regenänderung (17.536 und 80.000 Zellen): max. Portion 0,13/0,14 ms (selbst), Gesamt 4,7 / 9,9 ms. Vollständiger Windwechsel W1:4→NW1:4: 123.797 Schritte = 2.063 s Weltzeit (Rechnung stimmt: 1.014 Mio Einheiten / 8192). Schritte über 1 ms bei mir: 15 (max 4,95 ms); Bericht 20/3. Grenze nicht bestanden, wie der Bericht selbst sagt. |
| 4 Muldenindex örtlich, bytegleich zum Neuaufbau | erfüllt | selbst: byte_equal_full_reference true (Dach 11→10, 80k 11→9), Portionen 308/1404, max 0,03/0,06 ms. Eigene Zufallsproben bei Regen-Teilneubau: 75/75 gleich (siehe unten). |
| 5 Nässe über Abriss, Wasser an Fläche darunter | erfüllt | 12.058 Bilanzzeilen selbst nachgerechnet: Rest 0 in jeder Zeile; Transfers 578.426.840 = 201.325.112 Film + 377.101.728 Überlauf + 0 Rand, jede Zeile stimmt. |
| 6 Bilanz je Schritt, zwei Läufe bytegleich, Zeit, Speicher | erfüllt (Zeit: Ziel verfehlt) | Eigener Gesamtlauf: all_equal true, 27 Dateien, 302.048.213 Byte (= Bericht); die 20 mitgelieferten deterministischen Dateien sind gleich zu meinem Nachlauf. Speicher: Regen 94,8 MiB (Bericht 92,8), Mulden 300,4 MiB (Bericht 299,0). |

### Nachgerechnet: Bericht gegen eigene Messung
- Arbeit je Kombination: identisch (Bericht und Messung, deterministisch).
- Zeit 24 Kombinationen: W/N/E/S 1:4 mein 423-466 ms (Bericht 440-616), diagonal 1:4 mein 2.576-2.860 ms (Bericht 3.039-3.573), 1:2 diagonal 1.035-1.083 (Bericht 1.346-1.577), senkrecht 81-84 (85-147). Meine Werte 10-30 % niedriger, gleiche Größenordnung.
- Mulden lokal: Dach mein 1,9 ms, 80k mein 8,4 ms. Bericht 18,5-20,2 und 88,7-94,8 ms. ABWEICHUNG Faktor 10, ungeklärt. Vollneubau bei mir 226-235 ms (Bericht 249-286): also lokal ist bei mir etwa 25- bis 120-mal billiger als Neuaufbau, laut Bericht nur 3- bis 14-mal.
- Nässe: mein Gesamt 11,07 s (Bericht 12,7/14,1), größter Schritt 9,96 ms (Bericht 17,9/19,3), schlechtestes 60er-Fenster 1,8 ms/Schritt (Bericht 2,0/2,2). Mittel pro Schritt 0,92 ms. Liegt an der Grenze; Bericht: nicht erfüllt, bestätigt.
- Örtliche Regenarbeit: 2,64 Mio Einheiten (17.536 Zellen) und 4,56 Mio (80.000) gegen 159,4 Mio Vollaufbau = 1,7 % bzw. 2,9 %; je Zelle 0,27 bzw. 0,12 µs (STAND erste Runde: 0,1-0,2 µs).

### Zusatzproben (selbst: r_probe.cpp, Ausgabe r_probe_out.txt)
1. Andere Neigung: q=3, q=5 werfen "phase weights do not sum to 32", ebenso diagonal q=8,16,32; geht nur q=1,2,4 diagonal und q=1,2,4,8,16,32 achsparallel (Gewicht 32/q bzw. 32/q² muss ganzzahlig sein). q=1 (1:1) und achsparallel 1:8..1:32 sind gleichmäßig. "Beliebige Neigung" ist nicht geliefert.
2. Wand an der Blockgrenze (x=0 und x=23 der Szene), q=2,4, achs und diagonal: jede der 32 Lagen gleich (192 bzw. 96 je Lage).
3. Verteilte Arbeit/Änderung: 75 Reihen × 30 zufällige Änderungsrunden (Zellen setzen/entfernen, ganze Plattenzeilen als Dach), q=0,1,2,4, alle Richtungen, Portion 7 bzw. 512 Einheiten: Ergebnis immer gleich Neuaufbau, alte Karte bis zum Tausch unverändert. Änderung WÄHREND eines laufenden Auftrags ist nicht vorgesehen (ein Auftrag zur Zeit, Bericht sagt es), also nicht prüfbar.
4. Spitzen über 1 ms: Bei jedem Schritt höchstens 32.768 bzw. 8.192 Einheiten (Arbeit bleibt fest), meine CPU-Zeit-Spitze im Windwechsel 0,14 ms gegen Wanduhr 4,95 ms. Spitzen sind also dort vermutlich Störungen des Rechners; Beweis fehlt (in einer anderen Kombination zeigt auch meine CPU-Zeit 2,9 ms). Ursache ungeklärt, wie im Bericht.

### Mängel (bleiben)
- Windwechsel 34 Min bis 8,6 Min Weltzeit (je nach Neigung/Richtung 15 s bis 516 s; mit 8192er Portion 2.063 s). Portion könnte laut meiner Messung (~2,7 ns/Einheit) ~300.000 Einheiten je Schritt verkraften, wurde aber klein gewählt, ohne es zu prüfen.
- Nässetakt ~1 ms im Mittel, Spitzen mehrfach darüber. Mulden 256 MiB dicht (Doppelpuffer). Ladekosten (Puffer, Metadaten 46-56 ms) außerhalb.
- Diagonale Neigung stärker als achsparallele; nur q=1,2,4; kein gemeinsamer Takt der drei Bausteine; keine Änderung während laufendem Auftrag.

### Urteil Regen 2
Übernehmen: Vierstrahl-Teilung (Gewicht 8 je Strahl), Dreiecksteilung diagonal, örtliche Teilaktualisierung mit "dirty rays" (Arbeit 1,7-2,9 % des Neuaufbaus, byte-gleich), feste Portionen mit Puffertausch, Wassereinheit 1/32 µl, Abrisswasser nach unten mit Nullbilanz. Nicht übernehmen als erfüllt: die 1-ms-Grenze für Windwechsel und Nässetakt. Die Zahlen des Berichts sind bis auf die Muldenzeit (Faktor 10) bei mir reproduziert.

### Selbst gemessen / nur gelesen
Gemessen: kompletter Rerun (4 Programme, 2 Läufe), Bytevergleich, Zeiten, Bilanz 12.058 Zeilen, Transfers, Wandsummen, Zusatzproben 1-3. Nur gelesen: phasen_beweis.txt (nicht nachvollzogen), Bericht-Abschnitte zu Geometrierevision, "13.184 Prüfungen" (nur aus selftests.json bestätigt: mein Lauf gibt 13184 Assertions), Rust/Browser-Aussagen.

## WETTERFELD 2

| Auftragspunkt | Urteil | Beleg |
|---|---|---|
| 1 Klimaprofile, 20 Startwerte × 30 Tage, Tabelle | erfüllt | run_climate evaluate selbst: CSV und JSON bytegleich zur Lieferung (SHA d97aa488...). Gemäßigt 10,43 % / 2,893 mm/Tag; trocken 0,39 % / 0,118; feucht 25,69 % / 11,39. Alle 60 Reihen im Zielband. |
| 2 runde/ovale Eingriffe, weicher Rand, Drift | erfüllt | Eigene Probe: Kreis Halbwertradius in 360 Richtungen exakt gleich (37.000 cm), monoton, 0 am Rand, innen voll, größter Sprung 84/65536 je 25 cm; Oval 3:4:5: 0 Punkte mit >2 % Gewicht am Rand; Drift nach 1 h (1.080.000; 324.000 cm) wie behauptet; Mindestrandbreite 250 m wird erzwungen. |
| 3 Rauschen ohne Blöcke, Karten | teilweise | Bild 01 gesehen: großräumige v1-Blockzüge weg. Aber eigene Messung: Knick (zweite Differenz) auf den 250-m-Gitterlinien ist ~10× größer (6,8 gegen ~0,65), die Regenkarten zeigen weiter Stufen an der 250-m-Zellgrenze. Bericht gibt das teils zu. |
| 4 Windrichtung bei Flaute | erfüllt | Zuwachs bis 25 cm/s exakt 0, 26 cm/s 34/65536, ab 100 cm/s voll; größter Sprung 32767→655 (Bericht), nicht erneut rund getestet. |
| 5 Außenwerte 64-m-Kern | erfüllt (nur Python) | boundary_values/core_boundary vorhanden, in C++-Gegenrechnung enthalten; Zeitreihenbild nicht eigens geprüft. |
| 6 reine Funktion, 2 Läufe, C++ bitgleich | erfüllt | crosscheck_native selbst: identical true, 19.991 Fälle, 174.345 Werte, 10.070 Zellen / 140.980 Byte (= Bericht). 19 Unit-Tests ok. Zwei-Prozess-Replay: siehe unten. Eigene Probe: 3000 Punkte × 3 Profile mit 4 Befehlen: einzeln in zufälliger Reihenfolge, in Stücken, mit gemischtem Befehlslog und Neustart aus Checkpoint: alles bitgleich; spätes Einfügen eines Befehls ändert die Vergangenheit nicht. |

### Zusatzproben Klima (selbst: w_extra1.py, andere Startwerte, 30 neue, 60 Tage)
| Ort / Profil | Regenzeit % (Mittel, min-max) | mm/Tag | längste Trockenzeit (h) | Regenereignisse/Tag |
|---|---|---|---|---|
| (0,0) gemäßigt | 9,89 (8,8-10,7) | 2,97 | 14,9 (9,6-24,1) | 10,4 |
| (0,0) trocken | 0,38 (0,23-0,61) | 0,157 | 143 (96-239) | 0,74 |
| (0,0) feucht | 24,99 (23,8-26,3) | 11,39 | 6,6 | 19,7 |
| (5,3 km,-3,1 km) gemäßigt | 9,53 | 2,99 | 14,7 | 10,2 |
| (5,3 km,-3,1 km) trocken | 0,39 | 0,160 | 153 | 0,75 |
| (5,3 km,-3,1 km) feucht | 24,35 | 11,40 | 6,4 | 19,5 |
Regenzeit hier nach Minutenstützen (Näherung; Bericht nennt bis 0,66 Punkte Abweichung). Mittelwerte tragen also auf neue Startwerte und einen anderen Ort: Ziele eingehalten.

### Glaubwürdigkeit der Klimawerte
Mengen und Regenanteil: Ziele erreicht; gemäßigt 2,9 mm/Tag und ~10 % passt zu "rund 2 mm, 5-10 %" (obere Kante). Feucht 11 mm/Tag, 25 % plausibel Tropen. Trocken 0,12 mm/Tag (~43 mm/Jahr) plausibel Wüste.
ABER die Zeitstruktur ist nicht glaubwürdig: gemäßigt hat etwa 10 Regenereignisse je Tag und nie eine Trockenzeit über ~1 Tag (längste in 60 Tagen 15 h im Mittel, Maximum 24 h); feucht längste Pause 6,6 h. Wirkliche gemäßigte Klimate haben mehrtägige Trockenphasen und Regentage in Gruppen. Ursache (gelesen im Code): Felder werden mit 3 m/s über den Ort geschoben, 8-km-Muster ziehen in ~45 min vorbei. Als "Schauer-Rauschen" brauchbar, als Wetterlage nicht. Trocken: ~0,75 Ereignisse/Tag, längste Trockenzeit nur ~6 Tage in 60 Tagen. Gewitter/Nebel: 2,6 %/13,6 % (gemäßigt) Gewitter-/Nebelzeit nur aus Bericht-Tabelle bestätigt (meine Neuberechnung der CSV gleich: 2,616 / 13,558). Nebel 13,6 % der Zeit in gemäßigtem Klima ist hoch (auf Auswerteschwelle β≥0,001/m).

### Mängel
- Keine mehrtägigen Wetterlagen / Trockenphasen (siehe oben); ein Ort (Ursprung) für die Abnahme, Nebelwert für trocken auf bekannten Startwerten nachgezogen (Bericht gibt es zu).
- Kinken an 250-m-Gitter bleiben; Rausch-"vorher/nachher" nur 4 Karten.
- Eingriffe brauchen ≥250 m Randbreite (Validator wirft sonst Fehler; kein Mangel, aber Grenze). Windrichtung bei Flaute ist Anzeigegewicht, nicht Richtung.
- C++ deckt nur endliche Fallmenge, nicht JSON-Lader/Kernrand-Geometrie.

### Urteil Wetterfeld 2
Übernehmen: Profile als Teil der Modellversion, Parameter (T, G, Wolkenversatz, Nebel/Gewitter-Fenster), Regelform Rate = min(⌊e²·G/10⁶⌋, 60000), gedrehte Ellipse mit glattem Rand und Driftbit, Flauten-Gewichtung, Rauschmischung 3:1, reine Funktion (Zustand 620 B für 2 Befehle), Python/C++ bitgleich. Nicht übernehmen: Profile als abgeschlossen für "echtes" Wetter (fehlende Langzeitstruktur), Blockfreiheit als bewiesen.

### Selbst gemessen / nur gelesen
Gemessen: evaluate (Tabelle), 19 Tests, C++-Gegenrechnung, Eigenproben (Reihenfolge, Eingriffe, Flaute, 30 neue Startwerte, Kinken, Korrelation), Bilder 01 und 03 angesehen. Nur gelesen: Nebel-Kalibrierablauf, Bilder 02/04/05, Kernrand-Zeitreihe, Zeiten.

## Nachtrag Wetterfeld: Replay selbst wiederholt
run_replay.py selbst gelaufen (zwei getrennte Prozesse, 37,6 s und 41,9 s): identical true, 442.515.117 Byte, SHA-256 4e25801a...30022 = Bericht. Damit sind Punkt 6 (zwei Läufe) und die Bericht-Prüfsumme gemessen bestätigt.
