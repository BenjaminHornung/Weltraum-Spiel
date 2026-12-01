# Zusammenführung 2 · Stadtroute und Thread-Kern

Ausgang `de558e3b`, Thread-Stand `22d77087`, gemeinsame Basis `aa1893ca`. Arbeitsbranch `feature/hestia-engine-v2-integration-2`.

## Prüfablauf

1. Konflikte in Browser-Start, Worker-Protokoll und Kernbuild auflösen. Der normale Worker benutzt dieselben vier WASM-Bauarten für alle Routen. Der Stadtlader importiert weiterhin S01 mit den bisherigen Stoffen und der bisherigen Standregel.
2. Mit `engine/hestia-core/build.ps1 -Mode wasm-all` alle WASM-Artefakte erzeugen. Das E8-Prüfwerkzeug vergleicht 31 Fälle pro Bauart und Ausführung. Historische Aufzeichnungen werden mit belegten SHA-256- und Versionswerten erneut gebunden.
3. Die sieben Stadtfälle seriell und mit 1, 2, 4 und 6 Threads je SIMD-Art prüfen. F4 separat je dreimal messen und im sichtbaren 60-Hz-Betrieb mit Bild prüfen.
4. Die früheren Lagunen-, Wüsten-, Sprengplatz- und Lichtprüfungen wiederholen. Die vollständige Unit-Suite im selben Checkout und mit den gleichen Optionen auf `aa1893ca` und dem Integrationsstand auswerten.

Die Rohdaten liegen unter [rohdaten](rohdaten/).

Die Messbefehle starten unter `apps/weltraum-browser` nach dem Produktbuild. Für die E8-Matrix erhält `HESTIA_E8_REFERENCE_CORES` den absoluten öffentlichen Modulordner aus `22d77087`. `python -B tests/engine-v2/threads-host.py <Rohdatenordner> parity` vergleicht diesen Stand mit den vier öffentlichen Dateien des Integrationsbranches. Der Modus `smoke` prüft die Startwahl und den Produkt-Preview.

Die Stadt verwendet `node node_modules/@playwright/test/cli.js test --config tests/engine-v2/city/playwright.config.ts stadtfaelle.spec.ts` mit `HESTIA_V2_GPU=rx` und einem eigenen `HESTIA_CITY_OUT` pro Serie. Die Matrix setzt `HESTIA_CITY_MATRIX=1` und `HESTIA_CITY_THREADS=0,1,2,4,6`. Die F4-Vergleichsserie setzt `HESTIA_CITY_MATRIX=0` und `HESTIA_CITY_THREADS=0,6`, wählt `Stadtfall F4 simd` und nutzt `--repeat-each=3`. Der zusätzliche Test mit dem Filter `normalen 60-Hz-Betrieb` verwendet den regulären Worker-Takt. Die Windows-Hostmessung zeichnete Netzbetrieb und Hintergrundlast für diese Serien auf.

## A · Merge

Merge-Commit `83c41182` hat `de558e3b` und `22d77087` als Eltern. Git meldete Konflikte in `index.ts`, `protocol.ts`, `simulation.worker.ts` und `build.ps1`. Der gemeinsame Browser-Start entscheidet für die Stadtroute zwischen denselben WASM-Dateien wie für die übrigen Geländerouten. Der Worker lädt S01 über `World.voxel_scene` und reicht die Stoff-IDs an den Stadtmesher weiter.

`wasm.rs` exportiert Stadtlader und optionalen Thread-Pool. Cargo, die Vite-Isolation und die Rapier-Dateien entsprechen in ihren E8-Anteilen der Thread-Seite. Die ausdrückliche Diagnosewahl `kernThreads=1` startet einen Pool mit einem Thread. Die automatische Gerätewahl folgt der übernommenen E8-Regel.

## B · Vier WASM-Artefakte

**PASS** für `build.ps1 -Mode wasm-all` und anschließend `npm run build`. Die seriellen Bauten verwenden Rust 1.97.1, die Thread-Bauten `nightly-2026-11-01`. Bindings stammen aus wasm-bindgen-cli 0.2.130. Die öffentlichen Dateien liegen unter `apps/weltraum-browser/public/engine-v2/`. [SHA-256 und Dateigrößen](rohdaten/wasm-sha256.json) · [WASM-Bauprotokoll](rohdaten/wasm-build.txt)

| Bauart | Alte SHA-256 im ersetzten Pfad | Neue SHA-256 |
|---|---|---|
| Scalar | `daf901bb4b8939eb3afd9634a86f103f034b9c8b7011c8b58385abc10acdaa55` | `2cb91789af37d53d579421a374f606aae24b4c9e045254d395324484e5cf8c3c` |
| SIMD | `ab4f36a5f8f4cf0bfeadbe011aba91916fabdf06ca287d8f1e5c38afb12cf210` | `af3145fff8c61a88f9f247694200ed38ad5350edbd01028a098275bea06458fc` |
| Threads Scalar | `338cdcc0e471bd129384bb8be530eb1376ef15fa0211a37007bfacdf8a9bff5f` | `de6b5cfb9bf540dd88c6af8085faa283791266f329922b3244419415b3fe7ca7` |
| Threads SIMD | `63de36343d4fadab4c4ddf6f1e9555431bd52509b05ddd914ad4a4e6e917e810` | `33c54fc83906fef34da3fe1577b1a3da29363b086303c55dc9985b85cc7aa1e4` |

Die entfernten Stadtkopien hatten SHA-256 `2de77e996b0157cb95a637ed2f98bff745b7a66d17d0d20d0cb429d235514f4e` (Scalar) und `b9a8f0820133d12b5853373ca081b4046cbb4022be5a98a2d77b69bed16944c8` (SIMD). Die zusätzliche E8-Seriellreferenz stammt aus `22d77087` und ist in derselben SHA-Datei ausgewiesen.

**PASS** `node engine/hestia-core/wasm-city.mjs`. Je zwei serielle S01-Starts bilanzierten 120 Schritte mit 2.946.022 Geländezellen. Beide Bauarten endeten bei `6f76970cfcf45fd7`. Das Werkzeug lud auch das separate Greiferexponat aus den öffentlichen seriellen Dateien. [Node-Rohdaten](rohdaten/stadt-node.ndjson)

### E8-Prüfsummenmatrix und Wiedergabe

**PASS.** Alle 372 Läufe stimmen fallweise mit dem E8-Nachtrag aus `22d77087` überein. Das sind 62 Läufe mit der alten, tatsächlich geladenen E8-Seriellreferenz und 310 Läufe mit den neuen WASM-Dateien. Der Korpus enthält vier 3.2-Aufzeichnungen je SIMD-Art, 26 Archivbefehlsfolgen und den Kugelfall. [Abgleich je Bauart und Ausführung](rohdaten/e8-abgleich.json) · [Rohdaten und Hostlast](rohdaten/e8-matrix/)

| Ausführung | Scalar-Fälle / Abweichungen | SIMD-Fälle / Abweichungen |
|---|---:|---:|
| Alte E8-Seriellreferenz | 31 / 0 | 31 / 0 |
| Neue serielle Datei | 31 / 0 | 31 / 0 |
| 1 Thread | 31 / 0 | 31 / 0 |
| 2 Threads | 31 / 0 | 31 / 0 |
| 4 Threads | 31 / 0 | 31 / 0 |
| 6 Threads | 31 / 0 | 31 / 0 |

Der Kugelfall endet in allen Ausführungen bei `dba8cf55d2eee0b0` für Scalar und `56158ea3a33131c3` für SIMD. Die Matrix lädt und hasht die ausgeführten WASM-Bytes im Worker.

Die zehn neuen Matrixläufe je 31 Fälle liefern insgesamt 300 vollständige, neu gebundene Aufzeichnungen in `cases[].recording`. Jede enthält Eingaben, Arbeitsgrenzen, Endschritt, bestätigten Endhash, gelesene Welt- und Stoffversion, tatsächliche Threadzahl sowie die SHA-256 der geladenen Datei. Die Eingaben wurden gegen ihre Ursprungsaufzeichnung geprüft. Bei 22 älteren Archivfolgen hat der Scalar-Nachlauf bereits in E8 einen anderen Hash als die archivierte SIMD-Aufzeichnung. Die Zuordnung von Archiv- und E8-Hash ist im Abgleich einzeln dokumentiert.

**PASS** für den Starttest im sichtbaren Chrome. Er prüfte seriellen Start, vier Threads, Fallback bei unterbrochenem Download, Eichlauf, Cache-Treffer und Neu-Eichlauf bei geänderten WASM-Bytes. Der Eichlauf auf diesem Rechner wählte sechs Threads. Der Produkt-Preview lieferte `application/wasm` und `Document-Isolation-Policy: isolate-and-credentialless` und startete den Pool mit sechs Threads. [Startbelege](rohdaten/e8-smoke/)

## C · Stadtblock S01

**PASS.** Die 70 Läufe im sichtbaren Chrome 158.0.8127.37 auf der Radeon RX 7900 XTX stimmten bei Zellbilanz, Eingriffen und Prüfsummen mit 3.3 überein. Pro Tabellenzeile, SIMD-Art und Prüfzeitpunkt gelten dieselben Werte für seriell und für 1, 2, 4 und 6 tatsächlich gestartete Threads. Die Rohdaten führen die geladene WASM-SHA je Lauf. [Abgleich aller 70 Läufe](rohdaten/stadt-abgleich.json) · [Laufdaten](rohdaten/stadt/)

| Fall | Direkt entfernt, Scalar / SIMD | Durch Standregel gelöst | Scalar, fester Schritt | Scalar, Ende | SIMD, fester Schritt | SIMD, Ende |
|---|---:|---:|---|---|---|---|
| Ruhe | 0 / 0 | 0 | `6f76970cfcf45fd7` | `6f76970cfcf45fd7` | `6f76970cfcf45fd7` | `6f76970cfcf45fd7` |
| F1 | 612 / 612 | 0 | `722bea622a69ad52` | `722bea622a69ad52` | `d0c961354dbcf915` | `d0c961354dbcf915` |
| F2 | 890 / 890 | 0 | `ef2ee1c1780589d3` | `ef2ee1c1780589d3` | `238ce9d3f02f427d` | `238ce9d3f02f427d` |
| F3 | 776 / 776 | 0 | `d8c1f8636aacff8b` | `d8c1f8636aacff8b` | `6af1eb1b0efea21e` | `6af1eb1b0efea21e` |
| F4 | 1.738 / 1.730 | 83.347 | `3f1b36bed6646145` | `ee13dc00ec2d9393` | `8307ca3ec731013b` | `e3f714c2ae4ca55e` |
| F5 | 5.241 / 5.328 | 0 | `7ea76e537be85044` | `7ea76e537be85044` | `b20be0270e06ac0a` | `b20be0270e06ac0a` |
| F6 | 1.219 / 1.219 | 0 | `cc045e7ce39f5092` | `cc045e7ce39f5092` | `f8071bb6f70b1244` | `f8071bb6f70b1244` |

### Viadukt F4 mit SIMD

**PASS.** Jede Wiederholung schritt bis 1.111 und bestätigte beide F4-SIMD-Prüfsummen aus der Tabelle. „Schlechteste Sekunde“ ist die höchste Summe der Kernzeit über 60 aufeinanderfolgende Simulationsschritte. Die Spalte `physicsStepMs` enthält auch die Arbeit des Physik-Wrappers. In den 40 Hostmessungen lag die CPU-Hintergrundlast bei 9,5–19,5 % mit einem Median von 11,6 %. [Einzelschritte, Teilzeiten, fünf Bilder je Lauf](rohdaten/viadukt/F4/) · [Hostlast](rohdaten/viadukt-host/host.jsonl)

| Threads | Lauf | Rapier p95 (ms) | `physicsStepMs` p95 (ms) | Kern p95 (ms) | Schlechteste Sekunde (Kern-ms, Schritte) | Schritte > 16,7 ms | GPU p95 (ms) |
|---:|---:|---:|---:|---:|---|---:|---:|
| 0 | 1 | 5,79 | 5,92 | 7,37 | 412,81 (153–212) | 0 | 2,59 |
| 0 | 2 | 5,68 | 5,79 | 7,22 | 424,77 (151–210) | 0 | 2,57 |
| 0 | 3 | 5,58 | 5,67 | 7,20 | 412,08 (47–106) | 2 | 2,64 |
| 6 | 1 | 1,88 | 1,99 | 4,22 | 381,96 (31–90) | 2 | 2,59 |
| 6 | 2 | 1,76 | 1,85 | 3,93 | 393,90 (31–90) | 3 | 2,67 |
| 6 | 3 | 1,75 | 1,86 | 3,81 | 365,85 (31–90) | 1 | 2,62 |

Der Median der drei Rapier-p95 sank von 5,68 auf 1,76 ms. In der jeweils langsamsten Sekunde betrug die mittlere Kernzeit pro Schritt 6,87–7,08 ms seriell und 6,10–6,57 ms mit sechs Threads. Einzelne Schritte überschritten das Budget. Das geschah in zwei seriellen und sechs parallelen Schritten über jeweils drei Läufe.

**PASS** im zusätzlichen Lauf mit normalem 60-Hz-Worker und sechs SIMD-Threads. Der Lauf setzte die F4-Kugel an Schritt 30 und bestätigte bei Schritt 900 den erwarteten Hash `8307ca3ec731013b` und die Zellbilanz. Von 15 vollständigen Messsekunden erreichte die erste 58 Schritte, die übrigen 14 je 60. Der sichtbare Renderer lieferte 463 GPU-Zeitstempel. Das Bild nach dem Eingriff zeigt den Trümmerbereich, die übrigen Testobjekte und ihre Schatten. [Rohdaten](rohdaten/viadukt/F4/live-60hz.json) · [Startbild](rohdaten/viadukt/F4/live-60hz-start.png) · [Bild nach dem Eingriff](rohdaten/viadukt/F4/live-60hz-nach-120.png) · [Endbild](rohdaten/viadukt/F4/live-60hz-ende.png)

## D · Gegenprüfung auf der RX 7900 XTX

| Prüfung | Ergebnis | Vergleich zu 3.3 |
|---|---|---|
| Lagune, `lagoon-comparison.mjs` | **PASS**, 12 Ansichten, je 100 GPU-Messwerte | Alle sechs 1080p-Farbbilder und Masken pixelgleich. Die GPU-p95 änderte sich um höchstens 0,033 ms je Ansicht. |
| Lagune, `lagune-produkt-ruhe.spec.ts` | **PASS**, normaler Produkt-RAF und fester Wasserzeitpunkt | Der Kugelklick entfernte 4.935 Zellen. Der kontrollierte Lauf zeichnete 47 Bilder bei festem Wasserzeitpunkt. |
| Wüste, `wueste.spec.ts` | **PASS**, 10 Fälle | Alle sechs Masken und die Q2-Ruhepose pixelgleich. Der Mausklick traf `(213, 41, 180)`, entfernte 6.213 Zellen und änderte im Prüfausschnitt 1.455 Pixel. |
| Sprengplatz, `sprengplatz.spec.ts` | **PASS**, Kugel, Granate, wiederholte Kugeln, unberührt | Alle vier frischen Worker bestätigten den Hash der jeweiligen Aufzeichnung. Granate und unberührter Lauf ergaben erneut 6.156 und 0 geänderte Pixel. |
| Licht, `light-stability.spec.ts` | **PASS**, Haus, Sprengplatz, flacher Fernblick | Jede der drei Einstellungen ergab `[0, 0, 0, 0]` geänderte Pixel zwischen aufeinanderfolgenden Bildern. |
| E8-Thread-Nachtrag | **PASS**, 372 Prüfsummenläufe | 0 Abweichungen. Die vollständige Matrix steht in Abschnitt B. |

[Lagune, Bild- und Zeitabgleich](rohdaten/lagune-bild-und-zeit.json) · [Lagune, Rohdaten](rohdaten/lagune/) · [Lagune, Produkt-RAF](rohdaten/lagune-produkt/) · [Wüstenabgleich](rohdaten/wueste-abgleich.json) · [Wüste, Rohdaten](rohdaten/wueste/) · [Sprengplatz und Licht, Abgleich](rohdaten/sprengplatz-abgleich.json) · [Sprengplatz und Licht, Rohdaten](rohdaten/sprengplatz/)

Vier erste Wüstenfarbbilder wichen um 37, 8, 28 und 34 Pixel von der 3.3-Messung ab. Der Test greift das erste verfügbare Bild ohne feste Simulationsschrittnummer ab. In 3.3 trat dieselbe Art von Abweichung bereits beim unveränderten Kontrollbuild auf. Die Masken und der Vergleich nach nachgewiesener Kernruhe bestätigen die geprüften stationären Bilder. Die GPU-Zeiten der Wüste schwankten je Auflösung und Qualitätsstufe in beide Richtungen. [Vergleich in 3.3](../phase-3/3.3/ERGEBNIS.md#gegenprüfung-der-bestehenden-routen)

Im normalen Kugellauf änderten sich 6.677 Pixel gegenüber 6.681 in 3.3. Beide Klicks trafen `(112, 51, 80)`. Die Eingriffe lagen bei Schritt 81 und 75. Für die Gegenprobe setzte der Produkt-Worker die Kugel in allen drei Kernen an Schritt 75 mit Radius 14 und Impuls 2. Er hielt die Simulation an den Aufnahmezeitpunkten an. Der alte serielle SIMD-Kern aus 3.3, der neue serielle SIMD-Kern und der neue SIMD-Kern mit sechs Threads entfernten je 4.992 Zellen und erreichten in Schritt 210 den aufgezeichneten Hash `f9a76e6cebd2e86c`. Bei den Schritten 74, 105, 165 und 210 waren je 2.073.600 Bildpixel über die drei Ausführungen identisch. [Kugel-Gegenprobe mit Hashes und Bildern](rohdaten/sprengplatz-kugel-kontrolle/abgleich.json)

## E · Vollständige Unit-Suite

Für beide Commits liefen `npm run build` und danach `npm run test -- --maxWorkers=4 --reporter=json --outputFile <Datei>` nacheinander im selben Browser-Arbeitsordner mit demselben installierten Abhängigkeitsbaum. Beide Builds bestanden. Die Unit-Suiten hatten jeweils Exitcode 1. Nach der Basisprüfung wurde der Integrationsstand wieder gebaut. [Vitest-JSON und Buildprotokolle](rohdaten/unit/) · [Fehlerabgleich nach Datei und Testname](rohdaten/unit-abgleich.json)

| Prüfstand | Testdateien | Bestanden | Fehlgeschlagen | Übersprungen | Abbruch beim Dateistart |
|---|---:|---:|---:|---:|---:|
| Basis `aa1893ca` | 329 | 3.451 | 51 | 24 | 1 |
| Integration `5eb0d807` | 331 | 3.457 | 51 | 24 | 1 |

| Vergleich | Fehlgeschlagene Tests | Abbruch beim Dateistart |
|---|---:|---:|
| Rot auf beiden | 51 | 1 |
| Rot nur auf der Integration | 0 | 0 |
| Rot nur auf der Basis | 0 | 0 |

Die Fehler stimmen nach Datei, Testname und erster Meldungszeile überein. Alle sechs zusätzlichen Tests der Integration bestanden. Drei prüfen die Kernwahl, drei den Stadtmesher. Die Gegenprüfung ergab keinen Anlass für eine Änderung an den bestehenden HVP- und Tragwerkstests.

| Gemeinsame rote Testdatei unter `tests/unit/` | Anzahl | Auslöser |
|---|---:|---|
| `hvp-body-mesh-worker.test.ts` | 2 | Der öffentliche Worker liefert nach Abschluss der Mesh-Arbeit keinen angeforderten Checkpoint. |
| `hvp-body-plan-owner.test.ts` | 3 | Der öffentliche Save/Restore-Pfad liefert keinen Checkpoint und keinen vorbereiteten Restore-Zustand. |
| `hvp-bootstrap.test.ts` | 17 | 14 Fälle laufen in die öffentliche Save-Sperre. Drei weitere erwarten eine zusätzliche Projektion beim ersten Frame, den Save-Zustand `Saving` oder Gleichheit von Gesamt- und Gameplay-Speicher nach C2B-Rollback. Beobachtet wurden weiterhin eine Projektion, `Rejected` und eine Differenz von 524.288 Byte. |
| `hvp-chunk-physics-worker.test.ts` | 1 | Der gesperrte Checkpoint fehlt, daher scheitert der Zugriff auf `collisionDigest`. |
| `hvp-game-save.test.ts` | Dateistart | Die öffentliche Save-Sperre wirft bereits beim Aufbau der Suite. |
| `hvp-physics-worker-body-clock.test.ts` | 2 | Die Restore-Diagnosen kommen ohne öffentlichen Checkpoint nicht zur Vorbereitung. |
| `hvp-physics-worker-clock.test.ts` | 1 | Der Terrain-Timing-Fall erhält keinen Checkpoint für den Restore. |
| `hvp-residency-session.test.ts` | 3 | Die öffentliche Save-Sperre blockiert die Residency-Checkpoints. |
| `hvp-world-replacement.test.ts` | 3 | Die öffentliche Save-Sperre blockiert den Ausgangs-Checkpoint für den Weltenwechsel. |
| `hvp-world-save.test.ts` | 6 | Die öffentliche Save-Sperre blockiert die Erzeugung der Checkpoints. |
| `hvpChunkWorldLayout.test.ts` | 2 | Die öffentliche Save-Sperre blockiert den Nachweis für die gespeicherten Chunk-Layouts. |
| `hvpColdWorkerAncestor.test.ts` | 6 | Die öffentliche Save-Sperre blockiert die Checkpoints für den Cold-Worker. |
| `hvpCutProductBinding.test.ts` | 2 | Die Pfadprüfung in `hvpCutRtReport.ts:111` verlangt Dateien unter `C:/IFI_SourceCode`. Der gemeinsam verwendete Checkout liegt auf `E:/DEV`. |
| `hvpCutRtReport.test.ts` | 1 | Das fest codierte Elternverzeichnis für die temporäre Runner-Fixture fehlt. |
| `phy01-source-binding.test.ts` | 1 | Die Lizenzdatei hat durch den Windows-Checkout CRLF statt LF. Der Hash über 71 Quellen stimmt exakt mit dem Soll überein, sobald in der Vergleichsrechnung die Lizenzbytes aus Git verwendet werden. [Hashbeleg](rohdaten/unit-r05-quellbindung.json) |
| `structuralPgTragwerkF7.test.ts` | 1 | Der historische Defektbeleg erwartet ein effektives Trägheitsmoment von rund 2,722. Der Reader liefert rund 0,1205. |

## F · Paketgrenzen

Der Git-Vergleich zu `de558e3b` bestätigt identische Quelldateien für den Partikelrenderer, die Stadtstoffe, die Standregel und die Arbeitsgrenzen. Die Rapier-Dateien entsprechen `22d77087`. Die Viaduktmessung dokumentiert den übernommenen E8-Patch.
