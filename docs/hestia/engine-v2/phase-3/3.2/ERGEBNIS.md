# Paket 3.2 · Lagune und Wüstenebene

Die Lagune und die Wüstenebene laufen aus demselben Geländekatalog. Die Routen heißen `/?engineV2=lagune` und `/?engineV2=wueste`. Das Wüstenpaket und die Konzeptvorlage stammen aus dem Forschungsbranch `research/hestia-reports-2026-12-01`, Lieferstand `dbcbde32`. Der spätere Stand `868c3ae2` enthält dieselben drei Eingabearchive. [Format und Standortdateien](GELAENDE.md)

| Prüfung | Ergebnis |
|---|---|
| Lagune, drei Kameras in Q2 und Q3 | Alle 12.441.600 verglichenen RGBA-Pixel und die sechs Landmasken stimmen mit der Integration überein. |
| Lagune, GPU auf RX 7900 XTX | Die zwölf finalen p95 liegen bei 0,551–0,709 ms in 1080p und 2,239–2,834 ms in 4K. In 4K liegt jede Kombination aus Kamera und Stufe zwischen den beiden Kontrollmessungen des unveränderten Codes. |
| Lagune, Uferkante | Null Wechsel in 22.299 bzw. 7.506 koplanaren Bildpunkten. Die vollständige Vergleichsserie enthält auch den zwischenzeitlich langsameren GPU-Lauf. [Lagunennachweis](vergleich/VERGLEICH.md) |
| Wüste, Belegung | Alle 33.554.432 Zellen des aktiven Kerns stimmen vor Schritt 1 mit dem gelieferten Volumen überein. Die drei Außenpatches erhalten ihre Materialspalten und Hohlräume, das Fernterrain die native 1-km-Höhenkarte. [Kernprüfung](kern/SAND.md) |
| Wüste, Pflanzen | 1.465 gesetzte Instanzen. 47 der 48 gelieferten Modelle kommen vor. Die Geometrieprüfung umfasst 120.420 sichtbare Einzelflächen beider Detailstufen. |
| Wüste, Kugeleingriff im Spiel | Der normale Mausklick entfernte im 235. Schritt 6.213 Zellen. Der Schritt dauerte 4,7 ms. Im zweiten Lauf nach der zusätzlichen Ruheprüfung dauerte derselbe Eingriff im 398. Schritt 6,5 ms. |
| Wüste, zeitliche Stabilität | Nach 83 nachgewiesenen ruhigen Kernschritten ergab der Vergleich der Produktframes 117 und 138 bei fester Kamera in Q2/1080p null abweichende Pixel. |
| Wüste, Materialrückführung | Eine ursprünglich leere Zelle enthält nach Schritt 72 wieder Sand. Der GPU-Readback bestätigt die Stoff-ID und Grundfarbe sowie Fels als Gegenprobe. Für zurückgeführte Kernmaterialien reserviert die RX zusätzlich 32 MiB. [GPU-Readback](wueste/stoff-rueckstrom-gpu.json) |

Die Wüstenabnahme vergleicht die gelieferten drei Kameraposen mit ihren Cycles-Vorschauen. Für das Konzept ist die Kamerapose unbekannt. Die regelmäßigen Bänder an den Hängen und der breitere Felsabsatz unterscheiden sich vom Konzept. Die Farbmessung berichtet diese Bildabweichung mit. [Wüstenbilder, Farbmessung, Zeiten und Kerneingriff](wueste/ABNAHME.md)
