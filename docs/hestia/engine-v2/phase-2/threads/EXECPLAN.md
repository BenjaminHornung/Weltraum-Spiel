# ExecPlan · E8 Kern mit Threads

## Ziel und Grenzen

Vier WASM-Bauarten auf Basis `aa1893ca`, Gerätewahl und serielle Rückfallebene im bestehenden Simulations-Worker, messbare Zustandsparität je SIMD-Art. Physik, Materialien, Standregel und Rapier-Schwelle bleiben außerhalb des Diffs.

## Architektur

- `engine/hestia-core` baut die beiden seriellen Varianten wie bisher. `threads` wählt die optionalen Rayon-Abhängigkeiten und nutzt eine separat aufgerufene Nightly-Konfiguration.
- Der Startpfad in `src/engine-v2` prüft Isolation und logische Kerne. Der Eichlauf hat eine Frist im Hauptthread und nutzt einen kurzlebigen Worker. Die versionsgebundene Wahl liegt im Browserspeicher. Explizite Wiedergabepfade behalten ihren WASM-SHA-256-Vertrag.
- Der Simulations-Worker meldet die tatsächlich initialisierte Bauart im bestehenden Diagnosepfad. Ein fehlgeschlagener Threadstart beendet den betroffenen Worker, bevor ein serieller Worker gestartet wird.

## Phasen und Nachweise

1. Cargo-Merkmal, Nightly-Konfiguration und Baupfad. Vier Release-Builds, unveränderte serielle Prüfsummen prüfen.
2. Auswahl, Fallback, Diagnose und DIP. Auswahltests für Voraussetzungen, Cachewechsel, Erzwingen, Timeout und seriellen Start. Vite-Entwicklung, Vorschau und Produktpfad prüfen.
3. Bestehende Wiedergaben sowie Kugelfolge mit je SIMD-Art und Threads 0/1/2/4/6 vergleichen. Sichtbare Chrome-Reihe mit drei Wiederholungen und überlappenden Fremdlaststichproben.
4. Bericht, Serveranleitung und begrenztes Rohdaten-ZIP. Laptop offen bis zur Nachmessung.

## Sichere Unterbrechung

Alle Änderungen liegen im Worktree `E8-Kern-Threads`. Rohdaten und Messfehler bleiben zur Auswertung erhalten. Die erzwungene serielle Auswahl `kernThreads=0` bleibt ein Kontrollpfad.

## Fortschritt

- Basis geprüft. Bestehende Replay-Dateien prüfen den SHA-256 der tatsächlich geladenen WASM-Datei.
- Vier Release-Fassungen gebaut. Die ausgelieferten seriellen Referenzdateien blieben bytegenau erhalten.
- E8-Start, Cachewechsel, Rückfall und DIP in sichtbarem Chrome und der Vite-Vorschau belegt.
- Rapier-Nachtrag umgesetzt. Die zwei Durchläufe über Körper und Collider verwenden exklusive serielle Arena-Zugriffe. Der reguläre Thread-Build begrenzt den residenten Bestand auf 256. Die separaten Stressartefakte sind davon ausgenommen und liegen außerhalb von `public`.
- Die Zeitreihe mit Deckel ist grün. Bei den Wiedergaben entspricht der Endhash der bisherigen Referenz. Der Kugelfall mit Deckel hat einen abweichenden Endhash. Der Vergleich bei gleicher Last nutzt das isolierte Testartefakt.
- 160 native und 160 Browser-Stressläufe geprüft. Jeder Vergleich je Laufzeit, SIMD-Bauart und Aufnahmegrenze ergibt einen gemeinsamen Endhash. Der isolierte Kugelfall-Vergleich senkt die Physik-p95 von 5,59 auf 5,48 ms.
- Entscheidung des Auftraggebers umgesetzt. Der harte 256er-Deckel bleibt im Produkt. Die Kugelfall-Parität des gekappten Produkts ist FAIL. Laptop-Nachmessung ausstehend.
- Nachtrag 2 auf Basis `491501d1`. Der Übergangsdeckel ist entfernt. Beide Thread-WASM sind neu gebaut. Die 372 Paritätsläufe haben 0 Abweichungen. Haufen-800 erreicht im Produkt 797 wache Körper und denselben Endhash seriell und mit 6 Threads. Zeitgrenzen und 480/800-Prüffälle sind erneut geprüft. Die Laptop-Nachmessung bleibt ausstehend.
