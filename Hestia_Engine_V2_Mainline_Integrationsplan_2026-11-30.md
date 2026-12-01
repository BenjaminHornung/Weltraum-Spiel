# Hestia Engine V2: sicherer Weg in den Hauptzweig

## Empfehlung in fünf Sätzen

Ich empfehle, Engine V2 in einem neuen `engine/`-Workspace und einer ausdrücklich aktivierten Browserroute `/?engineV2=1` von einem frisch gepinnten `main` aus aufzunehmen.
Die Übernahme sollte über fünf kleine, nacheinander geprüfte Pull Requests für Status und Vertrag, Rust-Kern, Routenabgrenzung, WebGPU-Integration sowie Abnahme und Dokumentation erfolgen.
Bestehende Hestia-Branches bleiben zunächst mit ihren exakten Commit- und Inhaltsständen erhalten und liefern gezielt ausgewählte Quellen, Tests und Erkenntnisse.
Vor jedem Merge müssen die bisherigen Browserprüfungen sowie die jeweils neu eingeführten Rust-, WASM- und Playwright-Prüfungen am aktuellen Kandidaten bestehen.
Die neue Route wird als technische Engine-Erprobung ohne Gameplay geführt, während `/`, Surface Lab, HVP und die bisherigen Speicherstände ihre bisherigen Verträge behalten.

## 0. Auftrag, Prüfstand und Kennzeichnung

**Stand dieser Untersuchung: 30. November 2026.** Untersucht wurde das öffentliche Repository `BenjaminHornung/Weltraum-Spiel` ausschließlich lesend. Es wurden keine Repository-Dateien, Branches, Tags, Pull Requests, Kommentare, Einstellungen oder Workflows geändert oder gestartet.

| Grundlage | Tatsächlich verwendeter Stand |
| --- | --- |
| Hauptzweig | `e40592c113b72a8dc93725187f92cf948e07f44d`, Commit vom 9. Oktober 2026 |
| Angegebener Arbeitsbranch | `codex/hestia-cut-publication-followup-2026-11-22` bei `660fa69fab70dfa9cdde0d306da73e520a20e63e` |
| Branchinventar | Alle 132 Branches über zwei API-Seiten mit 100 und 32 Einträgen |
| Vertiefte Branchprüfung | 21 ausgewählte Branches gegen `main` sowie Vergleiche zwischen den relevanten Entwicklungslinien |
| Neuer Rust-Kern | Nicht im angegebenen Root-Verzeichnis vorhanden; keine ZIP mit dem neuen Kern in diesem Auftrag verfügbar |
| Ausgeführte Laufzeittests | Keine; dies ist ein quellenbasierter Integrationsplan, kein bestandener Build- oder Performance-Nachweis |

**Kennzeichnung im Bericht:**

- **Belegt:** Direkt aus den angegebenen Repository-Dateien, Git-Metadaten oder verlinkter Primärdokumentation gelesen.
- **Nutzerangabe:** Technischer Stand oder Messwert aus dem Auftrag, hier nicht erneut gemessen.
- **Vorschlag:** Empfohlener zukünftiger Aufbau oder Abnahmewert.
- **Schätzung:** Rechenmodell mit ausdrücklich genannten Annahmen.

Die Rust-Version, `Cargo.lock`, konkrete Crate-Struktur, Export-ABI, WASM-Größe und tatsächlichen Speicherlayouts des neuen Kerns konnten nicht geprüft werden. Die Angaben Rapier 0.36, Parry 0.31, 60 Hz, 0,125-m-Zellen, 16³-Blöcke, Rückführung ruhender Trümmer und WebGPU sind deshalb **Nutzerangaben**. Auch die etwa 270 gleichzeitig bewegten Fragmente und 1 bis 3,5 ms Lichtkosten werden nicht zu neu bestätigten Benchmarks erklärt.

Große GitHub-Vergleiche lieferten genau 300 Dateien. Diese Listen werden hier ausdrücklich nicht als vollständige Diffs verwendet. Ein rekursiver Abruf des gesamten Followup-Trees war nicht erfolgreich; die Prüfung stützt sich auf gezielte Dateien, Verzeichnislisten, schmale vollständige Vergleiche und Commit-Metadaten. Die vollständige Branchliste ist davon nicht betroffen.

## 1. Was der Repository-Stand tatsächlich verlangt

### 1.1 Die Statusdatei ist älter als der Hauptzweig

**Belegt:** `main` steht auf dem genannten Oktober-Commit. `docs/current-mainline-state.md` nennt dagegen weiterhin den 6. September und `15f3550bd604856b25d40a7ac700ec4d5106b89e` als Statusbasis. Auf dem ausgewählten Followup-Branch hat diese Datei denselben Blob wie auf `main`. `AGENTS.md` ist ebenfalls unverändert. [R1] [R2] [R3]

Das ist ein inhaltliches Problem: `src/main.ts` auf dem tatsächlichen `main` enthält bereits drei Startwege:

| Auswahl | Verhalten auf dem geprüften `main` |
| --- | --- |
| `?surfaceLab=1` | Surface Lab |
| `?hestiaPrototype=1` ohne aktiviertes Surface Lab | Hestia-Prototyp, kurz HVP |
| Beide aktiv | Surface Lab hat Vorrang |
| Keine dieser Auswahlen | Bisheriger Flugpfad |
| `?testBridge=1` auf dem Flugpfad | Expliziter TestBridge-Import |

Die September-Statusdatei beschreibt den HVP-Startweg noch nicht. Ein bloßes Aktualisieren ihres Datums wäre daher falsch. Die erste Änderung muss den tatsächlichen Code, die jeweiligen technischen Routen und den belegten Funktionsumfang neu erfassen. [R4]

### 1.2 Es gibt klare Regeln, aber ihre technische Durchsetzung fehlt derzeit

**Belegt:** `AGENTS.md` fordert kleine, überprüfbare Änderungen, eigene Datenverträge für Voxel-/Surface-Arbeit, getrennte Zustandsautorität und Evidence. `CONTRIBUTING.md` verlangt PRs gegen `main` und beschreibt die normale **Squash-and-merge-Aktion des Owners** als letzten Mergeschritt. Ein zusätzlicher SHA-Freigabekommentar ist ausdrücklich nicht erforderlich. [R3] [R5]

**Belegt:** Der Branch-Endpunkt meldet für `main` `protected=false` und keine aktiv erzwungenen Statuskontexte; die abgefragten Repository-Regelsätze einschließlich übergeordneter Regeln sind leer. Damit ist die Aussage „steht in CONTRIBUTING“ nicht gleichbedeutend mit „GitHub verhindert einen ungeprüften Merge“. [R6]

**Vorschlag:** Vor dem ersten Code-Merge die bereits dokumentierte PR-Pflicht, Prüfung des aktuellen Kandidaten und Gesprächsauflösung tatsächlich durch Branchschutz oder einen Regelsatz absichern. Die Einstellung wird in diesem Auftrag nicht geändert. Neue Prüfnamen erst als verpflichtend eintragen, wenn sie einmal wirklich veröffentlicht wurden; Statusquelle und tatsächlichen Jobnamen abgleichen. Die vorhandenen Regeln nicht zur Beschleunigung abschalten. [S3] [S4]

### 1.3 Branchabstände: keine automatische Merge-Reihenfolge

In der folgenden Tabelle bedeutet „vor“ ausschließlich auf dem Branch vorhandene Commits und „zurück“ ausschließlich auf `main` vorhandene Commits. Es sind keine Zahlen fehlender Funktionen. Jeder Vergleich ist auf vollständige Commit-IDs festgelegt.

| Branch | Gepinnter Head | Vor | Zurück | Beleg |
| --- | --- | ---: | ---: | --- |
| `codex/hestia-a0-core-r2-2026-11-22` | `1e29cef8` | 16 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...1e29cef8f8239b5867ef7d9ac72a181e5fd295f0) |
| `codex/hestia-cut-b-first-slice-2026-11-22` | `cfa7cf7d` | 18 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...cfa7cf7d35e13c7321bf3c819f4826e3dc62c003) |
| `codex/hestia-cut-live-integration-2026-11-22` | `78a7ce6c` | 23 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...78a7ce6c7ded01049c5c9925c31615f6a0461d24) |
| `codex/hestia-cut-publication-followup-2026-11-22` | `660fa69f` | 64 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...660fa69fab70dfa9cdde0d306da73e520a20e63e) |
| `codex/hestia-moving-fragment-r2-2026-11-22` | `1970ff95` | 80 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...1970ff9524d1ae019d7574f5246ee6d0ff9ab4ba) |
| `codex/hestia-p1-bvh-candidate-2026-11-22` | `6a75af43` | 62 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...6a75af4357f61839c7838e2fbbd40a547c12befe) |
| `experiment/browser-hestia-voxel-runtime-v2-spike-v1` | `b9ba0e14` | 1 | 51 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...b9ba0e14d897ca2392013c456bd1b88b58934381) |
| `experiment/browser-hestia-voxel-v2-coast-lush-visual-parity-v1` | `d8809e64` | 2 | 51 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...d8809e647ee9ac64f41b318be90a2b87702d6cae) |
| `feature/hestia-core-review-2026-10-22` | `1aab9939` | 11 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...1aab99397435104b54258e6ef3d5663d704e3a27) |
| `feature/hestia-destruction-program-2026-10-07` | `17b1db42` | 9 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...17b1db4201a28e7b607c30707bdc2b75e3484a10) |
| `feature/hestia-fp06-review-continuation-2026-10-15` | `c84252c4` | 44 | 0 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...c84252c404d716e9cca5fa6d537394c629b5a37b) |
| `feature/hestia-other-pc-handoff-2026-10-13` | `6ac0f619` | 10 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...6ac0f61947c5a6aa3e5b156831542d8188c75c0a) |
| `feature/hestia-rd-2026-10-02` | `16a5d29a` | 43 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...16a5d29a5cddea372abae139da618aa000a058be) |
| `feature/hestia-rd-followup-ebb913d` | `04902cef` | 46 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...04902cef0b3b7129a6069bf945f39f22e414b6f9) |
| `feature/resume-hestia-rd-2026-10-05` | `ebb913d1` | 44 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...ebb913d133f4109a8898e70e9b0889edcc2d7662) |
| `feature/resume-hvp-cut-v3-2026-10-05` | `aa2eabd9` | 7 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...aa2eabd918e03c475a489b412cd18e05f781a0f9) |
| `integration/hestia-fp06-v2-2026-10-10` | `07c7587b` | 1 | 0 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...07c7587b1a646b6a460025fe5b98c4ef6ac43182) |
| `codex/hestia-fp06-w00-2026-10-11` | `67a86001` | 147 | 0 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...67a860016aae808c3244e243396282f7f7f2632d) |
| `codex/hestia-fp06-play-candidate-2026-10-12` | `7ee85b0e` | 43 | 0 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...7ee85b0e0e3dedc5a41c3ccf98b3fe92b64f846e) |
| `feature/hvp-cut-rt-p00` | `f2ee73cf` | 2 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...f2ee73cfbfa80b6c09d540c784d3ad426ae83a04) |
| `feature/hvp-cut-rt-v3-completion-2026-09-23` | `0bfd1e67` | 6 | 3 | [Vergleich](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/e40592c113b72a8dc93725187f92cf948e07f44d...0bfd1e67117d0dd6184e592e9a2a1b8b9f58241a) |

Die sechs November-Core-Branches teilen mit `main` den Vorfahren `9341fb906383515057e659a99e16a381632f2bea`. Der schmale Vergleich dieses Vorfahren mit `main` umfasst nur zwei hinzugefügte Konzeptdateien unter `docs/spielkonzept/`; die drei zusätzlichen Commits schließen einen Merge-Commit ein. Die Angabe „drei Commits zurück“ beweist hier also keine drei fehlenden Runtime-Pakete. [R7]

**Besonders wichtig ist die Trennung von Abstammung und Inhalt:**

1. A0 → Cut-B → Cut-live ist eine echte Vorfahrenkette.
2. Cut-live ist kein direkter Vorfahr des ausgewählten Publication-followup.
3. Dennoch besitzen Cut-live `78a7ce6c…` und der Followup-Vorfahr `7611881c…` denselben vollständigen Git-Tree `c5b3697961ca0c5036acf6005bea4c3950f4ef09`.
4. Damit ist der damalige Cut-live-Dateistand im Followup-Verlauf vollständig erhalten, obwohl die Commits neu aufgeteilt wurden.
5. Das beweist weder eine bestandene Abnahme noch, dass spätere Followup-Änderungen jeden früheren Inhalt unverändert lassen. [R8]

Nach dem gemeinsamen Core `b9fef65a7dc4f08c24da6183af9a7982ff6f5607` liegen drei getrennte Weiterführungen vor:

| Endstand | Zusätzliche Commits | Geprüfter schmaler Diff | Einordnung |
| --- | ---: | --- | --- |
| Publication-followup | 3 | 8 Dokumentations-/Evidence-Dateien | Nachweise und Einordnung des eingefrorenen Core |
| P1-BVH-Kandidat | 1 | 6 Dateien unter `tests/performance` | Isolierter Kandidat, keine automatische Änderung der produktiven R05-WASM |
| Moving-fragment R2 | 19 | 43 Dateien, darunter 23 Runtime-Quelldateien | Eigenständige Recut-, Identitäts-, Veröffentlichungs- und Speicherarbeit |

**Folgerung:** Publication-followup ist ein brauchbarer Referenzstand, aber kein Sammelbranch, der jede neuere Hestia-Arbeit enthält. Moving-fragment darf nicht als „bereits erledigt“ gelöscht werden. [R9] [R10]

Die alten Branches mit `voxel-runtime-v2` im Namen enthalten ein anderes, älteres TypeScript-System unter `src/voxel-v2`. Sie sind nicht der angekündigte neue Rust-Kern. Ebenso sind FP06-W00, FP06-Review und R&D-Followup getrennte Linien. [R11]

### 1.4 Die bestehende CI beweist noch keine Engine-V2-Integration

**Belegt:**

- `Browser Mainline CI` läuft für PRs und Pushes auf `main` ohne Pfadfilter. Eine Änderung unter `engine/**` würde den Workflow auslösen, aber seine heutigen Schritte kompilieren keinen Rust-Kern.
- Die Browser-Vorprüfung verlangt WebGL, nicht WebGPU.
- Playwright startet `npm run dev` auf Port 5173; ein vorheriger erfolgreicher `npm run build` macht daraus keinen Test des gebauten `dist`.
- Die CI ordnet alle `tests/e2e/**/*.spec.ts` exakt einer von drei Gruppen zu: derzeit 26 Core-, 11 Live- und 4 UI-Specs.
- Diese Inventarprüfung steht als Inline-Node-Programm im Workflow. Die Gruppenscripts dürfen nur `playwright test` und explizite Spec-Pfade enthalten.
- Evidence-JSON wird dort nur auf oberster Ebene des Evidence-Verzeichnisses syntaktisch geprüft. Das ist weder ein rekursiver Nachweis noch eine Schema- oder Buildidentitätsprüfung. [R12] [R13] [R14]

Daraus folgen konkrete Ergänzungen in Abschnitt 5. Ein unverändert grüner Alt-Workflow allein reicht nicht aus.

## 2. Vergleich der Integrationsoptionen

| Option | Vorteil | Hauptproblem im vorhandenen Repository | Urteil |
| --- | --- | --- | --- |
| Alle Hestia-Branches nacheinander zusammenführen | Sehr viel Historie wird erreichbar | Überlappende oder neu aufgeteilte Änderungen, separate FP06-/R&D-Linien, große fremde Vertrags- und Buildänderungen; der neue Rust-Kern fehlt trotzdem | Nicht wählen |
| Publication-followup vollständig auf `main` bringen und darauf V2 aufbauen | Viele alte Hestia-Erkenntnisse liegen nahe beieinander | 64 eigene Commits, erheblicher Altumfang, R05-/Vendor-/Buildkopplung; Moving-fragment und P1 bleiben separat | Nur sinnvoll, wenn ausdrücklich die alte HVP-Laufzeit integriert werden soll |
| Viele alte Commits einzeln per Cherry-pick übernehmen | Herkunft bleibt bei sauberer Auswahl nachvollziehbar | Versteckte Abhängigkeiten, geänderte Historie und inkompatible TS-/Rust-Autorität; viele Picks ergeben wieder einen Großimport | Nur für kleine nachgewiesene Voraussetzungen |
| **Frischer Branch ab `main`, neuer Engine-Workspace, isolierte Route, gezielte Übernahmen** | Kleiner prüfbarer Änderungsumfang; alte Flugroute und neue Engine separat messbar; Rücknahme einzelner Schritte möglich | Benötigt einen expliziten Adapter, Buildvertrag und eigene Browserprüfungen | **Empfehlung** |
| Neue Engine zunächst in eigenem Repository oder Submodul | Sehr starke organisatorische Trennung | Zweite CI, Versionsabstimmung, komplexere Browser-Builds und zusätzliche Publikationsgrenze | Für diesen gemeinsamen Kern und Browserauftrag derzeit unnötig |

**Vorschlag:** Alte Arbeit nach ihrer Funktion übernehmen: etwa ein Regressionstest, eine deterministische Fixture oder das Muster eines leichten Routenstarters. Keine komplette alte Physik- oder Speicherpipeline nur deshalb importieren, weil dort bereits eine passende Bezeichnung vorkommt.

`git cherry-pick -x` kann bei geeigneten einzelnen Commits die Herkunft festhalten. Bei manueller Übertragung von Teiländerungen zusätzlich ursprünglichen Commit, Quellpfade, übernommene Vertragsidee und bewusst ausgelassene Teile dokumentieren. Ein sauber angewandter Patch ersetzt den Funktionstest nicht. [S1]

## 3. Konkreter Aufbau für eure Randbedingungen

Alle neuen Pfade und Schnittstellen dieses Abschnitts sind **Vorschläge**. Nach Eingang der tatsächlichen Quellen wird das Mapping geprüft; es ist keine Behauptung über einen bereits vorhandenen Rust-Aufbau.

### 3.1 Zuständigkeiten und Dateipfade

| Pfad | Aufgabe |
| --- | --- |
| `engine/Cargo.toml`, `engine/Cargo.lock` | Eigener Rust-Workspace mit reproduzierbar gebundenen Abhängigkeiten |
| `engine/rust-toolchain.toml` | Erfolgreich geprüfte konkrete Rust-Version, WASM-Ziel und benötigte Werkzeuge |
| `engine/hestia-core/` | Welt, Zerstörung, Rapier/Parry, feste Ticks und Zustandsübergänge; ohne Browser-DOM |
| `engine/hestia-wasm/` | Dünner WASM-Adapter, sofern der gelieferte Kern noch keinen sauberen Exportadapter besitzt |
| `engine/tests/fixtures/` | Kleine reproduzierbare Szenen und Befehlsfolgen samt Erwartungswerten |
| `engine/AGENTS.md`, `engine/README.md` | Zustandsautorität, unterstützte Ziele, Build, Tests und Grenzen des neuen Kerns |
| `apps/weltraum-browser/src/bootstrap/routeSelection.ts` | Leichte, nebenwirkungsfreie Routenauswahl |
| `apps/weltraum-browser/src/bootstrap/flightBootstrap.ts` | Ausgelagerter bisheriger Flugstart, ohne fachliche Verhaltensänderung |
| `apps/weltraum-browser/src/engine-v2/` | Neuer Routenstart, Client, Module-Worker, Protokolladapter, WebGPU-Anbindung und eigene UI |
| `apps/weltraum-browser/src/engine-v2/generated/` | Kontrolliert erzeugte WASM-Datei, JavaScript-Glue und Buildmanifest; keine zweite handgepflegte Quellkopie |
| `apps/weltraum-browser/scripts/build-engine-v2.mjs` | Ein Buildweg für Entwicklung, CI und Produktion; prüft Werkzeuge und erzeugte Artefakte |
| `apps/weltraum-browser/playwright.engine-v2.config.ts` | Eigene Browserkonfiguration für den fertigen Build |
| `apps/weltraum-browser/tests/e2e-engine-v2/` | Engine-spezifische Browserprüfungen mit eigener vollständiger Inventarprüfung |
| `docs/hestia/engine-v2/` | Entscheidungsdokument, Übernahmemanifest, Integrationsplan, Branchregister und Testberichte |

`engine/hestia-core` bleibt der gemeinsame native und WASM-Kern. Ein nativer Fenstermanager, nativer Renderer oder Installer ist keine Voraussetzung dieses Imports. Falls der gelieferte Renderer bereits in Rust mit wgpu geschrieben ist, bleibt er ein abgeleiteter Präsentationsadapter; er wird nicht aus Prinzip in TypeScript neu implementiert.

**Buildentscheidung:** Neue generierte Artefakte innerhalb der Browseranwendung bereitstellen und von Vite als Assets aufnehmen lassen. Im Followup gibt es eine zusätzliche Dateigrenzenprüfung, die absolute Imports von außerhalb der App ablehnt. Diese Followup-Buildkonfiguration wird nicht pauschal auf `main` übertragen; app-interne Ausgaben halten auch spätere Integrationen überschaubar. [R15]

Die bestehende JavaScript-Abhängigkeit `@dimforge/rapier3d-compat` auf `main` steht auf 0.12.0. Der angekündigte Rust-Kern mit Rapier 0.36 ist eine separate Integration. Beim V2-Import wird die alte JS-Physik nicht nebenbei aktualisiert oder still ersetzt. Änderungen an `package.json` betreffen notwendige neue Scripts; ein Lockfile-Update braucht weiterhin einen konkreten technischen Grund. [R13]

### 3.2 Routenauswahl, DOM und Lebensdauer

**Vorschlag:** Zunächst vollständige Seitennavigation zwischen technischen Routen verwenden. Der normale Flugstart hat heute keinen vollständigen gemeinsamen Dispose-Vertrag; ein nahtloses Umschalten im selben Dokument würde einen zusätzlichen Umbau verlangen. HVP besitzt bereits eigene Dispose-Prüfungen, deren Szenarien als Vorlage dienen können. [R4] [R16]

| URL-Auswahl | Vorgeschlagenes Ergebnis |
| --- | --- |
| `/` | Flugpfad, kein V2-Worker, keine V2-WASM-Anforderung, kein V2-GPU-Gerät, keine TestBridge |
| `/?surfaceLab=1` | Unverändertes Surface Lab |
| `/?hestiaPrototype=1` | Unveränderter HVP-Vertrag |
| `/?surfaceLab=1&hestiaPrototype=1` | Bisheriger Vorrang des Surface Lab bleibt bestehen |
| `/?engineV2=1` | Genau ein V2-Start |
| `/?engineV2=1&testBridge=1` | V2 mit ausdrücklich freigeschaltetem Testadapter |
| `?engineV2=0`, `?engineV2=true`, `?engineV2=01` oder leerer Wert | V2 bleibt aus; bestehende Routenauswahl entscheidet |
| Mehrere `engineV2`-Parameter | Sichtbarer Fehler `invalid-route-query`, kein Start |
| `engineV2=1` zusammen mit aktivem Surface Lab oder HVP | Sichtbarer Fehler `route-conflict`, kein doppelter Start |

Die bestehenden Parser aktivieren Surface Lab beziehungsweise HVP bereits nur bei genau einem exakten Wert `1`; doppelte Werte aktivieren die betreffende Route nicht. Dieses Verhalten wird unverändert übernommen und durch Tests festgehalten. Eine allgemeine Query-Bereinigung wäre ein gesonderter Schritt. [R4]

Ein lazy Import reicht für die sichtbare Trennung nicht: `index.html` enthält bereits Flug-HUD und Canvas, `main.ts` lädt globales `style.css`. Die V2-Route erhält daher einen eigenen Host `#engine-v2-root` und einen eigenen Canvas. Beim V2-Start wird ausschließlich für diese Route der vorhandene Flug-DOM aus `#app` entfernt oder vollständig deaktiviert; V2-CSS wird auf den eigenen Host begrenzt. Die Rückkehr nach `/` lädt die Seite vollständig neu. Unsichtbare Flight-Overlays dürfen keine Eingaben abfangen. [R17]

Die eigentliche V2-Initialisierung wird erst nach erfolgreicher Routenauswahl dynamisch importiert. `ready` erscheint erst nach erfolgreicher WASM-/Worker-Verbindung und WebGPU-Initialisierung. Fehlender Adapter, Ladefehler, nicht passende Protokollversion oder ein verlorenes Gerät werden als Fehlerzustand angezeigt; es gibt keinen stillen Flugstart und kein vorgetäuschtes Ready.

### 3.3 Drei kleine Datenverträge statt einer zweiten Weltverwaltung

**Vorschlag A: Herkunfts- und Übernahmemanifest**

`docs/hestia/engine-v2/source-manifest.json` enthält:

~~~json
{
  "schemaVersion": 1,
  "state": "pending-source",
  "integrationBaseCommit": "e40592c113b72a8dc93725187f92cf948e07f44d",
  "legacyReferenceCommit": "660fa69fab70dfa9cdde0d306da73e520a20e63e",
  "sourceArchiveSha256": null,
  "files": [],
  "decisions": []
}
~~~

Dies ist eine gültige **Planungsdarstellung eines noch fehlenden Inputs**, keine fertige Buildquittung. Vor dem Import werden Dateipfade, SHA-256, Quelllizenz, Werkzeugversionen und jede Entscheidung `import / adapt / reference-only / exclude` ausgefüllt. Ein Laufzeitmanifest darf fehlende Buildwerte nicht akzeptieren.

**Vorschlag B: versionierter Worker-Vertrag**

| Nachricht | Pflichtfelder und Bedeutung |
| --- | --- |
| `Init` | Protokollversion, erwartete Build-ID, Session-ID, Seed, Generatorversion, Szenariokonfiguration |
| `Ready` | Tatsächliche Build-ID und Protokollversion, Session-ID, Starttick, Weltrevision, aktivierter Fähigkeitenumfang |
| `Command` | Session-ID, eindeutige Befehlsnummer, erwartete Weltrevision, typisierte Nutzdaten |
| `CommitAck` | Dieselbe Befehlsnummer, vorherige und bestätigte Revision, Commit-Tick, geänderte Block- und Körper-IDs |
| `RenderSnapshot` | Session-ID, Tick, bestätigte Revision, Puffer-ID, Datenlängen und binäre Nutzdaten |
| `Error` | Stabiler Fehlercode, betroffener Befehl, zuletzt bestätigter Zustand, weiterarbeitsfähig oder Neustart erforderlich |

Der Kern im Worker besitzt Welt und Physik. Der Hauptthread sendet Befehle und stellt bestätigte Daten dar. Die Versionsprüfung verhindert einen alten Worker mit neuer JavaScript-Hülle. Die Session-ID verhindert, dass verspätete Nachrichten nach einem Neustart zur neuen Welt gehören.

Eine erneute Zustellung derselben Befehlsnummer muss im vereinbarten Replay-Fenster dasselbe Ergebnis liefern, ohne erneut Masse zu entfernen. Gleiches Kommando mit anderem Inhalt wird abgelehnt. Eine abgelaufene Befehlsnummer wird nicht als frischer Auftrag interpretiert. Eine falsche erwartete Revision liefert eine explizite Ablehnung.

**Wichtige Grenze:** Idempotenz innerhalb einer lebenden Session beweist keine Wiederherstellung nach Worker-Absturz. Für eine crashfeste Fortsetzung sind persistierter Commitstand und Befehlsjournal erforderlich. Bis der gelieferte Kern dies tatsächlich nachweist, beendet ein Worker-Verlust die Session sichtbar; eine neue Session darf keinen unbestätigten Erfolg behaupten oder alte Nachrichten übernehmen.

**Vorschlag C: abgegrenzte Zustandsabbilder**

Für frühe Tests genügen versionierte Szenarien und, falls der Kern Export/Import unterstützt, ein eigenes Envelope:

`{ format: "hestia-engine-v2", schemaVersion, generatorVersion, seed, tick, worldRevision, sourceBuildId, payloadHash, payload }`.

Der Namespace lautet beispielsweise `hestia.engine-v2.v1`. Bestehende Flug-/HVP-Slots bleiben unangetastet. `sourceBuildId` dokumentiert Herkunft; Laden entscheidet eine explizite Kompatibilitätsregel aus Schema- und Generatorversion, nicht pauschal die Gleichheit der Git-SHA. Gibt es noch keinen belastbaren Export, bleibt die Save-Funktion auf der neuen Route deaktiviert und wird als fehlend dokumentiert.

### 3.4 Ablauf eines Schnitts

1. Die sichtbare Eingabe wird mit Session, Befehlsnummer und erwarteter Revision gebunden.
2. Der Worker prüft Zulässigkeit und verarbeitet sie an einer definierten Grenze seines festen 60-Hz-Takts.
3. Welt, betroffene Kollisionsdaten und Revision werden als zusammengehöriger Zustandsübergang veröffentlicht.
4. Erst danach wird `CommitAck` verschickt.
5. Der Renderer erhält daraus abgeleitete Änderungen und verwirft verspätete Produkte alter Revisionen.
6. Bei fehlendem freien Präsentationspuffer darf ein veralteter Darstellungssnapshot entfallen; autoritative Befehle und bestätigte Änderungen dürfen nicht verschwinden.
7. Überlastung führt zu begrenzten Warteschlangen und einem sichtbaren Zustand, nicht zu einem unbegrenzten Speicheraufbau.

Die alte dokumentierte 120-Hz-Universe-Time wird nicht automatisch an die neue 60-Hz-Simulation gekoppelt. Eine spätere Verbindung braucht einen eigenen Zeitvertrag. Gleicher Seed und gleiches Eingabeprotokoll werden zunächst im selben Build und Zielsystem wiederholt geprüft; bitidentische native/WASM/GPU-Gleitkommaphysik wird ohne entsprechenden Nachweis nicht versprochen. [R2]


## 4. Reihenfolge der Umsetzung

Die folgenden Arbeiten sind **vorgeschlagen und noch nicht ausgeführt**. Die Reihenfolge trennt unabhängig prüfbare Änderungen; sie verlangt keinen Sammelmerge aller alten Branches.

### Schritt 0 vor Code: Baseline und neue Quellen festhalten

- [ ] Aktuellen Remote-Head von `main` neu lesen und zusammen mit Arbeitsbranch, Tree und vollständigem Branchinventar festhalten. Der hier untersuchte Oktober-Pin ist eine Untersuchungsbasis, kein dauerhaft festgeschriebener Merge-Zielstand.
- [ ] Bestehenden Browser-Build und die drei vorgeschriebenen E2E-Gruppen auf diesem unveränderten Ausgangsstand ausführen.
- [ ] Fehler als Baseline-Befunde mit Test, Umgebung und Commit dokumentieren. Alte rote Cloudläufe des HVP-Branches sind kein Beweis für Fehler auf `main`.
- [ ] Erforderliche Baseline-Reparaturen separat erledigen; keine kaputten Tests löschen oder durch übersprungene Tests grün erscheinen lassen.
- [ ] Sobald der neue Core geliefert wird, ZIP-/Quellhash, Dateiliste, Rust-/Cargo-/Generatorversionen, Abhängigkeiten, notwendige Binärdateien und bisherige Testanweisungen erfassen.
- [ ] `target/`, `node_modules/`, lokale Installationen und unbekannte generierte Dateien nicht ungeprüft mit dem Quellimport vermischen.

**Quelleneingang ist die fachliche Voraussetzung für die konkrete Core-Übernahme in PR 1.** Der Plan kann vorher fertig sein; eine leere Workspace-Fixture wäre nur Infrastruktur und dürfte nicht als integrierte Hestia-Engine bezeichnet werden.

### PR 0: Hauptzweigstatus, Entscheidung und Integrationsvertrag

**Beispielbranch:** `integration/hestia-v2-status-2026-11-30`.

**Änderungen:**

- `README.md` und `docs/current-mainline-state.md` anhand des tatsächlichen Hauptzweigs korrigieren, insbesondere HVP ergänzen.
- `AGENTS.md` um den ausdrücklich begrenzten Rust-/WASM- und WebGPU-Bereich ergänzen.
- `docs/architecture/hestia-engine-v2-integration.md` als neue Entscheidung anlegen.
- `docs/hestia/engine-v2/Integration-ExecPlan.md` nach `.agent/PLANS.md` sowie `branch-register.json` und `source-manifest.json` anlegen.
- `.devtoolbox/specs/changes/hestia-engine-v2-mainline-integration-v1/` mit Ziel, Nichtzielen, Design, Aufgaben und Abnahme führen.

Die Entscheidung muss den Unterschied zwischen **Code auf `main`**, **technischer Opt-in-Route** und **Einbindung in den normalen Spielerpfad** ausdrücklich festhalten. Der vorhandene Supersession-Index verweist auf eine ältere BR-/WP-Reihenfolge und eine gesonderte Produktintegration. Diese Texte werden weder als automatisch erledigt ausgegeben noch pauschal gelöscht. Der neue Beschluss beschreibt genau, welche Engine-V2-Erprobung im Repository aufgenommen wird und welche frühere Vorgabe in diesem Bereich ergänzt wird. Bestehende offene Gameplay-/Planet-Verträge bleiben offen. [R18] [R19]

**Abnahme:** Dokumente widersprechen dem tatsächlichen Routing nicht mehr; jeder Status nennt Quelle und Geltungsbereich; V2 bleibt als geplant gekennzeichnet. Keine Runtime- oder Abhängigkeitsänderung.

### PR 1: Gelieferten Rust-Kern mit überprüfbarer Buildgrenze aufnehmen

**Beispielbranch:** `integration/hestia-v2-core-2026-11-30`, erstellt vom nach PR 0 aktualisierten `main`.

**Änderungen:** `engine/` samt Lizenz-/Herkunftszuordnung, Crates, Lockfile, Toolchain und kleinen Fixtures; neuer Rust-Prüfjob; benötigtes Buildscript. Noch keine auswählbare V2-Route.

**Vertrag:** Der Kern läuft headless auf dem nativen Testziel und lässt sich für `wasm32-unknown-unknown` bauen. Die exportierten Funktionen dürfen keine zweite JS-Weltverwaltung voraussetzen. Der konkrete vorhandene Core bestimmt den kleinstmöglichen Adapter; eine neue Crate wird nur angelegt, wenn sie eine wirkliche Grenze abbildet.

**Prüfungen aus `engine/`:**

~~~bash
cargo fmt --all --check
cargo test --locked --workspace
cargo check --locked -p hestia-core -p hestia-wasm --target wasm32-unknown-unknown
cargo build --locked --release -p hestia-wasm --target wasm32-unknown-unknown
~~~

Diese Paketnamen setzen die vorgeschlagene Aufteilung voraus. Bei einem bereits vorhandenen Exportadapter werden die Befehle im Manifest auf dessen tatsächlichen Namen festgelegt.

**Praktischer Punkt:** Die Befehle laufen aus `engine/`, damit dessen `rust-toolchain.toml` für die Werkzeugwahl gefunden wird. Ein Aufruf aus dem Repository-Root mit ausschließlich `--manifest-path` ersetzt diesen Arbeitsverzeichnisvertrag nicht. Weil explizite Overrides Vorrang haben können, wird die tatsächlich aktive Toolchain zusätzlich geprüft und in der Quittung erfasst. [S11]

**Fachliche Mindesttests:** gleicher Seed und gleiche Befehlsfolge im selben Ziel; Massenerhaltung bei Trennung; korrekte Revision bei abgelehntem und wiederholtem Befehl; U-förmiges Fragment ohne versehentlich gefülltes Loch; ruhende Trümmer ohne doppelte Masse im Raster. Nur zugesicherte Fähigkeiten des gelieferten Cores werden als bestanden geführt.

**Abnahme:** Frischer Checkout baut ohne zufällig vorhandene lokale Artefakte; Lockfile und Werkzeugversion sind gebunden; bisherige Browserprüfungen bleiben bestanden. Ein erfolgreicher WASM-Build ist hier noch kein Nachweis der späteren Browserroute.

### PR 2: Bestehende Startwege klein und nachladbar machen

**Beispielbranch:** `integration/hestia-v2-route-boundary-2026-11-30`.

**Änderungen:** Leichter Dispatcher, ausgelagerter Flugbootstrap, gezielt übernommenes Muster für einen leichten HVP-Routenstarter, passende Unit- und bestehende Browsertests.

**Belegt:** Auf `main` wird `startHvpRoute` statisch aus dem umfangreichen `hvpBootstrap.ts` importiert. Im Followup gibt es bereits den kleineren `hvpRoute.ts` mit anschließendem dynamischem Import. Dieser Unterschied eignet sich als klar abgegrenzte Vorlage. Die weiteren Followup-Buildhooks oder seine gesamte Physik sind dafür nicht nötig. [R4] [R20]

**Prüfungen:**

- Exakte und doppelte Altparameter sowie der bestehende Vorrang Surface Lab → HVP → Flug bleiben gleich.
- Gleiche sichtbare Flug-/HVP-/Surface-Funktionen und dieselben TestBridge-Grenzen.
- Keine vorzeitige Ausführung eines nicht gewählten Bootstraps.
- Gebauter Importgraph und Netzwerkanforderungen belegen die Nachladegrenzen.
- Fehler eines technischen Bootstraps starten nicht zusätzlich den Flug.

**Abnahme:** Diese PR enthält noch keine aktivierbare V2-Route. Sie kann unabhängig vom Renderer bewertet und zurückgenommen werden. Kein allgemeiner Router, keine SPA-Migration und kein fachlicher Flugrefactor.

### PR 3: Vollständige Browserroute mit WASM, Worker und WebGPU

**Beispielbranch:** `integration/hestia-v2-browser-2026-11-30`.

**Änderungen:**

- `src/engine-v2/` mit echtem Bootstrap, Module-Worker, Protokoll, WebGPU-Anbindung, eigenem DOM/CSS und `dispose`.
- Exakte Auswahl `/?engineV2=1` samt Konflikt-/Fehlerzuständen.
- Eigener, ausdrücklich geschalteter TestBridge-Adapter.
- Generierte Artefakte, Buildmanifest und Produktionsserver-Prüfung.
- `playwright.engine-v2.config.ts`, `tests/e2e-engine-v2/` und verbindlicher Engine-Browserjob.
- Statusdokumente nennen sofort den tatsächlich erreichten technischen Umfang.

**Eine maßgebliche Buildkette:**

1. Gebundene Rust-Toolchain auswählen und `Cargo.lock` verwenden.
2. WASM-Kern bauen.
3. Passenden Glue-Generator in der zum Rust-Paket passenden Version ausführen.
4. Artefakte in das app-interne `generated/` schreiben und Hashes/Build-ID erzeugen.
5. TypeScript prüfen.
6. Vite-Produktionsbuild erzeugen.
7. Genau dieses `dist` statisch bereitstellen und testen.

Generierte V2-Dateien werden lokal/CI erzeugt und ignoriert; sie sind keine handgepflegte zweite Quelle. `npm run build` erhält den notwendigen Generierungsschritt **vor** `tsc`. Der Entwicklungsstart bekommt denselben Vorlauf, damit ein frischer Checkout auch dort funktioniert. Ein bereits generierter Stand darf nur nach Prüfung von Quell-, Werkzeug- und Artefakthashes wiederverwendet werden. Der Produktionsbrowser lädt ausschließlich die gebauten Dateien, keine `/src`-Module und keine lokalen Rust-Ausgabeverzeichnisse. [S9]

**Notwendige Änderung am bisherigen Browserjob:** In `.github/workflows/browser-mainline-ci.yml` muss auch `Browser mainline verification` vor seinem Build die gepinnte Rust-Toolchain, das WASM-Ziel und den passenden Glue-Generator erhalten. Die Installation in einem separaten Engine-Job stellt diese Werkzeuge nicht automatisch in einem anderen Job bereit. Der neue Engine-Browserjob verwendet dieselbe Vorbereitung. Für eine spätere Aufteilung kann stattdessen ein verifiziertes Generierungsartefakt desselben Kandidaten übergeben werden; ein fremder oder veralteter Cache darf diese Abhängigkeit nicht verdecken.

**Unverzichtbar vor dem Merge dieser PR:**

- Ein echtes Chrome startet den gebauten Client.
- WASM und Worker tragen die erwartete Build-/Protokollidentität.
- Ein echter WebGPU-Adapter und ein Device werden erfolgreich angelegt.
- Es gibt einen nachgewiesenen ersten Frame und fortschreitende Simulation.
- Eine sichtbare Eingabe erzeugt eine bestätigte Weltänderung und passende Darstellung.
- Alt-Routen laden keinen V2-Kern und starten keinen V2-Worker.
- Fehlender Adapter, fehlende WASM, HTML anstelle einer WASM-Datei, falsche Build-ID und Workerfehler enden sichtbar ohne falsches Ready.
- Aufräumen und wiederholter Neustart sind nachgewiesen.

**Kein Verschieben dieses Happy Paths auf PR 4:** Falls er in der verfügbaren CI-Umgebung nicht funktioniert, muss die minimale Prüfung auf dem Ziel-PC bereits vor dem Merge der erreichbaren Route erfolgen. Ein Capability-Skip ist kein bestandener Browsernachweis.

### PR 4: Längere Abnahme, endgültige Einordnung und Archivverweise

**Beispielbranch:** `integration/hestia-v2-acceptance-2026-11-30`.

**Änderungen:** Kontrollierte Last-/Dauerläufe, Vergleich gegen den importierten V2-Ausgangsstand, Buildquittungen, dokumentierte Grenzen und aktualisierte Status-/Branchverweise. Keine neue Physikbibliothek und kein pauschaler Gameplay-Import.

**Abnahmeprofil:**

- Ziel-Laptop aus dem Auftrag mit genau aufgezeichnetem CPU-/GPU-/Treiber-/Browserstand.
- Aktiven GPU-Adapter tatsächlich feststellen; die beiden genannten GPUs nicht zu einem gemeinsamen Messergebnis vermischen.
- Warme und kalte Starts trennen.
- Feste Szenen, Seeds, Befehlsfolge und Kamera verwenden.
- Beispielsweise 64, 128, 256 und 320 aktive Fragmente als vier **vorgeschlagene** Lastpunkte; identische Geometrie-, Collider- und Materialverteilung.
- Pro Lastpunkt 30 Sekunden Aufwärmen und dreimal 120 Sekunden Messung als erster Vergleich, insgesamt 26 Minuten reine Szenenlaufzeit.
- CPU-Step, Workerzustellung, Bestätigung, Meshing/Upload, GPU-Pass und Framezeit separat erfassen.
- Fehlgeschlagene Läufe, Timeouts und Budgetüberschreitungen mitführen.

Dass 320 Fragmente das bekannte Budget überschreiten, ist im ersten Import ein zu dokumentierender Skalierungsbefund und keine Aufforderung, die Messung zu verbergen. Die Integrationsabnahme bewertet, ob der vorhandene V2-Core korrekt und ohne unerklärte zusätzliche Regression eingebunden wurde; sie verspricht keine gleichzeitige Lösung des Physiklimits.

### Zusammenführen der fünf PRs

**Vorschlag:** Je PR genau eine zusammenhängende Änderung per normalem Owner-`Squash and merge` übernehmen. Den folgenden Branch danach vom aktualisierten `main` beginnen. Wird während einer laufenden PR `main` verändert, den Kandidaten aktualisieren und die relevanten Prüfungen wiederholen.

Nach einem Squash nicht einfach auf dem alten gemergten Arbeitsbranch weiterarbeiten: Die neue Hauptzweig-Historie enthält andere Commit-IDs. Das schützt vor wieder auftauchenden Änderungen und unnötigen Konflikten. [S2]

Vor Merge bindet die Quittung Tests an Kandidaten-SHA, getesteten Tree und Artefakthashes. Danach werden Merge-SHA und ausgeliefertes Artefakt separat ergänzt. Eine Statusdatei muss nicht den noch unbekannten Hash ihres eigenen zukünftigen Commits erraten; sie kann den zuletzt tatsächlich geprüften Code-Pin nennen.

## 5. Prüfungen und Evidence im Detail

### 5.1 Vorhandene Prüfungen erhalten

Aus `apps/weltraum-browser` bleiben verpflichtend:

~~~bash
npm ci
npm run test
npm run build
npm run test:e2e:core
npm run test:e2e:live
npm run test:e2e:ui
~~~

Dazu bleiben die vorhandene LFS-/Binärprüfung und Repository Policy wirksam. Demo-Scout-GLB, Favicon und bestehende Bildbaselines werden nicht durch V2-Artefakte ersetzt. [R3] [R12]

| Vorhandener Workflow | Deklarierter Jobname |
| --- | --- |
| Browser Mainline CI | `Browser mainline verification` |
| Repository Policy | `Repository policy` |
| Dependency Review | `Dependency review` |
| Codex Review Gate | `Current head reviewed` |

Zusätzlich existiert der Statuskontext `Codex Review / current head`. Dessen bloßes `success` ist nicht in jeder Situation ein inhaltlicher Reviewnachweis: Der Workflow behandelt etwa Drafts und externe PRs gesondert. Im Mergeprotokoll muss erkennbar sein, was tatsächlich geprüft wurde. [R21]

### 5.2 Neue Prüfungen vollständig entdecken

**Vorschlag:**

- `tests/e2e-engine-v2/` wird durch eine eigene Konfiguration und einen eigenen Job geprüft.
- Die bisherigen drei Gruppenscripts und deren strikte Syntax bleiben erhalten.
- Eine ergänzte Inventarprüfung deckt beide Verzeichnisse ab: jede alte Spec genau einmal in ihrer bisherigen Gruppe, jede neue V2-Spec im Engine-Job, keine unzugeordneten oder doppelt ausgeführten Dateien.
- `test:e2e` bleibt für den bestehenden Vertrag exakt `playwright test`.
- Ein neues `test:e2e:all` ruft alle alten Gruppen und die neue Engine-Suite auf; seine erweiterte Bedeutung wird dokumentiert.
- Ein notwendiger Buildtest in `.mjs` erhält einen ausdrücklichen `node --test`-Aufruf. Die heutige Vitest-Konfiguration erfasst nur `tests/unit/**/*.test.ts`. [R14]

Ein neuer Workflow kann zunächst ohne Pfadfilter wie die vorhandene Browser-CI laufen. Werden später Pfadfilter oder bedingte Jobs zur Kostenbegrenzung eingeführt, braucht es ein immer ausgewertetes Abschlussgate, das fehlgeschlagene oder unerwartet ausgelassene notwendige Prüfungen ablehnt. Ein bedingt übersprungener Job oder ein fehlender Check darf nicht irrtümlich als technischer Nachweis gelten. [S4]

### 5.3 Chrome und WebGPU tatsächlich prüfen

Die neue Konfiguration verwendet `channel: "chrome"` oder einen verbindlich validierten Chrome-Pfad. Ein gesetzter, aber ungültiger Pfad führt zu einem Fehler. `devices["Desktop Chrome"]` allein wählt kein echtes Google-Chrome-Binary aus. [S5]

Die Quittung enthält Browser-Version, Betriebssystem, tatsächlichen Adapter, verfügbare Limits/Features, Build-ID und Startparameter. WebGPU wird in einem sicheren Kontext geprüft, lokal etwa auf `127.0.0.1`, bei Veröffentlichung über HTTPS. [S6]

**CI-Umgebung:** Die aktuelle Repository Policy erlaubt ausschließlich `ubuntu-24.04` und vollständig gepinnte Actions. Der erste neue CI-Job muss diese Vorgaben erfüllen. Ein unterstützter Software-WebGPU-Pfad kann funktionale Tests abdecken, wird aber eindeutig als Softwarelauf bezeichnet. Hardwarezeiten werden dort nicht qualifiziert. [R22]

Ein neuer Self-hosted-GPU-Runner ist kein stiller Teil dieses Plans: Er würde sowohl eine bewusste Policy-Anpassung als auch den in CONTRIBUTING verlangten Security Review benötigen. Für die erste Hardwareabnahme genügt ein reproduzierbarer lokaler Ziel-PC-Lauf mit demselben gebauten Artefakt; ein nicht verfügbarer CI-Adapter bleibt ein offener Infrastrukturpunkt und wird nicht durch `test.skip` kaschiert. [R5]

### 5.4 Mindestmatrix der neuen Browserprüfungen

| Prüfung | Belegtes Ergebnis muss sein |
| --- | --- |
| Richtige Route | Genau eine gewählte Laufzeit; keine doppelte Welt-/Physikinstanz |
| Kein V2 auf Alt-Routen | Keine V2-WASM-Anforderung, kein V2-Worker, kein V2-GPU-Gerät |
| DOM und Eingabe | Kein Flug-HUD oder unsichtbares Flugoverlay auf V2; Eingabe erreicht die neue Szene |
| Reeller Schnitt | Sichtbarer Klick führt zu Commit-Ack und passender Weltrevision |
| Reihenfolge | Veraltete Revision abgelehnt; späte Meshes überschreiben keine neuere Welt |
| Doppelte Zustellung | Keine doppelte Massenentnahme, keine zweite Ausführung |
| Worker-Verlust | Sichtbarer Sessionabbruch oder nachgewiesene Wiederherstellung; keine erfundene Bestätigung |
| Neustart | Alte Sessionnachrichten werden verworfen |
| Kein Testadapter auf normalen URLs | `window.TestBridge` fehlt ohne ausdrückliches `testBridge=1` |
| Produktion | Sämtliche Worker-/Glue-/WASM-URLs stammen aus dem gebauten Paket und funktionieren auch unter dem vorgesehenen Deployment-Basispfad |
| Gerätefehler | Adapterfehler oder Device Loss erzeugt den vereinbarten sichtbaren Zustand |
| Aufräumen | RAF, Timer, Listener, Worker und eigene GPU-Ressourcen werden freigegeben; neue Starts akkumulieren keine alten Instanzen |

Für V2 zusätzlich zehn Start-/Endzyklen als **vorgeschlagene** Lebensdauerprüfung. Interne Zähler werden mit unabhängigen Beobachtungen, insbesondere `page.workers()` und Netzwerkanforderungen, abgeglichen. Ein Ressourcenregister beweist freigegebene eigene Objekte, aber nicht, dass der Treiber sofort null VRAM meldet.

`dispose` muss idempotent sein. Ein ausdrücklich ausgelöster regulärer Stop darf einen begrenzten Worker-Abschluss abwarten; beim `pagehide` darf die Bereinigung nicht von einem noch erwarteten asynchronen Ack abhängen. Worker und Listener müssen auch dann sicher beendet werden können.

### 5.5 Was eine Buildquittung enthalten soll

`apps/weltraum-browser/evidence/hestia-engine-v2/<build-id>/receipt.json` und der zugehörige Markdown-Bericht nennen:

- Quellcommit, Tree, Dirty-Status und Quellmanifest-Hash.
- Rust-, Cargo-, Glue-Generator-, Node-, npm-, Browser- und Treiberversion.
- Hashes von WASM, Glue und relevanten Browser-/Worker-Bundles.
- Szenario, Seed, Last, Auflösung, Adapter und Einstellungen.
- Tatsächlich ausgeführte Befehle, Exitcodes sowie bestanden/fehlgeschlagen/übersprungen.
- CPU-/GPU-/Latenzmessgrößen mit Einheit, Warmup, Stichprobenzahl und Perzentilen.
- Screenshots und Trace für sichtbare Behauptungen.
- Umfang, der nicht getestet oder ausdrücklich nicht implementiert ist.

Dafür eine explizite rekursive Prüfung dieses V2-Verzeichnisses mit Schema und erforderlichen Feldern ergänzen. Sie ersetzt nicht die bestehenden Evidence-Prüfungen. Frühere Hestia-Berichte bleiben mit ihrem alten Quellstand erhalten; neue Ergebnisse überschreiben sie nicht.

## 6. Umgang mit den alten Hestia-Branches

**Vorschlag:** Branchbereinigung ist ein nachgelagerter Verwaltungsschritt, keine Voraussetzung für den neuen Engine-Ordner.

| Branchgruppe | Vorgehen |
| --- | --- |
| Publication-followup | Als ausgewählten Legacy-Referenzstand festhalten; Quellen, Fehlerfälle und Nachweise gezielt heranziehen |
| Moving-fragment R2 | Separaten Endstand erhalten; eigene Runtime-Weiterarbeit ausdrücklich im Register nennen |
| P1-BVH-Kandidat | Separaten Performance-/Patchkandidaten erhalten; nicht als bereits produktiv verbuchte Optimierung behandeln |
| FP06-Review und FP06-W00 | Getrennt erhalten; Gameplay ist für diesen Engine-Auftrag kein Importziel |
| FP06-Play | Vorfahr der Review-Linie; Provenienz über einen geprüften dauerhaften Ref sichern |
| FP06-Integrationsbranch | Separaten Dokumentationsstand erhalten; kein Beweis einer vollständig integrierten FP06-Engine |
| R&D-Followup | Eigene Linie erhalten; Patchgleichheit zur Publication-Linie ist nicht global nachgewiesen |
| Alte Core-Vorfahren bis A0 | Nach Prüfung der Erreichbarkeit aus der aktiven Übersicht ausphasbar |
| Cut-B und Cut-live | Neuaufteilung und Tree-Gleichheit dokumentieren; kein doppelter Import nur wegen anderer SHAs |
| Alte TypeScript-Voxel-V2-Experimente | Als historische technische/visuelle Referenz kennzeichnen; nicht mit Rust Engine V2 verwechseln |
| Weitere Hestia-Asset-/Exporter-/Visual-Branches | Zunächst `unreviewed` oder `reference-only`; aus Namen keine Redundanz ableiten |
| Unity und bestehende Archivobjekte | Unverändert nach bestehendem Archivvertrag erhalten |

Ein Branchregister benötigt mindestens:

~~~text
branchName, headCommit, tree, checkedAt,
relationToMain, successor, disposition,
retainedRef, importedPaths, destinationPr, evidenceLinks, reason
~~~

**Vor einer späteren Löschung eines Branchnamens:**

1. Exakten Tip noch einmal mit dem inventarisierten SHA vergleichen.
2. Einen dauerhaften Archiv-Ref, beispielsweise einen annotierten Tag unter `archive/hestia-v1/…`, auf genau diesen Tip setzen und remote verifizieren.
3. Relevante LFS- und externe Asset-/Quellobjekte mit ihren IDs und Verfügbarkeitsgrenzen erfassen.
4. Dokument-/PR-Verweise auf dauerhafte Commit- oder Archiv-Links umstellen.
5. Erst danach entscheiden, ob der alte bewegliche Branchname entfallen kann.

Eine SHA-Liste in Markdown hält Git-Objekte nicht selbst erreichbar. Ein normaler Git-Tree mit LFS-Pointern belegt außerdem nicht, dass alle referenzierten Binärdateien für eine spätere Reproduktion vorliegen. Wo nur externe Pfade oder unvollständige historische Exporte existieren, wird genau diese Grenze genannt.

Für aktive Weiterarbeit nur eine neue Engine-V2-Linie und kurze PR-Branches verwenden. Alte Branches nicht umbenennen und anschließend als neue V2-Laufzeit ausgeben.

**Abhängigkeiten separat:** Der offene PR-Endpunkt enthielt acht Dependabot-PRs und keinen Hestia-/V2-PR. Darunter sind Änderungen an Rapier, Three und Vitest. Solche Updates werden nicht gleichzeitig mit dem Engine-Import zusammengelegt; andernfalls geht die Vergleichsbasis verloren. [R23]


## 7. Welche Dokumente zu aktualisieren sind

| Dokument | Konkrete Änderung | Zeitpunkt |
| --- | --- | --- |
| `AGENTS.md` | `engine/`, Rust-Prüfungen und V2-Route als eigener Autoritätsbereich; bisherige Browser-/Unity-Regeln präzise erhalten | PR 0, bei fertigen Befehlen PR 1/3 |
| `README.md` | Tatsächlicher Hauptzweig, vorhandener HVP, später neue Opt-in-URL, Voraussetzungen, Build und ehrliche Grenzen | PR 0 und jede erreichte Stufe |
| `docs/current-mainline-state.md` | Getesteten Code-Pin, Route-für-Route-Status, Evidence, bekannte Fehler und nicht integrierte Fähigkeiten nennen | Nach jedem relevanten Merge |
| `docs/roadmap/living-master-plan.md` | Engine-V2-Arbeit als technische Erprobung einordnen, Gameplay und spätere native Anwendung getrennt lassen | PR 0/4 |
| `docs/architecture/voxel-world-decision-and-supersession-index.md` | Neuen Entscheidungspfad und genaue Reichweite gegenüber alten Engine-/Lab-Vorgaben eintragen | PR 0/4 |
| `docs/browser-mainline/browser-architecture.md` | Rust-Worker als Owner der neuen Welt; Renderer und Browser als Adapter; keine automatische alte Save-/Universe-Anbindung | PR 3 |
| `docs/browser-mainline/ci-verification.md` | Tatsächliche alte und neue Jobs, Runnergrenzen, Produktionsserver, E2E-Inventar und Chrome-Nachweis | PR 1/3 |
| `docs/browser-mainline/testing-and-evidence.md` | Buildidentität, neue Evidence-Schemata, Software-/Hardwareläufe, Messbegriffe und Screenshotgrenzen | PR 3/4 |
| `CONTRIBUTING.md` | Notwendige Rust-/WASM-/Engine-Testbefehle ergänzen; bestehenden Owner-Mergeprozess beibehalten | PR 1/3 |
| `docs/hestia/engine-v2/Integration-ExecPlan.md` | Reihenfolge, Fortschritt, Risiken, Rollback und Definition of Done nach `.agent/PLANS.md` | Fortlaufend |
| `docs/hestia/engine-v2/source-manifest.json` und `branch-register.json` | Herkunft, Entscheidungen, genaue Pins, nachgewiesene Nachfolger und Archiv-Refs | Vor Import und bei Übernahmen |
| Neue DevToolbox-Spec samt `tasks.md` und Testprotokoll | Tatsächliche Verträge und Abnahme, Aufgaben erst mit frischer Evidence schließen | Je PR |
| Historische Hestia-Berichte | Inhalt und ursprünglichen Status erhalten; neue Index-/Nachfolgerverweise außerhalb der historischen Messung ergänzen | PR 4 |

Bereits vorhandene oder später mitgelieferte `ExecPlan.md`, `Phase-2.md` und `BERICHT.md` werden nach ihrem jeweiligen Quellstand eingeordnet. Ohne diese Lieferung werden weder ihr Inhalt noch abgeschlossene Phasen angenommen.

Die bestehende `.github/CODEOWNERS` deckt durch `* @BenjaminHornung` auch neue Pfade ab. Eine zusätzliche Owner-Zeile ist nicht allein wegen des neuen Ordners notwendig. Die tatsächliche Erzwingung bleibt eine andere Frage. [R24]

## 8. Rechenzeit, Speicher und Buildkosten

### 8.1 Was gemessen, gerechnet und offen ist

**Nutzerangabe:** Budgetüberschreitung ab etwa 270 gleichzeitig bewegten Fragmenten auf einem Thread; Licht 1 bis 3,5 ms bei 1920 × 1080.

**Rechnerisch:** 60 Hz ergeben 16,667 ms pro Simulationsschritt. Die GPU hat bei einem 60-Hz-Darstellungsziel ebenfalls ein Zeitfenster von 16,667 ms, läuft aber als andere Ressource. GPU-Lichtzeit darf nicht einfach vom CPU-Physikbudget abgezogen werden.

**Offen:** Gesamtzeit und Gesamt-RAM/VRAM der neuen Engine sind ohne Quellcode, Szene und Messlauf nicht belastbar zu beziffern. Der Integrationsordner oder die Anzahl der Branches verbessert die Physikleistung nicht. Eine saubere Route kann lediglich unbeabsichtigt parallel gestartete alte Laufzeiten und unnötige Downloads vermeiden.

| Bereich | Vorschlag bzw. Kosteneinordnung |
| --- | --- |
| `/` ohne V2 | Zusätzlich ein kleiner Query-/Importentscheid; Ziel: kein V2-WASM-Download, kein V2-Worker, keine V2-GPU-Allokation |
| V2-Kaltstart | WASM-Download, Kompilierung, Szenenaufbau und GPU-Pipelines separat messen; keine erfundene feste Startzeit |
| Browseradapter im laufenden V2-Frame | Zunächst höchstens 0,5 ms CPU als **vorgeschlagenes Zusatzbudget** für Nachrichtenannahme und Präsentationsdaten auf dem Zielgerät |
| Physik | Bestehende Core-Kosten zunächst unverändert annehmen; Integrations-A/B-Lauf mit identischer Szene erforderlich |
| Warteschlangen | Übertragungsdauer und Schedulinglatenz separat erfassen; ein kleiner Puffer garantiert keinen schnellen Ack |
| Renderer | Sichtbarer Scene-/Pass-Aufwand messen; ein Softwarelauf liefert keine belastbaren Hardwarezeiten |

Das Zusatzbudget ist eine anfängliche Zielvorgabe, keine Messung. Seine Eignung ist am gelieferten Core zu prüfen. Berichtet werden mindestens Median, p95, p99, Maximum und alle Fehlversuche; wenige Einzelläufe ergeben keinen belastbaren p99.

### 8.2 Transparente Rechnung für Transformdaten

**Schätzung:** Ein binärer Präsentationsdatensatz je Körper belegt 64 Byte:

- Körper-ID 4 Byte und Zustands-/Generationsflags 4 Byte;
- Position 12 Byte;
- Quaternion 16 Byte;
- lineare Geschwindigkeit 12 Byte;
- Winkelgeschwindigkeit 12 Byte;
- Padding 4 Byte.

Ein Snapshot enthält also `64 × N` Byte, zuzüglich eines kleinen Headers. Drei wiederverwendbare Transportpuffer benötigen `3 × 64 × N` Byte.

| Bewegte Körper | Daten je Snapshot | Drei Transportpuffer | Nutzdaten bei 60 Snapshots/s |
| ---: | ---: | ---: | ---: |
| 128 | 8 KiB | 24 KiB | 0,469 MiB/s |
| 270 | 16,875 KiB | 50,625 KiB | 0,989 MiB/s |
| 1.000 | 62,5 KiB | 187,5 KiB | 3,662 MiB/s |

Die Rechnung wurde mit Python nachgerechnet. Sie umfasst **nur diesen vorgeschlagenen Transportdatensatz**. Nicht enthalten sind WASM-Heap, Rapier-Daten, Voxel, Meshes, Ereignisjournal, JS-Objektverwaltung oder GPU-Ressourcen.

**Konkreter Kopierweg:** Der Worker kopiert die für die Darstellung nötigen Werte aus WASM in einen eigenständigen Pool-`ArrayBuffer`. Anschließend überträgt er diesen Buffer an den Hauptthread; nach Verwendung wird er zurückgegeben. Der nicht geteilte `WebAssembly.Memory.buffer` wird nicht direkt transferiert, da er nicht wie ein gewöhnlicher ablösbarer Transferpuffer behandelt werden kann. Bei Speicherwachstum werden die Views auf den WASM-Speicher erneuert. [S7] [S8]

Der Pool startet mit drei Puffern. Ist keiner frei, wird kein vierter Puffer unbegrenzt nachallokiert. Es wird der nächste brauchbare Darstellungssnapshot erstellt, sobald Besitz zurückkehrt. Befehle und Commit-Acks verwenden einen getrennten, begrenzten Kontrollpfad; das Überspringen eines Darstellungsframes darf keinen Welt-Commit verlieren.

SharedArrayBuffer und WASM-Threads sind für diesen ersten Integrationsschritt keine Voraussetzung. Sie würden einen zusätzlichen Synchronisations- und Deploymentvertrag eröffnen und werden erst nach Messung separat bewertet.

### 8.3 Voxel- und Grafikspeicher: ausdrücklich ein Modell

**Schätzung:** Ein 16³-Block enthält 4.096 Zellen und ist bei 0,125 m Zellkante 2 m breit. Wenn eine hypothetische dichte Darstellung je Zelle eine 16-Bit-Material-ID speichert, sind das 8 KiB. Ein zusätzliches Belegungsbit pro Zelle benötigt 512 Byte. Zusammen wären das 8,5 KiB pro Block, beispielsweise 34 MiB für 4.096 solche Blöcke.

Dies ist **keine Behauptung über das Speicherlayout des neuen Kerns** und keine vorgeschlagene Weltgröße. Sparse-Strukturen, Palette, Collider und Meshes verändern den Bedarf erheblich.

Bei halber horizontaler und vertikaler Auflösung zu 1920 × 1080 hat ein Pass 960 × 540 Pixel:

| Beispielressource | Reiner Texturinhalt |
| --- | ---: |
| `R32Float` bei 960 × 540 | 1,978 MiB |
| `RGBA16Float` bei 960 × 540 | 3,955 MiB |
| Zwei solche `RGBA16Float`-History-Texturen | 7,910 MiB |
| `RGBA16Float` bei 1920 × 1080 | 15,820 MiB |

Treiberallokationen, Mips und zusätzliche Attachments sind darin nicht enthalten. Die tatsächlichen Formate sind noch zu lesen. Diese Größenordnung zeigt lediglich: Welt-/Mesh-/Renderressourcen sind viel relevanter als der angenommene Transform-Transportpool.

WASM-Speicher wird über die tatsächliche Memory-Größe und eigene Allokationszähler erfasst; GPU-Ressourcen über die angelegten Buffer-/Texture-Größen. Ein JS-Heapwert allein misst nicht den gesamten Engine-Speicher.

### 8.4 Zusätzliche CI-Kosten

**Unverbindliche Planungsspannen**, unter der Annahme eines bereits lauffähigen Cores und ohne große neue Engine-Entwicklung:

| Neuer Prüfabschnitt | Zeitplanung | Speicherplanung |
| --- | --- | --- |
| Kalter Rust-/WASM-Build | Etwa 5 bis 15 Minuten | Vorläufig 2 bis 8 GiB Runner-RAM |
| Warmer Build mit passendem Cache | Etwa 0,5 bis 3 Minuten | Stark von Linker und Buildprofil abhängig |
| Kleine V2-Produktions-E2E-Suite | Etwa 2 bis 8 Minuten | Browser-/GPU-Backend und Szene bestimmen Bedarf |
| Vorgeschlagene vier Zielgerät-Lastpunkte | 26 Minuten reine Szenenzeit | Tatsächlichen Peak je Szene erfassen |
| Alle bisherigen Browserprüfungen | Zusätzlich unverändert | Heutiger Workflow besitzt 45 Minuten Timeout; das ist keine gemessene Laufzeit |

Diese Spannen werden nach den ersten echten Läufen durch Messwerte ersetzt. Rust-Cache, Abhängigkeiten und veröffentlichte Browserartefakte erhalten passende Schlüssel aus Toolchain, Lockfile, Ziel und Profil. Native und WASM-Ausgaben werden nicht anhand eines zu groben gemeinsamen Cachekeys verwechselt.

## 9. Hauptrisiken und offene Entscheidungen

| Priorität | Risiko oder offene Frage | Konsequenz und Behandlung |
| --- | --- | --- |
| Hoch | Der neue Core und seine Buildanweisung fehlen in diesem Auftrag | PR 1 erst nach Quellenaufnahme konkret implementieren; keine vorweggenommene Build-/Portabilitätsfreigabe |
| Hoch | Mainline-Dokumente widersprechen dem tatsächlichen HVP-Bestand | Vor dem Import Stand, Route und Evidence neu erfassen |
| Hoch | Großmerge oder falsche Redundanzannahme bei Branches | Konkrete Tree-/Patch-/Vorfahrenbelege; Moving, P1, FP06 und R&D getrennt erhalten |
| Hoch | Alt-CI ist grün, V2 wird gar nicht geprüft | Rust-, Produktions-WASM- und Chrome/WebGPU-Prüfung ausdrücklich hinzufügen |
| Hoch | Zweite Welt-/Physikinstanz durch Import oder falsches Routing | Leichter Dispatcher, negative Netzwerk-/Worker-Tests, eigener Host und klare Zustandsautorität |
| Hoch | Verlorener Ack wird mit „nicht ausgeführt“ verwechselt | Session-/Command-/Revisionvertrag; Crashfortsetzung nur mit echter persistierter Commitquelle |
| Hoch | Veraltete Glue-/WASM-/Worker-Dateien aus Browser- oder Deploymentcache | Gebundene Build-ID, contentbasierte Artefaktnamen und sichtbarer Startabbruch bei Mischständen |
| Mittel | Historische Saveformate werden versehentlich überschrieben | Eigener Namespace; öffentliche Migration gesondert spezifizieren und testen |
| Mittel | 60-Hz-Tickgrenze und altes 10-ms-Klickziel werden ungeprüft kombiniert | Bei ausschließlich tickgebundener Verarbeitung liegt die Wartezeit allein zwischen 0 und knapp 16,667 ms; entscheiden, ob das alte Ziel überhaupt für V2 gilt |
| Mittel | Laptop wechselt GPU oder Softwarebackend | Tatsächlichen Adapter protokollieren; Messungen getrennt führen |
| Mittel | Neue Tests verschwinden außerhalb des bisherigen Inventars | Vollständige Discovery beider Testverzeichnisse und explizite Buildtest-Aufrufe |
| Mittel | Sprach-/Renderergrenze wird zum vorzeitigen Native-Umbau | Native Core-Tests jetzt; native Fenster-/Renderintegration später |

Das frühere 10-ms-Ziel stammt aus Legacy-Cut-Berichten, nicht aus einem hier bestätigten V2-Vertrag. Es wird nicht automatisch als Abnahmekriterium übernommen. Soll es weiter gelten, muss der Zeitpunkt des atomaren Welt-/Kollisionscommits gegenüber dem Solver-Takt ausdrücklich festgelegt und gemessen werden. [R8]

**Vor der konkreten Umsetzung noch zu beantworten:**

1. Welche exakt gehashte Lieferung enthält den neuen Core, und welche Abhängigkeiten oder erzeugten Dateien fehlen darin?
2. Liegt die WebGPU-Darstellung in Rust/wgpu, in TypeScript oder verteilt, und welcher Teil besitzt bereits einen brauchbaren Lifecycle?
3. Welches Chrome-Binary, welcher Adapter und welcher Deployment-Basispfad bilden die erste verbindliche Browserabnahme?
4. Unterstützt der neue Kern bereits Export/Import und crashfeste Wiederherstellung, oder bleibt dies zunächst sichtbar deaktiviert?
5. Welche Funktionalität der Moving-fragment-Linie soll als Testfall erhalten bleiben, obwohl ihr TypeScript-Code nicht direkt in den Rust-Kern übernommen wird?
6. Welcher Lastpunkt muss flüssig laufen, und welche höheren Lastpunkte dienen zunächst nur der Dokumentation des bekannten Limits?

Diese offenen Punkte verhindern den vorliegenden Plan nicht. Sie verhindern konkrete unbewiesene Zusagen über den noch nicht bereitgestellten Core.

## 10. Rollback, sicherer Stopp und Definition of Done

### Rücknahme

- Jede PR bleibt klein genug, um ihren einzelnen Squash-Commit mit einem normalen Revert-PR zurückzunehmen.
- Keine Force-Push-Rücksetzung des Hauptzweigs.
- Bei Auslieferungsfehlern zunächst auf das zuletzt nachweislich funktionierende komplette Artefakt zurückgehen; nicht nur die WASM-Datei austauschen.
- Die alte Route `/` und die Alt-Speicherstände bleiben verfügbar.
- Schlägt V2 fehl, zeigt die V2-Route ihren Fehler. Ein heimlicher Wechsel zur alten Engine wäre kein erfolgreicher Rollbacknachweis.
- Archiv-Refs und Quellmanifeste bleiben erhalten, auch wenn die neue Route zurückgenommen wird.

### Die technische Aufnahme gilt erst als abgeschlossen, wenn

- [ ] Der tatsächliche neue Quellstand und seine Herkunft vollständig erfasst sind.
- [ ] Der Rust-Core nativ getestet und für WASM aus frischem Checkout gebaut wurde.
- [ ] Die neue Route den echten Core mit einem realen WebGPU-Gerät aus dem Produktionsartefakt startet.
- [ ] Ein sichtbarer Schnitt, bestätigte Revision und dazu passende Darstellung im Browser belegt sind.
- [ ] Alte Routen, genaue Query-Semantik und TestBridge-Grenzen bestehen.
- [ ] Fehlende Fähigkeiten, Fehlerfälle und Lastgrenzen ehrlich dargestellt werden.
- [ ] Alle vereinbarten alten und neuen Prüfungen am relevanten aktuellen Kandidaten bestanden haben.
- [ ] Build-/Test-/Mergeidentität und Zielgerätmessungen nachvollziehbar zusammengehören.
- [ ] Status, Architektur, CI-Dokumentation und Branchregister den erreichten Stand beschreiben.
- [ ] Es weder eine unbemerkte Save-Migration noch eine pauschale Übernahme alter Hestia-Branches gab.

**Aktueller Abschlussstatus dieses Auftrags:** Die Untersuchung und der Plan sind erstellt. Die oben genannten Implementierungs- und Abnahmeschritte wurden nicht ausgeführt.

## 11. Quellen

Alle Repository-Dateien sind, soweit möglich, auf die unten genannten unveränderlichen Commits festgelegt. Branch-/PR-/Regel-APIs beschreiben den gelesenen Zustand vom 30. November 2026 und können sich später ändern. Die Compare-Links in Abschnitt 1 enthalten ebenfalls vollständige Commit-IDs.

### Repository und Git-Metadaten

- **[R1] Hauptzweig-Commit:** [e40592c113b72a8dc93725187f92cf948e07f44d](https://github.com/BenjaminHornung/Weltraum-Spiel/commit/e40592c113b72a8dc93725187f92cf948e07f44d).
- **[R2] Statusdatei:** [current-mainline-state.md auf main](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/docs/current-mainline-state.md) und [derselbe Pfad auf Followup](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/docs/current-mainline-state.md).
- **[R3] Arbeitsregeln:** [AGENTS.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/AGENTS.md).
- **[R4] Tatsächlicher Haupteinstieg:** [src/main.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/main.ts), [HVP-Query](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/hvp/hvpQuery.ts), [Surface-Query](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/surface-lab/surfaceLabQuery.ts).
- **[R5] Beitrag und Merge:** [CONTRIBUTING.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/CONTRIBUTING.md).
- **[R6] Branchbestand und Schutz:** [Branches Seite 1](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/branches?per_page=100&page=1), [Seite 2](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/branches?per_page=100&page=2), [main-Metadaten](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/branches/main), [Regelsätze einschließlich Parents](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/rulesets?includes_parents=true).
- **[R7] Main-only-Differenz:** [9341fb… gegen e40592…](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/9341fb906383515057e659a99e16a381632f2bea...e40592c113b72a8dc93725187f92cf948e07f44d).
- **[R8] Cut-Neuaufteilung und historische Messgrenzen:** [Publication-Review-README](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/docs/hestia/cloud/2026-11-22/cut-publication-review/README.md), [Cut-live-Bericht](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/docs/hestia/cloud/2026-11-22/cut-live/README.md), [Git-Commit mit Tree 78a7ce6…](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/git/commits/78a7ce6c7ded01049c5c9925c31615f6a0461d24), [Git-Commit mit Tree 7611881…](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/git/commits/7611881c5a77b58ca3fabe41af5b527ab13bc3d5).
- **[R9] Getrennte Endstände:** [Core → Publication](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/b9fef65a7dc4f08c24da6183af9a7982ff6f5607...660fa69fab70dfa9cdde0d306da73e520a20e63e), [Core → Moving-fragment](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/b9fef65a7dc4f08c24da6183af9a7982ff6f5607...1970ff9524d1ae019d7574f5246ee6d0ff9ab4ba), [Core → P1](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/b9fef65a7dc4f08c24da6183af9a7982ff6f5607...6a75af4357f61839c7838e2fbbd40a547c12befe).
- **[R10] P1-Kandidat:** [native-query/README.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/6a75af4357f61839c7838e2fbbd40a547c12befe/apps/weltraum-browser/tests/performance/native-query/README.md).
- **[R11] Abgrenzung alter Linien:** [alter TS-Voxel-V2-Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/commit/d8809e647ee9ac64f41b318be90a2b87702d6cae), [FP06-W00 gegen Play](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/67a860016aae808c3244e243396282f7f7f2632d...7ee85b0e0e3dedc5a41c3ccf98b3fe92b64f846e), [Play gegen Review](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/7ee85b0e0e3dedc5a41c3ccf98b3fe92b64f846e...c84252c404d716e9cca5fa6d537394c629b5a37b), [R&D gegen Publication](https://github.com/BenjaminHornung/Weltraum-Spiel/compare/04902cef0b3b7129a6069bf945f39f22e414b6f9...660fa69fab70dfa9cdde0d306da73e520a20e63e).
- **[R12] Browserworkflow:** [browser-mainline-ci.yml](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/workflows/browser-mainline-ci.yml).
- **[R13] Scripts und bestehende Versionen:** [package.json](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/package.json).
- **[R14] Test-/Buildkonfiguration:** [playwright.config.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/playwright.config.ts), [vite.config.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/vite.config.ts).
- **[R15] Followup-Buildkopplung:** [cifiViteFileIdentity.mjs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/scripts/cifiViteFileIdentity.mjs), [r05Build.mjs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/scripts/r05Build.mjs).
- **[R16] Lebensdauerverträge:** [hvpBootstrap.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/hvp/hvpBootstrap.ts), [hvp-visible-coast.spec.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/tests/e2e/hvp-visible-coast.spec.ts), [debugScene.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/render/three/debugScene.ts).
- **[R17] Vorhandener HTML-Rahmen:** [index.html](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/index.html).
- **[R18] Geltende Einordnung:** [Voxel World Decision and Supersession Index](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/docs/architecture/voxel-world-decision-and-supersession-index.md).
- **[R19] Planregeln und Planungsindex:** [.agent/PLANS.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.agent/PLANS.md), [Living Master Plan](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/docs/roadmap/living-master-plan.md).
- **[R20] Leichter HVP-Einstieg auf Followup:** [hvpRoute.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hvp/hvpRoute.ts), [main.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/main.ts).
- **[R21] Deklarierte übrige Prüfungen:** [repository-policy.yml](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/workflows/repository-policy.yml), [dependency-review.yml](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/workflows/dependency-review.yml), [codex-review-gate.yml](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/workflows/codex-review-gate.yml).
- **[R22] Strukturprüfung der Workflows:** [validate_repository_policy.rb](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/scripts/validate_repository_policy.rb).
- **[R23] Offene PRs:** [gelesener API-Endpunkt](https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/pulls?state=open&per_page=100), insbesondere [Rapier #71](https://github.com/BenjaminHornung/Weltraum-Spiel/pull/71), [Three #72](https://github.com/BenjaminHornung/Weltraum-Spiel/pull/72) und [Vitest #59](https://github.com/BenjaminHornung/Weltraum-Spiel/pull/59).
- **[R24] Pfadverantwortung:** [CODEOWNERS](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/CODEOWNERS).

### Technische Primärquellen

- **[S1] Git:** [git-cherry-pick](https://git-scm.com/docs/git-cherry-pick), Herkunftshinweis `-x` und Umgang mit Konflikten.
- **[S2] GitHub:** [Pull request merges](https://docs.github.com/en/pull-requests/reference/pull-request-merges), insbesondere Squash und Weiterarbeit auf langlebigen Branches.
- **[S3] GitHub:** [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches).
- **[S4] GitHub:** [Troubleshooting required status checks](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks), aktueller Prüfstand und übersprungene Workflows/Jobs.
- **[S5] Playwright:** [Browsers](https://playwright.dev/docs/browsers), Chromium und Chrome-Kanäle.
- **[S6] Chrome:** [WebGPU troubleshooting](https://developer.chrome.com/docs/web-platform/webgpu/troubleshooting-tips), sicherer Kontext, Adapterauswahl und Hardware-/Softwarestatus.
- **[S7] WebAssembly:** [JavaScript Interface, Abschnitt Memories](https://webassembly.github.io/spec/js-api/#memories), gelesener Editorentwurf, insbesondere Buffer-/Detach-Regeln.
- **[S8] WHATWG:** [Structured data](https://html.spec.whatwg.org/multipage/structured-data.html), Transfer und Besitz von ArrayBuffer-Daten.
- **[S9] Vite:** [Web Workers und WebAssembly](https://vite.dev/guide/features#web-workers), gebündelte Worker und WASM-Asseteinbindung.
- **[S10] Git:** [git-merge-base](https://git-scm.com/docs/git-merge-base), Bedeutung der Vorfahrenprüfung.
- **[S11] Rust:** [rustup Overrides](https://rust-lang.github.io/rustup/overrides.html), Arbeitsverzeichnis, Toolchain-Datei und Vorrang expliziter Overrides.

Die Kostenmodelle in Abschnitt 8 sind eigene, offen ausgewiesene Rechnungen. Die hier verwendeten Laptop- und Engine-Messwerte stammen aus dem Auftrag; sie sind nicht durch die externen Dokumentationslinks nachgemessen.



[R1]: https://github.com/BenjaminHornung/Weltraum-Spiel/commit/e40592c113b72a8dc93725187f92cf948e07f44d
[R2]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/docs/current-mainline-state.md
[R3]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/AGENTS.md
[R4]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/main.ts
[R5]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/CONTRIBUTING.md
[R6]: https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/branches?per_page=100&page=1
[R7]: https://github.com/BenjaminHornung/Weltraum-Spiel/compare/9341fb906383515057e659a99e16a381632f2bea...e40592c113b72a8dc93725187f92cf948e07f44d
[R8]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/docs/hestia/cloud/2026-11-22/cut-publication-review/README.md
[R9]: https://github.com/BenjaminHornung/Weltraum-Spiel/compare/b9fef65a7dc4f08c24da6183af9a7982ff6f5607...660fa69fab70dfa9cdde0d306da73e520a20e63e
[R10]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/6a75af4357f61839c7838e2fbbd40a547c12befe/apps/weltraum-browser/tests/performance/native-query/README.md
[R11]: https://github.com/BenjaminHornung/Weltraum-Spiel/commit/d8809e647ee9ac64f41b318be90a2b87702d6cae
[R12]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/workflows/browser-mainline-ci.yml
[R13]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/package.json
[R14]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/playwright.config.ts
[R15]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/scripts/cifiViteFileIdentity.mjs
[R16]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/src/hvp/hvpBootstrap.ts
[R17]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/apps/weltraum-browser/index.html
[R18]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/docs/architecture/voxel-world-decision-and-supersession-index.md
[R19]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.agent/PLANS.md
[R20]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hvp/hvpRoute.ts
[R21]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/workflows/repository-policy.yml
[R22]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/scripts/validate_repository_policy.rb
[R23]: https://api.github.com/repos/BenjaminHornung/Weltraum-Spiel/pulls?state=open&per_page=100
[R24]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/e40592c113b72a8dc93725187f92cf948e07f44d/.github/CODEOWNERS
[S1]: https://git-scm.com/docs/git-cherry-pick
[S2]: https://docs.github.com/en/pull-requests/reference/pull-request-merges
[S3]: https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches
[S4]: https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks
[S5]: https://playwright.dev/docs/browsers
[S6]: https://developer.chrome.com/docs/web-platform/webgpu/troubleshooting-tips
[S7]: https://webassembly.github.io/spec/js-api/#memories
[S8]: https://html.spec.whatwg.org/multipage/structured-data.html
[S9]: https://vite.dev/guide/features#web-workers
[S10]: https://git-scm.com/docs/git-merge-base
[S11]: https://rust-lang.github.io/rustup/overrides.html
