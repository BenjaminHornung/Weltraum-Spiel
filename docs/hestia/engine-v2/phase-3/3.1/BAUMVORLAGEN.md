# Baumvorlagen für die Lagune

Die Lagune verwendet sechs Baumformen, eine Ranke an zwei Kronen und drei Akzentpflanzen aus den bereitgestellten VOX-Archiven. Die Referenzen 12463 und „Voxel-Lagune im warmen Abendlicht-3.png“ geben Kronenformen und die Mischung aus gelbgrünen, grünen und türkisen Gruppen vor. Orange und Violett bleiben auf einzelne Akzentpflanzen begrenzt.

| Vorlage | Form oder Farbakzent | Originalhöhe | Quads bei 6,25 / 25 / 50 / 100 cm |
| --- | --- | ---: | ---: |
| P01_v02 | Gelbgrüner Schirmbaum mit Kronenranke | 8,8125 m | 3.016 / 1.471 / 429 / 141 |
| P02_v03 | Gestufte Kronen, fünf Brettwurzeln, Kronenranke | 10,6875 m | 4.796 / 2.244 / 735 / 235 |
| P03_v02 | Türkisgrüne Krone mit sieben Stelzwurzeln | 7,5 m | 3.365 / 1.563 / 511 / 163 |
| P16_v02 | Windschiefer Küstenbaum | 6,625 m | 1.952 / 648 / 219 / 74 |
| P18_v01 | Mehrstämmige Palme mit gefiederten Wedeln | 8,0625 m | 34.736 / 2.885 / 547 / 107 |
| P19_v01 | Türkiser Uferbaum mit hängenden Blattsträngen | 7,75 m | 35.627 / 3.700 / 856 / 164 |
| P10_v01 | Türkises Röhricht mit orangefarbenen Ähren | 4,125 m | 2.599 / 331 / 36 |
| P09_v01 | Türkise Spiralform | 5,1875 m | 3.398 / 330 / 57 |
| P12_v01 | Violetter Ährenbusch | 1,75 m | 2.278 / 199 / 42 |

## Raster, Anker und Details

Der Import liest die vollständigen Modelle. Aus einer VOX-Koordinate `(x,y,z)` wird `(x,z,y)` mit Y nach oben. Die Kantenlänge einer Exportzelle beträgt 0,0625 m. Die Originale bilden das gröbere 0,125-m-Holzraster durch vollständig gefüllte 2×2×2-Blöcke im selben Exportgitter ab.

Lokale Eckpunkte entstehen aus `(Exportkoordinate - Manifestanker) × 0,0625 m`. Der Anker folgt damit auch bei einer Drehung dem vorhandenen Pflanzenstandort. Alle neun platzierten Modelle haben einen Bodenanker. P14_v03 hat einen oberen Anker. Der Import übernimmt daraus die zusammenhängende Kette mit 367 Zellen und verschiebt ihre obersten Zellen genau unter die belegte Kronenunterseite. Bei P01 und P02 berühren jeweils vier Zellen die Krone flächig. Die Manifestdatei nennt die genauen Koordinaten. P33, P34, P35 und P44 gehören wegen ihrer anderen Verankerungen nicht zu diesem Bestand.

Der Compiler erzeugt ausschließlich freie Außenflächen und fasst benachbarte Flächen je Orientierung, Ebene und Farbe zu Rechtecken zusammen. Die Nahstufe enthält alle belegten Originalzellen in der Oberflächenberechnung. In gröberen Stufen bleibt Holz erhalten. Laub braucht mindestens 14 Prozent Belegung der gröberen Zelle. Die meisten Farbvoxel bestimmen ihre Farbe. Bei Baumformen entfernt der Compiler isolierte Laubreste. Die vorhandenen holzigen Teile müssen mit der Basis verbunden bleiben.

Höhe über der Wasserlinie und Startwert bestimmen die Baumform. Uferstandorte gewichten Stelzwurzeln und hängendes Laub stärker. Auf schmalen, niedrigen Felsbänken mit mehr als einem Meter Höhenverlust im Wurzelbereich wächst ein Strauch. Die beiden Größenklassen der Baumstandorte verwenden die Faktoren 0,92 und 0,67. Jeder VOX-Bodenanker liegt auf der Geländeoberfläche. Röhricht, Spiralfarn und Ährenbusch belegen bisherige Krautstandorte mit den Maßstabsfaktoren 0,30, 0,24 und 0,46.

Die RTX wechselt die Baumstufe bei 44, 105 und 250 m Abstand zum Mittelpunkt des Simulationsausschnitts. Die Arc verwendet bis 46 m die 25-cm-Stufe, bis 120 m die 50-cm-Stufe und darüber die 1-m-Stufe. Auch Akzentpflanzen verwenden auf der Arc eine gröbere Stufe. Die entfernten kleinen Horste haben dort zwei gekreuzte dreieckige Blätter. Die Bildausgabe beider Karten erfolgt in 1920 × 1080.

Die neun Vorlagen teilen sich 29 belegte RGBA-Farben aus den Archiven. Die Lagune ergänzt damit ihre vorhandene Pflanzenpalette. `lagoonPlantModels.ts` expandiert jede verwendete Vorlagenstufe einmal in das vorhandene Instanzformat. Bild, statische Schatten und Sichtprobe greifen auf dieselben Vertexbuffer zu. Die Pflanzen-ID-Schicht führt die stabile Vorlagen-ID für Bäume mit.

## Reproduktion

Der Compiler prüft den Hash der Eingabearchive. Für einen entpackten Erweiterungskatalog prüft er stattdessen den Hash der Manifestdatei. Der SHA-256 jeder verwendeten VOX-Datei muss im Quellenmanifest und in `SHA256SUMS.txt` übereinstimmen. Der Compiler vergleicht zusätzlich die Belegung und die RGBA-Farben mit dem Quellenmanifest. Die erzeugte JSON-Datei führt Modellpfade, Einzelhashes, Anker, Farbrollen und Flächenzahlen auf. Sie enthält auch den SHA-256 der Binärdatei.

```powershell
& 'C:/IFI_SourceCode/Utils/Python/cpython-3.12.13-windows-x86_64-none/python.exe' -B -I tools/build_lagoon_plant_models.py `
  'C:/Users/hornung/Downloads/Hestia_Pflanzenmodelle_45_Varianten_2026-11-30.zip' `
  'C:/Users/hornung/Downloads/Hestia_Vegetation_Erweiterung_90_Modelle_2026-11-30.zip'
```

Als zweites Argument akzeptiert der Compiler auch `Hestia_Vegetation_Teil_1_Modelle.zip` oder den entpackten Ordner `Hestia_Vegetation_Erweiterung_2026-11-30`. Der gemeinsame Ordner enthält `Hestia_Vegetation_Erweiterung.json`, `SHA256SUMS.txt` und `models/`. Auch sein direkter Elternordner ist als Argument zulässig. Teil 2 enthält Übersichten und Vergleichstafeln. Für die Konvertierung genügt Teil 1.

Jedes Quad verwendet sieben Bytes. Die drei Koordinaten und beide Kantenlängen zählen in Einheiten von 0,0625 m. Die letzten Bytes speichern Flächenrichtung und Palette. Die Binärdatei umfasst 766.178 Byte. Ihr SHA-256 lautet `d859f5d6b71ad4691de664e4ce5f86379cb9b41f73c8d6ee4168af77e722d856`.

Gesamt-ZIP, Teil 1 und der daraus entpackte Katalog erzeugten bytegleiche JSON- und Binärdateien. Das gilt auch für den Aufruf mit dem Elternordner. Eine Testkopie mit geändertem VOX-Byte und entsprechend geänderter Prüfliste scheiterte am Modellhash im Manifest. Eine separate Prüfung hat die Quads der Nahstufe auf ihre Einzelvoxel zurückgeführt. Alle 361.892 freien Flächen einschließlich beider Ranken stimmen in Lage, Richtung und Farbe mit der VOX-Belegung überein.

Der Nachweis im Produktionsrenderer zählt die pixelwirksamen Exemplare getrennt nach Baumform. Standortzahl, GPU-Bildnachweis und Durchgangszeiten des endgültigen Geländes stehen in [HALT-2.md](HALT-2.md).
