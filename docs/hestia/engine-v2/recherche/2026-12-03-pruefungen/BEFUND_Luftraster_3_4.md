# BEFUND Luftraster 3 und 4 (Prüfung, 03.12.2026, Rechner 4 Kerne, geteilt, g++ 14 -O3)
Skripte/Ausgaben: .../work/c4_luftraster/{e,w}/ , e_analyze.py, e_sight.py, regions.py, e/probe_z.cpp

## Luftraster 3 · Explosion und Rauchgranate
| Auftragspunkt | Urteil | Beleg |
|---|---|---|
| 1 Gasvolumen 4/30/250 m3 verdrängt Rauch+Nebel durch Öffnungen, exakt erhalten, Loch läuft zu | erfüllt (Modell) | Verdrängung nur über Graphkanten (displacement.hpp); Bilanz 0 Fehler, eigener Lauf; Hashes aller 9+3 Läufe = geliefert |
| 2 Radius, Zeit 90 % im Freien/Raum/Tür | erfüllt, mit Vorbehalt | Tabelle unten, alle 9 Zeilen nachgerechnet identisch; Radius ist Kugeläquivalent, Loch ist eine Raute (Bild), "Weite" bis 8,2 m |
| 3 Granate 60 m3 in ~1 s, füllt Räume, um Ecken, endet an Wänden | erfüllt (als Regel, nicht als Strömung) | 60 Schritte x 512 Anteile; Wolke = Abstandsfront über Graph; Rauchmenge 31.457.280 je Ort. Die 1 s ist eingestellt, nicht berechnet |
| 4 Explosion in fertiger Wolke, Schnitte 0,1/1/3/10 s | erfüllt | Sichtlinien-Anteil selbst nachgerechnet: Straße 0,03/39,09/78,18/95,21 %, Raum 0,00/10,15/58,49/84,29 %, Tür 0,01/35,90/78,55/96,08 % (= Bericht) |
| 5 Bilanz, zwei Läufe bitgleich, Zeit je Schritt, aktive Teile | Bilanz+Bitgleich erfüllt; Zeit NICHT im 16,7-ms-Budget | siehe unten |

Nachgerechnet (Bericht = eigene Messung): Loch m3 / t90 Bereich s:
Straße 4: 3,06/0,80 = gleich; 30: 24,94/2,75 = gleich; 250: 272,60/9,42 = gleich; Raum 4: 2,66/0,92; 30: 27,79/10,13; 250: 237,45/118,88 (Quelle >180 s, nicht erreicht); Tür 4: 2,67/1,00; 30: 31,80/2,33; 250: 227,86/10,85. Alle gleich. Endhash aller Läufe und der 180-s-Raumlauf gleich dem gelieferten.
Zeit je Schritt (Mittel / schlechteste Sekunde / max ms), Bericht gegen mein Lauf (3 Läufe parallel): Straße 30: 5,12/9,43/69,7 gegen 6,07/20,8/57,6; Raum 30: 1,61/3,77/74,8 gegen 1,65/2,90/17,6; Raum 250: 7,66/17,52/290 gegen 8,25/20,0/61; Tür 250: 4,54/8,23/174 gegen 2,99/4,03/21,5. Größenordnung stimmt; die Spitzen (Bericht bis 290 ms) habe ich nicht reproduziert, mein Maximum ist 3-5x kleiner (Rauschen/Ereignisschritt). Arbeit: 23.000-428.000 Kantenbesuche je Schritt, 27-43 ns je Kante; aktive Teile im Mittel 8.000-92.000, Spitze 145.000. Ereignisschritt (Tick 0) bei mir 4-40 ms.
Zusatzproben (selbst, probe_z.cpp):
- Drei Ereignisse gleichzeitig (3x30 m3 an drei Orten) + 600 Schritte: zwei Läufe bitgleich, Nebel exakt 3.849.089.664 (unverändert), Gas exakt 90 m3, kein Fehler.
- Granate (Raum, Dichte 1024) dann 250-m3-Explosion im selben Raum: kein Überlauf, höchste Dichte 35.105 je Anteil (34x), sechs Wiederholungen ohne Fehler. Größte Menge in einem Teil 1,19 Mio, weit unter u32.
- Wo landet der verdrängte Rauch (30 m3 Freie): 1.966.080 Einheiten (=30*512*128 exakt) landen in nur 157 Teilen der Randschale, bis 9,6-fache Dichte; nach 1 s noch 1,12-fach. Die "Verdrängung" ist also eine sofortige Stapelung an der Lochkante, keine Welle.
- 100.000 m3 im Raum: ausdrücklich abgewiesen, Zustand unverändert.
Mängel: (1) Raute statt Kugel (6 Nachbarn), Loch wird bei Tür/Raum 250 m3 ein Diamant außerhalb des Hauses. (2) Randverdichtung bis 1893-fach (Tür 250 m3, Bericht), Zahlenüberlauf nur durch Zufall fern. (3) Zulaufzeit (bis 119 s) ist Durchsatz der Ausgleichsregel an der Tür, nicht Physik. (4) Aktive Menge schrumpft ohne Zerfall nie (Nebel): dauernd 5-8 ms/Schritt bei großen Ereignissen; Schwelle/Ruhezone fehlt. (5) Ereignisarbeit ungeteilt (8-92 ms in einem Schritt). (6) 90-%-Maß ist "Defizit <= 10 % der Referenzmenge" (nicht 10 % des Anfangsdefizits); bei Anfangsdefizit 0,92-1,0 praktisch gleich. (7) Gerätevergleich/WASM fehlt. (8) Die 1 s der Granate ist festgelegt; Durchfluss durch Tür nicht begrenzt.
Urteil: Übernehmbar: Regel "Gasvolumen als ganzzahliges Konto, Verdrängung entlang echter Kanten, danach nur noch normaler Ausgleich", Mengenkonten, Abstandsfront für Granate. Nicht: Randstapelung, Rauten, Zeitverhalten, Zahlen als Physik.

## Luftraster 4 · Windkarte
| Punkt | Urteil | Beleg |
|---|---|---|
| 1 Karte mit fester Portion je Schritt, Drehung in wenigen s, <=1 ms | erfüllt für die Drehung | Drehung fertig nach 119 Schritten (1,98 s) = gleich; mein Lauf Mittel 0,048 ms, Max 0,205 ms (Bericht 0,024-0,030 / 0,233). ABER die Karte ist ein vorab 45 s lang gebackenes Potential (4096 Durchläufe); Drehung = Umrechnen mit zwei Basiskarten. Die Basis zählt nicht in die 1 ms |
| 2 Nur Umgebung nachrechnen | teilweise | Loch 146 Schritte (2,43 s) gleich; Haus weg 632 Schritte (10,5 s) gleich; Grenzkanten fehlerhaft (Bericht: Vektorfehler im unveränderten A-EG 48 %); mein Max 0,71/0,74 ms (Bericht bis 3,3 ms; bei mir kleiner, nicht reproduziert) |
| 3 Güte gegen Referenz | nicht erfüllt für +X, erfüllt für +Z | Tabelle des Berichts gegen results/wind_regions.csv: alle Zahlen stimmen; meine Neuberechnung der Außenkästen aus den Feldern gleich (Straße X 2,0311, Z 3,7976). Straße X +181 %, neben A (Lee) +283 %, offenes EG B +1660 %; Z: Straße +0,7 %, aber Süd +99 % |
| 4 Windschatten aus Rechnung, ohne Schutzlänge | teilweise | ruhiger Innenraum entsteht aus Topologie (geschlossener Raum exakt 0; A-EG 0,0064 m/s). Windschatten: Potentialströmung kennt keinen echten Nachlauf; Mittellinie hinter Haus A (eigen): 0,4 m/s bei 0,5 m, 1,4 bei 2 m, 2,0 bei 4 m, 3,1 bei 8 m von 3,16 – nur kurze Totzone, Referenz hat 0,72 im Mittel bei 4,25 m |
| 5 Nebel: nur Abweichung, +11,7 % weg | erfüllt, aber teils trivial | fogzero: Abweichung bleibt null, Fehler 0 % (ergibt sich daraus, dass nichts transportiert wird); echter Test fogblob: kleinste Dichte 49,9954 %, Bilanz exakt (eigener Lauf gleich) |
| 6 Rauchfahne 5 s und 20 s | erfüllt | smoke: Bilanz 19.660.800 = 8.433.021 + 7.048.163 + 4.179.616 (eigen nachgerechnet), Fahne bis zum Rand. Bilder nicht von mir geprüft |
| 7 Zeit, Speicher, bitgleich, Bilanz | Zeit der Rauchläufe verfehlt das Ziel | Windkarte + Rauch: Mittel 4,9 ms (Bericht 4,9-6,0), schlechteste Sekunde 10,2 (11,2-12,8); Speicher mein RSS 181 MB (Bericht 174 MB, 158 MB reserviert) |

Bitgleich selbst geprüft: smoke zweimal -> final.state byteweise gleich; alle 7 Läufe (turn, smoke x2, fogblob, fogzero, hole, house): Tick-Hashes und Mengen gleich den gelieferten Spuren (Rechnerübergreifend); hole/house final.field byteweise gleich den gelieferten.
Zusatzproben: Basis 45 s Backzeit nicht neu gemessen (Basis aus Archiv, Hash-gleiche Ergebnisse). Loch in Ostwand: A-EG mittlere Geschwindigkeit lokal 0,196 gegen volle Rechnung 0,282 m/s (-30 %); Haus weg: lokal 3,22 gegen 3,07 (+5 %); Straße stimmt auf 0,1 %.
Mängel: reines Potentialmodell (kein Nachlauf, keine Ablösung); Güte +X schlecht; Nachführung an festen Rändern unausgeglichen (Divergenz bis 0,66/s gegen 0,0004/s); Änderungsschritte bis 3,3 ms (Bericht) über 1 ms; Rauch kostet ~5 ms; "ein Auftrag gleichzeitig".
Urteil: Übernehmbar: Windkarte als i32-Kantengeschwindigkeit aus Potential, feste Portionen (24.576 Kanten/Schritt), Überblendung 60 Schritte, Nebel als Abweichung (aber Außenwert 0), konservative Advektion mit Randkonto. Nicht: Aussage über Windschatten/Güte, die Rauchkosten, die lokale Randnachführung.

## Selbst gemessen / nur gelesen
Gemessen: beide Archive entpackt und gebaut; alle Gegenproben (solver_test, displacement_test, checks, cache_check, edit_check) bestanden; alle Explosions-Läufe (9+3+Raum250 180 s) und Hashes; Tabellen t90/Radius; Sichtlinie; alle Windläufe+Hashes+Felder; Regionsmittel; Zusatzproben. Nur gelesen: Bilder (nur explosionen_0_1s.png gesehen), 4096-Durchlauf-Backzeit 45 s, Volle Kontrolllösungen (Divergenzwerte, 48 %-Fehler, aus Bericht/JSON), Maximalspitzen 290 ms/3,3 ms, Gerätevergleich nicht vorhanden.

## Datenvertrag Luftraster (Vorschlag)
Je Luftteil: Zellindex u32, Maske u64, Volumen v (1/512 m3), Mengen Nebel/Rauch/Staub u32 absolut (+Gas-Marker), Zerfallsrest u32; Kante: a,b,Fläche. Einheiten: Menge je Volumenanteil, Gas 1/(512*4096) m3, Wind i32 1/4096 m/s, Potential i32 Skala 2^20. Schritt-Reihenfolge je Tick: Ereignisse (Plan+Verdrängung, Granatenfront) -> Windkartenportion/Überblendung -> Advektion -> Nachbarausgleich -> Zerfall -> Randkonto; feste Reihenfolge Z/Y/X und Indexordnung. Pflicht: Bilanz Anfang+eingespeist=lebend+ausgetreten+ausgedünnt, Ereignisarbeit portionieren, Dichtedeckel (u32) und Ruheschwelle für Abweichungen, Kostenbudget in Kanten je Schritt (nicht ms).
