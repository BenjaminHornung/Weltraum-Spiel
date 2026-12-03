# Hallendach und Viadukt

Ein ruhender Körper soll ab dem ersten vom Kern bestätigten Ruheschritt wie fertiges Gelände aussehen und an seiner Position liegen bleiben. Die Umwandlung seiner Zellen in Gelände darf anschließend unter der Grenze von 6.000 Arbeitseinheiten weiterlaufen.

Die Hallenanzeige übernimmt das Schlafbit zusammen mit der Körperpose. Sie wechselt die Oberflächenfarbe auch dann, wenn Position und Rotation exakt gleich geblieben sind. Beim Aufwachen wechselt die Farbe zurück. Die Physik entscheidet weiterhin über Schlaf, Aufwachen und Rückgabe.

Halle und Stadtblock zeichnen reguläre Flugstücke als stofffarbige Würfel mit Tiefentest im Geometriepass. Bei der Körperrückführung bekommt die Anzeige die normalen Änderungen an Körpern und Gelände. Die Zwischenpakete dieses Vorgangs erzeugen keine zusätzliche Partikelwolke.

## Sichtbarer Chrome auf der RX 7900 XTX

SIMD mit sechs Threads. Die abschließende Hallenprüfung verwendete WASM `68d3d6f6aeb85a737e4a92be79aa80197a2149401ca02d10b74347a8458b9094`. Der reguläre Explosionsknopf löste den Einsturz aus. Das F4-Vergleichsbild stammt vom vorausgehenden WASM `d1bcd0a9287f6589a970bbbc8b2a8770c577f05324913d18557826e70311368d` mit derselben Anzeige.

| Szene und Zeitpunkt | Beobachtung |
|---|---|
| Hallendach, erster gemeinsamer Ruheschritt 297 | Alle 25 Körper lagen in derselben Pose wie im vorherigen Schritt. Das Dach hatte bereits die Farbe des endgültigen Geländes. |
| Hallendach, Rückgabe in Schritt 399 | Die 25 Körper übergaben 100.351 Zellen. 98.678 wurden fest und 1.673 gingen in die Schuttschicht. Die Bilanz schloss in allen 399 Schritten für jeden Stoff. Höchstwert 5.998 Einheiten. |
| Viadukt F4, Schritt 402 | Ein Canvas zeichnete Gelände, Körper und räumliche Trümmer. Die flachen weißen Rechtecke vor dem rechten Viaduktabschnitt waren verschwunden. |
| Verdeckung mit einem festen und einem beweglichen Hindernis | Im 8 × 8 Pixel großen Prüffeld erzeugte ein davorliegender Würfel jeweils 64 geänderte Pixel. Ein dahinterliegender Würfel und das anschließende Leeren der Darstellung ergaben jeweils null Abweichung gegenüber dem leeren Kontrollbild. |

Eine schnellere physische Rückführung wurde im Versuch verworfen. Ein vier Zellen großes Stück wäre elf Schritte früher übernommen worden. Bei 600 laufenden Dachschnitten waren dadurch nach 1.200 Schritten 154 statt 98 Körper wach. Die Freigabe der Ruhedarstellung benötigt diese Änderung nicht.

[Erster Ruheschritt](rohdaten/ruhedarstellung/halle-erster-schlafframe-step297.png) · [Dach nach der Zellübernahme](rohdaten/ruhedarstellung/halle-nach-commit-step399.png) · [Hallenlauf](rohdaten/ruhedarstellung/summary.json) · [F4](rohdaten/ruhedarstellung/F4-final-step402.png) · [F4-Messwerte](rohdaten/ruhedarstellung/F4-final-step402.json) · [Pixelprüfung der Verdeckung](rohdaten/ruhedarstellung/verdeckung.json)

## Wartende Pakete im Kugelfall

Im ursprünglichen Hallen-Replay waren 107 Pakete mit 1.007 Zellen in festem Material eingeschlossen. Beim Vorbereiten der Rückgabe bleiben lokale Durchgänge für die Ablage offen. Eine fertig vorbereitete Rückgabe wartet, solange sie eine fliegende Zelle überdecken würde. Die Reichweite des Schutzes und geteilte Zellen mehrerer Pakete werden im Kern geführt.

Ein Raster darf auch den einzigen seitlichen Ausgang am Fuß eines gedeckelten Schachts mit wartendem Material nicht verschließen. Die Suche prüft die Schachthöhe in abrechenbaren Schritten. Offenes Dach und zweiter Ausgang sind Gegenfälle.

Mit identischen 120 Eingriffen im seriellen SIMD-WASM war ab Schritt 6.199 vollständige Ruhe erreicht. In Schritt 7.202 zählte der Kern 59.822 lose Zellen und null Flugpakete. In jedem Schritt schlossen Zell- und Massenbilanz je Stoff. Das Maximum lag bei 6.000 Einheiten. 540 Zellen fielen unter die Bodenplatte, im alten Lauf waren es 369. [Schrittverlauf und Materialkonten](rohdaten/ruhedarstellung/kugelfall-7202.json)

Im nativen Gesamtlauf bestanden 144 Bibliothekstests und drei Integrationstests. Zehn manuell aufrufbare Messproben waren ausgeblendet. Die Hausfrist bleibt verfehlt. Vom ersten Ruhefenster bis zur endgültigen Ruhe vergingen 180 Schritte bei erlaubten 120. Vor der Nacharbeit waren es 155. [Vollständiger nativer Lauf](rohdaten/ruhedarstellung/kern-nativ.txt)
