# Übernahme-Auftrag „Tempo und Ruhe" (Planer, 11.12.2026)

Auftrag für einen neuen lokalen Agenten, der die Kernarbeit übernimmt. Der Text im Block ist zum Kopieren gedacht. Die Zahlen darin stammen aus `BEFUND_Letztstand.md` und den Rohdaten in diesem Ordner.

```text
ÜBERNAHME-AUFTRAG · Hestia Engine V2 · Kernpaket „Tempo und Ruhe"
Vom Planer, 11.12.2026. Für einen neuen lokalen Agenten auf dem Tischrechner (Ryzen 9 7950X3D, RX 7900 XTX).

Du übernimmst die Kernarbeit an Hestia Engine V2 von einem anderen Agenten und hast keinen Vorkontext. Alles Nötige steht hier oder in den genannten Dateien. Mit dem Eigentümer sprichst du Deutsch, in einfacher Sprache.


1. WORUM ES GEHT

Wunsch des Eigentümers: Zerstörung wie in Teardown. Etwas bricht, fällt, bleibt liegen und ist dann sofort wieder festes Gelände („hart"). Das soll auch bei großen Einstürzen gelten, ohne dass die Welt langsamer wird.

Heute ist es so: Trümmer bleiben minutenlang als Rechenkörper liegen, Flugschutt wartet bis zu anderthalb Minuten auf seine Ablage, und die Schritte sind dabei langsam.

Dein Auftrag, in dieser Reihenfolge:
  Teil 1, Fehler: Ein Trümmerstück, das liegen bleibt, ist nach rund einer Sekunde festes Gelände. Flugschutt wird ohne Wartezeit abgelegt.
  Teil 2, Tempo: Der Kern wird deutlich schneller, vor allem seine eigene Arbeit (Schutt und Rückführung).


2. DAS PROJEKT IN KÜRZE

- Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst AGENTS.md; die Regeln dort gelten.
- Kern: Rust in engine/hestia-core, läuft als WASM in einem Worker. Die Physikbibliothek (Rapier und Parry) liegt angepasst im Repo unter engine/hestia-core/vendor/. Bau unter Windows: engine/hestia-core/build.ps1. Es gibt vier Bauarten (scalar, simd, threaded-scalar, threaded-simd), ausgeliefert unter apps/weltraum-browser/public/engine-v2/<Bauart>/.
- Die Welt besteht aus Zellen von 0,125 m. Der Kern rechnet fest 60 Schritte je Sekunde. Seine eigene Arbeit läuft über ein Budget von 6.000 Einheiten je Schritt; das soll rund 6 ms entsprechen.
- Regeln der Schuttschicht (sie bleiben, wie sie sind): Eine Zelle ist leer, fest oder lose. Abgebrochenes fliegt als Körper (Physik) oder als Paket (bis 64 Zellen auf einer Wurfbahn). Pakete werden als lose Zellen abgelegt. Lose Zellen rutschen bis zum Böschungswinkel und tragen nichts. Ruhende Körper werden ins Gelände zurückgeführt, also fest; Zellen ohne Auflage werden dabei lose. Verloren geht nur, was aus der Welt fällt. Die Bilanz je Stoff in Zellen und Masse stimmt in jedem Schritt.
- Rollen: Der Planer (in der Cloud) schreibt Aufträge und prüft Lieferungen gegen Rohdaten und eigene Läufe. Er führt docs/hestia/engine-v2/STAND.md auf dem Branch docs/hestia-engine-v2-stand. Du lieferst Branch, Bericht und Rohdaten.


3. BASIS UND SCHREIBBEREICH

- Basis: Branch feature/hestia-engine-v2-schutt-1b, Commit 027280e6. Das ist eine unfertige Nacharbeit deines Vorgängers (Teilstand vom 03.12.).
- Vorher sichern: Prüfe im lokalen Arbeitsverzeichnis des Vorgängers (frag den Eigentümer nach dem Ordner, falls du nicht schon darin arbeitest), ob dort ungesicherte Änderungen, ungepushte Commits oder Stashes liegen (git status, git stash list, git log origin/feature/hestia-engine-v2-schutt-1b..HEAD). Wenn ja: nichts verwerfen. Als Commit auf einen Branch backup/schutt-1b-lokal-2026-12-11 legen, pushen und im Bericht auflisten, was darin ist. Übernimm daraus nur einzelne Änderungen, und nur mit eigener Messung vorher und nachher.
- Dein Branch: feature/hestia-engine-v2-tempo-1, abgezweigt von 027280e6.
- Schreiben darfst du in:
    engine/hestia-core/ (Kern und Tests; vendor/ nur wenn nötig, jede Änderung dort einzeln im Bericht begründen)
    apps/weltraum-browser/public/engine-v2/ (die vier WASM-Ausgaben)
    apps/weltraum-browser/src/engine-v2/protocol.ts, simulation.worker.ts und coreSelection.ts (nur soweit Schrittbericht und Protokoll es brauchen)
    apps/weltraum-browser/tests/engine-v2/ (Messläufe)
    docs/hestia/engine-v2/phase-4/tempo-1/ (Bericht, Rohdaten, Werkzeuge, Bilder)
- Nicht anfassen: main, STAND.md, package.json und Lockfiles, alle anderen Dateien unter apps/weltraum-browser/src/engine-v2/ (Renderer, Shader, Partikel, Standorte, Ordner umwelt/), engine/hestia-umwelt/ und apps/weltraum-browser/public/engine-v2-umwelt/. Dort arbeitet gleichzeitig ein zweiter Agent an Wetter, Wasser, Luft und Aussehen (Branch feature/hestia-engine-v2-welt-1). Er liest die Zelländerungen deines Kerns aus der Worker-Meldung (Feld changes in protocol.ts): Form und Inhalt dieses Felds bleiben erhalten; brauchst du eine Änderung daran, dann nur abwärtsverträglich und im Bericht genannt. Kein Merge, kein Pull-Request.


4. ZUERST LESEN

  a) AGENTS.md
  b) STAND.md vom Branch docs/hestia-engine-v2-stand: Abschnitt 1 (Ziele, Entscheidungen E8 bis E10), in Abschnitt 5 die Einträge „Schuttschicht, Stufe 1" und „Schuttschicht 1b", dazu Abschnitt 7 und 8.
  c) docs/hestia/engine-v2/phase-4/schutt-1b/BERICHT.md auf der Basis (Teilbericht des Vorgängers).
  d) Vom Branch docs/hestia-engine-v2-stand den Ordner docs/hestia/engine-v2/recherche/2026-12-11-letztstand/: BEFUND_Letztstand.md, rohdaten/, werkzeuge/ (sieben Messskripte für Node mit LIESMICH.txt).
  e) Bei Bedarf aus recherche/2026-12-03-schutt-1-ursache/: BEFUND_Wach_ohne_Bewegung.md und BEFUND_Bodenplatte.md.
Den Stand-Branch holst du am einfachsten als zweites Arbeitsverzeichnis: git fetch origin, dann git worktree add ../hestia-stand origin/docs/hestia-engine-v2-stand.


5. AUSGANGSSTAND, GEMESSEN

Vom Planer am 11.12. gemessen: das ausgelieferte simd-WASM von 027280e6 in Node, seriell, auf einem Cloud-Rechner. Die Bestandszahlen (Körper, Zellen, Pakete, lose, verloren, Schritt der Ruhe) müssen auf deinem Rechner genauso herauskommen, die Zeiten nicht.

Viadukt (Stadtblock, eine Kugel in Schritt 30, 6.000 Schritte, also 100 Sekunden):
- Der Einsturz ist um Schritt 900 vorbei (7 von 122 Körpern wach).
- Ab Schritt 2.400 wird nichts mehr fest. 108 Körper mit 40.196 Zellen bleiben bis Schritt 6.000 liegen, in 3.600 Schritten gibt es keine einzige Rückführung.
- Am Ende sind 1.226 Pakete nicht abgelegt. Das älteste wartet 5.499 Schritte.
- Wartezeit bis fest (vom letzten bewegten Schritt bis zur Rückführung) bei den 64 zurückgeführten Körpern: Median 87, 95-%-Wert 408, längste 497 Schritte. Von den 108 liegenden Körpern liegen 94 seit über 600 Schritten still.
- 61,9 % aller Arbeitseinheiten des Laufs gehen in Vorbereitungen der Rückführung, die verworfen werden (18,95 von 30,64 Millionen). Nach Schritt 2.400 nimmt die Rückführung 78 % des Budgets und liefert nichts.
- Die Körper wachen im Lauf 24.015-mal auf.
- Verlorene Zellen: 0. Das hat dein Vorgänger behoben (vorher 1.936).
- Zeit auf dem Cloud-Rechner: Summe 65,4 s (der ältere Stand 87f242df brauchte 34,5 s), schlechteste Sekunde 18,5 ms je Schritt, längster Schritt 31,4 ms, 320 Schritte über 16,7 ms. Anteile: Schutt 39 %, Rückführung 30 %, Physik 28 %.

Kugelfall (Halle, 120 Kugeln bis Schritt 1.191, 4.200 Schritte):
- Alles ist fest oder lose ab Schritt 2.155, also 964 Schritte nach der letzten Kugel.
- Wartezeit bis fest bei 329 Körpern: Median 359, 95-%-Wert 994, längste 1.154 Schritte. Nur 59 von 329 werden innerhalb von 60 Schritten fest.
- Von Schritt 1.500 bis 1.800 liegen 225 Körper da, und keiner wird fest. In dieser Zeit wachen sie 5.154-mal auf.
- 16.897 Notablagen. Das älteste Paket wartet 1.588 Schritte.
- 342 Zellen fallen seitlich über die Kante der Bodenplatte aus der Welt. Das ist erlaubt und wird gemeldet.
- Zeit auf dem Cloud-Rechner: Summe 30,9 s, schlechteste Sekunde 32,9 ms je Schritt, längster Schritt 63,2 ms, 719 Schritte über 16,7 ms. Anteile bis Schritt 2.400: Physik 58 %, Schutt 29 %, Rückführung 7 %.


6. DIE FEHLERKETTE

Belegt mit den Zählern des Kerns. Fundstellen in engine/hestia-core/src, Stand 027280e6. Die Glieder (a) bis (e) greifen ineinander; welcher Anteil auf welches Glied entfällt, ist nicht einzeln gemessen.

(a) Schutt weckt liegende Körper. LooseCollision::project (physics/rubble_collision.rs, ab Zeile 97) weckt jeden schlafenden Körper, der eine geänderte lose Zelle berührt, auch wenn dort nur Schutt dazukommt. Dazu tauscht jede Änderung die Stoßform einer Kachel von 4 × 4 × 4 Zellen aus, und die Physik weckt, was mit dieser Kachel in Kontakt steht, samt der ganzen Kontaktinsel. Gezählt am Viadukt: 475 direkte Wecker durch Schutt, 24.015 Aufwachvorgänge insgesamt.
(b) Die Rückführung arbeitet mit einem einzigen großen Stapel. begin_retirement (physics.rs, ab Zeile 5835) nimmt alle zusammenhängenden schlafenden Körper zusammen; Mindestschlaf 12 Schritte (RETURN_AFTER_STEPS). Am Viadukt liegen rund 100 Körper mit 40.000 Zellen in einem Haufen. Eine Vorbereitung dauert dort bis zu 656 Schritte, kostet bis zu 3,3 Millionen Einheiten und wird als Ganzes verworfen, sobald ein Nachbar aufwacht oder sich die Landefläche ändert (im Schrittbericht: retirementDiscardsByReason mit neighborMovedOrWoken und landingSurface). Wegen (a) passiert das immer wieder.
(c) Weltweite Sperre. Körper, die nur auf anderen Körpern liegen, werden nur dann gemeinsam fest, wenn in der ganzen Welt kein Paket mehr unterwegs und keine lose Zelle aktiv ist (settled_internal_support_only, physics.rs:6204). Am Viadukt ist das nie der Fall.
(d) Der Schutt kommt zu kurz. Solange (b) läuft, bleibt dem Schutt kaum mehr als sein fester Anteil von einem Sechstel des Budgets. Pakete, deren Landeplatz liegende Körper belegen, kommen über die Notablage unter (rubble/ground.rs: advance_emergency_deposit ab Zeile 1326, next_emergency_cell ab Zeile 230). Jede Ablage ändert wieder eine Kachel, siehe (a).
(e) Budgethalbierung. Ab 80 wachen Körpern gibt es nur 3.000 statt 6.000 Einheiten (physics.rs:2651). Sie ist ein Glied der Kette, nicht die Ursache: Im Versuch des Planers (am älteren Stand 87f242df) schlafen ohne sie mehr Körper, die langen Schritte werden aber länger.
(f) Zitterkörper. Am Viadukt bleibt Körper 181 (242 Zellen, Mitte 1,08 m hoch) dauerhaft wach. Er bewegt sich in 60 Schritten 1,4 m hin und her und ist am Ende nur 1 bis 2 cm versetzt; gemeldete Geschwindigkeit unter 0,03 m/s. Körper 147 (34 Zellen) kippelt dauerhaft mit rund 0,3 m/s. Vier weitere kleine Körper (113, 130, 154, 182) sind dauernd wach, ohne sich zu bewegen. Die Ursache ist offen.
(g) Preise. Die Schuttarbeit kostet in einzelnen Schritten 20 bis 22 ms bei weniger als 6.000 Einheiten (Cloud-Rechner, zum Beispiel Viadukt Schritt 1.578). Die Einheiten bilden die echte Zeit dort nicht ab.
(h) Aus dem Bericht des Vorgängers, vom Planer nicht nachgemessen: Hausprüfung FAIL (nach der Rückführung von 30 Körpern wachen die 61 anderen derselben Insel auf; Ruhe nach 253 statt 120 Schritten). H2 in Originalgeometrie FAIL. Im nativen Kugelfall sechs schlafende Körper, die das Raster nie annimmt. Die Punkte J und K seiner Abnahme sind nie gelaufen, M ist FAIL.

Im Bild, nicht geprüft: Ruhende Körper werden in Geländefarbe gezeichnet. Wenn sie ständig aufwachen, kann das als Flackern sichtbar sein. Bitte ansehen und im Bericht beschreiben.


7. ANSATZPUNKTE

Das sind Hinweise, keine Vorschrift. Du entscheidest den Weg. Abgenommen wird das Ergebnis.

- Wecken nur, wenn eine Auflage wegfällt. Schutt, der neben oder auf einem liegenden Körper landet, weckt ihn nicht.
- Ruhe je Körper statt je Insel. Der Kern zählt ruhige Schritte je Körper schon selbst (quiet_contact_steps, update_sleep_threshold in physics.rs ab Zeile 686). Ein ruhiger, gestützter Körper kann fest werden, ohne dass erst die ganze Insel schläft.
- Rückführung in kleinen Stücken von unten nach oben, die in wenigen Schritten fertig werden. Geprüfte Arbeit behalten, nur betroffene Körper neu prüfen. Wird ein Körper fest, wachen seine Nachbarn nicht auf, solange ihre Auflage gleich bleibt.
- Die weltweite Sperre aus (c) durch eine örtliche ersetzen.
- Pakete, deren Landeplatz ein liegender Körper belegt: in einem Zug auf oder neben dem Körper ablegen, statt zellenweise über belegte Plätze zu suchen.
- Budget: Arbeit, die fertig wird, zuerst. Preise an der echten Zeit eichen.
- Danach neu messen. Was dann in der Einsturzphase bleibt, ist vor allem die Physik mit vielen wachen Körpern. Schnelles Festwerden senkt genau diese Zahl.


8. ARBEITSSCHRITTE

Schritt 0, Ausgang nachstellen. Kopiere die sieben Messskripte aus werkzeuge/ in deinen Berichtsordner (Endung .txt entfernen) und lass sie auf 027280e6 laufen, mit apps/weltraum-browser/public/engine-v2/simd und apps/weltraum-browser/src/engine-v2/city/city-block.bin. Die Bestandszahlen aus Abschnitt 5 müssen genau stimmen. Die Zeiten deines Rechners sind ab jetzt dein Vorher-Wert. Miss dazu einmal im Browser (Bauart und Threadzahl wie im Produkt) Viadukt, Kugelfall und Hallendach als Vorher-Wert.

Schritt 1, Teil 1 (sofort fest). Eine Ursache nach der anderen. Nach jeder Änderung die Node-Skripte laufen lassen und Vorher und Nachher festhalten. Je belegter Verbesserung ein Commit.

Zwischenstand: Wenn die Punkte B bis F der Abnahme in Node stehen, pushen und dem Eigentümer drei Sätze mit den Zahlen schreiben. Nicht anhalten, weiter mit Schritt 2.

Schritt 2, Teil 2 (Tempo). Erst messen, wo die Zeit jetzt bleibt (Skript zeit_verteilung und ein Profil deiner Wahl), dann die größten Posten angehen. Erst die eigene Arbeit des Kerns, danach die Physik.

Schritt 3, Abnahme. Alle vier Bauarten bauen, die Punkte der Abnahme im Browser auf dem Tischrechner messen, Bericht schreiben, pushen.


9. ABNAHME

Jede Zeile bekommt PASS, FAIL oder NICHT MESSBAR mit Grund, dazu die gemessene Zahl und die Datei mit den Rohdaten. Node heißt: Bauart simd, seriell, Viadukt 6.000 Schritte und Kugelfall 4.200 Schritte.

A. Ausgang nachgestellt: Bestandszahlen aus Abschnitt 5 auf deinem Rechner genau getroffen.
B. Sofort fest (wartezeit.mjs, Node): Je Körper vergehen vom letzten bewegten Schritt bis zur Rückführung bei 95 % der Körper höchstens 60 Schritte, beim langsamsten höchstens 120. Am Laufende liegt kein Körper länger als 120 Schritte still, ohne fest zu sein. In den Browserläufen bleibt maxSleepingBodyAgeSteps in jedem Schritt unter 60.
C. Kein Paket wartet: oldestPacketWaitSteps bleibt in jedem Schritt unter 300.
D. Ruhe erreicht: Viadukt und Kugelfall haben spätestens ab Schritt 1.500 keine Körper, keine Pakete und keine aktiven losen Zellen mehr, und das bleibt bis zum Laufende so. Dauert die echte Bewegung nachweislich länger, gilt: spätestens 180 Schritte nach der letzten Lageänderung eines Körpers.
E. Kein Leerlauf: Höchstens 10 % der verbrauchten Einheiten eines Laufs gehen in Arbeit, die verworfen wird (Rückführung und Ablagesuche zusammen).
F. Bilanz und Grenzen wie bisher: Zell- und Massenbilanz je Stoff in jedem Schritt. Kein Schritt über 6.000 Einheiten. Am Viadukt 0 verlorene Zellen. Im Kugelfall nur Verluste über die Plattenkante, jeder als Ereignis gemeldet.
G. Gleichlauf: Je Bauart zwei Läufe mit gleicher Prüfsumme in den Schritten 300, 600, 1.200, 3.000 und am Ende. Seriell und 1, 2, 4, 6 Threads liefern dieselbe Prüfsumme. Aufzeichnungen neu gebunden und fehlerfrei wiedergegeben (das ist Punkt J des Vorgängers).
H. Regeln halten: Die nativen Prüfungen B bis I des Vorgängers bleiben grün. H2 in Originalgeometrie und die Hausprüfung werden grün, oder sie stehen mit Ursache und Zahlen als FAIL im Bericht.
I. Tempo im Produkt (Tischrechner, sichtbarer Chrome, Bauart und Threadzahl so, wie der Kern sie beim Start selbst wählt, im Bericht genannt): In allen Pflichtszenen (Punkt K des Vorgängers, dazu Viadukt, Kugelfall, Hallendach, Hausprüfung) kein Schritt über 16,7 ms und die schlechteste Sekunde im Mittel höchstens 8 ms je Schritt.
J. Eigene Arbeit (Tischrechner, Node, simd seriell): Alles, was über das Budget läuft, kostet in keinem Schritt mehr als 6 ms. Je Arbeitsart höchstens 1 ms je 1.000 Einheiten im 99-%-Wert.
K. Tempo im Vergleich (Node, gleicher Rechner, je drei Läufe nacheinander, der mittlere zählt): Summe der Schrittzeiten höchstens die Hälfte deines Vorher-Werts (Ziel: ein Drittel). Schlechteste Sekunde und längster Schritt höchstens zwei Drittel.
L. Sichtbar: Je vier Bilder von Viadukt, Kugelfall und Hallendach in den Schritten 300, 600, 900 und 1.500, vorher und nachher nebeneinander. Dazu ein Satz, ob liegende Stücke flackern oder beim Festwerden springen.


10. REGELN

- Kein vorgetäuschter Fortschritt. Fest wird nur, was wirklich ruht und aufliegt. Bewegte Stücke werden nicht eingefroren, Geschwindigkeiten nicht auf null gesetzt, Stücke nicht versetzt. Die einzige erlaubte Lageänderung ist das Einrasten ins Zellraster bei der Rückführung; die größte Abweichung dabei steht im Bericht.
- Trümmer verschwinden nicht. Kein Löschen, kein Ausblenden, keine kleineren Szenen, keine geänderten Bruchregeln oder Stoffwerte.
- Die Regeln, wann eine Zelle bei der Rückführung fest und wann sie lose wird, bleiben unverändert. Stücke werden nicht zu Schutt gemacht, nur damit sie schneller fertig sind.
- Gleiche Eingaben ergeben auf jedem Rechner dieselbe Welt (Entscheidung E10). Entscheidungen des Kerns hängen nie von gemessener Zeit ab, nur von Einheiten und Zählern.
- Das Budget bleibt hart: nie über 6.000 Einheiten je Schritt. Nichts wartet ohne Grenze; was wartet, steht mit Alter im Schrittbericht.
- Nicht Teil dieses Auftrags und nicht als Abkürzung erlaubt: Vorgriff bei der Stoßprüfung (soft CCD) und Zeitscheiben der Physik in der Stadt. Beides hat der Planer gemessen; es ändert den Ablauf des Einsturzes oder kostet das 2,2-Fache der Schrittzeit. Ebenso nicht: Tragfähigkeit, Große Welt, Wasser, Zusammenführung mit der Bildlinie.
- Ruheschwellen darfst du ändern, wenn du belegst, dass kein Stück in der Bewegung einfriert.
- Messen: Läufe nie gleichzeitig, auch nicht mit Messläufen des Bild-Agenten auf demselben Rechner (Absprache über den Eigentümer). Netzbetrieb, Hintergrundlast notieren. Bewertet werden die schlechteste Sekunde und der längste Schritt, kein Perzentil über den ganzen Lauf. Fehlversuche bleiben in den Rohdaten.
- Bildtakt nur an einem echten Bildschirm mit mindestens 60 Hz messen. Dein Vorgänger hat über eine Fernsitzung mit 32 Hz gemessen und deshalb FAIL bekommen. Prüfe vorher, auf welchem Bildschirm das Chrome-Fenster liegt. Geht es nur über die Fernsitzung, gelten die Kernzeiten trotzdem, und der Bildtakt wird NICHT MESSBAR.
- Wenn ein Ziel nach ernsthaftem Versuch nicht erreichbar ist: Ziel nicht umdeuten. FAIL eintragen, mit erreichter Zahl, Ursache und Vorschlag.
- Kleine Commits, eine Ursache je Commit, regelmäßig pushen. Kein Force-Push.


11. LIEFERUNG

- Branch feature/hestia-engine-v2-tempo-1 auf GitHub, mit genanntem Commit.
- docs/hestia/engine-v2/phase-4/tempo-1/BERICHT.md: oben die Tabelle A bis L. Dann je Änderung Ursache, geänderte Dateien, Zahlen vorher und nachher. Je Szene, vorher und nachher: wie viele zurückgeführte Zellen fest wurden und wie viele lose (returnStats). Dann offene Punkte. Am Ende fünf Sätze in einfacher Sprache: Was sieht der Eigentümer jetzt anders?
- Rohdaten: Ausgaben der Messskripte vorher und nachher, Browserläufe, Bilder. Alles zusammen unter 30 MB.
- Kurzmeldung an den Eigentümer: Commit, Tabelle, offene Punkte.

Danach anhalten.
```
