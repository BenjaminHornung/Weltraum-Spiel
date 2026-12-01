# Bildhalt 3 · Lagune

Der eingecheckte Zwischenstand `5db7a3e` baut auf [Bildhalt 2](HALT-2.md) bei `73d0419f` auf. Die Abnahme dieses Bildhalts erfolgt auf der RX 7900 XTX. Für RTX PRO 500 und Arc Pro 140T sind die Nachmessbefehle vorgesehen.

## Bildfeedback zum Untergrund

Der Auftraggeber bemängelte, dass der Untergrund zu braun und matschig wirkt und dass frühere Bilder besser aussahen. Die anschließende Farbprobe mit kühlgrauem Fels gefiel ihm noch weniger. Auf seinen Wunsch enthält das ZIP den braunen Stand vor dieser Farbprobe. [Brauner Stand](messungen/bildhalt-3-rx-final-02/start-stufe-2.png) · [Verworfene Farbprobe](messungen/bildhalt-3-rx-farbprobe-01/start-stufe-2.png)

## Bildvergleich

| Perspektive | Stufe 2 | Stufe 3 |
| --- | --- | --- |
| Startkamera | [Bild](messungen/bildhalt-3-rx-final-02/start-stufe-2.png) | [Bild](messungen/bildhalt-3-rx-final-02/start-stufe-3.png) |
| Vordergrund | [Bild](messungen/bildhalt-3-rx-final-02/vordergrund-stufe-2.png) | [Bild](messungen/bildhalt-3-rx-final-02/vordergrund-stufe-3.png) |
| Über das Wasser zur Ferne | [Bild](messungen/bildhalt-3-rx-final-02/ferne-stufe-2.png) | [Bild](messungen/bildhalt-3-rx-final-02/ferne-stufe-3.png) |

Die sechs Browserbilder zeigen dieselben drei Kameraposen in 1920 × 1080 und dieselbe Wasserphase. Auf der Vergleichstafel stehen sie neben 12463, Bild 3 und der RTX-Aufnahme aus Bildhalt 2. Sichtbar sind der flache Grund, freiliegender Fels zwischen den Pflanzen und getrennte, bewachsene Ferninseln. 12463 und die Browseraufnahmen zeigen Tageslicht. Bild 3 zeigt wärmeres Abendlicht. [Vergleichstafel](Vergleich-Bildhalt-3.jpg)

## Gelände, Pflanzen und Wasser

- Alle Pflanzen stehen im Maßstab 1 mit Vierteldrehungen. Fein- und gröbere Vegetationsnetze stammen aus Voxeln mit 0,0625 m und 0,125 m Zellmaß. Der Bodenbewuchs verwendet die gelieferten VOX-Vorlagen. In der Startansicht von Stufe 2 belegen 36 Varianten sichtbare Pixel, darunter 17 Baum- und Strauchvarianten. In den unteren 45 % der Startansicht entfallen 36,3 % der Pixel über trockenem Boden auf Pflanzen. In der Vordergrund-Nahaufnahme sind es 8,3 %. Die drei Ansichten enthalten alle acht dichten Kronen von P05, P20, P22 und P24.
- Die Mittelinsel bleibt zusammenhängend. Drei 25-cm-Höhenwechsel unterteilen die obere Terrasse. Der Profiltest misst dort höchstens 11,125 m am Stück. An der Wand rechts im Startbild liegen die gemessenen Abschnitte bei höchstens 10 m. Die Lagunenbelegung stimmt für zwei Seeds über je 512 × 512 Spalten mit dem WASM-Kern überein. [Vorherige Bildprobe mit zwei Einschnitten](messungen/bildhalt-3-rx-final-01/start-stufe-2.png)
- Die Fernformen sind durch Wasser voneinander getrennt. Auf der dem Betrachter zugewandten Seite wachsen Kronengruppen. In der Fernaufnahme von Stufe 2 tragen 30 als Bäume erfasste Standorte ab 350 m zur sichtbaren Geometrie bei. Die Flächen zwischen ihnen erhalten Bewuchs über das Fernmaterial.
- Der Wasserpass spiegelt den Himmel und trifft sichtbare Inselgeometrie über den G-Puffer. Der flache Grund bleibt sichtbar. Eine weiche Uferblende und die Beleuchtung niedriger Sandflanken ersetzen die periodischen Schaumstreifen. Die Höhenregel entscheidet die Deckung weiterhin bei 3 m. Für fehlende G-Puffer-Treffer nutzt die Spiegelung die Himmelsfarbe.

Der Import verwendet die statischen Nachträge in `Hestia_Pflanzen_Wind_V4` und die gehashte Lieferung `Hestia_P01_P45_Teile_V3.zip`. Der resultierende Katalog hat 49 Modell-IDs. Sein Mesh-Puffer umfasst 3.243.338 Bytes und hat die SHA-256 `1f0340e09cd364d35a722bbab8644407081085c51c1c8832033bf17966bc339d`.

```powershell
python -B tools/extend_lagoon_plant_models.py ../Hestia_Pflanzen_Wind_V4 C:/Pfad/Hestia_P01_P45_Teile_V3.zip
```

## Qualitätsstufen

| Stufe | Nahlicht | Schattenkarten | Richtungen für Umgebungsverdeckung |
| --- | --- | ---: | ---: |
| 1 Sparsam | Ein Viertel je Bildachse | 1.024 × 1.024 | 4 |
| 2 Ausgewogen | Halbe Auflösung je Bildachse | 2.048 × 2.048 | 8 |
| 3 Hoch | Volle Auflösung | 4.096 × 4.096 | 8 |
| 4 Reserviert | – | – | – |

`/?engineV2=lagune&qualitaet=1`, `2` oder `3` erzwingt die jeweilige Stufe. Bei automatischer Auswahl zeichnet die Lagune vier Aufwärmbilder in Stufe 2. Dann misst sie fünf leicht versetzte Probebilder mit WebGPU-Timestamps. Die längste gemessene Zeit entscheidet. Bis 6 ms startet Stufe 3, über 12 ms Stufe 1, dazwischen Stufe 2. Fehlen verwertbare GPU-Timestamps, startet Stufe 2. Die Qualitätswahl wirkt auf den Renderer. Lagunenbelegung, Worker und Simulationsschritte verwenden dieselbe Konfiguration.

Im RX-Routenlauf funktionierten alle drei Adresswerte. Ohne Adresswert wählte der Browser Stufe 3. Das längste der fünf Probebilder lag bei 1,043 ms. [Routenlauf](messungen/bildhalt-3-rx-route-02/messung.json)

## RX 7900 XTX · Grafikkartenzeit und Speicher

Die Läufe fanden nacheinander in sichtbarem Chrome 158.0.8127.37 unter Windows-RDP statt. Die RX 7900 XTX meldete Geräte-ID `0x744c` und GPU-Timestamps. Netzbetrieb und Messsperre waren aktiv. Die protokollierte CPU-Fremdlast betrug 15,38–26,03 %. Pro Fall wurden 100 Bilder mit fester Kamera und 100 Bilder während der Kamerafahrt aufgezeichnet. Das 95. Perzentil ist der 95. Wert der aufsteigend geordneten Messreihe. Die höhere Messauflösung bleibt beim Verkleinern der sichtbaren Vorschau erhalten.

| Auflösung | Stufe | Fest p95 / max in ms | Fahrt p95 / max in ms | WDDM dediziert in MiB | Renderer in MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1920 × 1080 | 1 | 1,48 / 1,86 | 1,69 / 1,91 | 345,7 | 221,2 |
| 1920 × 1080 | 2 | 1,14 / 1,48 | 1,70 / 2,31 | 454,7 | 327,9 |
| 1920 × 1080 | 3 | 0,78 / 1,34 | 2,05 / 3,16 | 868,2 | 735,6 |
| 2560 × 1440 | 1 | 1,34 / 1,60 | 1,94 / 2,46 | 485,4 | 345,8 |
| 2560 × 1440 | 2 | 1,66 / 2,18 | 2,21 / 2,39 | 601,9 | 457,1 |
| 2560 × 1440 | 3 | 1,33 / 1,73 | 2,99 / 3,58 | 1.035,4 | 883,3 |
| 3840 × 2160 | 1 | 2,70 / 3,54 | 3,12 / 3,65 | 939,7 | 701,8 |
| 3840 × 2160 | 2 | 3,04 / 3,32 | 3,44 / 3,77 | 1.010,9 | 826,2 |
| 3840 × 2160 | 3 | 2,75 / 3,35 | 5,07 / 5,68 | 1.496,2 | 1.305,2 |

WDDM gibt den größeren der zwei Messwerte für den dedizierten Speicher des Chrome-GPU-Prozesses an. Renderer zählt die angelegten Texturen und Puffer. In 4K kostet das volle Nahlicht bei Fahrt 2,51 ms p95. Die GPU-Zeit des ganzen Bilds beträgt in dieser Stufe 5,07 ms p95. Alle 32 Prüfsummen von Engine-Quellen, Pflanzendaten und WASM-Artefakten stimmen mit dem wiederhergestellten Endstand überein. [Rohdaten und Einzelpässe](messungen/bildhalt-3-rx-final-02/messung.json)

## Wasserkante am Endstand

Bei 2560 × 1440 sprang an der gegenüberliegenden Sandbank **keines von 22.707 Pixeln** zwischen trocken und Wasser. Am nahen Ufer waren es **0 von 9.154 Pixeln**. Abseits der Wasserhöhe fand der Test in beiden Bereichen ebenfalls null abweichende Deckungsentscheidungen. Die zwei Kameraposen liegen rund 3 cm auseinander und verwenden dieselbe Wasserphase. [Rohdaten](wasser/halt3-ufer-rx-chrome-final-02/ufer.json) · [Farbstreifen](wasser/halt3-ufer-rx-chrome-final-02/farbbild.png) · [Sichtbarkeitsmaske](wasser/halt3-ufer-rx-chrome-final-02/sichtbarkeit.png)

## Kernmessung am Tischrechner

Der Lagunen-Worker mit dem unveränderten SIMD-WASM lief unter Chrome auf dem Ryzen 9 7950X3D in Windows-RDP. Der reguläre Kugelbefehl entfernte in Schritt 45 insgesamt 5.424 Zellen und änderte acht Blöcke. Dieser Explosionsschritt dauerte am Endstand 6,1 ms.

| Lauf mit je 300 Schritten | CPU-Fremdlast | Kern p95 / max in ms | Schritte über 16,7 ms |
| --- | ---: | ---: | ---: |
| Vorrender-Stand | 13,47–19,91 % | 10,2 / 14,9 | 0 |
| Gelände mit tiefen Einschnitten · sichtbares Chrome | 10,75–25,97 % | 10,9 / 18,7 | 2 |
| Endstand mit flachen Terrassen · sichtbares Chrome | 13,59–19,56 % | 10,1 / 23,5 | 3 |

Die Spitzen traten nach dem Explosionsschritt beim Simulieren und Freigeben der Bruchstücke auf. In Schritt 55 entfielen von 23,5 ms insgesamt 19,4 ms auf Physik, 3,0 ms auf die Rapier-Übergabe und 0,9 ms auf Körperbildung. In Schritt 49 waren es 18,5 ms, darunter 10,7 ms Physik, 4,1 ms Zusammenhangssuche und 2,8 ms Rapier-Übergabe. In Schritt 81 waren es 17,2 ms, darunter 11,4 ms Physik und 5,5 ms Rapier-Übergabe. Die Zeit um den Worker-Aufruf `world.step()` ergibt ebenfalls 10,1 ms p95 und 23,5 ms Maximum.

Die Läufe fanden auf Freigabe unter Systemlast statt. `vmmemWSL` war der größte Fremdprozess. Für die Bedingung unter 10 % steht der Nachweis aus. Die Laptopwerte von 26 und 42 ms lagen über den hier gemessenen Spitzen. [Kern am Endstand](messungen/rx-kern-bildhalt-3-02/messung.json) · [Lauf mit Einschnitten](messungen/rx-kern-chrome-final-01/messung.json) · [Vorrender-Stand](messungen/rx-kern-unter-last-02/messung.json) · [Vorprüfung bei 16,41 %](messungen/rx-kern-01/messung.json) · [Erster Versuch ohne ausgelöste Explosion](messungen/rx-kern-unter-last-01/messung.json)

## Laptop nachmessen

Die Befehle aus `apps/weltraum-browser` in PowerShell ausführen. `$lock` auf die gemeinsame Messsperre des Laptops setzen. Jeder Lauf benötigt einen neuen Namen. Die Tests starten sichtbare Chrome-Fenster und prüfen Geräte-ID, Adaptername und Hardware-Rendering.

```powershell
$lock = 'C:\IFI_SourceCode\Temp\WeltraumSpiel\.hestia-engine-v2-2.1-measure.lock'
node tests/engine-v2/halt3.mjs rtx halt3-rtx-01 gpu --lock $lock
node tests/engine-v2/shore-depth.mjs rtx halt3-ufer-rtx-01
node tests/engine-v2/halt3.mjs arc halt3-arc-01 gpu --lock $lock
node tests/engine-v2/shore-depth.mjs arc halt3-ufer-arc-01
```

Der GPU-Lauf schreibt Zeiten, Speicher und sechs Bilder unter `docs/hestia/engine-v2/phase-3/3.1/messungen`. Der Ufertest schreibt Sichtbarkeitsmasken und Wechselzahlen unter `wasser`. Der optionale Modus `route` prüft die Adresswahl und Automatik. Für einen Kernlauf bei ruhigem Rechner `node tests/engine-v2/halt3.mjs rx halt3-kern-ruhig-01 core --lock $lock` verwenden.

## Technische Prüfungen

`node tests/engine-v2/lagune-hoehen.mjs`, der Modelltest `npm run test -- tests/unit/lagoon-plants.test.ts` und die gezielte Typprüfung von Engine V2 und Lagunentests liefen erfolgreich. Die projektweite Typprüfung meldet Rapier-Export- und Typfehler im Hestia-Prototyp und dessen Tests. Die sichtbaren Chrome-Läufe prüfen den tatsächlichen WebGPU-Pfad der Lagune.

## Dokumentierter Zwischenstand `5db7a3e`

### Wasserkante

Der Wasserpass vergleicht den vorzeichenbehafteten Höhenabstand zur Wasserfläche. Bei Gleichstand innerhalb von 0,1 mm deckt die opake Fläche. Die Wasserhöhe bleibt bei 3 m. Die Richtung des Strahls bestimmt die Kameraseite für denselben Test ober- und unterhalb der Wasserfläche.

Der Test rendert mit der Lagunen-Engine bei 2560 × 1440, Seed 17845293 und eingefrorener Wasserphase. Die beiden Posen entsprechen den V3c-Kameraframes 64 und 65, rund 3 cm auseinander. Die Sichtbarkeitsmaske zeichnet die Entscheidungen des eingebauten Shaders auf. Der geforderte Grenzwert ist null Wechsel in beiden Uferbereichen. Zusätzlich prüft der Test, dass tieferer Grund sichtbar bleibt und sich keine Sichtbarkeitsentscheidung abseits der Wasserhöhe ändert.

| Adapter und Stand | Sandbank gegenüber | Nahes Ufer | Nachweis |
| --- | ---: | ---: | --- |
| RX 7900 XTX · Bildhalt 2 | 12.294 / 24.355 | 3.100 / 6.680 | [Fehler reproduziert](wasser/halt3-ufer-rx-vorher/ufer.json) |
| RX 7900 XTX · Höhenvergleich mit V4.1-Pflanzen | 0 / 24.355 | 0 / 6.680 | [Rohdaten](wasser/halt3-ufer-rx-v41/ufer.json) · [Farbbild](wasser/halt3-ufer-rx-v41/farbbild.png) · [Maske](wasser/halt3-ufer-rx-v41/sichtbarkeit.png) |
| RTX PRO 500 | offen | offen | Auf dem Tischrechner kein RTX-Adapter verfügbar |
| Arc Pro 140T | offen | offen | Auf dem Tischrechner kein Arc-Adapter verfügbar |

Die Zahlen sind Wechsel je Sandpixel auf Wasserhöhe, das in beiden Bildern erfasst wurde. Der RX-Lauf mit den V4.1-Pflanzen fand in beiden Bereichen null geänderte Sichtbarkeitsentscheidungen abseits der Wasserhöhe. Das [Standardbild der Startkamera](wasser/halt3-ufer-rx-v41/lagune.png) und die G-Puffer-Sichtprobe gehören zum selben Browserlauf.

### V4.1-Pflanzen

Die vier geprüften Nachtrag-ZIPs sind im Quellordner `Hestia_Pflanzen_Wind_V4` zusammengeführt. Er enthält 16 statische Modelle und die vier Windfolgen. Der Lagunenstand für Bildhalt 3 verwendet die statischen Vorlagen. Der Import hängt die neuen aktiven Modelle an den bytegeprüften Geometriepuffer aus Bildhalt 2 an.

Die beiden Standortklassen wählen ausgewachsene Bäume und anatomisch eigenständige Jungbäume. Jede der 723 Bauminstanzen hat in beiden LOD-Profilen Skalierung 1. Die 6,25-cm-Zellkanten, Achsentausch und Bodenanker kommen aus den VOX-Quellen. Die Oberflächen der Nahstufe aller acht neuen aktiven Modelle wurden vollständig mit den belegten Originalzellen und deren Farben verglichen.

| Neue Vorlage | Native Höhe | Sichtbare Instanzen auf der RX |
| --- | ---: | ---: |
| P01_v04 | 2,75 m | 7 |
| P02_v04 | 3,75 m | 6 |
| P03_v04 | 2,9375 m | 1 |
| P16_v08 | 3,1875 m | 5 |
| P18_v04 | 3,3125 m | 4 |
| P19_v04 | 3,1875 m | 1 |
| P16_v06 | 8,375 m | 6 |
| P16_v07 | 8,50 m | 4 |

Die beiden dichteren P16-Kronen übernehmen die ausgewachsenen P16-Standorte. Die Auswahl ist vom Standort bestimmt. Die acht zusätzlichen Kronen von P05, P20, P22 und P24 liegen im Quellordner. Diese vier Vorlagen kommen in der aktuellen Lagunenszene nicht vor.

### Reproduktion des Zwischenstands

Aus dem Repository-Ordner. Der Import prüft den Katalog-Hash und den Byte-Präfix von Bildhalt 2.

```powershell
python -B tools/extend_lagoon_plant_models.py ../Hestia_Pflanzen_Wind_V4
```

Aus `apps/weltraum-browser` die Geräte nacheinander prüfen. Der Test prüft PCI-Geräte-ID, Adaptername und Hardware-Rendering und legt Bilder und Rohdaten jeweils in einem neuen Ordner unter `wasser/` ab.

```powershell
node tests/engine-v2/shore-depth.mjs rtx halt3-ufer-rtx-01
node tests/engine-v2/shore-depth.mjs arc halt3-ufer-arc-01
```
