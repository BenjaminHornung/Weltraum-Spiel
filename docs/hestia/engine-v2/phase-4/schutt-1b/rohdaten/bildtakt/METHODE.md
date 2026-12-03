# N11-Bildtakt: Methode und Befund

## Ergebnis

**N11 ist auf der aktiven Windows-Sitzung FAIL für höchstens 16,7 ms Bildabstand.** Das sichtbare Chrome-Fenster war dem einzigen aktiven Ausgabepfad mit 32 Hz zugeordnet. In allen acht F1-/Hallenfenstern lagen die Produkt-RAF-Callbacks und eingereichten Renderframes bei 30,58 bis 31,42 pro Sekunde. Der direkte Zähler für `renderer.canRender()`-Ablehnungen blieb in jedem Fenster bei null; auch die `skipped.gpuBusy`-Summen der Messmodus-Frames waren null.

Der gemessene ~30-Hz-Takt passt damit zum 32-Hz-Ausgabepfad dieser Remotedesktop-Sitzung. Ein physischer Monitor des entfernten Clients ist aus dieser Sitzung nicht identifizierbar. Der Befund behauptet daher keine Frequenz des physischen Client-Monitors.

## Display und Browserfenster

Der korrigierte Lauf ist in [modusvergleich-2026-12-03T18-13-15-187Z.json](modusvergleich-2026-12-03T18-13-15-187Z.json) vollständig gespeichert. CDP lieferte die Browser-PID 37312. Ein eindeutiger Fenstertitel im selben headful Chrome-Lauf ordnete HWND `0x3BD187C` genau dieser PID zu. `MonitorFromWindow(HWND)` führte zu `\\.\DISPLAY17`.

| Quelle | Tatsächlicher Messwert |
|---|---|
| Adapter / Gerät | Microsoft Remote Display Adapter, `RdpIdd_IndirectDisplay` |
| Sitzungsmonitor | Generic PnP Monitor, `MONITOR\\Remote_Monitor\\…` |
| Windows-Modus | 1920 × 1200, 32 Hz, 32 Bit pro Pixel |
| Frequenzen bei dieser Auflösung | `[32]` |
| Aktive DisplayConfig-Pfade | 1; Quelle `\\.\DISPLAY17`, Ziel `Default_Monitor`, 32/1 Hz |
| HWND-Monitorrechteck | 1536 × 960 logische Pixel; Chrome-DPR 1,25 |
| Chrome / Renderer | Chrome 158, sichtbares und fokussiertes Fenster; AMD Radeon RX 7900 XTX, WebGPU AMD RDNA-3, kein Fallback |

Die 32 Bit pro Pixel aus `DEVMODE` sind nicht die Bildfrequenz. Die 32 Hz werden unabhängig durch `QueryDisplayConfig` als Rational 32/1 bestätigt. Es gab keinen zweiten aktiven DisplayConfig-Pfad; Anzeigeeinstellungen wurden nicht verändert.

## Messaufbau

Ausgeführt wurde aus `apps/weltraum-browser`:

```powershell
node tests/engine-v2/n11-bildtakt.mjs --sample-ms 1000
```

Der Runner startete den installierten Chrome sichtbar mit `--force-high-performance-gpu` und `--start-maximized`, lud die vorhandene Vorschau `http://127.0.0.1:5197/` und verwendete für alle acht Fenster denselben Chrome-Prozess, dasselbe Fenster und denselben aktiven Displaypfad. Die Vorschau war Commit `3fed6c06409f9d0286bae9ba0fad52feede1666e`. Der Renderer wurde im Lauf als RX 7900 XTX geprüft; die Dokumente waren sichtbar und fokussiert.

Der Testharness instrumentiert die ausgelieferte Engine-Bundle-Antwort nur für diese Messung: Er zählt den Produkt-RAF-Callback und die Rückgabe des vorhandenen `canRender()`-Gates. Das Gate gibt denselben booleschen Wert zurück; es gibt keine Produktänderung und keinen zusätzlichen Frame- oder Simulationspfad. Die FPS-Intervalle stammen von einem zusätzlichen `requestAnimationFrame`-Sampler. Eingereichte Frames werden über erfolgreiche Gate-Aufrufe gezählt; im Produktpfad folgt darauf direkt `renderer.render()`.

`renderer.canRender()` ist in [renderer.ts](../../../../../../../apps/weltraum-browser/src/engine-v2/renderer.ts) als `inFlight < queueLimit` implementiert. `renderFrame()` zählt eine Ablehnung unmittelbar als `skipped.gpuBusy` in [index.ts](../../../../../../../apps/weltraum-browser/src/engine-v2/index.ts). Für Stadtblock und Halle gilt das Standardlimit 2. Der Renderer erhöht `inFlight` beim Rendern und verringert es nach `device.queue.onSubmittedWorkDone()`. In den vorliegenden Fenstern wurde diese Grenze nie erreicht.

### Fixtures und Fenster

- **F1:** URL `engineV2=stadtblock&stadtfall=F1`; eine Kugel in Schritt 30 an `[72,24,52]`, Radius 8, Impuls 2. Aktivfenster ab Schritt 60; Post-Input-Fenster ab Schritt 600.
- **Hallenspheres / Kugelfall:** URL `engineV2=einsturz&bauwerk=halle`; 120 Kugeln, Schritte 1 bis 1191 in Zehnerschritten, Radius 5, Impuls 2. Aktivfenster ab Schritt 600; festes Post-Input-Fenster ab Schritt 2400.
- Jedes Fenster sampelt 1000 ms auf der natürlichen Produktuhr. `measure=1` erfasst zusätzlich `window.__engineV2.frames`; ohne Messmodus bleibt `window.__engineV2` absent.
- Ruhe gilt nur bei `bodyCount=0`, `movingBodies=0`, `activeBodies=0` und allen `schutt-audit`-Ruhefeldern gleich null für 30 aufeinanderfolgende Worker-Schritte.

Der Worker ignoriert `scheduledEdits`, wenn `measure=false` (`simulation.worker.ts`: `measure ? scheduledEdits ?? [] : []`). Für den Modus ohne Messung sendet der Test deshalb dieselben Eingaben als Live-`edit` nach dem vorherigen Step-Bericht. Der Rohdatensatz hält Zielschritt, Sendeschritt, tatsächlich angewendeten Schritt, entfernte Zellen und erste Freigabe einzeln fest. So bleibt eine verspätete Nachricht sichtbar, statt als identischer Simulationslauf ausgegeben zu werden.

## Bildtakt je Fenster

| Fixture | Modus | Fenster / Startschritt | Produkt-RAF/s | Eingereichte Frames/s | `canRender`-Ablehnungen | Ruhe am Post-Input-Fenster |
|---|---|---:|---:|---:|---:|---|
| F1 | ohne | aktiv / 63 | 31,42 | 31,42 | 0 | – |
| F1 | mit | aktiv / 60 | 31,26 | 31,26 | 0 | – |
| F1 | ohne | nach Eingriff / 602 | 30,58 | 30,58 | 0 | bestätigt |
| F1 | mit | nach Eingriff / 604 | 31,10 | 31,10 | 0 | bestätigt |
| Hallenspheres | ohne | aktiv / 603 | 30,86 | 30,86 | 0 | – |
| Hallenspheres | mit | aktiv / 602 | 30,67 | 30,67 | 0 | – |
| Hallenspheres | ohne | nach Eingaben / 2401 | 30,58 | 30,58 | 0 | **nicht ruhig** |
| Hallenspheres | mit | nach Eingaben / 2401 | 31,37 | 31,37 | 0 | **nicht ruhig** |

Alle vier Messmodus-Fenster enthalten 31 oder 32 Frameeinträge und jeweils `measurementSkippedGpuBusySum=0`; der instrumentierte direkte GPU-Busy-Zähler ist in allen acht Fenstern null. Die Produkt-RAF-Rate stimmt in jedem Fenster mit der Frame-Einreichungsrate überein.

Beim Hallenfenster in Schritt 2401 war `movingBodies=0`, aber die Welt noch aktiv. Ohne Messmodus: 204 aktive von 214 Körpern, 7108 aktive lose Zellen, 21469 Partikelzellen, 4187 Flugpakete und 4995 Rückführungs-Arbeitseinheiten. Mit Messmodus: 208 aktive von 212 Körpern, 5618 aktive lose Zellen, 19747 Partikelzellen, 3149 Flugpakete und 2497 Rückführungs-Arbeitseinheiten. Das Fenster wird daher nicht als Ruhe bezeichnet.

Als zusätzliche leere Seitenkontrolle maß der frühere HWND-gebundene Lauf `baseline-control-2026-12-03T17-42-20-510Z.json` p50 33,0 ms und p95 33,5 ms. Die vorherige 5-Sekunden-Kontrolle `baseline-control-2026-12-03T17-18-02-462Z.json` hatte p50 32,7 ms und p95 33,2 ms.

## Eingabe-, Entfernungs- und Freigabeabgleich

| Fixture | Modus | Tatsächlich angewandte Zielschritte | Erste Entfernung | Erste Freigabe |
|---|---|---|---|---|
| F1 | ohne Messmodus | 1/1 exakt: Schritt 30, Live-Edit nach Bericht 29 | Schritt 30: 612 Zellen (`directRemovedCellsTotal=612`) | Schritt 47 |
| F1 | mit Messmodus | 1/1 exakt: Schritt 30 | Schritt 30: 612 Zellen (`directRemovedCellsTotal=612`) | Schritt 47 |
| Hallenspheres | ohne Messmodus | 120/120 übernommen; 114 exakt, 6 um einen Schritt verspätet | Schritt 1: 482 Zellen | Schritt 3 |
| Hallenspheres | mit Messmodus | 120/120 exakt gemäß Worker-Schedule | Schritt 1: 482 Zellen | Schritt 3 |

Die verspäteten Live-Edits lagen bei den Sollschritten 461, 851, 861, 1061, 1071 und 1191 und wurden jeweils einen Schritt später angewendet. Kein Edit ging verloren. Für alle 120 gepaarten Eingaben stimmen `removedCells` und `directRemovedCellsTotal` zum tatsächlichen Anwendungszeitpunkt zwischen den Modi überein; erste Entfernung und erste Freigabe stimmen ebenfalls überein. Das Hallenbild bei Schritt 2401 ist dennoch nicht schrittidentisch: die sechs verzögerten Eingaben ändern die zeitliche Folge. Die exakten Rohreihen stehen pro Eingabe im JSON unter `comparisons`.

## Korrektur früherer F1-Zeilen

Die älteren `baseline-control-*.json`-Dateien bleiben unverändert. Ihre leeren Seitenmessungen und Monitorzuordnung sind gültig. Die dort als F1 ohne Messmodus bezeichneten Läufe sind **keine gültige F1-Szenenmessung**: Der damalige Harness setzte `scheduledEdits` in eine `measure=false`-Worker-Startnachricht; der Worker ignoriert dieses Feld in diesem Modus. Die F1-Zeilen daraus dürfen nicht als F1-Aktiv-/Ruhevergleich verwendet werden. Die oben dokumentierte 18:13:15Z-Reihe korrigiert das durch Live-Edits und prüft tatsächliche Anwendung.

Auch `modusvergleich-2026-12-03T18-02-32-490Z.json` ist als Modusvergleich ungültig, weil dessen Modus-ohne-Schedule ebenfalls vom Worker ignoriert wurde. Der fehlgeschlagene Start `modusvergleich-2026-12-03T18-00-10-204Z.json` enthält keinen Frame-Sample; die Assertion erwartete `fatal=null`, während der fehlerfreie Zustand `undefined` war. Beide Versuche bleiben als Rohartefakte erhalten und werden hier nicht als gültige Messwerte gewertet.

## Verifikation und Grenze

- **PASS:** sichtbarer Chrome-Lauf auf der Produktvorschau; acht feste Messfenster, Renderer/Gate-Zähler, reale HWND-zu-DisplayConfig-Zuordnung.
- **PASS:** `node --check tests/engine-v2/n11-bildtakt.mjs`.
- **PASS:** PowerShell-Parser und isolierter C#-Interop-Kompilierschritt für `tests/engine-v2/n11-display.ps1`.
- **FAIL:** Abnahmegrenze ≤16,7 ms auf diesem 32-Hz-RDP-Ausgabepfad. Das 32-Hz-Fenster kann diese Grenze nicht liefern; an Anzeigeeinstellungen wurde nichts verändert.

Keine Kandidaten-WASM-Reihe ist Teil dieses Datensatzes.

## Vorabprüfung für die nächste Kandidatenreihe

Der Harness verlangt für neue Läufe jetzt `--commit <vollständige-40-stellige-SHA>`. Vor Chrome-Start lädt er direkt aus der angegebenen Preview `engine-v2/threaded-simd/hestia_core_bg.wasm`, hasht die tatsächlich gelieferte Antwort und vergleicht sie mit `apps/weltraum-browser/public/engine-v2/threaded-simd/hestia_core_bg.wasm` aus genau diesem Git-Commit. Ein HTTP-Fehler oder Hashunterschied wird vor dem Browserstart als `preflight-failed` im neuen Rohsatz gespeichert und beendet den Lauf. Die bereits gespeicherten Rohdaten bleiben unverändert und erhalten keinen nachträglich erfundenen Hash.

Finaler Aufruf nach Freigabe des Kandidaten-Ports:

```powershell
node tests/engine-v2/n11-bildtakt.mjs --base-url http://127.0.0.1:<KANDIDATEN-PORT> --commit <VOLLSTAENDIGE-40-STELLIGE-COMMIT-SHA> --sample-ms 1000
```

Der Commit-Dateipfad wurde statisch gegen den vorhandenen Baseline-Commit geprüft: 4.803.559 Bytes, SHA-256 `68d3d6f6aeb85a737e4a92be79aa80197a2149401ca02d10b74347a8458b9094` für Commit `3fed6c06409f9d0286bae9ba0fad52feede1666e`. Der Kandidaten-Port wurde noch nicht abgefragt; dessen gelieferter Hash bleibt für den späteren Lauf offen.
