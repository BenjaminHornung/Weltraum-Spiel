# Unabhängige Analyse: Trümmer-Ruhe und Übergang ins Gelände (Hestia Engine V2 · Paket 2.3c)

**Analysebasis (nur lesend):**
- Worktree: `C:/IFI_SourceCode/Temp/Hestia/.worktrees/hestia-engine-v2-phase-2-3c`
- Verträge & Status: `AGENTS.md`, `docs/hestia/engine-v2/phase-2/2.3c/SCHNITTSTELLE.md`, `docs/hestia/engine-v2/phase-2/2.3c/kern/STATUS.md`, `docs/hestia/engine-v2/phase-2/2.3c/browser/STATUS.md`
- Rohdaten: `docs/hestia/engine-v2/phase-2/2.3c/native-01/{haus,halle,turm,platte,repeat-sphere}-r1.json` (Determinismus-Gegenprüfung `haus-r2.json`)
- Kernquellen: `engine/hestia-core/src/{physics.rs,retirement.rs,impact.rs,structure.rs,einsturz.rs,stability.rs,material.rs,replay.rs,bin/sprengplatz.rs}`, `engine/hestia-core/materials.json`
- Physik-Engine (gepinnter Rapier/Parry-Kandidat): `handoff/hestia-other-pc-2026-10-13/ProducerSource/PHY-01/phy-01-rapier-followup/revisions/positive-margin-safe-compile-closure-r03/candidate/{source,parry3d}/`
- Renderer-Kontext (nur lesend): `apps/weltraum-browser/src/engine-v2/renderer.ts`

> **Methodische Kennzeichnung:** Jede Aussage ist explizit in **`[BELEGT]`** (direkt aus Codezeilen und/oder den `native-01/*.json`-Rohdaten abgeleitet) und **`[VERMUTET]`** (physikalisch/algorithmisch plausibler Mechanismus ohne direkte Einzelschritt-Körpertelemetrie in den vorliegenden JSONs) getrennt.

---

## Kurzfassung des Befunds

Die extrem lange Zeit bis zur endgültigen Ruhe im Haus-Lauf (**36,68 s** nach Sprengung in `native-01/haus-r1.json`, bzw. **27,3–45,6 s** in der früheren Vergleichstabelle in `kern/STATUS.md:98`) hat **nicht primär** eine einzige „nicht abklingende Einsturzbewegung“ als Ursache. Die Rohdaten zeigen ein zweigeteiltes Bild `[BELEGT]`:

1. **Dominanter Haupttreiber (~70–85 % der Nachlaufzeit in Haus/Halle/Turm):** Ein **Rückführungs-Wecksturm** (*Schlaf → 1–4 Körper zurückführen → gesamte Insel hart wecken & geometrisch stören → 0,5 s bis Schlaf + 0,5 s `RETURN_AFTER_STEPS` warten → nächste Mini-Welle*). Im `haus-r1.json` schlafen **alle 74 Körper bereits bei Schritt 683 (+10,37 s)** komplett (`activeBodies: 71 -> 0`) — nur ~0,37 s nach dem Ende der makroskopischen Einsturzbewegung (~Schritt 660). Danach vergehen **26,32 s (1.579 Schritte)** in **17 aufeinanderfolgenden Schlaf→Weck-Zyklen**, von denen **17 von 17** exakt im Schritt einer Rückführung (`returnedBodies > 0`) ausgelöst werden.
2. **Zweiter Haupttreiber (Mikrozuckungen & mehrsekündige „Quiet-Awake“-Phasen):** Der TGS-Soft-Solver korrigiert Voxel-Überlappungen **ohne Positions-Deadzone** im Biased-Pass und löscht die Korrekturgeschwindigkeit im Unbiased-Relax-Pass wieder aus. Dadurch melden ruhende/ruhige wache Körper (`linvel <= 0,05 m/s`, `angvel <= 0,1 rad/s`) Posenänderungsraten von **1.500–2.300 mm/s im Haus** (100 Schritte am Stück in Schritt 1.925–2.024) und bis **16.309 mm/s bei den zehn Kugeln**. Rapiers harter Timer-Reset (`time_since_can_sleep = 0.0`), die verzögerte Schwellenanpassung (`update_sleep_threshold` nach `step_physics`) und der Ganz-Insel-Schlaf halten ganze Trümmerhaufen wegen eines einzigen zuckenden Körpers wach.
3. **Dauerhafte Restkörper (Farbunterschied Körper vs. Gelände):** Durch `charge > work.remaining()` mit `work_budget_units = 6.000` und `return_charge = 200 + 4 * cells` kann **kein Körper mit mehr als 1.450 Zellen jemals zurückgeführt werden** (obwohl `MAX_RETURN_UNITS = 8.000` definiert ist). Körper, die auf solchen Großkörpern aufliegen, bleiben durch `rests_on_body()` ebenfalls dauerhaft als dynamische Körper stehen.

### Kennzahlen aus den Rohdaten (`native-01/*-r1.json`, `editStep = 61`, 60 Hz) `[BELEGT]`

| Szene | Letzter neuer Körper (`+s`) | Erster Vollschlaf `active=0` (`+s`) | Letzte Rückführung (`+s`) | Letzter Schritt `active>0` (`+s`) | Letzter Schritt `pose>1 mm/s` (`+s`) | Nachlauf nach erstem Vollschlaf | Weckvorgänge aus `0` (davon im selben Schritt wie `return`) | Endkörper (Ø Zellen) | Größter je rückgeführter Körper |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **Haus** (`haus-r1.json`) | 544 (+8,05 s) | **683 (+10,37 s)** | 2.233 (+36,20 s) | 2.262 (+36,68 s) | 2.262 (+36,68 s) | **26,32 s** (19,50 s wach + 6,83 s wartend) | **17 / 17** | 11 (1.075) | 1.416 Zellen |
| **Halle** (`halle-r1.json`) | 175 (+1,90 s) | **233 (+2,87 s)** | 503 (+7,37 s) | 532 (+7,85 s) | 520 (+7,65 s) | **4,98 s** (2,50 s wach + 2,50 s wartend) | **5 / 5** | 19 (4.991) | 1.332 Zellen |
| **Turm** (`turm-r1.json`) | 426 (+6,08 s) | **478 (+6,95 s)** | 864 (+13,38 s) | 893 (+13,87 s) | 889 (+13,80 s) | **6,92 s** (5,12 s wach + 1,82 s wartend) | **5 / 5** (6/6 ges.) | 4 (11.778) | 876 Zellen |
| **Platte** (`platte-r1.json`) | 82 (+0,35 s) | **132 (+1,18 s)** | – (0) | 131 (+1,17 s) | 107 (+0,77 s) | **0,00 s** | **0 / 0** | 1 (100.352) | – |
| **Zehn Kugeln** (`repeat-sphere-r1.json`) | 1.218 (+19,28 s) | **2.048 (+33,12 s)** | 2.410 (+39,15 s) | 2.379 (+38,63 s) | 2.379 (+38,63 s) | **5,52 s** (4,05 s wach + 1,48 s wartend) | **4 / 4** (46/47 ges. ab 1.219) | 0 | 481 Zellen |

---

## (1) Ursachenanalyse: Warum Körper wach bleiben oder zucken

### U1 · Rückführungs-Wecksturm (Voll-Insel-Wecken bei jeder Rückführung)
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` · Sehr hoch (Dominant, verantwortlich für ~70–85 % der gesamten Nachlaufzeit in Haus/Halle/Turm)**
- **Codestellen:**
  - `engine/hestia-core/src/physics.rs:26` (`RETURN_AFTER_STEPS = 30`)
  - `engine/hestia-core/src/physics.rs:624-627` (`sleeping_since` wird beim Aufwachen auf `None` zurückgesetzt)
  - `engine/hestia-core/src/physics.rs:1534-1591` (`return_debris`), `:1626` (`remove_fragment`), `:1818-1863` (`rebuild_terrain_colliders`), `:1826` (`set_shape`), `:2122-2125` (`join_terrain_colliders` → `shape_mut()`)
  - `candidate/source/src/geometry/collider.rs:575-584` (`shape_mut()` und `set_shape()` setzen `ColliderChanges::SHAPE`)
  - `candidate/source/src/geometry/narrow_phase/pair_management.rs:90-98` (`remove_collider` ruft `islands.wake_up(bodies, parent.handle, true)`)
  - `candidate/source/src/geometry/narrow_phase/pair_management.rs:245-263` (`handle_user_changes_on_colliders` weckt alle Körper im `contact_graph` jedes geänderten Geländeblock-Colliders mit `strong = true`)
  - `candidate/source/src/dynamics/island_manager/sleep.rs:31-76` (`IslandManager::wake_up`: weckt die **gesamte persistente Insel** und setzt `time_since_can_sleep = 0.0` für jedes Mitglied)
  - `candidate/source/src/dynamics/rigid_body_components.rs:1375-1377` (`default_time_until_sleep() = 0.5 s` = 30 Schritte)
- **Mechanismus `[BELEGT]`:**
  1. Sobald ein Körper 30 Schritte schläft (`RETURN_AFTER_STEPS`), entfernt `return_debris` ihn (`remove_body`) und baut alle berührten 16×16×16-Geländeblöcke (je **2 m × 2 m × 2 m**!) per `set_shape` bzw. `shape_mut` neu auf.
  2. Im nächsten Schritt weckt Rapier sowohl jeden Kontaktpartner des entfernten Körpers (`pair_management.rs:91-98`) als auch **jeden Körper, der irgendeinen der neu gebauten 2×2×2-m-Geländeblöcke berührt** (`pair_management.rs:250-262`) mit `strong = true`.
  3. Weil `IslandManager::wake_up` die gesamte zusammenhängende Schutt-Insel weckt (`sleep.rs:45-70`) und `time_since_can_sleep = 0.0` setzt, springt `activeBodies` im Haus wiederholt schlagartig von `0` auf `71`, `69`, `66`, `63`, `51`, `43`, `40`, `39`, `38`, `34`, `33`, `25`, `22`, `21`, `17`, `13`, `9`.
  4. Durch `body.sleeping_since = None` (`physics.rs:627`) verliert jeder überlebende Körper sein bisheriges Schlafguthaben. Selbst bei **0 bewegten Körpern** kostet jede Rückführungswelle mindestens `30` Schritte (Rapier `time_until_sleep = 0,5 s`) + `30` Schritte (`RETURN_AFTER_STEPS = 0,5 s`) = **60 Schritte (1,00 s)**.
- **Rohdaten-Beleg `[BELEGT]`:**
  - `halle-r1.json`: Musterbuch-Beispiel ohne jede physische Störung (`mov = 0` in allen 5 Wellen!): Vollschlaf bei 233 → Rückführung bei **263** (`0->24`), Schlaf **293** (+30) → Rückführung **323** (+30, `0->22`), Schlaf **353** (+30) → Rückführung **383** (+30, `0->21`), Schlaf **413** (+30) → Rückführung **443** (+30, `0->20`), Schlaf **473** (+30) → Rückführung **503** (+30, `0->19`), Schlaf **533** (+30). Exakt **5,00 s** reiner Takt-Overhead für 6 längst ruhende Körper!
  - `haus-r1.json`: **17 von 17** Übergängen `activeBodies: 0 -> N` nach Schritt 683 fallen auf denselben Schritt wie `returnedBodies > 0`. Die reinen Wartepausen im Vollschlaf dazwischen betragen 10× exakt 30 Schritte (insgesamt 410 Schritte = 6,83 s reines Warten auf `RETURN_AFTER_STEPS`, plus 19,50 s erzwungenes Wachsein).

---

### U2 · Budget-Engpass, `rests_on_body`-Serialisierung und unlösbare >1.450-Zellen-Grenze
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` · Sehr hoch (Multiplikator von U1 und Ursache dauerhaft verbleibender Körper)**
- **Codestellen:**
  - `engine/hestia-core/src/physics.rs:31` (`MAX_RETURNS_PER_STEP = 12`), `:38` (`COLLIDER_BLOCK_UNITS = 200`), `:39` (`MAX_RETURN_UNITS = 8_000`), `:41` (`DEFAULT_WORK_BUDGET_MS = 6.0`), `:544` (`work_budget_units = 6_000`)
  - `engine/hestia-core/src/physics.rs:1556-1582` (Schleife in `return_debris`, insbesondere `:1561` `if charge > MAX_RETURN_UNITS || charge > work.remaining() { continue; }` und `:1570` `if self.rests_on_body(index) { continue; }`)
  - `engine/hestia-core/src/physics.rs:1653-1669` (`rests_on_body`), `:1947-1949` (`return_charge(cells) = 200 + 4 * cells`)
  - `engine/hestia-core/src/physics.rs:1960-1979` (`support_contacts`: prüft `normal.y > 0.25`)
- **Mechanismus `[BELEGT]`:**
  1. **Nur 1–4 Körper pro Welle:** Im Default-Budget (`6.000` Einheiten) verbraucht bereits ein einzelner mittelgroßer Körper (z. B. Haus #3 mit 1.278 Zellen: `200 + 4 * 1.278 = 5.312` + `12 Blöcke * 200 = 2.400` = `7.712` Einheiten) das gesamte Budget. In `haus-r1.json` erreichen `16/31` Rückführungsschritte `>= 5.000` Arbeitseinheiten, `14/31` führen exakt **1 Körper** zurück (Schnitt **2,65 Körper/Welle**; `halle-r1`: **1,20**; `turm-r1`: **1,71**). So werden 63 ruhende Hauskörper auf **24 Wellen** gedehnt.
  2. **Harte, unbemerkte Obergrenze bei 1.450 Zellen:** Zeile 1561 vergleicht `charge` gegen `work.remaining()` (max. `6.000`). Für jeden Körper mit `cells > 1.450` gilt `200 + 4 * cells > 6.000` → er wird **in jedem Schritt still übersprungen**, selbst bei leerer Welt! `MAX_RETURN_UNITS = 8_000` (1.950 Zellen) ist bei Budget `6.0` totes Recht; in `retirement_diagnostics()` (`physics.rs:1725-1731`) werden Körper mit `1.451..1.950` Zellen sogar fälschlich als `"waitingForBudget"` gemeldet, obwohl das Budget sie nie zulassen wird.
  3. **Stapel-Serialisierung & dauerhafte Blockade durch `rests_on_body`:** Ein schlafender Körper auf einem anderen schlafenden Körper darf nicht zurückgeführt werden, solange er keinen direkten Geländekontakt mit `normal.y > 0.25` hat (`physics.rs:1657-1668`). Ein Stapel aus *k* Körpern erzwingt *k* getrennte Weck-Wellen (≥ *k* Sekunden). Liegt ein kleiner Körper (< 1.450 Zellen) auf einem dauerhaft blockierten Großkörper (> 1.450 Zellen), bleibt er **für immer** ein dynamischer Körper (`waitingForSupportingBody`).
- **Rohdaten-Beleg `[BELEGT]`:**
  - Kein einziger zurückgeführter Körper in allen 5 Läufen überschreitet 1.450 Zellen (`haus`: max. 1.416; `halle`: 1.332; `turm`: 876; `repeat-sphere`: 481).
  - Im `haus-r1.json` bleiben am Ende 11 Körper mit zusammen 11.825 Zellen (Ø **1.075 Zellen**!) zurück — weil der Durchschnitt unter 1.450 liegt, müssen darunter zwingend kleinere Körper sein, die durch `rests_on_body` auf einem >1.450-Zellen-Körper (oder außerhalb der Gelände-Bounds) blockiert sind.

---

### U3 · Geometrische Destabilisierung & Warmstart-Abriss beim Einzelkörper-Rastern
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` · Sehr hoch (verwandelt 0,5-s-Weckwellen im Haus in 1,5–4,3-s-Nachrutsch-Kaskaden)**
- **Codestellen:**
  - `engine/hestia-core/src/retirement.rs:15-16` (`PLACEMENT_RADIUS = 2` → bis 0,25 m Suchradius), `:26-49` (`Blocker::overlaps`), `:40` (`Cuboid::new(CELL_SIZE * 0.5 - self.tolerance)`), `:57-110` (`rasterize`), `:112-171` (`nearest_free`)
  - `engine/hestia-core/src/physics.rs:1698` (`tolerance: allowed_linear_error() = 0.005 m`)
  - `candidate/source/src/geometry/narrow_phase/pair_update.rs:120-125` (`ColliderChanges::SHAPE` schließt Contact-Recycling aus), `:431-436` (`rigid.workspace = None` bei `SHAPE`-Änderung)
  - `candidate/source/src/geometry/contact_clustering.rs:134` (`match_eps_sq = prediction_distance²` = `(0,02 m)²`)
- **Mechanismus `[BELEGT]` + `[VERMUTET]`:**
  1. `[BELEGT]` Ein gedreht ruhender Körper wird in `retirement::rasterize` zellweise auf das achsenparallele 0,125-m-Gitter gerundet und bei Belegung um bis zu 2 Zellen (`0,25 m`) verschoben (`nearest_free`). Nicht platzierbare oder ungestützte Zellen werden zu Partikeln oder direkt entfernt (`haus-r1`: 129 entfernte + 63 Partikelzellen; `halle-r1`: 216; `turm-r1`: 65 + 10; `repeat-sphere-r1`: 1.418 + 297).
  2. `[BELEGT]` `Blocker::overlaps` schrumpft die Testzelle um `tolerance = 5 mm` (`retirement.rs:40`), erlaubt also bis zu **5 mm Eindringung** eines neu gerasterten Geländevoxels in einen benachbarten dynamischen Körper.
  3. `[BELEGT]` Der anschließende Terrain-`set_shape()` löscht den Narrow-Phase-Workspace (`pair_update.rs:435`), erzwingt eine volle Voxel-Voxel-Kontaktneuberechnung ohne Recycling und verliert Warmstart-Impulse überall dort, wo verschobene Gitterflächen > 20 mm von den alten Kontaktpunkten abweichen (`contact_clustering.rs:134`).
  4. `[VERMUTET — stark gestützt durch Rohdaten]` Körper, die auf oder an der glatten gedrehten Fläche des zurückgeführten Körpers lehnten, erleben gleichzeitig (a) Stützverlust durch abgerundete/entfernte Zellen (Nachkippen) und (b) harte 60-Hz-Penetrations-Korrekturstöße gegen die neuen statischen Gitterstufen (`static_contact_softness = 60 Hz`).
- **Rohdaten-Beleg `[BELEGT]`:**
  - `haus-r1.json`:
    - Schritt **911** (Rückführung von #93 mit 716→700t/16r, #125, #122): weckt 63 Körper, `mov = 10`, löst in Schritt 965 ein Nachrutschen bis **`8.854 mm/s`** (`substeps = 5`) aus → Wachphase dauert **259 Schritte (4,32 s)**!
    - Schritt **1.200** (Rückführung eines einzigen Körpers #3 mit 1.278→1.270t/8r): `mov` springt von `0` auf **31 bewegte Körper**, Wachphase **94 Schritte (1,57 s)**.
    - Schritt **1.392** (Rückführung #54, #51, #41): löst in Schritt 1.455 eine Bewegungswelle von **37 bewegten Körpern** aus → Wachphase **121 Schritte (2,02 s)**.
    - Schritt **1.858** (Rückführung von nur 3 Kleinkörpern 28/37/19 Zellen): löst **166 Schritte (2,77 s)** Wachphase aus!
  - `turm-r1.json`: Rückführung in Schritt 603/615 (#16 mit 39→10t/29r!) destabilisiert einen aufliegenden Körper → Nachsturz mit **`26.319 mm/s`** (`substeps = 8`) bis Schritt 746.

---

### U4 · Bias-Positionskorrektur ohne Deadzone + Voxel-Voxel-Manifold-Springen (Mikrozuckungen)
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` · Hoch (Hauptursache für sichtbare Mikrozuckungen, `qPose` von 1.000–16.000 mm/s und langes Auslaufen in `repeat-sphere` sowie `haus` 1.858–2.023)**
- **Codestellen:**
  - `candidate/source/src/dynamics/integration_parameters.rs:57-75` (`contact_defaults = (30 Hz, ζ=10)`, `contact_static_defaults = (60 Hz, ζ=10)`), `:261-276`, `:417-427` (`normalized_allowed_linear_error = 0.005`, `normalized_max_corrective_velocity = 3.0`, `normalized_prediction_distance = 0.02`, `normalized_contact_recycle_distance = 0.05`)
  - `candidate/source/src/dynamics/solver/contact_constraint/contact_with_twist_friction.rs:484-490` (`rhs_bias = (dist * erp_inv_dt).simd_clamp(-max_corrective_velocity, 0.0)` — ausdrücklich *ohne* Deadzone!)
  - `candidate/source/src/dynamics/solver/staged_island_solver/worker.rs:616-693` (Biased-Pass + Positionsintegration mit Bias-Geschwindigkeit) und `:713-728` (Unbiased-Relax-Pass entfernt Bias aus `rb.vels`)
  - `candidate/source/src/dynamics/solver/staged_island_solver/solve.rs:98-100` (`friction_in_bias_pass = false`: Reibung wirkt nur im Relax-Pass, nicht im Biased-Pass)
  - `candidate/parry3d/src/query/contact_manifolds/contact_manifolds_voxels_voxels.rs:79` (`domain_margin = (r1+r2)*10 = 1.25 m`), `:196-229` (`test_voxel = radius + 0.01 m`, Interior-Penetrationsfilter)
  - `candidate/source/src/geometry/contact_clustering.rs:14, 39, 134` (`COS_MERGE_ANGLE = 0.996`, `dedup_eps = 0.005 m`, `match_eps = 0.02 m`)
  - `candidate/source/src/geometry/manifold_reduction.rs:14-75` (`reduce_manifold_naive` ankert am tiefsten Einzelpunkt `selected[0]`)
- **Mechanismus `[BELEGT]` + `[VERMUTET]`:**
  1. `[BELEGT]` Im TGS-Soft-Solver (4 interne Substeps pro Schritt, `num_solver_iterations = 4`, `dt_sub = 1/240 s`) gilt für statische Kontakte `erp_inv_dt ≈ 17,5 s⁻¹` und für dynamische Kontakte `erp_inv_dt ≈ 9,1 s⁻¹`. Weil `allowed_linear_error` im Bias **nicht** abgezogen wird (`contact_with_twist_friction.rs:485-489`), erzeugt jede noch so kleine Überlappung eine Korrekturgeschwindigkeit im Biased-Pass (bis `3,0 m/s`), die in die **Pose integriert** wird (`worker.rs:688`), anschließend aber im Relax-Pass (`worker.rs:713-728`) aus der **Geschwindigkeit `rb.vels` wieder herausgelöst** wird.
  2. `[BELEGT]` Genau dieses Muster wurde bereits in `kern/STATUS.md:18` gemessen (Körper mit `linvel = 0,014 m/s`, aber `9,3 mm` Posenverschiebung/Schritt bei 82 mm Körper-Körper- und 14 mm Gelände-Überlapp).
  3. `[BELEGT]` Im `haus-r1.json` (Schritte **1.925–2.024**, 100 Schritte = 1,67 s) bleiben 20 Körper wach bei `mov = 0..1` (teils 10+ Schritte in Folge `mov == 0`), während `maxQuietPoseDeltaMmPerSecond` durchgehend zwischen **1.526 und 2.292 mm/s** oszilliert! Im `repeat-sphere-r1.json` (Schritte 1.218–2.415) liegt `maxQuietPoseDeltaMmPerSecond` in **801 von 1.198 Schritten > 250 mm/s** und in **571 Schritten > 1.000 mm/s** (Spitze **16.309 mm/s**).
  4. `[VERMUTET]` Bei verzahnten, gezackten 0,125-m-Voxel-Körpern kommen drei Geometrieeffekte hinzu:
     - `reduce_manifold_naive` startet am tiefsten Punkt (`selected[0]`); bei minimalem Kippeln springt das 4-Punkt-Stützpolygon zwischen entfernten Voxelkanten, wodurch `transfer_warmstart_data` den Warmstart-Impuls verliert (`match_eps = 20 mm`).
     - `normalized_contact_recycle_distance = 0.05 m` (40 % einer Voxelbreite!) friert Hebelarme `solver_dp1/2` relativ lange ein und löst beim Überschreiten eine schlagartige Neuberechnung aller Voxel-Manifolds aus.
     - `test_voxel = radius + 0.01 m` (16 % des 62,5-mm-Halbvoxels) lässt Nachbarvoxel-Kontakte überlappen; fehlende Reibung im Biased-Pass (`friction_in_bias_pass = false`) erlaubt tangentiales Ausweichen während der Penetrationskorrektur.

---

### U5 · Fragile Schlaf-Entprellung, 1-Schritt-Lag, Origin-Doppelzählung & Ganz-Insel-Geiselhaft
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` · Hoch (verlängert Wachphasen um 1–5 s pro Störung und prägt `repeat-sphere` massiv)**
- **Codestellen:**
  - `engine/hestia-core/src/physics.rs:27-28` (`QUIET_CONTACT_STEPS = 8`, `QUIET_CONTACT_GRACE_STEPS = 30`), `:251-294` (`update_sleep_threshold`), `:639-642` (Aufruf **nach** `step_physics`), `:684-713` (`step_physics` mit bis zu 8 äußeren Substeps), `:1981-1995` (`pose_delta_mm_per_second`)
  - `candidate/source/src/dynamics/rigid_body_components.rs:512-534` (`max_extent`), `:1441-1502` (`RigidBodyActivation::update_energy`, insbes. `:1486-1501`)
  - `candidate/source/src/geometry/contact_pair.rs:389-412` (`relative_pose_drift`)
  - `candidate/source/src/dynamics/island_manager/persistent.rs:33` (`SPLIT_RETRY_COOLDOWN = 16`), `:204-208`, `:507-538` (`observe_body_for_sleep`, `finish_sleep_scan`)
  - `candidate/source/src/dynamics/island_manager/local_split.rs:275-293` (Hot-Hot-Removals erhöhen `constraint_remove_count` und blockieren Inselschlaf)
  - `candidate/source/src/dynamics/rigid_body.rs:249-252` (`activation_mut` setzt `RigidBodyChanges::SLEEP`) + `rigid_body_set.rs:458-463` (`IndexMut` markiert `modified_bodies`) + `island_manager/manager.rs:302` (`bump_active_set_epoch`)
- **Mechanismus `[BELEGT]`:**
  1. **Harter Timer-Reset ohne Entprellung:** In `RigidBodyActivation::update_energy` (`rigid_body_components.rs:1497-1501`) setzt ein **einziger** Schritt mit `drift * 0.5 >= linear_threshold * dt` den Zähler `time_since_can_sleep` sofort auf **`0.0`**. Bei `time_until_sleep = 0.5 s` reichen alle 29 Schritte ein Mini-Zuckimpuls, um einen Körper endlos wach zu halten.
  2. **1-Schritt-Lag & harter Reset in `update_sleep_threshold`:** `update_sleep_threshold` läuft **nach** `step_physics()` (`physics.rs:641`). Steigt `pose_delta` durch eine Korrekturspitze (z. B. `haus-r1` Schritt 1.985: `1.631 -> 2.292 mm/s`), hat Rapier bereits gegen den *alten* Schwellenwert geprüft und `time_since_can_sleep = 0.0` gesetzt. Außerdem löscht jeder einzelne Schritt mit `linear > 0.25` oder `angular > 0.6` (`physics.rs:255, 274-280`) sofort `quiet_contact_steps = 0` und `contact_drift_mm_per_second = 0.0`, sodass der Körper 8 neue ruhige Schritte warten muss, bevor die Korrektur-Toleranz wieder greift.
  3. **Origin-statt-CoM-Doppelzählung:** Hestia legt den RigidBody-Ursprung `pose.translation` in die minimale Bounding-Box-Ecke `origin` (`physics.rs:1096, 1419`), nicht in den Schwerpunkt. `relative_pose_drift(&prev_pose, pose, max_extent)` (`contact_pair.rs:389-412`) addiert `(cur.translation - base.translation).length()` + `2 * sin(Δθ/2) * max_extent`. Da sich die Ecke bei reiner Drehung um den Schwerpunkt bereits um `Δθ * |com - origin|` bewegt, wird Mikro-Rotation bis zu **~1,5–2× doppelt gezählt** (dasselbe gilt für die Metrik `pose_delta_mm_per_second` in `physics.rs:1981-1995`).
  4. **Substep-Diskrepanz:** Wenn `step_physics()` in Bauwerksszenen 2–8 äußere Substeps fährt (`physics.rs:700-713`), prüft Rapier jeden Substep gegen `threshold * (dt / substeps)`, während `update_sleep_threshold` nur die über den Gesamtschritt gemittelte Posenrate kennt.
  5. **Ganz-Insel-Geiselhaft & verzögerter Split:** `persistent.rs:513` verlangt, dass **jedes** Mitglied der persistenten Insel schlaffähig ist (`slot.1 &= eligible`), und `persistent.rs:532` sperrt den Schlaf bei `constraint_remove_count > 0 && bodies.len() > 1` bis zum globalen Split (max. 1 Insel/Schritt, `SPLIT_RETRY_COOLDOWN = 16`). Rohdaten-Beleg: In `haus-r1` Schritte 1.410–1.490 hält **1 bewegter Körper** `37` ruhige Körper über 80 Schritte wach; in Schritte 1.925–2.024 halten `0–1` Körper eine 20-Körper-Insel über 100 Schritte wach.
  6. **Nebenbefund (Cache-Invalidierung):** Jeder Aufruf von `physics.bodies[self.handle].activation_mut()` (`physics.rs:290-292`) setzt `RigidBodyChanges::SLEEP` (`rigid_body.rs:250`), wodurch im Folgeschritt `bump_active_set_epoch()` (`manager.rs:302`) und `ccd_solver.invalidate_fixed_targets_cache()` (`substep.rs:396`) ausgelöst werden (weckt zwar dank `strong = false` nicht neu, zwingt aber den Solver-Cache zum Neuaufbau).

---

### U6 · Geringe lineare Dämpfung & volumenabhängig schwache Rotationsdämpfung großer Stücke
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` (Parameter) / `[VERMUTET]` (Wirkanteil) · Mittel (sekundär gegenüber U1–U5; relevant für die 2–4 s Auslaufzeit vor dem ersten Vollschlaf)**
- **Codestellen:**
  - `engine/hestia-core/src/physics.rs:1902-1909` (`linear_damping(0.35)`, `angular_damping(4.0 / volume_m3.cbrt().max(1.0))`)
  - `engine/hestia-core/src/physics.rs:366, 440, 1830` (`friction(0.8)`), `candidate/source/src/geometry/collider_components.rs:246-255` (`restitution: 0.0` Default — **Entlastung:** Restitution ist bereits `0.0` und trägt **nicht** zum Nachhüpfen bei!)
  - `candidate/source/src/dynamics/rigid_body_components.rs:859-865` (`v / (1 + dt * damping)`), `staged_island_solver/worker.rs:974` (Dämpfung einmal am Schrittende angewendet)
- **Mechanismus:**
  - `[BELEGT]` `linear_damping = 0.35` entspricht einer Zeitkonstante von `2,86 s` (Halbwertszeit ~`2,0 s`, nur `0,58 %` Abbau pro Schritt). Für große Bruchstücke (z. B. 10.000 Zellen = `19,5 m³`, `cbrt = 2,69`) sinkt `angular_damping` auf `1,49` (statt `4,0` bei ≤ 512 Zellen).
  - `[VERMUTET]` Flach gleitende oder langsam wippende Trümmerstücke brauchen dadurch nach Ende des eigentlichen Einsturzes unnötig lange, bis ihre Restgeschwindigkeit unter die Schlafschwelle abklingt; gleichzeitig verhindert ein zu hoher *globaler* Dämpfungswert unrealistisch langsamen freien Fall (daher darf Dämpfung nur gezielt bei Kontakt & kleiner Geschwindigkeit steigen).

---

### U7 · Visuelle Verstärkung im Browser-Renderer (Körper-Färbung & 0,5-mm-Historien-Schwelle)
- **Status / Wahrscheinlichkeit:** **`[BELEGT]` · Wahrnehmungs-Verstärker (kein Physikfehler, erklärt aber die hohe Sichtbarkeit des Problems)**
- **Codestellen:** `apps/weltraum-browser/src/engine-v2/renderer.ts:44-53` (`historyMovementLimit = 0.0005` m = 0,5 mm) sowie `engine/hestia-core/src/physics.rs:1561, 1570` (dauerhafte Restkörper).
- **Mechanismus `[BELEGT]`:** Jede Mikrozuckung `>= 0,5 mm` verwirft die Beleuchtungshistorie im Renderer (`renderer.ts:46-53`). Gleichzeitig bleiben alle Körper, die wegen U1/U2 verzögert oder wegen `cells > 1.450` / `rests_on_body` gar nicht ins Gelände zurückkehren, dauerhaft in der vom Gelände abweichenden Körperfarbe sichtbar.

---

## (2) Konkrete Verbesserungen (geordnet nach Wirkung und Risiko)

Alle Vorschläge halten die nicht verhandelbaren Regeln aus `AGENTS.md` (kein Positions-Snap, kein Velocity-Zero-Shortcut) und `SCHNITTSTELLE.md` (Wiederholbarkeit nach deterministischem Arbeitsbudget, exakte Zell-/Massenbilanz, `maxTerrainPenetrationM <= 0,25 m`, Schrittzeitspitzen `<= 25 ms`) strikt ein.

### Übersichtstabelle

| Prio | Maßnahme | Adressiert | Erwartete Wirkung (Haus ab `t_vis` / gesamt) | Risiko | AGENTS.md-Konformität |
|---|---|---|---|---|---|
| **V1** | **Verbund-Rückführung schlafender Stapel/Inseln + selektives Wecken + mehrstufige Großkörper-Rückführung** | U1, U2, U3 | **Sehr hoch:** streicht ~22–25 s der 26,3 s Nachlaufzeit (`haus`: 36,7 s → ~11–12 s; `halle`: 7,85 s → ~3,2 s; `turm`: 13,87 s → ~7,5 s) | **Niedrig–Mittel** | Voll konform (keine Snaps/Zero-Shortcuts; nur schlafende Körper) |
| **V2** | **Leckende Ruhe-Entprellung (Leaky-Integrator) + CoM-Drift + Lag-freie Schwellen-Nachführung** | U5 | **Hoch:** eliminiert 1–4 s „Quiet-Awake“-Hänger (`haus` 1.858–2.023, `repeat-sphere` -5 bis -10 s) | **Niedrig** | Voll konform (Schlaf-Kriterium statt Geschwindigkeits-Abkürzung) |
| **V3** | **Stetige Kontakt-Auslaufdämpfung (C¹-Rampe bei Kontakt & kleiner Geschwindigkeit)** | U6, U4 | **Mittel–Hoch:** verkürzt Auswippen/Ausgleiten um ~1–2 s ohne Veränderung von Fall/Bruch | **Niedrig** | Voll konform (stetige physikalische Dämpfung, kein Zero-Shortcut) |
| **V4** | **Voxel-Kontakt- & Solver-Feintuning (Mini-Slop 1–2 mm, engeres Prediction/Recycling, Warmstart-Bonus)** | U4 | **Mittel–Hoch:** drückt `qPose`-Zuckungen von 1.500–16.000 mm/s auf < 50 mm/s | **Mittel** | Voll konform; erfordert Re-Verifikation von `Haufen` & `maxTerrainPenetrationM` |
| **V5** | **Rückführungs-Toleranz (`Blocker::overlaps`) & Insel-Split-Cooldown straffen** | U3, U5 | **Mittel:** verhindert Wegschießen benachbarter Körper und verkürzt Insel-Trennung | **Niedrig–Mittel** | Voll konform |

---

### V1 · Verbund-Rückführung schlafender Körper ohne Fremd-Wecken & mehrstufige Großkörper-Rückführung *(Priorität 1)*
- **Algorithmus & Parameter:**
  1. **Verbund-Planung statt `rests_on_body`-Serialisierung (`physics.rs:1534-1591`):**
     - Alle schlafenden Körper mit `sleeping_steps >= RETURN_AFTER_STEPS` (reduzierbar von `30` auf **`12–15` Schritte = 0,20–0,25 s**, da Rapier zuvor bereits `0,5 s` Ruhe bestätigt hat) werden nach ihrer persistenten Insel (`physics.islands.persistent_island_of`) bzw. ihrem Kontaktgraphen gruppiert.
     - Ist eine ganze schlafende Komponente rückführbar (alle Mitglieder schlafen, alle im gültigen Geländebereich, `away_from_queued_terrain`), wird sie **als geordneter Verbund von unten nach oben** (aufsteigend nach `min.y`, wie heute in `physics.rs:1554`) gegen denselben temporären Gelände-Zwischenstand gerastert. Ein schlafender Körper A auf einem ebenfalls schlafenden, im selben Verbund zurückgeführten Körper B fällt **nicht** mehr unter `rests_on_body()`, sondern ankert in `retirement::rasterize` direkt an den gerade gerasterten Zellen von B!
  2. **Mehrstufige, budgettreue Vorbereitung für große Körper & Verbünde (analog `BodyFracture::advance` in `impact.rs:265-332`):**
     - Statt `charge > work.remaining()` Körper > 1.450 Zellen dauerhaft zu blockieren (`physics.rs:1561`), bereitet ein `PendingReturnBatch` (deterministisch am `WorkBudget` abgerechnet, z. B. 4 Zellen pro Einheit) die Rasterung schlafender Körper/Verbünde über 1–N Schritte vor, **ohne** die Körper aus Rapier zu entfernen. Wacht ein Körper des Batches während der Vorbereitung durch eine echte externe Störung auf, wird der Batch deterministisch verworfen.
     - Erst wenn alle Zellen des Verbunds fertig gerastert sind, erfolgt der **atomare Commit**: alle Körper des Verbunds werden gemeinsam aus Rapier entfernt, ihre Zellen per `weld_insert` ins Gelände eingetragen, und `rebuild_terrain_colliders` läuft **genau einmal** für den gesamten Verbund.
  3. **Gezieltes Wecken statt 16³-Block-Keule (kleine, gekapselte Rapier-Erweiterung):**
     - In `rebuild_terrain_colliders` (`physics.rs:1826`) eine Methode (z. B. `set_shape_keep_sleep` oder Filterung in `pair_management.rs:245-263`) nutzen, sodass das Neuaufbauen eines 2×2×2-m-Geländeblocks **nicht** blind alle schlafenden Körper weckt, die diesen Block berühren — sondern Hestia weckt explizit nur solche noch vorhandenen Körper mit `wake_up(..., true)`, deren AABB + `prediction_distance` tatsächlich eine der *veränderten* (hinzugefügten/entfernten) Zellen berührt.
     - Bei Rückführung einer **kompletten schlafenden Insel** ist ohnehin kein schlafendes Inselmitglied mehr übrig, das geweckt werden könnte!
- **Erwartete Wirkung `[VERMUTET — direkt aus Rohdaten extrapoliert]`:**
  - `haus`: Nach erstem Vollschlaf (Schritt 683, +10,37 s) gehen alle rückführbaren Körper in 1–2 budgetierten Wellen innerhalb von **~0,5–1,5 s** ins Gelände über statt in 17 Weck-Zyklen über 26,3 s (inkl. der 11 Großkörper, falls Großkörper-Rückführung gewünscht ist).
  - `halle`: Von 7,85 s auf **~3,1–3,5 s** (-4,5 s).
  - `turm`: Von 13,87 s auf **~7,2–8,0 s** (-6,0 s, weil auch der Rückführungs-Nachsturz bei Schritt 615 entfällt).
- **Nebenwirkungen:**
  - *Optik:* Keine sichtbaren Sprünge, weil ein ganzer ruhender Stapel in einem Schritt vom Körper-Mesh ins Gelände-Mesh wechselt, statt schichtweise wegzubrechen und die oberen Stücke kippen zu lassen. (Bei gedrehten Großkörpern > 2.000 Zellen beachten: Rasterung auf 0,125 m erzeugt Treppenstufen — prüfen, ob riesige gedrehte Platten wie das Hallendach tatsächlich gerastert werden sollen oder ab einer bewussten Größenschwelle als schlafender Körper bleiben und nur optisch im Renderer ruhig/geländefarben dargestellt werden dürfen; laut `SCHNITTSTELLE.md:11` ist `renderer.ts` allerdings aktuell gesperrt.)
  - *Wiederholbarkeit:* 100 % deterministisch (sortierte Kandidaten, festes `WorkBudget`, keine Zeitmessung im Pfad).
  - *Kosten:* `returnColliderMs` fällt drastisch (statt 31× Block-Neuaufbau im Haus nur noch 2–5×); `totalMs` bleibt durch mehrstufige Vorbereitung unter 25 ms.
  - *AGENTS.md:* Voll konform (kein Snap, kein Velocity-Zero-Shortcut; physisch betroffene wache/tangierte Körper bleiben regulär simuliert).

---

### V2 · Leckende Ruhe-Entprellung, CoM-basierte Driftmessung & Lag-freie Schwellen-Nachführung *(Priorität 2)*
- **Algorithmus & Parameter:**
  1. **Asymmetrischer Leaky-Integrator in Rapier (`rigid_body_components.rs:1497-1501`):**
     - Statt `else { self.time_since_can_sleep = 0.0; }`:
       - Wenn `drift * 0.5 < 2.0 * linear_threshold * dt` **und** `sq_linvel <= (0.10 * length_unit)²` **und** `sq_angvel <= 0.25²` (typische Kontaktkorrektur-Spitze ohne echte Körperbewegung): `self.time_since_can_sleep = (self.time_since_can_sleep - 2.0 * dt).max(0.0);` (Entprellung).
       - Nur oberhalb dieses Bandes (echte Bewegung / Stoß): harter Reset `self.time_since_can_sleep = 0.0`.
  2. **CoM-Pose statt Origin-Ecke in `update_energy` (`island_manager/manager.rs:378`, `rigid_body_components.rs:1486`):**
     - `let pose = Pose::from_parts(rb.mprops.world_com, rb.pos.position.rotation);` an `update_energy` übergeben (Initialwert `sleep_prev_pose` beim Einfügen/Wecken analog auf CoM-Pose setzen).
     - Behebt die 1,5–2× Überschätzung von Rotations-Drift bei Körpern mit großem `|local_com|` (in Hestia liegt `origin` immer an `bounds.min`, `local_com ≈ size/2`).
  3. **`update_sleep_threshold` (`physics.rs:251-294`) entkoppeln und glätten:**
     - `contact_drift_mm_per_second` als geglättete Hüllkurve mit Abklingfaktor (z. B. `max(pose_rate, old * 0.96)`) führen und bei moderatem Zucken (`linear <= 0.25`) nicht hart auf `0` werfen, sondern `quiet_contact_steps` nur dekrementieren.
     - Den Schwellenwert **ohne** `RigidBodyChanges::SLEEP` / `active_set_epoch`-Bump aktualisieren (dedizierter Setter in Rapier, der nur `normalized_linear_threshold` schreibt, wenn `!sleeping`) und für `substeps > 1` die maximale Substep-Drift statt nur der Outer-Step-Drift berücksichtigen.
  4. **Moderate `time_until_sleep`:** Für Trümmerkörper in `insert_fragment` (`physics.rs:1914-1917`) `time_until_sleep` von `0.5 s` auf **`0.35 s`** (21 Schritte) setzen (nur in Kombination mit dem Leaky-Integrator, damit keine zu früh schlafenden Körper in der Luft entstehen — zusätzlich gilt: `update_sleep_threshold` hebt die Schwelle ohnehin erst bei aktivem Kontakt an!).
- **Erwartete Wirkung `[VERMUTET]`:**
  - Verkürzt „Quiet-Awake“-Schleifen (wie `haus` 1.858–2.023 = 2,77 s und `repeat-sphere` 1.218–2.048 = 13,8 s) um **50–80 %**.
  - Zusammen mit V1 sinkt die Zeit nach Ende sichtbarer Bewegung zuverlässig in den **1–2-s-Zielkorridor**.
- **Nebenwirkungen:**
  - *Optik:* Keine sichtbaren Sprünge (Körper müssen weiterhin geringe reale Geschwindigkeit haben).
  - *Wiederholbarkeit:* Voll deterministisch (reine Arithmetik auf deterministischen Posen/Geschwindigkeiten).
  - *Kosten:* **Negativ (spart CPU!)**, da weniger aktive Schritte und kein `active_set_epoch`-Invalidate mehr pro Schritt.
  - *AGENTS.md:* Voll konform.

---

### V3 · Stetige, kontaktgebundene Auslaufdämpfung („Settling Damping“) *(Priorität 3)*
- **Algorithmus & Parameter:**
  - In `physics.rs` vor `step_physics()` für jeden wachen Körper (`self.haufen.is_none()`):
    - Prüfe aktiven Kontakt (`contact_pairs_with(collider).any(|p| p.has_any_active_contact())`).
    - Berechne charakteristische Oberflächengeschwindigkeit `v_surf = linvel.length() + angvel.length() * max_extent`.
    - Definiere glatten Rampenfaktor `t = smoothstep(0.50, 0.12, v_surf)` (0 für `v_surf >= 0,50 m/s` oder ohne Kontakt; stetig bis 1 für `v_surf <= 0,12 m/s` im Kontakt):
      - `linear_damping = 0.35 + 2.65 * t` (Bereich `0,35 .. 3,0`, Zeitkonstante am Auslaufende `0,33 s` statt `2,86 s`).
      - `base_ang = 4.0 / volume_m3.cbrt().max(1.0)`; `angular_damping = base_ang + (6.0 - base_ang).max(2.0) * t` (Bereich `base_ang .. 6,0–8,0`).
    - Schreiben über direkten Nicht-Wake-Setter (ohne `RigidBodyChanges::SLEEP`/`modified_bodies`-Overhead).
- **Erwartete Wirkung `[VERMUTET]`:**
  - Reduziert langsames Ausgleiten und Wippen großer Bruchstücke (insbesondere Dach-/Wandstücke in `haus`, `turm`, `halle`) um **~0,5–2,0 s**, ohne freien Fall oder Aufprallenergie anzutasten.
- **Nebenwirkungen:**
  - *Optik:* Natürliches, „steinig-gedämpftes“ Ausrollen statt gummiartigem Nachschaukeln; kein plötzliches Einfrieren, da C¹-stetig.
  - *Physik-Invarianten:* Im freien Fall (kein Kontakt) und bei hohen Geschwindigkeiten (`> 0,5 m/s`) exakt `t = 0` → `platte`-Absenkung (0,498 m), `halle`-Fall (4,0 m), `turm`-Kippwinkel (90,1°) und Aufprallbrüche bleiben **unverändert**.
  - *Wiederholbarkeit / Kosten:* Deterministisch; vernachlässigbare Kosten (1 Kontakt-Check + 2 `f32`-Operationen pro wachem Körper).
  - *AGENTS.md:* Voll konform (`apply_damping` ist stetige Dämpfung, ausdrücklich kein Velocity-Zero-Shortcut).

---

### V4 · Voxel-Kontakt- & Solver-Parameter gegen Mikrozuckungen *(Priorität 4 — höheres Tuning-Risiko)*
- **Algorithmus & Parameter:**
  1. **Sanfter Mikro-Bias-Slop in `contact_with_twist_friction.rs:488-489` (und Coulomb-Analog):**
     - Statt hart `dist * erp_inv_dt` ab `dist = 0`: kleiner Slop `bias_slop = 0.0015 * length_unit` (1,5 mm; deutlich kleiner als `allowed_linear_error = 5 mm`) oder quadratische Abflachung im Bereich `[-0.002, 0]` → `effective_dist = (dist + bias_slop).min(0.0)`.
     - Begründung: Verhindert, dass zwei gegenüberliegende/verzahnte Voxel-Kontakte sich bei 0,2–1,5 mm Restüberlappung im Biased-Pass gegenseitig aufschaukeln (`maxQuietPoseDeltaMmPerSecond` von > 1.000 mm/s!).
  2. **Voxel-skalierte Prediction & Contact-Recycling (`physics.rs:435`):**
     - `integration_parameters.normalized_prediction_distance`: von `0.02` (20 mm) auf **`0.01`** (10 mm = 8 % einer 125-mm-Zelle) testen.
     - `integration_parameters.normalized_contact_recycle_distance`: von `0.05` (50 mm = 40 % einer Zelle!) auf **`0.015–0.02`** (15–20 mm) reduzieren, damit Hebelarme nicht über fast eine halbe Voxelbreite einfrieren und dann springen.
  3. **Warmstart-Hysterese in `manifold_reduction.rs:17-23`:**
     - Bei der Wahl des tiefsten Ankerpunkts `selected[0]` einen kleinen Persistenzbonus (z. B. `0,5 mm`) für Punkte vergeben, die bereits `pt.data.warmstart_impulse > 0.0` tragen. Stabilisiert die 4-Punkt-Basis gegen Ecke-zu-Ecke-Flackern.
  4. **Skalierte `test_voxel`-Toleranz in `contact_manifolds_voxels_voxels.rs:196-197`:**
     - Statt festem `+ Vector::splat(1.0e-2)` (10 mm) proportional `radius * 0.05` (~3,1 mm bei 0,125-m-Voxeln) wählen.
- **Erwartete Wirkung `[VERMUTET]`:**
  - Senkt die Korrektur-Posenrate ruhender Körper (`maxQuietPoseDeltaMmPerSecond`) deutlich (Ziel `< 50 mm/s` statt `1.500–16.000 mm/s`), sodass die Hilfskrücke `update_sleep_threshold` (`allowance = drift * 0.0006`) kaum noch greifen muss und das Beleuchtungs-Flackern (`renderer.ts:44`, 0,5-mm-Grenze) verschwindet.
- **Nebenwirkungen & Risiken:**
  - **Mittel:** Der Kommentar in `integration_parameters.rs:261-263` warnt explizit davor, dass ein zu großer Bias-Slop (5 mm) große Stapel (`Haufen`) einsinken und kriechen lässt. Deshalb muss `bias_slop <= 1,5 mm` zwingend gegen `haufen`/`haufen400`/`haufen800` (Ausbrüche = 0, Stapelhöhe) und `maxTerrainPenetrationM <= 0,25 m` (Turm/Halle/Haus) verifiziert werden.
  - Ändert erwartungsgemäß den deterministischen Endzustands-Hash gegenüber Paket 2.3c (bleibt aber in sich 100 % wiederholbar).

---

### V5 · Rückführungs-Toleranz & schnellerer Insel-Split *(Priorität 5)*
- **Algorithmus & Parameter:**
  1. **`Blocker::overlaps`-Toleranz (`retirement.rs:40`, `physics.rs:1698`):** Statt den Blocker-Quader um `5 mm` zu schrumpfen (`CELL_SIZE * 0.5 - tolerance`), `tolerance = 0.0` (oder `-0.001` = 1 mm Sicherheitsabstand) verwenden, damit neu gerasterte Geländezellen niemals in verbleibende aktive Nachbarkörper hineinragen und per 60-Hz-Bias weggeschossen werden.
  2. **Insel-Split-Cooldown (`persistent.rs:33, 206`):** `SPLIT_RETRY_COOLDOWN` für kleine Inseln (`island.bodies.len() <= 256`) von `16` auf **`4` Schritte** senken (und optional bis zu 4 kleine Inseln pro Schritt splitten statt nur 1). So werden abgelöste ruhige Trümmergruppen schneller von einem einzelnen noch rollenden Körper getrennt.
- **Erwartete Wirkung `[VERMUTET]`:** Weniger sekundäre Kicks an Grenzen von Rückführungs-Batches; ~0,3–1,0 s schnellerer Einschlafbeginn bei zerstreuten Trümmern (besonders `repeat-sphere`).
- **Nebenwirkungen:** `tolerance = 0.0` kann minimal mehr `no_room_cells` erzeugen (Bilanz bleibt exakt über `removedCells`/`particleCells`; bei V1-Verbundrückführung treten innerhalb des Verbunds keine Blocker mehr auf, daher vernachlässigbar). Kosten für `<= 256`-Körper-Splits liegen im Mikrosekundenbereich.

---

## (3) Messbares Abnahmekriterium

Alle Kriterien werden automatisiert aus den bestehenden `StepReport`-Feldern (ohne manuelle Sichtprüfung) über die Standardszenen **`haus`**, **`halle`**, **`turm`**, **`platte`** und **`repeat-sphere`** jeweils in **Nativ**, **WASM Scalar** und **WASM SIMD** (mindestens 2 identische Wiederholungen je Bauart) geprüft.

### Definitionen (aus `StepReport`, Takt 60 Hz)
- **`t_last_spawn`**: letzter Schritt mit `newBodies > 0 || impactBodyFragments > 0 || impactTerrainCells > 0`.
- **`t_vis_end` (Ende der sichtbaren Hauptbewegung)**: erster Schritt `>= t_last_spawn`, ab dem über 10 aufeinanderfolgende Schritte (0,17 s) gilt: `movingBodies == 0` und `maxPoseDeltaMmPerSecond <= 50.0` (d. h. max. < 0,83 mm/Frame an der Körperhülle). *(Hinweis: Im aktuellen `haus-r1.json` tritt dies wegen des Rückführungs-Wecksturms und der `qPose`-Zuckungen überhaupt erst nach Schritt 683 bzw. erst am Ende bei Schritt 2.240 stabil ein; für die Zeitmessung dient deshalb zusätzlich die harte Referenz ab `t_last_spawn`.)*
- **`t_rest` (vollständige Ruhe & abgeschlossene Rückführung)**: der kleinste Schritt `t >= t_last_spawn`, ab dem für **alle** Folgeschritte `s >= t` bis Laufende dauerhaft gilt:
  `activeBodies == 0 && movingBodies == 0 && quietAwakeBodies == 0 && returnedBodies == 0 && changedTerrainBlocks == 0 && maxPoseDeltaMmPerSecond <= 1.0`.

### Verbindliche Zielwerte für die Abnahme

| # | Kriterium | Messgröße | Sollwert (Abnahme) | Istwert `native-01` (Haus) |
|---|---|---|---|---|
| **A1** | **Ruhezeit nach Ende sichtbarer Bewegung** | `t_rest - t_vis_end` | **`<= 120 Schritte (2,0 s)`** (Ziel: 1,0–2,0 s) in allen 5 Szenen | ~1.580 Schritte (**26,3 s** nach erstem Vollschlaf) |
| **A2** | **Gesamter Auslauf ab letztem Bruch/Spawn** | `t_rest - t_last_spawn` | `platte <= 90` (1,5 s), `halle <= 180` (3,0 s), `turm <= 180` (3,0 s), `haus <= 300` (5,0 s), `repeat-sphere <= 300` (5,0 s) | `haus`: **1.718 Schritte (28,63 s)**; `halle`: 357 (5,95 s); `turm`: 467 (7,78 s); `repeat-sphere`: 1.192 (19,87 s) |
| **A3** | **Kein Rückführungs-Wecksturm** | Anzahl Übergänge `activeBodies: 0 -> >0` nach erstem Vollschlaf; `maxPoseDeltaMmPerSecond` in Rückführungsschritten | **`<= 2` Weckübergänge** (Ziel: 0–1) und **`maxPose <= 50 mm/s`** während Rückführungen (kein Nachkippen/Wegkicken) | **17 Weckübergänge**, Spitzen bis **8.854 mm/s** (`haus`) bzw. **26.319 mm/s** (`turm`) |
| **A4** | **Keine Mikrozuckungen ruhiger Körper** | `maxQuietPoseDeltaMmPerSecond` in allen Schritten `>= t_last_spawn + 60` mit `movingBodies == 0` | **Max `<= 50 mm/s`**, 99.-Perzentil **`<= 15 mm/s`** | Max **2.292 mm/s** (`haus`), **16.309 mm/s** (`repeat-sphere`) |
| **A5** | **Vollständiger Gelände-Übergang** | `bodyCount` bei `t_rest` (für alle rückführbaren Körper unterhalb ggf. vereinbarter Großkörper-Politik) | **`0` rückführbare Restkörper** (`waitingForSupportingBody == 0`, `waitingForBudget == 0`, `awake == 0`); bei aktivierter mehrstufiger Großkörper-Rückführung `bodyCount == 0` in `haus`/`turm`/`halle`/`repeat-sphere` | `haus`: 11 Restkörper (u. a. durch 1.450-Zellen-Kappung & `rests_on_body`) |
| **A6** | **Exakte Zell- & Massenbilanz** | `balanceErrorSteps` über alle Schritte | **`0`** in 100 % der Schritte | `0` (muss erhalten bleiben) |
| **A7** | **Wiederholbarkeit** | 2×/3× Wiederholung je Bauart (Nativ, Scalar, SIMD) | Identischer `stateHash`, identischer `traceHash`, identische `bodyCount`/`returnedBodies` | Erfüllt (muss erhalten bleiben) |
| **A8** | **Physik- & Leistungs-Schranken** | `maxTerrainPenetrationM`, `longestMs`, `worst60`, `build.ps1 test` | `maxTerrainPenetrationM <= 0,25 m`, `longestMs <= 25 ms`, `worst60 <= 16,7 ms`, alle Kerntests inkl. 72/72 Referenzfälle & `platte` (0,5 m ohne Bruch) grün | `pen <= 0,125 m`; 22 Tests + 72/72 grün |
| **A9** | **Visuelle Ruhe (Browser-Ruhefenster)** | Letzte 600 Schritte & 4 Folge-Bildpaare | `0` abweichende Pixel, `0` neue Meshes, `0` Blockmeldungen | Muss auf RTX & Arc grün bleiben |
| **A10** | **AGENTS.md-Audit** | Diff-Prüfung auf verbotene Abkürzungen | Keine Positions-Snaps (`set_position`/`set_translation` auf dynamische Körper) und kein Velocity-Zero-Shortcut (`set_linvel(0)`/`set_angvel(0)` zum Beruhigen) | Pflichtprüfung im Review |

---

## Zusammenfassung: Belegt vs. Vermutet

| Thema | Belegt (`[BELEGT]`) | Vermutet (`[VERMUTET]`) |
|---|---|---|
| **Wecksturm durch Rückführung** | 17/17 Wecksprünge aus `0` im Haus, 5/5 in Halle, 5/5 im Turm, 4/4 in Repeat-Sphere treten im exakten Schritt von `returnedBodies > 0` auf; Codepfad `set_shape`/`remove_body` → `wake_up(true)` → ganze Insel + `sleeping_since = None` vollständig nachgewiesen. | Genaue Zeitersparnis von V1 (Prognose ~22–25 s im Haus) beruht auf Extrapolation der gemessenen 26,3 s Nachlaufzeit und muss im Build verifiziert werden. |
| **Budget- & Stapel-Engpass** | `charge > work.remaining()` sperrt alle Körper > 1.450 Zellen dauerhaft (`max_ret_body_cells = 1.416`); `rests_on_body()` serialisiert Stapel; 14/31 Rückführungsschritte im Haus schaffen nur 1 Körper. | Welcher exakte Anteil der 11 Restkörper im Haus > 1.450 Zellen vs. `waitingForSupportingBody` ist (im `haus-r1.json` war `retirementDiagnostics = None`, nur für `repeat-sphere` aktiviert in `bin/sprengplatz.rs:184`). |
| **Rückführungs-Destabilisierung** | `movingBodies` springt bei Einzelkörper-Rückführung von `0` auf bis zu `31` (`haus` Schritt 1.200) bzw. löst `8.854 mm/s` (`haus` 965) und `26.319 mm/s` (`turm` 732) aus; `retirement.rs` verschiebt Zellen bis 0,25 m und schrumpft Blocker um 5 mm. | Anteil zwischen Stützverlust (entfernte/abgerundete Zellen) vs. 60-Hz-Bias-Kick durch Blocker-Toleranz vs. Warmstart-Verlust (nur durch Einzelkörper-Trace trennbar). |
| **Mikrozuckungen (`qPose`)** | TGS-Soft hat keinen Bias-Deadzone-Slop (`contact_with_twist_friction.rs:485-490`); `haus-r1` zeigt 100 Schritte lang `mov = 0..1` bei `qPose = 1.526–2.292 mm/s`, `repeat-sphere-r1` 571 Schritte `> 1.000 mm/s`; `STATUS.md:18` bestätigt 82 mm Überlapp bei `linvel = 0,014 m/s`. | Relativer Einzelbeitrag von `reduce_manifold_naive`-Polygon-Springen, `contact_recycle_distance = 0,05 m` und `test_voxel + 10 mm` (erfordert A/B-Messung). |
| **Schlaf-Entprellung & Dämpfung** | Harter Reset `time_since_can_sleep = 0.0`, 1-Schritt-Lag von `update_sleep_threshold`, Origin-statt-CoM-Driftmessung, `linear_damping = 0.35` und `restitution = 0.0` (entlastet!) sind im Code belegt. | Genaue Zeitersparnis von V2 (Leaky-Integrator) und V3 (Kontakt-Auslaufdämpfung) im Zusammenspiel mit V1 sowie Auswirkung eines 1,5-mm-Bias-Slops auf `Haufen`-Stabilität. |
