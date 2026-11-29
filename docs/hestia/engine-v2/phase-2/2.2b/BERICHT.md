# Paket 2.2b · Licht und Bildausgabe

Basis ist Paket 2.2 auf `86cc26b8`. Der Worktree verwendet den Branch `feature/hestia-engine-v2-phase-2-2b`.

![Haufen mit Sonnenschatten und Umgebungsverdeckung](haufen.png)

Bildschirmfoto aus dem ungedrosselten RTX-Lauf mit 200 Körpern, Voxel-Form und SIMD bei 1920 × 1080. [Messdaten zum Bildschirmfoto](licht-nachher/raw.json)

## Ablauf

1. Bei 1920 × 1080 auf RTX PRO 500 und Arc Pro 140T den Haufen mit 200 Körpern messen. GPU-Zeitstempel trennen Geometrie, Lichtpass und Komposition. Vergleichsläufe überspringen jeweils Körperstrahlen, Geländestrahlen oder räumliche Verlaufsprüfung.
2. Die Boxen der Körper räumlich ordnen. Die exakten Strahlen durch die Voxel und die Rücksetzung der Lichthistorie bei Änderungen erhalten.
3. Bei vorgegebener niedriger Bildrate zwischen Szenenbildern das letzte Bild erneut ausgeben. Bei GPU-Last ohne FPS-Limit die Bildabstände und die Ausgabe der Änderungen prüfen.
4. Chrome-Traces vor dem Start der Haufen-Route beginnen. Lange Startlücken in Renderer, GPU und Ausgabe zeitlich zuordnen.
5. Dieselbe Lichtmessung wiederholen und Bild, Daten und Grenzen dokumentieren. Die Messreihen teilen die Sperre aus Paket 2.2 und prüfen Netzbetrieb sowie Hintergrundlast.

## Renderer

Die Weltboxen der Körper bilden einen hierarchischen Baum. Der Shader überspringt ganze Teilbäume, deren Box der Strahl verfehlt. Nur an passenden Blättern prüft er die Voxel im gedrehten lokalen Raster des Körpers. Der Renderer aktualisiert den Baum bei geänderten Posen oder Körpern. Ruhende Körper behalten ihren Eintrag.

Die Boxen für die Lichthistorie nutzen dieselbe Struktur. Enthalten sind die alten und neuen Boxen der bewegten Körper und die Boxen der geänderten Geländeblöcke. Der Shader prüft weiter alle vier Subpixelpositionen. Gleiche Positionen im alten und neuen Bild brauchen nur eine Prüfung. Alle Änderungen bleiben auf der Darstellungsseite.

Bei gesetztem FPS-Limit speichert der Renderer das fertig zusammengesetzte Bild. Auf RAFs, in denen das Limit ein neues Szenenbild verhindert, kopiert er das gespeicherte Bild auf den Canvas. Ohne Limit geht die Komposition direkt auf den Canvas. `present=standard` steht mit `measure=1` für Vergleichsmessungen zur Verfügung.

## GPU-Zeit bei 200 Körpern

Jeder Profilfall lief 30 Sekunden in einem sichtbaren Chrome bei 1920 × 1080, ungedrosselt, mit Voxel-Form und SIMD. Jeder vollständige Lauf erzeugte 200 Körper, davon waren bis zu 163 gleichzeitig in Bewegung. GPU-Zeitstempel messen Geometrie, Licht in halber Auflösung und Komposition separat. Die Tabelle zeigt p95 in Millisekunden. Die Maxima stehen in eigenen Zeilen. [Vorher](licht-vorher-fokus/raw.json) · [Nachher](licht-nachher/raw.json) · [Wiederholter letzter Arc-Fall](licht-nachher-arc-rest/raw.json)

| GPU-Pass oder Vergleich | RTX vorher | RTX nachher | Arc vorher | Arc nachher |
|---|---:|---:|---:|---:|
| Geometrie | 0,11 | 0,11 | 0,33 | 0,33 |
| **Lichtpass vollständig** | **10,78** | **1,29** | **12,98** | **2,57** |
| Lichtpass ab Schritt 520, nach dem Einwurf | 7,45 | 1,17 | 11,75 | 2,40 |
| Höchste Zeit im Lichtpass | 14,28 | **1,84** | 15,95 | **2,79** |
| Lichtpass ohne Körperstrahlen | 6,26 | 0,43 | 12,23 | 1,72 |
| Lichtpass ohne Geländestrahlen | 6,86 | 0,55 | 12,36 | 1,28 |
| Lichtpass ohne räumliche Verlaufsprüfung | 6,20 | 1,16 | 3,62 | 2,17 |
| Lichtpass ohne Strahlen und räumliche Verlaufsprüfung | 0,08 | 0,08 | 0,37 | 0,36 |
| Komposition mit Hochskalierung des Lichts | 0,16 | 0,15 | 0,61 | 0,58 |
| GPU-Zeit von Geometrie bis Komposition | 11,04 | 1,56 | 14,23 | 4,23 |

**Gemessen.** Das Lichtbudget von 4 ms auf der RTX und 8 ms auf der Arc ist im vollständigen Profil für jedes gemessene Bild eingehalten. Die GPU-Zeit des Lichtpasses sank im p95 um 88 % beziehungsweise 80 %. Auf der Arc hatte vorher die Verlaufsprüfung den größten Einfluss. Auf der RTX kosteten Körperstrahlen, Geländestrahlen und Verlaufsprüfung jeweils mehrere Millisekunden im Einzelvergleich. Das Abschalten macht Abkürzungen in anderen Shaderpfaden möglich und ändert die Verteilung der Arbeit. Die Differenzen lassen sich daher nicht addieren.

Ein erster Basissatz enthielt Fälle mit periodischen RAF-Abständen von rund einer Sekunde. Für den Vergleich oben wurde die vollständige Baseline mit aktivem Fenster wiederholt. Alle zehn Baseline-Fälle lagen danach bei 59,8–60,0 Bildern/s. Beim Nachher-Profil löste ein fremder Testprozess im letzten Fall die Messsicherung aus. Dieser Fall wurde verworfen und mit identischem Browser-Bundle allein wiederholt.

**Bildprüfung.** Im GPU-Test vergleicht derselbe Halbauflösungspixel Körperstrahlen und Verlaufsprüfung mit einer linearen Suche. Die aufgenommenen Bilder hatten null Abweichungspixel und jeweils über 77.000 Pixel mit Körperabschattung. Die RTX-Fehlerprobe, welche die Körperstrahlen im Baum auslässt, fiel mit 77.200 Abweichungspixeln durch. Die CPU-Fehlerprobe mit verschobenem Blattindex lieferte `[1, 3]` und fiel gegen die erwarteten Körper `[0, 2]` durch. [GPU-Vergleich](licht-paritaet/raw.json) · [Fehlerprobe](licht-paritaet-fehlerprobe/raw.json)

## Bildausgabe bei absichtlichem Limit

Die acht Läufe verwendeten `fps=20` ohne `present`-Schalter. Je Adapter gab es zwei Haufen- und zwei M-Läufe. Der Haufen reichte pro Lauf rund 1.200 Bildkopien ein. Bei M waren es 267–269. In keinem Lauf entstand ein Submit-Abstand über 100 ms. Auf beiden Karten lag das erste Änderungsbild spätestens beim zweiten Abschluss eines Szenenbilds. [Rohdaten](ausgabe-20/raw.json)

| Messgröße | RTX | Arc |
|---|---:|---:|
| Neue Szenenbilder/s | 20,02–20,04 | 20,00–20,03 |
| Größter Abstand zwischen Szenen-Submits | 55,0 ms | 57,2 ms |
| Größter Abstand zwischen Canvas-Submits einschließlich Bildkopien | 50,3 ms | 87,8 ms |
| Erster Änderungsabschluss | 49,8–60,1 ms | 66,8–75,5 ms |
| Licht im Haufen bei 20 FPS, p95 | 2,00–2,23 ms | 2,57–2,58 ms |

## Echte GPU-Last bei rund 20 Bildern/s

Ein zusätzlicher Compute-Pass schrieb pro Szenenbild Ergebnisse einer abhängigen Rechenschleife in den GPU-Speicher. Der Renderer hatte kein FPS-Limit. Alle acht Läufe protokollierten null wegen eines FPS-Limits ausgelassene RAFs und null Bildkopien. Der Compute-Pass lag im Median bei 45–51 ms je Bild. Die Werte unten stammen aus zwei Läufen je Szene und Adapter. Die Zählung beginnt mit dem Ende des Änderungsschritts und schließt bereits eingereihte Szenenbilder ein. [Rohdaten](gpu-last-01/raw.json)

| Adapter und Szene | Fertige Szenenbilder/s | Längste Lücke der GPU-Abschlüsse | Änderungen mit mehr als zwei fertigen Szenenbildern bis zur Ausgabe |
|---|---:|---:|---:|
| RTX, Granate M | 19,91–19,93 | 64,4 ms | 98 von 108, maximal 3 Bilder |
| RTX, Haufen | 18,82–18,83 | 63,9 ms | 333 von 400, maximal 3 Bilder |
| Arc, Granate M | 18,71–19,54 | 65,8 ms | 88 von 108, maximal 4 Bilder |
| Arc, Haufen | 19,67–20,00 | 63,9 ms | 326 von 400, maximal 3 Bilder |

**Gemessen.** Die GPU-Abschlüsse blieben in allen acht Läufen unter 100 ms Abstand. In den beiden Arc-Haufenläufen gab es je eine Submit-Lücke mit 115 beziehungsweise 133 ms. In beiden Fällen lieferte die GPU weiter bereits eingereihte Bilder. Die erste Granatenänderung war jeweils im dritten GPU-Abschluss nach dem Schritt fertig. Das dauerte 132–149 ms auf der RTX und 139–147 ms auf der Arc. Die erste Änderung am Haufen lag in beiden Adaptern im zweiten Abschluss, bei 136–154 ms auf der RTX und 185 ms auf der Arc.

Der Queue-Abschluss datiert das fertig berechnete Szenenbild. Er liefert keinen Zeitpunkt für die physische Bildschirmausgabe. Die eingereihten älteren Bilder sind im Renderer auf zwei begrenzt. Kürzere Wartezeiten bei GPU-Überlast würden eine eigene Änderung der Einreichungsregel erfordern.

**Chrome-Bildaufnahme.** Zwei zusätzliche M-Läufe prüften den sichtbaren Ausschnitt an der Einschlagstelle. Auf RTX und Arc erschien die Änderung im zweiten *erfassten* Compositorbild. Die Zeitstempel der Bilder lagen 46 und 64 ms nach dem Schritt. Die Bilddaten kamen nach 124 und 166 ms im Test an. Die längsten Abstände zwischen ankommenden Bildern im 2,2-s-Fenster rund um den Schritt waren 54 und 86 ms. Die Telemetrie derselben Änderungen meldete jeweils den dritten GPU-Abschluss, bei 122 und 148 ms. Chrome kann im Aufnahmestrom Bilder auslassen. Die Aufnahmen belegen die sichtbare Änderung und ihre Reihenfolge in der Aufzeichnung. [Rohdaten der Bildaufnahme](gpu-compositor-zeit/raw.json)

## Die einzelne Startlücke aus Paket 2.2

**Gemessen.** In den drei historischen Läufen begann die Lücke 2–26 ms nach dem ersten Submit. Zwei Läufe verwendeten die Arc, einer die RTX. Der nächste Submit zeigte Simulationsschritt 27. Während der Lücke kamen 24–26 Worker-Nachrichten an. Die längste Zustellung dauerte 0,6 ms. Kein Simulationsschritt in diesem Fenster dauerte länger als 2,9 ms. Die letzten protokollierten GPU-Pässe vor der Lücke belegen 0,62–4,01 ms Rechenzeit. Die zugehörigen Queue-Abschlüsse kamen erst nach 398–428 ms. Zusätzlich fehlten RAF-Aufrufe für 388–407 ms. [Rohdaten aus 2.2](../2.2/phase-22-01/raw.json)

In 24 neuen Starts mit Chrome-Trace ab Navigation gab es keine Submit-Lücke über 100 ms. Je Adapter waren es acht Starts mit der Baseline und vier mit dem neuen Renderer. Die Reihen deckten Voxel-Form und Quaderverbund ab. [Erste Baseline](start-vorher/raw.json) · [Zweite Baseline](start-vorher-fokus/raw.json) · [Neuer Renderer](start-nachher/raw.json)

| Startmessung | RTX vorher | RTX nachher | Arc vorher | Arc nachher |
|---|---:|---:|---:|---:|
| Größter Abstand zwischen Szenen-Submits | 36,0 ms | 32,9 ms | 50,3 ms | 56,0 ms |
| Längster DXGI-`Present`-Aufruf in der ersten Sekunde | 1,00 ms | 0,53 ms | 0,38 ms | 0,43 ms |

**Offen.** Die alten Zeitstempel grenzen das Problem auf die Zeit zwischen Submit, GPU-Ausführung und Browser-Ausgabe ein. Der genaue blockierende Aufruf in diesen drei Läufen ist unbekannt. Die `Present`-Blockade aus dem gedrosselten Vergleich in 2.2 bleibt eine Hypothese für den ungedrosselten Startfall.

## Verifikation

- Die für den Bericht verwendeten 64 Browserläufe nutzten Chrome 158.0.8127.89. WebGPU-Adapter-ID und DXGI-ID stimmten je Fall überein. Die Läufe nutzten dieselbe Messsperre wie 2.2 und liefen nacheinander. Alle 590 Hoststichproben meldeten Netzbetrieb. Die Gesamt-CPU-Last lag bei 0–78 %. Die aus Prozessen summierte Hintergrundlast lag bei 1,1–78,3 %. Prozesslisten, Adapterdaten und Einzelwerte stehen in den Rohdaten.
- Der Browser-Build und die R05-Prüfung bestanden. Der Vitest-Test für die Körperindizes bestand nach Entfernen des eingebrachten Fehlers. Alle vier Playwright-Smokes bestanden, einschließlich der bisherigen Startpfade.
- Der Quellcode-Diff liegt im Renderer, in den Shadern und in den zugehörigen Tests. Paket- und Lockdatei stimmen per SHA-256 mit dem Ausgangsstand überein. Auch Kern, Worker, Protokoll und ExecPlan stimmen mit der Basis überein. Der gemeinsame WASM-Worker hatte in Vorher- und Nachher-Messung denselben Browser-Bundle-Hash.

## Reproduktion

Aus `apps/weltraum-browser` im Worktree.

```powershell
$tools = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $tools 'node.exe'
$env:Path = "$tools;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
& $node (Join-Path $tools 'node_modules/npm/bin/npm-cli.js') ci --offline --cache C:/IFI_SourceCode/Temp/Hestia/npm-reference-cache
& $node (Join-Path $tools 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vitest/vitest.mjs run tests/unit/engineV2LightBounds.test.ts
& $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
```

Die Messbefehle starten Chrome und Vite für jeden Fall neu. Pro Start einen freien Tag wählen. Die Läufe werden nacheinander ausgeführt.

```powershell
& $node ./tests/engine-v2/run.mjs --suite=light --tag=licht-neu --repeats=1
& $node ./tests/engine-v2/run.mjs --suite=light-parity --tag=paritaet-neu --repeats=1
& $node ./tests/engine-v2/run.mjs --suite=present --tag=ausgabe-neu --repeats=2
& $node ./tests/engine-v2/run.mjs --suite=gpu-load --tag=last-neu --rtx-load=23000 --arc-load=10300 --repeats=2
& $node ./tests/engine-v2/run.mjs --suite=gpu-visual --tag=compositor-neu --rtx-load=23000 --arc-load=10300 --repeats=1
& $node ./tests/engine-v2/run.mjs --suite=startup --tag=start-neu --repeats=4
```

Manueller Start des Haufens auf `http://127.0.0.1:5188/?engineV2=haufen`.

```powershell
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
```
