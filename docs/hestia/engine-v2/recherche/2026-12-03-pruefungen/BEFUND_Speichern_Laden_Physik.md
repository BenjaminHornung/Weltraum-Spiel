# Befund: Speichern und Laden der Physikbibliothek (rapier-r03 + parry3d)

Vorbemerkung des Planers (03.12.2026 abends): Versuch eines Unteragenten, gebaut in einer Kopie außerhalb des Repositorys. Der Planer hat die Rohausgaben gelesen (sie decken die Tabelle in Abschnitt 4 und die Zahlen in Abschnitt 5) und die Fundstelle zum Feld `externally_woken_colliders` am Quelltext von `3fed6c06` nachgelesen. Die übrigen Quelltext-Aussagen sind nicht nachgeprüft. Testprogramm und Rohausgaben liegen unter `rohdaten/speichern_laden/`. Das Kürzel `$S` im Text steht für den Arbeitsordner des Versuchs.

Stand: 3.12.2026, 16:45 UTC. Alles lief nativ (x86-64, Release, ohne `threads`). Der Kern wurde nicht verändert. Gebaut wurde nur in Kopien unter `$S/snap`.
Kennzeichen: GEMESSEN = selbst gelaufen. BELEGT = im Quelltext gesehen. VERMUTET = Schätzung.

## 1. Kurzantwort
**Ja, es geht, und zwar schon heute ohne Änderung am Bibliotheks-Quelltext.** Die Bibliothek hat ein fertiges Merkmal `serde-serialize`. Es ist in beiden Paketen vorhanden und baut mit den Patches des Projekts ohne einen einzigen Fehler. Der Zustand von `PhysicsWorld` lässt sich speichern und laden. Danach rechnet die geladene Welt bitgleich weiter. Das gilt auch, wenn man jeden einzelnen Schritt neu lädt.

Das Merkmal ist im Kern heute nicht eingeschaltet (Cargo.toml des Kerns, Zeile 16: `rapier3d = { path = ... }` ohne Merkmal). Die Bibliothek ist für diesen Zweck gebaut: Im Quelltext stehen Kommentare wie „snapshots stay cross-platform deterministic" und „a restored pair must resume recycling from the same reference pose" (rapier-r03/src/geometry/contact_pair.rs:285 und :723).

## 2. Lesebefund (BELEGT)
- Merkmal: `serde-serialize` in rapier3d (crates/rapier3d/Cargo.toml:69) und in parry3d (vendor/parry3d/Cargo.toml:96). Es zieht serde, serde_arrays, nalgebra/glamx-serde, hashbrown-serde. Version: rapier 0.36.0, parry 0.31.1 (PATCHES.md).
- `PhysicsWorld` (rapier-r03/src/pipeline/physics_world.rs:63-95) ist als Ganzes serialisierbar. Es enthält: Gravitation, IntegrationParameters, IslandManager, `BroadPhaseBvh`, NarrowPhase, RigidBodySet, ColliderSet, ImpulseJointSet, MultibodyJointSet, SoftBodySet.
- Breitphase: Der Typ ist `BroadPhaseBvh` (geometry/mod.rs:96, `DefaultBroadPhase`). Er hat Serialisierung. Im Quelltext steht ausdrücklich, dass sein Zustand „für Determinismus nach dem Wiederherstellen" gespeichert werden muss (broad_phase_bvh/mod.rs:61).
- Voxel-Form `Voxels`: serialisierbar (parry3d/src/shape/voxels/voxels.rs:498-510), samt Chunk-BVH, Chunk-Kopfzeilen und Zellzuständen. Die Nachbar-Verbindungen zwischen Gelände-Blöcken (`propagate_voxel_change`) stecken in den Zellzuständen und werden mitgespeichert (GEMESSEN, Szene C, siehe unten).
- Bewusst NICHT gespeichert (`serde(skip)`) sind nur Arbeitspuffer: `physics_pipeline`, `collision_pipeline`, `ccd_solver` (physics_world.rs:70,73,94), dazu in der NarrowPhase `update_candidates`, `body_qualify_info`, `awake_body_mask`, `solver_graph_dirty`, `solver_color_todo`, `soft_self`, `retired_pairs` (narrow_phase/mod.rs:337-411). Die Bibliothek baut sie bei jedem Schritt neu.
- **Felder aus den Patches des Projekts:** `externally_woken_colliders` (rapier-r03-wake.patch; narrow_phase/mod.rs:337-338) wird NICHT gespeichert. Es gilt nur für einen einzelnen Schritt: `delegate_collider_change_wake` füllt es (mod.rs:427), `finish_collider_change_wakes` leert es (mod.rs:433). Verloren geht also nur etwas, wenn man zwischen diesen beiden Aufrufen speichert. Regel für den Kern: nur zwischen ganzen Schritten speichern, nach `finish_collider_change_wakes`. Der Awake-Chunks-Patch (rapier-r03-awake-chunks.patch) entfernt nur Parallel-Code in der Pipeline und führt kein Feld ein (VERMUTET aus der Kopfzeile des Patches; ich habe ihn nicht Zeile für Zeile geprüft). Der Parry-Patch (Voxel-Voxel-Kontakte) ändert Rechenwege, keine gespeicherten Felder (PATCHES.md).
- Nicht von der Bibliothek, sondern vom Kern: eigener Zustand wie `sleeping_since`, Schrittzähler, Zuordnung Zelle zu Collider (physics.rs:438, :2544 u. a.). Der muss der Kern selbst speichern. Das habe ich nicht geprüft (VERMUTET: nötig).

## 3. Bauen (GEMESSEN)
Kopie von `vendor/` nach `$S/snap/vendor`. Eigenes Projekt `$S/snap/probe` mit rapier3d (Merkmale `serde-serialize` plus Standard, ohne `threads`), `[patch.crates-io] parry3d` auf die Kopie, `bincode 1.3.3`, `serde_json`. Cargo.lock des Kerns übernommen. Zum Lock kamen nur bincode und serde-Abhängigkeiten dazu. Bauzeit etwa 1 Minute (Release, lto fat). **Keine fehlenden Ableitungen, keine Fehlerstellen.** Punkt 6 der Aufgabe entfällt.

Eine Einschränkung: **JSON geht nicht** (`serde_json` meldet „key must be a string", weil die Bibliothek Abbildungen mit Nicht-Text-Schlüsseln hat). Man braucht ein binäres Format. `bincode 1` hat funktioniert. Das wäre eine neue Abhängigkeit im Kern. AGENTS.md verlangt für Änderungen an Package-Dateien einen zwingenden Grund. Der Kern hier ist Rust (Cargo.toml), nicht die Browser-App, aber die Frage bleibt dem Planer. Das Testprogramm ist `probe_main.rs` in diesem Ordner.

## 4. Versuch A, B und weitere (GEMESSEN)
Fester Schritt 1/60 s. Voxel-Zellen 0,125 m. Körper: Dichte 1000, Reibung 0,8, Dämpfung 0,35 linear und 2,0 angular, Gyro aus. Verglichen wird nach jedem Schritt Lage, Drehung, lineare und Winkelgeschwindigkeit aller Körper bitweise (`to_bits`).

| Versuch | Inhalt | Ergebnis |
|---|---|---|
| A | Boden 32×2×32 Zellen mit Randwand, 20 Würfel 4×4×4 aus verschiedenen Höhen. 120 Schritte, speichern, laden. Dann je 300 Schritte weiter. Bei Schritt 50 wird in beiden Welten ein neuer Körper eingefügt. | **bitgleich**, 0 Abweichungen. Beim Speichern waren 19 von 20 Körpern wach. |
| B | Wie A, gespeichert erst nachdem alle schliefen (Schritt 145). Danach in beiden Welten derselbe Körper angestoßen (Impuls), je 300 Schritte. | **bitgleich** |
| C1 | Gelände aus 2×2 Blöcken je 16×4×16 Zellen, an den Nähten verbunden wie im Kern. 20 Körper. Welt b wird **alle 7 Schritte** neu aus Bytes geladen (85 Mal), 600 Schritte. Eingriffe in beiden Welten: Loch ins Gelände (`set_voxel`) bei Schritt 100, neuer Körper bei 150, Impuls bei 250, Körper entfernt bei 400. | **bitgleich über 600 Schritte** |
| C2 | Wie C1, aber **jeden Schritt** neu laden (600 Mal). | **bitgleich** |
| Kontrolle | Beim Laden gezielt etwas verwerfen (NarrowPhase oder Islands neu angelegt). | **weicht ab Schritt 91 ab** (also genau 1 Schritt nach dem Laden bei 90). Der Test erkennt also fehlenden Zustand. |
| Groß | 729 Gelände-Blöcke 16³ (voll, 2.985.984 Zellen) plus 150 Körper à 539 Zellen (80.850 Zellen). 240 Schritte, speichern, laden, dann 120 Schritte. | **bitgleich** |

Was geht beim Speichern verloren? Zustand der Körper: nichts (Lage, Drehung, Geschwindigkeiten, Schlafzustand, Aufweckzeit). Kontakte: nichts Wirksames. Die gespeicherten Bytes der NarrowPhase sind nach dem Laden **nicht identisch** zum Original (GEMESSEN: nur in den Arbeitsdaten von 12 von 140 Voxel-Paaren, Teil `workspace`). Das ist die Reihenfolge einer Hash-Tabelle (`sub_detectors`), die nach dem Laden anders aufgebaut wird. Die Rechnung hängt davon nicht ab: Die Tabelle wird nur nach Schlüssel gelesen, und die beiden Schleifen über `.values()` bearbeiten je einen eigenen Kontakt (parry3d contact_manifolds_voxels_voxels.rs:368-390; BELEGT). Der Hasher ist fest (`foldhash::FixedState`, utils/hashmap.rs:63). Folge: **Man darf die Bytes eines Snapshots nicht als Prüfsumme der Welt verwenden**, wenn zwei Rechner sie vergleichen sollen. Dafür müsste man den Zustand der Körper selbst hashen, oder die Tabelle sortiert schreiben (kleiner Eingriff in der Kopie, nicht gemacht).

## 5. Größe und Zeit (GEMESSEN, nativ, Release)
- Szene A: 189 KB, speichern etwa 0,12 ms, laden etwa 0,15 ms (2048 Boden-Zellen plus Wand, 21 Körper).
- Szene C: 143 KB, speichern 66-77 µs, laden 155-173 µs.
- **Großversuch (3 Mio Geländezellen, 150 Körper, 81.000 Körperzellen): 4,82 MB**, speichern 4,9 ms, laden 4,3 ms. Aufteilung: Collider 4,03 MB (84 %), NarrowPhase 0,61 MB, Breitphase 0,10 MB, Körper 65 KB, Islands 12 KB. Ein Schritt kostete dort etwa 1 ms.
- Einordnung: Das Gelände (voll, 16³-Blöcke) macht fast alles aus, etwa 5,5 KB je Block (ca. 1,4 Byte je Zelle). Die beweglichen Teile allein sind etwa 0,8 MB (Breitphase, NarrowPhase, Körper, Islands; aber die Körper-Collider stecken in den 4,03 MB mit drin, deshalb ist das nur grob). VERMUTET: Gelände mit Hohlräumen und mehr Oberfläche wird je Zelle größer. Echte Welten würde ich mit Faktor 2 bis 5 ansetzen. VERMUTET: Im Browser (wasm) ist es langsamer, grob 2 bis 4 mal. Nicht gemessen.
- Folgerung (VERMUTET): Das Gelände muss nicht mit übertragen werden, wenn beide Rechner es aus den Zellen gleich aufbauen. Das spart den größten Teil. Dann ist die Übergabe nur noch NarrowPhase, Breitphase, Körper, Islands (unter 1 MB bei 150 Körpern). Das müsste ein eigener Versuch prüfen: Die Voxel-Zellzustände und Nahtverbindungen müssen nach dem Neuaufbau identisch sein, und die Collider-Handles müssen passen.

## 6. Was nicht geprüft ist (offen)
1. **Browser-Fassung (wasm32) und Übergabe zwischen verschiedenen Rechnern/Plattformen.** Nur nativ gelaufen. Dass ein unter x86 gespeicherter Zustand in wasm bitgleich weiterläuft, ist nicht gezeigt. Der Quelltext spricht dafür (`canonicalize_zero`, Hinweis auf „cross-platform deterministic"), aber das ist nur VERMUTET.
2. **Merkmal `threads` (rayon)** nicht geprüft. Die Aufgabe sagte „ohne threads".
3. Speichern mitten in einem Kern-Schritt, zwischen `delegate_collider_change_wake` und `finish_collider_change_wakes`. Dort ginge das Wake-Patch-Feld verloren. Nicht ausprobiert. Der Kern-Zustand außerhalb der Bibliothek (siehe oben) wurde nicht angeschaut. Die echte Kern-Logik (Rückführung, Voxel-Rasterung der Körper) lief im Versuch nicht, nur reine Bibliothek.
4. Szene ist klein und gutartig: wenige Kontakte, kein CCD-Fall, keine Gelenke, keine Soft-Bodies. Gelenke und Soft-Bodies sind laut Quelltext serialisierbar, aber nicht getestet.
5. In Szene C blieben am Ende 5 von 20 Körpern „wach". Vermutlich sind sie vom kleinen Gelände gefallen. Das macht den Vergleich nicht ungültig (auch das ist bitgleich), aber Szene C testet das Schlafen nur teilweise. Szene B deckt Schlafen ab.

## 7. Nächster Schritt (Vorschlag)
1. Im Kern ein Merkmal `snapshot` anlegen: rapier3d mit `serde-serialize`, dazu `bincode 1`. Funktionen `save_world(&PhysicsWorld) -> Vec<u8>` und `load_world(&[u8])`.
2. Ein Test im Kern nach dem Muster von `probe_main.rs` (Szene C, laden jeden Schritt, bitweiser Vergleich). Dazu die Negativ-Kontrolle.
3. Danach das Gleiche mit der echten Kern-Welt (mit Rückführung, Schlafzeit usw.) und die eigenen Kern-Felder (`sleeping_since`, Zuordnungen) mit speichern.
4. Wasm-Lauf: in Node (`wasm-repeat.mjs`-Muster) speichern, nativ laden, vergleichen.
5. Entscheiden: Gelände übertragen oder aus Zellen neu bauen.

## Dateien
- `rohdaten/speichern_laden/probe_main.rs.txt`, `probe_Cargo.toml.txt`: Testprogramm
- `rohdaten/speichern_laden/rohausgabe_komplett.txt`, `rohausgabe_gross.txt`: Rohausgaben
- `rohdaten/speichern_laden/kopie_aenderungen.diff.txt`: einzige Änderungen an der KOPIE (nur Debug-Hilfen und bincode als Abhängigkeit, um Teile einzeln zu serialisieren). Das Original `$S/sch1k2` und `/home/user/weltraum-spiel` wurden nicht verändert.
