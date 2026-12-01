# Risse, Rückführung und teilweiser Stützverlust

Sechs native Tests bestanden im isolierten Teilstand. Die vier Fehlerproben liefen einzeln. Jede lieferte Cargo-Exit 101 an der zugehörigen fachlichen Assertion. Nach dem Wiederherstellen der Produktionsquellen lieferten alle vier Testfilter Exit 0.

## 3 · Vom Terrain zum Körper und weiter zum Kind

Die Fuge zwischen `[37,21,15]` und `[38,21,15]` liegt in der oberen Kante eines Rings. Seine untere Kante hält ihn zusammen. Der erste Schnitt entfernt die Stütze. Der Ring tritt als ein Körper in Rapier ein. Ein Treffer entfernt seine vorstehende Spitze. Das verbleibende Kind trägt die Fuge weiter. Ein zweiter Treffer öffnet die untere Kante. Die beiden oberen Enden gehören danach zu den Körpern 4 und 3. Bei der Fehlerprobe überquerte die Bruchsuche die offene Fuge. Beide Enden gehörten dann zu Körper 3.

Der Materialtest verwendet Seed 17.845.293 und `hallMasonry`. Die Terrainzellen `[71,36,69]` und `[72,36,69]` liegen in verschiedenen Materialregionen. Eine Körperfraktur am benachbarten Voxel liefert zwei getrennte Einzelzellen. Der frühere Y+1-Versatz führt beide in dieselbe Region und erzeugte in der Fehlerprobe ein einziges Stück mit zwei Zellen.

## 4 · Schutt nach dem zweiten Schnitt

Der bestehende Sprengplatztest lässt den 384-Zellen-Körper fallen und einschlafen. Nach seiner Rückführung entfernt ein Schnitt bei `[35,32,35]` eine Ecke. Die gegenüberliegende Zelle `[42,32,42]` liegt weiterhin auf dem Boden. In Schritt 62 gehört sie zu einem neuen Körper. Ohne die Fugen zwischen Rasterplatzierung und vorhandenem Gelände blieb diese Zelle während aller 60 geprüften Folgeschritte am Boden fest.

Die Rasterplanung unterscheidet den Körper, bereits geplante andere Körper und vorhandenes Gelände. Berührt eine zurückgeführte Zelle eine andere Platzierung oder den Untergrund, erhält die Kontaktfläche eine offene Fuge. Innerhalb derselben Platzierung prüft der Kern die ursprünglichen Zellnachbarn und deren Fugen.

## 11 · Zwei Auflagen unter dem schlafenden Balken

Die Geometrie folgt `wake/model-partial-support.mjs raised`. Der Balken besteht aus 80 × 2 × 60 Zellen. Links trägt eine feste Auflage mit x=1,0 bis 1,25 m. Rechts steht die um 45° gedrehte Stütze aus zwölf Voxeln. Ein echter Rapier-Schritt unter Schwerkraft erzeugte positive Normalimpulse an beiden Auflagen. Für die vorgegebene Ausgangslage setzte der Test beide dynamischen Körper mit `RigidBody::sleep()` in Schlaf. Beide blieben während zwölf regulärer `World::step()`-Schritte in Rapier schlafend. Bei jedem Weltschritt prüfte der Test Zell- und Massenbilanz.

Rapier meldete vor der Rückführung zwei tragende Kontaktzeugen rechts. Die Rasterplanung konnte alle zwölf Zellen platzieren, verlor dabei aber mehr als 0,103 m Höhe unter dem Balken. Dessen Schwerpunkt liegt rechts außerhalb der linken Auflage. In Schritt 14 behielt der Produktionspfad die rechte Stütze. Der Balken blieb schlafend. Wenn eine zweite Auflage die Prüfung der verlorenen Kontakte unterdrückt, verschwindet die Stütze. Die Fehlerprobe erkannte die fehlende Rückstellung.

Der Kontrolltest auf demselben Terrainblock ließ einen unbeteiligten Nachbarn schlafen. Ein späterer Schnitt in dessen echte Auflage weckte ihn. Der zweite Kontrolltest führte einen schlafenden Stapel im selben Schritt von unten nach oben zurück.

## Rohwerte der nativen Tests

```text
material cells=Cell([71, 36, 69]),Cell([72, 36, 69]); regions=Cell([10, 5, 10]),Cell([10, 6, 10]); historical shifted region=Cell([10, 6, 9]); child sizes=1,1
ring: material crack=Face { lower: Cell([37, 21, 15]), axis: 0 }, surviving bodies at its ends=4,3
return and cut: 1 returned, opposite corner Cell([42, 32, 42]) detached on step 62
partial support: loaded supports=2, sleeping steps=12, right witnesses=[Vec3(8.198438, 0.478563, 3.9998438), Vec3(8.198485, 0.47850472, 3.7498438)], rasterTop=0.375, comX=5.5000315, retained=true, decisionStep=14
```

Die Messung verwendet den lokalen Windows-Releasebuild mit `CARGO_PROFILE_RELEASE_LTO=false`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`, `CARGO_BUILD_JOBS=2` und `RUST_TEST_THREADS=1`. Cargo-Aufruf je Filter aus dem Worktree:

```text
cargo test --manifest-path engine/hestia-core/Cargo.toml --locked --offline --release --lib <Filter> -- --nocapture
```

| Filter | Bestanden |
|---|---:|
| `ownership_tests` | 3 |
| `cut_preserves_ownership` | 1 |
| `retiring_a_fragment_leaves` | 1 |
| `sleeping_stack_returns` | 1 |

SHA-256 der geprüften Dateien im isolierten Teilstand:

```text
137b95d2c5b7a78f8a7d8ededa476c3450daf3a9ff3be9c18a965db9e10c7e99  src/physics/ownership_tests.rs
4839a70320be11ea506ccb2b92ecb2dd89943d7a5aac3b2ee57e0db05f90ba79  src/physics.rs
b3ec7ceff1f04df21e0605b079b3a38610083afe2cc437b504a4e477e0203a68  src/retirement.rs
efbaebffbb9b4ae144d45946f7ef93c13e9afd10848ff6d8f8c3624b40996bf4  src/impact.rs
1aabacda8a4beac27862fe2a2755ad1dd6887575fdf87d99f8db384f1f2a1b45  src/structure.rs
b344ba5e3aabdbbe40914bdd78e81d44d52474dd18bf26b55120c1562e8ac7aa  hestia_core-2c3c0bbfa19777ef.exe
```
