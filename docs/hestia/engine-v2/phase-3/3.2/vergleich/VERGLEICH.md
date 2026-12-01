# Lagune · drei Kameras auf der RX 7900 XTX

**Bildvergleich PASS.** Zwischen Integration und Paket 3.2 mit Materialrückstrom unterscheiden sich 0 von 12.441.600 RGBA-Pixeln (drei Kameras × zwei Qualitätsstufen). Alle sechs Landmasken stimmen ebenfalls exakt überein. Das geprüfte SIMD-Modul hat die SHA-256 `399c5ebcae0ddc63fc8a7e140247d812b655d0900b4b4443bc78d7e34e81467b`. [Vergleich je Bild](produkt-materialrueckstrom-03/bild-und-zeitvergleich.json) · [Produktmessung und Fotos](produkt-materialrueckstrom-03/messung.json)

**Abschlusslauf B3, 11:21:39–11:23:05 UTC.** Nach der Erweiterung des Kerns um den Materialrückstrom wurden alle zwölf Zeitmessungen wiederholt. Sein p95 wich vom vorherigen Produktlauf B2 höchstens 0,04412 ms ab. Die sechs 4K-p95 liegen erneut zwischen den beiden jeweils gemessenen Basiswerten. Das für die Lagune erzeugte WGSL-Hauptmodul einschließlich der Messshader behält den unten dokumentierten Hash.

| Abschlusslauf | Start p95 (ms) | Vordergrund p95 (ms) | Ferne p95 (ms) |
|---|---:|---:|---:|
| 1080p Q2 | 0,622 | 0,663 | 0,551 |
| 1080p Q3 | 0,677 | 0,709 | 0,597 |
| 4K Q2 | 2,643 | 2,682 | 2,239 |
| 4K Q3 | 2,776 | 2,834 | 2,370 |

## Laufzeit auf dem Endstand

Pro Tabellenzelle stehen die GPU-p95-Werte in Millisekunden für Start, Vordergrund und Ferne in dieser Reihenfolge. Die vier vorausgegangenen Läufe fanden seriell auf derselben RX statt. A1 und A2 verwenden denselben unveränderten Integrationsstand. B1 ist der Zwischenstand vor dem Wüstenimport. B2 umfasst das Wüstenpaket vor dem Materialrückstrom (SIMD `400da3b428180b042dc09ba64a66c32e562723a22662df1feb0e0b895f32691a`, Messzeit 11:14:06–11:15:33 UTC). B2 und A1 hatten ebenfalls identische Fotos, Landmasken, Pflanzen-Sichtbarkeitszähler und Bodenfarbmessungen. [B2-Rohdaten](produkt-final-02/messung.json) · [B2-Bildvergleich](produkt-final-02/bild-und-zeitvergleich.json)

| Größe und Qualität | A1 Basis | B1 Zwischenstand | A2 Basis | B2 vor Materialrückstrom |
|---|---|---|---|---|
| 1080p Q2 | 0,674 / 0,824 / 0,554 | 0,620 / 0,665 / 0,546 | 0,910 / 1,177 / 0,769 | 0,620 / 0,664 / 0,546 |
| 1080p Q3 | 0,974 / 0,883 / 0,546 | 0,677 / 0,712 / 0,598 | 0,984 / 1,200 / 0,909 | 0,676 / 0,711 / 0,596 |
| 4K Q2 | 2,405 / 2,420 / 2,092 | 2,621 / 2,681 / 2,222 | 4,277 / 3,719 / 3,786 | 2,611 / 2,655 / 2,245 |
| 4K Q3 | 2,512 / 2,496 / 2,050 | 5,274 / 5,761 / 5,538 | 3,449 / 5,442 / 4,009 | 2,763 / 2,790 / 2,366 |

Der B1-Anstieg bei 4K/Q3 betraf mehrere Pässe. Im Startbild stiegen die p95 für das Zusammensetzen von 0,682 auf 1,706 ms und für Wasser von 0,808 auf 2,213 ms. Der wiederholte Basislauf A2 erreichte bei gleicher Quelle im Vordergrund ebenfalls 5,442 ms. Die finalen 4K-p95 liegen in allen sechs Fällen zwischen den jeweils beiden Basiswerten. B2 lag gegenüber A1 bei 4K je nach Szene um 0,15–0,32 ms höher und gegenüber A2 in allen Szenen niedriger. Die genaue Ursache der Schwankung ist offen. Der Endstand erzeugt für die gemessene Lagune denselben WGSL-Text des Hauptmoduls inklusive beider Messshader, nach Entfernen von Zeilenkommentaren und Vereinheitlichen der Leerzeichen SHA-256 `a0f93c316c24f99b6eb3c1f8b8fbb2e9222adfe49732c460fd2cd6fa33bbe90d`. [B1-Rohwerte](produkt-01/messung.json) · [A2-Kontrolllauf](basis-8810aafa-02/messung.json)

**Produktklick auf B2 PASS.** Der reguläre sichtbare Chrome-Produktpfad erhielt bei (969,584) einen Mausklick. Der Kern entfernte 4.935 Zellen im Schritt 104 und lief bis mindestens Schritt 377 weiter. Vier Serien à 16 echte Frames vor der Sprengung, nach der Sprengung und nach dem Kamerastopp blieben bildwirksam. Die sichtbare Deckfläche blieb konstant. [Produkt-RAF und Eingabe](lagune-produkt-klick/messung.json)

**Ufer auf B2 PASS.** 22.299 koplanare Pixel an der gegenüberliegenden Sandbank und 7.506 am nahen Ufer blieben in zwei aufeinanderfolgenden Kameraposen als Land sichtbar. Beide Regionen meldeten null Wasser-/Sandwechsel und null aufliegende Wasserpixel. [Ufer-Rohdaten](lagune-produkt-ufer/ufer.json) · [Farbbilder](lagune-produkt-ufer/farbbild.png)

## Grundlauf und Messmethode

Der Grundlauf auf `8810aafa` dauerte 91 Sekunden (1. Dezember 2026, 10:49:47–10:51:18 UTC). Das Startbild in 1080p/Q2 reproduziert den Integrationsstand. Der SHA-256 aller RGBA-Pixel lautet `6d6a31c3a93f33e3a9c394e011cca77de93eba0e7a863ea64171c2d13dd9624c`. [Rohdaten](basis-8810aafa-01/messung.json) · [Startbild](basis-8810aafa-01/start-stufe-2.png)

| Größe und Qualität | Start p95 / max (ms) | Vordergrund p95 / max (ms) | Ferne p95 / max (ms) |
|---|---:|---:|---:|
| 1920 × 1080, Q2 | 0,674 / 1,447 | 0,824 / 1,030 | 0,554 / 0,940 |
| 1920 × 1080, Q3 | 0,974 / 1,556 | 0,883 / 1,490 | 0,546 / 0,944 |
| 3840 × 2160, Q2 | 2,405 / 3,646 | 2,420 / 3,233 | 2,092 / 2,741 |
| 3840 × 2160, Q3 | 2,512 / 2,902 | 2,496 / 3,100 | 2,050 / 2,821 |

| Kamera | Boden RGB, dunkles Drittel Q2 / Q3 | Boden RGB, helles Drittel Q2 / Q3 | Bodenstruktur Q2 / Q3 | Pflanzenanteil am Land |
|---|---|---|---:|---:|
| Start | 100,93,85 / 98,92,84 | 236,213,178 / 236,214,178 | 0,07002 / 0,06917 | 53,42 % |
| Vordergrund | 90,79,71 / 88,77,70 | 235,211,172 / 235,212,172 | 0,05700 / 0,05754 | 39,55 % |
| Ferne | 95,83,71 / 94,82,70 | 188,181,162 / 187,181,163 | 0,04731 / 0,04804 | 36,33 % |

Die drei Kameras, der Seed 17845293 und die Wasserzeit 12 entsprechen der Bodenprobe aus Paket 3.1. Die Messung verwendet den echten SIMD-Kern, die originale Landmaske und die Farb- und Strukturmessung aus `bodenfarben.mjs` (`nearest.meanAbsoluteDifferenceSum`). Nach zwölf Startbildern erhält jede Pose sieben Bilder zum Einschwingen. Das siebte Bild liefert in 1080p das PNG und die Maske. Es folgen je 100 reguläre Bilder ohne Inspektion oder Farbkopie für die GPU-Zeitstempel. p95 ist der 95. kleinste dieser 100 Werte. Die Zeit bezieht sich auf die GPU-Pässe des Renderers.

Chrome lief mit sichtbarem Fenster und statischer dunkler Deckfläche. Pro Fall prüft der Test am Anfang und Ende jedes Pixel des Deckbildes auf RGB 23,25,27. Die Fotos stammen aus der aktuellen WebGPU-Ausgabetextur. Die Sperre und die Netzstromüberwachung laufen über `host.ps1`. Der Grundlauf verwendet Quelltexte und Assets aus dem Integrations-Checkout, sein Vite-Cache und die Ergebnisse liegen im neuen Worktree.

Reproduktion im App-Verzeichnis des neuen Worktrees:

```powershell
node tests/engine-v2/lagoon-comparison.mjs basis-neu E:/DEV/Weltraum-Spiel/Integration-1/apps/weltraum-browser C:/IFI_SourceCode/Temp/WeltraumSpiel/.hestia-engine-v2-2.1-measure.lock
node tests/engine-v2/lagoon-comparison.mjs produkt-neu E:/DEV/Weltraum-Spiel/Paket-3-2-3-3/apps/weltraum-browser C:/IFI_SourceCode/Temp/WeltraumSpiel/.hestia-engine-v2-2.1-measure.lock
node tests/engine-v2/lagoon-comparison-report.mjs ../../docs/hestia/engine-v2/phase-3/3.2/vergleich/basis-neu ../../docs/hestia/engine-v2/phase-3/3.2/vergleich/produkt-neu
```

Jeder Laufname benötigt ein neues Ausgabeverzeichnis. Das Vergleichsskript zählt RGBA-Abweichungen in allen sechs Bildpaaren und ordnet sie dem Boden, den Pflanzen, dem übrigen Bild oder einer geänderten Landmaske zu. Die vollständige GPU-Zeitreihe einschließlich aller Einzelpässe liegt in der jeweiligen `messung.json`.
