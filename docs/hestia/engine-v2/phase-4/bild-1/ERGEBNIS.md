# Bildpaket 1 · Lineare Farben und Tonwertkurve

Basis ist `feature/hestia-engine-v2-integration-2` bei `a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf`. Die Änderung betrifft die gemeinsame WebGPU-Darstellung von Engine V2. Das Bild entsteht in linearem RGB. Der letzte Renderpass belichtet es mit −0,5 EV und wendet die Kurve des CPU-Referenzrenderers an. Die sRGB-Ansicht des 8-Bit-Ausgabeziels übernimmt die Kodierung.

**RX 7900 XTX, Q2.** Alle 26 Prüffelder stimmen exakt. Die Land- und Pflanzenmasken sind in sechs Ansichten pixelgleich. Der Fehler gegen das direkte Referenzbild sinkt insgesamt um 3,406 RGB8-Stufen und steigt im Vollschatten um 2,837. Das Zeitbudget von +0,300 ms besteht in **zwei von sechs** Ansichten. Die größte Überschreitung liegt in der Lagunenferne mit +3,029 ms.

## A · Bestandsaufnahme

| Quelle | Rechnung auf der Basis | Rechnung im Bildpaket |
|---|---|---|
| Küstenstoffe und Bruchstücke | `shaders.ts` und `lagoonShaders.ts` mischten RGB-Palettenwerte und feste Felsfarben direkt mit Helligkeit, Bewuchs und Dunst. | Stoffe und feste RGB-Töne werden beim Erzeugen der Erscheinungsdaten bzw. Shaderkonstanten aus sRGB dekodiert. |
| Wüstenstoffe | Der Materialpfad dekodierte Albedo im Fragmentshader. Dunst und Ausgabe enthielten eine eigene sRGB-Umrechnung. | Derselbe Materialwert kommt bereits linear aus der Palette. Direkte Bestrahlung, Emission und der Faktor 1/π bleiben in ihren physikalischen Einheiten. [Herkunft der Wüstendaten](../../phase-3/3.2/wueste/vorlage/HERKUNFT.md) |
| Pflanzen | Die G-Buffer speichern Palette und Eigentümer als Kennungen. Die Lagune multiplizierte die RGB-Palette direkt mit Licht, die Wüste dekodierte sie je Fragment. | Modell- und Bodendeckerpaletten werden einmal dekodiert. Beleuchtung und Körnung wirken danach auf lineare Werte. |
| Himmel | `lagoonSky.ts` mischte RGB-Paletten im 8-Bit-Panorama, rundete Zwischenwerte und begrenzte den Sonnenschein. Sprengplatz und Stadt interpolierten zwei RGB-Töne direkt. | Das Panorama entsteht aus linearen Himmels- und Wolkenwerten. Auch die beiden Farben des einfachen Himmels sind vor der Interpolation linear. |
| Wasser | Tiefenfarbe, Spiegelung, Schaum, Dunst und das darunter sichtbare Gelände wurden schließlich im 8-Bit-Ziel gemischt. | Absorption bleibt ein Koeffizient pro Meter. Wasserfarben, Fresnel-Mischung, Spiegelung und Alpha-Blending gehen in das lineare Szenenbild ein. |
| Partikel | Ein separater Canvas-2D-Layer mischte das CSS-Braun `#b78455` über das fertige Bild. | Instanzierte Quadrate mischen das dekodierte Braun vor dem Ausgabepass per Source-over. Alter, Flugbahn und Überlagerungsreihenfolge folgen den bisherigen Eingaben. |
| Stadt | `cityMaterialShader.ts` setzte RGB8/255 direkt in den Beleuchtungsterm ein. | Die Farbpalette wird beim Aufbau des WGSL-Moduls dekodiert. Die Material-ID behält ihre Bedeutung. |

### Formate und Speicher

| Bild oder Textur | Basis | Bildpaket | Größe und Zweck |
|---|---|---|---|
| Rohe und aufgelöste Position mit Eigentümer | `rgba32float` | `rgba32float` | Vollauflösung, ein Rasterziel und zwei aufgelöste Bilder |
| Normale und Flächenkennung | `rgba16float` | `rgba16float` | Vollauflösung, zwei Bilder |
| Rasterebene | `r32float` | `r32float` | Vollauflösung |
| Rastertiefe | `depth24plus` | `depth24plus` | Vollauflösung, zwei Bilder, physische Speicherbelegung treiberabhängig |
| Wiederverwendbare Pflanzen-/Ferngeometrie | Position, Normale, Ebene, Tiefe wie oben | dieselben vier Formate | Je ein zusätzliches Bild bei aktivem Landschaftscache |
| Sichtbarkeit Sonne und Umgebung | `r32uint` | `r32uint` | Zwei gepackte Verlaufsbilder, auf Q2 je 960 × 540. Enthalten Sichtbarkeitsbits. |
| Landschaftsschatten | `depth24plus` | `depth24plus` | Q2 mit 2.048 × 2.048 × 8 Schichten |
| Bewuchs und Kronenabdeckung | `rg8unorm` | `rg8unorm` | 512 × 512, zwei Gewichtungen |
| Himmelskuppel | `rgba8unorm` | `rgba16float` | 2.048 × 512, von 4 auf 8 MiB |
| Geänderte Wüstenmaterialien | `r8uint` | `r8uint` | 512 × 512 × 128, Stoffkennungen |
| Pflanzen-/Landprobe und Stoffprobe | `r32uint` | `r32uint` | Diagnose auf Vollauflösung bzw. einem Viertel je Achse |
| Beleuchtete Szene einschließlich transparenter Flächen | Direkt im Canvasformat | **`rgba16float`** | Bei 1080p zusätzlich 16.588.800 Byte (15,82 MiB) |
| Anzeigebild und optionaler Wiederholungspuffer | Bevorzugtes Canvas-UNORM | Dasselbe 8-Bit-Basisformat mit sRGB-Schreibansicht | Eine Tonwertumrechnung pro neuem Bild. Wiederholungen kopieren die fertigen Bytes. |

## B · Belichtung und Kurve

Für einen linearen Kanalwert L verwendet die Referenz `x = max(0,L) · 2^(−0,5)`. Die austauschbare WGSL-Funktion `toneCurve` liefert `clamp(x·(2,51x+0,03) / (x·(2,43x+0,59)+0,14), 0, 1)`. Erst an der Ausgabe folgen IEC-sRGB und die Quantisierung auf acht Bit. Die Messung der gesamten GPU-Bildzeit schließt den letzten Pass ein. [Ausgabeshader](../../../../../apps/weltraum-browser/src/engine-v2/displayTransform.ts) · [Referenzcode und Reproduktion](referenz/ERGEBNIS.md)

## C · Prüfbild

`?engineV2=lagune&qualitaet=2&pruefbild=1` schreibt 20 bekannte lineare Graustufen von 0 bis 16 und sechs Farbfelder direkt in den FP16-Szenenpuffer. Alle Felder durchlaufen denselben Ausgabepass wie die Szene.

**PASS.** Die unabhängige CPU-Formel wurde gegen alle 2.073.600 Pixel der RX-Aufnahme geprüft. Die maximale Abweichung betrug **0 von 255** in jedem Feld und Kanal. Die folgende Tabelle gibt die Grauwerte in Rasterreihenfolge wieder. Für jedes Farbfeld im JSON stehen linearer Eingang, Soll-RGB, kleinster und größter Istwert sowie der maximale Fehler im Feld. [Alle 26 Felder unter `chartFields`](messung/nachher/messung.json)

| Lineare Grauwerte | Soll = Ist in RGB8 |
|---|---|
| 0 · 0,001 · 0,0031308 · 0,006 · 0,012 | 0 · 1 · 2 · 4 · 10 |
| 0,018 · 0,03 · 0,05 · 0,09 · 0,125 | 16 · 28 · 44 · 72 · 91 |
| 0,18 · 0,25 · 0,36 · 0,5 · 0,72 | 116 · 140 · 166 · 187 · 207 |
| 1 · 1,5 · 2 · 4 · 16 | 221 · 233 · 240 · 249 · 255 |

![GPU-Prüfbild mit 20 Graustufen und sechs Farben](messung/nachher/farbchart.png)

## D · Referenz

Die Produktionsroute lädt die Referenzkamera mit `?engineV2=lagune&qualitaet=2&kamera=referenz`. Vertikales Sichtfeld 28°, lokale Augenposition (30, 36, 8), Ziel (32, 3, 33). Die quantitative Referenz hat 1.280 × 720 Pixel. Gelände, Pflanzensetzung, Sonnenrichtung und Wassermodell unterscheiden sich zwischen Produktionslagune und CPU-Referenz. Der Vergleich bei identischer Kamera enthält diese Szenenunterschiede. [Sollbild, Schattenmaske, Fehlerdefinition und Rohwerte](referenz/ERGEBNIS.md)

| MAE gegen `direct_512spp` in RGB8-Stufen | Vorher | Nachher | Änderung |
|---|---:|---:|---:|
| Ganzes Bild | 101,234 | 97,828 | −3,406 |
| Vollschatten, 153.222 Pixel | 116,183 | 119,020 | +2,837 |
| Vollschatten einschließlich Teilabschattung durch Blätter, 295.971 Pixel | 113,343 | 115,868 | +2,525 |

Die größte Abweichung vor dem Umbau beträgt 244,667 bei (820, 0). Die Engine zeigt helles Terrain. In der CPU-Szene erreicht an der dortigen Oberfläche die direkte Sonne die Vorderseite nicht. Nach dem Umbau liegt der größte Fehler bei (1146, 706) mit 240,667 Stufen. Die Engine zeigt dort Pflanzengeometrie mit RGB (6, 36, 1), während ein sehr heller Wasserpfad die Referenz auf Weiß sättigt. Die unterschiedlichen Treffer sind belegt. Der Anteil einzelner Beleuchtungsterme am Restfehler lässt sich aus einem RGB-Paar allein nicht bestimmen. [Rohwerte und Pixelklassen](referenz/werte.json)

| Engine vorher | Engine nachher | Direkt-512 |
|---|---|---|
| ![Engine vorher in der Referenzkamera](messung/vorher/lagune-referenz.png) | ![Engine nachher in der Referenzkamera](messung/nachher/lagune-referenz.png) | ![Direkt-512 nach der Referenzkurve](referenz/sollbild-direkt-512.png) |

## E und F · Ansichten, Masken und Bildzeit

Die sechs Ansichten verwenden 1.920 × 1.080 Pixel, Q2, denselben Seed pro Standort und eine feste Wasserzeit von 12 s. Maß ist das 95. von 100 aufsteigend sortierten GPU-Zeitstempelergebnissen je Ansicht. Ziel ist eine Zunahme von höchstens 0,300 ms je Ansicht. [Aufnahmeskript](messung/aufnahme.mjs)

Die Basisszene stammt aus einem separaten Export von `a78e2053`. Beide Läufe verwendeten denselben Aufnahme-Code, dieselbe Kamera je Paar, Gerätpixelverhältnis 1, 12 Aufwärm- und 7 Einschwingbilder. Nach der vom Simulationsworker gelieferten Startgeometrie wurde die Szene für die Serie festgehalten. Der Browser war sichtbar, die gemeinsame Messsperre exklusiv belegt und Netzbetrieb bestätigt. Die Messung reicht vom ersten Geometriepass bis zum letzten Ausgabepass und schließt die Zwischenzeiten auf der GPU ein. Browser-Compositor und Monitorlatenz sind eigene Größen.

| 1080p-Ansicht | p95 vorher ms | p95 nachher ms | Δ ms | Zeitbudget | Geänderte Maskenpixel | Geänderte Farbpixel |
|---|---:|---:|---:|---|---:|---:|
| Lagune Start | 2,298 | 3,092 | +0,795 | **FAIL** | 0 | 2.073.600 |
| Lagune Vordergrund | 2,412 | 3,227 | +0,815 | **FAIL** | 0 | 2.073.588 |
| Lagune Ferne | 2,369 | 5,398 | +3,029 | **FAIL** | 0 | 2.073.599 |
| Wüste Patch 01 | 3,173 | 3,355 | +0,183 | PASS | 0 | 2.073.600 |
| Wüste Patch 02 | 2,749 | 3,287 | +0,538 | **FAIL** | 0 | 2.073.600 |
| Stadt Übersicht | 0,938 | 1,227 | +0,289 | PASS | 0 | 2.073.600 |

Die 100 Proben je Ansicht belegen einen Lauf pro Stand. In der Lagunenferne beträgt die p95 des letzten Ausgabepasses nur 0,040 ms. Die p95 der je Bild berechneten Differenz zwischen gesamter GPU-Bildzeit und Summe der Passzeiten steigt dort von 0,078 auf 3,206 ms. Die Zeitstempel allein erlauben keine Zuordnung dieses Zwischenraums zu Treiber, Synchronisation oder Fremdlast. [Vorher mit Einzelzeiten](messung/vorher/messung.json) · [Nachher mit Einzelzeiten](messung/nachher/messung.json)

Eine Gegenprobe in der Startansicht untersuchte die Kosten der sRGB-Schreibansicht. Eine Versuchsfassung führte ausschließlich den letzten IEC-Transfer explizit in WGSL aus und schrieb nach UNORM. In vier abwechselnden Serien betrug die Bildzeit p95 3,100 ms (sRGB-View), 3,124 ms (WGSL), 3,138 ms (sRGB-View) und 2,502 ms (WGSL). Der Vorteil wechselte das Vorzeichen. Die Produktfassung verwendet weiterhin die geprüfte sRGB-View. Das ausgewiesene Zeitbudget bezieht sich auf die ursprüngliche vollständige Matrix. [Alle 400 Einzelproben](messung/transfervergleich.json)

**Masken PASS.** Der Vergleich dekodiert beide Masken und vergleicht Land und Pflanzen getrennt an jeder Pixelposition. Für die Stadt kennzeichnet die Positions-Textur sichtbare Geometrie gegenüber dem Hintergrund. In der Übersicht wurden keine Pflanzen gezeichnet. Die sechs Nachher-PNGs sind die neuen Farbreferenzen. Ihre Datei- und RGBA-Prüfsummen stehen beim jeweiligen Kameranamen. [Maskenzähler und neue Bezugsbilder](messung/vergleich.json) · [Nachrechnen](messung/vergleich.py)

| Kamera | Vorher | Neues Bezugsbild |
|---|---|---|
| Lagune Start | ![Lagune Start vorher](messung/vorher/lagune-start.png) | ![Lagune Start nachher](messung/nachher/lagune-start.png) |
| Lagune Vordergrund | ![Vordergrund vorher](messung/vorher/lagune-vordergrund.png) | ![Vordergrund nachher](messung/nachher/lagune-vordergrund.png) |
| Lagune Ferne | ![Ferne vorher](messung/vorher/lagune-ferne.png) | ![Ferne nachher](messung/nachher/lagune-ferne.png) |
| Wüste Patch 01 | ![Wüste Patch 01 vorher](messung/vorher/wueste-patch_01.png) | ![Wüste Patch 01 nachher](messung/nachher/wueste-patch_01.png) |
| Wüste Patch 02 | ![Wüste Patch 02 vorher](messung/vorher/wueste-patch_02.png) | ![Wüste Patch 02 nachher](messung/nachher/wueste-patch_02.png) |
| Stadt Übersicht | ![Stadt vorher](messung/vorher/stadt-uebersicht.png) | ![Stadt nachher](messung/nachher/stadt-uebersicht.png) |

## G · Adapter

Das Inventar prüft jedes Texturformat der installierten TypeScript-DOM-Deklaration auf dem Gerät. Für Texturbinding, Renderziel, Storage-Binding und beide Kopierrichtungen erzeugt es jeweils eine eigene Textur und View in einem WebGPU-Validierungsbereich. Die Rohdaten führen Adapter- und Gerätelimits sowie verfügbare und aktivierte Funktionen getrennt. [Auskunftsskript](adapter/auskunft.mjs)

| Gerät | Ergebnis |
|---|---|
| AMD Radeon RX 7900 XTX | **PASS.** Chrome 158.0.8127.89, D3D12, Gerät 0x744c. 22 Adapterfunktionen, 36 Limits, 101 Formatnamen geprüft. Davon 63 als Texture-Binding, 48 als Render-Attachment, 40 als Storage-Binding verwendbar. Maximale 2D-Ausdehnung 16.384, maximale Puffergröße 2.147.483.648 Byte. [Adapter-JSON einschließlich Speicherbereiche und Einzelproben](adapter/rx-7900-xtx.json) |
| NVIDIA RTX PRO 500 und Intel Arc Pro 140T | **NOT RUN.** Die Windows-Geräteliste dieses Rechners enthält die RX, eine integrierte AMD Radeon und einen Remote-Display-Adapter. Beide Laptop-Zielkarten sind hier nicht verfügbar. |

## Weitere Prüfungen und Reproduktion

| Prüfung | Befehl und Ergebnis |
|---|---|
| Produktbuild | **PASS** · `npm run build` aus `apps/weltraum-browser`, einschließlich TypeScript, Vite und Verifikation des auszuliefernden WASM-Artefakts. |
| Bestehende Unit-Tests | **PASS** · `node node_modules/vitest/vitest.mjs run tests/unit/lagoon-plants.test.ts tests/unit/engineV2LightBounds.test.ts tests/unit/engineV2CityMaterialMesh.test.ts --reporter=verbose`, 7 von 7 Tests. |
| Produktadresse, Partikel, Materialrückführung | **PASS** · `node ../../docs/hestia/engine-v2/phase-4/bild-1/messung/produktprobe.mjs`. Die Produktadresse lädt Q2 und die richtige Referenzkamera. Fünf Wiederholungen bestätigt. Partikel auf der RX für opakes, halbdurchsichtiges und abgelaufenes Material sowie byteidentische Wiederholung geprüft. Die sechs Wüsten-Stoffproben liefern die erwarteten Material-IDs und linearen Albedos. [Ergebnis](messung/produktprobe.json) |
| Referenz und Aufnahme | **PASS** · `aufnahme.mjs vorher\|nachher APP_ABSOLUT CHECKOUT_ABSOLUT BASIS_APP_ABSOLUT LOCK_ABSOLUT` mit Node ausführen. Frische Ausgabeordner verwenden. Danach `python vergleich.py` und die [Referenzauswertung](referenz/ERGEBNIS.md) ausführen. |
| Ursprüngliche Fehlversuche | **FAIL** · Chrome brach in der Sandbox vor der ersten Aufnahme mit Crashpad-Fehler `0x6D` ab. Beim nächsten Anlauf hielt der parallele Kerntest die Messsperre. Die ausgewerteten Läufe starteten nach Freigabe mit dem lokalen Chrome. [Startprotokoll](messung/versuch-01-sandbox/messung.json) · [Messsperre](messung/versuch-02-messsperre/messung.json) |

Die drei verwendeten Archivobjekte auf dem Berichte-Branch bei `dacbbb43` stimmen mit den ausgewerteten Git-Blobs überein. Maßgeblicher Planungsstand war die Bildspur im [Stand-Branch bei 302f9d43](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md).

### Ausführungsplan und Prüfgrenzen

1. Basis und Referenzen festlegen, Farbeingaben und Renderziele inventarisieren, Referenzformel gegen das gelieferte PNG prüfen.
2. Farbeingaben am Ladepfad umrechnen, RGB-Beleuchtung und transparente Flächen im FP16-Ziel zusammenführen, Belichtung und Kurve einmal am Ausgang ausführen.
3. Beide Stände mit festem Standort, fester Kamera und fester Wasserzeit aufnehmen. Direktsoll, Masken und Zeitbudget getrennt auswerten. Bei falschem Adapter, fehlenden Zeitstempeln oder belegter Messsperre den Lauf abbrechen.
4. Bericht und Bezugsbilder mit dem Renderer auf dem eigenen Featurebranch veröffentlichen. Die Integrationsbasis dient als Rücksprungpunkt. Die Laptopprüfung und das Zeitbudget der vier markierten Ansichten bleiben offen.
