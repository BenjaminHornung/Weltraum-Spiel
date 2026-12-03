# Befund: Warum am Viadukt 1.936 Zellen unter die Welt fallen

Stand 03.12.2026, Planer. Gehört zu Punkt N10 der Nacharbeit „Schuttschicht, Stufe 1".

Geprüft am ausgelieferten Kern von `87f242df` (SIMD-WASM ohne Threads, SHA-256 `41806fff62e702da…`), in Node nachgestellt. Stadtfall F4: Kugel bei Zelle (238, 40, 266), Radius 10, Stoß 2,0 in Schritt 30. Nach jedem Schritt werden die Änderungen abgeholt, wie im Worker. Skripte und Ausgaben liegen unter `rohdaten/bodenplatte/`.

Der Lauf trifft die Lieferung: Im Bericht gingen im Lauf `nachmessung/F4/simd-6t-1` 1.936 Zellen in 91 Ereignissen verloren, alle Stoff 9, bei x 36,3 bis 40,4 m und z 31,4 bis 34,8 m. Mein Lauf zeigt dieselben Ereignisse an denselben Orten (609 Zellen in Schritt 258, 757 Zellen in Schritt 294).

## Ergebnis in vier Sätzen

1. Unter der Fahrbahn liegt ein Graben. Dort ist der Weltboden nur 2 Zellen (0,25 m) dick, und darunter endet die Welt.
2. Das große Fahrbahnstück dringt beim Aufschlag durch diesen dünnen Boden, obwohl der Boden fast heil bleibt. Sechs Schritte nach dem Aufschlag liegen 1.461 seiner Zellen unter der Weltunterkante.
3. Als das Stück später zerbricht, sind die Teile unter dem Boden frei. Sie werden gelöscht, weil die Weltunterkante heute eine Löschgrenze ist.
4. Der Verlust kommt also nicht aus der Schuttschicht. Sie macht ihn nur sichtbar, weil jetzt jede Zelle gezählt wird.

## Messwerte

**Der Graben (gemessen am Ausgangszustand, Stadtraster und `terrain_material_at`):** 3.328 Bodenspalten, x-Zellen 280 bis 343, z-Zellen 240 bis 291, also 8 m breit und 6,5 m lang. Bodenhöhe 2 Zellen, Stoff 1. Überall sonst unter dem Viadukt ist der Boden 10 Zellen (1,25 m) dick, Stoff 7.

**Ablauf (Körper 43 ist das Fahrbahnstück mit 10.130 Zellen):**

| Schritt | Zellen des Stücks unter 0 m | Zellen im Grabenboden | tiefste Zellmitte | Bemerkung |
|---:|---:|---:|---:|---|
| 174 | 0 | 0 | +0,13 m | kurz vor dem Aufschlag |
| 180 | 1.461 | 851 | −0,97 m | sechs Schritte später |
| 240 | 1.370 | 813 | −0,91 m | liegt still |
| 256 | 1.333 | — | −0,91 m | letzter Schritt als ein Stück |
| 257 | — | — | — | Stück zerbricht in die Körper 167, 169, 170, 171 und Pakete |
| 258 | — | — | — | 609 Zellen als Flugpakete unter 0 m, im selben Schritt gelöscht |
| 294 | — | — | — | Körper 170 (757 Zellen) frei gefallen und gelöscht |

- Körper 170 entsteht in Schritt 257 mit 594 von 757 Zellen unter 0 m. Er hat keine Stütze und fällt frei (Geschwindigkeit wächst mit 9,8 m/s²).
- Körper 171 (570 Zellen) bleibt mit 178 Zellen im Grabenboden und 106 Zellen unter 0 m stecken. Im Lauf auf der RX 7900 XTX ging er in Schritt 1.120 verloren.
- 609 + 757 + 570 = 1.936. Das ist genau die Zahl aus dem Bericht.

**Der Boden bleibt fast heil:** Von den 6.656 Zellen des Grabenbodens fehlen in den Schritten 177 bis 206 höchstens 20; höchstens 4 der 3.328 Spalten sind kurz ganz offen. Ab Schritt 207 ist keine Spalte mehr offen. Das Stück ist also durch festen Boden gedrungen und nicht durch ein Loch gefallen.

**Außerhalb des Grabens hält der Boden:** Über 600 Schritte liegen höchstens rund 80 von 40.000 bis 84.000 Körperzellen mit der Mitte in festem Gelände, höchstens 4 Zellen tief, und das klingt ab (Schritt 600: 12 Zellen außerhalb des Grabens).

**Bauart ohne SIMD (dieselbe Lieferung, in Node; `f4a_scalar.txt`, `f4c_scalar.txt`):** Auch dort gehen Zellen unter die Welt, aber andere Stücke. Körper 46 (964 Zellen) dringt am Rand des Grabens durch und wird in Schritt 251 gelöscht. Körper 30 (46 Zellen) geht bei x 25 bis 27 m, z 38,3 m unter die Welt, wo der Boden mindestens 10 Zellen dick ist, und wird in Schritt 249 gelöscht. Zusammen 1.010 Zellen in 300 Schritten. Das Durchdringen hängt also nicht am Graben allein; der dünne Boden macht es nur leichter.

## Was am Quelltext dazu steht (Stand `3fed6c06`)

- Stoßkörper von Gelände und Körpern sind Voxel-Formen (`SharedShape::voxels`, physics.rs:6194 und :6891).
- Die durchgehende Stoßprüfung ist nur im Haufen-Versuch eingeschaltet: `.ccd_enabled(self.haufen.is_some())` (physics.rs:5854). Sie würde hier aber ohnehin nicht helfen: Die Physikbibliothek nimmt Voxelformen davon aus (`shape_never_ccd_swept` in `vendor/rapier-r03/src/dynamics/ccd/sweeps.rs`, Zeile 98 bis 106).
- Körper werden gelöscht, wenn ihr Ursprung und ihre ganze Hülle tiefer als 1 m unter der Welt liegen und sie nach unten fallen (`next_escaped_body`, physics.rs ab 4066). Flugpakete werden gelöscht, sobald sie unter 0 m liegen (`rubble/flight.rs`, `Advance::BelowFloor`).

## Ursache des Durchdringens (gemessen am selben WASM; Skripte `scheiben.mjs.txt` und `scheiben2.mjs.txt`, Ausgaben `scheiben_*.txt`)

- **Die Stadt läuft mit einer einzigen Stoßprüfung je Schritt.** Der Schrittbericht zeigt in allen 300 Schritten `physicsSubsteps` = 1. In der Halle teilt der Kern den Schritt dagegen in bis zu 6 Zeitscheiben: in 555 von 600 Schritten des Kugelfalls ist es mehr als eine.
- Am Quelltext (`3fed6c06`, `physics.rs`, `physics_substeps`): Für alles außer Bauwerk-Szenen kommt sofort 1 zurück (`if !structure { return 1; }`). Bauwerk-Szenen sind Halle, Turm, Haus, Platte und die Testbauwerke. Die Regel dort: Kein Körper soll je Zeitscheibe weiter als eine halbe Zelle kommen, höchstens 8 Scheiben. Für Stadt, Sprengplatz und Landschaften gilt sie nicht. Dort wird auch die Eindringtiefe nicht gemessen (`maxTerrainPenetrationM` bleibt 0).
- Das Fahrbahnstück (10.130 Zellen, etwa 5 × 2,5 × 4 m, schräg) fällt mit 10,0 m/s; alle seine Zellen legen 1,33 bis 1,41 Zellen je Schritt zurück. In Schritt 173 trifft eine Seite auf. Danach bewegen sich sieben Schritte lang 4.200 bis 4.700 seiner Zellen weiter mit mehr als einer Zelle je Schritt, bis zu 2,0 Zellen (1,84 bis 1,92 nach unten). In diesen Schritten wächst die Zahl der Zellen unter 0 m von 0 auf 59, 310, 613, 946, 1.298 und 1.461.
- Deutung: Wer in einem Schritt mehr als eine Zelle zurücklegt, landet hinter der obersten Schicht des Bodens. Bei einem Boden aus 2 Zellen ist die nächste Schicht schon die Unterseite, und deren freie Seite zeigt nach unten. Die Stoßauflösung schiebt das Stück dann hinaus statt zurück. In der Halle verhindert das die Unterteilung in Zeitscheiben; dort blieb die 2 Zellen dünne Platte dicht (siehe Nachtrag zum Kugelfall).

## Folgen

- **Für die Nacharbeit (N10):** Das Ziel „0 Zellen unter der Bodenplatte" ist mit einer tragenden Weltunterkante erreichbar. Vorschlag als Ergebnis, nicht als Verfahren: Innerhalb der Grundfläche der Welt verlässt kein Körper und kein Paket die Welt nach unten. Naheliegend ist eine einzige feste, unzerstörbare Stützfläche bei 0 m in der Physik; Pakete, die sie erreichen, werden dort abgelegt wie auf Gelände. Was seitlich neben dem Boden oder über den Weltrand hinaus fällt, bleibt ein erlaubter Verlust und sollte einen eigenen Verlustgrund bekommen (siehe Nachtrag zum Kugelfall).
- **Offen bleibt:** Körper, die im dünnen Boden stecken (Körper 167 und 171 mit zusammen rund 350 Zellen im festen Gelände), müssen bei der Rückführung einen freien Platz bekommen. Das sollte der Agent in F4 ausdrücklich prüfen.
- **Für später:** Dasselbe kann an jeder dünnen Platte passieren (Decken, Stege, Glas), nur fällt es dort nicht in der Bilanz auf. Das braucht eine eigene Messung und eine eigene Regel, nicht diese Nacharbeit.
- **Für die Prüfwelt:** Der Graben ist die einzige Stelle im Stadtblock mit so dünnem Boden. Die Prüfwelt bleibt unverändert, sonst ändern sich alle Bezugsprüfsummen.

## Nachtrag: Der Kugelfall ist ein anderer Fall

Geprüft am selben WASM, Halle mit 120 Kugeln wie im Abnahmetest (`new World(17845293, 2)`, Kugel i in Schritt 1 + 10·i bei Zelle (28 + 9·(i mod 12), 37, 12 + 10·⌊i/12⌋), Radius 5, Stoß 2), 1.800 Schritte. Skripte und Ausgaben: `rohdaten/bodenplatte/boden_kugelfall*.mjs.txt`, `kugelfall.txt`, `kugelfall2.txt`.

- Die Welt der Halle hat nur eine Bodenplatte von 160 × 144 Spalten (20 × 18 m), 2 Zellen dick, an der Ecke der Welt (x-Zellen 0 bis 159, z-Zellen 0 bis 143). In den übrigen 239.104 Spalten gibt es keinen Boden.
- Verloren gehen 369 Zellen in 12 Ereignissen (Schritte 86 bis 473), alle als ganze Körper mit 11 bis 65 Zellen. Das ist die untere Zahl aus dem Bericht (369 bis 540).
- Alle 12 Körper werden bei z zwischen −2,04 und −0,21 m gelöscht, also neben der Platte und außerhalb der Welt. Für jeden wurden die Zellmitten in jedem Schritt nachgerechnet: Keiner hatte je eine Zelle unter 0 m über der Plattenfläche. Über alle Körper und alle 600 nachgerechneten Schritte lag nie eine Zellmitte in oder unter der Platte.
- Am Ende ist keine Bodenspalte offen; 45 Spalten sind dünner als am Anfang.

Urteil: Im Kugelfall fallen Wandstücke der Außenwand seitlich über die Kante der Platte. Das ist nach Regel g der Schuttschicht ein erlaubter Verlust („aus der Welt gefallen"). Der Kern meldet ihn unter demselben Grund `belowFloor` wie den Verlust am Viadukt; im Bericht hieß beides „unter der Bodenplatte". Die dünne Platte der Halle hält, weil dort nur kleine Stücke fallen.

Für die Nacharbeit heißt das: Das Ziel „0 Zellen" gilt für den Viadukt. Im Kugelfall bleibt der Verlust, sollte aber einen eigenen Grund bekommen („seitlich aus der Welt"), damit „unter der Bodenplatte" in allen Läufen 0 sein kann. Zusätzlich gerechnet ist die Bauart ohne SIMD (`kugelfall_scalar.txt`): 894 Zellen in 20 Ereignissen. 19 davon liegen bei z < 0 oder x < 0, also neben der Welt. Das zwanzigste (Körper 14, 22 Zellen) wurde mit dem Ursprung 0,23 m innerhalb der Plattenkante gelöscht; im SIMD-Lauf fiel derselbe Körper bei z = −2,04 m. Auch dort ist am Ende keine Bodenspalte offen. Die Bauarten mit Threads (im Bericht 369 bis 540) hat der Planer nicht nachgerechnet.

## Gegenprobe im Fallversuch: Die Unterteilung behebt das Durchdringen, ist aber teuer

Versuch eines Unteragenten, nativ auf `3fed6c06` in einer Kopie; Rohausgaben vom Planer gelesen. Befund mit allen Tabellen: `BEFUND_Duenne_Platten.md`, Rohdaten unter `rohdaten/duenne_platten/`.

Schräge Betonplatte (30° gekippt, rund 8.000 Zellen) fällt auf einen Boden, unter dem die Welt endet:

| Bodendicke | Tempo | ohne Unterteilung: Zellen unter 0 m / verloren / Tiefe | mit Unterteilung: Zellen unter 0 m / verloren / Tiefe | Scheiben |
|---:|---:|---|---|---:|
| 2 Zellen | 10 m/s | 0 / 0 / 0,6 Zellen | 0 / 0 / 0,2 Zellen | 5 |
| 2 Zellen | 20 m/s | 1.090 / 1.090 / 32 Zellen | 0 / 0 / 0,1 Zellen | 8 |
| 3 Zellen | 10 m/s | 617 / 1.072 / 31 Zellen | 0 / 0 / 0,9 Zellen | 5 |
| 3 Zellen | 20 m/s | 3.925 / 4.228 / 35 Zellen | 0 / 0 / 0,0 Zellen | 8 |
| 10 Zellen | 10 m/s | 196 / 196 / 39 Zellen | 0 / 0 / 5,8 Zellen | 4 |
| 10 Zellen | 20 m/s | 6.502 / 7.362 / 43 Zellen | 0 / 0 / 6,6 Zellen | 8 |

- Flach fallende Platten und Würfel (Beton und Holz, 5 bis 20 m/s, Böden von 1 bis 10 Zellen) dringen auch ohne Unterteilung nicht durch. Es braucht ein großes Stück, das schräg aufkommt und sich dann dreht, wie am Viadukt.
- Auch ein Boden von 10 Zellen (1,25 m) wird ohne Unterteilung durchdrungen. „Dünne Platte" trifft die Sache also nicht; es geht um schnelle Stücke.
- Eine feste Stützfläche unter der Welt (nur in der Physik) senkt die Verluste in denselben Fällen auf 0 bis 9 Zellen. Der Rest sind einzelne lose Zellen (Pakete), die 0,04 bis 3,5 cm unter 0 m gelöscht werden; Pakete kennen die Stützfläche nicht.
- Preis der Unterteilung am Viadukt (nativ ohne SIMD und ohne Threads, 600 Schritte): Schrittzeit im Mittel 21,9 statt 10,1 ms, 95-%-Wert 51,0 statt 14,6 ms, größter Schritt 81 statt 21 ms; bis 8 Scheiben je Schritt. Im nativen Lauf fiel das Fahrbahnstück anders als im WASM-Lauf und drang auch ohne Unterteilung nicht unter die Welt; der Verlust hängt also von der Bauart ab.

Folge: Die Regel der Halle kann für die Stadt nicht einfach eingeschaltet werden. Für die Nacharbeit genügt die tragende Weltunterkante, für Körper und für Pakete. Offen bleibt ein Weg, der nur die schnellen Stücke betrifft, statt die ganze Welt mehrfach zu rechnen.

## Billiger Kandidat: Vorgriff je Körper

Derselbe Versuch, Abschnitt 8 in `BEFUND_Duenne_Platten.md`; Rohdaten `rohdaten/duenne_platten/roh_softccd_*.txt`.

- Die Physikbibliothek kann je Körper einen Vorgriff setzen (`soft_ccd_prediction`). Kontakte entstehen dann schon vor der Berührung, um den Weg, den der Körper in einem Schritt zurücklegt, höchstens um den eingestellten Wert. Die Voxelkontakte benutzen diesen Wert (am Quelltext belegt). Im Kern ist das eine Zeile beim Anlegen eines Körpers.
- Mit 0,5 m und mit 2,0 m liegt in allen sechs Fällen der Tabelle oben keine Zelle unter 0 m, bei einer einzigen Stoßprüfung je Schritt. Mit 0,5 m gilt das für alle 48 Läufe der schrägen Platte (Beton und Holz, Böden von 1 bis 10 Zellen, 5 bis 20 m/s).
- Preis am Viadukt (nativ, 600 Schritte, zwei Läufe, gleiche Prüfsumme): Schrittzeit im Mittel 11,1 und 12,0 ms statt 10,1 ms; 95-%-Wert 17,4 und 21,6 statt 14,6 ms; größter Schritt 20,6 und 31,3 statt 20,6 ms. Die Zeiten schwanken, weil der Rechner nebenher belegt war.
- Grenzen: Der Vorgriff rechnet nur mit der Fahrt, nicht mit der Drehung. Am Viadukt kam das Durchdringen aus beidem. Der native Viaduktlauf zeigt den Fehler nicht, also auch nicht die Wirkung. Ob Stücke damit weiter ruhig liegen und einschlafen, ist nicht geprüft; am Ende des Viaduktlaufs lagen 349 Körperzellen in festem Gelände (ohne Vorgriff 52, mit Zeitscheiben 110).

Folge: Der Vorgriff wurde danach am WASM-Fall nachgemessen, siehe nächster Abschnitt. Er hält dort dicht, ändert aber, was bricht. Die tragende Weltunterkante bleibt in jedem Fall nötig.

## Der Vorgriff am WASM-Fall des Viadukts (eigener Bau des Planers)

Stand 03.12.2026, 18 Uhr. Rohdaten, Skript und Bauweg: `rohdaten/vorgriff_wasm/`.

**Aufbau.** Der Kern des Stands `87f242df` wurde in der Cloud viermal als WASM gebaut, auf dem Bauweg aus `build.ps1`: mit und ohne SIMD, je einmal unverändert und einmal mit einer Zeile mehr (`soft_ccd_prediction` 0,5 m an der Stelle in `physics.rs`, an der die Voxelkörper angelegt werden). Die Bauten ohne Vorgriff sind die Kontrolle. Sie treffen am Viadukt die Prüfsummen des ausgelieferten Kerns in Schritt 300 und 600, mit und ohne SIMD, und alle geprüften Zahlen dazwischen. Der eigene Bau rechnet also wie der ausgelieferte.

**Ergebnis am Viadukt (F4, 1.800 Schritte, Abholen nach jedem Schritt).**

| | SIMD, ohne Vorgriff | SIMD, mit Vorgriff | ohne SIMD, ohne Vorgriff | ohne SIMD, mit Vorgriff |
|---|---|---|---|---|
| Prüfsumme Schritt 300 | `3240b570af05365e` | `2d8dce1608310fd8` | `01a3a7c01f9182f1` | `f7446f6474127f87` |
| Körperzellen unter 0 m, größter Wert | 1.468 (Schritt 181) | 0 | 1.010 (Schritt 238) | 0 |
| Schritte mit Zellen unter 0 m (von 1.770 geprüften) | 1.626 | 0 | 66 | 0 |
| tiefste Zellmitte | −3,52 m | +0,29 m | −5,98 m | +0,25 m |
| verlorene Zellen | 1.936 | 0 | 1.010 | 0 |
| Körperzellen in festem Gelände, Schritt 600 / 1.800 | 361 / 413 | 145 / 157 | 8 / 8 | 166 / 86 |
| Zellen in Körpern, Schritt 600 / 1.800 | 42.785 / 43.079 | 70.969 / 71.003 | 39.311 / 38.552 | 49.254 / 49.397 |
| lose Zellen, Schritt 1.800 | 23.764 | 10.231 | 30.206 | 16.510 |
| Körper, davon wach, Schritt 1.800 | 148, 145 | 156, 121 | 125, 124 | 155, 137 |
| Schrittzeit über 600 Schritte, Mittel (Node, Läufe nacheinander) | 9,5 und 7,6 ms | 11,6 und 11,0 ms | 9,3 ms | 9,9 ms |
| dasselbe, 95-%-Wert | 17,6 und 13,3 ms | 20,7 und 19,9 ms | 15,5 ms | 16,5 ms |

- Mit Vorgriff kommt in keinem Schritt eine Körperzelle unter 0 m, und es geht nichts verloren. Keine Zellmitte lag je im 2 Zellen dicken Grabenboden (er reicht bis 0,25 m).
- Die Stoßprüfung läuft weiter einmal je Schritt.
- Die Schrittzeit steigt in den ersten 600 Schritten um rund 5 bis 45 %. Die Zahlen schwanken (Cloud-Rechner, Node), und mit Vorgriff sind mehr Zellen in Körpern unterwegs. Über 1.800 Schritte war das Mittel mit Vorgriff nicht höher (vier Läufe gleichzeitig: 8,7 statt 9,3 ms mit SIMD, 8,4 statt 10,3 ms ohne).
- Mit Vorgriff schlafen mehr Körper ein als ohne. Der Fehler „wach ohne Bewegung" (N7) bleibt in allen vier Läufen sichtbar.

**Nebenwirkung: Es bricht anders.**

- Am Viadukt bleiben mit Vorgriff deutlich mehr Zellen in Körpern (SIMD: 70.969 statt 42.785 nach 600 Schritten), und es entsteht weniger loser Schutt.
- Kugelfall (Halle, 120 Kugeln, SIMD, 1.800 Schritte): Der Kontrollbau trifft wieder die Zahlen des ausgelieferten Kerns (369 verlorene Zellen in 12 Ereignissen). Mit Vorgriff hat die Halle in Schritt 600 noch 107.934 feste Zellen statt 47.202; in Schritt 900 sind es 48.098 statt 47.741. Sie stürzt also später ein (genauer im zweiten Nachtrag unten). Verloren gehen 479 Zellen in 14 Ereignissen statt 369 in 12, weiterhin über die Kante der Platte. Zellgenau über 900 Schritte geprüft: Keine Zellmitte lag je in der Platte.
- Erste Vermutung des Planers (im zweiten Nachtrag unten nicht bestätigt), am Quelltext gelesen: `impact.rs` (Zeile 121 bis 156) bildet die Aufprallkraft aus den Stößen eines einzigen Schritts (Summe der Kontaktimpulse geteilt durch die Schrittzeit) und vergleicht sie mit der Festigkeit des Stoffs. Mit Vorgriff entsteht der Kontakt schon vor der Berührung, und das Abbremsen verteilt sich auf mehrere Schritte. Die Kraft je Schritt wird kleiner, und es bricht weniger.

**Urteil.**

- Der Vorgriff verhindert das Durchdringen auch im WASM-Bau, in beiden Zahlenwelten, bei einer Stoßprüfung je Schritt.
- Er darf trotzdem nicht einfach eingeschaltet werden, weil er verändert, was bricht und wann ein Bauwerk einstürzt.
- Nächster Schritt in einem späteren Kernpaket: Bruchbild, Einsturzzeiten und Abnahmen aller Einsturzfälle mit und ohne Vorgriff vergleichen, dann entscheiden (siehe zweiter Nachtrag).
- Für die laufende Nacharbeit bleibt es bei der tragenden Weltunterkante.

Nicht geprüft: die beiden Bauarten mit Threads, der Browser, andere Vorgriffswerte, das Hallendach.

**Nachtrag: Zähler des Schrittberichts (Viadukt, SIMD, Summe der Schrittwerte über 600 Schritte).** Rohdaten `rohdaten/vorgriff_wasm/zaehler_*.txt`.

| Zähler | ohne Vorgriff | mit Vorgriff |
|---|---|---|
| Bruchstücke aus Aufprall an Körpern (`impactBodyFragments`) | 146 | 98 |
| Geländezellen aus Aufprall (`impactTerrainCells`) | 141 | 121 |
| angenommene Bruchpläne (`fracturePlansAccepted`) | 25 | 21 |
| Zellen, die bei Überlast zu Partikeln wurden (`overloadParticleCells`) | 42.676 | 17.308 |
| Zeit für die Aufprallbeobachtung (`impactObservationMs`) | 61 ms | 108 ms |

Die Zähler stützen die Vermutung nur schwach: Es bricht etwas weniger durch Aufprall. Der größte Unterschied liegt bei den Zellen, die bei Überlast zu Partikeln werden. Das kann auch daher kommen, dass das Fahrbahnstück ohne Durchdringen nicht mehr in Schritt 257 zerbricht. Am Viadukt ist also offen, wie viel vom Unterschied eine Nebenwirkung ist und wie viel der behobene Fehler. Der spätere Einsturz im Kugelfall ist eine echte Änderung; seine Ursache ist nicht gemessen. Die Aufprallbeobachtung kostet mit Vorgriff mehr Zeit, vermutlich weil mehr Kontakte bestehen.

**Zweiter Nachtrag: Zähler im Kugelfall (SIMD, 900 Schritte). Die Vermutung zur Aufprallkraft bestätigt sich nicht.** Rohdaten `rohdaten/vorgriff_wasm/zaehler_halle_*.txt`.

| | ohne Vorgriff | mit Vorgriff |
|---|---|---|
| Geländezellen aus Aufprall | 591 | 602 |
| Körperzellen aus Aufprall | 238 | 254 |
| angenommene Bruchpläne | 154 | 161 |
| Bruchstücke aus Aufprall an Körpern | 43 | 16 |
| feste Zellen in Schritt 500 / 600 / 700 / 800 | 114.584 / 47.202 / 45.819 / 46.419 | 111.540 / 107.934 / 74.307 / 46.079 |
| erster Abbruch mit mehr als 3.000 Zellen | Schritt 517 | Schritt 637 |
| Zahl solcher Abbrüche | 8 (Schritt 517 bis 567) | 3 (Schritt 637, 652, 703) |

- Durch Aufprall brechen im Kugelfall mit Vorgriff nicht weniger Zellen als ohne. Die Vermutung, der Vorgriff schwäche die Aufprallkraft ab, ist damit nicht belegt; am Viadukt sprechen die Zähler nur schwach dafür.
- Fest steht: Der Ablauf wird ein anderer. Die Halle bricht später ab und in anderen Portionen (drei große Abbrüche statt acht, der Rest in kleineren); bei Schritt 800 ist der Stand wieder gleich.
- Ob das gleichwertig ist oder eine Verschlechterung, lässt sich aus diesen Läufen nicht sagen. Das entscheidet ein Vergleich der Einsturzfälle (Hallendach, Turm, Haus, Stadtfälle) mit und ohne Vorgriff an ihren Abnahmen.
