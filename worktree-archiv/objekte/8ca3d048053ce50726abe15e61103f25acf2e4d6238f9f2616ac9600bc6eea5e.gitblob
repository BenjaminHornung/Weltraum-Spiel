# Rapier R03 in Hestia

## Herkunft

Die Kopie stammt aus `handoff/hestia-other-pc-2026-10-13/ProducerSource/PHY-01/phy-01-rapier-followup/revisions/positive-margin-safe-compile-closure-r03/candidate/`. Kopiert und vor dem Patch je Datei per SHA-256 verglichen wurden `source/Cargo.toml`, `source/src/`, `source/crates/rapier3d/` und `parry3d/` (754 Dateien). Rapier bleibt auf 0.36.0, Parry auf 0.31.1. Beide Archive deklarieren [Apache-2.0](LICENSE-APACHE). Die Pfadabhängigkeiten im Kern nutzen dieselben Paketnamen, Versionen und Features. Deshalb bleibt `Cargo.lock` bytegleich und baut mit `--locked`.

## Gezieltes Wecken bei der Rückführung

Der [Patch](rapier-r03-wake.patch) vergleicht die Kopie direkt mit R03. Er ändert drei Dateien unter `rapier-r03/src/geometry/narrow_phase/`.

- `mod.rs` registriert Collider für einen einzelnen Physikschritt, wenn der Aufrufer ihre Weckentscheidung übernimmt.
- `pair_management.rs` überspringt für diese Collider das pauschale Wecken beim Formwechsel, Entfernen eines Colliders oder Entfernen eines Kontaktpaares.
- `contacts.rs` überspringt beim Kontaktbeginn an denselben Collidern die automatische Aktivierung. Die Kontakte und Inselverknüpfungen werden auch in diesem Fall aktualisiert.

Der Kern nutzt diese Übergabe bei der Rückführung. Er weckt verbliebene Schläfer, deren Voxel-Hülle eine neu belegte Zelle überlappt. Würde die Rasterung einem verbliebenen Schläfer die Auflage nehmen, lässt der Kern die betroffene Stützkette im bisherigen Collider-Verbund und plant die übrige Rückführung dagegen neu. Alle übrigen Änderungen verwenden die normalen Weckregeln. Ein echtes Weckereignis kann weiterhin eine physisch verbundene Rapier-Insel aktivieren. Posen, Geschwindigkeiten, Solverparameter, Kontakte und Ereignisse folgen den bisherigen Rapier-Regeln.

Zum Rückbau die Kern-Aufrufe von `delegate_collider_change_wake` und `finish_collider_change_wakes` sowie den expliziten Weckplan aus der Rückführung entfernen. Danach vom Repository-Stamm `git apply --reverse engine/hestia-core/vendor/rapier-r03-wake.patch` ausführen und den Kern neu bauen.

## Bit-identische Beschleunigung der Voxel-Voxel-Kontaktberechnung (Parry)

Der geprüfte Einsatzbereich ist Hestias Zellkante von 0,125 m mit Parrys Standard-Dispatcher für Voxel-Voxel-Kontakte. Andere Zellgrößen und eigene Dispatcher benötigen eigene Kontaktvergleiche.

Die Patch-Dateien und ihre betroffenen Rust-Quellen verwenden LF. Die Regeln stehen in der benachbarten `.gitattributes` und gelten auch beim Checkout unter Windows.

Für den direkten Kontaktvergleich im Repository-Stamm `python3 engine/hestia-core/tests/compare_voxel_contacts.py` ausführen. Das Skript benötigt Python 3, Git und die Rust-Toolchain für den Kern. Die Umgebungsvariablen `GIT` und `CARGO` können auf die jeweiligen Programme zeigen. Es nimmt beide Patches in einer temporären Kopie zurück und prüft, ob sie sich wieder anwenden lassen. Anschließend vergleicht es die vollständigen geordneten Kontaktdatensätze der Testgeometrien mit und ohne Parry-Patch.

Der [Patch](parry3d-voxels-narrow-phase.patch) vergleicht `vendor/parry3d` direkt mit der unveränderten Parry-0.31.1-Kopie aus R03. Er ändert vier Dateien unter `parry3d/src/`:

- `shape/voxels/voxels.rs`: ersetzt die Euklidische Division in `voxel_to_chunk_key` bei Zweierpotenz-Chunkgröße (8 in 3D, 16 in 2D) durch arithmetischen Rechtsshift und ergänzt `for_each_voxel_in_range` mit Einzel-Chunk-Schnellpfad (`span == 1` ohne BVH-Durchlauf, Cache des letzten Chunks) sowie Vorfilterung auf `VoxelState` vor dem Aufbau von `VoxelData` bei unveränderter Traversierungsreihenfolge (`(lx, ly, lz)` bzw. exakte BVH-Blattfolge für `span > 1`).
- `query/contact_manifolds/contact_manifolds_voxels_shape.rs`: ergänzt `CanonicalVoxelShape::from_voxel_with_domain`, sodass `voxels.domain()` einmal je Paar statt je Voxel berechnet wird.
- `query/contact_manifolds/contact_manifolds_cuboid_cuboid.rs`: ersetzt den Heap-`Vec::clone` der Kontaktpunkte durch ein Stack-`ArrayVec<_, 8>` (vorhandene Parry-Abhängigkeit, `Cargo.lock` bleibt unverändert).
- `query/contact_manifolds/contact_manifolds_voxels_voxels.rs`: zieht paarkonstante Größen (`domain`, transformierte Halbausdehnungen, reziproke Voxelgrößen) vor die Schleifen, konstruiert `CanonicalVoxelShape::cuboid` erst bei Bedarf (`!manifold_updated`), ruft `contact_manifold_cuboid_cuboid` direkt statt über `&dyn PersistentQueryDispatcher`/`&dyn Shape` auf, bricht `detect_hit` früh ab, prüft bei der Punktfilterung zuerst die AABB-Zugehörigkeit und nutzt `for_each_voxel_in_range` unter vollständiger Beibehaltung beider Schleifenrichtungen (Loop 1 und Loop 2).

Geometrie, Kontaktpunkte, Reihenfolge, Solver-Eingaben und Endzustandshashes bleiben bit-identisch (geprüft in `sprengplatz.exe` nativ, `wasm-repeat.mjs` Scalar/SIMD sowie über alle 4.169 gemeinsamen `repeat-sphere`-Schritte im Browser).

Zum Rückbau vom Repository-Stamm `git apply --reverse engine/hestia-core/vendor/parry3d-voxels-narrow-phase.patch` ausführen und den Kern neu bauen.
