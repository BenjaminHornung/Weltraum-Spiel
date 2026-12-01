<!-- Messbericht eines lokalen Agenten auf dem Tischrechner des Eigentümers (Ryzen 9 7950X3D), am 01.12.2026 als Text übergeben und hier unverändert abgelegt. Die Rohdaten liegen lokal beim Eigentümer. Bewertung des Planers: STAND.md, Abschnitt 6, „Threads im Kern". -->

# Hestia-Kern als WASM im Browser · Rayon und SIMD

Gemessen am 01.12.2026 von 14:25:11 bis 14:41:36 MEZ
auf BenniPC (Ryzen 9 7950X3D, 16 Kerne, 32 logische Prozessoren, Windows 11 26H2).
Basis ist `d9a4b2dcd55a620f79827aba9d4d45d284b58749` von
`feature/hestia-engine-v2-phase-2-3d`. Chrome 158.0.8127.37 und Edge
158.0.4370.45 liefen headless mit Playwright 1.61.1 und Node 26.13.0.
Chrome hat je Kombination drei, Edge eine Wiederholung. Die Läufe ohne
Isolationskopfzeilen sind je Browser und Bauart eigene Einzelkontrollen.

## Aufbau

- Die seriellen Builds nutzen Rust 1.97.1 mit `-simd128` bzw. `+simd128`.
  Die Thread-Builds nutzen `nightly-2026-11-01`, `rust-src` und die
  Atomics-, Shared-Memory- und Build-std-Einstellungen der Vorlage. Alle
  vier nutzen das Release-Profil, Ziel `wasm32-unknown-unknown` und
  wasm-bindgen 0.2.130 mit `--target web --no-typescript`.
- Die Vorlage führt pro Lauf 1800 Schritte der gleichen Kugelfolge in einem
  frischen Modul-Worker aus. Die Welt startet mit Seed 17845293. Der Server
  bindet an Loopback. Im DIP-Modus sendet er allein
  `Document-Isolation-Policy: isolate-and-credentialless` als Isolationskopfzeile.
  Im COOP/COEP-Modus gelten `same-origin` und `require-corp` wie in der Vorlage.
- p95 verwendet den Rang `ceil(0,95 × n)`. Physikzeit und Gesamtzeit stammen
  aus `physicsStepMs` und `totalMs`. Die schlechteste Sekunde ist das Maximum
  der gleitenden 60-Schritte-Mittel. Die 8-ms-Grenze bezieht sich auf den
  gesamten Schritt und muss in allen Wiederholungen einer Kombination halten.
- Poolstart ist die Dauer von `await initThreadPool(n)` nach der
  WASM-Initialisierung. Speicher ist die Größe des linearen WASM-Speichers
  am Ende des Kugelfalls in MiB.
- Netzbetrieb und die 2.3d-Messsperre galten über die gesamte Serie. Die
  Fremdlast stammt aus den Windows-Systemzeiten abzüglich Leerlauf und CPU-Zeit
  des Node/Browser-Prozessbaums, erfasst über ein Windows Job Object.
  Die Tabelle zeigt Minimum und Maximum der überlappenden Stichproben.
- Einzel-JSONs und Hoststichproben liegen lokal neben dem Worktree unter
  `Hestia-Wasm-Threads-Rohdaten-20261201`. Die produktnahen Änderungen im Mess-Worktree
  bleiben lokal.

- `serial-scalar` hat WASM-SHA-256 `6f7b797d212f936e8166d28cf9cd09660c7ca6da6f1dcb94e0fd205e27a40ebc`.
- `threaded-scalar` hat WASM-SHA-256 `feb013b97ae2b35f4df5b808f6ba97451f0da8e78ef25c5aa5527c622a69e4c1`.
- `serial-simd` hat WASM-SHA-256 `cac27c6ffb7a850c24b4024d50b776d9d64c5fc40790709921d1883dea9d9e00`.
- `threaded-simd` hat WASM-SHA-256 `62199c9bb49aaecbf3d387f1cf5914b598d5f81f74b438544784dd1a778c5192`.

## Prüfsumme

- **Ohne SIMD – Ja.** 50 abgeschlossene serielle und parallele Läufe ergeben `dba8cf55d2eee0b0`.
- **Mit SIMD – Ja.** 50 abgeschlossene serielle und parallele Läufe ergeben `56158ea3a33131c3`.

## Physik-p95 und 8-ms-Grenze

Die Prozente vergleichen pro Browser, Kopfzeile und Bauart den Median der jeweiligen Physik-p95.

| Browser und Kopfzeile | Bauart | Seriell p95 | 4 Threads p95 / Rückgang | 6 Threads p95 / Rückgang | 8 ms in allen Wiederholungen |
|---|---|---:|---:|---:|---|
| Chrome, COOP/COEP | ohne SIMD | 17,08 ms | 9,50 ms / 44,4 % | 8,89 ms / 48,0 % | keine Stufe |
| Chrome, COOP/COEP | mit SIMD | 12,65 ms | 6,22 ms / 50,8 % | 5,62 ms / 55,6 % | 4, 6, 8 |
| Chrome, nur DIP | ohne SIMD | 16,47 ms | 9,77 ms / 40,7 % | 9,41 ms / 42,9 % | keine Stufe |
| Chrome, nur DIP | mit SIMD | 12,91 ms | 6,30 ms / 51,2 % | 5,65 ms / 56,2 % | 4, 6, 8 |
| Edge, COOP/COEP | ohne SIMD | 15,83 ms | 9,75 ms / 38,4 % | 8,94 ms / 43,5 % | keine Stufe |
| Edge, COOP/COEP | mit SIMD | 12,16 ms | 6,09 ms / 50,0 % | 5,64 ms / 53,7 % | 4, 6, 8 |
| Edge, nur DIP | ohne SIMD | 16,40 ms | 9,82 ms / 40,2 % | 9,00 ms / 45,2 % | keine Stufe |
| Edge, nur DIP | mit SIMD | 11,98 ms | 5,97 ms / 50,2 % | 5,43 ms / 54,7 % | 4, 6, 8 |

Die Threadzahlen in der letzten Spalte nennen alle gemessenen Stufen unter oder bei 8 ms.

## Ohne Isolationskopfzeilen

| Browser | Bauart | Seriell | Threads |
|---|---|---|---|
| Chrome | ohne SIMD | dba8cf55d2eee0b0 | `initThreadPool` meldete `DataCloneError: Failed to execute 'postMessage' on 'Worker': SharedArrayBuffer transfer requires self.crossOriginIsolated.` |
| Chrome | mit SIMD | 56158ea3a33131c3 | `initThreadPool` meldete `DataCloneError: Failed to execute 'postMessage' on 'Worker': SharedArrayBuffer transfer requires self.crossOriginIsolated.` |
| Edge | ohne SIMD | dba8cf55d2eee0b0 | `initThreadPool` meldete `DataCloneError: Failed to execute 'postMessage' on 'Worker': SharedArrayBuffer transfer requires self.crossOriginIsolated.` |
| Edge | mit SIMD | 56158ea3a33131c3 | `initThreadPool` meldete `DataCloneError: Failed to execute 'postMessage' on 'Worker': SharedArrayBuffer transfer requires self.crossOriginIsolated.` |

Ohne Kopfzeilen ist `crossOriginIsolated` in Seite und Worker falsch. Die Thread-WASM-Initialisierung wurde erreicht. Der Poolstart scheitert im Rayon-Helfer `workerHelpers.no-bundler.js:70` bei `worker.postMessage(workerInit)` vor dem ersten Kugelschritt.

## Chrome · COOP/COEP

| Bauart | Threads | Lauf | Prüfsumme | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Physik schlechteste 60 | Gesamt schlechteste 60 | Pool ms | MiB | Fremdlast % |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ohne SIMD | seriell | 1 | `dba8cf55d2eee0b0` | 10897,86 / 17,81 / 25,03 | 12654,26 / 18,30 / 27,74 | 19,15 (278–337) | 20,10 (284–343) | – | 44,69 | 10,5–15,4 |
| ohne SIMD | seriell | 2 | `dba8cf55d2eee0b0` | 11064,24 / 16,82 / 28,22 | 12867,69 / 17,68 / 29,84 | 20,08 (278–337) | 21,12 (278–337) | – | 44,69 | 10,6–13,3 |
| ohne SIMD | seriell | 3 | `dba8cf55d2eee0b0` | 11162,66 / 17,08 / 35,87 | 12991,32 / 17,68 / 36,75 | 19,31 (278–337) | 20,27 (278–337) | – | 44,69 | 9,9–13,3 |
| ohne SIMD | 1 | 1 | `dba8cf55d2eee0b0` | 10778,68 / 16,11 / 26,16 | 12601,01 / 16,80 / 30,38 | 18,20 (278–337) | 19,10 (278–337) | 8,72 | 46,31 | 9,9–13,2 |
| ohne SIMD | 1 | 2 | `dba8cf55d2eee0b0` | 11148,35 / 16,68 / 25,93 | 13003,85 / 17,52 / 32,18 | 19,37 (278–337) | 20,32 (278–337) | 9,27 | 46,31 | 9,7–18,9 |
| ohne SIMD | 1 | 3 | `dba8cf55d2eee0b0` | 11041,79 / 16,60 / 26,61 | 12887,58 / 17,33 / 28,45 | 19,46 (278–337) | 20,45 (282–341) | 9,18 | 44,62 | 10,1–13,9 |
| ohne SIMD | 2 | 1 | `dba8cf55d2eee0b0` | 8683,28 / 11,88 / 17,59 | 10467,75 / 12,70 / 21,83 | 13,15 (278–337) | 14,09 (278–337) | 11,05 | 47,88 | 9,8–17,3 |
| ohne SIMD | 2 | 2 | `dba8cf55d2eee0b0` | 8964,01 / 12,33 / 17,84 | 10795,28 / 13,02 / 27,27 | 13,81 (278–337) | 14,78 (278–337) | 10,34 | 46,69 | 10,8–16,0 |
| ohne SIMD | 2 | 3 | `dba8cf55d2eee0b0` | 8828,59 / 11,99 / 25,96 | 10657,57 / 12,88 / 30,39 | 13,26 (278–337) | 14,28 (285–344) | 16,73 | 47,94 | 10,1–15,9 |
| ohne SIMD | 4 | 1 | `dba8cf55d2eee0b0` | 7484,46 / 9,45 / 13,86 | 9184,74 / 10,31 / 22,84 | 10,41 (278–337) | 11,36 (278–337) | 13,25 | 52,38 | 9,8–12,3 |
| ohne SIMD | 4 | 2 | `dba8cf55d2eee0b0` | 7504,11 / 9,50 / 13,86 | 9237,31 / 10,41 / 22,97 | 10,36 (278–337) | 11,22 (278–337) | 12,43 | 53,12 | 10,1–16,5 |
| ohne SIMD | 4 | 3 | `dba8cf55d2eee0b0` | 7604,53 / 9,85 / 16,06 | 9305,97 / 10,75 / 26,93 | 10,58 (277–336) | 11,51 (277–336) | 14,13 | 53,12 | 12,0–13,4 |
| ohne SIMD | 6 | 1 | `dba8cf55d2eee0b0` | 7198,92 / 8,89 / 13,38 | 8827,73 / 9,77 / 21,61 | 9,19 (278–337) | 10,04 (277–336) | 17,26 | 54,81 | 9,5–13,3 |
| ohne SIMD | 6 | 2 | `dba8cf55d2eee0b0` | 7375,17 / 9,52 / 13,85 | 9060,23 / 10,44 / 26,82 | 9,89 (278–337) | 10,84 (278–337) | 16,75 | 56,88 | 9,6–17,3 |
| ohne SIMD | 6 | 3 | `dba8cf55d2eee0b0` | 7173,09 / 8,86 / 12,31 | 8816,58 / 9,71 / 22,41 | 9,16 (278–337) | 9,99 (278–337) | 17,00 | 54,75 | 10,0–12,0 |
| ohne SIMD | 8 | 1 | `dba8cf55d2eee0b0` | 7009,17 / 8,78 / 12,04 | 8644,66 / 9,68 / 23,24 | 9,08 (278–337) | 9,90 (278–337) | 25,09 | 59,25 | 10,2–12,7 |
| ohne SIMD | 8 | 2 | `dba8cf55d2eee0b0` | 7056,22 / 8,71 / 11,99 | 8688,76 / 9,61 / 24,84 | 8,95 (278–337) | 9,79 (278–337) | 21,13 | 61,06 | 9,6–11,6 |
| ohne SIMD | 8 | 3 | `dba8cf55d2eee0b0` | 7348,54 / 8,79 / 13,07 | 9027,28 / 9,68 / 26,41 | 9,14 (278–337) | 9,97 (278–337) | 20,34 | 56,38 | 11,5–15,4 |
| mit SIMD | seriell | 1 | `56158ea3a33131c3` | 9396,33 / 12,68 / 20,41 | 11041,47 / 13,60 / 22,31 | 13,66 (250–309) | 14,65 (283–342) | – | 53,88 | 10,0–18,0 |
| mit SIMD | seriell | 2 | `56158ea3a33131c3` | 9371,08 / 12,38 / 19,74 | 10997,35 / 13,36 / 20,42 | 13,89 (248–307) | 14,81 (244–303) | – | 53,88 | 9,8–15,5 |
| mit SIMD | seriell | 3 | `56158ea3a33131c3` | 9418,58 / 12,65 / 18,99 | 11095,34 / 13,56 / 27,69 | 13,54 (287–346) | 14,51 (287–346) | – | 53,88 | 9,9–12,8 |
| mit SIMD | 1 | 1 | `56158ea3a33131c3` | 9655,33 / 12,65 / 19,65 | 11307,76 / 13,57 / 25,00 | 13,46 (251–310) | 14,35 (253–312) | 9,00 | 56,00 | 9,7–18,0 |
| mit SIMD | 1 | 2 | `56158ea3a33131c3` | 9597,11 / 12,36 / 21,50 | 11219,69 / 13,26 / 24,20 | 13,85 (327–386) | 14,42 (327–386) | 8,91 | 56,00 | 10,3–16,9 |
| mit SIMD | 1 | 3 | `56158ea3a33131c3` | 9789,93 / 13,06 / 18,38 | 11459,81 / 13,82 / 26,63 | 14,46 (294–353) | 15,38 (294–353) | 9,48 | 56,00 | 10,3–13,4 |
| mit SIMD | 2 | 1 | `56158ea3a33131c3` | 6881,79 / 8,20 / 11,57 | 8547,17 / 9,49 / 21,23 | 8,90 (293–352) | 9,88 (283–342) | 10,43 | 57,25 | 10,1–13,0 |
| mit SIMD | 2 | 2 | `56158ea3a33131c3` | 6869,16 / 8,59 / 12,31 | 8513,69 / 9,52 / 19,68 | 8,90 (276–335) | 9,90 (276–335) | 12,38 | 57,94 | 10,2–17,5 |
| mit SIMD | 2 | 3 | `56158ea3a33131c3` | 6931,34 / 8,46 / 11,99 | 8601,94 / 9,57 / 20,00 | 8,88 (251–310) | 9,85 (285–344) | 10,10 | 57,00 | 10,3–12,3 |
| mit SIMD | 4 | 1 | `56158ea3a33131c3` | 5299,80 / 6,09 / 8,98 | 6848,94 / 7,12 / 18,01 | 6,35 (328–387) | 6,85 (294–353) | 12,18 | 61,06 | 11,5–14,9 |
| mit SIMD | 4 | 2 | `56158ea3a33131c3` | 5423,59 / 6,22 / 8,87 | 6981,93 / 7,31 / 21,66 | 6,57 (283–342) | 7,47 (283–342) | 14,29 | 61,12 | 10,6–14,7 |
| mit SIMD | 4 | 3 | `56158ea3a33131c3` | 5412,46 / 6,30 / 9,23 | 7000,38 / 7,43 / 19,25 | 6,51 (276–335) | 7,49 (283–342) | 14,54 | 61,06 | 10,3–18,3 |
| mit SIMD | 6 | 1 | `56158ea3a33131c3` | 4912,01 / 5,54 / 7,86 | 6396,66 / 6,55 / 18,50 | 5,83 (283–342) | 6,72 (283–342) | 22,66 | 66,06 | 9,5–12,2 |
| mit SIMD | 6 | 2 | `56158ea3a33131c3` | 5131,89 / 5,64 / 7,57 | 6648,97 / 6,70 / 21,98 | 5,89 (282–341) | 6,78 (282–341) | 17,70 | 65,25 | 14,2–17,9 |
| mit SIMD | 6 | 3 | `56158ea3a33131c3` | 4994,65 / 5,62 / 8,44 | 6490,12 / 6,66 / 19,76 | 5,94 (278–337) | 6,96 (278–337) | 17,47 | 61,56 | 10,5–14,1 |
| mit SIMD | 8 | 1 | `56158ea3a33131c3` | 4757,28 / 5,21 / 7,21 | 6220,78 / 6,15 / 19,35 | 5,31 (283–342) | 6,18 (282–341) | 18,73 | 70,25 | 9,9–13,1 |
| mit SIMD | 8 | 2 | `56158ea3a33131c3` | 5283,36 / 6,09 / 8,70 | 6823,74 / 7,05 / 18,41 | 6,18 (253–312) | 7,17 (253–312) | 21,82 | 70,06 | 13,3–24,8 |
| mit SIMD | 8 | 3 | `56158ea3a33131c3` | 4763,49 / 5,25 / 7,12 | 6240,48 / 6,21 / 19,12 | 5,42 (282–341) | 6,31 (282–341) | 24,40 | 69,19 | 10,5–12,4 |

## Chrome · nur DIP

| Bauart | Threads | Lauf | Prüfsumme | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Physik schlechteste 60 | Gesamt schlechteste 60 | Pool ms | MiB | Fremdlast % |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ohne SIMD | seriell | 1 | `dba8cf55d2eee0b0` | 11106,05 / 16,70 / 43,46 | 12928,67 / 17,64 / 44,31 | 19,77 (278–337) | 20,80 (278–337) | – | 44,69 | 9,9–15,7 |
| ohne SIMD | seriell | 2 | `dba8cf55d2eee0b0` | 11035,99 / 16,47 / 29,10 | 12846,77 / 17,19 / 30,00 | 19,91 (278–337) | 20,87 (278–337) | – | 44,69 | 10,2–14,2 |
| ohne SIMD | seriell | 3 | `dba8cf55d2eee0b0` | 11081,58 / 16,41 / 26,71 | 12916,31 / 17,15 / 27,25 | 18,40 (278–337) | 19,32 (278–337) | – | 44,69 | 10,5–16,0 |
| ohne SIMD | 1 | 1 | `dba8cf55d2eee0b0` | 11362,11 / 17,87 / 26,90 | 13243,08 / 18,71 / 27,79 | 19,72 (278–337) | 20,69 (278–337) | 9,36 | 44,44 | 9,9–13,3 |
| ohne SIMD | 1 | 2 | `dba8cf55d2eee0b0` | 11210,36 / 16,98 / 26,73 | 13044,51 / 17,98 / 27,38 | 19,08 (285–344) | 20,06 (285–344) | 12,74 | 44,62 | 10,5–20,8 |
| ohne SIMD | 1 | 3 | `dba8cf55d2eee0b0` | 11398,40 / 17,73 / 27,02 | 13241,81 / 18,38 / 27,59 | 19,70 (278–337) | 20,67 (278–337) | 8,94 | 44,62 | 10,3–13,4 |
| ohne SIMD | 2 | 1 | `dba8cf55d2eee0b0` | 8886,94 / 12,33 / 17,48 | 10713,38 / 13,06 / 30,97 | 13,47 (278–337) | 14,43 (278–337) | 10,15 | 46,69 | 9,9–12,2 |
| ohne SIMD | 2 | 2 | `dba8cf55d2eee0b0` | 8915,81 / 12,30 / 17,81 | 10779,79 / 13,08 / 24,52 | 13,56 (278–337) | 14,54 (278–337) | 14,27 | 47,88 | 12,7–16,5 |
| ohne SIMD | 2 | 3 | `dba8cf55d2eee0b0` | 8640,59 / 11,71 / 19,14 | 10431,99 / 12,56 / 29,17 | 13,28 (278–337) | 14,26 (278–337) | 9,46 | 46,75 | 10,4–15,9 |
| ohne SIMD | 4 | 1 | `dba8cf55d2eee0b0` | 7839,16 / 9,96 / 13,77 | 9598,50 / 10,84 / 23,98 | 10,68 (278–337) | 11,57 (278–337) | 20,72 | 50,56 | 11,1–15,3 |
| ohne SIMD | 4 | 2 | `dba8cf55d2eee0b0` | 7686,10 / 9,77 / 14,71 | 9428,03 / 10,57 / 24,69 | 10,60 (278–337) | 11,51 (278–337) | 14,98 | 53,12 | 12,9–15,9 |
| ohne SIMD | 4 | 3 | `dba8cf55d2eee0b0` | 7539,27 / 9,53 / 13,79 | 9252,82 / 10,43 / 29,12 | 10,25 (278–337) | 11,16 (278–337) | 11,23 | 52,38 | 11,1–15,9 |
| ohne SIMD | 6 | 1 | `dba8cf55d2eee0b0` | 7715,70 / 9,75 / 15,18 | 9463,77 / 10,74 / 26,34 | 10,44 (278–337) | 11,43 (278–337) | 16,39 | 57,44 | 12,1–20,8 |
| ohne SIMD | 6 | 2 | `dba8cf55d2eee0b0` | 7420,34 / 9,41 / 12,81 | 9108,54 / 10,20 / 23,62 | 10,07 (278–337) | 10,95 (278–337) | 17,54 | 54,75 | 13,4–19,1 |
| ohne SIMD | 6 | 3 | `dba8cf55d2eee0b0` | 7370,98 / 9,27 / 12,75 | 9033,78 / 10,14 / 23,85 | 9,72 (278–337) | 10,56 (278–337) | 19,48 | 55,19 | 11,3–15,3 |
| ohne SIMD | 8 | 1 | `dba8cf55d2eee0b0` | 7281,42 / 8,92 / 12,59 | 8936,77 / 9,88 / 22,00 | 9,21 (278–337) | 10,05 (278–337) | 19,66 | 59,25 | 13,7–21,2 |
| ohne SIMD | 8 | 2 | `dba8cf55d2eee0b0` | 7433,55 / 8,86 / 12,45 | 9166,58 / 9,88 / 31,79 | 9,08 (278–337) | 9,96 (278–337) | 25,61 | 61,44 | 14,1–20,4 |
| ohne SIMD | 8 | 3 | `dba8cf55d2eee0b0` | 7017,58 / 8,70 / 12,14 | 8641,45 / 9,48 / 29,79 | 9,01 (278–337) | 9,86 (278–337) | 22,21 | 59,12 | 10,6–13,4 |
| mit SIMD | seriell | 1 | `56158ea3a33131c3` | 9556,38 / 13,02 / 19,22 | 11202,32 / 13,94 / 20,88 | 13,94 (249–308) | 14,89 (251–310) | – | 53,88 | 13,0–18,7 |
| mit SIMD | seriell | 2 | `56158ea3a33131c3` | 9414,27 / 12,91 / 19,65 | 11067,02 / 13,70 / 21,46 | 13,91 (327–386) | 14,42 (327–386) | – | 53,88 | 10,0–15,1 |
| mit SIMD | seriell | 3 | `56158ea3a33131c3` | 9439,57 / 12,64 / 20,96 | 11073,33 / 13,50 / 21,60 | 13,82 (327–386) | 14,37 (327–386) | – | 53,88 | 10,0–16,7 |
| mit SIMD | 1 | 1 | `56158ea3a33131c3` | 10037,64 / 13,47 / 19,89 | 11751,73 / 14,57 / 24,43 | 14,57 (250–309) | 15,50 (251–310) | 8,86 | 56,12 | 12,5–15,4 |
| mit SIMD | 1 | 2 | `56158ea3a33131c3` | 9783,66 / 13,18 / 20,07 | 11432,33 / 14,07 / 23,93 | 13,97 (251–310) | 14,93 (253–312) | 8,19 | 56,38 | 9,7–18,4 |
| mit SIMD | 1 | 3 | `56158ea3a33131c3` | 9749,91 / 12,99 / 19,32 | 11422,56 / 13,78 / 21,64 | 13,33 (336–395) | 14,07 (253–312) | 8,09 | 56,00 | 9,9–17,6 |
| mit SIMD | 2 | 1 | `56158ea3a33131c3` | 6976,18 / 8,80 / 12,52 | 8618,86 / 9,83 / 20,29 | 9,34 (251–310) | 10,32 (285–344) | 9,60 | 58,25 | 13,0–15,7 |
| mit SIMD | 2 | 2 | `56158ea3a33131c3` | 6940,74 / 8,40 / 15,86 | 8592,59 / 9,29 / 20,61 | 8,76 (236–295) | 9,78 (235–294) | 17,17 | 57,00 | 10,2–16,6 |
| mit SIMD | 2 | 3 | `56158ea3a33131c3` | 6867,88 / 8,42 / 11,59 | 8490,39 / 9,55 / 21,35 | 8,95 (251–310) | 9,97 (283–342) | 9,54 | 58,31 | 10,5–13,8 |
| mit SIMD | 4 | 1 | `56158ea3a33131c3` | 5489,94 / 6,17 / 8,49 | 7060,82 / 7,35 / 20,34 | 6,51 (251–310) | 7,45 (282–341) | 21,62 | 61,06 | 13,7–15,5 |
| mit SIMD | 4 | 2 | `56158ea3a33131c3` | 5432,64 / 6,30 / 8,70 | 6955,92 / 7,33 / 21,25 | 6,57 (253–312) | 7,48 (253–312) | 14,00 | 61,19 | 9,9–10,9 |
| mit SIMD | 4 | 3 | `56158ea3a33131c3` | 5784,86 / 6,36 / 8,84 | 7423,52 / 7,55 / 20,29 | 6,73 (295–354) | 7,68 (285–344) | 14,60 | 61,06 | 12,3–34,8 |
| mit SIMD | 6 | 1 | `56158ea3a33131c3` | 5015,35 / 5,65 / 7,50 | 6524,18 / 6,66 / 18,18 | 5,70 (293–352) | 6,56 (283–342) | 16,87 | 65,19 | 11,1–17,2 |
| mit SIMD | 6 | 2 | `56158ea3a33131c3` | 4931,24 / 5,59 / 7,87 | 6410,23 / 6,57 / 20,55 | 5,90 (282–341) | 6,79 (282–341) | 15,68 | 65,19 | 9,8–10,8 |
| mit SIMD | 6 | 3 | `56158ea3a33131c3` | 5037,84 / 5,70 / 16,09 | 6538,83 / 6,70 / 17,98 | 6,19 (339–398) | 6,64 (338–397) | 17,21 | 65,25 | 10,3–15,8 |
| mit SIMD | 8 | 1 | `56158ea3a33131c3` | 5135,31 / 5,72 / 8,04 | 6668,89 / 6,70 / 19,91 | 5,51 (339–398) | 6,19 (293–352) | 24,25 | 69,19 | 11,9–18,1 |
| mit SIMD | 8 | 2 | `56158ea3a33131c3` | 4764,51 / 5,30 / 6,76 | 6235,32 / 6,25 / 19,62 | 5,36 (293–352) | 6,18 (285–344) | 19,59 | 70,06 | 10,0–12,9 |
| mit SIMD | 8 | 3 | `56158ea3a33131c3` | 4673,62 / 5,20 / 6,60 | 6126,36 / 6,19 / 20,56 | 5,27 (293–352) | 6,15 (283–342) | 21,78 | 70,06 | 9,7–13,1 |

## Chrome · ohne Isolationskopfzeilen

| Bauart | Threads | Lauf | Prüfsumme | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Physik schlechteste 60 | Gesamt schlechteste 60 | Pool ms | MiB | Fremdlast % |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ohne SIMD | seriell | 1 | `dba8cf55d2eee0b0` | 10671,20 / 16,40 / 25,60 | 12423,60 / 16,90 / 27,10 | 18,32 (278–337) | 19,21 (278–337) | – | 44,69 | 10,3–12,3 |
| ohne SIMD | 2 | 1 | – | – | – | – | – | fehlgeschlagen | – | 10,3–10,3 |
| mit SIMD | seriell | 1 | `56158ea3a33131c3` | 9404,10 / 13,00 / 20,50 | 11029,50 / 13,80 / 20,70 | 14,05 (293–352) | 15,11 (285–344) | – | 53,88 | 10,3–14,1 |
| mit SIMD | 2 | 1 | – | – | – | – | – | fehlgeschlagen | – | 14,1–14,1 |

## Edge · COOP/COEP

| Bauart | Threads | Lauf | Prüfsumme | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Physik schlechteste 60 | Gesamt schlechteste 60 | Pool ms | MiB | Fremdlast % |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ohne SIMD | seriell | 1 | `dba8cf55d2eee0b0` | 10404,20 / 15,83 / 25,74 | 12131,70 / 16,46 / 26,49 | 17,55 (278–337) | 18,42 (278–337) | – | 44,69 | 10,1–18,3 |
| ohne SIMD | 1 | 1 | `dba8cf55d2eee0b0` | 11081,88 / 16,72 / 26,82 | 12890,22 / 17,26 / 27,70 | 19,33 (282–341) | 20,33 (282–341) | 11,48 | 44,62 | 10,5–18,7 |
| ohne SIMD | 2 | 1 | `dba8cf55d2eee0b0` | 8719,36 / 12,02 / 18,66 | 10515,92 / 12,66 / 26,53 | 13,53 (278–337) | 14,48 (277–336) | 10,52 | 46,69 | 13,7–18,7 |
| ohne SIMD | 4 | 1 | `dba8cf55d2eee0b0` | 7671,10 / 9,75 / 13,62 | 9403,59 / 10,55 / 28,08 | 10,25 (278–337) | 11,14 (278–337) | 14,44 | 52,94 | 14,1–15,5 |
| ohne SIMD | 6 | 1 | `dba8cf55d2eee0b0` | 7231,95 / 8,94 / 12,59 | 8862,02 / 9,95 / 23,23 | 9,66 (278–337) | 10,51 (278–337) | 18,32 | 54,75 | 11,3–15,3 |
| ohne SIMD | 8 | 1 | `dba8cf55d2eee0b0` | 7280,13 / 8,64 / 12,97 | 8926,30 / 9,69 / 28,66 | 9,03 (278–337) | 9,83 (277–336) | 21,79 | 58,81 | 10,7–15,9 |
| mit SIMD | seriell | 1 | `56158ea3a33131c3` | 9256,62 / 12,16 / 19,45 | 10913,77 / 13,22 / 20,70 | 13,07 (250–309) | 13,88 (250–309) | – | 53,88 | 10,1–15,8 |
| mit SIMD | 1 | 1 | `56158ea3a33131c3` | 9815,49 / 13,16 / 20,00 | 11483,61 / 13,88 / 21,41 | 13,97 (251–310) | 14,94 (230–289) | 9,54 | 56,00 | 10,3–13,0 |
| mit SIMD | 2 | 1 | `56158ea3a33131c3` | 6741,50 / 8,02 / 14,38 | 8355,52 / 8,97 / 19,30 | 8,78 (293–352) | 9,62 (293–352) | 11,80 | 58,19 | 9,7–16,2 |
| mit SIMD | 4 | 1 | `56158ea3a33131c3` | 5240,66 / 6,09 / 8,47 | 6709,34 / 7,07 / 18,92 | 6,34 (283–342) | 7,24 (283–342) | 15,80 | 61,06 | 10,0–12,3 |
| mit SIMD | 6 | 1 | `56158ea3a33131c3` | 4881,61 / 5,64 / 10,21 | 6309,30 / 6,62 / 18,55 | 5,91 (278–337) | 6,82 (282–341) | 20,75 | 66,44 | 10,8–11,7 |
| mit SIMD | 8 | 1 | `56158ea3a33131c3` | 4764,52 / 5,23 / 7,32 | 6218,82 / 6,22 / 18,93 | 5,32 (276–335) | 6,20 (275–334) | 25,66 | 69,19 | 10,5–14,3 |

## Edge · nur DIP

| Bauart | Threads | Lauf | Prüfsumme | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Physik schlechteste 60 | Gesamt schlechteste 60 | Pool ms | MiB | Fremdlast % |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ohne SIMD | seriell | 1 | `dba8cf55d2eee0b0` | 10712,16 / 16,40 / 24,13 | 12453,12 / 17,09 / 24,70 | 17,57 (279–338) | 18,44 (282–341) | – | 44,69 | 10,0–13,7 |
| ohne SIMD | 1 | 1 | `dba8cf55d2eee0b0` | 11119,65 / 16,41 / 33,56 | 12968,03 / 17,02 / 34,10 | 18,76 (278–337) | 19,65 (278–337) | 13,23 | 44,44 | 9,8–19,5 |
| ohne SIMD | 2 | 1 | `dba8cf55d2eee0b0` | 8744,39 / 12,08 / 18,55 | 10514,81 / 12,78 / 26,58 | 13,64 (278–337) | 14,60 (278–337) | 11,15 | 46,69 | 9,8–12,5 |
| ohne SIMD | 4 | 1 | `dba8cf55d2eee0b0` | 7445,60 / 9,82 / 15,02 | 9102,92 / 10,72 / 23,75 | 10,41 (278–337) | 11,27 (278–337) | 23,54 | 52,44 | 9,8–16,3 |
| ohne SIMD | 6 | 1 | `dba8cf55d2eee0b0` | 7226,86 / 9,00 / 12,73 | 8845,72 / 9,80 / 28,34 | 9,30 (278–337) | 10,12 (278–337) | 21,18 | 55,12 | 9,8–15,3 |
| ohne SIMD | 8 | 1 | `dba8cf55d2eee0b0` | 7187,62 / 8,82 / 12,11 | 8788,57 / 9,75 / 21,76 | 9,10 (278–337) | 9,89 (278–337) | 20,78 | 58,81 | 10,2–15,0 |
| mit SIMD | seriell | 1 | `56158ea3a33131c3` | 8950,59 / 11,98 / 19,50 | 10535,05 / 12,82 / 26,33 | 12,59 (326–385) | 13,18 (293–352) | – | 53,88 | 10,1–12,1 |
| mit SIMD | 1 | 1 | `56158ea3a33131c3` | 9839,03 / 13,05 / 23,93 | 11512,65 / 14,00 / 24,69 | 14,42 (251–310) | 15,39 (252–311) | 11,74 | 56,38 | 9,8–20,6 |
| mit SIMD | 2 | 1 | `56158ea3a33131c3` | 6626,86 / 8,16 / 11,56 | 8219,13 / 9,06 / 22,74 | 8,72 (293–352) | 9,69 (283–342) | 10,16 | 57,25 | 6,4–9,9 |
| mit SIMD | 4 | 1 | `56158ea3a33131c3` | 5180,45 / 5,97 / 7,95 | 6620,85 / 6,93 / 18,42 | 6,27 (293–352) | 7,12 (285–344) | 16,12 | 61,25 | 6,7–8,7 |
| mit SIMD | 6 | 1 | `56158ea3a33131c3` | 4837,86 / 5,43 / 8,09 | 6323,38 / 6,47 / 17,84 | 5,44 (294–353) | 6,27 (283–342) | 22,75 | 65,25 | 8,3–11,9 |
| mit SIMD | 8 | 1 | `56158ea3a33131c3` | 4539,35 / 5,04 / 6,51 | 5936,02 / 5,93 / 17,67 | 4,98 (293–352) | 5,77 (282–341) | 18,30 | 69,38 | 6,6–10,4 |

## Edge · ohne Isolationskopfzeilen

| Bauart | Threads | Lauf | Prüfsumme | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Physik schlechteste 60 | Gesamt schlechteste 60 | Pool ms | MiB | Fremdlast % |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ohne SIMD | seriell | 1 | `dba8cf55d2eee0b0` | 10301,70 / 15,60 / 25,00 | 12036,50 / 16,10 / 25,40 | 18,00 (278–337) | 18,86 (278–337) | – | 44,69 | 6,6–8,5 |
| ohne SIMD | 2 | 1 | – | – | – | – | – | fehlgeschlagen | – | 8,5–8,5 |
| mit SIMD | seriell | 1 | `56158ea3a33131c3` | 8840,80 / 12,20 / 18,20 | 10407,30 / 13,10 / 21,00 | 12,91 (251–310) | 13,83 (253–312) | – | 53,88 | 6,7–8,9 |
| mit SIMD | 2 | 1 | – | – | – | – | – | fehlgeschlagen | – | 7,5–7,5 |

## Vergleichswerte

- Nativ auf BenniPC beträgt die Physik-p95 10,2 ms seriell, 5,2 ms mit 4 Threads und 4,35 ms mit 6 Threads.
- Im Browser des Planers (4 Kerne, ohne SIMD) beträgt die Physik-p95 26–27 ms seriell und 19–20 ms mit 4 Threads. Die Prüfsumme ist `dba8cf55d2eee0b0`.
