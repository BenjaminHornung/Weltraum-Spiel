# Bildvorlage Wüstenebene

Das gelieferte Konzeptbild ist die Übersicht `biome_overview.webp` (1536 × 1024). Der zugehörige Wüstenausschnitt `crop.png` (736 × 366) verwendet das halboffene Pixelrechteck (18, 101) bis (754, 467). Kamera, Beleuchtung und Tonwertkurve dieses Bilds sind unbekannt.

Die folgenden Dateien stammen bytegleich aus `Hestia_Biome_00_Code_Bericht.zip` (SHA-256 `308f2b6f853367f8aefb62902405fbc0b62229ed79f370792995876f30c4ed0b`). Alle Eintragspfade beginnen mit `hestia_biomes/`. Die Dateinamen im Ziel entsprechen dem jeweiligen letzten Pfadteil.

| Eintrag im Archiv nach dem Präfix | SHA-256 |
|---|---|
| references/biome_overview.webp | b647a89c72a13bcd201cebca884589638a6dbe560af291016b80a7da13a0cfd3 |
| generated/reference/desert/crop.png | 1d568c0abbdb8053d6c6ea1fb87547289d646fd5230e6e50392a1d299643eba9 |
| generated/reference/desert/labels.png | 4012fdb72cbcfe16a5098ea22fb66fee95d7b64c3067e322d41596336c972006 |
| generated/reference/desert/metrics.json | e9c8d144e67b89a490b10181f408cdb326b01f8f53928433e4b31df91307e29a |
| generated/reference/desert/mask_provenance.json | fca5450a455a1fa47fab3a1136804adb64d09ed9ea9b5b74028e5f3484b54be4 |
| generated/reference/measurement_rules.json | 602d0d4a3a7f911fc33e9af42e7dd6f89f5210b21d5ddb38d4cab952e234b44e |

## Vergleichsbild und Kameras der Lieferung

`Hestia_Biome_01_Wuestenebene.zip` (SHA-256 `6e288c228910b3b3b7678b7f55e85d46b9b33274d4ade26d93a008b0ba2c5548`) enthält unter `hestia_biomes/generated/desert/previews/` drei generierte Cycles-Ansichten. `scene.png` ist Patch 2 (SHA-256 `13df59529678772c13c96f1c6fc2003cb6dfcf037bf1c2466aa179bb56cfe110`). Die Gegenüberstellung in `reference_comparison.png` stellt dieses Rendering neben das Konzept. Auf der gelieferten 480-Pixel-Skala erfüllt die Vorschau eines der vier vorgeschlagenen numerischen Vergleichsbänder.

Alle drei Vorschaukameras haben 25 mm Brennweite, 1152 × 768 Bildpunkte und die Blickrichtung (27, −19, 85) vor Normierung. Angaben in Metern auf den Engine-Achsen X rechts, Y oben, Z vorwärts.

| Quelle im Vorschauverzeichnis | Auge | Ziel |
|---|---|---|
| patch_01_meta.json | (394, 88, 418) | (421, 69, 503) |
| meta.json | (458, 88, 418) | (485, 69, 503) |
| patch_03_meta.json | (522, 88, 418) | (549, 69, 503) |

`environment.json` unter `hestia_biomes/generated/desert/` kennzeichnet die Parameter als Annahmen. Seed 2101. Himmel und Dunst verwenden sRGB (121,184,218). Sonnenhöhe 48°, Azimut 135°, Richtung zur Sonne in Engine-Achsen (−0,473147, 0,743145, 0,473147), nach der Achsenzuordnung aus `hestia_biomes/render_blender.py`. Sonnenfarbe linear (1, 0,94, 0,82), Stärke 2,4, Winkeldurchmesser 0,53°, Umgebungsstärke 0,55. Dunsttransmission ist exp(−0,0015 × max(0, Entfernung in Metern − 80)).

Die vollständige Farbpalette steht in `hestia_biomes/generated/desert/materials.csv` des Wüstenarchivs. Sonnen-/Schatten-RGB für Fels sind (170,139,92)/(73,71,54), für Erdboden (169,137,78)/(73,70,46), für Sand (220,188,121)/(95,96,71) und für Geröll (153,121,78)/(66,62,46). Dies sind Materialparameter der Lieferung. Die Bildmessung unten umfasst mehr als ein Material und mehrere Beleuchtungszustände.

## Messung am Konzept

Die manuell und per HSV annotierte Graustufenmaske hat 11.062 Pixel Bodenstichprobe (ID 1), 21.886 Pflanzenpixel (ID 2), 165.114 unklassifizierte Landpixel (ID 6) und 71.314 ausgeschlossene Pixel (ID 0). Die drei übrigen IDs kommen nicht vor. Der sichtbare Pflanzenanteil ist 21.886 / 198.062 = 11,0501 %. Unsichere Landpixel gehören in diesen Nenner. Für Bodenfarbe und Textur werden ausschließlich Pixel der ID 1 ausgewertet.

Die gelieferten nativen Boden-RGB-Mittel des dunkelsten und hellsten Drittels sind gerundet (109,93,77) und (253,229,170). Die Lieferung sortiert nach ungerundeter codierter Luma und verwendet je 3687 Pixel. Der frühere Projektvergleich gruppiert dagegen in gerundete Luma-Klassen und teilt die Grenzklasse anteilig. Bei präzisen Farbvergleichen ist auf beiden Bildern derselbe Auswerter erforderlich.

Die Projektfunktion `groundLuminanceDifference` aus `tests/engine-v2/bodenfarben.mjs` ergibt frisch aus `crop.png` und `labels.png` bei 960 × 477 und 17.479 gültigen Ursprüngen horizontal 0,01978313, vertikal 0,02737854 und als Summe 0,04716167 (bilinear). Die Nearest-Summe ist 0,05357506. Die mitgelieferten 9,05731 auf 736 × 366 folgen einer eigenen Vorschrift mit Luma 0–255 und einem Mittel über einzelne Nachbarpaare.
