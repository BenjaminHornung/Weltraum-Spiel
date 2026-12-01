# Integration 1 · Kern 2.3d in der Lagune

Der reine Integrationsstand `4813244f` übernimmt das Startbild von Paket 3.1 pixelgenau. Der anschließend gemeldete Renderfehler war schon in diesem Bildstand vorhanden. Seine Korrektur ist getrennt geprüft. Der 95-%-Wert der Kernschrittzeit sinkt am ursprünglichen Sprengpunkt von 10,2 auf 6,8 ms und an der Felswand von 11,5 auf 8,3 ms. An der Felswand steigt das Maximum von 16,1 auf 21,7 ms.

## Vorher und nachher

Je Zeile wurden 300 Schritte gemessen. „Über 16,7 ms“ zählt einzelne Schritte, deren ungerundete Dauer die Grenze überschritt. Getestet wurde im sichtbaren Chrome 158 auf dem Ryzen 9 7950X3D mit RX 7900 XTX unter Windows und RDP. Für die frischen Läufe war fremde CPU-Last ausdrücklich zugelassen. Ihr jeweiliges Maximum lag zwischen 13,69 und 18,97 Prozent. Pro Stand und Zelle liegt ein Lauf vor.

| Sprengstelle | Stand | p95 | Maximum | Über 16,7 ms |
|---|---|---:|---:|---:|
| Ursprüngliche Zelle (96, 38, 336) | Bildhalt 3, Vorgabe im Auftrag | 10,1 ms | 23,5 ms | 3/300 |
| Ursprüngliche Zelle | Paket 3.1, Fels-Endstand frisch gemessen | 10,2 ms | 19,2 ms | 2/300 |
| Ursprüngliche Zelle | Integration 1 | **6,8 ms** | 19,3 ms | 1/300 |
| Felswand (93, 64, 384) | Paket 3.1, Fels-Endstand frisch gemessen | 11,5 ms | 16,1 ms | 0/300 |
| Felswand | Integration 1 | **8,3 ms** | 21,7 ms | 2/300 |

Der Seed war jeweils 17845293. Der Worker nahm die Eingabe nach Schritt 44 entgegen und führte sie je nach Nachrichtenlaufzeit zwischen Schritt 54 und 58 der vier frischen Messungen aus. Am ursprünglichen Punkt entfernte die Explosion auf beiden Ständen unmittelbar 5.309 Zellen, an der Felswand jeweils 5.421. Beim späteren Rückführen der Trümmer an der Felswand verbuchte der neue Kern 108 weitere Entnahmen, bei ausgeglichener Zell- und Massenbilanz. Die alte Bildhalt-3-Vorgabe stammt aus der Zeit vor dem letzten Felsrelief. [Einzelschritte, tatsächliche Treffer, Last und Rohprotokolle](vergleich/VERGLEICH.md)

## Zusammenführung

Der Featurebranch verbindet `3c61929c` aus Paket 3.1 mit `d9a4b2dc` aus Phase 2.3d. Der Lagunenimport übernimmt die durchgehenden Gesteinssäulen und die zusätzlichen Felsintervalle aus 3.1. Säulen sind bis zum Grund als Gelände markiert. Seitlich angebundene Vorsprünge tragen über ihre tatsächlichen Flächenverbindungen. Der Kern entscheidet auch nach Eingriffen über Stützung, Abtrennung und Rückführung. Eine unverbundene Eingangszelle liefert einen Fehler an den Aufrufer. Der Browser verwendet für die Lagune die Darstellung von 3.1 und für die übrigen Szenen den Licht- und Replaypfad von 2.3d.

Beide WASM-Module wurden mit Rust 1.97.1, dem Ziel `wasm32-unknown-unknown`, den gesperrten Cargo-Abhängigkeiten und wasm-bindgen 0.2.130 gebaut. SHA-256 Scalar `d0eff7ab9bb8dc12cb5731d8c928152ba8d60e15d7439d6f8e11b53fe46253b4`, SIMD `90db01e74b80e60850890036afba9e3a4a2f968bf83ddab5af64c56fdacf0106`. Der reguläre Browserbuild über `npm run build` bestand einschließlich TypeScript und R05-Bündelprüfung. Die erste Ausführung mit einer Verknüpfung zu den Abhängigkeiten des anderen Worktrees scheiterte an der Pfadprüfung. Für den erfolgreichen Build lagen die identischen Abhängigkeiten physisch im Integrationscheckout.

## Prüfungen

| Prüfung | Ergebnis |
|---|---|
| Rust-Kern und Dauereingriffe | PASS · 42 Bibliothekstests einschließlich Referenzvektoren, drei Dauereingriffstests. Ein neuer Test trennt die letzte tragende Felsverbindung, ein weiterer prüft frei schwebende Eingangsdaten. |
| Rapier-/Parry-Kontaktvergleich | PASS · Beide Patches rückwärts angewandt und vorwärts geprüft. 12 identische Kontaktbilder mit 45 Kontakten. |
| Vier Wiederholungsfälle aus 2.3d | PASS · Halle, Turm, Haus und zehn Kugeln jeweils zweimal je WASM. Alle acht Endprüfsummen entsprechen exakt dem Elternstand. Beide WASM-Smokes bestanden. [Prüfsummen für alle acht Fälle](pruefungen/ERGEBNIS.md) |
| Unabhängige WASM-Prüfvorlage aus 2.3d | PASS · 20 Läufe, 14.400 Schritte, sämtliche Schrittfolgen, Endhashes und Bilanzen stimmen mit dem Original überein. [Vergleich und Quellen](rohdaten/wasm-gegenprobe-vergleich.json) |
| Lagunenbelegung, Fels, Pflanzen und Lichtgrenzen | PASS · Zwei Seeds mit je 262.144 Spalten, Zerstörbarkeit und Felsunterseiten geprüft. Die vier Unit-Tests für Pflanzen und Schattenwerfergrenzen bestanden im finalen Checkout. Für die historische verworfene Geometrie werden die gespeicherten Zellen unabhängig ausgezählt. Der Kern weist diesen instabilen Stand zurück. [Rohdaten](pruefungen/final/) |
| Startbild der reinen Integration | PASS · 1920 × 1080, Stufe 2, gleiche Kamera und gleicher Vorlauf. 0 von 2.073.600 RGBA-Pixeln unterschiedlich. [Paket 3.1](vergleich/vorher/start-stufe-2.png) · [Integration vor der Lichtkorrektur](vergleich/nachher/start-stufe-2.png) |
| Wasserkante | PASS · 2560 × 1440, zwei Kamerapositionen. 0 Wechsel an 22.299 gemeinsam erfassten Sandbankpixeln und 0 an 7.506 Uferpixeln. Die Farb- und Maskenmontagen sind vor und nach der reinen Integration identisch. Auch der abschließende Test mit dem korrigierten Renderer ergab in beiden Bereichen null Wechsel. [Integrationsvergleich](vergleich/VERGLEICH.md) · [Finale Messung](browser/ufer-renderer-final/ufer.json) · [Finale Sichtbarkeitsmaske](browser/ufer-renderer-final/sichtbarkeit.png) |

Die elf Bauwerksreferenzen und die funktionalen Lagunenprüfungen liefen im sichtbaren Chrome. Bei der separaten Anzeigezeitprüfung erschien die Explosion auf der RX im dritten Compositorbild. Das Ziel war das zweite. Zwei Integrationsaufnahmen und eine Gegenprobe mit dem unveränderten Produktionsbuild aus 3.1 zeigten denselben Befund. Das GPU-Bild mit der Änderung war jeweils im zweiten Frame fertig. Bei den betreffenden Läufen blieb das schlechteste 60-Schritte-Mittel unter 8 ms, einzelne Schritte überschritten 16,7 ms. [Browserbericht und Rohdaten](browser/PRUEFUNGEN.md)

## Zusätzlicher Rendererbefund nach der Sprengung

Im markierten Felsbereich ließ sich das Flimmern bei eingefrorener Simulation, gleicher Kamera und fester Wasserzeit auslösen. Auf Stufe 2 wechselte ein Farbkanal nach der Sprengung um bis zu 212 von 255 Stufen. Derselbe Ausschnitt flimmerte auch vor der Sprengung. Eine feste Lichtabtastphase beseitigte den Wechsel bei sonst gleichen Einstellungen.

Der Renderer speichert die Lichtwerte der einzelnen getroffenen Oberflächen jetzt getrennt. Beim Kamerastopp, bei neu freigelegten Flächen und nach einer Sprengung berechnet er fehlende Werte im selben Bild. Jede tatsächliche Bewegung eines Schattenwerfers macht die betroffenen alten und neuen Raumgrenzen für die Beleuchtung ungültig. Auch eine letzte Bewegung von 0,25 mm ist durch einen Test abgedeckt.

Beim Vergleich des gesamten Bilds fiel ein zweiter Fehler auf. In vereinzelten Pixelpaaren blieb die korrekte Tiefe des Untergrunds erhalten, während der Positionspuffer Hintergrund meldete. Das trat bereits bei der Geometrieausgabe vor Pflanzen und Wasser auf. Die Komposition setzte dort Himmel ein, was durch das Wasser hindurch sichtbar wurde. [Einzelbilder, Passwerte und Gegenproben](flimmern/FLIMMERN.md)

Ein weiterer Treffer zeigte, warum eine Prüfung auf leere Positionen allein zu kurz greift. An einer Pflanze blieb die gültig aussehende Position des dahinterliegenden Felses stehen. An drei Fernpixeln ließ sich die beobachtete Farbänderung durch einen Positionsausfall exakt wiederholen. Die Tiefe allein ergab dort eine um 4,17 cm versetzte Wand.

Der gemeinsame Renderer prüft vor Beleuchtung und Wasser, ob Position, Oberflächenklasse und Tiefe zusammenpassen. Für die Wiederherstellung speichert er beim Zeichnen auch die tatsächliche Flächenebene. Bei unveränderter Kamera und Szene kann er einen bestätigten Treffer derselben Fläche wiederverwenden. Bei neu sichtbarer Geometrie prüft er, ob die aktuelle Ebene innerhalb des durch Pixelfläche und Tiefengenauigkeit bestimmten Intervalls liegt, und schneidet sie mit dem Sehstrahl. Bei einem streifenden Strahl oder fehlender eindeutiger Ebene dient die Tiefenrückprojektion als Näherung. Die Prüfung erkennt seitlich verschobene Rohpositionen mit gleicher Klasse und gleicher projizierter Tiefe nicht. Die drei Farbziele für Geometrie benötigen zusammen 28 Byte je Pixel. Der genaue Auslöser der widersprüchlichen Ausgaben beim Rastern ist offen.

Auf Stufe 2 unterscheidet sich das korrigierte Startbild an 53.937 von 2.073.600 Pixeln (2,60 %) vom pixelgleichen Integrationsstand vor der angeforderten Lichtkorrektur. Im isolierten Szenentest nach der Sprengung sank die GPU-Bildzeit bei fester Kamera im p95 von 1,431 auf 0,776 ms (12 Frames). Auf der Kamerafahrt stieg sie von 1,921 auf 3,085 ms (28 Frames). Die Prüfung und Rekonstruktion der Position beanspruchte dabei im p95 0,117 bzw. 0,096 ms. [Startbild nach der Korrektur](flimmern/flaechenebene-endstand-stufe2/start-frame-19.png) · [GPU-Einzelwerte](flimmern/flaechenebene-endstand-stufe2/messung.json)

**PASS auf der RX 7900 XTX.** In den drei Qualitätsstufen blieben jeweils alle 107 Vollbildvergleiche bei identischer Kamerapose und gleichem Szenenzustand bitgenau gleich. Jeder Vergleich umfasst 2.073.600 RGBA-Pixel. Einbezogen sind wiederholte Posen auf der Fahrt, der erste Kamerastopp und die frisch gesprengte Geometrie. Eine andere Kamerapose und das tatsächliche Sprengloch lieferten jeweils nachweisbar andere Bilder. Die Rohwerte stammen aus WebGPU vor der Präsentation. Das sichtbare Chrome-Fenster war zum Schutz vor den bereits reproduzierten Blitzbildern abgedeckt. Der RDP-Bildstrom beim Betrachter ist damit nicht vermessen. [Stufe 1](flimmern/flaechenebene-endstand-stufe1/messung.json) · [Stufe 2](flimmern/flaechenebene-endstand-stufe2/messung.json) · [Stufe 3](flimmern/flaechenebene-endstand-stufe3/messung.json) · [Gezielte Fehlerinjektion](flimmern/flaechenebene-endstand-fehler/messung.json)

Die frei laufende Lagunenroute wurde zusätzlich über einen normalen Klick gesprengt. Der Kern entfernte 4.935 Zellen. Alle 64 untersuchten Bilder vor der Sprengung, unmittelbar danach, nach weiteren 180 Schritten und nach einer Kamerabewegung von 19 cm zeigten die Szene. Innerhalb dieser Serien sprangen höchstens 1.406 von 2.073.600 Pixeln zwischen aufeinanderfolgenden Bildern um mindestens 64 Helligkeitsstufen. Wasser und Simulation liefen dabei weiter. [Einzelwerte der frei laufenden Route](flimmern/lagune-raf-flaechenebene-endstand/messung.json)

Am abschließend gebauten Spielstand bestanden alle 18 Browserfälle in 4,6 Minuten, darunter der normale Lagunenklick und sämtliche 17 Licht- und Sprengplatzprüfungen. Nach dem Klick waren 6.614 Pixel im Sprengloch sichtbar verändert. Innerhalb der fünf gehaltenen Bilder vor dem Klick und der beiden Fünferserien danach veränderte sich kein einziger Bildpunkt. [Browserbericht](browser/PRUEFUNGEN.md) · [Klick und Bildwerte](browser/produkt-r32-final/produkt-raf.json)

Die aus dem ZIP entpackte Vorschau startete auf der RX auch ohne Messmodus. Chrome lud alle neun angeforderten Ressourcen. Der Klick traf dieselbe Zelle wie im Entwicklungstest und entfernte 4.935 Zellen aus acht Blöcken. [Prüfung der verpackten Vorschau](browser/zip-vorschau.json)
