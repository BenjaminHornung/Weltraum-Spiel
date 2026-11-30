# Zweiter Bildhalt · Stoffe, Felsformen und Baumvorlagen

Basis ist der freigegebene erste Bildhalt `efc20828`. Vergleichskamera, Startwert 17845293 und 1920 × 1080 entsprechen dem ersten Halt. Gegenstand sind die Punkte 3 bis 5.

## Stoffe

Sand sammelt sich auf flachen, tief gelegenen Flächen. An exponierten Ufern setzt sich der Fels bis an die Wasserlinie fort. Feuchte Felsflächen bekommen einen dunkleren Grund und einen gerichteten Glanz. Auf hinreichend hohen Oberseiten entscheiden lokale Pflanzenbedeckung und Standort über Bewuchs. Die Felsseiten zeigen Schichtfugen. Alle vier Flächen haben Variation auf dem Voxelraster.

Die Regeln liegen im Landschaftsshader, die Farben im Biomprofil. Für das Profil wurden die Lagunenwerte in `Hestia_Bildanalyse.json` und die Farbvorgabe aus 3.0 herangezogen. Die Bildanalyse nennt unter anderem `#FAECB9` für Sand und `#A8AD31` für Gras. Diese Werte bezeichnen Farben im Konzeptbild. Die Beleuchtung des Renderers verändert die ausgegebene Farbe.

Ein Diagnosepass liest alle vier Pixel in beiden Achsen Position und Normale aus dem sichtbaren G-Puffer. Für Gelände oberhalb der Wasserlinie führt er dieselbe Materialauswahl wie der Produktshader aus. Pflanzen, Himmel und überdeckte Flächen zählen nicht. Die Messung findet einmal außerhalb der Bildzeitstempel statt. Im ersten Probelauf waren alle vier Stoffe in der festen Ansicht nachweisbar. Die Stoffe sind Darstellungsmerkmale. Die vorhandene Bruchphysik bleibt für den Gesteinskörper zuständig.

## Ergebnisse

[Zielbild 12463 neben dem Browserbild](Vergleich-12463-Halt-2.jpg) · [Bild 3 neben dem Browserbild](Vergleich-Bild-03-Halt-2.jpg) · [RTX in 1080p](Halt-2-RTX.png) · [Arc in 1080p](Halt-2-ARC.png) · [Vier Stoffe im Browserbild](Stoffe-Halt-2.jpg) · [Messdaten](Messdaten-Halt-2.json)

Die Referenzkamera steht bei (10, 10,5, 3) m. Die Lagune verwendet das Tageslicht aus dem ersten Halt. Bild 3 diente als Vorlage für gebrochene Felskanten, Steinkörnung und mehrfarbige Pflanzengruppen. Wasser, Ferne und die Sandprüfung stehen beim nächsten Bildhalt an.

### Formen und Bewuchs

Die Höhen und Schichtgrenzen stammen aus den Parametern der Terrain-Revision 2. Kerben und versetzte Rücken öffnen die Mitte der Lagune. Der physische Ausschnitt speichert Felslippen und einzelne Blöcke zusätzlich zur Grundhöhe. So bleibt unter einer auskragenden Schicht tatsächlich Luft. Die Grundzelle misst 0,125 m. Die Quellprüfung fand 5.268 Überhangspalten im Kern und eine größte benachbarte Grundstufe von 1,375 m beim Referenzseed. Die eigentlichen Profilsprünge liegen zwischen vier und zwölf Zellen. Die Uferübergänge und abgefasten Blockkanten können kleiner ausfallen.

Der WASM-Test vergleicht Gelände, Fels und Luft für zwei Seeds über alle 512 × 512 Kernspalten, prüft eine auch außerhalb des Kernrands offene Felslippe und entfernt eine auskragende Zelle mit dem vorhandenen Kugelbefehl. Ohne die Zusatzbelegung schlägt die Belegungsprüfung fehl. Eingabedaten aus Paket 3.0 lassen sich weiter laden.

Die Baumvorlagen sind P01_v02, P02_v03, P03_v02, P16_v02, P18_v01 und P19_v01. P14_v03 ergänzt die Kronenranken. P09_v01, P10_v01 und P12_v01 liefern die türkisen, orangefarbenen und violetten Akzente. Die Originalmodelle haben ein Raster von 0,0625 m. Der Konverter tauscht Y und Z und übernimmt den Modellanker. Für diese Auswahl werden Boden- und Kronenanker verwendet. Einzelheiten und Reproduktion stehen in [BAUMVORLAGEN.md](BAUMVORLAGEN.md). Niedrige Horste breiten sich über benachbarte Stufen aus. Auf schmalen, niedrigen Bänken mit zu wenig Auflage für Wurzeln wächst ein Strauch.

| Sichtprobe der festen Kamera | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Tatsächlich sichtbare Pflanzen | 7.284 | 9.715 |
| Sichtbare Pflanzen im 150-m-Kreis | 7.070 | 9.576 |
| Alle Standorte im 150-m-Kreis um die Kamera | 161.922 | 161.922 |
| Pflanzen im gesamten Gelände | 236.860 | 236.860 |
| Sichtproben Sand | 3.474 | 4.632 |
| Sichtproben Fels | 21.623 | 23.001 |
| Sichtproben bewachsene Oberseite | 248 | 776 |
| Sichtproben nasser Uferfels | 2.664 | 3.065 |

Paket 3.0 hatte 688 pixelwirksame Pflanzen auf jeder Karte. Ein Standort zählt einmal, wenn er mindestens ein sichtbares Pixel belegt. Alle sechs Baumvorlagen bestehen diesen Nachweis auf beiden Geräten. Die Stoffprobe erfasst jeweils einen Punkt pro 4 × 4 Bildpixel des sichtbaren Geländes.

### GPU-Zeit bei 1920 × 1080

Zeitfall bei fester Kamera, je Durchgang p95 / Maximum in Millisekunden. Die beiden Kennzahlen jedes Durchgangs werden unabhängig bestimmt.

| Durchgang | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Geometrie | 0,18 / 0,62 | 0,83 / 3,17 |
| Pflanzen und gespeicherte Ferngeometrie | 0,31 / 0,64 | 1,86 / 2,40 |
| Nahlicht | 0,86 / 0,91 | 1,64 / 2,00 |
| Schattenkarten aktualisieren | 0,00 / 0,11 | 0,00 / 1,42 |
| Zusammensetzen | 0,71 / 0,90 | 3,45 / 4,33 |
| Wasser | 0,28 / 0,73 | 0,78 / 0,92 |
| Gesamtes Bild | 2,26 / 2,52 | 8,77 / 11,86 |

| Zusätzliche Prüfung | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Bilder über Budget bei fester Kamera | 0 / 709 | 0 / 658 |
| Kamerafahrt p95 / max in ms | 5,29 / 5,65 | 11,89 / 13,99 |
| Fahrt, Bilder über Budget | 0 / 462 | 0 / 309 |
| Compositor-Aufnahme, Bilder über Budget | 0 / 192, max. 2,57 ms | 0 / 309, max. 9,01 ms |
| Explosion im ersten geänderten Compositorbild | Bild 2, 21,01 ms | Bild 2, 22,41 ms |
| GPU-Ressourcen laut Renderer / linearer WASM-Speicher in MiB | 327,46 / 34,44 | 217,12 / 34,44 |
| Hintergrund-CPU vor, während und nach dem Zeitfall | 40.8–77.1 % | 45.5–81.2 % |

Die Läufe fanden nacheinander bei Netzbetrieb mit der gemeinsamen Messsperre statt. Versuche mit fremdem Messprozess oder fehlender Sperre sind aus den Endwerten ausgeschlossen. Der einmalige Aufbau der statischen Schattenkarten vor dem ersten Bild dauerte 34,21 / 18,64 ms. Die Ressourcenrechnung umfasst dem Renderer bekannte Puffer und Texturen.

Die bestehende Kern-Schrittgrenze von 16,7 ms wurde im Zeitfall auf der RTX in 6 Schritten überschritten (Maximum 26,00 ms), auf der Arc in 5 (Maximum 42,00 ms). Bei Halt 1 lag der RTX-Zeitfall bei einem Maximum von 17,2 ms. Das ist ein offener Kernbefund aus Paket 3.0. Die Pixelprüfung der sichtbaren Explosion ist getrennt ausgewertet. Die Ursache für die Schrittspitzen ist offen. Die Messdatei enthält die SHA-256 der geladenen Browserartefakte und WASM-Bauarten, damit der vor dem Commit gemessene Build zugeordnet werden kann.

Die Arc verwendet Schattenkarten mit 1.024 statt 2.048 Texeln je Kante, vier statt acht Richtungen für die Umgebungsverdeckung und ein Nahlichtziel von 480 × 270 statt 960 × 540. Sie vereinfacht Laub und entfernte Kräuter wie im Modellnachweis beschrieben. Im vorherigen Arc-Zeitfall mit den feinen Baumstufen kostete der Pflanzenpass der Kamerafahrt bei p95 16,07 ms, im Endlauf 5,56 ms. Die Größenkorrektur für junge Bäume und die Materialkorrektur liegen zwischen den Läufen. Der Anteil einer einzelnen Änderung ist daraus nicht bestimmbar.

Bei der letzten Arc-Bildaufnahme war zusätzlich ein separat gestarteter Desktop-Chrome geöffnet. Der Monitor erfasste je Stichprobe dessen Prozessgruppe, die GPU-Zähler und die CPU-Auslastung. Nur bei vorhandenen Zählern, null GPU-Auslastung und höchstens 0,25 Prozent Gesamt-CPU zählt diese Gruppe als ruhender Hintergrund. Die Prüfung erkennt weiterhin eigenständige Messprozesse. Der vollständige Endlauf trägt die Nummer 22. Die vorausgegangenen verworfenen Versuche liefern keine Abnahmewerte.

Die unabhängige Bildprüfung durch Opus 5.5 High bestätigte die Unterscheidbarkeit von Fels und Sand im RTX-Endbild. Sie fand bei Achsen, Modellankern und dem Übergang zwischen Kern und Fernmesh keinen offenen Integrationsfehler. Der Aufbau der ursprünglichen sechs Baumformen, drei Akzentmodelle und der Ranke ist über die Modellprüfsummen reproduzierbar. Die zusammengeführte Erweiterung und der Modellteil der geteilten Lieferung enthalten 90 bytegleiche VOX-Dateien. Von insgesamt 135 Varianten verwendet diese Szene zehn.

### Bildvergleich

Im Referenzbild wechseln freie Felskanten und niedriger Bewuchs im Vordergrund stärker ab. Im Browser bedecken die Horste größere zusammenhängende Flächen. Einige Bänder an der Mittelinsel laufen noch länger durch als in den Bildvorlagen. Die Baumkronen, Wurzeln und herabhängenden Blattstränge sind voneinander unterscheidbar. Bild 3 hat weichere Übergänge zwischen Vegetationsgruppen. Diese Einschätzung stammt aus dem direkten Bildvergleich.

### Reproduktion

Aus der Worktree-Wurzel, mit der lokalen Node-22.23.5- und Rust-Toolchain. Die Modelldateien sind bereits gebaut. Die Anleitung zur Neuerzeugung aus dem Gesamtarchiv, Teil 1 oder dem entpackten Ordner steht im Modellnachweis.

```powershell
& ./engine/hestia-core/build.ps1 test
& ./engine/hestia-core/build.ps1 wasm-scalar
& ./engine/hestia-core/build.ps1 wasm-simd
Set-Location apps/weltraum-browser
$bin = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $bin node.exe
$env:Path = "$bin;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
& $node ./tests/engine-v2/lagune-hoehen.mjs
& $node "$bin/node_modules/npm/bin/npm-cli.js" run build
& $node ./tests/engine-v2/run.mjs --suite=lagune --repeats=1 --tag=halt2-eigener-lauf
```
