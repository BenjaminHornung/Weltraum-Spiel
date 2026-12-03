# Befund Determinismus-Prüfung Hestia-Core (nur Quelltext gelesen)

Quelle: `.../scratchpad/sch1k3/engine/hestia-core/` (Pfade unten relativ dazu, Zeilennummern aus dem Stand beim Lesen).
Nichts gebaut, nichts geändert, nichts committet.

Wichtige Grenze der Prüfung:
- Der Ordner `vendor/` (rapier-r03, parry3d) liegt NICHT bei. Alles, was Rapier/Parry intern tut, ist hier nicht geprüft. Ebenso fehlt `Cargo.lock`. Aussagen über Rapier sind "vermutet".
- Der Kern ruft Rapier-Funktionen auf, die es in Standard-Rapier nicht gibt (z. B. `narrow_phase.finish_collider_change_wakes()` physics.rs:2690, `contact_pairs_with`). Der Fork ist also verändert.

Einstufungen: **W** = ändert den Weltzustand, **B** = nur Bericht/Messung, **U** = unklar.
"Belegt" = am Quelltext gesehen. "Vermutet" = Schluss, nicht gesehen.

---

## 1. Uhrzeit

Belegt: Es gibt genau EINE Zeitquelle: `now_ms()`.
- native: `std::time::Instant` (src/physics.rs:131-139)
- wasm: Import `performance.now` (src/wasm.rs:12-13, in physics.rs:141 eingebunden)
- Kein `Date`, kein `SystemTime`, keine anderen Uhren im Kern (Suche über src/ ohne Treffer).

Alle rund 190 Aufrufe haben dieselbe Form: `x = now_ms() - started`, das Ergebnis geht in Felder von `StepReport`
oder `WorkMeasure.ms` (physics.rs:1468-5035, edits.rs:297-576, loading.rs:82-267). Gelesen wird `.ms` nur in
Tests (rubble_collision.rs:374-375, println). Einstufung: **B**.

Einzelfälle, die du genannt hast:
- **Budget**: `work_budget_units = (limits.work_budget_ms * 1000).round()` (physics.rs:2347, ebenso 3744, 4400).
  Das "ms" ist nur ein Name: es ist eine feste Eingabe, keine Messung. Sie wird nur bei Schritt 0 gesetzt
  (`configure_work`, physics.rs:2323-2334, Bereich 0,25-12,0) und steht im `state_hash` (state_hash.rs:13, `&self.limits`).
  Der Kommentar bei physics.rs:2348-2349 sagt dasselbe. Einstufung: **W**, aber zeitunabhängig. Aber: Wer ein anderes
  `work_budget_ms` einstellt, bekommt eine andere Welt. Das muss ein festes Protokollmaß sein.
- **`physics_reserve_ms`**: wird aus gemessener Physikzeit berechnet (physics.rs:2526-2529: `physics_ms.min(STEP_TARGET_MS).max(alt - 0.55)`)
  und im World gespeichert (2117, 2289). Es wird nur in den Bericht kopiert (214, 2358). Kein Lesen für Entscheidungen
  (nur Test-Setter 7157, 7197). Einstufung: **B**. Es ist aber Zustand aus Echtzeit, der NICHT im Hash steht (siehe Frage 5).
  Heute harmlos; es dürfte nie für eine Entscheidung benutzt werden.
- **`release_predicted_physics_units`** (physics.rs:282, gesetzt 3427): kommt aus `ReleasePhysicsLoad::with_new_body`
  (physics.rs:1152-1175), einer festen Tabelle (`AWAKE_COST`, "Browser traces" nur als Kommentar) mal Teilschritte, Kontaktpunkte
  und Flächen. Eingaben sind Ganzzahlen aus dem Zustand (`awake_for_admission` 4023, `previous_awake_contact_points`,
  `previous_physics_substeps`, beide gehasht). Verglichen mit der Konstante `RELEASE_STEP_LOAD_LIMIT = 17000`
  (physics.rs:127, Entscheidungen bei 3431 und 3957) und `MAX_FORECAST_WAIT_STEPS` (3433). Einstufung: **W**, aber
  deterministisch aus dem Zustand, nicht aus Zeit.
- **Zeitdehnung / Kalibrierung**: im Kern nicht vorhanden (Suche "dilat", "calibr", "stretch" ohne Treffer).
  Falls es das gibt, liegt es im JavaScript-Host. Das habe ich nicht gesehen: unklar, nicht Teil dieser Prüfung.
- **Millisekunden zu Einheiten**: nirgends. Einheiten kommen nur aus `work_budget_ms*1000` (Eingabe) und festen Preisen (`WorkPrice`, work.rs:80-100).
- **Lader**: `WorldLoader::advance(units)` bekommt die Scheibengröße vom Host (wasm.rs:79-85, 1..6000). Zeiten nur in `ConstructionTimings`
  (loading.rs:82-267) = **B**. Ob das Ergebnis vom Zerschneiden in Scheiben unabhängig ist, habe ich nicht bewiesen: **U** (die Phasen
  laufen mit `try_charge`-Fortsetzung, sehen aber wiederaufnehmbar aus).
- Warmlauf nur wasm: `static WARMED: OnceLock` (loading.rs:245, 264) lässt einmal je Prozess/Worker zwei Wegwerf-Welten laufen
  (`warm_rapier`, `warm_retirement`). "Kein Körper geht in die geladene Welt" laut Kommentar. Globale Nebenwirkungen
  (z. B. Zähler im Rust-Hasher, Rapier-Statik) nicht ausgeschlossen: **U**, gering.
- Nur Tests/Werkzeuge: rubble_collision.rs:75 (`#[cfg(test)]`), voxel_scene.rs:330-376 (Test), bin/sprengplatz.rs:151 (`thread::sleep`) = **B**.

Fazit Frage 1: Keine echte Zeit beeinflusst im Kern eine Weltentscheidung (am Quelltext belegt, für die Aufrufe, die ich gefunden habe).

---

## 2. Reihenfolge (HashMap/HashSet)

**Hasher (belegt):** Überall der Standard `std::collections::HashMap/HashSet` mit `RandomState`. Kein `BuildHasher`, kein ahash/fxhash
(Cargo.toml hat nur rapier3d, serde, serde_json, wasm-bindgen, optional wasm-bindgen-rayon).
- Nativ: zufälliger Startwert je Prozess.
- wasm32-unknown-unknown: vermutet fester Startwert (kein Zufall verfügbar), der aber je neu erzeugter Map im Thread hochgezählt wird.
  Dann hängt die Reihenfolge von der Anzahl früher erzeugter Maps ab (z. B. vom Warmlauf, siehe oben). Das ist Std-Wissen, hier nicht nachgeprüft.

**Unsortierte Sammlungen (belegt):**
- World: `loose_block_revisions` (physics.rs:2077), `terrain_colliders` (2079), `published_block_bits` (2087), `published_block_materials` (2088), `terrain_block_revisions` (2104)
- DamageWork: `affected_blocks` (558), `waiting_since` (572), `waiting_removed` (574)
- edits.rs:63, 353 (`removed`); stability.rs:33, 231-235, 356-363; structure.rs:94, 654-655 (`blocks`, `labels`), 1184-1199;
  retirement.rs:99, 107; impact.rs:208; rubble/ground.rs:33-37, 67; rubble_collision.rs:17-18; loading.rs:45
- lokal: physics.rs:4168 (`impact_motion`), 5084, 5090, 5287, 5323-5325

**Sortiert (belegt):** BTreeMap/BTreeSet für `dirty_blocks` (2086), `queued_blocks` (2105), `release_collider_previews` (2103), `queued_detached_ages` (2099),
`waiting_order`/`waiting_blocks` (575-577), Fragment-Warteschlange (`ordered`, 806), `released_faces`, `removed_terrain` u. a.
Die Reihenfolge der Körper im Hash: nach `id` sortiert (state_hash.rs:~34).

**Wo wird tatsächlich über Hash-Sammlungen iteriert? (belegt, Suche mit mehreren Mustern)**
1. In den Hash eingehend, immer vorher sortiert: state_hash.rs:11, 192, 202, 231, 263, 285, 291 (in BTree umgesetzt); `checksum::sorted_set/sorted_map`
   (checksum.rs:46-63) an allen Serde-Feldern (stability.rs:230-233, 355-363; impact.rs:207; edits.rs:62, 352; structure.rs:94, 1183-1198;
   physics.rs:557, 571-573; retirement.rs:98, 106). Einstufung: **W**, aber sauber gelöst.
2. Sortierte Schlüssel: structure.rs:849 (`block_keys`, nach z,y,x), 873 (`cached_label_keys`). **W**, sauber.
3. Reihenfolgeunabhängig: physics.rs:758-764 (`waiting_since` zusammenführen: je Zelle eigener Schlüssel, Min-Logik in `remember_waiting` 582-596, Zähler addieren nur),
   structure.rs:1299/1313 und edits.rs:535 (`.any`), structure.rs:1174 (Summe), physics.rs:626 (`keys().any`),
   physics.rs:5325-5345 (Breitensuche, Ergebnis ist eine Menge, danach über `candidates` in sortierter Reihenfolge gefiltert).
4. Test/Werkzeug: fragment.rs:45 (`#[cfg(test)]`), sprengplatz.rs:762 (Test-Modul).

Ich habe KEINE Stelle gefunden, an der die Hash-Reihenfolge in Zustand, Ereignisse oder Prüfsumme gelangt. Der Code ist erkennbar so gebaut.
Das ist ein Zeitpunktbefund: jede neue `for x in &hashmap` würde es brechen.

**Reihenfolgen, die NICHT aus Hashes kommen, aber ungehasht sind (belegt):**
- `bodies: Vec<FragmentBody>`: wird mit `swap_remove` verändert (physics.rs:4051, 4328, 4443) und mit `push` erweitert (5883). Der Hash sortiert nach `id`
  (state_hash.rs:~34), die echte Vec-Reihenfolge fließt aber nicht ein. Sie wirkt auf `next_escaped_body` (physics.rs:4066-4091, Suche ab `escaped_scan % len`):
  Wer zuerst unter den Boden-Körpern gefunden wird, hängt von der Vec-Reihenfolge ab. Zwei Welten mit gleichem Hash, aber anderer Vec-Reihenfolge,
  könnten dort auseinanderlaufen; ein aus sortierten Daten geladener Stand sicher. Einstufung: **W**, mittel.
- Reihenfolge der Kontaktpaare aus Rapier (`contact_pairs()`) geht in `impact::sample` (impact.rs:101-186) ein; die Endsortierung (impact.rs:189) bricht Gleichstand
  mit Collider-Handle, aber eine Collider kann in mehreren Paaren mit exakt gleicher Kraft auftauchen (stabile Sortierung, dann zählt die Rapier-Reihenfolge). Gering.

---

## 3. Threads

Belegt: Der Kern selbst benutzt NIRGENDS rayon, `std::thread` (nur im Bin `sprengplatz.rs:151` als `sleep`), Mutex, Atomic oder Arc zur Nebenläufigkeit.
Keine parallelen Summen im Kern. `OnceLock` nur für die Materialtabelle (material.rs:1) und die Warmläufe.

Cargo-Features (Cargo.toml):
- `threads = ["rapier3d/parallel", "dep:wasm-bindgen-rayon"]` (nur dieses schaltet Parallelität ein; wasm.rs:3-5 reicht `init_thread_pool` durch)
- `threads-stress-test = []` (nur Markierung, im Code nicht ausgewertet; Suche nach `cfg(feature` fand nur wasm.rs:3)
- Es gibt KEIN `enhanced-determinism` und kein `simd-stable`/`simd-nightly` in Cargo.toml. `rapier3d` ist ein Pfad-Paket (`vendor/rapier-r03/crates/rapier3d`) ohne Feature-Liste.
  Welche Standard-Features der Fork hat und ob dort etwas für Wiederholbarkeit an ist, ist ohne `vendor/` nicht prüfbar: **U**.
- Keine `.cargo/config.toml`, keine RUSTFLAGS im Ordner gesehen (SIMD-Bau also vermutlich per Umgebung/Skript außerhalb dieses Ordners).

Einstufung: Parallelität wirkt nur innerhalb Rapier (Löser, Narrow-Phase). Dass 1/2/4/6 Threads gleiche Prüfsummen geben, ist eine Messung, kein Beweis.
Rapiers eigene Hinweise nennen für Wiederholbarkeit das Feature `enhanced-determinism` (vermutet, aus Erinnerung, nicht nachgeprüft).

---

## 4. Gleitkomma in der Weltwahrheit

Gute Nachricht (belegt): Die lose Schuttschicht rechnet in Ganzzahlen (Festkomma, `i64`): rubble.rs:50-52, rubble/flight.rs:14-30,
rubble_step.rs:42. Nur die Übergänge sind Gleitkomma → Ganzzahl: `fixed_units` (flight.rs:17-21, `f64 ... .round() as i64`), `metres` (flight.rs:14).
Die Hashes der Schicht sind Ganzzahl-Prüfsummen (`fingerprint`, ground.rs:700-712). Voronoi/Sprengplatz: ganzzahliger `spatial_hash` (sprengplatz.rs:738).

Gleitkomma entscheidet über Diskretes (belegt, Auswahl):
- Zellzuordnung per `floor` und `as i32`: physics.rs:5950, 6002-6004, 5465, floor_penetration 5998-6001; retirement.rs:344, 452. **W**
- Schwellen aus Rapier-Zustand: `quiet`, `MOVING_LINEAR_MPS`, `MOVING_ANGULAR_RADPS` (physics.rs:2541-2542, 464-500), Schlaf-/Ruhezähler (`update_sleep_threshold`, 2568),
  Teilschritte (`physics_substeps`, 2714-2780, `ceil` bei 2754). **W**
- Bruch: `impact::sample` (impact.rs:96-186): Kraft aus Löser-Impulsen, dann `force_n > strength` und Energie (impact.rs:59, 247-258).
  Hier entscheidet ein einzelnes Bit des Löser-Ergebnisses, ob Material bricht. **W**. Das ist der empfindlichste Punkt für Rapier-Parallelität und SIMD.
- Auswahl per `total_cmp` mit Gleichstand-Auflösung nach `id`/Zelle: physics.rs:5320, impact.rs:72, 189, retirement.rs:390, 475, physics.rs:5965. Sauber (kein `partial_cmp`; keines gefunden).
- Rotation: `Rotation::from_mat3(&basis).normalize()` (physics.rs:6230), `from_scaled_axis` nur in Tests (7431).
- Winkeldämpfung mit `cbrt` (physics.rs:5909) gibt einen Rapier-Parameter vor.

Ausnahmen, die je nach Plattform anders rechnen KÖNNTEN:
- `cbrt`, `powi`, `sqrt`, `tan` (Tests material.rs:141), `sin/cos` (nur toy_container.rs:136, Werkzeug): Im wasm-Bau kommt `cbrt/sin/cos` aus der in die wasm-Datei
  gelinkten libm (vermutet), also im selben Bau fest. Nativ (Tests) kommt es aus der System-libm: kann abweichen. Gilt für Test-gegen-Produkt-Vergleiche, nicht für Rechner gegen Rechner mit demselben WASM.
- `mul_add`: im Kern nicht benutzt (Suche ohne Treffer). In Rapier unbekannt.
- `powi(2)`/`powi(3)`: feste Multiplikationsfolge, unkritisch.
- f64→Ganzzahl mit `as`: Rust sättigt, NaN wird 0 (gleich überall). Auf `fixed_units` zusätzlich `clamp(MIN_POS, MAX_POS)`.
- **NaN-Verschleierung im Hash**: Gleitkommawerte gehen über `serde_json` in den Hash. `serde_json` schreibt NaN und Unendlich als `null`. Ein NaN im Zustand
  ändert den Hash also nicht anders als ein `inf`. Und NaN-Bits sind in WASM laut Spezifikation nicht festgelegt. Beides bleibt dann unsichtbar. Gegenmaßnahmen gibt es teilweise: `force.is_finite()` (impact.rs:~141), `is_finite` bei Eingaben (wasm.rs:187, physics.rs:2325).
- SIMD: bewusst verschiedene Welten (deine Messung). Im Kern selbst kein `target_feature`/`simd`-Code gesehen.

---

## 5. Was steht in `state_hash`, was nicht

Der Hash (physics/state_hash.rs:5-330) ist ausführlich. Er nutzt `serde_json` auf Strukturen (checksum.rs:25-28) und FNV-1a 64 Bit (checksum.rs:9-23).
Wichtig: Es ist ein 64-Bit-FNV, kein kryptographischer Hash. Kollisionen zufällig unwahrscheinlich, aber nicht gegen einen Betrüger geschützt.

**Eingeht (belegt):**
Schuttschicht und Kollision per Digest (rubble.rs:196-215, ground.rs:273-298, rubble_collision.rs:187-197), `loose_revision`, `config`, `step`, `limits`, `next_body_id`,
Gelände (`terrain.hash_into`: Blöcke sortiert, Material-Slots, Flächen-Freigaben, structure.rs:854-869), `cached_label_keys`, Bestände (`initial_stock`, `unspawned_stock`, ...,
`particle_history`), `escaped_scan`, `escaped_loss`, alle Körper nach `id` (Pose, nächste Pose, Geschwindigkeiten, Kräfte, Dämpfung, Schlafzustand samt Rapier-`activation`
mit Zeitzählern, `sleeping_since`, `previous_pose`, Mitglieder), alle Kontaktpaare samt Manifold, Impulse, Warmstart (state_hash.rs:~334-364), `pending_edits`, `active_edit`,
`damage`, `next_damage`, `release_queue`, `queued_detached_*`, `queued_blocks`, `structure_launch`, `edit_centers`, `release_wait`, Impulse, `impacts`,
`body_fracture`, vorbereitete Treffer/Übertragungen, `large_release` (Formen nur als "vorhanden"), `release_collider_previews`, `terrain_block_revisions`, `terrain_revision`,
`previous_awake_contact_points`, `previous_physics_substeps`, `haufen`, `rest`, `return_stats`, `retirement_batch` (sehr ausführlich), `dirty_blocks`, `new_bodies`,
`removed_ids`, `particles`, `published_block_bits`, `published_block_materials`.

**Steht NICHT im Hash (belegt, mit Wirkung):**
| Feld | Wirkung auf den Verlauf |
|---|---|
| Rapier-Innenleben: Breitphase, Inselverwaltung (`island_manager`), Kontaktgraph-Reihenfolge, Freilisten/Generationen der Handles (nur die Handle-Werte der Körper gehen ein), `integration_parameters` außer dem laufenden `dt` | wirkt auf Löserreihenfolge und damit auf Bits: **U/hoch**, nicht prüfbar (kein vendor/) |
| Reihenfolge von `bodies: Vec` | wirkt auf `next_escaped_body` (siehe Frage 2) |
| `physics_reserve_ms` (physics.rs:2117) | nur Bericht heute |
| `construction_timings` | nur Bericht |
| `structure_regions` (physics.rs:2072, stability.rs:31-56) | abgeleiteter Cache aus Gelände+Seed; nur Start |
| `body_stock` (2078) | Summe aus Körpern (vermutet ableitbar) |
| `new_body_materials` (2090) | Ausgabepuffer parallel zu `new_bodies`, nur Anzeige |
| `queued_detached_members` (2101) | wird laufend mitgeführt (edits.rs:460, physics.rs:3231, 3309); vermutet aus `release_queue` ableitbar, nicht belegt |
| `terrain_colliders` (2079) | Zuordnung Zelle→Handle; aus Gelände ableitbar, aber Handle-Werte hängen von der Einfügereihenfolge ab |
| `#[serde(skip)]`-Felder: `GroundSearch.column_blocks` und `.rock_dependencies` (stability.rs:234-237), `EditBatch.shapes` (edits.rs:67), `ReleaseGeometry.last_material_mass` (physics.rs:936), `StepReport`-Zähler (241-264) | `column_blocks` ist aus `columns` ableitbar; `rock_dependencies` wird bei der Suche gefüllt (stability.rs:280, 304) und beim Zurückgeben abgefragt (94): vermutet aus `component` ableitbar, **U** |
| Terrain-`Block.slot_revision`, `Block.material_digest` (structure.rs:270-272) | `slot_revision` wird in einer Freigabeprüfung benutzt (structure.rs:1055-1058), nicht gehasht: **U**, gering |
| Inhalt der Etiketten-Zwischenspeicher `Terrain.labels` (nur die Schlüssel gehen ein, 871) | Treffer/Fehlschlag ändert die Arbeitseinheiten ("Cached labels save work units", Kommentar structure.rs:872) und damit den Zeitpunkt diskreter Ereignisse: **W**, gering bis mittel |
| `SharedShape`-Inhalte (Formen) in `large_release`, `batch`, Vorschauen | nur "vorhanden" im Hash; Form selbst abgeleitet |
| Zugriffs-Reihenfolge `Ground.queued`, `Ground.block_index`, `material_counts`, `cells` (nur Digest `cells_digest`, XOR-Zusammenfassung) | Digest statt Inhalt: gleiche Prüfsumme belegt Gleichheit nur mit der Kollisionsfestigkeit von 64 Bit |

**Wichtigste Folgerungen (belegt):**
1. **Der Hash hängt vom Anzeige-Abruf ab.** `take_changes/take_display_changes/take_render_changes` (wasm.rs:249-262, physics.rs:5651-5698) leeren `dirty_blocks`, `new_bodies`,
   `removed_ids`, `particles` und ändern `published_block_bits/_materials`. Alle fünf gehen in den Hash ein. Zwei Rechner mit gleicher Simulation, aber
   unterschiedlichem Abrufrhythmus der Anzeige (oder ein Rechner ohne Anzeige, der nie abruft) melden verschiedene Prüfsummen. Das ist ein falscher Alarm, kein falsches Gleich.
   Zusätzlich wachsen die Puffer ohne Abruf unbegrenzt. Einstufung: **W (Hash)**, hoch für den geplanten Betrieb.
2. **Falsches Gleich ist möglich**, wo Zustand wirkt, aber nicht gehasht wird: Vec-Reihenfolge der Körper, Rapier-Innenleben, Etiketten-Inhalt.
   Gleiche Prüfsumme, später verschieden: nur bei diesen Zuständen, und nur wenn sie vorher schon verschieden waren (beides ohne Beleg im Alltag; vermutet selten).
3. Teile der Welt sind nur als 64-Bit-XOR-Digest enthalten (Schuttschicht: `cells_digest`, `active_digest`, `seen_digest`, Paketwarteschlangen als Rollhash `PacketQueue.digest`, rubble.rs:533-550).
   Der Hash ist kein Zustandsabzug und taugt nicht als Speicherformat.

---

## 6. Speichern und Laden

Belegt: Es gibt heute KEINE Funktion, den ganzen Zustand zu schreiben oder zu lesen.
- `Deserialize` existiert nur für Materialtabelle und Referenztests (`material.rs:3`, `reference.rs`, `structure.rs:36/257/636` nur `cfg(test)`).
- Alle Zustandstypen haben nur `Serialize` (für den Hash), und das mit vielen `skip`-Feldern.
- Wiederaufbau nur aus Eingaben: `World::new(config)`, `builtin_loader`, `lagoon`, `heightfield`, `voxel_scene(bytes)`, `material_columns` (physics.rs:2142-2217, wasm.rs:57-125),
  dann Kanten per `submit(...)` neu abspielen. `replay.rs` (nur nativ, `lib.rs:20`) prüft zwei Läufe gegeneinander, keinen Speicherstand. Kein wasm-Replay.
- Kantenaufträge werden mit dem aktuellen `step` markiert (physics.rs:2310-2321); die Eingabereihenfolge zwischen Schritten ist Sache des Hosts.

**Schwierigste Teile (Einschätzung, teils vermutet):**
1. Rapier-Innenzustand (Inseln, Breitphase-Baum, Kontaktgraph mit Warmstart, Handle-Freilisten, Generationen). Der Fork ist verändert und nicht einsehbar. Ein geladener Stand müsste Bit für Bit
   und in gleicher Innen-Reihenfolge wieder entstehen. Wahrscheinlich nur machbar, wenn der Fork serialisierbar ist (Rapier hat dafür ein serde-Feature, vermutet, im Fork unbekannt).
2. Laufende Arbeitsstände: `DamageWork`, `StabilitySearch`, `LargeRelease`, `RetirementBatch` (state_hash.rs:~198-283 zeigt, wie viele Teile), `ImpactTransfer`, `ColliderShapeWork`.
   Sie halten `SharedShape`-Objekte, `Box<[..]>`-Caches und mit `skip` ausgeblendete Felder. Sie müssten vollständig (nicht nur als Digest) geschrieben werden.
   Praktisch einfacher: nur an "ruhigen" Schritten speichern (alle Warteschlangen leer). Das ist im Kern aber nicht als Zustand erkennbar außer über `pending` (physics.rs:2646-2652).
3. Abgeleitete Caches, die Arbeitseinheiten und damit Zeitpunkte ändern (Etiketten `Terrain.labels`).
4. Vec-Reihenfolge der Körper und Handle-Werte (hashen heute nur sortiert/roh).

**Grobe Größen für ~3 Millionen Zellen (Schätzung aus den Typen, nicht gemessen):**
- Gelände: Block 16x16x16 = 4096 Zellen. 3 M Zellen ≈ 733 volle Blöcke (eher bis ~1000 bei lockerer Belegung).
  Material je Zelle 1 Byte (structure.rs:266) ≈ 3 MB; Belegungsbits 512 B/Block ≈ 0,4 MB; Flächen-Freigaben (optional) bis 4 KB/Block ≈ bis 3 MB.
  Zusammen etwa 3 bis 7 MB. Gut komprimierbar.
- Etiketten-Cache `Labels` (u16 je Zelle + Komponenten, structure.rs:450): bis ≈ 6 MB, nur wenn behalten.
- Lose Schuttzellen: je Zelle 12 B Schlüssel + 1 B Material ≈ 13 B; bei z. B. 100 000 losen Zellen ≈ 1,3 MB, im Speicher ca. 3x so viel.
- Körper: Mitglieder 13 B/Zelle (`Voxel` = 3xi32 + u8, mit Auffüllung oft 16 B). Bei 10 % der Zellen als Körper (300 000) ≈ 4 bis 5 MB.
  Rapier je Körper (Pose, Geschwindigkeit, Aktivierung, Masse) grob 300 bis 500 B, bei einigen tausend Körpern ≈ 1 bis 3 MB; Kontaktpunkte mit Warmstart je ca. 100 bis 200 B.
- Veröffentlichungsstand `published_block_bits`: 512 B + 8 B je Block ≈ 0,4 MB.
- Laufende Arbeitsstände: schwer zu schätzen; ein Kugelbruch (Radius 16 ≈ 36 000 Zellen im Würfel) hält je Plan Listen `regions` (8 B/Zelle nativ, 4 B wasm), `cut_mask`, `removed` ≈ 0,5 MB, Suchen mit `HashMap<Cell,usize>` mehr. Bei vielen gleichzeitigen Aufträgen einige MB bis zweistellige MB.
- Summe grob 15 bis 40 MB roh, davon fast alles Gelände und Körper. Die Rapier-Formen (Voxel-Collider je Block) lassen sich vermutlich aus dem Gelände neu bauen, aber nur in gleicher Reihenfolge bitgleich.

---

## 7. Wortbreite (usize/isize)

Belegt:
- **Hash über `usize`**: Zahlen gehen als Dezimalzahl über `serde_json` (checksum.rs:25-28), also unabhängig von der Breite, solange der Wert gleich ist.
  Eigene Byte-Hashes verwenden feste Breiten (`as u64`, `to_le_bytes`: structure.rs:855, state_hash.rs:85, flight.rs:104-118, rubble.rs:514-526). Gut.
- **Wertabhängig von der Breite (belegt):** `NO_REGION = usize::MAX` (sprengplatz.rs:32) und `usize::MAX / 2 + index` als Randmarke (sprengplatz.rs:480).
  `regions: Vec<usize>` steht in `FracturePlan` (sprengplatz.rs:374-385), das `Serialize` hat und über `damage.plans` in den Hash geht.
  Auf wasm32 sind das 4294967295 bzw. 2147483647+index, nativ 18446744073709551615 bzw. 9223372036854775807+index.
  **Folge:** Der Hash eines Standes mit laufender Bruchplanung ist nativ und wasm32 verschieden. Das Verhalten ändert sich nicht (nur Gleichheitsvergleiche, vermutet).
  Gleiche Bauart gegen gleiche Bauart ist nicht betroffen. Einstufung: **W (Hash)**, nur Test-gegen-Produkt.
- **Unbegrenzte Budgets**: `WorkBudget::new(usize::MAX)` (stability.rs:26, 118, 741; retirement.rs:91; lagoon.rs:232; voxel_scene.rs:50; physics.rs:4822, 4846).
  `saturating_mul` (work.rs:86-90, 112) sättigt bei 2^32 statt 2^64. Erst bei mehr als 4 Mrd. Operationen sichtbar; bei 3 M Zellen nicht erreichbar, vermutet gering.
- `keys.len() * BLOCK_CELLS` (loading.rs scan_seeds): 4096 mal Blockzahl, erst ab über 1 Mio. Blöcken Überlauf in 32 Bit. Gering.
- `Vec<usize>` Zähler wie `fragment_cells_total`, `edits_offered` laufen wasm-32 bei 4 Mrd. über, praktisch nie.
- Prüfsumme nur 64-Bit-FNV; Reihenfolge-Einfluss durch `usize` in `BTreeMap`-Schlüsseln (z. B. `FragmentPriority`): numerisch gleich in beiden Breiten.
- `as u32`-Abschnitte (wasm.rs:351, lagoon.rs:167-168, voxel_scene.rs:282-418): Eingabeformat, bei großen Szenen Abschneiden möglich, gering.

---

## 8. Harte Arbeitsgrenze: Schleifen ohne Budget im Schrittpfad

Die großen Arbeiten (Bruch, Konnektivität, Freigabe, Rückkehr, Schutt, Edits) laufen über `WorkBudget` (`try_charge`, `with_price`, `with_allowance`).
`Rapier physics.step()` ist atomar und nicht bezahlt (nur die Freigabe-Zulassung rechnet vorab mit `ReleasePhysicsLoad`, physics.rs:1152).

Auffälligste Schleifen ohne Bezahlung, nach Größe der Weltabhängigkeit (belegt, außer wo "vermutet"):
1. physics.rs:2531-2571: Schleife über ALLE Körper je Schritt, auch die schlafenden (Pose, Zustand, `update_sleep_threshold`).
2. physics.rs:2714-2780 `physics_substeps` (Bauwerk-Szenen): zwei Durchläufe über alle Körper, in jedem Teilschritt (2678-2711).
3. physics.rs:4168-4187 `impact_motion`: baut je Teilschritt eine `HashMap` über alle wachen Körper.
4. physics.rs:2784-2808 `report_contacts` und 2810-2846 `measure_terrain_penetration` (alle Kontakte und alle Körper mit Voxelabfrage `floor_penetration` 5969-6003); `impact::sample` (impact.rs:96-186) über alle Kontaktpaare.
5. physics.rs:2643-2652 `dirty_blocks.retain`: je schmutzigem Block `block_bits` und `material_digest` (4096-Zellen-Block); gleiche Arbeit in `take_projection_changes` (5658-5686). Wächst mit der Größe einer Änderung.
6. physics.rs:5544-5575 `retirement_blockers`: eine Runde über alle Körper je Rückgabekandidat, nach nur `try_charge(1)` je Kandidat (4833); `begin_retirement` (5287-5325) sortiert alle Körper und läuft eine Breitensuche über Kontakte. `commit_units` bepreist die Körperzahl (4786), die Suche selbst unklar: **U**.
7. physics.rs:4023-4025 `awake_bodies`: Zählung über alle Körper, mehrfach je Schritt (Freigabe, Haufen-Erzeugung 2495-2500).
8. physics.rs:4734-4757 `observe_haufen_exits`: Körper mal Mitglieder (nur Haufen-Szene).
9. loading.rs:61-62 `terrain.block_keys()` (structure.rs:848-851) beim Erzeugen des Laders: Sammeln und Sortieren aller Blöcke, nicht bezahlt (einmalig).
10. `state_hash` (state_hash.rs:5-330, `terrain.hash_into` 854-869): geht über das gesamte Gelände (3 M Zellen Bytes) und alle Körper. Nicht im Schrittpfad, aber teuer, wenn jeden Schritt aufgerufen.
   Dazu wasm.rs:263-285 `projected_flight_particles` über alle Flugpakete (Anzeige).

Hinweis: Die Rapier-Kosten wachsen mit wachen Körpern und Kontakten; das Budget begrenzt sie nur indirekt über die Zulassung (`RELEASE_STEP_LOAD_LIMIT`).
Eine Verletzung der Budgetgrenze ist ein `assert!` mit Absturz (work.rs:`charge`, "work exceeded its step allocation").

---

## Rangliste der Risiken für den verteilten Mehrspielerbetrieb

| Rang | Risiko | Stufe | Beleg | Kleinster Schritt zur Absicherung |
|---|---|---|---|---|
| 1 | Prüfsumme hängt vom Abrufrhythmus der Anzeige ab (`take_*_changes` leert gehashte Puffer, ändert `published_block_*`) | hoch | Frage 5, physics.rs:5651-5698, state_hash.rs:~276-292 | Zwei Hashes führen: "Simulationshash" ohne `dirty_blocks`, `new_bodies`, `removed_ids`, `particles`, `published_*`, plus Test, der mit/ohne Abruf gleichen Simulationshash zeigt |
| 2 | Rapier/Parry-Fork nicht prüfbar (Löserreihenfolge, `parallel`, kein `enhanced-determinism` gesetzt, Bruch hängt an Einzelbits der Impulse impact.rs:96-186) | hoch (nicht belegt, nicht widerlegt) | Frage 3/4, Cargo.toml | `vendor/` prüfen: Features, Hash-Container, Sortierungen in Löser/Breitphase; Dauertest mit vielen Seeds, Szenen und Threadzahlen 1 bis 8 auf verschiedenen Rechnern und Browsern, Hash je Schritt vergleichen (nicht nur am Ende) |
| 3 | Kein Speichern/Laden; Hash ist teils nur Digest, viele `skip`-Felder, nur `Serialize` | hoch (für das Übergeben von Weltstücken) | Frage 6 | Zuerst "Speichern nur bei ruhigem Zustand" festlegen (alle Warteschlangen leer, `pending == false`) und nur Gelände + Körper + Schutt + Zähler schreiben; Rapier-Teil: Fork auf serde prüfen |
| 4 | Ungehashter Zustand mit Wirkung: Vec-Reihenfolge der Körper (`next_escaped_body`), Etiketten-Inhalt (Arbeitseinheiten), Rapier-Innenleben | mittel | Frage 2/5 | Körper-Vec nach jeder Änderung ordnen (oder `next_escaped_body` nach kleinster `id` suchen) und die Vec-Reihenfolge in den Hash aufnehmen; Etiketten-Inhalt oder dessen Cache-Zustand hashen |
| 5 | Warmläufe (`static WARMED`) und std-`RandomState` im wasm: Zähler hängt vom Verlauf im Worker ab | mittel/gering | Frage 1/2, loading.rs:245,264 | Test: gleiche Welt als erste und als zweite im selben Worker laden, Hash je Schritt vergleichen; Regel/CI-Prüfung "keine Iteration über Hash-Sammlungen im Zustandspfad" (Suche nach `.iter()` auf `HashMap/HashSet` außerhalb `sorted_*`), oder alle auf BTree/sortierte Vec umstellen |
| 6 | NaN und Unendlich erscheinen im Hash als `null`; NaN-Bits in WASM nicht festgelegt | mittel/gering | Frage 4, checksum.rs:25 | Gleitkommawerte im Hash über `to_bits()` einlesen und vorher auf NaN prüfen (Abbruch/Marker), damit NaN sichtbar wird |
| 7 | Hash nativ ≠ wasm32 wegen `usize::MAX` in `FracturePlan.regions` | gering (nur Vergleich nativ gegen Produkt) | Frage 7, sprengplatz.rs:32, 480 | Sentinel als `u32::MAX`/`u64` festlegen statt `usize::MAX`; Golden-Hash im wasm-Test (nicht nur nativ) |
| 8 | 64-Bit-FNV als Prüfsumme (kein Schutz vor Täuschung, Digest-Kollisionen XOR) | gering (Zufall) / mittel (Betrug) | Frage 5, checksum.rs:9-23 | Für die Verteilung später einen starken Hash (z. B. SHA-256 oder BLAKE3) zusätzlich über denselben Byte-Strom rechnen |
| 9 | Konfiguration muss fest sein: `work_budget_ms`, `active_limit` ändern die Welt | gering, aber fachlich wichtig | Frage 1, physics.rs:2323 | Im Protokoll als Pflichtwert festschreiben und den Hash der Konfiguration beim Start vergleichen (steht schon im Hash) |
| 10 | Unbezahlte Schleifen (O(Körper), O(Kontakte), Hash über 3 M Zellen) | gering für Determinismus, relevant für Leistung | Frage 8 | Nur messen (Schrittdauer bei 3 M Zellen und vielen schlafenden Körpern); für Mehrspieler Hash nicht jeden Schritt, sondern alle N Schritte |

Belegt vs. vermutet, kurz:
- Belegt: nur eine Zeitquelle und nur für Berichte; keine Iteration über Hash-Sammlungen mit Wirkung; kein eigenes rayon; kein Speichern/Laden;
  Hash enthält Anzeige-Puffer; `usize::MAX` in Hash-Daten; Vec-Reihenfolge der Körper wirkt; Cargo-Features.
- Vermutet: Verhalten von `RandomState` im wasm; libm im wasm-Bau; Rapier-Interna; Größenangaben; Ableitbarkeit von `queued_detached_members`, `rock_dependencies`, `body_stock`.
- Nicht geprüft: `vendor/` (Rapier, Parry), Host-JavaScript (Zeitdehnung, Scheibengrößen des Laders, Abrufrhythmus), Tests unter `*_tests.rs` (nur überflogen).
