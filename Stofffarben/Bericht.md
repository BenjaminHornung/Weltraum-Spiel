# Hestia · Farben 2 · Stofffarben für Wüste und Stadt

**[Belegt] Stand: 02.12.2026.** CPU-Versuch, Zelle 0,125 m. Lieferung: Palette, WGSL, Bilder und Rechner. Dateipfade gelten im entpackten ZIP.

**[Annahme] Kennzeichnung:** Belegt = Quelle/Eingabedaten; Gerechnet = eigener Rechner; Annahme = gewählter Wert, Modell oder Empfehlung.

## 1. Antwort auf die Frage

**[Gerechnet]** Zellvariation erzeugt im Mittel 1,62 % Nachbarkontrast in Wüste A und 1,66 % in B, vorher jeweils 0 %. Die mittlere Bildhelligkeit ändert sich um +0,00092 beziehungsweise −0,00312.

**[Gerechnet]** Zum Konzept gibt es keinen durchgehenden Gewinn: Gegen die große Fläche wächst der mittlere RGB-Abstand leicht; gegen helle Bodenstellen wird A etwas näher, B ferner. Kein bestandener Bildabgleich.

**[Annahme]** Die Palette eignet sich als Ausgangspunkt. Für den Bildabgleich braucht es dieselbe Szene, Kamera und endgültige Tonwertkurve. Farbzufall ersetzt keine Formen, Pflanzen oder Beleuchtung.

## 2. Gelesene Eingaben und Zuordnung

**[Belegt]** Zuerst gelesen: „Biome, zweite Runde“ und „Paket 3.3“ in [STAND.md, 302f9d43](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md). Gelände und Konzeptbild: Berichte-Stand `4dd8792e`; Stadtstoffe: [city-block.json, a78e2053](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/apps/weltraum-browser/src/engine-v2/city/city-block.json). Herkunft und SHA-256: `inputs/provenance.json`.

**[Gerechnet]** Beide NPZ-Dateien haben 128 × 512 × 512 Einträge in der Reihenfolge **y,z,x**. Belegt sind 12.455.943 Zellen in A und 17.535.642 in B. Tatsächlich vorhanden sind nur Luft 0, Fels 1 und Sand 3. Die Weltursprünge in Zellen sind A `(2416,512,1872)` und B `(1072,512,3712)`. Material und Varianten wurden unverändert gelesen.

**[Belegt]** Die Stoffnummern der beiden Datenquellen bedeuten Verschiedenes. `palette.json` trennt deshalb die Namensräume:

| Stoff | Biom-ID | Stadt-ID |
|---|---:|---:|
| Sandstein/Fels | 1 | – |
| Sand | 3 | – |
| Geröll | 4 | – |
| Erde | 2 | 7 |
| Beton | – | 1 |
| Stahl | – | 2 |
| Glas | – | 3 |
| Ziegel | – | 4 |
| Holz | 10 | 5 |
| Asphalt | – | 6 |

**[Annahme]** Geröll und Holz sind mit zugeordnet, aber nicht in A/B gerechnet. Für Luft, Pflanzen und weitere Biomstoffe gibt es keine stille Ersatzfarbe.

## 3. Stofffarben und echte Rückstrahlwerte

**[Belegt]** Epic führt gemessene nichtmetallische Grundfarb-Intensitäten von 0,36 für Wüstensand, 0,13 für Erde sowie 0,02 und 0,08 für frischen und gealterten Asphalt auf. Für Eisen nennt die Tabelle RGB `(0,560; 0,570; 0,580)` [Q1]. Diese Metallfarbe ist die Reflexion bei senkrechtem Einfall, F0, keine diffuse Farbe.

**[Belegt]** Die TU Berlin liefert Messspektren für Beton, Ziegel und Holz [Q2], ohne ausdrücklich isolierten Diffusanteil. Die Eiche ist lackiertes Innenholz. **[Gerechnet]** Integration von 380–780 nm mit D65 und CIE-1931-2° [Q3], perfekter Reflektor Y=1, danach XYZ→linear sRGB. Die Interpolation auf 1 nm erhöht die Messauflösung nicht. Verwendet werden die Spektralspalten statt der offenbar vertauschten Integralzeile der Steinproben im PDF.

**[Annahme]** Gesamtreflexion wird für Beton, Ziegel und Holz als matte diffuse Näherung übernommen, ohne zusätzlichen Glanz im CPU-Bild. Mit späterem Glanz muss die Energieaufteilung neu abgestimmt werden.

**[Belegt]** Eine helle reale Sandsteinprobe erreicht 0,55660 im Grünband und 0,60285 im Rotband [Q4]. Das sind Kamerabänder, keine sRGB-Kanäle. **[Annahme]** Die hier gewählte dunklere, warme Sandsteinfarbe und ihr Bereich sind deshalb eine gestalterische Auswahl mit Messanker, keine nachgemessene Farbe des Hestia-Felsens.

**[Gerechnet]** `Y=0,2126 R+0,7152 G+0,0722 B`, linear und unbeleuchtet. **[Annahme]** Alle Bereiche sind gewählte Grenzen dieses Zustands, keine universellen Messintervalle. RGB-Kanalgrenzen stehen in der JSON-Datei.

| Stoff/Zustand | Grundfarbe RGB linear | Y | Herkunft der Grundfarbe | gewählter Y-Bereich |
|---|---|---:|---|---|
| trockener Sand | 0,480; 0,345; 0,150 | 0,3596 | Annahme, Intensität an Q1 angelehnt | 0,28–0,48 |
| warmer Sandstein | 0,420; 0,315; 0,190 | 0,3283 | Annahme, Messanker Q4 | 0,25–0,60 |
| Sandsteingeröll | 0,357; 0,268; 0,162 | 0,2791 | Annahme, dunklere Sandsteinwahl | 0,20–0,50 |
| trockene Erde | 0,180; 0,120; 0,065 | 0,1288 | Annahme, Intensität an Q1 angelehnt | 0,07–0,20 |
| Beton, mittelporig | 0,50764; 0,50326; 0,45751 | 0,5009 | Gerechnet aus Q2/Q3 | 0,35–0,56 |
| roter Ziegel | 0,21133; 0,09146; 0,06170 | 0,1148 | Gerechnet aus Q2/Q3 | 0,08–0,22 |
| Holz, Eichen-Näherung | 0,45213; 0,27850; 0,13681 | 0,3052 | Gerechnet aus Q2/Q3, Übernahme Annahme | 0,15–0,40 |
| gealterter Asphalt | 0,045; 0,048; 0,052 | 0,0477 | Annahme zwischen den Ankern Q1 | 0,02–0,10 |
| blanker Stahl | 0,560; 0,570; 0,580 | 0,5686 | Annahme: Eisen-F0 aus Q1 für Stahl | F0-Kanäle 0,50–0,65 |
| klares Glas, 6 mm | 0,95917; 0,95917; 0,95917 | 0,9592 | Gerechnet: innere Transmission; Neutralton Annahme | innere Transmission 0,94–0,99 |

**[Belegt]** Pilkington nennt für Floatglas `n=1,523` bei 589,3 nm sowie für klares 6-mm-Glas sichtbare Transmission 0,88 und Reflexion 0,08 [Q5]. **[Gerechnet]** Daraus folgt `F0=((n−1)/(n+1))²=0,042970` je Grenzfläche. Mit innerer Transmission `t=0,959165` ergibt das Plattenmodell einschließlich Mehrfachreflexion `T=(1−F0)²t/(1−F0²t²)=0,88` und R≈0,07924.

**[Annahme]** Glas: diffuse Farbe 0, F0 und Transmission getrennt. Neutralton und optische Dicke 6 mm sind Modellwahlen; die Scheibe darf nicht je 0,125-m-Zelle erneut angewandt werden. Lack und Rost brauchen andere Oberflächenwerte als blanker Stahl.

**[Belegt]** Farbtafel im ZIP: `images/palette_uebersicht.png`, ohne Licht, mit getrennt bezeichnetem Metall und Glas.

## 4. Zellvariation ohne feste Farbkachel

**[Annahme]** Eingaben sind globale ganzzahlige Herkunftskoordinaten, fester Seed, Stoffparameter und vorhandene Varianten-ID. Die Originalkoordinaten müssen beim Ablösen eines Bruchstücks erhalten bleiben. Kamera, Zeit und Bildschirmauflösung kommen nicht in die Farbberechnung.

**[Gerechnet]** Ein 32-Bit-Hash mischt die Koordinaten. Grobe Felder teilen negative Koordinaten nach unten. Acht Gitterwerte werden über 32 Zellen, also 4 m, interpoliert. Hinzu kommen Zellrauschen und ein Farbtonvektor mit Y≈0:

`Farbe = Grundfarbe × (1 + a·fein + b·grob + c·Schicht) + Y × d·Farbton × (1; −0,196309; −1)`

**[Annahme]** Die Stärke bleibt klein. Beim Sand gelten a=0,05, b=0,10, d=0,03 und keine Schichten. Beim Fels gelten a=0,035, b=0,08, d=0,025 und c=0,12. Die vorhandenen Varianten 1/2/3 bedeuten dunkel/neutral/hell. Variante 0 und unbekannte IDs bleiben neutral. Es werden keine zweiten prozeduralen Bänder darübergelegt. Fehlen Varianten, bietet die Funktion einen getrennten Fallback mit leicht verschobenen, gehashten Höhenschichten. Er ist in den Wüstenbildern nicht aktiviert.

**[Gerechnet]** 150.000 Koordinatenpaare mit Versatz 16/32/64/512/4.096 Zellen in allen Achsen: kein gleicher vollständiger Hash. CPU-Wiederholung und Aufteilung: bytegleich. 10.192 Koordinaten inklusive i32-Grenzen stimmen mit einem unabhängigen skalaren Hash überein. Reine Farbtonverschiebung: Y-Änderung höchstens 1,71×10⁻⁸. Belege: `checks/variation_checks.json`; kein Beweis gegen jede Wiederholung.

**[Belegt]** Der endliche Hash kann Kollisionen haben. Geländewellen und vorhandene Variantenfolgen bleiben bestehen; Farbzufall entfernt keine geometrischen Muster. WGSL definiert den Ganzzahlüberlauf [Q7].

**[Annahme]** `hestia_color(globalCell, variantId, params)` je Materialzelle anwenden, auch auf zusammengefassten Netzflächen. Physikalische Stoffwerte bleiben unberührt.

## 5. CPU-Vorschau

**[Annahme]** Vorher bedeutet **dieselbe vorgeschlagene Palette, eine Farbe je Stoff**, Nachher bedeutet diese Palette plus Variation. So wird nur die Variationsregel verglichen. Dies ist kein Vergleich gegen einen alten Engine-Screenshot. Die ursprünglichen sRGB-Farben beider Quellen bleiben in `palette.json` dokumentiert.

**[Gerechnet]** C++ durchläuft die NPZ-Zellen samt Hohlräumen. Ein gemeinsamer Treffer-, Normalen- und Schattenpuffer wird für beide Farbfassungen benutzt. Vier Teilpixel werden linear in HDR gemittelt; Ausgabe 1.200 × 800 Pixel je Einzelbild.

**[Annahme]** Einfache Beleuchtung: Sonnenrichtung `normalize(−0,55; 0,82; 0,20)`, Sonnenstärke E/π `(3,4; 3,2; 2,8)`, gleichförmiger oberer Himmel `(0,55; 0,70; 1,00)`. Für eine Normale n liefert der Himmel den Anteil `(1+n.y)/2`. Keine Verdeckung des Himmels, kein Rückstrahllicht. Außerhalb des gelieferten Ausschnitts steht keine weitere Geometrie, auch nicht für Sonnenschatten. Kamera und Belichtung sind offengelegte Wahlen in `metrics.json`.

**[Gerechnet]** Nach der linearen Beleuchtung folgt genau einmal `T(c)=c/(1+c)` je RGB-Kanal bei Belichtung 1. Danach erfolgt die sRGB-Kodierung nach [Q6]. Auch das Mitteln der Teilpixel liegt vor der Tonwertkurve. Es gibt keine automatische Belichtung, keine nachträgliche Farbkorrektur und keine generierten Bildinhalte.

**[Belegt]** Vergleichstafeln im ZIP: `images/wueste_a_vergleich.png` und `images/wueste_b_vergleich.png`, jeweils links ohne und rechts mit Variation.

**[Belegt]** Vier Einzelbilder: `images/wueste_{a,b}_{vorher,nachher}.png`. Zwei Detailbilder vergrößern denselben Ausschnitt. Pflanzeninstanzen wurden nicht geladen.

## 6. Kennzahlen

### Benachbarte Zellen

**[Gerechnet]** Gezählt sind jeweils zwei über eine Seite benachbarte, zur Luft freiliegende Zellen desselben Stoffs; jedes Paar einmal. Verwendet wird unbeleuchtetes lineares Y. Maß: `C=|Y₁−Y₂|/(Y₁+Y₂)`. Künstliche Schnittflächen am Rand des Datenblocks werden nicht als freie Außenfläche behandelt. Unterschiedliche Stoffe werden hier ausgeschlossen, damit Materialwechsel den Variationskontrast nicht verfälschen.

| Gerechnet | Paare | Mittel vorher | Mittel nachher | 95-%-Wert nachher | Maximum nachher |
|---|---:|---:|---:|---:|---:|
| A | 393.912 | 0 % | 1,618 % | 3,833 % | 11,761 % |
| B | 335.618 | 0 % | 1,656 % | 3,869 % | 13,807 % |

**[Gerechnet]** Hohe Einzelwerte liegen an Felsvariantenwechseln. Beim Sand allein beträgt der Mittelwert 1,674 % in A und 1,665 % in B. Auf den tatsächlich freiliegenden Zellen bleibt Sand-Y zwischen 0,3072 und 0,4130, Fels-Y zwischen 0,2534 und 0,3994. Kein Farbkanal musste dort begrenzt werden. Weitere 20.000 Koordinaten je Stoff liegen innerhalb der angegebenen Bereiche; Rohdaten stehen in `checks/palette_checks.json`.

### Mittlere Farbe gegen das Konzept

**[Annahme]** Vor der Messung wurden fünf Bodenrechtecke im Wüstenfeld des Konzeptbildes gewählt: zusammen 6.118 Pixel. Die Auswahl besteht überwiegend aus hellen nahen Bodenstellen. Zusätzlich wird das ganze untere Rechteck `(18,220)` bis exklusiv `(754,467)` ausgewertet, 181.792 Pixel einschließlich Pflanzen. Exakte Rechtecke und die sichtbare Auswahl liegen in `inputs/concept_selection.json` und `images/konzept_messbereiche.png`.

**[Gerechnet]** Bei den Renderbildern zählen alle vollständig vom Gelände bedeckten Pixel, ohne Himmel und künstliche Blockschnittflächen: 530.246 in A, 540.738 in B. Die PNG-Werte werden vor dem Mitteln aus sRGB zurück in lineare Anzeigewerte gewandelt. Diese Werte enthalten weiterhin Beleuchtung und Tonwertkurve. Sie sind keine gemessenen Stoff-Albedos.

| Gerechnet: Bildbereich | mittleres RGB, Anzeige linear | mittleres Y |
|---|---|---:|
| Konzept: gewählte Bodenstellen | 0,7626; 0,5971; 0,3133 | 0,6118 |
| Konzept: unteres Rechteck mit Pflanzen | 0,4710; 0,3325; 0,1591 | 0,3494 |
| A vorher | 0,4021; 0,3440; 0,2079 | 0,3466 |
| A nachher | 0,4021; 0,3451; 0,2096 | 0,3475 |
| B vorher | 0,4075; 0,3457; 0,2050 | 0,3487 |
| B nachher | 0,4033; 0,3428; 0,2036 | 0,3456 |

**[Gerechnet]** Der euklidische Abstand dieser mittleren linearen RGB-Vektoren gegen die Bodenstichprobe beträgt A 0,4529→0,4519 und B 0,4483→0,4537. Gegen das untere Rechteck beträgt er A 0,0852→0,0864 und B 0,0794→0,0816. Das Maß ist kein Delta-E und nicht wahrnehmungsgleich gewichtet.

**[Annahme]** Diese Vergleiche beschreiben den Eindruck der ausgewählten Bilder. Sie isolieren keinen Palettenfehler: Im Render-Mittel stehen auch schattige Felsseiten, die Bodenstichprobe im Konzept ist heller, und das große Konzeptrechteck enthält Pflanzen und andere Geometrie. Ein ähnliches Y des großen Rechtecks beweist deshalb keine ähnliche Bildqualität. Die Beleuchtung wurde nicht auf diese Mittelwerte eingeregelt.

## 7. Nachrechnen und Quellen

**[Belegt]** Mitgeliefert: originale NPZs, Stofftabellen, Konzeptbild, Quellenwerte und Lizenzen. Nachrechnen mit Python 3, NumPy 2, Pillow und `g++` für C++17: `python reproduce.py`. Palette: `python make_palette.py`. Spektren: `python evidence/integrate_reflectance.py`, ohne Netzabruf. Temporäre Rechendateien: `.cache/`.

**[Belegt]** Quellen, abgerufen am 02.12.2026:

- **Q1:** [Epic, Physically Based Materials, Abschnitt Base Color](https://dev.epicgames.com/documentation/en-us/unreal-engine/physically-based-materials?application_version=4.27), ohne Seitendatum.
- **Q2:** [Rudawski, Aydınlı, Broszio, TU Berlin](https://doi.org/10.14279/depositonce-11893.2), 01.06.2021, Version 2 vom 07.04.2022. Originalspektren unter CC BY 4.0.
- **Q3:** CIE 2019, [1931-2°-Farbwertfunktionen](https://doi.org/10.25039/CIE.DS.xvudnb9b) und [Normlicht D65](https://doi.org/10.25039/CIE.DS.hjfjmt59). CSVs unter CC BY-SA 4.0; Attribution und geprüfte Hashes in `evidence/ATTRIBUTION.md`.
- **Q4:** [Fox, Osmond, Peters, Tabelle 14](https://doi.org/10.3390/cli6030056), 25.06.2018. Gemessene Spektralbänder, keine solare Gesamtalbedo.
- **Q5:** Pilkington [ATS-129, Seite 2](https://www.pilkington.com/-/media/pilkingtonredesign/downloads/usa/architectural/technical-bulletins/ats-129---properties-of-soda-lime-silica-float-glass.pdf), 09/2026; [GL065, Seite 2](https://assetmanager-ws.pilkington.com/fileserver.aspx?cd=cd&cmd=get_file&ref=GL065), 09/2018.
- **Q6:** [W3C, CSS Color 4, sRGB-Übertragung](https://www.w3.org/TR/css-color-4/#color-conversion-code).
- **Q7:** [W3C, WGSL, Integer Types](https://www.w3.org/TR/2026/CRD-WGSL-20261128/#integer-types), 28.11.2026.

## Nicht gemacht

- **[Belegt]** Keine Engine-Datei geändert, keine Integration in Rust, WASM oder den WebGPU-Renderer.
- **[Belegt]** WGSL am Quelltext geprüft, aber nicht kompiliert oder auf einer GPU ausgeführt; keine behauptete Bitgleichheit der GPU-Fließkommafarben und keine GPU-Zeitmessung.
- **[Belegt]** Keine Stadtansicht gerendert, keine Glasbrechung oder Metallspiegelung als Bild geprüft.
- **[Belegt]** Keine Pflanzen, keine Fernwelt, kein Rückstrahllicht, keine Himmelsverdeckung, kein Wetter und keine neue Geometrie.
- **[Belegt]** Keine Rekonstruktion echter Albedo aus dem Konzeptbild und kein Beweis völliger Musterfreiheit.
