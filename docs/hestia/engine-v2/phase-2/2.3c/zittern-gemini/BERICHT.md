# Unabhängige Code-Analyse: „Zittern“ in ruhigen Szenen (Hestia Engine V2)

Analysierter Stand: Worktree `C:/IFI_SourceCode/Temp/Hestia/.worktrees/hestia-engine-v2-phase-2-3c` (nur lesend geprüft).

## Kernergebnis & Erklärung des 1-Sekunden-Messfehlers

In einer völlig ruhigen Szene **ohne dynamische Körper** (unbeschädigtes Haus, unberührter Sprengplatz) sind Kamera, Geometrie, Terrain-Meshes, G-Buffer (`position`, `normal`) und alle Uniforms von Bild zu Bild **bit-identisch** — mit genau **einer einzigen Ausnahme**: `frame.control.x = frameIndex % 4` (`renderer.ts:332`).

Das sichtbare, dauerhafte Zittern von Untergrund und Voxeln entsteht primär durch **drei gekoppelte Effekte** in der 4-Phasen-Halbauflösungs-Lichtpipeline (Verfahren 2b in `shaders.ts:228-295`):

1. **Räumliches 1-Pixel-Wackeln im Upsampling (Nr. 1):** `upsample()` verschiebt das Bilinear-Gitter und die G-Buffer-Stützstellen in jedem Bild um `phaseOffset(phase)` — obwohl `history` alle 4 Phasen akkumuliert. Dadurch kreist die gesamte Schatten- und AO-Karte an jeder Licht- oder AO-Grenze dauerhaft um ±0,5 Vollpixel (1 Pixel Spitze-Spitze) in X und Y.
2. **Nicht konvergierender EMA-Grenzzyklus (Nr. 2):** `halfLight()` mischt binäre Schatten (`0`/`1`) und 5-stufiges AO (`0..1`) per `mix(previous.xy, light, 0.25)`. Wo sich die 4 Subpixel eines 2×2-Blocks unterscheiden, schwingt `history` im eingeschwungenen Zustand dauerhaft mit bis zu 28 % Sonnenlicht-Amplitude (15/30 Hz).
3. **Permanenter `compatible()`-Abbruch an Kanten und auf schrägem Untergrund (Nr. 3):** An jeder geometrischen Kante (Voxel-Ecke, Wand-Boden-Kehle, Fenster, Trümmer) und auf flach eingesehenem fernem Boden (`|dot(delta, forward)| >= 0.28 m`) verwirft `halfLight()` die Historie im Phasentakt; im `upsample()` fallen betroffene Pixel phasenweise auf `weightSum == 0 -> vec2f(1, 1)` (unverschattet, kein AO) zurück und blitzen mit 15/30 Hz.

**Nach Explosionen** (solange noch Körper wach sind) und im **Haufen** verstärkt zusätzlich **Nr. 4** (exakter Float32-`===`-Posevergleich in `renderer.ts:254`) das Zittern im 64-m-Schattenkorridor um bis zu Faktor 4.

**Warum der 1-Sekunden-Test 0 Abweichung fand:** Bei 60 Hz liegen zwischen zwei Bildern im Abstand von 1,0 s genau **60 Frames**. Weil `60 % 4 == 0` gilt und der EMA-Grenzzyklus nach ~30 Frames (`0.75^30 ≈ 0,00018 < 1/255`) eingeschwungen ist, sind Frame `N` und Frame `N + 4k` (also auch `N + 60`) **bit-identisch**, während aufeinanderfolgende Frames `N, N+1, N+2, N+3` stark voneinander abweichen. Bereits der V3b-Spike (`spikes/engine-v2-v3b-licht/BERICHT.md:81`) wies zwischen Phase 0 und Phase 2 auf **0,59 % der Pixel** (> 12.000 Pixel bei 1080p) Abweichungen von **> 10 RGB-Stufen** nach, ohne die Flimmer-Wahrnehmbarkeit am Monitor zu prüfen.

---

## Mechanismen nach Wahrscheinlichkeit geordnet

### 1. Phasenverschobenes Bilinear-Upsampling verschiebt Schatten & AO um ±1 Pixel (Sehr hoch / Sicher)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/renderer.ts:332` (`frameIndex % 4`)
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:228-232` (`phaseOffset`, `samplePixel`)
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:271-295` (`upsample`, besonders Zeilen 272-275 und 283-289)
- **Warum es zittert:**
  `history[halfPixel]` akkumuliert alle 4 Subpixel `(0,0), (1,0), (0,1), (1,1)` eines 2×2-Blocks; sein wahrer räumlicher Schwerpunkt liegt nahe der Blockmitte `(2*hx + 0.5, 2*hy + 0.5)`. `upsample()` berechnet jedoch `samplePosition = vec2f(pixel - phaseOffset(phase)) * 0.5` und behandelt den gesamten akkumulierten Texel so, als läge er an der *aktuellen* Subpixelposition `2*halfPixel + phaseOffset(phase)`.
  Für einen beliebigen Vollpixel `(2*hx, 2*hy)` wandern Stützstellen und Gewichte in jedem 4-Frame-Zyklus:
  - Phase 0 `(0,0)`: 100 % `history(hx, hy)` (Schwerpunkt `+0.5, +0.5`)
  - Phase 1 `(1,0)`: 50 % `(hx-1, hy)` + 50 % `(hx, hy)` (Schwerpunkt `-0.5, +0.5`)
  - Phase 2 `(0,1)`: 50 % `(hx, hy-1)` + 50 % `(hx, hy)` (Schwerpunkt `+0.5, -0.5`)
  - Phase 3 `(1,1)`: je 25 % aus 4 Nachbarn (Schwerpunkt `-0.5, -0.5`)
  Zusätzlich wird `candidate` in Zeile 283-284 bei `samplePixel(halfPixel, phase)` geladen, sodass sich sowohl `compatible()` als auch der Tiefen-Gewichtungsfaktor `1 / (1 + 10 * depth)` in jedem Bild ändern. **Jede Schattenkante und jede der 4 diskreten AO-Strahlgrenzen (`aoRadius = 1.5 m`) auf Boden und Voxeln verschiebt sich dadurch dauerhaft um 1 Vollpixel hin und her** — auch bei absolut unbewegter Szene und `bodies.size == 0` (unbeschädigtes Haus, Sprengplatz, nach Explosionen).
- **Wahrscheinlichkeit:** **Sehr hoch (sicher aktiv in jeder ruhigen Szene).**
- **Nachweis mit einer Zahl:**
  4 aufeinanderfolgende gerenderte Canvas-Frames `F_0..F_3` nach 1 s Einlaufzeit auslesen und die **maximale 4-Frame-Kanalspanne** je Pixel berechnen:
  $$\Delta_{\max}(x,y) = \max_{c \in \{R,G,B\}} \left(\max_{p \in 0..3} F_p(x,y,c) - \min_{p \in 0..3} F_p(x,y,c)\right)$$
  Kennzahl: Anteil der Pixel mit $\Delta_{\max} > 2$ (erwartet > 1 % im Haus/Sprengplatz, nach Explosionen deutlich höher) sowie $\max \Delta_{\max}$ (erwartet 25–70 RGB-Stufen an Schatten-/AO-Kanten). Gegenprobe: `frameIndex % 4` testweise konstant `0` setzen → $\Delta_{\max} = 0$ auf allen Pixeln.
- **Behebung:**
  - *Kurzfristig innerhalb von Halbauflösung:* Statt 1 gemeinsamem EMA-Texel je 2×2-Block alle 4 Subpixel-Lichtwerte phasenweise in einer **Vollauflösungs-Historie** (`fullSize`, z. B. `rg16float`) speichern und pro Frame nur das Viertel der Pixel der aktuellen Phase `(x & 1) | ((y & 1) << 1) == phase` aktualisieren (Checkerboard-/Quad-Reprojection im Vollbild ohne Bilinear-Phasenverschiebung). Bei ruhender Kamera konvergiert das Bild nach genau 4 Frames zu **exakt 0 Pixeländerung**!
  - *Falls Halbauflösungs-Textur bleiben muss:* `samplePosition` fest auf Blockmitte `(vec2f(pixel) - 0.5) * 0.5` statt `pixel - phaseOffset(phase)` legen (eliminiert das räumliche Gitterwandern, braucht aber zusätzlich Behebung von Nr. 2 und Nr. 3).

---

### 2. EMA `mix(previous.xy, light, 0.25)` erzeugt dauerhaften 4-Phasen-Grenzzyklus (Sehr hoch / Sicher)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:186-202` (binärer Sonnenschatten `0`/`1`, 4 diskrete AO-Strahlen in 0,25-Stufen)
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:242-267` (`mix(previous.xy, light, 0.25)` in Zeile 266)
- **Warum es zittert:**
  Selbst wenn alle 4 Subpixel eines 2×2-Blocks auf derselben ebenen Fläche liegen (`compatible() == true`, kein Historien-Reset), unterscheiden sich ihre Lichtwerte `L_0..L_3` an jeder Schatten- und AO-Grenze. Ein exponentiell gleitendes Mittel $H_t = 0.75 H_{t-1} + 0.25 L_{t \bmod 4}$ konvergiert bei periodischem Eingang nicht zu einem konstanten Mittelwert, sondern zu einem **dauerhaften 4-Perioden-Grenzzyklus**:
  - Horizontale Schattenkante `L = (1, 1, 0, 0)`: `H` schwingt permanent `0.520 → 0.640 → 0.480 → 0.360` (**Hub = 0,280**, d. h. 28 % volles Sonnenlicht ≈ 18–20 RGB-Stufen auf horizontalem Boden bei `dot(n, sun) = 0,611`).
  - Vertikale Schattenkante `L = (1, 0, 1, 0)`: `H` schwingt mit **30 Hz** zwischen `0.571` und `0.429` (**Hub = 0,143**).
  - Einzelsubpixel `L = (1, 0, 0, 0)`: `H` schwingt `0.366 → 0.274 → 0.206 → 0.154` (**Hub = 0,211**).
  - Dasselbe gilt für jede der 4 AO-Strahlgrenzen (je ±0,07 AO-Hub).
  Da die 4 AO-Strahlen in `shaders.ts:194-196` fest und deterministisch sind, bilden sie um jede Wand, Ecke und jeden Trümmerbrocken scharfe Stufenkanten auf dem Untergrund, die permanent flimmern.
- **Wahrscheinlichkeit:** **Sehr hoch (sicher aktiv in jeder ruhigen Szene, direkt belegt durch `spikes/engine-v2-v3b-licht/BERICHT.md:81`).**
- **Nachweis mit einer Zahl:**
  Auslesen der Halbauflösungs-Textur `light` über 4 aufeinanderfolgende Frames `L_0..L_3` in ruhender Szene und Berechnung von $\max_{p} |L_p.x - L_0.x|$ auf Texeln mit `compatible() == true` über alle 4 Phasen. Kennzahl: Anzahl Halbauflösungs-Texel mit Hub $> 0.10$ (exakte theoretische Spitzenwerte `0.280`, `0.211`, `0.143` im Histogramm sichtbar).
- **Behebung:**
  - *Beste Lösung (löst Nr. 1 + Nr. 2 + Nr. 3 gleichzeitig):* **Vollauflösungs-Lichtpuffer (`rg16float`, 1920×1080 ≈ 8 MiB)** mit 4-Phasen-Zeitmultiplexing (pro Frame nur die Pixel der aktuellen Phase mit `lighting()` aktualisieren, die anderen 3 Phasen unverändert behalten — z. B. per Compute-Pass mit `textureStore` in eine einzige persistente Lichttextur statt Ping-Pong-EMA). Bei ruhender Szene sind nach 4 Frames **alle** Pixel stabil (0 Flimmern, volle Schärfe ohne Upsampling-Artefakte, identische Strahlenzahl pro Frame!).
  - *Alternative bei Beibehaltung von Halbauflösung:* Entweder Ringpuffer der 4 Phasenwerte (exakter gleichgewichteter Mittelwert $(L_0+L_1+L_2+L_3)/4$ statt EMA → 0 Grenzzyklus-Hub) oder Konvergenzzähler (bei unveränderter Szene Akkumulation nach 4 Phasen einfrieren bzw. $\alpha = 1/N$ statt festem `0.25`).

---

### 3. Permanenter `compatible()`-Historien-Reset & `weightSum == 0`-Fallback (`vec2f(1)`) an Kanten und schrägem Untergrund (Sehr hoch)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:234-238` (`compatible`: `dot < 0.99`, `|dot(delta, n)| < 0.045`, `|dot(delta, forward)| < 0.28`)
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:249-253` (Historien-Reset in `halfLight`)
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:283-294` (`compatible`-Test, `max(0.001, bilinear)` und `if (weightSum == 0.0) return vec2f(1)` in `upsample`)
- **Warum es zittert:**
  Hier greifen zwei Unterfälle — beide bei völlig stillstehender Szene und `bodies.size == 0`:
  1. **Alle Voxel-Kanten, Ecken, Fensterlaibungen, Wand-Boden-Kehlen und Silhouetten:**
     Wenn ein 2×2-Block zwei verschiedene Flächen (oder Fläche + Himmel) überdeckt, scheitert `compatible(point, oldPoint, normal, oldNormal)` in `halfLight:253` bei jedem Phasenwechsel zwischen beiden Flächen. Die Historie wird dauerhaft jede 1–2 Frames verworfen, und `history[halfPixel]` springt im Takt zwischen dem Lichtwert von Fläche A und Fläche B. Im `upsample:283-285` prüft der Shader denselben Texel nur an `samplePixel(halfPixel, phase)`: In den Phasen, in denen der Nachbar-Texel auf der anderen Fläche landet, fällt er weg — verbleibende diagonale Nachbarn mit `max(0.001, ...)` übernehmen schlagartig 100 % Gewicht, oder bei `weightSum == 0.0` (Zeile 293) schnellt das Pixel auf **`vec2f(1.0, 1.0)` (volles Sonnenlicht, 0 AO)** hoch!
  2. **Flacher, schräg eingesehener Untergrund (besonders hinterer Sprengplatz-Boden):**
     Auf dem ebenen Boden der Sprengplatz-Szene (`camera.ts:24-25`: `eye = (-5, 10, 5)`, `forward = (0.836, -0.468, 0.287)`, Bodenhöhe `y = 4 m`, `Δy = 6 m`, Boden bis `z ≈ 85 m`) beträgt der Tiefenschritt pro Vollpixelzeile $|dz/dy_{\text{px}}| \approx (0.824 / H) \cdot z^2 / \Delta y$:
     - Bei `H = 1080`: überschreitet `0.28 m` ab **`z ≈ 46.9 m`** (2-Pixel-Taps im `upsample` bereits ab **`z ≈ 33.2 m`**).
     - Bei `H = 720` (oder Browserfenster mit Chrome-Leiste / kleinerer Höhe): überschreitet `0.28 m` ab **`z ≈ 38.3 m`** (2-Pixel-Taps ab **`z ≈ 27.1 m`**).
     Ab dieser Distanz scheitert `compatible()` **auf völlig ebenem Untergrund** bei jedem Zeilenwechsel (`phase 0/1` vs. `phase 2/3`)! In `halfLight` wird die Historie in Phase 0 und 2 permanent zurückgesetzt; in `upsample` scheitern für gerade Pixelzeilen in Phase 2/3 (und ungerade in Phase 0/1) **alle 4 Taps** (`|dy| = 1 -> depth >= 0.28`), sodass `weightSum == 0` greift und die Pixel im Schattengebiet (z. B. Schatten des hinteren Turms auf dem Sprengplatz) mit **30 Hz** zwischen Schatten und voller Helligkeit (`vec2f(1, 1)`) blinken!
     Dasselbe tritt im Haus an schräg eingesehenen Seitenwänden oder nach leichtem Absenken der Kamera auf dem Haus-Boden auf.
- **Wahrscheinlichkeit:** **Sehr hoch** (Kanten-Unterfall in *allen* Szenen sicher aktiv; Untergrund-Tiefenabbruch auf dem Sprengplatz ab ~38–47 m und bei flachem Kamerawinkel in allen Szenen sicher aktiv).
- **Nachweis mit einer Zahl:**
  1. Zähler im Debug-Shader (oder temporäre Farbmarkierung auf `vec4f(1,0,1,1)` in `shaders.ts:293` und `253`): Anteil der Vordergrundpixel mit `weightSum == 0.0` über 4 Phasen sowie Anteil der Halbauflösungs-Texel, die trotz `useHistory == 1` und `dirty.length == 0` in Zeile 253 die Historie verwerfen.
  2. Im 4-Frame-Readback: Anzahl Pixel mit $\Delta_{\max} > 50$ RGB-Stufen (typische Signatur des `vec2f(1)`-Fallback-Blitzens an Kanten und im fernen Bodenschatten).
- **Behebung:**
  - Primär: Vollauflösungs-4-Phasen-Puffer (wie bei Nr. 2) macht `upsample()` und den phasenübergreifenden `compatible()`-Vergleich auf Nachbar-Subpixeln im ruhenden Zustand komplett überflüssig (Vergleich erfolgt nur noch für denselben Vollpixel `(x, y)` gegen `oldPositions(x, y)`).
  - Unabhängig davon in `compatible()` (`shaders.ts:237`): Die Tiefentoleranz `0.28` ist eine fixe Weltkonstante, die auf schrägen Ebenen versagt; bei gleicher Ebene (`dot(n1, n2) >= 0.99` und Ebenenabstand `|dot(delta, normal)| < 0.045`) ist die Tiefe entlang `forward` auf derselben Ebene geometrisch irrelevant und darf durch eine distanz-/winkelabhängige oder reine Ebenenabstands-Prüfung ersetzt werden. Zudem sollte `weightSum == 0` statt `vec2f(1)` direkt `lighting(point.xyz, normal)` auswerten (betrifft nur wenige Kantenpixel).

---

### 4. Historien-Reset im 64-m-Schattenkorridor durch bit-exakten Pose-Vergleich (`===`) bei wachen Körpern (Mittel bis Hoch *nach Explosionen / im Haufen*; Ausgeschlossen bei unbeschädigtem Haus/Sprengplatz)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/renderer.ts:247-265` (`updatePoses`, besonders `===` in Zeile 254 und `invalidation.push` in Zeilen 255, 259)
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:204-226, 255-265` (`affected`, `invalidatedAt`, `halfLight`-Reset für alle 4 Subpixel)
  - `engine/hestia-core/src/physics.rs:245-288, 612-640, 1826-1841` (`update_sleep_threshold`, Haufen-Ausnahme in Zeilen 636, 1826, 1835; nur `normalized_linear_threshold`, nicht `angular_threshold` in Zeile 283-286)
- **Warum es zittert:**
  `updatePoses()` vergleicht die 7 Float32-Komponenten jeder Körperpose mit strikter Bitgleichheit (`===`, Zeile 254) — ohne Epsilon und ohne `q` vs. `-q`-Prüfung. Sobald **ein einziger wacher Körper** im Solver um auch nur 1 ULP (`~1e-7 m`, geometrisch völlig unsichtbar; selbst die Rust-Ruhetests `physics.rs:2338, 2442` erlauben bis `1.0 mm/s`) driftet:
  1. `renderer.ts:255, 259` pusht alte und neue Welt-AABB in `invalidation`.
  2. `frame.control.w = dirty.length >= 2` aktiviert in `shaders.ts:255-264` den räumlichen Historien-Reset.
  3. **Jeder Halbauflösungs-Texel innerhalb von `aoRadius = 1.5 m` ODER im gesamten `shadowRange = 64.0 m` langen Sonnenschatten-Korridor** dieses Körpers verwirft seine Historie komplett (`return vec4f(light, 0, 1)`).
  Dadurch springen betroffene Schatten- und AO-Kanten auf dem Untergrund und umliegenden Voxeln statt mit dem 0,28-EMA-Hub mit dem **vollen 1-Sample-Kontrast (`0 ↔ 1`, bis zu 4× stärkere Amplitude)**.
  - Im **Haufen** sind sowohl Dämpfung (`physics.rs:1826-1833`) als auch `normalized_linear_threshold = CELL_SIZE` (`1835-1841`) und `update_sleep_threshold` (`636-639`) explizit abgeschaltet — ruhende Haufenkörper können daher länger oder dauerhaft micro-driften.
  - Nach **Explosionen** (Sprengplatz, Haus, Halle, Turm) gilt dies während der gesamten Einschwingzeit und dauerhaft, falls eine Kontaktinsel wegen Rotationsrestbewegung (`angular_threshold` bleibt in `physics.rs:283-286` unberührt) wach bleibt.
  - Bei **unbeschädigtem Haus / unberührtem Sprengplatz** existieren 0 Körper (`bodies.size == 0`) → dort **nicht** Ursache.
- **Wahrscheinlichkeit:** **Mittel bis Hoch** nach Explosionen (solange ≥1 Körper wach) und im Haufen; **0 %** im unbeschädigten Haus/Sprengplatz.
- **Nachweis mit einer Zahl:**
  Pro Frame loggen: `invalidation.length` (oder `dirty.length` in `renderer.ts:328`), `report.activeBodies`, `report.quietAwakeBodies` und `report.maxPoseDeltaMmPerSecond`. Sobald im optisch ruhigen Zustand nach einer Explosion `dirty.length > 0` in > 0 % der Frames auftritt, ist dieser Mechanismus aktiv.
- **Behebung:**
  1. In `renderer.ts:254`: Pose-Totband (Epsilon, z. B. Translation `< 0.5 mm`, Quaternions-Sehnenabstand mit `q`/`-q`-Vorzeichencheck `< 0.0005 rad`) für das Hinzufügen zu `invalidation` (oder erst invalidieren, wenn der kumulierte Versatz gegenüber der zuletzt *invalidierten* Pose die Schwelle überschreitet).
  2. In `physics.rs:283-286`: Bei lang anhaltend ruhigem Kontakt auch `angular_threshold` passend skalieren und prüfen, ob der Haufen nach Abschluss des Einwurfs ebenfalls Dämpfung/Schlafschwellen nutzen darf.

---

### 5. Weltkoordinaten-Albedo-Hash auf minimalst driftenden wachen Körpern (Niedrig; nur nach Explosionen / Haufen)

- **Codestelle:** `apps/weltraum-browser/src/engine-v2/shaders.ts:306-307` (`let cell = floor((point.xyz - normal * 0.001) / pitch); let variation = 0.91 + 0.12 * fract(...)`)
- **Warum es zittert:**
  Die Voxel-Helligkeitsvariation (`±12 %`) wird aus der **Weltposition** `point.xyz` statt aus der körper-lokalen Zelle berechnet. Bewegt sich ein optisch ruhiger, aber noch wacher Körper (z. B. durch Solver-Korrektur um 0,1 mm) über eine `0,125 m`-Weltgitterebene, springt `variation` auf ganzen Streifen der Körperoberfläche schlagartig. Bei ruhendem Terrain und schlafenden Körpern ist `point.xyz` jedoch frame-konstant (kein Effekt).
- **Wahrscheinlichkeit:** **Niedrig** (nur bei noch wachen Körpern nach Explosion / im Haufen; 0 % bei statischem Terrain und schlafenden Körpern).
- **Nachweis mit einer Zahl:** `variation` in `compose` temporär auf `1.0` setzen und die 4-Frame-Differenz auf ruhenden Trümmerkörpern (bei fixiertem `factors = vec2f(1)`) messen: Differenz `> 0` genau dann, wenn sich Körperposen noch bewegen.
- **Behebung:** Für dynamische Körper (`surface.w > 0.5`) lokale Voxelkoordinaten (über `meshVertex` mitgeben) statt Weltkoordinaten hashen.

---

### 6. Self-Shadowing / Grenzfall-Strahlstartversatz (`rayBias` / `stepBias`) (Sehr niedrig)

- **Codestelle:** `apps/weltraum-browser/src/engine-v2/shaders.ts:51, 134-160, 187` (`rayBias = 0.003`, `stepBias = 0.0005`, `start = point + normal * rayBias`)
- **Warum es (nicht eigenständig) zittert:**
  `rayBias = 0.003 m` entspricht `0.024` Zellen — groß genug gegen Float32-Rundung auf allen regulären Flächen. Entscheidend: `lighting(point, normal)` ist **vollständig deterministisch und zeitunabhängig**; für eine gegebene Pixelposition liefert es in jedem Frame exakt dasselbe Ergebnis. Einzige denkbare Randwirkung: Wenn ein schlafender Körper um Rapier-`allowed_linear_error` (`~1–2 mm`) in den Boden eindringt, liegt die unterste Pixelreihe seiner Seitenfläche minimal unter `y = 4.0` (im Terrain-Voxel → sofort verdeckt) und die nächste Pixelreihe darüber (frei) — sichtbar als Zittern wird das aber **erst** durch den 4-Phasen-Wechsel (Nr. 1–3).
- **Wahrscheinlichkeit:** **Sehr niedrig** (eigenständig kein zeitliches Zittern; in unbeschädigten Szenen ohne Körper ausgeschlossen).
- **Nachweis mit einer Zahl:** Bei fixierter Phase (`frameIndex % 4 = 0`) zwei aufeinanderfolgende Frames vergleichen → 0 abweichende Pixel belegt Determinismus von `lighting()`.
- **Behebung:** Nicht nötig für das Zittern (falls gewünscht, Boden-Eindringtiefe bei Seitenflächen durch Startversatz nur entlang `sun`/AO-Richtung oder lokalen Körper-Check nicht erforderlich).

---

### 7. Tiefenkonflikte (Z-Fighting) und Float32-Genauigkeit von Kamera/Matrizen/Posen (Sehr niedrig / Ausgeschlossen im Stillstand)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/shaders.ts:82-89` (`clip.z = z * 1.0005 - 0.08`, Near `0,08 m`, Far `160 m`)
  - `apps/weltraum-browser/src/engine-v2/renderer.ts:36, 124` (`depth24plus`, `depthCompare: "less"`)
  - `apps/weltraum-browser/src/engine-v2/terrain.ts:53-61, 108-157` (nur freiliegende Außenflächen, blockübergreifend geprüft)
- **Warum es nicht zittert:**
  Im Gelände gibt es keine koplanaren Doppel-Flächen. Alle Kamera- und Objekt-Uniforms sind bei ruhender Kamera und schlafenden Körpern bit-identisch (`renderer.ts:330-340`). Float32-Rundungsfehler sind statisch und ändern sich ohne Parameteränderung nicht von Frame zu Frame. Nur falls ein wacher Körper bündig an einer koplanaren Wand micro-driftet, kann `depth24plus` zwischen Wand und Körper kippen.
- **Wahrscheinlichkeit:** **Sehr niedrig** (im unbeschädigten Haus/Sprengplatz und bei schlafenden Körpern **ausgeschlossen**).
- **Nachweis mit einer Zahl:** G-Buffer `position` (rgba32float) zweier aufeinanderfolgender Frames bitweise vergleichen → erwartete Abweichung `0` Bytes bei ruhender Szene.
- **Behebung:** Nicht erforderlich (für bündige dynamische Körper ggf. `depth32float` statt `depth24plus`).

---

### 8. Ständige Posenupdates schlafender Körper (Ausgeschlossen)

- **Codestelle:**
  - `engine/hestia-core/src/physics.rs:612-640, 1680-1694` (`bodies()`)
  - `engine/hestia-core/src/wasm.rs:123-137` (`WasmWorld::bodies`)
  - `apps/weltraum-browser/src/engine-v2/simulation.worker.ts:61-68, 152-164`
  - `apps/weltraum-browser/src/engine-v2/renderer.ts:247-265` (`updatePoses`)
- **Warum es nicht zittert:**
  Der Worker sendet zwar in jedem Schritt alle Körperposen (inkl. schlafender Körper) an den Main-Thread (`simulation.worker.ts:152, 164`), doch Rapier lässt `rigid.position()` schlafender Körper bit-identisch unverändert, und `renderer.ts:254` überspringt identische Posen komplett (kein `writeBuffer`, keine `invalidation`, kein `bodyPosesChanged`). Nur *wache* Körper können Änderungen auslösen (s. Nr. 4).
- **Wahrscheinlichkeit:** **Ausgeschlossen** für schlafende Körper.
- **Nachweis mit einer Zahl:** Zähler hinter `renderer.ts:254` getrennt nach `sleeping[index] === 1` und `sleeping[index] === 0` → bei `sleeping === 1` erwartet `0` Updates.
- **Behebung:** Keine nötig (optional schlafende Körper gar nicht erst pro Schritt aus WASM kopieren).

---

### 9. Wiederholte Blockmeldungen / Terrain-Mesh-Neubau (Ausgeschlossen)

- **Codestelle:**
  - `engine/hestia-core/src/physics.rs:662-667, 1696-1715, 1875-1882` (`dirty_blocks`, `published_block_bits`, `changed_block_bits`, Unit-Test Zeile 2453)
  - `apps/weltraum-browser/src/engine-v2/terrain.ts:22-51` (`apply`, `drain`)
  - `apps/weltraum-browser/src/engine-v2/renderer.ts:202-217` (`updateTerrain`)
- **Warum es nicht zittert:**
  `dirty_blocks` wird nur bei echten Terrain-Edits, Fragment-Ablösung oder Körper-Rückführung (`return_body`, `physics.rs:1553`) gefüllt und in `step()` sowie `take_changes()` gegen `published_block_bits` abgeglichen; unveränderte Blöcke werden unterdrückt. Nach Abschluss einer Rückführung (`retirement.rs`) bleibt `blockKeys.length === 0`, `updateTerrain()` kehrt in Zeile 204 sofort zurück.
- **Wahrscheinlichkeit:** **Ausgeschlossen** für dauerhaftes Zittern in ruhigen Szenen.
- **Nachweis mit einer Zahl:** `report.changedTerrainBlocks` und `changes.blockKeys.length` über 120 ruhige Schritte → `0`.
- **Behebung:** Keine nötig.

---

### 10. Bildwiederholung (Blit) bei FPS-Limit (`repeatPresent`) (Ausgeschlossen als Ursache; verstärkt subjektiv bei `?fps=`)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/index.ts:100-104, 228-241` (`frameInterval`, `cacheScene`, `repeatPresent`)
  - `apps/weltraum-browser/src/engine-v2/renderer.ts:85-86, 273-278, 303-320, 362-369`
- **Warum es nicht zittert:**
  Ohne URL-Parameter `?fps=...` ist `frameInterval = 0` und `cacheScene = false`; `repeatPresent()` wird im Normalbetrieb nie aufgerufen. Selbst bei gesetztem `?fps=` kopiert `copyTextureToTexture` nur ein unverändertes `composedImage` auf den Canvas. Indirekter Nebeneffekt bei niedrigem `?fps=` (z. B. `fps=20`): Der 4-Phasen-Zyklus aus Nr. 1–3 verlangsamt sich von 15 Hz auf 5 Hz und fällt dem Auge als langsames „Kriechen“ noch stärker auf.
- **Wahrscheinlichkeit:** **Ausgeschlossen** als Ursache.
- **Nachweis mit einer Zahl:** `cacheScene` im Normalbetrieb = `false`; bei `?fps=20` sind aufeinanderfolgende Blit-Frames zwischen zwei Szenen-Frames bit-identisch (`0` abweichende Pixel).
- **Behebung:** Keine nötig.

---

### 11. Kamera-Updates ohne Eingabe (`camera.move` mit `rafGap`) (Ausgeschlossen)

- **Codestelle:**
  - `apps/weltraum-browser/src/engine-v2/index.ts:222-225` (`camera.move(rafGap / 1000)`)
  - `apps/weltraum-browser/src/engine-v2/camera.ts:51-64, 73-81` (`if (!keys.size) return;`)
- **Warum es nicht zittert:**
  `camera.move()` bricht bei leerem `keys`-Set sofort in Zeile 74 ab, ohne `view.eye` oder die Basisvektoren anzufassen. `pointermove` bricht ohne gedrückte rechte Maustaste in Zeile 60 ab. `lastEye.equals(view.eye) && lastForward.equals(view.forward)` (`renderer.ts:327`) bleibt konstant `true`.
- **Wahrscheinlichkeit:** **Ausgeschlossen.**
- **Nachweis mit einer Zahl:** In `renderer.ts:327` zählen, wie oft `useHistory === false` nach Frame 0 auftritt → `0`.
- **Behebung:** Keine nötig.

---

## Empfohlene Nachweis- und Behebungsreihenfolge

1. **Sofort-Nachweis (1 Zahl):** Nach 1 s Ruhezeit im unbeschädigten Haus und auf dem Sprengplatz **4 aufeinanderfolgende gerenderte Frames** (`F_0..F_3`) auslesen und die Anzahl Pixel mit 4-Frame-Spanne $\Delta_{\max} > 2$ sowie $\max \Delta_{\max}$ bestimmen (nicht 1 s Abstand, da `60 % 4 == 0`!). Gegenprobe mit festem `phase = 0` bestätigt sofort, dass 100 % des Ruhe-Zitterns aus dem 4-Phasen-Lichtpfad stammen.
2. **Primäre Behebung (löst Nr. 1, Nr. 2 und Nr. 3 gemeinsam):** Umstellung des 4-Phasen-Lichtpuffers von Halbauflösung + EMA + phasenverschobenem Bilinear-Upsampling auf eine **Vollauflösungs-Lichttextur (`rg16float`) mit 4-Phasen-Zeitmultiplexing** (jedes Frame aktualisiert exakt die 25 % Pixel der aktuellen Phase `(x&1)|((y&1)<<1) == phase` ohne EMA-Mischung über verschiedene Subpixel; bei Kamera- oder Szenenwechsel können die 3 älteren Phasen für 1–3 Frames aus der aktuellen Phase bilateral gefüllt werden, im Stillstand liegen nach 4 Frames alle 4 Phasen exakt und dauerhaft stabil vor).
3. **Sekundäre Absicherung (löst Nr. 4 nach Explosionen / im Haufen):** Pose-Totband (mit `q`/`-q`-Check) vor `invalidation.push` in `renderer.ts:254` und Prüfung von `angular_threshold` in `physics.rs:283-286`.
