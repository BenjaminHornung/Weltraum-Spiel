# Hestia Engine V2 · Vergleichstest V3

**Die Entscheidungsregel ist in dieser Messung für keine Variante erfüllt.** Auf der RTX PRO 500 erreichte A mit Sonnenschatten und Umgebungsverdeckung **56,90 Bilder/s**, B **45,96 Bilder/s**. Die Schwelle liegt bei **60 Bildern/s**. Auf der Arc Pro 140T erreichten beide Varianten in Stufe 0 rund **60 Bilder/s** und lagen damit über der Schwelle von 30 Bildern/s. Aus V3 folgt keine Auswahl für den weiteren Ausbau.

In den beiden für die FPS-Regel maßgeblichen Profilen wurde das geänderte Bild spätestens beim zweiten Browser-Frame eingereicht. Der GPU-Readback bestätigte den geänderten Pixel. Über alle Stufen lag das Maximum bei drei Frames, gemessen bei A auf Intel in Stufe 2. Die Stichproben des Chrome-Compositors erlauben keine durchgehende Aussage zum ersten tatsächlich präsentierten Bild.

## Messwerte bei 1920 × 1080

Stufe **0** verwendet eine feste Grundbeleuchtung. Ihr Shader verfolgt keine Lichtstrahlen. Stufe **1** berechnet Sonnenschatten und Umgebungsverdeckung durch das Voxelraster. Stufe **2** ergänzt eine diffuse indirekte Stichprobe mit Sichtprüfung zum Licht. Beide Varianten verwenden dieselben Lichtfunktionen.

| Adapter | Variante | Stufe | Bildabstand p50 / p95 (ms) | GPU-Bildzeit p50 / p95 (ms) | Bilder/s | WDDM dediziert / geteilt (MiB) |
|---|---|---:|---:|---:|---:|---:|
| NVIDIA | A | 0 | 16,70 / 16,90 | 0,51 / 0,52 | 60,00 | 156,02 / 58,07 |
| NVIDIA | A | 1 | 16,70 / 17,30 | 15,78 / 18,61 | 56,90 | 189,28 / 58,84 |
| NVIDIA | A | 2 | 33,30 / 33,50 | 28,56 / 31,09 | 35,15 | 155,60 / 58,84 |
| NVIDIA | B | 0 | 16,70 / 16,90 | 5,85 / 6,41 | 59,50 | 131,51 / 58,71 |
| NVIDIA | B | 1 | 16,70 / 33,50 | 20,24 / 24,89 | 45,96 | 140,44 / 58,84 |
| NVIDIA | B | 2 | 33,30 / 49,90 | 30,50 / 38,12 | 31,94 | 140,83 / 58,84 |
| Intel | A | 0 | 16,70 / 16,90 | 3,25 / 6,16 | 60,00 | 0,00 / 186,07 |
| Intel | A | 1 | 16,70 / 33,50 | 18,35 / 21,64 | 50,85 | 0,00 / 174,84 |
| Intel | A | 2 | 33,40 / 50,10 | 36,47 / 50,27 | 26,31 | 0,00 / 174,84 |
| Intel | B | 0 | 16,70 / 16,90 | 11,52 / 15,41 | 60,00 | 0,00 / 167,45 |
| Intel | B | 1 | 16,70 / 33,40 | 16,60 / 30,09 | 50,31 | 0,00 / 169,99 |
| Intel | B | 2 | 16,70 / 33,50 | 20,07 / 23,89 | 46,11 | 0,00 / 170,01 |

- Pro Fall liefen 240 Frames nach dem Warmlauf in einem eigenen sichtbaren Chrome-Prozess. Der Bildabstand zählt die Browser-Callbacks, in denen der Spike tatsächlich ein Bild eingereicht hat. Der Versuch begrenzt die GPU-Warteschlange auf zwei Bilder. Die GPU-Zeitstempel umfassen beide Renderpässe bis zum fertigen Canvas. Bilder/s ergeben sich aus 239 Abständen zwischen diesen 240 Bildern. Bildschirmaufnahme und Pixelprüfungen laufen außerhalb dieser Serie.
- Die WDDM-Werte gehören zum Chrome-GPU-Prozess. Die DXGI-Adapter-ID in der WDDM-Zeile wurde über die von WebGPU gemeldete Geräte-ID ermittelt. Die Tabelle verwendet je Fall die Stichprobe vor oder nach der Serie mit dem höheren lokalen Speicherwert. Sie enthält auch Browser- und Treiberallokationen. Die Summe der im Spike angeforderten Textur- und Puffergrößen beträgt **39,32 MiB für A** und **24,68 MiB für B**. Darin fehlen unter anderem Swapchain, internes Treiber-Padding und Ressourcen für die spätere Pixelprüfung. Bei Intel meldete WDDM für diesen Prozess ausschließlich geteilten Speicher.
- Windows meldete als aktive Modi 239 Hz bei 2560 × 1440 und 60 Hz bei 1920 × 1200. Der sichtbare Chrome-Test hatte im Leerlauf auf beiden Adaptern eine nominelle Kadenz von 60 Hz (p50 16,7 ms). Canvas, Viewport und die zwölf PNGs hatten 1920 × 1080 bei DPR 1. Die Gesamt-CPU-Last des Rechners lag bei 10–36 % vor, 14–28 % während und 14–36 % nach den Fällen. Die Prozessstichproben stehen in den Rohdaten. Ein vollständig unbelasteter Rechner war damit nicht belegt.
- Der NVIDIA-Kontrolllauf mit `--disable-frame-rate-limit` ergab in Stufe 1 **50,07 Bilder/s** für A und **41,53 Bilder/s** für B. Auch die leere Browserseite lief mit diesem Schalter langsamer und unregelmäßig. Dieser Kontrolllauf zeigt deshalb keine sauber entkoppelte maximale Renderleistung. [Rohdaten des Kontrolllaufs](evidence/uncapped/raw-nvidia.json)

## Blockänderung bis zum Bild

Je Fall acht Wechsel desselben Blocks mit 16³ Zellen im 0,125-m-Raster. A baut das Mesh der betroffenen Kachel neu. B schreibt die geänderten Voxel in den GPU-Puffer. Der Timer beginnt vor der CPU-Änderung. Die Canvas-Probe liest aus dem ersten danach gerenderten WebGPU-Bild einen Pixel am Block aus und prüft dessen Farbänderung. Die Zeit endet mit dem erfolgreichen Readback. Sie enthält daher auch dessen Wartezeit. Die Frame-Spalte zählt Browser-Frames bis zur Einreichung dieses Bildes bei WebGPU. Sie zählt übersprungene Renderaufrufe mit.

In einer zweiten Folge von acht Änderungen erfasst Chrome per CDP Compositor-Bilder. Eine Frame-ID im Bild und ein zweiter Farbvergleich am Block ordnen die Aufnahme dem Edit zu. Der Screenshot-Kanal kann Bilder überspringen. Seine Zeiten und Frame-Zahlen markieren den **ersten erfassten** Compositor-Frame und sind Obergrenzen für den ersten sichtbaren Frame. Die Messung liefert keinen Zeitpunkt für den physischen Scanout des Monitors.

| Adapter | Variante | Stufe | Bis Canvas-Readback p50 / max (ms) | Canvas max. Frames | Bis CDP-Aufnahme p50 / max (ms) | CDP max. Render-Frames |
|---|---|---:|---:|---:|---:|---:|
| NVIDIA | A | 0 | 22,90 / 29,60 | 1 | 93,26 / 188,70 | 10 |
| NVIDIA | A | 1 | 40,70 / 58,70 | 1 | 91,16 / 164,20 | 7 |
| NVIDIA | A | 2 | 55,70 / 81,10 | 2 | 160,98 / 227,01 | 7 |
| NVIDIA | B | 0 | 15,40 / 30,90 | 1 | 77,86 / 224,84 | 13 |
| NVIDIA | B | 1 | 40,40 / 57,70 | 2 | 87,22 / 160,34 | 6 |
| NVIDIA | B | 2 | 55,90 / 90,30 | 2 | 74,79 / 194,00 | 6 |
| Intel | A | 0 | 24,60 / 40,00 | 1 | 147,42 / 220,95 | 13 |
| Intel | A | 1 | 46,90 / 57,10 | 2 | 83,40 / 163,33 | 7 |
| Intel | A | 2 | 81,30 / 138,10 | 3 | 36,75 / 114,56 | 3 |
| Intel | B | 0 | 31,30 / 37,00 | 1 | 104,49 / 254,49 | 15 |
| Intel | B | 1 | 39,60 / 52,20 | 1 | 82,96 / 184,68 | 9 |
| Intel | B | 2 | 47,40 / 59,10 | 2 | 56,02 / 192,15 | 5 |

## Szene und Bildschirmfotos

Die feste Terrassenlandschaft enthält 5.000 Pflanzen aus drei Vorlagen, eine Wasserfläche mit sichtbarem Grund und sechs Entfernungsstufen von 0,125 bis 8 m. In allen zwölf Fällen lagen mindestens 4.147 sichtbare Pixel auf Terrain in 990–1.000 m Entfernung. A hat 293.903 Flächenquads. B verfolgt für jeden Bildpunkt den ersten Treffer durch dieselben belegten Voxel. Beide nutzen denselben Pass für Wasser, Himmel und Dunst. Die Bilder zeigen die künstliche V3-Testszene. Die beigefügten Hestia-Bilder waren die Vorlage für Terrassen, Vegetation und sichtbaren Untergrund.

| Hardware und Abnahmestufe | A | B |
|---|---|---|
| NVIDIA, Stufe 1 | [PNG](evidence/final/nvidia-A-1.png) · [vor Edit](evidence/final/nvidia-A-1-edit-0.jpg) · [nach Edit](evidence/final/nvidia-A-1-edit-1.jpg) | [PNG](evidence/final/nvidia-B-1.png) · [vor Edit](evidence/final/nvidia-B-1-edit-0.jpg) · [nach Edit](evidence/final/nvidia-B-1-edit-1.jpg) |
| Intel, Stufe 0 | [PNG](evidence/final/intel-A-0.png) · [vor Edit](evidence/final/intel-A-0-edit-0.jpg) · [nach Edit](evidence/final/intel-A-0-edit-1.jpg) | [PNG](evidence/final/intel-B-0.png) · [vor Edit](evidence/final/intel-B-0-edit-0.jpg) · [nach Edit](evidence/final/intel-B-0-edit-1.jpg) |

Die Messreihe belegt das Ergebnis für diese Prototypen, Szene und Rechnerlast. Wie schnell andere Traversierung, eine andere Verteilung der Lichtstrahlen oder ein ruhigerer Rechner wären, wurde nicht gemessen. B belegte weniger Speicher für Spike-Ressourcen. Die Regel bevorzugt B nur, wenn beide Varianten die Schwellen erreichen.

## Reproduktion und Nachweis

- Git-Basis `660fa69fab70dfa9cdde0d306da73e520a20e63e`, Worktree-Branch `feature/engine-v2-v3-darstellung`. Die Messreihe lief am 27.11.2026 von 19:59:28 bis 20:03:36 UTC. Playwright 1.61.1 startete Chrome `158.0.8127.89` mit WebGPU. Die CPU war der Intel Core Ultra 7 255H des Referenz-Laptops.
- Browser meldete **NVIDIA RTX PRO 500 Blackwell Generation Laptop GPU** (`0x2db9`, Treiber `32.0.15.9713`) mit `--force-high-performance-gpu` und **Intel(R) Arc(TM) Pro 140T GPU (16GB)** (`0x7d51`, Treiber `32.0.101.8517`) per Standardauswahl. Beide lieferten `isFallbackAdapter: false` und Hardware-Zeitstempel.
- [Rohdaten aller zwölf Fälle mit Quell- und Build-SHA-256](evidence/final/raw.json). Node 22 entfernt die Typannotationen aus den TypeScript-Quellen im Speicher. Chrome kompiliert beim Start die WGSL-Shader. Bei der Nachprüfung stimmten die sechs Quell-Hashes mit den Rohdaten überein. Alle Fälle hatten je 240 GPU-Zeitstempelpaare, acht Canvas-Pixelprüfungen, acht zugeordnete Compositor-Aufnahmen und ein PNG mit 1920 × 1080.
- Der erste Start im Windows-Sandbox-Modus scheiterte mit `spawn EPERM`. Mit Freigabe starteten die separaten Chrome-Prozesse. `about:blank` lieferte beim Vorabtest keinen Adapter, der gesicherte Loopback-Kontext lieferte beide. Beim ersten Spike-Start wurde der Playwright-PNG-Export falsch angesprochen. Im ersten gerenderten Vorlauf hatte B einen Streifen an Kachelgrenzen. Der nächste Vorlauf beseitigte den Streifen, die Kamera sah dort erst 594–638 m weit. Beide Vorläufe blieben erhalten. [Erster Vorlauf](evidence/smoke/raw-nvidia.json) · [Korrigierter Vorlauf vor der Fernsicht-Anpassung](evidence/smoke-fixed/raw.json)

Die folgenden PowerShell-Befehle laufen aus dem Ordner dieses Berichts.

```powershell
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
$env:V3_NODE_MODULES = 'C:/IFI_SourceCode/Temp/Hestia/reference-660fa69f/apps/weltraum-browser/node_modules'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$runner = (Resolve-Path -LiteralPath './run.mjs').Path
& $node $runner --tag=repro
& $node $runner --uncapped nvidia --tag=repro-uncapped
```

Der Runner schreibt bei jedem Durchlauf unter `evidence/<tag>/`. Für eine neue Messreihe einen freien Tag wählen. Messdaten und Browser-Screenshots bleiben im Spike.
