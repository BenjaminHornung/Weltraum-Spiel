# Paket 3.2 · Testgelände als Daten

## Ziel und Grundlage

Ein Datensatz steuert sowohl die sichtbare Landschaft als auch die Belegung des 64-m-Kerns. Ausgangspunkt ist Integrationscommit `8810aafa`. Die vorhandenen Start-, Vordergrund- und Fernkameras, die feste Wasserzeit, die beiden Qualitätsstufen und die unveränderte Lagunengeometrie bilden den Vergleich.

## Umsetzung und Prüfung

1. Im unveränderten Checkout die Ausgangsbilder und GPU-Zeitstempel erfassen.
2. Profile, Pflanzenverteilung, Stofffarben, Licht, Himmel, Dunst und Wasserhöhe aus den Szenendaten einlesen. Kern und Darstellung verwenden dasselbe Profil und denselben Seed.
3. Beide WASM-Varianten mit einem auswählbaren Bodenstoff bauen. IDs und physische Prüfsummen bestehender Szenen vergleichen.
4. Die frischen Lagunenbilder pixelweise mit dem Ausgangspunkt vergleichen und die Zeiten mit identischen Kameras auf der RX messen.
5. Für die Wüstenabnahme die gelieferte Landschaft und ihr Vorlagenbild verwenden. Die Stadtszene hat einen eigenen Auftrag mit dem gelieferten Baukasten als Voraussetzung.
