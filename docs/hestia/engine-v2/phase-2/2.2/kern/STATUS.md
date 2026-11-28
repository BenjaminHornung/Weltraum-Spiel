# Kern für Paket 2.2

Die JS-Signaturen und Berichtsfelder stehen im [Arbeitsvertrag vom 28.11.2026](../SCHNITTSTELLE.md). Der vorhandene Worker kann `submit`, `step`, `bodies` und `take_changes` wie bisher aufrufen.

- Sprengplatz M: `world.submit(1,112,31,80)`.
- Kugelexplosion: `world.submit_sphere(112,31,80,14,2)`.
- Haufen: `new World(17845293n, 1, 1)`.

Die geprüften WASM-Dateien liegen in `apps/weltraum-browser/public/engine-v2/{scalar,simd}/`. Die Vorgabe ist Voxels. Compound bleibt über `shape=0` verfügbar.

## Besitz und Zeitbudget

Direktentfernung und Collider-Update wirken im Änderungsschritt. Die Bruchplanung und der Zusammenhangsindex setzen ihre Arbeit bei Bedarf im nächsten Schritt fort. Ein abgetrenntes Teil bleibt bis zur Freigabe im Gelände und kollidiert dort. Bei einem weiteren Edit wird die Analyse für das geänderte Gelände neu begonnen. Noch wartende Teile liefern dafür Startzellen.

Die verteilte Arbeit hat standardmäßig ein Budget von 3,5 ms. Das Budget verkleinert sich, wenn der vorherige Physikschritt weniger Spielraum bis 16,7 ms lässt. Der Kern reserviert zusätzlich 2 ms. Pro Schritt gibt er bis zu einen Körper und vier Partikel frei. Teile unter acht Zellen werden Darstellungs­partikel. Die Obergrenze zählt vorhandene Rapier-Körper einschließlich schlafender Körper. Sie beträgt 96 im Sprengplatz und 200 im Haufen. `activeBodies` zählt wache Körper.

Im Sprengplatz versucht der Kern nach 120 Schlafschritten die Rückführung. Die Zellmitten müssen sich eindeutig freien Rasterzellen zuordnen lassen. Das Ziel braucht tragendes Gelände und Abstand zu anderen Körpern. Findet der Kern keine gültige Platzierung, bleibt der Körper erhalten und wird nach 30 Schritten erneut geprüft. Eine erfolgreiche Rückführung veröffentlicht die entfernte Körper-ID und die neuen Gelände-Belegungen zusammen. Der Kalibrierfall Haufen behält alle Rapier-Körper für die Zählung.

Der Sphere-Messfall schneidet mit Radius 14 Zellen (1,75 m) um die Zellmitte von `[112,31,80]`. Die Bruchzone reicht vier Zellen weiter. Bis an diesen Rand nimmt der maximale radiale Geschwindigkeitszuwachs von 2 m/s linear ab. Das direkte Entfernen beschränkt sich auf belegte Zellen innerhalb des Radius.

## Geprüft

Der native Release-Test meldete `72/72 Referenzfälle stimmen` und `6 passed; 0 failed`. S prüft den Besitzwechsel, 384 Zellen und 1.800 kg in beiden Formen über Freigabe und Rückführung. Ohne Geländeentnahme blieben 384 Zellen doppelt belegt. Ohne Einfügen bei der Rückführung fehlten 384 Zellen. Mit der Endhöhe anstelle der Höhe beim Überqueren der Wand meldete der Austrittstest fälschlich `ThroughWall`. Alle drei Fehlerproben schlugen an der jeweiligen Verhaltensassertion fehl. Die Tests bestanden nach dem Rückbau.

Der isolierte Parry-Test leert bei `set_voxel` zwei interne 8³-Teilblöcke mit jeweils einer Zelle. Er erwartet `Bvh::remove: key not present` und fällt auf, sobald sich das Verhalten der archivierten Parry-Version ändert. Der produktive Kern baut Gelände-Collider aus der aktuellen Blockbelegung neu und aktualisiert nur die Fugenflächen.

| WASM-Funktionsfall | Direkt entfernte Zellen | Freigegebene Körper | Partikelgruppen (Zellen) |
|---|---:|---:|---:|
| M, Scalar und SIMD mit beiden Formen | 5.000 | 52 | 28 (38) |
| Sphere, Scalar und SIMD mit beiden Formen | 4.992 | 45 | 38 (60) |

Eine zusätzliche SIMD-Funktionsprobe bis Schritt 400 meldete für M eine Rückführung und für Sphere null Rückführungen. Der native S-Test belegt die vollständige Rückführung für beide Formen.

Im Haufen startet jeder neue Körper innerhalb der 12 × 12 m großen Mulde und unter der Wandoberkante. Boden und Wände sind 1 m stark. Die Wandoberkante liegt 8 m über dem Muldenboden. CCD ist aktiv. Der erste Entwurf ließ die Startlagen bei dichtem Nachschub nach oben wachsen. In einer kurzen Voxel-Probe registrierte er vier Bodendurchtritte. Die jetzige Fassung begrenzt die Startlagen und hat einen dickeren Boden. Die Austrittszählung prüft Ecken belegter Zellen an der Grenzfläche zwischen dem vorherigen und dem aktuellen Schritt.

| SIMD-Funktionsprobe mit 200 Körpern, Schritt 740 | Höhe über Boden | Über Wand | Durch Wand | Durch Boden |
|---|---:|---:|---:|---:|
| Voxels | 4,18 m | 0 | 0 | 0 |
| Compound | 3,93 m | 0 | 0 | 0 |

### Bau und Hashes

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
foreach ($mode in @('test','native','wasm-scalar','wasm-simd')) {
    & $pwsh -NoProfile -File engine/hestia-core/build.ps1 $mode
}
& $node engine/hestia-core/wasm-smoke.mjs simd voxels
& $node engine/hestia-core/wasm-calibrate.mjs simd voxels 200 740 probe
```

| WASM | SHA-256 |
|---|---|
| Scalar | `fef787d949425b7fbae6b7bb3fe6e3bbbfbf0577e73e88da85589da30ab7d6f2` |
| SIMD | `748ecc73bfc6d28e97390af0d6cbfaa8997c21d5be7dcec4f837e0fac06fd6fb` |

### Messbefehle für den Controller

```powershell
$exe = Join-Path (Get-Location) 'engine/hestia-core/target/release/sprengplatz.exe'
& $exe M voxels 361
& $exe sphere voxels 361
& $exe haufen voxels 1200 120
& $node engine/hestia-core/wasm-calibrate.mjs simd voxels 120 1200
```

Im Haufen ist das letzte Argument des nativen Programms bzw. das dritte Argument des WASM-Skripts das Körperlimit. Beide Programme akzeptieren `compound` und `voxels`. Das WASM-Skript akzeptiert auch `scalar`. Die Aufrufe geben Berichte je Schritt aus. Die Kalibrierung wertet die tatsächlich bewegten und wachen Körper aus. Das Zeitverhältnis des WASM-Skripts umfasst den gepausten Lauf im Node-Prozess. Für den Browser und die GPU gelten die Messungen des Controllers.

## Vermutet und offen

Die Staffelung verteilt den Kontaktaufbau über mehrere Schritte. Die Funktionsproben belegen die Zellzahlen und die Besitzwechsel. Die 16,7-ms-Grenze im Browser, die tragbare Körperzahl, der Zeitlupenfaktor und die Sichtbarkeit nach höchstens zwei Bildern bleiben bis zur gemeinsamen Messreihe offen.
