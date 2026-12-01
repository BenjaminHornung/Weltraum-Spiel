# Integration 1 – Kern und Lagune

## Ziel und Ausgangsstände

Der Branch `feature/hestia-engine-v2-integration-1` verbindet Paket 3.1 (`3c61929c`) und den Kern 2.3d (`d9a4b2dc`). Der gemeinsame Vorfahr ist `1a115d77`. Die Lagune liefert die belegten Zellen. Der Kern entscheidet über Stützung, Kontakte und Zerstörung. Die Startansicht soll auf der RX 7900 XTX pixelgleich bleiben.

## Umsetzung und Prüfung

1. Beide Eltern in einem eigenen Worktree zusammenführen. Lagunensäulen und Felsvorsprünge beim Einlesen mit der Geländerolle aus 2.3d versehen. Darstellung, Pflanzen, Wasser und Kameraposen aus 3.1 beibehalten.
2. Beide WASM-Varianten aus denselben integrierten Rust-Quellen bauen. Native Kern- und Dauereingriffstests, vier Replay-Prüfsummen je Variante, Lagunenbelegung, Modelle, Referenzszenen und Wasserkante prüfen.
3. Die Startkamera in sichtbarem Chrome bei gleichem Seed, gleicher Stufe, Auflösung und Wasserzeit vor und nach der Integration aufnehmen. Die dekodierten Pixel vergleichen.
4. Je Sprengstelle 300 Schritte erfassen. Die historische Messung aus Bildhalt 3 und den geometrisch abweichenden Fels-Endstand getrennt ausweisen. Rechnerlast und tatsächlichen Sprengschritt mitführen.
5. Ergebnisse und Rohdaten zusammenfassen, ZIP-Größe und Inhalt prüfen und den Integrationsbranch veröffentlichen. Die Zielreferenz ist ausschließlich der benannte Featurebranch.

## Bei einer Abweichung

Den ersten abweichenden Zustand und den betroffenen Elternstand anhand der Rohdaten bestimmen. Vorhandene Prüfsummen und historische Messdaten dienen als feste Referenzen. Bei einem Fehler in der Zusammenführung die betroffene Stelle beheben und die zugehörigen Prüfungen wiederholen. Die beiden Elternstände bleiben über ihre Commit-IDs reproduzierbar.
