# Befund n7: Warum halbiert sich das Budget, und warum sind 140 Körper wach ohne Bewegung?

Stand: Kernstand 3fed6c06 (sch1k3), Rapier/Parry aus sch1k2/vendor. Nur gelesen, kein Lauf.
Kürzel: P = sch1k3/engine/hestia-core/src/physics.rs, V = sch1k2/engine/hestia-core/vendor/rapier-r03/src.
BELEGT = im Quelltext gesehen. VERMUTET = Schluss, der noch einen Lauf braucht.

## Frage 1: Woher kommen die 3.000 Einheiten?

- BELEGT: Das Grundbudget ist 6,0 ms mal 1.000 = 6.000 Einheiten (P:121 DEFAULT_WORK_BUDGET_MS; P:2347 work_budget_units).
- BELEGT: Die Stelle ist P:2350-2354. Sind keine "haufen" aktiv und war im Schritt davor `rest.previous_awake >= 80`, gilt `work_budget_units.div_ceil(2)`, also 3.000. Sonst 6.000.
- BELEGT: `previous_awake` ist `report.active_bodies` des Vorschritts (P:1838). Die Zustandsgröße ist also die Zahl wacher Körper im letzten Schritt (Schwelle 80). Bei rund 140 wachen Körpern ist die Schwelle dauerhaft überschritten.
- BELEGT: Der Kommentar P:2349 sagt: "Contact solving gets half the step allowance in dense debris. Admission depends on the current state and never on measured time." Das Halbieren ist also Absicht (Platz für die Kontaktlösung der Physik bei dichtem Schutt).
- BELEGT: Es gibt keinen weiteren Abzug vom Budget. `physics_reserve_ms` (P:2358, 2526-2529) wird nur gemeldet und aus der gemessenen Physikzeit gefüttert. Ich habe keine Stelle gefunden, die ihn vom Budget abzieht. (VERMUTET, weil ich nur nach dem Namen gesucht habe: P:2117, 2289, 2358, 2526-2529 sind alle Treffer in physics.rs.)
- BELEGT: Rückkopplung. Wenig Budget heißt: Schutt bekommt nur `work_available_units / 6` = 500 Einheiten als garantierten Anteil (P:2366). Die Rückführung bekommt den Rest bis `RETURN_PREPARATION_STEP_UNITS` = 5.000 (P:119, 2463-2467). Das passt zu 2.499 Rückführung + 486 Schutt = rund 2.985 (Befund des Planers).
- BELEGT: Wegen P:2350 bleibt das Budget halbiert, solange die Körper wach bleiben. Die Rückführung sollte sie beruhigen; sie wird aber verworfen (siehe Frage 3). Das ist ein Kreis, kein Fehler im Abzug selbst.

## Frage 2: active_bodies und moving_bodies

Definition (BELEGT, P:2537-2558):
- `sleeping` = `rigid.is_sleeping()`. Nicht schlafend zählt als `active_bodies += 1`.
- `quiet` = Linearspeed <= 0,05 m/s (P:52) und Winkelspeed <= 0,1 rad/s (P:53).
- Wach und nicht quiet: `moving_bodies`. Wach und quiet: `quiet_awake_bodies` (P:2554-2555, Feld P:334).
- Es gibt also schon einen Zähler "wach, aber ruhig". Gemessen wurde nur `moving_bodies` = 0. Die 140 sind sehr wahrscheinlich `quiet_awake_bodies` (VERMUTET, der Wert steht nicht im Befund des Planers).

Schlafen (BELEGT):
- Rapier legt nur ganze Inseln schlafen. Eine Insel schläft erst, wenn jeder Körper darin lange genug schlafberechtigt war (V:dynamics/island_manager/manager.rs:422-426). Eine Insel ist die Menge der sich berührenden Körper (Kontakte mit echten Berührpunkten).
- Der Timer jedes Körpers zählt hoch, solange die Posenabweichung unter der Schwelle liegt, sonst auf 0 (V:dynamics/rigid_body_components.rs:1494-1500).
- Hestia stellt die Schwelle auf 1 Zelle/s (P:~560 in insert_prepared_fragment; update_sleep_threshold P:467-535) und die Schlafzeit auf 0,125 s bei "ruhigem Kontakt", sonst 0,5 s (P:51, 524; Rapier-Standard V:rigid_body_components.rs:1375-1377).
- Folge 2b: Ja, aufeinanderliegende Körper halten sich gegenseitig wach. Ein einziger Körper in der Insel, der nicht berechtigt ist, hält die ganze Insel wach. (BELEGT als Regel; dass es hier der Fall ist, VERMUTET.)

Was weckt (2a, BELEGT):
1. Lose Zellen: Jede Änderung einer losen Zelle (Falling, Moved, Deposited) markiert eine Kachel von 4x4x4 Zellen (TILE = 4, P:physics/rubble_collision.rs:11) und `LooseCollision::project` setzt für jede Kachel `set_shape` auf einen feststehenden Collider (physics/rubble_collision.rs:73-97, Aufruf physics/rubble_step.rs:69; ebenso physics/edits.rs:573). Es ist also nicht ein ganzer 16er-Block, sondern eine 0,5-m-Kachel.
2. `set_shape` setzt das Änderungsflag SHAPE (V:geometry/collider.rs:581-584).
3. Im nächsten Schritt weckt Rapier bei jedem so geänderten Collider alle Körper, die im Kontaktgraph mit ihm eine Verbindung haben, mit `wake_up(..., strong = true)` (V:geometry/narrow_phase/pair_management.rs:238-267). Ausnahme nur, wenn der Collider mit `delegate_collider_change_wake` freigegeben wurde. Die Schleife prüft nicht, ob echte Berührpunkte bestehen (P/V: pair_management.rs:255-267 ohne `has_any_active_contact`); sie nimmt alle Paare im Graphen.
4. `wake_up(strong)` setzt `time_since_can_sleep = 0` auch bei schon wachen Körpern (V:rigid_body_components.rs:1420-1426; island_manager/sleep.rs:36). Wacher Körper bleibt also wach, weil sein Schlaf-Timer jedes Mal zurückgesetzt wird, ganz ohne Bewegung. Schlafende Inseln werden ganz geweckt (sleep.rs:44-67).
5. Der Kern gibt die Kachel-Collider NICHT frei: `delegate_collider_change_wake` wird nur an zwei Stellen aufgerufen (P:5096 für zurückgeführte Körper, P:5114 für Gelände-Collider der Rückführung). Grep über src: keine Treffer in rubble_collision.rs. (BELEGT)
6. Gelände-Collider (Blöcke 16x16x16, WIDTH = 16, structure.rs:9): `set_terrain_collider` ruft ebenfalls `set_shape` (P:5784). Außerhalb der Rückführung gibt es keine Freigabe, also dieselbe Wirkung bei Sprengung, Direktbearbeitung oder `install_terrain_colliders` (P:5732). Das trifft laut Befund aber vor allem die Sprengphase.
7. Neue Berührung: Beginnt durch die neue Kachelform ein Kontakt mit Berührpunkten, weckt Rapier die schlafende Seite mit `strong_wake_sleeping_side` (V:narrow_phase/contacts.rs:349-373). Das ist physikalisch richtig und kann ohne Freigabe nicht unterschieden werden.
- Antwort 2a: Ja für lose Zellen (aber pro 4er-Kachel, nicht pro Block), und ja für alle Körper im Kontaktgraph dieser Kachel, auch wenn sie nur im AABB-Bereich liegen. Die genaue Zahl pro Schritt ist VERMUTET, siehe Zähler in Frage 4.

2c Rückführung weckt Nachbarn (BELEGT):
- Beim Zurückführen werden der Collider des Körpers und der Gelände-Collider freigegeben (P:5093-5097, 5111-5115). Das pauschale Wecken beim Entfernen wird damit abgeschaltet (V:pair_management.rs:59 `!externally_woken_colliders.contains`; Beschreibung in vendor/PATCHES.md Abschnitt "Gezieltes Wecken").
- Geweckt werden gezielt nur Schläfer, deren Hülle eine neu belegte Zelle überlappt (`scan.wakes`, P:5265; `wake_up(handle, true)` P:5117-5119), und dabei die ganze Insel. Das ist in einer dichten Halde nicht selten, aber nicht pauschal.
- NEU (BELEGT): `return_body` übergibt Reste als Schutt (`accept_return_batch`, P:5487-5490). Das erzeugt neue lose Zellen und damit weitere Kachel-Wechsel (Punkt 1-4). Jede erfolgreiche Rückführung speist den Kreis.

## Frage 3: Was muss für die Rückführung gelten?

Bedingungen in `begin_retirement` (P:5287-5330, BELEGT):
- Körper schläft; `sleeping_since` mindestens 12 Schritte zurück (RETURN_AFTER_STEPS = 12, P:44).
- nicht `return_budget_blocks(terrain_revision, ceiling)` (P:453-457): wurde früher bei gleichem Geländestand und gleicher Obergrenze wegen Commit-Kosten gestoppt (gesetzt P:4968; Zähler `return_budget_blocked_bodies` P:2549).
- nicht `raster_rejected_at == terrain_revision` (Zähler `rest_retained_geometry_bodies` P:2551).
- kein offener Einschlag auf den Körper; Abstand zu wartendem Gelände (`away_from_queued_terrain`, P:5466-5478).
- Der Stapel enthält alle schlafenden, über echte Kontakte verbundenen Kandidaten (P:5318-5345).
Danach in `advance_retirement` (P:4805-4960):
- Liegt der Körper auf einem nicht gestuften anderen Körper (`rests_on_body_without`), wird er abgelehnt (P:4833-4837, Status "waitingForSupportingBody", P:5594).
- Fremde Körper in Reichweite (`retirement_blockers`, P:5544) verteuern die Rasterung, verhindern sie aber nicht.
- Trägt die Rasterung einen Schläfer nicht, bleibt dessen Stützkette Collider und der Stapel startet neu (P:4934-4952).
- Reicht die Obergrenze nicht für den Commit, wird `return_budget_blocked_at` gesetzt (P:4968).
- Vor jedem Weiterarbeiten gilt `retirement_batch_valid` (P:5392-5430).

Was hier am wahrscheinlichsten zusätzlich blockiert (ordnet nach Wahrscheinlichkeit):
1. (BELEGT im Code, Wirkung VERMUTET) Zu wenige Schläfer. 150 Körper, rund 140 wach: nur etwa 10 schlafen. Nur sie können Kandidaten sein (P:5289-5300). Jede Rückführung beginnt mit ein paar Körpern.
2. (BELEGT im Code, Wirkung VERMUTET) `retirement_batch_valid` prüft zusätzlich zu den Block-Revisionen (P:5399-5403), dass alle Körper in Hüllquader plus Rand (`retirement_nearby`, P:5438-5459) dieselbe Pose und denselben Schlafzustand haben wie beim Start (P:5427-5431). Ein wacher Nachbar, der nur um Mikrometer driftet oder zwischen wach/schlafend wechselt, verwirft den Stapel. Auch das Wecken eines Mitglieds (P:5420-5426: "rigid.is_sleeping() && position == member.pose") verwirft ihn. Das ist ein zweiter Verwerfungsweg neben den Block-Revisionen und wird vom Befund nicht getrennt gezählt.
3. (VERMUTET) `return_budget_blocked_bodies` und `rest_retained_geometry_bodies` sind Schrittbericht-Zähler; den Wert im Lauf des Planers kenne ich nicht.

## Frage 4: Kleinste Änderung und Zähler (nur Beschreibung)

Kleinste Änderung (VERMUTET als wirksam, nicht erprobt):
- In `LooseCollision::project` (physics/rubble_collision.rs:73-97) den Kachel-Collider vor `set_shape` und vor `remove_collider` mit `physics.narrow_phase.delegate_collider_change_wake(handle)` freigeben (der Aufruf existiert, V:narrow_phase/mod.rs:420-422; `finish_collider_change_wakes` läuft schon nach jedem Physikschritt, P:2691) und stattdessen nur Körper wecken, deren Hülle eine geänderte Zelle plus eine Nachbarzelle überlappt, und nur wenn sie schlafen. Genau diese Aufteilung benutzt die Rückführung schon (P:5093-5119, `scan.wakes`).
- Wichtig: Die Freigabe schaltet auch das Wecken bei neuem Kontakt aus (V:contacts.rs:349-352). Ein Schläfer, dem eine Kachel die Auflage nimmt oder auf den eine Zelle fällt, muss deshalb ausdrücklich geweckt werden. Sonst droht ein schwebender Schläfer. Das ist das Risiko dieser Änderung.
- Ein Wecken eines schon wachen Körpers (Timer-Reset) darf nicht mehr stattfinden. Das entfernt den Wach-ohne-Bewegung-Zustand.

Zähler für den Schrittbericht (neue Felder, Namen frei gewählt):
- `wake_tile_changes`: Kachel-Collider pro Schritt, die `set_shape`/Entfernen bekamen.
- `wake_tile_bodies_woken` und `wake_tile_bodies_timer_reset`: Körper im Kontaktgraph dieser Kachel, getrennt nach schlafend (echte Weckung) und schon wach (nur Timer-Reset).
- `wake_terrain_block_changes` und `wake_terrain_block_bodies`: dasselbe für `set_terrain_collider` (P:5781).
- `wake_neighbor_island`: Schläfer, die über `scan.wakes` (P:5265) geweckt wurden, mit Inselgröße.
- `sleep_blocker_island`: je wacher quiet-Körper die Zahl der Körper seiner Insel und ob er selbst schlafberechtigt ist (`is_eligible_for_sleep`), damit "hält durch Nachbarn" bewiesen wird.
- `batch_discard_reason` (Enum-Zähler) in `retirement_batch_valid`: terrain_block, rubble_block, landing_block, deposit_plan, shaft, collider_sources, queued_terrain, impact, member_awake_or_moved, nearby_changed. Ohne diese Aufteilung bleibt offen, ob der Stapel vom Schutt oder von wachen Nachbarn verworfen wird.
- Für Beweis im Lauf: Differenz `quiet_awake_bodies` minus Körper mit `time_since_can_sleep > 0` (Feld `eligible_seconds` gibt es schon in `retirement_diagnostics`, P:5620-5640).

## Lücken
- Kein Lauf; alle Zahlen zu den 140 Körpern stammen vom Planer, nicht von mir.
- Ob der Kontaktgraph auch Paare ohne Berührpunkte der Kachel enthält, habe ich nur aus dem Aufrufcode gefolgert, nicht die Pair-Erzeugung der Broadphase gelesen.
- `retirement_batch_valid` und `physics.rs` Zeilenangaben mit "~" sind ungefähr.

## Nachtrag des Planers (03.12.2026 abends): Die Halbierung im Lauf geprüft

Eigener WASM-Bau des Stands `87f242df` (SIMD), eine Zeile geändert: Die Halbierung des Budgets ab 80 wachen Körpern (`physics.rs`, Anfang von `step()`) ist abgeschaltet. Viadukt F4, 1.800 Schritte, beide Läufe gleichzeitig. Der Kontrollbau trifft die Prüfsummen des ausgelieferten Kerns. Rohdaten und Bauweg: `rohdaten/n7_halbierung/`.

| Schritt | mit Halbierung: Körper, davon wach | ohne Halbierung: Körper, davon wach | lose Zellen mit / ohne |
|---|---|---|---|
| 300 | 157, 149 | 159, 154 | 762 / 4.278 |
| 600 | 163, 155 | 157, 157 | 6.140 / 23.723 |
| 900 | 159, 144 | 145, 135 | 17.177 / 28.460 |
| 1.200 | 151, 139 | 141, 85 | 18.662 / 28.918 |
| 1.500 | 150, 135 | 141, 91 | 20.615 / 29.008 |
| 1.800 | 148, 145 | 113, 100 | 23.764 / 30.865 |

- Ohne Halbierung entsteht der lose Schutt früher (23.723 lose Zellen schon in Schritt 600 statt 6.140), und in Schritt 1.200 und 1.500 schlafen viel mehr Körper (56 und 50 statt 12 und 15).
- Das Problem verschwindet nicht: In Schritt 1.800 sind wieder 100 von 113 Körpern wach.
- Schrittzeit in Node: Mittel 8,1 statt 8,8 ms, 95-%-Wert 18,3 statt 13,5 ms, größter Schritt 39,5 statt 29,7 ms.

Urteil: Die Halbierung ist ein Glied des Kreises, aber nicht das einzige. Die anderen Glieder (Wecken durch Kachelwechsel, Schlaf nur in ganzen Gruppen) sind damit nicht geprüft.
