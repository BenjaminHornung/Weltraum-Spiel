# Befund Bildrate ~30 fps (Quelltextanalyse, nichts gebaut)
Pfade relativ zu apps/weltraum-browser/src/engine-v2/

## Belegt am Quelltext
- Bildpfad stadtblock (ohne greifer=1) = gleicher Pfad wie einsturz: index.ts:442-453 `animate`: requestAnimationFrame(animate) wird IMMER sofort neu angefordert, dann renderFrame. Kein await davor.
  (Nur mit diagnostic.timerThrottle + fps-Parameter gäbe es setTimeout, index.ts:444-447; URL hat kein fps.)
- renderFrame index.ts:359-: frameInterval=0 (kein fps=, index.ts:141-142) -> Throttle-Zweig (366) greift nicht.
  Einziges Tor: `if (!renderer.canRender()) { skipped.gpuBusy++; return; }` index.ts:378.
  canRender = inFlight < queueLimit (renderer.ts:671). queueLimit = site?1:2 (index.ts:133); stadtblock ist keine "site" (sites.json: nur lagune, wueste) -> 2.
  inFlight++ bei Submit, -- erst wenn device.queue.onSubmittedWorkDone() aufloest (renderer.ts:466-473). Das ist die einzige Rueckkopplung Grafikkarte -> naechstes Bild.
- Es wird jedes rAF gezeichnet, nicht nur bei neuem Worker-Stand (kein "nur bei Aenderung"-Test; updatePoses nur bei neuem Schritt, index.ts:~388).
- Worker hat eigene Uhr (simulation.worker.ts:446-458, 538, 544: setTimeout/Deadline, stepIntervalMs); eine Nachricht je Schritt (60/s). Hauptthread-Verarbeitung (index.ts:311-346) ist klein (Aenderungslisten anwenden, Probe-Eintrag). Schritte (633/10,5 s) sind unabhaengig vom Bildtakt -> passt zu 60 Schritte/s bei 30 Bildern.
- measure=1 aendert: Zeitstempel-Abfragen + 4 Auslese-Puffer (renderer.ts:97,275-279, 511, 585-589, 625-636); je Bild eine mapAsync-Promise, nicht awaited im Bildpfad (index.ts:429-432). Findet sich kein freier der 4 Puffer, wird das Bild trotzdem gezeichnet, nur ohne gpu (-> missingGpuFrames). Dazu je Schritt Probe-Daten (index.ts:330-343), Test-Hook `window.__engineV2Diagnostic`. Keine Bildratenbremse.
- Zaehler: frameSamples = Anzahl cpuIntervalMs != null der ZUGEZEICHNETEN Bilder (schutt-audit.mjs:84,113); cpuIntervalMs = Abstand Submit zu Submit (index.ts:407). gpuFrames = frames.length (cityRunMetrics.ts:55) = alle gezeichneten Bilder, auch ohne Grafikzeit (missingGpuFrames separat). Ausgelassene Rahmen (gpuBusy) erzeugen KEINEN Eintrag. => gpuFrames=323 heisst: nur 323 Bilder wurden wirklich abgeschickt. Kein Zaehl-Artefakt "nur jedes zweite Bild als Probe".
- Bewusste Bremse: nur der fps=-Parameter (nicht gesetzt) und queueLimit. gpuLoad.ts ist reine Mess-Last (Kommentar: "continues to request every RAF"), nur mit diagnostic.gpuLoad.
- Test-Hinweis: stadtfaelle.spec.ts:~330 nennt Aufnahmen "live-60hz" -> Erwartung war 60 Hz.

## Urteil
(a) Zaehl-/Probenartefakt: ausgeschlossen (belegt) fuer die Zahl der Bilder; frameP95 33,86 ms passt zu "jedes zweite Vsync".
(b) measure=1 als Ursache: unwahrscheinlich; Auslese wartet nicht im Bildpfad. Nicht ausgeschlossen: Timestamp-Resolve/Copy je Bild kostet Zeit auf der GPU-Seite, aber GPU-Zeit p95 1,29 ms.
(c) Produktpfad: wahrscheinlich. Mechanismus am Quelltext: Gate inFlight<2 + onSubmittedWorkDone. Wenn onSubmittedWorkDone in Chrome (Present auf Vsync, blit in getCurrentTexture, renderer.ts:463-465) erst nach ~1-2 Frames aufloest, bleibt inFlight bei 2 und jedes zweite rAF faellt mit skipped.gpuBusy aus. Das ist aber aus dem Quelltext nicht beweisbar. Alternative (nicht Quelltext): Chrome/Compositor/Monitor laufen real mit 30 Hz (rAF selbst 30/s), oder Hintergrundlast. Sicherheit: Messzaehlung belegt; gpuBusy-Ursache wahrscheinlich; Abgrenzung gegen 30-Hz-rAF offen.

## Kleinste Pruefung (5 Min)
Daten ohne Neustart: im Lauf `window.__engineV2.frames` auswerten: Summe `skipped.gpuBusy` und `skipped.longestRafGapMs` (Feld je Bild, wird je gezeichnetem Bild auf 0 zurueckgesetzt, index.ts:424). Dazu in der Konsole: Zaehler `let n=0;(function f(){n++;requestAnimationFrame(f)})();setTimeout(()=>console.log(n/10),10000)` mit und ohne &measure=1.
- rAF-Rate 60, aber gpuFrames ~30 und gpuBusy ~ Zahl der fehlenden Bilder => (c) bestaetigt (Gate).
- rAF-Rate selbst ~30 => Chrome/Display/Compositor-Problem (nicht App), Messung unschuldig.
- Gegenprobe: Zeile index.ts:378 (`if (!renderer.canRender()) ...`) auskommentieren oder `window.__engineV2Diagnostic={queueLimit:...}` ist nur 1|2; also queueLimit-Default in index.ts:133 auf 3 setzen (renderer.ts:94 nimmt den Wert) -> Rate steigt auf 60 = bestaetigt.
- Gleiche URL ohne measure=1 (rAF-Zaehler + document.title/HUD egal): Bilder je s per Zaehler in renderFrame.

## Kleinste Aenderung (Beschreibung)
Gate lockern: Bild nicht auslassen, wenn inFlight>=queueLimit, sondern Anzahl begrenzen auf 3 (queueLimit 3 fuer stadtblock) oder das Gate nur auf echte Rueckstaende (z.B. >100 ms alt) beziehen; Rueckkopplung nicht auf onSubmittedWorkDone stuetzen, sondern auf rAF-Takt. Erst nach Pruefung oben umsetzen.
