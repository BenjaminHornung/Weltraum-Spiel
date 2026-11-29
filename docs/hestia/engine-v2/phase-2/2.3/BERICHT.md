# Paket 2.3 · Aufprallschäden und Einsturz, mit Nacharbeit aus 2.2 · Bericht

Stand: 29.11.2026 · Branch `feature/hestia-engine-v2-phase-2-3` · Messcommit `2c6ce86d` · Laptop (Core Ultra 7 255H, RTX PRO 500, Arc Pro 140T), Netzbetrieb.

Schreibbereich dieses Auftrags: Kern, Simulations-Worker, Protokoll, Geländedefinitionen und Tests. Renderer, Shader, Licht und Zeichenschleife blieben unverändert (geprüft per `git diff`). Die GPU-Zeiten und Bildraten unten messen also den Renderer aus 2.2.

## Was gebaut ist

- **D2 endgültig:** Bruchstücke sind nur noch Voxel-Körper. `FragmentShape`, der Parameter `shape` und `shape=` in der Adresse sind entfernt. Die Quaderberechnung bleibt für die Referenzfälle (72/72).
- **Freigabe nach Zeitbudget (2a):** Pro Schritt werden so viele Bruchstücke freigegeben, wie das Arbeitsbudget erlaubt, nahe am Zentrum zuerst. Das Vorgabebudget beträgt 6 ms; nach teuren Physikschritten reserviert der Kern mehr Zeit. Der Collider-Neuaufbau ist je Block budgetiert, unveränderte Nachbar-Collider behalten ihre Kontakt-Caches.
- **Haufen 200/400/800 (2b):** `?engineV2=haufen&count=400|800`. Mulden sind 12 / 16 / 20 m breit, Wände 8 / 11 / 12 m hoch.
- **Obergrenze und Rückführung (2c):**
  - Die Obergrenze zählt wache Körper (96 im Sprengplatz).
  - Schlafende Trümmer werden nach 30 Schlafschritten von unten nach oben zurückgeführt, bis zu vier je Schritt. Die Zellmitten der aktuellen, auch gedrehten Lage werden dabei neu ins Raster gelegt. Bei Kollision sucht der Kern freie Zellen bis zwei Zellen entfernt. Zellen ohne Geländeanschluss gehen mit ihrer Masse an Partikel.
  - Notausgang: Ist die Grenze nach 240 Warteschritten noch erreicht, wird ein wartendes Bruchstück als Partikel freigegeben.
  - Körper unter y = −1 m werden mit Bilanz entfernt.
- **Stofftabelle:** `engine/hestia-core/materials.json` (Dichte, Kontaktkraftgrenze, Bruchmustergröße je Stoff). Jede Zelle trägt eine Stoff-ID.
- **Aufprallschäden:** Rapier-Kontaktkräfte über der Festigkeit lösen Fugen in der Schadenszone von Körper und Gelände. Das läuft durch denselben Änderungsweg; Kleinteile werden Partikel.
- **Einsturz** `/?engineV2=einsturz`: Taste X oder Schaltfläche „Stützen entfernen“. Zur Geometrie siehe den Befund unten.
- **Massebilanz:** Gelände + Körper + Partikel + direkt entfernt = Ausgangsmenge, als Zellen und kg in jedem `StepReport`.
- **Tests:** 13 Kerntests und 72/72 Referenzfälle. Jede der folgenden Prüfungen hat eine Fehlerprobe, die gezielt scheiterte:
  - Einsturzbilanz (ohne Partikeleintrag fehlten 17 Zellen)
  - Schaden nur über der Festigkeit (ohne Vergleich beschädigte ein schwacher Kontakt den Boden)
  - Freigabe nahe Zentrum zuerst (ohne Sortierung kam ein entferntes Bruchstück zuerst)
  - Rückführung (vor der Änderung blieben 206 Bruchstücke hängen)
  - wache Körper als Grenze
  - Rückgang der Körperzahl

  Der Parry-Test aus 2.2 bleibt.
- Die bisherige Hestia-Ansicht, `/` und `?surfaceLab=1` starten weiter (Funktions-Smoke mit Foto unter `browser/`). `package.json` und `package-lock.json` sind unverändert (SHA-256), das R05-WASM hat weiter `f26e8ca8…`.

## Messaufbau

- **Browser** `phase-23-01`: 29.11.2026 15:42–16:44 UTC, 3 Runden × 26 Fälle in versetzter Reihenfolge, frischer sichtbarer Chrome 158 je Fall, RTX und Arc, SIMD. Alle 78 Fälle waren gültig, der Adapter wurde je Fall gegen DXGI geprüft. Die Fälle mit 20 Bildern/s liefen mit `present=every-vsync`. Netz, Prozessliste und CPU-Last wurden vor, während und nach jedem Fall erfasst; ein Netzwächter prüfte alle 500 ms; die gemeinsame Sperrdatei verhinderte parallele Messläufe. Werte als Median [Min–Max] über 3 Runden. [Rohdaten](phase-23-01/raw.json)
- **Nativ** `native-01`: vorher und allein, 3 Runden × 6 Fälle. Netzbetrieb in allen 36 Stichproben, kein Chrome-, Cargo- oder Rustc-Prozess, CPU 3–38 %. [Budgets und Fälle](native-01/budgets-summary.txt)

## Ergebnis je Abnahmepunkt

### Paket 2.3 (Phase-2.md)

| Abnahmepunkt | Ergebnis |
|---|---|
| Halle stürzt nach Entfernen der Stützen ein | **Erfüllt im Sinn der Lastklasse L, aber mit Vorbehalt zur Geometrie** (siehe Befund). Nach der Eingabe werden 185–201 Körper gleichzeitig bewegt, am Ende liegen 230–254 Körper. |
| Boden und Halle zeigen Schäden | **Erfüllt, aber klein:** Aufprallschäden an 218–326 Geländezellen und 172–272 Körperzellen je Lauf, nativ 317 / 188. |
| Masse bleibt bis auf entfernte Kleinteile erhalten | **Erfüllt:** Die Bilanzabweichung war in allen Einsturzläufen 0 Zellen und 0,000 kg in jedem Schritt. |
| Budgets nach der Überlastregel eingehalten | **Erfüllt:** Zeitlupenfaktor mindestens 0,95, also über der Untergrenze 0,5. Echtzeit war in 10 von 12 Läufen nach 6,2–6,3 s wieder erreicht. Zwei Arc-Läufe mit 20 Bildern/s meldeten die Rückkehr erst nach 102 s bzw. 197 s, obwohl die Zeitlupe dort nie unter 0,95 fiel; diese Auswertung ist nicht geprüft. Es gab 1–3 Schritte über 16,7 ms (längster 19,6–23,0 ms), die nach der Überlastregel zulässig sind. Nativ lag kein Schritt über 16,7 ms (längster 15,6 ms). |

**Darstellung beim Einsturz:** Die Arc hält ungedrosselt 60 Bilder/s. Die RTX schafft nur 45–47 Bilder/s, weil das GPU-Bild bei p95 22–24 ms liegt; das betrifft den Renderer, nicht diesen Auftrag. In einem von drei Arc-Läufen mit 20 Bildern/s fiel die Darstellung auf 3,4 Bilder/s, mit Bildlücken bis 1.019 ms. Die GPU-Zeit war dort unauffällig (p95 16,3 ms), die Ursache ist offen.

| Vor dem Entfernen | Während | Nach dem Einsturz |
|---|---|---|
| ![vor](einsturz-before.png) | ![während](einsturz-during.png) | ![nach](einsturz-after.png) |

Die Bilder stammen aus RTX, Runde 1, ungedrosselt. Körper sind orange eingefärbt.

**Befund zur Geometrie:** `einsturz.rs` setzt `docs/hestia/engine-v2/lastklassen/L.json` wörtlich um:
- 200 vorgeschnittene Dachfelder zu je 10 × 10 × 10 Zellen, zusammen eine 25 × 12,5 × 1,25 m große Platte
- 200 Stützen zu je 2 × 4 × 2 Zellen, also 0,5 m hoch
- eine 0,375 m niedrige Randmauer

Die Fallhöhe beträgt damit nur 0,5 m. Das Dach bricht entlang der vorgegebenen Feldfugen, nicht entlang des Voronoi-Bruchmusters. Die Bilder zeigen deshalb eher eine abgesackte Platte als eine einstürzende Halle. Für „ein Bauwerk verliert seine Stützen, fällt und beschädigt sich selbst und den Boden“ wären Wände von einigen Metern Höhe, ein Dach ohne vorgeschnittene Felder und Bruch aus Aufprallkräften aussagekräftiger. Das ist nicht umgesetzt; die Entscheidung liegt beim Eigentümer.

### Nacharbeit 2a · Freigabe innerhalb 0,2 s ohne Schritt über 16,7 ms

**Im Browser nicht beides zugleich erreicht.** Es gilt ein Zusammenhang zwischen Budget, Freigabedauer und längstem Schritt:

| Budget | Fall | Schritte bis alle frei | Freigabedauer | Längster Schritt RTX / Arc | Schritte > 16,7 ms |
|---|---|---|---|---|---|
| 2 ms | Kugel | 48–50 | 0,79–0,83 s | 10,4 / 9,5 ms | 0 |
| 2 ms | M | 61–63 | 1,01–1,04 s | 11,4 / 9,7 ms | 0 |
| 6 ms (Vorgabe) | Kugel | 14–19 | 0,23–0,31 s | 12,7 [12,3–17,0] / 14,4 ms | 0 (ein RTX-Lauf: 1) |
| 6 ms (Vorgabe) | M | 16–17 | 0,26–0,27 s | 12,6 / 12,2 ms | 0 |
| 10 ms | Kugel | 12–15 | 0,21–0,25 s | 16,5 [13,0–17,1] / 17,6 [16,9–18,3] ms | 0–1 je Lauf |
| 10 ms | M | 12–13 | 0,19–0,21 s | 17,5 [16,3–17,6] / 17,0 [16,9–17,5] ms | 0–1 je Lauf |

Nativ wird beides erreicht: Ab Budget 8 ms sind alle Bruchstücke nach 9–12 Schritten frei, mit längstem Schritt 8,2–12,3 ms und keinem Schritt über 16,7 ms. Der Browser ist rund 1,5-mal langsamer. Mit der Vorgabe 6 ms dauert die Freigabe im Browser 0,23–0,31 s, also gut 0,05 s länger als das Ziel.

### Nacharbeit 2b · Überlast mit 400 und 800 Bruchstücken

| | Haufen 200 | Haufen 400 | Haufen 800 |
|---|---|---|---|
| Bewegte Körper max. | 163 | 247–259 | 367–398 |
| Erster Schritt über 16,7 ms bei … bewegten Körpern | – | 197–256 | 229–274 |
| Kleinste Zahl bewegter Körper in einem Schritt über 16,7 ms | – | 189–227 | 143–189 |
| Schritte über 16,7 ms | 0 | 3–13 | 405–427 |
| Schlechteste Sekunde Ø | 8,1–9,0 ms | 14,6–15,1 ms | 21,4–22,4 ms |
| Zeitlupenfaktor min. | 1,000 | 0,817–0,883 | 0,517–0,600 |
| Wieder Echtzeit nach | – | 13,0 s | 20,0–21,0 s |
| Darstellung RTX / Arc (Bilder/s) | 60,0 / 59,7 | 60,0 / 59,9 | **32–40** / 58,7–59,3 |
| GPU-Bild p95 RTX / Arc | 11,1 / 15,7 ms | 14,0 / 14,1 ms | **35,8** / 16,5 ms |
| Austritte aus der Mulde | 0 | 0 | 0 |

**Gemessen:**
- Das Budget reißt im Browser ab rund 200 gleichzeitig bewegten Körpern; der erste Schritt über 16,7 ms kam bei 197–274.
- Die Zeitlupe greift: Bei 800 Körpern sank der Faktor bis 0,517, blieb aber über der Untergrenze 0,5.
- Danach erreicht die Simulation wieder Echtzeit, bei 400 Körpern nach 13 s und bei 800 nach 20–21 s.
- Die Darstellung bleibt auf der Arc stabil. Auf der RTX fällt sie bei 800 Körpern auf 32–40 Bilder/s, weil das GPU-Bild 36 ms braucht. Das liegt im Renderer, nicht in der Simulation, und gehört zum zweiten Auftrag.

Nativ reißt das Budget erst bei 800 Körpern (214 Schritte über 16,7 ms, schlechteste Sekunde 18,1 ms). Bei 400 Körpern hielt nativ jeder Schritt die Grenze (längster 13,8 ms).

### Nacharbeit 2c · Zehn Kugelexplosionen

Ablauf: Startwert `17845293`, Radius 14 Zellen, Impuls 2 m/s. Treffer ab Schritt 61 alle 120 Schritte an `[112,31,80]`, `[184,11,136]`, `[256,11,136]`, `[328,11,136]`, `[184,11,208]`, `[256,11,208]`, `[328,11,208]`, `[184,11,280]`, `[256,11,280]`, `[328,11,280]`. Danach 40 s Ruhezeit, Ende bei Schritt 3.541.

| Abnahmepunkt | RTX | Arc |
|---|---|---|
| Kein abgetrenntes Teil hängt am Ende als Gelände | **Erfüllt:** 0 wartende in allen Läufen | **Erfüllt:** 0 |
| Physikkörper nach der Ruhezeit gesunken | **Erfüllt:** Höchststand 182–217 → Ende 21–52 | **Erfüllt:** 181–188 → 0–22 |
| Kein Schritt über 16,7 ms | **Erfüllt:** 0, längster 13,5–15,8 ms | **Erfüllt:** 0, längster 13,3–16,3 ms |

- **Längste Wartezeit** eines abgetrennten Teils: 241–242 Schritte (4,0 s). Bei erreichter Körpergrenze griff der Notausgang für 16–90 Bruchstücke je Lauf, die als Partikel statt als Körper freigegeben wurden. Bei einzelnen Explosionen ohne Grenzdruck lag die längste Wartezeit bei 10–15 Schritten.
- **Rückführung:** 81–100 % der Rückführungen landeten im Gelände. Zell- und Massebilanz waren in jedem Schritt exakt (Abweichung 0).
- **Abweichung je Körper beim Neurastern:** Native Funktionsprobe mit 327 Rückführungen: 39.209 Zellen ins Gelände und 932 an Partikel, kein Verlust und kein Zugewinn. Die Werte je Körper (größte und mittlere Abweichung in Zellen und kg) stehen in den Rohdaten unter `returnStats` und `returnTransfers` sowie in [kern/STATUS.md](kern/STATUS.md).
- **Unter die Welt gefallen:** 5–9 Körper je Lauf fielen unter y = −1 m und wurden mit Bilanz entfernt. Vermutlich schlägt eine Kugel mit 1,75 m Radius an y = 11 Zellen durch die 1,5 m dicke Grundplatte des Sprengplatzes, und die Stücke fallen durch das Loch. Nicht geprüft.

| Zehn Kugeln, Ende | Haufen 800 |
|---|---|
| ![zehn](zehn-kugeln-ende.png) | ![800](haufen-800.png) |

## Gemessen und vermutet

Gemessen ist alles in den Tabellen, mit Quellen in den Rohdaten.

Vermutet, nicht belegt:

- Der Browser ist bei der Freigabe rund 1,5-mal langsamer als nativ. Mit einem Budget von etwa 8 ms dürften 0,2 s ohne Grenzverletzung knapp erreichbar sein. Nicht gemessen.
- Der Einbruch der RTX bei 800 Körpern und beim Einsturz kommt vom Lichtpass, der jeden Körper je Strahl prüft (wie in 2.2). Nicht aufgeschlüsselt.
- Der einzelne Arc-Lauf mit 3,4 Bildern/s fiel mit Hintergrundlast zusammen (sqlservr, Defender), die in den anderen Läufen geringer war. Nicht belegt.

## Offen für den Eigentümer

1. Einsturz-Geometrie: L.json wörtlich (0,5 m Fallhöhe, vorgeschnittene Felder) oder eine echte Halle mit Wänden von einigen Metern Höhe und Bruch aus Aufprall?
2. Freigabe: Vorgabebudget von 6 auf 8 ms anheben (näher an 0,2 s, Grenze knapp), oder 0,2 s nicht verlangen?
3. Notausgang: Bruchstücke werden unter Körperdruck nach 4 s zu Partikeln. Ist das als „nicht dauerhaft hängen“ gewollt?
4. Grundplatte des Sprengplatzes dicker machen, damit Kugeln nicht durchschlagen?
5. Für den Renderer-Auftrag: GPU-Bild auf der RTX bei 800 Körpern 36 ms, beim Einsturz 23 ms.

## Baubefehle

Aus der Worktree-Wurzel (Rust 1.97.1, wasm-bindgen 0.2.130 unter `C:/IFI_SourceCode/Utils/Rust`, `--locked`):

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 test         # 72/72 Referenzfälle, 13 Tests
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 native
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-scalar
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-simd
```

WASM SHA-256 (im Controller-Lauf erneut gleich gebaut): ohne SIMD `3e6df446ea203d4353204ace1bb814b4b9ba34e326513acfb2e29f9028d1bf52`, mit SIMD `7d5de8b80bdd049ae88020100fa97377d69ffb40f09f44b4191da38b4248110e`.

Nativ: `engine/hestia-core/target/release/sprengplatz.exe <M|sphere> 361 --budgets=2,4,6,8,10`, `… einsturz 1200`, `… haufen400 2400`, `… haufen800 3600`, `… repeat-sphere 3541`.

Browser, aus `apps/weltraum-browser`:

```powershell
$toolchain = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $toolchain 'node.exe'
$env:Path = "$toolchain;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
$env:WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') ci --offline --cache C:/IFI_SourceCode/Temp/Hestia/npm-reference-cache
& $node (Join-Path $toolchain 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
# http://127.0.0.1:5188/?engineV2=einsturz   ?engineV2=haufen&count=800   ?engineV2=sprengplatz
# Messreihe: & $node ./tests/engine-v2/run.mjs --tag=<neuer-tag> --repeats=3
```

Einzelheiten: [Kern](kern/STATUS.md), [Worker/Tests](browser/STATUS.md), [Arbeitsvertrag](SCHNITTSTELLE.md).
