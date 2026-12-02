# Bildpaket 1 · Vergleich mit direktem Referenzlicht

Der Browserfehler gegen Direkt-512 sinkt insgesamt um **3,406 RGB8-Stufen**, steigt aber im Vollschatten um **2,837**. Das [Sollbild](sollbild-direkt-512.png) aus dem linearen `direct_512spp.pfm` ist in allen 2.764.800 RGB8-Kanalwerten identisch mit dem gelieferten Direkt-PNG. [Schattenmaske](schattenmaske.png) und [Klassen](klassen.png) stammen aus der Geometrie derselben Szene. [Messwerte und größte Pixelfehler](werte.json)

## Kamera und Ausgabe

- 1.280 × 720, XYZ in Metern mit Y oben. Lokale Kamera (30, 36, 8), Ziel (32, 3, 33), Up (0, 1, 0). Welttranslation (476, 0, 464) ergibt Weltkamera (506, 36, 472) und Weltziel (508, 3, 497). Sichtfeld 28° vertikal und 47,8106102781238° horizontal. Symmetrische Perspektive ohne festen Off-Axis-Versatz. [Originaldaten](kamera.json)
- Die Originalpfade berechnen `normalize(forward + (2u−1)·tan(14°)·(16/9)·right + (1−2v)·tan(14°)·up)`. Zwei SplitMix64-Ausgaben ab Seed 20261201 liefern je Pixel `y*1280+x` und 0-basiertem Sample die Offsets in [0,1). `u=(x+jitterX)/1280` und `v=(y+jitterY)/720` mit y=0 oben. Ein einzelner Rasterstrahl durch die Mitte bildet den Subpixel-Jitter der Referenz an Kanten nur näherungsweise ab.
- Lineares RGB je Kanal mit `2**(-0.5)` belichten. Für den belichteten Wert x gilt `t = clamp(x*(2.51*x+0.03)/(x*(2.43*x+0.59)+0.14), 0, 1)`. IEC-sRGB liefert `12.92*t` bis t=0,0031308, darüber `1.055*t**(1/2.4)-0.055`. RGB8 entsteht durch `floor(255*sRGB+0.5)`. Das PFM bleibt linear und speichert die Bildzeilen von unten nach oben.
- Die Sonne steht bei normiert (−0,65275257742, 0,73978625441, 0,163188144355), mit 0,266° Winkelradius und normaler RGB-Bestrahlungsstärke (3,8, 3,55, 3,05). Himmelsstrahlung bei positiver Strahl-Y-Komponente interpoliert zwischen Horizont (0,26, 0,34, 0,45) und Zenit (0,12, 0,24, 0,45). Die untere Halbkugel ist schwarz.

## Maske und Kennzahl

Ein Kamerastrahl durch die Pixelmitte muss eine Nicht-Wasser-Fläche mit möglicher diffuser Sonnenantwort treffen. Wie im Original richtet sich die Flächennormale zur Kameraseite, auch beim Treffer auf die Rückseite eines Dreiecks. Der Strahl zum Sonnenzentrum muss oberhalb der Tangente liegen (`N·S > 0`). Der Ursprungsversatz von 0,15 mm verhindert den erneut gemessenen Startflächentreffer. Andere Flächen desselben Objekts können die Sonne weiterhin verdecken.

Vollschatten bedeutet RGB-Sonnentransmission gleich null nach der originalen Sichtbarkeitsabfrage. Opake Flächen und Wasser blockieren, Laubgrenzen multiplizieren den Durchlass mit der getönten Transmission. Teilabschattung erfasst verbleibenden Durchlass durch Laub. Vollschatten umfasst **153.222 Pixel (16,63 %)** und Teilabschattung **142.749 Pixel (15,49 %)**. Gemeinsam sind es **295.971 Pixel (32,11 %)**. Die Maske verwendet das Sonnenzentrum. Penumbra und Subpixelmischung des HDR-Pfadbilds sind darin nicht integriert. Der historische Stand nennt 34 % ohne dokumentiertes Maskenkriterium. Der historische Wert und die hier gemessenen Klassen sind deshalb methodisch nicht direkt vergleichbar.

MAE ist der Mittelwert der absoluten RGB-Kanalabweichungen je Pixel, in RGB8-Stufen für PNG-Aufnahmen. Für Vorher und Nachher gilt dasselbe Direkt-Sollbild und dieselbe Maske. Zusätzlich zum Vollschatten wird die Vereinigung mit Teilabschattung ausgewertet. Das Skript protokolliert je fünf größte Pixelfehler insgesamt und im Vollschatten mit Koordinate, Klasse, Ist- und Soll-RGB.

## Ergebnisse

| Prüfbeleg | Ganz | Vollschatten | Voll- und Teilabschattung |
|---|---:|---:|---:|
| Archivkontrolle, Mehrpfad-512 gegen Direkt-512, sRGB vor Quantisierung in Stufen von 255 | 7,696 | 7,431 | 5,713 |
| Browser Vorher gegen Direkt-512 | 101,234 | 116,183 | 113,343 |
| Browser Nachher gegen Direkt-512 | 97,828 | 119,020 | 115,868 |
| Nachher minus Vorher | −3,406 | +2,837 | +2,525 |

Beide PNGs stammen von derselben AMD Radeon RX 7900 XTX mit 1.280 × 720, identischer Referenzkamerapose, Browser-Qualität 2 und fester Wasserzeit 12. Die Browser-Sichtbarkeitsmasken sind pixel- und byteidentisch. Sie markieren 292.724 Terrain- und 68.533 Pflanzenpixel vor der Wasserüberlagerung. Der Fehler in der sonnenbeschienenen Sollklasse sinkt von 67,051 auf 55,415. [Vorher](../messung/vorher/lagune-referenz.png) · [Nachher](../messung/nachher/lagune-referenz.png) · [Browser-Maske](../messung/nachher/lagune-referenz-maske.png)

| Abweichung | Pixel (x, y) | RGB8 und belegter Befund |
|---|---|---|
| Größter Fehler Vorher, 244,667 | (820, 0) | 255/255/226 gegen 0/1/1. Das helle Browserterrain ist in zwei Kanälen gesättigt. Im Soll liegt die Fläche vom Sonnenzentrum aus unterhalb der Tangente. |
| Größter Fehler Nachher, 240,667 | (1146, 706) | 6/36/1 gegen 255/255/255. Die Browserprobe markiert Pflanzengeometrie, die CPU-Referenz trifft Wasser. Das lineare Soll von 71,960/55,734/29,840 sättigt alle drei Anzeigekanäle. Dieser Unterschied betrifft Geometrie und Wassertransport. |
| Größter Fehler im Vollschatten, 238,000 → 206,000 | (462, 577) | 255/255/226 → 228/219/193 gegen 9/7/6. Browserterrain bleibt deutlich heller als der vollständig abgeschattete Sollpixel. |
| Größte Pixeländerungen im Fehler, −73,333 / +69,333 | (191, 712) / (167, 710) | Beide Browserpixel gehören zur Pflanzenklasse. Der erste wird heller und nähert sich dem besonnten Soll. Der zweite wird heller und entfernt sich vom abgeschatteten Soll. |

Die Archivkontrolle zeigt in linearem HDR die größte Abweichung bei (953, 58) mit einer RGB-MAE von 122,772. Zwei der nächstgrößten Ausreißer liegen an sichtbarem Wasser bei (46, 709) und (1172, 692). Der Originalbericht belegt für solche Ausreißer seltene Sonnenpfade über Wasser einschließlich anschließender Rückstrahlung. Die Klassifikation der Pixelmitte identifiziert keinen einzelnen Transportpfad. Die Archivkontrolle beziffert den Unterschied zwischen zwei archivierten Integratormodi.

## Abweichungen zur Browser-Lagune

Der CPU-Aufbau verwendet den endlichen 64-m-Ausschnitt der Revision 2 aus `lagoon_64m.hvxpack` und 128 eigens platzierte Instanzen aus 23 Pflanzenmodellen. Die Browser-Basis `a78e2053` erzeugt Gelände und Pflanzenpositionen aus Seed 17845293 und dem Lagunenprofil. Die Quellgeometrie, Pflanzenpositionen und Materialzuordnung sind verschieden. Der Browser behält im Versuch seine Lagunensonne aus (0,52, 0,76, −0,39), eigene Himmels- und Umgebungsfarben und getöntes Wasser mit Fresnel-Näherung und Alpha-Mischung. Die CPU-Referenz modelliert glatte brechende Wassergrenzen mit IOR 1,333 und Beer-Transmission pro Meter von (0,88, 0,96, 0,985). Der Pixelvergleich umfasst diese Unterschiede. Er isoliert weder den Fehlereinfluss einzelner Lichtterme noch den Beitrag der Tonkurve allein. [Browser-Ortsdaten](../../../../../../apps/weltraum-browser/src/engine-v2/terrains/sites.json) · [Pflanzenplatzierung](../../../../../../apps/weltraum-browser/src/engine-v2/lagoonPlants.ts) · [Wassershader](../../../../../../apps/weltraum-browser/src/engine-v2/lagoonShaders.ts) · [Aufnahmeskript](../messung/aufnahme.mjs)

## Reproduktion

Im Verzeichnis `E:/DEV/Weltraum-Spiel` mit Python, NumPy und Pillow ausführen. Für einen Neubau der geometrischen Klassen zusätzlich eine x64 Developer Shell mit `cl` verwenden und `--maske-neu` ergänzen. Das temporäre CPU-Hilfsprogramm nutzt den originalen Double-BVH-Fallback für opake Flächen und Laub sowie die analytischen Wasserflächen des Originalcodes. Der Analyseaufruf ohne `--maske-neu` verwendet das mitgelieferte Klassenbild.

```powershell
$basis = 'Bild-1/docs/hestia/engine-v2/phase-4/bild-1'
python "$basis/referenz/auswerten.py" --repo Paket-3-2-3-3
python "$basis/referenz/auswerten.py" --repo Paket-3-2-3-3 `
  --vorher "$basis/messung/vorher/lagune-referenz.png" `
  --nachher "$basis/messung/nachher/lagune-referenz.png"
```

CPU-Rekonstruktion **PASS** mit Python 3.11, NumPy 1.26.4, Pillow 11.1.0 und MSVC 14.44. Ein vollständiger Wiederholungslauf erzeugte Klassen, Maske, Sollbild und Kamera byteidentisch. Das Skript prüft den Szenenhash, zwei belegte Schatten-/Sonnenklassen und die exakte Übereinstimmung des erzeugten Direkt-Sollbilds mit dem Archiv-PNG. Browser-A/B-Auswertung **PASS** für beide RX-Aufnahmen. [Vorher-Protokoll](../messung/vorher/messung.json) · [Nachher-Protokoll](../messung/nachher/messung.json)

Quellen sind `Hestia_Bilder_und_Bericht.zip`, `Hestia_Quellen_und_Szene.zip` und `Hestia_HDR_Direkt_und_512.zip` auf `origin/research/hestia-reports-2026-12-01` bei `868c3ae24e985b3bfb52f34a26532d2589b4248c`. Entscheidend sind `render_work_v2/direct.cfg`, `render_code/hestia_pt_v2.cpp:55,81,252,265,308,314` und `deliver_code/export_results.py:65`. Die historischen 34 % stehen in `STAND.md:601` auf `a98b12c1`.
