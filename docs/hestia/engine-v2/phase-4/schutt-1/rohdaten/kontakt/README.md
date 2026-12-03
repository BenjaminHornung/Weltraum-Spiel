# Kontaktfilter-Vortest am Halle-Replay

Ein Ausschluss anhand gemeinsamer belegter Zellen würde im Halle-Replay
65 Manifold-Ergebnisse verlieren. Sieben weitere rastergleiche Paare ohne
gemeinsam belegte Zelle erreichten die Voxel-Bereichssuche und erzeugten
keinen Manifold-Punkt. Bei diesen sieben lief auch keine Cuboid-Abfrage.

## Messung

Serialer nativer Hestia-Kern aus `c7a08a1c7ef44656f607e7792a62855f8289b341`,
Rust 1.97.1, Release mit Thin LTO für beide Builds. Die vorhandene
Kommandozeile `sprengplatz halle repeat` spielt den originalen Halle-Ablauf
mit Struktursprengung, Standardseed und Standardlimits zweimal über je
1.320 Schritte. `Case::verify` kontrolliert dabei die Zellen- und Massenbilanz
sowie die Reproduzierbarkeit des Replays.

| Dynamisch × dynamisch | Aufrufe je Lauf | Eindeutige Colliderpaare je Lauf |
|---|---:|---:|
| Parry-Dispatch Voxel × Voxel | 535 | 72 |
| Parrys Voxel-Bereichssuche betreten | 535 | 72 |
| Mindestens eine Cuboid-Manifold-Abfrage tatsächlich aufgerufen | 237 | 65 |
| Relative Rotationsbasis innerhalb der Messtoleranz achsenparallel | 72 | 72 |
| Gleiches Raster innerhalb der Messtoleranz und keine gemeinsam belegte Zelle | 72 | 72 |
| Davon mit Cuboid-Manifold-Abfrage und benachbarten belegten Zellen | 65 | 65 |
| Davon mit mindestens einem ausgegebenen Manifold-Punkt bei Abstand ≤ 0 | 58 | 58 |
| Davon ausschließlich ausgegebene Manifold-Punkte mit positivem Abstand | 7 | 7 |
| Davon ohne ausgegebenen Manifold-Punkt | 7 | 7 |

Die drei Punktausgänge in der Tabelle beziehen sich auf die 72 Aufrufe
ohne gemeinsam belegte Zelle. Andere Voxel-Paarungen lieferten separat
1.934 Dispatches, 1.572 Bereichssuchen und 541 Cuboid-Abfragen. Darunter
waren 764 achsenparallele Aufrufe. Keiner erreichte auch die Messtoleranz
für die Rastertranslation.

Gezählt wurde in Parrys tatsächlicher Voxel-gegen-Voxel-Manifold-Funktion.
Die Probe unterscheidet den Eintritt in die Bereichssuche, die Ausführung
des Cuboid-Manifold-Kerns und die nach der voxelbezogenen Kontaktpunktfilterung
ausgegebenen Manifold-Punkte. Die Colliderpaare verwenden Handle und
Generation. Die Belegung stammt aus den Voxel-Shapes. Für die
Rasterprüfung rundet die Probe die relative Rotationsbasis auf eine
signierte Achsenpermutation und den relativen Versatz auf ganze Zellen.
Beide maximalen komponentenweisen Abweichungen müssen ≤ 0,0001 sein.
Benachbarte Zellen umfassen Flächen-, Kanten- und Eckennachbarn auf diesem
gerundeten Raster. Im Ausschnitt gab es keine exakt rastergleichen
Aufrufe bei Nulltoleranz. Der Punktabstand stammt aus der echten
Manifold-Berechnung mit der Originalpose und der originalen
Kontaktvorhersage. Die Probe erfasst Manifold-Ergebnisse vor der
Auswahl durch den Solver.

## Ergebnisprüfung

- **PASS** — Baseline und Beobachtung liefern bytegleiche Replay-Digests.
  `stateHash=e77533bbc423aec2`, `traceHash=7121d1c775a987ca` (hex).
- **PASS** — Die beiden Blöcke in `probe-halle.csv` stimmen vollständig
  überein. Je Block folgen auf den Trace-Hash die Spalten
  Paargruppe, Zählername, Aufrufe und eindeutige Colliderpaare.
- **PASS** — Der Runner baute beide Varianten aus einem frischen
  Git-Archiv. Seine drei Ergebnisdateien sind bytegleich mit den
  abgelegten Rohdaten.
- **NOT RUN** — Ein Filterkandidat und eine Laufzeitmessung. Die vorhandenen
  Kontakte schließen einen reinen Belegungsfilter für diesen Replay aus.
  Die sieben Aufrufe ohne Kontakt haben den Cuboid-Kern bereits vermieden.

Die [Rohzähler](./probe-halle.csv), das [Baseline-Digest](./baseline-halle.json)
und das [Probe-Digest](./probe-halle.json) gehören zum selben Replay.
Der [Probe-Patch](./probe.patch) und [Runner](./run.ps1) laufen auf einem
Git-Archiv außerhalb des Produktbaums. `-Scratch`, `-Tools` und `-Output`
verweisen auf vorhandene Verzeichnisse. `-Tools` enthält `cargo` und
`rustup` der lokalen Installation.

```powershell
& 'E:/DEV/Weltraum-Spiel/City33-RX/docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/kontakt/run.ps1' `
    -Repo 'E:/DEV/Weltraum-Spiel/City33-RX' `
    -Scratch 'E:/DEV/Weltraum-Spiel' `
    -Tools 'E:/DEV/Weltraum-Spiel/Integration-1-Werkzeuge' `
    -Output $PWD
```
