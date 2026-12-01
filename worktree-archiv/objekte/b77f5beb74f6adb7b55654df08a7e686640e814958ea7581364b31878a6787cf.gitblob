# Native Zeitabnahme

Der Läufer verwendet die fertig gebaute `sprengplatz.exe`. Er startet acht Fälle einzeln mit der 60-Hz-Uhr des nativen Programms. Der erste Eingriff liegt in Schritt 61. Beim Kugelfall folgen auf 60 Schritte Vorlauf 1200 Eingabeschritte und 600 Nachlaufschritte. Die Zeitgrenzen gelten für alle 1860 Schritte.

```powershell
$node = 'C:\IFI_SourceCode\Temp\Hestia\node22-toolchain\node-v22.23.5-win-x64\node.exe'
$auswertung = 'docs/hestia/engine-v2/phase-2/2.3d/auswertung'
& $node "$auswertung/native-abnahme.mjs" --exe ./engine/hestia-core/target/release/sprengplatz.exe --out ./engine/hestia-core/target/messung-23d
```

Der Aufruf erfolgt im Worktree-Stamm. `--cases halle,hall-continuous` wählt einzelne Fälle. Der Läufer gibt den eindeutigen Laufordner aus. Jeder Versuch erhält darin ein eigenes Verzeichnis. Exit 0 verlangt für alle ausgewählten Fälle gültige Hostdaten, vollständige Schrittberichte, exakte Zell- und Massenbilanz sowie eingehaltene Zeitgrenzen.

1. `host.ps1 -MainsLock … -AllowBattery` hält die gemeinsame Messsperre. Sobald sie bestätigt ist, beginnt jeder ausgewählte Fall einmal mit seiner Vorstichprobe. Für 2.3d sind Messungen auf Akku und am Netz zulässig.
2. Der ursprüngliche Auftrag verlangte höchstens 15 % Fremdlast. Der Eigentümer hat diese Schranke aufgehoben. Der Läufer zeichnet die tatsächliche Fremdlast vor, während und nach dem nativen Prozess auf. Unterprozesse des Läufers gehören zur Eigenlast. Eine Während-Stichprobe verlangt einen sichtbaren, noch laufenden Nativprozess. Fehlende Messphasen oder CPU-Werte kennzeichnen unvollständige Hostdaten.
3. Ein Schritt über 25 ms oder ein gleitendes Mittel über 8 ms für 60 aufeinanderfolgende Schritte verfehlt das Zeitkriterium bei jeder Fremdlast.
4. `messung.json` enthält Aufruf, Commit, Git-Status, Prüfsummen, Rohdatenpfade und Ergebnis je Fall. `hostSamples` führt jede Stichprobe mit Phase, Zeitpunkt, Fremdlast, Stromquelle, Windows-Netzstatus und Akkustand auf. `powerSources` fasst die beobachteten Stromquellen zusammen. Bei fehlender Auskunft steht dort `unbekannt`. `messung.sha256` prüft das Manifest. `host-gueltig` enthält die unveränderten nativen Rohberichte mit vollständigen Hostdaten, einschließlich verfehlter Zeitgrenzen.

Die Rohberichte lassen sich gemeinsam mit den Bildfolgen auswerten.

```powershell
& $node "$auswertung/zusammenfassen.mjs" --native "$lauf/host-gueltig" --browser $bildordner --out ./auswertung-23d.json
```

`$lauf` ist der ausgegebene Laufordner. Die Fremdlast wird in Stichproben erfasst, mit rund 1,5 Sekunden Pause zuzüglich Abfragedauer. Die Browser-Bildfolgen verwenden ihre eigene Einzelschrittuhr.
