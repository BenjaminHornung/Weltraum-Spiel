# Dritter Bildhalt · Wasserkante und V4.1-Pflanzen

Basis ist [Bildhalt 2](HALT-2.md) auf `73d0419f`. Dieser Zwischenstand dokumentiert den Wasser-Nachtrag zu Schritt 6 und die statische Pflanzenauswahl aus V4.1. Die GPU-Abnahme auf RTX PRO 500 und Arc Pro 140T ist offen.

## Wasserkante

Der Wasserpass vergleicht den vorzeichenbehafteten Höhenabstand zur Wasserfläche. Bei Gleichstand innerhalb von 0,1 mm deckt die opake Fläche. Die Wasserhöhe bleibt bei 3 m. Die Richtung des Strahls bestimmt die Kameraseite für denselben Test ober- und unterhalb der Wasserfläche.

Der Test rendert mit der Lagunen-Engine bei 2560 × 1440, Seed 17845293 und eingefrorener Wasserphase. Die beiden Posen entsprechen den V3c-Kameraframes 64 und 65, rund 3 cm auseinander. Die Sichtbarkeitsmaske zeichnet die Entscheidungen des eingebauten Shaders auf. Der geforderte Grenzwert ist null Wechsel in beiden Uferbereichen. Zusätzlich prüft der Test, dass tieferer Grund sichtbar bleibt und sich keine Sichtbarkeitsentscheidung abseits der Wasserhöhe ändert.

| Adapter und Stand | Sandbank gegenüber | Nahes Ufer | Nachweis |
| --- | ---: | ---: | --- |
| RX 7900 XTX · Bildhalt 2 | 12.294 / 24.355 | 3.100 / 6.680 | [Fehler reproduziert](wasser/halt3-ufer-rx-vorher/ufer.json) |
| RX 7900 XTX · Höhenvergleich mit V4.1-Pflanzen | 0 / 24.355 | 0 / 6.680 | [Rohdaten](wasser/halt3-ufer-rx-v41/ufer.json) · [Farbbild](wasser/halt3-ufer-rx-v41/farbbild.png) · [Maske](wasser/halt3-ufer-rx-v41/sichtbarkeit.png) |
| RTX PRO 500 | offen | offen | Auf dem Tischrechner kein RTX-Adapter verfügbar |
| Arc Pro 140T | offen | offen | Auf dem Tischrechner kein Arc-Adapter verfügbar |

Die Zahlen sind Wechsel je Sandpixel auf Wasserhöhe, das in beiden Bildern erfasst wurde. Der RX-Lauf mit den V4.1-Pflanzen fand in beiden Bereichen null geänderte Sichtbarkeitsentscheidungen abseits der Wasserhöhe. Das [Standardbild der Startkamera](wasser/halt3-ufer-rx-v41/lagune.png) und die G-Puffer-Sichtprobe gehören zum selben Browserlauf.

## V4.1-Pflanzen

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

## Reproduktion

Aus dem Repository-Ordner. Der Import prüft den Katalog-Hash und den Byte-Präfix von Bildhalt 2.

```powershell
python -B tools/extend_lagoon_plant_models.py ../Hestia_Pflanzen_Wind_V4
```

Aus `apps/weltraum-browser` die Geräte nacheinander prüfen. Der Test prüft PCI-Geräte-ID, Adaptername und Hardware-Rendering und legt Bilder und Rohdaten jeweils in einem neuen Ordner unter `wasser/` ab.

```powershell
node tests/engine-v2/shore-depth.mjs rtx halt3-ufer-rtx-01
node tests/engine-v2/shore-depth.mjs arc halt3-ufer-arc-01
```
