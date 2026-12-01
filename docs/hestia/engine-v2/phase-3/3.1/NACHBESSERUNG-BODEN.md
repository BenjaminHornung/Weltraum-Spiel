# Bildhalt 3 · Nachbesserung des Untergrunds

Basis ist der ausgelieferte [Bildhalt-3-Endstand](HALT-3.md). Vor dem ersten Szeneneingriff stimmten seine 32 Prüfsummen für Engine, Pflanzen und WASM überein. Für die Basisaufnahme kam der Export der Landmaske hinzu. [Basislauf](messungen/boden-bildhalt3-basis-01/messung.json)

## Bildänderungen

Über den Terrassenoberseiten sitzen zusätzliche Gruppen aus den gelieferten niedrigen Modellen. Die hängenden Ranken `P14_v03` sitzen mit ihrem Originalanker an ausgesuchten trockenen Stufenkanten. Maßstab 1, Vierteldrehungen und die beiden Vegetationsraster gelten weiterhin. Die Geometrie, Farbwerte und Anker der bisherigen 49 Modelle stimmen mit dem ausgelieferten Bildhalt 3 überein.

Das Felsbild entsteht aus den Geländeformen, ihren Schatten und dezenten Unterschieden im Stein. Die überlagerte Fugenmaske der Zwischenprobe ist entfernt. Besonnter Stein erhält einen helleren, warmen Stoffton unter fast weißem Sonnenlicht. Kühle Umgebungsbeleuchtung und blauer Dunst tragen zu den Schatten und zur Ferne bei. [Zwischenprobe mit Umrandungen](messungen/boden-rx-probe-02/start-stufe-2.png)

## Bildvergleich

| Perspektive | Stufe 2 | Stufe 3 |
| --- | --- | --- |
| Startkamera | [Bild](messungen/boden-rx-endstand-02/start-stufe-2.png) | [Bild](messungen/boden-rx-endstand-02/start-stufe-3.png) |
| Vordergrund | [Bild](messungen/boden-rx-endstand-02/vordergrund-stufe-2.png) | [Bild](messungen/boden-rx-endstand-02/vordergrund-stufe-3.png) |
| Über das Wasser zur Ferne | [Bild](messungen/boden-rx-endstand-02/ferne-stufe-2.png) | [Bild](messungen/boden-rx-endstand-02/ferne-stufe-3.png) |

Die Vergleichstafel enthält alle sechs Aufnahmen sowie Zielbild 12463, Bild 3 und die bisherige Startansicht von Bildhalt 3. [Vergleichstafel](Vergleich-Nachbesserung-Boden.jpg)

## Farbmessung

| Bild | Bewuchs der Landfläche | Boden hellstes Drittel RGB | Boden dunkelstes Drittel RGB |
| --- | ---: | ---: | ---: |
| Zielbild 12463, geschätzt | 52,23 % | 203 / 197 / 167 | 42 / 53 / 65 |
| Bildhalt 3 bisher, Start Stufe 2 | 35,63 % | 198 / 188 / 144 | 96 / 88 / 74 |
| Nachbesserung, Start Stufe 2 | **50,24 %** | **243 / 219 / 181** | **106 / 107 / 105** |
| Nachbesserung, Start Stufe 3 | **50,24 %** | **243 / 220 / 181** | **104 / 106 / 105** |

| Nahaufnahme | Bewuchs der Landfläche | Boden hellstes Drittel RGB | Boden dunkelstes Drittel RGB |
| --- | ---: | ---: | ---: |
| Bildhalt 3 bisher, Stufe 2 | 22,91 % | 187 / 179 / 138 | 86 / 78 / 66 |
| Nachbesserung, Stufe 2 | **35,62 %** | 241 / 219 / 177 | 99 / 88 / 81 |
| Nachbesserung, Stufe 3 | **35,62 %** | 242 / 219 / 178 | 98 / 87 / 80 |

Beide Stufen treffen die Bewuchsbereiche von 50–60 % und 30–45 %. Das helle Drittel im Startbild liegt nahe am Richtwert 240/225/180. Das dunkle Startbild-Drittel hat höhere Grün- und Blauwerte als der Richtwert 105/95/85 für tiefe Schatten. In beiden Startbildern sind 37 Modellvarianten sichtbar. Zwei der neu platzierten Ranken sind im Startbild und in der Nahaufnahme sichtbar. [Zielbildmaske](messungen/boden-rx-endstand-02/zielbild-12463-maske.png) · [Startmaske](messungen/boden-rx-endstand-02/start-stufe-2-maske.png) · [Vordergrundmaske](messungen/boden-rx-endstand-02/vordergrund-stufe-2-maske.png)

## Messmethode

Für die Browserbilder stammt die Landmaske aus dem sichtbaren G-Puffer. Sie zählt sichtbare VOX-Pflanzen und trockene Geländepixel als Land. Prozentwerte beziehen sich auf das gesamte Bildfeld. Für den Bodenfarbwert werden die sichtbaren Geländepixel ohne VOX-Pflanzen nach den Helligkeitsgewichten 0,2126 R + 0,7152 G + 0,0722 B sortiert. Die RGB-Mittelwerte stammen aus dem hellsten und dunkelsten Drittel. Der alte Bericht verwendet für seinen Vordergrundwert die unteren 45 % des Bildfelds.

Die Landmaske für Zielbild 12463 folgt den nachgezeichneten Ufern, Inseln und Pflanzenumrissen. Farbbereiche ergänzen kleinteiligen Bewuchs. Die Werte daraus sind Schätzungen. In den Masken steht Grün für Pflanzen, Orange für frei sichtbaren Boden und Schwarz für Wasser oder Himmel.

## RX 7900 XTX · GPU-Zeit

Die vier Fälle liefen nacheinander in sichtbarem Chrome 158.0.8127.37 unter Windows-RDP. Netzbetrieb und gemeinsame Messsperre waren aktiv. Die protokollierte CPU-Fremdlast lag zwischen 15,0 und 23,0 %. Die Zeiten stammen aus WebGPU-Timestamps in der angegebenen nativen Renderauflösung.

| Auflösung | Stufe | Fest p95 / max in ms | Fahrt p95 / max in ms |
| --- | ---: | ---: | ---: |
| 1920 × 1080 | 2 | 1,17 / 1,31 | 1,76 / 2,60 |
| 1920 × 1080 | 3 | 0,94 / 1,59 | 2,16 / 3,89 |
| 3840 × 2160 | 2 | 3,44 / 4,38 | 3,37 / 3,95 |
| 3840 × 2160 | 3 | 2,56 / 2,98 | 5,09 / 5,43 |

Der neu gestartete Lauf erfasste alle 800 Messbilder. Die 32 Prüfsummen im Protokoll stimmen mit den ausgeführten Szenendateien überein. [Rohdaten](messungen/boden-rx-endstand-02/messung.json)

## Rückprüfung der Wasserkante

Die RX meldet **0 Wechsel** bei 22.343 Pixeln an der gegenüberliegenden Sandbank und 9.051 am nahen Ufer. Auch abseits der Wasserhöhe stimmen die Deckungsentscheidungen. Die geprüften Gelände-, Qualitäts- und Kernquellen haben die Prüfsummen des ausgelieferten Bildhalts. [Ufertest](wasser/boden-rx-ufer-02/ufer.json)

## Reproduktion auf der RX 7900 XTX

```powershell
$lock = 'C:/IFI_SourceCode/Temp/WeltraumSpiel/.hestia-engine-v2-2.1-measure.lock'
node tests/engine-v2/halt3.mjs rx boden-neuer-lauf boden --lock $lock --zielbild 'C:/Pfad/12463.png'
```

Chrome läuft sichtbar. Die Messung erfasst Stufen 2 und 3 bei 1920 × 1080 und 3840 × 2160. Sie speichert je Fall 100 GPU-Timestamps für eine feste Kamera und 100 für die Fahrt. Die drei Bildhalt-Posen werden bei 1920 × 1080 mit derselben Wasserphase aufgenommen.
