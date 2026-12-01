# S01-Stadtblock · Import und Darstellung

Historischer Versuch am früheren Stand. Die Gruppenprüfung und der separate Greiferversuch zählen für die geforderte Abnahme jeweils nicht. [Berichtigter Ergebnisbericht](../ERGEBNIS.md)

Der vollständige Block belegt 64 × 16 × 64 Meter in Engine-Koordinaten. Der Ursprung liegt bei (0, 0, 0), Y zeigt nach oben. Jede Zelle misst 0,125 Meter je Kante. Der Import vertauscht die Y- und Z-Koordinaten gemäß Liefermanifest. Die 16 Modelle des VOX-Szenengraphen bilden zusammen 512 × 128 × 512 Zellen. Davon sind 2.946.022 belegt. Der Block passt mit seiner gesamten gelieferten Höhe in das Kernraster.

Der Import liest die VOX-150-Modell- und Szenenchunks einschließlich statischer Gruppen, Translationen und orthogonaler Rotationen. Einzelmodelle ohne Szenengraph behalten ihre lokalen Zellkoordinaten. Animierte Mehrfachframes werden ausdrücklich zurückgewiesen. Die sieben VOX-Paletteneinträge stimmen mit den gelieferten RGB-Werten überein. Für jede belegte Zelle bleiben die Material-ID und die numerische Gruppen-ID erhalten. Die acht Instanzanker stehen in Engine-Zellkoordinaten im Manifest. Die Position eines platzierten Blocks in der Browseransicht wird dagegen in Metern angegeben.

## Laufzeitdateien

- [city-block.bin](../../../../../../apps/weltraum-browser/src/engine-v2/city/city-block.bin) enthält 78.055 Zeilenläufe auf 858.629 Bytes. SHA-256 `29c4a8695e4b7f6266da0bae25956f20362fc06f9f234f4b7ab00eb15130e46c`.
- [city-block.json](../../../../../../apps/weltraum-browser/src/engine-v2/city/city-block.json) enthält Materialnamen, RGB-Werte, Belegungszahlen, Instanzanker und die SHA-256-Werte der vier verwendeten Lieferdateien. Das Lieferarchiv `Hestia_V2_Stadtbaukasten_v1.zip` hat SHA-256 `7cc4810197ba755075ba07867b38bb05e0fcd2ed7eb3635b01fd18dfc5a503ad`.
- [stadtblock.ts](../../../../../../apps/weltraum-browser/src/engine-v2/stadtblock/stadtblock.ts) lädt die Binärdatei und liefert einen positionierten Mesh in sieben Material-Batches. Pro Quad enthält `faces` sechs Float32-Werte gemäß dem bestehenden `meshVertex`-Format. Die parallele Liste `groupIds` enthält eine Gruppen-ID pro Quad. Für `loadStadtblock([x,y,z])` steckt der Versatz schon in den Vertexdaten. Ein zusätzlicher Objektversatz würde die Platzierung verdoppeln.

## HCIT-v1

Der bewegliche Stapel aus fünf Stahlcontainern stammt aus dem separaten Originalmodell P03. Das Asset enthält 3.280 Läufe und 74.240 Stahlzellen. Der SHA-256 des HCIT lautet `3a163e7276d4159699078192941e04c3040e3f4a1290154f244746876659e89a`. Die belegte Geometrie misst 12 × 7,5 × 5 Meter (X/Y/Z). Der Engine-Anker liegt bei (47,5; 1,5; 50,5) Metern. Der Vergleich jeder Einzelzelle mit S01 bestätigt die ungedrehte Platzierung und die Abbildung der fünf P03-Gruppen auf 273 bis 277. Der Browser entfernt diese Gruppen beim Erzeugen statischer Oberflächen und Schatten. 2.871.782 statische Lichtzellen bleiben belegt. Der Kern liefert Position, Orientierung, Geometrie und Material jeder beweglichen Instanz. Unter allen 3.840 tatsächlichen Bodenkontaktzellen bleibt das S01-Fundament 272 bei 1,5 m erhalten. Die übrigen 1.152 Rasterpositionen innerhalb des P03-Baurahmens haben eine Oberkante bei 1,25 m. [P03-Binärdatei](../../../../../../apps/weltraum-browser/src/engine-v2/city/container-stack.bin) · [Manifest mit Lieferprüfsummen und Gruppenabbildung](../../../../../../apps/weltraum-browser/src/engine-v2/city/container-stack.json)

Alle Zahlen sind Little Endian. Der Header benötigt 24 Bytes.

| Offset | Typ | Bedeutung |
|---:|---|---|
| 0 | 4 ASCII-Bytes | `HCIT` |
| 4 | u16 | Version 1 |
| 6, 8, 10 | je u16 | Zellmaße X, Y, Z |
| 12 | u16 | Zellen je Meter, hier 8 |
| 14, 16, 18 | je i16 | Ursprung X, Y, Z in Zellen |
| 20 | u32 | Anzahl der unmittelbar folgenden Läufe |

Ein Lauf benötigt 11 Bytes. Die fünf u16-Felder enthalten der Reihe nach Y, Z, erstes X, Länge und Gruppen-ID. Das abschließende u8 enthält die Material-ID. Die Reihenfolge ist Z, dann Y, dann X. Das obere X-Ende ist exklusiv. Lücken sind leere Zellen. Die belegten Gruppen reichen von 1 bis 286. Die sieben Spielmaterialien verwenden die stabilen IDs 1 bis 7 des Liefermanifests.

## CPU-Nachweise

Die folgenden Befehle laufen vom Repository-Stamm. `ARCHIV.zip` steht für das gelieferte Stadtbaukastenarchiv. Python 3 verwendet ausschließlich die Standardbibliothek. Die Mesh-Prüfung benötigt die lokale Node-Version mit Unterstützung für TypeScript und JSON-Importattribute.

```text
python -B apps/weltraum-browser/tests/engine-v2/city/import_city.py ARCHIV.zip --check
python -B apps/weltraum-browser/tests/engine-v2/city/import_city.py ARCHIV.zip --asset data/props/P03_containerstapel/P03_containerstapel --output apps/weltraum-browser/src/engine-v2/city/container-stack.bin --check
python -B apps/weltraum-browser/tests/engine-v2/city/verify_data.py ARCHIV.zip
python -B apps/weltraum-browser/tests/engine-v2/city/verify_vox.py
node apps/weltraum-browser/tests/engine-v2/city/verify_mesh.mjs
```

| Prüfung | Ergebnis |
|---|---|
| Reproduktion | PASS. Alle vier Eingaben gegen die Lieferprüfsummen verifiziert. Wiederholter Import erzeugt dieselben Binär- und Manifestbytes. |
| Vollständige Belegung | PASS. Nach der Quellenrotation entspricht die VOX-Belegung dem Materialarray der Lieferung. Ein unabhängiger Rückleser vergleicht alle 33.554.432 Materialwerte und ebenso viele Gruppenwerte einzeln mit den gelieferten NPY-Arrays. Alle acht Meter-Anker stimmen überein. |
| VOX-Szenengraph | PASS. Einzelmodell, verschachtelte Translation und gedrehte asymmetrische Testinstanz ergeben die erwarteten Weltzellen. |
| Mesh | PASS. Eine unabhängige Flächenreferenz bestätigt 38 Außenflächen einschließlich ihrer Seite, Material- und Gruppen-ID bei nichttrivialer Platzierung. Der echte Block erzeugt 133.778 Quad-Instanzen mit 13.382,65625 m² Oberfläche und allen 286 sichtbaren Gruppen. |
| TypeScript | PASS. Der lokale TypeScript-Compiler prüfte den strikten Browser-Lader. |

Die Zahlen beschreiben den Import und das CPU-Mesh. Der vollständige Stadtblock und der Stapel wurden anschließend im sichtbaren Produktlauf auf der RX 7900 XTX geprüft. [Browserabnahme mit Bildfolge](../browser/ABNAHME.md)

## Produktanbindung

Der [Stadteinstieg](../../../../../../apps/weltraum-browser/src/engine-v2/stadtblock/route.ts) nutzt den vorhandenen WebGPU-Renderer. Beim Laden prüft `validateVoxelScene` die Flächenverbindung, `validateCityStandingRule` den Gesamtmassenschwerpunkt und die lokale Reichweite über die ursprünglichen Baugruppen. Der unveränderte S01 besteht beide Prüfungen. Die zusätzlichen Metadaten kennzeichnen die 37 angefügten Gruppen. Geometrie, Materialpalette und Platzierungen stammen aus derselben Lieferung. Der Containerstapel läuft separat im Kern.

**Übersicht** ist der Startmodus. Der Bildwinkel berücksichtigt die acht Eckpunkte des gesamten Stadtblocks und das Seitenverhältnis. **Container ansehen** rahmt die tatsächliche belegte P03-Geometrie am Lieferanker ein. **Freie Kamera** gibt die Bewegung mit WASD, Höhenwechsel mit Leertaste/Shift und Blicksteuerung per rechter Maustaste frei. Die Darstellung übernimmt die tatsächlichen Zelltripel, Materialien und Posen aus dem Kern.

Mit `&measure=1` liefert `window.__stadtblock` den Ladevorgang, den gewählten Adapter, die tatsächliche Kernprüfung des Blocks, Kameraprojektion, eingereichte Frames und einen Schnappschuss des Stapels einschließlich Einzelposen und Ruhestatus. Für jeden tatsächlichen Kernschritt stehen die interne Kernzeit und die den WASM-Aufruf umschließende Browserzeit in Millisekunden zur Verfügung.

Im früheren Scalar-WASM-Vorversuch akzeptierte `validateVoxelScene` den vollständigen Stadtblock. Die zwei damaligen Probekisten mit je 41 belegten Zellen kamen nach 66 Schritten zur Ruhe.

## Browserläufe mit den Probekisten

Der [Produkttest](../../../../../../apps/weltraum-browser/tests/engine-v2/city/stadtblock.spec.ts) bestand im sichtbaren Chrome auf dem finalen SIMD-Produktbuild. Aus dem App-Ordner lautet der Testaufruf:

```text
node node_modules/@playwright/test/cli.js test --config tests/engine-v2/city/playwright.config.ts
```

Der Test prüfte die acht Eckpunkte im Bildausschnitt, die vier unterschiedlichen Canvas-Aufnahmen, die nachgewiesene Simulationspose zur jeweiligen Aufnahme sowie freie Bewegung und Rückkehr zur Übersicht. `stadtfenster.png` zeigt die tatsächlich dargestellte Übersicht einschließlich Bedienung. Das Prüfprotokoll enthält alle 66 Einzelzeiten, p95 und Maximum je Zeitreihe, Adapterangaben sowie die Bildprüfsummen. [Bildfolge und Messwerte](../browser/ABNAHME.md)
