# Paket 2.2 · Arbeitsvertrag Kern ↔ Browser

Stand: 2026-11-28 · Erweitert [2.1/SCHNITTSTELLE.md](../2.1/SCHNITTSTELLE.md) für Paket 2.2 aus [Phase-2.md](../../Phase-2.md) mit den Ergänzungen des Eigentümers im ExecPlan-Fortschrittsprotokoll. Was hier nicht geändert ist, gilt aus 2.1 weiter. Der Kern-Agent trägt die genauen Namen und Felder ein, sobald sie stehen, mit Datum; der Browser-Agent arbeitet dagegen.

## Schreibgrenzen

Wie in 2.1, Dokumente unter `docs/hestia/engine-v2/phase-2/2.2/kern/` bzw. `.../2.2/browser/`. Messdaten unter `docs/hestia/engine-v2/phase-2/2.2/<lauf-tag>/`. `package.json`, `package-lock.json`, Vite-/TS-Konfiguration und der alte Schnittpfad bleiben unverändert; sonst anhalten und melden.

## Fachliche Regeln

1. **Besitz.** Jede Zelle gehört zu jedem Zeitpunkt genau einem Besitzer: Gelände oder genau einem Körper. Entfernte Zellen sind ab dem Änderungsschritt weg. Abgetrennte Teile bleiben Gelände (statisch, sichtbar, kollidierend), bis sie freigegeben werden.
2. **Freigabewarteschlange.** Abgetrennte Teile werden über die folgenden Schritte nach Zeitbudget als Körper freigegeben. Zusammenhangsprüfung und Erzeugen großer Änderungen dürfen sich über Schritte verteilen. Ziel: kein Simulationsschritt über 16,7 ms bei M und Kugelexplosion im Browser.
3. **Änderungsarten.** `Grenade` bleibt als feste Lastklasse M aus 2.1 eigener Messfall (5.000 Zellen an `[112,31,80]`, Definition unverändert). Neu ist `Sphere { center, radius, impulse }`: entfernt genau die belegten Zellen in der Kugel, kein Auffüllen auf eine Sollzahl, radialer Impuls auf die daraus freigegebenen Bruchstücke (vom Kugelzentrum weg, abnehmend mit Abstand). Werte für den Messfall dokumentieren.
4. **Trümmerregeln.** Teile unter einer Zellzahl werden reine Darstellungspartikel (keine Rapier-Körper). Ruhende Körper schlafen. Lange ruhende Trümmer werden wieder Gelände. Obergrenze aktiver Körper. Alle Schwellen sind benannte Werte im Kern und im Bericht dokumentiert.
5. **Überlastregel.** Gemessen wird, wie viele gleichzeitig bewegte Körper das Budget trägt. Darüber läuft die Simulation kurz langsamer als Echtzeit, mit Untergrenze (Zeitlupenfaktor dokumentiert). Die Bildrate der Darstellung bleibt stabil.
6. **Haufen.** Testgelände `TerrainKind::Haufen`, Adresse `/?engineV2=haufen`: 200 unregelmäßige Bruchstücke (aus dem Bruchmuster, 50–500 Zellen, wie V2) fallen in eine geschlossene Mulde, deren Wände deutlich höher sind als der fertige Haufen. Kein Körper darf die Mulde verlassen; der Kern zählt Austritte über Wand und durch Wand getrennt.

## Erweiterungen der Schnittstelle (28.11.2026)

- WASM-Konstruktor `new World(seed: bigint, shape = 1, terrain = 0)`. `shape` bleibt 0 für Compound und 1 für Voxels. `terrain` ist 0 für Sprengplatz und 1 für Haufen. Der Haufen beginnt selbstständig mit der Folge der Freigaben.
- `submit(kind,x,y,z)` bleibt für Cut und Grenade. Neu `submit_sphere(x,y,z,radius,impulse)`. Das Zentrum liegt im Mittelpunkt der angegebenen Zelle. `radius` ist eine ganze Zahl von 1 bis 16 in Zellen. `impulse` ist der maximale Geschwindigkeitszuwachs in m/s eines freien Fragments am Zentrum (Rapier-Impuls = Masse × Geschwindigkeitszuwachs). Messfall (28.11.2026) `submit_sphere(112,31,80,14,2)` trifft dieselbe sichtbare Zelle wie M.
- `StepReport` zusätzlich (JSON, Zahlen): `releasedBodies`, `releaseQueueLength`, `connectivityPending` (0 oder 1), `generationPending` (0 oder 1), `activeBodies`, `particles`, `returnedBodies`, `releaseMs`, `returnMs`, `spawnedHaufenBodies` (kumulativ), `escapedOverWall`, `escapedThroughWall`, `escapedThroughFloor` (alle drei kumulativ) und `haufenHeightM` (aktuelle Höhe über dem Boden einschließlich fallender Körper). `newBodies` meldet wie in 2.1 die in diesem Schritt angelegten Körper. `removedCells` zählt direkt entfernte Zellen.
- `changes.particle_positions(): Float32Array` (xyz in Metern, je Partikel), `changes.particle_velocities(): Float32Array` (xyz in m/s), `changes.particle_cell_counts(): Uint32Array`. Ein zurückgeführter Körper erscheint in derselben Änderung unter `removed_ids()` und in den geänderten Gelände-Blöcken.
- `world.configure_work(workBudgetMs: number, particleThreshold: number, activeLimit: number)` überschreibt die Vorgaben für die Kalibrierung. Aufruf vor dem ersten Schritt. Zulässig sind 0,25 bis 8 ms, Zellschwelle 1 bis 501 und Körperlimit 1 bis 200. Unterhalb `particleThreshold` Zellen entsteht ein Partikel. Die Obergrenze zählt alle existierenden Rapier-Körper. `activeBodies` zählt alle wachen Körper einschließlich Aufweckungen.

## Browser

- `/?engineV2=haufen` zusätzlich zu `sprengplatz`; Schalter wie in 2.1. Vorgabe `shape=voxels` (D2 geändert).
- Worker-Zeitregel nach überlangem Schritt (Nachholen oder Verlangsamen) wird festgelegt, begründet und gemessen; Zeitlupenfaktor = Simulationszeit / Echtzeit je Sekunde.
- Sichtbarkeit in Bildern: Zahl der Darstellungsbilder vom Schrittende bis zum eingereichten Bild, das die Änderung zeigt, auch bei `fps=20`.
- Messläufer: Kugelexplosion, M, Haufen; beide Formen mit SIMD; RTX PRO 500 und Arc Pro 140T (Adapter pro Fall geprüft).
