# Bild- und Laufzeitprüfung der Wüstenebene

**Endstand: 10/10 Produktfälle, eine zusätzliche Ruheprüfung und sechs Materialkontrollen bestanden.** Die drei Kameras sind unten in der gelieferten Cycles-Vorschau sowie im Produkt mit Q2 und Q3 zu sehen. Chrome 158.0.8127.37 verwendete eine AMD Radeon RX 7900 XTX mit GPU-Zeitstempeln. Die laufende Szene war ab der Navigation dunkel abgedeckt. Die verlinkten PNGs stammen aus dem echten Spielcanvas. Das Endbild der Startkamera wurde als ruhendes Bild im sichtbaren Chrome geöffnet. [Startbild](endstand-01/wueste-Wüste-patch-02-Q2-1152x768/patch_02-q2.png) · [SHA-256 von Bundle, SIMD-WASM und Bindings](endbuild-hashes.json)

![Drei Kameras, je Zeile links Cycles, mittig Q2, rechts Q3](kameravergleich.jpg)

### Produktbilder und Vorlage

Sichtbare Pflanzen in Prozent der Landfläche, Terzilmittel als RGB und mittlerer Nachbarkontrast in Luma-Einheiten, jeweils auf 480 Pixel Breite normiert. [Messwerte einschließlich aller Einzelabweichungen zu beiden Vorlagen](endstand-01/messung.json)

| Kamera | Stufe | Pflanzen | Boden dunkel | Boden hell | Kontrast |
|---|---|---:|---|---|---:|
| patch_01 | Q2 | 12,19 % | 70,6 / 92,3 / 80,0 | 182,5 / 170,4 / 116,5 | 4,89 |
| patch_01 | Q3 | 12,19 % | 70,3 / 92,2 / 80,0 | 182,5 / 170,4 / 116,5 | 4,94 |
| patch_02 | Q2 | 14,42 % | 62,4 / 81,5 / 68,5 | 182,2 / 170,4 / 117,1 | 5,51 |
| patch_02 | Q3 | 14,42 % | 62,3 / 81,4 / 68,3 | 182,3 / 170,4 / 117,1 | 5,55 |
| patch_03 | Q2 | 11,98 % | 66,1 / 88,0 / 76,0 | 182,1 / 170,3 / 117,6 | 4,97 |
| patch_03 | Q3 | 11,98 % | 65,7 / 87,5 / 75,5 | 182,1 / 170,3 / 117,6 | 5,01 |

Der lange dunkle Absatz vor der Bildmitte und die regelmäßigen Stufen an den gegenüberliegenden Hängen erscheinen bereits in der Cycles-Lieferung. Das Produkt zeigt dort kühler gefärbte Schatten. Bei der Startkamera liegt Q2 gegenüber Cycles um 1,10 Prozentpunkte höher in der Pflanzendeckung. Das dunkle Terzil weicht um −1,4 / +14,8 / +15,9 RGB ab, das helle Terzil um −2,5 / −0,9 / −2,6. Der Nachbarkontrast liegt um 1,22 unter Cycles. Für die Abweichung zur Konzeptzeichnung war keine numerische Toleranz vorgegeben.

### Ruhe und Sandeingriff

Im ersten Paar (Frames 27 und 48, Schritte 179 und 224) änderten sich 106 von 2.073.600 Pixeln, ausschließlich bei x 1104–1229 und y 745–783. Das Maximum betrug 25 von 255 Kanaleinheiten. Das Fenster überlappte den Übergang in die anhaltende Kernruhe. Beim Nachlauf waren die Kernschritte 303–385 vollständig erfasst. Alle 14 Bewegungs-, Rückführungs-, Warteschlangen- und Änderungszähler standen über die 83 Schritte auf null. Die Produktframes 117 und 138 gehören zu den Schritten 342 und 385. Bei gleicher Kamerapose unterscheiden sich **0 von 2.073.600 Pixeln**, einschließlich der Hänge. Das erste Paar bleibt erhalten. Der Nachweis gilt für zwei Frames der Startkamera in Q2/1080p. [Erste Messung](endstand-01/messung.json) · [Nachprüfung und Pixelzahl](ruhe-ab-300/pixelvergleich.json) · [Alle Frame-/Schrittzuordnungen](ruhe-ab-300/wueste-Wüste-patch-02-Q2-1920x1080/ruhe.json)

Der reguläre Klick auf (960,785) traf in Schritt 235 die Sandzelle (213,41,180). Der Kern entfernte 6.213 Zellen. Zwischen den tatsächlichen Vorher-/Nachherbildern änderten sich im 120 × 120 großen Ausschnitt 1.455 Pixel um mehr als 24 aufsummierte RGB-Einheiten. Die getrennte SIMD-Shaderprobe maß nach Rückführung eines Sandkörpers in frühere Luft (220,188,121,3), auch am wieder abgelösten Körper. Beide Fels-Gegenproben ergaben (170,139,92,1). [Produkteingriff](endstand-01/wueste-Wüste-patch-02-Q2-1920x1080/sand-eingriff.json) · [Sechs Materialmessungen](stoff-rueckstrom-gpu.json)

### Laufzeit

Je Zelle stehen p95 / Maximum für die GPU-Framezeit in Millisekunden. Je Modus wurden 100 Frames erfasst. Die Fahrt hält die tatsächliche Vorwärtstaste W. Die jeweiligen Augenpositionen und alle CPU-, Kernel- und GPU-Rohwerte stehen in den vier Dateien `zeiten.json`. [Aggregierte Zeitmessung](endstand-01/messung.json)

| Auflösung | Stufe | Kamera fest | Fahrt |
|---|---|---:|---:|
| 1920 × 1080 | Q2 | 1,103 / 1,363 | 2,826 / 2,856 |
| 1920 × 1080 | Q3 | 0,626 / 0,843 | 2,396 / 2,416 |
| 3840 × 2160 | Q2 | 2,540 / 2,924 | 9,206 / 9,588 |
| 3840 × 2160 | Q3 | 2,269 / 3,285 | 7,875 / 8,101 |

Die vom Hauptthread gemessene CPU-Arbeit lag bei p95 0,3 ms im Stand und 0,4 ms während der Fahrt, der Kern bei p95 0,1 ms. Die tatsächlichen Frameintervalle lagen bei p95 31,6–31,7 ms. Die Differenz zur GPU-Zeit umfasst die zeitliche Taktung des gesamten Browserlaufs. Jede Konfiguration lief einmal.

Ausführung im App-Verzeichnis mit `HESTIA_V2_DARK_COVER=1`, `HESTIA_V2_GPU=rx`, `HESTIA_V2_WUESTE=1` und jeweils eigenem `HESTIA_V2_CASE_DIR`:

```text
node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts tests/engine-v2/wueste.spec.ts
node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts tests/engine-v2/wueste.spec.ts -g "patch_02 Q2 1920x1080"
```

## Vorlagen und Messverfahren

Der Vergleich verwendet den unveränderten Wüstenausschnitt des Konzeptbildes, seine gelieferte Annotation und alle drei Cycles-Vorschauen mit ihren ID-Masken. Die aus `biome_overview.webp` dekodierten RGB-Werte stimmen im dokumentierten Ausschnitt pixelweise mit `crop.png` überein. Für einen direkten Kameravergleich verwendet der Browser dieselben drei Posen, das horizontale Sichtfeld 71,50777451° und 1152 × 768 Pixel wie die Cycles-Vorschauen. Die separate Zeitmessung verwendet 1920 × 1080 und 3840 × 2160 bei unverändertem horizontalem Sichtfeld.

Für alle drei Bildquellen läuft derselbe Auswerter. Er berechnet Dunkel- und Hellterzil aus codierten RGB-Werten nach stabiler Sortierung mit Y′, Nachbarkontrast aus horizontalen und vertikalen Bodenpaaren und den Pflanzenanteil an der sichtbaren Landfläche. Die normierte Auswertung verwendet 480 Pixel Breite, BOX für Farbe, Nearest für die Maske und entfernt Bodenstichproben mit gemischtem BOX-Fußabdruck. Der Browser liefert die tatsächlichen IDs der opaken G-Puffer-Pflanzenprobe und das zugehörige normale Farbbild aus demselben Renderframe. Der Auswerter trennt diese Quellen. Die handannotierte Vorlage hat 165.114 unklassifizierte Landpixel. Sie zählen zum Nenner der Pflanzenabdeckung und bleiben bei Bodenfarbe und Nachbarkontrast außen vor. Die direkte Farbabweichung schließt auch Unterschiede in Bildinhalt, Beleuchtung und der Definition der Bodenstichprobe ein. [Gelieferte Regeln](vorlage/measurement_rules.json) · [Vorlagenmessung](vorlagenmessung.json)

Auf der 480-Pixel-Skala ergibt das Konzept **11,06 %** Pflanzen, Boden-RGB **(110,9, 95,0, 78,6)** dunkel und **(252,5, 229,3, 169,9)** hell sowie einen Nachbarkontrast von **11,00**. Für die geometrisch registrierte Cycles-Startkamera sind es **13,32 %**, **(63,8, 66,7, 52,6)**, **(184,8, 171,3, 119,7)** und **6,73**. Die Werte der nativen sowie der normierten Konzeptpixel stimmen mit den gelieferten Messwerten überein.

## Vorprüfung der normalen Produktroute

Der erste 1080p-Q2-Aufruf von `/?engineV2=wueste&kamera=patch_02&qualitaet=2&gpu=rx&measure=1&simd=1` bestand in 19,8 Sekunden auf der RX 7900 XTX. Der Produktbundle `engine-v2-Dzkn9lkq.js` hatte SHA-256 `e77e84b8479d2d359f93a01d34f27d29158b84b9aa48cbcb9329fb3c81931a67`. Die Kamera stand bei (10,28,−30). Die G-Puffer-Probe sah 805 Pflanzeninstanzen und 252.192 Pflanzenpixel. Ein regulärer Mausklick traf die Sandzelle (213,41,180), Quellenmaterial 3. In Kernschritt 161 verschwanden 6.213 Zellen. Im 120 × 120 großen Ausschnitt am Klick änderten sich 1.357 Pixel deutlich. Der Test hält Klick, Kernschritt, Blockänderungen und den tatsächlich gesendeten Bildframe getrennt fest. [Startbild](vorpruefung-01/wueste-Wüste-patch-02-Q2-1920x1080/patch_02-q2.png) · [Eingriffsbeleg](vorpruefung-01/wueste-Wüste-patch-02-Q2-1920x1080/sand-eingriff.json)

Das Startbild zeigt die trockene Ebene mit Kakteen, niedrigem Bewuchs und verzweigten Bäumen. Gegenüber dem Konzept fallen lange, regelmäßige dunkle Bänder an den mittleren Hängen und der durchgehende dunkle Absatz vor der Bildmitte auf. Das Konzept zeigt stärker unterbrochene Terrassen und getrennte Felstürme. Diese Feststellung betrifft das Standbild; eine zeitliche Veränderung der Bänder wurde damit nicht gemessen.
