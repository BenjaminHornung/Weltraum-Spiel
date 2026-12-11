# N11-Bildtakt: Kandidatenläufe

## Ergebnis

**Kein verwertbarer Kandidaten-Nachweis für 240 Hz liegt vor.** Der Rohsatz vom 20:16Z enthält sieben Fenster mit nur einem rAF-Intervall um 1.000 ms und ein abweichendes F1-Fenster mit rund 239 Produkt-RAF/s. Der fokussierte Wiederanlauf vom 20:53Z wurde vor dem ersten Sample abgebrochen, weil das sichtbare Chrome-HWND nicht das Windows-Vordergrundfenster war. Beide Kandidatenläufe bleiben getrennt von der akzeptierten N11-FAIL-Abnahme auf dem 32-Hz-RDP-Ausgabepfad.

## Kandidatenversuch 027280e6, 20:16Z

Vollständiger Rohsatz: [modusvergleich-2026-12-03T20-16-03-220Z-027280e6.json](modusvergleich-2026-12-03T20-16-03-220Z-027280e6.json).

- Commit `027280e6d074df485df7fce93b178192c873f0cb`; die ausgelieferte threaded-simd-WASM-Datei antwortete mit HTTP 200, 5.217.884 Bytes und SHA-256 `c78b05f4a6175a6f4df387203cce74994bdf16c17bd062fc0d383f6b92f55580`, identisch zum Commit.
- Die abschließende HWND-Zuordnung meldete Chrome PID 54844, HWND `0xD5E119A`, auf `\\.\DISPLAY3`, 2560×1440. Der aktive DisplayConfig-Pfad weist den Samsung LC27G7xT mit exakt 240/1 Hz aus. Ein zweiter aktiver Pfad war der ASUS PB287Q mit 30000/1001 Hz. Anzeigeeinstellungen wurden nicht verändert.
- Dieser Rohsatz hat **keine nativen HWND-Marker pro Sample** (`windowMarkers=[]`). `visible=true` und `focused=true` sind dort nur die DOM-Zustände beim Sample-Abschluss; sie belegen keinen Windows-Vordergrundzustand während des Fensters.

| Fixture | Modus | Rolle | Wandzeit | Produkt-RAF/s | Unabhängige rAF-Intervalle, P95 | Queue-Submits | Submit-Intervall-P95 | `canRender`-Ablehnungen | GPU-`frameMs` |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | ohne | aktiv | 1000,7 ms | 238,84 | 238; 4,25 ms | 230 | 7,900 ms | 9 | – |
| F1 | ohne | nach Eingriff | 1985,3 ms | 1,01 | 1; 1000,380 ms | 2 | 1000,515 ms | 0 | – |
| F1 | mit | aktiv | 1610,4 ms | 1,24 | 1; 1000,205 ms | 2 | 1000,555 ms | 0 | n=2; P95 1,311 ms |
| F1 | mit | nach Eingriff | 1542,9 ms | 1,30 | 1; 1000,325 ms | 2 | 1000,605 ms | 0 | n=2; P95 0,262 ms |
| Halle | ohne | aktiv | 1231,5 ms | 1,62 | 1; 1000,400 ms | 2 | 986,830 ms | 0 | – |
| Halle | ohne | nach Eingriff | 1817,8 ms | 1,10 | 1; 1000,340 ms | 2 | 1000,395 ms | 0 | – |
| Halle | mit | aktiv | 1956,8 ms | 1,02 | 1; 1000,250 ms | 2 | 1004,320 ms | 0 | n=2; P95 2,032 ms |
| Halle | mit | nach Eingriff | 1630,6 ms | 1,23 | 1; 1000,295 ms | 2 | 1000,360 ms | 0 | n=2; P95 0,131 ms |

Die sieben langsamen Fenster haben jeweils zwei Produkt-RAF-Aufrufe, zwei erfolgreiche Queue-Submits und genau ein unabhängiges rAF-Intervall. Produktzähler und unabhängiger Sampler zeigen damit denselben Ein-Hertz-Takt; ein vervielfachter Produktzähler ist nicht die Erklärung. Die beiden GPU-Framewerte pro Messmodus-Fenster sind zu wenige für einen belastbaren Szenen-P95. Queue-Submits und physische Monitor-Presents sind außerdem verschiedene Größen.

Im F1-„ohne“-Aktivfenster wurden 239 Produkt-RAF-Aufrufe und 230 Queue-Submits in 1000,7 ms aufgezeichnet; neun vorhandene `canRender`-Gates lehnten ab. Das einzelne schnelle Fenster belegt, dass der Browserlauf zeitweise nicht global auf 30 Hz begrenzt war. Es macht die sieben Ein-Hertz-Fenster nicht repräsentativ und identifiziert deren Ursache nicht.

Die vorhandenen Vergleiche weisen F1 mit 1/1 und die Halle mit 120/120 erwarteten Kugeln in beiden Modi aus; die aufgezeichneten Anwendungs-/Entfernungswerte stimmen laut `comparisons` überein. Dieser Datensatz enthält jedoch **keine Ganzszenen-P95-Reihe** von Schritt 1 bis F1-Schritt 600 beziehungsweise Hallenschritt 2400; sie lässt sich aus den kurzen Fenster-Slices nicht rekonstruieren.

## Fokussierter Wiederanlauf, 20:53Z

Der einmalig freigegebene Versuch gegen dieselbe Vorschau, denselben Commit und `--sample-ms 1000` ist in [modusvergleich-2026-12-03T20-53-21-404Z-027280e6.json](modusvergleich-2026-12-03T20-53-21-404Z-027280e6.json) erhalten. Hash-Vorprüfung war erfolgreich. Der Lauf brach **vor dem ersten Sample** ab (`runs=[]`, `wholeSceneRuns=[]`):

- Chrome PID 18304, eindeutiges HWND `0x62A1456`, war sichtbar, nicht minimiert und nicht DWM-cloaked.
- `MonitorFromWindow(HWND)` ordnete es `\\.\DISPLAY3` zu; der aktive DisplayConfig-Pfad war LC27G7xT, 2560×1440 bei 240/1 Hz.
- Das Chrome-HWND war nicht Vordergrund (`windowIsForeground=false`). Vordergrund war Firefox PID 65948, HWND `0x44418B2`, Fenstertitel „Artificial Analysis | Mozilla Firefox“.
- Das Dokument meldete gleichzeitig `visibilityState="visible"` und `document.hasFocus()=true`. Diese DOM-Werte ersetzen somit keinen Win32-Vordergrundnachweis.

`page.bringToFront()` hat in diesem Versuch den Vordergrund des Top-Level-Fensters nicht hergestellt. Die neue Vorab-Assertion hat den nicht fokussierten Sample verhindert. Das erklärt den **Abbruch dieses Wiederanlaufs**, aber beweist nicht rückwirkend, dass das Chrome-Fenster in den sieben 20:16Z-Fenstern im Hintergrund war. Deren OS-Vordergrundzustand bleibt unbekannt.

## Getrennte Baseline-Abnahme

Die vorherige Abnahme [modusvergleich-2026-12-03T18-13-15-187Z.json](modusvergleich-2026-12-03T18-13-15-187Z.json) ist die akzeptierte **FAIL**-Messung auf dem RDP-Sitzungspfad `\\.\DISPLAY17`, 1920×1200 bei exakt 32/1 Hz. Sie bleibt ein eigener Befund; die LC27G7xT-Zuordnung in den späteren Versuchen überschreibt oder heilt diese Abnahme nicht. Siehe [METHODE.md](METHODE.md) für die vollständige Methode und die acht alten Fenster.

## Nächster Messschritt

Für einen gültigen Nachlauf muss zuerst das konkrete Chrome-HWND tatsächlich Windows-Vordergrund sein. Pro kurzem Fenster prüft der aktualisierte Harness vor und nach dem Sample HWND-Sichtbarkeit, Minimierung, Vordergrund, DWM-Cloaking, Dokumentzustand und rAF-Samplerzustand. `page.bringToFront()` allein hat sich hier als unzureichend erwiesen.

Der aktualisierte Harness kann außerdem für jede Fixture und jeden Modus die erfolgreichen Queue-Submit-Zeitstempel vom ersten Worker-Schritt bis zum **ersten erfolgreichen Submit beim festen Endschritt** sichern: F1 1→600 und Halle 1→2400. Er protokolliert dazu Soll-/Ist-Schritte aller erwarteten 1/120 Worker-Eingriffe, vertrauenswürdige Seiteninputs, nicht vom Harness gesendete Worker-Edit-Nachrichten sowie sichtbare/fokussierte Produkt-RAF-Zähler. Messmodus-GPU-`frameMs` und Abschlusszeiten werden getrennt von Submit-Intervallen ausgewertet. Das sind keine physischen Present-/Scanout-Zeitstempel.
