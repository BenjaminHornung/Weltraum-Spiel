## Empfehlung in fünf Sätzen

Für Hestia empfehle ich einen Rasterrenderer mit exakter Voxeltraversierung, einem begrenzten DDGI-inspirierten Sondensystem für diffuses indirektes Licht und gesondert budgetierten Reflexionsstrahlen. Vor diesen Lichtstufen müssen ein nächster geometrischer Treffer, konsistente Materialdaten, lineare HDR-Farben, Bewegungsvektoren und eine von der Kamera unabhängige Änderungsverfolgung entstehen. Im Browser sollte eine eigene WGSL-Rekonstruktion zunächst zeitliche Kantenglättung und anschließend moderate zeitliche Hochskalierung liefern, während ein vollständiger Software-Pfad-Tracer als zuschaltbare Qualitäts- und Referenzstufe entwickelt wird. Flächencaches und Surfels bleiben gezielte Alternativen, Brixelizer ein möglicher nativer Vergleichskandidat und ReSTIR eine spätere Sampling-Erweiterung für viele Lichtquellen oder komplexere Pfade. Für den nativen Bau sind FSR, XeSS und DLSS über backendabhängige wgpu-Anbindungen möglich, doch Zwischenbildberechnung braucht zusätzlich eine eigene Präsentationsintegration und behebt weder das Physiklimit noch verzögert aktualisierte Beleuchtung.

# Hestia Engine V2: Lichtstufen, Rekonstruktion und native Erweiterungen

**Stand: 30. November 2026.** Technischer Entwurf und Quellenprüfung, keine Implementierung. Das Repository wurde nicht verändert. Grundlage des aktuellen Kernstands ist die beigefügte ZIP bis Paket 2.3b; die Konzeptbilder dienen ausschließlich als visuelle Zielvorstellung.

## 1. Belegstatus und untersuchte Ausgangslage

Im gesamten Bericht bedeuten:

- **[B] Belegt:** unmittelbar im gelieferten Quellcode, dessen Messdateien oder einer angegebenen Primärquelle nachgelesen.
- **[R] Rechnung:** aus ausdrücklich genannten Größen berechnet; keine Laufzeitmessung.
- **[E] Entwurf:** eigene Empfehlung für Hestia, einschließlich vorgeschlagener Qualitätsgrenzen.
- **[S] Schätzung:** ungemessene Planungsannahme; muss auf den Zielgeräten geprüft werden.

Die Befunde zum Istzustand sind statisch geprüft. Die historischen Messwerte wurden aus dem Export übernommen und mit seinen Zusammenfassungen abgeglichen. Es wurden hier weder neue GPU-Messungen noch Browser-Benchmarks ausgeführt. Der reduzierte Export enthält außerdem nicht die lokalen Rapier-/Parry-Abhängigkeiten für einen unabhängigen Neubau; das beeinträchtigt die Rendererlektüre nicht, begrenzt aber die Reproduzierbarkeit der enthaltenen Buildberichte. [Z1, Z7]

### 1.1 Was das heutige Licht tatsächlich berechnet

**[B]** Der aktive Pfad unter `apps/weltraum-browser/src/engine-v2` rasterisiert Greedy-Quads und berechnet danach Sichtbarkeit im Voxelraster. Je gültigem Lichtsample gibt es vier AO-Abfragen bis 1,5 m und höchstens einen Sonnenstrahl bis 64 m. Der Shader liefert skalare Verdeckungsfaktoren, keine von anderen Oberflächen zurückgestrahlte Lichtenergie. Die heutige Helligkeitsformel lautet:

```text
Helligkeit = 0.31 + 0.31 * AO
             + 0.65 * max(0, dot(Normale, Sonnenrichtung)) * Sonnensicht
```

Der feste Anteil `0.31` bleibt auch bei vollständiger Verdeckung bestehen. Diesen Term zusätzlich zu einer neuen physikalisch motivierten GI stehenzulassen würde insbesondere Höhlen und Innenräume zu hell machen. [Z2]

**[B]** Bei 1920 × 1080 wird das Licht mit 960 × 540 Samples berechnet. Vier wechselnde Positionen im jeweiligen 2 × 2-Pixelblock und ein zeitlicher Mittelwert stabilisieren die Ausgabe. Die Historie gilt nur bei exakt unverändertem Kameraauge und Vorwärtsvektor. Es gibt noch keine Bewegungsreprojektion, keine jitternde Geometrieprojektion und keine zeitliche Rekonstruktion des vollständigen Farbbilds. Die Lichtstrahlen werden bereits vor dem Historientest neu berechnet; diese Historie spart also keine Strahlen. [Z2, Z3]

**[B]** Das statische Lichtgitter umfasst fest 512 × 128 × 512 Zellen, also **64 × 16 × 64 m**. Leere 8-m-Gruppen und 2-m-Blöcke werden übersprungen. Bewegte Körper besitzen eigene lokale Belegungsbitfelder; ein Welt-AABB-Baum grenzt relevante Körper ein. Das sind brauchbare Bausteine für weitere Strahlverfahren, aber noch kein nachladender Kilometerweltrenderer. [Z4]

**[B]** `occluded()` liefert nur `bool`: zuerst irgendeine Terrainverdeckung, anschließend irgendeine Körperverdeckung. Für Schatten reicht das. GI und Spiegelungen benötigen dagegen den **global nächsten Treffer** mit Entfernung, Normale und Material. Im aktuellen G-Buffer kennzeichnet `normal.w` lediglich Terrain oder Körper; eine stabile Oberflächenidentität fehlt. Ebenso fehlen ein Render-Materialvertrag mit Rauheit und Emission sowie ein radiometrisches HDR-Zwischenbild. [Z2, Z3]

### 1.2 Welche gemessenen Zeiten belastbar sind

**[B]** Die jüngste Reihe stammt vom Messcommit `08c57483`, mit sichtbarem Chrome 158 auf dem Laptop im Netzbetrieb. Die Tabelle zeigt Mediane der drei jeweiligen Lauf-p95-Werte bei 1920 × 1080; sie sind weder Mittelwerte aller Frames noch Maximalzeiten. [Z5]

| Szene | RTX PRO 500: GPU-Bild / Half-Light | Arc Pro 140T: GPU-Bild / Half-Light |
|---|---:|---:|
| Halle, ohne Limit | 0,76 / 0,61 ms | 3,23 / 1,48 ms |
| Turm, ohne Limit | 1,25 / 0,97 ms | 5,76 / 3,49 ms |
| Haufen 800, ohne Limit | 2,10 / 1,67 ms | 5,03 / 2,60 ms |
| Zehn Kugeln, ohne Limit | 1,41 / 0,85 ms | 5,45 / 2,72 ms |
| Turm, 20 FPS | 5,66 / 3,04 ms | 5,30 / 3,50 ms |

**Wichtige Messgrenze:** `gpuLightP95Ms` ist ausschließlich `p95(halfLightMs)`. Compose wird separat erfasst. Auch die GPU-Bildzeit enthält nicht sämtliche CPU-Uploads, Queue-Wartezeiten und den physischen Scanout. Die Formulierung „Licht kostet 1 bis 3,5 ms“ ist deshalb eine brauchbare Orientierung, aber kein vollständiges Kostenmodell für eine neue Beleuchtungspipeline. [Z3, Z6]

Das im Auftrag genannte Limit von ungefähr 270 gleichzeitig bewegten Fragmenten betrifft die Simulation unter ihren Messbedingungen. Weniger Renderpixel, bessere GI oder generierte Zwischenbilder beschleunigen Rapier nicht. Eine gemeinsame Verbesserung entsteht nur, wenn tatsächlich ein GPU- oder Präsentationsengpass vorliegt. **[E]** Simulation, Renderer und Präsentation deshalb getrennt budgetieren.

### 1.3 Was die Zielbilder für die Prioritäten bedeuten

**[E, Bildinterpretation]** Die Bilder verlangen vor allem helle, farbige Schattenbereiche, warme Rückstrahlung von Sand und Fels, kühleres Himmelslicht unter Baumkronen, klar erkennbare Wasserreflexionen und atmosphärische Tiefenstaffelung. Dichte kleine Würfel und Pflanzen dürfen bei Kamerabewegung nicht zu einer glatten Fläche verschmieren. Das spricht für stabile diffuse Beleuchtung, eine saubere Wasseroberfläche und kontrollierte zeitliche Filterung als frühe Investitionen. Aus Konzeptgrafiken lässt sich weder ein bestimmter Lichtalgorithmus noch eine erreichbare Bildrate ableiten.

## 2. Vergleich der Lichtverfahren

Die Verfahren sind keine gleichartigen Komplettlösungen: Flächencache, Sonden und Surfels bestimmen hauptsächlich, **wo Licht gespeichert wird**; ReSTIR bestimmt, **welche Samples wiederverwendet werden**; SVGF und NRD rekonstruieren verrauschte Signale. Brixelizer bringt zusätzlich eine Geometrieapproximation mit. [Q03–Q15]

| Option | Stärken in einer Voxelwelt | Verhalten bei Zerstörung | Browser ohne Hardware-RT | Aufwand und Grenzen | Urteil für Hestia |
|---|---|---|---|---|---|
| **Cache pro exponierter Voxelfläche** | Eindeutige Lage und Normale; stabile lokale Schlüssel; gute Nähe zur blockigen Oberfläche | Neue und entfernte Flächen einfach erkennbar; beleuchtete Nachbarflächen benötigen zusätzliche Invalidierung | Eigene WGSL-Implementierung gut möglich | Speicher folgt der exponierten Fläche; feine Vegetation teuer; diffuser Wert bildet keine scharfe Reflexion ab | Gute begrenzte Alternative im Nahbereich, kein weltweiter Cache jeder 0,125-m-Fläche |
| **DDGI / Irradiance-Probes** | Speicher weitgehend unabhängig von Dreiecks- und Flächenzahl; bewegte Empfänger leicht abfragbar | Irradiance und Sichtbarkeitsmomente gemeinsam aktualisieren; langsame Historie kann nachleuchten | Algorithmus mit eigener Voxeltraversierung möglich; RTXGI-SDK nicht direkt im Browser | Probeplatzierung, kleine Kammern, Leaks und Updateverzögerung | Empfohlene erste diffuse GI-Stufe [Q03–Q05] |
| **Surfels / GIBS** | Lichtarbeit an tatsächlich benötigten Oberflächen; geeignet für beliebige Geometrie | Surfels löschen, erzeugen und verschieben; neue Oberflächen brauchen Abdeckung | Algorithmisch möglich; veröffentlichte GIBS-Systeme nutzen Hardware-RT | Platzierung, Dichte, Hashing, Normalen, Lebensdauer und Fallback erhöhen Komplexität | Später sinnvoll bei viel beliebiger Meshgeometrie [Q06–Q07] |
| **AMD Brixelizer + GI** | Compute-basierte diffuse und spekulare GI; statische und dynamische Geometrie | Budgetierte Aktualisierung der SDF-Bricks; Lichtcache besitzt eigene Verzögerungen | Kein fertiger WebGPU-Pfad; nativer DX12-/Vulkan-Kandidat | Zusätzliche SDF-Repräsentation, erheblicher Speicher, Verlust kleiner Details | Native Vergleichsimplementierung, kein erster Browserausbau [Q08–Q10] |
| **ReSTIR DI** | Gute Auswahl bei vielen Lichtquellen oder emissiven Flächen | Alte Kandidaten und Sichtbarkeit erneut validieren | Eigene Reservoir- und Trace-Implementierung möglich | Reservoirspeicher, Gewichte und temporale Korrelationen; wenig Gewinn bei nur Sonne | Später bei vielen Leuchtquellen [Q11] |
| **ReSTIR GI / PT** | Wiederverwendung indirekter beziehungsweise allgemeinerer Lichtpfade | Geometrieänderung kann Verbindung, PDF und Visibility ungültig machen | Algorithmisch möglich, hoher Portierungs- und Prüfaufwand | Benötigt bereits Path Tracing; kein Ersatz für Tracing oder Entrauschung | Forschungsstufe nach einem funktionierenden Pfad-Tracer [Q12–Q13] |
| **Vollständiges Software-Path-Tracing** | Einheitlicher Lichttransport, Reflexion und Transmission; gute Referenz | Aktuelle Strahlen sehen Änderungen sofort; angesammelte Bilder müssen korrekt reagieren | Compute-Tracing möglich, keine RT-Hardware zwingend | Viele lange, inkohärente Strahlen; Rauschen; Wasser und kleine Emitter besonders schwierig | Zuschaltbare Qualitätsstufe, kein unbewiesener 60-FPS-Standard [Q16] |

Die Bewertungen sind **[E]**. Die verlinkten Quellen belegen die jeweiligen Verfahren, nicht deren Laufzeit auf Hestia.

### 2.1 Warum kein Lichtwert für jede Voxeloberfläche der Welt?

**[R]** Eine ebene Fläche enthält bei 0,125 m Zellkante 64 Einzelflächen je Quadratmeter. Bereits eine einzige Seite einer ebenen Fläche von 1 km² ergibt 64 Millionen Einträge. Bei 16 Byte je Eintrag sind das 976,56 MiB, bei 32 Byte 1.953,13 MiB. Felswände, Baumkronen, Unterseiten, Lookup-Indizes und zweite Zustände kommen hinzu.

**[E]** Ein Flächencache sollte deshalb nur exponierte, relevante Flächen aufnehmen und Lichtpatches gröber als die sichtbaren Würfel zulassen. Denkbar sind 0,25 bis 0,5 m große Patches auf koplanaren, materiell passenden Oberflächen. Sichtbare Geometrie bleibt dabei bei 0,125 m oder feiner. Ein Schlüssel aus Objektgeneration, lokaler Zelle und Flächenseite überlebt Remeshing; ein Dreiecksindex tut das nicht.

Für rein diffuse Oberflächen genügt eingehende Irradiance `E`; mit Albedo `ρ` ergibt sich `Lo = ρ E / π`. Ein einzelnes RGB pro Fläche beschreibt keine blickabhängige glänzende Reflexion. Auch ist „exponiert“ nicht gleich „gerade im Kamerabild“: Eine Fläche hinter der Kamera kann für indirektes Licht weiterhin wichtig sein.

**[B]** Der Hestia-Plan nennt einen Face-Cache als spätere schwache Stufe beziehungsweise Träger indirekten Lichts. Der aktive Renderer verwendet diesen Cache derzeit nicht. **[E]** Die Empfehlung für Sonden als erste vollständige diffuse GI ist eine vorgeschlagene Priorisierung dieses offenen Planpunkts, keine bereits getroffene Projektentscheidung. [Z7]

### 2.2 DDGI und Surfels: unterschiedliche Fehlerbilder

**[B]** DDGI kombiniert richtungsabhängige Irradiance mit Distanzmomenten und einer sichtbarkeitsbewussten Interpolation. Produktionsvarianten verwenden Probeverschiebung, Klassifikation und mehrere räumliche Auflösungen. Dennoch bleiben problematische Probeplätze, Leaks an Ecken und Verzögerungen bei Lichtänderungen dokumentierte Grenzen. [Q03–Q05]

**[E]** Eine 12,5 cm dicke Wand verlangt keine 12,5-cm-Sondenabstände. Die Wand muss in der Strahlgeometrie erhalten bleiben; außerdem braucht jede relevante Raumregion brauchbare Probes. Sehr kleine geschlossene Kammern können durch ein grobes Raster vollständig verfehlt werden. Dann helfen zusätzliche lokale Probes oder ein begrenzter Flächencache, nicht bloß längere zeitliche Mittelung.

**[B]** GIBS verteilt einen Lichtcache auf Surfels. Die veröffentlichte Produktionsfassung verwendet zusätzlich ein Probefeld als Unterstützung und Fallback. Neu sichtbare Flächen erhalten ihre Surfelabdeckung über mehrere Frames; die Autoren beschreiben auch Bias- und Normalenprobleme. [Q06–Q07]

**[E]** Hestias axis-aligned Voxeloberflächen liefern bereits eine brauchbare Oberflächendiskretisierung. Ein allgemeines Surfel-Platzierungssystem hätte zunächst wenig Vorteil gegenüber daraus abgeleiteten Patches. Es wird interessanter, sobald viele nicht voxelbasierte Meshes, stark verformbare Oberflächen oder sehr unterschiedliche Detaildichten hinzukommen.

### 2.3 Brixelizer ist hardwareunabhängiges Tracing, aber keine kostenlose Wiederverwendung

**[B]** Brixelizer erzeugt dünn besetzte Distanzfelder aus Dreiecksgeometrie. Brixelizer GI arbeitet in Compute ohne Hardware-Raytracing und ergänzt Radiance- und Irradiance-Caches. Die Dokumentation beschreibt das Einspeisen vorheriger Beleuchtungsbilder; ein SDF selbst enthält noch keine Materialbeleuchtung. [Q08–Q10]

**[E]** Hestia müsste damit aus bereits vorhandener Voxelbelegung beziehungsweise ihren Meshes eine zweite Geometrierepräsentation erzeugen. Für gemischte Dreiecksgeometrie kann das sinnvoll sein. Für zerstörbare Würfel muss der Nutzen die zusätzlichen Updates, Speicher und Auflösungsfehler rechtfertigen. Insbesondere schmale Öffnungen und dünne Wände dürfen im SDF nicht verschwinden.

Die GDC-2024-Folien dokumentieren zudem eine Abhängigkeit der Radiance-Einspeisung von sichtbaren Oberflächen. Eine Änderung außerhalb des Bildes kann deshalb geometrisch bereits erfasst sein, während ihre Beleuchtung noch veraltet ist. Das ist für Hestias frei zerstörbare Welt ein wichtiger Vergleichstest. Aktuelle SDK-Versionen und konkrete Einspeisevarianten müssen gesondert geprüft werden. [Q09]

### 2.4 ReSTIR erst für ein konkretes Samplingproblem

**[B]** ReSTIR DI behandelt die Auswahl direkter Lichtbeiträge. ReSTIR GI resampelt indirekte Pfade; ReSTIR PT erweitert die Wiederverwendung allgemeinerer Pfade. Keines dieser Verfahren erzeugt ohne weitere Strahlabfragen einen frei abfragbaren räumlichen Lichtcache. [Q11–Q13]

**[E]** Für Sonne und Himmel lohnt der erste Aufwand eher in exakte Sichtbarkeit und gute Sondenupdates. Viele leuchtende Kristalle, Fenster oder Lavaoberflächen können später ReSTIR DI rechtfertigen. Nach einer Explosion muss ein wiederverwendeter Kandidat gültige Identität und aktuelle Sichtbarkeit besitzen. Die alte Visibility weiterzuverwenden, nur weil der Empfänger unverändert ist, erzeugt Licht durch neue Wände oder Schatten von bereits entfernten Hindernissen.

### 2.5 Ein verbreitetes Teardown-Missverständnis

**[B]** Die Entwicklerpräsentation von Gustafsson und Rundlett aus 2025 bezeichnet den ursprünglichen Teardown-Renderer ausdrücklich als ohne globale Beleuchtung und beschreibt ein Shadow Volume samt Aktualisierungskosten. Sie belegt keinen GI-Cache pro Voxelfläche. Gustafssons neuer Renderer mit GI und Reflexionen ist davon zu unterscheiden und stützt sich auf Hardware-Raytracing. Teardown taugt hier als Quelle für Voxeltraversierung und Zerstörbarkeit, nicht als Nachweis, dass genau die vorgeschlagene Browser-GI bereits unter vergleichbaren Bedingungen funktioniert. [Q17–Q18]

## 3. Konkrete Lichtstufen für Hestia

Alle folgenden Stufen sind **[E]**. Der gemeinsame Simulationskern bleibt autoritativ; Beleuchtungsqualität verändert weder Zerstörung noch Kollisionen.

| Stufe | Ergebnis | Wesentliche neue Bausteine | Bewusste Grenze |
|---|---|---|---|
| **L0: direkte Basis** | Sonne, Himmel, kurze Kontaktverdeckung, Dunst | HDR, Materialvertrag, verlässliche Fernsichtbarkeit | Noch kein farbiges Bounce-Licht |
| **L1: diffuse GI** | Farbrückstrahlung von Fels, Sand und Bewuchs | DDGI-inspirierte Sonden, nächste Treffer, persistente Invalidierung | Zunächst ein diffuser Bounce; kleine bewegte Trümmer sind keine GI-Verdecker |
| **L2: Reflexionen** | Wasser, nasse Flächen, Metall | Screen-Space-Suche plus Voxelstrahlen, separater spekularer Filter | Begrenzte Reflexionstiefe; keine korrekten Wasserkaustiken |
| **L3: erweiterte GI** | Mehrfachrückstrahlung, viele Emitter | Optionale Rückkopplung, gezielte dynamische Beiträge, später ReSTIR DI | Höhere Kosten und längere Konvergenz |
| **L4: Pfad-Tracer** | Einheitlicher Lichttransport als Qualitätsmodus | BSDF-Sampling, NEE/MIS, mehrere Bounces, eigener Rekonstruktionspfad | Keine zugesicherte 60-FPS-Leistung auf dem Laptop |

TAA beziehungsweise TAAU ist eine **separate Achse** und kann bereits L0 stabilisieren. Ebenso sind native Upscaler und Frame Generation unabhängig von der gewählten GI-Stufe.

### 3.1 Gemeinsame Datenverträge

Die folgenden Strukturen sind schematische Verträge, keine bereits ABI-fertigen Rust-/WGSL-Layouts:

```rust
struct RenderSnapshot {
    simulation_tick: u64,
    world_revision: u64,
    changed_chunks: Vec<ChunkDelta>,
    body_poses: Vec<BodyPose>,
    material_revision: u32,
    light_revision: u32,
}

struct TraceHit {
    status: HitStatus, // Hit | EscapedScene | UnknownRegion | BudgetExceeded
    distance_world: f32,
    normal_world: Vec3,
    object_slot: u32,
    object_generation: u32,
    local_voxel_and_face: u32,
    material_id: u32,
}

struct LightingDirtyRegion {
    bounds_world: Aabb,
    geometry_epoch: u32,
    material_epoch: u32,
    flags: u32, // topology, material, emitter, relocation, streaming
}

struct ProbeMeta32 {
    // 32 Byte, acht 32-Bit-Lanes; tatsächliches Layout explizit packen
    offset_and_confidence: [f32; 4],
    generation_epoch_frame_flags: [u32; 4],
}
```

Für GPU-Identitäten keine zufällig kollidierenden 32-Bit-Hashes als alleinige Wahrheit verwenden. Ein `rg32uint`-Schlüssel kann einen versionierten residenten Chunk-/Körperseiten-Slot und die lokale Zelle samt Flächenseite codieren. Seine Zuordnungstabelle arbeitet pro Geometrieseite, nicht mit einer eigenen CPU-Zeile für jede exponierte Voxelfläche. Bitaufteilung, maximale Seitenzahl und Generationsüberlauf müssen zum begrenzten Pool passen; bei drohendem Überlauf ist eine kontrollierte History-Rücksetzung nötig. Alte Slots erst nach Ablauf aller GPU-Nutzer wiederverwenden. Greedy-Quads müssen den lokalen Zellbezug weiterhin rekonstruierbar machen.

Materialdaten liegen getrennt von Kollisionsdaten: lineare Albedo, Rauheit, Metallanteil oder F0, Emission und Flags für Wasser beziehungsweise Blattwerk. Eine feste Palette pro Stoff reicht als Anfang; das Material eines Fragments bleibt in dessen lokalem Raum stabil. Bewegtes Holz darf nicht allein wegen seiner neuen Weltkoordinate eine andere Farbe bekommen.

### 3.2 Strahlgeometrie weiterverwenden und präzisieren

`trace_any` bleibt für Sichtbarkeit erhalten. Daneben entsteht `trace_closest`, das Terrain und Körper gemeinsam nach Distanz vergleicht. Beide verwenden dieselben belegten Zellen und denselben konsistenten Render-Snapshot. In einem gedrehten Körper läuft die DDA im lokalen Voxelraum; Treffer und Normalen werden anschließend in den Weltraum zurücktransformiert.

Für größere Welten braucht die feste Lichtbox eine dünn besetzte Seitentabelle. Eine naheliegende Einheit bleibt der 16³-Chunk: 512 Byte Belegungsbits, Chunkgeneration, Materialseiten und grobe Belegungsstufen. Die Ferne kann gröbere Repräsentationen verwenden. **Render-LOD und Strahl-LOD brauchen eine gemeinsame Regel**, damit ein sichtbares Loch nicht für Schatten wieder als geschlossen gilt.

Weltadressen werden aus ganzzahligen Chunkkoordinaten und lokalen Zellindizes gebildet; GPU-Positionen liegen relativ zum aktuellen Renderursprung. Bei dessen Verschiebung müssen vorherige Posen, Probeadressen und Bewegungsvektoren dieselbe Umrechnung erhalten. So wird die 12,5-cm-Zelle nicht durch große absolute Float-Koordinaten unzuverlässig.

Ein nicht geladener Chunk ist weder Luft noch Himmel. `UnknownRegion` löst Nachladen oder einen ausdrücklich gröberen Fallback aus und senkt die History-Konfidenz. Auch ein wegen Iterationsbudget beendeter Strahl ist kein belegter Miss. Sonst werden aus Leistungsgrenzen helle Lichtlecks.

Für Körper ist Refitting des vorhandenen AABB-Baums bei reiner Bewegung ein Kandidat; Neuaufbau bleibt bei schlechter Baumqualität oder neuer Mitgliedschaft nötig. **[S]** Ob CPU-Refit oder GPU-Aufbau gewinnt, ist zu messen. Eine große zerstörte Szene rechtfertigt keinen linearen Test sämtlicher Körper für jeden GI-Strahl.

### 3.3 Begrenzte Sondenfelder

**Startkonfiguration [E]:** drei kamerafolgende Felder mit je 16 × 8 × 16 Sonden, insgesamt 6.144. Sie folgen einem weltfesten Gitter mit Ringpufferzuordnung; bei einer Verschiebung werden nur neu zugeordnete Schichten zurückgesetzt.

| Feld | Sondenabstand | Ungefähre räumliche Abdeckung inklusive Randzellen | Maximale lokale Trace-Reichweite als Startwert |
|---|---:|---:|---:|
| Nah | 2 m | 32 × 16 × 32 m | 32 m |
| Mittel | 8 m | 128 × 64 × 128 m | 96 m |
| Fern | 32 m | 512 × 256 × 512 m | 256 m |

Die äußersten Sondenmittelpunkte liegen jeweils nur `(Anzahl − 1) × Abstand` auseinander; am Rand ist Überlappung nötig. Die angegebenen Abdeckungen sind daher keine überall gleich gut nutzbaren Innenvolumina. Bei kilometerweiter Sicht dominiert außerhalb dieser Felder direkte Sonne, Himmel und Atmosphäre; lokale GI wird dort zunächst grob angenähert. Ein größerer Sichtbereich erzwingt kein kilometerweites Feld fein aufgelöster Sonden.

Pro Sonde werden gespeichert:

- Irradiance in einem octahedralen Atlas: 6 × 6 innere Texel plus Rand, also 8 × 8 `rgba16float`.
- Richtungsabhängige erste und zweite Distanzmomente: 14 × 14 innere Texel plus Rand, also 16 × 16 `rg32float`.
- 32 Byte Metadaten für Verschiebung, Konfidenz, Generation, Invalidierungsepoche, letzten Updateframe und Zustand.

**Browserdetail [B/E]:** `rg16float` als Compute-Storage-Textur braucht laut aktueller Spezifikation das optionale Feature `texture-formats-tier1`. Der portable Entwurf verwendet deshalb zunächst `rg32float` und vier `textureLoad`-Zugriffe für einen manuellen bilinearen Momentenlookup. Optional kann ein geprüfter Adapter auf `rg16float` oder gepackte Halbpräzision umstellen. Bei Halbpräzision müssen Distanzen pro Feld normalisiert werden; unnormalisierte Distanzquadrate bei 256 m überschreiten bereits den endlichen FP16-Bereich. Normalisierung verhindert jedoch nicht den Präzisionsverlust bei der Varianzbildung. [Q01]

Probes innerhalb fester Zellen werden verschoben oder deaktiviert. Ihre Gültigkeit wird nach Zerstörung und Nachladen erneut geprüft. Zusätzliche lokale Sonden für kleine Innenräume sind eine begrenzte spätere Erweiterung, kein Grund, das gesamte Raster auf Voxelauflösung zu bringen.

### 3.4 Update und Energiebehandlung

**[E]** Ausgangsbudget: 512 Probes pro gerendertem Szenenbild, je 32 Richtungen. Das erzeugt 16.384 sekundäre Strahlen und höchstens ebenso viele zusätzliche Sonnen-Sichtbarkeitstests an Treffern. Klassifikations- und Wiederholungsstrahlen müssen aus demselben Budget bezahlt oder separat ausgewiesen werden.

32 Richtungen sind ein laufender Updateblock, keine vollständige Initialisierung nach einem Reset. Deterministisch wechselnde Richtungssets, ein Warmup-Zustand und konservative Konfidenz verhindern, dass eine frisch beschriebene Sonde sofort als verlässlich gilt. Als Versuch können neue Sonden 128 Bootstrapstrahlen erhalten; im selben Gesamtbudget bleiben dann höchstens 128 solche Jobs statt 512 regulärer Jobs. Auch 128 Strahlen garantieren weder vollständige Sichtbarkeit noch die Erfassung schmaler Öffnungen. Die 14 × 14 Momententexel sind gefaltete Richtungsdarstellungen, keine 196 voneinander unabhängigen Strahl-Bins.

**Integrationsfalle [B]:** RTXGI unterscheidet feste Strahlen zur Klassifikation/Relocation von den Strahlen für das Irradiance-Blending. Ein übernommener Pfad mit ausschließlich 32 Fixed Rays wäre deshalb kein reguläres GI-Update. Der eigene Entwurf muss diese Budgets trennen oder eine eigene Klassifikation verwenden. [Q05]

Bei einem Treffer wird zunächst nur dessen direkte Beleuchtung ausgewertet. Ein Miss liefert Himmelsradiance, sofern die Szene tatsächlich verlassen wurde. Der Sonnenkörper wird bei dieser Variante nicht zusätzlich in die diffuse Himmelsquelle eingerechnet; seine Energie kommt über den expliziten Sonnenbeitrag. Sonst wird die Sonne doppelt gezählt.

Die erste Version verwendet keine zuvor berechnete GI zur erneuten Beleuchtung des sekundären Treffers. Sie liefert damit einen begrenzten diffusen Bounce und Himmelsbeleuchtung. Mehrfachrückstrahlung kann später per Rückkopplung aus dem vorherigen konsistenten Zustand hinzukommen. Diese Erweiterung ist eine verzögerte Näherung und muss auf Energieaufbau, Drift und Konvergenz geprüft werden.

Auch die Beleuchtung des sekundären Treffers braucht eine definierte Himmelsverdeckung. Ein pauschal unverschatteter Ambient-Term an diesem Treffer würde indirekt wieder Licht in geschlossene Räume einspeisen. Ein günstiger Start beschränkt den dortigen direkten Beitrag auf Sonne und Emission; verschattetes Himmelslicht am sekundären Treffer wird erst mit zusätzlichen, budgetierten Samples ergänzt. Dieser Start unterschätzt einen Teil der Himmelsrückstrahlung und muss als solche Näherung bezeichnet werden.

Am sichtbaren Empfänger stammt die diffuse Himmelsbeleuchtung bereits aus den Probe-Misses. Sie darf nicht nochmals vollständig als separates Ambientlicht addiert werden. Kurze AO dient höchstens als begrenzte Kontaktkorrektur für nicht aufgelöste Details. Großräumige AO pauschal mit bereits sichtbarkeitsgewichteter GI zu multiplizieren würde Schatten doppelt abdunkeln.

Ein Update mischt Irradiance und Distanzinformationen kontrolliert und macht sie gemeinsam nutzbar. Die Metadaten unterscheiden **neue Messwerte** von einer **Invalidierungsepoche**: Würde jeder normale Probe-Refresh als neue Oberfläche gelten, würde die Bildschirmhistorie dauerhaft verworfen.

Bei teilweisen Updates eines Ping-Pong-Atlaspaars müssen auch die unveränderten Probes konsistent bleiben. Der einfache Anfang kopiert den aktuellen Atlaszustand in den nächsten Zustand und überschreibt anschließend die gewählten Probes; Metadaten und neue Clipmap-Slots werden passend behandelt. Später kann gezielte Seitensynchronisierung diese Kopien ersetzen. Der Kopieraufwand gehört zum Budget.

### 3.5 Bewegte Trümmer: den Qualitätskompromiss explizit machen

**[E]** In L1 empfangen kleine bewegte Körper die aktuelle Sondenbeleuchtung und erzeugen weiterhin direkte Schatten sowie Kontaktverdeckung. Sie werden zunächst nicht in den längerfristigen diffusen Lichttransport eingerechnet. Das vermeidet, dass hunderte kleine Körper bei jeder Poseänderung große Probeumgebungen entwerten.

Das ist eine sichtbare Näherung: Ein bewegter heller Trümmerhaufen liefert weniger Farbrückstrahlung, und ein provisorischer Verschluss aus vielen ausgeschlossenen Kleinteilen kann indirektes Licht durchlassen. Große lichtblockierende Körper dürfen deshalb nicht unter dieselbe Regel fallen. Sie gehören bereits in L1 zur GI-Geometrie; ihre alten und neuen Weltboxen gehen bei Bewegung in die Invalidierung ein. Weitergehende Beiträge des Kleinschutts bleiben eine spätere Qualitätsstufe.

Die Sichtbarkeitsmaske muss für Probe-Trefferstrahlen **und deren Sonnenstrahlen am sekundären Treffer** gleich sein. Andernfalls gelangen bewegte Trümmerschatten doch in den Cache, ohne dessen Invalidierung auszulösen. Primäre Sonnenschatten und Reflexionen verwenden weiterhin die vollständige sichtbare Geometrie. Die Entscheidung erfolgt über eine explizite Renderklasse; als zu prüfender Startwert gelten Körper ab 1 m größter AABB-Ausdehnung als GI-relevant, wobei flächige Verschlüsse zusätzlich nach projizierter Fläche eingestuft werden müssen.

Viele gleichzeitig bewegte große Blocker können wiederholt große Bereiche entwerten. Das Strahlbudget bleibt dann begrenzt, und die GI fällt vorübergehend auf unsichere neue Samples beziehungsweise den definierten Ersatz zurück. Eine dauerhaft vollständig konvergierte GI während beliebiger Massenzerstörung wird damit nicht versprochen. Der Anteil ungültiger Probes ist gerade in diesem Fall eine eigene Qualitätsmetrik.

Wenn ruhende Trümmer wieder Terrain werden, erfolgen Entfernen des Body-Eintrags und Einfügen des statischen Volumens in derselben Renderrevision. Danach entsteht ein gewöhnliches statisches GI-Update. Weder ein Zwischenframe mit doppelter Geometrie noch ein Frame ohne Geometrie ist zulässig.

### 3.6 Zerstörung: Geometrie und Beleuchtung verschieden behandeln

**Die zentrale Regel [E]: Ein veralteter Lichtwert darf sofort unbrauchbar werden, auch wenn sein Ersatz erst später fertig wird.**

1. Den vollständigen Render-Snapshot übernehmen und Geometrie, Material sowie Strahlstrukturen konsistent aktualisieren.
2. Alte und neue Weltboxen der Änderung erfassen. Änderungen an Emission, Material oder geladener Geometrie zählen ebenfalls.
3. Betroffene Probes konservativ über die jeweilige maximale Trace-Reichweite markieren. Nur die Projektion des geänderten Chunks zu markieren reicht nicht: Eine entfernte Wand kann die Beleuchtung unveränderter Empfänger ändern.
4. Irradiance und Distanzmomente der betroffenen Probes gemeinsam entwerten. Die Dirty-Daten bleiben erhalten, bis alle betroffenen Probes behandelt sind, auch nach Kamerabewegungen.
5. Sichtbare neue Oberflächen, Probes mit hoher Wirkung auf das aktuelle Bild und lange wartende Einträge bevorzugen. Eine feste Quote verhindert Verhungern unsichtbarer Einträge.
6. Im Lichtfilter und anschließend auch in der TAA-/TAAU-Farbhistorie lokale Beleuchtungsinvalidierung prüfen. Unveränderte Tiefe und Objekt-ID beweisen keine unveränderte GI; der letzte Rekonstruktionsschritt darf verworfenes altes Licht nicht wieder einmischen.
7. Bis zum Ersatz einen definierten Fallback verwenden, etwa fehlende Bounce-Energie plus wenige aktuelle Himmels-Sichtbarkeitssamples. Unbekannte Sichtbarkeit liefert keine erfundene volle Himmelshelligkeit.

Die konservative Reichweitenregel kann nach einem kleinen Edit viele Probes treffen. Sie ist eine robuste Startlösung, keine optimale Abhängigkeitsanalyse. Eine spätere Optimierung kann gespeicherte Strahlkorridore oder räumliche Abhängigkeitslisten nutzen. Dabei müssen auch ehemals leere Strahlwege erfasst werden; nur die Generation des früher getroffenen Chunks zu speichern erkennt neu hinzugekommene Blocker nicht.

Zusätzlich beeinflussen Änderungen die **Sonnensicht am sekundären Treffer**. Hierfür wird die Änderungsbox konservativ entgegen der Sonnenrichtung um die gültige Schattenreichweite extrudiert und danach um den Probe-Trace-Radius aufgeweitet. Ohne diese Erweiterung könnte das Entfernen oder Neubauen eines weit entfernten Schattenspenders falsches Bounce-Licht hinterlassen. Bei weiteren Bounces vergrößert sich der Einflussbereich erneut; die Ein-Bounce-Regel vereinfacht gerade diesen Vertrag. Sonnen-, Himmels- und Wolkenänderungen benötigen eigene Beleuchtungsinvalidierung.

Reine Lichtänderungen unterscheiden sich dabei von Geometrieänderungen: Ihre geometrischen Distanzmomente bleiben gültig. Kleine kontinuierliche Änderungen durch Tageszeit oder Wolken werden budgetiert nachgeführt, die Irradiance-History wird adaptiv verkürzt und die direkte Beleuchtung bleibt aktuell. Ein harter globaler Reset in jedem Bild würde den Warmup ständig neu starten. Große diskontinuierliche Lichtwechsel können dagegen eine gezielte Irradiance-Rücksetzung auslösen. Die Lichtrevision bezeichnet deshalb die Eingabedatenversion und ist nicht automatisch eine harte Invalidierungsepoche; die verbleibende Verzögerung indirekter Wetterbeleuchtung wird gemessen.

**[R]** Bei 256 Nahfeld-Updates pro Bild braucht ein Feld mit 2.048 Sonden acht Bilder für eine komplette Runde, bei 60 FPS etwa 133 ms. Je 128 Updates für Mittel- und Fernfeld ergeben jeweils 16 Bilder, etwa 267 ms. Das ist nur die Zeit bis zum nächsten Sampleblock, keine Garantie für fertig konvergierte Beleuchtung. Nach Massenzerstörung kann zunächst ein sichtbar dunklerer oder verrauschter Fallback auftreten.

Ein hoher konstanter History-Anteil wäre hier problematisch: Bei `α = 0,95` bleiben erst nach 45 Updates weniger als 10 % des alten Signals übrig. Deshalb nach echter Invalidierung zurücksetzen und bei Lichtänderungen adaptiv reagieren. Die Zwei-Bild-Sichtbarkeit einer Geometrieänderung ist ein anderes Ziel als die Konvergenz von indirektem Licht.

### 3.7 Ablauf eines Szenenbilds

```text
snapshot = newest_complete_simulation_snapshot()
apply_geometry_material_and_trace_updates(snapshot)
accumulate_persistent_lighting_dirty_regions(snapshot)

raster_gbuffer(current_pose, previous_rendered_pose, camera_jitter)
compute_motion_and_reactive_data()
render_direct_sun_and_short_contact_visibility()

invalidate_probes_from_dirty_regions()
probe_jobs = choose_budgeted_jobs(visible_priority, age_quota)
trace_and_shade_probe_jobs(probe_jobs)
publish_matching_irradiance_and_distance_moments()

gather_diffuse_gi_at_half_resolution()
reject_invalid_history_and_filter_diffuse()
compose_opaque_linear_hdr_without_reflections()
if reflections_enabled:
    prepare_water_surface_guides_if_needed()
    trace_budgeted_specular_samples()
    reject_invalid_reflection_history_and_filter_specular()
    combine_opaque_specular_with_linear_hdr()

render_water_and_other_supported_transparency()
temporal_reconstruct_to_output_resolution(lighting_invalidation)
tone_map_and_draw_output_resolution_ui()
submit_with_bounded_queue()
```

Dies ist die portable Reihenfolge. Native Upscaler können andere Exposure-, Eingabe- und Kompositionskonventionen verlangen; ihre Adapter setzen den gemeinsamen Vertrag in diese Konventionen um. Frame Generation liegt anschließend im Präsentationspfad.

## 4. Spiegelungen und Wasser

### 4.1 Ein Reflexionsterm aus mehreren möglichen Quellen

**[E]** L2 verwendet zunächst höchstens einen spekularen Sample pro ausgewähltem Pixel in halber Kantenauflösung. Material und Rauheit entscheiden, ob überhaupt ein Reflexionssample erforderlich ist. Matte Fels- und Grasflächen benötigen keine scharfe Spiegelung.

Die Quellenfolge lautet:

1. Screen-Space-Reflexion gegen eine Tiefenpyramide, sofern Treffer und Dickenschätzung plausibel sind.
2. Bei fehlendem oder unsicherem Screen-Space-Treffer ein global nächster Treffer im Voxelraster und Körperbaum.
3. Bei einem belegten Szenen-Miss die Himmels-/Umgebungsradiance; bei unbekanntem Weltbereich ein gekennzeichneter Fallback.

Diese Quellen bilden **gewichtete Alternativen für denselben Reflexionsterm**, keine drei vollständig addierten Spiegelungen. Der Screen-Space-Pfad darf nicht unkontrolliert das bereits tonemapped, mit Blickdunst versehene oder rekursiv spiegelnde Endbild zurücklesen. Als Anfang dient ein linearer, opaker Beleuchtungspuffer ohne den gerade erzeugten Reflexionsterm.

Am geometrischen Reflexionstreffer werden Material, direkte Beleuchtung und gegebenenfalls gültige diffuse Probe-Irradiance ausgewertet. Diese Verwendung von Probes begrenzt weitere diffuse Pfade und ist eine bewusste Näherung. Sie erzeugt keine beliebig tiefen korrekten Spiegelketten.

Die spekulare Historie braucht neben Primärtiefe, Normale und Bewegung auch Trefferdistanz und soweit möglich Identität beziehungsweise Bewegung des reflektierten Objekts. Ein unveränderter Wasserpixel kann ein völlig anderes Objekt reflektieren. Nur die Bewegung der Wasseroberfläche zu prüfen reicht deshalb nicht.

Diese Daten reichen bei ausgelassenen Strahlen noch nicht als Gültigkeitsbeweis: Ein neu eingefügter Blocker kann zwischen unverändertem Spiegel und unverändertem altem Treffer liegen. Deshalb auch gespeicherte Reflexionskorridore einschließlich früherer Miss-Wege und die Beleuchtungsabhängigkeit des sekundären Treffers invalidieren. Als einfacher konservativer Anfang wird bei relevanten Geometrie- oder Beleuchtungsänderungen die betreffende Reflexionshistorie gröber zurückgesetzt. Ein nicht neu berechneter Pixel verwendet danach den Ersatz, nicht seine alte Spiegelung; die Maske gelangt ebenfalls in TAA/TAAU.

**Budget [E]:** zunächst 65.536 ausgewählte World-Trace-Reflexionssamples pro Bild. Direkte Sonnenauswertung am sekundären Treffer kann bis zu ebenso viele Schattenstrahlen erzeugen. Zusätzliche SSR-Suchschritte und Filterarbeit separat messen. Nicht bediente Pixel verwenden gültige Historie oder einen rauheitsabhängigen Ersatz. Eine große spiegelnde Lagune kann dieses Budget sichtbar erschöpfen; das ist ein zu prüfender Qualitätsfall.

### 4.2 Was die Lagunenbilder zusätzlich verlangen

**[B]** Fresnel-Gewichtung trennt bei einem Dielektrikum winkelabhängig Reflexion und Transmission. Abschwächung im Wasser hängt von der durchquerten Strecke ab; im homogenen Medium beschreibt sie eine Exponentialfunktion. Das sind andere Aufgaben als diffuse GI auf opakem Terrain. [Q19–Q20]

**[E]** Ein erster Wasserpass kombiniert reflektierte Radiance mit gebrochenem beziehungsweise angenähert verschobenem Blick auf den Grund und farbiger Absorption. Bei flachem Wasser bleibt der Grund sichtbar; bei streifendem Blick nimmt die Spiegelung zu. Die Weglänge muss aus Wasseroberfläche und Untergrund stammen und darf nicht allein von der Entfernung zur Kamera abhängen.

Wenn Wasserreflexionen gemeinsam mit den opaken Reflexionen berechnet werden, liefert vorher ein separater Oberflächenpass Wassertiefe, Normale, Rauheit und Bewegung. Die opake Tiefe bleibt für Untergrund und Transmission erhalten. Erst danach wird das Wasser transparent zusammengesetzt; die zusätzlichen Wasserführungsdaten sind im L1-Speicherbudget nicht enthalten.

Wellen, Schaum, Spritzer und Änderungen des Wasserstands erzeugen reaktive Pixel. Für transparente Schichten gibt es häufig keinen einzelnen Bewegungsvektor, der alle sichtbaren Inhalte beschreibt. Deshalb Wasser gesondert markieren und die History stärker begrenzen. Die Anfangsstufe darf bei Transmission auf Screen-Space-Näherungen zurückgreifen, muss deren Ausfälle an Bildrändern und bei verdecktem Untergrund aber sichtbar testen.

Echte fokussierte Kaustiken, mehrfach verschachtelte Wasser-/Glasgrenzen und korrekte spektrale Absorption gehören nicht zu L2. Eine künstlerische Kaustiktextur kann den Look unterstützen, ist jedoch keine aus der Geometrie berechnete Lichtlösung. Solche Näherungen auch in Vergleichsbildern kennzeichnen.

## 5. Entrauschung: SVGF, NRD und zeitliche Rekonstruktion

| Verfahren | Belegte Aufgabe | Relevante Eingaben | Hestia-Einordnung |
|---|---|---|---|
| **SVGF** | Zeitliche Akkumulation, Varianzschätzung und kantenbewusste räumliche Filterung verrauschter Beleuchtung | Beleuchtung, Tiefe, Normalen, Reprojektion | Gute Grundlage für einen kleinen eigenen WGSL-Filter [Q14] |
| **NRD REBLUR** | Rekurrente Filterung diffuser/spekularer Signale, auch spezielle Occlusion-Varianten | Normalen, Rauheit, View-Z, Bewegung, Radiance/Hit-Distanz | Späterer nativer Qualitätsvergleich [Q15] |
| **NRD RELAX** | À-trous-basierte Rekonstruktion diffuser/spekularer Radiance | Ähnliche Führungsdaten, passende Signalaufbereitung | Eher für anspruchsvollere verrauschte Lichtsignale [Q15] |
| **NRD SIGMA** | Schattenfilterung | Passende Schattensignale und Führungsdaten | Keine allgemeine GI-Lösung [Q15] |
| **TAA/TAAU, FSR, XeSS, DLSS SR** | Rekonstruktion des gerenderten Farbbilds, gegebenenfalls auf höhere Auflösung | Farbe, Tiefe, Bewegung, Jitter, Exposure, Masken je Verfahren | Ersetzen nicht automatisch einen Beleuchtungsfilter |
| **DLSS RR / FSR Ray Regeneration** | Herstellergebundene Rekonstruktion beziehungsweise Entrauschung von Raytracing-Signalen | Zusätzliche Material- und Lichtführungsdaten | Separate native Fähigkeit, keine Browserbasis [Q23, Q31] |

**[B]** NRD ist ein API-agnostisches SDK mit Compute-Shadern und nativen Integrationswegen für D3D und Vulkan. Der NVIDIA-Name bedeutet keine zwingende RTX-Hardwarebindung des klassischen NRD. Ein fertiger WebGPU-/WGSL-Backend ist damit jedoch nicht gegeben. [Q15]

NRD ist für opake Oberflächen konzipiert und unterstützt Transparenz oder Volumetrik nicht automatisch. Ein getrenntes Reflexionssignal der Wasseroberfläche kann mit passenden Führungsdaten gefiltert werden; fertig vermischte Wasserreflexion, Transmission und Hintergrund bilden keinen pauschal gültigen NRD-Eingabevertrag. [Q15]

**[E]** Für L1 reicht zunächst eine deutlich begrenztere Rekonstruktion: temporale Reprojektion, ID-/Tiefen-/Normalenprüfung, lokale History-Begrenzung und wenige à-trous-Schritte ausschließlich auf dem diffusen Lichtsignal. Materialien werden anschließend wieder aufgebracht, damit ihre scharfen Farbwechsel und Würfelkanten erhalten bleiben. Dieser Entwurf ist SVGF-inspiriert, keine Behauptung einer vollständigen SVGF- oder NRD-Portierung.

Ein reines Sondensystem benötigt nicht zwingend einen schweren zusätzlichen Bildschirm-Denoiser. Zunächst prüfen, ob temporale Probeupdates plus kantenbewusstes Upsampling genügen. Der in Abschnitt 8 reservierte Filterpuffer ist ein konservatives Budget für zusätzliche lokale Strahlsamples und mögliche Restvarianz, keine Pflicht, sämtliche Filter immer einzuschalten.

Für L2 diffuse und spekulare Signale getrennt führen. Ein Filter, der matte Flächen gut glättet, verwischt unter Umständen kleine Spiegelungen. Lange Probehistorie, lange spekulare History und lange TAAU-History können sich zu sichtbarer Verzögerung addieren. Ihre Zeitkonstanten müssen gemeinsam anhand eines bewegten und zerstörten Bildes bewertet werden.

**Anbieterbeispiel [B]:** NRD nennt auf RTX 4080 bei 1440p 2,55 ms für REBLUR_DIFFUSE_SPECULAR und 3,25 ms für RELAX_DIFFUSE_SPECULAR. Das ist keine Laptopprognose und wird nicht auf Hestia skaliert. [Q15]

## 6. Vollständiger Software-Pfad-Tracer

### 6.1 Sinnvoller Funktionsumfang

**[E]** Ein separater Compute-Pfad nutzt dieselbe `trace_closest`-Abfrage, dieselben Materialdaten und dieselbe aktuelle Weltrevision. Er startet Kamerastrahlen und verfolgt an jedem Treffer eine durch die BSDF bestimmte Richtung. Direkte Lichtquellensamples, also Next Event Estimation, und Multiple Importance Sampling verhindern unnötig seltene Lichttreffer beziehungsweise doppelte Gewichtung. [Q16]

Die ersten Tests beschränken sich auf opake diffuse und raue dielektrische Materialien. Danach kommen Metall, ideale Reflexion und Transmission. Glas und Wasser benötigen eine saubere Definition von Eintritt, Austritt und Medium, auch bei zerstörter Geometrie. Ein willkürlicher Farbwert pro getroffener Voxelzelle genügt dafür nicht.

Es gibt zwei klar bezeichnete Modi:

- **Interaktiver Qualitätsmodus:** feste maximale Pfadlänge, wenige Samples und Rekonstruktion; zunächst etwa 960 × 540 interne Auflösung.
- **Referenzmodus:** eingefrorener Render-Snapshot, viele Samples, höhere und auf Konvergenz geprüfte Pfadlänge, kein GI-Cache als Pfadabschluss und keine zeitliche Mischung verschiedener Weltrevisionen.

Ein Drei-Interaktionen-Bild ist eine Referenz **für diese begrenzte Pfadlänge**, keine Ground Truth für beliebig viele Bounces. Der Vergleich von L1 gegen den Pfad-Tracer muss außerdem denselben Lichtumfang verwenden: Ein auf Sonne/Emission begrenzter sekundärer Shader ist nicht mit einer vollständigen Himmels-Mehrfachrückstrahlung gleichzusetzen.

Für QA können beide Pfade zunächst identische Materialien, Lichtquellen und Ray-Geometrie nutzen. Die Referenz prüft dann vor allem Transport und Rekonstruktion. Zusätzlich sind kleine analytische oder unabhängig berechnete Geometrietests nötig, weil ein gemeinsamer Fehler in `trace_closest` sonst in beiden Bildern identisch auftritt.

### 6.2 ReSTIR und andere Beschleunigungen erst anschließend

ReSTIR GI/PT kann später die Sampleeffizienz verbessern, erhöht aber die Komplexität von Pfadidentitäten, Reprojektion und Gewichtung. Vor seiner Integration muss ein einfacher Pfad-Tracer nachvollziehbare Referenzbilder liefern. Die alternative Terminierung eines Pfads in einem Radiance-Cache kann den interaktiven Modus beschleunigen, gehört jedoch nicht in die unabhängige Referenz.

Rauschminderung ersetzt keine ausreichend gute Geometrieabfrage. Sehr lange Strahlen durch eine feine Voxelwelt benötigen leere-Raum-Sprünge und gegebenenfalls gröbere Fernstufen. Ein Pfad-Tracer, der nach einem festen Schrittlimit einfach Himmel zurückgibt, wäre zwar schneller, aber systematisch falsch.

## 7. Zeitliche Hochskalierung und native SDKs

### 7.1 Was im Browser tatsächlich möglich ist

**[B]** WebGPU stellt Compute, Renderpässe, Texturen und Puffer bereit. Die standardisierte Browseroberfläche liefert jedoch keine nativen D3D12-/Vulkan-Devicehandles und keine frei austauschbare Hersteller-Swapchain. Dass Chrome intern eine dieser APIs verwendet, macht deren SDKs nicht aus JavaScript oder WASM aufrufbar. Auch wgpu-HAL-Zugriffe liefern beim WebGPU-Backend keine native Instanz. [Q01–Q02]

**[E]** Der portable Browserpfad beginnt mit TAA bei gleicher Render- und Ausgabeauflösung. Erst wenn Bewegung und Zerstörung sauber rekonstruiert werden, wird auf TAAU umgestellt. Ein sinnvoller erster Qualitätsversuch ist **1440 × 810 nach 1920 × 1080**. Das sind 56,25 % der ursprünglichen Renderpixel, aber keineswegs automatisch 43,75 % weniger gesamte Framezeit.

Dafür benötigt Hestia:

- Nicht jitternde aktuelle und vorherige Kameramatrizen sowie einen separat definierten Jitter in Renderpixeln.
- Pro Körper die Posen des aktuellen und vorherigen **tatsächlich gerenderten Szenenbildes**. Die vorherige Simulationspose ist bei unterschiedlicher Renderfrequenz nicht dasselbe.
- Bewegungsvektoren für Translation, Rotation und später animiertes Blattwerk, nicht nur für Kamerabewegung.
- Lineare HDR-Farbe, Tiefe, stabile Identität, Disocclusion- und Reactive-Masken; Exposureänderungen müssen zwischen den Frames umgerechnet werden.
- Eine feste Konvention für Bewegungsrichtung und Einheiten, etwa `uv_previous = uv_current + motion_uv`; jeder SDK-Adapter übersetzt daraus in sein Format.
- Kantenbewusste History-Begrenzung, die kleine Pflanzen und frisch freigelegte Würfel nicht durch alte Nachbarfarben ersetzt.

Der Jitter wird aus `render_frame_index` und einem festen Seed erzeugt. Wiederholtes Präsentieren desselben Bildes zählt nicht als neues Szenenbild. Kameraschnitt, Resize, FOV-Sprung und nicht korrekt reprojizierbare Änderungen des Weltursprungs setzen die betreffende Historie zurück. Gewöhnliche Kamerabewegung tut dies bei korrekter Reprojektion nicht.

HUD und Text werden nach der Rekonstruktion in Ausgabeauflösung gezeichnet. Der heutige Canvas2D-Partikelpfad muss bewusst eingeordnet werden: entweder als spätes, nicht rekonstruiertes Overlay oder als neuer tiefengeprüfter GPU-Pfad mit Masken. Die erste Möglichkeit ist günstiger, integriert Partikel aber nicht automatisch in Wasserreflexion, Dunst und Beleuchtung. [Z3]

**[B/E]** FSR2 ist als Referenz für Eingaben, Disocclusion und reaktive Inhalte hilfreich. Eine Portierung seines nativen Shader- und Ressourcenmodells nach WGSL bleibt ein eigenes Projekt. Für Hestia ist eine zunächst kleine, kontrollierte TAAU-Implementierung besser prüfbar als die Behauptung, durch bloße Shaderübersetzung bereits dieselbe Qualität und Laufzeit erreicht zu haben. [Q21]

### 7.2 Aktuelle native Kompatibilität

**[B] Quellenstand 30.11.2026:** AMD FSR SDK 2.4.0, XeSS SDK 3.0.2, DLSS SDK 310.9.16 und Streamline 2.14.16 wurden in den offiziellen Releases geprüft. Paketversion, Marketingname und einzelne Effektversion sind verschiedene Größen. [Q22, Q27, Q32]

| Technik | Herstellerübergreifend? | Dokumentierter nativer Pfad | Wesentliche Grenze | Browser / wgpu |
|---|---|---|---|---|
| **FSR 2.3.4 / 3.1.6 Upscaling** | Ja, analytischer Pfad auf geeigneter AMD-, Intel- und NVIDIA-Hardware | D3D12, Vulkan; genaue Shader-/Formatanforderungen prüfen | Kein ML-FSR allein durch den Namen FSR3 | Browser nur eigener Port; nativ SDK-Interop [Q23] |
| **FSR Upscaling 4.1.2** | Der ML-Pfad nicht allgemein; aktuelle Unterstützung für RX 6000/7000/9000 und gelistete Ryzen-APUs | D3D12 / Vulkan 1.2, Windows-Auslieferung | Auf anderer Hardware analytischer FSR3.1.6-Fallback | Signierte native Effekt-DLLs, kein fertiger WGSL-Pfad [Q23–Q24] |
| **FSR Frame Generation 3.1.6** | Ja, geeignete GPUs mehrerer Hersteller | D3D12 / Vulkan | Separate Format-, Performance- und Präsentationsanforderungen | Nativ zusätzlich FG-Swapchain/Präsentation [Q25] |
| **FSR Frame Generation 4.0.2** | Nein, ML-Pfad für RX 9000 oder neuer | D3D12 oder Vulkan 1.2, Windows 11 | Die breitere FSR4.1-Upscaling-Unterstützung gilt nicht automatisch für ML-FG | Natives optionales Backend [Q25] |
| **XeSS-SR** | Ja, geeigneter Fremdherstellerpfad neben Intel-Optimierung | D3D12 und Vulkan; D3D11-Pfad enger auf Intel begrenzt | D3D12-Fremdherstellerpfad nennt SM6.4 und DP4a; Vulkan fragt eigene Features/Extensions ab | Nativ SDK-Interop, kein offizieller Browserpfad [Q28] |
| **XeSS-FG** | Ja, im aktuellen Guide auch Nicht-Intel mit SM6.4 | D3D12, Windows 10/11 x64 | XeLL erforderlich; auf Nicht-Intel höchstens ein generierter Frame | Eigene Proxy-Swapchain [Q29] |
| **XeSS Multi Frame Generation** | Mehrere Zwischenbilder auf unterstützter Intel-Hardware | D3D12 | XeSS3-Fähigkeit getrennt abfragen | Native Präsentationsfunktion [Q27, Q29] |
| **DLSS SR / DLAA** | Nein, NVIDIA RTX | D3D11, D3D12, Vulkan; SR auch mit nativer Linux-Auslieferung | Passende RTX-Hardware und Runtime-Unterstützung prüfen | NGX-/Streamline-Anbindung im nativen Bau [Q30] |
| **DLSS Ray Reconstruction** | Nein, NVIDIA RTX | Für Hestia D3D12/Vulkan prüfen | Spezielle Raytracing-Eingaben; ersetzt zugehörige Rekonstruktionsschritte | Nicht zusätzlich blind hinter alle Denoiser schalten [Q31] |
| **DLSS Frame Generation** | Nein, unterstützte RTX-40-/50-Hardware | D3D12/Vulkan, Streamline-Pfad unter Windows | HAGS und korrekte `sl.reflex`-/Präsentationsintegration | Native Backendfunktion [Q33–Q34] |
| **DLSS Multi / Dynamic Multi Frame Generation** | Nein, passende Blackwell-/RTX-50-Hardware | MFG je Featurepfad; Dynamic MFG aktuell D3D12 | Dynamic MFG verlangt laut Guide Treiber 595.41+ und Supportabfrage | Präsentationskontrolle, keine Browserfunktion [Q33–Q34] |

Professionelle RTX-Namensvarianten werden nicht allein anhand dieser GeForce-Generationsmatrix freigeschaltet. Für die RTX PRO 500 ist die konkrete SDK-Supportabfrage maßgeblich. Ebenso muss XeSS auf dem tatsächlich verwendeten Intel-Pro-Treiber getestet werden. Die Tabelle ist eine Integrationsvoraussetzung, kein Laufzeitnachweis auf eurem Laptop.

**Offenheit getrennt bewerten [B]:** Der Quellcode früherer analytischer FSR-Versionen ist verfügbar. Die aktuelle FSR-Upscaling-Distribution verlangt signierte Effekt-DLLs. Ein offenes Integrationsrepository ist daher kein Beleg für frei portierbaren ML-Modellcode. Auch XeSS und DLSS werden für diese Integrationswege mit nativen Laufzeitbibliotheken ausgeliefert. [Q21, Q24, Q28, Q30]

**Dokumentationskonflikt [B]:** GPUOpen nennt Adrenalin 26.10.1+ für neue APU-/Vulkan-Unterstützung. Die aktuelle SDK-Einstiegsdokumentation sagt dagegen, diese werde von den mitgelieferten DLLs bereitgestellt und erfordere keine bestimmte Treiberversion. Eindeutig ist diese Treibergrenze dort für Driver-Assisted Frame Pacing beschrieben. Den Widerspruch nicht still auflösen: Versionen pinnen und die konkrete Kombination testen. [Q23, Q26]

Vulkan-Unterstützung bedeutet außerdem nicht automatisch Linux-Unterstützung der gelieferten Bibliotheken. XeSS dokumentiert hier Windows; Streamline hat keine zugesicherte native Linux-Integration, während NGX/DLSS-SR einen eigenen Linux-Pfad besitzt. Das native Mindestziel sollte deshalb zunächst ausdrücklich Windows/D3D12 sein; andere Plattformen bekommen eigene Nachweise. [Q28, Q30, Q35]

### 7.3 Was wgpu konkret ermöglicht

**[B]** wgpu 30.0.2 dokumentiert native HAL-Zugriffe, `CommandEncoder::as_hal_mut` und `transition_resources`. Diese ermöglichen backendabhängige Integration, machen sie aber nicht zu einer portablen Browserfunktion. Während nativer Aufzeichnung müssen die dokumentierten Ownership- und Encoderregeln eingehalten werden. [Q02]

**[E]** Ein nativer SR-Adapter sollte mit demselben Device und denselben GPU-Texturen arbeiten:

1. Benötigte SDK-Fähigkeiten und etwaige Vulkan-Extensions vor der Device-Erstellung ermitteln.
2. Farb-, Tiefen- und Bewegungsressourcen in die erwarteten nativen States/Layoutzustände bringen.
3. Über eine begrenzte FFI-/HAL-Schicht den SDK-Dispatch aufzeichnen.
4. Ressourcen und Encoderzustand wieder konsistent an wgpu übergeben.
5. Lebensdauer, Queue-Synchronisation, Resize und Device-Loss prüfen.

Ein CPU-Readback des Bildes mit erneutem Upload ist keine vernünftige Standardanbindung. Getrennte Devices mit Shared Textures sind ebenfalls nicht notwendig, wenn das SDK auf demselben Device arbeiten kann.

Der aktuelle Hestia-Renderer ist TypeScript mit direktem WebGPU; Rust enthält den Simulationskern. **Derselbe Kern bedeutet noch nicht denselben Renderer.** Für den späteren wgpu-Bau sollten Shaderquellen, Materiallayouts und Render-Snapshot-Verträge früh gemeinsam gehalten werden. Ein schlanker Rust-Rendereradapter oder eine gezielte spätere Portierung bleibt zusätzliche Arbeit. [Z1–Z3]

Sinnvolle getrennte Interfaces sind:

```text
TemporalReconstructor
    capabilities, resize, reconstruct(inputs, output), reset

FramePresenter
    acquire, submit_real_frame, present, resize, set_generation_mode
```

Der zweite Vertrag umfasst später Zwischenbilder, UI-Komposition, Frame Pacing und Latenzsteuerung. Eine einzelne `upscale()`-Funktion kann diese Aufgabe nicht abbilden.

### 7.4 Zwischenbilder zuletzt

**[B]** AMDs FG benötigt eine entsprechende Präsentationsintegration; Intel verwendet eine Proxy-Swapchain und verlangt XeLL; DLSS-G greift über Streamline in Präsentation ein und verlangt dessen `sl.reflex`-Integration mit passenden Frame-Markern. Eine bestehende eigenständige Reflex-SDK-Anbindung erfüllt diesen Vertrag nicht. Das ist mehr als ein Compute-Pass auf einem fertigen Bild. [Q25, Q29, Q33]

**[E]** Zwischenbildberechnung wird erst erprobt, wenn echte Szenenbilder gleichmäßig und mit brauchbarer Eingabelatenz entstehen. Der erste Prüfpunkt sind ungefähr 60 tatsächlich gerenderte Bilder pro Sekunde. Das ist eine Qualitätspriorität, keine Hardwaregarantie. Bei niedrigeren Basisraten können Artefakte und verzögerte Reaktionen trotz hoher angezeigter FPS dominieren.

Nach einer großen Zerstörung gegebenenfalls einen Frame ohne Interpolation ausgeben und die FG-Historie mit dem neuen Zustand neu starten. Viele neue Flächen haben keine sinnvolle Entsprechung im vorigen Bild. Frame Generation darf solche Übergänge nicht als Erfolg der Zerstörungslatenz zählen.

Für den Browser ist experimentelle eigene Interpolation mit WGSL denkbar. Sie bietet jedoch weder die gleiche Präsentationskontrolle noch automatisch die Qualität der nativen Herstellerverfahren. **Empfehlung:** kein Bestandteil der ersten Browser-Lichtstufen; im Pflichtpfad echte Bilder liefern und mit Playwright prüfen.

## 8. Kostenabschätzung

### 8.1 Sondenspeicher: aus dem Layout berechnet

**[R]** `MiB = 2²⁰ Byte`. Die Standardkonfiguration enthält zwei Atlaszustände für konsistente zeitliche Updates, aber keine vollständige Material- oder Geometriekopie:

```text
Probeanzahl = 3 × 16 × 8 × 16 = 6.144
Irradiance je Probe und Zustand = 8 × 8 × 8 Byte = 512 Byte
Distanzmomente je Probe und Zustand = 16 × 16 × 8 Byte = 2.048 Byte
Metadaten je Probe = 32 Byte

Summe = 6.144 × [2 × (512 + 2.048) + 32]
      = 31.653.888 Byte
      = 30,1875 MiB
```

| Konfiguration | Sonden | Irradiance, doppelt | Momente, doppelt | Metadaten | Summe |
|---|---:|---:|---:|---:|---:|
| Standard: 3 × 16 × 8 × 16, RG32F-Momente | 6.144 | 6,00 MiB | 24,00 MiB | 0,19 MiB | **30,19 MiB** |
| Größere Felder: 3 × 24 × 12 × 24, RG32F | 20.736 | 20,25 MiB | 81,00 MiB | 0,63 MiB | **101,88 MiB** |
| Standard, optionale RG16F-Momente | 6.144 | 6,00 MiB | 12,00 MiB | 0,19 MiB | **18,19 MiB** |

Die größere Variante erweitert die abgedeckte Landschaft, erhöht bei unverändertem Strahlbudget aber die Wiederbesuchszeit. Mehr Speicher allein verbessert die Reaktion auf Zerstörung nicht.

Ein Probe-Ray-Zwischenpuffer mit angenommenen 32 Byte je Ergebnis und `512 × 32` Einträgen kostet weitere **0,50 MiB**. Joblisten, Dirty-Listen und Verwaltungsdaten brauchen zusätzliche Kapazität. Die einfache vollständige Atlasübernahme kopiert ungefähr **15 MiB je Bild**; Lesen und Schreiben verursachen zusammen etwa 30 MiB Verkehr. Bei 60 FPS entspricht das ungefähr 1,76 GiB/s, ohne weitere Lichtzugriffe. Das ist eine Bandbreitenrechnung, keine gemessene GPU-Zeit.

### 8.2 Bildpuffer und Rekonstruktion

**[R/E]** Folgendes Beispielbudget ersetzt die bisherigen G-Buffer und ergänzt GI und TAAU. Es wird nicht vollständig auf den heutigen Speicher aufgeschlagen. Angenommen sind ein Sample pro Pixel, keine MSAA-Ziele und keine Alias-Einsparungen:

- Aktueller G-Buffer: Albedo 4, Normale/Rauheit 4, Bewegung 4, Identität 8, Masken 4 und Depth 4 Byte, zusammen 28 Byte je Renderpixel.
- Vorige Führungsdaten: Tiefe, Normale und Identität, zusammen 16 Byte je Renderpixel.
- Aktuelles HDR-Ziel: 8 Byte je Renderpixel.
- Halbaufgelöste GI-Rekonstruktion: 32 Byte je Lichtpixel als angenommener Pool für Signale, Historie und Momente.
- Halbaufgelöste Sonnen-/AO-Ziele: 8 Byte je Lichtpixel.
- Vollständige Tiefenpyramide: näherungsweise `16/3` Byte je Renderpixel bei R32F.
- TAAU-Ausgabe und -Historie: zweimal RGBA16F in Ausgabeauflösung.

Die Masken werden bei Bedarf in einem nachfolgenden Compute-Pass erzeugt. So muss der G-Buffer nicht alle genannten Farbausgaben zugleich als Attachments binden. Formatfähigkeiten, Attachment-Bytekosten und Limits sind bei Device-Erstellung zu prüfen. Tiefe ist hier ausdrücklich mit einem geplanten 32-Bit-Format kalkuliert; das heutige `depth24plus` hat keinen daraus ableitbaren exakten physischen Drei-Byte-Bedarf. [Q01]

| Ressource | Render 1920 × 1080 | Render 1440 × 810, Ausgabe 1080p |
|---|---:|---:|
| Aktueller G-Buffer, 28 Byte | 55,37 MiB | 31,15 MiB |
| Vorige Führungsdaten, 16 Byte | 31,64 MiB | 17,80 MiB |
| Aktuelle HDR-Farbe | 15,82 MiB | 8,90 MiB |
| GI-Rekonstruktion, halbe Kantenlänge | 15,82 MiB | 8,90 MiB |
| Sonnen-/AO-Zwischenbilder | 3,96 MiB | 2,22 MiB |
| Tiefenpyramide, näherungsweise | 10,55 MiB | 5,93 MiB |
| TAAU-Ausgabe plus Historie, 1080p | 31,64 MiB | 31,64 MiB |
| Standardprobes | 30,19 MiB | 30,19 MiB |
| Probe-Ray-Zwischenpuffer | 0,50 MiB | 0,50 MiB |
| **Rechnerische Summe** | **195,48 MiB** | **137,23 MiB** |
| Optionaler Reflexionspool, 40 Byte je Halbauflösungspixel | +19,78 MiB | +11,12 MiB |

Bei 1280 × 720 interner Auflösung und 1080p-Ausgabe ergibt dieselbe Rechnung **121,51 MiB**, zuzüglich etwa 8,79 MiB für den Reflexionspool. Die TAAU-Historie bleibt bei allen Varianten in Ausgabeauflösung und schrumpft deshalb nicht mit der internen Auflösung.

**Nicht enthalten:** Meshes, statische und dynamische Voxelbelegung, Materialseiten, Swapchain, Texturallokationsgranularität, Browser-/Treiberreserve, Wasser-/Wetterpuffer, native SDK-interne Ressourcen und eventuelle zusätzliche Passausgaben. **[E]** Für die genannten Licht-/Rekonstruktionsressourcen zunächst 20 bis 30 % Reserve über der Layoutrechnung vorsehen und tatsächliche Allocations protokollieren. Ein Haufen vieler kleiner Bäume kann den Geometriespeicher unabhängig davon dominieren.

**[B/R]** Die heutigen sechs Positions-, Normalen- und Lichttexturen ergeben aus ihren Formaten bereits ungefähr 110,74 MiB ohne Depth und sonstige Ressourcen. Ein kompakterer G-Buffer kann also einen erheblichen Teil der neuen Funktionen finanzieren. Daraus folgt keine identische Einsparung bei Bandbreite oder Renderzeit. [Z3]

**CPU-Speicher [S]:** keine Spiegelung aller Lichtatlanten im WASM-Kern. Für zusätzliche Probezustände und begrenzte Job-, Snapshot- und Änderungslisten erscheint eine Reserve von etwa 1 bis 4 MiB plausibel. Geometrieseiten-/Identitätstabellen, vollständige Materialdaten und große Upload-Stagingbereiche sind darin nicht enthalten. Ein angenommener Materialindex von zwei Byte je Million residenten Zellen kostet beispielsweise 1,91 MiB je Kopie, noch ohne Palette und Verwaltung. Diese Kosten hängen am tatsächlichen Materiallayout und sind keine Bestandsmessung.

### 8.3 Warum die Strahlzahl allein nicht genügt

**[R]** Der Standardupdate erzeugt höchstens 32.768 Probe- und Sonnenabfragen. Das klingt klein gegenüber den bis zu 2.592.000 heutigen AO-/Sonnenabfragen bei Full HD. Der Vergleich beweist aber keinen Geschwindigkeitsgewinn: Die neuen Abfragen benötigen nächste Treffer, Materialzugriffe und teils längere, weniger zusammenhängende Wege.

Der Probe-Lookup kann außerdem wesentlich mehr Arbeit als das Update verursachen. Ohne `float32-filterable` braucht ein bilinearer RG32F-Lookup vier Loads. Acht Probes mit je vier Momentenloads und einem Irradiance-Sample bedeuten bis zu **40 Shader-Texturzugriffe pro Receiver und Feld**. Bei 960 × 540 Receivern sind das rund **20,74 Millionen Zugriffe**; bei voller 1080p-Auflösung rund 82,94 Millionen. Feldübergänge, räumlicher Filter und Texturfilter-Footprints kommen hinzu.

Deshalb zunächst GI bei halber Kantenauflösung abfragen, Randbereiche sparsam blenden, Sonden mit null Gewicht überspringen und kohärent auf die Atlanten zugreifen. Die Irradiance wird anschließend kantenbewusst aufgelöst. Zusätzliche exakte Sichtbarkeitsstrahlen an dünnen Wänden brauchen ein eigenes Limit, beispielsweise höchstens 16.384 selektierte Korrekturstrahlen pro Bild. Eine ungeprüfte Abfrage je Full-HD-Pixel würde weitere 2,07 Millionen Strahlen hinzufügen.

### 8.4 Vorläufige Zeitbudgets

**[S] Die folgenden Zahlen sind Planungsreserven, keine Prognose aus einem Hestia-Prototyp.** Sie gelten als Ausgangspunkt für den L1-Versuch mit 1440 × 810 interner Auflösung und 1080p-Ausgabe. Sie sind weder auf beiden Laptop-GPUs bestätigt noch als p95-Werte zu verstehen.

| Neuer oder veränderter Arbeitsteil | Vorläufige Reserve je Szenenbild |
|---|---:|
| Geometrie-/Material-Traceupdates, gewöhnlicher Änderungsfall | 0,10 bis 0,50 ms GPU; CPU-Aufbau separat |
| 512 Probeupdates mit je 32 Richtungen samt Sonnenprüfungen | 0,25 bis 1,00 ms |
| Atlasfilter, Ränder und Zustandssynchronisierung | 0,15 bis 0,60 ms |
| Halbaufgelöster GI-Lookup und leichter Filter | 0,40 bis 1,20 ms |
| Zusätzliche Bewegungs-/Masken-/HDR-Arbeit | 0,15 bis 0,50 ms |
| Eigene TAAU-Rekonstruktion | 0,45 bis 1,20 ms |
| **Summe dieser Planungsreserven** | **1,50 bis 5,00 ms** |
| Optional L2: SSR/Reflexionsstrahlen, Führungsdaten und Filter | **zusätzlich 1,00 bis 3,50 ms** |

Auch ein Überschreiten der oberen Werte ist möglich, insbesondere auf der integrierten GPU, bei dichter Vegetation, vielen Traversierungsschritten oder umfangreicher Invalidierung. Diese Tabelle muss durch echte Passmessungen ersetzt werden. Die bisherigen Half-Light-Zeiten lassen sich nicht einfach dazu addieren: G-Buffer, Auflösung und Teile des bisherigen Lichtpfads werden verändert oder ersetzt; auch die Summe einzelner p95-Werte ist kein gemessenes Gesamt-p95.

**Abnahmevorschlag [E]:** Für den ersten L1-Ausbau ein gemessenes GPU-Gesamtziel von etwa 8 bis 10 ms pro Szenenbild auf dem jeweiligen Referenzgerät anstreben, damit im 16,7-ms-Bildintervall Platz für weitere Darstellung bleibt. Erreicht ein Gerät das nicht, zunächst Probeupdatezahl, Korrekturstrahlen, Reflexionsabdeckung oder interne Auflösung reduzieren. Die Simulation bleibt bei 60 Schritten pro Sekunde und bekommt ein eigenständiges CPU-Ziel. Auf einer integrierten GPU sind gemeinsame Speicherbandbreite und Leistungsgrenzen zusätzlich zu beobachten.

Bei 20 tatsächlich gerenderten FPS werden aus acht beziehungsweise 16 Updateframes bereits 400 beziehungsweise 800 ms. Mehr Simulationstakte beseitigen diese Lichtverzögerung nicht. Soll dieselbe Konvergenzzeit erhalten bleiben, braucht es mehr Lichtarbeit pro Szenenbild oder eine andere Aktualisierungsplanung. Deshalb neben Millisekunden immer Alter und Konvergenz der Beleuchtung messen.

### 8.5 Pfad-Tracing als Rechenmodell

**[R]** Für ein einfaches Szenario mit einem Pfad pro Pixel, höchstens drei Oberflächeninteraktionen und genau einem NEE-Schattenstrahl je Interaktion entstehen höchstens drei Transportsegmente und drei Schattensegmente, also sechs Strahlsegmente je Pfad. Transparenzschleifen, Medien und zusätzliche Samples sind darin nicht enthalten.

Eine reine Sensitivitätsrechnung nimmt **hypothetisch** einen effektiven Durchsatz von 0,1 bis 0,4 Millionen solcher Segmente pro Millisekunde an. Dieser Durchsatz wurde hier nicht gemessen und ist ausdrücklich nicht aus der aktuellen booleschen Sichtbarkeit abgeleitet:

| Interne Auflösung | Pfade bei 1 spp | Maximal sechs Segmente je Pfad | Nur Tracezeit bei angenommenen 0,4 Mio./ms | Bei angenommenen 0,1 Mio./ms |
|---|---:|---:|---:|---:|
| 960 × 540 | 518.400 | 3.110.400 | 7,78 ms | 31,10 ms |
| 1280 × 720 | 921.600 | 5.529.600 | 13,82 ms | 55,30 ms |
| 1920 × 1080 | 2.073.600 | 12.441.600 | 31,10 ms | 124,42 ms |

Materialauswertung, Strahlverwaltung, Filterung und Rekonstruktion kommen hinzu, sofern sie nicht bereits Teil des gemessenen effektiven Durchsatzes sind. Frühe Pfadabbrüche können die Arbeit reduzieren; schwierige Traversierung kann den Durchsatz stark verschlechtern. Die Tabelle ist **keine erwartete FPS-Liste**. Sie begründet, warum die Vollstufe zunächst einen separaten Versuch und keine allgemeine 60-FPS-Zusage erhält.

Ein Megakernel vermeidet große Queuepuffer, kann aber unter divergierenden Pfaden leiden. Ein Wavefront-Ansatz braucht etwa bei angenommenen 48 Byte je Pfadzustand und 960 × 540 Pixeln schon 23,73 MiB je vollständiger Queue, bei zwei Queues 47,46 MiB. Dazu kommen Akkumulation und Denoising. **[E]** Zunächst einen einfachen begrenzten Kernel als Referenz bauen und eine Wavefront-Umstellung nur anhand gemessener Engpässe entscheiden.

### 8.6 Kosten der Alternativen

| Alternative | Nachvollziehbare Größenordnung | Aussagegrenze |
|---|---|---|
| Begrenzter Flächencache | 1.048.576 Einträge × 16 Byte = 16 MiB; Index, Historie und Verwaltung zusätzlich | Eigenes angenommenes Layout, keine vollständige Implementierung |
| Surfels | 100.000 × angenommene 64 Byte = 6,10 MiB; bei einer Million 61,04 MiB | Hashing, Updates und mögliche zusätzliche Probes fehlen noch |
| ReSTIR-Reservoirs bei 960 × 540 | Zwei Zustände zu angenommenen 32 bis 48 Byte: 31,64 bis 47,46 MiB | Kein verbindliches RTXDI-Layout; weitere Pfaddaten möglich |
| Brixelizer, GDC-2024-Konfiguration | 16 MB interne Buffer + 128 MB SDF-Atlas + 1 MB je Kaskade + Scratch | Historisches Anbieterbeispiel, MB-Angabe der Folie [Q09] |
| Brixelizer GI, 1080p im selben Vortrag | Zusätzlich etwa 110 MB bei 0,5 interner Skalierung oder 200 MB bei 1,0 | Kein aktuelles Hestia-Minimum und keine WebGPU-Messung [Q09] |
| Native Upscaler / FG | Speicher über konkrete SDK-Konfiguration und verfügbare Abfragen messen | Modelle, Qualität, Auflösung und zusätzliche Präsentationspuffer unterscheiden sich |

Für native SR-Versuche ist **[E]** ein anfängliches Abnahmelimit von höchstens 2 ms zusätzlicher GPU-Zeit und 128 MiB zusätzlichen SDK-Ressourcen bei 1080p eine mögliche Arbeitsvorgabe, keine behauptete Eigenschaft von FSR, XeSS oder DLSS. Ein teureres Modell kann auf der kleinen Laptop-GPU trotz schönerem Standbild langsamer als der portable Pfad sein. Frame Generation bekommt eine separate Messung einschließlich Basis-FPS, präsentierter FPS und Eingabelatenz.

## 9. Risiken, offene Fragen und Abnahme

### 9.1 Die wichtigsten Risiken

| Risiko | Warum es Hestia trifft | Konkrete Gegenmaßnahme oder offene Entscheidung |
|---|---|---|
| **Neue Geometrie mit altem Licht** | Lichtwirkung reicht über den geänderten Chunk hinaus | Persistente Dirty-Regionen, sekundäre Schattensegmente berücksichtigen, lokale Beleuchtungshistorie entwerten |
| **Licht durch dünne Wände** | Probeinterpolation und Bias können Geometriegrenzen überbrücken | 0,125-m-Wandtest, begrenzte Korrekturstrahlen, lokale Raumprobes; keine pauschale Leak-Freiheit versprechen |
| **Große Körper falsch als Kleinschutt behandelt** | Ein rollender Block oder eine umgestürzte Wand kann einen Raum abdichten | Explizite GI-Klasse nach Größe und Fläche, nicht allein nach Körperzahl |
| **Große Invalidierungsbereiche** | Sonne am sekundären Treffer und mehrere Bounces koppeln weite Bereiche | Konservative Startregel messen; später sichere Abhängigkeitsdaten, begrenzte Bouncezahl |
| **Zu früh als gültig markierte Probes** | Wenige neue Richtungen ergeben nach Reset noch unsichere Sichtbarkeit | Warmup und Konfidenz; Bootstrap aus demselben Gesamtbudget bezahlen |
| **Dauerreset durch Wetter** | Lichtdaten ändern sich bei laufenden Wolken und Tageszeit | Lichtrevision von harter Invalidierung trennen; Distanzmomente bei reiner Lichtänderung behalten |
| **Flimmernde Vegetation** | Viele Flächen sind kleiner als ein Pixel oder wechseln Sichtbarkeit | Zunächst native TAA validieren, moderate Skalierung, Material-/Normalengrenzen erhalten |
| **Wasserhistorie schmiert** | Reflexion, Transmission und Wellen teilen keinen einfachen Bewegungsvektor | Separate Masken, Trefferdaten, begrenzte Historie; Bewegungsvideos statt nur Screenshots |
| **Unbekannte Fernwelt wird als Himmel behandelt** | Der heutige Tracebereich ist klein und fest | Miss-Status trennen; grobe Ferngeometrie und deren Revisionen einplanen |
| **Gute Durchschnittswerte verdecken Zerstörungsspitzen** | Rebuild, Uploads und History-Reset fallen zusammen | P95, P99, Maximum, schlechteste Sekunde und Konvergenz getrennt dokumentieren |
| **Native Funktion wird als portabel ausgegeben** | API-, Hersteller- und Betriebssystemgrenzen unterscheiden sich je Effekt | Fähigkeiten pro Funktion abfragen; Browserfallback und Versionsprotokoll |
| **Gemeinsame Referenzfehler** | Hybrid und Pfad-Tracer teilen die Voxelabfrage | Kleine unabhängige Nearest-Hit- und Energietests zusätzlich zu Bildvergleichen |

Weitere offene Punkte sind die spätere Ferngeometrie, transparente Blattmaterialien, Emissionsdichte, Materialanzahl, Größe der residenten Welt und das zulässige VRAM-Limit. Ohne diese Angaben ist ein globales Speichermaximum für die ganze Engine nicht seriös festlegbar. Die Lichtpools selbst können dennoch feste Kapazitäten bekommen.

Bei normalisierten Distanzmomenten müssen Receiverdistanz, Bias und Varianzschwellen dieselben Einheiten verwenden. Sichtbarkeit wird pro Feld ausgewertet; Momente verschiedener Reichweiten werden nicht ungeprüft miteinander vermischt. `m2 − m1²` braucht eine numerisch kontrollierte Untergrenze. Ein großzügiger Mindestwert würde selbst wieder Leaks erzeugen.

**Bestandsgrenze [B]:** Der Bericht zu 2.3b nennt selbst eine Änderung, die erst nach drei fertigen Bildern abgeschlossen war, während eine spätere Formulierung pauschal höchstens zwei behauptet. Die Rohdaten bestätigen die Ausnahme. Außerdem ist ein Queue-Abschluss kein physischer Scanout. Eine universelle Zwei-Bild-Garantie sollte deshalb weder für den Bestand noch für diese Erweiterung behauptet werden. [Z5–Z6]

### 9.2 Prüfmatrix für Playwright und den lokalen Messlauf

Alle folgenden Grenzen sind **[E] vorgeschlagene Abnahmekriterien**, noch keine erreichten Eigenschaften.

| Test | Prüfung |
|---|---|
| Geschlossener, nicht emissiver Raum | Innenluminanz höchstens 1 % einer definierten beleuchteten Außenreferenz im linearen HDR-Signal; Testmaterialien und Exposure fest |
| Ein Voxel großes Loch öffnen und schließen | Ab dem ersten Bild mit neuer Geometrie keine als gültig markierte alte GI-Historie; Konvergenzzeit separat messen |
| Helle/dunkle Seiten einer 0,125-m-Wand | Leaks, Bias und Probegewichtung gegen unabhängige Strahlreferenz prüfen |
| Blocker außerhalb des Kamerabildes ändern | Sichtbare Empfänger und ihre Probes reagieren trotz unveränderter Primärgeometrie |
| Weiter entfernten Schattenspender entfernen | Sekundäre Sonnenbeleuchtung wird invalidiert, auch außerhalb des direkten Probe-Trace-Radius |
| Körper rotieren und anschließend ins Terrain setzen | Materialidentität, Bewegungsvektoren, Schatten und Reflection-History bleiben konsistent |
| Kamera schwenken, teleportieren und LOD wechseln | Normale Bewegung reprojiziert; echte Schnitte setzen History zurück; keine falschen Sky-Misses |
| Dichte Pflanzen bei 100 %, 75 % und 66,7 % linearer Auflösung | Kantenstabilität, Verlust kleiner Würfel und Nachbilder in Bewegung vergleichen |
| Wasser mit bewegter Spiegelung und neuem Loch im Grund | Reaktive Maske, Transmission und reflektierte Objektbewegung prüfen |
| Neuen Blocker in eine alte Spiegelstrecke setzen | Nicht neu berechnete Reflexionspixel dürfen weder im Specular-Filter noch durch TAAU alte gültige Spiegelungen behalten |
| Wolkenbewegung und abrupter Himmelswechsel | Kontinuierlicher Betrieb kommt aus dem Warmup; starke Änderungen zeigen gemessene statt versteckte GI-Verzögerung |
| Referenzlasten und Massenzerstörung bei 60 und 20 Render-FPS | GPU-/CPU-Zeit, älteste wartende Probe, ungültige Probequote und Lichtkonvergenz getrennt erfassen |
| Native SR / FG umschalten, Resize, minimieren, Device-Loss | Kein Ressourcenrennen, UI-Doppelbild oder falscher Frameindex; echter Fallback funktioniert |

Für lokale kleine Änderungen ist ein erstes Prüfziel, den Fehler zum vorab bestimmten Referenzendwert innerhalb von etwa 250 ms auf höchstens 10 % der tatsächlichen Vorher-Nachher-Änderung zu senken und diese Grenze für drei aufeinanderfolgende Szenenbilder einzuhalten. Als absolute Toleranz für sehr kleine Änderungen kann zusätzlich 1 % einer festgelegten linearen Außenreferenz dienen: `Fehler <= max(0.1 * abs(L_nach - L_vor), 0.01 * L_aussen)`. So zählt ein dunkler, aber falscher Fallback nicht allein wegen schneller Abdunklung als Erfolg. Nach großflächiger Zerstörung wird ein eigener Grenzwert anhand der tatsächlichen Last vereinbart; das kleine Änderungsziel gilt nicht automatisch für einen vollständigen Neuaufbau.

Playwright prüft feste Seeds, reproduzierbare Kamerapfade, Zustandsmarker und Bilddifferenzen. Für GPU-Leistung braucht es einen sichtbaren hardwarebeschleunigten Browser mit protokolliertem Adapter; ein Softwareadapter oder beliebiger Headless-Lauf ersetzt diesen Nachweis nicht. Zeitstempel nur verwenden, wenn das Adapterfeature vorhanden ist, und Ergebnisse asynchron auslesen. Für Eingabe-zu-Anzeige-Latenz reicht ein CPU-Timer um `queue.submit` nicht. [Q01, Z3]

**Determinismus [E]:** Simulation und Änderungsreihenfolge bleiben reproduzierbar. Sampling nutzt Seed, stabile Identität und Szenenframeindex. GPU-Ausgabe wird wegen Gleitkomma-, Compiler- und Treiberunterschieden mit Toleranzen verglichen, nicht als herstellerübergreifend bitidentisch versprochen. Im QA-Modus werden adaptive Qualität und automatische SDK-Modellwechsel festgesetzt, damit verschiedene Läufe denselben Algorithmus prüfen.

### 9.3 Empfohlene Reihenfolge

1. **Renderverträge schließen:** nächster Treffer, Materialpalette, stabile Identitäten, vollständige Revisionen und definierter Unknown-Status.
2. **HDR und Bewegung ergänzen:** lineare Komposition, Tone Mapping, vorherige Renderposen und native TAA. Diese Grundlagen nützen jeder späteren Lichtstufe.
3. **L1 als kleinen Vergleich bauen:** feste Testszene, 6.144 Sonden als Kapazitätsobergrenze, zunächst weniger aktive Probes; Gegenvergleich mit einem begrenzten Flächencache an dünnen Wänden.
4. **Invalidierung vor Qualitätsausbau bestehen:** Loch schließen, Offscreen-Blocker, sekundärer Sonnenblocker und Massenänderung müssen stimmen.
5. **TAAU und L2 ergänzen:** zuerst 75 % lineare Renderauflösung, danach Reflexionen und Wasserführung getrennt messen.
6. **Einfachen Pfad-Tracer als Referenz entwickeln:** kleine Szenen, übereinstimmender Lichtumfang, höhere Samples und geprüfte Pfadlänge.
7. **L3 nur bei belegtem Bedarf:** viele Emitter, zusätzliche GI-Beiträge kleiner bewegter Trümmer, mehrere Bounces; ReSTIR erst an einem identifizierten Samplingengpass. Große dynamische Verschlüsse gehören schon zur L1-Abnahme.
8. **Nativen Rendereradapter und SR integrieren:** zuerst ein Windows-/D3D12-Backend mit portablem Fallback, danach weitere Hersteller und Vulkan.
9. **Frame Generation zuletzt prüfen:** eigene Präsentations- und Latenzmessung; generierte Bilder niemals als schnellere Simulation ausweisen.

## 10. Rechenweg zum Nachprüfen

Der folgende Python-Ausschnitt benötigt nur die Standardbibliothek und reproduziert die zentralen Layout- und Strahlzahlen. Er misst keine GPU-Leistung.

```python
MiB = 2 ** 20
output_pixels = 1920 * 1080
probe_count = 3 * 16 * 8 * 16
probe_bytes = probe_count * (2 * (8*8*8 + 16*16*8) + 32)
print("Probes:", probe_count, "MiB:", probe_bytes / MiB)

for width, height in [(1920, 1080), (1440, 810), (1280, 720)]:
    pixels = width * height
    half_pixels = (width // 2) * (height // 2)
    total = (
        pixels * (28 + 16 + 8)       # G-Buffer, previous guides, HDR
        + half_pixels * (32 + 8)    # GI reconstruction and sun/AO
        + pixels * 16 / 3           # approximate full R32F pyramid
        + output_pixels * 16        # two RGBA16F output buffers
        + probe_bytes
        + 512 * 32 * 32             # probe-ray scratch
    )
    print(width, height, round(total / MiB, 2), "MiB")

faces = (1000 / 0.125) ** 2
print("Flat square kilometre, 16 B/face:", faces * 16 / MiB, "MiB")
print("Old fraction after 45 updates:", 0.95 ** 45)

for width, height in [(960, 540), (1280, 720), (1920, 1080)]:
    segments = width * height * 6
    print(width, height, segments, "segments",
          segments / 400_000, segments / 100_000, "hypothetical ms")
```

## 11. Quellen und Fundstellen

### 11.1 Projektquellen im gelieferten Export

Alle Zeilennummern beziehen sich auf die Originaldateien in der beigefügten ZIP, nicht auf den derzeit öffentlich abrufbaren Branch. Die Repositoryadresse dient der Projektzuordnung; der neue Kern wurde entsprechend dem Auftrag aus dem Export gelesen.

**Z1. Untersuchte ZIP und Kontext.** `Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(10).zip`, SHA-256 `7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f`. Projekt: [BenjaminHornung/Weltraum-Spiel](https://github.com/BenjaminHornung/Weltraum-Spiel), Branch `codex/hestia-cut-publication-followup-2026-11-22`. `AGENTS.md` sowie die aktuellen V2-Dateien und Berichte wurden gelesen. Die im Export fehlenden Mainline-README-/Statusdateien wurden nicht als aktuelle Kernbelege verwendet.

**Z2. Lichtshader.** `apps/weltraum-browser/src/engine-v2/shaders.ts`: Zeilen 49 bis 51 Reichweiten; 129 bis 184 Sichtbarkeitsabfragen; 186 bis 201 AO und Sonne; 204 bis 225 Invalidierung; 228 bis 294 Historie und Auflösung; 297 bis 312 Komposition.

**Z3. Renderer und Messgrenzen.** `apps/weltraum-browser/src/engine-v2/renderer.ts`: 34 bis 56 Texturen; 76 bis 81 Zeitstempel; 101 bis 112 Identität und Bindings; 202 bis 264 Änderungen und Posen; 307 bis 319 Queue/Repeat-Present; 327 bis 335 Historie; 348 bis 383 GPU-Pässe und Auswertung. `particles.ts`: 12 bis 15 und 29 bis 55 zum Canvas2D-Pfad.

**Z4. Belegung und Körperbaum.** `apps/weltraum-browser/src/engine-v2/voxelLighting.ts`: 7 bis 10 feste Grenzen; 27 bis 55 Allocation/Updates; 63 bis 98 Körperdaten und Revision. `lightBounds.ts`: 3 bis 36. `terrain.ts`: 82 bis 104 lokale Body-Belegung; 107 bis 156 Greedy-Flächen. `protocol.ts`: 37 bis 39 Zell-/Blockgröße; 113 bis 129 Snapshotdaten.

**Z5. Jüngste Messreihe.** `docs/hestia/engine-v2/phase-2/2.3b/BERICHT.md`: 3 Messcommit; 42 bis 45 Methodik; 77 bis 88 Zeiten; 94 bis 99 Sichtbarkeitsgrenze. Zugehörige Zusammenfassungen in `phase-2/2.3b/paket-23b-02/raw.json`. Ausnahme `rtx-grenade-gpu-load`, Wiederholung 1: eine von 29 Änderungen nach drei Abschlüssen.

**Z6. Metrikdefinition und frühere Baumoptimierung.** `apps/weltraum-browser/tests/engine-v2/run.mjs`: 136 bis 139 p95-Definition; 377 bis 382 GPU-Kennzahlen. `docs/hestia/engine-v2/phase-2/2.2b/BERICHT.md`: 25 bis 46 Vergleich des Körperbaums; 73 bis 75 Grenze zwischen Queueabschluss und Anzeige. `playwright.engine-v2.config.ts`: 12 bis 16 Auflösung.

**Z7. Plan und Exportgrenzen.** `docs/hestia/engine-v2/ExecPlan.md`: 13 bis 22 Entscheidungen; 61 bis 64 Referenzgeräte; 243 bis 251 spätere Lichtstufen; 348 bis 352 offener Stand. `Phase-2.md`: 38 Face-Cache; 114 bis 134 Mess-/Gerätegrenzen. `engine/hestia-core/Cargo.toml`: 11 und 19 externe lokale Rapier-/Parry-Pfade, die im reduzierten Export fehlen.

### 11.2 Externe Primärquellen

Alle Webseiten und zugänglichen Dokumente wurden am **30.11.2026** geprüft. Bei laufend aktualisierten SDK-Seiten ist zusätzlich die im Bericht genannte Releaseversion maßgeblich. Wissenschaftliche Ergebnisse und Anbieterbenchmarks belegen ihre jeweilige Konfiguration, nicht Hestias Leistung.

**Q01. W3C, WebGPU, Candidate Recommendation Draft vom 16.11.2026.** API, optionale Features, Texturformate und Limits: [Spezifikation](https://www.w3.org/TR/2026/CRD-webgpu-20261116/), insbesondere §§3.6, 25.19 und 26.1.

**Q02. wgpu 30.0.2, offizielle Rust-API-Dokumentation.** Native Encoder-Interop und Ressourcenübergänge: [CommandEncoder](https://docs.rs/wgpu/30.0.2/wgpu/struct.CommandEncoder.html); native Ressourcen: [Device](https://docs.rs/wgpu/30.0.2/wgpu/struct.Device.html).

**Q03. Majercik et al., 2019, Dynamic Diffuse Global Illumination with Ray-Traced Irradiance Fields.** [Publikation und Zusammenfassung](https://research.nvidia.com/publication/2019-05_dynamic-diffuse-global-illumination-ray-traced-irradiance-fields), [JCGT](https://jcgt.org/published/0008/02/01/).

**Q04. Majercik et al., 2021, Scaling Probe-Based Real-Time Dynamic Global Illumination for Production.** [Paper als PDF](https://jcgt.org/published/0010/02/01/paper-lowres.pdf), insbesondere Probe Query/Update, Self-shadow Bias, Klassifikation und Einschränkungen.

**Q05. NVIDIA RTXGI-DDGI, SDK-Dokumentation.** [DDGI Volumes](https://github.com/NVIDIAGameWorks/RTXGI-DDGI/blob/main/docs/DDGIVolume.md), [Integration](https://github.com/NVIDIAGameWorks/RTXGI-DDGI/blob/main/docs/Integration.md). Konkrete SDK-Anforderungen von der allgemeinen DDGI-Idee unterscheiden.

**Q06. Halen und Brinck, EA SEED, SIGGRAPH 2021, Global Illumination Based on Surfels.** [Autoren-/Projektseite](https://www.ea.com/seed/news/siggraph21-global-illumination-surfels).

**Q07. Diede Apers, Frostbite, SIGGRAPH 2024, Shipping Dynamic Global Illumination in Frostbite.** [Vortragsfolien als PDF](https://advances.realtimerendering.com/s2024/content/EA-GIBS2/Apers_Advances-s2024_Shipping-Dynamic-GI.pdf).

**Q08. AMD GPUOpen, FidelityFX Brixelizer/GI.** [Produktseite](https://gpuopen.com/fidelityfx-brixelizer/), abgerufener Stand im FidelityFX SDK 1.1.4.

**Q09. Dihara Wijetunga, AMD, GDC 2024, Global Illumination with AMD FidelityFX Brixelizer.** [Originalfolien](https://gpuopen.com/download/GDC2024_GI_with_AMD_FidelityFX_Brixelizer.pdf), insbesondere Folien 55 und 56 zu Speicher und Grenzen.

**Q10. AMD, Brixelizer-Handbücher.** [Brixelizer](https://gpuopen.com/manuals/fidelityfx_sdk/techniques/brixelizer/), [Brixelizer GI 1.0.1](https://gpuopen.com/manuals/fidelityfx_sdk/techniques/brixelizer-gi/).

**Q11. Bitterli et al., SIGGRAPH 2020, Spatiotemporal Reservoir Resampling for Real-Time Ray Tracing with Dynamic Direct Lighting.** [Publikation](https://research.nvidia.com/publication/2020-07_spatiotemporal-reservoir-resampling-real-time-ray-tracing-dynamic-direct).

**Q12. Ouyang et al., 2021, ReSTIR GI: Path Resampling for Real-Time Path Tracing.** [Publikation](https://research.nvidia.com/publication/2021-06_restir-gi-path-resampling-real-time-path-tracing).

**Q13. Lin et al., SIGGRAPH 2022, Generalized Resampled Importance Sampling: Foundations of ReSTIR.** [Publikation](https://research.nvidia.com/labs/rtr/publication/lin2022generalized/); ergänzend [RTXDI ReSTIR PT](https://github.com/NVIDIA-RTX/RTXDI/blob/main/Doc/RestirPT.md) und [RTXDI Shader API](https://github.com/NVIDIA-RTX/RTXDI/blob/main/Doc/ShaderAPI.md).

**Q14. Schied et al., HPG 2017, Spatiotemporal Variance-Guided Filtering.** [Autoren-/Publikationsseite](https://research.nvidia.com/labs/rtr/publication/schied2017spatiotemporal/).

**Q15. NVIDIA Real-Time Denoisers, abgerufener Stand v4.18.1.** [SDK, Signalverträge, Integration und Anbieterbenchmark](https://github.com/NVIDIA-RTX/NRD).

**Q16. Pharr, Jakob und Humphreys, Physically Based Rendering, 4. Auflage, Path Tracing.** [Offenes Fachbuchkapitel](https://pbr-book.org/4ed/Light_Transport_I_Surface_Reflection/Path_Tracing).

**Q17. Gustafsson und Rundlett, GPC 2025, Raytracing Voxels in Teardown and Beyond.** [Konferenzarchiv](https://graphicsprogrammingconference.com/archive/2025/), [Originalfolien, große PDF](https://static.graphicsprogrammingconference.com/public/2025/talks/raytracing-voxels-in-teardown-and-beyond/Rundlett-Gustafsson-raytracing-voxels-in-teardown-and-beyond.pdf), insbesondere Seiten 30 bis 33. Die große PDF wurde lokal per Textextraktion geprüft.

**Q18. Dennis Gustafsson, Year Summary, 29.12.2024.** [Entwicklerblog zum neuen Renderer](https://blog.voxagon.se/2024/12/29/year-summary.html).

**Q19. PBRT, Dielectric BSDF.** [Fresnel, Reflexion und Transmission](https://pbr-book.org/4ed/Reflection_Models/Dielectric_BSDF).

**Q20. PBRT, Transmittance.** [Dämpfung in Medien](https://pbr-book.org/4ed/Volume_Scattering/Transmittance).

**Q21. AMD, FidelityFX Super Resolution 2.** [Offizielle Technikseite](https://gpuopen.com/fidelityfx-super-resolution-2/), [Technik- und Integrationsguide 2.3.3](https://gpuopen.com/manuals/fidelityfx_sdk/techniques/super-resolution-temporal/). Der Guide erläutert unter anderem Bewegungsvektoren, Jitter und Masken; seine Referenzversion ist vom aktuellen Komponentenstand 2.3.4 zu unterscheiden.

**Q22. AMD FidelityFX-/FSR-SDK-Releases.** [Offizielles Releasearchiv](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases), FSR SDK 2.4.0 vom 28.10.2026.

**Q23. AMD FSR SDK 2.4.** [Aktuelle Übersicht, Komponenten und Hardware-/API-Grenzen](https://gpuopen.com/amd-fsr-sdk/).

**Q24. AMD FSR Upscaling 4.1.2.** [Offizielle Produkt- und Anforderungsseite](https://gpuopen.com/amd-fsr-upscaling/).

**Q25. AMD FSR Frame Generation.** [Offizielle Produkt- und Anforderungsseite](https://gpuopen.com/amd-fsr-framegeneration/).

**Q26. AMD FSR SDK, Getting Started.** [Aktuelle SDK-Dokumentation](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/blob/main/Kits/FidelityFX/docs/getting-started/index.md), einschließlich der zur Produktseite abweichenden Treiberaussage.

**Q27. Intel XeSS SDK, Releases.** [Releasearchiv](https://github.com/intel/xess/releases), XeSS SDK 3.0.2 vom 24.07.2026.

**Q28. Intel XeSS-SR Developer Guide.** [Aktueller offizieller Guide](https://github.com/intel/xess/blob/main/doc/xess_sr_developer_guide_english.md).

**Q29. Intel XeSS-FG und XeLL Developer Guides.** [Frame Generation](https://github.com/intel/xess/blob/main/doc/xess_fg_developer_guide_english.md), [XeLL](https://github.com/intel/xess/blob/main/doc/xell_developer_guide_english.md).

**Q30. NVIDIA DLSS SDK und Super Resolution Integration.** [Offizielles SDK](https://github.com/NVIDIA/DLSS), [Streamline DLSS Guide](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS.md), [NGX/DLSS Programming Guide als PDF](https://raw.githubusercontent.com/NVIDIA/DLSS/main/doc/DLSS_Programming_Guide_Release.pdf), [NVIDIA-Dokumentation zur nativen Linux-SR-Bibliothek](https://docs.nvidia.com/datacenter/tesla/driver-installation-guide/latest/gaming.html#dlss-update-native). Feature- und Betriebssystemunterstützung des konkreten Integrationswegs prüfen.

**Q31. NVIDIA Streamline, DLSS Ray Reconstruction Guide.** [Offizieller Integrationsguide](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_RR.md).

**Q32. NVIDIA Releasearchive.** [DLSS SDK](https://github.com/NVIDIA/DLSS/releases), [Streamline](https://github.com/NVIDIA-RTX/Streamline/releases), geprüfte Versionen 310.9.16 beziehungsweise 2.14.16 vom 16.10.2026.

**Q33. NVIDIA Streamline, DLSS-G Programming Guide.** [Frame Generation, MFG und Dynamic MFG](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_G.md).

**Q34. NVIDIA, DLSS 4 FAQ.** [Offizielles Entwicklerforum](https://forums.developer.nvidia.com/t/dlss-4-faq/321939). Die Generationsmatrix wird mit dem aktuelleren Streamline-Guide kombiniert; ältere maximale MFG-Faktoren nicht als heutige Obergrenze übernehmen.

**Q35. NVIDIA Streamline, Plattformumfang.** [Offizielles Repository](https://github.com/NVIDIA-RTX/Streamline), [Maintainer-Antwort zur Linux-Unterstützung vom 09.04.2026](https://github.com/NVIDIA-RTX/Streamline/issues/105). Proton wird bestätigt; eine native Linux-Streamline-Integration wird damit nicht zugesichert.



