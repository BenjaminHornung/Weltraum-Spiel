# Zustandsprüfsumme und Replay

Ein Durchlauf beginnt mit einer neuen Welt. Jeder aufgezeichnete Befehl läuft unmittelbar vor seinem Schritt. Der erste Schritt trägt die Nummer 1. Mehrere Befehle im selben Schritt behalten ihre Reihenfolge.

## Aufzeichnung

| Feld in `replay.json` | Inhalt |
|---|---|
| `format` | `hestia-replay/1` |
| `seed` | Startwert als Dezimaltext für den 64-Bit-Konstruktor |
| `terrain`, `terrainId`, `haufenCount` | Szenenname, WASM-Szenennummer und angeforderte Haufengröße |
| `sceneVersion`, `materialVersion` | Szenenrevision aus dem Kern und FNV-1a-64 der eingebetteten Datei `materials.json` |
| `workLimits` | Vom Kern gelesene Werte für `workBudgetMs`, `particleThreshold` und `activeLimit` |
| `wasmSha256` | SHA-256 der Bytes, die der Loader an wasm-bindgen übergibt |
| `commands` | Erfolgreich übergebene Eingaben mit Schritt, Art und Parametern. Eine Kugel enthält auch Radius und Impuls. |
| `endStep`, `stateHash` | Prüfschritt und Zustandsprüfsumme direkt nach dem Kernschritt, vor dem Abruf seiner Ausgabe |

Der Messworker zeichnet Mausklicks und zeitgesteuerte Eingaben am selben Übergabepunkt auf. `stateHashStep` setzt einen festen Prüfschritt. Bei offenem Ende aktiviert der Test `recordReplay` und fragt die Aufzeichnung mit `capture-replay` ab. Beim Abspielen setzt eine frische Welt die gespeicherten Arbeitsgrenzen. Abweichende WASM-Bytes, unpassende Revisionen oder eine andere Zustandsprüfsumme brechen den Vergleich ab.

## Hashumfang

FNV-1a-64 verarbeitet die Material- und Fugenbytes der Terrainblöcke, die vorbereiteten Blocklabels und die Körper nach ID. Zu jedem Körper gehören seine Zellen, Pose, lineare und angulare Geschwindigkeit, Kräfte, Dämpfung sowie Schlaf- und Rückführzustand. Die Kontaktpaare folgen den sortierten Colliderkennungen. Manifold-, Kontakt- und Solverpunktreihenfolge bleibt erhalten. Der Hash enthält die zugänglichen Warmstart-Impulse.

Der Hash umfasst Startkonfiguration, Schritt, Arbeitsgrenzen, ausstehende Eingaben, Bruchpläne, laufende Suchen samt Besuchsständen, Freigaben, Vorbereitungsfortschritt, Aufprall- und Rückführarbeit. Mengen und Nachschlagetabellen werden nach Schlüssel sortiert. Bei Warteschlangen zählt jede Position. Massen, Zellbestände, ungesendete Änderungen und der letzte veröffentlichte Blockstand gehen ebenfalls ein.

Jede Partikelgruppe schreibt ihren Erzeugungsschritt, die Zellenzahl, Position und Geschwindigkeit in eine fortlaufende Prüfsumme. Sie bleibt nach `take_changes()` erhalten. Zwei Läufe können damit auch nach der Übergabe gleich schwerer Partikelgruppen unterschiedliche Flugbahnen erkennen.

Messzeiten und die ausschließlich daraus berechnete Zeitreserve bleiben außerhalb des Hashs. Der Vergleich gilt für dasselbe WASM-Modul. Interne Rapier-Arbeitsspeicher, private Solverfelder und das Speicherlayout gehören nicht zum Spielzustandsformat. Eine Prüfsumme ersetzt keinen wiederherstellbaren Speicherabzug.

## Belege und Wiederholung

Die Playwright-Messfälle schreiben `replay.json` und `replay-result.json` in ihr jeweiliges Ausgabeverzeichnis. Der Test berechnet die Datei-SHA zusätzlich außerhalb des Workers, prüft Befehlsarten und Schrittindizes gegen die Meldungen des ersten Laufs und startet das Replay in einem neuen Worker. Beide Aufzeichnungen einschließlich Endhash müssen gleich sein.

Der WASM-Prüflauf verarbeitet eine solche Datei auch ohne Browser. Im Verzeichnis `engine/hestia-core`:

```text
node wasm-repeat.mjs simd --replay /pfad/zum/replay.json
node wasm-repeat.mjs scalar halle turm haus repeat-sphere
```

Der zweite Aufruf erzeugt je Fall eine Aufzeichnung und gibt sie als `replay` im JSON-Ergebnis aus. Er liest diese Befehle für den zweiten Lauf zurück und vergleicht zusätzlich die fachlichen Berichte jedes Schritts. Die WASM-Variante muss zur SHA-256 in der Aufzeichnung passen.

**Native Fehlervariante.** Mit dem unveränderten Hash aus Commit `9aa0f08d5c8a394df19582b8f39a9615df6b7e21` scheiterten beide neuen Tests. Bei gleicher Pose ergaben unterschiedliche lineare Geschwindigkeiten zweimal `8369210cd9fe5423`. Bei gleich schweren, bereits abgeholten Partikelgruppen ergaben unterschiedliche Geschwindigkeiten zweimal `b40733c97c38a0aa`. Die neue Fassung prüft zusätzlich Winkelgeschwindigkeit, Arbeitsgrenze, Zellkoordinate eines wartenden Befehls und Wartebeginn einer Zelle.

| Prüfung im isolierten Replay-Arbeitsbaum | Exit | Ergebnis |
|---|---:|---|
| Rust Release, Filter `replay_hash` | 0 | 2 bestanden, 0 fehlgeschlagen |
| Dieselben Tests mit dem originalen 2.3c-Hash | 1 | 2 fehlgeschlagen, beide an der fachlichen Ungleichheitsprüfung |
| Rust Release nach Wiederherstellung, Filter `replay_hash` | 0 | 2 bestanden, 0 fehlgeschlagen, 27 gefiltert, 0,03 s Testzeit |
| TypeScript für Worker, Produktionsaufrufer und Playwright-Messfälle | 0 | Mit den strikten Projekteinstellungen kompiliert |
| `node --check engine/hestia-core/wasm-repeat.mjs` | 0 | Syntax geprüft |

Die Laufdaten der integrierten Szenen stammen aus den jeweiligen Messfällen. Der volle TypeScript-Projektcheck im dünnen Replay-Arbeitsbaum scheiterte an ausgelassenen Mainline-Modulen aus `src/main.ts`.
