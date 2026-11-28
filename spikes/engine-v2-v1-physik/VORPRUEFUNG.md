# V1 Physik unter Last: Vorprüfung

Basis ist `660fa69fab70dfa9cdde0d306da73e520a20e63e` auf dem lokalen Branch `feature/hestia-engine-v2-phase-0-v1`.

## Aktive Physikfassung

Die [Hestia-Physiksitzung](../../apps/weltraum-browser/src/hestia-prototype/physics/session.ts) lädt Rapier über den [Adapter](../../apps/weltraum-browser/src/hestia-prototype/physics/rapierPort.ts). Der [Import](../../apps/weltraum-browser/src/hestia-prototype/physics/rapier021Candidate.ts) führt zu `rapier-phy01-positive-margin-r05`. Die Kennung in `package.json` allein identifiziert diesen aktiven Import nicht.

- Solverprofil `rapier-0.21.0-phy01.migration2:legacy-impulse-v1`
- Paketrevision `positive-margin-descriptor-package-r05`
- SHA-256 der WASM-Datei und der vom Adapter geladenen eingebetteten WASM-Bytes `f26e8ca898782fc1d903971bfa5c71a4b92bd7ed4c32df05e677faee9e18d0bb`

Der [Collider](../../apps/weltraum-browser/vendor/rapier-phy01-positive-margin-r05/src/geometry/collider.ts) stellt `ColliderDesc.voxels(...)` und `Collider.setVoxel(ix, iy, iz, filled)` bereit. Die Hestia-Sitzung baut Terrain-Collider über `ColliderDesc.trimesh(...)`. Der [strukturelle Physikadapter](../../apps/weltraum-browser/src/hestia-prototype/physics/rapierPort.ts) baut Collider aus Quadern.

## Laufzeitcheck

Ein Node-22.23.5-Lauf lud den Adapter aus dem Worktree. Für den Adapter-Import aus `vendor/.../dist` nutzte der Lauf die vorhandene Ausgabe des lokalen Referenzcheckouts auf demselben Commit. Die SHA-256 der eingebetteten und der eingecheckten WASM-Bytes stimmte mit dem Paketprofil überein.

| Prüfung | Ausgelesene Zellkoordinaten |
| --- | --- |
| Collider mit zwei Zellen angelegt | `(0,0,0)`, `(1,0,0)` |
| `setVoxel(1,0,0,false)`, ein Simulationsschritt | `(0,0,0)` |
| `setVoxel(1,0,0,true)`, ein Simulationsschritt | `(0,0,0)`, `(1,0,0)` |

Der Collider-Handle blieb gleich. In der Welt blieb genau ein Collider. Alle Assertions bestanden, Exitcode `0`.

## Vergleichstest

Die Vorprüfung misst keine Last. Der [V1-Bericht](BERICHT.md) enthält die Ergebnisse, die Grenzen der Messung und die Links zu den Rohdaten.
