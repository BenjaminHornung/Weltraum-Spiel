# Kern für Paket 2.1

## Worker-Schnittstelle

Beide Module sind gebaut und liegen in `apps/weltraum-browser/public/engine-v2/{scalar,simd}/`. Beide verwenden dieselbe Schnittstelle.

```ts
await module.default() // lädt hestia_core_bg.wasm neben der JS-Datei
const world = new module.World(seed /* bigint */, shape /* 0 = Compound, 1 = Voxels */)
world.submit(kind /* 0 = Cut, 1 = Grenade */, x, y, z) // ganzzahlige Zellkoordinaten
const report = JSON.parse(world.step())
const states = world.bodies()
const changes = world.take_changes()
```

- `states.ids(): Uint32Array`, `states.poses(): Float32Array` mit `[x,y,z,qx,qy,qz,qw]` pro Körper, `states.sleeping(): Uint8Array` mit 0 oder 1 pro Körper. Pose in Metern am Ursprung des Körperrasters.
- `changes.block_keys(): Int32Array` mit Blockkoordinaten `[bx,by,bz]` pro Block. `changes.block_bits(): Uint8Array` mit 512 Byte pro Block, x zuerst, dann y und z. Das niederwertigste Bit steht an erster Stelle. Ein leerer Block hat 512 Nullbytes. Direkt nach dem Konstruktor enthält `take_changes()` alle Anfangsblöcke.
- `changes.body_ids(): Uint32Array`, `changes.body_origins(): Int32Array` mit Weltzellkoordinaten `[x,y,z]` pro neuem Körper. `changes.body_offsets(): Uint32Array` enthält Zellindizes (Anfang, dann ein Ende pro Körper). `changes.body_cells(): Int32Array` enthält lokale Zellkoordinaten `[x,y,z]` pro Zelle. `changes.removed_ids(): Uint32Array` liefert entfernte Körper-IDs. IDs beginnen bei 1.
- Die Arrays gehören JavaScript. Nach dem Auslesen `states.free()` und `changes.free()` aufrufen. Das Auslesen einer Methode entnimmt ihren Inhalt.
- Berichtsfelder `step` (ab 1), `totalMs`, `generateMs`, `applyMs`, `connectivityMs`, `formationMs`, `rapierTransferMs`, `physicsMs`, `removedCells`, `newBodies`, `movingBodies`.

Startwert für den Funktionsnachweis ist `17845293n`. Der S-Schnitt liegt bei `[34,12,34]` am Fuß des kleinen Überhangs. **Der M-Referenztreffer liegt bei `[112,31,80]` auf der Oberseite des großen Überhangs.** Die bisherige Bodenstelle `[256,11,256]` bleibt als `M-floor` für die Diagnose verfügbar. Die Grundfläche liegt bei 1,5 m. Das Gelände reicht in x und z von 0 bis 64 m. Das Felsmassiv im hinteren Bereich reicht bis 16 m Höhe.

## Gelände und Bruchmuster

Der Sprengplatz nutzt ein Raster von 512 × 128 × 512 Zellen. Die Grundfläche ist 12 Zellen dick. Die beiden Überhänge und das Felsmassiv stehen darauf. Zwischen dem großen Überhang und seiner Aufschlagfläche liegen 0,375 m freier Fall. Es gibt einen Rapier-Voxel-Collider je belegtem 16³-Block. Diese Aufteilung entspricht dem Änderungsraster des Workers.

Geländeänderungen bauen die Collider der betroffenen Blöcke aus der neuen Belegung. Wenn Zellen an einer Blockgrenze wegfallen, baut der Kern auch den direkten Nachbar-Collider neu und verbindet die Fugen in Rapier erneut. Das behebt einen reproduzierten Absturz in der archivierten Parry-Version. Das Löschen der letzten Zelle eines internen Voxel-Teilblocks führte über `Voxels::set_voxel` zu `Bvh::remove: key not present`. Die Blockdaten für den Worker enthalten weiterhin nur geänderte Belegungen.

Das Voronoi-Raster verwendet eine leicht versetzte Keimzelle je 10 × 7 × 10 Zellen. Der Kern berechnet die Keime für die Schadenszone aus den globalen Koordinaten und dem Weltstartwert. Er speichert nur die bereits gelösten Fugen. Der Schnitt löst Fugen direkt um das Schnittvolumen. Die Granate löst zusätzlich Fugen am Rand der Schadenszone und vereinzelt bis zu 24 Zellen an der Schnittkante. Trifft das Schnittvolumen auf Luft, ergänzt der Kern nahe belegte Zellen bis zum Soll von 5.000 Zellen. Das setzt genügend Material im Suchbereich voraus.

Aktuell erhalten auch Einzeller einen dynamischen Körper. Entsorgung und Rückführung ruhender Trümmer gehören zu Paket 2.2. Das Feld `removed_ids()` ist deshalb in 2.1 leer.

## Bau und Funktionsprüfung

Befehle ab Worktree-Wurzel. Verwendet wurden Rust 1.97.1 und wasm-bindgen CLI 0.2.130 unter `C:/IFI_SourceCode/Utils/Rust`. Die Builds verwenden `Cargo.lock` und `--locked`.

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 native
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 test
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-scalar
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-simd
& $node engine/hestia-core/wasm-smoke.mjs scalar
& $node engine/hestia-core/wasm-smoke.mjs simd
```

Ausgabe des nativen Tests: `72/72 Referenzfälle stimmen` und `4 passed; 0 failed`. Die Fälle prüfen Status, entfernte Zellen, Fragmentzellen, Quader und Masseigenschaften gegen die archivierte TypeScript-Erwartung. Die separate Massenprüfung kontrolliert das Gewicht und den lokalen Schwerpunkt am Rapier-Körper für beide Formen. Die Fehlerproben ließen je den erwarteten Test scheitern. Ohne Blockübergänge meldete der Referenztest zwei Fragmente statt eines. Halbe Rapier-Masse verletzte die 1.800-kg-Erwartung. Ein fest verdrahteter Startwert lieferte gleiche Fugen bei verschiedenen Seeds. Nach dem Rückbau bestanden alle Tests wieder.

`fixtures/reference-input.json` stammt aus `spikes/engine-v2-v2-kern/reference.mjs`. Für den Export lief eine Kopie der Datei in `engine/hestia-core/target/` mit angepasstem Wurzelpfad `../../../` und Node `--experimental-transform-types`. Die erzeugte Erwartung war bytegleich zum archivierten `reference-expected.json`. Der Test liest die archivierte Erwartung direkt.

Die archivierte Rapier-Version 0.36.0 kennt das Feature `simd-stable` nicht. Cargo meldete dafür `rapier3d does not have that feature`. Die enthaltene Implementierung verwendet standardmäßig den Vier-Lane-Pfad über `wide`. Die SIMD-Bauart schaltet WASM-`simd128` ein. Jeder WASM-Smoke prüft das Merkmal im kompilierten Modul, die Typed Arrays und die Zellbilanz. Er prüft für beide Fragmentformen, dass die Bruchstücke mindestens 25 cm fallen und die Körper anschließend einschlafen. Mit dem alten Bodentreffer schlug dieser Test erwartungsgemäß fehl: `0/76 bodies fell 25 cm`.

### Diagnose des bisherigen M-Treffers

Am Boden hatten 26 der 76 Körper direkten Kontakt zum festen Gelände unter ihren Zellen. Beim ersten nativen Schritt waren alle 76 Körper in beiden Varianten wach. Mit Voxels gab es sofort 17 Geländekontakte und 20 Kontakte zwischen Bruchstücken im Solver. Die höchste Geschwindigkeit betrug 0,00276 m/s und blieb unter der Bewegungsschwelle von 0,05 m/s. Die Körper schliefen in Schritt 31.

Compound meldete in Schritt 1 null Geländekontakte und 110 Kontakte zwischen Bruchstücken. Die höchste Geschwindigkeit von 0,1635 m/s entspricht einem Schritt freier Fallbeschleunigung. Beide Varianten meldeten dabei keine Eindringtiefe. Compound erreichte erst nach dem Anlaufen der Simulation 23,2 mm Eindringtiefe am Gelände und schlief in Schritt 42. Das Einsinken erklärt die frühe Bewegungsmeldung. Ein sichtbarer Fall erfordert eine freie Fallstrecke.

SHA-256 der WASM-Dateien mit dem neuen M-Referenztreffer.

| WASM | SHA-256 |
|---|---|
| Scalar | `a392482788ddf38bc5a14da86734e19b3ebefe1f487f6e3b739c7ecc2ad23120` |
| SIMD | `94bfe900acd9d25b4f2121e6d69dbf580e85bd1fc62e7bb279435603d9018c6e` |

## Gemessen in einzelnen Funktions-Smokes

Die Welt startete mit 3.401.220 Stein-Zellen und 1.102 Gelände-Collidern. Der Aufbau samt erstem internem Rapier-Schritt dauerte in den nativen Kurztests 361–382 ms. In Node dauerte der erste Aufbau 568 ms mit Scalar und 588 ms mit SIMD. Dabei stieg der lineare WASM-Speicher von 1,125 MiB auf 12,19 MiB. Der Wert enthält die reservierten WASM-Seiten. Der native Prozessspeicher ist offen.

| Lastklasse | Direkt entfernt | Bruchstücke | Einzeller | In Körper übertragene Zellen |
|---|---:|---:|---:|---:|
| S, beide Formen nativ | 64 | 1 | 0 | 384 |
| M, beide Formen nativ und in beiden WASM-Smokes | 5.000 | 54 | 26 | 9.792 |
| M-floor, beide Formen nativ | 5.000 | 51 | 25 | 13.490 |

Beim nativen S-Test fiel das einzelne Bruchstück bei beiden Formen bis zur Grundfläche und schlief ein. Beim M-Treffer meldeten beide WASM-Bauarten und beide Formen in Schritt 1 jeweils 80 bewegte Körper. Bis Schritt 15 waren alle 80 Körper mehr als 25 cm gefallen. Schritte sind ab dem Treffer gezählt.

| WASM | Alle Körper schlafen, Compound | Alle Körper schlafen, Voxels |
|---|---:|---:|
| Scalar | 241 | 190 |
| SIMD | 165 | 203 |

## Messreihe des Controllers

```powershell
$exe = Join-Path (Get-Location) 'engine/hestia-core/target/release/sprengplatz.exe'
& $exe S compound 361
& $exe S voxels 361
& $exe M compound 361
& $exe M voxels 361
```

Je Aufruf läuft ein frischer Sprengplatz. Die Änderung wirkt in Schritt 61. Das Programm gibt Startzeit, Fragmentgrößen und alle Schrittzeiten als JSON aus. Das Argument `smoke` verkürzt den Lauf auf einen Schritt mit sofortiger Änderung. `M-floor` wählt den ursprünglichen Bodentreffer für die Diagnose. Für die Messreihe die Aufrufe nacheinander ausführen.

## Vermutet und offen

SIMD-Gewinn, Budget über längere Läufe und Verhalten bei 20 FPS bleiben bis zur Messreihe offen. Die Zahl der Bruchstücke kann an Felskanten und nach vorherigen Treffern abweichen. Browser-Abnahme und Messreihen liegen beim Controller. Der gemeinsam vereinbarte Vertrag in `SCHNITTSTELLE.md` ist unverändert.
