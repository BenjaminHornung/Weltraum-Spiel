# Erster Bildhalt · Schatten und Bewuchs

Basis ist `feature/hestia-engine-v2-phase-3-0` auf `45ee0db4`. Das Bild verwendet dieselbe Startkamera (10 / 10,5 / 3 m), denselben Seed 17845293 und 1920 × 1080 Pixel wie die Nachmessung von 3.0. Hier stehen die Ergebnisse für Punkte 1 und 2. Stoffe, Geländeformen, Baumvorlagen, Wasser und der Vordergrundfehler haben eigene Freigabeschritte.

## Licht

Drei ortsfeste Tiefenkarten mit 160, 640 und 3.584 m Seitenlänge erfassen Fernterrain und Pflanzen aus Sonnenrichtung. Die Geometrie wird vor dem Aussortieren von Pflanzen für die Kamera in diese Karten gezeichnet. So kann auch ein Baum außerhalb des Bildes einen Schatten ins Bild werfen. Eine separate lokale Karte verwendet die tatsächlichen Kernmeshes. Nach einer Geländeänderung wird sie vor der nächsten Schattierung erneuert.

Drei weitere Ansichten von oben und eine lokale Karte geben die Höhe benachbarter Hindernisse an. Das Umgebungslicht nimmt dort ab, wo Gestein oder Bewuchs über dem Horizont einer Fläche stehen. Die Berechnung berücksichtigt die Neigung der Empfängerfläche. Gelände und Pflanzen empfangen beide Lichtanteile. Der bestehende Voxelpfad 2b liefert im Kern zusätzlich seine lokale Sichtbarkeitsprüfung. Bewegliche Bruchstücke gehen weiter in diesen Nahlichtpfad ein. Die Landschaftskarten enthalten Terrain und Bewuchs.

Die RTX verwendet 2.048 × 2.048 Texel pro Karte, acht Richtungen für die Umgebungsverdeckung und ein Nahlichtziel von 960 × 540. Die Arc verwendet 1.024 × 1.024 Texel, vier Richtungen und 480 × 270 für das Nahlicht. Bei mittlerem und großem Abstand stellt sie die neuen niedrigen Horste mit zwei geneigten, beidseitigen Blattflächen dar. Das volle Voxelmodell bleibt im Nahdetail. Schatten und Tiefenprüfung verwenden dieselbe Geometrie wie das Farbbild. Standorte, Terrain, G-Puffer und Farbausgabe bleiben auf beiden Karten bei derselben 1080p-Kamera.

Bei ruhender Kamera bewahrt der Renderer Ferngelände und Pflanzen einschließlich Tiefe in einer gemeinsamen Schicht auf. Bei jedem Bild wird diese gegen die aktuelle Tiefe von Kernterrain und bewegten Körpern geprüft. Dadurch kann ein Eingriff zuvor verdeckte Pflanzen freilegen. Blick- oder Größenwechsel verwerfen die gespeicherte Ansicht. Während der Kamerafahrt werden die sichtbaren Flächen neu gezeichnet. Im detaillierten Geländering erlauben kleinere Zeichengruppen, Flächen außerhalb des Bildes auszulassen.

## Bewuchs und Zählweise

Die 3.0-Platzierung bleibt Ausgangspunkt der Gruppen. Um vorhandene Bestände und Baumstandorte wachsen weitere einzelne Pflanzen mit eigenen Positionen und Größen. Eine Hangprobe beiderseits des Wurzelfußes schließt steile Kanten aus. Das freie Sandufer bleibt erkennbar. Ein räumliches Raster verhindert doppelte neue Pflanzstellen. Die Gelände- und Materialpalette entspricht 3.0.

Die horizontale 150-m-Zählung verwendet den Abstand des Pflanzenfußes zur Startkamera. Für den Bildnachweis zeichnet ein einmaliger Diagnosepass eindeutige Instanznummern gegen den fertigen Tiefenpuffer. Jede Pflanze mit mindestens einem Pixel zählt einmal. Verdeckte Pflanzen und Kamerakandidaten ohne Pixel zählen für den Bildvergleich nicht. Die Diagnose läuft außerhalb der Passzeitstempel. Der 3.0-Vergleichscheckout enthält denselben Zähler.

## Bild und Ergebnis

[Zielbild 12463 und Browserbild nebeneinander](Vergleich-12463-Halt-1.jpg) · [RTX in 1080p](Lagune-RTX.png) · [Arc in 1080p](Lagune-Arc.png) · [Messdaten beider Karten einschließlich der 3.0-Vergleiche](Messdaten-Halt-1.json)

Unter dem mittleren Baum fällt der Schatten über mehrere Felsstufen. Im Vordergrund trifft ein Schatten den Sand. Auf der gegenüberliegenden Insel liegen die Pflanzen und die abgewandte Hangseite im Schatten. Auf den Fernbergen schwächt der bestehende Dunst den sichtbaren Kontrast deutlich ab. Die Höhenkarten erfassen auch diesen Bereich. Die Umgebungsverdeckung ist eine Höhenfeldnäherung für den offenen Himmel.

| Messgröße bei identischer Kamera | 3.0 | 3.1 RTX | 3.1 Arc |
|---|---:|---:|---:|
| Bestand in der Welt | 5.600 | 146.435 | 146.435 |
| Standort innerhalb von 150 m | 2.195 | 79.428 | 79.428 |
| Im Bild mit mindestens einem Pixel | 688 | **8.092** | **9.127** |
| Faktor für die Anzahl im Bild | 1 | **11,76** | **13,27** |
| Sichtbar und innerhalb von 150 m | 556 | 7.455 | 8.253 |
| Pflanzenpixel im Bild | 319.064 RTX / 319.069 Arc | 491.999 | 505.393 |

Auf beiden Geräten ließ sich jedes Pflanzenpixel einer Instanz zuordnen. Die vereinfachten Blattflächen auf der Arc verändern Silhouette und gegenseitige Verdeckung. Der erste Entwurf hatte auf der RTX 6.110 sichtbare Pflanzen. Erst die breiteren Horste und die zusätzliche Verteilung auf begehbaren Stufen brachten die Zahl über 6.880.

## Zeiten und offene Budgetüberschreitungen

Je Karte lief ein Zeitfall mit fester Kamera und echter Kugelexplosion. Danach folgte die Kamerafahrt bis über den Kernrand. Für den Sichtnachweis lief je Karte eine zusätzliche Chrome-Compositor-Aufnahme.

| GPU-Zeit der festen Kamera, p95 je Pass | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Geometriepass | 0,20 ms | 0,88 ms |
| Pflanzenpass einschließlich Wiedergabe der gemeinsamen Fernschicht | 0,28 ms | 1,48 ms |
| Nahlicht 2b | 0,98 ms | 1,68 ms |
| Komposition einschließlich Landschaftsschatten und Umgebungsverdeckung | 1,15 ms | 2,72 ms |
| Wasser | 0,63 ms | 0,74 ms |
| Aktualisierung der lokalen Hinderniskarten, p95 / Maximum | 0,00 / 0,15 ms | 0,00 / 1,90 ms |
| Ganzes Bild, p95 / Maximum | **2,76 / 4,19 ms** | **7,84 / 9,41 ms** |
| Bilder über 8 bzw. 16 ms | **0 von 668** | **0 von 665** |

Der einmalige Aufbau der statischen Karten vor dem ersten Bild kostete im Zeitfall 19,82 ms auf der RTX und 11,23 ms auf der Arc. Die Ressourcenrechnung des Renderers kam am Ende auf rund 317 bzw. 215 MiB. Bei bewegter Kamera zeichnet der Geometriepass auch das Ferngelände und der Pflanzenpass zeichnet die Pflanzen neu. Bei ruhender Kamera enthält der Pflanzenpass die gemeinsame Schicht beider Anteile. Die Perzentile der einzelnen Pässe sind nicht additiv.

| Zusätzliche Prüfung | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Kamerafahrt, p95 / Maximum | 3,69 / 4,11 ms | 14,65 / 16,98 ms |
| Bilder über Budget bei der Fahrt | 0 von 541 | **6 von 274** |
| Erste sichtbare Kugelexplosion im Compositor | **Bild 2, 31,8 ms** | **Bild 2, 17,4 ms** |
| Bilder über Budget während der separaten Compositor-Aufnahme | **2 von 195**, maximal 14,29 ms | 0 von 187, maximal 9,87 ms |

Damit bestehen Pflanzendichte, Sichtbarkeit der Explosion und beide Zeitläufe bei fester Kamera. Eine ausnahmslose Zeitobergrenze für alle geprüften Situationen ist auf beiden Geräten noch offen. Die zusätzlichen Überschreitungen sind mit ihrem jeweiligen Prüfmodus ausgewiesen. Über die Ursache einzelner Spitzen außerhalb der Passzeiten lässt sich aus diesen Daten nicht entscheiden.

Alle vier Endläufe und die beiden 3.0-Vergleiche liefen sequenziell, mit der gemeinsamen Messsperre und Netzprüfung. Im RTX-Zeitfall betrug die Gesamt-CPU-Last 53–87 %, auf der Arc 47–82 %. Ein getrenntes allgemeines Playwright-MCP-Fenster war geöffnet. Der Läufer prüfte es pro Host-Stichprobe auf vorhandene GPU-Zähler, null GPU-Auslastung und höchstens 0,25 % Gesamt-CPU. Fehlende Zähler, höhere Last und fremde Messprozesse machten den Versuch ungültig. Die gültigen Ergebnisse und Laststichproben stehen in der Messdatei.

Der Produktionsbuild einschließlich R05-Prüfung bestand. Zwei weitere Browser-Smokes bestätigten die Kugelexplosion des Sprengplatzes und die bisherigen Startpfade. Kern, Browser-Paketmanifest und Lockdatei entsprechen dem Basiscommit.

## Reproduktion

Aus dem Worktree `apps/weltraum-browser` mit der lokalen Node-22.23.5-Toolchain:

```powershell
$bin = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $bin 'node.exe'
$env:Path = "$bin;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
& $node "$bin/node_modules/npm/bin/npm-cli.js" ci --offline --cache C:/IFI_SourceCode/Temp/Hestia/npm-reference-cache
& $node "$bin/node_modules/npm/bin/npm-cli.js" run build
& $node ./tests/engine-v2/run.mjs --suite=lagune --tag=bildhalt-eigene-wiederholung --repeats=1
```

Die vier Endfälle sind in den Rohdaten über ihre Laufnamen zu finden. Zum manuellen Start `vite preview` mit der im 3.0-Bericht genannten Konfiguration auf Port 5188 verwenden und `/?engineV2=lagune` öffnen.

## Recherchegrundlagen

Im Downloadordner waren das Analysepaket und der Terrainprototyp vom 30. November vorhanden. Das Analysepaket enthält `Hestia_Bildanalyse.json` sowie 15 konstruktiv beschriebene Vorlagen in `Hestia_Pflanzenvorlagen.json`. Aus der Bildanalyse stammt die Vorgabe, Unterwuchs in Horsten mit Zwischenräumen zu gruppieren. Die Paletten sind für die spätere Materialarbeit verfügbar. Im geprüften Projekt, im Uploadordner und in den untersuchten Download-ZIPs war keine fertige VOX-Datei enthalten. Der Terrainprototyp enthält eine eigene Lagunen-Höhenkarte und Parameter. Seine großen Terrassen sind mit den für Punkt 4 geforderten lokalen Stufen von 0,5–1,5 m getrennt zu beurteilen.
