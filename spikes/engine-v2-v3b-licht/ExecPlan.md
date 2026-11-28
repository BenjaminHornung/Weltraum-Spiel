# ExecPlan · V3b Licht

## Ziel und Kontext

V3b vergleicht drei Verfahren für Sonnenschatten und AO bei gleicher Kamera, Geometrie und Traversierung. V3 liefert den Runner für Chrome, Zeitstempel und DXGI/WDDM. Der Engine-V2-ExecPlan legt Zellen von 0,125 m und WebGPU für den Spike fest.

## Grenzen

Der Spike bleibt vollständig in diesem Ordner. Phase A endet nach dem Smoke und der Übergabe an Claude. Phase B beginnt nach seiner Freigabe.

## Architektur und Umsetzung

1. `scene.ts` baut eine Volumenszene mit zwei Voxelrastern, einer festen Messkamera und stabilen Face-IDs für alle freiliegenden Flächen.
2. `shaders.ts` nutzt die gleiche Hierarchie und Lichtfunktion für alle Verfahren. Ein Mesh-Pass liefert die Weltposition und Face-ID. Vollauflösung, Halbfläche mit Verlauf und Face-Cache lesen diese Daten.
3. `main.ts` plant die GPU-Pässe, liest den Canvas und misst GPU-Zeit bei fester und bewegter Sonne sowie bei Block- und Sonnenwechsel.
4. `run.mjs` startet die Adapter nacheinander. Er prüft beide Richtungen des Blockwechsels und vergleicht eingeschwungene Vollbilder für 2a, 2b und 3 gegen Verfahren 1.

## Tests, Risiken und Haltepunkt

Smoke mit zwei Sekunden je Fall und acht Blockwechseln je Lichtverfahren und Adapter. Prüfen: WGSL, echte Adapter, 1920 × 1080 bei DPR 1, Schattenausschnitt mit konstanter Geometrie, Auswirkung eines ausgelassenen Schatten-Updates, PNGs und Zeitstempel. Sichtbare Artefakte und verfehlte Toleranzen bleiben im Bericht. Bei `spawn EPERM` benötigt derselbe Runner-Befehl die Sandbox-Freigabe.

Phase B erfasst je GPU und Verfahren einen 20-Sekunden-Lauf mit festem und bewegtem Sonnenstand. Der Runner prüft Netzbetrieb und konkurrierende Prozesse. Bei bewegter Sonne vergleicht er Blockwechsel mit 32 Vollauflösungsreferenzen bei identischem Sonnenwinkel. Zur NVIDIA-Frage folgt eine Auflösungs- und Kadenzmatrix für V3b sowie ein Referenzlauf mit Variante A, Stufe 1 aus V3.

## Fortschritt

- [x] V3-Referenz, Projektstatus und Engine-V2-ExecPlan gesichtet.
- [x] Implementierung, Fehlerprobe und Smoke abgeschlossen. Der Smoke prüfte sechs Fälle mit 48 Blockwechseln. Die absichtlich fehlende Schatteninvalidierung wurde erkannt.
- [x] Review umgesetzt. `smoke-2` prüfte 16 Fälle, 64 Blockwechsel, zwei Sonnenwechsel und sechs Vollbild-Differenzen auf den beiden Referenz-GPUs.
- [x] Claude hat Phase B freigegeben.
- [x] 20-Sekunden-Läufe und Bericht abgeschlossen. 16 Hauptfälle mit 128 Blockwechseln, zehn gültige V3b-Kontrollen und acht V3-Kontrollen. Der Netzabbruch und die Arc-Wiederholung stehen in getrennten Rohdaten.
