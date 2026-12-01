<!-- Messbericht eines lokalen Agenten auf dem Tischrechner des Eigentümers (Ryzen 9 7950X3D), am 01.12.2026 als Text übergeben und hier unverändert abgelegt. Die Rohdaten liegen lokal beim Eigentümer. Bewertung des Planers: STAND.md, Abschnitt 6, „Threads im Kern". -->

# Rapier-Parallelisierung im nativen Sprengplatz

Basis ist `origin/feature/hestia-engine-v2-phase-2-3d` bei
`d9a4b2dcd55a620f79827aba9d4d45d284b58749`. Messzeit auf BenniPC
`2026-12-01T13:05:14` bis `2026-12-01T13:12:55` MEZ. Windows 11 26H2, AMD Ryzen 9 7950X3D,
16 Kerne und 32 logische Prozessoren, Energieprofil „Balanced“. Die Messung lief
am Netz unter der 2.3d-Messsperre. Die sechs A-Läufe und die 42 B-Läufe wurden in getrennten Serien erfasst. Pro Runde liefen beide Fälle je Konfiguration nacheinander.

## Aufbau und Auswertung

- Rust 1.97.1, Ziel `x86_64-pc-windows-msvc`, natives Release-Profil. A wurde mit
  `cargo build --release --bin sprengplatz --locked --offline --target-dir <target>`
  gebaut. B wurde mit `cargo build --release --bin sprengplatz --locked --offline --target-dir <target>` gebaut. Der einzige manuelle Unterschied ist `features = ["parallel"]` für die vorhandene Rapier-Pfadabhängigkeit. Cargo ergänzte für Rayon 1.12.0, Rayon-Core 1.13.0 und drei Crossbeam-Abhängigkeiten temporär den Lockfile. Beide Cargo-Dateien wurden aus den gesicherten Originalbytes wiederhergestellt.
- A hat SHA-256 `3e27164065dcb4132a002e6266fa8c3e7ddfee1d4b681afd875fb5fed8f8dae1`.
- B hat SHA-256 `ad8ba9a8de118abd077fde66f422b798eba9676e089bddc520ffa06aa491acae`.
- Pro Fall und Konfiguration drei Prozesse mit `sprengplatz <Fall> probe`.
  `RAYON_NUM_THREADS` war für A ungesetzt. Jeder Probe-Lauf startet den Eingriff in
  Schritt 1 und läuft ohne 60-Hz-Wartezeiten. Die frühere 2.3d-Zeitabnahme nutzte
  einen 60-Schritte-Vorlauf und taktete mit 60 Hz. Die Schrittzahlen hier sind 1800
  für `hall-spheres` und 600 für `hall-roof-cuts`.
- p95 verwendet den Rang `ceil(0,95 × n)`. Gezählt wurden Schritte strikt
  über 16,7 bzw. 25 ms. Die schlechteste Sekunde ist das höchste Mittel aller
  gleitenden Fenster mit 60 Schritten. Der Schrittbereich steht in Klammern.
  Zeiten stehen in ms. Für die Threadstufen gilt der Median der drei Physik-p95.
  Der Zugewinn ist `(p95_alt − p95_neu) / p95_alt` je benachbarter getesteter Stufe.
- Die Windows-API bestätigte Netzbetrieb vor, während und nach den Läufen.
  Der CIM-Sampler aus 2.3d war hier nicht zugänglich. Die Fremdlast stammt aus
  `GetSystemTimes` abzüglich Leerlauf und CPU-Zeit des Messprozesses aus
  `GetProcessTimes`. Die Tabelle zeigt das Minimum und Maximum aller Stichproben
  vor, während und nach dem jeweiligen Lauf in Prozent der gesamten CPU-Kapazität.
- Die unveränderte Standardausgabe je Lauf liegt lokal als JSON unter
  `Hestia-Rapier-Threads-Rohdaten-20261201/json/`, neben dem Worktree. Die Namen folgen
  `<Fall>-<A oder B-NN>-<Wiederholung>.json`. Die Messbedingungen je Lauf liegen
  mit gleichem Dateinamen unter `host/`.

## Auswertung

**Ja, für `hall-spheres`.** Alle 24 A- und B-Läufe haben `63ce09bc25ee1e4d`.

Der Median der Physik-p95 in A beträgt 10,17 ms. Der Zugewinn fällt erstmals beim Schritt von 6 auf 8 Threads unter 10 % (3,1 %). Für B ergeben sich folgende Physik-p95-Mediane in ms (1 T 10,19, 2 T 6,82, 4 T 5,17, 6 T 4,35, 8 T 4,21, 12 T 4,28, 16 T 4,54). Die Zugewinne je Stufe sind 1→2 33,1 %, 2→4 24,2 %, 4→6 16,0 %, 6→8 3,1 %, 8→12 -1,5 %, 12→16 -6,2 %. Der kleinste B-Median liegt bei 8 Threads und ist 58,6 % niedriger als A.

**Ja, für `hall-roof-cuts`.** Alle 24 A- und B-Läufe haben `59a82b3cb9377bf7`.

Der Median der Physik-p95 in A beträgt 0,81 ms. Der Zugewinn fällt erstmals beim Schritt von 4 auf 6 Threads unter 10 % (7,6 %). Für B ergeben sich folgende Physik-p95-Mediane in ms (1 T 0,91, 2 T 0,61, 4 T 0,51, 6 T 0,47, 8 T 0,51, 12 T 0,54, 16 T 0,52). Die Zugewinne je Stufe sind 1→2 32,9 %, 2→4 16,9 %, 4→6 7,6 %, 6→8 -8,2 %, 8→12 -6,5 %, 12→16 3,7 %. Der kleinste B-Median liegt bei 6 Threads und ist 42,0 % niedriger als A. Bei dieser Threadzahl sinkt der Median der p95 für den ganzen Schritt von 4,69 auf 4,58 ms (2,4 %).

## BenniPC · `hall-spheres`

| Lauf | stateHash | Gesamt Σ / p95 / max | Gesamt >16,7 / >25 | Gesamt schlechteste 60 | Physik Σ / p95 / max | Physik >16,7 / >25 | Physik schlechteste 60 | Fremdlast % |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| A-1 | `63ce09bc25ee1e4d` | 7300,77 / 11,80 / 23,57 | 1 / 0 | 11,72 (317–376) | 6351,52 / 11,20 / 16,07 | 0 / 0 | 11,12 (348–407) | 11,2–27,4 |
| A-2 | `63ce09bc25ee1e4d` | 6925,90 / 10,56 / 22,23 | 1 / 0 | 10,83 (273–332) | 5994,16 / 9,94 / 16,31 | 0 / 0 | 10,15 (273–332) | 10,6–15,9 |
| A-3 | `63ce09bc25ee1e4d` | 7106,90 / 10,72 / 24,72 | 2 / 0 | 11,13 (248–307) | 6132,63 / 10,17 / 14,60 | 0 / 0 | 10,59 (248–307) | 15,0–23,1 |
| B-01-1 | `63ce09bc25ee1e4d` | 6621,56 / 10,48 / 23,73 | 1 / 0 | 11,03 (278–337) | 5780,64 / 9,97 / 13,47 | 0 / 0 | 10,36 (278–337) | 10,2–15,6 |
| B-01-2 | `63ce09bc25ee1e4d` | 6765,47 / 10,77 / 21,33 | 1 / 0 | 11,00 (274–333) | 5897,39 / 10,19 / 14,09 | 0 / 0 | 10,37 (248–307) | 10,5–12,8 |
| B-01-3 | `63ce09bc25ee1e4d` | 7049,17 / 10,75 / 21,22 | 1 / 0 | 11,17 (278–337) | 6149,95 / 10,29 / 14,56 | 0 / 0 | 10,43 (278–337) | 12,8–21,0 |
| B-02-1 | `63ce09bc25ee1e4d` | 5003,97 / 7,45 / 20,63 | 1 / 0 | 7,68 (246–305) | 4157,91 / 6,81 / 10,54 | 0 / 0 | 7,15 (247–306) | 10,2–19,2 |
| B-02-2 | `63ce09bc25ee1e4d` | 5217,19 / 7,48 / 19,79 | 1 / 0 | 7,80 (263–322) | 4322,70 / 6,82 / 10,20 | 0 / 0 | 7,13 (263–322) | 11,1–20,2 |
| B-02-3 | `63ce09bc25ee1e4d` | 5205,60 / 7,46 / 21,44 | 1 / 0 | 8,06 (278–337) | 4301,95 / 6,82 / 9,32 | 0 / 0 | 7,28 (273–332) | 13,7–16,1 |
| B-04-1 | `63ce09bc25ee1e4d` | 5082,24 / 6,28 / 34,10 | 4 / 2 | 7,70 (278–337) | 4135,22 / 5,67 / 33,70 | 2 / 2 | 6,90 (278–337) | 21,8–56,0 |
| B-04-2 | `63ce09bc25ee1e4d` | 4256,12 / 5,41 / 21,86 | 1 / 0 | 5,75 (278–337) | 3410,57 / 4,87 / 7,43 | 0 / 0 | 5,09 (278–337) | 10,5–14,6 |
| B-04-3 | `63ce09bc25ee1e4d` | 4378,44 / 5,76 / 21,97 | 1 / 0 | 6,25 (279–338) | 3510,87 / 5,17 / 7,55 | 0 / 0 | 5,53 (279–338) | 13,5–16,2 |
| B-06-1 | `63ce09bc25ee1e4d` | 3935,08 / 4,87 / 19,46 | 1 / 0 | 5,10 (278–337) | 3122,11 / 4,31 / 5,91 | 0 / 0 | 4,42 (278–337) | 11,4–12,1 |
| B-06-2 | `63ce09bc25ee1e4d` | 3928,60 / 4,86 / 19,31 | 1 / 0 | 5,21 (278–337) | 3121,55 / 4,35 / 6,23 | 0 / 0 | 4,55 (278–337) | 10,5–13,9 |
| B-06-3 | `63ce09bc25ee1e4d` | 4130,72 / 5,26 / 19,63 | 1 / 0 | 5,74 (278–337) | 3271,60 / 4,56 / 6,97 | 0 / 0 | 5,02 (278–337) | 17,5–20,4 |
| B-08-1 | `63ce09bc25ee1e4d` | 3940,27 / 4,77 / 19,98 | 1 / 0 | 5,37 (279–338) | 3138,74 / 4,21 / 6,72 | 0 / 0 | 4,68 (283–342) | 10,2–17,2 |
| B-08-2 | `63ce09bc25ee1e4d` | 3973,91 / 4,95 / 19,76 | 1 / 0 | 5,03 (279–338) | 3153,18 / 4,35 / 6,02 | 0 / 0 | 4,39 (278–337) | 13,8–20,3 |
| B-08-3 | `63ce09bc25ee1e4d` | 3876,69 / 4,65 / 19,50 | 1 / 0 | 4,92 (278–337) | 3061,62 / 4,03 / 6,13 | 0 / 0 | 4,29 (278–337) | 13,0–15,4 |
| B-12-1 | `63ce09bc25ee1e4d` | 3974,51 / 4,75 / 19,32 | 1 / 0 | 5,04 (285–344) | 3160,24 / 4,13 / 6,60 | 0 / 0 | 4,40 (286–345) | 10,9–13,3 |
| B-12-2 | `63ce09bc25ee1e4d` | 4287,22 / 4,92 / 19,20 | 1 / 0 | 5,11 (278–337) | 3434,69 / 4,31 / 6,30 | 0 / 0 | 4,43 (278–337) | 13,3–17,9 |
| B-12-3 | `63ce09bc25ee1e4d` | 4102,71 / 4,84 / 18,76 | 1 / 0 | 4,99 (297–356) | 3291,41 / 4,28 / 6,35 | 0 / 0 | 4,35 (285–344) | 7,8–16,0 |
| B-16-1 | `63ce09bc25ee1e4d` | 4462,86 / 5,16 / 27,94 | 1 / 1 | 5,46 (279–338) | 3608,76 / 4,56 / 7,21 | 0 / 0 | 4,76 (279–338) | 10,6–14,1 |
| B-16-2 | `63ce09bc25ee1e4d` | 4504,26 / 5,10 / 19,54 | 1 / 0 | 5,46 (279–338) | 3654,45 / 4,54 / 6,83 | 0 / 0 | 4,77 (279–338) | 13,6–15,0 |
| B-16-3 | `63ce09bc25ee1e4d` | 4350,93 / 4,95 / 23,99 | 1 / 0 | 5,31 (279–338) | 3515,89 / 4,39 / 6,52 | 0 / 0 | 4,64 (279–338) | 5,6–10,7 |

## BenniPC · `hall-roof-cuts`

| Lauf | stateHash | Gesamt Σ / p95 / max | Gesamt >16,7 / >25 | Gesamt schlechteste 60 | Physik Σ / p95 / max | Physik >16,7 / >25 | Physik schlechteste 60 | Fremdlast % |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| A-1 | `59a82b3cb9377bf7` | 1874,74 / 4,69 / 46,90 | 16 / 15 | 9,19 (540–599) | 123,25 / 0,81 / 6,16 | 0 / 0 | 1,06 (541–600) | 10,9–15,4 |
| A-2 | `59a82b3cb9377bf7` | 1921,84 / 4,64 / 50,49 | 16 / 14 | 9,10 (523–582) | 125,48 / 0,79 / 6,39 | 0 / 0 | 1,08 (541–600) | 13,0–15,6 |
| A-3 | `59a82b3cb9377bf7` | 1944,06 / 4,88 / 46,26 | 16 / 15 | 9,61 (540–599) | 126,56 / 0,85 / 5,89 | 0 / 0 | 1,09 (541–600) | 15,2–19,8 |
| B-01-1 | `59a82b3cb9377bf7` | 1938,76 / 4,87 / 51,89 | 16 / 14 | 8,94 (523–582) | 130,15 / 0,89 / 5,78 | 0 / 0 | 1,02 (541–600) | 10,3–16,4 |
| B-01-2 | `59a82b3cb9377bf7` | 1893,91 / 5,37 / 50,66 | 16 / 15 | 9,21 (540–599) | 140,01 / 0,91 / 7,69 | 0 / 0 | 1,27 (541–600) | 13,9–15,7 |
| B-01-3 | `59a82b3cb9377bf7` | 1999,33 / 5,07 / 43,43 | 16 / 15 | 9,75 (540–599) | 149,57 / 0,92 / 6,41 | 0 / 0 | 1,28 (541–600) | 14,6–21,8 |
| B-02-1 | `59a82b3cb9377bf7` | 1865,93 / 4,79 / 45,35 | 16 / 14 | 8,62 (523–582) | 98,27 / 0,56 / 4,08 | 0 / 0 | 0,75 (541–600) | 11,6–21,7 |
| B-02-2 | `59a82b3cb9377bf7` | 1894,25 / 4,73 / 45,27 | 16 / 14 | 8,93 (540–599) | 104,74 / 0,74 / 3,61 | 0 / 0 | 0,85 (541–600) | 10,4–12,6 |
| B-02-3 | `59a82b3cb9377bf7` | 1943,85 / 5,19 / 50,37 | 16 / 14 | 9,49 (523–582) | 107,87 / 0,61 / 4,44 | 0 / 0 | 0,91 (541–600) | 14,3–19,3 |
| B-04-1 | `59a82b3cb9377bf7` | 1895,81 / 4,60 / 45,04 | 16 / 14 | 9,42 (523–582) | 93,51 / 0,56 / 3,70 | 0 / 0 | 0,74 (541–600) | 16,4–54,2 |
| B-04-2 | `59a82b3cb9377bf7` | 1861,41 / 4,67 / 45,91 | 16 / 14 | 8,96 (523–582) | 91,01 / 0,51 / 3,33 | 0 / 0 | 0,73 (541–600) | 10,2–11,8 |
| B-04-3 | `59a82b3cb9377bf7` | 1887,70 / 4,55 / 45,69 | 16 / 14 | 9,00 (523–582) | 93,76 / 0,49 / 3,35 | 0 / 0 | 0,77 (541–600) | 14,6–14,9 |
| B-06-1 | `59a82b3cb9377bf7` | 1949,92 / 4,58 / 44,45 | 16 / 16 | 9,44 (523–582) | 98,56 / 0,55 / 3,41 | 0 / 0 | 0,79 (541–600) | 10,2–19,4 |
| B-06-2 | `59a82b3cb9377bf7` | 1809,26 / 4,07 / 42,26 | 16 / 14 | 8,26 (523–582) | 83,28 / 0,43 / 3,10 | 0 / 0 | 0,67 (541–600) | 10,7–16,4 |
| B-06-3 | `59a82b3cb9377bf7` | 1889,34 / 4,68 / 48,60 | 16 / 16 | 9,71 (523–582) | 91,18 / 0,47 / 3,23 | 0 / 0 | 0,75 (541–600) | 14,3–16,8 |
| B-08-1 | `59a82b3cb9377bf7` | 1906,93 / 4,86 / 45,81 | 16 / 15 | 9,26 (540–599) | 101,23 / 0,48 / 5,57 | 0 / 0 | 0,86 (541–600) | 10,3–13,4 |
| B-08-2 | `59a82b3cb9377bf7` | 1941,51 / 4,80 / 46,47 | 16 / 13 | 9,11 (523–582) | 93,85 / 0,52 / 3,46 | 0 / 0 | 0,74 (541–600) | 14,1–15,3 |
| B-08-3 | `59a82b3cb9377bf7` | 1898,42 / 4,70 / 55,86 | 16 / 14 | 9,40 (523–582) | 91,50 / 0,51 / 2,84 | 0 / 0 | 0,70 (541–600) | 11,5–15,9 |
| B-12-1 | `59a82b3cb9377bf7` | 1842,04 / 4,42 / 44,32 | 16 / 13 | 9,03 (523–582) | 93,26 / 0,54 / 3,16 | 0 / 0 | 0,74 (541–600) | 10,3–12,2 |
| B-12-2 | `59a82b3cb9377bf7` | 1909,99 / 4,84 / 48,10 | 16 / 14 | 9,56 (523–582) | 97,80 / 0,55 / 3,01 | 0 / 0 | 0,78 (541–600) | 13,8–18,2 |
| B-12-3 | `59a82b3cb9377bf7` | 1791,80 / 4,93 / 44,49 | 16 / 12 | 8,91 (523–582) | 90,67 / 0,52 / 3,11 | 0 / 0 | 0,68 (541–600) | 6,7–8,6 |
| B-16-1 | `59a82b3cb9377bf7` | 1840,47 / 4,30 / 43,75 | 16 / 13 | 8,77 (523–582) | 95,11 / 0,52 / 3,06 | 0 / 0 | 0,73 (541–600) | 10,1–14,1 |
| B-16-2 | `59a82b3cb9377bf7` | 1912,80 / 4,68 / 46,58 | 16 / 15 | 9,46 (523–582) | 97,80 / 0,56 / 3,32 | 0 / 0 | 0,76 (541–600) | 15,5–16,5 |
| B-16-3 | `59a82b3cb9377bf7` | 1855,42 / 4,30 / 42,48 | 16 / 14 | 9,11 (523–582) | 92,56 / 0,51 / 2,88 | 0 / 0 | 0,71 (541–600) | 7,5–11,1 |

## Planerwerte · belasteter 4-Kern-Prüfrechner

Für diesen Rechner liegen die mit dem Auftrag genannten Vergleichswerte vor.

### `hall-spheres`

| Konfiguration | Physik-p95 in ms | Zugewinn zur vorherigen Angabe |
|---|---:|---:|
| Seriell | 24,5 | – |
| 2 Threads | 15,1 | 38,4 % |
| 4 Threads | 13,5 | 10,6 % |

Genannter `stateHash` ist `c7805eb5c6217d2b`. Auf BenniPC treffen 0
Kugelläufe diesen Hash. Für 2→4 Threads beträgt der
Zugewinn noch 10,6 %. Weitere Stufen sowie Endhashes je Wiederholung sind für
diesen Rechner offen.

### `hall-roof-cuts`

| Angegebener Physikgewinn | p95 und stateHash je Lauf |
|---|---|
| Kein Gewinn | Offen |
