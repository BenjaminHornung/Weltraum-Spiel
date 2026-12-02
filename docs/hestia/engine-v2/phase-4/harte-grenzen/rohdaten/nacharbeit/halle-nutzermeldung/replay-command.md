# Hallendach, Fortsetzung der aufgezeichneten Sprengung

Aus dem Repositoryverzeichnis ausführen. Die Aufzeichnung enthält genau einen
Sprengbefehl in Schritt 1. Der serielle SIMD-WASM-Bau muss die aufgezeichnete
SHA-256 liefern. Bei Schritt 240 prüft das Skript die alte Zustandsprüfsumme,
bevor es denselben Kern bis Schritt 3.600 weiterlaufen lässt.

```powershell
$rohdaten = 'docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/nacharbeit'
node apps/weltraum-browser/tests/engine-v2/harte-grenzen-halle.mjs --fixed-fixture "$rohdaten/abnahme-rx/hall-roof/simd-0t-1.json" apps/weltraum-browser/public 3600 > "$rohdaten/halle-nutzermeldung/replay-hall-roof-3600.json"
```

`originalRoofCells` zählt bei der Veröffentlichung eines Körpers dessen
ursprüngliche Zellkoordinaten im Dachquader. Die kumulierten Partikel und
Verlustereignisse sind nach Kernmaterial aufgeschlüsselt. Material 5 ist
Dachmauerwerk, Material 7 der Boden. `retirementDiagnostics` zeigt zu den
Stützpunkten die aktuelle Lage und den Rückführungsstatus jedes Restkörpers.

Der Lauf spielt eine archivierte Eingabe offline ab. Er belegt die
Simulation, Zellbilanz und veröffentlichte Geometrie dieser Eingabe.

## Beobachtung

Der Vergleich in Schritt 240 liefert `a46f870386720626`. Das Dach wird in
Schritt 30 vollständig als Körper 1 veröffentlicht und in Schritt 215 durch
die 25 Körper 2 bis 26 ersetzt. Diese enthalten zusammen 100.351 Dachzellen.
Eine Dachzelle wird Partikel, außerdem entstehen 24 Bodenpartikel.

| Schritt | Geländezellen gesamt | Dachzellen in Körpern | Kumulierte Dachverluste |
|---:|---:|---:|---:|
| 240 | 46.056 | 100.351 | 0 |
| 600 | 145.652 | 0 | 755 |
| 900 | 145.652 | 0 | 755 |
| 1.800 | 145.652 | 0 | 755 |
| 3.600 | 145.652 | 0 | 755 |

Der ungebrochene Dachkörper schläft erstmals bei Schritt 120. Alle 25
Bruchkörper werden gemeinsam in Schritt 369 zurückgeführt. Dabei kommen
99.596 Dachzellen ins Gelände. Acht Körper verursachen zusammen 755 explizit
gemeldete Rasterrestverluste aus Dachmauerwerk. Der Kern meldet Ruhe ab
Schritt 370. Ab Schritt 600 sind die Rückführungsdiagnosen leer. Die
Zell-, Massen- und Arbeitsbudgetprüfungen liefen in jedem Schritt.
[Rohdaten mit Stückgrößen, Körper-IDs und Verlustereignissen](replay-hall-roof-3600.json)
