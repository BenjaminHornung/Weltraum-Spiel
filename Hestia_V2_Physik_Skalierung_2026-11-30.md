# Empfehlung in fünf Sätzen

1. Behaltet zunächst Rapier und trennt mit seinem eingebauten Profiler Kontakterzeugung, Solver und serielle Restarbeit, weil die vorhandenen Haufen-Spuren zwar den Physikschritt als Engpass belegen, aber dessen innere Aufteilung noch nicht zeigen.
2. Der erste Leistungsversuch sollte Rapier `parallel` mit `wasm-bindgen-rayon` und Poolgrößen von zwei, vier und sechs Workern sein, jeweils gegen denselben eingefrorenen Szenenzustand.
3. Als Planungshypothese halte ich für vier Worker etwa **1,3- bis 2,2-fache Physikleistung** für plausibel, wobei kleine Solver-Aufgaben, serielle Kontaktmanifolds und Browser-Scheduling den Gewinn bis auf null drücken können.
4. Optimiert danach nur den gemessenen Kontaktengpass, erhaltet Parrys vorhandene Voxelbeschleunigung und prüft ein eigenes Abstandsfeld zunächst als zusätzlichen Suchindex mit exaktem Rückfallpfad.
5. Jolt ist der sinnvollste erste Bibliotheksvergleich mit exakt zerlegten Quaderverbünden, während PhysX mit CPU-Abstandsfeldern einen späteren Spezialversuch rechtfertigt und Box3D, Avian sowie Bullet derzeit keinen belegten Vorteil für euren konkreten Browserfall liefern.

# Hestia Engine V2: Mehr gleichzeitig simulierte Voxel-Bruchstücke

**Stand:** 30. November 2026.  
**Auftrag:** Recherche und Entwurf, keine Änderungen am Repository.  
**Referenz:** beigefügter Gesamtexport bis Paket 2.3b, Messcommit `08c57483431a94d2bc2aa33746f6233126525740`.  
**Randbedingungen:** Rust/WASM im Web-Worker, 60 Hz, Chrome/WebGPU, Playwright, 0,125-m-Zellen, Weltblöcke mit 16³ Zellen, später nativer Bau desselben Kerns.

## Kennzeichnung der Aussagen

- **[B] Belegt:** unmittelbar aus gelesenen Primärquellen oder dem beigefügten Code.
- **[M] Vorhandene Messung:** Messdaten des Exports; hier keine neue Messung auf eurem Laptop.
- **[A] Ableitung:** nachvollziehbare Rechnung oder Schluss aus diesen Daten.
- **[H] Hypothese/Entwurf:** vorgeschlagene Architektur, Aufwand oder erwartete Beschleunigung, noch nicht experimentell bestätigt.

Die Empfehlung oben ist ein Urteil aus den folgenden Befunden. Beschleunigungsfaktoren verschiedener Versuche dürfen nicht miteinander multipliziert werden, ohne die veränderten Arbeitsanteile erneut zu messen.

## 1. Was eure vorhandenen Daten tatsächlich zeigen

### 1.1 Maßgeblicher Stand und Reproduzierbarkeit

**[B]** Der Export enthält `engine/hestia-core/Cargo.toml`, `Cargo.lock`, die Kernquellen, den Worker und die Messberichte. Das Lockfile nennt **Rapier 0.36.0**, **Parry 0.31.1** und **wasm-bindgen 0.2.130**. Rapier und Parry werden über lokale Pfade im Handoff-Verzeichnis eingebunden; diese angepassten Bibliotheksquellen fehlen im ZIP. Der Pfad enthält `positive-margin-safe-compile-closure-r03`. Das zeigt eine projektspezifische Quelle, beweist jedoch allein weder Inhalt noch Umfang ihrer Änderungen. [Z]

Deshalb gilt die Quellcodeanalyse dieses Berichts ausdrücklich für die veröffentlichten Pakete Rapier 0.36.0 und Parry 0.31.1. **Ob jedes Detail unverändert im Hestia-Fork enthalten ist, muss vor einem Versuch durch einen Quelldiff festgestellt werden.** Ein blindes Ersetzen durch crates.io-Pakete könnte bestehende Korrekturen verlieren. Der in der Aufgabenstellung genannte öffentliche Branch enthält laut Auftrag nicht den neuen Kern und wurde deshalb nicht als Ersatz für den Export behandelt.

Die vorhandene Toolchain ist im Abschlussbericht als Rust **1.97.1** und wasm-bindgen CLI **0.2.130** dokumentiert. Das Buildskript erzeugt bereits `--target web`; die SIMD-Variante verwendet `+simd128`. Im Kernmanifest ist `parallel` nicht aktiviert, im Lockfile fehlt Rayon. [Z]

### 1.2 270 bewegte Körper sind keine allgemeine Kapazitätsgrenze

**[B]** `World::step` unterscheidet:

- `activeBodies`: alle nicht schlafenden Körper;
- `movingBodies`: davon nur Körper mit linearer Geschwindigkeit über **0,05 m/s** oder Winkelgeschwindigkeit über **0,1 rad/s**;
- `bodyCount`: alle Körper einschließlich schlafender Körper.

Ein langsam arbeitender Kontaktverband kann also weiterhin viele Solver-Körper enthalten, obwohl der Bewegungszähler sinkt. Der Haufen benutzt gezielt unregelmäßige, voxelisierte Voronoi-Fragmente mit **50 bis 500 Zellen** und verwirft vollständig gefüllte achsenparallele Quader. Das ist als Lastfall wesentlich aussagekräftiger als ein Würfelstapel. [Z] (`physics.rs`, `sprengplatz.rs::rubble`)

**[M]** Die zusammengefassten drei Läufe je Adapter ergeben:

| Kennzahl, Haufen mit insgesamt 800 Körpern | RTX-Läufe | Arc-Läufe |
|---|---:|---:|
| Bewegte Körper beim ersten Schritt über Budget | 265–269 | 267–274 |
| Höchste Zahl wacher Körper | 796–799 | 798–800 |
| Höchste Zahl deutlich bewegter Körper | 371–390 | 388–421 |
| Schlechtestes Fenster von 60 Schritten, Median der Laufmittel | 23,09 ms | 22,23 ms |
| Schritte über 16,7 ms | 398–428 | 399–430 |
| Geringste Bewegungszahl in einem späteren Schritt über Budget | 156–179 | 173–180 |

Quelle: `phase-2/2.3b/paket-23b-02/raw.json`, insbesondere `summaries[].metrics`. Die GPU-Bezeichnungen kennzeichnen den jeweils verwendeten Renderadapter; die Physik läuft in beiden Fällen auf der CPU. [Z]

**[A]** Aus den zwei im Export enthaltenen vollständigen Haufen-Detailspuren der ersten Runde habe ich zusätzlich die Berichte aller Schritte mit `totalMs > 16.7` ausgewertet:

| Neuberechnung vorhandener Daten | RTX, Runde 1 | Arc, Runde 1 |
|---|---:|---:|
| Erster betroffener Schritt | 245 | 248 |
| Wache / bewegte Körper in diesem Schritt | 329 / 265 | 333 / 274 |
| Gesamtzeit / Physikzeit dieses Schritts | ca. 16,7 / 16,6 ms | 18,3 / 18,1 ms |
| Median der Gesamtzeit aller betroffenen Schritte | 20,0 ms | 19,6 ms |
| Median der Physikzeit dieser Schritte | 19,8 ms | 19,5 ms |
| Median von `physicsMs / totalMs`, pro betroffenem Schritt berechnet | **99,48 %** | **99,46 %** |

Die RTX-Grenze liegt wegen der gespeicherten Fließkommazahl knapp oberhalb von 16,7 ms und rundet auf 16,7 ms. Diese Auswertung umfasst **zwei Detailspuren**, nicht sämtliche sechs Läufe. Sie ist keine neu ausgeführte Simulation. Am Ende enthalten die 800 Körper zusammen 183.545 Zellen, im Mittel rund 229 Zellen pro Körper. [Z]

**Folgerung:** Der stationäre Haufen belastet hauptsächlich den gemessenen Physikaufruf. Die separate Frage nach 34–53-ms-Spitzen bei großen Aufprallbrüchen bleibt bestehen; dort kommen Bruchplanung und Colliderübergabe hinzu. Eine erfolgreiche Threadoptimierung des Haufens löst diese Spitzen nicht automatisch.

### 1.3 Was bisher fehlt

**[B]** `physicsMs` ist die verstrichene Zeit um `self.physics.step()`. Darin können auch Unterbrechungen des Workers enthalten sein. Es fehlen belastbare Anteile für Broadphase, Narrowphase, Kontaktreduktion, Solver, CCD und Wartezeiten. Lichtzeiten auf der GPU dürfen nicht einfach vom CPU-Schrittbudget abgezogen werden, weil beide Arbeitsketten überlappen. [Z]

**[H]** Für den Versuch sollte der Kern zusätzlich ausgeben:

| Gruppe | Zu erfassende Größen |
|---|---|
| Arbeit | wache und bewegte Körper, dynamische/statische Paare, Inselgrößen |
| Kontakte | geometrische Manifolds, Solver-Cluster, Solver-Punkte, Wiederverwendungsquote |
| Voxelpfad | besuchte Chunk-/Voxel-Kandidaten, kanonische Paarprüfungen, Cachetreffer, Allokationen |
| Parallelität | Aufgaben je Phase, Farbgrößen, serieller Overflow, beschäftigte Pool-Worker |
| Zeit | Broadphase, Narrowphase, Solver, CCD, Änderungen, gesamte Schrittzeit, Deadline-Verfehlungen |
| Qualität | Durchdringungen, Durchfallen, Stapelruhe, Zell-/Massenbilanz, tatsächliche Bruchereignisse |

Rapier bietet mit `profiler` echte Timer über `web-time`; ohne dieses Feature bleiben die betreffenden Timer wirkungslos. Zu prüfen sind unter anderem `pipeline.counters.cd.narrow_phase_time`, `cd.broad_phase_time`, `stages.solver_time` und `step_time_ms()`. Verschachtelte und überlappende Timer werden nicht addiert. Den Mehraufwand des Profilers mit einem gleich gebauten Lauf ohne Timer kontrollieren. [R1], [R4], [T7]

## 2. Vergleich der Wege

Die Gewinne dieser Tabelle sind **[H] Planungsspannen oder Versuchskriterien** für Hestia, keine veröffentlichten Hestia-Benchmarks.

| Option | Browser und Threads | Bewegliche konkave Trümmer | Eingriff in Hestia | Erwartung und Entscheidung |
|---|---|---|---|---|
| **Rapier 0.36 mit `parallel`** | Rayon über WASM-Worker und gemeinsamen Speicher; eigener Thread-Build erforderlich | vorhandene Voxel-Kollisionsformen bleiben erhalten | klein bis mittel: Toolchain, Server, Initialisierung, Nachweise | **erster Leistungsversuch**, etwa 1,3–2,2× Physik bei vier Workern als Hypothese |
| **Rapier/Parry gezielt optimieren** | vollständig im bestehenden Rust/WASM-Kern | exakte Voxelkontakte bleiben möglich | zunächst klein; eigener Dispatcher später mittel bis hoch | vorhandene Funktionen prüfen, dann nur nachgewiesenen Hotspot bearbeiten |
| **Jolt / JoltPhysics.js** | ausgelieferte WASM-Varianten mit Threads vorhanden | Quader-/Konvexverbünde geeignet; dynamisches Mesh gegen Mesh nicht unterstützt | mittel für Vergleich, hoch für dauerhafte Rust-Integration | **erster Alternativvergleich**, Vorteil für exakte Hestia-Formen offen |
| **Box3D von Erin Catto** | Emscripten-Bau dokumentiert; eigene Taskanbindung erforderlich | mehrere konvexe Shapes pro Körper; Meshkontakte auf statischen Bodies | mittel bis hoch; junge API | beobachten, bei geringem Bindungsaufwand kleiner Spike; kein Durchsatzvorsprung belegt |
| **Avian 0.8** | WASM möglich; Bevy-Task-API liefert dort nicht automatisch echte Mehrkernarbeit | Parry als Standard-Geometriekern, auch Voxelpfad möglich | hoch durch ECS-/Bevy-Einbindung | kein naheliegender Ausweg aus einem Parry-Kontaktengpass |
| **Bullet / Ammo.js** | etablierter Browserport; native MT-Klassen sind kein fertiger Ammo-Threadpfad | konvexe Verbünde oder GImpact für bewegliche konkave Netze | mittel bis hoch | technische Alternative, für diesen Engpass geringe Priorität |
| **PhysX / physx-js-webidl** | CPU-WASM vorhanden; pthread-Bau zusätzliche Integrationsaufgabe | konvexe Verbünde; aktuelle CPU-SDF-Mesh-Kollisionen relevant | hoch: zweite Toolchain, Cooking, Schnittstelle | später gezielt SDF testen, kein CUDA-Pfad über WebGPU |
| **Eigener Voxel-/SDF-Kontaktgenerator, Rapier-Solver bleibt** | Rust/WASM und native Nutzung möglich | direkte konkave Formen, wenn Grenzfälle korrekt behandelt werden | hoch; reine Kontaktreduktion deutlich kleiner | erst bei dominierender Narrowphase; als Forschungsversuch mit Rückfallpfad |

Belege für Bibliotheksfähigkeiten und Einschränkungen: [R1], [R2], [J1], [J2], [B1], [B2], [A1], [A2], [U1], [U2], [P1], [P2].

## 3. Weg A: Rapier auf mehreren WASM-Threads

### 3.1 Der Stand von Rapier 0.36

**[B]** Die verbreitete Aussage, Rapier könne nur voneinander getrennte Inseln parallel lösen, ist für den untersuchten Stand veraltet. Der 2026 überarbeitete Pfad verteilt Broadphase und Narrowphase und besitzt einen gestuften Solver mit Parallelisierung innerhalb einer Insel und persistenter Graphfärbung. Ein zusammenhängender Trümmerhaufen ist damit grundsätzlich parallelisierbar. Der Standard verwendet bereits vier SIMD-Lanes; das frühere Rezept mit `simd-stable` passt nicht zu diesem Paket. [R1], [R2]

**[B]** Es gibt trotzdem konkrete serielle Grenzen:

- Der spezialisierte Parry-Aufruf für ein einzelnes Voxel-Voxel-Paar parallelisiert seine innere Suche nicht selbst.
- Rapier verteilt Kontaktpaare in Arbeitsblöcken; wenige besonders teure Paare können die Verteilung begrenzen.
- Zusätzliche Solver-Manifolds desselben Colliderpaars werden im untersuchten Code dem seriellen Overflow zugeordnet.
- Kleine Farbbatches werden absichtlich seriell gelöst, weil Synchronisation sonst teurer ist.

Im untersuchten Solver wird eine einzelne Farbe innerhalb einer Solve-Gruppe erst ab 32 SIMD-Chunks parallel gelöst. Bei vier Lanes sind dafür mindestens 125 Manifoldreferenzen erforderlich, weil auf ganze Chunks aufgerundet wird. Kleinere Farben gehen in den seriellen Overflow; die Schwelle hängt in diesem Code nicht von der Poolgröße ab. Das ist ein Implementierungsdetail dieses Pakets, keine allgemeine Körpergrenze. Gerade die vielen kleinen Kontaktflächen konkaver Objekte machen **Overflow-Anteil und Batchgröße** zu wichtigen Messgrößen. [R3], [R7]

**[A]** Mehr Threads helfen am stärksten, wenn viele ähnlich teure Kontaktpaare existieren und die Solver-Farben ausreichend groß sind. Ein einzelner riesiger Körperkontakt oder viele serielle Zusatzmanifolds profitieren deutlich weniger. Die vorhandene Kontaktclusterung kann auch für die Parallelität wichtig sein, weil sie die Zahl der Solver-Manifolds reduziert.

### 3.2 Rust-Version und konkreter Baukandidat

**[B]** Drei verschiedene Versionsanforderungen müssen auseinandergehalten werden:

| Teil | Nachgewiesener Stand | Bedeutung |
|---|---|---|
| Hestia-Basis | Rust 1.97.1 laut Export | dokumentierter bisheriger Build, noch ohne WASM-Threads |
| Rapier 0.36.0 | deklarierte MSRV 1.86; `nalgebra 0.35.0` verlangt 1.89 | für diese Upstream-Abhängigkeiten reicht die direkte Rapier-MSRV allein nicht |
| WASM-Threads über Rayon | Neubau von `std` mit `build-std` auf Nightly | allein `parallel` plus Stable aktiviert keine Browser-Threadlaufzeit |
| wasm-bindgen | Crate und CLI im Export beide 0.2.130 | diese Übereinstimmung beim Versuch beibehalten |
| wasm-bindgen-rayon | Release 1.3.0 und weitergehende Korrekturen im Repository | Release-Dokumentation und aktuelles README nicht vermischen |

Die Paketdokumentation von wasm-bindgen-rayon 1.3.0 nennt ein altes Nightly aus 2024; das aktuelle Repository nennt `nightly-2025-11-15` und zusätzliche Linker-/TLS-Anforderungen. Diese Beispiele sind keine Bestätigung für Hestias Lockfile. [R1], [T1], [T2], [T3]

**[H] Baukandidat:** einen aktuellen Nightly-Stand fest pinnen, beispielsweise den veröffentlichten `nightly-2026-11-29`, und die vollständige Kombination mit dem wiederhergestellten Hestia-Fork bauen. Dieser Snapshot ist **kein hier validierter Build und keine behauptete Mindestversion**. Für den direkten ESM-Import des aktuellen Workers ist `wasm-bindgen-rayon` mit `no-bundler` passend; der untersuchte Git-Stand `4eea1fa55a965ad516ef9f9e9449704c7eac91c5` enthält Korrekturen gegenüber Release 1.3.0. Ein gepinnter, überprüfter Stand ist hier sinnvoller als ein bewegliches `main`. [T2], [T3], [T4]

Erforderliche Baupunkte:

1. Rapier-Feature `parallel`, für Diagnosen zusätzlich `profiler`.
2. `rust-src`, Ziel `wasm32-unknown-unknown`, Neubau mit `-Z build-std=panic_abort,std`.
3. Für Threads `+atomics,+bulk-memory`; für die vorgeschlagene SIMD-Variante zusätzlich `+simd128`.
4. Gemeinsamer importierter WASM-Speicher mit `-C link-arg=--shared-memory`, `-C link-arg=--import-memory` und expliziter Obergrenze `-C link-arg=--max-memory=...`.
5. Die vom gewählten Adapterstand benötigten TLS-Exporte: je ein `-C link-arg=--export=...` für `__wasm_init_tls`, `__tls_size`, `__tls_align`, `__tls_base`.
6. wasm-bindgen mit `--target web`; sämtliche erzeugten JS-/Worker-/Snippet-Dateien ausliefern.

**[B] Konkrete Hestia-Falle:** `build.ps1` kopiert heute nur `hestia_core.js` und `hestia_core_bg.wasm`. Für den Thread-Build muss die vollständige erzeugte Verzeichnisstruktur übernommen werden, sonst fehlen Worker-Helfer oder deren relative Importziele. Das ist unabhängig davon, dass Vite die übrige Anwendung bündelt: Der Kern wird mit `@vite-ignore` direkt aus `public/engine-v2` importiert. [Z]

### 3.3 Initialisierung und Threadbesitz

**[H]** Die bestehende Autoritätsgrenze bleibt erhalten: Ein Simulationsworker besitzt die Welt und führt den 60-Hz-Takt. Er initialisiert einmal den Rayon-Pool und ruft erst danach den Kern auf.

```javascript
const module = await import(wasmUrl);
await module.default();
await module.initThreadPool(poolThreads);
const world = new module.World(seed, terrainId, bodyCount);
// Erst jetzt den bestehenden Simulations-Timer starten.
```

Der Kern exportiert dazu `wasm_bindgen_rayon::init_thread_pool`. Der Pool nutzt mehrere WASM-Instanzen mit gemeinsamem linearem Speicher; es wird nicht pro Thread eine vollständige Weltkopie erzeugt. Die Poolgröße bezeichnet die Rayon-Worker, zusätzlich existieren der steuernde Simulationsworker und der Browser-Hauptthread. [T2], [T5]

**[B]** Rapier begrenzt die tatsächliche Solver-Workerzahl zusätzlich anhand der Constraintmenge. Im vorgesehenen Aufruf läuft Solver-Worker 0 auf dem steuernden Simulationsworker; weitere Solver-Worker kommen aus dem Rayon-Pool. Poolgröße, beteiligte Solver-Worker und gesamte Browser-Threadzahl sind deshalb verschiedene Messgrößen. Die tatsächliche globale Poolgröße kann über `rayon::current_num_threads()` ausgegeben werden; `PhysicsPipeline::num_threads()` liefert ohne dedizierten Rapier-Pool in diesem Stand `None`. [R3], [R5]

**[B] API-Falle:** Das README des veröffentlichten Rapier-Pakets und seine tatsächliche Pool-API stimmen nicht überall im Namen überein. Im gelesenen Code existieren `configure_thread_pool`, `set_thread_pool` und `clear_thread_pool`. Die bequeme Konfiguration baut einen gewöhnlichen Rayon-Pool und ist daher nicht ungeprüft als Browser-Worker-Erzeugung verwendbar. Für den ersten WASM-Versuch den durch wasm-bindgen-rayon eingerichteten globalen Pool benutzen; einen separaten nativen Pool nur im nativen Ziel konfigurieren. [R5], [T5]

**[H]** Den Pool einmal pro Simulationsinstanz starten, vor allen Aufrufen auf Bereitschaft warten und während `step()` keine rekursiven JS-Zugriffe auf dieselbe Welt zulassen, auch keine Getter aus Callbacks. Eingaben und Ereignisse an Step-Grenzen verarbeiten. Poolgröße für Vergleichsläufe durch einen neuen Worker bzw. Seitenstart ändern. Der vorhandene Snapshottransport kann zunächst bleiben: Die ausgelieferte Bindgen-Datei kopiert Rückgabearrays mit `.slice()`, anschließend werden normale ArrayBuffers übertragen. Bei späterem direktem Zugriff auf SharedArrayBuffer gilt: gemeinsam referenzieren, nicht in die Transferliste aufnehmen. [Z], [T6], [T11]

### 3.4 Serverkopfzeilen und Playwright

**[B]** Für gemeinsam genutzten Speicher braucht die ausgelieferte Anwendung einen sicheren Kontext und Cross-Origin-Isolation. Als klare Ausgangskonfiguration:

```http
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

HTTPS oder ein als vertrauenswürdig behandelter lokaler Ursprung ist erforderlich. Die Konfiguration muss bei Entwicklung, `vite preview`, Playwright-Webserver und späterer Auslieferung wirksam sein. Fremdressourcen müssen passend über CORS oder CORP erlaubt sein. `credentialless` ist eine mögliche Alternative zu `require-corp`, verändert aber bei betreffenden Fremdanfragen die Behandlung von Zugangsdaten und sollte gezielt gewählt werden. Eine einschränkende Permissions-Policy kann die Isolation ebenfalls verhindern. [T6], [T8]

COEP ist auch für die ausgelieferten Worker-Skripte zu berücksichtigen. Falls eine Content Security Policy gesetzt ist, muss sie die vom gewählten `no-bundler`-Helper benötigten Workerstarts einschließlich Blob-Worker erlauben. [T3], [T8]

**[H]** In Playwright sowohl im Fenster als auch im Simulationsworker `crossOriginIsolated` prüfen, dann tatsächliche Poolbereitschaft, gemeinsame Memory und Arbeit mehrerer Worker nachweisen. Ein erfolgreiches `initThreadPool(4)` allein ist noch kein Nachweis, dass Rapiers relevante Phasen vier Worker nutzen.

Zwei getrennte Artefakte sind zweckmäßig:

- `single-simd`: bisheriger funktionsfähiger Einthreadpfad;
- `threads-simd`: gemeinsamer Speicher und Rayon.

Bei fehlender Isolation wählt der Loader den Einthreadpfad und meldet den tatsächlich verwendeten Modus. Für Leistungsnachweise sind echte Chrome-Läufe auf dem Ziellaptop nötig; Headless-CI kann Funktion und Regressionen prüfen, ersetzt aber die Hardwaremessung nicht.

### 3.5 Bekannte Probleme und Grenzen

| Problem | Einordnung | Konsequenz für den Versuch |
|---|---|---|
| Alte Adapterbeispiele und neuere Bindgen-Initialisierung | **[B]** dokumentierte `no-bundler`-Korrektur, Issue #35 | Crate/CLI/Adapter/Nightly gemeinsam pinnen; Warnung nicht automatisch als Absturz deuten |
| TLS, importierte Shared Memory, fehlende Helper-Dateien | **[B]** Bau- und Ladeanforderungen | kleinster Pool-Smoke vor Physikmessung |
| Gewöhnliche Rust-Threaderzeugung | **[B]** kein Ersatz für Browser-Workers | wasm-bindgen-rayon-Initialisierung benutzen |
| Blockieren des Browser-Hauptthreads | **[B]** offenes Adapter-Issue #36 berichtet gelegentliches `Atomics.wait` auf dem Main-Thread während Initialisierung | Initialisierung und Physik im vorhandenen Simulationsworker belassen; tatsächlichen Ladepfad prüfen |
| Viele Threads auf Hybrid-CPU | **[A/H]** Scheduling, bereits beanspruchte Arbeitspakete, Atomics und Speicherbandbreite können begrenzen; Browser bietet keine verlässliche P-Core-Bindung | zwei, vier und sechs Worker testen, nicht automatisch alle logischen Kerne verwenden |
| Serielle Manifolds, kleine Farbbatches | **[B]** im untersuchten Rapier-Code | Skalierungsmessung mit Overflow-Zähler |
| Determinismus | **[H]** als Gesamteigenschaft zu verifizieren | Zustands-/Ereignisreplay prüfen; Featureflags ersetzen diesen Nachweis nicht |
| Zusätzliche Threads für Bruchplanung gleichzeitig | **[H]** Konkurrenz um dieselbe CPU | im ersten Versuch nur eine neue Parallelitätsquelle |

Der Core Ultra 7 255H hat sechs Performance-Kerne neben Efficiency-Kernen. Deshalb ist sechs eine sinnvolle zusätzliche Messgröße, aber kein Nachweis für die tatsächliche Kernzuordnung eines Workers. Rapiers aktueller Solver synchronisiert erledigte Arbeitseinheiten und kann noch nicht beanspruchte Aufgaben verspäteter Worker durch andere ausführen lassen; eine klassische Barriere auf jeden Teilnehmer beschreibt diesen Pfad nicht korrekt. [T9], [R8]

**[B]** Rapier unterstützt `parallel` zusammen mit `enhanced-determinism`; inkompatibel ist in diesem Stand `simd8` zusammen mit `enhanced-determinism`. Der Nachweis für Hestias gesamte Pipeline bleibt trotzdem erforderlich. Ältere Adapterberichte zu TLS/Linkeränderungen und Testharness-Hängern sind als historische Probleme dokumentiert, keine hier nachgewiesenen aktuellen Fehler eures Playwright-Pfads. [R6], [T12]



## 4. Weg B: Welche andere Bibliothek passt tatsächlich?

### 4.1 Jolt: der sinnvollste Vergleich, mit anderer Formdarstellung

**[B]** Der offizielle Port JoltPhysics.js bietet getrennte WASM-Varianten mit mehreren Threads. Geprüft wurden Jolt 5.7.0 und JS-Wrapper 1.1.2; der Wrapper pinnt seine eigene C++-Revision. Für einen späteren nativen Vergleich sollte genau diese Revision verwendet werden. Dynamische MeshShapes sind möglich, aber **Mesh gegen Mesh und Mesh gegen HeightField werden nicht unterstützt**. Zwei beliebige konkave Trümmer als Dreiecksnetze sind daher kein gültiger Ersatz für eure Voxelpaare. [J1], [J2], [J3]

**[H]** Für Hestia ist die passende Jolt-Variante ein Starrkörper mit einem unveränderlichen Compound aus achsenparallelen Quadern im lokalen Körperraum. Eine disjunkte Zerlegung der belegten Zellen kann die Voxelunion geometrisch exakt wiedergeben. Diese Exaktheit betrifft die belegte Zellunion; Kollisionsränder, Teilformgrenzen und resultierendes Bewegungsverhalten müssen separat abgeglichen werden. Ein `StaticCompoundShape` kann dabei zu einem dynamischen Body gehören; „static“ beschreibt hier die unveränderliche Kindstruktur. Die tatsächlich benötigte Zahl von Kindformen und störende Kontakte an Teilformgrenzen bleiben Messfragen. [J1]

Der Vergleich braucht drei Kombinationen aus Engine und Geometrie: Rapier mit nativen Voxels, Rapier mit Quaderverbünden und Jolt mit denselben Quaderverbünden. Alle drei werden einthreadig und mit vergleichbarem Workerbudget gemessen. Sonst wird ein Gewinn durch geänderte Geometrie oder unterschiedliche Threadzahlen fälschlich der Engine zugeschrieben. Einen einzelnen konvexen Hull über ein konkaves Fragment zu legen, würde Öffnungen und Einbuchtungen schließen und wäre ein gesonderter Qualitätskompromiss.

**[B]** Jolts veröffentlichter PerformanceTest umfasst unter anderem Boxen, konvexe Körper, Ragdolls und Kontakte gegen statische Meshes. Das belegt relevante Testinfrastruktur, aber keinen Durchsatz für Hestias gegeneinander kollidierende Voxeltrümmer. Die aktuellen Threadbeispiele können registrierten JS-Callbackcode auf Workern ausführen; ein alter gegenteiliger CMake-Kommentar ist dafür keine zuverlässige Quelle. [J4], [J5]

### 4.2 Box3D und Avian

**[B]** Mit Box3D ist hier Erin Cattos aktuelles C17-Projekt gemeint, geprüft im Initial Release 0.1.0, den das Projekt als Alpha bezeichnet. Emscripten und SIMD sind vorgesehen; Aufgaben werden über eine Host-Taskanbindung verteilt. Meshkontakte werden im dokumentierten Pfad nur für statische Bodies erzeugt. Für die beweglichen Hestia-Fragmente wären ebenfalls konvexe Teilformen nötig. Der zusätzliche Community-Port `monteslu/box3d-wasm` bietet Threadvarianten, ist aber ein eigener Wrapper mit eigenem Pin und kein Nachweis für eine fertige Hestia-Integration. [B1], [B2], [B3]

**[B]** Avian 0.8 verwendet im Standardbackend Parry 0.31 und integriert sich in Bevy 0.20. Ein anderer Solver kann durchaus anders skalieren; die Voxel-Kontaktsuche kommt damit aber nicht automatisch aus einem anderen Geometriekern. Zudem dokumentiert `bevy_tasks` für WASM weiterhin einen Einthreadpfad. Das Feature `parallel` allein liefert für diesen Browserbau deshalb keine mit wasm-bindgen-rayon vergleichbare Lösung. [A1], [A2], [A3]

**Urteil [H]:** Box3D beobachten und gegebenenfalls als kleinen Compound-Benchmark hinzufügen. Avian hat für diesen eigenständigen Rust-Kern eine ungünstige Relation zwischen Architekturumbau und bislang nachgewiesenem Nutzen. Sein Einsatz wäre eher durch eine ohnehin gewünschte Bevy-Integration begründet.

### 4.3 Bullet und Ammo.js

**[B]** Bullet unterscheidet das für statische konkave Netze gedachte `btBvhTriangleMeshShape` vom GImpact-Pfad für bewegliche konkave Formen. GImpact-gegen-GImpact ist vorhanden und muss über `btGImpactCollisionAlgorithm::registerAlgorithm` aktiviert werden. Die geprüfte Ammo-IDL exponiert diese Klassen. Die Bullet-Maintainer empfehlen für Leistung dennoch bevorzugt Verbünde aus konvexen Teilen. [U1], [U2], [U3]

**[B]** Ammo ist nicht gleichbedeutend mit einem aktuellen, parallelisierten Bullet-3-Bau. Der geprüfte eingebettete Quellbaum nennt `BT_BULLET_VERSION 282`; im Standardbau fehlen ein fertiger pthread-Pfad und die entsprechende MT-Weltklasse in der Bindingschnittstelle. Dass Ammo in einem Web-Worker läuft, macht den Physikschritt selbst nicht parallel. [U4], [U5]

**Urteil [H]:** GImpact ist ein funktionaler Gegencheck für dynamische konkave Meshpaare. Als nächster Performanceversuch hat es gegenüber dem bereits integrierten Parry oder Jolts fertigen Threadvarianten keinen belegten Vorsprung.

### 4.4 PhysX: CPU-SDF ist inzwischen eine echte Option

**[B]** Die Aussage „dynamische konkave PhysX-Körper benötigen immer die GPU“ ist inzwischen zu pauschal. CPU-SDF-Kollisionen wurden in PhysX 5.5.0 ergänzt. Die aktuelle Paarmatrix führt CPU-SDF gegen CPU-SDF sowie CPU-SDF gegen statisches CPU-Mesh. Der geprüfte Wrapper physx-js-webidl 2.9.1 enthält PhysX 5.12.0 und stellt SDF-Deskriptoren bereit. Ein konkreter threaded Browserbau dieser Kombination wurde hier nicht ausgeführt. [P1], [P2], [P3]

**[B]** Der Wrapper enthält keinen nutzbaren CUDA-Pfad für Chrome. WebGPU macht native PhysX-GPU-Physik nicht automatisch verfügbar. Seine Emscripten-Konfiguration besitzt einen optionalen Mehrthreadpfad, lässt ihn jedoch standardmäßig ausgeschaltet. Zusätzlich müssen SDF-Cooking, Speicherauflösung, Bruchfolgen und Übergabe aus Rust gelöst werden. [P3], [P4]

**[H]** Ein PhysX-Spike ist sinnvoll, wenn viele direkt konkave Paarungen trotz optimiertem Rapier dominant bleiben und ihr den Aufwand eines SDF-Verfahrens ohnehin untersuchen wollt. Zuerst wenige gespeicherte Fragmentpaare, danach ein eingefrorener Haufen und erst anschließend kontinuierliche Zerstörung. Entscheidend sind die gesamte Aufbauzeit und die eingesparte Kontaktarbeit über die Lebensdauer der Fragmente. Zusätzlich dürfen neue Brüche keine untragbaren Latenzspitzen erzeugen; asynchroner Aufbau ist deshalb gesondert zu bewerten.

### 4.5 Was über Durchsatz wirklich bekannt ist

**[B]** Das Forschungsprojekt *Factory* demonstriert 1.000 gleichzeitige Mutter-Schraube-Interaktionen in Echtzeit auf einer GPU und ist eine relevante Primärquelle für SDF-Kontakte stark konkaver Formen. Es misst jedoch weder CPU-WASM noch frei fallenden Voxelbruch im Browser. Die veröffentlichten Box-, Hull- und statischen Mesh-Benchmarks anderer Engines erlauben ebenfalls keine belastbare Rangfolge für euren Fall. **Ein reproduzierbarer öffentlicher Vergleich mit Hestias Geometrie, Chrome und vergleichbarer Kontaktqualität wurde nicht gefunden.** [P5], [J4], [B4], [A4]

**[H]** Bei C++-Alternativen sollten die ersten Versuche eigenständige Browser-Benchmarks mit identischen Eingabedaten sein. Für eine spätere Integration sind Befehle, Körperzustände und Kontaktimpulse als gebündelte Arrays zu übertragen. Zwei separat erzeugte Rust- und Emscripten-Module haben üblicherweise getrennte Heaps; ihre Zeiger können nicht einfach gegenseitig benutzt werden. Ein gemeinsamer Rust/C++-WASM-Bau ist möglich, aber eine zusätzliche Toolchain- und ABI-Aufgabe. Pro-Voxel-JS-Aufrufe würden diesen Vergleich unnötig belasten. [T10]

## 5. Weg C: Was Parry bereits macht und wo Arbeit übrig bleibt

### 5.1 Datenstruktur und tatsächlicher Kontaktpfad

**[B]** Parrys `Voxels` besitzt einen BVH über belegte interne Chunks, Koordinaten-HashMap und Zellzustände mit Belegungs-/Nachbarschaftsinformation. Ein interner Chunk enthält **8³ Zellen**, unabhängig von Hestias äußeren 16³-Blöcken. Bereichsabfragen traversieren zuerst diesen Chunk-BVH und scannen danach den innerhalb eines Chunks liegenden Gitterausschnitt. Erst anschließend entscheidet der Kontaktgenerator, ob eine Zelle ein brauchbares Randfeature ist. [C1]

Der gelesene Aufrufpfad lautet:

```text
DefaultQueryDispatcher::contact_manifolds
  -> contact_manifolds_voxels_voxels_shapes
  -> contact_manifolds_voxels_voxels
  -> CanonicalVoxelShape / Cuboid
  -> contact_manifold_cuboid_cuboid
```

**[B]** Es gibt zwei gerichtete Durchläufe. Äußere Kandidaten sind in 3D Kanten- und Eckvoxel; erlaubte Gegenfeatures werden räumlich gesucht. Aus benachbarten Zellen entstehen kanonische Quader. Ein Workspace mit Schlüsseln aus vier `u32` und Zeitstempeln verhindert, dass dieselbe kanonische Paarung im selben Update mehrfach geometrisch berechnet wird. Die finale Prüfung verwirft Punkte außerhalb der tatsächlichen Zellen sowie bestimmte falsche Durchdringungen der erweiterten Quader. [C2], [C3]

**[B]** Für Quader gegen Quader benutzt der Default-Dispatcher einen spezialisierten SAT-/Feature-Clipping-Pfad mit Kontaktfortschreibung. Die Beschreibung „jedes belegte Voxel gegen jedes andere mit GJK/EPA“ wäre für diesen Pfad falsch. Eine komplett gefüllte 16³-Box hat 4.096 Zellen, aber nur 176 Randzellen an Kanten oder Ecken; unregelmäßige dünne Fragmente haben ein deutlich ungünstigeres Verhältnis. Die 176 sind eine geometrische Rechnung, keine gemessene Kandidatenzahl eurer Voronoi-Bruchstücke. [C3], [C4]

**[H]** Die verbleibende Arbeit kann aus wiederholten Bereichsscans, mehrfach entdeckten kanonischen Features, Hashzugriffen, vielen unterschiedlichen Submanifolds oder Speicherverwaltung kommen. Welche davon dominiert, ist aus `physicsMs` allein nicht abzuleiten. Im Voxelkontaktcode steht ein TODO zur Wiederverwendung der Ergebnis-Vektorkapazität. Pufferrecycling wäre deshalb ein gezielter kleiner Versuch, falls der Allokationszähler dort tatsächlich relevant ist. [C2]

### 5.2 Vier verschiedene Formen der Wiederverwendung

| Ebene | Belegter Mechanismus | Welche Arbeit entfällt? |
|---|---|---|
| Parry-Paarworkspace | kanonische Featurepaare und alte Submanifolds | doppelte Paarprüfung und teilweise Neuaufbau |
| Parry-Quader-Manifold | Fortschreiben stabiler Kontaktanker | erneutes SAT/Clipping |
| Rapier Contact Recycling | Prüfung relativer Pose vor Parry | gegebenenfalls die komplette Kontakterzeugung eines Paares |
| Rapier Contact Clustering | Zusammenfassen bereits berechneter Manifolds | Solverarbeit, nicht die vorausgegangene Voxel-Suche |

Quellen: [C2], [C4], [C5], [C6].

**[B]** Upstream sind Recycling und Clustering standardmäßig eingeschaltet. Hestias sichtbarer Code ändert an den Integrationsparametern nur den Zeitschritt. Bei `length_unit = 1` betragen die normalisierte Recyclingdistanz 0,05 und die Prediction-Distanz 0,02 in Weltlängeneinheiten. Die Recyclingdistanz ist ein Kriterium für Neuberechnung, keine pauschal erlaubte Durchdringung. Sie sollte nicht unbesehen vergrößert werden. `length_unit` darf auch nicht allein deshalb auf 0,125 geändert werden, weil ein Voxel so groß ist: Das würde weitere Solver-Toleranzen gemeinsam skalieren. [C5], [C7], [Z]

**[B]** Jede gesetzte `ActiveHooks`-Flag schaltet im untersuchten Pfad das Recycling für das betreffende Paar ab. Ein nur beobachtender Kontakt-Hook wäre daher eine problematische Instrumentierung. Shapeänderungen verwerfen zusätzlich den Paarworkspace. Hestias vorhandene Impulserfassung liest bereits `solver_manifolds()` und die gelösten Kontaktpunkte; hier gibt es keinen nachgewiesenen Fehler durch Nutzung der falschen Kontaktebene. [C5], [Z]

### 5.3 Kontaktreduktion: sinnvoll, aber nicht kostenlos zusätzlich verfügbar

**[B]** Das vorhandene Clustering gruppiert annähernd gleiche Normalen, ungefähr innerhalb von 5,1 Grad. Es dedupliziert Punkte und reduziert auf bis zu vier Solverpunkte je Cluster. Es begrenzt **nicht** das ganze konkave Körperpaar auf vier Punkte. Der untersuchte Gruppierungstest berücksichtigt keinen zusätzlichen Ebenenabstand oder räumlichen Zusammenhang. Warmstartimpulse werden über Normalen und nahe lokale Anker wieder zugeordnet. [C6], [C8]

**[H]** Für einen eigenen Generator sollten Kontaktflächen nach Normalenrichtung, Ebenenabstand und zusammenhängender Geometrie unterschieden werden. Pro Fläche reichen je nach Geometrie ein Punkt, zwei Randpunkte oder bis zu vier verteilte Stützpunkte; tiefster Punkt und räumliche Ausdehnung müssen erhalten bleiben. Getrennte Auflageflächen eines U-förmigen Fragments dürfen nicht durch einen willkürlichen ersten Treffer ersetzt werden. Ein Budget darf daher nicht „nach den ersten vier Treffern abbrechen“ bedeuten.

**[H]** Erwartet werden vielleicht ein bis vier relevante Flächen pro üblichem Paar, aber daraus folgt kein sicheres hartes Maximum. Bei Überlauf muss der vollständige Pfad übernehmen oder der Puffer wachsen. Anschließend ist zu prüfen, ob Rapiers bestehendes Clustering diese Trennung wieder zusammenfasst. Eine neue Kontaktreduktion sollte weder dessen Warmstartmechanismus duplizieren noch durch einen Hook das Recycling abschalten.

### 5.4 Was Teardown als Vorbild hergibt

**[B]** Dennis Gustafsson beschreibt Teardown als Engine mit dichten regelmäßigen Voxelgittern pro Shape. Im Interview vom März 2026 bestätigt er eigens auf Voxels zugeschnittene Kollisionserkennung sowie Optimierung durch SIMD und Multithreading. Sein Jahresbericht 2024 beschreibt dagegen für eine **neue Engine** dünn besetzte 8³-Blöcke; auch der BSC-Vortrag 2025 zur Solverparallelisierung bezieht sich laut Konferenzbeschreibung auf ein kommendes Spiel. Diese neueren Verfahren dürfen nicht ohne Weiteres als bestehende Teardown-Implementierung ausgegeben werden. [D1], [D2], [D3]

**Nicht verifiziert:** die genauen aktuellen Kontakt-Samplingregeln, Kugelradien, SDF-Auflösungen, Kontaktlimits und Threadskalierung von Teardown. Der häufig verlinkte „Technical Teardown“-Reupload und fremde Nachbauten ersetzen dafür keinen gelesenen Produktionsquelltext. Die Quellenlage trägt die Empfehlung zu spezialisierter Voxelgeometrie und Mehrkernarbeit, aber keine Behauptung, ein bestimmtes einfaches Sphere-Sampling sei Teardowns nachgewiesene vollständige Lösung. [D4]

**[A]** Als Größenvergleich: Eine Kugel mit Radius `h/2` passt in einen Voxelwürfel und verliert dessen Ecken. Die umschließende Kugel braucht `sqrt(3)*h/2`; bei `h = 0,125 m` unterscheiden sich diese Radien um rund **45,8 mm**. Das ist für ein dichtes Trümmerfeld ein erheblicher Geometrieunterschied. Ein solcher Ersatz wäre ein bewusster Qualitätsmodus und keine exakte Voxel-Kollision.

## 6. Konkreter Vorschlag für Hestia

### 6.1 Architektur: Rapier bleibt zunächst die Autorität

**[H]** Starrkörperzustand, Schlafen, Inseln, Reibung, Impulse und bestehende Bruchlogik bleiben im Rapier-Pfad. Dazu kommen zunächst Zähler und höchstens kleine zusätzliche Suchdaten pro unveränderlicher Shape-Revision. Erst wenn diese Messung einen Kontaktengpass bestätigt, wird der Voxel-Voxel-Generator spezialisiert.

Der erste sinnvolle Eingriff wäre ein gezielter Parry-Fork, der Kandidaten effizienter aufzählt, aber kanonische Quader, SAT, Innenkantenfilter und Kontaktqualität beibehält. Ein kompletter SDF-Kontaktgenerator ist die zweite, deutlich riskantere Stufe.

### 6.2 Datenstrukturen

Die folgenden Strukturen sind **[H] ein Entwurf**, kein bereits vorhandener Code:

| Struktur | Inhalt und Lebensdauer | Zweck |
|---|---|---|
| `ShapeKey { id: u64, revision: u32 }` | stabile ID plus Geometrieversion | Caches bei Bruch, Bearbeitung und Rasterrückführung zuverlässig invalidieren |
| `ShapeGeometry` | bestehende Materialzellen, Parry-Shape, enge lokale Bounds, Masse/Trägheit | gemeinsame autoritative Geometrie; keine zweite widersprüchliche Welt |
| `TileIndex` | pro genutztem 16³-Bereich Belegungsbits, Kanten-/Eckmaske oder kompakte Featureliste, grobe Belegungsmaske | leere oder kontaktirrelevante Bereiche ohne Zell-für-Zell-Schleife überspringen |
| `DistanceTile`, optional | signierte `i16`-Distanzen, Rasterabstand, gültige Region, Ghost-Zellen, konservative Fehlergrenze | zusätzliche räumliche Ausschlussprüfung |
| `PairWorkspace` | beide ShapeKeys, letzte geprüfte Relativpose, Featurezuordnung, lokale Kontaktanker, Flächen und Generation | zeitliche Kohärenz und kontrollierte Cacheinvalidierung |
| `ThreadScratch` | wiederverwendete Kandidaten-, Manifold- und Reduktionspuffer je Worker | Allokationen und Sperren im heißen Pfad begrenzen |

**[H]** Die Belegungsbits müssen keine weitere Vollkopie werden, wenn sich vorhandene Parry-Zustände oder Hestia-Materialdaten passend nutzen lassen. Zunächst Speicherzugriffe und Datenlayout vergleichen. Terrainblöcke benötigen weiterhin Nachbarschaftsinformation über Blockgrenzen; sonst entstehen künstliche Kontaktkanten. Die vorhandene `propagate_voxel_change`-Verknüpfung ist deshalb eine zu erhaltende Eigenschaft. [Z], [C1]

### 6.3 Ablauf je Schritt

1. **Geometrieänderungen abschließen.** Bruch, neue Körper und Terrainänderungen übernehmen; betroffene Revisionen erhöhen. Suchdaten außerhalb laufender Kontaktjobs erneuern. Alte Shape-Versionen erst freigeben, wenn kein Job sie mehr liest.
2. **Rapiers Broadphase und Recycling nutzen.** Nur tatsächlich neu zu untersuchende Paare gehen an die spezialisierte Suche.
3. **Bounds und Kachelbelegung schneiden.** Im lokalen Raum des jeweiligen Körpers nur überlappende Bereiche betrachten. Featurelisten oder Bitmasken ersetzen möglichst viele erfolglose Zellprüfungen.
4. **Kandidaten bilden und optional filtern:** dieselben kanonischen Featurepaare wie der Referenzpfad bilden, doppelte Paare vermeiden. In der SDF-Variante hier sicher getrennte Zell- oder Featurebereiche verwerfen; ohne SDF direkt fortfahren.
5. **Exakte Geometrieprüfung:** alle verbleibenden oder unklaren Kandidaten mit dem bestehenden SAT-/Clipping-Verfahren prüfen. Die optionale SDF-Vorprüfung liegt damit vor dieser teureren Berechnung.
6. **Kontakte konsistent reduzieren.** Normale, Abstand, lokale Anker und Materialeigenschaften an Rapier übergeben; Warmstart und Clustering auf Qualitätsabweichungen prüfen.
7. **Lösen und Ereignisse übernehmen.** Impulse für Bruch aus denselben gelösten Kontakten lesen; Schlafen und Rasterrückführung unverändert fachlich behandeln.
8. **Statistik sammeln.** Pro Worker lokal zählen und nach dem Schritt zusammenführen. Keine globalen Atomics für jeden einzelnen Voxeltest.

**[B]** Ein eigener `PersistentQueryDispatcher` lässt sich über `NarrowPhase::with_query_dispatcher` einhängen und kann andere Formpaare an den Default-Dispatcher weiterreichen. Er bekommt Shapes und Relativpose, jedoch keine Colliderhandles. Für Zusatzdaten sind deshalb Shapeidentität und Revision bewusst zu verwalten. Ein eigener Shape-Typ erfordert außerdem korrekte Abfragen, Strahltests, Bounds und Masseneigenschaften. Eigene Workspaces werden vom Standard-Serde nicht automatisch wiederhergestellt; sie müssen nach dem Laden rekonstruiert werden. [C9], [C10]

### 6.4 Abstandsfelder zunächst als sicheren Suchfilter einsetzen

**[H]** Ein Abstandsfeld speichert zur Oberfläche der **Voxelunion** einen vorzeichenbehafteten Abstand. Es darf nicht lediglich „Abstand zum nächsten belegten Zellzentrum minus halbe Zellgröße“ sein; das ergäbe andere Kanten und Ecken. Trilineare Abfragen brauchen acht Nachbarwerte. Normalen lassen sich aus den Ableitungen derselben Interpolation gewinnen, sind an scharfen Kanten und bei mehrdeutigen nächsten Flächen aber nicht automatisch stabil. [S1], [S3]

Für einen konservativen Ausschluss sei `phi_B(x)` das exakte signierte Distanzfeld von B, positiv außerhalb, und `phi_tilde_B(x)` seine Näherung mit nachgewiesener Fehlergrenze `epsilon`. Liegt ein zu prüfender Bereich von A vollständig innerhalb einer Kugel mit Mittelpunkt `x` und Radius `r`, genügt:

```text
phi_tilde_B(x) - epsilon - r > effective_prediction_distance
```

Dann liegt der gesamte Bereich außerhalb der relevanten Kontaktzone. Die Begründung ist die 1-Lipschitz-Eigenschaft des exakten Abstandsfelds: Der Abstand kann innerhalb dieser Kugel um höchstens `r` abnehmen. Für einen einzelnen Voxel ist `r = sqrt(3)*0.125/2 ≈ 0,1083 m`. Koordinaten werden dabei in denselben Raum transformiert und ohne nicht berücksichtigte Skalierung behandelt.

**[B/H]** Die effektive Prediction-Distanz muss der tatsächlich an `contact_manifolds` übergebene Wert sein, einschließlich Contact Skins und etwaiger Erweiterungen für Soft CCD. Nur den globalen Default von 0,02 einzusetzen wäre nicht ausreichend und könnte vorausschauende Kontakte verwerfen. [C5]

**[H]** Die Fehlergrenze muss Quantisierung, räumliche Abtastung, Interpolation und Feldaufbau einschließen. Der Querypunkt muss innerhalb der gültigen Feld- und Interpolationsregion liegen; für fehlende, veraltete oder außerhalb liegende Samples wird der Referenzpfad verwendet. Fehlt der Fehlernachweis, darf das SDF Kandidaten priorisieren, aber keine möglichen Kontakte endgültig ausschließen. Bei nur zellgrober Auflösung und dem relativ großen umschließenden Radius kann der Filter nahe an einer Oberfläche wenig verwerfen. Für größere getrennte Bereiche hilft eher die vorhandene Hierarchie; das SDF muss seinen Zusatzaufwand erst rechtfertigen.

**[B/A]** Reines Abtasten einiger Oberflächenpunkte ist kein vollständiger Ersatz: Kante-gegen-Kante, dünne Strukturen und zwischen Samples liegende Berührung können fehlen, selbst bei Abtastung in beide Richtungen. Die SDF-Literatur verwendet daher lokale Optimierung über Oberflächenfeatures und gesonderte CCD-Verfahren. Bei 60 Hz bewegt sich ein Körper mit 7,5 m/s in einem Schritt bereits um eine Voxelbreite; Rotation mit Spitzengeschwindigkeit `omega*R` kommt hinzu. Dieser Wert ist eine Wegrechnung, keine sichere Geschwindigkeitsgrenze. [S1], [S2]

**[H]** Für Hestia zunächst nur lokale Felder aktiver Körper oder berührter Terrainbereiche vorhalten. Nach einem Bruch sind neue Innenflächen entstanden: Ein altes Parent-SDF einfach zuzuschneiden liefert falsche Abstände an diesen Flächen. Aufbauzeit, Invalidierungen und Latenzspitzen müssen deshalb Teil des Experiments sein.

## 7. Kostenabschätzung: Rechenzeit und Speicher

### 7.1 Was Threads rechnerisch leisten könnten

**[A/H]** Für eine beispielhafte bisherige Physikzeit von 20 ms sei `s` der unvermeidlich serielle Anteil und `o(n)` der zusätzliche Aufwand für `n` Worker:

```text
T(n) = 20 ms * (s + (1-s)/n) + o(n)
```

Das ist ein Amdahl-Modell, keine Messung des Hestia-Solvers.

| Annahme | Ergebnis | Beschleunigung |
|---|---:|---:|
| 35 % seriell, 2 Worker, 0,3 ms Zusatzaufwand | 13,80 ms | 1,45× |
| 35 % seriell, 4 Worker, 0,5 ms Zusatzaufwand | 10,75 ms | 1,86× |
| 35 % seriell, 6 Worker, 0,7 ms Zusatzaufwand | 9,87 ms | 2,03× |
| 65 % seriell, 4 Worker, 0,8 ms Zusatzaufwand | 15,55 ms | 1,29× |

**[H] Erwartung:** Die Spanne von 1,3–2,2× bei vier Workern ist ein Planungsrahmen für den gesamten Physikaufruf. Sie kann bei seriellen Kontaktbergen unterschritten werden. Auf ein heute ungefähr 23-ms-Fenster angewendet entspräche das etwa **17,7 bis 10,5 ms**. Am unteren Ende wäre 60 Hz weiterhin nicht erreicht. Rund 1,38× reichen rechnerisch gerade für 23 ms auf 16,67 ms, jedoch ohne Reserve für zusätzliche Simulation.

Die Zahl bewegter Fragmente lässt sich daraus nicht seriös linear hochrechnen. Wenn lokal näherungsweise `T(N) ∝ N^alpha` gilt, folgt `N_neu/N_alt = speedup^(1/alpha)`. Bei 1,8× Geschwindigkeit wären das für `alpha=1` 1,8× und für `alpha=2` nur 1,34× Körper. Eine tatsächliche Haufenmessung muss `alpha` und die sich verändernde Kontaktstruktur bestimmen.

### 7.2 Potenzial einer günstigeren Narrowphase

**[A/H]** Bei einem Narrowphase-Anteil von 60 % und einer Verdoppelung ihrer Geschwindigkeit beträgt der Gesamtgewinn:

```text
1 / (0.40 + 0.60/2) = 1.43
```

Bei 30 % Anteil sind es nur 1,18×. Für eine spezialisierte Suche ist deshalb **1,1–1,7× insgesamt** ein möglicher Forschungsrahmen bei erfolgreicher Optimierung, keine Prognose ohne Profil. Ein SDF kann auch langsamer sein, wenn Abtastung, Aufbau und Cachemisses mehr kosten als die vermiedenen SAT-Prüfungen.

**[A] Rechenbeispiel für SDF-Arbeit:** 1.000 zu prüfende Paare, zwei Richtungen und 200 Samples je Richtung ergeben 400.000 Abfragen pro Schritt. Bei acht `i16`-Werten je trilinearer Abfrage sind das 3,2 Millionen Werte bzw. **6,4 MB logischer Datenzugriff pro Schritt**, bei 60 Hz 384 MB/s. Dies sind gezählte Nutzbytes, keine gemessene DRAM-Bandbreite; Cachewiederverwendung kann den physischen Verkehr verringern, Metadaten und schlecht verteilte Zugriffe erhöhen die Kosten. Eine seriöse Millisekundenangabe benötigt einen Microbenchmark auf dem Ziellaptop.

### 7.3 Zusätzlicher Speicher

Alle Angaben sind **[A/H]** für die genannten Datenlayouts, ohne Allocator, HashMaps, BVH, JS-Worker-Heaps oder vorhandene Engine-Daten.

| Struktur | Rechnung | Speicher |
|---|---|---:|
| Belegungsbitfeld eines 16³-Bereichs | 4.096 Bits | 512 B |
| Zusätzliches Bitfeld für Kanten-/Eckkandidaten | 4.096 Bits | 512 B |
| Grobe Belegungsmaske mit 4³ Makrozellen | 64 Bits | 8 B |
| Kompakte lokale Zell-IDs | 2 B je gelisteter Zelle | abhängig von der Oberfläche |
| SDF, 16³ Zellzentren, `i16` | 4.096 × 2 B | 8 KiB |
| SDF mit einer Ghost-Schicht, 18³, `i16` | 5.832 × 2 B | 11,39 KiB |
| 800 solche SDF-Kacheln | 800 × 11.664 B | **8,90 MiB** |
| 800 Float32-Felder ohne Ghost-Schicht | 800 × 4.096 × 4 B | 12,50 MiB |
| Beispiel Paaranker: 3.200 Paare, vier Flächen, vier Punkte, 64 B/Punkt | 3.200 × 4 × 4 × 64 B | **3,13 MiB** |
| Vier Worker, angenommen je 1 MiB Stack und 256 KiB Scratch | 4 × 1,25 MiB | **5 MiB**, zusätzlich zu Runtimekosten |

Die Paarzahl 3.200 entspricht beispielsweise durchschnittlich acht Nachbarn pro Körper bei 800 Körpern und symmetrischer Zählung; sie ist **nicht gemessen**. Die 64 B je Anker sind eine Layoutannahme. Ebenso sind die Stackgrößen eine Planungsannahme, kein aus dem aktuellen Hestia-Bau abgelesener Verbrauch.

**[B/A]** Hestia speichert Materialzellen bereits als Bytes; auch Parry besitzt eigene Zellzustände. Die 512 B Belegungsbits ersetzen daher nicht den gesamten vorhandenen Geometriespeicher. Kleine Fragmente sollten eng zugeschnittene oder adaptive Felder bekommen, große benötigen mehrere Kacheln. Die Rechnung „800 Körper = 800 SDF-Kacheln“ ist nur ein Vergleichsszenario. 800 Felder mit 18³ Einträgen bedeuten außerdem 4.665.600 aufzubauende Distanzwerte; wie teuer diese entstehen, hängt wesentlich vom Aufbauverfahren ab. [Z], [C1]

**[A]** Bei einer Distanzquantisierung in Schritten von `h/256` beträgt ein Schritt rund 0,488 mm, der maximale reine Rundungsfehler rund 0,244 mm. Das ist keine Zusicherung derselben Oberflächengenauigkeit: Räumliche Abtastung und Interpolation können wesentlich größere Fehler erzeugen.

**[B]** Threadpools teilen den linearen WASM-Speicher, benötigen aber eigene Stacks und JS-Runtimezustände. Die geprüften Jolt-Builddefaults reservieren 128 MiB initial und sehen standardmäßig keinen wachsenden Heap vor; PhysX nennt 64 MiB initial mit Wachstum. Das sind Konfigurationswerte, keine gemessenen Verbräuche einer Hestia-Szene. [J3], [P4], [T5]

**[H]** Für den ersten Threadversuch besteht kein Grund, zusätzlich den Rendertransport umzubauen. Bei 800 Körpern liegen allein ID, Position, Quaternion und ein Schlafbyte in der Größenordnung 26,4 kB pro Snapshot bzw. 1,58 MB/s bei 60 Hz. Erst ein gemessener Transportengpass rechtfertigt eine zweite Shared-Memory-Baustelle.

## 8. Empfohlene Versuchsreihenfolge und Entscheidungskriterien

Sämtliche Aufwandsschätzungen sind **[H] grobe Arbeitstage eines Entwicklers mit Zugriff auf den vollständigen Fork**. Sie umfassen einen bewertbaren Prototyp, keine Produktionsreife.

| Reihenfolge | Versuch | Aufwand | Erwarteter Gewinn / Abbruchkriterium |
|---|---|---:|---|
| **0** | Fehlende Forkquellen wiederherstellen, Pins dokumentieren, Profiler und Kontaktzähler ergänzen | 1–2 Tage | kein unmittelbarer Leistungsgewinn; Voraussetzung für belastbare Diagnose |
| **1** | Rapier: bisheriger Einthreadbau, Threadbau mit Pool 1, danach 2/4/6 Worker | 2–4 Tage, mehr bei Toolchainfehlern | Hypothese 1,3–2,2× bei vier Workern; bei geringem Gewinn Phasen und seriellen Overflow auswerten |
| **2** | Recycling/Clustering nachweisen, Allokationen und Kandidatenzählung prüfen; kleine Hotspotkorrektur | 1–3 Tage | wenn Defaults bereits wirksam sind: durch bloßes Einschalten **0 %**; kleine Korrekturen zunächst eher 0–20 % insgesamt |
| **3a, falls Narrowphase dominiert** | Exakte Kandidatensuche über kompakte Features/Bitmasken, bestehende Geometrie beibehalten | 3–7 Tage | Forschungsrahmen 1,1–1,7× insgesamt bei passendem Profil; stoppen bei Qualitätsverlust oder unverändertem Hotspot |
| **3b, nach Profiling auch parallel zu 3a** | Jolt-Compound-Vergleich plus identischer Rapier-Compound-Fall; auch bei dominierender Narrowphase aufschlussreich | 3–7 Tage | Gewinn unbekannt; eine Migration nur bei klarer Verbesserung von Schrittzeit, Spitzen und Qualität |
| **4** | SDF-Vorfilter, danach gegebenenfalls vollständiger SDF-Kontaktversuch; alternativ PhysX-CPU-SDF-Spike | 5–15 Tage oder mehr | kein seriös zugesicherter Faktor; Aufbauzeit und Fehlerfälle müssen den Nutzen tragen |
| **5** | Box3D, Avian oder Bullet vertiefen | separat bewerten | erst bei konkretem Befund, den die höher priorisierten Wege nicht lösen |

**[H]** Als Migrationshürde für Jolt würde ich mindestens etwa 30 % bessere P95-Schrittzeit auf dem gleichen Haufen **bei vergleichbarer Kontaktqualität und ohne schlechtere Bruchspitzen** ansetzen. Das ist eine wirtschaftliche Entscheidungsschwelle für zusätzlichen Integrationsaufwand, keine behauptete Eigenschaft der Bibliothek.

### 8.1 Faire Messung mit Playwright

**[H]** Das bestehende Prüfsystem um folgende Regeln ergänzen:

- **Gleicher Arbeitsumfang:** Seeds, Geometrie, initiale Posen, Geschwindigkeiten, Materialwerte und Erzeugungsplan festhalten. Hestias zeitabhängiges Arbeitsbudget kann sonst in einem schnelleren Lauf mehr Körper freigeben und den Vergleich verfälschen.
- **Zwei Arten von Lastfällen:** eingefrorene Snapshot-Szenen für reine Physik sowie vollständige Zerstörungssequenzen einschließlich Collideraufbau. Konvexe Kontrollkörper allein reichen nicht.
- **Poolvergleich:** bisheriger Single-Build gegen threaded Pool 1 trennt Threadlaufzeitkosten vom Skalierungsgewinn; danach 2, 4 und 6. Jede Poolkonfiguration sauber neu starten.
- **Messfenster:** Aufwärmphase, mindestens drei Wiederholungen, gleiche Energiesituation des Laptops, wechselnde Versuchsreihenfolge. Anfangsphase, maximal belastetes Fenster und Ruhephase getrennt auswerten.
- **Ergebnisse:** Median, P95, P99, schlechtestes 60-Schritt-Fenster, Deadline-Verfehlungen, Prozess-/WASM-Speicher und Kontaktzahlen. Nicht den gesamten Lauf inklusive Schlafphase als Hauptmittelwert benutzen.
- **Qualität:** Kantenkontakte, ein Voxel dünne Strukturen, rotierende Splitter, tiefe Anfangsüberlappung, U-Formen, Blocknähte, hohe Geschwindigkeit, neu entstandene Bruchflächen und Schlaf-/Rasterwechsel.
- **Native Kontrollmessung später:** gleiche Kernrevision und gespeicherte Szene; sie trennt Browser-/Runtimekosten von algorithmischen Grenzen, ersetzt aber nicht den verpflichtenden Chrome-Nachweis.

**[H] Zielbudget:** Zunächst den vorhandenen Haufen zuverlässig unter 16,67 ms bringen, danach für Wasser, Wetter und weitere Simulation eine klar reservierte CPU-Zeit festlegen. Beispielsweise 10–12 ms P95 für den Physikanteil wären ein Arbeitsziel, keine aus den jetzigen GPU-Lichtzeiten ableitbare Vorgabe. Ein einzelner P95-Wert allein garantiert keine 60 Hz; P99, Worst-Fenster und die Häufigkeit verfehlter Takte bleiben zusätzlich relevant.

## 9. Risiken und offene Fragen

1. **Fehlender angepasster Quellstand.** Welche Änderungen enthält `positive-margin-safe-compile-closure-r03` gegenüber veröffentlichtem Rapier/Parry? Die Untersuchung kann diese Lücke nicht aus dem öffentlichen Branch schließen.
2. **Noch unbekannter innerer Engpass.** Wie viel Zeit entfallen auf Suche, Manifoldpflege, Reduktion, Constraints und seriellen Overflow? Die 99-%-Physikquote beantwortet diese Frage noch nicht.
3. **Kontaktqualität bei 0,125 m.** Welche maximale Durchdringung, welche Spaltveränderung und welches Stapelzittern sind zulässig? Ohne Kriterien lässt sich ein schneller approximativer Algorithmus nicht fair bewerten.
4. **Geometrieänderungen und Speicher.** Wie viele neue Fragmente pro Sekunde, welche Boundingbox-Ausdehnung, wie viele Kacheln und Kontaktpartner im schlimmsten Schritt? Diese Größen bestimmen SDF-Aufbau und Cacheverbrauch stärker als die reine Körperzahl.
5. **Vorhandene Voxel-Editierkante.** Im Export dokumentiert ein `should_panic`-Test ein Problem beim Leeren zweier interner Parry-Chunks. Ob das im tatsächlich ausgelieferten Fork korrigiert oder nur abgesichert ist, muss geklärt werden; kein hier neu reproduzierter Fehler. [Z]
6. **Threadbetrieb im Zielhosting.** Sind COOP/COEP, Workerimporte und alle Subressourcen kontrollierbar? Gibt es einbettende Frames, Fremdressourcen oder Policies, die Isolation verhindern?
7. **Gesamtdeterminismus.** Gleiche Physikparameter sind nicht genug, wenn zeitbasierte Bruchbudgets die Reihenfolge verändern. Parallelität, Snapshotladen und Neuaufbau von Caches müssen mit dem gewünschten Replaymodell zusammenpassen.
8. **Physik versus Darstellung.** Wasser und Wetter werden andere Ressourcen belasten. Sie sollten beim Kapazitätsziel berücksichtigt werden, ohne die bereits niedrigen Lichtzeiten als Erklärung des jetzigen CPU-Engpasses zu behandeln.

**Entscheidung heute:** Es gibt genügend konkrete Anknüpfungspunkte für einen begrenzten Rapier-Threadversuch und eine anschließende gemessene Kontaktoptimierung. Für einen sofortigen Enginewechsel oder eine Zusage wie „1.000 bewegte konkave Fragmente bei 60 Hz“ fehlt die belastbare Grundlage.


## 10. Quellen, Versionsbindung und Nachprüfbarkeit

Alle Internetquellen wurden am **30. November 2026** geprüft. Bei Quellcodebefunden sind veröffentlichte Pakete und feste Tags maßgeblich; `main`- und `latest`-Links dienen ergänzend zur Orientierung und können sich nach diesem Datum ändern. Es wurden keine eigenen Leistungsbenchmarks ausgeführt. Die Datei enthält keine Änderungen am Repository.

### 10.1 Hestia-Primärquelle

- **[Z]** Beigefügter Gesamtexport `Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(2).zip`. SHA-256: `7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f`. Der Link verweist auf die beigefügte Datei im Nutzerkonto, nicht auf eine öffentliche Veröffentlichung.
  Maßgebliche Inhalte: `engine/hestia-core/Cargo.toml`, `Cargo.lock`, `build.ps1`, `src/physics.rs`, `src/impact.rs`, `src/haufen.rs`, `src/sprengplatz.rs`, `simulation.worker.ts`, generierte WASM-JS-Bindings und Berichte unter `docs/hestia/engine-v2/phase-2/2.3b/paket-23b-02/`.
  Die Messzusammenfassung stammt aus `raw.json`; die zusätzliche Auswertung verwendet die enthaltenen Haufen-`browser.json`-Detailspuren der ersten Runde.
- Öffentliches Projekt, zur Zuordnung: [BenjaminHornung/Weltraum-Spiel, genannter Branch](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/codex/hestia-cut-publication-followup-2026-11-22). Laut Auftrag enthält dieser Branch den neuen Kern noch nicht.

### 10.2 Rapier und Parry: tatsächlich gelesene Quellen

Die exakten veröffentlichten Archive wurden heruntergeladen und die betreffenden Rust-Dateien gelesen. Links auf einzelne Dateien beziehen sich auf dieselben Versionen; wenn docs.rs eine Ansicht nicht ausliefert, bleibt der veröffentlichte Paketdownload die Reproduktionsquelle.

- **[R1]** Rapier 0.36.0: Paketmanifest, Features und Abhängigkeiten; [vollständiges Crate-Archiv](https://static.crates.io/crates/rapier3d/rapier3d-0.36.0.crate).
- **[R2]** Dimforge, *Q3 2026 Technical Report*: neue Parallelarchitektur und Einordnung eigener nativer Messungen.
- **[R3]** Rapier 0.36.0, `staged_island_solver/solve.rs`: Farbgrößen, Workerbegrenzung und serielle Bereiche; ergänzend [init.rs](https://docs.rs/crate/rapier3d/0.36.0/source/src/dynamics/solver/staged_island_solver/init.rs).
- **[R4]** Rapier 0.36.0, `counters/mod.rs`: Profiler und Timergruppen.
- **[R5]** Rapier 0.36.0, `physics_pipeline/mod.rs`: Pool-API und globale/dedizierte Konfiguration.
- **[R6]** Rapier, offizielle Determinismus-Dokumentation; abgeglichen mit den Feature-Guards des veröffentlichten 0.36.0-Pakets.
- **[R7]** Rapier 0.36.0, `geometry/contact_pair.rs`: zusätzliche Manifolds und Solverfarben.
- **[R8]** Rapier 0.36.0, `staged_island_solver/sync.rs`: Synchronisation nach abgeschlossenen Arbeitseinheiten.
- **[C1]** Parry 0.31.1, `Voxels`-Datenhaltung und interne Chunks; [vollständiges Crate-Archiv](https://static.crates.io/crates/parry3d/parry3d-0.31.1.crate).
- **[C2]** Parry 0.31.1, `contact_manifolds_voxels_voxels.rs`: beidseitige Feature-Suche, Workspace, Filter.
- **[C3]** Parry 0.31.1, `default_query_dispatcher.rs`: Wahl des spezialisierten Voxel-/Quaderpfads; ergänzend [CanonicalVoxelShape in contact_manifolds_voxels_shape.rs](https://docs.rs/crate/parry3d/0.31.1/source/src/query/contact_manifolds/contact_manifolds_voxels_shape.rs).
- **[C4]** Parry 0.31.1, `contact_manifolds_cuboid_cuboid.rs`: SAT, Feature-Clipping und Kontaktfortschreibung.
- **[C5]** Rapier 0.36.0, `narrow_phase/pair_update.rs`: Contact Recycling, Hooks und Invalidierung.
- **[C6]** Rapier 0.36.0, `contact_clustering.rs`: Normalengruppierung und Warmstart.
- **[C7]** Rapier 0.36.0, `integration_parameters.rs`: Defaultwerte und Längenskalierung.
- **[C8]** Rapier 0.36.0, `manifold_reduction.rs`: Auswahl der Solverpunkte.
- **[C9]** Parry 0.31.1, `PersistentQueryDispatcher`: Schnittstelle für eigene persistente Kontaktgeneratoren.
- **[C10]** Rapier 0.36.0, `narrow_phase/mod.rs`: `with_query_dispatcher`; Workspace-Serialisierung im [Parry-Workspace-Code](https://docs.rs/crate/parry3d/0.31.1/source/src/query/contact_manifolds/contact_manifolds_workspace.rs).

### 10.3 WASM, Rust und Browser

- **[T1]** nalgebra 0.35.0, Manifest mit Rust-Mindestversion.
- **[T2]** wasm-bindgen-rayon 1.3.0: veröffentlichte Dokumentation.
- **[T3]** wasm-bindgen-rayon, fest geprüfter Repository-Stand `4eea1fa55a965ad516ef9f9e9449704c7eac91c5`: README mit aktuellem Baupfad.
- **[T4]** Rust, veröffentlichtes Manifest von `nightly-2026-11-29`; belegt die Existenz des Snapshots, nicht Hestia-Kompatibilität.
- **[T5]** wasm-bindgen-rayon 1.3.0, Rust-Poolaufbau und Workeranbindung.
- **[T6]** MDN, `SharedArrayBuffer`: Sicherheitsanforderungen, gemeinsamer Zugriff und fehlende Transferierbarkeit.
- **[T7]** `web-time`: browserfähige Zeitmessung und WASM-Unterstützung.
- **[T8]** MDN, `Cross-Origin-Embedder-Policy`; ergänzend [Chrome-Team zu COOP/COEP](https://web.dev/articles/coop-coep).
- **[T9]** Intel, Core Ultra 7 255H: Kernkonfiguration.
- **[T10]** Emscripten, pthreads und Laufzeitbedingungen; ergänzend [C++/JS-Interaktion](https://emscripten.org/docs/porting/connecting_cpp_and_javascript/Interacting-with-code.html) und [Rust-Ziel wasm32-unknown-emscripten](https://doc.rust-lang.org/stable/rustc/platform-support/wasm32-unknown-emscripten.html).
- **[T11]** Rapier-JS Issue #339: dokumentierter Reentrancy-/Borrow-Konflikt.
- **[T12]** wasm-bindgen-rayon Issue #36: Main-Thread-/Atomics-Initialisierungsbericht; ergänzend [#35](https://github.com/RReverser/wasm-bindgen-rayon/issues/35), [#33](https://github.com/RReverser/wasm-bindgen-rayon/issues/33) und [#26](https://github.com/RReverser/wasm-bindgen-rayon/issues/26). Issueberichte sind konkrete Fehlerberichte, keine Garantie, dass jede heutige Kombination betroffen ist.

### 10.4 Andere Physikbibliotheken

- **[J1]** Jolt 5.7.0, offizielle Dokumentation: unterstützte Shape-Paare, Mesh-Einschränkungen, Compoundformen.
- **[J2]** JoltPhysics.js: offizielle Browservarianten einschließlich Multithreading.
- **[J3]** JoltPhysics.js 1.1.2, `CMakeLists.txt`: Pin der C++-Engine, Speicher-/Threadkonfiguration.
- **[J4]** Jolt, `PerformanceTest.md`: Testgeometrien und Messbedingungen.
- **[J5]** JoltPhysics.js 1.1.2, `conveyor_belt_threaded.html`: Callbackregistrierung auf Workern.
- **[B1]** Erin Catto, Box3D: C17, Browserbau und Projektstatus; [Releaseübersicht](https://github.com/erincatto/box3d/releases).
- **[B2]** Box3D, `collision.md`: Shape-Fähigkeiten und Einschränkungen; ergänzend [öffentliche C-API](https://github.com/erincatto/box3d/blob/main/include/box3d/box3d.h).
- **[B3]** `monteslu/box3d-wasm`: unabhängiger WASM-Wrapper und Threadvarianten; [Versionspins](https://github.com/monteslu/box3d-wasm/blob/main/scripts/versions.json).
- **[B4]** Box3D, Benchmarkquellen.
- **[A1]** Avian 0.8.0: Architektur und Colliderbackend.
- **[A2]** Bevy Tasks 0.20.0: dokumentierte WASM-Grenze des Taskpools.
- **[A3]** Avian 0.8.0, Manifest: konkrete Bevy-/Parry-Abhängigkeiten.
- **[A4]** Avian 0.8.0: Benchmarkanleitung; ergänzend [Maintainerbericht zu 0.8](https://joonaa.dev/blog/14/avian-0-8).
- **[U1]** Ammo.js: Browserport von Bullet.
- **[U2]** Bullet-Maintainerforum: GImpact-Paarungen.
- **[U3]** Bullet-Maintainerforum: Compound-Empfehlung für dynamisch konkave Objekte; ergänzend [Ammo-IDL mit GImpact](https://github.com/kripken/ammo.js/blob/main/ammo.idl).
- **[U4]** Ammo, eingebettetes `btScalar.h`: Bullet-Versionsdefinition.
- **[U5]** Ammo, `CMakeLists.txt`: Standard-Baukonfiguration.
- **[P1]** PhysX, aktuelle CPU-/GPU-Kollisionsmatrix.
- **[P2]** PhysX, Changelog: CPU-SDF-Einführung in 5.5.0.
- **[P3]** physx-js-webidl: Wrapper und Releases; [SDF-Bindings](https://github.com/fabmax/PhysX/blob/webidl-bindings/physx/source/webidlbindings/src/wasm/PhysXWasm.idl).
- **[P4]** PhysX-Emscripten-Konfiguration im Wrapper-Fork: optionale Threads; ergänzend [WASM-Speicherflags](https://github.com/fabmax/PhysX/blob/webidl-bindings/physx/source/compiler/cmake/emscripten/PhysXWasmBindings.cmake).
- **[P5]** Narang et al., *Factory: Fast Contact for Robotic Assembly*, RSS 2022: GPU-Durchsatz für hochkonkave Montagekontakte.

### 10.5 Abstandsfelder und Teardown

- **[S1]** Macklin et al., *Local Optimization for Robust Signed Distance Field Collision*, 2020; [Autoren-PDF](https://mmacklin.com/sdfcontact.pdf).
- **[S2]** Pelletier-Guénette, Mercier-Aubin und Andrews, *Real-Time Triangle-SDF Continuous Collision Detection*, SCA 2025.
- **[S3]** Koschier et al., *Hierarchical hp-Adaptive Signed Distance Fields*, 2017: räumliche Auflösung, Genauigkeit und Speicher.
- **[D1]** Dennis Gustafsson, eigener Jahresbericht 2024: Teardown-Datenhaltung und Abgrenzung seiner neuen Engine.
- **[D2]** Direktes Interview mit Dennis Gustafsson vom 17. März 2026: Voxelzerstörung, SIMD und Multithreading.
- **[D3]** Offizieller BSC-Konferenzkanal 2025, *Parallelizing the physics solver*: laut Beschreibung für ein kommendes Spiel.
- **[D4]** „Technical Teardown“, fremder Reupload eines Entwicklerstreams. **Nur als Hinweis auf die verbreitete Sekundärüberlieferung aufgeführt; konkrete Kontaktalgorithmen daraus wurden hier nicht verifiziert.**

[Z]: https://chatgpt.com/library?file_id=libfile_fde3_f-5919bb9b5fb88191846d4f56e3ef13fc_85d48a295cd48191910a57a5794afbfb&account_id=personal
[R1]: https://docs.rs/crate/rapier3d/0.36.0
[R2]: https://dimforge.com/blog/2026/10/25/dimforge-Q3-technical-report/
[R3]: https://docs.rs/crate/rapier3d/0.36.0/source/src/dynamics/solver/staged_island_solver/solve.rs
[R4]: https://docs.rs/crate/rapier3d/0.36.0/source/src/counters/mod.rs
[R5]: https://docs.rs/crate/rapier3d/0.36.0/source/src/pipeline/physics_pipeline/mod.rs
[R6]: https://rapier.rs/docs/user_guides/rust/determinism/
[R7]: https://docs.rs/crate/rapier3d/0.36.0/source/src/geometry/contact_pair.rs
[R8]: https://docs.rs/crate/rapier3d/0.36.0/source/src/dynamics/solver/staged_island_solver/sync.rs
[C1]: https://docs.rs/crate/parry3d/0.31.1/source/src/shape/voxels/voxels.rs
[C2]: https://docs.rs/crate/parry3d/0.31.1/source/src/query/contact_manifolds/contact_manifolds_voxels_voxels.rs
[C3]: https://docs.rs/crate/parry3d/0.31.1/source/src/query/default_query_dispatcher.rs
[C4]: https://docs.rs/crate/parry3d/0.31.1/source/src/query/contact_manifolds/contact_manifolds_cuboid_cuboid.rs
[C5]: https://docs.rs/crate/rapier3d/0.36.0/source/src/geometry/narrow_phase/pair_update.rs
[C6]: https://docs.rs/crate/rapier3d/0.36.0/source/src/geometry/contact_clustering.rs
[C7]: https://docs.rs/crate/rapier3d/0.36.0/source/src/dynamics/integration_parameters.rs
[C8]: https://docs.rs/crate/rapier3d/0.36.0/source/src/geometry/manifold_reduction.rs
[C9]: https://docs.rs/parry3d/0.31.1/parry3d/query/trait.PersistentQueryDispatcher.html
[C10]: https://docs.rs/crate/rapier3d/0.36.0/source/src/geometry/narrow_phase/mod.rs
[T1]: https://docs.rs/crate/nalgebra/0.35.0/source/Cargo.toml
[T2]: https://docs.rs/wasm-bindgen-rayon/1.3.0/wasm_bindgen_rayon/
[T3]: https://github.com/RReverser/wasm-bindgen-rayon/blob/4eea1fa55a965ad516ef9f9e9449704c7eac91c5/README.md
[T4]: https://static.rust-lang.org/dist/2026-11-29/channel-rust-nightly.toml
[T5]: https://docs.rs/wasm-bindgen-rayon/1.3.0/src/wasm_bindgen_rayon/lib.rs.html
[T6]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/SharedArrayBuffer
[T7]: https://docs.rs/web-time/latest/web_time/
[T8]: https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Embedder-Policy
[T9]: https://www.intel.com/content/www/us/en/products/sku/241751/intel-core-ultra-7-processor-255h-24m-cache-up-to-5-10-ghz/specifications.html
[T10]: https://emscripten.org/docs/porting/pthreads.html
[T11]: https://github.com/dimforge/rapier.js/issues/339
[T12]: https://github.com/RReverser/wasm-bindgen-rayon/issues/36
[J1]: https://jrouwe.github.io/JoltPhysicsDocs/5.7.0/
[J2]: https://github.com/jrouwe/JoltPhysics.js
[J3]: https://github.com/jrouwe/JoltPhysics.js/blob/1.1.2/CMakeLists.txt
[J4]: https://github.com/jrouwe/JoltPhysics/blob/master/Docs/PerformanceTest.md
[J5]: https://github.com/jrouwe/JoltPhysics.js/blob/1.1.2/Examples/conveyor_belt_threaded.html
[B1]: https://github.com/erincatto/box3d
[B2]: https://github.com/erincatto/box3d/blob/main/docs/collision.md
[B3]: https://github.com/monteslu/box3d-wasm
[B4]: https://github.com/erincatto/box3d/tree/main/benchmark
[A1]: https://docs.rs/avian3d/0.8.0/avian3d/
[A2]: https://docs.rs/bevy_tasks/0.20.0/bevy_tasks/
[A3]: https://github.com/avianphysics/avian/blob/v0.8.0/crates/avian3d/Cargo.toml
[A4]: https://github.com/avianphysics/avian/blob/v0.8.0/benches/README.md
[U1]: https://github.com/kripken/ammo.js
[U2]: https://pybullet.org/Bullet/phpBB3/viewtopic.php?p=8342
[U3]: https://pybullet.org/Bullet/phpBB3/viewtopic.php?t=2849
[U4]: https://github.com/kripken/ammo.js/blob/main/bullet/src/LinearMath/btScalar.h
[U5]: https://github.com/kripken/ammo.js/blob/main/CMakeLists.txt
[P1]: https://github.com/NVIDIA-Omniverse/PhysX/blob/main/ovphysx/docs/simulation_setup/collision.md
[P2]: https://github.com/NVIDIA-Omniverse/PhysX/blob/main/physx/CHANGELOG.md
[P3]: https://github.com/fabmax/physx-js-webidl
[P4]: https://github.com/fabmax/PhysX/blob/webidl-bindings/physx/source/compiler/cmake/emscripten/CMakeLists.txt
[P5]: https://www.roboticsproceedings.org/rss18/p035.pdf
[S1]: https://di.ku.dk/english/research/groups/simulation/research-results/local-optimization-for-robust-signed-distance-field-collision/
[S2]: https://profs.etsmtl.ca/sandrews/publication/trisdf_ccd_sca2025/
[S3]: https://animation.rwth-aachen.de/media/papers/2017-TVCG-HPDistanceFields.pdf
[D1]: https://blog.voxagon.se/2024/12/29/year-summary.html
[D2]: https://80.lv/articles/teardown-developer-breaks-down-multiplayer-and-voxel-destruction-tech
[D3]: https://www.youtube.com/watch?v=Kvsvd67XUKw
[D4]: https://www.youtube.com/watch?v=0VzE8ROwC58

