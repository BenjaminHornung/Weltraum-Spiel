# E8 · Kern mit Threads

## Nachtrag 2 · Entfernung des 256er-Deckels

Basis `491501d1`. BenniPC, sichtbarer Chrome 158.0.8127.37, am
01.12.2026 von 16:48:25 bis 16:57:07 MEZ.
Netzbetrieb und gemeinsame Messsperre. Die Fremdlast stammt aus den
Windows-Systemzeiten abzüglich Leerlauf und CPU-Zeit des Messprozesses.

`physics.rs` entspricht nach der Entfernung des residenten Limits wieder
bytegenau dem Stand `aa1893ca`. Die vorhandenen Aufnahmegrenzen und die
Stoffe bleiben erhalten. Die zwei korrigierten Rapier-Schleifen bleiben
seriell. Rayon wird weiterhin innerhalb Rapier genutzt. Die beiden
Thread-WASM wurden neu gebaut. Die ausgelieferten seriellen Dateien und
die stabile serielle Referenz aus dem E8-Bau sind identisch zu den
jeweiligen Fassungen der vorherigen Messreihe.

### Prüfsummen

**PASS.** 0 Abweichungen in 372 Läufen.
Der frühere Deckel für residente Körper änderte die Kugelfall-Welt. Ohne ihn stimmen die Endhashes wieder überein.

| SIMD-Art | Bauart | Fälle | Kugelfall | Abweichungen | Ergebnis |
|---|---|---:|---|---:|---|
| scalar | seriell, ausgeliefert | 31 | `dba8cf55d2eee0b0` | 0 | PASS |
| scalar | seriell, Referenzbuild | 31 | `dba8cf55d2eee0b0` | 0 | PASS |
| scalar | 1 Threads | 31 | `dba8cf55d2eee0b0` | 0 | PASS |
| scalar | 2 Threads | 31 | `dba8cf55d2eee0b0` | 0 | PASS |
| scalar | 4 Threads | 31 | `dba8cf55d2eee0b0` | 0 | PASS |
| scalar | 6 Threads | 31 | `dba8cf55d2eee0b0` | 0 | PASS |
| simd | seriell, ausgeliefert | 31 | `56158ea3a33131c3` | 0 | PASS |
| simd | seriell, Referenzbuild | 31 | `56158ea3a33131c3` | 0 | PASS |
| simd | 1 Threads | 31 | `56158ea3a33131c3` | 0 | PASS |
| simd | 2 Threads | 31 | `56158ea3a33131c3` | 0 | PASS |
| simd | 4 Threads | 31 | `56158ea3a33131c3` | 0 | PASS |
| simd | 6 Threads | 31 | `56158ea3a33131c3` | 0 | PASS |
| Beide | Gesamt | 372 | – | 0 | **PASS** · Entfernung des 256er-Bestandsdeckels stellt die Parität wieder her |

### Zeitgrenzen im sichtbaren Chrome mit SIMD

**PASS Kugelfall bei 6 Threads.** Physik-p95-Median 11,73 → 5,34 ms, Rückgang 54,5 %. Schlechtestes gleitendes 60-Schritte-Mittel des gesamten Schritts 6,44 ms. Residente Spitze auf BenniPC 314 seriell und 314 mit 6 Threads.
**PASS Poolstart** mit höchstens 31,29 ms. **PASS Mehrspeicher** mit höchstens 14,12 MiB linearem WASM-Speicher.
Der Dachschnitt ist als Vergleichsfall protokolliert. Die Zeitwerte stammen aus dem Mess-Worker.

| Fall | Threads | Lauf | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Schlechteste 60 Gesamt (ms) | Fremdlast (%) |
|---|---:|---:|---:|---:|---:|---:|
| hall-spheres | 0 | 1 | 8735,28 / 11,89 / 17,63 | 10297,98 / 12,53 / 23,33 | 13,99 | 6,6–12,0 |
| hall-spheres | 0 | 2 | 8720,70 / 11,73 / 17,82 | 10256,51 / 12,62 / 18,65 | 13,63 | 6,7–8,4 |
| hall-spheres | 0 | 3 | 8825,41 / 11,61 / 20,44 | 10408,21 / 12,85 / 21,25 | 14,36 | 6,6–13,0 |
| hall-spheres | 2 | 1 | 6564,00 / 8,04 / 12,18 | 8164,34 / 9,29 / 20,35 | 9,77 | 6,6–14,3 |
| hall-spheres | 4 | 1 | 5184,23 / 6,14 / 10,13 | 6682,06 / 7,18 / 18,14 | 7,45 | 7,2–14,3 |
| hall-spheres | 6 | 1 | 4732,92 / 5,28 / 9,45 | 6184,81 / 6,21 / 17,79 | 6,35 | 6,6–8,7 |
| hall-spheres | 6 | 2 | 4755,41 / 5,34 / 9,31 | 6220,06 / 6,42 / 17,75 | 6,22 | 6,9–9,1 |
| hall-spheres | 6 | 3 | 4757,27 / 5,38 / 9,38 | 6212,40 / 6,29 / 19,79 | 6,44 | 7,1–10,5 |
| hall-roof-cuts | 0 | 1 | 85,31 / 0,52 / 7,20 | 2355,89 / 5,72 / 33,05 | 7,45 | 7,3–8,5 |
| hall-roof-cuts | 0 | 2 | 89,65 / 0,57 / 9,48 | 2442,50 / 5,62 / 32,92 | 8,01 | 7,0–12,1 |
| hall-roof-cuts | 0 | 3 | 87,85 / 0,52 / 7,62 | 2361,01 / 5,31 / 33,98 | 7,48 | 7,2–7,6 |
| hall-roof-cuts | 2 | 1 | 62,14 / 0,45 / 3,22 | 2246,28 / 4,71 / 30,60 | 7,45 | 7,3–8,1 |
| hall-roof-cuts | 4 | 1 | 54,86 / 0,38 / 2,77 | 2234,13 / 4,99 / 30,59 | 7,29 | 6,9–8,4 |
| hall-roof-cuts | 6 | 1 | 73,93 / 0,40 / 8,79 | 2364,16 / 5,16 / 35,67 | 8,14 | 7,3–8,1 |
| hall-roof-cuts | 6 | 2 | 70,96 / 0,42 / 8,06 | 2373,72 / 5,07 / 29,62 | 7,68 | 10,8–12,1 |
| hall-roof-cuts | 6 | 3 | 74,21 / 0,48 / 7,39 | 2364,43 / 5,70 / 32,86 | 8,40 | 7,2–9,6 |

### Haufen-800 im Produkt

**PASS** im normalen Einstieg der Vite-Vorschau nach 3600 Schritten mit SIMD. Beide Läufe verwenden die reguläre Aufnahmegrenze 800.

| Threads | Wache Spitze | Residente Spitze | Endhash |
|---:|---:|---:|---|
| 0 | 797 | 800 | `021396dd45e84792` |
| 6 | 797 | 800 | `021396dd45e84792` |

### Separate Stressprüfung

Je Bauart und Aufnahmegrenze ein Lauf pro Einstellung seriell, 2, 4 und 6 Threads. Die 480/800-Varianten verwenden separate Testartefakte. Rapier kann während des Schritts weitere Körper aufwecken.

| Laufzeit | Bauart | Aufnahmegrenze | Endhash | Wache Spitze | Ergebnis |
|---|---|---:|---|---:|---|
| Chrome | scalar | 480 | `0599c7ff7867b70d` | 491–491 | PASS |
| Chrome | scalar | 800 | `158c8f843ff477cf` | 822–822 | PASS |
| Chrome | simd | 480 | `aef058c5d93d4ddd` | 495–495 | PASS |
| Chrome | simd | 800 | `2b42bbd41739b2f3` | 810–810 | PASS |
| nativ | SIMD4 | 480 | `9dc3783c5d045197` | 504–504 | PASS |
| nativ | SIMD4 | 800 | `0c258a6e1b98544d` | 822–822 | PASS |
| nativ | SIMD8 | 480 | `54113ffb01776f72` | 502–502 | PASS |
| nativ | SIMD8 | 800 | `0d523598317fbe84` | 821–821 | PASS |

**NOT RUN Laptop.** Für diese Runde war kein Laptop verfügbar. Offen sind Startwahl, Eichzeit und der Kugelfall-Vergleich samt Endhashes.

Die Rohdaten des Nachtrags sind im [ZIP](ROHDATEN.zip) zusätzlich zur vorherigen Messreihe enthalten.

## Frühere Messreihe mit vorläufigem 256er-Deckel

Basis `aa1893ca`, BenniPC mit Ryzen 9 7950X3D (16 Kerne, 32 logische Prozessoren),
Windows 11 und sichtbarem Chrome 158.0.8127.37. Gemessen am 01.12.2026
von 15:30:50 bis 15:38:11 MEZ. Netzbetrieb, gemeinsame
2.3d-Messsperre und sequenzielle Läufe. Fremdlast aus Windows-Systemzeiten
abzüglich Leerlauf und CPU-Zeit des Chrome/Node-Prozessbaums.

## Bau und Startwahl

Vier Release-Builds mit wasm-bindgen 0.2.130. Seriell Rust 1.97.1, Threads
`nightly-2026-11-01` mit Build-std. Die vorhandenen ausgelieferten seriellen
WASM-Dateien behalten ihre Bytes und damit die SHA-Bindung alter Replays.
Die aus dem aktuellen Quellstand neu gebauten seriellen Fassungen stehen
zusätzlich in der Paritätsmatrix.

Der E8-Startpfad vergleicht dieselbe Bauart mit und ohne Pool. Mit 32 logischen
Kernen testet er 6 Threads. Im sichtbaren Produktpfad wählte der Eichlauf
6 Threads in 1082,62 ms. Der nächste
Aufruf meldete `cached`. Nach einer gültigen Änderung
der WASM-Bytes führte er den Vergleich in 1202,46 ms erneut aus.
Der unterbrochene Import der Thread-Fassung startete die serielle Fassung
mit Diagnosegrund `pool-failed`.
Vite-Entwicklung und Vorschau lieferten DIP. Die Vorschau servierte das
Thread-WASM als `application/wasm`.

## Rapier-Bewertung

In `solve.rs` schreibt jedes ursprüngliche Paket pro eigenem Körper
`activation.time_since_can_sleep` und bei dynamischen Körpern
`activation.sleep_prev_pose` sowie `forces.force` und `forces.torque`.
Es liest nur den eigenen Körper, die zugehörige Softbody-Geschwindigkeit
und die gemeinsamen unveränderlichen Inselmetadaten. Split-Kandidaten und
Schlafbeobachtungen werden paketlokal gesammelt. Der fachliche Zugriff
liest keinen starren Körper eines anderen Pakets.

In `substep.rs` schreibt jedes Paket `pos.position`, den Welt-Schwerpunkt,
die effektive inverse Masse und die Welt-Invers-Trägheit des eigenen Körpers
sowie `pos` seiner eigenen Collider. Für AABBs liest es die Geometrie, Relativpose
und Bewegungsdaten dieser Collider und ihres selben Elternkörpers.
AABB- und Quarantäne-Einträge sind paketlokal. Es liest keinen fremden Körper.
Die exklusiven Referenzen auf die jeweils gesamten Körper- und Collider-Sets
überlappten dennoch. Beide Durchläufe verwenden jetzt die vorhandene serielle
Traversierung. Die übrigen Rapier-Stufen und die Kontaktpaar-Schwelle bleiben
unverändert. [Vendor-Patch](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/22d770879c4b47b4f32e1d403e26d367fc6b7150/engine/hestia-core/vendor/rapier-r03-awake-chunks.patch)

**PASS für den 2-%-Vergleich der seriellen Durchläufe.** Der Physik-p95-Median bei 6 Threads liegt bei 5,48 ms nach dem Patch und 5,59 ms zuvor (-1,9 % Änderung). Die Vergleichsläufe nutzen den Kugelfall ohne den residenten Produktdeckel und ergeben denselben Endhash. Die Reihen wurden auf demselben Rechner in getrennten Messfenstern erfasst.

Die regulären Thread-Builds begrenzen die gesamte Anzahl residenter
dynamischer Körper einschließlich Schläfern konservativ auf 256. So können
auch Insel-Wake-ups die Grenze nicht übersteigen. Das Test-Feature für die
Aufnahmegrenzen 480 und 800 erzeugt getrennte Artefakte außerhalb von
`public`. Schaden, Zusammenhang und Freigabe bleiben seriell.

Der Haufen-800-Kontrollfall erreichte in beiden regulären Thread-Builds
256 residente Körper. Die wachen Spitzen waren
253 ohne SIMD und 252 mit SIMD.
Beide regulären Builds lehnten das Setzen der Aufnahmegrenze 480 ab.
Der 256er-Deckel bleibt auf Entscheidung des Auftraggebers im Produkt.

### Prüfsummen der gekappten Messreihe

**FAIL** für die Parität je SIMD-Art.
Pro Bauart wurden die vier 3.2-Basisreplays, die 26 archivierten Befehlsfolgen
und der Kugelfall geprüft. Die Archivbefehle wurden auf der aktuellen
Weltversion ausgeführt. Die SHA-Prüfung bestehender Replay-Dateien bleibt erhalten.
Neue Aufzeichnungen schreiben die SIMD-Art, den WASM-SHA-256 und die
tatsächliche Threadzahl. Nur WASM-SHA und SIMD identifizieren die Wiedergabe.

| SIMD-Art | Läufe je Korpus | Kugelfall-Hash | Abweichungen |
|---|---:|---|---:|
| scalar | 6 × 31 | `dba8cf55d2eee0b0` | 4 |
| simd | 6 × 31 | `56158ea3a33131c3` | 4 |

| Bauart | Variante | Replay | Referenz | Beobachtet |
|---|---|---|---|---|
| scalar | 1 | hall-spheres | `dba8cf55d2eee0b0` | `385eb05330f85c91` |
| scalar | 2 | hall-spheres | `dba8cf55d2eee0b0` | `385eb05330f85c91` |
| scalar | 4 | hall-spheres | `dba8cf55d2eee0b0` | `385eb05330f85c91` |
| scalar | 6 | hall-spheres | `dba8cf55d2eee0b0` | `385eb05330f85c91` |
| simd | 1 | hall-spheres | `56158ea3a33131c3` | `f6ea56bb9adea124` |
| simd | 2 | hall-spheres | `56158ea3a33131c3` | `f6ea56bb9adea124` |
| simd | 4 | hall-spheres | `56158ea3a33131c3` | `f6ea56bb9adea124` |
| simd | 6 | hall-spheres | `56158ea3a33131c3` | `f6ea56bb9adea124` |

## Kugelfall mit mehr als 256 wachen Körpern

Die Testgrenze 480 bzw. 800 steuert die Aufnahme. Wake-ups können die gemessene Zahl in den isolierten Test-Builds darüber anheben. Alle 40 Wiederholungen einer Tabellenzeile verteilen sich zu je zehn auf seriell sowie 2, 4 und 6 Threads. Native Rapier-Varianten verwenden die vorhandenen 4 bzw. 8 SIMD-Lanes. Einen nativen Scalar-Schalter analog zu `-simd128` bietet die mitgeführte Rapier-Version nicht.

| Laufzeit | Bauart | Aufnahmegrenze | Läufe | Wache Spitzen | Endhash(es) | Gate |
|---|---|---:|---:|---:|---|---|
| Chrome | scalar | 480 | 40 | 491–491 | 0599c7ff7867b70d | PASS |
| Chrome | scalar | 800 | 40 | 822–822 | 158c8f843ff477cf | PASS |
| Chrome | simd | 480 | 40 | 495–495 | aef058c5d93d4ddd | PASS |
| Chrome | simd | 800 | 40 | 810–810 | 2b42bbd41739b2f3 | PASS |
| nativ | SIMD4 | 480 | 40 | 504–504 | 9dc3783c5d045197 | PASS |
| nativ | SIMD4 | 800 | 40 | 822–822 | 0c258a6e1b98544d | PASS |
| nativ | SIMD8 | 480 | 40 | 502–502 | 54113ffb01776f72 | PASS |
| nativ | SIMD8 | 800 | 40 | 821–821 | 0d523598317fbe84 | PASS |

## Zeitgrenzen im sichtbaren Chrome

Die Physik lief im Mess-Worker. Das Fenster war sichtbar und der Messlauf nutzte die Kernzeiten `physicsStepMs` und `totalMs` ohne Rendering im Messfenster. Die Produktprüfung oben nutzte den normalen Einstieg. Kugelfolge und Dachschnitte bilden die 1800 bzw. 600 Schritte aus dem Probe-Modus nach. Halle, Turm und Haus verwenden die festen 3.2-Wiedergaben.

p95 ist der Rang `ceil(0,95 × n)`. Verglichen wird der Median der drei Lauf-p95. Für die leichten Fälle werden p95 und Summe des Gesamtschritts auf Mehrzeit geprüft. Die 8-ms-Grenze muss bei jedem der drei Thread-Läufe halten.

| Fall | Physik-p95 seriell → 6 Threads | p95 Physik Rückgang | Gesamt-p95 Mehrzeit | Gesamtsumme Mehrzeit | Schlechteste 60 bei 6 Threads | Gate |
|---|---:|---:|---:|---:|---:|---|
| hall-spheres | 12,02 → 5,34 ms | 55,5 % | -50,6 % | -45,5 % | 6,69 ms | PASS |
| 3.2-1-halle | 0,12 → 0,04 ms | 64,0 % | -24,7 % | -18,9 % | 3,41 ms | PASS |
| 3.2-2-turm | 0,18 → 0,11 ms | 40,5 % | -38,2 % | -36,1 % | 0,80 ms | PASS |
| 3.2-3-haus | 1,85 → 1,02 ms | 44,9 % | -41,3 % | -28,3 % | 4,25 ms | PASS |
| hall-roof-cuts | 0,55 → 0,44 ms | 20,7 % | -3,9 % | 0,3 % | 8,06 ms | protokolliert |

- **PASS Poolstart.** Maximum 36,25 ms in der Zeitreihe.
- **PASS Mehrspeicher.** Maximum 14,50 MiB für den linearen WASM-Speicher am Ende der gepaarten Läufe.
- **PASS Eichlauf.** Maximum 1202,46 ms im Produktpfad.
- **NOT RUN Laptop.** Das Gerät war für diese Serie nicht verfügbar.

## Einzelläufe

| Fall | Threads | Lauf | Endhash | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Schlechteste 60 Gesamt (ms) | Pool (ms) | Speicher (MiB) | Fremdlast (%) |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|
| hall-spheres | 0 | 1 | `56158ea3a33131c3` | 8656,63 / 11,64 / 17,78 | 10190,33 / 12,52 / 20,17 | 13,19 (242–301) | – | 54,06 | 6,7–10,4 |
| hall-spheres | 0 | 2 | `56158ea3a33131c3` | 8754,46 / 12,02 / 18,79 | 10323,46 / 12,72 / 21,53 | 13,48 (242–301) | – | 54,06 | 7,0–14,8 |
| hall-spheres | 0 | 3 | `56158ea3a33131c3` | 9074,20 / 12,28 / 21,17 | 10661,71 / 13,09 / 21,52 | 14,76 (285–344) | – | 54,06 | 7,3–14,3 |
| hall-spheres | 6 | 1 | `f6ea56bb9adea124` | 4188,96 / 5,30 / 10,21 | 5625,93 / 6,24 / 22,05 | 6,29 (285–344) | 28,44 | 56,88 | 7,0–8,9 |
| hall-spheres | 6 | 2 | `f6ea56bb9adea124` | 4193,30 / 5,34 / 10,07 | 5629,88 / 6,28 / 15,60 | 6,43 (285–344) | 21,84 | 56,81 | 6,6–9,4 |
| hall-spheres | 6 | 3 | `f6ea56bb9adea124` | 4199,55 / 5,49 / 9,65 | 5631,57 / 6,39 / 17,05 | 6,69 (282–341) | 18,66 | 56,31 | 6,9–11,9 |
| 3.2-1-halle | 0 | 1 | `5c7f82fcc2a79077` | 53,25 / 0,12 / 8,84 | 399,81 / 1,92 / 17,59 | 3,52 (158–217) | – | 15,56 | 8,9–8,9 |
| 3.2-1-halle | 0 | 2 | `5c7f82fcc2a79077` | 57,89 / 0,13 / 10,27 | 396,40 / 1,92 / 17,69 | 3,51 (159–218) | – | 15,56 | 9,4–9,4 |
| 3.2-1-halle | 0 | 3 | `5c7f82fcc2a79077` | 51,58 / 0,11 / 8,23 | 371,22 / 1,89 / 17,72 | 3,52 (158–217) | – | 15,56 | 7,8–7,8 |
| 3.2-1-halle | 6 | 1 | `5c7f82fcc2a79077` | 26,41 / 0,04 / 2,85 | 314,58 / 1,45 / 14,91 | 3,36 (159–218) | 31,59 | 28,00 | 8,9–8,9 |
| 3.2-1-halle | 6 | 2 | `5c7f82fcc2a79077` | 29,11 / 0,04 / 2,43 | 322,35 / 1,61 / 16,43 | 3,41 (159–218) | 36,25 | 27,88 | 8,3–9,4 |
| 3.2-1-halle | 6 | 3 | `5c7f82fcc2a79077` | 27,06 / 0,05 / 2,77 | 321,36 / 1,45 / 17,21 | 3,39 (158–217) | 28,19 | 27,88 | 7,8–7,8 |
| 3.2-2-turm | 0 | 1 | `fecc8aaccf411003` | 64,04 / 0,19 / 10,09 | 191,32 / 0,27 / 14,52 | 1,08 (120–179) | – | 8,44 | 7,8–8,9 |
| 3.2-2-turm | 0 | 2 | `fecc8aaccf411003` | 60,56 / 0,17 / 7,89 | 197,46 / 0,27 / 15,32 | 1,10 (122–181) | – | 8,44 | 8,3–8,3 |
| 3.2-2-turm | 0 | 3 | `fecc8aaccf411003` | 54,10 / 0,18 / 7,73 | 176,56 / 0,30 / 12,30 | 1,05 (120–179) | – | 8,44 | 7,8–7,8 |
| 3.2-2-turm | 6 | 1 | `fecc8aaccf411003` | 26,78 / 0,11 / 3,23 | 122,21 / 0,18 / 10,79 | 0,79 (182–241) | 28,43 | 20,56 | 7,8–7,8 |
| 3.2-2-turm | 6 | 2 | `fecc8aaccf411003` | 26,41 / 0,11 / 2,93 | 122,91 / 0,16 / 11,13 | 0,80 (182–241) | 23,07 | 20,56 | 8,3–8,3 |
| 3.2-2-turm | 6 | 3 | `fecc8aaccf411003` | 26,76 / 0,11 / 2,95 | 120,29 / 0,17 / 10,30 | 0,78 (182–241) | 19,95 | 20,56 | 7,1–7,8 |
| 3.2-3-haus | 0 | 1 | `4d5529fd9ff0a757` | 875,99 / 1,89 / 11,46 | 1314,68 / 2,48 / 15,67 | 4,15 (428–487) | – | 13,00 | 7,8–9,4 |
| 3.2-3-haus | 0 | 2 | `4d5529fd9ff0a757` | 863,30 / 1,85 / 11,16 | 1310,58 / 2,16 / 15,75 | 4,11 (428–487) | – | 13,00 | 6,8–8,3 |
| 3.2-3-haus | 0 | 3 | `4d5529fd9ff0a757` | 864,38 / 1,80 / 10,14 | 1310,81 / 2,19 / 14,39 | 4,27 (436–495) | – | 13,00 | 7,1–8,8 |
| 3.2-3-haus | 6 | 1 | `4d5529fd9ff0a757` | 532,06 / 1,01 / 3,14 | 939,49 / 1,27 / 9,98 | 4,05 (428–487) | 19,19 | 25,06 | 7,0–9,4 |
| 3.2-3-haus | 6 | 2 | `4d5529fd9ff0a757` | 542,45 / 1,03 / 2,71 | 961,94 / 1,29 / 11,90 | 4,25 (428–487) | 19,53 | 25,12 | 6,8–9,3 |
| 3.2-3-haus | 6 | 3 | `4d5529fd9ff0a757` | 529,15 / 1,02 / 2,68 | 935,95 / 1,32 / 10,14 | 3,98 (428–487) | 23,26 | 25,12 | 8,8–8,8 |
| hall-roof-cuts | 0 | 1 | `fb0b02ecb54bbf49` | 87,29 / 0,55 / 8,05 | 2393,20 / 5,98 / 34,62 | 7,77 (531–590) | – | 27,44 | 6,8–7,0 |
| hall-roof-cuts | 0 | 2 | `fb0b02ecb54bbf49` | 83,32 / 0,52 / 6,85 | 2340,38 / 5,33 / 33,80 | 7,62 (530–589) | – | 27,44 | 6,8–9,3 |
| hall-roof-cuts | 0 | 3 | `fb0b02ecb54bbf49` | 92,06 / 0,61 / 7,63 | 2418,63 / 5,71 / 31,15 | 7,64 (521–580) | – | 27,44 | 6,9–8,8 |
| hall-roof-cuts | 6 | 1 | `fb0b02ecb54bbf49` | 73,32 / 0,43 / 7,27 | 2404,14 / 5,73 / 38,07 | 7,89 (531–590) | 17,86 | 41,94 | 6,8–14,8 |
| hall-roof-cuts | 6 | 2 | `fb0b02ecb54bbf49` | 73,69 / 0,46 / 7,30 | 2399,29 / 5,49 / 33,98 | 8,06 (530–589) | 20,82 | 39,62 | 7,7–8,4 |
| hall-roof-cuts | 6 | 3 | `fb0b02ecb54bbf49` | 72,86 / 0,44 / 7,89 | 2310,14 / 5,34 / 29,11 | 7,31 (531–590) | 20,76 | 39,56 | 6,9–8,5 |

## Wiederholen

Windows-Chrome über `threads-host.py <Ausgabeordner>`. Für die beiden separaten WASM-Stressartefakte jeweils `build.ps1 -Mode wasm-threaded-scalar -StressTest` bzw. `build.ps1 -Mode wasm-threaded-simd -StressTest` und dann `threads-host.py <Ausgabeordner> stress` verwenden. Der Modus `patch-perf` wiederholt ausschließlich den Vergleichsfall für die Rapier-Korrektur.

Für die nativen Kontrollartefakte `cargo build --locked --release --bin sprengplatz` verwenden. Threads aktivieren `--features threads,threads-stress-test`. Für SIMD8 zusätzlich `rapier3d/simd8` und `RUSTFLAGS=-C target-feature=+avx2,+fma`. Den Runner `threads-native-stress.py` mit dem Verzeichnis der vier separat benannten EXEs und einem Ausgabeordner starten.

Das Rohdaten-ZIP umfasst 525,010 Byte und enthält vollständige Zeitschrittwerte, die Replay-Hashmatrix und die Hoststichproben. [ROHDATEN.zip](ROHDATEN.zip)
