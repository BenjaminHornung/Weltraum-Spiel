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

## Was am Quelltext dazu steht (Stand `3fed6c06`)

- Stoßkörper von Gelände und Körpern sind Voxel-Formen (`SharedShape::voxels`, physics.rs:6194 und :6891).
- Die durchgehende Stoßprüfung ist nur im Haufen-Versuch an: `.ccd_enabled(self.haufen.is_some())` (physics.rs:5854). In der Stadt ist sie aus.
- Körper werden gelöscht, wenn ihr Ursprung und ihre ganze Hülle tiefer als 1 m unter der Welt liegen und sie nach unten fallen (`next_escaped_body`, physics.rs ab 4066). Flugpakete werden gelöscht, sobald sie unter 0 m liegen (`rubble/flight.rs`, `Advance::BelowFloor`).

## Vermutete Ursache des Durchdringens

Nicht gemessen, nur geschlossen: Ein Körper mit 8 bis 10 m/s legt je Schritt 0,13 bis 0,17 m zurück, also mehr als eine Zelle. Bei einer Platte von 2 Zellen liegt eine Körperzelle nach ein bis zwei Schritten hinter der Plattenmitte. Die Stoßauflösung schiebt dann zur näheren freien Seite, und die liegt an der Weltunterkante unten. Ein Unteragent misst gerade, ab welcher Plattendicke und Geschwindigkeit das passiert (Befund folgt in diesem Ordner, falls er fertig wird).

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

Für die Nacharbeit heißt das: Das Ziel „0 Zellen" gilt für den Viadukt. Im Kugelfall bleibt der Verlust, sollte aber einen eigenen Grund bekommen („seitlich aus der Welt"), damit „unter der Bodenplatte" in allen Läufen 0 sein kann. Die anderen Bauarten (369 bis 540 im Bericht) hat der Planer nicht nachgerechnet.
