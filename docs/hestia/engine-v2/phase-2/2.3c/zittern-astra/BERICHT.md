# Hestia Engine V2 · Zittern bei fester Kamera

**Der Wechsel der vier Lichtphasen erzeugt das Zittern im unbeschädigten Haus und auf dem unberührten Sprengplatz.** Bei eingeschaltetem Licht unterscheiden sich die Szenenbilder 82 und 83 um bis zu 79 bzw. 70 RGB-Stufen. Bild 86 stimmt in beiden Szenen vollständig mit Bild 82 überein. Eine Gegenprobe hält im Browser ausschließlich das Phasenfeld des Frame-Uniforms auf 0. Beide Szenen liefern dann bei vollem Licht viermal exakt dasselbe Bild. Die einzelnen Beiträge von Schatten, Umgebungsverdeckung, Historienmischung und Hochskalierung sind damit noch nicht getrennt.

## Messung vom 30.11.2026

Sichtbarer Google Chrome, NVIDIA RTX PRO 500 Blackwell Generation Laptop GPU, WebGPU ohne Fallback, 1280 × 720 bei DPR 1. Beide Aufrufe liefen unter exklusiver gemeinsamer Messsperre. Branch `feature/hestia-engine-v2-phase-2-3c`, HEAD `7d639823`, mit vorhandenen lokalen Änderungen. Verwendet wurde das bestehende dist. Die Engine-V2-Quellen in den Source Maps stimmen mit den TypeScript-Dateien im Worktree überein. Das SIMD-WASM hat SHA-256 `eeba5cb4f8ede120106c57d455205d7f8399109949db8be1b64783f1a423aee3`. Dies ist die in 2.3c dokumentierte Zwischenfassung.

Ohne Eingabe ab dem 80. gerenderten Bild auf Worker-Posendaten gewartet. Nach dem Renderaufruf im selben RAF den WebGPU-Canvas in einen 2D-OffscreenCanvas kopiert und RGBA ausgelesen. Fünf aufeinanderfolgende Szenenbildnummern geprüft. Das erste Bild hatte im Volllicht 1.717 bzw. 2.619 Farben. DOM, Partikel-Overlay und wiederholte Ausgaben zählen nicht als Szenenbilder. Die Messung trifft keine Aussage über Bildrate oder GPU-Zeit.

| Szene, Profil | n | Abweichende Pixel gegenüber n, Reihenfolge +1 / +2 / +3 / +4 | Davon maximale RGB-Kanaldifferenz > 10, gleiche Reihenfolge |
|---|---:|---|---|
| Haus, voll | 82 | 6424 / 4956 / 5132 / 0 | 913 / 514 / 171 / 0 |
| Haus, ohne Dirty-History-Prüfung | 82 | 6424 / 4956 / 5132 / 0 | 913 / 514 / 171 / 0 |
| Haus, ohne Geländestrahlen | 82 | 2 / 2 / 1 / 0 | 0 / 0 / 0 / 0 |
| Haus, ohne Strahlen und Dirty-History-Prüfung | 83 | 4 / 1 / 2 / 0 | 0 / 0 / 0 / 0 |
| Haus, 20 fps mit Bildkopie | 81 | 5132 / 5458 / 6140 / 0 | 171 / 647 / 565 / 0 |
| Haus, 20 fps mit present=standard | 81 | 5132 / 5458 / 6140 / 0 | 171 / 647 / 565 / 0 |
| Sprengplatz, voll | 82 | 13195 / 10800 / 9424 / 0 | 2458 / 1381 / 959 / 0 |
| Sprengplatz, ohne Dirty-History-Prüfung | 82 | 13195 / 10800 / 9424 / 0 | 2458 / 1381 / 959 / 0 |
| Sprengplatz, ohne Strahlen und Dirty-History-Prüfung | 82 | 10 / 6 / 6 / 0 | 0 / 0 / 0 / 0 |
| Beide Szenen, volle Beleuchtung mit fester Phase | je eigener Lauf | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |

**Lage und Anteil.** Von 921.600 Pixeln ändern sich zwischen Bild 82 und 83 im Haus 0,697 %, am Sprengplatz 1,432 %. Über der alten Schwelle liegen 0,099 % bzw. 0,267 %. Beim Haus liegen diese 913 Pixel innerhalb x=361–707, y=317–548, davon 721 im dritten horizontalen Bildviertel. Am Sprengplatz liegen die 2.458 Pixel innerhalb x=295–954, y=22–460, davon 1.335 im zweiten Viertel. Ursprung oben links. Ohne Strahlen bleiben einzelne Differenzen von einer Farbstufe. Ohne räumliche Historienverwerfung bleibt das volle Muster erhalten. Der 20-fps-Lauf mit Cache hatte bis zur Aufnahme 163 Wiederholungen, der direkte Lauf null.

**Ruhefenster.** Die Volllichtfenster enthalten acht Worker-Schritte im Haus und sieben am Sprengplatz. Die Posenberichte enthalten jeweils null Körperpaare, null Mitgliedschaftswechsel und null Translation oder Drehung. In beiden Fenstern meldet der Worker null bewegte Körper, Partikel und übertragene Blöcke. Die zusätzlichen Kernzähler für geänderte und unterdrückte Blöcke fehlen in diesem WASM. Die tatsächlich übertragenen Blockzahlen sind verfügbar. Szenen nach Explosionen mit ruhenden oder weiter bewegten Körpern wurden nicht separat vermessen.

## Ursachen im Code

- **Phasentakt.** `apps/weltraum-browser/src/engine-v2/renderer.ts:326–340,387` übergibt für jedes neue Szenenbild `frameIndex % 4`. Der Shader wählt daraus in `shaders.ts:228–248` eine von vier Vollauflösungspositionen pro Halbauf­lösungspixel. `shaders.ts:186–201` berechnet dort Sonnenabschattung und Umgebungsverdeckung. An einer Schattengrenze können benachbarte Abtastpunkte unterschiedliche Ergebnisse liefern.
- **Historie und Rekonstruktion.** `shaders.ts:249–268` verwirft inkompatible Vorgänger oder mischt 25 % der neuen Probe ein. Das exponentielle Mittel kann bei periodischem Eingang selbst periodisch bleiben. In `shaders.ts:271–294` verschiebt die Phase außerdem das Hochskalierungsraster. Nachbartiefen, Normalen, Gewichte und der Rückfall auf volle Beleuchtung bei fehlenden Kandidaten hängen von der Abtastposition ab. Diese Mechanismen erklären die Ortsabhängigkeit. Ihr jeweiliger Anteil ist offen.
- **Physik und Meshes.** `engine/hestia-core/src/physics.rs:618–634,666–667` erfasst Schlafzustand, Pose und geänderte Blöcke. `simulation.worker.ts:50–66,152–164` übernimmt Zustände und Änderungen. `index.ts:205–218` zählt die übermittelten Änderungen. `terrain.ts:22–31` markiert empfangene Blöcke zum Neuaufbau. `renderer.ts:247–262` überspringt identische Posen vor der AABB-Invalidierung. `voxelLighting.ts:76–96` aktualisiert die Bäume bei Änderungen, `lightBounds.ts:4–36` packt die gelieferten Boxen. Für den gemessenen Effekt braucht es weder Körper noch wiederholte Blockmeldungen.
- **Weitere Kandidaten.** Die vorhandene Bildkopie läuft bei einer ausgelassenen Darstellung wegen FPS-Limit (`index.ts:225–241`, `renderer.ts:315–320`). Der Fehler tritt schon ohne diesen Pfad auf. Die feste Phase beseitigt ihn bei unveränderter Kamera, Geometrie, Tiefe und unverändertem Strahlstartversatz. Float32-Präzision, Tiefenkonflikte und Self-Shadowing sind damit als eigenständige Taktquelle für diese Aufnahmen nicht erforderlich. Ob der Versatz die Differenzen einzelner Schattenpixel verstärkt, ist offen.
- **Früherer Nullbefund.** `tests/engine-v2/rest-observation.ts` vergleicht zwei Screenshots mit mindestens einer Sekunde Abstand und einer Schwelle von 10. Bei 60 neuen Bildern Abstand wiederholt sich dieselbe Phase. Das erklärt, wie ein Nullbefund trotz sichtbarer Änderungen möglich ist. Der tatsächliche Abstand des alten Bildpaars ist damit nicht nachgewiesen.

## Behebung und Abnahme

**Vorschlag für diesen Ruhefehler:** In `renderer.ts` bei unveränderter Kamera, Ausgabegröße, Beleuchtung, Gelände und Körpergeometrie/-posen ein fertig zusammengesetztes Ruhebild wiederverwenden. Vor dem Einfrieren eine definierte Anzahl neuer Lichtbilder zum Einschwingen zulassen. Bei jeder relevanten Änderung sofort neu rendern. Den vorhandenen Cache/Blit auch ohne FPS-Limit nutzbar machen. Preis: zusätzliche Vollbildtextur und Kopie bei ungedrosselter Ausgabe, korrekte Invalidierung und eine einzelne eingefrorene Lichtrekonstruktion. Bei dauernder Bewegung kann der Phaseneffekt weiter auftreten. Eine feststehende Abtastposition in `shaders.ts` wäre einfacher, verliert aber die zusätzliche räumliche Abdeckung. Die feste Phase im Versuch ist eine Ursachenprobe.

**Reproduktion:** Im Diagnoseordner `./run.ps1` ausführen. Für die Phasen-Gegenprobe `./run.ps1 --fixed` verwenden. Beide starten automatisch den lokalen Server und Chrome unter der gemeinsamen Sperre. [Messskript](measure.cjs) · [Starter mit Sperre](run.ps1) · [Profil-Rohdaten](results.json) · [Gegenprobe](fixed.json)

**Abnahmewert:** Nach dem Einschwingen bei Volllicht und fester Kamera müssen in beiden Szenen alle vier RGB-Differenzzahlen 0 sein. Als Zusatzprüfung für den Cache nach Kamerabewegung oder einem Eingriff ein sichtbar aktualisiertes Szenenbild verlangen. Diese Zusatzprüfung gehört zur späteren Umsetzung.
