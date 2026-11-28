# Paket 2.1 · Arbeitsvertrag Kern ↔ Browser

Stand: 2026-11-28 · Gilt für Paket 2.1 aus [Phase-2.md](../../Phase-2.md). Beide Seiten dürfen Details ergänzen, Änderungen an diesem Vertrag werden hier mit Datum eingetragen und der Gegenseite gemeldet.

## Ablage und Schreibgrenzen

| Wer | Schreibt nur in |
|---|---|
| Kern | `engine/hestia-core/`, `docs/hestia/engine-v2/phase-2/2.1/kern/` |
| Browser | `apps/weltraum-browser/src/engine-v2/`, `apps/weltraum-browser/tests/engine-v2/`, `apps/weltraum-browser/public/engine-v2/` (nur gebaute WASM-Artefakte, vom Kern-Bauskript geschrieben), eine Zeile Routing in `apps/weltraum-browser/src/main.ts`, eigene Playwright-Konfiguration `apps/weltraum-browser/playwright.engine-v2.config.ts`, `docs/hestia/engine-v2/phase-2/2.1/browser/` |

`package.json`, `package-lock.json`, `vite.config.ts`, `vite.build.config.mjs`, `tsconfig.json` und alles unter `src/hestia-prototype/`, `src/hvp/` bleiben unverändert. Muss eine dieser Dateien geändert werden: anhalten und melden.

## Rust-Kern (`engine/hestia-core`)

Crate `hestia-core`, Bibliothek `hestia_core`, Rapier 0.36.0 und Parry 0.31.1 als Pfadabhängigkeiten auf die archivierten R03-Quellen wie im V2-Spike (D6), eigenes `Cargo.lock`, Bau mit `--locked`.

Schnittstelle in Rust (Namen verbindlich, Felder dürfen wachsen):

```text
World::new(WorldConfig { terrain: TerrainKind::Sprengplatz, seed: u64, fragment_shape: FragmentShape::{Compound, Voxels} }) -> World
World::submit(&mut self, edit: Edit)            // nur einsammeln, wirkt im nächsten step()
World::step(&mut self) -> StepReport            // genau ein fester Schritt dt = 1/60 s
World::bodies(&self) -> BodyStates              // Lage aller dynamischen Körper
World::take_changes(&mut self) -> WorldChanges  // seit dem letzten Aufruf geänderte Blöcke, neue und entfernte Körper
```

`Edit`:

- `Cut { cell: [i32;3] }` – Lastklasse S: entfernt 4 × 4 × 4 Zellen ab der getroffenen Stelle und löst die Fugen in der Schadenszone.
- `Grenade { cell: [i32;3] }` – Lastklasse M: rund 5.000 Zellen entfernt, Bruchstücke aus dem Bruchmuster (D5), wie die M-Szene des V2-Spikes, aber an beliebiger getroffener Stelle.

`StepReport`: Schrittnummer, Gesamtzeit und Teilzeiten (Erzeugen, Anwenden, Zusammenhang, Fragmentbildung, Rapier-Übergabe, Physik), Zahl entfernter Zellen, Zahl neuer Körper, Zahl bewegter Körper.

`WorldChanges`: je geändertem 16³-Block Schlüssel und Belegung als Bitfeld (4.096 Bit = 512 Byte, Reihenfolge x schnell, dann y, dann z); je neuem Körper Id, Zellen im Körperraster und Ursprung; je entferntem Körper die Id.

`BodyStates`: je Körper Id, Position (3 × f32, m), Drehung (Quaternion x, y, z, w als f32), schläft ja/nein.

## WASM-Grenze

`wasm-bindgen 0.2.130`, `--target web`. Keine JSON-Übergabe für Massendaten: Lagen und Blockbitfelder als `Float32Array`/`Uint8Array`/`Int32Array`. Kleine Berichte (StepReport) dürfen JSON sein.

Zwei Bauarten, nebeneinander ausgeliefert:

| Bauart | Ablage | Merkmal |
|---|---|---|
| ohne SIMD | `apps/weltraum-browser/public/engine-v2/scalar/` | ohne `+simd128` |
| mit SIMD | `apps/weltraum-browser/public/engine-v2/simd/` | `-C target-feature=+simd128`; ob zusätzlich Rapiers SIMD-Feature benutzt wird, steht im Kernbericht |

Dateinamen in beiden Ordnern gleich: `hestia_core.js`, `hestia_core_bg.wasm`. Der Worker lädt die Bauart über die Adresse (`&simd=0|1`, Vorgabe 1) per dynamischem Import der URL, nicht über einen statischen TypeScript-Import, damit `tsc` und `vite build` ohne gebaute Artefakte laufen.

## Browser

Adresse: `/?engineV2=sprengplatz`. Weitere Schalter: `simd=0|1`, `shape=compound|voxels` (Vorgabe `compound`, D2), `fps=<Zahl>` (Drosselung der Darstellung, z. B. 20), `measure=1` (Messwerte unter `window.__engineV2` für Playwright; ohne `measure=1` fehlt das Objekt).

- Simulations-Worker mit festem Takt und eigener Uhr. Er wartet nie auf den Hauptthread. Nach jedem Schritt schickt er den neuesten Zustand (Lagen, Änderungen, StepReport, Zeitpunkt Schrittende als `performance.timeOrigin + performance.now()`).
- Hauptthread: reicht Eingaben (Klick → `Cut` oder `Grenade`) weiter und rendert jeweils den neuesten Zustand. Geänderte Blöcke werden gesammelt, auch wenn Zustände übersprungen werden.
- Darstellung über WebGPU: Meshes je Block, Körper-Meshes, Licht nach Verfahren 2b aus `spikes/engine-v2-v3b-licht/`.
- Messwerte: Schrittzeiten je Schritt (aus StepReport), Bildzeiten (CPU-Abstand und GPU-Zeitstempel, falls verfügbar), Zeit vom Schrittende bis zum eingereichten Bild, das diesen Schritt zeigt (`queue.submit` und `onSubmittedWorkDone`).
