# Hestia Engine V2 · Paket 2.3c · Was sich vorberechnen lässt (Analyse Fable)

Stand: 2026-11-30 · nur gelesen, keine Builds, keine Mess- oder Browserläufe · Worktree `feature/hestia-engine-v2-phase-2-3c`

## Kurzantwort

**Ja, aber nicht dort, wo heute die meiste Zeit liegt.** In den Schritten über 25 ms stecken 74–84 % der Zeit in Rapier (Kontakte und Löser für wache Körper). Die Kernarbeit, die sich überhaupt vorberechnen ließe, macht dort 9–12 % aus. Wäre sie kostenlos, blieben bei den zehn Kugeln 197 von 320 und beim Haus 45 von 52 dieser Schritte trotzdem über der Grenze.

Vorberechnung lohnt sich an drei anderen Stellen:

1. **Verzögerung zwischen Eingriff und erstem Bruchstück.** Heute 14 bis 43 Schritte (0,23–0,72 s). Bei einer Kugel im Fels entfallen 86 % der Arbeit bis dahin auf Bruchmuster und Standprüfung. Beides lässt sich vorhalten.
2. **Ein-Schritt-Spitzen sehr großer Körper** (Platte 44–171 ms). Sie sind im Zwischenstand `1096de89` bereits durch Staffelung behoben, vermutlich zum Preis von rund 1,2 s zusätzlicher Verzögerung (gerechnet, nicht gemessen).
3. **Speicher und Weltgröße in Paket 2.4.** Dort ist Vorhalten und Teilen von Daten keine Beschleunigung, sondern Voraussetzung.

Zwei Befunde sind für die Einordnung wichtiger als jede Vorberechnung:

- **Die gemeldeten 112 Schritte über 25 ms stammen aus dem langsamsten von sechs Läufen derselben Rechnung.** Alle sechs Browserläufe der zehn Kugeln haben in jedem der 4.124 gemeinsamen Schritte denselben Zustand. Im ersten Lauf (Hintergrundlast 9–13 %) liegt 1 Schritt über 25 ms, in den späteren Läufen (Hintergrundlast 29–82 %) sind es 23 bis 112. Reproduzierbar in jedem Lauf über 25 ms: genau 1 Schritt.
- **Rund 83 % der Physikzeit bei den zehn Kugeln entfallen anteilig auf Körper, die schon fast ruhen, aber noch wach sind.** Das Ruheproblem (Punkt 2 der Frage) ist damit zugleich der größte Hebel für die Schrittzeit (Punkt 1).

## 0. Grundlage

| Was | Stand |
|---|---|
| Messdaten Browser | `2.3c/paket-23c-02/` (Commit `6e80b172`, SIMD-WASM `25de82c3…`), 55 Dateien `browser.json` mit Schrittberichten |
| Messdaten nativ | `2.3c/native-01/*.json` (Commit `6e80b172`), 15 Läufe; Rechner dabei mit 38–100 % CPU-Last laut `host.csv` |
| Quelltext | `engine/hestia-core/src` am Stand `84c3b093`. Der Kern hat sich nach der Messbasis geändert (`1096de89`: Stapelrückführung, gestaffelter Collider-Aufbau, Ruhe-Entprellung; `c3bd91fa`: Rapier-Kopie mit Weckpatch). Zeilenangaben würden veralten, deshalb nenne ich Funktionen. |
| Nicht gelesen | Die parallel abgelegte Analyse `2.3c/vorberechnung/BERICHT.md` (Commit `84c3b093`). Diese Analyse ist davon unabhängig. |
| Auswertung | Skripte in `vorberechnung-fable/analyse/`, Aufrufe in Abschnitt 6 |

Kennzeichnung: **[belegt]** = aus Rohdaten oder Quelltext direkt ablesbar. **[gerechnet]** = aus belegten Zahlen und Konstanten abgeleitet, nicht gemessen. **[vermutet]** = plausibel, ohne Beleg.

Phasen: Jeder Schrittbericht wird in nicht überlappende Teile zerlegt (`analyse/phases.mjs`). „Physik" ist `physicsMs` (alle Teilschritte von Rapier). „Kernarbeit" ist alles mit eigenem Zeitfeld: Bruchmuster, Standprüfung, Zusammenhang, Bruchstückbildung, Collider des Geländes, Einfügen, Rückführung, Aufprallbruch. „Rest" ist die Differenz zur Gesamtzeit; darin liegen die Kontaktauswertung für Aufprallschäden, die Eindringtiefenmessung und die Ruhebeobachtung je Körper, die keine eigenen Zeitfelder haben.

## 1. Wo die Zeit heute steckt

### 1.1 Lange Schritte nach Phase [belegt]

Alle Browserläufe der Serie `paket-23c-02`, Schritte über 25 ms:

| Fall | Läufe | Schritte > 25 ms | Physik | Kernarbeit | Rest | Ohne jede Kernarbeit weiter > 25 ms |
|---|---:|---:|---:|---:|---:|---:|
| Zehn Kugeln | 6 | 320 | 84,3 % | 12,3 % | 3,4 % | 197 |
| Haus | 7 | 52 | 73,7 % | 8,8 % | 17,5 % | 45 |
| Platte | 7 | 9 | 12,8 % | 82,5 % | 4,7 % | 0 |
| Turm | 7 | 5 | 34,5 % | 62,7 % | 2,8 % | 0 |
| Halle | 7 | 2 | 34,8 % | 60,9 % | 4,3 % | 0 |

Die Kernarbeit in diesen Schritten verteilt sich so:

- Zehn Kugeln: Collider des Geländes bei der Freigabe 4,5 %, Rastern bei der Rückführung 3,2 %, Collider bei der Rückführung 2,2 %, Zusammenhang 1,7 %.
- Haus: Rastern bei der Rückführung 4,4 %, Collider bei der Freigabe 1,8 %, Bruchstückbildung 1,2 %.
- Platte: Bruchstückbildung 31,2 %, Zusammenhang 16,2 %, Einfügen 12,8 %, Collider des Geländes 12,6 %, Standprüfung 9,8 %.

Platte, Turm und Halle haben jeweils nur einen oder zwei solche Schritte je Lauf: den Schritt, in dem ein Körper mit 50.000 bis 100.000 Zellen auf einmal entsteht oder zerbricht.

### 1.2 Dieselbe Rechnung, anderer Rechnerzustand [belegt]

Die sechs Browserläufe der zehn Kugeln sind Schritt für Schritt zustandsgleich (Körperzahl, wache und bewegte Körper, Arbeitseinheiten, Geländezellen in allen 4.124 gemeinsamen Schritten). Trotzdem:

| Reihenfolge in der Serie | Lauf | Hintergrundlast CPU vorher → nachher | Schritte > 16,7 ms | Schritte > 25 ms | Summe der Schrittzeiten, 1,00 = je Schritt der schnellste Lauf | Kleinste Zeitlupe |
|---:|---|---:|---:|---:|---:|---:|
| 9 | Arc, Wdh. 1 | 9 % → 13 % | 58 | 1 | 1,02 | 0,78 |
| 16 | RTX, Wdh. 1 | 37 % → 29 % | 125 | 23 | 1,33 | 0,77 |
| 26 | Arc, Wdh. 2 | 42 % → 82 % | 162 | 33 | 1,38 | 0,57 |
| 33 | RTX, Wdh. 2 | 53 % → 35 % | 202 | 56 | 1,55 | 0,57 |
| 36 | RTX, Wdh. 3 | 73 % → 62 % | 247 | 95 | 1,68 | 0,48 |
| 43 | Arc, Wdh. 3 | 29 % → 42 % | 265 | 112 | 1,71 | 0,37 |

Nimmt man je Schritt den schnellsten der sechs Läufe, bleibt:

- 1 Schritt über 25 ms (Physik 73,6 %, Rastern der Rückführung 12,8 %, Collider der Rückführung 11,3 %),
- 58 Schritte über 16,7 ms (Physik 84,6 %),
- schlechteste Sekunde im Mittel 14,6 ms.

Das ist der Teil, den der Kern verursacht. Der Rest der 320 Schritte ist dieselbe Arbeit auf einem ausgelasteten Rechner. Die Serie endete laut `raw.json` wegen fremder Chrome-Prozesse.

Bei den anderen Fällen (jeweils zustandsgleiche Läufe) ist reproduzierbar über 25 ms: Platte 1 Schritt, Halle 0 (2 Schritte über 16,7 ms mit 22–24 ms), Turm 0. Die 218 ms beim Haus stammen aus einem Lauf mit 57–65 % Hintergrundlast (Gesamtlast bis 85 %) und bestehen zu 217,5 ms aus Physik in zwei Teilschritten ohne jede Kernarbeit. Im Lauf mit 12–14 % Hintergrundlast dauerte der längste Hausschritt 10,5 ms (anderer Verlauf, siehe 1.6). Die drei nativen Hausläufe sind zustandsgleich; im jeweils schnellsten Lauf liegt kein Schritt über 16,7 ms.

Ein Rückschritt gegenüber 2.3b (dort 0–2 Schritte über 16,7 ms) bleibt also auch im ruhigsten Lauf bestehen, ist aber eine Größenordnung kleiner als gemeldet.

### 1.3 Wovon die Physikzeit abhängt [belegt, Anteile gerechnet]

Zehn Kugeln im Browser, schnellster Lauf je Schritt. Gesamtzeit 9.596 ms über 4.124 Schritte: Physik 87,8 %, Rest 3,6 %, Kernarbeit 8,6 %.

| Wache Körper | Schritte | Physik im Mittel | davon bewegt | davon ruhig, aber wach |
|---|---:|---:|---:|---:|
| 40–59 | 243 | 2,0 ms | 6 | 39 |
| 100–119 | 180 | 4,3 ms | 14 | 96 |
| 140–159 | 201 | 6,5 ms | 16 | 134 |
| 200–219 | 62 | 9,8 ms | 27 | 181 |
| 240–259 | 27 | 13,1 ms | 38 | 202 |

- Die Physik kostet rund 0,05 ms je wachem Körper und Schritt.
- 84–89 % der wachen Körper liegen unter der Bewegungsgrenze des Berichts (0,05 m/s und 0,1 rad/s). Teilt man die Physikzeit je Schritt nach diesem Verhältnis auf, entfallen **83 %** auf ruhige, wache Körper [gerechnet; ein ruhender Körper im Haufen hat eher mehr Kontakte als ein fliegender, der Anteil ist also eher zu niedrig].
- Die Grenze wacher Körper im Sprengplatz ist 150. Erreicht werden 241, weil Rückführungen und spätere Explosionen Schläfer wecken. Nach einem Rückführungsschritt sind im Mittel 15 Körper mehr wach als davor.
- Einfügen neuer Körper: plus 0,84 ms Physik je Körper im Einfügeschritt (15 Einfügeschritte, 34 Körper; kleiner Stichprobenumfang).

Haus nativ, schnellster der drei Läufe. Gesamtzeit 1.884 ms über 3.600 Schritte: Physik 78,6 %, Rest 14,4 %, Kernarbeit 7,0 %.

- **40 % der Physikzeit** entstehen durch Teilschritte: 547 Schritte haben mehr als einen Teilschritt. Die Zahl richtet sich nach dem schnellsten Körper und gilt für alle Körper (`step_physics`).
- 64 % der Physikzeit entfallen anteilig auf ruhige, wache Körper.
- Der „Rest" ist mit 14,4 % viermal so groß wie bei den Kugeln. In Bauwerksszenen laufen die Kontaktauswertung (`impact::sample`) und die Eindringtiefenmessung (`measure_terrain_penetration`, über alle Kontaktpaare und alle Körper) einmal je Teilschritt [Anteil belegt, Zusammensetzung vermutet, da ohne eigene Zeitfelder].

### 1.4 Wo Kernarbeit als Verzögerung auftritt [belegt, Aufteilung gerechnet]

Die Kernarbeit ist seit 2.3c nach Arbeitseinheiten begrenzt (6.000 je Schritt). Sie erzeugt deshalb selten lange Schritte, aber sie bestimmt, wie viele Schritte zwischen Eingriff und erstem Bruchstück vergehen. Native Läufe, Stand `6e80b172`:

| Fall | Eingriff → erster Körper | Arbeitseinheiten bis dahin | Aufteilung |
|---|---:|---:|---|
| Kugel im Fels (erste der zehn) | 43 Schritte | 261.718 | Bruchmuster 101.000, Standprüfung 124.000, Zusammenhang 36.000 |
| Haus | 38 Schritte | 233.104 | Standprüfung löst 27.952 Zellen in Schritt 94 |
| Halle | 22 Schritte | 245.518 | Standprüfung 100.000, Zusammenhang 33.000, Freigabe 114.000 in einem Schritt |
| Platte | 21 Schritte | 239.806 | wie Halle |
| Turm | 14 Schritte | 143.902 | |

Zur Kugel im Fels:

- **Bruchmuster.** Die Schadenszone ist ein Würfel von 37³ = 50.653 Zellen. `FracturePlan::advance` läuft zweimal darüber und berechnet eine Einheit je Zelle, auch für leere Zellen. Gemessen: 2,5 ms für rund 101.000 Einheiten, also 0,025 µs je Einheit.
- **Standprüfung.** `StabilitySearch` durchläuft das ganze zusammenhängende Teil oberhalb der Fundamentschicht zweimal (Schwerpunkt, dann Kraglänge je Zelle). Der erhöhte Fels hat rund 62.000 Zellen. Gemessen: 32 ms für rund 124.000 Einheiten, also 0,26 µs je Einheit.
- **Zusammenhang.** 18,4 ms für rund 36.000 Einheiten, also 0,5 µs je Einheit.

Eine Einheit Bruchmuster kostet also ein Zehntel bis ein Zwanzigstel einer Einheit Standprüfung oder Zusammenhang, wird aber gleich abgebucht. Im Browser kosten 6.000 Einheiten Kernarbeit 2 bis 3 ms (Platte, schnellster Lauf: 113.806 Einheiten in 34 ms).

Das frühere Ziel „alle Bruchstücke nach höchstens 0,3 s frei" ist damit weit verfehlt. Der Kernstatus nennt für den Zwischenstand 57 Schritte für die M-Welle und 64 für die einzelne Kugel.

### 1.5 Ein-Schritt-Spitzen großer Körper [belegt]

Platte, Schritt der Freigabe, ruhigster Lauf: 44,0 ms. Bruchstückbildung 13,5 ms (Collider und Masse für 100.352 Zellen), Zusammenhang 7,6 ms, Physik 7,0 ms, Collider des Geländes 7,0 ms, Einfügen 6,2 ms. 113.806 Arbeitseinheiten bei einem Budget von 6.000. Im langsamsten Lauf 171 ms.

Im Zwischenstand `1096de89` baut `LargeRelease` den Collider ab 20.000 Zellen über mehrere Schritte auf (4 Einheiten je Zelle, 650 je Geländeblock). Der Kernstatus meldet für die Platte danach 21 ms in Node. Die Verzögerung nennt er nicht. **[gerechnet]** 100.352 Zellen × 4 Einheiten = 401.000 Einheiten = 67 Schritte, dazu rund 8 Schritte für 66 Geländeblöcke. Das Dach begänne damit rund 1,2 s später zu fallen als in der Messbasis, der Turm (50.688 Zellen) rund 0,6 s später. Das sollte gemessen werden (Kennzahl: Schritte vom Eingriff bis zur ersten Bewegung).

### 1.6 Nebenbefunde [belegt]

- **Der Hausverlauf hängt vom Schritt des Eingriffs ab.** In den sieben Browserläufen kam der Eingriff in Schritt 44, 47, 48, 48, 51, 60 und 66 an. Die beiden Läufe mit Schritt 48 sind über 2.632 Schritte zustandsgleich. Alle anderen weichen 44 bis 97 Schritte nach dem Eingriff ab, zuerst in der Zahl bewegter Körper. Die größte Zahl wacher Körper liegt je nach Lauf bei 55, 79, 112, 120 oder 134. Halle (Eingriff fest in Schritt 241) und zehn Kugeln (fester Plan) sind gleich; Turm und Platte sind trotz unterschiedlicher Eingriffsschritte gleich. Das verletzt die Regel in `SCHNITTSTELLE.md` nicht (gleiche Eingaben je Schritt), heißt aber: Hausläufe aus dem Browser sind untereinander nicht vergleichbar, solange der Eingriffsschritt nicht festgelegt ist. Ursache **[vermutet]**: Der Kern selbst hat in Bauwerksszenen keine Abhängigkeit von der absoluten Schrittnummer. Rapiers Grobphase ruft je Schritt `optimize_incremental` auf (`broad_phase_bvh/update.rs`), und dieser Umbau des Suchbaums läuft mit einem fortlaufenden Zähler (`rebuild_frame_index` in Parrys `bvh_optimize.rs`). Das kann die Reihenfolge der Kontaktpaare und damit die Rundung im Löser ändern.
- **Zusammenhangslabels sind speicherintensiv.** Je Block hält `Labels` neben 8 kB Kennungen eine Mitgliederliste mit 16 Byte je Zelle und eine Randliste mit 28 Byte je Randfläche. Für einen vollen Block sind das rund 117 kB gegenüber 4 kB für die Belegung **[gerechnet aus den Strukturen für wasm32]**. Labels bleiben liegen, bis sich der Block ändert; eine Obergrenze gibt es nicht.
- **Die Abbuchung für Labels hängt vom Cache ab.** `pay_for_labels` bucht nur, wenn die Labels des Blocks fehlen. Das ist wiederholbar, weil der Cache Teil des Zustands ist. Es heißt aber: Jede Vorarbeit „nebenbei" würde den Ablauf ändern (siehe Regel in Abschnitt 2).

## 2. Vorschläge

### Regel für alles Folgende: Wiederholbarkeit

Vorarbeit darf das Ergebnis nur ändern, wenn sie selbst Teil des festen Ablaufs ist. Daraus folgen zwei zulässige Formen:

- **Reiner Zwischenspeicher.** Das Ergebnis und die abgebuchten Arbeitseinheiten sind gleich, ob der Speicher gefüllt ist oder nicht. Nur die Millisekunden sinken. Solche Speicher dürfen jederzeit gefüllt werden, auch nach Wanduhr.
- **Leerlauf nach Zustand.** „Leerlauf" ist ein Schritt, in dem nach einer festen Regel Arbeitseinheiten übrig sind. Was in diesem Rest vorbereitet wird, hängt nur vom Simulationszustand ab, nicht von gemessener Zeit und nicht von der Kamera. Die Kamera ist Darstellung; soll sie Vorarbeit steuern, muss ihre Position als Eingabe je Schritt aufgezeichnet werden.

Jeder Vorschlag ändert einmalig die Zustands-Hashes des Builds. Innerhalb eines Builds bleibt alles wiederholbar. Kein Vorschlag setzt Posen oder Geschwindigkeiten; alle sind mit D1–D7 vereinbar, wo nichts anderes steht.

### Übersicht

| Nr. | Vorschlag | Wirkt auf | Erwarteter Gewinn | Aufwand | Risiko | Paket |
|---|---|---|---|---|---|---|
| V1 | Preise der Arbeitseinheiten nach gemessenen Kosten; mehr Budget, wenn nichts wach ist | Verzögerung | Kugel im Fels 43 → rund 28 Schritte; Halle, Platte und Turm bis zu halbiert | sehr klein | gering | 2.3c |
| V2 | Bruchmuster als Fugenmaske je Block | Verzögerung, Kernzeit | Bruchmuster 101.000 → wenige tausend Einheiten; Kernzeit Halle bis −14 % | klein | gering | 2.3c |
| V3 | Standprüfung aus vorgehaltenen Spaltendaten | Verzögerung | Standprüfung 124.000 → wenige tausend Einheiten; mit V1 und V2 rund 9 Schritte für die Kugel im Fels | mittel | mittel | 2.3c, wenn die Abnahme der Freigabedauer zählt; sonst Beginn 2.4 |
| V4 | Kontaktauswertung exakt aussieben, Eindringtiefe von Schläfern merken | Schrittzeit Bauwerke | bis 14 % der Hauszeit, 17,5 % der langen Hausschritte (Obergrenze) | klein | gering | 2.3c |
| V5 | Bauteil-Vorlagen beim Laden (Collider, Masse) | Verzögerung großer Körper | rund 75 Schritte bei Platte und Hallendach, wenn das Bauteil unverändert abgeht | mittel | mittel | 2.4 (hängt an V7) |
| V6 | Fugen-Graph auf Bruchstückebene | Zusammenhang, Bruchstückbildung, Speicher | Zusammenhang 2,2 % der Kugelzeit; Labels 117 kB → rund 9 kB je Block | groß | mittel bis hoch | 2.4 |
| V7 | Gelände-Collider: Vorlagen, nur wo nötig, zellenweise ändern | Speicher, Collider-Neuaufbau | Collider-Anteil 3,9 % der Kugelzeit; Speicher um Größenordnungen | groß | mittel | 2.4 |
| V8 | Vorarbeit im Leerlauf nach Simulationszustand | Verzögerung | hängt von V2, V3, V6 ab | mittel | gering | 2.4 |
| V9 | Periodisches Bruchmuster mit geteilter Bruchstück-Bibliothek | Speicher, Bruchstückbildung | Bruchstück-Collider ohne Aufbau, Speicher unabhängig von der Weltgröße | groß | hoch (sichtbar) | 2.4, Entscheidung des Eigentümers |

Auf die Schritte über 25 ms bei den zehn Kugeln und beim Haus wirken V1 bis V3 praktisch nicht. Dort wirkt, was in Abschnitt 3.3 steht.

### V1 · Preise der Arbeitseinheiten und Budget nach Zustand

Keine Vorberechnung, aber die billigste Art, vorhandenen Leerlauf zu nutzen, und Voraussetzung dafür, dass V2 und V3 sichtbar werden.

- **Was.** (a) Bruchmuster-Einheiten kosten ein Zehntel bis ein Zwanzigstel der übrigen (1.4). Preis auf eine Einheit je 16 Zellen senken. (b) Bei null wachen Körpern kostet die Physik nichts; ein Schritt mit 6.000 Einheiten dauert dann 2 bis 3 ms von 16,7. Budget nach Zustand staffeln, wie es für „ab 80 wache Körper die Hälfte" schon geschieht: bei null wachen Körpern zwei- bis vierfach.
- **Dateien.** `physics.rs` (`World::step`: `work_available_units`), `sprengplatz.rs` (`FracturePlan::advance`), `SCHNITTSTELLE.md` (Regel eintragen).
- **Datenstruktur, Speicher.** Keine.
- **Gewinn [gerechnet].** Kugel im Fels: 101.000 → rund 6.000 Einheiten, 43 → rund 28 Schritte. Halle, Platte, Turm: Die Arbeit vor dem ersten Körper fällt vollständig in Schritte ohne wache Körper; doppeltes Budget halbiert die Verzögerung, auch die des gestaffelten Collider-Aufbaus.
- **Grenzen.** Unter Hintergrundlast streuen dieselben Schritte um Faktor 1,6 bis 4,5 (Platte). Vierfaches Budget muss gemessen werden. Wirkt nicht, sobald Körper wach sind.

### V2 · Bruchmuster als Fugenmaske je Block

- **Was.** Das Bruchmuster ist eine reine Funktion aus Startwert, Kachelgröße des Stoffs, Stufe und Zellkoordinate. Heute rechnet `Voronoi::region` je Zelle 27 Abstände, `material_region` je Aufruf 27 Hashwerte und 27 Abstände; die Standprüfung und der Aufprallbruch merken sich Regionen in `HashMap<Cell, …>`. Stattdessen je Block einmal ablegen, welche der drei positiven Zellflächen Fugen sind.
- **Datenstruktur.** Je Block, Kachelgröße und Stufe (1, 2, 4): Fugenmaske mit 3 Bit je Zelle (1,5 kB) und bei Bedarf Regionsnummer je Zelle als `u16` (8 kB). Fugen einer Schadenszone lösen heißt dann: Maske mit Zonenmaske und Belegung verknüpfen, 64 Zellen je Wort.
- **Zeitpunkt.** Beim ersten Zugriff auf einen Block (reiner Zwischenspeicher), mit Obergrenze und Verdrängung. Nicht offline: Nachrechnen kostet rund 110.000 Hashoperationen je Block, das Ablegen als Datei 2 Byte je Zelle.
- **Dateien.** `sprengplatz.rs` (`Voronoi`, `material_region`, `FracturePlan`), `stability.rs` (`Region::at`, `tile_membership`), `impact.rs` (`BodyFracture`).
- **Speicher.** Eine Explosion berührt rund 64 Blöcke: 0,1 MB Masken, 0,5 MB mit Regionsnummern. Für den ganzen Sprengplatz (rund 2.100 Blöcke) 3 MB bzw. 17 MB je Stufe; deshalb nicht flächendeckend.
- **Gewinn.** Verzögerung: Bruchmuster 101.000 → wenige tausend Einheiten **[gerechnet]**. Kernzeit: Bruchmuster, Standprüfung und Aufprallplanung zusammen sind 0,6 % der Kugelzeit, 1,7 % der Hauszeit, 28 % der Hallenzeit, 15 % der Turmzeit **[belegt]**; welcher Teil davon auf das Nachschlagen der Region entfällt, ist **[vermutet]** etwa die Hälfte.
- **Grenzen.** Bruchkörper behalten ihre ursprünglichen Zellkoordinaten, die Maske gilt deshalb auch für sie. Stoffgrenzen im Block müssen in die Maske eingehen; ändert sich der Stoff einer Zelle, wird der Block verworfen.

### V3 · Standprüfung aus vorgehaltenen Spaltendaten

- **Was.** Die Standprüfung hängt nur von der Projektion ab: Schwerpunkt in x und z gegen die Hülle der Aufstandsfläche, Abstand je Zelle in x und z gegen die Kraglänge des Stoffs. Je Bauteil genügt deshalb die Zellzahl je Spalte (x, z) und Stoff. Diese Zusammenfassung ist exakt, keine Näherung.
- **Datenstruktur.** Je zusammenhängendem Teil oberhalb der Fundamentschicht: Zellzahl je Spalte und Stoff (`u16`), Summen für den Schwerpunkt als ganze Zahlen, Liste der Aufstandsflächen, konvexe Hülle. Ganze Zahlen machen die Entscheidung unabhängig von der Reihenfolge der Summen und damit robuster wiederholbar als heute.
- **Zeitpunkt.** Bauwerke beim Laden, Fels beim ersten Eingriff. Danach wird nach jeder Geländeänderung nur abgezogen oder ergänzt. Die Hülle wird nur neu gebildet, wenn Aufstandsflächen betroffen sind.
- **Der schwierige Teil.** Ob ein Eingriff das Teil in zwei stehende Teile trennt, lässt sich nicht aus Summen ablesen. Lösung: lokaler Test, ob die Nachbarn der entfernten Zellen innerhalb eines begrenzten Kastens miteinander verbunden bleiben. Besteht er, ist das Teil ein Stück geblieben. Besteht er nicht, läuft die heutige vollständige Suche. Beide Wege liefern dieselbe Entscheidung.
- **Dateien.** `stability.rs` (`StabilitySearch`, `Component`), `physics.rs` (`advance_damage`, `DamageWork`), `structure.rs` (`insert`, `remove`, `weld_insert` melden Änderungen).
- **Speicher.** Haus 64 × 48 Spalten = 6 kB; Hallendach 112 × 112 Spalten = 25 kB; erhöhter Fels im Sprengplatz unter 20 kB.
- **Gewinn [gerechnet].** Standprüfung von zwei Einheiten je Zelle des Teils auf Arbeit im Umfang der Änderung plus Spaltenzahl. Kugel im Fels: 124.000 → wenige tausend Einheiten. Zusammen mit V1 und V2 rund 50.000 Einheiten bis zum ersten Körper, also rund 9 Schritte statt 43. Halle und Platte: minus 17 Schritte. Beim Kippfall (Haus) bleibt das Lösen der groben Fugen; mit V2 sind das Fugenlisten statt sechs Einheiten je Zelle.
- **Grenzen und Risiko.** Die Standprüfung ist neu in 2.3c und abnahmerelevant. Grenzfälle, in denen der Schwerpunkt heute durch Rundung knapp entschieden wird, können anders ausfallen; die Fehlerproben aus dem Kernstatus (Träger, Kragarm, Wandloch) müssen unverändert bestehen.

### V4 · Kontaktauswertung aussieben, Werte von Schläfern merken

- **Was.** (a) `impact::sample` verwirft ein Kontaktpaar, wenn die Schließgeschwindigkeit unter 0,75 m/s liegt, aber erst nach dem Durchlauf aller Kontaktpunkte. Die Schließgeschwindigkeit ist höchstens die Summe der größten Oberflächengeschwindigkeiten beider Körper. Liegt diese Summe unter 0,75 m/s, kann das Paar nie einen Schaden melden und darf vorab übersprungen werden. Das Ergebnis ist identisch. (b) `measure_terrain_penetration` prüft je Teilschritt alle Körper gegen den Boden, auch schlafende. Die Eindringtiefe eines Schläfers ändert sich nicht, solange er schläft und der Boden unter ihm gleich bleibt; den Wert merken.
- **Dateien.** `impact.rs` (`sample`), `physics.rs` (`impact_motion`, `measure_terrain_penetration`, `step_physics`).
- **Datenstruktur, Speicher.** Ein `f32` je Körper.
- **Gewinn.** Obergrenze ist der „Rest": 14,4 % der Hauszeit, 17,5 % der langen Hausschritte, 3,6 % bei den Kugeln **[belegt]**. Realistisch die Hälfte **[vermutet]**. Vor der Umsetzung den Rest mit zwei Zeitfeldern im Schrittbericht aufteilen.
- **Grenzen.** Der gemeldete Höchstwert der Eindringtiefe muss gleich bleiben; das ist bei (b) gegeben, wenn der gemerkte Wert mitzählt.

### V5 · Bauteil-Vorlagen beim Laden

- **Was.** Für jedes Bauteil eines Bauwerks (zusammenhängende Zellen eines Stoffs) beim Laden vorbereiten: sortierte Zellliste, Hülle, Masse, Schwerpunkt, Trägheit, Voxel-Collider, betroffene Geländeblöcke. Löst sich das Bauteil unverändert, ist die Freigabe ein Nachschlagen.
- **Zeitpunkt.** Beim Laden oder in den ersten Schritten nach Zustand (es ist nichts wach).
- **Dateien.** `physics.rs` (`release_fragments`, `LargeRelease`, `PreparedFragment`, `World::new`), `einsturz.rs`.
- **Speicher.** Hallendach: Zellliste 1,6 MB (entsteht heute bei der Freigabe ohnehin), Collider rund 0,1 MB.
- **Gewinn [gerechnet].** Entfall des gestaffelten Aufbaus: rund 75 Schritte bei Platte und Hallendach.
- **Grenzen.** Trifft nur, wenn das Bauteil ohne Verlust abgeht (Hallendach, Platte). Beim Turm fehlen die untersten acht Lagen, beim Haus löst sich ein Teil. Abziehen von Zellen aus einer Vorlage scheitert heute an Parry: Das Entfernen des letzten Voxels eines inneren 8³-Teilblocks kann abstürzen (Test `pinned_parry_panics_when_two_internal_chunks_are_emptied`). Ohne V7 bleibt V5 ein Sonderfall für zwei Messszenen. V1 holt dort mit einem Bruchteil des Aufwands die Hälfte.

### V6 · Fugen-Graph auf Bruchstückebene (2.4)

- **Was.** Knoten sind die Regionen des Bruchmusters, soweit belegt. Kanten sind Fugen mit der Zahl verbindender Zellflächen und dem Zustand „gelöst". Je Region vorgehalten: Zellzahl, Masse, Schwerpunkt, Trägheit, Hülle. Zusammenhang nach einer Änderung ist dann eine Suche über Regionen statt über Zellen und Blockkomponenten. Masse und Trägheit eines Bruchstücks aus ganzen Regionen ergeben sich durch Aufsummieren. Nur Regionen, die der Eingriff anschneidet, werden nachgerechnet. Das entspricht dem Aufbau vorgebrochener Zerstörungssysteme wie NVIDIA Blast (Stützgraph aus Teilen und Bindungen).
- **Hierarchie grob → fein.** Die Stufen 4, 2 und 1 des heutigen Musters sind nicht verschachtelt: Jede Stufe hat eigene, unabhängig versetzte Kachelmittelpunkte. Vorberechnete Hierarchien setzen voraus, dass grobe Stücke Vereinigungen feiner Regionen sind. Das ändert das Bruchbild (grobe Bruchflächen folgen dann feinen Fugen) und braucht eine Entscheidung zu D5.
- **Speicher [gerechnet].** Stein hat Kacheln von 10 × 7 × 10 Zellen, also rund 700 Zellen je Region. Sprengplatz mit 8,62 Mio. Zellen: rund 12.300 Regionen, 0,8 MB Knoten (64 Byte) und 1 MB Fugen (12 Byte, rund 7 je Region). Simulationsbereich 128 m × 128 m × 16 m bei 40 % Füllung: 77.000 Regionen, rund 12 MB. Ein ganzer Quadratkilometer auf feinster Stufe: rund 700 MB; der Graph gehört deshalb nur in den Simulationsbereich und wird beim Nachladen aufgebaut.
- **Dateien.** `structure.rs` (ersetzt `Labels`, `Component`, `ConnectivitySearch` oder ergänzt sie), `sprengplatz.rs`, `fragment.rs` (`mass_from_cells` wird Summenbildung), `stability.rs`.
- **Gewinn.** Heute klein: Zusammenhang ist 2,2 % der Kugelzeit und rund 36.000 Einheiten je Explosion. Entscheidend für 2.4 ist der Speicher: Die heutigen Labels kosten bis 117 kB je Block und würden für 10.000 bis 16.000 Blöcke im Simulationsbereich 1,2 bis 1,9 GB erreichen, wenn sie alle entstehen.
- **Grenzen.** Die 72 Referenzfälle müssen weiter dasselbe Ergebnis liefern. Der Collider eines Bruchstücks lässt sich nicht aus Regionen zusammensetzen (siehe V7 und Abschnitt 4).

### V7 · Gelände-Collider: Vorlagen, nur wo nötig, zellenweise ändern (2.4)

- **Was.** (a) Collider nur für Blöcke, die ein Körper erreichen kann: Blöcke mit freier Oberfläche im Umkreis wacher Körper und des Spielers. Ein allseits von Vollmaterial umschlossener Block braucht keinen. (b) Gleiche Blöcke teilen sich eine Form: `SharedShape` ist ein gemeinsam nutzbarer Zeiger (`Arc`), und der Kern nutzt das Kopieren erst beim Ändern schon heute (`join_rebuilt_to_unchanged`). Volle Blöcke mit vollen Nachbarn und flache Bodenblöcke sind jeweils eine einzige Vorlage. (c) Zellenweises Ändern statt Neuaufbau des Blocks. Hinzufügen geht heute schon (`set_voxel(…, true)` in `LargeRelease`); für das Entfernen muss der Parry-Fehler in der eigenen Kopie behoben werden.
- **Zeitpunkt.** Vorlagen beim Laden, übrige Collider bei Bedarf, mit Verdrängung.
- **Dateien.** `physics.rs` (`World::new`, `rebuild_terrain_colliders`, `install_terrain_colliders`, `terrain_shape`), `vendor/parry3d` (Korrektur mit Eintrag in `PATCHES.md`; D6 erlaubt dokumentierte Patches in der Kopie, der Eigentümer hat das für Rapier entschieden, für Parry noch nicht).
- **Speicher [gerechnet].** Parry speichert Voxel in Teilblöcken von 8³ mit einem Zustandsbyte je Zelle; ein voller 16³-Block braucht rund 5 kB. Sprengplatz heute: rund 2.100 Blöcke, rund 10 MB. Ein Quadratkilometer mit 16 m Höhe hat 2,0 Mio. Blockplätze; je Block ein eigener Collider wäre nicht tragbar, mit (a) und (b) bleiben es wenige zehn MB.
- **Gewinn.** Collider des Geländes bei Freigabe, Rückführung und Eingriff zusammen 3,9 % der Kugelzeit und 12–16 % der Ein-Schritt-Spitzen **[belegt]**; mit (c) fällt davon der Großteil weg **[vermutet]**. (c) macht außerdem V5 allgemein nutzbar.
- **Grenzen.** Eine geteilte Form muss dieselben Flächenmerker haben wie eine frisch gebaute, sonst ändern sich Kontakte. Vorlagen deshalb über denselben Weg erzeugen wie heute. Der Wechsel einer Form weckt Körper nach Rapiers Regeln; das bleibt beim Weckpatch.

### V8 · Vorarbeit im Leerlauf nach Simulationszustand (2.4)

- **Was.** In Schritten mit übrigem Budget vorbereiten, was wahrscheinlich gebraucht wird: Fugenmasken (V2), Spaltendaten (V3) und Graphknoten (V6) für Blöcke nahe wacher Körper, nahe der letzten Eingriffe und für geladene Bauwerke.
- **Regel.** Auswahl nur aus dem Simulationszustand, in fester Reihenfolge (zum Beispiel nach Blockschlüssel). Reine Zwischenspeicher (V2) dürfen zusätzlich nach Wanduhr gefüllt werden, wenn ihre Abbuchung nicht vom Füllstand abhängt. Für die heutigen Labels gilt das nicht (1.6).
- **Gewinn.** Kein eigener; verschiebt die Arbeit von V2, V3 und V6 aus dem Moment des Eingriffs heraus.
- **Grenzen.** „Nahe der Kamera" ist erst zulässig, wenn die Kameraposition als Eingabe je Schritt gilt. Im Sprengplatz und in den Bauwerksszenen reicht der Simulationszustand.

### V9 · Periodisches Bruchmuster mit geteilter Bibliothek (2.4, Entscheidung)

- **Was.** Wiederholt sich das Muster alle n Kacheln, gibt es je Stoff und Stufe nur n³ verschiedene Regionen. Für jede lassen sich Zellmenge, Masse, Trägheit und Collider einmal ablegen; alle Bruchstücke aus ganzen Regionen teilen sich diese Formen.
- **Speicher [gerechnet].** n = 8: 512 Regionen je Stoff und Stufe, rund 1 MB Collider und 6 MB Zelllisten. Unabhängig von der Weltgröße.
- **Gewinn.** Bruchstückbildung und Collider-Aufbau entfallen für ganze Regionen. Bei kleinen Eingriffen ist die Trefferquote gering **[vermutet]**: Eine Kugel mit 18 Zellen Wirkradius schneidet die meisten 10 × 7 × 10 großen Regionen an.
- **Grenzen.** Das Bruchbild wiederholt sich sichtbar (bei n = 8 und Stein alle 10 m). Das ist eine Änderung an D5 und Sache des Eigentümers.

## 3. Empfehlung

### 3.1 In Paket 2.3c

1. **Messbasis klären, bevor weiter am Kern optimiert wird.** Die Serie `paket-23c-02` lief bei 9 bis 82 % Hintergrundlast. Maßgeblich für „kein Schritt über 25 ms" ist ein Lauf auf ruhigem Rechner; dort lag die Messbasis bei 1 Schritt. Den Eingriffsschritt im Haus festlegen (wie bei der Halle), sonst misst jede Wiederholung einen anderen Einsturz.
2. **V1** umsetzen. Kleinster Aufwand, wirkt sofort auf die Verzögerung und gleicht den Preis der Staffelung großer Körper aus.
3. **V2** umsetzen. Klein, exakt, Grundlage für V3, V6 und V8.
4. **V4** umsetzen, nachdem der „Rest" mit zwei Zeitfeldern aufgeteilt ist.
5. **Verzögerung als Kennzahl aufnehmen:** Schritte vom Eingriff bis zum ersten Körper und bis zur ersten Bewegung, je Fall. Ohne sie bleibt unsichtbar, was die Staffelung kostet (1.5).
6. **V3** nur dann in 2.3c, wenn das Ziel „Freigabe nach höchstens 0,3 s" für die Abnahme gilt. Es ist der größte Einzelposten der Verzögerung, greift aber in die neue Standprüfung ein.

### 3.2 In Paket 2.4

V6 (Fugen-Graph mit kompaktem Zusammenhang), V7 (Collider-Vorlagen, Collider bei Bedarf, zellenweises Ändern mit Parry-Korrektur), V8 (Leerlauf nach Zustand), V5 als Folge von V7, V3 falls nicht vorgezogen. V9 nur nach Entscheidung des Eigentümers.

Reihenfolge: zuerst Speichergrenzen (Labels, Collider), weil die heutigen Strukturen den Simulationsbereich einer großen Welt nicht tragen; dann der Graph.

### 3.3 Was die beiden gemeldeten Probleme tatsächlich löst

Das ist keine Vorberechnung, gehört aber zur Antwort, weil dort die Zeit liegt.

- **Ruhige, wache Körper** tragen anteilig 83 % (Kugeln) und 64 % (Haus) der Physikzeit. Jeder Schritt, den Trümmer früher schlafen und nicht wieder geweckt werden, senkt die Schrittzeit direkt. Die laufende Arbeit am Ruheübergang (Stapelrückführung, gezieltes Wecken) ist deshalb auch die wirksamste Maßnahme gegen lange Schritte. Offen laut Kernstatus: Haus in SIMD 360 statt höchstens 120 Schritte.
- **Teilschritte** kosten 40 % der Physikzeit im Haus, weil ein schneller Körper alle Körper mitzieht. Prüfen, ob ein Körper nur dann Teilschritte auslöst, wenn auf seinem Weg im Schritt etwas liegt. Die Blockbelegung des Geländes und die Hüllen der Körper genügen für diese Prüfung.
- **Zulassung nach Kosten statt nach Zahl.** Bei 0,05 ms je wachem Körper trägt der ruhige Rechner rund 240 wache Körper in 13 ms; unter der Last dieser Serie dauerte dieselbe Arbeit bis 1,7-mal so lang. Die Grenze von 150 wird durch Wecken auf 241 überschritten. Neue Körper erst zulassen, wenn die Zahl tatsächlich wacher Körper es erlaubt, und Wecken durch Rückführung weiter eindämmen.

## 4. Geprüft und nicht empfohlen

| Idee | Befund |
|---|---|
| Kontaktnachbarschaften vorberechnen | Nicht möglich. Rapier baut Kontakte aus Formen und Posen selbst auf und nimmt keine vorbereiteten Paare an. Sich berührende Bruchstücke ohne Kontakt einzufügen hieße, sie ineinanderfallen zu lassen. Die Kosten sind mit 0,84 ms je Körper bei höchstens drei Körpern je Schritt ohnehin begrenzt. |
| Bruchstück-Collider aus vorbereiteten Teilformen zusammensetzen | Parrys Voxel-Form ist ein einzelnes Gitter mit Flächenmerkern je Zelle. Zwei Formen lassen sich nicht zusammenfügen, ohne die Merker an der Naht neu zu rechnen. Ein Verbund aus Teilformen erzeugt Scheinkontakte an inneren Flächen und widerspricht D2 (Voxel-Form für Bruchstücke). |
| Bruchstückdaten je Voronoi-Zelle für die ganze Welt im Voraus | Speicher wächst mit der Welt, der Nutzen nicht: Bruchstücke von 100 bis 700 Zellen bilden sich in weniger als 1 % der Schrittzeit. Sinnvoll nur als Regionendaten im Graph (V6) oder als Bibliothek (V9). |
| Stabile Ablagen vorberechnen, Endlage vorgeben | Eine vorgegebene Endlage ist ein Positions-Snap (AGENTS.md). Als reine Vorhersage hilft sie nicht, weil Trümmer auf Trümmern liegen, nicht auf ebenem Boden. |
| Rückführungsraster vorberechnen | Die Rasterung hängt von der Endpose ab und ist erst bekannt, wenn der Körper schläft. Das Vorbereiten während der Schlafwartezeit ist seit `1096de89` umgesetzt (`RetirementBatch`). |
| Ganze Abläufe über Wiederholungen zwischenspeichern | Trifft nur in Tests, nie im Spiel. Dazu kommt 1.6: Schon ein um einen Schritt verschobener Eingriff ändert beim Haus den Verlauf. |
| Bruchmuster offline als Daten | Teurer als Nachrechnen (2 Byte je Zelle gegen eine Hashfunktion). Offline-Daten lohnen erst für von Hand gebaute Großbauwerke mit eigenem Fugen-Graph. |

## 5. Belegt, gerechnet, vermutet

| Aussage | Stand |
|---|---|
| Anteile der Phasen in langen Schritten (1.1) | belegt |
| Sechs Kugelläufe zustandsgleich; 1 bis 112 Schritte über 25 ms; Hintergrundlast je Lauf (1.2) | belegt |
| Hintergrundlast ist die Ursache der Streuung | belegt als Zusammenhang über sechs Läufe; nicht durch Gegenversuch geprüft |
| Physikzeit je wachem Körper, Anteil der Teilschritte (1.3) | belegt |
| 83 % bzw. 64 % der Physik für ruhige, wache Körper | gerechnet (anteilig nach Körperzahl) |
| Zusammensetzung des „Rests" | vermutet (keine Zeitfelder) |
| Verzögerung Eingriff → erster Körper und Arbeitseinheiten (1.4) | belegt; Aufteilung auf Phasen gerechnet, Summe stimmt auf 1 % |
| Rund 1,2 s zusätzliche Verzögerung durch gestaffelten Collider-Aufbau (1.5) | gerechnet aus Konstanten, nicht gemessen |
| Hausverlauf hängt vom Eingriffsschritt ab (1.6) | belegt; Ursache vermutet |
| Speicher je Block für Labels, Collider, Masken | gerechnet aus den Strukturen, nicht gemessen |
| Gewinne von V1 bis V3 in Schritten | gerechnet |
| Gewinne von V4, V7 (c), Trefferquote V9 | vermutet |

Nicht untersucht: Ladezeit, Speicherverbrauch zur Laufzeit, Scalar-WASM, der Kern nach `1096de89` unter Browser-Takt (dafür liegt noch keine Messreihe vor).

## 6. Nachrechnen

Die Skripte lesen nur. Aufruf aus `C:/IFI_SourceCode/Temp/Hestia/vorberechnung-fable/analyse`:

```powershell
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$d = 'C:/IFI_SourceCode/Temp/Hestia/.worktrees/hestia-engine-v2-phase-2-3c/docs/hestia/engine-v2/phase-2/2.3c'
& $node attribute.mjs "$d/paket-23c-02" 25          # 1.1: lange Schritte nach Phase
& $node envelope.mjs "$d/paket-23c-02" repeat-sphere # 1.2: schnellster Lauf je Schritt
& $node host.mjs "$d/paket-23c-02/raw.json" repeat-sphere  # 1.2: Reihenfolge und Hintergrundlast
& $node drivers.mjs "$d/paket-23c-02" repeat-sphere  # 1.3: Physik nach wachen Körpern
& $node drivers.mjs "$d/native-01" haus              # 1.3: Teilschritte, Rest
& $node latency.mjs "$d/native-01/repeat-sphere-r3.json" "$d/native-01/halle-r3.json"  # 1.4
& $node spikes.mjs "$d/paket-23c-02" platte 4 16.7   # 1.5: Einzelschritte
& $node diverge.mjs "$d/paket-23c-02" haus-uncapped  # 1.6: Abweichung der Hausläufe
```
