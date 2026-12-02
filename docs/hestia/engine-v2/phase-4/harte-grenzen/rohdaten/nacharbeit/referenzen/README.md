# Referenzen und Szenengegenprüfung der Nacharbeit

## G6 · Neue Aufzeichnungen

Der Vergleich bindet die Aufzeichnungen aus `8b33c042` an die vier WASM-Dateien der Nacharbeit. Eingabebefehle, Arbeitsgrenzen, Endschritte und feste Stadtprüfpunkte bleiben identisch. 37 Fälle je Spur werden zuerst direkt im WASM und anschließend als neu gebundene Aufzeichnung im Produkt-Worker ausgeführt. Der historische Kugellastfall wird zweimal mit dem ursprünglichen Lastwerkzeug ausgeführt, weil er keine Produktaufzeichnung hat.

```powershell
# Aus apps/weltraum-browser
$out = [IO.Path]::GetFullPath('../../docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/nacharbeit/referenzen')
$measurementPython = 'C:/IFI_SourceCode/Utils/Python/cpython-3.12.13-windows-x86_64-none/python.exe'
& $measurementPython -B tests/engine-v2/threads-host.py (Join-Path $out 'g6') hard-limits-followup
```

Die vollständige Matrix bestand mit den vier geprüften Lieferdateien in Chrome 158.0.8127.89. Die 760 Ausführungen umfassen 380 direkte Kernläufe, 370 Wiedergaben im Produkt-Worker und zehn Wiederholungen der historischen Kugellastprobe. Alle Fälle und festen Stadtprüfpunkte stimmten innerhalb jeder SIMD-Art bei 0, 1, 2, 4 und 6 Threads überein. Alle 380 Endprüfsummen unterscheiden sich vom tatsächlich archivierten Stand `8b33c042`. [Prüfsummentabelle](g6/abgleich.md) · [Fallvergleich](g6/abgleich.json) · [Aufzeichnungen und Hostdaten](g6/) · [Geprüfte WASM- und Wrapper-Dateien](g6/wasm.json)

Die Stadt-Ruhereferenz in Schritt 120 lautet `4639df4734530c99`. Je zwei Node-Wiederholungen mit Scalar und SIMD, der vollständige Node-Stadtprüfer, der native Ruhelauf und die beiden sichtbaren Stadtprüfungen bestätigten den Wert. Die native Prüfung mit dem Testpin aus `8b33c042` ist erhalten. [Scalar](stadt-ruhe-scalar.json) · [SIMD](stadt-ruhe-simd.json) · [Node-Stadtprüfer](wasm-city.ndjson) · [Browser](stadt-ruhe-consumer/) · [Nativ vorher](stadt-ruhe-native-vorher.txt) · [Nativ nach neuem Testpin](stadt-ruhe-native.txt)

## G8 · Ursache der 176 historischen Wüstenpixel

Die beiden Aufnahmen liefen in Zusammenführung 2 bei den Schritten 341 und 384 und in `8b33c042` bei 342 und 387. Beide Reihen verwenden dieselbe Kamera `patch_02` bei 1920 × 1080 in Qualitätsstufe 2. Die Bilder innerhalb jeder Reihe sind pixelgleich. Beide Vergleiche zwischen den Reihen ergeben dieselben 176 geänderten Pixel. Die lokalen PNG-Bytes stimmen mit den zugehörigen Git-LFS-Objekthashes überein. [Aufnahmen, Simulationsschritte und Pixelkoordinaten](wueste-ruhe-ursache/geometrie.json)

Dieselbe Wüstenquelle erzeugt mit dem archivierten seriellen SIMD-Kern aus `a78e2053` einen ruhenden Zustand mit 18.992.830 Geländezellen, 29 Körperzellen und 116 bilanzierten Partikelzellen. Der Kern aus `8b33c042` enthält an allen vier Vergleichsschritten 18.992.815 Geländezellen, 41 Körperzellen und 119 bilanzierte Partikelzellen. Der erste veröffentlichte Bruch liegt bei Schritt 26 beziehungsweise 87. 46 Sandvoxel sind nur im alten Gelände belegt und 31 nur im neuen. Der gemeinsame 29-Zellen-Körper hat in beiden Reihen dieselbe Pose. In `8b33c042` bleibt zusätzlich der schlafende 12-Zellen-Sandkörper 12 bei ungefähr `(29,63; 12,02; 29,75) m`. [Geometrie, ruhende Körper und Veröffentlichungen](wueste-ruhe-ursache/geometrie.json)

Die RX-Gegenprobe zeichnete beide Geometriezustände mit derselben Kamera und demselben Q2-Renderer. Beide Kontrollbilder sind pixelgenau zu den historischen Vollbildern. Der Austausch allein des Geländes ändert gegenüber alt 173 Pixel und der Austausch allein der Körper 17. Der gemeinsame Austausch reproduziert genau das historische 176-Pixel-Muster einschließlich aller Positionen. Damit sind die unterschiedlichen geometrischen Ruhezustände als Ursache belegt. [Vergleich](wueste-ruhe-ursache/renderer-abgleich.json) · [Alt](wueste-ruhe-ursache/alt.png) · [Neu](wueste-ruhe-ursache/neu.png) · [Nur Gelände getauscht](wueste-ruhe-ursache/nur-gelaende.png) · [Nur Körper getauscht](wueste-ruhe-ursache/nur-koerper.png)

Die Gegenprobe verwendet den regulären Windows-Mess-Lock. Für eine Wiederholung einen neuen Ausgabeordner wählen.

```powershell
node tests/engine-v2/wueste-ruhe-diagnose.mjs (Join-Path $out 'wueste-ruhe-wiederholung') render
```

## G8 · Produktläufe der Nacharbeit

Die Lagunenreihe vergleicht Bilder und GPU-Zeiten an zwölf festen Ansichten. Die Produkttests prüfen die sichtbaren Routen, Klicks, Wiedergaben, Lichtfolgen und den Materialnachweis im Stadt-Canvas. Der Bildabgleich führt für die Vergleichsbilder die Abweichungen zu Zusammenführung 2 und zum Abnahmestand `8b33c042` auf.

```powershell
# Aus apps/weltraum-browser mit den finalen WASM-Dateien im Vite-Produktbuild
$scenery = Join-Path $out 'g8'
$measurementLock = Join-Path (Split-Path (git rev-parse --path-format=absolute --git-common-dir)) '.hestia-engine-v2-2.1-measure.lock'
$env:HESTIA_LAGOON_OUT = Join-Path $scenery 'lagune'
node tests/engine-v2/lagoon-comparison.mjs harte-grenzen (Get-Location).Path $measurementLock

$env:HESTIA_V2_GPU = 'rx'
$env:HESTIA_V2_DARK_COVER = '1'
$env:HESTIA_V2_WUESTE = '1'
$env:HESTIA_V2_CASE_DIR = Join-Path $scenery 'browser'
& $measurementPython -B tests/engine-v2/threads-host.py (Join-Path $scenery 'host') playwright test --config playwright.engine-v2.config.ts lagune-produkt-ruhe.spec.ts wueste.spec.ts sprengplatz.spec.ts light-stability.spec.ts hard-limits-scenery.spec.ts --grep 'Lagune Produkt-RAF|Wüste |Messfall (sphere|grenade|repeat-sphere|sprengplatz-unberuehrt)$|Lichtruhe|Sprengplatz Kugelkontrolle|Stadtblock Partikelmaterial'
node tests/engine-v2/hard-limits-scenery-report.mjs $scenery --followup > (Join-Path $scenery 'abgleich.json')
```

In Chrome 158.0.8127.89 auf der RX 7900 XTX bestanden 21 sichtbare Produktfälle, zwölf Lagunenansichten und beide Bildvergleiche. Der Abgleich erfasste 54 Bilder zu `8b33c042`. [Rohdaten](g8/) · [Geprüfte WASM- und Wrapper-Dateien](g8/wasm.json) · [Bildvergleich](g8/abgleich.json)

- Die sechs Lagunenfarbbilder und Masken stimmen zu beiden Ausgangsständen pixelgenau. Der Klick entfernte 4.935 Zellen über die Schritte 2–5. Die über zwölf Ansichten beobachtete größte absolute Änderung der GPU-p95 zu Zusammenführung 2 betrug 2,407 ms.
- Alle sechs Wüstenmasken sind pixelgenau. Die frühen Farbbilder änderten sich gegenüber Zusammenführung 2 um 313–1.437 Pixel. Beide Aufnahmen im Stillstand differieren jeweils um 134 Pixel gegenüber Zusammenführung 2 und 147 gegenüber `8b33c042`. Die Sandkugel traf `(213, 41, 180)` und entfernte 6.213 Zellen in Schritt 397–402. Im Prüfausschnitt änderten sich 1.383 Pixel.
- Im Sprengplatz stimmen alle vier synchronisierten Bilder bei 0 und 6 SIMD-Threads pixelgenau. Beide Spuren entfernten 4.992 Zellen und erreichten `3852cad17dcfb813`. Alle Lichtfolgen blieben pixelgleich. Der F4-Worker meldete Beton mit Stoff-ID 9 und Paletten-ID 1. Das Canvas zeigte `#b8beb8` mit gemessenem RGBA `[183,190,183,227]`. [Canvasprobe](g8/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikelmaterial.json)
