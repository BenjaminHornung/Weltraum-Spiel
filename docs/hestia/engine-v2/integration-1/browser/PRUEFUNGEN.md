# Browserprüfung auf der Radeon RX 7900 XTX

Am 1. Dezember 2026 liefen die Paketprüfungen nacheinander im sichtbaren Chrome. WebGPU meldete AMD Radeon RX 7900 XTX, Gerät 0x744c, Hardwareadapter und Timestamp-Abfragen. Beim Lagunentest bestätigten die WDDM-Prozessspeicherzähler die LUID `luid_0x00000000_0x00016CB1`. Die Integrationsdist enthielt die SIMD-WASM mit SHA-256 `90db01e74b80e60850890036afba9e3a4a2f968bf83ddab5af64c56fdacf0106`.

## Lagune

Die Playwright-Funktionsprüfung bestand in allen vier Läufen. Das strengere Kriterium für die sichtbare Explosion verlangt eine Änderung spätestens im zweiten Compositorbild. Alle drei Aufnahmen zeigten sie erstmals im dritten. Die ursprüngliche 3.1-Dist reproduzierte den Befund auf demselben Rechner. Der Szenenframe mit dem Eingriff erreichte in jedem Lauf im zweiten Frame die GPU-Fertigmeldung.

| Dist und Fall | Schritte | GPU-Frames | GPU p95 / max (ms) | Schritte >16,7 ms / max (ms) | Schlechtestes 60er-Mittel (ms) | Erstes geändertes Compositorbild |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Integration, Timing | 300 | 528 | 1,600 / 1,857 | 2 / 19,4 | 6,075 | ohne Aufnahme |
| Integration, Capture 1 | 120 | 133 | 1,638 / 1,817 | 1 / 20,8 | 5,943 | 3, +73,45 ms |
| Integration, Capture 2 | 120 | 132 | 1,677 / 1,867 | 2 / 21,9 | 5,953 | 3, +77,39 ms |
| Original 3.1, Capture | 120 | 132 | 1,604 / 2,152 | 2 / 17,0 | 7,445 | 3, +78,69 ms |

Die Kernbedingung verlangt gleichzeitig null Schritte über 16,7 ms und höchstens 8 ms für das schlechteste 60er-Mittel. Alle vier Läufe verfehlten die erste Bedingung. Bereits der historische RX-Endstand hatte bei 300 Schritten drei Überschreitungen und maximal 23,5 ms. Die frühere 3.1-Messung am Laptop ergab für RTX und Arc jeweils Compositorbild zwei. Für die RX gibt das Paket keine Grenze für GPU-Framezeiten vor. [Historische RX-Messung](../../phase-3/3.1/HALT-3.md) · [Historische Laptopmessung](../../phase-3/3.1/HALT-2.md)

Der Vergleich verwendet Seed 17845293, Qualitätsstufe 2 und 1920 × 1080. Der Klick lag bei (969, 584). Die Messung zählt CDP-Screencast-JPEGs anhand ihres Zeitstempels nach dem Ende des simulierten Eingriffs. Sie vergleicht den 120 × 120 Pixel großen Bereich um den Klick in einer auf 30 × 30 reduzierten Darstellung. Im ersten Capture lagen die ersten drei Zählwerte bei 13, 9 und 490 geänderten Pixeln, die Erkennungsschwelle bei 18. Die Originaldaten enthalten Zeitstempel, Empfangszeiten, erste Schritte oberhalb der Zeitgrenze, GPU-Passzeiten und CPU-Fremdlast. [Laufübersicht](laufuebersicht.json)

Der Vergleichsbuild kam aus dem Originalcommit `3c61929c7ede25b0816afbc7192fc8a80c36b63d` mit der SIMD-SHA `db8e565821a4512dc3e87f243a430ae414536d4d3f24c8ae86caf5aac0288584`. Der erste Nachverarbeitungsschritt verlangte vom Originalkern den später hinzugekommenen Eindringtiefenzähler und endete mit Exit 1. Die Browseraufnahme selbst bestand. Der korrigierte Auswerter hat dieselben unveränderten Daten nochmals ausgewertet und die fehlende Messgröße als `null` ausgegeben. [Originalprotokoll](lagune-31-capture-01/raw.json) · [Nachauswertung samt Eingabe- und Auswerterhash](lagune-31-capture-01/auswertung.json)

## Bauwerksreferenzen

**11/11 PASS in 34,5 s.** Jede Szene wurde im sichtbaren Browser vollständig nachgespielt. Sämtliche 75 Screenshot-SHAs stimmen mit den zugehörigen Schritten überein. Für jede Szene bestätigte ein frischer Worker den Endhash des ersten Durchlaufs. Der Belegordner enthält Schrittberichte, beide Replay-Belege und je ein repräsentatives Bild. [Szenenindex mit Endhashes](referenzen/index.json)

Alle 75 vollständigen PNGs liegen zusätzlich in einem ZIP mit 6.100.467 Bytes. Jede entpackte Datei wurde gegen die im jeweiligen Schrittbericht hinterlegte SHA-256 geprüft. ZIP-SHA-256 `9a9b83d89112cfb681f81bd22431a011b80a1e490139e8a02862c66231b822c0`. [Vollständige Referenzbilder](referenzbilder-rx-01.zip)

## Licht- und Sprengplatz-Smokes

**16/17 in 4,3 Minuten.** Die drei Lichtruhefälle und 13 der 14 Fälle aus `sprengplatz.spec.ts` bestanden. Im unbeschädigten Haus verfehlte beim längeren Ruhetest Frame 398 den Vergleich mit Frame 396. Von 2.073.600 Pixeln änderten sich zwei, mit maximal 96 Helligkeitsstufen in einem RGB-Kanal. Die vier Vergleiche ergaben `[0,2,0,0]` bei gefordertem `[0,0,0,0]`. Die Seite war sichtbar und der Kern meldete durchgehende Ruhe. Der ursprüngliche Test speicherte das erste und zweite Bild der Fünferfolge. [Vollständige Smoke-Rohdaten](smokes-rx-01.zip)

## Nachprüfungen am korrigierten Produktbuild

Ein abgedecktes, sichtbares Chrome-Fenster zeigte durchgehend eine dunkle Fläche. Die echten Bilddaten stammen aus dem WebGPU-Canvas am Ende des Produkt-RAF. Ein Screenshotvergleich prüfte die Deckfarbe an allen 1920 × 1080 Positionen. Die ursprünglichen Zeit- und Compositormessungen oben gehören zum vorherigen Build.

| Prüfobjekt | SIMD-WASM SHA-256 | Bindings-JS SHA-256 |
| --- | --- | --- |
| Integration, korrigierter Produktbuild | `90db01e74b80e60850890036afba9e3a4a2f968bf83ddab5af64c56fdacf0106` | `dbd12d347bbbb144d13061dc8d34953c8c7c0e1d89f9116dc52bff91b67e8b09` |
| Original 2.3d, Commit `d9a4b2dc` | `351686edbd22e9b4dea18dd69a40d50c620b7f8d489345223879ff39aca2f144` | `e318b6f5c40a12fa697133d009b60bc66cd6312562a710deb33bd73b6e6ea512` |

Die Hashes stimmten innerhalb jedes Builds zwischen `public` und `dist` überein. Für die Dateien aus dem 2.3d-Export stimmte auch der Git-Blob mit dem Elterncommit überein. Die frühere 2.3d-Messung mit `61cc6c09…` verwendete eine andere Binärdatei. Der finale Renderer-Bundle `engine-v2-BxUaYZFT.js` hatte SHA-256 `e26fecab8a0f56669343e72acb939b6a94f5b5e2e14764ca7122ef1343892895`; der Worker `simulation.worker-C8PjHWRZ.js` hatte `fcd357eae32ca4d55423bc4ab3079e909fd82a0b2bed35d3bd55b3de599eea26`.

- **Unbeschädigtes Haus.** Der korrigierte Integrationsbuild bestand mit `[0,0,0,0]`. Der 2.3d-Elternbuild verfehlte den gleichen Test mit `[0,0,2,0]`. In Frame 403 wechselten beide Pixel (914,549) und (915,549) von RGB (148,138,114) nach (116,145,167). Das Muster von zwei Pixeln ist am Elternstand reproduzierbar. Die Koordinaten des ursprünglichen Integrationsfehlers wurden damals nicht gespeichert. [Integration](final-haus-01/sprengplatz-Messfall-haus-unbeschaedigt/browser.json) · [2.3d-Elternstand](eltern-23d-haus-01/sprengplatz-Messfall-haus-unbeschaedigt/browser.json)
- **Lichtparität.** Beim Haufen mit 200 Körpern ergaben BVH und linearer Referenzscan null Fehlerpixel und 77.344 Körper-Schattenpixel. Die absichtlich ausgelassene Körperabfrage löste den erwarteten Fehler mit 79.332 Fehlerpixeln aus. Der Test erkannte die Fehlervariante. [Positivfall](final-paritaet-01/sprengplatz-Messfall-haufen-200/browser.json) · [Fehlervariante](final-paritaet-gegenprobe-01/sprengplatz-Messfall-haufen-200/browser.json)
- **Lichtruhe.** Haus, Sprengplatz und flacher Fernblick bestanden mit jeweils viermal null abweichenden Pixeln. Jeder Fall erfasste 120 GPU-Zeitstempel. [Haus](final-licht-produkt-01/light-stability-Lichtruhe-Haus/light-stability.json) · [Sprengplatz](final-licht-produkt-01/light-stability-Lichtruhe-Sprengplatz/light-stability.json) · [Fernblick](final-licht-produkt-01/light-stability-Lichtruhe-Sprengplatz-flacher-Fernblick/light-stability.json)
- **Lagune, regulärer Produkt-RAF.** In Qualitätsstufe 2 entfernte der echte Klick auf Kernzelle (95,38,335) insgesamt 4.935 Zellen aus acht Blöcken. Im Loch änderten sich 6.614 Pixel gegenüber dem intakten Zustand. Für den Temporalvergleich blieb die Wasserzeit bei 12 Sekunden, der Worker hielt Schritt 1 vor und Schritt 2 nach dem Eingriff. In den Serien 22–26, 32–36 und 39–43 blieb jeder der 2.073.600 Pixel innerhalb der Serie gleich, einschließlich aller sechs Ausschnitte der isolierten Gegenmessung. Das belegt stabile Canvaswerte bei diesen Posen und dieser Qualität. Bewegung in späteren Simulationsschritten und die tatsächliche Monitorausgabe liegen außerhalb dieser Messung. [Produkt-RAF und Bildausschnitte](final-licht-produkt-01/lagune-produkt-ruhe-Lagune-1e4b2--und-gehaltenem-Kernschritt/produkt-raf.json)

Die Nachprüfungen verwenden `HESTIA_V2_DARK_COVER=1` und `HESTIA_V2_GPU=rx`. Der Hausfall nutzt `--grep 'Messfall haus-unbeschaedigt$'`. Für den Elternvergleich zeigt `HESTIA_V2_PREVIEW_APP` auf dessen gebaute Browser-App. Der Haufenfall verwendet `--grep 'Messfall haufen 200$'` mit `HESTIA_V2_LIGHT_PARITY=1` und für die Gegenprobe zusätzlich `HESTIA_V2_PARITY_FAULT=1`. Die gemeinsame Schlussgruppe umfasst `lagune-produkt-ruhe.spec.ts` und `light-stability.spec.ts`.

## Ufer-Zwischenprobe mit ruhiger Anzeige

**PASS.** `node tests/engine-v2/shore-depth.mjs rx integration1-ufer-renderer-ebene --ruhebild` prüfte zwei Kameraposen bei 2560 × 1440 und fester Wasserzeit 12 s. Der WebGPU-Canvas blieb hinter einer deckenden CSS-Fläche. Der Test las das Canvas-Farbbild und die farbkodierte Sichtbarkeitsmaske unmittelbar nach dem Rendern aus.

An der Sandbank wechselten **0 von 22.299** gemeinsamen Sandpixeln die Wasser-/Sandentscheidung, beim nahen Ufer **0 von 7.506**. Beide Posen enthielten blaue Pixel für untergetauchte Flächen und gelbe Pixel für opake Flächen. Allein am nahen Ufer zählte der Test 48.443/47.801 blaue und 109.823/110.578 gelbe Pixel. Damit erfasste der Readback echte, regional verschiedene GPU-Ausgaben. Renderer, Hauptshader und Lagunenshader hatten vor und nach dem Durchlauf jeweils denselben Quellhash. Der Ufertest lädt diese Quellen per Vite. [Rohdaten](ufer-renderer-ebene/ufer.json) · [Sichtbarkeitsmaske](ufer-renderer-ebene/sichtbarkeit.png) · [Farbvergleich](ufer-renderer-ebene/farbbild.png)

## Renderer-Zwischenbuild mit Ebenenkorrektur

Der aus `index-C7ISAY0a.js` geladene Bundle `engine-v2-CDY6aKBU.js` hatte vor und nach der geschützten Browserreihe SHA-256 `e617ee5ff3083ed8534ec24f348583cfe4b1ad9b25e939480050d0c6e1b5e90e`. Das unbeschädigte Haus im langen Ruhefenster und die drei Lichtszenen bestanden zusammen in 41,7 Sekunden. Alle vier Fälle meldeten `[0,0,0,0]`. Der Shadervergleich lieferte null Abweichungen bei 77.408 Körper-Schattenpixeln. Die absichtlich fehlerhafte Variante wurde mit 77.344 Abweichungen erkannt. Die Tests liefen auf dem RX-Hardwareadapter mit statisch dunkler Abdeckung und echter Canvas-Auslesung. [Haus](ebene-licht-haus/sprengplatz-Messfall-haus-unbeschaedigt/browser.json) · [Lichtruhe](ebene-licht-haus/light-stability-Lichtruhe-Haus/light-stability.json) · [Parität](ebene-paritaet/sprengplatz-Messfall-haufen-200/browser.json) · [Fehlervariante](ebene-paritaet-gegenprobe/sprengplatz-Messfall-haufen-200/browser.json)

## Produkt-Endbuild mit R32-Flächenebene

Der finale Renderer-Bundle `engine-v2-CbBVmL_T.js` hat SHA-256 `3ded0aefbe92571fb52a80d61db27a548feffaf7d99ef5429fe6a71c255a6f00`. Im regulären Produkt-RAF blieben die Serien 23–27 vor dem Eingriff und 32–36 sowie 39–43 nach dem Eingriff innerhalb jeder Serie vollständig pixelgleich. Der reale Klick traf Zelle (95,38,335), entfernte 4.935 Zellen aus acht Blöcken und änderte im Loch 6.614 Pixel gegenüber dem intakten Zustand. Die Auslesung erfasste den Canvas unter ruhiger Abdeckung bei festem Wasser und gehaltenen Kernschritten 1 und 2. [Finaler Produkt-RAF](produkt-r32-final/produkt-raf.json)

Der gesonderte Ufertest auf der eingefrorenen Rendererquelle bestand mit **0 von 22.299** Wasser-/Sandwechseln gegenüber und **0 von 7.506** am nahen Ufer. Für untergetauchte und opake Flächen waren in beiden Posen farbig unterscheidbare Kontrollpixel vorhanden. Kein Pixel zeigte eine geänderte Sichtbarkeitsentscheidung abseits der Wasserhöhe. Die vor und nach dem Test geprüften SHA-256-Werte der Rendererquelle, des Hauptshaders und des Wassershaders stimmen jeweils überein. [Finaler Uferbericht](ufer-renderer-final/ufer.json) · [Maske](ufer-renderer-final/sichtbarkeit.png) · [Farbvergleich](ufer-renderer-final/farbbild.png)

**18/18 PASS in 4,6 Minuten.** Der reguläre Lagunenklick und alle 17 bestehenden Smokes liefen seriell im abgedeckten Chrome auf dem Endbuild. Die drei Lichtszenen und das unbeschädigte Haus im langen Ruhefenster ergaben jeweils `[0,0,0,0]`. In allen 13 wiederholten Szenen bestätigte der frische Worker den Endhash. Die PNGs stammen direkt aus den gerenderten Canvasframes. Auch bei den normalen Startpfaden erfasste der Test den eigentlichen Produktcanvas. Die 98 Archivmitglieder wurden einzeln per SHA-256 mit den Originaldateien verglichen. Enthalten sind 41 PNGs, die Fallprotokolle, Replaydaten und die Playwright-Abschlussmeldung. Archivgröße 29.419.850 Bytes, SHA-256 `d2ae0ed2c091a990aed118b6eaaf15ca8808d71320e395aea4af26cb529f7417`. [Fall- und Bildindex](produkt-r32-final/smokes-abschluss.json) · [Vollständiges Roharchiv](produkt-r32-final/smokes-abschluss.zip)

## Befehle der ersten integrierten Messreihe

Die Befehle laufen aus `apps/weltraum-browser` mit einem frischen Ausgabeverzeichnis pro Aufruf. Der originale 3.1-Vergleich verwendet den regulären Produktionsbuild des separaten Worktrees. Die Capture-Wiederholung filtert die 120-Schritte-Variante.

```powershell
node ./tests/engine-v2/run.mjs --suite=lagune --gpu=rx --repeats=1 --tag=integration-1-rx-01
node ./tests/engine-v2/run.mjs --suite=lagune --gpu=rx --case=rx-lagune-sichtbar --repeats=1 --tag=integration-1-rx-capture-02
node ./tests/engine-v2/run.mjs --suite=lagune --gpu=rx --case=rx-lagune-sichtbar --repeats=1 --tag=integration-1-31-capture-01 --preview-app=E:/DEV/Weltraum-Spiel/Halt3-Wasser/apps/weltraum-browser
$env:HESTIA_V2_GPU = 'rx'
$env:HESTIA_V2_CASE_DIR = Join-Path $PWD 'evidence/integration-1/referenz-rx-01'
node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts tests/engine-v2/reference-scenes.spec.ts
$env:HESTIA_V2_CASE_DIR = Join-Path $PWD 'evidence/integration-1/smokes-rx-01'
node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts tests/engine-v2/light-stability.spec.ts tests/engine-v2/sprengplatz.spec.ts
```
