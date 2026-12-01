# Integration 1 · Vergleich an zwei Sprengstellen

## Kernzeit über 300 Simulationsschritte

Im sichtbaren Chrome 158.0.8127.37 erzeugt der Lagunenkern aus Seed 17845293 denselben Startzustand je Stand. Der Test sendet die Kugelsprengung nach Schritt 44. Die tatsächliche Verarbeitung im asynchronen Worker ist in der Spalte „Treffer“ angegeben. Die Zeiten stammen aus `steps[].report.totalMs`. p95 ist der 285. aufsteigend sortierte Wert. Die Anzahl über 16,7 ms verwendet die ungerundeten Messwerte.

| Stand und Rohdaten | Zelle (x, y, z) | p95 (ms) | Max. (ms) | > 16,7 ms | Treffer (Schritt) | Direkt entfernte Zellen | Max. CPU-Fremdlast |
|---|---|---:|---:|---:|---:|---:|---:|
| [Ursprünglicher Halt 3](../../phase-3/3.1/messungen/rx-kern-bildhalt-3-02/messung.json) | 96, 38, 336 | 10,1 | 23,5 | 3 | 45 | 5.424 | 19,56 % |
| [Felsbericht](../../phase-3/3.1/messungen/fels-kern-gestuetzt-01/messung.json) | 93, 64, 384 | 15,3 | 20,1 | 7 | 59 | 5.421 | 18,16 % |
| [Fels-Endstand vor Integration](vorher/originalzelle.json) | 96, 38, 336 | 10,2 | 19,2 | 2 | 58 | 5.309 | 14,41 % |
| [Fels-Endstand vor Integration](vorher/felszelle.json) | 93, 64, 384 | 11,5 | 16,1 | 0 | 57 | 5.421 | 18,13 % |
| [Integration 1](nachher/originalzelle.json) | 96, 38, 336 | 6,8 | 19,3 | 1 | 57 | 5.309 | 18,97 % |
| [Integration 1](nachher/felszelle.json) | 93, 64, 384 | 8,3 | 21,7 | 2 | 54 | 5.421 | 13,69 % |

Die beiden frischen Vorherläufe stammen aus `3c61929c`. Der historische Halt-3-Lauf und der Fels-Endstand unterscheiden sich selbst an der Originalzelle um 115 direkt entfernte Zellen. Für den Integrationseffekt ist jeweils der frische Lauf an derselben Zelle der Bezug. Je Kombination gibt es eine Stichprobe unter aufgezeichneter Fremdlast. Die Laufnamen, Rohzeiten und Prüfsummen der geladenen Dateien stehen in den jeweiligen JSON-Dateien.

Die beiden Nachherläufe verwendeten das SIMD-WASM mit SHA-256 `90db01e74b80e60850890036afba9e3a4a2f968bf83ddab5af64c56fdacf0106`. Der p95 lag in diesen Läufen um 3,4 bzw. 3,2 ms niedriger. Das Maximum an der Originalzelle stieg um 0,1 ms, an der Felszelle um 5,6 ms. Über Budget lagen nachher die Schritte 60 (19,3 ms) an der Originalzelle sowie 57 (21,7 ms) und 64 (19,7 ms) an der Felszelle.

Die Spalte „Direkt entfernte Zellen“ zählt nur den Sprengschritt. Die Geländeprojektion unmittelbar danach meldete vor und nach Integration dieselben 50.000 bzw. 50.115 Quads. Die spätere Trümmerentwicklung unterschied sich. An der Felszelle verbuchte die Rückführung in Schritt 252 weitere 108 entnommene Zellen (506,25 kg), ohne neuen Edit. Das Endprotokoll weist dort 5.529 kumuliert entnommene Zellen aus, die Rückführungsbilanz meldet 0 verlorene und 0 hinzugewonnene Zellen. Nach 300 Schritten wurden an der Originalzelle 50.483/50.455 Quads (vorher/nachher) gemessen, an der Felszelle 50.532/53.345.

## Startansicht

Vorherbild aus dem Fels-Endstand bei 1920 × 1080, Stufe 2, AMD Radeon RX 7900 XTX (`0x744c`). Die Kamerakoordinaten sind `[10, 10.5, 3]`. [Vorherbild](vorher/start-stufe-2.png) · [Bildmessung](vorher/bildmessung.json)

**PASS.** Der direkte Vergleich der dekodierten RGBA-Werte ergab **0 von 2.073.600 abweichenden Pixeln**. Beide Pixelpuffer haben die SHA-256 `fd84e6efa5bac5c7bac06e24cac58d265e6f9125d06391ae8dfc16b9ded0ef61`. Für den Vergleich wurden beide PNGs mit dem PNG-Decoder aus Playwright geöffnet und je vier Kanalwerte pro Bildpunkt ohne Toleranz verglichen. [Nachherbild](nachher/start-stufe-2.png) · [Bildmessung](nachher/bildmessung.json)

Beide Vergleichsseiten verwenden `boden --bilderprobe --case 1920x1080:2`. Der Runner rendert zwölf Vorlaufbilder und sieben Aufnahmebilder mit Wasserzeit 12. Das volle Zeitmessprofil fügt vor dem Foto 100 feste Bilder und 100 Fahrtbilder ein. Die beiden historischen Vollprofil-Fotos [Fels 02](../../phase-3/3.1/messungen/fels-rx-gestuetzt-02/start-stufe-2.png) und [Fels 03](../../phase-3/3.1/messungen/fels-rx-gestuetzt-03/start-stufe-2.png) sind pixelidentisch. Gegenüber dem frischen Vorherbild weichen jeweils 27.935 Pixel ab, davon laut unveränderter Landmaske 16.558 Bodenpixel, 0 Pflanzenpixel und 11.377 sonstige Pixel. Die größte Kanalabweichung beträgt 19 von 255. Der Renderer verwendet bei gleichbleibender Kamera die Beleuchtungshistorie. Der Vorlauf unterscheidet sich zwischen den Profilen, eine einzelne Ursache ist damit nicht isoliert.

Zwei frühe Nachher-Versuche stoppten vor dem Start von Chrome. Die Hostprüfung erfasste einen weiteren als Messprozess klassifizierten PowerShell-Prozess (PID 47036). [Erster Versuch](nachher/bild-startabbruch-01.json) · [Zweiter Versuch](nachher/bild-startabbruch-02.json)

## Wasser an der Sandkante

**PASS.** Zwei frische Läufe von `shore-depth.mjs rx` im sichtbaren Chrome, jeweils exklusiv unter derselben Messsperre, erfassten Frame 64 und 65 mit Wasserzeit 12 in 2560 × 1440. Beide Stände zählten für beide Posen dieselben Pixel. Die Sandbank gegenüber hatte 22.299 in beiden Posen koplanare Pixel, das nahe Ufer 7.506. Beide Regionen zeigten 0 Wasser/Sand-Wechsel, 0 Wasser über gleich hohem Sand und 0 weitere Sichtbarkeitsänderungen. Die beiden Farbmontagen und die beiden Sichtbarkeitsmontagen (je 2220 × 578) stimmten paarweise in jedem RGBA-Pixel überein. [Vorhermessung](vorher/ufer.json) · [Nachhermessung](nachher/ufer.json) · [Farbe vorher](vorher/farbbild.png) · [Farbe nachher](nachher/farbbild.png) · [Sichtbarkeit vorher](vorher/sichtbarkeit.png) · [Sichtbarkeit nachher](nachher/sichtbarkeit.png)
