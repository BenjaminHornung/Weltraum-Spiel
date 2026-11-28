# Sprengplatz im Browser

Der Worker lädt die gewählte WASM-Bauart und führt Schritte mit festem `dt = 1/60 s` aus. Er veröffentlicht nach jedem Schritt den Kernbericht, die Körperlagen und alle Änderungen. Der Hauptthread übernimmt die jüngste Pose und verarbeitet die gesammelten Block- und Körperänderungen vor dem nächsten eingereichten Bild.

Der Renderer baut Meshes für geänderte 16³-Blöcke und ihre Nachbarn an gemeinsamen Kanten. Er behält die Körper-Meshes und übernimmt ihre Posen aus dem Kern.

V3b 2b berechnet das Licht in halber Auflösung. Pro Probe laufen ein Sonnenstrahl bis 64 m und vier AO-Strahlen bis 1,5 m. Der Strahl überspringt leere Geländebereiche in 8-m- und 2-m-Blöcken. In belegten Blöcken prüft er das 0,125-m-Raster. Für Körper prüft der Strahl zuerst die Welt-AABB. Bei einem Treffer transformiert der Shader den Strahl invers in das lokale Körperraster und liest dessen Bitfeld. Vier Subpixelphasen und die kantenbewusste Hochskalierung folgen dem Spike.

Ein geänderter Geländeblock liefert seine AABB. Jede geänderte Körperpose liefert die alte und die neue AABB. Neue oder entfernte Körper liefern die jeweils vorhandene AABB. Die Prüfung überspringt Proben außerhalb der gemeinsamen AABB, dann prüft sie die einzelnen Boxen. Die Historie verfällt, wenn der Sonnenstrahl aus einer der vier Proben eine Box treffen kann oder ihr Abstand zur Box im AO-Radius liegt. Der Shader prüft die alten und die aktuellen Oberflächenproben. Wenn sich die Kamera bewegt oder die Auflösung ändert, beginnt die Historie für die neue Projektion neu.

## Start

PowerShell aus `apps/weltraum-browser`. Die WASM-Dateien beider Bauarten müssen vor dem Build vorliegen.

```powershell
$toolchain = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $toolchain 'node.exe'
$env:Path = "$toolchain;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
$env:WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
```

Öffne [Sprengplatz](http://127.0.0.1:5188/?engineV2=sprengplatz). Standard sind `simd=1`, `shape=compound` und Darstellung ohne FPS-Limit. Rechts ziehen dreht die Kamera. WASD bewegt sie, Leertaste und Umschalt ändern die Höhe. Mit X oder dem Schalter zwischen M und S wechseln. Linksklick bearbeitet die getroffene Geländevoxel-Zelle. `measure=1` macht die Rohdaten auf `window.__engineV2` verfügbar.

## Kurzer Funktions-Smoke

Beende einen manuell gestarteten Preview-Server vor dem Playwright-Lauf. Playwright verwaltet seinen eigenen Preview-Prozess.

```powershell
& $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
```

Der Test verwendet die Referenzen aus [Kern-STATUS.md](../kern/STATUS.md). S trifft den kleinen Überhang bei `[34,12,34]`. M trifft den großen Überhang bei `[112,31,80]`. Der Test projiziert die Mitte der freien Zellseite aus der Startkamera auf den Canvas. Bei einem neuen Referenztreffer wird der Eintrag `scenarios` in `sprengplatz.spec.ts` angepasst. Der Test prüft die getroffene Zelle, bewegte Körper, GPU-Zeitstempel und den veränderten Bildausschnitt.

## Messreihe nach Freigabe

Aus demselben Verzeichnis nach dem Build und bei Netzbetrieb:

```powershell
& $node ./tests/engine-v2/run.mjs --tag=sprengplatz-rtx-01 --repeats=3
```

Der Läufer kombiniert beide WASM-Bauarten, beide Körperformen und beide FPS-Einstellungen. Standard sind drei Runden mit je acht Fällen. Jede Runde beginnt bei einem anderen Fall und jeder Fall startet einen frischen sichtbaren Chrome. Vor dem ersten Klick prüft Playwright die RTX PRO 500 (`0x2db9`) und GPU-Zeitstempel. Bei falschem Adapter scheitert der Fall. Die beobachtete Adapterinfo bleibt im Rohdatensatz. Das Ergebnis liegt im Geschwisterordner `../<lauf-tag>/`. Jeder Tag muss frei sein. Die Sperrdatei `.hestia-engine-v2-2.1-measure.lock` liegt neben dem gemeinsamen Git-Verzeichnis aller Worktrees. Der Läufer hält sie exklusiv geöffnet. Windows gibt die Sperre beim Prozessende frei.

`raw.json` enthält Build- und WASM-Hashes, Commit und Arbeitsbaumstatus. Host-Stichproben vor, während und nach den Fällen erfassen Netzbetrieb, Hintergrundlast, Prozesse und Windows-Anzeigemodi. Ein separater Wächter fragt alle 500 ms den Netzstatus ab. Der Läufer bricht bei Akkubetrieb, unbekanntem Netzstatus oder erkannten fremden Chrome-, Playwright- und Benchmark-Prozessen ab. Der Browser protokolliert zusätzlich seine Version, Leerlaufkadenz und den verwendeten Adapter.

Pro Änderung wertet der Läufer 180 Schritte ab dem Änderungsschritt aus. Er ermittelt das 60-Schritt-Fenster mit dem höchsten Mittel, die Schrittzahl über 16,7 ms und den längsten Schritt. Pro Fall und Lastklasse enthält `summaries` den Median mit Minimum und Maximum. `differences` vergleicht die Mediane für Scalar gegen SIMD und für die Darstellung mit und ohne FPS-Limit. `throttlePairs` enthält den Drosselvergleich innerhalb jeder einzelnen Runde. Die Bilddaten enthalten CPU-Abstände, getrennte GPU-Zeitstempel für Raster, Licht und Compose sowie den ersten Submit mit der Änderung und den Abschluss seiner GPU-Arbeit. Bei zusammengefassten Veröffentlichungen unterscheidet das Bild die jüngste Körperpose von übernommenen Edit-Schritten. Der GPU-Abschluss bezeichnet die WebGPU-Warteschlange. Der Monitor-Scanout bleibt ungemessen.

## Funktions-Smokes mit V3b 2b und dem neuen M-Treffer

`npm run build` bestand mit R05-Vorbereitung und R05-Prüfung. Die SHA-256-Werte beider WASM-Dateien stimmten in `public/`, `dist/` und im Kernbericht überein. Playwright bestand mit zwei Tests für SIMD/Compound und einem Test für Scalar/Voxels bei 20 FPS.

S entfernte 64 Zellen und erzeugte einen bewegten Körper. M traf bei `[112,31,80]`, entfernte 5.000 Zellen und erzeugte 80 bewegte Körper. Der Bildvergleich zeigt, wie sich der zusammenhängende Schatten des Überhangs nach der Granate ändert und die Bruchstücke eigene Schatten auf die Aufschlagfläche und in die Öffnung werfen.

Chrome `158.0.8127.89` zeichnete bei 1920 × 1080 auf der RTX PRO 500 (`0x2db9`). Die Tabelle zeigt je Variante das Smoke-Bild mit dem langsamsten Lichtpass bei M und 80 bewegten Körpern. Das 4-ms-Ziel wurde in diesen Bildern überschritten. Die Messreihe steht aus.

| Variante | Bilder mit GPU-Zeit und 80 bewegten Körpern | Raster | Licht | Compose | Gesamtbild |
|---|---:|---:|---:|---:|---:|
| SIMD, Compound | 11 | 2,83 ms | 5,20 ms | 2,52 ms | 10,70 ms |
| Scalar, Voxels, 20 FPS | 4 | 2,94 ms | 5,25 ms | 2,52 ms | 10,89 ms |

- SIMD/Compound [vor M](smoke-2b-simd-compound/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/grenade-before.png), [nach M](smoke-2b-simd-compound/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/grenade-after.png), [Rohdaten](smoke-2b-simd-compound/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/browser.json).
- Scalar/Voxels/20 FPS [vor M](smoke-2b-scalar-voxels-fps20/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/grenade-before.png), [nach M](smoke-2b-scalar-voxels-fps20/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/grenade-after.png), [Rohdaten](smoke-2b-scalar-voxels-fps20/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/browser.json).

## Frühere Funktions-Smokes mit Bodenreferenz

Diese Belege stammen aus dem früheren Renderer mit Schattenkarte und dem M-Treffer bei `[256,11,256]`.

Chrome `158.0.8127.89` nutzte die RTX PRO 500 (`0x2db9`) bei 1920 × 1080 mit GPU-Zeitstempeln. Pro Aktion hat der Smoke den Änderungsschritt und mindestens zwölf Folgeschritte erfasst.

| Variante | Last | Entfernte Zellen | Neue / max. bewegte Körper | Änderungsschritt | Schrittende bis Submit / GPU-Abschluss |
|---|---|---:|---:|---:|---:|
| SIMD, Compound | S | 64 | 1 / 1 | 6,7 ms | 19,5 / 25,4 ms |
| SIMD, Compound | M | 5.000 | 76 / 76 | 39,4 ms | 17,0 / 23,9 ms |
| Scalar, Voxels, 20 FPS | S | 64 | 1 / 1 | 5,7 ms | 49,5 / 53,7 ms |
| Scalar, Voxels, 20 FPS | M | 5.000 | 76 / 0 | 54,0 ms | 16,7 / 37,3 ms |

- `npm run build` mit R05-Vorbereitung, TypeScript, Vite und R05-Prüfung bestand. Vite meldete die Größenwarnung für Chunks über 500 kB.
- Playwright bestand mit 2 Tests für Standardform, Startpfade und Messschalter sowie 1 Test für Scalar/Voxels bei 20 FPS. Ein früherer Smoke schlug beim falschen M-Treffer `[257,11,256]` fehl. Die Kameraposition für den Referenzstrahl trifft im finalen Lauf `[256,11,256]`.
- Vitest bestand mit 7 Tests in `hvp-route-bundle.test.ts` und `surfaceLabBootstrap.test.ts`. Node-Syntaxprüfung und eine einzelne Windows-Host-Stichprobe bestanden.
- Bilder der Standardform [vor M](smoke/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/grenade-before.png), [nach M](smoke/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/grenade-after.png), [normale Route](smoke/sprengplatz-Bisherige-Startpfade-und-Messschalter/normal.png), [Hestia-Prototyp](smoke/sprengplatz-Bisherige-Startpfade-und-Messschalter/hestia-prototype.png) und [Surface Lab](smoke/sprengplatz-Bisherige-Startpfade-und-Messschalter/surface-lab.png).
- Rohdaten [SIMD/Compound](smoke/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/browser.json) und [Scalar/Voxels/20 FPS](smoke-scalar-voxels-fps20/sprengplatz-Sprengplatz-·-Terrain-und-fallende-Körper/browser.json).

