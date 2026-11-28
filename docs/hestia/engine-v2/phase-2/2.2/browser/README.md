# Paket 2.2 im Browser

## Verhalten

`/?engineV2=sprengplatz` und `/?engineV2=haufen` verwenden denselben Worker und denselben WebGPU-Renderer mit Licht 2b. Die Voxel-Form ist die Vorgabe. `shape=compound` wählt den Quaderverbund. Im Sprengplatz wechselt X von M über S zur Kugelexplosion. Der Test klickt die obere Fläche bei `[112,31,80]`. Das Kugelzentrum liegt in der getroffenen Zelle. Radius 14 Zellen, maximaler Geschwindigkeitszuwachs 2 m/s.

Partikel aus dem Kern erscheinen für 36 Simulationsschritte als kleine Quadrate. Bewegung und Ausblenden sind Darstellungsdaten. Bei Rückführungen übernimmt der Browser Gelände-Bitfelder und entfernte Körper vor demselben GPU-Submit. So wird ein zurückgeführter Körper wieder als Gelände gezeichnet.

## Worker-Takt

Ein Schritt hat immer `dt = 1/60 s`. Der Worker behält den Zeittakt bei gewöhnlichem Timer-Jitter bei. Nach Überlast verwirft er verstrichene Termine. Vor dem nächsten Schritt lässt er so viel Zeit frei, wie der letzte Schritt inklusive Veröffentlichung überzogen hat, mindestens 1 ms. Er kürzt diese Pause bei einem geplanten Abstand von 33,3 ms, entsprechend Faktor 0,5. Ein einzelner Schritt über 32,3 ms inklusive Veröffentlichung oder ein verspäteter Browser-Timer kann die tatsächlich erreichte Rate darunter drücken. Die Rohdaten weisen jede solche Sekunde aus.

Der Browser misst den Faktor im Worker getrennt von der Bildrate. Jedes volle Echtzeitfenster erfasst die beendeten Schritte. Faktor 0,5 entspricht 30 fertiggestellten Schritten. Die 2.1-Granate verlor bei 39–55 ms für den Änderungsschritt nur 0,4–0,8 Schritte pro Sekunde über den Messlauf. Der V2-Haufen hatte dagegen Browser-Spitzen von 24–32 ms und in der schlechtesten Sekunde Mittelwerte von 17–22 ms. Ein Nachholstoß würde dort zusätzliche Arbeit in ein bereits volles Zeitfenster legen. [2.1-Bericht](../../2.1/BERICHT.md), [V2-Spike](../../../../../../spikes/engine-v2-v2-kern/BERICHT.md)

## Vier Ausreißer aus 2.1

Zeiten relativ zum Ende des Änderungsschritts. Die GPU-Spalte misst die Pässe des Änderungsbildes, einschließlich der Zwischenräume zwischen diesen Pässen.

| Runde und Fall | Submit | Queue-Abschluss | CPU-Arbeit | GPU-Bild | Belegt |
|---|---:|---:|---:|---:|---|
| 1, Scalar/Voxels, M | 473 ms | 496 ms | 12,5 ms | 10,5 ms | 457,8 ms zwischen den RAF-Zeitmarken zweier eingereichter Bilder |
| 3, Scalar/Voxels, M | 376 ms | 398 ms | 12,7 ms | 12,0 ms | 401,5 ms zwischen den RAF-Zeitmarken zweier eingereichter Bilder |
| 1, SIMD/Voxels, S | 51 ms | 501 ms | 7,1 ms | 1,2 ms | 450 ms vom Submit bis zum Abschluss |
| 2, SIMD/Compound, S | 33 ms | 504 ms | 6,3 ms | 10,4 ms | 471 ms vom Submit bis zum Abschluss |

Bei M lief der Worker weiter. Sein nächster Schritt endete nach 6,7 bzw. 7,0 ms. In der Submit-Lücke lag jeweils nur ein vorheriges Bild ohne Abschluss vor, während die Backpressure erst bei zwei Bildern greift. Die 50-ms-Drossel und der Mesh-Neubau erklären die Lücke nicht. Bei S war der Submit rechtzeitig. Die eigentliche GPU-Arbeit dauerte 1,2 bzw. 10,4 ms. Die übrige Zeit liegt außerhalb der gemessenen GPU-Pässe. Aus 2.1 lässt sich der Anteil der Browser-Ausführung oder GPU-Wartezeit vor den Pässen nicht trennen. Die Rohdaten enthalten weder Zeitpunkte übersprungener RAF-Callbacks noch Zeitpunkt des Timestamp-Readbacks oder GPU-Takte. [Rohdaten 2.1](../../2.1/sprengplatz-rtx-02/raw.json)

2.2 erfasst den Empfang der Worker-Veröffentlichung, den Start der Renderarbeit, übersprungene RAF-Callbacks nach Ursache, den längsten RAF-Abstand, den Submit, den GPU-Abschluss und die Ankunft des Timestamp-Readbacks getrennt. Die Sichtbarkeit zählt ab der ersten tatsächlichen Geometrieänderung. `framesToSubmit` zählt eingereichte Bilder bis einschließlich des ersten Änderungsbildes. `targetSlotsToSubmit` zeigt bei Drosselung zusätzlich die benötigten 50-ms-Sollintervalle, damit eine Pause auch dann auffällt, wenn der Browser in dieser Zeit kein Bild einreicht. Ein Submit oder Queue-Abschluss ist kein Nachweis des Monitor-Scanouts.

Im 2.2-Funktions-Smoke mit SIMD-WASM `76821dc1…` traten die Pausen auch außerhalb des Änderungsschritts auf. Bei Kugelexplosion und M lagen 428 bzw. 425 ms zwischen zwei RAF-Callbacks. Während dieser Lücken empfing der Hauptthread je 27 Worker-Veröffentlichungen mit höchstens 0,6 bzw. 0,4 ms Abstand zum Schrittende. In beiden Fällen wurde ein Callback durch das FPS-Limit und keiner durch die GPU-Backpressure übersprungen. Queue-Abschluss und Timestamp-Readback kamen fast gleichzeitig nach 463 bzw. 457 ms. Die GPU-Pässe derselben Bilder benötigten 1,8 bzw. 2,9 ms. Ein weiterer M-Abschnitt hatte einen durch echte Backpressure übersprungenen Callback, aber weiterhin eine 282-ms-RAF-Lücke. Die Ursache der langen Lücken liegt damit außerhalb der eigenen Callback-Drossel und des Mesh-Aufbaus. Ob die GPU auf den Browser oder der Browser auf GPU beziehungsweise Compositor wartete, bleibt offen.

Die [gezielten Vergleichs-Smokes](BILDPAUSEN.md) reproduzieren die langen Pausen auch auf der Arc, auf der RTX bei über 2.200 MHz und mit abgeschalteten Timestamp-Queries.

## Start und Messreihe

PowerShell aus `apps/weltraum-browser`:

```powershell
$toolchain = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $toolchain 'node.exe'
$env:Path = "$toolchain;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
```

[Sprengplatz](http://127.0.0.1:5188/?engineV2=sprengplatz) · [Haufen](http://127.0.0.1:5188/?engineV2=haufen)

Preview beenden und den Funktions-Smoke mit `& $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts` ausführen. Die Messreihe startet der Controller bei Netzbetrieb:

```powershell
& $node ./tests/engine-v2/run.mjs --tag=phase-22-01 --repeats=3
```

30 Fälle pro Runde, standardmäßig drei Runden. Je Kugelexplosion, M und Haufen laufen SIMD-Compound und SIMD-Voxels auf RTX und Arc mit und ohne FPS-Limit. Pro Szene und GPU kommt ein Fall mit SIMD-Voxels, 20 FPS und `present=every-vsync` hinzu. Der Drosselvergleich verwendet weiter den Standardpfad. Die Reihenfolge ist pro Runde versetzt. RTX verwendet die Chrome-Präferenz für hohe Leistung, Arc die automatische Wahl wie im V3b-Spike. Der Läufer prüft WebGPU-Adapter und PCI-ID gegen die passende DXGI-ID, protokolliert deren LUID sowie die in WDDM beobachteten LUIDs. Ein anderer WebGPU-Adapter macht den Fall ungültig. Netz-/Last-/Prozessprüfung und Sperrdatei gelten gemeinsam mit Paket 2.1.

`cpuFrameIntervalMaxMs` misst die längste Lücke zwischen eingereichten Szenenbildern im jeweiligen Schrittfenster. `sceneGapsOverTwoIntervals` zählt Lücken über zwei Sollintervalle. Bei 20 FPS sind das 100 ms. Ungedrosselt gilt der im Leerlauf gemessene RAF-Median als Sollintervall. Kopien durch `every-vsync` zählen bei beiden Auswertungen nicht als neue Szene.

## Gemessen im Funktions-Smoke

`npm run build` einschließlich R05-Prüfung und vier Playwright-Tests bestanden. Die Smokes nutzten das SIMD-WASM `1d26bcb10cabcc15b37509be1ec61ef2d81dc80d29a95b55f52ab17c68bc53db` und die RTX PRO 500 mit 20 FPS Sollrate. Die normale Route, Hestia-Prototyp und Surface Lab starteten. Ein kurzer Arc-Vorab-Smoke meldete `Intel(R) Arc(TM) Pro 140T GPU (16GB)`, Device `0x7d51` und GPU-Zeitstempel.

| Fall | Simulationsschritte | Längster Schritt | Änderung bis Submit | Darstellungsbilder / 50-ms-Sollintervalle |
|---|---:|---:|---:|---:|
| Kugelexplosion, 4.992 Zellen | 90 | 10,8 ms | 45,1 ms | 2 / 1 |
| M, 5.000 Zellen | 240 | 9,7 ms | 62,9 ms | 2 / 2 |
| Haufen, 46 gespawnte Körper | 90 | 5,8 ms | 41,1 ms | 2 / 1 |

Kein Schritt in diesen kurzen Fenstern lag über 16,7 ms. Der Worker erreichte Faktor 0,983 bis 1,000. Der Haufen meldete in den 90 Schritten keinen Austritt. Ein früherer Funktions-Smoke belegte für M einen Schritt mit einer Rückführung, einer entfernten Körper-ID und geänderten Geländeblöcken. Im aktuellen Smoke kam der Übergang innerhalb des Fensters nicht vor. Im aktuellen M-Lauf gab es weiter eine lange Bildpause von 483,9 ms außerhalb des ersten Änderungsbildes.

- [Kugelexplosion vorher](smoke-rtx-aktuell/sprengplatz-Messfall-sphere/sphere-before.png), [nachher](smoke-rtx-aktuell/sprengplatz-Messfall-sphere/sphere-after.png), [Rohdaten](smoke-rtx-aktuell/sprengplatz-Messfall-sphere/browser.json).
- [M-Rohdaten](smoke-rtx-aktuell/sprengplatz-Messfall-grenade/browser.json), [früherer M-Smoke mit Rückführung](smoke-rtx/sprengplatz-Messfall-grenade/browser.json).
- [Haufen-Bild](smoke-rtx-aktuell/sprengplatz-Messfall-haufen/haufen.png), [Rohdaten](smoke-rtx-aktuell/sprengplatz-Messfall-haufen/browser.json).
- [Normale Route](smoke-rtx-aktuell/sprengplatz-Bisherige-Startpfade-und-Messschalter/normal.png), [Hestia-Prototyp](smoke-rtx-aktuell/sprengplatz-Bisherige-Startpfade-und-Messschalter/hestia-prototype.png), [Surface Lab](smoke-rtx-aktuell/sprengplatz-Bisherige-Startpfade-und-Messschalter/surface-lab.png).

Die Endmessung über den vollständigen Haufen, die Stabilität der Bildrate und die Budgets über alle Varianten stehen aus.
