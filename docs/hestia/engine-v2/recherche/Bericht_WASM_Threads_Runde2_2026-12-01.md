# Hestia Engine V2: Threads im WASM-Kern

**Belegt, Vorgaben und geprüfter Stand:** **1. Dezember 2026**. Gegenstand: Rust-Kern, Rapier 0.36.0 R03, Parry 0.31.1 mit Hestia-Patches, feste 60 Simulationsschritte je Sekunde. Ziel: bitgleiche Wiedergabe je WASM-Datei in Chrome und Edge unter Windows. [Q1] [Q7]

## Ergebnis und Beleggrenzen

**Annahme, Empfehlung:** Für den Produktionskern empfehle ich zuerst harte, wiederaufnehmbare Arbeitsgrenzen. Parallel dazu lohnt der vorbereitete Versuch mit echten Threads und Rapier. Mehrere unabhängige Worker sind vor allem für Netzbau und andere vorbereitende Arbeiten sinnvoll. Sie lösen den Engpass einer gemeinsamen Physikwelt nicht automatisch.

**Belegt:** Die beiden verfehlten Lastfälle haben unterschiedliche Ursachen. Im dokumentierten Dachschritt dauern Einreihen und Suchaufbau zusammen 33,09 von 37,14 ms. Beim Kugelfall dominieren in getrennten Diagnosefenstern die Rapier-Aufrufe. Die pauschale Aussage „90 Prozent der Schrittzeit sind Kontakte“ trifft deshalb nicht auf beide Fälle zu. [Q1] [Q2] [Q3] [Q4]

**Belegt:** Rapier 0.36 unterstützt die Kombination `parallel` und `enhanced-determinism`. Die aktuelle Dokumentation verspricht identische Ergebnisse für verschiedene Threadzahlen. Das unterscheidet sich von älteren Rapier-Versionen. Die Zusage ersetzt die Prüfung des vollständigen Hestia-Zustands nicht. [Q7] [Q8] [Q9]

**Belegt:** Das Repository wurde nur gelesen. Festgehaltener Kernstand ist Commit `8810aafa07e7d8805c9b00277ff18f2e79d4204e`. Der zuerst gelesene Gesamtstand lag bei `396fbe69d3a4248a170438b2792e910a35d112fc`; ein später gelesener Nachtrag bei `68229ee71fd3b7c7d8f42acb095532be6b511dcc` enthält denselben Messbefund und einen bereits angestoßenen Browser-Threadversuch ohne Ergebnis. Historische Messungen, eigene Funktionsprüfungen und Rechnungen sind unten getrennt. [Q1]

**Belegt:** „Belegt“ bedeutet hier: im genannten Quelltext, Primärdokument oder ausgeführten Prüflauf nachvollzogen. Bei übernommenen Messungen steht ausdrücklich, wer beziehungsweise welcher Bericht sie liefert. „Gerechnet“ bezeichnet Ableitungen aus diesen Angaben. „Annahme“ kennzeichnet Entwürfe, Empfehlungen und noch ungemessene Erwartungen. Quellen mit Datum stehen am Ende; bei laufend gepflegter Dokumentation ist der Abrufstand 01.12.2026 angegeben.

## 1. Rust, WASM und Werkzeugkette

### Braucht ihr Nightly?

**Belegt:** Für den dokumentierten Weg aus Rust-Standardbibliothek, Rayon und `wasm-bindgen-rayon` weiterhin ja. Es werden ein fest gewähltes Nightly-rustc, Nightly-Cargo, `rust-src` und ein Neubau der Standardbibliothek benötigt. Cargo führt `build-std` weiterhin als instabile Funktion. Rust 1.97.1 bleibt für den bisherigen Bau ohne Threads verwendbar. Das ist keine Aussage, dass jede denkbare handgeschriebene WASM-Threadlösung Nightly benötigen müsste. [Q10] [Q11] [Q12]

**Belegt:** Beim Ziel `wasm32-unknown-unknown` erzeugt `std::thread::spawn` nicht einfach einen Browser-Worker. Der Rayon-Adapter übernimmt den Start von Web Workern und gibt ihnen dasselbe WASM-Modul und denselben geteilten linearen Speicher. Atomare WASM-Anweisungen allein reichen dafür nicht. Auch die Standardbibliothek muss für diese Verwendung gebaut werden. [Q10] [Q11] [Q12]

**Belegt:** Im Rust-Tag 1.97.1 sind `bulk-memory` und `mutable-globals` für das generische WASM-Ziel bereits standardmäßig aktiv. `atomics` gehört nicht zu diesem Standardprofil. Im Versuch werden die relevanten Schalter trotzdem ausdrücklich gesetzt, damit der Bau nachvollziehbar bleibt. [Q10]

**Belegt, Aufbau des gelieferten Versuchs:** Beide Varianten werden mit **demselben** `nightly-2026-11-30` gebaut. Hier meldete es `rustc 1.102.0-nightly (2be539647 2026-11-29)`. Dadurch wird ein Vergleich von Threadzahl und Ausführungspfad nicht gleichzeitig zu einem Vergleich zwischen Rust 1.97 und einem neueren Compiler. Der Versuch aktualisiert euren Produktionskern nicht. Ein Vergleich gegen die vorhandene 1.97-WASM bleibt ein zusätzlicher Integrationsversuch. [Q20]

**Belegt, Baukonfiguration des Versuchs:** [Q20]

| Bestandteil | Festlegung |
|---|---|
| Ziel | `wasm32-unknown-unknown` |
| Rust | `nightly-2026-11-30`, einschließlich `rust-src` |
| Standardbibliothek | `-Z build-std=panic_abort,std`, in beiden Varianten |
| Bindings und CLI | jeweils exakt `0.2.130` |
| Rayon-Adapter | exakt `wasm-bindgen-rayon = 1.3.0`, Merkmal `no-bundler` |
| Rayon | exakt `1.11.0`, weitere Abhängigkeiten im Lockfile |
| Gemeinsame numerische Einstellung | standardmäßig `enhanced-determinism`, kein `simd8`, kein `relaxed-simd` |
| Thread-Variante | zusätzlich `rapier3d/parallel` und `+atomics` |
| Ausgabe | `wasm-bindgen --target web` |

**Belegt:** Der Thread-Bau setzt außerdem `+bulk-memory,+mutable-globals`, importierten geteilten Speicher, eine maximale Speichergröße und die TLS-Exports. Die konkrete, hier verwendete Linkerkonfiguration steht in `scripts/build.py`: [Q20]

```text
-C target-feature=+atomics,+bulk-memory,+mutable-globals,-simd128,-relaxed-simd
-C link-arg=--shared-memory
-C link-arg=--import-memory
-C link-arg=--max-memory=1073741824
-C link-arg=--export=__wasm_init_tls
-C link-arg=--export=__tls_size
-C link-arg=--export=__tls_align
-C link-arg=--export=__tls_base
-C link-arg=--export=__heap_base
```

**Belegt:** Der Wert 1.073.741.824 ist die deklarierte obere Grenze des linearen Speichers, keine Aussage über den tatsächlich belegten Speicher. `__heap_base` ist vorsorglich entsprechend dem offiziellen Parallelbeispiel exportiert. Bei Bindgen 0.2.130 ist dieser Export nicht mehr die Grundlage seiner internen Thread-Speicherreservierung. Er sollte deshalb nicht als universell zwingende Voraussetzung dieser Version dargestellt werden. [Q13]

### Was kann wasm-bindgen 0.2.130?

**Belegt:** Die Version vom 30.10.2026 enthält die Verarbeitung geteilter WASM-Speicher und der Thread-/TLS-Hilfen. Crate und CLI müssen zum selben Bindgen-Schema passen; im Paket sind beide exakt gepinnt. `wasm-bindgen` erzeugt daraus Bindings, übernimmt aber weder eure Arbeitsverteilung noch die deterministische Zustandsübernahme. [Q13]

**Belegt:** Die am Stichtag veröffentlichte Adapterversion ist `wasm-bindgen-rayon 1.3.0` vom 21.12.2024. Ihr Abhängigkeitsbereich `wasm-bindgen ^0.2.99` lässt 0.2.130 zu. Das veröffentlichte README nennt einen älteren getesteten Nightly-Stand; das Maintainer-README wurde später ergänzt. Eine kompatible Versionsangabe allein ist noch kein erfolgreicher Browserlauf. [Q11]

**Belegt:** Nach der WASM-Initialisierung muss `await initThreadPool(n)` abgeschlossen sein. Erst danach darf ein Rayon-Aufruf beginnen. Im Browser wird nicht `PhysicsWorld::configure_thread_pool(n)` benutzt: dessen normaler Rust-Threadstarter ist kein Ersatz für den Browser-Adapter. Der Versuch lässt Rapier den bereits eingerichteten globalen Rayon-Pool verwenden. [Q11] [Q15]

## 2. Browser, Header und Vite

### Der übliche Weg

**Belegt:** Geteilter Speicher benötigt im normalen Webbetrieb einen sicheren Kontext und wirksame Cross-Origin Isolation. HTTPS erfüllt die erste Voraussetzung; `localhost` beziehungsweise die Loopback-Adresse sind für lokale Entwicklung vorgesehen. Der übliche Headerweg lautet: [Q14]

```http
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

**Belegt:** `COOP: same-origin` kann die bisherige Verbindung zu fremden Popups trennen. `COEP: require-corp` verlangt für entsprechend geladene fremde Ressourcen passende Freigaben durch CORS oder CORP. Fremde Skripte, Bilder, WASM-Dateien, Worker und eingebettete Inhalte müssen zur gewählten Auslieferung passen. Die Isolation ist nicht durch ein JavaScript-Flag ersetzbar. [Q14]

### Der einfachere Chromium-Weg

**Belegt:** Chrome dokumentiert Document Isolation Policy ab **Desktop-Version 137**, veröffentlicht im Entwicklerbeitrag vom **01.05.2025**. Microsoft nennt sie für **Edge 137 vom 29.05.2025**. Für eure beiden Zielbrowser gibt es damit eine einfachere Alternative: [Q16] [Q17]

```http
Document-Isolation-Policy: isolate-and-require-corp
```

**Belegt:** DIP isoliert das betreffende Dokument beziehungsweise Frame und erzwingt nicht dieselbe Popup-Trennung und dieselben Anforderungen an untergeordnete Frames wie die Kombination aus COOP und COEP. Für fremde Unterressourcen bleiben Regeln bestehen. `isolate-and-credentialless` ist eine zweite Variante; sie entfernt bei betroffenen Cross-Origin-No-CORS-Anfragen Zugangsdaten. Das kann das Verhalten solcher Ressourcen verändern. DIP ist im veröffentlichten WICG-Dokument ein Entwurf, kein allgemeiner W3C-Standard. [Q16] [Q17] [Q18]

**Annahme, Empfehlung:** Für den ersten reproduzierbaren Versuch COOP/COEP verwenden und DIP separat prüfen. Für eure auf Chrome/Edge begrenzte Anwendung ist DIP ein plausibler Produktionsweg. Maßgeblich sind der tatsächlich gestartete Worker-Pool und sein geteilter WASM-Speicher. Eine Versionsnummer oder ein vorhandener `SharedArrayBuffer`-Name allein genügt nicht als Funktionsnachweis.

### Entwicklung und statische Auslieferung

**Belegt:** Bei Vite gehören die Header in `server.headers` für Entwicklung und `preview.headers` für die Vorschau. `vite build` schreibt statische Dateien; deren spätere HTTP-Header setzt der Webserver, CDN oder Reverse Proxy. Ein statischer Host reicht aus, wenn er diese Header setzen kann. [Q19]

**Belegt:** Der Adapter unterstützt Vite und bietet für Auslieferung ohne Bundler das Merkmal `no-bundler`. Genau dieses verwendet das Paket. Es liefert die erzeugten Moduldateien und den verschachtelten Worker-Helfer unverändert aus. Bei einer Vite-Integration müssen diese Einstiegspunkte und relativen Assetpfade weiterhin erreichbar sein; die Header allein bauen noch keinen Threadpool. [Q11] [Q20]

```ts
import { defineConfig } from "vite";

const isolationHeaders = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
};

export default defineConfig({
  server: { headers: isolationHeaders },
  preview: { headers: isolationHeaders },
});
```

**Annahme, Auslieferungsvertrag:** HTML, Modul-Worker, Adapterdateien und WASM zunächst von derselben Origin ausliefern. Bei der Abnahme sowohl die Fenster- als auch die Worker-Umgebung prüfen: sicherer Kontext, Isolation, echter Poolstart, `memory.buffer instanceof SharedArrayBuffer`. Bei der Einbettung in fremde Seiten außerdem die wirksamen Frame- und Permissions-Regeln prüfen. Das Paket bietet `--policy coop-coep`, `--policy dip` und `--policy none`, um diese Fälle getrennt durchzuführen.

**Annahme, Rückfall:** Eine zweite, wirklich serielle WASM-Datei bleibt sinnvoll. Der Thread-Bau mit einem einzigen Rayon-Worker benötigt weiterhin geteilten Speicher und hat zusätzlichen Aufwand. Für eine gespeicherte Aufzeichnung darf jedoch nicht still auf eine andere WASM-Datei gewechselt werden. Der vorhandene Replay-Vertrag bindet die Aufzeichnung an ihren WASM-Hash. Eine neue Sitzung kann die serielle Variante wählen; ein altes Replay braucht die passende Datei oder eine ausdrücklich geprüfte Migration. [Q6]

## 3. Rapier und Parry: Parallelität und Bitgleichheit

### Läuft `parallel` unter WASM?

**Belegt:** `rapier3d/parallel` schaltet Rayon, `std` und `parry3d/parallel` ein. Im geprüften Quellstand ist dieser Weg nicht grundsätzlich auf native Ziele beschränkt. Zusammen mit einem korrekt gestarteten WASM-Rayon-Pool ist das der vorgesehene Ansatz für einen eigenen Browserbau. Der erfolgreiche Bau ist von der noch ausstehenden Browserausführung zu unterscheiden. Ein übliches vorgebautes Rapier-JavaScript-Paket ist dadurch nicht automatisch ein Thread-Bau. [Q7] [Q11]

**Belegt, Quellstand 01.12.2026:** Die Parallelität umfasst mehrere Abschnitte. Sie bedeutet nicht, dass jede Schleife darin aufgeteilt wird. [Q7] [Q8]

| Abschnitt | Tatsächlich vorhandene Aufteilung |
|---|---|
| Grobphase | Arbeit an geänderten Kollisionsformen, Baumoperationen und Kandidatenpaaren |
| Kontaktberechnung | Unabhängige zu aktualisierende Paare |
| Löser | Gestufte Arbeit mit geordneten Gruppen und Synchronisationspunkten, auch innerhalb einer großen zusammenhängenden Kontaktgruppe |
| CCD | Abfragen für geeignete bewegte Körper; keine allgemeine Freigabe für jede Form |
| Parry | Unter anderem parallele Baumoperationen; die untersuchte Voxel-Paarabfrage selbst bleibt seriell |

**Belegt:** In `narrow_phase/contacts.rs` beträgt die Paketgröße **64 Kontaktpaare**. Erst bei mehr als 64 zu aktualisierenden Kandidaten verwendet dieser Pfad den parallelen Broadcast. Die Worker holen feste Pakete über einen atomaren Zähler. Die nachfolgenden ordnungsabhängigen Listen werden sortiert. Ein Paket enthält also 64 Paare, nicht 64 Voxel oder Kontaktpunkte. [Q8]

**Gerechnet:** 500 tatsächlich zu aktualisierende Paare ergeben acht Pakete. Das wäre grundsätzlich genug für mehrere Worker, garantiert aber keine gleichmäßige Verteilung: Ein einziges teures Voxel-Paar kann viel länger dauern als viele einfache Paare. Die Zahl aller vorhandenen oder wachen Kontakte ist außerdem nicht automatisch die Länge der Aktualisierungsliste.

**Belegt:** Hestia führt bei Bauwerken bis zu acht globale Kollisionsteilschritte aus. Jeder Teil ruft die Physik erneut auf, und das Ergebnis eines Teils beeinflusst den nächsten. Diese Teile können deshalb nicht einfach gleichzeitig für dieselbe Welt berechnet werden. Im eingebundenen Fork sind Voxelformen von den gewöhnlichen CCD-Sweeps ausdrücklich ausgeschlossen. „CCD parallel“ beseitigt Hestias eigene Teilschritte daher nicht. [Q4] [Q5]

### Feste und verschiedene Threadzahlen

**Belegt:** Die Dokumentation für Rapier 0.36 verspricht, dass der parallele Löser dieselben Ergebnisse wie der serielle liefert und diese nicht von der Poolgröße abhängen. Die Tests `thread_count_determinism.rs` und `parallel_path_parity.rs` sind auch in eurer eingebundenen Kopie vorhanden. Der erste braucht `parallel`; der Vergleich zwischen getrennten Builds verwendet einen festen Referenzhash mit `enhanced-determinism`, `serde-serialize` und vier SIMD-Spuren. Feste Arbeitseinteilung für das Solverlayout und sortierte Zustandsübergänge sind erkennbare Mechanismen. Diese Tests sind kein Nachweis für jedes numerische Profil des heutigen Hestia-Kerns. [Q8] [Q9]

**Belegt:** Der heutige Hestia-Kern aktiviert weder `parallel` noch `enhanced-determinism`. Die beiden eigenen Patches betreffen gezieltes Wecken und die Voxel-Kontaktberechnung. Sie machen die Upstream-Zusage nicht gegenstandslos, erweitern aber den zu prüfenden Code. Der vorhandene direkte Kontaktvergleich deckt 12 Bilder und 45 Kontakte im vorgesehenen Zellraster ab, keinen beliebigen Parallelzustand. [Q7]

**Annahme, Abnahmebedingung:** Für Hestia müssen gleiche Eingabeschritte, gleiche Anlage- und Löschreihenfolge, gleiche Arbeitsgrenzen und dieselbe WASM-Datei bei 1, 2, 4 und 8 Pool-Workern dieselben Zustandsfolgen ergeben. Mehrfach neu gestartete Worker prüfen Wiederholbarkeit. Vergleiche zwischen serieller und Thread-Datei sind zusätzlich sinnvoll, gehören aber zu zwei verschiedenen Dateien und damit zu einem stärkeren Vertrag als bisher.

**Belegt, zusätzlicher Quellbefund:** Zwei parallele Körperdurchläufe in `physics_pipeline/solve.rs` und `substep.rs` verwenden Pakete von 256 Handles. Jeder Job erzeugt aus demselben `AtomicPtr` eine veränderbare Referenz auf das gesamte `RigidBodySet`, im zweiten Pfad auch auf das gesamte `ColliderSet`. Erst danach werden die einzelnen Einträge ausgewählt. Die Rust-Referenz verlangt für solche `&mut`-Referenzen Exklusivität. Die kleinen 24- und 96-Körpertests erreichen hier nur ein Paket. Der betreffende Körperdurchlauf ist auch im Upstream-Tag v0.36.0 enthalten; er stammt nicht aus den beiden beschriebenen Hestia-Patches. [Q8] [Q21]

**Annahme, begründetes offenes Risiko:** Die getrennten Körperkennungen begründen die Exklusivität der vorher erzeugten, überlappenden Set-Referenzen nicht hinreichend. Das ist ein statisch gefundenes Risiko für undefiniertes Verhalten im vorhandenen Parallelpfad, kein hier beobachteter Absturz oder Ergebnisfehler. Vor einer Produktionsfreigabe muss dieser Zugriff fachlich geklärt beziehungsweise in nachweislich disjunkte Zugriffe überführt werden. Auch gleiche Prüfsummen eines großen Versuchs ersetzen diese Klärung nicht. [Q21]

### `enhanced-determinism` und SIMD

**Belegt:** Seit der in Rapier 0.35 eingeführten Umstellung kann `enhanced-determinism` mit `parallel` kombiniert werden. Die alten Merkmale `simd-stable` und `simd-nightly` wurden entfernt. Der Löser arbeitet standardmäßig mit vier SIMD-Spuren über `wide`, das bei fehlenden passenden Anweisungen auf skalare Ausführung zurückfällt. Das optionale Merkmal `simd8` ist mit `enhanced-determinism` unvereinbar. [Q9]

**Belegt:** Die vier Spuren des Löserlayouts und der Compiler-Schalter `+simd128` sind unterschiedliche Dinge. Die Aussage „Determinismus verbietet jedes SIMD“ ist für diese Version falsch. Der Quellstand besitzt auch Tests für die numerischen Backends. Eure vorhandenen skalaren und SIMD-WASM-Dateien ohne `enhanced-determinism` sind trotzdem nicht nachträglich als austauschbare Replay-Dateien bewiesen. [Q1] [Q9]

**Annahme, Empfehlung:** Zuerst dasselbe numerische Profil vergleichen. Der Versuch verwendet standardmäßig `enhanced-determinism` und deaktiviert explizit `simd128` sowie `relaxed-simd`. `--simd` baut beide Varianten gemeinsam mit `simd128`; `--current-math` baut beide ohne `enhanced-determinism`. Diese Varianten getrennt archivieren und anhand ihrer WASM-Hashes vergleichen. Kein zufälliges Zusammenwerfen von skalaren, SIMD-, alten und neuen Compilerbauten.

**Belegt:** Hestias `state_hash` aus 2.3d enthält inzwischen unter anderem Posen, Geschwindigkeiten, Aktivierungszustände, Kontakte, Warteschlangen, Arbeitscursor und Material-/Partikelhistorie. Die frühere Kritik, dass Geschwindigkeiten und Warteschlangen fehlen, galt für 2.3c. Für diesen Auftrag wäre sie veraltet. [Q6]

## 4. Wohin die Zeit im Kern geht

### Die beiden formalen Fehlschläge

**Belegt, übernommene Messungen vom 30.11.2026:** `ZEITMESSUNG.md` dokumentiert zwei Reihen mit derselben nativen Windows-EXE, SHA-256 `633b14220dbfbc56fb5aaec783948bec881072ac8ccc0b8ecff3df1706856ea0`. **An diesen Zahlen war kein Browser beteiligt.** CPU-Modell und Stromquelle je Fall sind aus den eingesehenen Dateien nicht eindeutig zu bestimmen; die dafür vorgesehenen Hostprotokolle nennt der Bericht im Export. Sie werden hier nicht durch die Angaben eines anderen Laufs ersetzt. [Q2] [Q3]

| Belegt, Reihe 1 / Reihe 2 | Längster Schritt | Schlechtestes gleitendes 60er-Mittel | Schritte über 16,7 ms / über 25 ms |
|---|---:|---:|---:|
| 600 Dachschnitte | 37,14 / 34,64 ms | 7,62 / 7,69 ms | 15 / 14 beziehungsweise 2 / 2 |
| 120 Kugeln, einschließlich Nachlauf | 22,28 / 21,28 ms | 13,36 / 13,36 ms | 7 / 4 beziehungsweise 0 / 0 |

**Belegt:** Die Dachschnitte verfehlen die Spitzengrenze. Die Kugeln verfehlen die Grenze für das 60-Schritte-Fenster. Die Abnahme verwendet 25 ms als zulässige Spitze und 8 ms für dieses gleitende Mittel; Überschreitungen der nominellen 16,7 ms werden zusätzlich gezählt. Der Kugelfall umfasst 60 Vorlauf-, 1.200 Eingabe- und 600 Nachlaufschritte. Bewertet werden alle 1.860 Schritte. [Q2] [Q3]

**Belegt:** Der Gesamtstand nennt für S/M zusätzlich den strengeren 16,7-ms-Richtwert. Die 25-ms-Abnahme ist daher keine allgemeine Freigabe beliebiger 25-ms-Schritte. Die dokumentierte höchste fremde CPU-Last beträgt beim Dach 31,81/24,19 Prozent, bei den Kugeln 20,81/16,25 Prozent. Das begrenzt die Übertragbarkeit der Reihen; die gleichen Endprüfsummen belegen keinen gleichen Zeitverlauf. [Q1] [Q2] [Q3]

### Dach: eigene Vorarbeit

**Belegt:** Für Schritt 587 der finalen Dachreihe ist die Zerlegung dokumentiert: [Q4]

| Arbeit | Zeit | Gerechneter Anteil |
|---|---:|---:|
| Abgetrennte Teile einreihen | 25,26 ms | 68,01 % |
| Suche aufbauen | 7,83 ms | 21,08 % |
| Gesamter Rest, einschließlich Physik | 4,05 ms | 10,90 % |
| Gesamt | 37,14 ms | 100 % |

**Belegt:** `queue_disconnected` berechnet je Fragment Ablösealter und Mindestabstand, sortiert die Fragmente, sammelt ihre Blöcke und kann bereits vorgemerkte Freigaben erneut ungültig machen. `fragment_distance` vergleicht belegte Fragmentzellen mit allen gesammelten Eingriffszentren. Sein eigener Anteil an den 25,26 ms ist nicht gemessen. Die in dieser Funktion aufgerufene Invalidation steckt bereits in ihrer Zeit und darf nicht erneut dazuaddiert werden. [Q5]

**Gerechnet:** Selbst das vollständige Wegfallen des gesamten 4,05-ms-Rests ließe **33,09 ms** übrig. Damit kann eine reine Rapier-Beschleunigung diesen dokumentierten Dachschritt nicht unter 25 ms bringen. Nötig sind mindestens 12,14 ms Ersparnis. Würde ausschließlich das Einreihen verbessert, müsste dessen Zeit um mindestens 48,06 Prozent sinken.

### Kugeln: viel Physik und wiederholte Teilaufrufe

**Belegt:** Die finale Tabelle liefert für ihr 13,36-ms-Fenster keine passende Phasenzerlegung. Deshalb darf dort nicht einfach ein angenommener Kontaktanteil eingesetzt werden. In getrennten archivierten Diagnosebauten lassen sich dagegen Gesamtzeit und Rapierzeit für genau dasselbe Fenster nachrechnen. [Q4]

| Gerechnet aus den vorhandenen Diagnoserohdaten | Fenster | Gesamt je Schritt | Rapier je Schritt | Rapieranteil | Mittlere Physik-Teilschritte |
|---|---|---:|---:|---:|---:|
| Früher instrumentierter Kugellauf | 242–301 | 15,9818 ms | 14,0934 ms | 88,18 % | 6,283 |
| Winkeldiagnose, Lauf 1 | 248–307 | 11,0459 ms | 10,0786 ms | 91,24 % | 3,750 |
| Winkeldiagnose, Lauf 2 | 248–307 | 11,1823 ms | 10,1148 ms | 90,45 % | 3,750 |

**Belegt:** `physicsMs` umfasst die Rapier-Aufrufe einschließlich Abschluss des gezielten Weckens. Der größere Abschnitt `physicsStepMs` enthält zusätzlich Hestias Sweep-Entscheidung, Aufprallbeobachtung und Prüfung der Eindringtiefe. „Rapieranteil“ ist deshalb auch hier nicht identisch mit einem einzeln gemessenen Kontaktanteil. [Q5]

**Belegt:** Im ersten Winkeldiagnoselauf entstand die höchste Einzelspitze durch Suchaufbau und Einreihen: 12,57 plus 6,12 von 21,32 ms; Rapier benötigte dort nur 1,20 ms. Threads können also ein langes Lastfenster verkürzen und trotzdem einzelne Spitzen übrig lassen. [Q4]

### Welche Obergrenzen folgen daraus?

**Gerechnet:** Für eine gemessene Gesamtzeit `T` und einen vollständig parallelisierbaren Anteil `P` lautet die ideale Grenze:

```text
T(n) = T - P + P/n
Beschleunigung(n) = T / T(n)
```

**Annahme innerhalb dieser Rechnung:** Kein Aufwand für Worker, Speicherzugriffe, Synchronisation oder Zusammenführen; perfekte Verteilung. Das sind absichtlich günstige Obergrenzen für den jeweiligen Schritt beziehungsweise das jeweilige Fenster, keine gemessenen Beschleunigungen. Ein anderes Fenster kann danach zum teuersten werden.

| Gerechnete ideale Gesamtbeschleunigung | 2 Worker | 4 Worker | 8 Worker | Unendlich viele |
|---|---:|---:|---:|---:|
| Dach: höchstens der gesamte 4,05-ms-Rest | höchstens 1,06× | höchstens 1,09× | höchstens 1,11× | höchstens 1,12× |
| Dach: vollständige 25,26-ms-Einreihung | 1,52× | 2,04× | 2,47× | 3,13× |
| Dach: Einreihung plus Suchaufbau | 1,80× | 3,01× | 4,54× | 9,17× |
| Kugeln: Rapier im ersten Winkeldiagnosefenster | 1,84× | 3,17× | 4,96× | 11,42× |

**Gerechnet:** Die finale Kugelabnahme braucht von 13,36 auf 8 ms eine Ersparnis von **5,36 ms beziehungsweise 40,12 Prozent**, also **1,67-fache Gesamtbeschleunigung**. Für genau dieses finale Fenster ist ohne passende Phasenmessung keine belastbare numerische Thread-Prognose möglich.

**Belegt, Datenlücke:** Für den Netzbau, die künftige Schuttschicht und den isolierten Anteil der Standprüfung gibt es in diesen finalen Abnahmefenstern keine passende Aufteilung. Eine gemeinsame Prozentprognose für diese Aufgaben wäre deshalb nicht aus den vorhandenen Daten belegt. [Q2] [Q3] [Q4]

### Bereits vorhandener nativer Threadversuch

**Belegt als Bericht des Planers vom 01.12.2026, nicht hier nachgemessen:** Im Gesamtstand steht ein Linux-Versuch auf einem gemeinsam genutzten Rechner mit vier Kernen, je ein Lauf, Basis `d9a4b2dc`. Das exakte CPU-Modell dieses Versuchs und die einzelnen Schrittdateien waren nicht auffindbar. Die dortige Änderung war das Aktivieren von `parallel`. Für den Kugellauf nennt der Bericht: [Q1]

| Übernommene Kennzahl | Seriell | 2 Threads | 4 Threads |
|---|---:|---:|---:|
| Summierte Rapier-Wandzeit | 12,8 s | 9,8 s | 8,9 s |
| Rapier-p95 | 24,5 ms | 15,1 ms | 13,5 ms |
| Schlechtestes 60er-Mittel des Schritts | etwa 27 ms | 15,6 ms | 15,2 ms |

**Belegt als Planerbericht:** Die Weltprüfsummen waren über neun Fälle bei seriell, zwei und vier Threads gleich; im Kugelfall auch mit einem Rayon-Thread. Mit einem Rayon-Thread war der parallele Bau etwa 20 Prozent langsamer. Die Dachspitze blieb bei ungefähr 57 ms. Diese Angaben stützen den nächsten kontrollierten Versuch, sind aber weder Browserwerte noch eine Abnahme auf euren Zielrechnern. [Q1]

### Warum das Arbeitsbudget noch nicht hart ist

**Belegt:** `WorkBudget::charge` kann die Grenze überschreiten; nur `try_charge` prüft vorher. Direkte Eingriffe werden bearbeitet, bevor ihre entfernten Zellen abgerechnet werden. Suchanlage, Sortierung, Einreihen, Invalidation und verschiedene Abschlussarbeiten sind nicht durchgehend in wiederaufnehmbare Einheiten zerlegt. Bei bestimmten Transfers wird Arbeit über mehrere Schritte vorausbezahlt, die eigentliche große Änderung erfolgt trotzdem am Stück. `take_changes`, Datenübertragung und Netzbau liegen zudem teilweise außerhalb des gemeldeten Kernschritts. [Q5]

**Belegt:** Die konkrete Regel verwendet regulär 6.000 Einheiten und außerhalb der Haufenszene 3.000 bei mindestens 80 zuvor wachen Körpern. Beim Szenenaufbau wird die Standprüfung mit `usize::MAX` ausgeführt. Eine kleinere Zahl im Schrittbudget macht diese unportionierten Pfade nicht automatisch begrenzt. [Q5]

**Annahme, notwendiger Umbau:** Eingänge und ausstehende Arbeiten begrenzen, jede teure Phase portionieren, Mindestbedienung für konkurrierende Aufgaben festlegen und tatsächliches Aufgabenalter messen. Vorbereitungen dürfen mehrere Schritte brauchen; die sichtbare und physikalische Welt bleibt bis zur geordneten Übernahme konsistent. Ein Budget für Arbeitseinheiten ist eine Grenze für die zugelassene Arbeit. Eine absolute Millisekundengarantie entsteht daraus auf einem durch Betriebssystem und Browser unterbrechbaren Rechner nicht.

**Annahme, Grenze von A:** Das äußere Arbeitsbudget kann einen begonnenen Rapier-Schritt nicht sinnvoll nach Ablauf einer Frist abbrechen. Für beherrschbare Physiklast braucht ihr zusätzlich Grenzen für zugelassene aktive Körper, Formkomplexität und Kontaktarbeit oder eine einfachere Schuttsimulation. Solche Zulassungsregeln müssen feste Spielregeln sein und in den Replayzustand eingehen. Allein weniger Brucharbeit pro Schritt löst den Kugelfall nicht sicher.

### Was deterministisch parallel vorbereitet werden kann

**Annahme, Entwurf auf Grundlage der gelesenen Funktionen:**

| Bereich | Feste Aufteilung | Geordnete Übernahme und verbleibende Abhängigkeit |
|---|---|---|
| Zusammenhang | Lokale Komponenten je 16³-Block auf einer festen Weltrevision | Grenzverbindungen in fester Reihenfolge; kleinste Zellkennung als eindeutiger Vertreter |
| Standprüfung | Unabhängige Komponenten oder feste Teilmengen ihrer Merkmale | Kontaktflächen und Hülle kanonisch zusammenführen; Schwerpunktberechnung in fester numerischer Reihenfolge; weitere Standrunde erst nach dem vorherigen Bruch |
| Einreihen | Mindestabstand, Ablösealter und Blockmenge je Fragment | Bisherigen Schlüssel aus Alter, Distanz und erster Zelle beibehalten; Invalidation und Zellbesitz vor Commit prüfen |
| Bruchplanung | Feste Zell- oder Blockbereiche eines Voronoi-Passes | Barriere zwischen den Pässen, eindeutige Rand- und Flächenreihenfolge; überlappende Änderungen geordnet anwenden |
| Kollisionsformen | Formen für unveränderliche Zelllisten vorberechnen | Rapier-Handles, Aufwecken und Einfügen in stabiler Reihenfolge |
| Netzbau | Block mit unverändertem Nachbarrand oder einzelner Körper | Blockkennung und Revision prüfen; alte Ergebnisse verwerfen; GPU-Upload beim Renderer |
| Künftiger Schutt | Vorschläge und Materialflüsse je festem Block | Doppelte Zielzellen, Kapazität und Auflage nach festen Regeln auflösen; danach gemeinsamer Material- und Massenabschluss |

**Belegt:** Die heutige Standprüfung sammelt Masse und Momente als Fließkommazahlen während der Suche. Eine beliebige parallele `sum`-Reduktion kann die Reihenfolge der Additionen verändern. Die heutige Rückführung hat ebenfalls Abhängigkeiten zwischen Kandidaten, weil frühere Kandidaten die Auflage und freie Zellen späterer beeinflussen. [Q5]

**Annahme, Determinismusvertrag:** Die Arbeitspakete hängen von Zell-, Block- oder Fragmentkennungen ab, niemals von der Threadzahl. Ergebnisse werden in diesen festen Schritten übernommen, nicht nach Ankunftszeit. Bei Fließkommazahlen entweder die bisherige Reihenfolge erhalten oder einen festen Reduktionsbaum als neuen Simulationsvertrag definieren. Für reine Zellmengen und Flüsse sind ganze Einheiten mit Überlaufprüfung geeignet. Mehr Threads dürfen die Wartezeit eines logischen Schritts verkürzen, aber nicht entscheiden, welche zusätzliche Arbeit in diesem Schritt wirksam wird.

## 5. Der gelieferte Versuch

### Inhalt und Messverfahren

**Belegt, Paketstand 01.12.2026:** Das ZIP enthält eine eigenständige Rust-Bibliothek, beide fertig gebauten WASM-Dateien, die Browserseite, einen lokalen HTTP-Server, den Playwright-Runner, Lockfiles, Quell- und Lizenznachweise sowie die ausgeführten Funktionsprüfungen. Der Rapier-R03- und Parry-Vendorbestand wurde gegen den festgehaltenen Repository-Baum geprüft: 759 Dateien stimmen in ihren Git-Blob-Hashes überein. Das Paket enthält keine Änderung am Hestia-Repository. [Q20]

**Gerechnet:** Das gewünschte Raster hat **33.554.432 Zellen in 8.192 Blöcken**. Ein Block enthält 16 × 16 × 16 Zellen. [Q20]

**Belegt, Zusammenhangssuche:** Jeder Block wird zunächst unabhängig mit sechs Nachbarn je Zelle beschriftet. Leere und volle Blöcke haben Sonderdarstellungen. Danach werden benachbarte Blockflächen in fester Reihenfolge verbunden. Die kleinste globale Zellkennung wird der eindeutige Vertreter einer Komponente. Die Rayon-Aufteilung betrifft zunächst die lokale Blockarbeit; Grenzverbindungen und endgültige Beschriftung bleiben geordnet und seriell. Es gibt vier Belegungsmuster: gemischte Szene, vollständig voll, Schachbrett und leer. [Q20]

**Gerechnet, Speicherabschätzung:** Belegungsmaske, lokale Beschriftungen, globale Vertreter und Ergebnisspeicher ergeben konservativ ungefähr **325 MiB für die großen CCL-Puffer**, bevor Allokator und übrige Laufzeit hinzukommen. Die tatsächliche Belegung hängt vom Muster und von der Freigabereihenfolge ab. Die konfigurierte Obergrenze von 1 GiB ist keine Messung des Bedarfs und keine Speicherabnahme für Hestia.

**Belegt, Physikszene:** Standard sind **2.000 fallende dynamische Körper**, eine voxelisierte Bodenplatte, 0,125 m Zellmaß, 1.000 kg/m³ Dichte und feste Schritte von 1/60 s. Jeder Körper besteht aus einem 4³-Voxelwürfel mit einer fehlenden Ecke. Damit wird der Voxelpfad des gepatchten Parry tatsächlich benutzt. `--shape 0` bietet zusätzlich einfache Quader. Der Versuch enthält weder Hestias eigene Kollisions-Teilschritte noch seine Bruch-, Aufprall- und Budgetlogik. [Q20]

**Belegt, Zeitmessung:** Pro Profil startet ein frischer Koordinator-Worker. Nach 120 Aufwärmschritten in einer separaten Welt werden in einer neu erzeugten Welt 1.200 Schritte gemessen. Die Uhr umschließt nur den synchronen Schrittaufruf. Die Schleife macht keine Echtzeitpausen zwischen den Schritten; allein die Simulationszeit je Schritt bleibt 1/60 s. Weltaufbau, Rendering und Prüfsummen liegen außerhalb dieser Messung. Bei CCL wird ein vollständiger Suchdurchlauf einschließlich der kleinen Ergebnisrückgabe gemessen; Belegungsmuster und Prüfsumme werden außerhalb erzeugt. CCL-Zeiten sind deshalb Zeiten je vollständiger Suche, keine Behauptung über einen 60-Hz-Spielschritt. [Q20]

**Belegt, Prüfsummen:** Ein weiterer frischer Physiklauf bildet nach jedem Schritt SHA-256 über die bitgenauen Körperwerte in Handle-Reihenfolge. Alle 60 Schritte und am Ende kommt ein SHA-256 über Rapiers serialisierbaren Weltzustand hinzu. Der Timinglauf liefert seine Endsignatur erst nach der Messschleife. CCL prüft belegte Zellen, Komponenten, Masse in ganzen Voxeleinheiten und FNV-1a-64 über die kanonischen Zellbeschriftungen. Kleine native Fälle werden außerdem zellenweise gegen eine unabhängige Gesamtsuche geprüft. Die Masse im CCL-Test bedeutet eine Einheit je belegter Zelle, keine Materialdichte. [Q20]

**Belegt, Grenzen:** Rapier lässt interne temporäre Pipelines und CCD-Caches aus seinen Snapshots aus. Ein Hashvergleich ist außerdem kein mathematischer Beweis der Kollisionsfreiheit einer Prüfsumme. Die Prüfungen decken den genannten Zustand und die gelaufenen Fälle ab, keinen vollständigen Beweis für alle Hestia-Welten. [Q15] [Q20]

**Belegt, Vergleich:** Das Paket führt seriell sowie 1, 2, 4 und 8 Rayon-Threads aus, standardmäßig dreimal. Die Reihenfolge rotiert je Wiederholung. Alle vier Poolgrößen verwenden **dieselbe Thread-WASM-Datei**. Die Zahl benennt den Rayon-Pool; Koordinator und Browser-Hauptthread kommen hinzu. Das Skript kontrolliert die geladenen WASM-Bytes, die tatsächliche Poolgröße und den geteilten Speicher. Es trennt Wiederholungen, Threadzahlvergleiche, Vergleiche zwischen den beiden Dateien sowie Timing-gegen-Replay. Fehlende Vergleichsgruppen werden als fehlende Abdeckung erfasst. [Q20]

**Belegt, Ausgabe:** Das JSON enthält Rohzeiten, Mittel, p50, p95, Maximum, schlechtestes gleitendes 60er-Mittel, Überschreitungen von 16,6667 und 25 ms, Prüfsummen und den ersten gefundenen Unterschied. Dazu kommen Compiler, Flags, WASM-Hashes, Browser-Version, Rechnerangabe, sichtbarer oder unsichtbarer Browserbetrieb und Tab-Sichtbarkeit. [Q20]

### Was hier tatsächlich gelaufen ist

**Belegt, eigene Ausführung am 01.12.2026:** Prüfhost: Linux x86-64, vom Betriebssystem gemeldeter **Intel Xeon Platinum 8370C mit 2,80 GHz**, neun sichtbare logische Prozessoren, Node.js **24.22.3**. Das ist keiner eurer Zielrechner. **Es wurde kein Browser-Benchmark ausgeführt.** Ein lauffähiger lokaler Chromium-Browser fehlte; sein Download wurde mit HTTP 403 abgewiesen. [Q20]

| Belegt, ausgeführte Prüfung | Ergebnis | Aussagegrenze |
|---|---|---|
| Serieller und geteilter WASM-Bau | Beide erfolgreich, Bindgen 0.2.130 | Noch kein Chrome-/Edge-Lauf |
| Native Rust-Prüfungen mit Threads | 7 bestanden | Kleine Physikfälle, einschließlich 96 Voxel-Körpern über 180 Schritte |
| Native Rust-Prüfungen ohne Threads | 5 bestanden | Serielle Gegenprüfung der gleichen Kernfunktionen |
| JavaScript-Statistikprüfungen | 6 bestanden | Auswertung und Fehlersignale, kein Browsertiming |
| Tatsächliche WASM-Dateien unter Node | Je zwei frische Läufe seriell und 1/2/4/8 | Browser-Globals durch lokale Kompatibilitätsschicht ersetzt |
| Node-Physik | 24 Voxel-Körper, 120 Schritte | Kleiner Funktionsfall |
| Zusätzliche große Node-Physik | 2.000 Voxel-Körper, 240 Schritte, je zwei frische Läufe seriell und 1/2/4/8 | Größere Körperpakete erreichbar; kein Browsertiming und kein Nachweis zur Speichernutzung |
| Node-CCL | 32³ Zellen, alle vier Muster, je zweimal | Kleines Raster |
| Native CCL | 512 × 128 × 512, vier Muster, 1/2/4/8 | Volles Raster, kein WASM-Browserwert |
| HTTP-Auslieferung | Header, JS-/WASM-Typen und Datei-Hashes geprüft | DIP-Wirkung im Browser noch offen |

**Belegt, Node-Ergebnis:** Im kleinen und im zusätzlichen großen Lauf mit 2.000 Körpern stimmten **jeweils** alle fünf Wiederholungsvergleiche, drei Vergleiche der Threadzahlen, vier Vergleiche zwischen serieller und Thread-Datei sowie 40 CCL-Wiederholungsvergleiche überein. Die echte geteilte WASM-Memory und die tatsächlichen Poolgrößen wurden geprüft. Die große Reihe umfasst 240 Schritte je Welt und Zustandsprüfungen nach 60, 120, 180 und 240 Schritten. Beide Reihen sammelten bewusst keine Zeiten. Der statische Aliasbefund bleibt offen. [Q20]

**Belegt, vollständige native CCL:** Die folgenden Werte waren bei 1, 2, 4 und 8 Rayon-Threads gleich. Der Seed war `20261201`. [Q20]

| Muster | Belegte Zellen / Masseeinheiten | Komponenten | FNV-1a-64 |
|---|---:|---:|---|
| Gemischt | 6.757.744 | 122 | `0b99d69d7ed1c9f3` |
| Voll | 33.554.432 | 1 | `9ff3f537272a8d55` |
| Schachbrett | 16.777.216 | 16.777.216 | `1d942bf4249d4d55` |
| Leer | 0 | 0 | `86e45e646ce6cd55` |

### Start auf euren Rechnern

**Belegt, bereitgestellte Aufrufe:** Nach dem Entpacken im Verzeichnis `experiment` den Server starten. Für die fertigen WASM-Dateien ist kein Rust-Bau nötig. [Q20]

```powershell
py -3 scripts/server.py
```

**Belegt, Bedienung:** `http://127.0.0.1:8080` in Chrome oder Edge öffnen, Rechnerdaten eintragen, starten und JSON herunterladen. Automatisiert in einem zweiten Terminal: [Q20]

```powershell
npm ci
node scripts/bench.mjs --channel chrome --headed --hardware "Ryzen 9 7950X3D, RAM, Windows-Version" --power "Netzbetrieb, Energieprofil" --background "Hintergrundlast" --output results/local-chrome.json
node scripts/bench.mjs --channel msedge --headed --hardware "Core Ultra 7 255H, RAM, Windows-Version" --power "Netzbetrieb, Energieprofil" --background "Hintergrundlast" --output results/local-edge.json
```

**Annahme, Verwendung:** Die Rechnerangaben in diesen Beispielen passend ersetzen und **beide Browser auf beiden Rechnern** ausführen. Für DIP denselben Testserver mit `--policy dip` starten. Ein kurzer Einstieg mit `--steps 120 --count 100 --dims 32,32,32 --repeats 1 --connectivity-repeats 1` prüft zuerst den Start. Er ersetzt die vollständige Reihe nicht.

**Belegt:** Der README enthält den Neu-Bau, den Node-Funktionstest und die native CCL-Prüfung. Das Standardpaket ist mit `enhanced-determinism` und ohne WASM-SIMD gebaut. Compiler, Lockfile und beide WASM-Hashes stehen in `web/build-manifest.json`; konkrete Funktionsnachweise liegen unter `results/`. [Q20]

## 6. Empfehlung und Abnahmeplan

### Drei Wege

**Annahme, technische Bewertung auf Grundlage von Quelltext und Messungen:** Die Aufwände sind relativ, keine geschätzten Personentage. Ein Geschwindigkeitsgewinn auf euren Zielrechnern ist noch nicht gemessen.

| Weg | Entwicklungsaufwand | Risiko für bitgleiche Wiedergabe | Bauen und Ausliefern | Erwartbarer Nutzen |
|---|---|---|---|---|
| **A: Ein Worker, harte Arbeitsgrenzen** | Mittel bis hoch: teure Phasen wirklich unterbrechbar machen | Am geringsten, wenn logische Mengen und Übernahmeschritte fest sind | Heutiger stabiler Bau und normale statische Auslieferung bleiben möglich | Direkter Ansatz gegen Dachspitzen; reine Kontaktlast wird dadurch nicht billiger |
| **B: Mehrere Worker je Teilsystem, ohne Shared Memory** | Mittel für Netzbau; hoch für zusammenwirkende Simulationssysteme | Niedrig für Darstellung, erhöht bei zustandswirksamen asynchronen Antworten | Meist kein Thread-`std` und keine Shared-Memory-Isolation nötig; mehrere Einstiegspunkte und Datenübertragung | Entlastung von Hauptthread und Vorbereitung; Kopieren beziehungsweise Besitzübergaben kosten Zeit; eine gemeinsame Rapier-Welt wird nicht von selbst parallel |
| **C: Echte Threads im Kern** | Begrenzter Versuch für Rapier vorhanden; hoch für feste Aufgabenplanung des gesamten Kerns | Prüfbar, aber größerer Vertrag aus Threadpfad, Patches, Zustandsordnung und numerischen Merkmalen | Gepinntes Nightly, neu gebaute Standardbibliothek, Adapter, Header, zweite WASM-Datei und zusätzliche Prüfung | Einziger dieser Wege, der Rapiers vorhandene Parallelität direkt nutzt; günstige native Hinweise, Browsergewinn offen |

**Annahme, Entscheidung:** **A ist der notwendige nächste Produktionsschritt. C sollte unmittelbar als begrenzter Rapier-Versuch gemessen werden. B würde ich zuerst für Netzbau einsetzen.** Ein vollständiger Umbau aller Teilsysteme auf eigene Worker ist derzeit nicht durch die verfehlten Abnahmen begründet.

**Gerechnet, Begründung:** Beim dokumentierten Dachschritt bleiben ohne sämtliche Physik und sonstigen Rest immer noch 33,09 ms. Hier muss eigene Arbeit begrenzt oder billiger werden. Beim Kugelfenster sind mindestens 40,12 Prozent weniger Gesamtzeit nötig. Der vorhandene native Threadversuch zeigt eine Chance, aber keine erfolgreiche Abnahme: sein schlechtestes 60er-Mittel liegt auch mit vier Threads noch bei 15,2 ms. Diese Zahlen stammen aus verschiedenen Versuchen und werden nicht als gemeinsame Prognose verrechnet.

**Annahme, konkrete Reihenfolge:** Erst Suchaufbau, Einreihen und große Abschlüsse portionieren und die Verzögerung bis zur Übernahme sichtbar messen. Gleichzeitig den gelieferten Threadversuch durchführen. Bei Erfolg Rapier im echten Hestia-Worker mit unveränderten Szenen und Schrittfolgen testen. Erst danach weitere rechenintensive, unabhängige Aufgaben parallelisieren. Eine künftige Schuttschicht als getrennt entworfene Zell- oder Materialsimulation behandeln, nicht bloß die heutige Rückführung ungeordnet verteilen.

**Annahme, Freigabegrenze:** Der in Abschnitt 3 benannte `unsafe`-Befund ist vor einer Produktionsfreigabe von C zu klären. Der Versuch bleibt sinnvoll, um Nutzen und beobachtete Ergebnisparität zu prüfen; er liefert für sich keinen Nachweis korrekter Speichernutzung.

### Was auf Ryzen 9 7950X3D und Core Ultra 7 255H zu messen ist

**Annahme, verpflichtende Vergleichsmatrix:** Beide Rechner, jeweils Chrome und Edge mit aufgezeichneter vollständiger Versionsnummer; dieselben gelieferten Dateien; seriell plus 1, 2, 4 und 8 Rayon-Threads; mindestens drei Wiederholungen. Sichtbares Fenster, Netzbetrieb, dokumentiertes Windows-Energieprofil, RAM und Hintergrundlast. Die Poolgröße ausdrücklich wählen und nicht aus `hardwareConcurrency` als vermeintliches Optimum ableiten.

**Annahme, Messfolge:**

1. **Start und Korrektheit:** COOP/COEP prüfen, alle Poolgrößen starten, numerisches Profil und WASM-Hash abgleichen. Danach DIP getrennt mit denselben Dateien prüfen.
2. **Voller Versuch:** 2.000 Körper, 1.200 Schritte, vollständiges CCL-Raster und vier Muster. Zeiten und Prüfsummen getrennt auswerten. Ein wiederholt leerer beziehungsweise eingeschlafener Zustand darf die Kollisionen am Anfang nicht aus dem Messbereich verdrängen.
3. **Echter Kern:** Die ursprünglichen 600 Dachschnitte und 120 Kugeln mit vollständigem Vor- und Nachlauf wiederholen. Gesamtzeit, Suchaufbau, Einreihen, Standprüfung, eigentlichen Rapier-Aufruf, Zahl der Physik-Teilschritte, wache Körper und Kontaktpaare erfassen. Phasenuhren in einer getrennten Diagnosefassung kontrollieren, damit ihr Aufwand nicht mit der formalen Abnahme verwechselt wird.
4. **Gesamte Anwendung:** Danach mit laufendem Rendering und Netzbau messen. Queue-Alter, Kopiermengen, Speicher, Frames und Eingabeverzögerung ergänzen. Ein schnellerer isolierter Worker ist noch keine schnellere Anwendung.

**Annahme, Korrektheitsgrenze:** Jede Wiederholung und jede Poolgröße derselben WASM-Datei muss dieselbe Zustandsfolge liefern. Das gilt auch zwischen den beiden Rechnern und zwischen Chrome und Edge. Bei Abweichung die erste unterschiedliche Schrittnummer, Körperwerte, Kontakte, Warteschlangen und Ereignisse vergleichen. Ein anderer Threadpool ist kein zulässiger Grund für eine andere Simulation. Unterschiede zwischen zwei WASM-Dateien separat behandeln und alte Aufzeichnungen an ihre ursprüngliche Datei binden.

**Annahme, Zeitgrenze:** Die ursprünglichen Ziele gemeinsam bestehen: Dachspitzen höchstens 25 ms und schlechtestes 60er-Mittel höchstens 8 ms nach dem dokumentierten Abnahmeverfahren; den strengeren S/M-Richtwert separat weiterführen. Den Mittelwert oder p95 allein nicht als Ersatz nehmen. Weder lange Nachläufe abschneiden noch andere Fehlerfälle durch Mittelung verdecken.

**Annahme, Entscheidungshilfe für C:** Als zusätzliche Wirtschaftlichkeitsgrenze schlage ich mindestens 25 Prozent und mindestens 1 ms Verbesserung im schlechtesten relevanten 60er-Fenster vor, ohne schlechtere Spitzen und ohne Prüfsummenabweichung. Unter 15 Prozent oder 0,5 ms würde ich den Produktionsumbau zunächst zurückstellen. Dazwischen entscheiden Wiederholungsstreuung und Aufwand. Das sind vorgeschlagene Projektregeln, keine wissenschaftlichen Konstanten. Die ursprüngliche Zeitabnahme bleibt trotzdem erforderlich. Gewählt wird die kleinste Poolgröße, die den messbaren Nutzen zuverlässig erreicht.

**Annahme, unverzichtbarer Budgetvertrag:** Keine Regel „übernehme, was bis zum Ablauf einer Millisekundenfrist fertig wurde“. Das würde Hardwarelast und Threadzahl in den Zustand hineintragen. Arbeit und Übernahme müssen nach Simulationsschritten festgelegt sein. Falls ein erforderlicher Abschluss noch fehlt, wartet die Echtzeitwiedergabe auf die Barriere; sie darf nicht eine andere Welt berechnen.

## Quellen und Datum

**Belegt, Quellenverzeichnis:** Alle Abrufe und Quelltextprüfungen erfolgten am **01.12.2026**. Ein Versions- oder Veröffentlichungsdatum wird zusätzlich genannt. Repository-Links sind auf die oben festgehaltenen Commits gebunden. Der Dateiname „Abschlussbericht 2026-08-12“ anderer Projektunterlagen ist kein Datum dieser aktuellen Messung.

- **Q1, Projektstand, Abruf 01.12.2026:** [STAND.md, zuletzt gelesener Nachtrag][Q1]. Zuerst gelesen wurde [Commit 396fbe69](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/396fbe69d3a4248a170438b2792e910a35d112fc/docs/hestia/engine-v2/STAND.md). Einschließlich des als Planerbericht gekennzeichneten nativen Threadversuchs.
- **Q2, formale Zeitabnahme, Abruf 01.12.2026:** [ZEITMESSUNG.md][Q2], Kerncommit 8810aafa. Berichtet native Windows-Läufe und deren feste EXE-Prüfsumme.
- **Q3, native Auswertung, Abruf 01.12.2026:** [NATIVE-MESSUNG.md][Q3], gleiche Quellenfassung wie Q2.
- **Q4, Phasenanalyse und Rohdaten, Abruf 01.12.2026:** [ARCHITEKTUR-DAUEREINGRIFF.md][Q4], dazu [NATIVE-DAUER-AB.zip](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/docs/hestia/engine-v2/phase-2/2.3d/NATIVE-DAUER-AB.zip) und [NATIVE-DAUER-WINKEL.zip](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/docs/hestia/engine-v2/phase-2/2.3d/NATIVE-DAUER-WINKEL.zip). Fensterwerte wurden aus den archivierten Schrittdateien berechnet.
- **Q5, Kernfunktionen, Commit 8810aafa, geprüft 01.12.2026:** [physics.rs][Q5], [stability.rs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/src/stability.rs), [work.rs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/src/work.rs), [sprengplatz.rs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/src/sprengplatz.rs), [retirement.rs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/src/retirement.rs) sowie der [Browser-Worker](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/apps/weltraum-browser/src/engine-v2/simulation.worker.ts).
- **Q6, Replayzustand, Commit 8810aafa, geprüft 01.12.2026:** [state_hash.rs][Q6] und der unter Q5 verlinkte Browser-Worker.
- **Q7, Versionen und lokale Patches, Commit 8810aafa, geprüft 01.12.2026:** [Cargo.toml][Q7], [vendor/PATCHES.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/PATCHES.md) und [Rapier-Merkmale](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/crates/rapier3d/Cargo.toml).
- **Q8, Parallelpfade, Commit 8810aafa, geprüft 01.12.2026:** [Kontakte][Q8], [gestufter Löser](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/src/dynamics/solver/staged_island_solver), [Threadzahltest](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/crates/rapier3d/tests/thread_count_determinism.rs) und [Paritätstest](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/crates/rapier3d/tests/parallel_path_parity.rs).
- **Q9, Rapier-Primärdokumentation, Abruf 01.12.2026:** [Determinismus][Q9], [Merkmale und SIMD](https://rapier.rs/docs/user_guides/rust/getting_started/), [Changelog v0.36.0](https://github.com/dimforge/rapier/blob/v0.36.0/CHANGELOG.md). Version 0.36.0 vom **24.09.2026**, einschlägige Umstellung in 0.35 ab **02.08.2026**.
- **Q10, Rust 1.97.1, veröffentlicht 16.07.2026:** [Release][Q10], [WASM-Ziel im Tag 1.97.1](https://github.com/rust-lang/rust/blob/1.97.1/src/doc/rustc/src/platform-support/wasm32-unknown-unknown.md) und [Target-Features desselben Tags](https://github.com/rust-lang/rust/blob/1.97.1/compiler/rustc_target/src/target_features.rs).
- **Q11, Rayon-Adapter 1.3.0, veröffentlicht 21.12.2024:** [Paketdokumentation][Q11], [Manifest](https://docs.rs/crate/wasm-bindgen-rayon/1.3.0/source/Cargo.toml.orig), [Maintainer-README](https://github.com/RReverser/wasm-bindgen-rayon/blob/main/README.md), Abruf **01.12.2026**.
- **Q12, Cargo, Abruf 01.12.2026:** [Instabiles build-std][Q12].
- **Q13, wasm-bindgen 0.2.130, veröffentlicht 30.10.2026:** [Release][Q13], [Thread-Transformation](https://github.com/wasm-bindgen/wasm-bindgen/blob/0.2.130/crates/cli-support/src/transforms/threads/mod.rs), [Parallelbeispiel](https://github.com/wasm-bindgen/wasm-bindgen/blob/0.2.130/examples/raytrace-parallel/package.json).
- **Q14, Web-Isolation, Abruf 01.12.2026:** [WHATWG HTML][Q14], [Worker-Regeln](https://html.spec.whatwg.org/multipage/workers.html) und [Chrome zu SharedArrayBuffer](https://developer.chrome.com/blog/enabling-shared-array-buffer), dort Update Januar 2024.
- **Q15, PhysicsWorld, Commit 8810aafa, geprüft 01.12.2026:** [Quelltext der Pipeline][Q15], einschließlich Threadpool-Konfiguration, Weltserialisierung und Schrittverarbeitung.
- **Q16, Chrome, 01.05.2025:** [Document Isolation Policy ab Desktop Chrome 137][Q16].
- **Q17, Microsoft, 29.05.2025:** [Edge-137-Versionshinweise mit DIP][Q17].
- **Q18, WICG-Entwurf, 23.04.2025:** [Document Isolation Policy][Q18], Abruf **01.12.2026**.
- **Q19, Vite, Abruf 01.12.2026:** [server.headers][Q19], [preview.headers](https://vite.dev/config/preview-options#preview-headers), [statische Auslieferung](https://vite.dev/guide/static-deploy.html).
- **Q20, eigener Versuch, gebaut und geprüft am 01.12.2026:** Das beigefügte ZIP, insbesondere `README.md`, `src/`, `web/worker.js`, `web/stats.js`, `web/build-manifest.json`, `vendor-provenance.json` sowie `results/build-host.json`, `results/verification.json`, `results/node-functional-verification.json`, `results/node-large-functional-verification.json`, `results/http-verification.json` und `results/native-full-connectivity.json`. Diese Quelle bezeichnet ausgeführte Funktionsprüfungen und Programmcode; sie enthält keine Windows-Browser-Zeitmessung.
- **Q21, statischer Aliasbefund, geprüft 01.12.2026:** [Rust-Referenz zu Aliasregeln][Q21], [paralleler Körperdurchlauf](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/src/pipeline/physics_pipeline/solve.rs), [Positionsdurchlauf](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/src/pipeline/physics_pipeline/substep.rs), [Arena-Zugriff](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/src/data/arena.rs) und [derselbe Körperdurchlauf im Upstream-Tag](https://github.com/dimforge/rapier/blob/v0.36.0/src/pipeline/physics_pipeline/solve.rs). Kein Laufzeitnachweis undefinierten Verhaltens.

[Q1]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/68229ee71fd3b7c7d8f42acb095532be6b511dcc/docs/hestia/engine-v2/STAND.md
[Q2]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/docs/hestia/engine-v2/phase-2/2.3d/ZEITMESSUNG.md
[Q3]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/docs/hestia/engine-v2/phase-2/2.3d/auswertung/NATIVE-MESSUNG.md
[Q4]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/docs/hestia/engine-v2/phase-2/2.3d/ARCHITEKTUR-DAUEREINGRIFF.md
[Q5]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/src/physics.rs
[Q6]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/src/physics/state_hash.rs
[Q7]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/Cargo.toml
[Q8]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/src/geometry/narrow_phase/contacts.rs
[Q9]: https://rapier.rs/docs/user_guides/rust/determinism/
[Q10]: https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/
[Q11]: https://docs.rs/crate/wasm-bindgen-rayon/1.3.0
[Q12]: https://doc.rust-lang.org/cargo/reference/unstable.html#build-std
[Q13]: https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.130
[Q14]: https://html.spec.whatwg.org/dev/browsers.html#cross-origin-embedder-policies
[Q15]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/8810aafa07e7d8805c9b00277ff18f2e79d4204e/engine/hestia-core/vendor/rapier-r03/src/pipeline
[Q16]: https://developer.chrome.com/blog/document-isolation-policy
[Q17]: https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/137#document-isolation-policies
[Q18]: https://wicg.github.io/document-isolation-policy/
[Q19]: https://vite.dev/config/server-options#server-headers
[Q20]: #quellen-und-datum
[Q21]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html#undefined.alias

## Nicht gemacht

- **Belegt:** Keine Änderung, kein Commit und kein Pull Request im Hestia-Repository.
- **Belegt:** Keine eigene Zeitmessung auf Ryzen 9 7950X3D oder Core Ultra 7 255H; kein ausgeführter Chrome-/Edge-Benchmark.
- **Belegt:** Keine erfundenen Beschleunigungen. Die Amdahl-Werte sind Rechnungen, die früheren nativen Zeiten sind ausdrücklich übernommene Berichte.
- **Belegt:** Kein vollständiger Browserlauf mit 2.000 Körpern und 512 × 128 × 512 Zellen; dafür liegt das ausführbare Paket vor.
- **Belegt:** Keine tatsächliche Prüfung der DIP-Isolation, fremder Einbettungen oder Popup-Abläufe im Zielbrowser.
- **Belegt:** Keine Änderung an Rapiers Solver, Parrys Patches oder Hestias Arbeitsplanung; keine fertige Schuttschicht und keine Produktionsintegration.
- **Belegt:** Kein dynamischer Nachweis und keine Korrektur des statischen Aliasbefunds; keine vollständige Prüfung aller `unsafe`-Pfade.
- **Belegt:** Keine ausgeführte SIMD-Vergleichsreihe und kein Neu-Bau des gesamten Hestia-Kerns mit Rust 1.97.1.
- **Belegt:** Kein vollständiger Beweis deterministischer Wiedergabe für alle Welten, numerischen Profile oder WASM-Dateien. Die mitgelieferten Nachweise gelten für die ausdrücklich beschriebenen Fälle.

