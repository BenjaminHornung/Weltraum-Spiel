# Hestia · Farben 1 · Tonwertkurve und Belichtung

Stand: 02.12.2026. [Belegt] = Quelle/Bestand, [Gerechnet] = eigener Rechenlauf, [Annahme] = Einstellung, Messdefinition oder Empfehlung. Kennzeichen gelten für Absatz, Formel oder Tabelle. Genannte Datendateien liegen im ZIP.

## 1. Ergebnis und Empfehlung

[Annahme] **Empfehlung: bisherige Narkowicz-ACES-Näherung, feste −0,5 EV, einmal sRGB-Kodierung.** Damit bleibt die Abnahme an die Referenz gebunden. Die WGSL-Datei enthält alle Vergleichskurven; die Empfehlung gilt für diesen Enginetest.

[Belegt] Die bisherige Kurve ist bereits genau die angefragte ACES-Näherung. Es gibt deshalb fünf beschriftete Vergleichsarme, aber vier verschiedene Kurven. Die Formel steht in `hestia_pt_v2.cpp`, Funktion `displayChannel`, und im ursprünglichen Exporter. [R1, S1]

[Gerechnet] Beide Original-PNGs wurden exakt aus PFM rekonstruiert: **0 abweichende Farbkanäle**. Die Empfehlung folgt der Referenz; Farbschwächen stehen unten.

## 2. Daten und Versuch

[Belegt] Zuerst gelesen: `docs/hestia/engine-v2/STAND.md`, „Strahlenlicht“, Commit `302f9d43`. Eingangsstand des Berichte-Branches: `4dd8792e`. Details: `repository_quellen.json`. [R1, R2]

[Belegt] Eingänge: `Hestia_HDR_Referenz.zip`, `Hestia_HDR_Direkt_und_512.zip`, `Hestia_Bilder_und_Bericht.zip`; Formelprüfung zusätzlich an `Hestia_Quellen_und_Szene.zip`. Alle vier PFM: `reference_512spp`, `reference_1024spp`, `reference_2048spp`, `direct_512spp`, je 1.280 × 720. Kamerawerte aus `results/camera.json`. Archiv-/Dateihashes: `eingangsdateien.json`.

[Annahme] Arbeitsfarbraum: lineares sRGB/Rec.709, D65, entsprechend der Palettenumrechnung; PFM selbst hat kein Farbraumprofil. Für alle Kurven dieselbe EV, keine individuelle Aufhellung, Entrauschung oder HDR-Eingangsbegrenzung. Gleiche EV ergeben unterschiedliche Mitteltöne.

[Gerechnet] Alle Eingänge sind endlich und nichtnegativ; die maximale Luminanz reicht von 40,13 bis 155,61. Lichtausreißer bleiben enthalten. Die Referenzen sind verschachtelte Stichproben derselben Ansicht.

## 3. Formeln und WGSL-Zuordnung

[Annahme] Im Folgenden ist `c` das lineare PFM-RGB, `x = max(c,0) · 2^EV`, hier `EV = −0,5`. `sat` begrenzt jeden Kanal auf `[0,1]`. Die Kurven liefern anzeigelineares RGB. Für die Dateien folgt pro Kanal:

\[
S(l)=\begin{cases}12{,}92l,&l\le0{,}0031308\\1{,}055l^{1/2{,}4}-0{,}055,&l>0{,}0031308.\end{cases}
\]

**[Belegt] Bisherig und ACES-Näherung:** komponentenweise

\[
F(x)=\operatorname{sat}\frac{x(2{,}51x+0{,}03)}{x(2{,}43x+0{,}59)+0{,}14}.
\]

WGSL: `tm_legacy(x)` und `tm_aces_narkowicz(x)`. Kein zusätzlicher Faktor 0,6. Das ist der einfache Narkowicz-Fit, keine vollständige ACES-Farbpipeline. [R1, S1]

**[Belegt] Reinhard erweitert:** `Y = dot(x,(0,2126;0,7152;0,0722))` und

\[
Y_d=\frac{Y(1+Y/W^2)}{1+Y},\qquad
F(x)=\operatorname{sat}\left[x\frac{1+Y/W^2}{1+Y}\right].
\]

[Annahme] `W=4`, WGSL `tm_reinhard_extended(x)`. Die gekürzte Form ist bei Schwarz definiert. Der Kanalclamp begrenzt die Ausgabe; gesättigte Kanäle können schon vor `Y=4` weiß werden. [S2]

**[Belegt] AgX:** verwendet wird die **analytische three.js-Näherung, Default**, Commit `fa994741`. Für Spaltenvektoren:

\[
v=I A x,\quad t=\operatorname{sat}\frac{\log_2(\max(v,10^{-10}))+12{,}47393}{16{,}499999},
\]
\[
P(t)=15{,}5t^6-40{,}14t^5+31{,}96t^4-6{,}868t^3+0{,}4298t^2+0{,}1191t-0{,}00232,
\]
\[
F(x)=\operatorname{sat}\left[B\left(\max(O P(t),0)\right)^{2{,}2}\right].
\]

[Belegt] `A` wandelt Rec.709 nach Rec.2020, `B` zurück; `I` und `O` sind die AgX-Farbmatrizen. Zeilen unten, `I/O` gerundet; vollständige Werte in WGSL. [S3]

```text
A = [0.6274  0.3293  0.0433; 0.0691  0.9195  0.0113; 0.0164  0.0880  0.8956]
B = [1.6605 -0.5876 -0.0728; -0.1246 1.1329 -0.0083; -0.0182 -0.1006 1.1187]
I = [0.8566271533 0.0951212405 0.0482516061;
     0.1373189729 0.7612419906 0.1014390365;
     0.1118982130 0.0767994186 0.8113023684]
O = [1.1271005818 -0.1106066431 -0.0164939387;
    -0.1413297635  1.1578237022 -0.0164939387;
    -0.1413297635 -0.1106066431  1.2519364066]
```

[Belegt] WGSL: `tm_agx_analytic(x)`. Potenz 2,2 liefert wieder lineare Ausgabewerte; danach folgt `S`. `max` schützt Schwarz. WGSL-Matrizen werden spaltenweise konstruiert. Keine Blender-OCIO-LUT, keine zusätzlichen Looks, keine Zusage von Blender-Bildgleichheit. [S3]

**[Belegt] Khronos PBR Neutral:** `m=min(x)`, `o=m−6,25m²` für `m<0,08`, sonst `o=0,04`; `b=x−o`, `p=max(b)`. Für `p<0,76` ist `F(x)=b`, sonst:

\[
p_n=1-\frac{0{,}24^2}{p-0{,}52},\qquad
g=1-\frac1{1+0{,}15(p-p_n)},\qquad
F(x)=(1-g)b\frac{p_n}{p}+g(p_n,p_n,p_n).
\]

WGSL: `tm_pbr_neutral(x)`, Kompressionsstart 0,76, Entsättigung 0,15. Der frühe Rücksprung schützt Schwarz vor Division durch null. Der gemeinsame Offset ist Bestandteil der offiziellen Kurve. [S4]

## 4. Messdefinitionen

[Annahme] Ausgabeindikatoren für „ausgebrannt/abgesoffen“: ≥1 Kanal 255, RGB 255, RGB 0 und max(RGB) ≤4. Rundung: `floor(255·S+0,5)`. 255 kann durch Rundung entstehen und beweist kein hartes Clipping. Die CSV zählt zusätzlich Pixel mit ≥1 linearem Ausgabekanal genau 1. Monitor-Schwarzwerte sind nicht erfasst.

[Annahme] Feste manuelle Bereiche, Ursprung links oben: Sand `x=[565,720), y=[675,708)`, 5.115 Pixel; Schatten `x=[155,235), y=[360,490)`, 10.400 Pixel. Markierung: `messbereiche.jpg`. Keine automatischen Materialkennungen.

[Annahme] Farbton: kleinste OKLab-Winkeldifferenz [S5], Median/P95. RGB vorher für die Farbmessung auf `Y=0,18` normiert, ohne Clamp. Grundmenge: Eingangschroma ≥0,005. Bei Ausgangschroma <0,005 wird nur der Farbton ausgelassen; Anzahl in der CSV. Chroma-Verhältnisse schließen entsättigte Ausgänge ein. Die Schwelle ist kein Wahrnehmbarkeitsbeleg.

[Annahme] Schattenkontrast: `C=(P90(Yd)−P10(Yd))/(P90(Yd)+P10(Yd))`; `Δ8=255·[S(P90)−S(P10)]`. Gemessen wird die Helligkeitsspanne im Ausschnitt mit Stoffwechseln und Kanten, kein isolierter Detailerhalt.

## 5. Ergebnisse

[Gerechnet] Hauptbild `reference_2048spp`, je 921.600 Pixel. Anteile in Prozent; vollständige Zahlen aller 20 Kombinationen stehen in `messwerte.csv`.

| Kurve | ≥1 Kanal 255 | RGB 255 | RGB 0 | max(RGB) ≤4 |
|---|---:|---:|---:|---:|
| Bisherig | 0,0279 | 0,0003 | 0,0029 | 0,6597 |
| Reinhard erweitert | 0,0447 | 0,0001 | 0,0000 | 0,0228 |
| ACES-Näherung | 0,0279 | 0,0003 | 0,0029 | 0,6597 |
| AgX analytisch | 0,0023 | 0,0000 | 0,0191 | 0,6723 |
| PBR Neutral | 0,0022 | 0,0000 | 0,0000 | 0,0547 |

[Gerechnet] Sandfarbton, Sandchroma bei gleicher Luminanz und Schattenbereich desselben Bildes. Alle 5.115 Sandpixel sind bei allen Kurven für die Farbtonmessung gültig.

| Kurve | Sand Δh Median / P95 | Chroma Ausgang/Eingang | Schatten C | Schatten Δ8 |
|---|---:|---:|---:|---:|
| Bisherig | 5,52° / 6,25° | 0,764 | 0,359 | 19,70 |
| Reinhard erweitert | 0,00° / 0,00° | 1,000 | 0,243 | 14,04 |
| ACES-Näherung | 5,52° / 6,25° | 0,764 | 0,359 | 19,70 |
| AgX analytisch | 3,31° / 3,38° | 0,593 | 0,330 | 20,63 |
| PBR Neutral | 0,41° / 0,50° | 1,116 | 0,303 | 14,47 |

[Gerechnet] Reinhard erhält den Sandfarbton, hat aber mehr helle Endpunktpixel. Neutral erhöht das normierte Sandchroma um 12 %, AgX senkt es um 41 %. Daraus folgt kein allgemeiner Bildsieger.

[Gerechnet] Direktbild: bei jeder Kurve 0,00521 % mit ≥1 Kanal 255. RGB 0: bisherig/ACES 0,01855 %, Reinhard 0,00011 %, AgX 0,10373 %, Neutral 0,00054 %. Alle 512/1.024-Ergebnisse stehen separat in der CSV; keine Mittelwertung über diese vier abhängigen Bilder.

[Belegt] Kein freier Himmel im Kamerabild. Lineare Himmelswerte: Horizont `(0,26;0,34;0,45)`, Zenit `(0,12;0,24;0,45)`. [R1]

[Annahme] Ergänzung: genau diese Farben als synthetische Probe bei −0,5 EV sowie +3 EV, also 3,5 Blenden Abstand. [Gerechnet] Farbtonabweichung bei −0,5 EV und beim hellen Zenit; letzte Spalte zeigt zugleich dessen Chroma-Verhältnis:

| Kurve | Horizont −0,5 EV | Zenit −0,5 EV | Zenit +3 EV: Δh / Chroma |
|---|---:|---:|---:|
| Bisherig | 4,84° | 6,31° | 26,12° / 0,139 |
| Reinhard erweitert | 0,00° | 0,00° | 23,29° / 0,638 |
| ACES-Näherung | 4,84° | 6,31° | 26,12° / 0,139 |
| AgX analytisch | 5,15° | 6,56° | 10,83° / 0,227 |
| PBR Neutral | 0,74° | 2,53° | 3,40° / 0,607 |

[Gerechnet] Heller Horizont bei ACES: Chroma-Verhältnis 0,087, Farbton ungültig. Daten: `himmel_synthetisch.csv`. Bilder: fünf verlustlose WebP (2.048er-Referenz) und 15 JPEG (Direkt/512/1.024); Messung vor Kompression.

## 6. Feste und automatische Belichtung

[Annahme] Für Abnahmetests feste −0,5 EV: Automatik gleicht Lichtunterschiede teilweise aus. Für wechselnde Beleuchtung optional:

\[
L=2^{\mathrm{Mittel}\{\log_2(\max(\operatorname{clamp}(Y,P1,P99),10^{-6}))\}},
\]
\[
E_* = \operatorname{clamp}(\log_2(k/L),-6,+4),\quad
E_{neu}=E+(E_*-E)(1-e^{-\Delta t/\tau}).
\]

[Annahme] Messung vor Belichtung/Tonwertkurve, ohne UI. P1/P99 begrenzen Ausreißer auf die Perzentilwerte. Start `E=−0,5`; `τ=0,35 s` bei sinkendem EV, sonst `1,5 s`. Bei Kalibrierung und Laufzeit denselben Belichtungsmesser verwenden.

[Gerechnet] Referenz: `L=0,1172107868`, `k=L·2^(−0,5)=0,08288054214`. Dagegen ergäbe `k=0,18` schon +0,6189 EV, also 1,1189 Blenden mehr. Mit kalibriertem k würde das Direktbild auf −0,1574 EV angehoben; 512/1.024-Referenzen ergeben −0,4982/−0,4990 EV. Daten: `belichtungsmesser.csv`.

[Annahme] k, Zeitkonstanten und Grenzen gelten als Lagunen-Vorschlag. Die Sprungprobe skaliert dasselbe Bild um ±4 EV und startet jeweils bei −0,5 EV.

[Gerechnet] Sprungantwort mit der empfohlenen ACES-Kurve:

| Szenenänderung | Bei fester EV | Auto-Ziel | τ | 95 % des EV-Wegs erreicht |
|---|---|---:|---:|---:|
| 16× heller | 9,3853 % mit ≥1 Kanal 255 | −4,5 EV | 0,35 s | 1,049 s |
| 16× dunkler | 44,5142 % mit max(RGB) ≤4 | +3,5 EV | 1,5 s | 4,494 s |

[Gerechnet] Nach drei Zeitkonstanten verbleiben 0,199 EV Fehler. Mischgewichte bei 60 Hz: 0,04650/0,01105. Die Formel nutzt die tatsächliche Bilddauer. Kurve/Daten: `belichtung.png`, `belichtung_sprung.csv`. Der Versuch prüft die definierte Sprungantwort, keine Kamerafahrt.

## 7. HDR-Anzeige im Browser

[Belegt] Chrome dokumentiert seit 129 (September 2024) HDR-Canvas: `format:"rgba16float"`, `toneMapping:{mode:"extended"}`. Werte über normalem Weiß sind möglich; die sichtbare Grenze hängt von Display, System und Browser ab. `extended` wählt keine kreative Kurve. `display-p3` allein bedeutet kein HDR. [S6, S8]

[Belegt] Seit Chrome 155/156 (Oktober 2026) gibt es zusätzlich `srgb-linear`/`display-p3-linear` für lineare Ausgabe. `srgb`/`display-p3` erwarten sRGB-Kodierung; Float-Speicherung erledigt sie nicht. Eine `-srgb`-Renderansicht kann die Kodierung beim Schreiben übernehmen. [S7, S8]

[Belegt] `getConfiguration()` zeigt die Konfiguration, `(dynamic-range: high)` die Fähigkeit, keinen aktiven HDR-Modus oder garantierte Spitzenhelligkeit. [S9, S10]

[Annahme] Zunächst SDR verwenden. Späteres HDR erhält Lichtspitzen über Referenzweiß; nach Begrenzung auf `[0,1]` sind sie verloren. UI-Weiß bleibt Referenzweiß. Diese Bilder und Sollwerte gelten für SDR.

## 8. Engine-Vertrag und 20 Sollwerte

[Belegt] `hestia_tonemap_linear(c)` enthält −0,5 EV und die Kurve; `hestia_tonemap_srgb(c)` zusätzlich `S`. Zweite Funktion für UNORM-Ansicht und Canvas `srgb`; erste für automatisch kodierende `-srgb`-Ansicht oder `srgb-linear`. Lichtmischung vorher durchführen. [S8; WGSL-Datei]

[Gerechnet] Eingabe `c=(g,g,g)` vor Belichtung; Sollwerte je Kanal. Volle Genauigkeit: `grau_20_sollwerte.csv`. Float-Prüftoleranz absolut `1e−5`, Bytewerte zusätzlich zur Orientierung.

| g | Linear nach Kurve | sRGB | 8 Bit |
|---:|---:|---:|---:|
| 0 | 0.000000000 | 0.000000000 | 0 |
| 0.0001 | 0.000015237 | 0.000196867 | 0 |
| 0.0005 | 0.000077886 | 0.001006291 | 0 |
| 0.001 | 0.000160009 | 0.002067316 | 1 |
| 0.002 | 0.000336883 | 0.004352534 | 1 |
| 0.005 | 0.000967102 | 0.012494960 | 3 |
| 0.01 | 0.002339899 | 0.030231493 | 8 |
| 0.02 | 0.006223644 | 0.072087968 | 18 |
| 0.04 | 0.018007295 | 0.142859082 | 36 |
| 0.08 | 0.053706756 | 0.256959234 | 66 |
| 0.125 | 0.105435781 | 0.358203636 | 91 |
| 0.18 | 0.174802512 | 0.455090602 | 116 |
| 0.25 | 0.261497352 | 0.548296075 | 140 |
| 0.5 | 0.497215209 | 0.733519846 | 187 |
| 1 | 0.720132177 | 0.865112399 | 221 |
| 2 | 0.867687946 | 0.939421743 | 240 |
| 4 | 0.948989090 | 0.977233544 | 249 |
| 8 | 0.990794424 | 0.995942464 | 254 |
| 16 | 1.000000000 | 1.000000000 | 255 |
| 64 | 1.000000000 | 1.000000000 | 255 |

[Gerechnet] Alle fünf WGSL-Arme liefen gegen Float64 mit 2.081 RGB-Proben: wgpu-py 0.33.0, llvmpipe/CPU, OpenGL. Größter linearer Fehler: Bestandskurve `2,24e−7`, 20 Grauwerte `5,41e−8`; AgX `2,01e−5` bei Toleranz `1e−4`. Alt=ACES. Beleg: `wgsl_pruefung.json`. Keine Zielgeräte-/Browsermessung.

## Quellen

[Belegt] Primärquellen, Abruf 02.12.2026; Versionen und Hashes auch in `data/quellen.json`:

- [R1: Eingangsarchive, Commit 4dd8792e](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/4dd8792e2c1cdcb76e77ec50fa347b3038f3f2f2).
- [R2: Projektstand, Commit 302f9d43](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md).
- [S1: Narkowicz, ACES-Fit, 06.01.2016](https://knarkowicz.wordpress.com/2016/01/06/aces-filmic-tone-mapping-curve/).
- [S2: Reinhard et al., 2002, Gleichung 4](https://w3.impa.br/~lvelho/ip02/papers/reinhard/tonemap.pdf).
- [S3: three.js, gepinnter AgX-Shader](https://github.com/mrdoob/three.js/blob/fa99474176261c42213f4faebd6b7aa749d91a65/src/renderers/shaders/ShaderChunk/tonemapping_pars_fragment.glsl.js).
- [S4: Khronos PBR Neutral, Spezifikation](https://github.com/KhronosGroup/ToneMapping/blob/180b1a7bddec33f73fe41712a2963cc3ad8e5547/PBR_Neutral/README.md).
- [S5: Ottosson, OKLab, 2020; Matrizen 2021](https://bottosson.github.io/posts/oklab/).
- [S6: Chrome 129, 17.09.2024](https://developer.chrome.com/blog/new-in-webgpu-129).
- [S7: Chrome 155/156, 15.10.2026](https://developer.chrome.com/blog/new-in-webgpu-155-156).
- [S8: WebGPU-Entwurf, 16.11.2026, §§3.11/21.4](https://www.w3.org/TR/2026/CRD-webgpu-20261116/) und [HTML, Canvas-Farbräume](https://html.spec.whatwg.org/multipage/canvas.html#colour-spaces-and-colour-correction).
- [S9: Chrome 131, 06.11.2024](https://developer.chrome.com/blog/new-in-webgpu-131).
- [S10: Media Queries 5, 19.02.2026, §6.5](https://www.w3.org/TR/2026/WD-mediaqueries-5-20260219/#dynamic-range).

## Nicht gemacht

[Belegt: Arbeitsumfang] Kein Engine-Einbau, neues Pfadverfolgen oder Ändern anderer Repo-Dateien. Keine echte Himmelansicht, weiteren Biome, Benutzerwertung, bewegte Belichtung oder HDR-Monitorprüfung. Keine Zielgerätezeiten. Kein vollständiger Blender-/ACES-Abgleich, automatische Stoffmaske, lokale Tonwertkurve, Entrauschung oder Materialabstimmung.