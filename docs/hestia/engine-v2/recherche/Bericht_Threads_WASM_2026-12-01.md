<!-- Bericht von ChatGPT Pro zum Auftrag „Threads im Kern". Vom Eigentümer am 01.12.2026 als Text übergeben, hier unverändert abgelegt. Bewertung des Planers: STAND.md, Abschnitt 6. -->

# Threads im WASM-Kern: Bericht von ChatGPT Pro (01.12.2026)

## Ergebnis für Hestia

**Ja, ein Rust-Kern kann im Browser mehrere Threads mit gemeinsamem Wasm-Speicher nutzen. Rapier 0.36 unterstützt dabei auch wiederholbare Ergebnisse über unterschiedliche Threadzahlen hinweg.** Für euren Engpass ist allerdings die Aufteilung der Kontaktarbeit entscheidend: Rapier verteilt Kontaktpaare in Paketen zu 64. Die aufwendige Berechnung innerhalb eines einzelnen Voxel-Paars bleibt im geprüften Parry-Code seriell. Dadurch können wenige große Voxelkontakte den Nutzen des unveränderten Parallelmodus stark begrenzen. [Rapier](https://www.rapier.rs/docs/user_guides/rust/determinism/?utm_source=chatgpt.com)

**Stichtag ist der 1. Dezember 2026.** Aussagen über spätere Entwicklungen bis zum 31. Dezember wären eine Prognose. Geprüft habe ich Dokumentation und Quelltext von Rapier **0.36.0**, die betreffende Kontaktverteilung auch in **0.36.1**, sowie den Voxelpfad von Parry **0.31.1**. Rapier 0.36.0 erschien am 25. September, 0.36.1 am 10. Oktober 2026. Eure Angabe „90 % Kontaktberechnung“ verwende ich als Ausgangsannahme. Einen Browserbenchmark oder eine Prüfung eurer angepassten Rapier-/Parry-Kopie habe ich hier nicht ausgeführt. Alle laufenden, undatierten Dokumentationen wurden am 1. Dezember 2026 geprüft. [Docs.rs](https://docs.rs/crate/rapier3d/0.36.0?utm_source=chatgpt.com)

---

## 1. Was heute benötigt wird

### Rust: Für den üblichen Browserpfad weiterhin Nightly

Die aktuelle stabile Rust-Version ist laut Release Notes **1.100.1 vom 27. November 2026**. Der dokumentierte Weg über `wasm32-unknown-unknown`, `wasm-bindgen-rayon` und eine threadsichere Standardbibliothek benötigt weiterhin **Nightly für den Build**. Ausschlaggebend ist der Neuaufbau der Standardbibliothek mit Atomics über `-Z build-std`. Cargo führt diese Funktion weiterhin als instabil und verlangt dafür Nightly-Cargo, Nightly-rustc und `rust-src`. [doc.rust-lang.org](https://doc.rust-lang.org/releases.html?utm_source=chatgpt.com)

Die Nightly-Anforderung bezieht sich auf diesen Buildpfad. Die ausgelieferte Anwendung benötigt beim Spieler weder Rust noch einen Nightly-Browser.

Ein weiterer wichtiger Unterschied: **`std::thread::spawn` funktioniert auf `wasm32-unknown-unknown` weiterhin nicht.** Laut offizieller Zieldokumentation löst es eine Panic aus. Der Browseradapter muss die Threads über Web Worker starten. `wasm-bindgen-rayon` übernimmt diese Verbindung für Rayon. [The rustc book](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html?utm_source=chatgpt.com)

### Compiler- und Linkereinstellungen

Für den beschriebenen Weg sind folgende Bestandteile relevant:

| Bestandteil | Zweck |
|---|---|
| `wasm32-unknown-unknown` | Rust-Ziel für den Browser |
| Fest gepinntes Nightly mit `rust-src` | Standardbibliothek passend zum Thread-Build neu bauen |
| `+atomics,+bulk-memory` | Atomare Speicheroperationen und benötigte Speicherfunktionen |
| `build-std=std,panic_abort` | Auch die Standardbibliothek mit den passenden Einstellungen erzeugen |
| Gemeinsamer, importierter Speicher | Alle Worker greifen auf dieselbe Wasm-Memory zu |
| Speicherobergrenze | Bei gemeinsamem Wasm-Speicher erforderlich |
| TLS-Exporte | Initialisierung des lokalen Zustands jedes Threads |
| `wasm-pack --target web` | Von `wasm-bindgen-rayon` unterstützte Ausgabeform |

Die aktuelle Adapter-README enthält dafür inzwischen mehr Linkereinstellungen als zahlreiche ältere Anleitungen. Ein daraus zusammengestelltes Konfigurationsmuster ist: [GitHub](https://github.com/RReverser/wasm-bindgen-rayon/blob/main/README.md?utm_source=chatgpt.com)

```toml
[target.wasm32-unknown-unknown]
rustflags = [
  "-Ctarget-feature=+atomics,+bulk-memory",
  "-Clink-arg=--shared-memory",
  "-Clink-arg=--import-memory",
  "-Clink-arg=--max-memory=1073741824",
  "-Clink-arg=--export=__heap_base",
  "-Clink-arg=--export=__wasm_init_tls",
  "-Clink-arg=--export=__tls_size",
  "-Clink-arg=--export=__tls_align",
  "-Clink-arg=--export=__tls_base"
]

[unstable]
build-std = ["std","panic_abort"]
```

**Die 1 GiB sind eine Beispielobergrenze für diese Wasm-Memory.** Sie sind weder eine Mindestanforderung noch die anfänglich belegte Speichermenge oder das Gesamtbudget der Browserseite. Die WebAssembly-Spezifikation verlangt bei Shared Memory eine maximale Größe; Wachstum kann zusätzlich an tatsächlich verfügbarem Speicher scheitern. [GitHub](https://github.com/WebAssembly/threads/blob/main/proposals/threads/Overview.md?utm_source=chatgpt.com)

Der zusätzliche Export **`__heap_base` ist eine Änderung, die bei Anleitungen für 2026 berücksichtigt werden muss**: `wasm-bindgen` 0.2.122 dokumentiert ihn für Nightlies ab dem 6. Mai 2026 als erforderlich und mit älteren Nightlies kompatibel. Auch das geprüfte [Parallel-Raytracing-Beispiel von wasm-bindgen 0.2.127](https://github.com/wasm-bindgen/wasm-bindgen/blob/0.2.127/examples/raytrace-parallel/package.json) verwendet ihn. [GitHub](https://github.com/wasm-bindgen/wasm-bindgen/releases?utm_source=chatgpt.com)

Für Hestia würde ich die Kombination aus **Nightly-Datum, `wasm-bindgen`, CLI, Adapter und `Cargo.lock` gemeinsam festschreiben**. Die oben stehende Konfiguration ist ein dokumentationsgestütztes Muster, kein hier erfolgreich gebautes Hestia-Paket.

### Laufzeit: Ein Physik-Worker und ein dauerhafter Rechenpool

Das passende Ausführungsmodell wäre:

1. Ein eigener Worker besitzt die Physikwelt und verarbeitet Eingaben.
2. Er initialisiert das Wasm-Modul und anschließend `initThreadPool(N)`.
3. Die Rechen-Worker instanziieren dasselbe Modul mit gemeinsamem Speicher.
4. Die Physik läuft synchron im zuständigen Worker. Die Oberfläche erhält Ergebnisse beziehungsweise eine bestätigte Revision asynchron.

Der Adapter richtet einen globalen Rayon-Pool mit einem speziellen Worker-Startmechanismus ein. Rapier kann diesen benutzen; `PhysicsPipeline::new()` legt standardmäßig keinen eigenen Pool an. Die dokumentierte Pipeline verwendet ohne ausdrücklich zugewiesenen Pool den aufrufenden beziehungsweise globalen Rayon-Pool. [GitHub](https://github.com/GoogleChromeLabs/wasm-bindgen-rayon/blob/main/src/lib.rs?utm_source=chatgpt.com)

**Die wartende Physiksteuerung gehört nicht auf den UI-Thread.** Synchrone Warteoperationen auf gemeinsame Speicherzustände sind dort eingeschränkt beziehungsweise verboten. Die offiziellen Erläuterungen zu Wasm-Threads empfehlen für solche Bibliotheksaufrufe einen eigenen Worker. Der Pool sollte vor dem Spielen bereitstehen und über viele Schritte wiederverwendet werden. [GitHub](https://github.com/GoogleChrome/web.dev/blob/main/src/site/content/en/blog/webassembly-threads/index.md?utm_source=chatgpt.com)

### Server: Zwei Wege zur nötigen Isolation

Vorausgesetzt wird ein sicherer Kontext, im regulären Betrieb HTTPS. Für den breit unterstützten Weg werden auf dem Hauptdokument diese HTTP-Antwortkopfzeilen gesetzt:

```http
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

Dabei müssen auch eingebundene Dokumente, Worker und fremde Ressourcen zur gewählten Richtlinie passen. Fremde `no-cors`-Ressourcen benötigen unter `require-corp` eine passende CORP-Freigabe. Erfolgreich über CORS geladene Ressourcen sind eine weitere Möglichkeit. `COEP: credentialless` ist eine Alternative, die bei bestimmten fremden Ressourcenanfragen Zugangsdaten weglässt. [web.dev](https://web.dev/articles/coop-coep?utm_source=chatgpt.com)

**Für aktuelle Chrome- und Edge-Desktopversionen gibt es zusätzlich einen einfacheren Weg:**

```http
Document-Isolation-Policy: isolate-and-credentialless
```

Alternativ ist `isolate-and-require-corp` möglich. Diese **Document Isolation Policy, kurz DIP**, kann ein einzelnes Dokument isolieren, auch innerhalb einer ansonsten nicht isolierten Seite. Chrome kündigte die Freigabe für Desktopversion 137 am **1. Mai 2025** an; Microsoft dokumentiert sie für Edge 137 vom **29. Mai 2025**. Dafür sind keine experimentellen Browser-Schalter erforderlich. [developer.chrome.com](https://developer.chrome.com/blog/document-isolation-policy?utm_source=chatgpt.com)

Die tatsächliche Freigabe sollte die Anwendung im Spiel-Frame und im Physik-Worker prüfen. Ein Browsername allein reicht für die Entscheidung nicht.

---

## 2. Rapier 0.36: Was läuft parallel, und bleibt es wiederholbar?

### Welche Arbeit verteilt wird

Das Cargo-Feature `parallel` aktiviert Rayon und zusätzlich das Parallelfeature von Parry. Es betrifft mehrere Abschnitte des Physikschritts. [Docs.rs](https://docs.rs/crate/rapier3d/0.36.0/features?utm_source=chatgpt.com)

| Abschnitt | Verhalten im geprüften 0.36-Quelltext |
|---|---|
| **Broad Phase** | Teile der BVH-Aktualisierung und die Suche nach möglichen Kollisionspaaren laufen parallel. Die Ergebnisreihenfolge wird erhalten. |
| **Narrow Phase, Kontakte** | Zu aktualisierende Colliderpaare werden auf Worker verteilt. Hier liegt die unten erläuterte Paketgröße von 64. |
| **Sensoren / Überschneidungen** | Auch deren Paarprüfungen haben einen Parallelpfad; die Ereignisausgabe wird anschließend geordnet übernommen. |
| **Körperaktualisierung** | Unter anderem Kraft- und Energiearbeit wird über Körpergruppen verteilt. |
| **Kontakt-Solver** | Unabhängige Kontaktbedingungen derselben Gruppe werden parallel gelöst, auch innerhalb einer zusammenhängenden Kontaktszene. |
| **CCD** | Bestimmte Bewegungsprüfungen werden über Körper parallelisiert; auch hier gibt es eine Mindestarbeitsmenge. |
| **Verwaltung und abhängige Arbeit** | Es bleiben geordnete beziehungsweise serielle Abschnitte. Im gestuften Solver sind beispielsweise bestimmte Gelenk- und Multibody-Stufen einem Worker vorbehalten. |

Die maßgeblichen Releasequellen sind [Broad Phase](https://github.com/dimforge/rapier/blob/v0.36.0/src/geometry/broad_phase_bvh/update.rs), [Kontakte](https://github.com/dimforge/rapier/blob/v0.36.0/src/geometry/narrow_phase/contacts.rs), [Sensoren](https://github.com/dimforge/rapier/blob/v0.36.0/src/geometry/narrow_phase/intersections.rs), [Körperaktualisierung und Solver-Aufruf](https://github.com/dimforge/rapier/blob/v0.36.0/src/pipeline/physics_pipeline/solve.rs), [gestufter Solver](https://github.com/dimforge/rapier/blob/v0.36.0/src/dynamics/solver/staged_island_solver/mod.rs) und [CCD-Verteilung](https://github.com/dimforge/rapier/blob/v0.36.0/src/dynamics/ccd/sweeps.rs).

Für Hestia folgt daraus: Das Feature kann Kontaktarbeit und Solverarbeit beschleunigen. Eure eigene Standprüfung, Zerstörungsplanung, Weltänderungen und Nachrichtenwege werden durch dieses Cargo-Feature nicht automatisch parallel.

### Wiederholbarkeit: Für 0.36 ausdrücklich vorgesehen

**Rapier 0.36 erlaubt `parallel` zusammen mit `enhanced-determinism`.** Die Dokumentation verspricht gleiche Solver-Ergebnisse für den parallelen und seriellen Pfad, unabhängig von der Anzahl der Rayon-Threads. Voraussetzung sind dieselben Anfangswerte und dieselbe Reihenfolge der Weltänderungen. Für plattformübergreifende Gleichheit kommen Anforderungen an die Gleitkommarechnung und eure eigenen mathematischen Vorberechnungen hinzu. `simd8` ist mit `enhanced-determinism` inkompatibel. [Rapier](https://www.rapier.rs/docs/user_guides/rust/determinism/?utm_source=chatgpt.com)

Das ist im Releasequelltext durch konkrete Testfälle unterlegt:

- [thread_count_determinism.rs](https://github.com/dimforge/rapier/blob/v0.36.0/crates/rapier3d/tests/thread_count_determinism.rs) vergleicht **1, 2 und 8 Threads über 160 Schritte**, einschließlich Körperzuständen und Ereignisreihenfolge. Mit entsprechender Featurekonfiguration werden zusätzlich Prüfsummen von Broad und Narrow Phase erfasst.
- [parallel_path_parity.rs](https://github.com/dimforge/rapier/blob/v0.36.0/crates/rapier3d/tests/parallel_path_parity.rs) enthält einen gemeinsamen Referenzhash für Builds **mit und ohne `parallel`**, einschließlich serialisierter Kollisionsstrukturen.

Ich habe diese Tests gelesen, nicht selbst ausgeführt. Sie sind außerdem kein vollständiger Nachweis für eure Voxel-Patches.

Für eure Abnahme würde ich drei Fragen getrennt beantworten:

| Vergleich | Was er nachweist |
|---|---|
| Derselbe Build, dieselbe Threadzahl, wiederholte Läufe | Unabhängigkeit vom zufälligen Ausführungsablauf |
| Derselbe Quellstand mit 1, 2, 4 und 6 Threads | Unabhängigkeit von der Poolgröße |
| Serieller und paralleler Build, gegebenenfalls verschiedene Browser/Rechner | Gleichheit der Ausführungspfade innerhalb der festgelegten numerischen Konfiguration |

**Eigene Hooks bleiben eine mögliche Fehlerquelle.** Ein Hook kann durch einen Mutex gegen Datenrennen geschützt sein und trotzdem je nach Aufrufreihenfolge andere Entscheidungen treffen. Für reproduzierbare Kontakte sollten solche Rückrufe aus feststehenden Eingaben rechnen oder ihre Änderungen geordnet zur späteren Übernahme ablegen. Zufallswerte, globale Zähler und Entscheidungen anhand der zuerst fertig gewordenen Aufgabe gehören nicht in diesen Pfad.

---

## 3. Euer 90-%-Engpass: Lässt sich genau die Parry-Kontaktberechnung verteilen?

**Ja, grundsätzlich. Bei mehreren teuren Colliderpaaren ist die nötige Aufteilung erheblich einfacher als innerhalb eines einzigen dominierenden Paars.**

### Die konkrete Grenze im vorhandenen Rapier-Pfad

Im geprüften `contacts.rs` steht eine feste Paketgröße **`BLOCK = 64`**. Der Broadcast auf mehrere Worker erfolgt erst bei **mehr als 64 geeigneten Aktualisierungskandidaten**. Die betreffenden Dateien sind in den geprüften Tags 0.36.0 und 0.36.1 identisch. [Quelle: Kontaktverteilung in 0.36.1](https://github.com/dimforge/rapier/blob/v0.36.1/src/geometry/narrow_phase/contacts.rs)

Daraus ergibt sich für diesen Durchlauf:

| Aktualisierungskandidaten | Verfügbare Pakete |
|---:|---|
| 1 bis 64 | Ein serieller Durchlauf |
| 65 | Zwei Pakete mit 64 und 1 Paar |
| 128 | Zwei Pakete mit je 64 Paaren |
| 256 | Vier Pakete |
| 384 | Sechs Pakete |

Gezählt werden **Colliderpaare**, nicht Voxel oder Kontaktpunkte. Ein Körperpaar mit je einem großen Voxels-Collider bleibt ein Paar. Die Tabelle beschreibt mögliche Arbeitspakete; gleichmäßige Auslastung folgt daraus nur bei passenden Kosten pro Paket. [source](https://docs.rs/rapier2d/latest/src/rapier2d/geometry/narrow_phase/contacts.rs.html?utm_source=chatgpt.com)

Das ist für eure erste Messung entscheidend: **„Viele Voxelkontakte“ muss nicht „genug parallel verteilte Kontaktjobs“ bedeuten.**

### Was innerhalb eines Voxel-Paars geschieht

Rapier ruft für ein starres Colliderpaar die Parry-Manifold-Berechnung mit dessen eigenem Kontaktzustand und Arbeitsbereich auf. Im geprüften Parry-0.31.1-Pfad werden die betreffenden Voxel beider Formen anschließend in seriellen Schleifen durchlaufen. [Rapier-Aufruf](https://github.com/dimforge/rapier/blob/v0.36.0/src/geometry/narrow_phase/pair_update.rs) · [Parry Voxel gegen Voxel](https://github.com/dimforge/parry/blob/v0.31.1/src/query/contact_manifolds/contact_manifolds_voxels_voxels.rs)

Dabei ist die Reihenfolge relevant: Mehrere Voxel-Treffer können denselben kanonischen Feature-Schlüssel treffen. Der erste Fund legt unter anderem einen Manifold-Ausgabeplatz fest; weitere Funde ergänzen Kontaktmasken. Vorherige Manifolds werden wiederverwendet. Eine Umstellung darf deshalb nicht nur die endgültigen Punktkoordinaten betrachten. [source](https://docs.rs/parry3d/latest/src/parry3d/query/contact_manifolds/contact_manifolds_voxels_voxels.rs.html?utm_source=chatgpt.com)

### Mein Vorschlag für eine gezielte Parallelisierung

Die folgenden Schritte sind **eine technische Ableitung**, keine bereits gemessene Implementierung.

#### Zuerst zwischen Colliderpaaren verteilen

Wenn viele getrennte teure Paare vorliegen, würde ich zunächst **Paketgröße und Aktivierungsschwelle für diese Arbeit anpassen**.

Jeder Job bekommt ein Paar mit seinem eigenen Kontaktcache. Posen und Geometrie bleiben während dieser Stufe unverändert. Zwei Jobs dürfen dabei durchaus denselben Körper berühren, solange sie dessen Zustand nur lesen und jeweils ihren eigenen Paarzustand bearbeiten. Die Wechselwirkung der Kräfte wird danach im Solver behandelt.

Für gleiche Ergebnisse sind vor allem diese Eigenschaften zu erhalten:

- Jedes Paar wird genau einmal bearbeitet.
- Geometrieänderungen werden erst an einer festgelegten Schrittgrenze sichtbar.
- Jeder Job schreibt in eindeutig zugeordnete Ergebnisbereiche.
- Ereignisse und Änderungen an dauerhaften Verwaltungsstrukturen werden in derselben Ordnung übernommen.
- Die Threadzahl beeinflusst die Arbeitsverteilung, nicht die Mathematik.

Der vorhandene Rapier-Pfad unterstützt diesen Ansatz bereits durch sortierte Übernahmen seiner Paarübergänge. Eine kleinere Jobgröße ist deshalb der erste sinnvolle Kandidat, bevor ihr tief in Parrys Voxelalgorithmus eingreift.

#### Erst bei einem dominierenden Paar innerhalb der Parry-Abfrage aufteilen

Hier würde ich die Arbeit anhand **kanonischer Kontaktgruppen** zerlegen:

1. Kandidaten in der Referenzreihenfolge erfassen und mit einer stabilen Fundnummer versehen.
2. Kandidaten mit demselben `workspace_key` gemeinsam behandeln.
3. Je Gruppe denselben ersten Fund und denselben bisherigen Manifold-Zustand verwenden.
4. Unabhängige Gruppen parallel berechnen.
5. Ergebnisse in der ursprünglichen Reihenfolge der ersten Funde übernehmen.

Bitmasken lassen sich kontrolliert zusammenführen. Gleitkommaoperationen, Kontaktreduktion und Entscheidungen bei Gleichstand müssen dagegen ihre festgelegte Reihenfolge behalten.

**Fertige Kontaktpunkte nach Koordinaten zu sortieren genügt nicht.** Damit könnten die sichtbaren Punkte gleich aussehen, während Kontaktidentitäten oder Warmstart-Impulse abweichen und die Simulation erst später auseinanderläuft.

Für diese zweite Stufe würde ich Bitgleichheit zunächst als Abnahmekriterium festlegen. Der Aufbau macht sie möglich, der tatsächliche Nachweis muss am implementierten Pfad erfolgen.

### Welche Beschleunigung rechnerisch möglich wäre

Wenn eure 90 % tatsächlich den parallelisierbaren Anteil der **verstrichenen seriellen Physikzeit** beschreiben, ergibt sich ohne Zusatzkosten:

\[
\frac{T_N}{T_1}=0{,}10+\frac{0{,}90}{N}
\]

| Rechen-Threads | Ideale verbleibende Zeit | Ideale Beschleunigung | Zeitersparnis |
|---:|---:|---:|---:|
| 1 | 100 % | 1,00× | 0 % |
| 2 | 55 % | 1,82× | 45 % |
| 4 | 32,5 % | 3,08× | 67,5 % |
| 6 | 25 % | 4,00× | 75 % |

**Das sind berechnete Obergrenzen, keine erwarteten Messergebnisse.** Hinzu kommen Verteilung, Synchronisation, geordnete Übernahme, Speicherzugriffe und ungleiche Jobkosten. Ein Anteil von 90 % in CPU-Samples genügt allein noch nicht, um diese Rechnung auf die Schrittzeit anzuwenden.

Verursacht beispielsweise ein **unteilbares Paar 60 % der Kontaktarbeit**, bleiben mindestens

\[
0{,}10+0{,}90\cdot0{,}60=0{,}64
\]

der ursprünglichen Schrittzeit übrig. Dann liegt die Grenze bei ungefähr **1,56×**, selbst mit sechs Threads.

Bleiben wegen der vorhandenen Aufteilung sogar die gesamten 90 % Kontaktarbeit seriell, können sechs Threads durch perfekte Verteilung der übrigen 10 % höchstens rund **8,3 % Zeit einsparen**. Genau deshalb muss die erste Messung die Kostenverteilung auf Paare und Pakete zeigen.

---

## 4. Was verliert man bei Einbettung und Geräten ohne Shared Memory?

### Fremde Seiten: Heute differenzierter als bei älteren Anleitungen

Beim klassischen COOP/COEP-Weg muss die einbettende Umgebung mitwirken. Ein gewöhnliches fremdes Portal ohne passende Isolation kann einem eingebetteten Spiel nicht allein durch einen Header im Kinddokument diesen klassischen Weg eröffnen. Hinzu kommt gegebenenfalls die Delegation von `cross-origin-isolated`. [WICG/document-isolation-policy · GitHub](https://github.com/WICG/document-isolation-policy?utm_source=chatgpt.com)

**DIP ändert das für unterstützte Browser:** Ein selbst per DIP isolierter Spiel-Frame benötigt keine COOP/COEP-Umstellung des Portals. Seine eigene DIP-Isolation hängt auch nicht von dessen `allow="cross-origin-isolated"` ab. Das ist sowohl in Chromium als auch in den zugehörigen Plattformtests ausdrücklich berücksichtigt. [chromium.googlesource.com](https://chromium.googlesource.com/chromium/src/%2B/refs/heads/main/content/browser/renderer_host/render_frame_host_impl.cc?pli=1%2F%2F%2F\&utm_source=chatgpt.com)

Die Browserabdeckung muss aber getrennt betrachtet werden:

| Umgebung | Geeigneter Weg |
|---|---|
| Chrome / Edge Desktop | Klassisch COOP/COEP; zusätzlich DIP seit Version 137 |
| Firefox | Wasm-Threads über passende klassische Isolation |
| Safari | Wasm-Threads über passende klassische Isolation |
| Fremdes, nicht isoliertes Portal | DIP auf unterstützten Browsern; sonst serieller Fallback oder separat geöffnete Spielseite |
| In-App-Browser / WebViews | Fähigkeiten und tatsächlichen Poolstart prüfen |

Firefox hat Wasm-Threads bereits mit **Firefox 79 vom 28. Juli 2020** freigegeben. Safari dokumentiert Shared Memory und Wasm-Threading mit COOP/COEP seit **Safari 15.2 vom 13. Dezember 2021**. Die aktuelle Unterstützungsübersicht führt DIP hingegen für stabile Firefox- und Safari-Versionen noch nicht als verfügbar. Fehlende DIP-Unterstützung bedeutet also keine fehlende Wasm-Thread-Unterstützung. [MDN](https://developer.mozilla.org/en-US/docs/Mozilla/Firefox/Releases/79?utm_source=chatgpt.com)

### Die verbleibenden Kosten und Einschränkungen

| Bereich | Konkrete Folge |
|---|---|
| **Fremde Ressourcen** | Unter `require-corp` müssen Freigaben stimmen. Unter `credentialless` werden bei fremden `no-cors`-Ressourcenanfragen Zugangsdaten weggelassen. |
| **Popup-Login und Zahlungen** | `COOP: same-origin` kann die Verbindung zum öffnenden Fenster trennen. DIP erhält diese Kommunikationsmöglichkeit. |
| **Direkter DOM-Zugriff** | DIP-isolierte und nicht isolierte Dokumente können auch bei gleicher Origin ihre bisherige synchrone DOM-Verbindung verlieren. |
| **Portal-Anbindung** | Shared Memory bleibt auf den passenden Agentcluster begrenzt. Die Kommunikation mit einem nicht isolierten Portal erfolgt über normale Nachrichten. |
| **Speicher und CPU** | Zusätzliche Worker benötigen Stacks, lokalen Zustand und Arbeitspuffer. Mehr Threads können die Konkurrenz mit Rendering und anderen Spielaufgaben erhöhen. |
| **Auslieferung und Wartung** | Ihr benötigt einen geprüften Build mit Threads und einen separaten Build ohne gemeinsamen Speicher. |

Die ersten drei Einschränkungen sind in den Browserdokumentationen beschrieben; die Begrenzung des Speicheraustauschs gilt auch dann, wenn zwischen Dokumenten ein Nachrichtenkanal besteht. [web.dev](https://web.dev/articles/cross-origin-isolation-guide?utm_source=chatgpt.com)

DIP ersetzt außerdem keine vorhandenen Einbettungsregeln. Insbesondere gelten zusätzliche COEP-Anforderungen eines bereits isolierten Elternfensters weiter. [WICG/document-isolation-policy · GitHub](https://github.com/WICG/document-isolation-policy?utm_source=chatgpt.com)

### Der richtige Fallback

Ich würde vor dem Laden des Thread-Builds Folgendes prüfen:

- `crossOriginIsolated` im tatsächlichen Spielkontext.
- Wasm-Thread-Unterstützung, beispielsweise über `wasm-feature-detect`.
- Erfolgreiche Initialisierung des Worker-Pools.

Bei einem Fehlschlag wird **ein separat gebautes Wasm ohne Shared Memory** geladen. Der Adapter dokumentiert diese Auslieferung mit zwei Builds. Ein Shared-Memory-Build mit nur einem Worker ersetzt diesen Fallback nicht. [GitHub](https://github.com/RReverser/wasm-bindgen-rayon/blob/main/README.md?utm_source=chatgpt.com)

Auch ohne gemeinsamen Speicher kann die Physik in einem normalen Worker laufen. Weitere unabhängige Aufgaben können andere Worker übernehmen. Verloren geht vor allem der gemeinsame Rust-Heap für diesen Rayon-Pfad.

**Die Physikregeln sollten im Fallback gleich bleiben.** Einen langsameren Rechner würde ich nicht stillschweigend durch größere Zeitschritte oder ausgelassene Kollisionen ausgleichen, wenn Wiederholbarkeit Teil des Weltvertrags ist.

---

## 5. Messplan mit 1, 2, 4 und 6 Threads

Ich würde den Versuch in **Korrektheit, isolierte Physikmessung und integrierten Browserbetrieb** aufteilen.

### A. Vergleichsvarianten festlegen

| Variante | Zweck |
|---|---|
| **S: Serieller Referenzbuild ohne Shared Memory** | Maßstab für Ergebnis und tatsächlich ausgelieferte Laufzeit |
| **M1: Shared-Memory-Build mit einem Worker** | Kosten der geänderten Build- und Ausführungsumgebung sichtbar machen |
| **P1/P2/P4/P6: Unveränderter Rapier-Parallelpfad** | Nutzen des vorhandenen Codes messen |
| **V1/V2/V4/V6: Angepasste Verteilung teurer Kontaktjobs** | Nur hinzufügen, wenn P die relevanten Voxeljobs unzureichend verteilt |

Alle Varianten verwenden denselben Rapier-/Parry-Quellstand, dieselben Patches und dieselben numerischen Einstellungen. Wenn gleichzeitig die Engineversion aktualisiert wird, kommt zusätzlich ein serieller Build der neuen Version dazu. Sonst vermischt ihr Versionsänderungen mit den Auswirkungen der Threads.

**Für die Messnamen bezeichnet N die konfigurierte Rayon-Poolgröße.** UI- und Steuerungs-Worker werden separat ausgewiesen. Zusätzlich sollte die Instrumentierung zeigen, welche Threads in jeder Phase tatsächlich rechnen. Poolgröße und Gesamtzahl aller Browserthreads sind verschiedene Größen.

### B. Szenen wählen, die die Aufteilung prüfen

| Prüffall | Was er aufdecken soll |
|---|---|
| Wenige leichte Kontakte | Grundkosten und unnötiges Aufwecken des Pools |
| Ein sehr teures Voxel-Paar | Grenze der Parallelisierung zwischen Paaren |
| Gleichartige teure Paare mit 32, 64, 65, 128 und 384 Kandidaten | Wirkung der Paketgröße und Aktivierungsschwelle |
| Viele Paare mit stark unterschiedlichen Kosten | Ungleiche Verteilung und lange Restarbeit eines Workers |
| Große zusammenhängende Kontaktszene sowie räumlich getrennte Gruppen | Zusammenspiel von Kontaktberechnung und Solver |
| Einsturz mit wiederholten Schnitten und Aufprall | Hestias tatsächliche Lastspitzen und Änderungen während des Spielens |
| Schlafen, Aufwecken, Trennung, Wiederkontakt und Collideränderung | Fortsetzung mit vorhandenen Kontaktcaches |
| Chunkgrenzen, negative Koordinaten, dünne Kontakte und schnelle Körper | Randfälle eurer Voxel-Patches und CCD |

Die Zahlen in der dritten Zeile müssen sich auf **tatsächlich zur Aktualisierung anstehende Colliderpaare** beziehen. Die Zahl der Körper oder sichtbaren Berührungen wäre dafür ein unzuverlässiger Ersatz.

### C. Korrektheit vor der Leistung abnehmen

Für jeden Prüffall:

1. Identischer Anfangszustand und identische, an Ticknummern gebundene Eingaben.
2. Wiederholte Läufe derselben Konfiguration.
3. Vergleich aller Threadzahlen.
4. Vergleich mit der seriellen Referenz.
5. Bei der ersten Abweichung Tick, Paar, Feld und vorherigen Zustand sichern.

Die Prüfung sollte nach jedem Tick neben Positionen und Geschwindigkeiten auch fortsetzungsrelevante Daten erfassen:

- Schlafzustände und relevante Inselzustände.
- Kontakt- und Manifold-Identitäten sowie ihre wirksame Reihenfolge.
- Warmstart-Impulse und Kontaktcaches.
- Broad-/Narrow-Phase-Zustand.
- CCD-Zustand und ausstehende Weltänderungen.
- Ereignisse in ihrer tatsächlich ausgelieferten Reihenfolge.

**Nur einen Hash der sichtbaren Körperpositionen zu vergleichen ist zu schwach.** Unterschiedliche Caches können erst nach weiteren Schritten zu sichtbaren Abweichungen führen.

Beim Serialisieren dürfen unwichtige Containerdarstellungen normalisiert werden. Eine Reihenfolge, die Solver oder Ereignisverarbeitung beeinflusst, muss dagegen sichtbar bleiben. Für die strenge Abnahme werden Gleitkommawerte bitweise verglichen.

### D. Zeitmessung und Versuchsablauf

Als Startumfang schlage ich **zehn unabhängige Läufe mit jeweils 1.000 gemessenen Ticks pro ausgewählter Kombination** vor. Vorher erfolgen ein identischer Aufwärmabschnitt und die Poolinitialisierung. Das ergibt 10.000 Messpunkte je Konfiguration; zusätzliche Läufe sind nötig, wenn die Unterschiede noch nicht belastbar sind.

Die Reihenfolge der Konfigurationen wird zwischen den Läufen gemischt. Sonst können Aufwärmung, Temperatur und Hintergrundlast systematisch eine Variante bevorzugen.

Die beiden Messarten beantworten unterschiedliche Fragen:

- **Physik ohne Bildausgabe:** Wie stark sinkt die Laufzeit eines vollständigen Schritts einschließlich Verteilung, Warten und Übernahme?
- **Integrierter Browserbetrieb:** Bleibt dieser Vorteil bei gleichzeitigem Rendering, Eingaben, Streaming und Zerstörung erhalten?

Für deinen Windows-Rechner würde ich Chrome und Edge getrennt erfassen. Für die Browserbreite gehört mindestens ein Firefox-Lauf der erfolgreichen Konfiguration dazu. Browserfassung, Buildhash, Energieeinstellung und Hintergrundlast werden mitgespeichert.

Ein Node-Lauf kann die Korrektheitsprüfung ergänzen. Er ersetzt die Messung der Browser-Auslieferung, Workerstarts und integrierten Latenz nicht.

### E. Welche Messwerte benötigt werden

| Messwert | Nutzen |
|---|---|
| **Physikschritt p50, p95 und p99** | Normalbetrieb und Lastspitzen |
| **Kontaktberechnung als verstrichene Zeit** | Tatsächlicher Gewinn im 90-%-Bereich |
| **Anzahl aktualisierter Paare und Pakete** | Erklärung, warum Worker beschäftigt oder untätig sind |
| **Teuerstes Paar und teuerstes Paket** | Erkennung der verbleibenden seriellen Grenze |
| **Verteilung, Wartezeiten und Ergebnisübernahme** | Kosten der Parallelisierung |
| **Framezeit und verfehlte Fristen** | Auswirkung auf sichtbare Flüssigkeit |
| **Eingabe bis bestätigter Welt-/Physikrevision** | Auswirkung auf Hestias Bedienlatenz |
| **Speicherspitze und Poolstartzeit** | Kosten der Auslieferung |

Für die Leistungsentscheidung zählen die verstrichenen Zeiten. Die Summe der CPU-Zeit aller Threads kann steigen, obwohl der Schritt früher fertig wird.

Die ausführliche Zustandsprüfung sollte in separaten Korrektheitsläufen stattfinden. Große Zustandsserialisierungen im gemessenen Tick würden gerade den Vergleich kleiner Laufzeiten verfälschen.

### F. Ab welchem Gewinn würde ich es freigeben?

**Mein Vorschlag für Hestia ist: mindestens 25 % weniger p95-Physikzeit und mindestens 1 ms absolute Ersparnis in den repräsentativen schweren Szenen.** Das ist eine vorgeschlagene Projektentscheidung, keine allgemeine Branchenregel.

Zusätzlich gelten:

- **Keine Ergebnisabweichung** gegenüber der festgelegten seriellen Referenz.
- Keine reproduzierbare Verschlechterung von Frame-p99 oder Eingabe-bis-Commit-p99 um mehr als **5 %**.
- Keine Verletzung des festgelegten Speicherbudgets.
- Der Vorteil bleibt über unabhängige Läufe bestehen und liegt deutlich außerhalb der Messstreuung.

Zwei reine Rechenbeispiele zur Einordnung:

| Beispiel | Entscheidung nach dieser Regel |
|---|---|
| 8,0 ms auf 5,8 ms | 27,5 % und 2,2 ms eingespart: zeitliches Ziel erreicht |
| 2,0 ms auf 1,6 ms | 20 % und 0,4 ms eingespart: kein ausreichender Grund für den Standardbetrieb mit Threads |

**Abbruchbedingung:** Nach dem unveränderten Parallelpfad und höchstens einer gezielten Anpassung der Jobverteilung würde ich den Versuch beenden, wenn die relevante p95-Ersparnis unter **15 % oder unter 0,5 ms** bleibt. Bei Ergebnisabweichungen wird zunächst die erste Divergenz geklärt; Leistungswerte dieses fehlerhaften Pfads rechtfertigen keine Freigabe.

Für die Threadzahl würde ich die kleinste Konfiguration wählen, die das Ziel erreicht. **Sechs Worker würde ich gegenüber vier nur bevorzugen, wenn sie noch mindestens 10 % zusätzliche p95-Physikzeit einsparen und die übrigen Latenzen nicht verschlechtern.**

Der konkrete erste Arbeitsschritt für Hestia ist damit überschaubar: **Paarzahl, Kosten je Voxel-Paar und Kosten der vorhandenen 64er-Pakete erfassen.** Daraus lässt sich entscheiden, ob der vorhandene Rapier-Pfad genügt, kleinere Kontaktjobs ausreichen oder die Arbeit innerhalb eines einzelnen Parry-Paars zerlegt werden muss.
