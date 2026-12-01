# WebGPU für eine eigene 3D-Voxelengine unter Windows

## Recherchestand und Einordnung

**Stichtag: 1. Dezember 2026.** Der Zeitraum bis zum 31. Dezember 2026 liegt noch in der Zukunft. Dieser Bericht beschreibt öffentlich belegte Funktionen und Veröffentlichungen bis zum Stichtag, keine zugesagten Dezember-Releases. Zielplattform sind aktuelle stabile Versionen von Chrome und Edge unter Windows mit Hardwarebeschleunigung, normalerweise über Chromium/Dawn und D3D12.

**Ergebnis:** Eine lineare HDR-Pipeline, echtes HDR-Canvas, TAA, temporales Upscaling und freie FSR-WGSL-Implementierungen sind bereits möglich. Die wesentlichen Grenzen liegen bei direkter Kontrolle der Bildausgabe, offizieller Einbindung der Hersteller-SDKs und Hardware-Raytracing. Für 1440p existieren konkrete Windows-WebGPU-Zeitmessungen; für 4K wurde bei den untersuchten WGSL-Upscalern keine entsprechend dokumentierte Browsermessung gefunden.

Kennzeichnungen:

- **Belegt:** Primärquelle, veröffentlichter Quellcode, Spezifikation oder dokumentierter Fremdversuch.
- **Abgeleitet:** Eigene technische Schlussfolgerung beziehungsweise Empfehlung aus diesen Grundlagen.
- **Offen:** Keine passende öffentliche Messung oder keine Prüfung auf dem tatsächlichen Rechner.

Es wurden keine eigenen Laufzeitmessungen auf den drei Ziel-GPUs durchgeführt. Veröffentlichte Messungen sind entsprechend bezeichnet. Eine Shaderkompilierung, eine API-Freigabe und eine gelungene Anzeige auf einem konkreten Monitor sind unterschiedliche Nachweise.

## 1. Übersicht: geht heute / geht mit Schalter / geht nicht

| Funktion im normalen Browser | Status am Stichtag | Evidenz und Grenze |
|---|---|---|
| Lineare Beleuchtung in HDR-Zwischentexturen | **Geht heute** | `rgba16float` ist regulär nutzbar. FP16-Speicherung verlangt keine FP16-Shaderarithmetik. [S01] |
| HDR-Canvas mit Helligkeiten oberhalb SDR-Weiß | **Geht heute** | `rgba16float` und `toneMapping: { mode: "extended" }`; Chrome seit 129. Monitor, Windows-HDR-Modus und Ausgabekette müssen passen. [S02] |
| `srgb-linear` und `display-p3-linear` als Canvas-Farbräume | **Geht heute** | Chrome 155, Edge 155; Edge-Veröffentlichung 8.10.2026. [S03], [S04] |
| Float32-Texturen filtern oder mit ihnen blenden | **Geht heute, optional** | `float32-filterable` und `float32-blendable` müssen vom Adapter angeboten und angefordert werden. Kein Browser-Experiment nötig. [S05], [S06] |
| TAA, TAAU und FSR1 in WGSL | **Geht heute** | Freie Implementierungen vorhanden; FSR1 selbst ist rein räumlich. [S10], [S11], [S12] |
| FSR2-/FSR3-Upscaling als Community-Port | **Geht heute, mit Integrationsvorbehalt** | Echter WGSL-Port vorhanden. Umfangreiche Windows-Browserprüfung und Produktionsleistung des neuesten Ports bleiben offen. [S14], [S15] |
| Selbst berechnete Zwischenbilder bei schneller Ausgabeschleife | **Technisch heute möglich** | Eigene Shaderverfahren; Browserprojekte belegen das Prinzip für Video. Für diese Voxelengine noch kein Leistungs- oder Latenznachweis. [S22], [S23] |
| Garantiert 120 sichtbare Bilder/s aus zwei Ausgaben pro 60-Hz-Callback | **Geht nicht auf diese Weise** | GPU-Einreichung und sichtbare Präsentation sind getrennt. Es gibt keinen Seitenaufruf für exklusives Present oder eine eigene Swapchain. [S01], [S20] |
| Offizielle DLSS-, XeSS- und FSR4-SDKs direkt aus einer Webseite | **Geht nicht über die öffentliche Browser-API** | Native Geräte-, Ressourcen- und Integrationsschnittstellen fehlen. [S24], [S25], [S26] |
| Hersteller-Frame-Generation samt Swapchain und Pacing | **Geht nicht direkt** | Ein Shaderport allein ersetzt die native Präsentationsintegration nicht. [S24], [S27] |
| Hardware-Raytracing über DXR/Vulkan-RT in Chrome/Edge-WebGPU | **Geht nicht über die veröffentlichte API** | Kein standardisierter, ausgelieferter Zugriff auf BLAS/TLAS oder Ray Queries. Eigene Software-Traversierung in WGSL geht. [S01], [S28] |
| `rec2100-linear` | **Geht mit experimentellem Schalter, buildabhängig** | Chromium führt `ColorSpaceRec2100Linear` als experimentell. Für normales HDR nicht erforderlich. [S07] |
| Fein aufgelöste GPU-Zeitstempel für Entwicklung | **Geht mit Entwicklerschalter** | `enable-webgpu-developer-features`; normales `timestamp-query` ist davon getrennt. [S08] |
| Experimentelles Bindless Sampling | **Geht mit experimentellem Schalter, buildabhängig** | `chromium-experimental-sampling-resource-table` und Unsafe-WebGPU; keine portable Grundlage für die erste Version. [S09] |

„Optional“ bedeutet Abfrage und Aktivierung beim Erzeugen des GPUDevice. Es bedeutet nicht, dass Nutzer einen Browser-Schalter einschalten müssen. Die expliziten Flags oben sind anhand von Chromium/Chrome belegt; ihre Verfügbarkeit in einer bestimmten Edge-Version muss getrennt geprüft werden.

Die betreffenden Chrome-Schalter sind `chrome://flags/#enable-experimental-web-platform-features` für als experimentell geführte Blink-Funktionen wie `rec2100-linear`, `chrome://flags/#enable-webgpu-developer-features` für die Entwicklungsfunktionen und `chrome://flags/#enable-unsafe-webgpu` für das dokumentierte Bindless-Experiment. Das Einschalten eines Flags ergänzt keine fehlende Hardwarefähigkeit und ist kein Ersatz für die konkrete Feature-Abfrage. [S07], [S08], [S09]

## 2. Farbkette: HDR, lineare Beleuchtung und Tonwertkurve

### Was bereits freigeschaltet ist

Chrome dokumentiert HDR-Canvas seit **17.9.2024, Version 129**. Das Canvas darf dabei Werte oberhalb des SDR-Weißpegels ausgeben. Die später ergänzten linearen Canvas-Farbräume sind spätestens in Chrome/Edge 155 regulär verfügbar. Edge nennt das in seinen Release Notes vom **8.10.2026**; Googles zusammenfassender Artikel wurde am **15.10.2026** aktualisiert. [S02], [S03], [S04]

Für eine aktuelle reine JavaScript-WebGPU-Ausgabe ist dies eine passende Konfiguration, sofern der abschließende Shader lineare RGB-Werte mit sRGB/BT.709-Primärfarben schreibt:

```js
context.configure({
  device,
  format: "rgba16float",
  colorSpace: "srgb-linear",
  toneMapping: { mode: "extended" },
  alphaMode: "opaque"
});
```

`display-p3-linear` ist eine Alternative, wenn die Engine die RGB-Werte korrekt in P3 überführt. Eine andere Farbraum-Bezeichnung allein führt diese Umrechnung nicht durch. Großer Farbraum und hoher Helligkeitsumfang sind voneinander unabhängig: Auch lineares sRGB kann Werte oberhalb von 1 und damit HDR-Helligkeit transportieren.

Die regulären Canvas-Formate sind `bgra8unorm`, `rgba8unorm` und `rgba16float`. `rgba32float` kann als interne Textur dienen, ist aber kein Canvas-Ausgabeformat. Filterung und Blending bei 32-Bit-Float benötigen ihre jeweiligen optionalen Features. Bei `rgba16float` sind diese Float32-Features nicht erforderlich; auch `shader-f16` ist dafür nicht nötig. [S01], [S05], [S06], [S41]

### Empfohlener Farbvertrag der Engine

Die folgende Reihenfolge ist eine **Architekturempfehlung**:

1. Farbalbedo genau einmal von sRGB nach linear dekodieren. Normalen, Rauigkeit, Metallanteil und ähnliche Daten bleiben Datentexturen ohne sRGB-Transfer.
2. Direkte und indirekte Beleuchtung in einem klar definierten linearen Arbeitsfarbraum rechnen. Werte oberhalb 1 erhalten; `rgba16float` als Ausgangspunkt verwenden.
3. Zeitliche Rekonstruktion in der vom konkreten Upscaler geforderten Domäne durchführen. Exposure, Pre-Exposure und History müssen konsistent sein.
4. Belichtung und gestalterische Tonwertkurve anwenden. Für SDR und HDR getrennte Ausgabeabbildungen vorsehen.
5. In den tatsächlichen Ausgabeprimärfarben und mit genau einer passenden Transferfunktion schreiben. UI-Weiß kontrolliert halten.

Der Name `toneMapping` in der Canvas-Konfiguration darf nicht mit einer vollständigen filmischen Tonwertkurve verwechselt werden. `standard` beschränkt die Ausgabe auf den SDR-Bereich; `extended` erlaubt die weiter reichende Display-Abbildung. Belichtung, Look, Umgang mit extremen Lichtern und sinnvolle UI-Helligkeit bleiben Aufgabe der Engine. Eine vorherige SDR-Kurve, die alles auf 0 bis 1 begrenzt, entfernt die HDR-Spitzen schon vor dem Canvas. [S02], [S42]

Bei der bisherigen Canvas-Einstellung `colorSpace: "srgb"` interpretiert die Ausgabe die Werte anders als bei `srgb-linear`. Das muss der abschließende Shader berücksichtigen. Doppeltes Gamma-Encoding ist ebenso falsch wie ein lineares Signal mit nichtlinearer Kennzeichnung.

### Was ein HDR-Nachweis leisten muss

Die Windows-Ausgabekette muss HDR tatsächlich transportieren: passender Monitor, passender Betriebsmodus und funktionierender beschleunigter Browserpfad. Die erfolgreiche Annahme der Canvas-Konfiguration beweist noch keine höhere Leuchtdichte am Panel. `(dynamic-range: high)` beschreibt laut W3C die Fähigkeit, nicht zwingend einen aktuell eingeschalteten HDR-Modus. [S43], [S44]

**Empfohlener Funktionstest:** Eine kleine Szene zeigt Referenzweiß sowie lineare Felder mit 1, 2 und 4, dazu einen hellen Verlauf und UI-Weiß. SDR und HDR getrennt auf dem Zielmonitor prüfen. Ein SDR-Screenshot eignet sich nicht als alleiniger Nachweis für physische HDR-Ausgabe. Feste Nits aus `1.0` abzuleiten wäre ohne geprüfte Browser-/OS-Abbildung nicht belastbar.

## 3. Freie TAA- und Upscaling-Implementierungen

### Verfügbare Kandidaten und Lizenzen

| Projekt | Verfahren und tatsächlicher Shaderpfad | Lizenz | Eignung und belegter Stand |
|---|---|---|---|
| `pmndrs/upscaler`, Einstieg `@pmndrs/upscaler/core` | Handgeschriebene WGSL-Compute-Shader; eigenständige FSR2/3-artige temporale Rekonstruktion sowie FSR1-EASU/RCAS | MIT; AMD-MIT-Vermerke für abgeleitete Teile | Für eine eigene Engine der unmittelbarste Integrationskandidat. Kein bitidentischer offizieller FSR2-Ersatz. Stand abgerufen 1.12.2026. [S10], [S13] |
| `stevepryde/sp-fidelity`, `sp-fidelity-wgpu` 0.3.4 | Rust-Host und tatsächliche WGSL-Ports von FSR2 und FSR3.1.4 | MIT einschließlich AMD-Vermerken | Browserpfad seit Version 0.3.4 vom 23.11.2026 wesentlich erweitert; konkrete Grenzen unten. [S14], [S15], [S45] |
| three.js `TRAANode` | Temporales Reprojection-AA; TSL wird im WebGPU-Backend zu WGSL | MIT | Referenz und fertige Integration für three.js. Kein unabhängig paketierter Roh-WGSL-Upscaler. [S11], [S46] |
| three.js `TAAUNode` | Temporales AA mit Upsampling, TSL nach WGSL | MIT | Benötigt passende Farb-, Tiefen- und Bewegungsdaten. [S12], [S46] |
| three.js `FSR1Node` | Räumliches EASU plus RCAS, TSL nach WGSL | MIT | Braucht bereits geglättete Eingaben; kein temporales Verfahren. [S47], [S46] |
| `firdawolf/AMD-FSR1-wgpu-shader` | Direkt übernehmbare WGSL-Fragment- und Compute-Varianten von EASU/RCAS | MIT, ursprüngliche AMD-Hinweise beachten | Kleiner Shader-Ausgangspunkt von 2022; keine aktuelle umfassende Integrationsbibliothek. [S16] |

FSR1 rekonstruiert aus dem aktuellen Bild. TAA akkumuliert mehrere Bilder bei gleicher Zielauflösung. TAAU und FSR2-artige Verfahren rekonstruieren aus mehreren zeitlich versetzten, niedriger aufgelösten Bildern. Frame Generation erzeugt zusätzliche Zeitpunkte und ist eine weitere, getrennte Funktion.

Bei `sp-fidelity` ist die Browserfähigkeit mehr als eine unbewiesene README-Behauptung, aber weniger als ein Produktionsnachweis unter Windows: Der Bericht vom **23.11.2026** dokumentiert Shader-/Pipelineprüfungen in Chromium 149 auf Apple M5/Metal sowie einen kleinen Browserlauf bei 56×44. Die reduzierten Pfade wurden dort noch nicht auf D3D12 oder Vulkan geprüft. Der Core-Pfad verlangt `float32-filterable`; FSR2 benötigt fünf und FSR3 sechs Storage-Textures pro Shaderstage, also mehr als das Standardlimit vier. Das höhere unterstützte Limit muss angefordert werden. Die Frame-Generation-Komponente gilt im Projekt ausdrücklich nicht als unterstützte Produktionsfunktion. [S14], [S15]

### Gemessene Kosten bei 1440p im Browser

Die folgenden Werte stammen aus **Fremdmessungen**, nicht aus einem eigenen Benchmark. 1440p bezeichnet die **Ausgabe mit 2560×1440 Pixeln**.

| Implementierung und Messdatum | Eingabe beziehungsweise Modus | GPU / Umgebung | Isolierte GPU-Zeit |
|---|---|---|---:|
| pmndrs/upscaler 0.6.0, 1.12.2026 | Performance 2×, 1280×720 | RTX 3060 Laptop, Windows, Chrome 157 headless | **1,57 ms** |
| pmndrs/upscaler 0.6.0, 1.12.2026 | Quality 1,5× | Gleiche Umgebung | **1,75 ms** |
| FSR1 in MoonlightWeb-Test, 3.11.2026 | 1920×1080 | RTX 5060 Ti, Windows 11, Chrome/WebGPU, FP32 | **0,326 ms** |
| FSR1 in MoonlightWeb-Test, 3.11.2026 | 1280×720 | Gleiche Umgebung | **0,287 ms** |
| FSR1 in MoonlightWeb-Test, 4.11.2026 | 1920×1080 | Radeon 780M, Windows 11, Chrome/WebGPU, FP16 | **1,99 ms** |

Quellen: pmndrs/gi-Protokoll, Abschnitt „2026-12-01 · Short Windows timing runs“, und MoonlightWeb-Benchmarkseite. [S17], [S18]

Die FSR1-Werte gehören zur Spielbild-Gruppe des statischen **0-A.D.-Tests** und messen **EASU plus RCAS**, ohne Decode und Upload. Der getrennte Textbild-Test derselben Quelle liefert andere Werte. [S18]

Quality 1,5× entspricht nominell etwa 1707×960 Eingangspixeln; die exakte Rundung hängt von der Integration ab und ist für diesen Messlauf nicht separat dokumentiert. Die pmndrs-Zeiten messen den Upscaler-Compute, ohne Szene, GI, Compositing und Präsentation. Es handelt sich um kurze protokollierte Läufe, keine unabhängige breite Testserie. Die FSR1-Messung arbeitet mit bereits vorhandenen Bildtexturen. Die 780M lief mit festem GPU-Takt von 938 MHz und Speichertakt von 2800 MHz. Diese Bedingungen schließen direkte Leistungsprognosen für die drei Ziel-GPUs aus. [S17], [S18]

Ein zeitlicher Upscaler spart nicht automatisch Gesamtzeit: Die pmndrs-Dokumentation nennt ein 1440p-Sponza-Beispiel, bei dem Quality ohne GI insgesamt ungefähr 4,30 ms statt 3,0 ms nativ kostet. Die gesparte Szenenarbeit reicht dort nicht für den Zusatzaufwand. Für eine Voxelengine ist der Gewinn deshalb besonders von Fragmentarbeit, Sichtbarkeit, Raymarch-Schritten, Bandbreite und den bei niedrigerer Auflösung tatsächlich entfallenden Aufgaben abhängig. [S19]

**Lizenzgrenze beim Benchmark:** MoonlightWeb als Anwendung steht unter GPL-3.0. Das getrennte MWSR-Shaderpaket und die genannten FSR1-Quellen haben eigene MIT-Lizenzen. Eine Messwertübernahme und eine Codeübernahme sind unterschiedliche Vorgänge; ein MIT-Kernel macht nicht den gesamten Anwendungs-Wrapper zu MIT. [S18]

### 4K: veröffentlichte Browsermessung offen

Für **3840×2160 Ausgabe** wurde bei pmndrs/upscaler, three.js TAAU/FSR1 und sp-fidelity keine hinreichend dokumentierte WebGPU-Browserzeit mit GPU, Eingangsauflösung und isolierter Upscalerzeit gefunden. Das ist eine Recherchegrenze, kein Nachweis, dass es nirgends solche Messungen gibt.

4K enthält rechnerisch 2,25-mal so viele Ausgabepixel wie 1440p. Daraus folgt kein belegter Faktor 2,25 für die Laufzeit: Auflösungen einzelner Pässe, Speicherbandbreite, Cache, Takt, Workgroup-Auslastung und feste Kosten wirken unterschiedlich.

Als **ausdrücklich nativer Vergleich** veröffentlicht AMD folgende FSR2-DX12-Werte für die RX 7900 XTX:

| Ausgabe | Quality 1,5× | Performance 2× |
|---|---:|---:|
| 2560×1440 | 0,3 ms | 0,3 ms |
| 3840×2160 | 0,7 ms | 0,6 ms |

Diese Werte sind auf 0,1 ms gerundet und ohne zusätzliches Schärfen. Quelle ist das FSR2.3.4-Handbuch, Versionsdatum **20.8.2025**, abgerufen am Stichtag; ein eigenständiges Messdatum nennt die Tabelle nicht. Es sind **keine WGSL- oder Browserwerte** und kein Zielversprechen für einen Port. [S48]

### Die Farbeingabe muss zum gewählten Port passen

Das ursprüngliche AMD-FSR1 erwartet bereits geglättete, normalisierte, perzeptuell kodierte Eingaben im Bereich 0 bis 1. Es wird klassisch nach AA und Tonemapping eingesetzt. Die pmndrs-Implementierung definiert für ihre räumlichen und temporalen Pfade dagegen ausdrücklich lineares HDR vor dem Tonemapping und behandelt die notwendige interne Abbildung selbst. Ein Austausch der Shader ohne Anpassung dieses Vertrags kann HDR und Schärfung beschädigen. [S49], [S50]

Öffentliche Beispiele: [pmndrs-Galerie](https://pmndrs.github.io/upscaler/), [three.js TAAU](https://threejs.org/examples/webgpu_upscaling_taau.html), [three.js FSR1](https://threejs.org/examples/webgpu_upscaling_fsr1.html), [three.js TRAA](https://threejs.org/examples/webgpu_postprocessing_traa.html).

## 4. Bewegungsvektoren für die Voxelwelt

### Gemeinsamer Vertrag

**Belegte Integrationsanforderung:** Zeitliche Rekonstruktion benötigt konsistente Bewegungsdaten; reine Kameravektoren reichen für dynamische Objekte und Shaderanimation nicht. Jitter, Tiefenkonvention und Vektorskalierung müssen genau zur Bibliothek passen. [S50], [S51]

**Empfohlene Definition für die Engine:** Ein Bewegungsvektor zeigt vom aktuellen Pixel auf seine Position im vorherigen echten Renderbild. Andere Bibliothekskonventionen werden an einer klaren Übergabestelle angepasst.

```text
c_jetzt  = P_jetzt_ohne_Jitter × V_jetzt × M_jetzt × D(p, t_jetzt)
c_vorher = P_vorher_ohne_Jitter × V_vorher × M_vorher × D(p, t_vorher)
uv(c)    = (0,5 + 0,5 × c.x/c.w, 0,5 - 0,5 × c.y/c.w)
motion   = uv(c_vorher) - uv(c_jetzt)
```

`p` identifiziert denselben Materialpunkt; `D` ist die lokale Deformation, bei starren Körpern die Identität. Die Zeiten und Matrizen gehören zu den tatsächlich gerenderten Bildern, nicht automatisch zu benachbarten Physikticks. Das Beispiel verwendet UV-Koordinaten mit Ursprung oben links. Pixel-, UV- oder NDC-Einheiten, Vorzeichen und Y-Richtung sind nicht zwischen allen Upscalern identisch.

### Umsetzung je Geometrieklasse

| Geometrie | Empfohlener Weg | Typische Fehler |
|---|---|---|
| Statisches Gelände | Sichtbaren Weltpunkt aus Tiefe oder Ray-Hit rekonstruieren und mit vorheriger Kamera projizieren | Kamerafahrt vergessen und deshalb überall Nullvektoren schreiben; geänderte Ursprünge oder Tiefenformate verwechseln |
| Starres Schiff, Fahrzeug, Asteroid, abgelöster Voxelkörper | Lokalen sichtbaren Punkt mit aktueller und vorheriger Objekttransformation projizieren | Nur die Schwerpunktgeschwindigkeit verwenden; Rotation und interpolierte Renderpose fehlen |
| Windbewegte Pflanzen bei stabiler Zuordnung | Dieselbe prozedurale Deformation mit aktuellem und vorherigem Renderzeitpunkt auswerten | Vorherige Windphase, Seed, Zweigparameter oder übergeordnete Transformation nicht erhalten |
| Neu erzeugte, entfernte oder umvernetzte Voxelflächen | Verlauf lokal verwerfen beziehungsweise nur bei stabiler Oberflächenzuordnung übernehmen | Einer neu freigelegten Fläche die Historie des entfernten Vordergrunds zuweisen |

Diese Tabelle ist eine **Übertragung der allgemeinen Integrationsregeln auf die Voxelengine**, keine Messung ihres bestehenden Renderers.

Bei Rasterisierung können Tiefe und Bewegung über zusätzliche Renderziele entstehen. Bei einem Raycaster lässt sich der lokale Trefferpunkt für dieselbe Projektion verwenden. Für starre Körper braucht man deshalb keine gespeicherte Vorposition jedes Voxels. Eine aktuelle und vorherige Transformation pro Körper genügt, solange die Oberflächenzuordnung bestehen bleibt.

Bei Pflanzen muss die vorherige Deformation wirklich reproduzierbar sein. Falls die Darstellung auf Voxelpositionen springt oder Geometrie quantisiert, gehört diese Quantisierung in beide Auswertungen. Eine glatte Geschwindigkeitsableitung beschreibt die sichtbare Sprungbewegung dann nicht korrekt. Erzeugt die Animation völlig neue Belegungszellen ohne Zuordnung, ist deren Historie ungültig.

### Fehlerfälle, die zuerst sichtbar gemacht werden sollten

- **Disocclusion:** Eine sichtbar werdende Fläche hatte zuvor keinen sichtbaren Farbwert. Tiefenprüfung und passende History-Rejection sind nötig.
- **Voxeländerungen und LOD:** Neubau eines Meshes, Zerstörung, Streaming und neu freigelegte Schnittflächen können die Zuordnung brechen. Ein lokales Gültigkeitskennzeichen oder eine Oberflächen-ID ist nützlicher als blindes Weiterakkumulieren.
- **Jitter:** Unbeabsichtigt eingerechneter Projektionsjitter produziert künstliche Bewegung. Nur mit entsprechender Bibliotheksoption absichtlich jitterhaltige Vektoren liefern.
- **Floating Origin:** Vorherige Matrizen und lokale Positionen müssen denselben Ursprung beschreiben. Eine reine Koordinatenverschiebung darf nicht als riesige Objektbewegung erscheinen.
- **Transparenz und Lichtänderungen:** Reaktive Masken können Historie für Partikel, Glas, Funken oder stark wechselnde Emission abschwächen. Sie ersetzen keine fehlenden Objektvektoren.
- **Kameraschnitt und Auflösungswechsel:** Reset beziehungsweise die vom Upscaler vorgesehene Umstellung explizit auslösen.
- **Zwischenbilder:** Synthetische Bilder nicht wie neue echte Messungen in die normale TAA-Historie einspeisen.

Empfohlene Debugansichten sind Bewegung in Pixeln, aktuelle/vorherige Tiefe, History-Gültigkeit, akkumuliertes History-Gewicht und reaktive Maske. Prüfungen mit rotierendem Würfel, Kamerafahrt an einer Kante, bewegtem dünnem Zweig und zerstörtem Vordergrund sind aussagekräftiger als ein ruhiges Standbild.

## 5. Zwischenbilder und 60 zu 120 Bildern pro Sekunde

**Ja, als selbst implementiertes Verfahren ist das möglich.** Eine Seite kann teure Szenenbilder mit etwa 60 Hz berechnen und auf einem passend betriebenen 120-Hz-Display zusätzliche Bilder in eine schnellere Ausgabeschleife einschieben. Die Rekonstruktion kann Compute oder andere Shaderpässe verwenden. Dafür muss die Schleife auch tatsächlich ausreichende Rendering-Gelegenheiten bekommen.

`requestAnimationFrame` folgt normalerweise dem Displaytakt. Der HTML-Standard überlässt Rendering-Gelegenheiten aber Hardware, Last, Sichtbarkeit und Browserpolitik. Verdeckte oder inaktive Seiten können gedrosselt werden. Ein Aufruf mit zwei GPU-Submits garantiert keine zwei sichtbaren Ausgaben. [S20], [S21]

Die öffentliche WebGPU-Canvas-Schnittstelle bietet keine native Swapchain, keinen frei wählbaren Present-Modus und kein explizites Present mit gewünschtem Display-Zeitpunkt. `queue.onSubmittedWorkDone()` bestätigt abgeschlossene GPU-Arbeit, nicht dass das Bild bereits sichtbar gescannt wurde. Ein Worker kann CPU-Arbeit auslagern, erwirbt dadurch aber keine Kontrolle über den Windows-Compositor. [S01], [S52]

### Takt und Latenz

Die folgende Bewertung ist **technisch abgeleitet**:

- 60 echte Bilder/s entsprechen 16,67 ms pro Quellbild, 120 Ausgaben/s 8,33 ms pro Anzeigeintervall.
- In einem vereinfachten seriellen GPU-Budget müssen Quellbild, Zwischenbild und Ausgabeaufwand zusammen in das 16,67-ms-Fenster passen. Zusätzlich zählt jede einzelne Ausgabefrist; ein guter Durchschnitt verhindert keine Aussetzer.
- Interpolation zwischen zwei echten Bildern braucht das spätere Bild bereits. Ein Live-Spiel muss dafür zurückhalten und puffern. Die genaue zusätzliche Verzögerung hängt von Planung und Warteschlangen ab; ein pauschaler Wert wäre unbelegt.
- Extrapolation aus bekannten Bildern braucht weniger Vorgriff, macht aber mehr Vorhersagefehler bei neuer Sichtbarkeit, Eingaben und Voxeländerungen.
- Ein synthetisches Zwischenbild enthält keinen neuen vollständigen Simulations- und Eingabezustand. 120 angezeigte Bilder entsprechen daher nicht automatisch dem Reaktionsverhalten von 120 echten Renderbildern.
- Eine Physik mit 60 Hz und ein echter Renderer mit 120 Hz, der Zustände interpoliert, ist eine andere Architektur und häufig zuerst zu prüfen.

Als Beispiele existieren **MONZikWasTaken/Framegen** mit WebGPU-Video-Interpolation und **ajccarlson/flux-fidelity** mit RIFE/ONNX-WebGPU. Sie belegen veröffentlichte Browserimplementierungen, keine gemessene Eignung für ein interaktives Voxelspiel. Modell- und Drittanbieter-Lizenzen sind gegebenenfalls getrennt vom Wrapper zu betrachten. [S22], [S23]

Für die Engine sollte eine Prüfung Frame-Abstände, Wiederholungen, Quellbild- und Synthesezeiten sowie Eingabe-bis-Photon-Latenz unterscheiden. Headless-GPU-Timings belegen keine sichtbare 120-Hz-Präsentation. Vollbild ist ebenfalls keine Garantie für exklusiven Zugriff auf die Swapchain.

## 6. Herstellerverfahren und ein nativer Bau mit wgpu

### Browsergrenzen nach Verfahren

| Verfahren | Normale Webseite | Nativer Pfad |
|---|---|---|
| DLSS Super Resolution und DLSS Frame Generation | Kein offizieller Browserzugang zu NGX/Streamline | NVIDIA-SDK mit passendem Backend und Laufzeitprüfung der Unterstützung |
| FSR1, FSR2, FSR3-Upscaling | Freie Shader können portiert werden; konkrete WGSL-Kandidaten existieren | Native AMD-Integration oder eigener Port |
| FSR3 Frame Generation | Eigene Rekonstruktion prinzipiell portierbar; kein direkter SDK-Swapchain-Hook | Native Compute- und Präsentationsintegration |
| FSR4-Upscaling | Kein freigegebener WebGPU-Aufruf für das offizielle signierte Laufzeitpaket | Aktueller AMD-SDK-Pfad, versions- und hardwareabhängig |
| XeSS SR / XeSS FG | Keine offizielle WebGPU-Anbindung | SR über unterstützte native APIs; FG laut aktuellem Guide D3D12 mit XeLL |
| Hardware-Raytracing | Kein ausgelieferter Chrome-/Edge-WebGPU-Zugang | DXR/Vulkan RT; in wgpu nur die konkret unterstützten nativen Erweiterungen |

Diese Grenze folgt aus den Integrationsanforderungen der Hersteller und der tatsächlich exponierten Browser-API. Ein vorhandener Tensor-, XMX- oder RT-Beschleuniger allein macht seine Herstellerfunktion nicht aus WGSL aufrufbar. Experimentelle Matrixoperationen wären ebenfalls keine DLSS- oder FSR4-API. [S01], [S24], [S25], [S26], [S28]

Ein nativer Begleitprozess, ein Desktop-Wrapper mit nativer Erweiterung oder ein Streaming-Server kann solche SDKs benutzen. Dann rechnet jedoch ein natives Programm; das ist keine Ausführung des SDKs innerhalb der gewöhnlichen Webseite. WebAssembly allein öffnet diese Schnittstellen nicht.

### Wichtige Aktualisierung für die RX 7900 XTX

Das aktuelle **AMD FSR SDK 2.4.0 vom 28.10.2026** enthält FSR Upscaling 4.1.2 mit Unterstützung der RX 7900 XTX. „FSR4 nur auf RX 9000“ ist für dieses Upscaling am Stichtag überholt. Die Herstellerdokumentation nennt für die 7900 XTX beispielsweise **3,070 ms bei 4K im Performance-Modus**, Full INT8, ohne RCAS, unter den dort genannten nativen Messbedingungen. Das ist kein Browserwert. [S26], [S29]

Davon getrennt verlangt **FSR Frame Generation 4.0.2 vom 28.10.2026** laut AMD Windows 11 und RX 9000 oder neuer. Der gleiche Oberbegriff garantiert somit keine identische GPU-Unterstützung aller Funktionen. [S27]

### Was der native wgpu-Bau benötigt

Die folgende Liste ist eine **Integrationsplanung**, kein Nachweis einer bereits vorhandenen Brücke:

1. **Eigenes Fenster und eigene Surface.** Fenster-, Präsentations- und Auflösungsverwaltung gehören in den nativen Programmteil. Rendergraph, Materiallogik und viele WGSL-Shader können gemeinsam bleiben.
2. **Bewusste Backendwahl.** D3D12 ist für Windows-Herstellerschnittstellen naheliegend; Vulkan ist je SDK eine Alternative. Die Entscheidung muss zu allen gewünschten Funktionen passen.
3. **Native Ressourcenübergabe.** `Device::as_hal` und verwandte wgpu-/HAL-Schnittstellen bieten einen Einstieg in D3D12/Vulkan-Interop. Der Browserpfad liefert diese nativen Objekte nicht. [S30]
4. **Ressourcenzustände und Synchronisation.** Texturen, Command Queues, Barrieren, Fences und Lebensdauer müssen zwischen wgpu und SDK konsistent sein. Ein nativer Handle allein ist keine fertige Integration.
5. **Frühe SDK-Initialisierung.** Streamline beeinflusst bereits die Geräte- und Swapchain-Erzeugung. Ein nachträgliches Anhängen an beliebige existierende wgpu-Geräte ist kein belastbarer allgemeiner Plan. [S24]
6. **Gemeinsamer Rekonstruktionsvertrag.** Farbe, Tiefe, Bewegungsvektoren, Jitter, Belichtung, Reset und die jeweils verlangten Masken beziehungsweise UI-Daten bereitstellen.
7. **Eigenes Präsentationskonzept für Frame Generation.** SDK-spezifische Swapchain-/Pacing-Integration sowie gegebenenfalls Reflex, Anti-Lag oder XeLL berücksichtigen. Dafür kann ein eigenes natives Präsentationsmodul erforderlich sein.
8. **HDR als Surface-Fähigkeit wählen.** wgpu 30.0.2 dokumentiert Farbraum-/Formatfähigkeiten, native scRGB- und PQ-Ausgabe sowie Present-Modus und gewünschte maximale Frame-Latenz. PQ-Farbraumwahl setzt dabei nicht automatisch HDR10-Mastering-Metadaten. [S31], [S32]

**Hardware-Raytracing mit wgpu:** In der geprüften Version **30.0.2** ist `EXPERIMENTAL_RAY_QUERY` als **Vulkan und native-only** dokumentiert. Daraus folgt weder stabiler Browserzugang noch automatisch fertige D3D12-DXR-Unterstützung in wgpu. Die Erweiterung ist ausdrücklich experimentell; alternativ braucht ein Windows-DXR-Pfad eine passende native Schnittstelle. [S33]

Browser-API und Rust-Wrapper müssen separat geprüft werden. Eine Wrapper-Version kann neue Canvas-Funktionen später abbilden als der Browser. Die oben gezeigte JavaScript-Konfiguration beschreibt die aktuelle Browserfähigkeit; aus einem älteren oder eingeschränkten Wrapper-Enum darf kein generelles Browserverbot abgeleitet werden.

## 7. Optionale Funktionen auf den drei Ziel-GPUs

### Was sich seriös zusagen lässt

Ein GPU-Modellname reicht nicht für eine bestätigte WebGPU-Featureliste. Browserversion, Treiber, Betriebssystem, Backend und der tatsächlich ausgewählte Adapter gehören zum Ergebnis. Gerade ein Laptop mit RTX kann dem Browser stattdessen seine integrierte GPU bereitstellen.

Für „RTX PRO 500“ wird hier die **RTX PRO 500 Blackwell Laptop GPU** angenommen. Sie darf nicht mit der älteren RTX 500 Ada Generation Laptop GPU verwechselt werden. Die Hersteller führt beide getrennt. Auch Arc 140T und Arc 140V sind verschiedene Modelle. [S34], [S35]

Die folgende Tabelle ist vollständig als **abgeleitete Erwartung** zu lesen:

- **E:** Auf aktuellem Windows-D3D12-Pfad dieser GPU-Klasse erwartet, nicht auf dem Zielrechner gemessen.
- **P:** Aus Modellangabe und Quellen nicht belastbar zusagbar; konkret prüfen. Bedeutet nicht „wahrscheinlich nicht vorhanden“.
- **Nein/D3D12:** Im üblichen Chromium-Dawn-D3D12-Pfad keine native Unterstützung des genannten WebGPU-Texturformats.

| Optionale Feature-Namen | RX 7900 XTX | RTX PRO 500 Blackwell Laptop | Arc 140T |
|---|:---:|:---:|:---:|
| `texture-compression-bc`, `texture-compression-bc-sliced-3d` | E | E | E |
| `shader-f16` | E | E | E |
| `subgroups` | E | E | E |
| `timestamp-query` | E | E | E |
| `float32-filterable`, `float32-blendable` | E | E | E |
| `depth-clip-control`, `depth32float-stencil8` | E | E | E |
| `indirect-first-instance`, `rg11b10ufloat-renderable` | E | E | E |
| `clip-distances`, `dual-source-blending` | E | E | E |
| `texture-formats-tier1`, `primitive-index`, `texture-component-swizzle` | E | E | E |
| `bgra8unorm-storage` | P | P | P |
| `texture-formats-tier2` | P | P | P |
| `subgroup-size-control` | P | P | P |
| `texture-compression-unaligned` | P | P | P |
| `atomic-vec2u-min-max` | P | P | P |
| `texture-compression-etc2`, `texture-compression-astc`, `texture-compression-astc-sliced-3d` | Nein/D3D12 | Nein/D3D12 | Nein/D3D12 |

Grundlage ist der aktuelle Dawn-D3D12-Backendcode, am **1.12.2026** geprüft, zusammen mit den dokumentierten Browserfreigaben. Der geprüfte Dawn-HEAD war `7e7e4c455c7972cb83f8cd19f06b013a78cbdd3b`. HEAD ist kein Beleg dafür, dass jeder stabile Browser exakt diesen Code enthält. [S36]

Beispiele für konkrete Bedingungen im Backend: FP16 verlangt passende Shaderfähigkeiten und DXC; Subgroups verlangen Wave-Operationen. BGRA-Storage, zusätzliche Formatfähigkeiten, 64-Bit-Min/Max-Atomics und bestimmte Texturkopien hängen an abgefragten Treiberfähigkeiten. Für Subgroup-Größensteuerung reichen vorhandene Subgroups allein nicht aus. [S36]

Die neueren Features sind nicht pauschal experimentell: Chrome dokumentiert Tier-Formate/Primitive Index seit Version 142, Component Swizzle seit 143 und Subgroup Size Control im Artikel vom **12.8.2026**. Edge 157 vom **5.11.2026** nennt `atomic-vec2u-min-max` als reguläre neue WebGPU-Funktion. [S37], [S38], [S39], [S40]

`core-features-and-limits` ist in der aktuellen Spezifikation ebenfalls ein Feature-Name, bezeichnet jedoch den vollen Core- gegenüber einem Compatibility-Pfad und ist kein eigener Beschleunigungsbaustein. Für die genannten D3D12-Adapter ist der Core-Pfad die zugrunde gelegte Erwartung. WGSL-Spracherweiterungen sind außerdem von Adapter-Features zu unterscheiden. [S01]

### Tatsächliche Featureliste erheben

Dieser Diagnosecode kann in der Entwicklerkonsole einer HTTPS-Seite mit WebGPU ausgeführt werden. Er liest Fähigkeiten; er ist kein Leistungsbenchmark und aktiviert keine experimentellen Funktionen.

```js
(async () => {
  if (!navigator.gpu) throw new Error("WebGPU nicht verfügbar");
  const adapter = await navigator.gpu.requestAdapter({
    powerPreference: "high-performance"
  });
  if (!adapter) throw new Error("Kein WebGPU-Adapter");

  const info = adapter.info;
  const limits = {};
  for (const name of [
    "maxTextureDimension2D",
    "maxBufferSize",
    "maxStorageBufferBindingSize",
    "maxStorageBuffersPerShaderStage",
    "maxStorageTexturesPerShaderStage",
    "maxComputeWorkgroupStorageSize",
    "maxComputeInvocationsPerWorkgroup"
  ]) limits[name] = adapter.limits[name];

  console.log(JSON.stringify({
    capturedAt: new Date().toISOString(),
    userAgent: navigator.userAgent,
    adapter: {
      vendor: info.vendor,
      architecture: info.architecture,
      device: info.device,
      description: info.description,
      subgroupMinSize: info.subgroupMinSize,
      subgroupMaxSize: info.subgroupMaxSize
    },
    features: [...adapter.features].sort(),
    wgslLanguageFeatures: [...navigator.gpu.wgslLanguageFeatures].sort(),
    limits,
    hdrCapabilityHint: matchMedia("(dynamic-range: high)").matches
  }, null, 2));
})();
```

`high-performance` ist eine Präferenz, keine erzwungene GPU-Auswahl. Ergänzend Browser-Build, Windows-Build, Treiberversion, aktive Flags und den Adapter aus `chrome://gpu` beziehungsweise `edge://gpu` protokollieren. Erst ein solcher Dump ersetzt die E/P-Einträge durch bestätigte Ergebnisse. Optionale Fähigkeiten müssen anschließend tatsächlich über `requiredFeatures` und gegebenenfalls `requiredLimits` im Device angefordert werden.

## 8. Empfohlene Umsetzungsreihenfolge

Die Priorisierung ist eine **Empfehlung für die eigene Engine**, kein Benchmarkresultat.

| Reihenfolge | Umsetzung | Entscheidungskriterium |
|---:|---|---|
| 1 | Fähigkeiten, GPU-Zeiten und Speicherverbrauch sichtbar machen | Drei echte Adapter-Dumps; reproduzierbare Szene bei 1440p und 4K; CPU/GPU/Präsentation getrennt |
| 2 | Lineares `rgba16float`, korrekte SDR-Ausgabe, dann HDR-Ausgabezweig | Keine doppelte Transferfunktion; kontrolliertes Weiß und erhaltene helle Spitzen |
| 3 | Tiefe, jitterfreie Bewegung und lokale History-Gültigkeit | Kamerafahrt, Rotation, Wind, Zerstörung und Floating-Origin-Wechsel korrekt |
| 4 | TAA bei nativer Auflösung als Referenz | Bewegungs- und Historienfehler erkennen, bevor Auflösungsskalierung sie überlagert |
| 5 | Temporales Upscaling integrieren | Zuerst pmndrs/core gegen native TAA prüfen; sp-fidelity als direkteren FSR-Port separat evaluieren |
| 6 | Dynamische Auflösung und optionale GPU-Optimierungen | Tatsächlicher Gesamtzeitgewinn; FP16/Subgroups nur mit robustem Fallback und Qualitätsvergleich |
| 7 | Nativen Zweig bauen, wenn Hersteller-SDKs oder Hardware-RT Produktanforderung sind | Backend und SDK-Initialisierung früh festlegen; Interop und Präsentation als eigenen Aufwand planen |
| 8 | Zwischenbilder zuletzt | Stabile Quellbildrate, nachgewiesene GPU-Reserve, gleichmäßige Ausgabe und vertretbare Eingabelatenz |

Ein guter erster Vergleich umfasst einen dichten Geländeabschnitt, dünne entfernte Voxelkanten, rotierende Körper, Windpflanzen, transparente Effekte und mehrere Geometrieänderungen. Bei jeder Variante sollten GPU-Zeit der Szene, Upscalerzeit, Gesamtzeit, Speicherverbrauch und bewegte Bildqualität getrennt erfasst werden. Eine hohe Ausgabeframerate allein verdeckt sonst den Unterschied zwischen schnellerem Rendering, erfolgreicher Rekonstruktion und zusätzlichen synthetischen Bildern.

**Konkrete Ausgangsentscheidung:** Browser als vollwertigen Hauptpfad mit linearer HDR-Kette und eigener zeitlicher Rekonstruktion vorsehen. Hersteller-SDKs und Hardware-Raytracing als bewusste native Erweiterung planen. 4K-Leistung und die fünf vorsichtig eingestuften Featuregruppen erst anhand der Zielrechner festschreiben.

## Quellenregister mit Datumsangaben

Alle Quellen zuletzt für diesen Bericht am **1.12.2026** geprüft. „Laufende Dokumentation“ bezeichnet keinen belegten Erstveröffentlichungstermin. Datumsangaben von Versionshistorien und Messläufen sind getrennt ausgewiesen.

| ID | Primärquelle | Datum / Stand |
|---|---|---|
| S01 | [W3C WebGPU](https://www.w3.org/TR/webgpu/) | Candidate Recommendation Draft 16.11.2026 |
| S02 | [Chrome 129: HDR canvas tone mapping](https://developer.chrome.com/blog/new-in-webgpu-129) | Aktualisiert 17.9.2024 |
| S03 | [Chrome 155–156](https://developer.chrome.com/blog/new-in-webgpu-155-156) | Aktualisiert 15.10.2026 |
| S04 | [Edge 155 Release Notes](https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/155) | Release 8.10.2026 |
| S05 | [Chrome 119: Float32 Filtering](https://developer.chrome.com/blog/new-in-webgpu-119) | Chrome-119-Veröffentlichung, laufender Artikel |
| S06 | [Chrome 132: Float32 Blending](https://developer.chrome.com/blog/new-in-webgpu-132) | 8.1.2025 |
| S07 | [Chromium Runtime Enabled Features](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/platform/runtime_enabled_features.json5) | Quellstand abgerufen 1.12.2026 |
| S08 | [Chrome WebGPU developer features](https://developer.chrome.com/docs/web-platform/webgpu/developer-features) | 3.6.2025 |
| S09 | [Brandon Jones: WebGPU Bindless](https://toji.dev/2026/10/06/webgpu-bindless.html) | 6.10.2026, Bericht eines WebGPU-Editors |
| S10 | [pmndrs/upscaler](https://github.com/pmndrs/upscaler) | Aktueller Repository-Stand |
| S11 | [three.js TRAANode](https://threejs.org/docs/pages/TRAANode.html) | Laufende Dokumentation |
| S12 | [three.js TAAUNode](https://threejs.org/docs/pages/TAAUNode.html) | Laufende Dokumentation |
| S13 | [pmndrs/upscaler LICENSE](https://github.com/pmndrs/upscaler/blob/main/LICENSE) | Aktuelle Lizenzdatei |
| S14 | [sp-fidelity-wgpu 0.3.4](https://docs.rs/sp-fidelity-wgpu/0.3.4/src/sp_fidelity_wgpu/lib.rs.html) | Version 23.11.2026 |
| S15 | [sp-fidelity CONFORMANCE](https://github.com/stevepryde/sp-fidelity/blob/main/crates/sp-fidelity/CONFORMANCE.md) | SDK-P38-Nachweise 23.11.2026 |
| S16 | [firdawolf/AMD-FSR1-wgpu-shader](https://github.com/firdawolf/AMD-FSR1-wgpu-shader) | Repository von 2022 |
| S17 | [pmndrs/gi PROGRESS](https://github.com/pmndrs/gi/blob/main/PROGRESS.md) | Messprotokoll 1.12.2026, Commit 26b47a3a |
| S18 | [MoonlightWeb MWSR und FSR1-Benchmark](https://moonlightweb.top/mwsr/) | Messungen 3./4.11.2026 |
| S19 | [pmndrs/gi three.js-Adapter](https://github.com/pmndrs/gi/blob/main/docs/api/three.md) | Dokumentierte 1440p-Messungen, älterer Stand 6.11.2026 |
| S20 | [WHATWG HTML: event loops und Rendering](https://html.spec.whatwg.org/multipage/webappapis.html) | Living Standard 27.11.2026 |
| S21 | [MDN requestAnimationFrame](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame) | Laufende API-Dokumentation |
| S22 | [MONZikWasTaken/Framegen](https://github.com/MONZikWasTaken/Framegen) | Aktueller Quellstand |
| S23 | [ajccarlson/flux-fidelity](https://github.com/ajccarlson/flux-fidelity) | Aktueller Quellstand |
| S24 | [NVIDIA Streamline DLSS-G Guide](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_G.md) | Aktueller Guide; SDK 2.14.16 vom 16.10.2026 |
| S25 | [Intel XeSS-FG Developer Guide](https://github.com/intel/xess/blob/main/doc/xess_fg_developer_guide_english.md) | Aktueller Guide |
| S26 | [AMD FSR Upscaling 4.1.2](https://gpuopen.com/manuals/fsr_sdk/techniques/super-resolution-ml/) | Version im SDK 2.4.0, 28.10.2026 |
| S27 | [AMD FSR Frame Generation 4.0.2](https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-ml/) | Versionsdatum 28.10.2026 |
| S28 | [GPUWeb Ray-Tracing-Proposal](https://github.com/gpuweb/gpuweb/issues/11053) | Offener Vorschlag vom 13.10.2026 |
| S29 | [AMD FidelityFX/FSR SDK Releases](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases) | SDK 2.4.0 vom 28.10.2026 |
| S30 | [wgpu Device 30.0.2](https://docs.rs/wgpu/30.0.2/wgpu/struct.Device.html) | Versionsgebundene API-Dokumentation |
| S31 | [wgpu SurfaceConfiguration](https://docs.rs/wgpu/latest/wgpu/type.SurfaceConfiguration.html) | Aufgelöst zu 30.0.2 am Stichtag |
| S32 | [wgpu SurfaceColorSpace](https://docs.rs/wgpu/latest/wgpu/enum.SurfaceColorSpace.html) | Aufgelöst zu 30.0.2 am Stichtag |
| S33 | [wgpu Features 30.0.2](https://docs.rs/wgpu/30.0.2/wgpu/struct.Features.html) | Versionsgebundene API-Dokumentation |
| S34 | [NVIDIA Laptop-GPU-Vergleich](https://www.nvidia.com/en-us/products/workstations/professional-laptops/compare/) | Aktuelle Herstellerliste |
| S35 | [Intel Produktvergleich mit Arc 140T](https://www.intel.com/content/www/us/en/products/compare.html?productIds=241747%2C241751) | Aktuelle Herstellerliste |
| S36 | [Dawn PhysicalDeviceD3D12.cpp](https://dawn.googlesource.com/dawn/+/HEAD/src/dawn/native/d3d12/PhysicalDeviceD3D12.cpp) | HEAD 7e7e4c455c7972cb83f8cd19f06b013a78cbdd3b, 1.12.2026 |
| S37 | [Chrome 142](https://developer.chrome.com/blog/new-in-webgpu-142) | 22.10.2025 |
| S38 | [Chrome 143](https://developer.chrome.com/blog/new-in-webgpu-143) | 19.11.2025 |
| S39 | [Chrome 151–152: Subgroup Size Control](https://developer.chrome.com/blog/new-in-webgpu-151-152) | 12.8.2026 |
| S40 | [Edge 157: Atomic Vec2u Min/Max](https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/157) | Release 5.11.2026 |
| S41 | [MDN GPUCanvasContext.configure](https://developer.mozilla.org/en-US/docs/Web/API/GPUCanvasContext/configure) | Letzte Änderung 12.10.2026 |
| S42 | [WHATWG HTML: Canvas color spaces und tone mapping](https://html.spec.whatwg.org/multipage/canvas.html) | Living Standard 27.11.2026 |
| S43 | [Microsoft: High Dynamic Range](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range) | Aktualisiert 18.10.2022 |
| S44 | [W3C Media Queries Level 5, Dynamic Range](https://www.w3.org/TR/mediaqueries-5/#dynamic-range) | Working Draft 19.2.2026 |
| S45 | [sp-fidelity LICENSE](https://github.com/stevepryde/sp-fidelity/blob/main/LICENSE) | Aktuelle MIT-Datei |
| S46 | [three.js LICENSE](https://github.com/mrdoob/three.js/blob/dev/LICENSE) | MIT, Copyright 2010–2026 |
| S47 | [three.js FSR1Node](https://threejs.org/docs/pages/FSR1Node.html) | Laufende Dokumentation |
| S48 | [AMD FSR2.3.4](https://gpuopen.com/manuals/fsr_sdk/techniques/super-resolution-temporal/) | Version 20.8.2025; Tabelle ohne eigenes Messdatum |
| S49 | [AMD FSR1 Spatial Super Resolution](https://gpuopen.com/manuals/fidelityfx_sdk/techniques/super-resolution-spatial/) | Laufendes Handbuch, FSR1.2 |
| S50 | [pmndrs/upscaler Inputs and contracts](https://github.com/pmndrs/upscaler/blob/main/docs/inputs-and-contracts.md) | Aktueller Quellstand |
| S51 | [NVIDIA DLSS-SR Integration Checklist](https://github.com/NVIDIA-RTX/Streamline/blob/main/plugins/streamline-agent-skills/skills/integrate-dlss-sr/references/integration-checklist.md) | Aktuelle Integrationsdokumentation |
| S52 | [MDN GPUQueue.onSubmittedWorkDone](https://developer.mozilla.org/en-US/docs/Web/API/GPUQueue/onSubmittedWorkDone) | Laufende API-Dokumentation |

[S01]: https://www.w3.org/TR/webgpu/
[S02]: https://developer.chrome.com/blog/new-in-webgpu-129
[S03]: https://developer.chrome.com/blog/new-in-webgpu-155-156
[S04]: https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/155
[S05]: https://developer.chrome.com/blog/new-in-webgpu-119
[S06]: https://developer.chrome.com/blog/new-in-webgpu-132
[S07]: https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/platform/runtime_enabled_features.json5
[S08]: https://developer.chrome.com/docs/web-platform/webgpu/developer-features
[S09]: https://toji.dev/2026/10/06/webgpu-bindless.html
[S10]: https://github.com/pmndrs/upscaler
[S11]: https://threejs.org/docs/pages/TRAANode.html
[S12]: https://threejs.org/docs/pages/TAAUNode.html
[S13]: https://github.com/pmndrs/upscaler/blob/main/LICENSE
[S14]: https://docs.rs/sp-fidelity-wgpu/0.3.4/src/sp_fidelity_wgpu/lib.rs.html
[S15]: https://github.com/stevepryde/sp-fidelity/blob/main/crates/sp-fidelity/CONFORMANCE.md
[S16]: https://github.com/firdawolf/AMD-FSR1-wgpu-shader
[S17]: https://github.com/pmndrs/gi/blob/main/PROGRESS.md
[S18]: https://moonlightweb.top/mwsr/
[S19]: https://github.com/pmndrs/gi/blob/main/docs/api/three.md
[S20]: https://html.spec.whatwg.org/multipage/webappapis.html
[S21]: https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame
[S22]: https://github.com/MONZikWasTaken/Framegen
[S23]: https://github.com/ajccarlson/flux-fidelity
[S24]: https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_G.md
[S25]: https://github.com/intel/xess/blob/main/doc/xess_fg_developer_guide_english.md
[S26]: https://gpuopen.com/manuals/fsr_sdk/techniques/super-resolution-ml/
[S27]: https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-ml/
[S28]: https://github.com/gpuweb/gpuweb/issues/11053
[S29]: https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases
[S30]: https://docs.rs/wgpu/30.0.2/wgpu/struct.Device.html
[S31]: https://docs.rs/wgpu/latest/wgpu/type.SurfaceConfiguration.html
[S32]: https://docs.rs/wgpu/latest/wgpu/enum.SurfaceColorSpace.html
[S33]: https://docs.rs/wgpu/30.0.2/wgpu/struct.Features.html
[S34]: https://www.nvidia.com/en-us/products/workstations/professional-laptops/compare/
[S35]: https://www.intel.com/content/www/us/en/products/compare.html?productIds=241747%2C241751
[S36]: https://dawn.googlesource.com/dawn/+/HEAD/src/dawn/native/d3d12/PhysicalDeviceD3D12.cpp
[S37]: https://developer.chrome.com/blog/new-in-webgpu-142
[S38]: https://developer.chrome.com/blog/new-in-webgpu-143
[S39]: https://developer.chrome.com/blog/new-in-webgpu-151-152
[S40]: https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/157
[S41]: https://developer.mozilla.org/en-US/docs/Web/API/GPUCanvasContext/configure
[S42]: https://html.spec.whatwg.org/multipage/canvas.html
[S43]: https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range
[S44]: https://www.w3.org/TR/mediaqueries-5/#dynamic-range
[S45]: https://github.com/stevepryde/sp-fidelity/blob/main/LICENSE
[S46]: https://github.com/mrdoob/three.js/blob/dev/LICENSE
[S47]: https://threejs.org/docs/pages/FSR1Node.html
[S48]: https://gpuopen.com/manuals/fsr_sdk/techniques/super-resolution-temporal/
[S49]: https://gpuopen.com/manuals/fidelityfx_sdk/techniques/super-resolution-spatial/
[S50]: https://github.com/pmndrs/upscaler/blob/main/docs/inputs-and-contracts.md
[S51]: https://github.com/NVIDIA-RTX/Streamline/blob/main/plugins/streamline-agent-skills/skills/integrate-dlss-sr/references/integration-checklist.md
[S52]: https://developer.mozilla.org/en-US/docs/Web/API/GPUQueue/onSubmittedWorkDone
