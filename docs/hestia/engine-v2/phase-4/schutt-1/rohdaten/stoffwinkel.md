# Böschungswinkel für trockene Ablagerungen

Der Winkel beschreibt die freie Oberfläche einer losen, trockenen Schüttung gegen die Horizontale. Jeder belegbare Materialslot 1–14 erhält einen festen Winkel. Die Rückführungs- und Partikelpfade übernehmen die Material-ID des jeweiligen Voxels. Slot 0 repräsentiert Luft und hat keinen Winkel. Die folgenden Bruchstückformen beschreiben das Modell im losen Zustand. Lange Träger, ganze Platten und ganze Bretter gehören zu den einzeln simulierten Starrkörpern. Die Werte hängen von Form, Körnung und Messverfahren ab und gelten für die hier gewählten trockenen Modellschüttungen.

| ID | Material | Sollwinkel | Bruchstückform und Herleitung |
|---:|---|---:|---|
| 0 | `air` | – | Luft, keine Schüttung. |
| 1 | `stone` | 39° | Kantiger, kompakter Gesteinsbruch. 38,9° im Schüttversuch mit Granitbruch von durchschnittlich 20 mm Durchmesser, auf ganze Grad gerundet. [Wang et al., § 4.2](https://ira.lib.polyu.edu.hk/bitstream/10397/97354/1/Wang_Spherical-Harmonic-Based_Approach_Discrete.pdf#page=22) |
| 2 | `denseStone` | 39° | Modellwahl wie `stone`: kantige, kompakte Gesteinsbruchstücke. Die höhere Bruchfestigkeit des Ausgangsmaterials begründet bei gleicher loser Kornform keinen eigenen Winkel. [Gesteinsbruch im Schüttversuch](https://ira.lib.polyu.edu.hk/bitstream/10397/97354/1/Wang_Spherical-Harmonic-Based_Approach_Discrete.pdf#page=22) |
| 3 | `lightStone` | 32° | Modellwahl für kleinformatigen, mäßig verzahnenden Mineralbruch. Referenz ist Kalksteinsplitt 10–20 mm mit 32,39°. [Schüttversuch, Tabellen 7–8](https://www.mdpi.com/2076-3417/16/12/6160) |
| 4 | `lightFill` | 35° | Modellwahl als trockenes, sandreiches und ungebundenes mineralisches Füllgut. Verwendet dieselbe Referenz wie `sand`. [Quarzsand, Tabelle 3](https://www.mdpi.com/1996-1944/10/6/635) |
| 5 | `hallMasonry` | 36° | Modellwahl wie Ziegel: poröse, kantige Mauerwerksstücke mit kleinen Mörtelanteilen. Orientierung an der 36°-Schüttung mit dem höheren Mauerwerksanteil der beiden Mischproben. [Casale et al., Tabelle 2 und Abb. 6](https://iris.polito.it/retrieve/handle/11583/3001640/60d03e03-0af6-4df7-9e2d-e28284b40b99/1-s2.0-S2214391225001576-main_compressed.pdf#page=7) |
| 6 | `hallSupport` | 38° | Modellwahl wie Beton: gedrungene, raue mineralische Stützenbruchstücke mit Mörtel und freigelegter Gesteinskörnung. [Betonreiche Mischschüttung, Abb. 6](https://iris.polito.it/retrieve/handle/11583/3001640/60d03e03-0af6-4df7-9e2d-e28284b40b99/1-s2.0-S2214391225001576-main_compressed.pdf#page=7) |
| 7 | `hallFloor` | 38° | Modellwahl wie Beton: gebrochene Bodenplatte, im losen Anteil als kantige, mineralische Stücke mit Mörtel modelliert. [Betonreiche Mischschüttung, Abb. 6](https://iris.polito.it/retrieve/handle/11583/3001640/60d03e03-0af6-4df7-9e2d-e28284b40b99/1-s2.0-S2214391225001576-main_compressed.pdf#page=7) |
| 8 | `sand` | 35° | Trockener Quarzsand. 34,8° für die Schüttung mit 100 % Quarz und 0,5 mm Maximalkorn, auf ganze Grad gerundet. [Tabelle 3, Angle of Repose](https://www.mdpi.com/1996-1944/10/6/635) |
| 9 | `Beton` | 38° | Modellwahl für eckige Bruchstücke mit rauem Restmörtel und Gesteinskorn. Direkter Feldvergleich ist die grobe Mischschüttung mit rund 61 % betonhaltiger Fraktion und 38° an der Halde. [Casale et al., Tabelle 2 und Abb. 6](https://iris.polito.it/retrieve/handle/11583/3001640/60d03e03-0af6-4df7-9e2d-e28284b40b99/1-s2.0-S2214391225001576-main_compressed.pdf#page=7) |
| 10 | `Stahl` | 36° | Modellwahl für kurze gedrungene Metallstücke und abgetrennte Splitter. Vergleichswert 36,1° für kleine Stahlschrottstücke (etwa 2 × 5 mm), unterer Winkel als Näherung für die ruhende Schüttung. [Liu, Specht und Mellmann, Tabelle 1](https://doi.org/10.1016/j.powtec.2005.04.040) |
| 11 | `Glas` | 37° | Kantige, teils flache, kurze Scherben. Gebrochenes Recyclingglas in drei Kornfraktionen ergab mittlere Schüttwinkel von 36,47–38,00°. 37° repräsentiert diesen Bruchtyp. [Maramizonouz et al., § 2](https://eprints.whiterose.ac.uk/199614/1/maramizonouz-et-al-2023-characterisation-and-tribological-testing-of-recycled-crushed-glass-as-an-alternative-rail-sand.pdf#page=3) |
| 12 | `Ziegel` | 36° | Modellwahl für kantige, poröse Keramikbruchstücke. Die 36°-Mischschüttung enthält rund 25 % Mauerwerksanteil und dient als Vergleich. Für reinen Ziegelbruch wird der Mischwert als Näherung übernommen. [Casale et al., Tabelle 2 und Abb. 6](https://iris.polito.it/retrieve/handle/11583/3001640/60d03e03-0af6-4df7-9e2d-e28284b40b99/1-s2.0-S2214391225001576-main_compressed.pdf#page=7) |
| 13 | `Holz` | 40° | Modellwahl für kurze, faserige, unregelmäßige Späne und Splitter. Bei getrockneten Hackschnitzeln von 2 und 6 mm wurden direkt 39,57° und 40,5° gemessen, bei 8,9 bzw. 9,1 % Restfeuchte bezogen auf die Nassmasse. [Hamed et al., Tabellen 1–2](https://www.frontiersin.org/journals/energy-research/articles/10.3389/fenrg.2022.859248/full) |
| 14 | `Asphalt` | 37° | Modellwahl für kalte, körnige Fräs- und Bruchstücke mit gealtertem Bitumenfilm um das Mineralgerüst. Die 37° liegen in der Mitte der 36–38° der mineralischen Abbruchmischungen. Die Übertragung beruht auf der Form des losen Gesteinsverbunds. [Charakterisierung von Asphaltgranulat](https://www.sciencedirect.com/science/article/pii/S0950061822014209) · [Vergleichsschüttungen, Abb. 6](https://iris.polito.it/retrieve/handle/11583/3001640/60d03e03-0af6-4df7-9e2d-e28284b40b99/1-s2.0-S2214391225001576-main_compressed.pdf#page=7) |

Die Mischschüttungen von Casale et al. sind Feldaufnahmen. Ihre Feuchte beim Fotografieren ist im Versuchstext an Abb. 6 nicht angegeben. Sie liefern einen Anhaltspunkt für die Geometrie trockenen mineralischen Schutts im Modell. Die Materialwinkel sind feste Modellparameter und keine Sicherheitswerte für reale Halden.

## Ganzzahlige Steigung für jede Rasterrichtung

`reposeAngleDeg` legt pro Stoff einen Winkel fest. `Material::repose_slope_squared_ppm()` liefert `S = floor(1_000_000 · tan²(Winkel))`. Für horizontale Rasteroffsets `dx,dz` und einen positiven Höhenunterschied `h` in Zellkanten gilt bei `dx² + dz² > 0`:

```text
stabil ⇔ 1_000_000 · h² ≤ S · (dx² + dz²)
```

In allen Richtungen wirkt derselbe Winkel. Die euklidische Horizontaldistanz erfasst Achsen, Diagonalen und Zwischenrichtungen wie `(2, 1)` ohne Laufzeit-Trigonometrie. Mit Sand und `h = 1` überschreitet `(1, 1)` die Grenze, während `(2, 1)` darunter liegt. Bei `h = 2` liegt `(2, 1)` darüber und `(3, 1)` darunter. In der Verwendung die ganzzahligen Operanden vor dem Quadrieren und Multiplizieren ausreichend verbreitern.
