# Farbvorgabe für die Lagune

Der Strand in 12463 ist cremefarben. Die Terrassen gehören zur selben warmen Farbfamilie, haben aber einen kräftigeren Ockerton. Die großen grünen Flächen im Bild sind Baumkronen, Sträucher und Pflanzen am Grund des Beckens. Zwischen ihnen bleibt der Fels sichtbar. 12461 zeigt mehr olivgrünes Laub, 12463 mehr blaugrüne Kronen. Beide Familien dürfen im selben Bestand vorkommen.

[Farbtafel mit 16 markierten Originalausschnitten](Farbtafel.png) · [Messkoordinaten und Farben als JSON](Farbproben.json) · [früherer und neuer Browserstand](Farbvergleich.jpg) · [Zielbild 12463 neben dem Browserbild](Vergleich-12463.jpg)

## Farbrollen aus beiden Vorlagen

Fable 5.2 High hat beide Originalbilder und den grünen Browserstand erneut untersucht. Die folgenden sRGB-Werte sind seine Richtwerte für das **fertige Bild**. Die Farbtafel daneben enthält die unabhängig nachgemessenen Kanalmediane einzelner kleiner Bildflächen. Ein Pixel im Schatten derselben Pflanze kann erheblich vom Mittelton der Farbrolle abweichen.

| Material | Licht | Mittelton | Schatten oder Übergang |
|---|---|---|---|
| Trockener Sand | `#FDF3C9` | `#F5E2AE` | `#7C6E5C` |
| Feuchter Sand | `#E8D89F` | `#DFD1A5` | Schmaler, etwas kühlerer Saum |
| Sandstein, Oberseite | `#E8CD92` | `#E0C48A` | `#7C6E5C` |
| Sandstein, Seite | `#FCDC92` | `#F4CE88` | `#947E51` bis `#62574D`, tiefe Fugen `#38383A` |
| Strauch, oliv | `#949A0E` | `#485304` | `#253101` |
| Strauch, blaugrün | `#769E7D` | `#497064` | `#22464D` |
| Baumkrone, oliv | `#859621` | `#53731F` | `#445A17` |
| Baumkrone, blaugrün | `#87CFC9` | `#437775` | `#285C6A` |
| Rinde | `#BA9645` | `#8B6E36` | `#64532B` |
| Wolken | `#F5FDFE` | `#E9F7FE` | `#B1D9FA` |
| Himmel | oben `#47A2F3` | mittig `#7DCCFD` | Horizont `#BDE7FD` |

Die Ferninsel darf im Dunst bis etwa `#63A1C8` verblauen, der Fernberg bis `#80C3EA`. Orange und Violett bleiben kleine Akzente einzelner Pflanzen. Moos sitzt fleckenweise auf bewachsenen Oberseiten. Fable schätzt seinen Flächenanteil dort auf höchstens 10–15 %. Die Konzeptbilder liefern dafür weder eine exakte Maske noch ein Maß für die Schichtdicke.

**Wasser.** Vom hellen Ufer ins offene Becken verläuft die Bildfarbe über `#C6E7CD`, `#A1DFC9`, `#83D4BE`, `#65C1B2`, `#3CA3A3` und `#2A878F` zu `#227795` oder `#32709D`. Dunkle Riffstellen unterbrechen den Verlauf. Die Tiefe in Metern lässt sich aus der Zeichnung nur schätzen. Die gemeinsame Wasserberechnung verwendet Tiefe, Absorption und Himmelsreflex. Die Lagune liefert ihre Materialfarben im Biomprofil.

## Nacharbeit an Gelände, Pflanzen und Licht

Die aktuelle Aufnahme zeigt den Stand mit gebrochenen Terrassen, einer achten Pflanzenvorlage, gegabelten Kronen, zusammenhängenden Riffgruppen und blaueren Fernbergen. Der [Vergleich mit den beiden früheren Bildern](Zielbild-und-Formen.jpg) und die [Nachmessung](NACHMESSUNG-FORMEN.md) gehören zur Übergabe. Das Original der Farbtafel stammt weiterhin aus 12463 und 12461.

## Erste Farbkorrektur bei gleicher Kamera

Startwert 17845293, RTX PRO 500, 1920 × 1080. Jeweils erstes Bild vor dem Eingriff. Für entsättigtes Oliv gelten Farbton 55–150°, Sättigung 0,12–0,42 und HSV-Helligkeit 0,22–0,60. Gezählt wurde in beiden Achsen jedes zweite Pixel. Diese Bildkennzahl schließt Pflanzen, Schatten und Boden ein und eignet sich nur für den Vergleich ähnlicher Ausschnitte.

| Bildbereich in Pixeln | Früher | Jetzt | Richtwert von Fable |
|---|---:|---:|---:|
| Hang rechts (1250,420 bis 1920,760) | 61,07 % | 0,32 % | ≤ 10 % |
| Mittelhügel (700,440 bis 1230,640) | 37,49 % | 1,33 % | ≤ 10 % |
| Insel links (0,380 bis 620,540) | 48,51 % | 6,15 % | ≤ 18 % |
| Ganzes Bild | 14,27 % | 1,48 % | ≤ 6 % |

In den beiden vollständigen Zielbildern ermittelte Fable 1,2 % (12463) und 5,3 % (12461). Die Differenz zwischen 0,32 % rechts und 6,15 % links ist erwünscht. Die Menge an Laub darf mit dem Standort wechseln.

| Bildstelle (linke obere Ecke, Quadrat) | Früher | Jetzt | Einordnung |
|---|---|---|---|
| Felsseite (1600,520), 12 px | `#4E5D3D` | `#B8985B` | Warm und klar vom Laub getrennt |
| Felskappe (1650,450), 12 px | `#657051` | `#C9A564` | Helligkeit erreicht, Verhältnis Rot/Blau 2,01 liegt über dem Ziel 1,45–1,75 |
| Sand (520,960), 12 px | `#FFDC7C` | `#F8E3A9` | Liegt nahe an der gemessenen Referenz `#F8E3AE` |
| Wasser (300,650), 16 px | `#358D91` | `#4093AC` | Blau liegt 25 Stufen über Grün, Ziel ≥ 24 |
| Himmel (960,220), 16 px | `#7AB7F0` | `#79C9FC` | Grün erreicht 201, Ziel ≥ 195 |
| Wolke (900,120), 10 px | `#B6CBE6` | `#CDE9FB` | Heller als der gewünschte Wolkenschatten, Blau minus Rot 46 statt ≥ 69 |
| Berg (680,320), 16 px | `#618590` | `#8FB4BF` | Heller, aber noch grau. Blau minus Grün beträgt 11 statt ≥ 32 |
| Kronenseite (1290,300), 10 px | `#114C23` | `#3B5511` | Oliv bei 83° Farbton und 0,33 Helligkeit |

Die 5 × 5-Pixel-Mediane am Ufer wechseln von Sand bei (560,960) über `#DFF5D7` bei (610,935) und `#85BFAB` bei (635,922) zu `#59A9A9` bei (710,885). Der Grund bleibt sichtbar. Im Vergleich mit 12463 fehlen die unregelmäßig aufgebrochenen Terrassen, tiefen Schlagschatten, feiner verzweigten Kronen und der Wechsel zwischen hellen Sandflächen und dunklen Riffgruppen. Die nächste Formkorrektur betrifft Gelände und Pflanzenvorlagen. Ein globaler Grün- oder Sättigungsregler würde auch die bereits passenden Flächen verschieben.

## Grenze zwischen Biom und Renderer

Die Lagune definiert Sand-, Fels-, Wasser-, Laub- und Himmelsfarben sowie die Licht- und Dunstparameter in `biomeAppearance.ts`. Neigung, lokale Pflanzenbedeckung, Wassertiefe und Lichteinfall bestimmen die Mischung. Andere Biome können ihre eigenen Farben und Vorlagen einsetzen. Die Bildziele oben gelten ausschließlich für die Lagune mit dieser Kamera. Die Übertragbarkeit auf ein zweites Biom ist noch offen.
