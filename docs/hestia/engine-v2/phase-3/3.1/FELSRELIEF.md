# Paket 3.1 · Felsrelief der Lagune

## Form und Kollision

Der erste Versuch nahm Zellen mitten aus senkrechten Wänden und ließ häufig eine Felsdecke darüber stehen. Diese zusätzlichen Überhänge waren im sichtbaren Chrome besonders an der rechten Stufenwand zu erkennen. Der Eigentümer hat diesen Stand verworfen.

Die korrigierte Belegung versetzt den Grundriss trockener Stufenkanten im 0,125-m-Raster. Vorsprünge wachsen vom Boden her auf. Einschnitte öffnen sich nach oben. Die schmalen Flanken schräg durch das Raster laufender Wände sind zu breiteren Facetten zusammengefasst. Das WASM lädt dieselben Zellen für Kollision und Zerstörung. Die rechte Wand außerhalb des 64-m-Kerns verwendet die gleiche Form für Landschaft und Schatten. Die Materialpalette stammt aus dem abgenommenen Untergrund.

| Kern bei Seed 17845293 | Spalten mit Luft unter Fels | Nach unten sichtbare Zellflächen | Fläche |
| --- | ---: | ---: | ---: |
| Abgenommener Untergrund | 5.481 | 5.513 | 86,14 m² |
| Verworfener Versuch | 14.591 | 15.924 | 248,81 m² |
| Korrigierter Stand | 5.481 | 5.513 | 86,14 m² |

Der Vergleich zählt jede besetzte Zelle über einer leeren Zelle im initialen WASM-Kern. Die Weltuntergrenze ist ausgenommen. Im korrigierten Stand sind **null** nach unten gerichtete Flächen gegenüber der abgenommenen Basis hinzugekommen. Ein zweiter Test vergleicht Lage und Höhe sämtlicher Luftlücken auch im Außenbereich von X −40 bis 100 m und Z −16 bis 96 m für zwei Seeds. Am festen Querschnitt der rechten Wand gehen einzelne 0,125 m breite Kantenstücke von 44 auf 7 zurück, an der Mittelinsel von 20 auf 0. [Belegungsvergleich](messungen/fels-basis/unterseitenvergleich.json)

Die vorhandene Bepflanzung wird auf die endgültige Oberfläche gesetzt. Neue Farne und Bodendecker erhalten eine tragende Felsfläche mit Platz für das Modell. Die Wandranken hängen mit ihren oberen Modellzellen am Fels. Die Platzierung verwendet die gelieferten Modelle in Originalgröße und Vierteldrehungen.

## Bilder

Die Vergleichstafel zeigt Startkamera, Vordergrund und Blick zur Ferne in beiden Stufen sowie Zielbild 12463 und Bild 3. Die letzte Bildreihe vergleicht denselben Ausschnitt der rechten Wand vor dem Relief, im verworfenen Versuch und nach der Korrektur. [Vergleichstafel](Vergleich-Felsrelief.jpg)

| Kamera | Stufe 2 | Stufe 3 |
| --- | --- | --- |
| Start | [Bild](messungen/fels-rx-gestuetzt-03/start-stufe-2.png) | [Bild](messungen/fels-rx-gestuetzt-03/start-stufe-3.png) |
| Vordergrund | [Bild](messungen/fels-rx-gestuetzt-03/vordergrund-stufe-2.png) | [Bild](messungen/fels-rx-gestuetzt-03/vordergrund-stufe-3.png) |
| Ferne | [Bild](messungen/fels-rx-gestuetzt-03/ferne-stufe-2.png) | [Bild](messungen/fels-rx-gestuetzt-03/ferne-stufe-3.png) |

## Farbmessung und Abnahme

| Startansicht | Bewuchs am Land | Hellstes Bodendrittel RGB | Dunkelstes Bodendrittel RGB | Nachbardifferenz | Bilinear |
| --- | ---: | --- | --- | ---: | ---: |
| Zielbild 12463, geschätzte Maske | 52,23 % | 203 / 197 / 167 | 42 / 53 / 65 | 0,1193 | 0,1050 |
| Untergrund vor Relief, Stufe 2 | 50,24 % | 243 / 219 / 181 | 106 / 107 / 105 | 0,0706 | 0,0630 |
| Untergrund vor Relief, Stufe 3 | 50,24 % | 243 / 220 / 181 | 104 / 106 / 105 | 0,0696 | 0,0626 |
| Gestützte Felsstufen, Stufe 2 | **53,42 %** | 236 / 213 / 178 | **100 / 93 / 85** | **0,0693** | 0,0624 |
| Gestützte Felsstufen, Stufe 3 | **53,42 %** | 236 / 214 / 178 | **98 / 92 / 84** | **0,0692** | 0,0623 |

**PASS** für 50–60 % Bewuchs im Startbild und für die Obergrenze von 115 / 105 / 92 beim dunkelsten Drittel. In der Nahaufnahme beträgt der Pflanzenanteil 39,55 %. **FAIL** für die geforderte Nachbardifferenz von mindestens 0,12. Sie liegt nach dem Zusammenfassen der schmalen Rasterkanten sogar geringfügig unter der Basis. Die beanstandeten zusätzlichen Überhänge sind beseitigt. Die quantitative Rauheitsabnahme bleibt offen.

Für die Nachbardifferenz wird das gesamte Bild auf 960 Pixel Breite verkleinert. Gezählt wird ein Ursprung, wenn er selbst sowie sein rechter und unterer Nachbar unbewachsener Boden sind. Pro Ursprung werden die beiden absoluten Helligkeitsdifferenzen summiert, dann wird gemittelt. Die Helligkeit ist 0,2126 R + 0,7152 G + 0,0722 B für RGB-Kanäle zwischen 0 und 1. Die Hauptspalte verwendet das nächste Pixel, die letzte bilineare Abtastung. Beide verwenden dieselben Ursprünge. Der frühere grobe Farbvergleich des Auftraggebers ergab 0,079 für die Basis und 0,160 für das Zielbild. Die hier verwendeten Bodenmasken und Verfahren reproduzieren diese Zahlen nicht exakt. [Nachmessung der archivierten Bilder](messungen/fels-basis/bildmessung.json) · [Frühere Farbmessung und Masken](NACHBESSERUNG-BODEN.md)

## Kosten auf der RX 7900 XTX

WebGPU-Timestamps in sichtbarem Chrome 158.0.8127.37 auf dem Tischrechner über Windows-RDP. Je Fall wurden 100 feste und 100 bewegte Bilder in nativer Auflösung gemessen. Alle vier Zeitmessungen sind vollständig. Die CPU-Fremdlast lag im Endlauf bei 13,1–21,5 %. Die Tabelle gibt p95 / Höchstwert in Millisekunden an. [Aktueller Lauf mit Rohzeiten und Prüfsummen](messungen/fels-rx-gestuetzt-03/messung.json) · [Basislauf](messungen/boden-rx-endstand-02/messung.json)

| Auflösung und Stufe | Basis fest | Aktuell fest | Basis Fahrt | Aktuell Fahrt |
| --- | ---: | ---: | ---: | ---: |
| 1920 × 1080 · 2 | 1,17 / 1,31 | 1,06 / 1,53 | 1,76 / 2,60 | 1,39 / 2,13 |
| 1920 × 1080 · 3 | 0,94 / 1,59 | 0,75 / 1,28 | 2,16 / 3,89 | 2,06 / 2,50 |
| 3840 × 2160 · 2 | 3,44 / 4,38 | 2,89 / 3,92 | 3,37 / 3,95 | 3,15 / 3,70 |
| 3840 × 2160 · 3 | 2,56 / 2,98 | 2,22 / 2,74 | 5,09 / 5,43 | 4,80 / 5,34 |

| Zustand des 64-m-Kerns | Belegte 16³-Blöcke | Davon gemischt | Geländeflächen |
| --- | ---: | ---: | ---: |
| Abgenommener Untergrund, vor einer Sprengung | 2.560 | 1.361 | 50.590 |
| Gestütztes Relief, vor der Sprengung | 2.553 | 1.354 | 49.287 |
| Unmittelbar nach dem Sprengschritt | 2.552 | 1.353 | 50.115 |
| Nach Schritt 300 | 2.552 | 1.361 | 50.979 |

Die Flächen sind die vom Renderer zusammengefassten Gelände-Quads vor der Sichtbarkeitsprüfung. Bei gleicher Szene sinkt die Anfangszahl um sieben gemischte Blöcke und 1.303 Quads. [Basiszählung](messungen/fels-basis/belegung.json)

Die Kugelsprengung traf einen gestützten Vorsprung der Mittelinsel bei Zelle `(93, 64, 384)`. Schritt 59 entfernte 5.421 Zellen in **6,1 ms**. Davon entfielen 2,0 ms auf das Erzeugen, 0,5 ms auf das Anwenden und 3,5 ms auf die Übergabe an Rapier. Über 300 Schritte lag p95 bei 15,3 ms. Der Spitzenwert von **20,1 ms** in Schritt 69 bestand überwiegend aus Physik (14,3 ms) und Rapier-Übergabe (5,1 ms). Die höchste erfasste Fremdlast im Kernlauf betrug 18,2 %. Das ist eine Messung unter freigegebener Systemlast. [Kernlauf mit Einzelschritten](messungen/fels-kern-gestuetzt-01/messung.json)

## Rückprüfung und Wiederholung

**PASS** für die Wasserkante im sichtbaren Chrome auf der RX. Zwischen zwei Fahrbildern wechselten 0 von 22.299 koplanaren Bildpunkten an der gegenüberliegenden Sandbank und 0 von 7.506 am nahen Ufer. **PASS** für die Belegung beider Seeds einschließlich Zerstörung, die beiden Pflanzenprüfungen und die TypeScript-Prüfung des Engine-V2-Bereichs. RTX und Arc wurden in diesem Schritt nicht gemessen. [Uferprotokoll](wasser/fels-ufer-gestuetzt-02/ufer.json) · [Geometrieprüfung](messungen/fels-basis/geometrie-test.txt)

Aus `apps/weltraum-browser` mit einem neuen Laufnamen, der üblichen gemeinsamen Messsperre und dem vollständigen Zielbild:

```powershell
$lock = 'C:/IFI_SourceCode/Temp/WeltraumSpiel/.hestia-engine-v2-2.1-measure.lock'
$runs = '../../docs/hestia/engine-v2/phase-3/3.1/messungen'
node tests/engine-v2/fels-unterseiten.mjs "$runs/fels-basis/untergrund-17845293.bin" "$runs/fels-rx-endstand-02/verworfene-belegung.bin"
node tests/engine-v2/lagune-hoehen.mjs
node tests/engine-v2/halt3.mjs rx fels-neuer-bildlauf boden --fels --lock $lock --zielbild 'C:/Pfad/12463.png'
node tests/engine-v2/halt3.mjs rx fels-neuer-kernlauf core --blast-cell '93,64,384' --allow-background-cpu --lock $lock
node tests/engine-v2/shore-depth.mjs rx fels-neuer-uferlauf
```

Der Schalter `--fels` erfasst erst die vollständige Zeitmatrix und meldet anschließend verfehlte Bildziele als Fehler. Zu den archivierten Zwischenständen gehören die vom Eigentümer verworfene Geometrie, drei durch konkurrierende Messprozesse ausgeschlossene Zeitmessungen sowie die Bildläufe mit verfehltem Rauheitsziel. [Verworfener Lauf](messungen/fels-rx-endstand-02/messung.json)
