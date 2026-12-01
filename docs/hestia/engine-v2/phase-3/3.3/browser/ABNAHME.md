# Stadtblock · Browserabnahmen

**Aktueller Endstand:** Beide Produkttests bestanden auf der RX 7900 XTX. Die Ausgangsszene bestand die Standregel. Der sanfte Schubs und der 45°-Greifer sind mit getrennten Bildfolgen sowie tatsächlichen Kernposen und Schrittzeiten belegt. [Finaler Bericht mit den beiden Aktionen](p03-greifer-final/ABNAHME.md)

## Früherer Produktlauf vor dem Greifer und der aktualisierten Standregel

**Standregel der Stadt: nicht bestanden.** Beim Laden des unveränderten S01 lieferte die Flächenverbindungsprüfung `coreSupported: true` und die mechanische Standprüfung `standingRulePassed: false`. Das Bedienfeld zeigt dauerhaft „Geometrievorschau · Standregel der Stadt nicht bestanden. Nur der Containerstapel wird simuliert.“ Der Hinweis war beim Start, nach Ruhe und nach der BFCache-Rückkehr sichtbar. [Bedienfeld im sichtbaren Chrome](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtfenster.png)

**PASS, 2 von 2 Produkttests.** Chrome 158.0.8127.37 zeigte den regulären SIMD-Build auf der AMD Radeon RX 7900 XTX. Die Startansicht umfasste den vollständigen Stadtblock. In der Nahansicht bewegten sich nach der Eingabe alle fünf gelieferten Stahlcontainer. Nach 189 Schritten standen alle wieder aufrecht. Die horizontalen und vertikalen Lageänderungen zusammen betrugen je Container 1,7 / 12,5 / 23,5 / 6,8 / 28,1 cm. Die Endneigungen lagen zwischen 0,0003° und 0,021°. Der Kern meldete 74.240 erhaltene Zellen und null Partikel. [Übersicht mit Bedienung](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtfenster.png) · [Vorher, Schritt 0](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/vorher.png) · [In Bewegung, Schritt 5](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/bewegung.png) · [Ruhe, Schritt 189](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/ruhe.png)

Die 189 einzelnen Kernzeiten lagen bei p95 **0,10 ms** und maximal **11,50 ms**. Die im Browser um den jeweiligen WASM-Aufruf gemessenen Zeiten lagen bei p95 **0,20 ms** und maximal **11,60 ms**. Freie Kamerabewegung, Rückkehr zur Übersicht und ein erneuter Anstoß nach tatsächlichem BFCache-Wiedereintritt gelangen. Es traten keine gemeldeten Seiten- oder HTTP-Fehler auf. [Einzelzeiten, Posen und Prüfsummen](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtblock.json) · [Verlauf der Rückkehr](p03-endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/zurueck.json)

Die Schattenkontrolle verglich jeweils dieselben sichtbaren Bodenpixel und dieselbe Kamera. Beim Ausschalten der Stadtverschattung erhielten 33.479 von 157.055 geprüften Pixeln direktes Sonnenlicht. Beim Ausschalten der P03-Körperverschattung erhielten 43.235 von 239.167 Bodenpixeln direktes Sonnenlicht. In beiden Kontrollen wurden null Pixel dunkler. [GPU-Lichtmessung](p03-endstand-02/shadows-Stadt-und-Kisten-w-fd2bc-bare-Schatten-auf-den-Boden/schatten.json)

Der Produktbuild lief mit `npm.cmd run build` einschließlich TypeScript und R05-Prüfung. Das getestete Hauptbundle war `index-BpTxXZFt.js` (SHA-256 `6a30459d3ec888b817c533df26e0de15f565c67d14ec9a30a8852007bfc8ee8d`), der SIMD-Kern hatte SHA-256 `3075ffd622b95cd9ab4b05bc7af20949228799688d26ca810278d6c700d657fe`. P03-Instanz, Material und Fundament sind im Importbericht geprüft. [Import und Platzierung](../importe/STADTBLOCK.md)

Der vorangegangene P03-Produktlauf ohne Standhinweis bleibt als [Rohprotokoll des ersten P03-Laufs](p03-endstand-01/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtblock.json) erhalten.

## Vorversuche mit zwei Spielkisten

Die folgenden beiden Browserläufe entstanden vor der Integration des gelieferten P03-Containerstapels. Im zweiten Lauf stieg beim Abschalten der Stadtverschattung der Sonnenlichtwert auf 34.958 Bodenpixeln. Beim Abschalten der Kistenverschattung stieg er auf 39.931 Bodenpixeln. Beide Kontrollen hatten null gegenläufige Pixel. Nach einer tatsächlichen BFCache-Rückkehr startete die Szene erneut und nahm den Anstoß an. Die 66 Kernschritte lagen bei p95 0,40 ms und maximal 2,20 ms, einschließlich WASM-Aufruf bei 0,40 und 4,00 ms. [Lichtmessung](endstand-02/shadows-Stadt-und-Kisten-w-fd2bc-bare-Schatten-auf-den-Boden/schatten.json) · [Kernschritte](endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtblock.json) · [BFCache und zweite Bewegung](endstand-02/stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/zurueck.json)

## Erster Vorversuch

**PASS.** Die Route `/?engineV2=stadtblock&measure=1&simd=1` startete im regulären Browserbuild mit einer Übersicht über den gesamten 64 × 64 Meter großen Block. Die acht Raumecken lagen im Sichtvolumen. Beim Wechsel in die Nahansicht blieb die Kamera für die Stapelfolge fest. Freie Kamera und tatsächliche Seitwärtsbewegung funktionierten, der Rücksprung stellte den ursprünglichen Übersichtspunkt wieder her. [Sichtbares Browserfenster mit Bedienung](endstand-01/city-stadtblock-Stadtblock-04f9c-egung-Ruhe-und-freie-Kamera/stadtfenster.png) · [Übersicht als Canvasbild](endstand-01/city-stadtblock-Stadtblock-04f9c-egung-Ruhe-und-freie-Kamera/uebersicht.png)

| Kernschritt | Bildbefund |
|---:|---|
| 0 | Zwei Spielkisten stehen übereinander. Die Darstellung verwendet die 41 tatsächlichen Zellen je Kiste. [Vor dem Anstoß](endstand-01/city-stadtblock-Stadtblock-04f9c-egung-Ruhe-und-freie-Kamera/vorher.png) |
| 5 | Nach dem Klick auf **Stapel anstoßen** ist die obere Kiste sichtbar zur Seite geneigt. Der Knopf ist für einen zweiten Anstoß gesperrt. [In Bewegung](endstand-01/city-stadtblock-Stadtblock-04f9c-egung-Ruhe-und-freie-Kamera/bewegung.png) |
| 66 | Die obere Kiste liegt seitlich neben der aufrechten unteren Kiste. Beide Körper sind zur Ruhe gekommen. Der Kern meldet 82 Zellen und null Partikelzellen. [Ruhebild](endstand-01/city-stadtblock-Stadtblock-04f9c-egung-Ruhe-und-freie-Kamera/ruhe.png) |

## Schrittzeiten

| Messung über 66 aufeinanderfolgende Schritte | p95 | Maximum | Schritte über 16,7 ms |
|---|---:|---:|---:|
| Kernzeit aus dem jeweiligen Schrittbericht | 0,30 ms | 2,70 ms | 0 |
| Verstrichene Browserzeit um den einzelnen WASM-Aufruf | 0,30 ms | 4,60 ms | 0 |

Die beiden Maxima traten im ersten Schritt nach dem Anstoß auf. p95 ist der 63. aufsteigend sortierte Messwert. Die Zeiten betreffen einen Stapeldurchlauf. Für GPU- und Gesamtbildzeit wurde keine Zeitreihe erhoben. Das Protokoll enthält sämtliche Einzelwerte und die beiden Körperposen zu jedem Bild. [Messprotokoll](endstand-01/city-stadtblock-Stadtblock-04f9c-egung-Ruhe-und-freie-Kamera/stadtblock.json)

## Build und Wiederholung

`npm run build` im App-Ordner bestand einschließlich TypeScript, Vite und R05-Bündelprüfung. Der sichtbare Chrome 158.0.8127.37 verwendete bei 1920 × 1080 die AMD Radeon RX 7900 XTX (`0x744c`, Hardwareadapter). Die reguläre Vite-Vorschau lieferte die endgültige SIMD-WASM-Datei. Vor dem Browserstart waren die Prüfsummen beider WASM-Varianten im Build verifiziert. Die gemeinsame Dateisperre verhinderte einen parallelen Engine-V2-Messlauf. Playwright meldete einen bestandenen Produktfall. Im Test wurden keine Seitenfehler oder HTTP-Antworten ab Status 400 erfasst. [Build- und Bildprüfsummen](endstand-01/build-hashes.json)

Der Aufruf im App-Ordner war `node node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts tests/engine-v2/city/stadtblock.spec.ts`, mit `HESTIA_V2_GPU=rx`, `HESTIA_CITY_WASM=simd`, `HESTIA_V2_DARK_COVER=0` und dem frischen Ausgabeordner `browser/endstand-01`.
