# Hestia WASM-Thread-Spike

**Belegt, Paketstand 01.12.2026:** Technische Angaben in dieser README beziehen
sich auf den mitgelieferten Quelltext, `web/build-manifest.json` und die
Prüfprotokolle unter `results/`. Rechenabschätzungen und offene Risiken sind
gesondert gekennzeichnet. Die Windows-Aufrufe sind eine bereitgestellte Anleitung;
hier wurde kein Windows-Browserlauf ausgeführt.

Eigenständiger Browser-Versuch für dreidimensionale Connected-Component Labeling (CCL) und Rapier-Physik. Der Spike übernimmt die Rapier-R03- und Parry-Voxel-Patches aus dem Hestia-Stand `8810aafa07e7d8805c9b00277ff18f2e79d4204e`. Die Herkunft und die Patchdateien liegen unter `vendor/` und in `vendor-provenance.json`.

Die Physikszene ist ein synthetischer Körperstapel. Sie enthält weder Hestias zusätzliche Substeps noch den ursprünglichen Fehlerfall. Ergebnisse beschreiben den Spike und seine erfassten Zustände. Die Replay-Kompatibilität mit gespeicherten Hestia-Partien ist eine separate Prüfung.

**Belegt, Quellbefund:** Die Quellprüfung fand im unveränderten Rapier-Parallelpfad einen offenen Punkt:
`physics_pipeline/solve.rs` und `substep.rs` erzeugen pro 256er-Körperpaket eine
veränderbare Referenz auf dieselben übergeordneten Körper-/Collider-Sammlungen.
Die Zielkörper sind getrennt, die zuvor erzeugten Set-Referenzen überlappen sich.
**Annahme, Risiko:** Das ist ein statisch begründetes Aliasrisiko, kein hier nachgewiesener Absturz
oder Ergebnisfehler. Vor einer Produktionsfreigabe muss die Exklusivität dieser
Zugriffe geklärt werden. Gleiche Prüfsummen allein klären diese Frage nicht.

## Start unter Windows

Im entpackten Verzeichnis `experiment` den Loopback-Server starten. Die erzeugten WASM-Pakete befinden sich unter `web/pkg/serial` und `web/pkg/threads`. Für den Start mit diesen Paketen reichen Python 3 und Chrome oder Edge.

```powershell
py -3 scripts/server.py
```

[http://127.0.0.1:8080](http://127.0.0.1:8080) in Chrome oder Edge öffnen, Rechner und Betriebssystem eintragen, Messreihe starten und JSON herunterladen. Der Server liefert `COOP: same-origin` und `COEP: require-corp`. Der Aufruf der seriellen und parallelen Wasm-Funktionen erfolgt in dedizierten Modul-Workern. Für `--policy dip` liefert der Testserver stattdessen `Document-Isolation-Policy: isolate-and-require-corp`.

## Automatisierte Messung

Node.js ab 22 und einen installierten Chrome oder Edge verwenden. In einem zweiten Terminal mit laufendem HTTP-Server:

```powershell
npm ci
node scripts/bench.mjs --channel chrome --headed --hardware "CPU, RAM, Windows-Version" --power "Netzbetrieb, Energieprofil" --background "Hintergrundlast" --output results/local-chrome.json
node scripts/bench.mjs --channel msedge --headed --hardware "CPU, RAM, Windows-Version" --power "Netzbetrieb, Energieprofil" --background "Hintergrundlast" --output results/local-edge.json
```

Mit `--executable Pfad` lässt sich alternativ ein eigener Chromium-Browser starten. Ohne Kanal oder Pfad verwendet Playwright seinen passenden Chromium-Build. Dieser lässt sich bei Bedarf mit `npx playwright install chromium` installieren. Die Felder `--power` und `--background` sind optional. Der Bericht erfasst Browser-Version, User-Agent, Plattform, gemeldete logische Prozessoren, Kontextisolation, Sichtbarkeit und Headless-Modus.

Kleiner Prüflauf mit verkleinertem Raster und reduzierter Körperzahl:

```powershell
node scripts/bench.mjs --channel chrome --hardware "CPU, RAM, Windows-Version" --steps 120 --count 100 --dims 32,32,32 --repeats 1 --connectivity-repeats 1 --verification-only --output results/local-smoke.json
```

Für ein komplett serielles Vergleichsexperiment den Server mit `--policy none` auf einem separaten Port starten und `--profiles serial` setzen. Aktivierte Thread-Profile melden fehlende Cross-Origin Isolation als Fehler.

```powershell
py -3 scripts/server.py --port 8081 --policy none
```

```powershell
node scripts/bench.mjs --url http://127.0.0.1:8081 --channel chrome --hardware "CPU, RAM, Windows-Version" --profiles serial --steps 120 --count 100 --dims 32,32,32 --repeats 1 --connectivity-repeats 1 --verification-only --output results/local-serial.json
```

Optionen wie `--shape 0` für Quader, `--scenarios 0,1,2,3` und `--timeout-ms` stehen in `node scripts/bench.mjs --help`. Das Zeitlimit gilt pro Worker. Der CLI-Exitcode `1` steht für ein Ausführungsproblem, `2` für eine Abweichung im erforderlichen Replay-Vergleich. Das JSON wird bei Exitcode `2` für die Analyse geschrieben. Abweichungen zwischen den beiden Wasm-Builds stehen separat im JSON und in der Konsolenausgabe. Sie müssen für eine Entscheidung über die Integration berücksichtigt werden.

## Versuchsaufbau und Auswertung

**Belegt:** Die Timing-Schleife des Browser-Runners rechnet ohne Echtzeitpausen.
Der feste Zeitschritt ist eine Simulationszeit von 1/60 s. Energieverhalten und
Framezeiten einer auf der Wanduhr getakteten Gesamtanwendung sind damit noch
nicht gemessen.

- **Profile.** Ein serieller Build und ein separates Thread-Artefakt mit 1, 2, 4 und 8 Rayon-Threads. Standardmäßig gibt es drei Wiederholungen pro Profil. Die erste Runde folgt dieser Reihenfolge, jede weitere Runde rotiert sie um einen Platz. Jeder Lauf startet einen frischen Browser-Worker. Der Worker prüft die tatsächliche Poolgröße und den Typ des linearen Speichers. Die SHA-256-Prüfsumme der zur Initialisierung verwendeten WASM-Bytes wird mitgeführt und, falls vorhanden, gegen `web/build-manifest.json` geprüft. Alle Threadprofile verwenden dieselben WASM-Bytes.
- **Physik.** Standardmäßig 2.000 dynamische Voxel-Körper mit einer ausgesparten Ecke im 4 × 4 × 4-Raster, voxelisierter Bodenplatte, 0,125 m Zellmaß und 1.000 kg/m³ Dichte. Quader lassen sich separat prüfen. Seed `20261201`, fester Simulationsschritt 1/60 s. Das Warm-up mit 120 Schritten läuft in einer eigenen Welt. Nach deren Freigabe erfasst der Timing-Pass 1.200 Einzelschritte ab frisch erzeugter Szene, einschließlich ihrer ersten Kollisionen. `performance.now()` umschließt den synchronen Aufruf je Schritt. Weltaufbau, Rendering, Prüfsummen und `requestAnimationFrame` liegen außerhalb der Messung.
- **Physik-Replay.** Eine weitere frisch erzeugte Welt liefert pro Schritt eine SHA-256-Prüfsumme der bitgenauen Körperwerte. Alle 60 Schritte und am Ende kommt SHA-256 über den serialisierbaren Rapier-Zustand hinzu. Interne Scratch-Pipelines und CCD-Caches gehören nicht zu Rapier-Snapshots. Der Timing-Pass liefert seine beiden Prüfsummen am Ende, außerhalb der gemessenen Schleife.
- **CCL.** 512 × 128 × 512 Voxel, vier Belegungsmuster und standardmäßig drei Durchläufe pro Belegungsmuster je Worker. Maske erzeugen, einen vollständigen CCL-Pass messen, Ergebnis prüfen und den Speicher freigeben. Die Zeit umfasst den Rust-Aufruf und die Rückgabe des kleinen JSON-Strings. Die Per-Voxel-Label-Prüfsumme FNV-1a 64 läuft getrennt. Der Export enthält außerdem belegte Zellen, Komponenten und Masse in Voxeleinheiten. **Gerechnet:** Eine konservative Abschätzung für die größeren CCL-Puffer ergibt ungefähr 325 MiB. Hinzu kommen Allokator, Wasm-Runtime und sonstiger Speicherbedarf. Das ist keine Messung des tatsächlich belegten WASM-Speichers.
- **Metriken.** Rohzeiten in Millisekunden, Mittelwert, p50 und p95 per Nearest Rank, Maximum, höchste mittlere Zeit von 60 aufeinanderfolgenden Schritten sowie Anzahl der Zeiten über 16,6667 ms und über 25 ms. Der größte 60er-Mittelwert enthält die Start- und Endschrittnummer. `coverage` nennt die tatsächlich gelaufenen Profile, Wiederholungen und die Größe des CCL-Rasters.
- **Vergleiche.** `repeats` vergleicht Wiederholungen mit identischen WASM-Bytes und identischer Poolgröße. `threadCounts` vergleicht Poolgrößen innerhalb desselben Thread-Artefakts. `crossBinary` vergleicht serielles und Thread-Artefakt als Diagnose. `timedVersusCorrectness` prüft die Endsignatur des Timing-Passes gegen den separaten Replay-Pass. `connectivityRepeats` prüft wiederholte CCL-Läufe. Der Bericht führt `requiredReplayPassed` und `crossBinaryEqual` separat und schreibt bei Abweichungen den ersten betroffenen Prüfungspunkt. Die Messdaten erfassen reine Simulation und CCL. Die Framezeit einer vollständigen Engine mit Rendering, Eingabe und weiteren Systemen erfordert eine eigene Messung.

## Reproduzierbarer Neu-Build

Der Build benötigt Python 3, Rustup und `wasm-bindgen-cli 0.2.130`. Die Cargo-Datei und das Lockfile sind enthalten. Beide Artefakte nutzen dasselbe `nightly-2026-11-30` mit `rust-src` und dem Ziel `wasm32-unknown-unknown`. Der Build meldet `rustc 1.102.0-nightly (2be539647 2026-11-29)`. Der Vergleich umfasst damit beide Thread-Pfade bei gleicher Compiler-Version. Als Produktionsbezug dient Rust 1.97.1 separat.

```powershell
rustup toolchain install nightly-2026-11-30 --profile minimal --component rust-src --target wasm32-unknown-unknown
cargo +nightly-2026-11-30 install wasm-bindgen-cli --version 0.2.130 --locked
py -3 scripts/build.py
```

Unter Linux und macOS heißt der Python-Aufruf `python3 scripts/build.py`. Das Skript baut mit `Cargo.lock`, bindet für den Thread-Pfad Shared Memory ein und schreibt Compiler, Flags, WASM-Größen und Prüfsummen in `web/build-manifest.json`. Standardmäßig ist Rapier `enhanced-determinism` aktiv und Wasm-SIMD deaktiviert. Hestias eigener aktueller Build wählt eine andere Numerik-Konfiguration. `--current-math` schaltet die zusätzliche Determinismusoption ab. `--simd` aktiviert das Wasm-Zielmerkmal `simd128`. Vergleiche Resultate nur innerhalb desselben dokumentierten Numerikprofils.

```powershell
npm test
cargo test --locked --features threads
```

## Node-Funktionstest mit den gebauten WASM-Dateien

```powershell
node scripts/verify-node.mjs
```

Der Test nutzt `node:worker_threads` mit einer Kompatibilitätsschicht für Browser-Globals und lokalen Dateizugriff. Er startet dieselben erzeugten WASM-Dateien und den Rayon-Worker-Helper. Je zwei frische Läufe prüfen den seriellen Build und die Thread-Poolgrößen 1, 2, 4 und 8 mit 24 Voxel-Körpern, 120 Schritten sowie allen vier CCL-Belegungsmustern auf einem 32³-Raster. Der Test schreibt Build-Hashes, beobachtete Poolgrößen und Prüfsummenvergleiche in `results/node-functional-verification.json`. Browser-Header und Laufzeiten werden in diesem Lauf nicht geprüft.

Der größere Funktionslauf erhöht die Szene auf 2.000 Voxel-Körper und 240 Schritte, damit sie Rapier-Arbeitspakete mit 256 Körpern erreichen kann. Profile, Wiederholungen und CCL-Gitter bleiben gleich. Das Zeitlimit beträgt 300.000 ms je Worker. Der Nachweis landet separat in `results/node-large-functional-verification.json`.

```powershell
node scripts/verify-node.mjs --large
```

## Native Gegenprüfung des vollständigen CCL-Rasters

```powershell
cargo +nightly-2026-11-30 run --profile test --features threads --example verify_full_connectivity --locked
```

**Belegt:** Das Beispiel gibt JSON mit allen vier Mustern und 1, 2, 4 und 8
Rayon-Threads aus. Am 01.12.2026 wurde es auf dem Linux-Rechner aus
`results/build-host.json` ausgeführt. Die Prüfsummen, Zellen, Komponenten und
Masseeinheiten stimmen über die Poolgrößen überein. Das vollständige Ergebnis
liegt in `results/native-full-connectivity.json`. Diese native Gegenprüfung
erfasst keine Browserzeiten.
