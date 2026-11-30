# Rapier R03 in Hestia

## Herkunft

Die Kopie stammt aus `handoff/hestia-other-pc-2026-10-13/ProducerSource/PHY-01/phy-01-rapier-followup/revisions/positive-margin-safe-compile-closure-r03/candidate/`. Kopiert und vor dem Patch je Datei per SHA-256 verglichen wurden `source/Cargo.toml`, `source/src/`, `source/crates/rapier3d/` und `parry3d/` (754 Dateien). Rapier bleibt auf 0.36.0, Parry auf 0.31.1. Beide Archive deklarieren [Apache-2.0](LICENSE-APACHE). Die Pfadabhängigkeiten im Kern nutzen dieselben Paketnamen, Versionen und Features. Deshalb bleibt `Cargo.lock` bytegleich und baut mit `--locked`.

## Gezieltes Wecken bei der Rückführung

Der [Patch](rapier-r03-wake.patch) vergleicht die Kopie direkt mit R03. Er ändert drei Dateien unter `rapier-r03/src/geometry/narrow_phase/`.

- `mod.rs` registriert Collider für einen einzelnen Physikschritt, wenn der Aufrufer ihre Weckentscheidung übernimmt.
- `pair_management.rs` überspringt für diese Collider das pauschale Wecken beim Formwechsel, Entfernen eines Colliders oder Entfernen eines Kontaktpaares.
- `contacts.rs` überspringt beim Kontaktbeginn an denselben Collidern die automatische Aktivierung. Die Kontakte und Inselverknüpfungen werden auch in diesem Fall aktualisiert.

Der Kern nutzt diese Übergabe bei der Rückführung. Er weckt verbliebene Schläfer, deren Voxel-Hülle eine neu belegte Zelle überlappt. Würde die Rasterung einem verbliebenen Schläfer die Auflage nehmen, lässt der Kern die betroffene Stützkette im bisherigen Collider-Verbund und plant die übrige Rückführung dagegen neu. Alle übrigen Änderungen verwenden die normalen Weckregeln. Ein echtes Weckereignis kann weiterhin eine physisch verbundene Rapier-Insel aktivieren. Posen, Geschwindigkeiten, Solverparameter, Kontakte und Ereignisse folgen den bisherigen Rapier-Regeln.

Zum Rückbau die Kern-Aufrufe von `delegate_collider_change_wake` und `finish_collider_change_wakes` sowie den expliziten Weckplan aus der Rückführung entfernen. Danach vom Repository-Stamm `git apply --reverse engine/hestia-core/vendor/rapier-r03-wake.patch` ausführen und den Kern neu bauen. Parry enthält keinen Hestia-Patch.
