# Befund Probe-Zusammenführung (Kern 3fed6c06 + Bild 61a05973, Basis a78e2053)

Klon: $S/merge_probe/repo (nur dort gearbeitet; /home/user/weltraum-spiel unverändert, nichts gepusht).
Methode: Kern ausgecheckt, Bild mit `merge --no-commit --no-ff` eingemischt. Ergebnis: 4 Konfliktdateien, alle unter
apps/weltraum-browser/src/engine-v2/. Die Dateien in spikes/wxg-07 und docs/hestia/target-pc zeigten nur Zeilenenden-Rauschen (ignoriert).

## 1. Dateien mit Konflikt (alle Inhalt, keiner "gelöscht gegen geändert", keiner binär)

### particles.ts (1 Stelle, aber die ganze Datei)
- Kern: Staub bleibt ein 2D-Canvas. Neu: Farben je Material (coreColors, Palette der Stadt/Site), Signatur
  `createParticles(canvas, city, site)`, `replace`/`render` mit Material-IDs.
- Bild: Staub in eine GPU-Pipeline umgebaut (`createParticles(device)`, WGSL, `srgbColorWGSL`, Ziel rgba16float, `add`/`draw`).
- Auflösung: Das ist ein echter Widerspruch zweier Bauweisen, kein Textkonflikt. Die Kern-Seite gewinnt (sie trägt
  Materialfarben und Flug-Voxel-Logik). Die GPU-Umstellung der Bildlinie ist Mehrarbeit über den Auftrag hinaus (siehe Punkt 5).
  Entscheidung für den Planer: GPU-Partikel verwerfen (einfach) oder auf Material-IDs erweitern (Aufwand).
  Wenn verworfen: Die Canvas-Farben sind sRGB und werden vom 2D-Canvas direkt gezeichnet, also gehen sie am neuen Linear-Pfad vorbei;
  Farbwirkung im Bild prüfen.

### renderer.ts (2 Stellen)
- Stelle 1 (Zeile ~109, Typ `diagnostic`): Kern fügt `drawFlightVoxels`, `terrainAppearanceOnSleep` hinzu; Bild fügt `colorChart` hinzu.
  Auflösung: beide Felder behalten (reine Vereinigung).
- Stelle 2 (Zeile ~715, Rückgabeobjekt): Kern liefert `updateFlightVoxels(changes)`, Bild liefert `addParticles: particles.add`.
  Auflösung: `updateFlightVoxels` behalten; `addParticles` nur behalten, wenn die GPU-Partikel bleiben (sonst weg, samt
  `createParticles(device)`, `particles.draw(...)` im Compose-Pass und `particleStep` in `render()`).
- Hinweis: Kern ändert die Zielformate (Flug-Voxel-Pipeline, `meshPipeline(..., entryPoint, buffers)`), Bild stellt alle Ziele auf
  `radianceFormat` (rgba16float) um. Die automatisch gemischten Teile müssen gegengeprüft werden, ob die neue Flug-Voxel-Pipeline
  (`flightGeometry`) auch das richtige Zielformat bekommt.

### shaders.ts (1 Stelle)
- Kern: `createMeshShader(paletteShader, flightVoxels)`, neue Konstante `restingBodySurface = 0.5`, Albedo mit `select(surface.w, 0, surface.w == resting)`,
  neuer Vertex-Eintrag `flightVoxelVertex`.
- Bild: dieselbe Zeile, Albedo-Farbe über `srgbColorWGSL(0.67, 0.46, 0.29)` in linear umgerechnet.
- Auflösung: Kern-Signatur und `select(...)` behalten UND darin die Farbe als `srgbColorWGSL(0.67, 0.46, 0.29)` setzen.
  Also: `mix(slate, ${srgbColorWGSL(0.67,0.46,0.29)}, select(surface.w, 0.0, surface.w == ${restingBodySurface}))`. Der Import von colorSpace bleibt (Bild).
- Kern-Flug-Voxel-Farben (`coreFlightPaletteWGSL` in flightVoxels.ts, nur Kern, keine Konflikt) sind vermutlich sRGB-Rohwerte und
  müssten ebenfalls durch `srgbColorWGSL` laufen, sonst sind Flug-Voxel gegenüber dem Rest heller/anders. Prüfen.

### index.ts (6 Stellen)
1. Zeile ~97: Kern erzeugt `particleCanvas` nur wenn `!drawFlightVoxels` und `createParticles(canvas, city, site)`; Bild entfernt den Canvas ganz.
   Lösung: Kern behalten, falls Canvas-Partikel bleiben.
2. Zeile ~137 (`root.append`): Kern hängt Canvas bedingt an; Bild nur `canvas, panel`. Lösung: Kern.
3. Zeile ~233 (Renderer-Aufruf `diagnostic`): Kern `drawFlightVoxels, terrainAppearanceOnSleep: terrain === "halle"`; Bild `colorChart`.
   Lösung: beide Felder zusammen in ein Objekt.
4. Zeile ~275: Kern `let flightSnapshot`; Bild `pendingParticles`. Lösung: `flightSnapshot` behalten; `pendingParticles` nur mit GPU-Partikeln.
5. Zeile ~355: Kern leer (Bild fügt Push in `pendingParticles` ein). Lösung: bei Canvas-Partikeln weglassen.
6. Zeile ~423: Kern `renderer.updateFlightVoxels(flightSnapshot)` + `particles?.render(view)`; Bild leert `pendingParticles` in `addParticles`.
   Lösung: Kern. Außerdem übernimmt Bild den Aufruf `renderer.render(view, { particleStep })` (auto gemischt, Zeile ~?): bei Verzicht
   auf GPU-Partikel `particleStep` wieder entfernen. `colorChart`/`pruefbild=1` aus Bild bleibt.

## 2. Beide Seiten geändert, ohne Konflikt gemischt
Das sind dieselben vier Dateien (nur sie wurden von beiden angefasst; Schnittmenge der Dateilisten = 4). Auto-gemischte Teile darin:
- renderer.ts: Kern (projectBodyPose, Flug-Voxel-Pipeline, `meshPipeline`-Parameter) und Bild (Linear-Ziel, Display-Pass, Chart, GpuTimes.displayMs)
  berühren verschiedene Zeilen. Textlich sauber, fachlich Risiko (Zielformat der Flug-Voxel-Pipeline, Reihenfolge der Zeitstempel `lastStamp`).
- shaders.ts: restliche Bild-Änderungen (Himmel, `slate` über srgbColorWGSL) und Kern-Änderungen (`projectVertex`, `flightVoxelVertex`) sind getrennt: sieht sinnvoll aus.
- index.ts, particles.ts: außerhalb der Konfliktstellen unauffällig, hängen aber an der Partikel-Entscheidung.
Fachliche Querabhängigkeiten ohne Textkonflikt (Risiko):
- Bild-Tests `tests/engine-v2/{temporal-rock,position-fault,returned-material-gpu}.mjs` laufen gegen den neuen Renderer; Kern ändert
  `simulation.worker.ts`, `protocol.ts`, `coreSelection.ts`, `flightVoxels.ts` (nur Kern). Prüfen, ob diese Tests Partikel-/Pose-Schnittstellen nutzen.
- Kern ändert tests/engine-v2/lagoon-comparison.mjs, Bild verändert Lagune-Shader (lagoonShaders.ts, lagoonSky.ts) und die Bildmessung: Lagune-Vergleiche ändern sich durch Farbpipeline.
- Bild sites.json/sites.ts (neue `cameras.referenz`, `verticalFovDegrees`): Kern berührt diese Dateien nicht; Kern-particles liest `site.ground.blockMaterials` (vorhanden). Unkritisch.

## 3. WASM-Bauten
- Geändert nur von der Kernlinie: je Ordner `hestia_core.js` und `hestia_core_bg.wasm` in scalar, simd, threaded-scalar, threaded-simd (8 Dateien).
  Die Bildlinie hat dort nichts geändert (`git diff Basis..Bild` leer). Merge bringt sie also unverändert von Kern.
- Neue sha256 (Kern, Anfang): scalar f743a7d6, simd e50f0439, threaded-scalar c12d57e6, threaded-simd 68d3d6f6.
  Alte (Basis): scalar 2cb91789, simd af3145ff, threaded-scalar de6b5cfb, threaded-simd 33c54fc8.
- Bindungen an die NEUEN Hashes (liegen schon im Kernstand, passen): 
  docs/hestia/engine-v2/phase-4/schutt-1/RUHEDARSTELLUNG.md
  docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/ruhedarstellung/summary.json
- Bindungen an die ALTEN (Basis-)Hashes: 
  apps/weltraum-browser/tests/engine-v2/harte-grenzen.spec.ts (Zeile ~92, `baseHashes`: bewusst die Basis als Vergleich, vermutlich so gewollt, nicht ändern ohne Rückfrage)
  docs/hestia/engine-v2/integration-2/ERGEBNIS.md, rohdaten/e8-abgleich.json, rohdaten/e8-matrix/parity-*.json (historische Belege der Basis).
- Bildlinie bindet ebenfalls die alte simd-Basis: docs/hestia/engine-v2/phase-4/bild-1/messung/{vorher,nachher}/messung.json,
  messung/versuch-01-sandbox/messung.json, versuch-02-messsperre/messung.json und messung/transfervergleich.json enthalten
  den sha256 von simd/hestia_core_bg.wasm (af3145ff...). `aufnahme.mjs` schreibt diese Hashes selbst (Zeilen ~273-276, `log.files`).
  Nach der Zusammenführung stimmt dieser Hash nicht mehr mit dem Build überein. Bildmessungen (Screenshots, Vergleich) sind mit dem
  alten Kern aufgenommen: neu aufnehmen, falls sie als Beleg für den gemischten Stand gelten sollen.
- Weltprüfsummen: Kern ändert engine/hestia-core/src/{checksum.rs, physics/state_hash.rs (187 Zeilen), replay.rs}. Folgende Aufzeichnungen
  und Belege hängen an der Kern-Weltprüfsumme und sind schon im Kernstand erzeugt: docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/**
  (u. a. nacharbeit/abnahme-rx/*/*.steps.json.gz, kern/abnahme, referenzen/g5-*, g6) und docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/**.
  Die Bildlinie ändert den Kern nicht, deshalb bleiben diese gültig, solange der Kern nicht neu gebaut wird.
  Nicht geprüft (kein Bau, keine Tests): ob Pixel-/Messbelege der Kernlinie (schutt-1/ruhedarstellung, reference-scenes, wueste-ruhe) durch die neue
  Farbpipeline der Bildlinie ungültig werden. Das ist wahrscheinlich: Bild ändert Farbwerte aller Szenen.
- Alle PNG und *.steps.json.gz blieben LFS-Zeiger (GIT_LFS_SKIP_SMUDGE=1).

## 4. Statistik gegen die Basis
- Kern: 2847 Dateien, +6.722.730 / -2.308 Zeilen (559 PNG). Verteilt: docs/hestia/engine-v2/phase-4 ca. 2750 (harte-grenzen ca. 2580+113, schutt-1 65),
  engine/hestia-core 48, tests/engine-v2 22, src/engine-v2 8, public/engine-v2 8 (4 Bauten x 2), tests/unit 3.
- Bild: 67 Dateien, +23.982 / -117. Davon docs/hestia/engine-v2/phase-4/bild-1 ca. 46 (messung nachher/vorher/referenz/adapter),
  src/engine-v2 ca. 13 (inkl. terrains 2, stadtblock 1), tests/engine-v2 3.
- Gemeinsam geändert: 4 Dateien (index.ts, particles.ts, renderer.ts, shaders.ts).

## 5. Hat die Bildlinie über ihren Auftrag hinaus etwas geändert?
- Nichts unter engine/ (Rust-Kern), nichts am Worker (simulation.worker.ts, protocol.ts), nichts unter public/engine-v2. Gut.
- Außerhalb "nur Renderer und Shader" liegt aber:
  - particles.ts + index.ts: Staub/Schutt von 2D-Canvas auf GPU umgebaut, mit neuem Datenfluss (`pendingParticles`, `addParticles`, `particleStep`). Das ist eine
    Funktionsänderung am Spieler-Pfad (Partikel), nicht nur Farbe. Hauptursache der Konflikte.
  - terrains/sites.json und terrains/sites.ts: neue Kamera `cameras.referenz` und `verticalFovDegrees` (Messdaten für den Vergleich, kein Renderer).
  - camera.ts, sprengplatz.css, biomeAppearance.ts, stadtblock/cityMaterialShader.ts: Darstellung/Kamera/Stil; gehören noch ungefähr zur Darstellung.
  - index.ts: neue URL-Option `pruefbild=1` (Farbchart-Diagnose).
  - tests/engine-v2/{temporal-rock,position-fault,returned-material-gpu}.mjs: Tests angepasst (Belege, im Rahmen).
  - docs/hestia/engine-v2/phase-4/bild-1/** (Belege, im Rahmen), darin referenz/schatten.cpp, auswerten.py, vergleich.py (Hilfswerkzeuge).

## 6. Empfehlung (fünf Sätze)
1. Vom Kernstand 3fed6c06 ausgehen und Bild 61a05973 einmischen, nicht umgekehrt, weil alle 8 WASM-Dateien und die großen Belege schon dort liegen.
2. Zuerst die Partikelfrage klären (GPU-Partikel der Bildlinie verwerfen und nur die Farben in die Kern-Canvas-Partikel übernehmen ist die kleinste Lösung), dann particles.ts und index.ts nach Kern lösen und die vereinigten `diagnostic`-Felder behalten.
3. shaders.ts und renderer.ts per Hand zusammenführen (Kern-Signaturen plus `srgbColorWGSL`/Linear-Ziele) und dabei prüfen, dass Flug-Voxel-Pipeline und `coreFlightPaletteWGSL` im Linear-Pfad die richtigen Farben und Zielformate nutzen.
4. Danach `git diff` der WASM-Ordner gegen den Kernstand muss leer sein (Prüfung: sha256 der 4 `hestia_core_bg.wasm` gleich wie oben), und `tsc`/`npm run build` plus die Unit-Tests in tests/unit/engineV2*.test.ts laufen lassen.
5. Dann die Bildbelege (bild-1/messung, Hash von simd-wasm in messung.json) und die Pixel-Belege der Kernlinie (schutt-1/ruhedarstellung, reference-scenes, wueste, lagune) neu aufnehmen oder als "vor Zusammenführung" kennzeichnen; `harte-grenzen.spec.ts baseHashes` und die Belege integration-2 nicht anfassen.
