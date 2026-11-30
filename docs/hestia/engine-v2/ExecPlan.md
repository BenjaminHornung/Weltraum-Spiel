# ExecPlan: Hestia Engine V2 – Simulationskern, Darstellung, Wasser, Wetter

Stand: 2026-11-27 · Status: VORSCHLAG, Phase 0 und 1 freigegeben, alles Weitere hängt an den Entscheidungen nach Phase 1
Ausgangsbasis: Branch `codex/hestia-cut-publication-followup-2026-11-22`, Commit `660fa69fab70dfa9cdde0d306da73e520a20e63e`

Dieser Plan beschreibt den Umbau der Hestia-Engine. Er enthält kein Gameplay.
Zielablage im Repository: `docs/hestia/engine-v2/ExecPlan.md` (der ausführende Agent legt die Datei dort ab und führt das Fortschrittsprotokoll).

## Entscheidungen des Eigentümers (27.11.2026)

| Nr. | Entscheidung |
|---|---|
| E1 | Die Architektur ist frei wählbar. Einzige Bedingung: Die Engine läuft im Browser und lässt sich dort automatisiert testen (Playwright oder gleichwertig). |
| E2 | 0,125 m bleibt die kleinste Zelle der Simulation. Feinere Details müssen trotzdem möglich sein. |
| E3 | Zerstörung und Weltveränderung sollen live und in großem Ausmaß funktionieren (Granate, einstürzendes Bauwerk, Aufprallschäden an Bauwerk und Boden), unabhängig von Bildrate und Grafikeinstellungen. |
| E4 | Dazu kommen Wasser, das auf Zerstörung reagiert, eine vollständige Wettersimulation (Regen, Gewitter, Schnee, Hagel, Blitz, Sturm), die Gelände und Bäume verändert, zuschaltbares Ray-/Path-Tracing in Qualitätsstufen, Hochskalierung und zuletzt Zwischenbildberechnung. |
| E5 | Die Zielbilder sind Vorlagen für Engine-Testgelände, nicht für Spielinhalte. |

Diese Entscheidungen ersetzen:

- den Anker „Browser-first mit Three.js" in `docs/architecture/voxel-world-decision-and-supersession-index.md` insoweit, als Three.js für die Hestia-Ansicht nicht mehr gesetzt ist. Der Browser bleibt Pflichtziel.
- die Empfehlungen aus `docs/spielkonzept/hestia-adaptive-shader-grafikarchitektur-threejs-webgpu-wasm-2026-10-09.md` (nur auf `main`), soweit sie Raytracing-Stufen und einen eigenen WebGPU-Pfad zurückstellen. Der Qualitätsmanager mit Stufen und Hysterese aus diesem Papier wird übernommen.
- die Klickziele „10 ms bis zur bestätigten Physikrevision" (`docs/hestia/cloud/2026-11-22/cut-publication-review/REFERENCE.md`) und „250 ms bis zum Bild" (V3-Gesamtauftrag vom 23.09.2026). An ihre Stelle treten die Budgets unten.

Phase 0 trägt diese Ablösung in den Entscheidungsindex ein.

## Goal

Am Ende gilt:

1. Jede Weltänderung (Schnitt, Explosion, Aufprall, Blitz, Erosion, Schnee, Wasser) läuft durch denselben Weg im Simulationsschritt.
2. Die Kosten einer Änderung hängen von ihrer Größe ab, nicht von der Größe der Welt.
3. Die Simulation hält ihren Takt, wenn die Darstellung langsam ist.
4. Eine Änderung ist nach höchstens zwei Bildern sichtbar.
5. Die Testgelände aus den Zielbildern laufen im Browser, mit Sichtweiten im Kilometerbereich.
6. Wasser fließt in neu entstandene Löcher; Wetter verändert Gelände und Bäume.
7. Licht ist in Stufen von „aus" bis „voller Pfad-Tracer" schaltbar und wählt sich nach Hardware selbst.

### Budgets (Vorschlag, in Phase 1 zu kalibrieren)

| Größe | Vorschlag |
|---|---|
| Simulationstakt | 60 Schritte pro Sekunde, fest |
| Zeit pro Simulationsschritt, Lastklasse S und M | p95 ≤ 8 ms auf dem Referenz-Laptop |
| Zeit pro Simulationsschritt, Lastklasse L | p95 ≤ 16 ms, große Änderungen dürfen über mehrere Schritte verteilt werden |
| Änderung sichtbar | ≤ 2 Bilder nach dem Simulationsschritt |
| Unabhängigkeit von der Bildrate | Schrittzeiten bei auf 20 Bilder pro Sekunde gedrosselter Darstellung weichen höchstens 10 % ab |

**Abgelöst am 28.11.2026 (nach Phase 1):** Die ganze Tabelle ist durch die Budgets ab Phase 2 im Fortschrittsprotokoll und in [Phase-2.md](Phase-2.md) ersetzt.

**Abgelöst am 28.11.2026 (vor V2):** Die p95-Werte dieser Tabelle gelten nicht mehr. Maßgeblich ist die schlechteste Sekunde eines Laufs: Mittel pro Schritt und Zahl der Schritte über 16,7 ms. Darstellung wird in Millisekunden Grafikkartenzeit pro Bild bewertet. Siehe Fortschrittsprotokoll.

### Lastklassen (Vorschlag)

| Klasse | Inhalt |
|---|---|
| S Einzelschnitt | 64 Zellen entfernt, ein Bruchstück mit rund 400 Zellen (der heute gemessene Fall) |
| M Granate | rund 5.000 Zellen entfernt, 50 Bruchstücke, 200 Kleinteile |
| L Einsturz | Bauwerk mit rund 200.000 Zellen verliert seine Stützen, 200 Körper, Aufprallschäden am Boden |

### Referenzgeräte

- Laptop: Intel Core Ultra 7 255H, NVIDIA RTX PRO 500, Intel Arc Pro 140T. Hier liegen Messwerte vor.
- Desktop: Ryzen 9 7950X3D, RX 7900 XTX. Noch nicht gemessen.

## Context

### Gemessen (Laptop, Serie 02 vom 27.11.2026, Commit 660fa69f, 44 gültige von 60 Läufen)

| Abschnitt (Worker, p50) | Zeit |
|---|---:|
| Mausklick bis Eingabefunktion | 0,7 ms |
| Eingabefunktion bis Versand an den Worker | 10,8 ms |
| Versand bis native Veröffentlichung | 5,7 ms |
| Veröffentlichung bis Antwort im Hauptthread | 12,0 ms |
| Bestätigung bis erster Physikschritt | 24,0 ms |
| Neuaufbau und Austausch der Meshes | 58,6 ms |
| Klick bis passendes Bild | 130,4 ms |

Aktive Rechenzeit für Index, statische Kollision und nativen Plan zusammen: rund 7 ms.
Folgerung: Die Zeit entsteht überwiegend, weil der Hauptthread im Schnittweg steckt, die Physik für einen Schnitt anhält und die Darstellung Meshes neu baut.
Einschränkung: Der Laptop war während der Serie stark ausgelastet; jede Probe ist der erste Schnitt nach dem Laden.

### Grenzen im heutigen Code

| Grenze | Wert | Stelle |
|---|---|---|
| Dynamische Körper | 32 | `apps/weltraum-browser/src/hestia-prototype/physics/session.ts:1076` |
| Collider gesamt | 4.096 | `session.ts:389`, `:457` |
| Zellen pro Fragmentübergabe | 32.768 | `terrain/terrainTransfer.ts:17` |
| Schneidbare Welt | 256 × 128 × 256 Zellen (32 × 16 × 32 m) | `terrain/cutPlan.ts:108` |
| Fragmentbildung nur am Felsarm | feste Koordinaten | `terrain/terrainTransfer.ts:7` |

### Was heute vorhanden ist

- **Physik:** Rapier-Abspaltung als WASM. Gelände als Dreiecksnetze pro Sektor, Bruchstücke als Quader. Die Voxel-Form und das zellenweise Ändern sind in `apps/weltraum-browser/vendor/rapier-phy01-migration2/src/geometry/collider.ts` vorhanden (`voxels` Zeile 1437, `setVoxel` Zeile 708) und werden im Spiel nicht benutzt. Ob die aktive R05-Fassung beides enthält, ist zu prüfen.
- **Darstellung:** Three.js mit WebGL. Harte Würfel per Greedy-Meshing (`src/hvp/hvpCoastMesher.ts`), geänderte Blöcke von 32³ Zellen (`terrain/liveRenderDelta.ts`). Kein WebGPU im Produktcode.
- **Wasser:** eine Fläche auf Meereshöhe mit Shader. Schnitte an der Wasserlinie werden abgelehnt (`terrain/cutPlan.ts:422`).
- **Wetter:** zustandslose Formel für Temperatur, Druck und Wind (`src/weather/model`). Kein Niederschlag, keine Feuchte, keine Blitze. Nichts Physikalisches liest sie.
- **Bäume:** eigene kleine Voxelkörper mit starrer Kollision, nicht schneidbar, ohne Wind (`presentation/vegetation.ts`).
- **Bildsprache:** harte, achsparallele Mikrovoxel; geglättete Flächen sind verworfen (Entscheidungsindex Zeilen 30, 46–58).

### Wiederverwendbar

| Baustein | Ort |
|---|---|
| 72 Referenzfälle für den Zusammenhangsindex | `apps/weltraum-browser/tests/unit/componentIndex/`, `docs/hestia/cloud/2026-11-22/cut-publication-review/evidence/component-oracle.json` |
| Node-Messaufbau mit der WASM-Physik | `apps/weltraum-browser/tests/performance/componentIndex/nativeWorldOccupancy.test.ts` |
| Rust-Quellen der Rapier-Abspaltung | `handoff/hestia-other-pc-2026-10-13/ProducerSource/PHY-01/` (ob das dem aktiven WASM-Stand entspricht, ist zu prüfen) |
| Rust/WASM-Meshing-Versuch | `handoff/hestia-other-pc-2026-10-13/ProducerSource/GFX-05/gfx-05-wasm-meshing/` |
| Strahlverfolgung durch dünn besetzte Voxel | `handoff/hestia-other-pc-2026-10-13/ProducerSource/RT-02B/rt-02b-dda/` |
| Wettermodell und Verträge | `apps/weltraum-browser/src/weather/model/` |
| Mengenbuch-Modelle für Wasser | `handoff/hestia-other-pc-2026-10-13/ProducerSource/FLD-01-PHY-05/` |
| Qualitätsstufen und Bildskalierung | `apps/weltraum-browser/src/render/three/graphicsSettingsAdapter.ts` |
| Messläufer für echte Klicks | `apps/weltraum-browser/tests/performance/cut-reference.mjs` |

### Zielbilder (vom Eigentümer am 27.11.2026 geliefert, noch nicht im Repository)

| Datei | Inhalt | Was die Engine dafür können muss |
|---|---|---|
| 12463, 12461 | Lagune, flaches klares Wasser, Sandstrand, Terrassenfels, Großbäume mit Hängepflanzen | durchsichtiges Wasser mit sichtbarem Grund, Uferschaum, Fernsicht |
| 12462 | Terrassen mit Teichen, kleinen Wasserfällen, dichter bunter Bewuchs | Wasser auf mehreren Ebenen, Wasserfälle, feine Pflanzen |
| 12458, 12457 | Flusstal und Hügelland mit Terrassen | Fluss mit Quelle und Abfluss, Sichtweite über Kilometer |
| 12460 | Waldinsel aus der Luft | sehr viele Bäume, Darstellung in Entfernungsstufen |
| 12459, 12456 | Hochplateau und Savanne mit Einzelbäumen | Wind, Blitz, Schnee als Variante |
| 12464 | Übersicht: Wüste, Hochlandwald, Vulkan, Kristallfelder, Savanne | leuchtende und durchscheinende Stoffe, Lava als zweite Flüssigkeit, Rauch |
| 12467, 12466, 12465 | Industriehafen, Großstadt, Startrampe | Bauwerke aus Voxeln sind möglich; Figuren, Fahrzeuge, Schrift und Gitterstrukturen feiner als 0,125 m sind nicht Teil dieses Plans |

Die Bilder sind Konzeptgrafiken mit uneinheitlicher Voxelgröße. Sie geben die Richtung für Licht, Dichte und Formensprache vor; pixelgleiche Übereinstimmung ist kein Abnahmekriterium.

Drei Dinge prägen fast jedes Bild und fehlen heute vollständig: Sichtweiten im Kilometerbereich, sehr dichter Bewuchs aus Voxeln kleiner als die Geländezellen, und Licht mit scharfen Sonnenschatten plus weichem indirektem Anteil.

## Non-goals

- Kein Gameplay, keine neuen Spielmechaniken.
- Kein eigener allgemeiner Physiksolver, solange Phase 1 ihn nicht erzwingt.
- ~~Keine Statikberechnung. Bauwerke halten über Zusammenhang, nicht über Traglast.~~ **Abgelöst am 30.11.2026 (Eigentümer, Paket 2.3c)** durch zwei begrenzte Regeln: Standprüfung über Schwerpunkt und Aufstandsfläche sowie Kraglänge je Stoff. Eine allgemeine Traglast- oder Spannungsberechnung bleibt ausgeschlossen.
- Keine Strömungsphysik für Wasser. Das Wasser liefert Menge und Fließrichtung; Wirbel, Schaum und Spritzer sind Darstellung.
- Keine vollständige Atmosphärensimulation. Das Großwetter bleibt eine deterministische Formel.
- Figuren, Fahrzeuge, Stadtinhalte und Schrift aus den Stadtbildern.
- Weiteres Optimieren des heutigen Schnittpfads.
- Kein Zusammenführen nach `main` ohne ausdrückliche Freigabe.

## Architecture decision

1. **Eine Welt, ein Simulationsschritt.** Die Simulation läuft mit festem Takt in einem eigenen Thread. Alle Weltänderungen eines Schritts werden gesammelt, dann folgen einmal Zusammenhangsprüfung, Bruchstückbildung und Physik. Der Hauptthread reicht nur Eingaben weiter. Es gibt keinen Physikpfad im Hauptthread.
2. **Kosten folgen der Änderung.** Die Welt liegt in dünn besetzten Blöcken von 16³ Zellen. Kollision, Zusammenhang, Darstellung und Wasser werden nur für geänderte Blöcke nachgezogen.
3. **Voxelkern und Physik in einem Rust-Modul.** Der Kern wird in Rust geschrieben und direkt mit Rapier verbunden. Er läuft im Browser als WASM im Simulations-Thread und kann später nativ gebaut werden. Phase 1 prüft das, bevor es gilt.
4. **Voxel sind die Kollisionsform.** Gelände und Bruchstücke verwenden die Voxel-Form mit zellenweisem Ändern. Phase 1 prüft das unter Last.
5. **Entfernungsstufen von Anfang an.** Der Speicher hält dieselbe Welt in Stufen von 0,125 m bis 2 m und gröber. Nahe der Kamera gilt die feinste Stufe, in der Ferne gröbere. Die Stufen aus `src/voxel/adaptive` (2 / 1 / 0,5 / 0,25 / 0,125 m) sind der Ausgangspunkt.
6. **Simulationsbereich um den Spieler.** Volle Physik, Wasser und Wetterwirkung laufen nur in einem begrenzten Umkreis. Außerhalb ist die Welt statisch und wird nur dargestellt. Die Größe des Umkreises wird in Phase 2 gemessen festgelegt.
7. **Vorlagen mit Kopie bei Änderung.** Bäume und Pflanzen sind Voxelvorlagen, die viele Male platziert werden. Erst wenn ein Exemplar beschädigt wird, bekommt es eigene Daten. Vorlagen dürfen ein feineres eigenes Raster haben (0,0625 m oder 0,03125 m), weil sie nicht im Geländeraster liegen.
8. **Feinheit ohne feinere Simulation.** Halbe Kantenlänge bedeutet achtfache Datenmenge. Die Simulation bleibt bei 0,125 m. Feinheit kommt aus Füllständen pro Zelle (Wasser, Schnee, Sediment in 256 Stufen), aus den feineren Vorlagen, aus Detailvoxeln, die nur die Darstellung nahe der Kamera erzeugt, und aus dem Licht.
9. **Licht wird durch die Voxeldaten verfolgt.** Dieselbe Struktur auf der Grafikkarte liefert Sonnenschatten, Umgebungsverdeckung, indirektes Licht, Spiegelungen und den Test, ob eine Stelle vor Regen geschützt ist. Das läuft per Compute-Shader über WebGPU auf jeder Grafikkarte. Hardware-Raytracing ist dafür nicht nötig und im Browser nicht verfügbar.
10. **Wetter und Wasser sind Weltänderungen.** Regen füllt Wasserzellen, Schnee legt Füllstände ab, Wind erzeugt Kräfte, ein Blitz ist eine Änderung wie eine Granate. Es gibt keinen Sonderweg.
11. **Das Meer ist eine Randbedingung.** Große stehende Wasserflächen werden nicht Zelle für Zelle gerechnet. Gerechnet wird nur, wo eine Änderung Wasser in Bewegung bringt.
12. **Grafikeinstellungen ändern nie Welt, Physik oder Spielstand.**

## Implementation phases

### Phase 0 – Festlegungen (klein)

1. Diesen Plan nach `docs/hestia/engine-v2/ExecPlan.md` legen.
2. Die Ablösung der drei oben genannten Festlegungen in `docs/architecture/voxel-world-decision-and-supersession-index.md` eintragen.
3. Die Zielbilder nach `docs/hestia/engine-v2/zielbilder/` legen (Git LFS wie im Repository üblich).
4. Die drei Lastklassen als Datendateien festlegen, die alle Vergleichstests gleich verwenden: `docs/hestia/engine-v2/lastklassen/S.json`, `M.json`, `L.json` (Zellbereiche, entfernte Zellen, erwartete Bruchstückzahl).
5. Kein Nachbau der Lastklassen auf dem alten Schnittpfad. Der Ausgangswert sind die vorhandenen Messreihen.

Ergebnis: Dateien liegen, Index ist aktualisiert.

### Phase 1 – Drei Vergleichstests

Höchstens zwei Agenten schreiben gleichzeitig, in getrennten Ordnern. Reihenfolge: V1 und V3 parallel, danach V2 mit dem Ergebnis aus V1.

#### V1 – Physik unter Last

Frage: Trägt die Voxel-Form von Rapier die Lastklassen M und L, und sind Änderungen billig?

- Aufbau: Node mit der vorhandenen WASM-Physik, nach dem Muster von `nativeWorldOccupancy.test.ts`. Kein neues Werkzeug nötig.
- Vergleich: heutige Darstellung (Dreiecksnetze für Gelände, Quader für Bruchstücke) gegen Voxel-Form für beides.
- Szenen: Lastklassen S, M, L; dazu 50, 200 und 1.000 ruhende und fallende Körper auf Gelände mit 8, 1.024 und 4.063 statischen Blöcken.
- Messen: Zeit pro Simulationsschritt (p50, p95, Maximum), Kosten einer Änderung von 1, 64 und 5.000 Zellen, Speicher, Zahl der Kontakte.
- Prüfen: Körper kommen zur Ruhe, Stapel bleiben stehen, nichts fällt durch den Boden, Masse und Schwerpunkt stimmen mit der vorhandenen exakten Berechnung überein.
- Ablage: `spikes/engine-v2-v1-physik/` mit Rohdaten und Bericht.

Entscheidungsregel (Vorschlag): Die Voxel-Form gilt als tragfähig, wenn Lastklasse M bei p95 ≤ 8 ms und L bei p95 ≤ 16 ms pro Schritt bleibt, die Kosten einer Änderung mit der Zahl geänderter Zellen wachsen und nicht mit der Weltgröße, und die Stabilitätsprüfungen bestehen. Sonst folgt ein begrenzter Auftrag für eine eigene Kontakterzeugung zwischen Voxelkörpern auf dem bestehenden Solver.

#### V2 – Kern in Rust

Frage: Bringt ein Rust-Kern, direkt mit Rapier verbunden, die Lastklasse M vollständig in einen Simulationsschritt, und läuft er im Browser?

- Umfang: Blockspeicher (16³), Sammeländerung, Zusammenhang und Bruchstückbildung, Masse und Trägheit, Übergabe an Rapier ohne Umweg über JavaScript.
- Korrektheit: alle 72 Referenzfälle des Zusammenhangsindex ergeben dasselbe Ergebnis wie die TypeScript-Fassung.
- Lauf 1: nativ als Messprogramm.
- Lauf 2: als WASM in einem Worker auf einer minimalen Testseite, von Playwright gesteuert.
- Messen: Lastklassen S und M vom Eingang der Änderung bis zum Ende des Simulationsschritts; zum Vergleich dieselbe Lastklasse S auf dem heutigen Pfad (rund 7 ms aktive Rechenzeit plus Übergaben).
- Prüfen: Der Bau ist auf dem Windows-Rechner des Eigentümers mit dokumentierten Befehlen wiederholbar.
- Ablage: `spikes/engine-v2-v2-kern/`.

Entscheidungsregel (Vorschlag): Der Rust-Kern wird übernommen, wenn alle 72 Fälle stimmen, Lastklasse M im Browser bei p95 ≤ 8 ms pro Schritt liegt und der Bau wiederholbar ist. Sonst bleibt der Kern in TypeScript im Worker, und die Grundsätze 1, 2 und 4 werden dort umgesetzt.

#### V3 – Darstellung über WebGPU

Frage: Reicht WebGPU im Browser für die Zielbilder, und welche Art der Darstellung ist die richtige?

- Testszene, künstlich erzeugt, ohne die heutige Geländepipeline: Terrassenlandschaft mit 1 km Sichtweite in Entfernungsstufen, 5.000 Pflanzen aus wenigen Vorlagen, eine durchsichtige Wasserfläche mit sichtbarem Grund.
- Variante A: sichtbare Flächen als Meshes wie heute, Licht durch die Voxelstruktur verfolgt.
- Variante B: auch die sichtbaren Flächen werden durch die Voxelstruktur verfolgt, ohne Meshes.
- Lichtstufen in beiden Varianten: aus, Sonnenschatten plus Umgebungsverdeckung, zusätzlich ein indirekter Lichtanteil.
- Messen bei 1920 × 1080 auf RTX PRO 500 und Arc Pro 140T: Bildzeit je Stufe, Speicher auf der Grafikkarte, Zeit vom Ändern eines Blocks bis zum Bild.
- Prüfen: Playwright startet die Seite mit der echten Grafikkarte und liest die Messwerte aus. Der Bericht nennt, welcher Adapter gewählt wurde.
- Sprache für diesen Test: TypeScript mit WebGPU direkt, um schnell zu einer Antwort zu kommen. Ob die Darstellung später in Rust wandert, entscheidet sich nach V2.
- Ablage: `spikes/engine-v2-v3-darstellung/`.

Entscheidungsregel (Vorschlag): Gewählt wird die Variante, die auf der RTX PRO 500 mit Sonnenschatten und Umgebungsverdeckung mindestens 60 Bilder pro Sekunde erreicht, auf der Arc Pro 140T in der niedrigsten Stufe mindestens 30, und eine Blockänderung in höchstens zwei Bildern zeigt. Erreichen beide das, gewinnt Variante B wegen der feineren Details ohne Mesh-Aufbau.

**Nach Phase 1 entscheidet der Eigentümer anhand der drei Berichte.** Die Phasen 2 bis 7 werden danach in diesem Plan konkretisiert.

### Phase 2 – Simulationskern

Blockspeicher mit Entfernungsstufen, Sammeländerung im Simulationsschritt, Zusammenhang nur für geänderte Blöcke, Bruchstücke mit Masse und Trägheit, Aufprallschäden aus Kontaktkräften, Regeln für Kleinteile (werden Partikel) und ruhende Trümmer (schlafen, verschmelzen wieder mit dem Gelände), Simulationsbereich, Vorlagen mit Kopie bei Änderung, Speichern an Schrittgrenzen statt Absicherung pro Schnitt. Die Felsarm-Bindung und die harten Grenzen entfallen.

Abnahme: Testszenen „Sprengplatz" (Lastklasse M) und „Einsturz" (Lastklasse L) halten das Budget; die Schrittzeiten bleiben bei gedrosselter Darstellung gleich.

### Phase 3 – Darstellung und Fernbereich

Geänderte Blöcke in höchstens zwei Bildern sichtbar, Entfernungsstufen bis zum Horizont, dichter Bewuchs aus Vorlagen, durchsichtiges Wasser mit Grund und Uferschaum, Himmel, Wolken und Dunst, erste Lichtstufe.

Abnahme: Testgelände „Lagune", „Waldinsel" und „Plateau" stehen und werden neben den Zielbildern gezeigt.

### Phase 4 – Wasser

Füllstände im Voxelgitter, mengenerhaltend, nur bewegtes Wasser wird gerechnet, Quellen und Abflüsse aus den Flussdaten, Meer als Randbedingung, Wasserfälle und Spritzer als Darstellung.

Abnahme: Im Testgelände „Flusstal" läuft ein gesprengtes Loch neben dem Fluss voll. Im Testgelände „Terrassenteiche" entleert ein gesprengter Damm den oberen Teich in den unteren. Die Wassermenge bleibt erhalten.

### Phase 5 – Wetter und Bäume

Feuchte, Wolken, Regen, Schnee, Hagel und Gewitterzellen als Erweiterung des vorhandenen Wettermodells. Wirkung auf die Welt: Nässe, Pfützen, Schneedecke und Schmelze, Hagelschlag, Windlast mit Bruchgrenzen, Blitzeinschlag. Bäume werden schneidbar und können brechen und fallen.

Abnahme: Im Testgelände „Plateau" bricht ein Sturm Äste und wirft einen Baum um, ein Blitz spaltet einen Baum, Regen füllt eine Senke. Als Variante trägt ein Hang eine Schneedecke, die schmilzt und abfließt.

### Phase 6 – Lichtstufen und Feinheit

Stufen: aus, Schatten, indirektes Licht, Spiegelungen, voller Pfad-Tracer. Automatische Wahl nach Hardware mit dem Qualitätsmanager aus dem Grafikpapier. Detailvoxel nahe der Kamera, leuchtende und durchscheinende Stoffe.

Abnahme: Jede Stufe ist auf beiden Grafikkarten gemessen; die Umschaltung ändert weder Welt noch Physik.

### Phase 7 – Hochskalierung, nativer Bau, Zwischenbilder

Eigene zeitliche Hochskalierung für alle Ziele. Nativer Bau desselben Kerns. Dort zusätzlich das FSR-Paket für Hochskalierung und Zwischenbilder. Im Browser gibt es keine Zwischenbildberechnung.

### Nicht in diesem Plan, später eigene Pläne

- Stadt, Hafen und Startrampe aus den Bildern 12465 bis 12467.
- Lava als zweite Flüssigkeit, Feuer und Rauch.
- Weitere Biome aus Bild 12464.

## Testgelände

| Name | Vorlage | Dient |
|---|---|---|
| Sprengplatz | technisch | Lastklasse M |
| Einsturz | technisch, einfache Halle auf Boden | Lastklasse L, Aufprallschäden |
| Lagune | 12463, 12461 | Wasserdarstellung, Fernsicht |
| Waldinsel | 12460 | Dichte, Entfernungsstufen |
| Plateau | 12459, 12456 | Wetter, Wind, Blitz, Schnee |
| Flusstal | 12458, 12457 | Wasser in Löcher |
| Terrassenteiche | 12462 | Wasser über Ebenen, Wasserfälle |

Jedes Gelände ist eine feste, wiederholbar erzeugte Welt mit eigener Adresse im Browser, damit Playwright es öffnen kann.

## Tests and evidence

- Jeder Vergleichstest und jede Phase liefert Rohdaten als JSON, einen Bericht und die Befehle zum Wiederholen.
- Messläufe finden auf einem Rechner statt, an dem währenddessen niemand arbeitet. Hintergrundlast wird vor und nach dem Lauf erfasst.
- Jeder Bericht nennt Commit, Buildhashes, Browserversion, gemeldete Grafikkarte und Bildwiederholrate.
- Fehlversuche bleiben in den Daten.
- Korrektheit des Kerns: die 72 Referenzfälle, Mengenerhaltung beim Wasser, Übereinstimmung von Masse und Schwerpunkt mit der exakten Berechnung.
- Unabhängigkeit von der Bildrate: jeder Lasttest läuft zusätzlich mit gedrosselter Darstellung.

## Risks

- **Physik mit sehr vielen Voxelkontakten** ist das größte technische Risiko. Deshalb V1 zuerst.
- **Grenzen des Browsers:** begrenzter Speicher für WASM, kein Hardware-Raytracing, keine Zwischenbildberechnung, Threads brauchen besondere Serverkopfzeilen. Der Rust-Kern hält den nativen Weg offen.
- **Umfang:** Das ist ein Programm über Monate. Jede Phase endet mit einem lauffähigen Testgelände, damit Fortschritt sichtbar bleibt.
- **Zwei Welten nebeneinander:** Solange der alte Schnittpfad und der neue Kern beide existieren, drohen doppelte Wahrheiten. Der alte Pfad wird nach Phase 2 stillgelegt, nicht parallel weitergepflegt.
- **Zielbilder:** Sie sind mit Bildgeneratoren erstellt und in sich nicht maßstabsgetreu. Die Annäherung wird im Vergleich gezeigt, nicht als gleich behauptet.
- **Nicht geprüfte Annahmen in diesem Plan:** Geschwindigkeit der Voxel-Form, Eignung von WebGPU auf der Laptop-Grafik, Einbindung des FSR-Pakets. Alle drei sind als Tests oder späte Schritte eingeplant.

## Rollback / safe stop

- Phase 0 und 1 ändern keinen Produktcode. Sie legen nur Dateien unter `docs/hestia/engine-v2/` und `spikes/engine-v2-*` an.
- Ab Phase 2 entsteht der neue Kern in einem eigenen Ordner und hinter einer eigenen Adresse. Die heutige Hestia-Ansicht bleibt bis zur Abnahme von Phase 3 unverändert startbar.
- Anhalten und berichten, wenn ein Vergleichstest seine Entscheidungsregel deutlich verfehlt, wenn Produkt- oder Messcode des alten Pfads geändert werden müsste, oder wenn Paket- und Lockdateien der Browser-Anwendung betroffen wären.

## Progress log

- [x] Phase 0 – Festlegungen. Plan, zwölf LFS-Zielbilder und S/M/L sind abgelegt. Die drei Ablösungen stehen wegen der Schreibgrenze in der [Ergänzung zum Entscheidungsindex](Entscheidungsindex-Ergaenzung.md).
- [x] Phase 1 / V1 – Physik unter Last. M und L halten die p95-Budgets. Die Stabilitätsprüfungen bestehen. Die Unabhängigkeit der Änderungskosten von der Weltgröße bleibt offen. [Bericht und Rohdaten](../../../spikes/engine-v2-v1-physik/BERICHT.md).
- [x] Phase 1 / V3 – Darstellung über WebGPU. [V3-Bericht](../../../spikes/engine-v2-v3-darstellung/BERICHT.md), [V3b-Bericht Licht](../../../spikes/engine-v2-v3b-licht/BERICHT.md). Beide Stände liegen seit 28.11.2026 auf dem Branch `feature/hestia-engine-v2-phase-2-1` zusammen mit V1 und V2.
- Planänderungen vom 28.11.2026 (Eigentümer). Sie gelten ab V2 und ersetzen die genannten Stellen oben:
  - Gelände verwendet die Voxel-Form. Grund: Ergebnis V1. Grundsatz 4 der Architekturentscheidung gilt damit für das Gelände. Für Bruchstücke vergleicht V2 Voxel-Form und Quaderverbund.
  - Sichtbare Flächen werden zunächst als Meshes dargestellt (Variante A). Grund: Ergebnis V3. Die Entscheidungsregel von V3 („gewinnen beide, gewinnt B") ist damit überholt.
  - Budgets gelten für die schlechteste Sekunde eines Laufs. Bewertet werden das Mittel der Schrittzeiten in dieser Sekunde und die Zahl der Schritte über 16,7 ms. Die Regel „p95 über den ganzen Lauf" in der Budgettabelle und in den Entscheidungsregeln von V1 und V2 ist **abgelöst**. Die V1-Ergebnisse bleiben als p95-Messung gültig und sind nach der neuen Regel nicht bewertet.
  - Die Darstellung wird in Millisekunden Grafikkartenzeit pro Bild bewertet, nicht in Bildern pro Sekunde. Die Schwellen „60 Bilder pro Sekunde" und „30 Bilder pro Sekunde" in der Entscheidungsregel von V3 sind **abgelöst**.
  - Messläufe laufen nie gleichzeitig mit anderen Messläufen. Das ergänzt die Regel „Messläufe finden auf einem Rechner statt, an dem währenddessen niemand arbeitet".
- [ ] Phase 1 / V2 – Kern in Rust. Erweiterter Auftrag vom 28.11.2026: Lastklasse M entsteht durch einen echten Ausschnitt in massivem Material, die Bruchstücke kommen aus der eigenen Zusammenhangsprüfung, berühren sich beim Entstehen und sind unregelmäßig. Zusatzszene „Haufen": 200 unregelmäßige Bruchstücke mit je 50 bis 500 Zellen fallen in eine Mulde und bleiben liegen. Vergleich Bruchstücke als Voxel-Form gegen Quaderverbund, Gelände in beiden Fällen Voxel-Form. Prüfung, ob die Rust-Quellen unter `handoff/.../ProducerSource/PHY-01/` dem aktiven R05-WASM entsprechen. Messung nativ und als WASM im Worker unter Playwright, mit Hintergrundlast. Vorgeschlagene Regel: alle 72 Referenzfälle stimmen; M und „Haufen" im Browser in der schlechtesten Sekunde im Mittel ≤ 8 ms pro Schritt und kein Schritt über 16,7 ms; Bau mit dokumentierten Befehlen wiederholbar.
  - Ergebnis 28.11.2026: Die Regel ist **verfehlt**. 72/72 Referenzfälle stimmen, der Bau ist wiederholbar. M hält im Browser das Mittel der schlechtesten Sekunde (3,1–3,3 ms), aber der Änderungsschritt dauert 60–68 ms (Quaderverbund) bzw. 81–87 ms (Voxel-Form). Den größten Anteil hat die Kontakterzeugung von Rapier beim Einfügen der Bruchstücke. Der Haufen verfehlt im Browser beide Grenzen (Mittel 17–22 ms, längster Schritt 24–32 ms). Die Herkunft der PHY-01-Quellen zum aktiven R05-WASM ist nicht belegbar. Der Spike verwendet die archivierten R03-Quellen (Rapier 0.36.0, Parry 0.31.1). [Bericht](../../../spikes/engine-v2-v2-kern/BERICHT.md).
- [x] Entscheidung des Eigentümers nach Phase 1 (27.11.2026, „die beste nehmen", Bedingung: läuft im Browser, mit Playwright testbar). Eingetragen am 28.11.2026; Ergebnis Phase 1 und Konkretisierung Phase 2 in [Phase-2.md](Phase-2.md). Ab Phase 2 gilt:
  - D1: Der Simulationskern wird in Rust gebaut, direkt mit Rapier verbunden, und läuft im Browser als WASM in einem eigenen Worker. Grund: V2 belegt Korrektheit, Wiederholbarkeit und Einzelschnitt in einem Schritt; die verfehlten Zeitgrenzen sind Aufgaben für Staffelung und Überlastregel. Damit gilt Grundsatz 3 der Architekturentscheidung.
  - D2: Gelände verwendet die Voxel-Form. Bruchstücke verwenden zunächst den Quaderverbund (**Teil zu Bruchstücken am 28.11.2026 geändert und am 29.11.2026 endgültig auf Voxel-Form festgelegt, siehe Pakete 2.1 und 2.2 unten**). Die Wahl für Bruchstücke wird nach dem Einschalten von SIMD einmal nachgemessen (Paket 2.1). Grundsatz 4 gilt damit nur für das Gelände.
  - D3: Sichtbare Flächen werden als Meshes dargestellt (Variante A).
  - D4: Sonnenschatten und Umgebungsverdeckung rechnen in halber Auflösung mit gezieltem Zurücksetzen (Verfahren 2b aus V3b). Der Speicher pro Voxelfläche (Verfahren 3) dient als Stufe für schwache Grafikkarten und später als Träger für indirektes Licht.
  - D5: Festes Material bricht entlang eines vorgegebenen Bruchmusters je Stoff (Fugen aus einem Voronoi-Raster, aus einem Startwert wiederholbar erzeugt). Eine Änderung löst die Fugen in ihrer Schadenszone.
  - D6: Die Physik wird aus Quellen mit Lockfile gebaut (Rapier 0.36.0, Parry 0.31.1 aus den archivierten R03-Quellen). Dieser Bau ist künftig die Referenz. **Ergänzt am 30.11.2026 (Eigentümer, Paket 2.3c):** Referenz ist die archivierte R03-Quelle plus ein minimaler, dokumentierter Patch für gezieltes Wecken in einer eigenen Kopie unter `engine/hestia-core/vendor/`; das Archiv unter `handoff/` bleibt unverändert.
  - D7: Der alte Schnittpfad wird nicht weiterentwickelt. Er bleibt startbar, bis Phase 3 abgenommen ist.
  - Budgets ab Phase 2 (ersetzen die Budgettabelle oben, die damit **abgelöst** ist; gelten für den Laptop und werden nach einem Desktop-Lauf ergänzt, nicht ersetzt):

    | Größe | Wert |
    |---|---|
    | Simulationstakt | 60 Schritte pro Sekunde, fest |
    | Lastklassen S und M | kein Simulationsschritt über 16,7 ms; schlechteste Sekunde im Mittel höchstens 8 ms |
    | Überlast | Bildrate bleibt stabil; die Simulation darf kurz langsamer als Echtzeit laufen. Unter- und Obergrenze der aktiven Körper werden in Paket 2.2 gemessen festgelegt. |
    | Änderung sichtbar | höchstens 2 Bilder nach dem Simulationsschritt |
    | Licht, Stufe Schatten | höchstens 4 ms Grafikkartenzeit auf der RTX PRO 500, höchstens 8 ms auf der Arc Pro 140T, bei 1920 × 1080 |
    | Unabhängigkeit von der Bildrate | Schrittzeiten bei auf 20 Bilder pro Sekunde gedrosselter Darstellung weichen höchstens 10 % ab |

  - Phase 2 läuft in den Paketen 2.1 bis 2.5 aus [Phase-2.md](Phase-2.md).
- [ ] Phase 2 – Simulationskern
  - [x] Paket 2.1 – Durchstich „Sprengplatz" (28.11.2026). Läuft unter `/?engineV2=sprengplatz`. S hält „kein Schritt über 16,7 ms" in allen 24 Browserläufen. M im Browser: schlechteste Sekunde 3,1–4,9 ms, längster Schritt 40–54 ms (fällig in 2.2). SIMD senkt das Mittel bei M um 20–34 %, den Änderungsschritt kaum. Voxel-Form gegen Quaderverbund ohne klaren Sieger; D2 unverändert. Licht ungedrosselt p95 ≤ 2,5 ms auf der RTX. [Bericht](phase-2/2.1/BERICHT.md).
    - Abgenommen vom Eigentümer am 28.11.2026.
    - **D2 geändert (28.11.2026, Eigentümer):** Bruchstücke verwenden standardmäßig die Voxel-Form. Die frühere Vorgabe „zunächst Quaderverbund" ist **abgelöst**. Der Schalter `shape=compound|voxels` bleibt, bis der Haufen mit SIMD in beiden Formen gemessen ist (Paket 2.2).
  - [x] Paket 2.2 – Gestaffelte Freigabe und Überlastregel (Branch `feature/hestia-engine-v2-phase-2-2`, ab 28.11.2026). Ergänzungen des Eigentümers zu [Phase-2.md](Phase-2.md): kugelförmiges Entfernen mit radialem Impuls ohne Auffüllen auf eine Sollzahl (feste Lastklasse M bleibt eigener Messfall); Testgelände „Haufen" im Browser mit Darstellung, beide Formen mit SIMD; Klärung der vier 20-Bilder/s-Ausreißer aus 2.1; begründete Regel Nachholen oder Verlangsamen nach überlangem Schritt; Test für den Parry-Absturz beim Leeren eines Voxel-Teilblocks (Neuaufbau bleibt); Abnahmefälle auch auf der Arc Pro 140T. Abnahme zusätzlich: Kugelexplosion ohne Schritt über 16,7 ms, Änderung auch bei 20 Bildern/s nach höchstens 2 Bildern sichtbar, Entscheidung Voxel-Form oder Quaderverbund mit Zahlen.
    - Ergebnis 28.11.2026 ([Bericht](phase-2/2.2/BERICHT.md)), wartet auf Abnahme: Mit Voxel-Form bleiben M und Kugelexplosion im Browser auf RTX und Arc in allen Läufen unter 16,7 ms je Schritt; mit Quaderverbund verfehlt die Kugel die Grenze. Haufen mit 200 Körpern: kein Austritt, schlechteste Sekunde 8,2–8,4 ms, Zeitlupenfaktor mindestens 0,967 (Untergrenze 0,5 nie erreicht), Obergrenze 200 bzw. 96 Körper. Der Worker holt nach überlangen Schritten keine Zeit nach. Bei 20 Bildern/s ist eine Änderung nach 1–2 Bildern sichtbar; die Bildpausen von 400–520 ms entstehen in Chromes DXGI-Present und verschwinden mit erneutem Präsentieren je Monitortakt. Empfehlung: Voxel-Form für Bruchstücke festschreiben. Offen: Licht im Haufen über dem Budget auf beiden Grafikkarten.
    - Abgenommen vom Eigentümer am 29.11.2026.
    - **D2 endgültig (29.11.2026, Eigentümer):** Bruchstücke verwenden die Voxel-Form. Der Schalter `shape` und der Quaderverbund als Kollisionsform entfallen (Paket 2.3). Die Quaderberechnung bleibt, soweit die 72 Referenzfälle sie prüfen. Die Regel „Schalter bleibt bis zur Haufen-Messung" ist damit **abgelöst**.
  - [x] Paket 2.3 – Aufprallschäden und Einsturz (Branch `feature/hestia-engine-v2-phase-2-3`, ab 29.11.2026). Zusätzlich Nacharbeit aus 2.2: (a) Freigabe der Bruchstücke nach Zeitbudget je Schritt, nahe am Zentrum zuerst; Ziel alle Bruchstücke von Kugelexplosion und M innerhalb 0,2 s frei, ohne Schritt über 16,7 ms, sonst Zusammenhang Freigabedauer/längster Schritt berichten; (b) Überlasttest Haufen mit 400 und 800 Bruchstücken: ab welcher Zahl bewegter Körper das Budget reißt, Zeitlupe greift, Bildrate stabil, danach wieder Echtzeit. Schreibbereich dieses Auftrags: Kern, Simulations-Worker, Protokoll, Geländedefinitionen, Tests. Renderer, Shader und Licht gehören einem zweiten Auftrag.
    - Ergänzung des Eigentümers vom 29.11.2026, Punkt 2c (Körperobergrenze und Rückführung): Befund aus 2.2: Die Obergrenze zählte alle Körper einschließlich schlafender, die Rückführung gelang bei 0–1 Körpern je Lauf, bei erreichter Grenze hielt die Freigabewarteschlange an und abgetrennte Teile blieben als Gelände hängen. Erst per Test zeigen (mehrere Kugelexplosionen nacheinander). Neue Regel: Die Obergrenze gilt für wache Körper; schlafende Körper werden nach einer Ruhezeit durch Neurastern auf freie Zellen ins Gelände zurückgeführt, auch gedreht liegende; Abweichung in Zellzahl und Masse je Körper wird berichtet. Kein abgetrenntes Teil bleibt dauerhaft hängen; längste Wartezeit wird berichtet. Abnahme: zehn Kugelexplosionen nacheinander an verschiedenen Stellen; danach hängt kein abgetrenntes Teil mehr als Gelände, die Zahl der Physikkörper ist nach der Ruhezeit gesunken, kein Schritt über 16,7 ms.
    - Ergebnis 29.11.2026 ([Bericht](phase-2/2.3/BERICHT.md)), wartet auf Abnahme. Einsturz: stürzt ein, Schäden an Boden (218–326 Zellen) und Halle (172–272 Zellen), Massebilanz exakt, Überlastregel eingehalten (Zeitlupe ≥ 0,95). Vorbehalt: Die Halle setzt L.json wörtlich um (Platte auf 0,5 m hohen Stützen, vorgeschnittene Felder). 2a: Im Browser sind 0,2 s Freigabe und kein Schritt über 16,7 ms nicht zugleich erreicht (Vorgabe 6 ms: 0,23–0,31 s ohne Grenzverletzung; 10 ms: 0,19–0,25 s mit 0–1 Schritt über der Grenze); nativ erreicht. 2b: Das Budget reißt im Browser ab rund 200 bewegten Körpern; Zeitlupe bis 0,517 bei 800; Echtzeit nach 13 s bzw. 20 s; Darstellung auf der Arc stabil, auf der RTX bei 800 Körpern 32–40 Bilder/s (Renderer). 2c: Zehn Kugeln: keine hängenden Teile, Körperzahl sinkt, kein Schritt über 16,7 ms auf beiden Grafikkarten.
    - **Abgenommen vom Eigentümer am 29.11.2026, mit Vorbehalt zur Einsturz-Geometrie** (L.json wörtlich: Platte auf 0,5 m hohen Stützen, vorgeschnittene Felder). Ersatz durch echte Bauwerke in Paket 2.3b.
  - [x] Paket 2.2b – Licht und Bildausgabe (Branch `feature/hestia-engine-v2-phase-2-2b`, Commit `d9a8002e`, [Bericht](phase-2/2.2b/BERICHT.md)). **Abgenommen vom Eigentümer am 29.11.2026.** Festlegungen: Das Licht nutzt die Suchstruktur über Körper (Baum der Körperboxen). Bei gesetztem Bildratenlimit wird das letzte Bild erneut gezeigt (bisher Diagnoseschalter `present=every-vsync`, jetzt Vorgabe).
  - Festlegung 29.11.2026 (Eigentümer): Das Freigabebudget bleibt 6 ms. Das Ziel „alle Bruchstücke innerhalb 0,2 s frei" aus der Nacharbeit 2a ist **abgelöst** durch „höchstens 0,3 s".
  - [x] Paket 2.3b – Zusammenführung, echtes Bauwerk, Kapazität (Branch `feature/hestia-engine-v2-phase-2-3b`, ab 29.11.2026; Basis 2.3 `23bebf1f`, 2.2b `d9a8002e` zusammengeführt). Inhalt: Neumessung von Einsturz, Haufen 800 und zehn Kugelexplosionen auf RTX und Arc mit GPU-, Lichtzeit und Bildrate, Prüfung des Einbruchs auf 3,4 Bilder/s; Einsturz ersetzt durch Halle (Dachplatte in 4 m auf Stützen, eine Explosion entfernt die Stützen) und Turm (3 × 3 × 12 m, Explosion am Fuß, kippt und zerbricht), Bruch nur über das Bruchmuster; Kern: Grenze wacher Körper im Sprengplatz 150, Notausgang nach höchstens 60 Schritten (kleinste und entfernteste Teile zuerst), Grundplatte 4 m; Renderer: Änderung bei echter Grafiklast nach höchstens zwei fertigen Bildern (kürzere Warteschlange, Preis berichten); Versuch Kern mit mehreren Threads im Browser nur nach Abschluss der übrigen Punkte. Abnahme laut Auftrag vom 29.11.2026: Stand baut und alle Tests bestehen; Licht höchstens 4 ms RTX / 8 ms Arc in Einsturz, Haufen 800 und zehn Kugeln; Dach fällt 4 m und zerbricht in nicht vorgegebene Stücke, Turm kippt als Ganzes und zerbricht, Boden beschädigt, Massebilanz exakt; Überlastregel eingehalten; zehn Kugeln ohne hängende Teile, längste Wartezeit höchstens 1 s, kein Schritt über 16,7 ms.
    - Ergebnis 30.11.2026 ([Bericht](phase-2/2.3b/BERICHT.md)), wartet auf Abnahme. Zusammengeführter Stand baut; Kern, 72 Referenzfälle, Licht-Test und Playwright-Smokes bestehen; 49 Vitest-Fehler im alten Pfad bestehen unverändert seit `660fa69f`. Licht p95 RTX ≤ 3,04 ms, Arc ≤ 3,50 ms. Halle: Dach fällt 3,99 m am Stück und bricht beim Aufprall (45–278 Fragmente, Bruch auf die Ränder beschränkt). Turm: kippt als ein Körper bis 90°, teilt sich beim Schaftaufprall in 103 Körper (Bruch am Aufschlagende). Boden beschädigt, Bilanz exakt, Zeitlupe nie unter 0,5. Zehn Kugeln: keine hängenden Teile, längste Wartezeit 39–60 Schritte, aber 0–2 Schritte je Lauf bis 21,0 ms. Einbruch auf 3,4 Bilder/s nicht wieder aufgetreten. Ein eingereihtes Bild unter Grafiklast: Sichtbarkeit nach höchstens 2 Bildern bei 2–24 % weniger Bildrate; Vorgabe bleibt zwei. Threads nicht versucht (nightly-Toolchain und COOP/COEP-Kopfzeilen in der Vite-Konfiguration nötig).
    - **Abgenommen vom Eigentümer am 30.11.2026.** Entscheidungen: Der Ausschluss „keine Statik" wird durch zwei begrenzte Regeln ersetzt (Standprüfung, Kraglänge; Paket 2.3c). Einzelne Simulationsschritte bis 25 ms gelten als zulässige Spitze. Die Warteschlange der Darstellung bleibt bei zwei Bildern. Die Partikelregel ab 32 Warteschritten **entfällt**.
  - [ ] Paket 2.3c – Bruch und Standprüfung (Branch `feature/hestia-engine-v2-phase-2-3c`, ab 30.11.2026, Basis `1a115d77`). Inhalt: (2) Wiederholbarkeit – gleiche Eingaben liefern im selben Build dasselbe Ergebnis; Freigabe, Bruch und Rückführung entscheiden nach einem Kostenmodell in Arbeitseinheiten, gemessene Zeit steuert nur noch die Überlastregel. (3) Aufprallbruch nach Energie je Masse und Festigkeit; große Körper brechen zuerst in große Stücke, die bei weiteren Aufprallen weiter zerfallen. (4) Standprüfung nach jeder Änderung für betroffene Bauteile: Schwerpunkt nicht über der Aufstandsfläche → Lösen entlang des Bruchmusters als Körper; Auskragung über der Kraglänge des Stoffs → Abbruch; Kraglänge in der Stofftabelle. (5) Bauwerk „Haus" (hohl, zwei Geschosse, Wände, Decken, Dach, Tür- und Fensteröffnungen) unter `/?engineV2=einsturz&bauwerk=haus`. (6) Partikel nur für Teile unter 8 Zellen und als Notausgang bei erreichter Grenze wacher Körper. Abnahme: Halle im Browser dreimal mit identischer Bruchstückzahl und Endlage; Turm zerbricht nach dem Kippen über die ganze Länge, Dachplatte über die Fläche, Absacken um 0,5 m zerbricht nichts; Haus stürzt bei gesprengten Erdgeschosswänden einer Seite ein, bleibt unbeschädigt auch nach 60 s stehen, ein einzelnes Wandloch bringt es nicht zum Einsturz; Massebilanz exakt; Überlastregel eingehalten (schlechteste Sekunde, Zeitlupe, bewegte Körper je Bauwerk); zehn Kugeln mit höchstens 10 % der Bruchstückzellen als Partikel, ohne hängende Teile, ohne Schritt über 25 ms.
    - Hinweis des Eigentümers vom 30.11.2026: In Beispielszenen (Haus, Ende der Explosionsfolgen) zittern Untergrund oder Voxel dauerhaft leicht. Aufgenommen in 2.3c: Ursache Physik oder Darstellung trennen; Kennzahlen für Posenänderung ruhender Körper und Blockänderungen ohne Zelländerung; Zusatzkriterium: 10 s nach Ende aller Bewegung keine Posenänderung über 1 mm/s und keine Blockänderung ohne Zelländerung. Liegt die Ursache im Renderer, wird sie berichtet und gehört dem zweiten Auftrag.
    - Befund 30.11.2026 (Astra-Diagnose, [Bericht](phase-2/2.3c/zittern-astra/BERICHT.md)): Das Zittern im Stillstand entsteht im Renderer durch den Vierphasentakt des Lichts 2b (0,70 % bzw. 1,43 % der Pixel ändern sich von Bild zu Bild, bis 79 RGB-Stufen; mit fester Phase 0). Der frühere Ruhetest verglich Bilder gleicher Phase. **Entscheidung des Eigentümers:** Behebung in 2.3c; Ausnahme vom Schreibbereich für `renderer.ts` und `shaders.ts`. Abnahme dazu: in ruhender Szene nach Einschwingen 0 abweichende Pixel zwischen aufeinanderfolgenden Bildern, Lichtbudget eingehalten, Änderungen weiter nach höchstens 2 Bildern sichtbar.
    - Stand 30.11.2026: Lichtumbau umgesetzt; unabhängige Nachmessung mit dem Astra-Skript ergibt 0 abweichende Pixel zwischen aufeinanderfolgenden Bildern ([vorher/nachher](phase-2/2.3c/zittern-astra/)).
    - Hinweis des Eigentümers vom 30.11.2026: Übergang von „in Bewegung" auf „fest" dauert viel zu lange; Mikrobewegungen entprellen. Analysen [Astra](phase-2/2.3c/ruhe-astra/BERICHT.md) und [Gemini](phase-2/2.3c/ruhe-gemini/BERICHT.md): Ursache belegt – Rückführung weckt über Collider-Neuaufbau ganze Inseln (17 Weckwellen über ~25 s im Haus), Budget lässt große Körper nie zurück, Mikrozucken durch Penetrationskorrektur. Umsetzung in 2.3c: Verbund-Rückführung mit gezieltem Wecken, Ruhe-Entprellung, bei Bedarf Auslaufdämpfung. Zusatzabnahme: ab dem ersten ruhigen Fenster binnen 2 s alle Trümmer schlafend oder im Gelände, danach 10 s ohne Bewegung > 1 mm/s.
    - Basismessung 30.11.2026 ([paket-23c-02](phase-2/2.3c/paket-23c-02/raw.json), 55 von 64 Fällen gültig, Abbruch durch fremden Chrome): Schrittzeit-Rückschritt gegenüber 2.3b – zehn Kugeln bis 112 Schritte über 25 ms und Zeitlupe bis 0,37, Haus- und Plattenspitzen bis 218 ms. Wird in 2.3c mit behoben.
    - Zusammengeführter Stand `7f4ac819`: In 18 nativen Läufen waren Schrittberichte ohne Zeitfelder und Endhash je Fall identisch. Das Haus erzeugt den ersten Körper nach 8 Schritten. M ist nativ, in Scalar-WASM und in SIMD-WASM nach 18 Schritten frei. Bei zehn Kugeln gab es nativ einen Schritt über 25 ms. `paket-23c-03` endete ohne Browser-Rohdaten. 2.3c bleibt bis zur Browser-Abnahme offen. [Messwerte und offene Punkte](phase-2/2.3c/native-02/BERICHT.md)
    - Nacharbeit am Collider-Aufbau: Ohne wache Körper rechnet der Kern mit einer Arbeitseinheit pro Zelle eines großen Fragments. Mit wachen Körpern gelten vier Einheiten. In zwei SIMD-Vergleichsläufen reagieren Halle und Platte nach 49 statt 99 Schritten, der Turm nach 28 statt 53. Die endgültige Schrittzeit und die Zeitlupe bleiben Teil der Browser-Abnahme. [Vergleich und Prüfstand](phase-2/2.3c/native-02/BERICHT.md#kürzere-collider-vorbereitung)
    - [Offene Befunde und Eigentümer-Entscheidungen](phase-2/2.3c/OFFENE-BEFUNDE.md) gehören zusammen mit Fables aktualisierter Physikspitzen-Analyse in die 2.3c-Export-ZIP.
    - Versuch zur Vierergrenze verworfen. Bei zehn Kugeln stiegen die Freigabeschritte von 121 auf 165 und die Summe wacher Kontaktpunkte um 12,8 %. Der vorherige Kernstand mit dem schnelleren Collider-Aufbau ist wiederhergestellt. [Vorher-Nachher-Vergleich](phase-2/2.3c/native-02/BERICHT.md#versuch-mit-kleineren-freigabegruppen)
  - [ ] Paket 2.4 – Große Welt
  - [ ] Paket 2.5 – Abschluss Phase 2
- [ ] Phase 3 – Darstellung und Fernbereich
- [ ] Phase 4 – Wasser
- [ ] Phase 5 – Wetter und Bäume
- [ ] Phase 6 – Lichtstufen und Feinheit
- [ ] Phase 7 – Hochskalierung, nativer Bau, Zwischenbilder

## Definition of Done

- Alle sieben Testgelände laufen im Browser und werden von Playwright geöffnet und gemessen.
- Die Lastklassen S, M und L halten ihre Budgets auf dem Referenz-Laptop, auch bei gedrosselter Darstellung.
- Wasser, Wetter und Bäume bestehen ihre Abnahmen aus den Phasen 4 und 5.
- Die Lichtstufen sind auf beiden Referenzgeräten gemessen.
- Der Entscheidungsindex und `docs/current-mainline-state.md` beschreiben den erreichten Stand.
