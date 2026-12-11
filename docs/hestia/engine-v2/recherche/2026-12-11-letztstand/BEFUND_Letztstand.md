# Letztstand der Kernlinie und warum Trümmer nicht fest werden (Planer, 11.12.2026)

Anlass: Der Eigentümer will einen neuen Agenten einsetzen. Hauptziele: Trümmer sollen sofort fest („hart") werden, und alles soll viel schneller laufen. Dieser Befund hält fest, was vorliegt, was gemessen wurde und wo die Ursache sitzt. Der Auftrag dazu steht in `AUFTRAG_Uebernahme_Tempo_und_Ruhe.md`.

## 1. Was vorliegt

- Neuester Stand der Kernlinie: Branch `feature/hestia-engine-v2-schutt-1b`, Commit `027280e6` vom 03.12., 21:12 Uhr. Vier Commits auf der Basis `3fed6c06`. Seitdem kam nichts mehr.
- Der Bericht dort (`docs/hestia/engine-v2/phase-4/schutt-1b/BERICHT.md`) ist ein Teilstand und wurde nie abgeschlossen. Seine eigene Tabelle: A Teilprüfung, B bis I nativ PASS, **J und K nie gelaufen**, L Teilvergleich, **M FAIL**. Dazu nativ FAIL: H2 in Originalgeometrie und die Hausprüfung.
- Was die Nacharbeit gebracht hat: neues Ablageverfahren in einem Zug (nativ 10.000 Zellen in 62,5 ms; die erste Lieferung brauchte laut ihrem Bericht 808 ms), eine Bodenmaske, durch die am Viadukt nichts mehr unter die Welt fällt, neue Zähler im Schrittbericht (Gründe für verworfene Rückführungen, Wecker durch Schutt).
- N11 (halbe Bildrate) hat der Vorgänger geklärt: Das Chrome-Fenster lag auf dem Bildschirm einer Fernsitzung mit 32 Hz. Die Vermutung des Planers (Anzeige lässt Bilder aus) war falsch.
- Bildlinie unverändert (`feature/hestia-engine-v2-bild-1` @ `61a05973`). Im Berichte-Branch liegen sechs neue Lieferungen von ChatGPT (Stand `76ae298c`), noch nicht ausgewertet.

## 2. Messweg

Ausgeliefertes SIMD-WASM beider Stände in Node, seriell, auf dem Cloud-Rechner des Planers; Einzelheiten in `rohdaten/messweg.txt`, Skripte in `werkzeuge/`. Zwei Szenen: Viadukt F4 (6.000 Schritte) und Kugelfall (4.200 Schritte). Die Bestandszahlen waren je Kern in zwei Läufen gleich. Nicht gemessen: Browser, Threads, Bauart ohne SIMD, nativer Bau, Hallendach, Hausprüfung.

## 3. Ergebnis in Zahlen

| | alt `87f242df` | neu `027280e6` |
|---|---|---|
| **Viadukt, 6.000 Schritte** | | |
| verlorene Zellen | 1.936 | 0 |
| Körper am Ende | 92 mit 28.229 Zellen | 108 mit 40.196 Zellen |
| Pakete am Ende | 3.750 | 1.226 |
| alles fest oder lose | nie | nie |
| Summe der Schrittzeiten | 34,5 s | 65,4 s |
| schlechteste Sekunde, je Schritt | 16,5 ms | 18,5 ms |
| längster Schritt | 25,7 ms | 31,4 ms |
| Schritte über 16,7 ms | 46 | 320 |
| **Kugelfall, 4.200 Schritte** | | |
| verlorene Zellen (über die Plattenkante) | 369 | 342 |
| alles fest oder lose | nie (am Ende 2 Körper, 4.298 Pakete) | ab Schritt 2.155 |
| Summe der Schrittzeiten | 29,0 s | 30,9 s |
| schlechteste Sekunde, je Schritt | 28,2 ms | 32,9 ms |
| längster Schritt | 47,3 ms | 63,2 ms |
| Schritte über 16,7 ms / über 33,3 ms | 301 / 17 | 719 / 44 |

Urteil: Die Verluste am Viadukt sind behoben, und die Halle kommt jetzt zur Ruhe. Der Viadukt kommt weiterhin nicht zur Ruhe, und der neue Stand ist langsamer als der alte (Viadukt fast doppelt so viel Rechenzeit). **Nicht abnahmefähig.**

Wartezeit bis fest im neuen Stand (`wartezeit.mjs`: Schritte vom letzten bewegten Schritt eines Körpers bis zu seiner Rückführung):

- Viadukt: 64 Körper zurückgeführt, Median 87, 95-%-Wert 408, längste 497 Schritte. 108 Körper liegen am Ende noch, 94 davon seit über 600 Schritten still.
- Kugelfall: 329 Körper zurückgeführt, Median 359 (sechs Sekunden), 95-%-Wert 994, längste 1.154 Schritte. Nur 59 von 329 innerhalb von 60 Schritten.

## 4. Warum die Trümmer nicht fest werden

Der Viadukt ist um Schritt 900 eingestürzt (7 von 122 Körpern wach). Danach läuft eine Schleife, die sich selbst erhält. Ab Schritt 2.400 wird bis Schritt 6.000 kein einziger Körper mehr zurückgeführt (`rohdaten/f4_1b_zaehler.txt`).

1. **Schutt weckt liegende Körper.** `LooseCollision::project` (`physics/rubble_collision.rs:97`) weckt jeden schlafenden Körper, der eine geänderte lose Zelle berührt, auch wenn dort nur Schutt dazukommt. Jede Änderung tauscht zudem die Stoßform einer Kachel von 4 × 4 × 4 Zellen. Gezählt am Viadukt: 475 direkte Wecker durch Schutt, 24.015 Aufwachvorgänge insgesamt. Im Fenster 2.941 bis 3.000 waren 67 von 108 Körpern mindestens die halbe Zeit wach; 64 davon haben sich dabei um höchstens 2 mm bewegt (`rohdaten/f4_1b_wache.txt`).
2. **Die Rückführung arbeitet mit einem großen Stapel und wird immer wieder verworfen.** `begin_retirement` (`physics.rs:5835`) nimmt alle zusammenhängenden schlafenden Körper zusammen. Eine Vorbereitung dauerte bis zu 656 Schritte und kostete bis zu 3,3 Millionen Einheiten. Von 105 Vorbereitungen wurden 60 verworfen (Gründe: Nachbar bewegt oder geweckt, Landefläche geändert). 18,95 von 30,64 Millionen Arbeitseinheiten des Laufs (61,9 %) gingen in verworfene Vorbereitungen. Nach Schritt 2.400 nahm die Rückführung 78 % des Budgets und lieferte nichts.
3. **Weltweite Sperre.** Körper, die nur auf anderen Körpern liegen, werden nur dann gemeinsam fest, wenn in der ganzen Welt kein Paket unterwegs und keine lose Zelle aktiv ist (`settled_internal_support_only`, `physics.rs:6204`). Am Viadukt sind bis zum Ende 1.226 Pakete offen.
4. **Der Schutt kommt zu kurz.** Ab Schritt 2.700 bleiben ihm rund 1.000 bis 1.600 Einheiten je Schritt. Die Pakete nehmen je 300 Schritte nur um 30 bis 85 ab; das älteste wartet am Ende 5.499 Schritte (über 90 Sekunden). 20.461 Notablagen im Lauf. Jede Ablage ändert wieder eine Kachel (Punkt 1).
5. **Status je Körper** (`rohdaten/f4_1b_status.txt`, Schritt 2.410): 6 wach, 49 warten auf Budget, 53 warten auf den Körper unter ihnen. Zwanzig Schritte später sind 67 wieder wach. An den Stichproben ab Schritt 2.400 schlief kein Körper länger als 34 Schritte. Über die Fenster gesehen erreicht das Schlafalter einzelner Körper bis zu 440 Schritte, ohne dass sie fest werden. Der Zähler der Rückführversuche steht bei allen Körpern auf 0.
6. **Zitterkörper.** Körper 181 (242 Zellen) ist dauerhaft wach und bewegt sich in 60 Schritten 1,4 m hin und her, bei 1 bis 2 cm Versatz am Ende und gemeldeter Geschwindigkeit unter 0,03 m/s. Körper 147 (34 Zellen) kippelt dauerhaft mit rund 0,3 m/s. Vier weitere kleine Körper sind dauernd wach, ohne sich zu bewegen. Ursache offen.

Im Kugelfall zeigt sich dasselbe Muster (`rohdaten/halle_1b_zaehler.txt`): Von Schritt 1.500 bis 1.800 liegen 225 Körper da, keiner wird fest, und sie wachen 5.154-mal auf. Erst als die Pakete weniger werden, löst es sich: 215 Rückführungen zwischen Schritt 1.800 und 2.100. Von 51.369 zurückgeführten Zellen wurden 37.460 fest (73 %) und 13.909 lose.

Welcher Anteil auf welches Glied entfällt, ist nicht einzeln gemessen. Die Budgethalbierung ab 80 wachen Körpern (`physics.rs:2651`) ist nach dem Versuch vom 03.12. ein Glied, nicht die Ursache.

## 5. Wo die Zeit bleibt

Zeitfelder des Kerns über den ganzen Lauf, neuer Stand:

- Viadukt: Schutt 39 %, Rückführung 30 %, Physik 28 %. Im alten Stand lag die Physik bei rund drei Vierteln (`rohdaten/f4_87_zeit.txt`). Der neue Stand ist also wegen der eigenen Arbeit langsamer, nicht wegen der Physik.
- Kugelfall bis Schritt 2.400: Physik 58 %, Schutt 29 %, Rückführung 7 %. In dieser Szene sind bis zu 240 Körper zugleich wach, obwohl ihre Geschwindigkeit unter der Ruheschwelle liegt; die Physik rechnet sie trotzdem.
- Einzelne Schritte kosten für den Schutt allein rund 20 ms bei weniger als 6.000 Einheiten (`rohdaten/f4_1b_zeit.txt`, parallel gemessen, deshalb nur als Größenordnung). Die Einheiten bilden die echte Zeit dort nicht ab.
- Die schlechteste Sekunde am Viadukt liegt im neuen Stand bei Schritt 4.783, also mitten in der Schleife, lange nach dem Einsturz.

## 6. Was daraus folgt

Ein neuer Auftrag „Tempo und Ruhe" auf der Basis `027280e6`, mit zwei Teilen: erst die Schleife brechen (Trümmer werden innerhalb von rund einer Sekunde fest, Pakete warten nicht), dann das Tempo. Abgenommen wird das Ergebnis, nicht der Weg. Die zentrale Kennzahl ist die Wartezeit bis fest je Körper; dafür gibt es jetzt ein Messskript.

## 7. Grenzen dieser Prüfung

- Nur zwei Szenen und nur das serielle SIMD-WASM in Node auf einem Cloud-Rechner. Die Zeiten gelten nicht für den Tischrechner; dort ist mit Threads zu messen.
- Die nativen Prüfungen des Vorgängers wurden nicht wiederholt. Seine Aussagen zu H2, Hausprüfung und den sechs vom Raster zurückgehaltenen Körpern sind aus dem Bericht übernommen.
- Ob das ständige Aufwachen im Bild als Flackern sichtbar ist, wurde nicht geprüft.
- Die Zuordnung „Schutt weckt, deshalb wird verworfen" stützt sich auf Zähler und Quelltext, nicht auf einen Gegenversuch mit abgeschaltetem Wecken.
