# Prüfsummen und Szenengegenprüfung

Die folgenden Befehle verwenden den Produktbuild dieses Branches aus `apps/weltraum-browser`. Für erneute Läufe jeweils neue Ausgabeordner setzen.

## G5 · Prüfsummen und Aufzeichnungen

```powershell
$referenceOut = [IO.Path]::GetFullPath('../../docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/referenzen')
$measurementPython = 'C:/IFI_SourceCode/Utils/Python/cpython-3.12.13-windows-x86_64-none/python.exe'
& $measurementPython -B tests/engine-v2/threads-host.py (Join-Path $referenceOut 'g5') hard-limits
```

Fallquelle und alter Endhash stammen aus der Version `a78e2053`. Die sieben Stadtfälle verwenden pro Bauart dieselben Befehle und Endschritte wie die zugehörigen Integrationsläufe. Bei F4 ist der Vergleichsschritt 900 zusätzlich enthalten.

Die direkte WASM-Ausführung liest den Endhash und prüft Zellen und Masse in jedem Schritt. Die zweite Ausführung lädt die neu gebundene Aufzeichnung in einen frischen Produkt-Worker. Der E8-Kugellastfall lief ursprünglich als gesonderte Lastprobe und verwendet für beide Ausführungen diesen Pfad. Der Abgleich vergleicht den neuen seriellen Endhash mit 1, 2, 4 und 6 Threads je SIMD-Art.

Der Lauf [g5-candidate1](g5-candidate1/) endete in Chrome 158.0.8127.89 mit Exitcode 0. Die 760 Ausführungen umfassten 370 neu gebundene und durch den Produkt-Worker bestätigte Aufzeichnungen. Alle Threadzahlen und Wiederholungen stimmten innerhalb ihrer SIMD-Art überein. Alle 380 Endhashes wichen von Zusammenführung 2 ab. [Prüfsummentabelle](g5-candidate1/abgleich.md) · [Vollständiger Abgleich](g5-candidate1/abgleich.json)

Der Lauf [g5-endstand](g5-endstand/) prüfte die WASM-Dateien `00cae648`, `2c911fd3`, `1d614526` und `9524d624`. Er endete mit Exitcode 0 nach 760 Ausführungen. Der Abgleich enthält 380 gegenüber Zusammenführung 2 geänderte Endhashes, 370 wiedergegebene Aufzeichnungen und null Abweichungen zwischen Threadzahlen oder Wiederholungen. [Prüfsummentabelle](g5-endstand/abgleich.md) · [Vollständiger Abgleich](g5-endstand/abgleich.json)

Die Stadt-Ruhereferenz für Schritt 120 lautet `7fd9c552ee0ef1b9`. Zwei Node-Läufe je Bauart, die beiden sichtbaren Browserfälle und der gesondert gestartete native Ruhelauf bestätigten den Wert. [Node](g5-endstand/wasm-city.ndjson) · [Browser](g5-endstand/stadt-ruhe-consumer/) · [Nativ](g5-endstand/native-stadt-ruhe.txt)

### Abnahme

Auf den vier [WASM-Dateien der Abnahme](g5-abnahme/wasm.json) bestand die vollständige Matrix in Chrome 158.0.8127.89. Je SIMD-Art stimmten alle 31 Referenz- und sieben Stadtfälle seriell und mit 1, 2, 4 und 6 Threads in beiden Ausführungen überein. Die 760 Ausführungen umfassen 380 direkte Kernläufe, 370 Wiedergaben neu gebundener Aufzeichnungen im Produkt-Worker und zehn Wiederholungen der historischen Kugellastprobe. Alle 380 Endhashes unterscheiden sich von Zusammenführung 2. Die Tabelle enthält die 76 seriellen Werte. Der JSON-Abgleich enthält zusätzlich alle Threadzahlen, die festen Stadtprüfpunkte und die Pfade zum Integrationsstand.

Die drei Prüfpfade für die Stadt-Ruhereferenz bestätigen erneut `7fd9c552ee0ef1b9` in Schritt 120. [Prüfsummentabelle](g5-abnahme/abgleich.md) · [Vollständiger Abgleich und Aufzeichnungen](g5-abnahme/) · [Node](g5-abnahme/wasm-city.ndjson) · [Browser](g5-abnahme/stadt-ruhe-consumer/) · [Nativ](g5-abnahme/native-stadt-ruhe.txt)

## G6 · Lagune, Wüste, Sprengplatz und Licht

```powershell
$sceneryOut = Join-Path $referenceOut 'g6'
$measurementLock = Join-Path (Split-Path (git rev-parse --path-format=absolute --git-common-dir)) '.hestia-engine-v2-2.1-measure.lock'
$env:HESTIA_LAGOON_OUT = Join-Path $sceneryOut 'lagune'
node tests/engine-v2/lagoon-comparison.mjs harte-grenzen (Get-Location).Path $measurementLock

$env:HESTIA_V2_GPU = 'rx'
$env:HESTIA_V2_DARK_COVER = '1'
$env:HESTIA_V2_WUESTE = '1'
$env:HESTIA_V2_CASE_DIR = Join-Path $sceneryOut 'browser'
& $measurementPython -B tests/engine-v2/threads-host.py (Join-Path $sceneryOut 'host') playwright test --config playwright.engine-v2.config.ts lagune-produkt-ruhe.spec.ts wueste.spec.ts sprengplatz.spec.ts light-stability.spec.ts hard-limits-scenery.spec.ts --grep 'Lagune Produkt-RAF|Wüste |Messfall (sphere|grenade|repeat-sphere|sprengplatz-unberuehrt)$|Lichtruhe|Sprengplatz Kugelkontrolle|Stadtblock Partikelmaterial'
node tests/engine-v2/hard-limits-scenery-report.mjs $sceneryOut > (Join-Path $sceneryOut 'abgleich.json')
```

Der Abgleich zählt geänderte Bildpixel und vergleicht GPU-Zeiten, Aufzeichnungen und Eingriffsschritte mit den Rohdaten aus Zusammenführung 2. Die Kugelkontrolle hält die Simulation bei Schritt 74, 105, 165 und 210 an und prüft die Bilder beider neuen SIMD-Ausführungen auf Gleichheit. Eine separate F4-Probe liest Stoff- und Paletten-IDs aus echten Worker-Nachrichten aus und hält den Farbwert eines sichtbaren Partikelpixels fest.

Der Diagnoselauf [g6-candidate2](g6-candidate2/) endete mit 18 von 21 bestandenen Produktfällen. Die Lagunen- und Wüstenklicks erreichten den Worker nicht. Bei identischen Kerndaten veröffentlichte der Lagunenimport 212 statt 2.553 Belegungsblöcke und der Wüstenimport 0 statt 5.395. Beide Importpfade befüllten den neuen Belegungscache nur bei einzeln eingefügten Zellen. [Erste Terrainprojektion](g6-candidate2/terrain-initial.ndjson) · [Bildabgleich](g6-candidate2/abgleich.json)

Alle zehn wiederholten Kugeln wurden an den vorgesehenen Schritten angeboten und jeweils in den darauffolgenden Schritten vollständig verarbeitet. Die vorherige Prüfung erwartete bereits am Angebotsschritt entfernte Zellen. Die separat angestoßenen Lagunen- und Wüsteneingriffe ergaben wie im Integrationsstand 4.935 beziehungsweise 6.213 entfernte Zellen. [Angebot und Verarbeitung](g6-candidate2/edit-application.ndjson)

Die F4-Canvasprobe beobachtete die Stoff-ID 14 und die Paletten-ID 6 für ein Partikel aus sieben Asphaltzellen. Der Renderer zeichnete `#374248`. Das Canvas lieferte am Stichprobenpixel RGBA `[54,66,72,248]`. [Worker- und Farbdaten](g6-candidate2/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikelmaterial.json) · [Canvas](g6-candidate2/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikel-canvas.png)

### Endstand

Alle 21 Produktfälle und die 12 Lagunenansichten liefen mit Exitcode 0 im sichtbaren Chrome 158.0.8127.89. Die sechs Lagunenfarbbilder und Masken stimmen pixelgenau. Der Lagunenklick erreichte die Ursprungszelle `(95, 38, 335)` und entfernte 4.935 Zellen über die Schritte 3–7. Der feste Wasserzeitpunkt und alle Aufnahmen nach dem Eingriff liegen bei gehaltenem Schritt 7. Der Wüstenklick erreichte `(213, 41, 180)` und entfernte 6.213 Zellen über die Schritte 402–409. Die Wüstenmasken sind pixelgenau. Die beiden stationären Wüstenbilder unterscheiden sich jeweils um 176 Pixel vom Integrationsstand.

Die Sprengplatz-Kugelkontrolle beendete beide SIMD-Ausführungen mit `63427310a802fa14` und jeweils 4.992 entfernten Zellen. Die vier Vollbilder stimmen zwischen 0 und 6 Threads pixelgenau. Gegenüber Zusammenführung 2 ändern sich 0, 14.175, 11.702 und 14.188 Pixel. In allen drei Lichtkontrollen blieben alle Bildfolgen pixelgleich. Der F4-Worker meldete erneut Stoff-ID 14 und Paletten-ID 6 für ein Partikel aus sieben Asphaltzellen. Das Canvas zeigte `#374248` mit gemessenem RGBA `[54,66,72,220]`.

[Bild-, Zeit- und Eingriffsabgleich](g6-endstand/abgleich.json) · [Belegungsbytes vor dem ersten Schritt](g6-endstand/terrain-initial.json) · [Worker- und Farbwerte](g6-endstand/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikelmaterial.json) · [Canvas](g6-endstand/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikel-canvas.png)

### Abnahme

Auf den vier [WASM-Dateien der Abnahme](g6-abnahme/wasm.json) bestanden 21 sichtbare Chrome-Produktfälle, 12 Lagunenansichten und der maschinelle Bildabgleich. Alle sechs Lagunenfarbbilder und Masken stimmen pixelgenau. Über die zwölf Ansichten lag die größte absolute Änderung der GPU-p95 bei 2,049 ms. Der reale Lagunenklick entfernte 4.935 Zellen über die Schritte 3–7 und die nachfolgenden Bilder hielten Schritt 7.

Die sechs Wüstenmasken blieben pixelgenau. Die frühen Farbbilder änderten sich um 0–624 Pixel. Beide Bilder der Wüstenruhe unterscheiden sich um je 176 Pixel vom Integrationsstand und stimmen im eigenen Lauf überein. Am selben Klicktreffer `(213, 41, 180)` wurden 6.213 Zellen über die Schritte 401–408 entfernt. Im Prüfausschnitt änderten sich 1.381 Pixel gegenüber früher 1.455. Vor dem ersten Schritt stimmen Blockindizes und Belegungsbytes in beiden Szenen mit dem Integrationsstand überein.

Die vier synchronisierten Sprengplatzbilder stimmen pixelgleich zwischen seriellem SIMD-Kern und sechs SIMD-Threads. Beide Läufe entfernten 4.992 Zellen und erreichten `44d48af3c1a6bd90`. Gegenüber Zusammenführung 2 ändern sich 0, 14.175, 11.702 und 14.188 Pixel. Alle drei Lichtfolgen blieben unverändert. Die F4-Probe erfasste in Schritt 123 ein Asphaltpartikel aus sieben Zellen mit Stoff-ID 14 und Paletten-ID 6. Der Canvas zeichnet `#374248` mit gemessenem RGBA `[54,66,72,220]`.

[Bild-, Zeit- und Eingriffsabgleich](g6-abnahme/abgleich.json) · [Belegungsbytes vor dem ersten Schritt](g6-abnahme/terrain-initial.json) · [Worker- und Farbwerte](g6-abnahme/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikelmaterial.json) · [Canvas](g6-abnahme/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikel-canvas.png)
