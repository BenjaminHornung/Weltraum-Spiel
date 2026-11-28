# Hestia Engine V2 · Phase A

Basis ist `660fa69fab70dfa9cdde0d306da73e520a20e63e` auf `feature/hestia-engine-v2-phase-0-v1`. Die Testseite steuert den Spike. Sie enthält keine Produktdarstellung.

## Phase A2

S und M laufen zuerst 60 gemessene Schritte in der laufenden Welt. Schritt 61 erhält den Schnitt. Im Browser sendet die Seite den Ausschnitt und für M zusätzlich Schadenszone, Voronoi-Raster, Seed und Anzahl der Kleinteilkeime an den Worker. Nativ erhält derselbe Kern eine typisierte Beschreibung. Die Zeit `generateMs` erfasst das Erzeugen der Zell- und Fugenliste. Im Browser zählt auch das Serialisieren und Kopieren der kompakten Beschreibung nach dem Nachrichteneingang dazu. Die schlechteste Sekunde berücksichtigt Vorlauf, Schnitt und Nachlauf. Die Phasen stehen an jedem Schritt in den Rohdaten.

Für M erfassen Schritt 61 und 62 Rapier-Zeiten für Broadphase, abschließende Broadphase, Narrowphase, Inselbildung, Solver, Wartung der Solver-Daten und CCD-Zeitpunktberechnung. Der Spike vergleicht Collider-Handles mit dem vorherigen Schritt und zählt neue und aktive Paare. Rohmanifolds und Punkte kommen aus der Narrowphase. Solver-Manifolds und Punkte werden separat gezählt, weil Rapier mehrere Rohmanifolds zu einem Solver-Manifold zusammenfassen kann.

Die Variante „verteilt“ entfällt. Der Spike überträgt Terrain-Zellen und Fragmentkörper im selben Schritt. Eine gestaffelte Übergabe müsste für die wartenden Fragmente eine konsistente Gelände-Repräsentation und Besitzgrenze über mehrere Schritte halten. Dafür fehlt dem Spike ein Modell.

Der Haufen nutzt 16 Fallpositionen in einer 52 × 52 Zellen breiten Mulde. Alle 27 Schritte fällt die nächste Lage. Der Start liegt über dem aktuellen oberen Zellrand des Vorgängers in derselben Säule. Nach dem Einsetzen bewegt allein Rapier die Körper. Der Seed `68800214` mischt 200 Größen über 50 bis 500 Zellen. Die Formen haben plane Auflageflächen und unregelmäßige, ausgesparte Ränder. Die Fallpositionen erzeugen reproduzierbare Stapel. Die Szene modelliert damit keine zufällig vermischte Schüttung.

Als ruhend auf Fragmenten zählt ein Körper nur, wenn er die Ruheschwelle erfüllt, keinen vertikalen Geländekontakt hat und über tiefere, ebenfalls ruhende Fragmente am Gelände abgestützt ist. Die Auswertung verwendet die Solver-Manifolds einschließlich zusammengefasster Kontakte. Die Haufenhöhe ist der höchste belegte Zellrand über der Bodenoberfläche. Die Zahl der Lagen ist die längste so belegte Stützkette.

Die ersten vollständigen A2-Haufen-Läufe meldeten je vier Abweichungen bei der Trägheit. Der maximale absolute Fehler betrug 0,012575 kg m². Masse und Schwerpunkt lagen innerhalb der Toleranzen. Die finalen Läufe prüfen den Fehler bereits bei der Umrechnung des Zell-Tensors in die Rapier-Hauptachsen. Überschreitet nur dort die f32-Zerlegung die bestehende Toleranz, berechnet der Spike die Hauptachsen in f64 und übergibt sie als f32 an Rapier. Das gilt für den neuen Haufen. M und die historische Fallprobe verwenden weiterhin ihre bisherige Umrechnung. [Haufen-Pilot mit Trägheitsabweichungen](a2-pile.json)

### Haufen im finalen Stand

Alle vier Proben endeten nach 570 Schritten und 9,48 bis 9,49 Sekunden. Alle 200 Körper schliefen. Kein Körper verließ die Mulde oder unterschritt die Bodengrenze. Die vier f64-Umrechnungen pro Probe entfernten alle Trägheitsfehler über der unveränderten relativen Toleranz von 0,005 %. Masse und Schwerpunkt bestanden ebenfalls.

| Umgebung | Form | Ruhen nur auf Fragmenten | Ruhen auf Gelände | Kontaktpaare | Lagen | Höhe | Schlechteste Sekunde Ø | Längster Schritt |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Nativ | Voxel | 183 | 17 | 184 | 13 | 9,46 m | 0,569 ms | 2,182 ms |
| Nativ | Quaderverbund | 184 | 16 | 184 | 13 | 9,46 m | 0,687 ms | 5,662 ms |
| Browser | Voxel | 183 | 17 | 184 | 13 | 9,46 m | 1,276 ms | 8,100 ms |
| Browser | Quaderverbund | 184 | 16 | 184 | 13 | 9,46 m | 0,929 ms | 13,355 ms |

Die Kontaktpaare zählen Fragment gegen Fragment. Alle 184 Paare hatten mindestens einen vertikalen Solver-Kontakt. In keiner Probe gab es einen Schritt über 16,7 ms. Die Größen umfassen 50 bis 500 Zellen. Alle 200 Körper sind unregelmäßig. Zusammen enthalten sie 54.901 Zellen.

| Zellen je Körper | Anzahl |
| --- | ---: |
| 50–99 | 23 |
| 100–149 | 22 |
| 150–199 | 22 |
| 200–249 | 22 |
| 250–299 | 22 |
| 300–349 | 22 |
| 350–399 | 22 |
| 400–449 | 22 |
| 450–499 | 22 |
| 500 | 1 |

Die Einzelgrößen und die Endprüfung stehen in den [finalen Haufen-Rohdaten](a2-verified-pile.json).

### M nach 60 Schritten

Alle vier Läufe erzeugten dieselbe Änderung wie Phase A. Sie entfernten **5.000 Zellen**, lösten **8.749 Fugen** und übergaben **52 unregelmäßige Fragmente plus 25 Einzelzellen** in Schritt 61 an Rapier. Alle 77 Körper schliefen am Ende. Die Zusammenhangssuche beschriftete 12 Blöcke neu. Sie scannte dabei 49.152 Zellplätze, beschriftete 31.864 belegte Zellen und besuchte 157 Komponenten mit insgesamt 31.864 Zellen. Dazu kamen 4.472 geprüfte Zellen an Blockgrenzen.

| Browser | Vorlauf Ø | Änderung erzeugen | Anwenden | Zusammenhang | Bildung | Übergabe | Physik | Schritt 61 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Voxel | 0,060 | 13,405 | 1,245 | 10,840 | 1,825 | 6,595 | 55,310 | **89,220** |
| Quaderverbund | 0,082 | 11,335 | 1,320 | 9,700 | 5,040 | 7,110 | 26,095 | **60,600** |

Alle Zeiten in ms. Der Vorlauf hat 60 Schritte. Der Mittelwert der schlechtesten 60 Schritte liegt bei 3,700 ms für Voxel und 3,201 ms für Quader. In jedem Lauf überschreitet Schritt 61 als einziger die 16,7-ms-Grenze.

| Browser | Schritt | Broadphase | Broadphase am Ende | Narrowphase | Inseln | Solver | Solver-Pflege | CCD-TOI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Voxel | 61 | 0,370 | 0,050 | **48,825** | 0,000 | 5,615 | 0,140 | 0,000 |
| Voxel | 62 | 0,270 | 0,360 | 0,045 | 0,000 | 1,615 | 0,000 | 0,000 |
| Quaderverbund | 61 | 0,285 | 0,045 | **18,300** | 0,005 | 7,030 | 0,125 | 0,000 |
| Quaderverbund | 62 | 0,110 | 0,270 | 0,040 | 0,005 | 2,440 | 0,005 | 0,000 |

| Browser | Schritt | Neue Paare | Aktive Paare | Rohmanifolds | Rohpunkte | Solver-Manifolds | Solver-Punkte |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Voxel | 61 | 983 | 328 | 17.936 | 16.432 | 898 | 3.066 |
| Voxel | 62 | 0 | 328 | 17.936 | 16.432 | 898 | 3.066 |
| Quaderverbund | 61 | 514 | 244 | 7.525 | 30.850 | 1.493 | 4.943 |
| Quaderverbund | 62 | 0 | 244 | 7.525 | 30.850 | 1.493 | 4.943 |

Die Narrowphase braucht beim Einfügen mehr Zeit als jede andere Rapier-Phase. Im Folgeschritt bleiben die Paare und Kontaktzahlen gleich, während die Narrowphase unter 0,05 ms fällt. Das Erzeugen der Schnitt- und Fugenliste kostet im Browser 11,335 bis 13,405 ms. Für M war CCD in beiden Hauptvarianten aus. [Finale M-Rohdaten nativ und Browser](a2-verified-m.json)

### Ursache des Bodendurchbruchs im zweiten Phase-A-Pilot

Die native Voxel-Reproduktion verwendet die ursprüngliche 74-Zellen-Mulde und alle ursprünglichen Falllagen. Beim Einsetzen überlappten null Fragmentzellen mit Gelände und null mit anderen Fragmenten. Fragment 174 verließ die Mulde in Schritt 99 vollständig. Seine linke belegte Zellgrenze lag bei X = 9,258 m. Der Boden endet bei X = 9,250 m. Beim ersten Unterschreiten der Bodengrenze in Schritt 114 lag das Fragment schon ab X = 9,614 m. In Schritt 123 lag sein gesamtes Volumen unter Y = 0. Es fiel somit außerhalb der Bodenfläche. Ob es über die Wandoberkante flog oder durch die Wand ging, bleibt aus der gespeicherten Spur offen: Am Ost-Rand X = 9,250 m lag die Wandhöhe bei Y = 1,625 m, während der Fragment-AABB beim Austritt Y = 1,210–2,341 m umfasste.

Die getrennte Untervariante `LegacyCcd` aktivierte CCD für alle 200 dynamischen Körper. Sie lieferte dieselben drei Übergänge mit denselben Posen und Geschwindigkeiten. Ein Durchtunneln der Bodenplatte ist für diese Reproduktion durch die gemessenen Koordinaten ausgeschlossen. Beide Fehlläufe bleiben erhalten. [Originalpilot](pilot-final.json), [Reproduktion](a2-verified-legacy.json), [CCD-Reproduktion](a2-verified-legacyccd.json)

### A2 bauen und wiederholen

Aus der Worktree-Wurzel. Für einen neuen sauberen Build einen anderen Zielnamen wählen. Der Worker verwendet nun wasm-bindgen **0.2.130** und Rapier `profiler` mit `web-time` **1.1.0**. Der Installer wurde im portablen Cargo-Home mit `--version 0.2.130 --locked --jobs 4` ausgeführt. Die MSVC/WDK-Pfade stehen in `build.ps1`. Das Build-Skript prüft die CLI-Version beim WASM-Bau.

Nativ und WASM wurden aus dem zuvor nicht vorhandenen Zielverzeichnis `target-a2-verified/` mit Exitcode 0 gebaut. Die SHA-256-Werte sind `f76ddd3119ceea079d89c124e3b80ddea7fcc9bfb3764d219ac452f7c95d9514` für das native Programm und `e43091b1154e35a0a57cfbf3428725c40a32d7d5bbb92493400641dbdd67dcb1` für das im Browser geladene WASM. Der erneute Vergleich ergab 72/72. Die separate Fugenprüfung ergab 1/1. [A2-Vergleich](reference-comparison-a2-verified.json), [A2-Ist](reference-actual-a2-verified.json)

```powershell
$spike = './spikes/engine-v2-v2-kern'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$target = 'target-a2-verified'
& "$spike/build.ps1" native $target
& "$spike/build.ps1" wasm $target
& "$spike/build.ps1" reference-test $target
& $node --experimental-transform-types "$spike/reference.mjs"
& $node "$spike/compare.mjs" $target a2-verified
& "$spike/measure.ps1" -Phase A -Scene S -Steps 240 -TargetDirectory $target -Output repeat-a2-S
& "$spike/measure.ps1" -Phase A -Scene M -Steps 240 -TargetDirectory $target -Output repeat-a2-M
& "$spike/measure.ps1" -Phase A -Scene Pile -Steps 570 -TargetDirectory $target -Output repeat-a2-Pile
& "$spike/measure.ps1" -Phase A -Runtime native -Scene Pile -Variant Voxels -PileCase Legacy -Steps 240 -TargetDirectory $target -Output repeat-a2-legacy
& "$spike/measure.ps1" -Phase A -Runtime native -Scene Pile -Variant Voxels -PileCase LegacyCcd -Steps 240 -TargetDirectory $target -Output repeat-a2-legacy-ccd
```

### Abschluss und Bereinigung

Die gebauten Programme lieferten zwölf reguläre Proben und zwei Diagnoseproben. Alle 14 beendeten den Lauf mit Exitcode 0 und blieben mit ihrer gemessenen Simulationsdauer unter zehn Sekunden. Der Prozesswächter prüfte vor jedem Lauf auf konkurrierende Spike-Prozesse. In S löste der Schnitt nach 60 Vorlaufschritten je ein Fragment mit 384 Zellen. Das Fragment schlief am Ende in allen vier Proben. Die längsten S-Browser-Schritte lagen bei 5,325 und 8,870 ms. [Finale S-Rohdaten](a2-verified-s.json)

Gelöscht wurden die früheren Ziele `target/`, `target-a/`, `target-dev/`, `target-final/`, `target-phase-a/` und `target-r05/` sowie die A2-Zwischenziele `target-bindgen/`, `target-a2/` und `target-a2-final/`. Zusammen enthielten sie rund 4,37 GiB Dateien. `target-a2-verified/` bleibt als einziges Build-Verzeichnis erhalten. Die früheren Berichte und JSON-Rohdaten bleiben erhalten.

Phase A2 endet hier. Phase B wartet auf Freigabe.

## Phase A vor der Nachbesserung

Die folgenden Abschnitte protokollieren den ursprünglichen Stand. Die damaligen Rohdaten und Hashes bleiben erhalten.

## R05-Quellen

**Exakte Quellübereinstimmung ist nicht belegbar.** Die aktive WASM-Datei, die eingebetteten Bytes und beide aufbereiteten R05-Dateien haben SHA-256 `f26e8ca898782fc1d903971bfa5c71a4b92bd7ed4c32df05e677faee9e18d0bb`. Das archivierte rohe R03-WASM hat den im R05-Profil genannten SHA-256 `9f6a79d440b1d4f102624752109fade394f4460bea8ed7992ea52be3b38efc37`. Der zugehörige Lockfile trifft mit LF-Zeilenenden ebenfalls das Profil, `49d71b43e4c15d137121f19b917d110f28ab6e49334f5b77bf8de1d75fec2762`. Die ursprünglichen CRLF-Bytes aus dem Windows-Checkout haben einen anderen Hash.

Das historische `scripts/build-native.mjs` bildet SHA-256 über `JSON.stringify({sourceDigests,dependencySourceDigests})`. Die Dateiauswahl, Pfade und Reihenfolge stammen dort aus `upstream/source-provenance.json` und `upstream/parry-provenance.json`. Die exportierte R03-Kandidatenstruktur hat 838 Dateien. Das R05-Profil nennt 852 für den historischen Aggregat-Digest `f6f31c7d6fe0f7a8d6820664d291d62514b23de0893b36d82e3dbee283369ab3`, ohne die geordnete Eingabeliste oder ein reproduzierbares R03-Verfahren für dieses Aggregat mitzuliefern. Mit den sortierten lokalen Rapier- und Parry-Dateien und der älteren JSON-Methode ergibt sich der separate SHA-256 `369a4894cbd9b10096976baa1ad165a7431bd29d7f1198d835111b159142a3f2`. Die Upstream-Revision `b716d375efc0201003f0cd9ef7168eee0b62c177` stammt aus dem R05-Profil. Das Git-Objekt ist im Worktree-Repository nicht vorhanden.

Der Roh-WASM-Nachbau mit `rustc 1.97.1`, `cargo build --release --locked --target wasm32-unknown-unknown` und dem archivierten R03-Manifest endet mit Exitcode 0. Das Ergebnis hat SHA-256 `1b4a80f3b345e37dd7fdf365b7fe58be1a17ab10abdc24db414d04998ccdad23`. Das ältere Producer-Skript referenziert einen eigenen Sysroot und Linker. Diese historische Umgebung war im Export nicht reproduzierbar. Die konkrete Ursache der abweichenden Bytes bleibt offen. [Hashes](r05-hashes.json)

Der Spike lädt die archivierten R03-Forks per Cargo-Pfad. Rapier verwendet Rust-Version **0.36.0**, Parry **0.31.1**. **0.21.0** bezeichnet den Wrapper des aktiven JS-Pakets. Der Parry-Fork erweitert die Start-AABB bei positiver Zieldistanz für Voxel-Shape-Casts. Der Spike behält diese Korrektur und deaktiviert gyroskopische Kräfte wie der R05-Standard-World-Wrapper. Der Spike nutzt einen eigenen Lockfile, `fem` und die Rapier-Standardfeatures. Er enthält keinen TypeScript-Wrapper, kein wasm-bindgen und keine Rapier-Features für Profiler, Debugdarstellung oder Serde.

Gemeinsame Pakete mit neuerer Version im Spike-Lockfile sind `allocator-api2` 0.2.21 → 0.2.22, `equivalent` 1.0.2 → 1.0.3, `hashbrown` 0.17.1 → 0.17.2, `log` 0.4.34 → 0.4.35, `ordered-float` 5.5.0 → 5.5.1, `rstar` 0.13.0 → 0.13.1, `smallvec` 1.16.2 → 1.16.6, `syn` 3.0.6 → 3.0.10 und `unicode-ident` 1.0.26 → 1.0.27. Für die Testausgabe kommt `serde_json` 1.0.154 hinzu.

## Reproduktion

Aus der Worktree-Wurzel. Für einen erneuten sauberen Build einen bisher unbenutzten Zielnamen einsetzen. Die portable Rust-Installation muss das Ziel `wasm32-unknown-unknown` enthalten. `build.ps1` setzt den MSVC-Linker und die WDK-Lib-Pfade explizit.

Die Release-Builds liefen sequenziell aus dem zunächst fehlenden Verzeichnis `target-phase-a/`. Nativ und WASM endeten mit Exitcode 0. SHA-256 des nativen Programms ist `b8fbc0413d0b7a9324ecf27156e56b121a43ab48a6a7d49cc820c9e122046aba`. SHA-256 des Worker-WASM ist `73cc8ee9672d3700ab4d1ef1abe3e8bc6574f39e6670a5582611c397897094c1`.

```powershell
$env:RUSTUP_HOME = 'C:/IFI_SourceCode/Utils/Rust/rustup-home'
$env:CARGO_HOME = 'C:/IFI_SourceCode/Utils/Rust/cargo-home'
& "$env:CARGO_HOME/bin/rustup.exe" target add wasm32-unknown-unknown
$spike = './spikes/engine-v2-v2-kern'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
& "$spike/build.ps1" native target-phase-a
& "$spike/build.ps1" wasm target-phase-a
& "$spike/build.ps1" reference-test target-phase-a
& $node --experimental-transform-types "$spike/reference.mjs"
& $node "$spike/compare.mjs" target-phase-a final
& "$spike/measure.ps1" -Phase A -Steps 240 -TargetDirectory target-phase-a -Output pilot-repetition
```

Der Messläufer startet jeden Fall einzeln. Er setzt einen festen Physiktakt von 1/60 s und plant die Eingabe im selben Takt. Bei Überschreitung bleibt jeder Schritt in der Reihenfolge erhalten. Die Auswertung nimmt alle gleitenden 60-Schritt-Fenster. p50 und p95 verwenden den aufgerundeten Rang. Im Browser beginnt die Zeit mit Eingang im Dedicated Worker. Nativ beginnt sie bei Übergabe an den Kern. Die Nachricht löst die vorbereitete, im Rust-Kern gespeicherte Sammeländerung aus. Kopieren eines externen Zellarrays gehört daher nicht zur Messung. Statische Einrichtung, Start des Browsers, Ergebnisaufbereitung und Endprüfung liegen außerhalb der Einzelzeiten. Die Berichtsdauer je Fall enthält die Zeit für die geplanten Simulationsschritte einschließlich Wartezeiten zwischen Schritten.

Das Roh-WASM aus der Quellprüfung separat nachbauen. Die Abhängigkeiten müssen im portablen Cargo-Cache verfügbar sein.

```powershell
$phy = 'handoff/hestia-other-pc-2026-10-13/ProducerSource/PHY-01/phy-01-rapier-followup'
$manifest = "$phy/revisions/positive-margin-safe-compile-closure-r03/candidate/candidate-rust/Cargo.toml"
$env:CARGO_TARGET_DIR = Join-Path $PWD 'spikes/engine-v2-v2-kern/target-r05'
& "$env:CARGO_HOME/bin/cargo.exe" build --release --locked --target wasm32-unknown-unknown --manifest-path $manifest
& $node "$spike/provenance.mjs"
```

## Referenz und Fehlerprobe

Die acht Geometrien aus `scale.test.ts` sind Rock-Arm, Mixed-U und Diagonalen über 3, 7 und 11 Blöcke mit und ohne zweiten Anker. Je Geometrie gibt es drei Trials mit kaltem Index, vorgewärmtem Index und zweiter Vorbereitung am selben vorgewärmten Index. Das ergibt 72 Durchgänge. Das historische JSON weist 72 aus und zeigt drei Rock-Arm-Zeilen im Detail.

`reference.mjs` importiert die vorhandenen Fixtures und führt `prepareCompact` für alle 72 Zeilen aus. Rust verwendet die aus der TS-Quelle gelesenen belegten Zellen und dieselben entfernten Zellen. Beide Seiten rechnen die Ergebnisse eigenständig. Der Vergleich prüft Status, entfernte Zellkoordinaten, Fragmentzahl, Zellzahl, Koordinaten und Material je Fragment sowie die exakten Quader. Masse, Schwerpunkt und alle sechs Trägheitskomponenten müssen bis zur größeren von absolut `1e-8` und relativ `1e-10` übereinstimmen.

Die erste Ausführung ergab 72/72. Die Fehlerprobe übersprang alle Blockfugen in der Zusammenhangssuche. Sie ergab 0/72 und Exitcode 1. Je Geometrie schlugen 9 Zeilen fehl. Rock-Arm und die Varianten mit zweitem Anker meldeten unter anderem andere Fragmentzahlen. Nach dem Rückbau stimmen 72/72. Der zusätzliche Fugentest über eine Blockgrenze besteht mit 1/1. Er prüft an denselben Zellen einmal die intakte Verbindung und einmal die Ablösung nach Freigabe der Fuge. [Erwartung](reference-expected.json), [Ist mit Fehler](reference-actual-fault.json), [Abweichungen](reference-comparison-fault.json), [Finales Ist](reference-actual-final.json), [Finaler Vergleich](reference-comparison-final.json)

Die Fugenmaske verwendet drei Bits eines Bytes am unteren Zellende für +X, +Y und +Z. Der Speicher gehört zum Block der unteren Zelle, auch wenn die obere Zelle im Nachbarblock liegt. Blöcke ohne gelöste Fugen brauchen kein Maskenfeld auf dem Heap. Pro Block mit Fugen fallen 4.096 Byte für die Maske an, zusätzlich zum Zeiger im Block. Die zusammenhängenden Komponenten innerhalb eines berührten Blocks werden neu beschriftet. Die Suche folgt den belegten Grenzflächen, bis sie einen Anker findet oder die Komponente vollständig kennt.

## Szenen

**S.** Der Spike liest `lastklassen/S.json`. Die 64 entfernten Zellen bilden die Stütze. Die Zusammenhangssuche löst 384 Zellen als ein Fragment ab. Der ExecPlan nennt für den bestehenden Pfad rund 7 ms aktive Rechenzeit für Index, statische Kollision und nativen Plan. Dafür gab es keinen neuen Lauf. [ExecPlan](../../docs/hestia/engine-v2/ExecPlan.md#context)

**M.** 1.024 belegte statische Blöcke enthalten eine Bodenlage und einen massiven Bereich von 64 × 12 × 44 Zellen. Der Ausschnitt von 25 × 8 × 25 Zellen beginnt bei `[256,1,4]`. Sein Z-Versatz gegenüber M.json lässt Material auf beiden Seiten des Ausschnitts. Der Seed `17845293` legt das Voronoi-Fugenmuster in der Schadenszone und die Keime für die Einzelzellen am Rand fest. Die Geometrie vor der Sammeländerung ist durchgehend belegt. Dieselbe Sammeländerung entfernt 5.000 Zellen und löst 8.749 Fugen. Das Maskenfeld belegt zu diesem Zeitpunkt 49.152 Byte in 12 Blöcken. Der Zusammenhang baut 12 Blöcke neu auf und besucht 157 Komponenten.

M ergibt 52 unregelmäßige Fragmente von 120 bis 626 Zellen und 25 Einzelzellen. Die Fragmentmitgliedschaft ergibt 6.206 gemeinsame Zellflächen in 221 Fragmentpaaren. Alle 77 Fragmente haben mindestens einen Flächenkontakt zu einem anderen Fragment. 39 haben anhand von 2.543 gemeinsamen Zellflächen direkten Kontakt zum statischen Rest. Diese Zahlen beschreiben die Lage beim Entstehen, vor der Bewegung durch Rapier. Die Zielzahl von 200 Kleinteilen aus der alten Lastklassendatei wird in dieser Geometrie nicht erreicht.

**Haufen.** Seed `68800214` erzeugt 200 zusammenhängende Fragmente mit unregelmäßigem Oberrand und einer flachen Mitte. Sie starten oberhalb des Bodens in 100 Säulen mit je zwei Falllagen. Die Mulde misst 102 × 102 Zellen. Die Höhen der Fragmente liegen bei vier bis sechs Zellen. Die Grundfläche reicht von 7 × 7 bis 8 × 8 Zellen.

Der erste Pilot verwendete 100 Säulen und eine 112 × 112 Zellen breite Mulde. Am Ende blieben nur ein bis zwei vertikale Kontaktpaare. In der Quader-Variante lagen nach rund drei Sekunden 8 bis 9 Körper über der Ruheschwelle. Die zweite Geometrie verteilte die Fragmente auf 49 Säulen über einer 74 × 74 Zellen breiten Mulde. In jedem Lauf gab es dort einen Körper unter der Bodengrenze. [Erster Pilot](pilot.json), [Zweiter Pilot](pilot-final.json)

Die Endprüfung vergleicht Rapier-Masse, Schwerpunkt und Trägheit mit den aus Zellen integrierten Werten. Sie berechnet die belegte Raumgrenze aus den transformierten Zellvolumen. Ruhe bedeutet schlafend oder höchstens 0,05 m/s linear und 0,1 rad/s angular. Die Bodengrenze liegt bei 0 m. Beim Haufen prüft der Lauf zusätzlich, ob die belegten Zellen innerhalb der Außenwände bleiben. Ein vertikales Kontaktpaar hat mindestens ein aktives Kontaktmanifold mit `abs(normal.y) ≥ 0,5`.

## Abschließende Probeläufe

Alle zwölf Fälle endeten mit Exitcode 0. Jeder Fall lief 240 Schritte in rund 4,0 Sekunden. Nativ und im Browser meldete kein Fall einen Masse-, Schwerpunkt-, Trägheits- oder Endlichkeitsfehler. Die Maschine war am Netz und verwendete einen Intel Core Ultra 7 255H. Der Browser war Chromium Headless Shell `159.0.8154.6`. Alle Browserläufe bestätigten einen isolierten Dedicated Worker. Die Rohdaten enthalten CPU-Gesamtlast, Top-Prozesse und den Netzstatus vor und nach jedem Lauf sowie CPU und Speicher während des Laufs. Die höchsten beobachteten Werte waren rund 65 MiB nativer Prozessspeicher, 55,4 MiB WASM-Linear-Memory und 273 MiB als Summe der beobachteten Chromium Working Sets. Letztere können gemeinsam belegte Seiten mehrfach enthalten. [Rohdaten](pilot-phase-a.json)

Pro Tabellenzelle stehen Mittelwert im schlechtesten 60-Schritt-Fenster, längster Schritt und Zahl der Schritte über 16,7 ms im gesamten Probelauf. Zeiten in ms.

| Umgebung | Szene | Voxel-Form | Quaderverbund |
| --- | --- | ---: | ---: |
| Nativ | S | 0,046 / 0,500 / 0 | 0,058 / 0,383 / 0 |
| Nativ | M | 1,591 / 36,409 / 1 | 1,414 / 22,957 / 1 |
| Nativ | Haufen | 2,080 / 8,169 / 0 | 6,656 / 25,809 / 2 |
| Browser | S | 0,227 / 4,990 / 0 | 0,232 / 5,740 / 0 |
| Browser | M | 3,005 / 70,205 / 1 | 3,048 / 54,925 / 1 |
| Browser | Haufen | 2,923 / 16,410 / 0 | 4,483 / 25,345 / 1 |

**M überschreitet die Einzelgrenze in beiden Browservarianten im Änderungsschritt.** Die Physik beansprucht dabei 50,57 ms für Voxel und 30,23 ms für den Quaderverbund. Der Zusammenhang beansprucht 9,96 ms bzw. 10,88 ms. Im Endzustand schlafen alle 77 Fragmente.

Der Haufen enthält 50.429 Zellen. Die 200 Fragmente sind unregelmäßig und haben jeweils 163 bis 363 Zellen. Es lag kein Körper unter der Bodengrenze oder außerhalb der Mulde. Mit Voxel-Form schlafen alle 200. Beim Quaderverbund liegen noch 14 Körper nativ und 6 im Browser über der Ruheschwelle. Am Ende melden die vier Läufe ein bis zwei vertikale Fragmentpaare. Damit ist nur eine geringe Zahl bleibender Stapelkontakte belegt. Die Haufen-Szene zeigt den freien Fall, liefert aber noch keinen Beleg für einen dichten ruhenden Stapel aus vielen Körpern.

Phase A endet mit diesen Probeläufen. Phase B wartet auf Freigabe.

## Dateien

- `Cargo.toml`, `Cargo.lock`, `build.ps1`, `.gitignore` und `src/{lib,main,structure,fragment,physics,reference,scenes,worker}.rs` bilden Crate, native CLI und Worker-Exporte.
- `index.html`, `page.mjs`, `worker.mjs`, `browser.mjs`, `measure.ps1` und `scenes.json` bilden die Testseite, den lokalen Server, die Prozessmessung und die Szenen.
- `reference.mjs`, `compare.mjs`, `reference-expected.json` und `reference-{actual,comparison}-{baseline,fault,final}.json` enthalten Referenzexport, Vergleich und Belege. `reference-input.json` ist der lokal erzeugte, ignorierte Eingabestand.
- `provenance.mjs`, `r05-hashes.json`, `pilot.json`, `pilot-final.json`, `pilot-phase-a.json`, `PLAN.md` und diese Datei enthalten Herkunftsbelege, Rohdaten und Ablauf.
- Die ursprünglichen Build-Verzeichnisse sind in der A2-Bereinigung aufgeführt. Temporäre Programm- und Browserausgaben liegen unter `target-*/monitor/`. Die Build-Verzeichnisse und die Messsperre werden von Git ignoriert.
