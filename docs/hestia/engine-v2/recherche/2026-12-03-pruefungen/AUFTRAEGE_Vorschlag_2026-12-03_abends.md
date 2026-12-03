# Auftragstexte des Planers vom 03.12.2026 abends

Sechs Texte zum Weitergeben: ein Nachtrag für den lokalen Agenten, der an der Nacharbeit „Schuttschicht, Stufe 1" sitzt, und fünf kleine Aufträge für ChatGPT Pro. Jeder Text steht für sich.

## 1. Nachtrag für den lokalen Agenten (Nacharbeit Schuttschicht)

```text
Nachtrag zur Nacharbeit „Schuttschicht, Stufe 1" · Befunde des Planers vom 03.12. abends

Die Ziele und Abnahmepunkte des Auftrags bleiben unverändert. Dieser Nachtrag liefert Ursachen, die der Planer am ausgelieferten Kern (87f242df, SIMD-WASM in Node) und am Quelltext (3fed6c06) gefunden hat, damit du sie nicht selbst suchen musst. Belege: Branch docs/hestia-engine-v2-stand, Ordner docs/hestia/engine-v2/recherche/2026-12-03-schutt-1-ursache/ (BEFUND_Bodenplatte.md, BEFUND_Wach_ohne_Bewegung.md, rohdaten/) und recherche/2026-12-03-pruefungen/BEFUND_Bildrate.md. Prüfe jede Aussage selbst nach, bevor du dich darauf verlässt.

Zu N10 (Zellen unter der Bodenplatte): geklärt.
- Unter dem Viadukt liegt ein Graben (x-Zellen 280 bis 343, z-Zellen 240 bis 291), in dem der Weltboden nur 2 Zellen dick ist. Das Fahrbahnstück mit 10.130 Zellen dringt beim Aufschlag durch diesen Boden: Sechs Schritte danach liegen 1.461 seiner Zellen unter y = 0, der Boden bleibt dabei fast heil. Beim Zerbrechen in Schritt 257 gehen 609 Zellen als Pakete sofort verloren, danach die Körper mit 757 und 570 Zellen: zusammen 1.936.
- Der Kugelfall ist ein anderer Fall: Die Halle steht auf einer Platte von 20 × 18 m an der Ecke der Welt, daneben ist nichts. Im Lauf des Planers (SIMD ohne Threads, 1.800 Schritte) stecken alle 369 verlorenen Zellen in 12 Wandstücken, die bei z < 0 über die Kante der Platte fallen. Kein Stück hatte je eine Zelle unter der Platte. Dieser Verlust ist erlaubt (aus der Welt gefallen), wird aber heute auch als belowFloor gemeldet.
- Verlangt: Wo die Welt am Anfang Boden hat, verlässt kein Körper und kein Paket die Welt nach unten; die Weltunterkante trägt dort, auch wenn der Boden darüber später zerstört wird. In F4 gehen 0 Zellen verloren. Was neben dem Boden oder über den Weltrand fällt, bleibt ein erlaubter Verlust, bekommt aber einen eigenen Verlustgrund („seitlich aus der Welt"), getrennt von „unter der Bodenplatte"; der zweite Grund muss in allen Läufen 0 sein. Die Prüfwelt bleibt unverändert.
- Zusätzlich prüfen und berichten: Körper, die danach im dünnen Boden stecken (im Lauf des Planers zwei Körper mit zusammen rund 350 Zellen in festem Gelände), müssen bei der Rückführung einen Platz bekommen. Dabei darf keine Zelle verschwinden oder doppelt entstehen.
- Ursache des Durchdringens, gemessen: Die Stadt läuft mit einer einzigen Stoßprüfung je Schritt (physicsSubsteps = 1 in allen Schritten), die Halle mit bis zu 6. In physics.rs gibt physics_substeps für alles außer Bauwerk-Szenen sofort 1 zurück. Das Fahrbahnstück fiel mit 10 m/s (1,4 Zellen je Schritt); nach dem ersten Aufsetzen bewegten sich sieben Schritte lang über 4.000 seiner Zellen mit bis zu 2,0 Zellen je Schritt und kamen so hinter die oberste Bodenschicht.
- Nicht in dieser Nacharbeit: die Unterteilung der Stoßprüfung für die Stadt einschalten. Ein Fallversuch (schräge Betonplatte mit rund 8.000 Zellen auf Böden von 2, 3 und 10 Zellen, 10 und 20 m/s, nativ auf 3fed6c06) zeigt: Mit Unterteilung liegt in allen sechs Fällen keine Zelle unter 0 m, ohne bis zu 6.502. Am Viadukt kostet sie nativ aber das 2,2-Fache der Schrittzeit im Mittel und das 3,5-Fache im 95-%-Wert (bis 8 Scheiben je Schritt). Für N10 genügt die tragende Weltunterkante.
- Wichtig für N10: Mit einer Stützfläche nur in der Physik gingen im Fallversuch noch bis zu 9 Zellen verloren: einzelne lose Zellen (Pakete), die wenige Zentimeter unter 0 m als belowFloor gelöscht werden. Pakete brauchen dieselbe Unterkante. Zwei Hinweise aus dem Versuch: Ein Halbraum als Stützfläche geht nicht (Voxel gegen Halbraum bricht in der Stoßbibliothek ab), ein großer Quader geht. Und ccd_enabled wirkt bei Voxelkörpern nicht (shape_never_ccd_swept nimmt Voxelformen aus). Belege: BEFUND_Duenne_Platten.md im selben Ordner wie BEFUND_Bodenplatte.md.
- Nicht in dieser Nacharbeit, nur zur Kenntnis: der Vorgriff je Körper (soft_ccd_prediction, 0,5 m, dort wo physics.rs die Voxelkörper mit ccd_enabled anlegt). Der Planer hat 87f242df damit selbst als WASM gebaut; der Kontrollbau ohne Vorgriff trifft die Prüfsummen des ausgelieferten Kerns in Schritt 300 und 600, mit und ohne SIMD. Mit Vorgriff kommt in F4 über 1.800 Schritte keine Körperzelle unter 0 m, und es gehen 0 Zellen verloren (ohne: 1.936 mit SIMD, 1.010 ohne), bei einer Stoßprüfung je Schritt. Er ändert aber den Ablauf: Am Viadukt bleiben nach 600 Schritten 70.969 statt 42.785 Zellen in Körpern, und im Kugelfall beginnt der Einsturz der Halle in Schritt 637 statt 517. Warum, ist nicht geklärt; die Aufprallzähler zeigen keine Abschwächung. Bitte nicht einschalten; das wird ein eigener Punkt mit eigener Abnahme über die Einsturzfälle. Belege: BEFUND_Bodenplatte.md, Abschnitt „Der Vorgriff am WASM-Fall des Viadukts", und rohdaten/vorgriff_wasm/.

Zu N7 (wach ohne Bewegung, nur 3.000 Einheiten): Ursache am Quelltext gefunden; ein Glied im Lauf geprüft.
- physics.rs, Anfang von step(): Ab 80 wachen Körpern im Vorschritt wird das Budget auf 3.000 Einheiten halbiert. Davon ist dem Schutt nur ein Sechstel (500) sicher; in der blockierten Phase verbraucht die Vorbereitung der Rückführung den Rest.
- physics/rubble_collision.rs: Jede Änderung einer losen Zelle setzt die Stoßform einer Kachel von 4 × 4 × 4 Zellen neu. Die Physikbibliothek weckt dabei alle Körper, die mit dieser Kachel im Kontaktverzeichnis stehen (vendor/rapier-r03, narrow_phase/pair_management.rs), und setzt auch bei wachen Körpern die Einschlafzeit zurück. In der Rückführung ist dieses pauschale Wecken schon abgeschaltet (delegate_collider_change_wake), für die Schuttkacheln nicht.
- Die Bibliothek legt nur ganze Gruppen sich berührender Körper schlafen; ein unruhiger hält alle wach. Zurückgeführt wird nur, wer 12 Schritte schläft. retirement_batch_valid verwirft außerdem, wenn ein Nachbarkörper im Hüllquader Lage oder Schlafzustand ändert.
- Folge ist ein Kreis: Schutt bewegt sich, Körper bleiben wach, das Budget bleibt halb, der Schutt wird langsamer fertig, zurückgeführte Reste werden wieder zu Schutt.
- Im Lauf geprüft (Planer, eigener WASM-Bau von 87f242df mit SIMD, F4, 1.800 Schritte): Ohne die Halbierung schlafen nach 1.200 Schritten 56 von 141 Körpern statt 12 von 151, nach 1.500 Schritten 50 von 141 statt 15 von 150. Nach 1.800 Schritten sind aber wieder 100 von 113 wach, und der 95-%-Wert der Schrittzeit steigt von 13,5 auf 18,3 ms (Node). Die Halbierung ist also ein Glied des Kreises, nicht das einzige. Rohdaten: rohdaten/n7_halbierung/ neben BEFUND_Wach_ohne_Bewegung.md.
- Verlangt (zusätzlich zu N6 bis N8): Zähler im Schrittbericht, die den Kreis zeigen oder widerlegen: Kachelwechsel je Schritt; dadurch geweckte schlafende Körper; wache Körper, deren Einschlafzeit zurückgesetzt wurde; verworfene Vorbereitungen getrennt nach Grund (Gelände, Schutt, Landefläche, Nachbar bewegt oder geweckt, sonstige). Ein Körper wird nur geweckt, wenn sich eine Zelle ändert, die er berührt oder die ihn trägt. Ein schlafender Körper darf dabei nie in der Luft hängen bleiben (eigener Test: Schutt unter einem schlafenden Körper wegnehmen). Begründe im Bericht, ob die Halbierung des Budgets ab 80 wachen Körpern bleibt.

Zu N11 (rund 30 Bilder je Sekunde): Verdacht am Quelltext, nicht gemessen.
- Gezählt wird richtig: Es wurden wirklich nur halb so viele Bilder abgeschickt. Die Messschaltung wartet im Bildpfad nicht.
- Verdacht: index.ts lässt ein Bild aus, solange renderer.canRender() falsch ist (inFlight < queueLimit; queueLimit ist 2 für den Stadtblock). inFlight sinkt erst, wenn onSubmittedWorkDone zurückkommt. Kommt das erst nach ein bis zwei Bildwechseln, fällt jedes zweite Bild aus.
- Prüfung in fünf Minuten: in der Konsole die Zahl der requestAnimationFrame-Aufrufe je Sekunde zählen, mit und ohne measure=1, und die Summe skipped.gpuBusy der Bilder ansehen. Sind es 60 Aufrufe und 30 Bilder mit gpuBusy in gleicher Höhe, ist es das Tor. Sind es schon nur 30 Aufrufe, liegt es an Browser oder Bildschirm.
- Verlangt bleibt das Ergebnis aus N11. Wenn das Tor die Ursache ist: so ändern, dass bei freier Grafikkarte kein Bild ausfällt und bei echtem Rückstau weiter gebremst wird, und beides messen.

Nicht in dieser Nacharbeit, nur zur Kenntnis: Die Prüfsumme der Welt hängt heute davon ab, wie oft die Anzeige Änderungen abholt (take_changes leert Puffer, die in die Prüfsumme eingehen). Bitte in allen Vergleichen wie bisher nach jedem Schritt abholen und daran nichts ändern; das wird ein eigener Punkt im nächsten Kernpaket.
```

## 2. ChatGPT · Luftraster 5

```text
Hestia · Luftraster 5 · Verdrängung ohne Stapel, Ereignisse in Portionen

Projekt: Hestia Engine V2, Voxel-Engine im Browser (Rust-Kern als WASM, WebGPU). Zelle 0,125 m, zerstörbarer Kern 64 × 16 × 64 m, feste 60 Schritte je Sekunde. Enginetest ohne Spiel.
Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst docs/hestia/engine-v2/STAND.md im Branch docs/hestia-engine-v2-stand (Entscheidung E9; Einträge „Luftraster 3", „Luftraster 4" und „Was der Planer aus den vier Lieferungen vom 03.12. zieht").
Daten: Branch research/hestia-reports-2026-12-01, Ordner Luftraster_Explosion/ (Code und Vertrag; darauf aufbauen, Belegung nicht ändern).

Umfang: klein. Eine Frage, ein Rechenversuch, ein Bericht. Etwa eine Stunde.

Befund der Nachprüfung: Alle Läufe ließen sich bitgleich nachrechnen. Aber: Der verdrängte Rauch wird an der Lochkante gestapelt (30 m³ im Freien: alles in 157 Luftteilen, bis zur 9,6-fachen Dichte; schlimmster Fall 1.893-fach). Das Loch ist eine Raute. Das Ereignis kostet 8 bis 92 ms in einem einzigen Schritt, und die aktive Menge schrumpft nie wieder.

Aufgabe (nur ganze Zahlen, feste Reihenfolge, E9):
1. Verdrängte Menge nach außen verteilen statt stapeln: Kein Luftteil darf nach dem Ereignis mehr als das Doppelte der Dichte haben, die seine Umgebung vor dem Ereignis hatte. Größte Dichte für die neun Fälle als Tabelle, vorher und nachher.
2. Runde Front: Im Freien soll das Loch annähernd eine Kugel sein. Maß: größte Weite geteilt durch den Radius der gleich großen Kugel, vorher und nachher. Wände bleiben dicht, Türen offen; die bisherigen Gegenproben und der Eckenbeleg müssen weiter bestehen.
3. Ereignisarbeit in Portionen: Explosion und Granate als Auftrag mit fester Arbeit je Schritt, höchstens 30.000 besuchte Verbindungen je Schritt für alles zusammen (Ereignis, Ausgleich, Zerfall). Der Zustand zwischen den Portionen ist gültig und in der Bilanz. Zeigen, wie viele Schritte ein Ereignis dann braucht.
4. Aktive Menge schrumpft wieder: eine Ruheschwelle, unter der ein Luftteil zum Hintergrund zurückkehrt, mit Restkonto; die Bilanz bleibt exakt. Aktive Luftteile über die Zeit für alle Fälle.
5. Mehrere Ereignisse: drei Explosionen im selben Schritt und eine Explosion in der fertigen Granatenwolke, jeweils zwei Läufe bitgleich.
6. Messen: besuchte Verbindungen je Schritt (Mittel, Maximum), Zeit je Schritt nativ, Speicher, Mengenbilanz, Durchblick nach 0,1 / 1 / 3 / 10 s wie in Luftraster 3.

Lieferung: ein Bericht als .md, höchstens 15.000 Zeichen, Deutsch, einfache Sprache; jede Aussage als belegt, gerechnet oder Annahme; am Ende „Nicht gemacht". Höchstens ein ZIP bis 20 MB. Pushe beides direkt in den Branch research/hestia-reports-2026-12-01 in den neuen Ordner Luftraster_Portionen/ und ändere sonst nichts im Repository. Schreibe die Schlussnachricht erst nach dem Push und nenne den Commit. Scheitert der Push, gib den Bericht vollständig als Text aus.
```

## 3. ChatGPT · Luftraster 6

```text
Hestia · Luftraster 6 · Windschatten und Nachrechnen ohne festen Rand

Projekt: Hestia Engine V2, Voxel-Engine im Browser (Rust-Kern als WASM, WebGPU). Zelle 0,125 m, zerstörbarer Kern 64 × 16 × 64 m, feste 60 Schritte je Sekunde. Enginetest ohne Spiel.
Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst docs/hestia/engine-v2/STAND.md im Branch docs/hestia-engine-v2-stand (Entscheidung E9; Einträge „Luftraster 2", „Luftraster 4" und „Was der Planer aus den vier Lieferungen vom 03.12. zieht").
Daten: Branch research/hestia-reports-2026-12-01, Ordner Luftraster_Windkarte/ (Code und Grundkarte; darauf aufbauen) und Luftraster_Wind/ (frühere Referenz).

Umfang: klein. Eine Frage, ein Rechenversuch, ein Bericht. Etwa eine Stunde.

Befund der Nachprüfung: Die Windkarte ist billig und ließ sich bitgleich nachrechnen. Sie liefert aber kaum Windschatten: hinter Haus A 0,4 m/s in 0,5 m Abstand und schon 2,0 m/s in 4 m, bei 3,2 m/s Außenwind. Gegen die frühere Referenz ist der Wind in der Straße bei +X 181 % zu stark; diese Referenz hatte ihren Windschatten aber zum Teil vorgegeben. Das örtliche Nachrechnen mit festem Rand macht 48 % Fehler im unveränderten Innenraum nebenan.

Aufgabe (nur ganze Zahlen, feste Reihenfolge, E9):
1. Eine unabhängige Vergleichsrechnung, vorab und beliebig teuer: eine echte Strömungsrechnung mit Trägheit auf demselben Raster und derselben Belegung, bis sie sich nicht mehr ändert, für Wind aus +X und aus +Z. Sie ist der Maßstab, nicht die frühere Referenz.
2. Windschatten als billige Regel auf der fertigen Karte: je Luftteil ein Abschattungsfaktor aus der Belegung in Windrichtung (Höhe und Breite des Hindernisses, Abstand, weicher Auslauf). Die Kennwerte an Haus A einstellen und an Haus B und der Straße prüfen, nicht umgekehrt.
3. Güte an den sechs bisherigen Messorten und auf drei Linien hinter den Häusern gegen die Vergleichsrechnung aus Punkt 1: Geschwindigkeit in m/s und Abweichung in Prozent, für die Karte ohne und mit Regel.
4. Rauch und Nebel bleiben bilanzgenau, auch wenn das Feld durch die Regel nicht mehr frei von Quellen ist. Zeigen, wie groß der örtliche Fehler bei gleichmäßigem Nebel und bei der Rauchfahne wird.
5. Nachrechnen nach einer Weltänderung ohne festen Rand: Die Nachrechnung läuft in festen Portionen weiter nach außen, bis die Änderung unter eine Schwelle fällt. Fehler im Innenraum A nach dem Wandloch und nach dem Abriss gegen die volle Rechnung; Ziel unter 10 %.
6. Messen: besuchte Verbindungen und Zeit je Schritt, Vorabkosten, Speicher, zwei Läufe bitgleich.

Lieferung: ein Bericht als .md, höchstens 15.000 Zeichen, Deutsch, einfache Sprache; jede Aussage als belegt, gerechnet oder Annahme; am Ende „Nicht gemacht". Höchstens ein ZIP bis 20 MB. Pushe beides direkt in den Branch research/hestia-reports-2026-12-01 in den neuen Ordner Luftraster_Windschatten/ und ändere sonst nichts im Repository. Schreibe die Schlussnachricht erst nach dem Push und nenne den Commit. Scheitert der Push, gib den Bericht vollständig als Text aus.
```

## 4. ChatGPT · Regen 3

```text
Hestia · Regen 3 · Windwechsel ohne Neuaufbau

Projekt: Hestia Engine V2, Voxel-Engine im Browser (Rust-Kern als WASM, WebGPU). Zelle 0,125 m, zerstörbarer Kern 64 × 16 × 64 m, feste 60 Schritte je Sekunde. Enginetest ohne Spiel.
Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst docs/hestia/engine-v2/STAND.md im Branch docs/hestia-engine-v2-stand (Entscheidung E9; Einträge „Regen", „Regen 2" und „Was der Planer aus den vier Lieferungen vom 03.12. zieht").
Daten: Branch research/hestia-reports-2026-12-01, Ordner Regen_2/ (Code und Vertrag; darauf aufbauen).

Umfang: klein. Eine Frage, ein Rechenversuch, ein Bericht. Etwa eine Stunde.

Befund der Nachprüfung: Wandtreffer, örtliche Erneuerung und Nässebilanz stimmen und ließen sich bytegleich nachrechnen. Aber: Ein ganzer Windwechsel braucht 123.797 Schritte, also 34 Minuten Weltzeit. Es gehen nur die Neigungen 1:4 und 1:2, und diagonal ist der Regen steiler als auf den Achsen. Der Nässetakt kostet im Mittel 0,9 ms, einzelne Schritte 10 bis 19 ms. Der Muldenindex braucht 256 MiB.

Aufgabe (nur ganze Zahlen, feste Reihenfolge, E9):
1. Windwechsel ohne Neuaufbau: wenige feste Regenrichtungen dauerhaft halten (senkrecht und acht Himmelsrichtungen bei einer Neigung) und zwischen den nächsten überblenden, mit ganzzahligen Gewichten. Ein Wechsel soll in höchstens 2 Sekunden Weltzeit ankommen. Speicher je Karte und gesamt; zeigen, wie kompakt eine Karte gespeichert werden kann.
2. Güte der Überblendung gegen die exakt gerechnete Zwischenrichtung an der Prüfwand, an Haus A und im Regenschatten dahinter: Abweichung der Wassermenge je Fläche und Anteil der Flächen mit mehr als 25 % Abweichung.
3. Gleiche räumliche Neigung in allen acht Richtungen.
4. Nach einem Abriss alle gehaltenen Karten örtlich erneuern, die gerade benutzten zuerst: feste Arbeit je Schritt, Weltzeit bis alles fertig ist, für 17.536 und 80.000 Zellen.
5. Nässetakt mit festem Arbeitsmaß je Schritt: nur nasse und sich ändernde Flächen anfassen, den Rest reihum; kein Schritt über 1 ms nativ; die Bilanz bleibt exakt.
6. Muldenindex mit deutlich weniger Speicher (Ziel unter 32 MiB) bei gleichem Ergebnis.
7. Ein gemeinsamer Takt für Regenkarte, Mulden und Nässe, mit einer zweiten Änderung während eines laufenden Auftrags; zwei Läufe bytegleich.

Lieferung: ein Bericht als .md, höchstens 15.000 Zeichen, Deutsch, einfache Sprache; jede Aussage als belegt, gerechnet oder Annahme; am Ende „Nicht gemacht". Höchstens ein ZIP bis 20 MB. Pushe beides direkt in den Branch research/hestia-reports-2026-12-01 in den neuen Ordner Regen_3/ und ändere sonst nichts im Repository. Schreibe die Schlussnachricht erst nach dem Push und nenne den Commit. Scheitert der Push, gib den Bericht vollständig als Text aus.
```

## 5. ChatGPT · Wetterfeld 3

```text
Hestia · Wetterfeld 3 · Wetterlagen über Tage

Projekt: Hestia Engine V2, Voxel-Engine im Browser. Enginetest ohne Spiel.
Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst docs/hestia/engine-v2/STAND.md im Branch docs/hestia-engine-v2-stand (Entscheidungen E9 und E10; Einträge „Wetterfeld", „Wetterfeld 2" und „Was der Planer aus den vier Lieferungen vom 03.12. zieht").
Daten: Branch research/hestia-reports-2026-12-01, Ordner Wetterfeld_2/ (Code und Datenvertrag; darauf aufbauen, Bauart nicht ändern).

Umfang: klein. Eine Frage, ein Rechenversuch, ein Bericht. Etwa eine Stunde.

Befund der Nachprüfung: Mengen und Regenzeit stimmen jetzt und ließen sich bytegleich nachrechnen, auch mit 30 neuen Startwerten. Aber die Zeitstruktur stimmt nicht: Im gemäßigten Profil gibt es rund zehn Regenereignisse je Tag, und die längste Trockenzeit ist im Mittel 15 Stunden. Ursache: Das Feld zieht mit 3 m/s über den Ort, Muster von 8 km sind in 45 Minuten vorbei. Auf den Gitterlinien von 250 m bleibt ein Knick (rund zehnmal stärker als daneben). Gemäßigt hat 13,6 % Nebelzeit. Die Abnahme prüfte nur einen Ort.

Aufgabe:
1. Eine langsame Wetterlage über dem Schauerrauschen: ein zweites, großräumiges und langsames Feld (Hunderte Kilometer, Tage), das Feuchte und Bewölkung verschiebt. Alles bleibt eine reine Funktion aus Version, Startwert, Zeit und Befehlsliste.
2. Abnahme über die Zeitstruktur, je Profil 20 Startwerte × 60 Tage × 5 Orte (einer davon 50 km entfernt): Anteil der Tage ohne Regen, Regenereignisse je Regentag, mittlere Dauer eines Ereignisses, mittlere und längste Trockenzeit. Ziele: gemäßigt 40 bis 60 % Tage ohne Regen, längste Trockenzeit im Mittel 4 bis 10 Tage, 1 bis 4 Ereignisse je Regentag; feucht höchstens 30 % Tage ohne Regen, längste Trockenzeit 1 bis 3 Tage; trocken mindestens 90 % Tage ohne Regen, längste Trockenzeit mindestens 20 Tage. Regenzeit und Menge bleiben in den Zielbändern von Wetterfeld 2.
3. Gitterknick: ein Maß festlegen (Knick auf den 250-m-Linien gegen daneben), vorher und nachher; Ziel höchstens das 1,5-Fache. Regenkarten ohne Stufen.
4. Nebelzeit im gemäßigten Profil 3 bis 8 %, geprüft mit Startwerten, die nicht zum Einstellen benutzt wurden.
5. Gewitter als Teil der Lage: gehäuft an feuchten Tagen statt gleichmäßig verteilt; Verteilung über die Tage zeigen.
6. Außenwerte für den Kernrand auch in C++; Python und C++ bitgleich; zwei Läufe bytegleich.

Lieferung: ein Bericht als .md, höchstens 15.000 Zeichen, Deutsch, einfache Sprache; jede Aussage als belegt, gerechnet oder Annahme; am Ende „Nicht gemacht". Höchstens ein ZIP bis 20 MB. Pushe beides direkt in den Branch research/hestia-reports-2026-12-01 in den neuen Ordner Wetterfeld_3/ und ändere sonst nichts im Repository. Schreibe die Schlussnachricht erst nach dem Push und nenne den Commit. Scheitert der Push, gib den Bericht vollständig als Text aus.
```

## 6. ChatGPT · Tragfähigkeit in ganzen Zahlen

```text
Hestia · Tragfähigkeit · Regel R an der Basis in ganzen Zahlen

Projekt: Hestia Engine V2, Voxel-Engine im Browser (Rust-Kern als WASM, WebGPU). Zelle 0,125 m, feste 60 Schritte je Sekunde, Arbeitsbudget 6.000 Einheiten je Schritt. Enginetest ohne Spiel.
Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst docs/hestia/engine-v2/STAND.md im Branch docs/hestia-engine-v2-stand (Entscheidungen E9 und E10; Einträge „Regel R, Lastrechnung über begrenzte Auflagerkräfte" und „Regeln D und S"; Abschnitt 7, Punkt „Tragfähigkeit, Stufe 1"). Lies danach im selben Branch docs/hestia/engine-v2/recherche/2026-12-03-pruefungen/BEFUND_Tragfaehigkeit_Vorarbeit.md (so entscheidet der Kern heute, mit Stofftabelle).
Daten: Branch research/hestia-reports-2026-12-01, im Wurzelordner: Hestia_Regel_R_Bericht_2026-12-01.md, Hestia_R_README_2026-12-01.md, Hestia_R_Code_und_Eingaben_2026-12-01.zip (Code, Eingaben, Kataloge der Abbaustufen), Hestia_R_Messungen_und_Bilder_2026-12-01.zip (Rohrechnungen und Zeugen), dazu Hestia_Regeln_D_S_Bericht_2026-12-01.md.

Umfang: klein. Eine Frage, ein Rechenversuch, ein Bericht. Etwa eine Stunde.

Ausgangslage: Regel R an der Basis (begrenzte Druckkräfte unter einem aufliegenden Stück) trifft 26 von 27 Abbaustufen und übersieht keinen Bruch. Sie liegt aber nur in Python mit Bruchrechnung und einem Gleichungslöser vor. Der Kern braucht sie in ganzen Zahlen, in fester Reihenfolge, unterbrechbar und mit bekanntem Arbeitsmaß. Die heutige Kernregel prüft den Schwerpunkt gegen die Aufstandsfläche in Gleitkomma; jeder Kontakt zählt gleich, die Tragkraft spielt keine Rolle.

Aufgabe (nur ganze Zahlen, feste Reihenfolge, E9):
1. Regel R an der Basis als Entscheider ohne Gleichungslöser. Eingabe: Masse und Schwerpunkt des Stücks und die Kontaktzellen mit Tragkraft je Zelle, alles ganze Zahlen. Drei Ausgänge: trägt, trägt nicht, offen. „Trägt nicht" nur, wenn es bewiesen ist. Exakt für kleine Kontaktzahlen, ein billiger Beweis in beide Richtungen für große; „offen" zählen und begründen.
2. Prüfung hängender Teile auf Zug (das Stück hängt unter seiner Befestigung), in derselben Bauart.
3. Ergebnis an den 27 Abbaustufen der sechs Testbauwerke und an den drei Stadtgebäuden: richtig, Fehlbruch, übersehen, offen; verglichen mit der heutigen Kernregel (24 / 1 / 2) und mit R an der Basis aus dem Bericht (26 / 1 / 0).
4. Tragkraft je Stoff: Vorschlag für Druck- und Zugwerte der 15 Stoffe der Engine als ganze Zahlen, mit Begründung; dazu, wie empfindlich das Ergebnis auf ±30 % reagiert.
5. Arbeitsmaß: besuchte Zellen und Kontakte je Prüfung; die Prüfung ist in Portionen von 6.000 Einheiten unterbrechbar und liefert dasselbe Ergebnis; Zahlen für Stücke mit 1.000, 30.000 und 300.000 Zellen. Was kann nach einem Eingriff wiederverwendet werden?
6. Überlauf: zeigen, dass alle Zwischenwerte in 64 Bit passen, oder sagen, wo 128 Bit nötig sind.
7. Zwei unabhängige Fassungen (Python und C++ oder Rust) bitgleich; gedreht und gespiegelt gleiches Urteil.

Lieferung: ein Bericht als .md, höchstens 15.000 Zeichen, Deutsch, einfache Sprache; jede Aussage als belegt, gerechnet oder Annahme; am Ende „Nicht gemacht". Höchstens ein ZIP bis 20 MB. Pushe beides direkt in den Branch research/hestia-reports-2026-12-01 in den neuen Ordner Tragfaehigkeit_R_Ganzzahl/ und ändere sonst nichts im Repository. Schreibe die Schlussnachricht erst nach dem Push und nenne den Commit. Scheitert der Push, gib den Bericht vollständig als Text aus.
```
