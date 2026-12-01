# Hestia Engine V2: Wettermodell und Weltwirkungen

## Empfehlung in fünf Sätzen

Ich empfehle, das vorhandene analytische Wetter als großräumigen Antrieb zu behalten und um ein kleines, zustandsbehaftetes Feuchtemodell im Rust-Kern zu ergänzen. Als Ausgangspunkt dienen 4.096 Wettersäulen mit drei Schichten auf 8,192 × 8,192 Kilometern, ein Wettertakt pro Simulationssekunde und höchstens 32 eigenständige Gewitterzellen. Regen, Schnee, Hagel, Verdunstung und Schmelze sollen Wasser ausschließlich zwischen eindeutig verantworteten Reservoiren übertragen, während ihre sichtbaren Partikel ohne eigene Weltmasse bleiben. Bäume benötigen wenige tragende Abschnitte mit Windlast und Bruchgrenzen, und Blitze benötigen deterministisch gewählte Einschlagziele sowie dieselbe Änderungsstrecke wie andere Zerstörung. Für die erste Ausbaustufe empfehle ich genaue Weltwirkungen auf zunächst 256 × 256 Metern und ein zu prüfendes Budget von höchstens einer zusätzlichen Millisekunde CPU-Zeit pro Simulationsschritt, wobei die Wetterdarstellung ein eigenes GPU-Budget erhält.

**Stand:** 30. November 2026. **Ergebnisart:** Quellprüfung und Architekturentwurf, keine Implementierung und kein neuer Laufzeitbenchmark. Das Repository wurde nicht verändert.

### Leseschlüssel und geprüfte Stände

- **[Code]** bedeutet unmittelbar im gelesenen Quellstand vorhanden.
- **[Quelle]** bedeutet in einer verlinkten Primärquelle dokumentiert; deren Messwerte gelten für deren Versuchsaufbau.
- **[Berechnung]** bedeutet eigene nachvollziehbare Arithmetik, unter anderem mit Python geprüft.
- **[Entwurf]** bedeutet meine vorgeschlagene Architektur oder vereinfachte Modellregel.
- **[Schätzung]** bedeutet eine noch auf dem Hestia-Laptop zu prüfende Kostenannahme.

Das heutige Wetter wurde auf Branch `codex/hestia-cut-publication-followup-2026-11-22`, exakt auf Commit **`660fa69fab70dfa9cdde0d306da73e520a20e63e`**, untersucht. Alle 15 Dateien in `apps/weltraum-browser/src/weather/model` sowie direkte Verbraucher und Tests wurden gelesen; 44 Recherchekopien wurden gegen ihre Git-Blob-Hashes geprüft. Für Engine V2 gilt die beigefügte ZIP, laut `LIESMICH.txt` Branch `feature/hestia-engine-v2-phase-2-3b`, Commit **`1a115d774ccbdcff30b8febc261686c26dca7d76`**. Ihr SHA-256 lautet `7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f`; sie enthält den neuen Kern, aber **nicht** das alte Wetterverzeichnis. Diese beiden Stände werden hier getrennt behandelt. [C0], [Z1]

## 1. Was das Modell heute tatsächlich rechnet

### 1.1 Ein analytischer Abfragedienst

**[Code]** Der aktive Bezeichner ist `wxg.analytic-synoptic/v1`. Eine Abfrage berechnet ihre Antwort unmittelbar aus Konfiguration, Körperposition und Simulationszeit. Sie schreibt keinen atmosphärischen Zustand aus dem vorhergehenden Schritt fort. Die wichtigsten Eingaben sind der Starter-Planetenkatalog, die erzeugte Makrogeografie, synthetische Klima- und Atmosphärenparameter sowie die zeitabhängigen Front- und Wirbelobjekte. [C1], [C2], [C3]

| Bestandteil | Heutige Berechnung | Aussagegrenze |
|---|---|---|
| Makrogeografie | Zwei deterministische Rauschfelder mit zusammen sieben Oktaven liefern Höhe und eine geometrische Land-/Flüssigkeitsflächenklassifikation | Kein gebundenes Wasserreservoir, keine Verdunstungsmenge und keine gesicherte Biomklassifikation |
| Klimanormaltemperatur | Algebraisches Zweimoden-Energiebilanzmodell mit Albedo, Strahlungsansatz, Breitenabhängigkeit und Höhenkorrektur | Kein zeitlich integrierter Wärmehaushalt |
| Jahresgang | Periodische, geglättete Temperaturanomalie, von Breite und Tick abhängig | Synthetischer Jahresgang, keine simulierten Jahreszeitenprozesse |
| Druck | Vorgegebener Referenzdruck mit exponentiellem Höhenabfall und synoptischer Anomalie | Druck erzeugt hier nicht über eine Bewegungsgleichung den Wind |
| Wind | Zonaler Tangentialwind plus Beiträge von Fronten und Wirbeln | Keine Feuchtekonvektion, keine lokale Gebäudeumströmung, keine Windlast |
| Optik | Extinktion aus Mie-Basiswert und synthetischer Aerosolanomalie | Kein aus Wolkenwasser abgeleiteter optischer Zustand |
| Sturmkennungen | IDs der an der Abfrage wirksamen Wirbel | Keine elektrische Ladung, kein Gewitterkern und kein Blitzereignis |
| Feuchte und Niederschlag | Im aktiven `Known`-Ergebnis ausdrücklich `condensates: []` und `precipitation: []` | Regen, Schnee und Hagel werden nicht erzeugt |

Belege für die Tabelle: `weather.ts`, insbesondere Zeile 37 und Zeile 47; `climate.ts`, Zeile 28 und Zeile 62; `synoptic.ts`, Zeile 18 und Zeile 42; `planetaryMacro.ts`, Zeile 54. [C1], [C2], [C3], [C7]

Die zentrale Temperaturrechnung lässt sich so lesen:

```text
T_mean = T_ref + (S × (1 − Albedo) / 4 + F_intern − OLR_ref) / Feedback
A_P2   = P2_Forcing / (Feedback + 6 × Diffusion)
P2     = (3 × n_z² − 1) / 2
T      = T_mean + A_P2 × P2 − Makrohöhe × lapse
         + Jahresgang + synoptische Anomalie − Abfragehöhe × lapse
```

**[Berechnung aus Codeparametern]** Das Küstenprofil ergibt `T_mean = 280 K` und `A_P2 ≈ −10,714 K`. Seine Höhenkorrektur beträgt `0,003 K/m`. Es setzt den Referenzdruck auf `145.000 Pa`, die Druckskalenhöhe auf `1.000 m` und den zonalen Grundwind auf `12 m/s` am Äquator. EBM-Konstanten, Temperaturrückgang, Druckskalenhöhe und Grundwind sind synthetische Autorierungsparameter. Der Referenzdruck stammt aus dem Starter-Katalog und wird gegen diesen validiert. Die gleichzeitigen Angaben einer reinen Stickstoffmischung und des Katalogmerkmals `HighOxygen` sind keine abgenommene Atmosphärenchemie. Für eine physikalisch interpretierte Windlast oder Sättigung muss das Profil als Ganzes konsistent gebunden werden. [C2], [C4], [C5]

Der Held-Hou-Ausdruck ist eine Diagnose der Zirkulationsbreite, kein laufender Zirkulationssolver. Das Modell kennzeichnet fehlende Feuchte selbst mit `NO_SATURATION_NO_PRECIPITATION` und die Synoptik mit `NOT_A_CONSERVATIVE_GCM`. **Feuchte lässt sich auch nicht einfach durch Eintragen von Wasser aktivieren:** Der Vertrag lehnt eine gebundene Sättigungsreferenz als `UNBOUND_SATURATION` ab; eine kondensierbare Spezies ohne solche Referenz scheitert an `SATURATION_UNDEFINED`. Ein produktiver Feuchtepfad benötigt daher neue Zustände und einen erweiterten Vertrag. [C2], [C3], [C5]

### 1.2 Zeit und Wiederholbarkeit

| Größe | Tatsächliche Bedeutung im alten Pfad |
|---|---|
| 60 Hz | Bestätigte HVP-Physikzeit |
| 120 Hz | Repräsentation der Universe-Zeit; der Adapter rechnet um |
| Eine Simulationssekunde | Zeitraster einer Wetterabfrage am unveränderten Ort |
| 4 m horizontal, 1 m vertikal | Positionsquantisierung, deren Wechsel zusätzliche Abfragen auslöst |
| `ticksPerWeatherStep = 72000` | Zehn Minuten, derzeit nur der Index im Ergebnis, kein Solver-Zeitschritt |
| Synoptische Epoche | 16 Stunden 40 Minuten; Objektlebensdauer zwei Epochen |
| Höchstens sechs Objekte | Feste Anzahl betrachteter Front-/Wirbelkandidaten |

**[Code]** Orts-, Expositions- und Revisionsänderungen können weitere Reads innerhalb derselben Sekunde auslösen. Gleichzeitig gibt es höchstens einen laufenden Read und die neueste Folgeanforderung; verspätete Antworten werden verworfen. [C3], [C6], [C10]

Die Synoptik verwendet Threefry2x32, aus dem Profilhash abgeleitete Schlüssel und Q16-Hüllkurven. Im eigentlichen Wettermodell kommen weder Echtzeituhr noch `Math.random` vor. Allerdings bleiben Temperatur, Vektoren, Rauschen und Exponentialfunktion JavaScript-Fließkommarechnungen; eine bitgleiche Ausführung über verschiedene Browser und den künftigen nativen Rust-Kern ist damit nicht bewiesen. Welt- und Session-ID verändern die Bindung und den Snapshot-Hash, aber nicht automatisch den physikalischen Wetterverlauf: Der Makro-Seed ist derzeit fest. [C1], [C3], [C6], [C7], [C8]

Die aktive Abfrage liefert ausschließlich Genauigkeit `macro`. Anforderungen `regional` oder `interacting` ergeben `Unsupported`; fehlende Makroflächen oder Randdaten ergeben `UnknownCoverage`. Eine bekannte Makroantwort ist deshalb noch kein berechneter lokaler Wettereinfluss zwischen Gebäuden oder Bäumen. [C1], [C5]

### 1.3 Was davon sichtbar und wirksam ist

**[Code]** Die HVP-Szene erzeugt den Wetterleser tatsächlich und reicht bestätigte Physikzeit, Terrainrevision und Quelle an den Renderer weiter. Wind verschiebt eine 256 × 256 große Wolkenrauschtextur, Extinktion beeinflusst den Nebel und `cloudCoverage` bleibt im Adapter **konstant 0,3**. Regen- und Schneeuniforms würden lediglich die Himmelsfarbe tönen; im echten Producer bleiben sie null. Temperatur und Sturm-IDs werden im geprüften Renderpfad nicht genutzt. [C6], [C9]

Eine lokale Spaltenprüfung liefert `Open`, `Sheltered` oder `Unknown`; bei verdecktem oder unbekanntem Himmel unterdrückt sie die Niederschlagsprojektion. Das ist eine brauchbare Anschlussstelle, aber noch keine Benetzung, Dachentwässerung oder Windabschirmung. Die vorhandenen Regen-/Schneetests injizieren Flüsse durch einen Mock-Producer. Ihre Assertions prüfen die Adapterfunktion, keine natürliche Niederschlagserzeugung. Produktbuild und vorhandene Tests wurden für diesen Bericht nicht neu ausgeführt. [C6], [C11]

**Folgerung:** Erhaltenswert sind der preiswerte großräumige Antrieb, die Einheiten, Quellenbindungen, Zustandsgrenzen und die Behandlung veralteter Antworten. Ein Wasserzyklus, echte Gewitter und Weltwirkungen müssen hinzukommen. Aus der HVP-Anbindung folgt keine vorhandene Anbindung an Engine V2.

## 2. Vergleich der Optionen und Referenzen

### 2.1 Architekturentscheidung

Die Bewertungen in dieser Tabelle sind **[Entwurf]**; belegte Eigenschaften der Referenzen stehen im nächsten Abschnitt.

| Option | Was sie gut löst | Wesentliche Grenze | Wiederholbarkeit und Kosten | Empfehlung für Hestia |
|---|---|---|---|---|
| Analytisches Wetter mit festen Mustern, ähnlich dem heutigen Modell | Sehr große Welten, sofortige Abfrage beliebiger Zeitpunkte, geringe Speicherkosten | Feuchte und Weltwasser beeinflussen den Verlauf nicht automatisch | Einfach reproduzierbar; kaum Zustandsdaten | Als Großwetterantrieb behalten |
| Regionale Wettermuster mit Niederschlagskurven, inspiriert von Vintage Story | Günstige lokale Variation, gute Steuerbarkeit, einfache Schneebilanz | Geschlossene Feuchterückkopplung müsste separat ergänzt werden | Wenige Regionszustände; Ereignis- und Zeitregeln ausdrücklich festlegen | Sinnvolle kleinere Alternative, falls Feuchterückkopplung entfallen darf |
| **Grobe Wettersäulen plus Gewitterobjekte und lokale Oberflächenreservoire** | Feuchtetransport, Wolkenwasser, gemischter Niederschlag, nachvollziehbare Weltwirkungen | Vertikalstruktur und Konvektion bleiben parametrisiert | Wenige zehntausend Wetterzustände; Oberflächen bestimmen den Speicher | **Empfohlene Ausbaustufe** |
| Voller dreidimensionaler Thermodynamik-/Strömungssolver nach Stormscapes oder Weatherscapes | Entstehende Wolkenformen und komplexere Strömungszusammenhänge | Hohe Rechenkosten; Portierung, GPU-Konkurrenz und Determinismus offen | Große Gitter und mehrere Solverpässe | Späteres getrenntes Experiment, kein notwendiger Basiskern |
| SPH-Wind und detaillierte Baumantwort nach Windy Trees | Wechselwirkung zwischen Strömung, Wachstum, Belastung und Bruch | Für einen dichten Hestia-Wald zu aufwendig als Ausgangspunkt | Viele Partikel und Baumknoten | Belastungsprinzip übernehmen, Windfeld vereinfachen |
| Integrierte Atmosphärendarstellung wie bei RDR2 | Zusammenhängendes Bild aus Wolken, Nebel, Licht und Reflexionen | Erzeugt allein keinen Feuchte- oder Materialkreislauf | Separates GPU-Budget erforderlich | Für alle obigen Optionen als Darstellungsprinzip verwenden |

### 2.2 Was die genannten Quellen belegen

**Stormscapes, SIGGRAPH Asia 2020. [Quelle]** Hädrich und Mitautoren verwenden ein dreidimensionales Gitter mit Auftrieb, Druckprojektion und warmer Wolkenmikrophysik. Wasserdampf, Wolkenwasser und Regen werden unterschieden; Eis, Schnee und Hagel gehören nicht zum behandelten Phasenmodell. Die Arbeit zeigt auch große Gewitterwolkenformen, beschreibt aber kein Blitzladungsmodell. Tabelle 1 nennt 20 bis 250 ms pro Frame bei einer simulierten Minute pro Schritt, C++/CUDA und GTX 1080; ein Beispiel mit 128 × 48 × 128 Zellen benötigt 40 ms. Ein Großteil der finalen Abbildungen wurde mit Cycles offline gerendert. [S1]

**Weatherscapes, SIGGRAPH Asia 2021. [Quelle]** Amador Herrera und Mitautoren ergänzen kalte und gemischte Wolken, Wärmeaustausch, Bodenabfluss, Infiltration und Verdunstung. Sechs atmosphärische Wasserarten umfassen Dampf, Flüssigwolke, Eiswolke, Regen, Schnee und Niederschlagseis; Graupel, Hagel und sleet werden in der letzten Kategorie zusammengefasst. Tabelle 1 nennt 30 bis 170 ms pro Frame bei fünf simulierten Minuten je Schritt, etwa 150 ms für einen Schneesturm mit 128³ Zellen. Die CUDA-Arbeit nennt eine „GTX 2080 Ti“, vermutlich einen Bezeichnungsfehler, und rendert finale Bilder ebenfalls offline. Sie liefert keinen Hestia-Browserbenchmark und kein ausgewiesenes Blitzmodell. [S2]

**Windy Trees, SIGGRAPH Asia 2014. [Quelle]** Pirk und Mitautoren kombinieren SPH-Wind, einen Baumgraphen, aggregierte Pflanzenpartikel, Bewegung, Wachstum und vereinfachten Astbruch. Die Materialparameter sind teilweise vorgegeben, lokale Holzanisotropie bleibt unmodelliert. Für 20 Bäume weist Tabelle 1 unter anderem 256 ms SPH, 119 ms Kraftberechnung, 104 ms Wachstum und 13 ms Rendering aus, auf einem damaligen i7 und einer GeForce 780. „Interaktiv“ ist hier kein Nachweis für einen 60-Hz-Wald mit Tausenden Bäumen. Für Hestia ist vor allem die Trennung von Bewegung, aggregierter Last und seltenem Bruch interessant. [S3]

**Red Dead Redemption 2, SIGGRAPH-Kurs 2019. [Quelle]** Fabian Bauers offizielle Kursbeschreibung belegt eine gemeinsame Behandlung von Wolken, Nebel, Streuung, Transmission und Himmelsbeleuchtung, einschließlich Voxelisierung und Raymarching für mehrere Darstellungsaufgaben. Sie betont künstlerische Steuerung. Die verlinkte Präsentationsdatei ließ sich hier nicht inhaltlich auslesen; deshalb behaupte ich weder interne Wettergleichungen noch bestimmte GPU-Zeiten oder eine konservative meteorologische Simulation von Rockstar. Die belastbare Anregung ist ein konsistenter visueller Atmosphärenzustand. [S4]

**Vintage Story. [Quelle]** Die offizielle Dokumentation beschreibt eigene Wettermuster je 512 × 512 Blöcke großer Region und die Mischung aus vier Nachbarregionen. Wind, Niederschlag und Ereignisse sind getrennt; Regen, Schnee, Hagel und Gewitter wirken auf die Welt. Der veröffentlichte Entwicklercode hält die Schneeveränderung über stündliche historische Stützwerte an acht Regionsecken vor, statt fortlaufend jeden Block zu bearbeiten. Wind verwendet eine Basisstärke plus zeitabhängiges Rauschen. Das belegt ein geeignetes Sparprinzip, aber weder Hestia-Laufzeiten noch vollständigen Lockstep-Determinismus; beispielsweise verwendet eine Blitzprüfung zusätzlich den Weltzufallsgenerator. Der gelesene Essentials-Code ist proprietär und dient hier als Studienquelle. [S5], [S6], [S7], [S8]

**Bewertung:** Die Veröffentlichungen begründen, welche Zustände zusammengehören. Keine von ihnen belegt, dass ihr vollständiges Verfahren zusätzlich zu Hestias Zerstörung innerhalb einer Millisekunde im Browser läuft. Die nachfolgende Reduktion ist ein eigener Vorschlag.

## 3. Konkreter Aufbau für Hestia

Alle Festlegungen ab hier sind **[Entwurf]**, sofern sie nicht ausdrücklich anders gekennzeichnet sind.

### 3.1 Verantwortlichkeiten und Auflösungen

| Ebene | Ausgangsgröße | Aktualisierung | Verantwortung |
|---|---|---|---|
| Großwetter | Bestehende planetare Abfrage, regional gecacht | Beispielsweise alle 10 Simulationssekunden und bei Regionswechsel | Temperatur-, Druck- und Windantrieb; versionierte äußere Bedingungen |
| Regionale Atmosphäre | 8.192 × 8.192 m, 128-m-Säulen, 64² × 3 Zustände | 1 Hz Simulationszeit | Wasserphasen, Feuchtetransport, Wolken und Niederschlagsmengen |
| Gewitterzellen | Bis 32 Steuerobjekte je Region | 1 Hz; Ereigniszeiten auf 60-Hz-Ticks | Zelllebenszyklus, Aufwindindikator, Böenfront, Entladungsindikator |
| Oberflächen | Zunächst 256 × 256 m, gewöhnlich 0,5-m-Patches | 1 Hz, über Ticks verteilt; Topologie nach Änderungen | Filmwasser, Bodenwasser, Schnee, Hagel und Übergaben an Wasser |
| Baumlast | Grobe Prüfung für bis 5.000 Bäume, höchstens 512 detaillierte Bäume mit je bis 16 Abschnitten | Grob 1 Hz, detailliert 10 Hz | Kräfte, Momente, Schäden und Bruchereignisse |
| Starrkörper und Weltänderungen | Bestehende 0,125-m-Voxel und Rapier | 60 Hz | Verbindliche Materialänderung, Abtrennung, Bewegung, Ablagerung |
| Darstellung | Kameraabhängig, WebGPU | Je Bild | Wolkenform, Regenpartikel, Schneeoptik, Blattbewegung, Blitzlicht und Nebel |

Ein 16³-Weltblock ist bei 0,125 m Zellweite nur zwei Meter breit. Er darf deshalb nicht zugleich eine Atmosphärenzelle sein. Das Wettergebiet bleibt an festen Weltkoordinaten verankert; Kamerabewegung verschiebt ausschließlich die Darstellungsauflösung. Der genaue Wirkungsbereich ist ein Startwert für die Messung, keine bereits entschiedene Weltgrenze.

### 3.2 Datenstrukturen und Einheiten

Der folgende Code beschreibt das Datenlayout, keine bereits vorhandene API. Für die Arbeitsarrays empfiehlt sich später eine Anordnung nach Feldern, damit zusammenhängende Speicherbereiche verarbeitet werden können.

```rust
// 1 WaterMg = 1 Milligramm H2O.
// Bei Referenzdichte 1000 kg/m³ numerisch 1 µl Flüssigwasseräquivalent.
// Es ist KEIN tatsächliches Volumen von Wasserdampf oder Schnee.
type WaterMg = u64;

#[repr(C)] // geplantes 32-Byte-Nutzlayout
struct AtmosLayer {
    vapor_mg: WaterMg,
    cloud_liquid_mg: WaterMg,
    cloud_ice_mg: WaterMg,
    temperature_centi_c: i16,
    wind_x_cm_s: i16,
    wind_z_cm_s: i16,
    lift_cm_s: i16,
}

#[repr(C)] // geplantes 64-Byte-Nutzlayout
struct ColumnMeta {
    dry_air_mg: [u64; 3],
    thermal_remainder_mj: [i64; 3], // Millijoule, veränderlicher Zustand
    base_pressure_pa: u32,
    mean_ground_cm: i32,
    layer_edges_m: [u16; 4],
}

#[repr(C)] // geplantes 48-Byte-Nutzlayout
struct SurfaceReservoir {
    film_mg: u32,
    soil_mg: u32,
    surface_ice_swe_mg: u32, // Schnee und festgefrorener Oberflächenfilm
    hail_water_equivalent_mg: u32,
    owner_id: u64,
    height_cell: i32,
    last_update_second: u32,
    flow_route: u32,
    material_id: u16,
    receiving_mask: u16, // 4 × 4 feine Säulen bei 0,125 m
    snow_density_kg_m3: u16,
    surface_temperature_centi_c: i16,
    process_remainder_slot: u32,
}

struct StormCell {
    id: u64,
    birth_tick: u64,
    center_cm: [i64; 2],
    radius_cm: u32,
    phase: StormPhase, // Wachstum, reif, Auflösung
    updraft_index: u16,
    mixed_phase_index: u16,
    discharge_index: u16, // dimensionslos, nicht Coulomb
    next_event_index: u32,
    gust_front: GustFront,
}

struct PrecipTransfer {
    id: u64,
    source_weather_tick: u64,
    arrival_tick: u64,
    footprint: WorldFootprint,
    rain_mg: WaterMg,
    snow_mg: WaterMg,
    hail_mg: WaterMg,
}
```

`SurfaceReservoir` speichert keine beliebig tiefe Pfütze. Ein 32-Bit-Milligrammbestand fasst maximal etwa 4.294,97 kg, auf einem vollständigen 0,25-m²-Patch etwa 17,18 m Wasseräquivalent. Überschüsse gehen an den Wasserbesitzer oder bleiben in einem größeren Übergabereservoir. Die Mengen dürfen niemals still sättigen oder überlaufen. Die späteren Serialisierungsformate benötigen explizite Byteordnung und Feldversionen; `repr(C)` allein ist kein Dateiformat.

Die drei Schichten sind Sammelräume mit festgelegten Höhenintervallen und trockenen Luftmassen. Ein erstes Profil kann relative Höhen von 0, 500, 2.000 und 8.000 m verwenden. Alle drei Räume dürfen Dampf, Flüssigkeit und Eis enthalten; eine obere Schicht ist nicht automatisch gefroren. Druck und Luftmasse müssen aus einem zusammenpassenden Planetenprofil kommen. Bei wechselnder Gelände- oder Schichtgeometrie wird Wasser konservativ umverteilt, nie neu initialisiert.

Ein Snapshot benötigt zusätzlich `world_id`, `weather_version`, `profile_digest`, `lut_digest`, `simulation_tick`, `weather_revision`, `terrain_revision`, `event_cursor` und die Zustände aller Übergabekonten. Der alte Vertrag für `liquid/solid` wird um explizite Hydrometeore `Rain`, `Snow` und `Hail` erweitert. Optische Intensitäten von 0 bis 1 bleiben abgeleitete Renderwerte.

### 3.3 Feuchte, Wolken und Transport

1. **Großwetter abfragen.** Das alte Modell liefert vorgegebene Temperatur-, Druck- und Windverläufe. Es setzt keine Wassermasse auf einen gewünschten Feuchtewert. Ein zusätzlicher Feuchteimport ist nur als benannte Randzufuhr erlaubt.
2. **Wasser transportieren.** Pro Nachbarfläche genau einen Fluss aus dem alten Zustand bestimmen. Dampf, Wolkenwasser und Wolkeneis werden paarig ab- und zugebucht. Alle ausgehenden Flüsse eines Spenders gemeinsam auf dessen Bestand begrenzen.
3. **Sättigung bestimmen.** Versionierte Tabellen und festgelegte Ganzzahlarithmetik liefern das Sättigungsmischungsverhältnis `q_sat(T,p)` über Wasser beziehungsweise Eis. Daraus folgt `m_v,sat = q_sat × m_trockene_Luft`; relative Feuchte wird aus dem zugehörigen Dampfpartialdruck und Sättigungsdruck diagnostiziert.
4. **Phasen tauschen.** Übersättigung kondensiert, untersättigte Luft kann Wolkenwasser verdunsten lassen. Gefrieren, Schmelzen und Sublimation sind begrenzte Transfers. Eine feste kleine Iterationszahl berücksichtigt, dass latente Wärme die Temperatur und damit die Sättigung verändert.
5. **Vertikal austauschen.** Temperaturunterschied, Feuchte und geglättete Geländesteigung steuern begrenzten Austausch zwischen den Schichten. Dieser Aufwindindikator ist eine Näherung, keine aufgelöste Konvektion.
6. **Wolken ableiten.** Wasserpfad pro Fläche, Schichtdicke und ein vorgegebener Bedeckungsansatz bestimmen Wolkenbedeckung, Basis, Obergrenze und optische Dichte. Bodennahes Kondensat erzeugt Nebel.

Ein donor-begrenzter Fluss verhindert negative Mengen, ersetzt aber kein Stabilitätskriterium. Die Unterteilung wird deterministisch aus der Summe der horizontalen und vertikalen Transportanteile berechnet, beispielsweise so, dass der Courant-Wert je Unterschritt höchstens 0,8 bleibt. Für den Start sind höchstens vier Transportunterschritte vorgesehen. Ein Profil, dessen Geschwindigkeiten und Schichtdicken diese Grenze verletzen, wird bei der Konfiguration abgelehnt oder benötigt ein ausdrücklich größeres Arbeitsbudget. Unverarbeitete Flüsse dürfen nicht nachträglich durch Kappen der Bestände verschwinden.

**Bewusste Vereinfachung:** Vorgegebener Wind und vorgegebene trockene Luftmassen sind kein vollständiges kompressibles Atmosphärenmodell. Für starke Konvergenz und Druckänderungen ist diese Darstellung meteorologisch ungenau. Erste-Ordnung-Transport verbreitert Fronten numerisch. Drei Schichten lösen weder dünne Inversionen noch rotierende Aufwindschläuche auf. Exakte Wasserbuchführung behebt diese Näherungsfehler nicht.

### 3.4 Niederschlag, Hagel und Gewitter

Flüssiges Wolkenwasser oberhalb eines kalibrierten Schwellenwertes geht mit begrenzter Rate in Regen über. Eis geht abhängig von Schichttemperatur und Aufwindindikator in Schnee oder Hagel über. Während eines parametrisierten Fallwegs verändern die Temperatur der durchquerten Schichten und die Feuchte die Phasenaufteilung; geschmolzener Schnee wird Regen, verdunsteter Regen wird wieder Dampf.

Für Schnee genügt deshalb keine Regel `Bodentemperatur < 0`. Als erste Näherung verwendet das Modell eine Temperatur-/Feuchtetabelle für die bodennahe Feuchtkugeltemperatur sowie die warme Schichtdicke. Die Übergangsbreite ist ein Kalibrierparameter. Hagel setzt einen starken Aufwindindikator, unterkühltes Flüssigwasser und Eis voraus; warme Bodenluft schließt Hagel nicht aus. Diese fachliche Richtung ist belegt, unsere Schwellen und Größenklassen sind zu kalibrierende Modellparameter. [S9]

Gewitterzellen entstehen aus länger anhaltender Instabilität und Feuchte, besitzen eine stabile ID und durchlaufen Wachstum, Reife und Auflösung. Eine Zelle besitzt **kein zusätzliches Wasser**: Sie beeinflusst die Übertragungsraten der zugeordneten Säulen. Mehrere überlappende Zellen greifen gemeinsam auf deren begrenzte Bestände zu. Bei ausgeschöpftem 32-Zellen-Budget werden Spawn-Kandidaten nach fester ID-/Prioritätsregel zurückgestellt; es gibt dabei keine reservierte Masse, die verloren gehen könnte.

Ein dimensionsloser Entladungsindikator wächst mit gemischter Phase und Aufwind, verliert langsam Wert und fällt nach einem Blitz. Ein aus Zell-ID und Ereignisnummer erzeugter Schwellenwert bestimmt den nächsten Flash. Wolkeninterne und Bodenentladungen sind getrennte Ereignistypen. Verhältnis, Mindestabstand und Intensitätsgrenzen werden als Profilparameter festgelegt, nicht als universelle Naturkonstanten ausgegeben.

Die Böenfront ist ein mit der Zelle verknüpfter, wandernder Ring oder elliptischer Saum mit endlicher Dauer. Ein kohärentes, an Weltposition und Tick gebundenes Rauschfeld ergänzt den Grundwind. Bäume in benachbarten Bereichen reagieren dadurch auf dieselbe Böe. Zufälliges Wackeln pro Baum und pro Renderbild wäre dafür ungeeignet.

### 3.5 Ablauf im vorhandenen 60-Hz-Worker

Der Wetterjob arbeitet mit unveränderlichem Lesepuffer und einem Schreibpuffer. Die Rechnung eines Wetterintervalls darf über die nächsten 60 Simulationsticks verteilt werden; sie wird nur vollständig veröffentlicht. Die daraus entstehende feste Latenz von ungefähr einer Simulationssekunde ist für Wolken und langsame Feuchteprozesse akzeptiert. Neue Ereignis- und Ankunftsticks beziehen diese Latenz ein und liegen niemals vor ihrem Veröffentlichungstick. Blitzzeitpunkte und bereits veröffentlichte Böen werden auf exakten 60-Hz-Ticks ausgewertet.

Der atomare Makro-Commit umfasst Atmosphärenwerte, thermische Restwerte, Gewitterzustände, Ereigniszähler und die zugehörigen Wasserbuchungen. Er übernimmt genau die beim Jobstart festgehaltenen Eingangs-Transfer-IDs; später eingegangene Verdunstung bleibt für den nächsten Job reserviert. Ausgehender Niederschlag wird gleichzeitig mit dem Zustand veröffentlicht, aus dem seine Masse entfernt wurde. Zusätzliche Arbeitskopien der Metadaten und Gewitter gehören zur ausgewiesenen Arbeitsreserve, nicht zum bereits veröffentlichten Zustand.

```text
je Simulationstick:
    geordnete Weltbefehle übernehmen
    bestätigte Terrainänderungen markieren Oberflächen-/Baumdaten als ungültig

    wenn Wetterintervall beginnt:
        fertigen Wetterpuffer atomar veröffentlichen
        ausgehende Wassertransfers mit eindeutigen IDs veröffentlichen
        Eingabe- und Transferpuffer für den nächsten Job festhalten

    feste Anzahl Wetteroperationen in kanonischer Reihenfolge ausführen
    fällige veröffentlichte Wetterereignisse übernehmen
    fällige Niederschlagsmengen auf bekannte Empfangsflächen verteilen
    feste Oberflächenpartition aktualisieren
    zugelassene Verdunstung sofort vom aktuellen Besitzer reservieren
    reservierte Menge in das Atmosphäre-Eingangskonto buchen

    feste Baumgruppe prüfen, Windlast und Schadensereignisse bestimmen
    Weltänderungen und Rapier-Schritt über denselben Kernweg ausführen
    geänderte Blöcke und Wetterprojektion für die Darstellung publizieren
```

**Wichtig:** Ein Wetterjob darf nicht nachträglich Wasser aus einem alten Oberflächensnapshot abbuchen, das inzwischen abgeflossen ist. Der aktuelle Besitzer reserviert die tatsächlich verfügbare Menge bei der Übergabe; das Reservierungskonto zählt bis zur Übernahme als eigener Bestand. Quellen- und Zielbuchung sind eine Transaktion. Jeder Transfer wird anhand seiner ID höchstens einmal angenommen.

Die zeitliche Reihenfolge innerhalb eines Ticks wird festgeschrieben, beispielsweise zuerst Eingaben und Topologie, dann Niederschlagsankunft, dann Oberfläche und Baumlast, anschließend Physik. Ein beim Ankunftstick bereits zerstörtes Dach fängt keinen neuen Regen mehr. Die Wettergeometrie wird nicht aus dem zuletzt dargestellten Bild gelesen.

## 4. Wirkung auf Gelände, Wasser und Vegetation

### 4.1 Gemeinsame Wasserbilanz

Die verbindliche Invariante lautet:

```text
Anfangsbestand + externe Importe − externe Exporte
  = Atmosphäre
  + reservierte Verdunstung und fallender Niederschlag
  + Film-, Boden- und Kronenwasser
  + Schnee- und Hagelwasseräquivalent
  + Wasser im Fluid-System
  + gespeicherte, vorübergehend nicht aktive Bestände
```

Ein Lesepuffer und seine Arbeitskopie sind **nicht zwei Besitzer**. Gerenderte Tropfen, Schneeflocken, Spritzer und Hagelkörner erscheinen ebenfalls nicht als zusätzliche Bestände. Wird das Meer als äußere Randbedingung behandelt, werden Verdunstung daraus und Regen hinein auf Import-/Exportkonten geführt. Das ist eine prüfbare Bilanz des modellierten Ausschnitts, kein Anspruch auf einen endlichen planetaren Wasserkreislauf.

**[Berechnung]** Ein 0,125-m-Voxel enthält voll gefüllt `1,953125 Liter` beziehungsweise `1.953.125 mg` Wasser. Bei einem Darstellungswert von 0 bis 255 entspricht eine Stufe rund `0,4902 mm` Wasserhöhe. Schwacher Regen von `1 mm/h` liefert auf einem 0,5 × 0,5-m-Patch nur `69,444 mg/s`; bei `0,01 mm/h` sind es `0,69444 mg/s`. Rundet man jeden Schritt auf einen 8-Bit-Füllstand oder ganze Milligramm ohne Rest, kann schwacher Regen vollständig verloren gehen.

Deshalb bleiben genaue Mengen und Prozessreste autoritativ. Füllstand, Schneehöhe und sichtbare Feuchte sind Projektionen. Ganzzahlige Produkte verwenden ausreichend breite Zwischenwerte, bei Bedarf `u128`; Rundungsreste werden deterministisch verteilt oder fortgeschrieben. Dabei sind drei Dinge zu unterscheiden: Wasserbestände zählen zur Massensumme, Raten-/Divisionsreste beschreiben noch nicht gebuchte Transfers, und Energiereste gehören zur Wärmebilanz. Bei einem aufgeschobenen Transfer liegt das Wasser weiterhin beim Spender; ein Ratenrest darf es nicht ein zweites Mal zählen. Diese Regel muss auch an die Wasserimplementierung der Phase 4 anschließen. Ein bloßer 8-Bit-Füllstand ohne Restkonto wäre für kontinuierlichen Niederschlag unzureichend.

### 4.2 Nässe, Pfützen und zerstörte Dächer

Jede empfangende Oberfläche besitzt Filmkapazität, Infiltrationsrate, Verdunstungsparameter und eine Verbindung zum Abfluss. Regen füllt zuerst den tatsächlich vorhandenen Film; Materialaufnahme wird als Transfer in Bodenwasser gebucht. Überschüsse gehen in die nächstliegenden Wasserzellen oder ein vorgeschaltetes kleines Senkenreservoir. Sobald Wasser räumlich fließt, besitzt es der Wasserlöser, nicht zusätzlich das Wettersystem.

Eine Pfütze ist somit ein kleiner realer Wasserbestand über einer Senke. Ihre sichtbare Form kann unterhalb einer Voxelstufe als flache Wasserfläche dargestellt werden. Neu gesprengte Löcher verändern Höhe und Abflussverbindungen; der nächste Transfer fließt in die neue Geometrie. Versiegelter Stein erzeugt mehr Abfluss, durchlässiger Boden nimmt zunächst mehr Wasser auf. Die konkreten Materialwerte werden als Hestia-Daten kalibriert.

Die 0,5-m-Patches dürfen Terrassen, Dächer und Höhlen nicht zu einer einzigen Höhenkarte glätten. Für die 16 feinen Säulen eines Patches werden disjunkte Empfangsmasken geführt. Bei unterschiedlicher Höhe, Material oder Eigentümerschaft entstehen mehrere Datensätze. Eine Säule erhält Niederschlag nur am ersten getroffenen Hindernis; durch ein 0,125-m-Loch gelangt der entsprechende Flächenanteil weiter nach unten. Verdeckte, bereits nasse Flächen behalten ihren Bestand.

Nach Zerstörung werden nur betroffene Spalten und ihre Abflussnachbarn neu ermittelt. Fehlende Geometrie erzeugt `Unknown`; die Menge bleibt im Übergabekonto, statt zu verschwinden. Wird eine nasse Platte zum Starrkörper, wird ihr Oberflächenbestand auf dessen lokale Flächen übertragen oder als explizites Abtropfen freigegeben. Besitzerwechsel löschen kein Wasser.

Laubkronen dürfen dabei nicht wie dichte Dächer behandelt werden. Ein Kronenaggregat erhält einen Durchlassgrad und einen begrenzten Interzeptionsspeicher; dessen Wasserbestand ist im Budget der Baumübersicht vorzusehen. Der durchgelassene Anteil sowie späteres Abtropfen gehen an tieferliegende Empfänger. Für diese porösen Empfänger ersetzt eine geordnete, mengenbegrenzte Kette die Regel des ersten undurchlässigen Hindernisses. Das vermeidet sowohl einen dauerhaft trockenen Waldboden als auch einen Oberflächendatensatz für jedes Blatt. Abgetrennte Kronenteile übernehmen ihren Anteil des Wassers; dieser zählt danach nur beim neuen Besitzer.

**Grenze der ersten Stufe:** Die Empfangsmasken lösen senkrechten Niederschlag. Windgetriebener Regen auf Wände und unter Überhänge benötigt zusätzliche gerichtete Abfragen. Anfangs kann er rein optisch bleiben, solange dadurch kein zweites Wasser entsteht. Für spätere genaue Benetzung empfiehlt sich ein begrenzter Satz windgerichteter Empfangsabfragen auf exponierten Flächen, mit derselben Mengenverteilung.

### 4.3 Schneedecke, Verdichtung und Schmelze

Gespeichert werden Wasseräquivalent, Temperatur und Dichte. Die sichtbare Höhe folgt aus:

\[
h_\text{Schnee}=\frac{m_\text{Schnee}}{\rho_\text{Schnee}\,A}.
\]

**[Berechnung]** Zehn Millimeter Wasseräquivalent sind bei einer angenommenen Schneedichte von `100 kg/m³` zehn Zentimeter Schnee. Eine Verdichtung auf `200 kg/m³` halbiert dessen Höhe, ohne Masse zu entfernen. Diese Beispielwerte erläutern die Rechnung und legen noch keine Materialkurve fest.

Die Oberflächentemperatur nähert sich mit einer materialabhängigen Zeitkonstante der Lufttemperatur an und erhält einen vereinfachten Beitrag aus Sonneneinstrahlung, Wolkenschatten und Kontakt zum Untergrund. Kalter Schnee wird zuerst bis zum Phasenübergang erwärmt. Erst der verbleibende Wärmebeitrag darf Masse schmelzen; das Wasser geht in Film oder Fluid-System. Wiedergefrieren ist die umgekehrte Umbuchung mit entsprechender Wärmeabgabe. Latente Wärme und ihre Restwerte werden mitgeführt. Ein behaupteter exakt geschlossener Energiehaushalt wäre trotzdem unzutreffend, weil Strahlung und Wärmeankopplung hier vorgegeben sind.

Eine vereinfachte Energieform für einen Patch lautet:

\[
\Delta m_\text{melt,mg}=\min\!\left(m_\text{snow,mg},10^6\frac{\max(0,Q_\text{verfügbar})\Delta t}{L_f}\right).
\]

`Q_verfügbar` ist die nach der Erwärmung verbleibende Wärmeleistung in Watt, `L_f` die Schmelzwärme in Joule pro Kilogramm und `10^6` die Umrechnung von Kilogramm in Milligramm. Ein Modellschritt muss entsprechend auf Erwärmung und Phasenwechsel aufgeteilt werden. Festgefrorener Film geht in `surface_ice_swe_mg`; die Dichte wird mit der Eisdichte aus der versionierten Wassertabelle neu bestimmt. Schnee und festgefrorener Film bilden anfangs einen gemeinsamen festen Oberflächenbestand mit effektiver Dichte, keine aufgelöste Schichtenfolge. Die Patchtemperatur repräsentiert diesen vereinfachten gemeinsamen thermischen Zustand.

Schneeverlagerung an steilen Kanten erfolgt als Masseübertrag auf benachbarte oder tieferliegende Empfangsflächen. Fällt die tragende Fläche weg, wird Schnee abgelagert oder als fallendes Mengenpaket weitergeführt; er bleibt nicht schwebend am alten Weltpunkt.

Sehr dünner Schnee verändert zunächst Material und Oberflächenhöhe. Ab einer definierten Dicke entstehen lokale Schneeoberflächen oder Füllstände. Vollständiges Neuvernetzen aller verschneiten 16³-Blöcke pro Sekunde wäre zu teuer; Änderungen werden erst bei geometrisch relevanten Schwellen veröffentlicht. Materiallast und Wasserbestand kennen die genaue Menge auch zwischen diesen Schwellen.

### 4.4 Hagelschlag ohne Tausende Starrkörper

Hagel besitzt einen Wasseräquivalentfluss und wenige repräsentative Größenklassen. Die geschätzte Auftreffenergie einer Klasse folgt aus Masse und Fallgeschwindigkeit, `E = ½ m v²`. Pro Oberflächenbereich wird ein Energie-/Impulsbudget gesammelt; wenige deterministisch gewählte Kontaktstellen erhalten daraus Materialschäden. Summe der verteilten Energie und Masse darf das Paketbudget nicht überschreiten.

Kleine Körner bleiben sichtbare GPU-Partikel. Ihr Aufprall kann Blätter oder dünne Bauteile beschädigen, sofern deren Materialgrenzen das zulassen. Ein makroskopischer Voxelbruch pro Hagelkorn würde sowohl das 0,125-m-Raster als auch das Physikbudget überfordern. Liegenbleibender Hagel geht in einen Oberflächenbestand und schmilzt später in echtes Wasser.

### 4.5 Windlast und Bruchgrenzen von Bäumen

Vorlagen erhalten einen kleinen Traggraphen: Stamm, Hauptäste, Kronenaggregate und Wurzelverankerung. Feine Zweige und Blätter folgen einer Darstellungsanimation. Pro tragendem Abschnitt werden projizierte Fläche, Druckpunkt, Masse, Querschnitt und zulässige Belastung gespeichert. Nach einem Schnitt wird die Querschnittsgeometrie lokal neu bestimmt. Änderungen der Verbindung, Masse, Schwerpunktlage, Windangriffsfläche und kumulierten Last werden entlang des betroffenen Tragpfads bis zur Wurzel fortgeschrieben.

Die Grundlage der Widerstandskraft ist belegt; NASA gibt die Abhängigkeit von Luftdichte, Widerstandsbeiwert, Fläche und Geschwindigkeitsquadrat an. Für Hestia wird sie auf die relative Luftgeschwindigkeit angewendet: [S10]

\[
\mathbf F_D=\tfrac12\rho_\text{Luft}C_D A_\text{eff}
|\mathbf u-\mathbf v|\,(\mathbf u-\mathbf v),
\qquad
\mathbf M=\sum_i(\mathbf r_i\times\mathbf F_i).
\]

`A_eff` berücksichtigt Kronenporosität, Ausrichtung und einen gecachten Schutzfaktor. Dessen genaue Berechnung bleibt eine Näherung: einige Richtungsproben gegen Gelände und große Hindernisse, erneuert bei Windsektor- oder Geometriewechsel. Schnee- und Eislasten addieren Gewicht und können Windangriffsfläche verändern.

Für einen runden Vergleichsquerschnitt gilt als eigene vereinfachte Bruchprüfung:

\[
M_\text{krit}=\sigma_\text{zul}\frac{\pi r^3}{4}.
\]

Bei zerstörten Voxeln wird statt des unveränderten Radius ein aus dem tatsächlich verbleibenden Querschnitt bestimmtes Widerstandsmoment verwendet. Ein zweites Kriterium behandelt Wurzelkippen, mit einer materialabhängigen Verringerung der Verankerung bei nassem Boden. Zwei bis drei aufeinanderfolgende 10-Hz-Überschreitungen und Hysterese verhindern Flattern; eine starke Überlast darf sofort auslösen. Diese Zeitregeln sind kalibrierbare Modellannahmen, keine Holzprüfung.

**[Berechnung, nur Demonstration]** Bei `ρ = 1,2 kg/m³`, `Cd = 0,7`, `A = 30 m²` und `v = 25 m/s` beträgt die Kraft `7.875 N`; mit acht Metern Hebel entstehen `63.000 Nm`. Mit angenommener zulässiger Biegespannung `20 MPa` trägt ein Radius von `0,2 m` nach obiger Formel etwa `125.664 Nm`, ein auf `0,1 m` geschwächter Querschnitt nur noch `15.708 Nm`. Diese Beispielparameter sind keine validierten Werte für eure Baumarten. Insbesondere darf Hestias Luftdichte nicht ungeprüft auf den Beispielwert gesetzt werden.

Das vorhandene `Material.strength_n` ist eine Kraftschwelle. Es darf nicht still als Spannung in Pascal oder als Biegemoment in Newtonmetern umgedeutet werden. Der neue Traggraph benötigt getrennte Felder für Querschnitt, Biegefestigkeit und Verankerungsmoment. Bruch erzeugt anschließend eine gezielte Weltänderung am tragenden Abschnitt; abgetrennte große Teile verwenden den bestehenden Starrkörperpfad und das Materialbruchmuster. [Z1] (`material.rs`, `impact.rs`)

Intakte Bäume werden keine Ansammlung von Rapier-Körpern. Für kleine, massetragende Äste braucht Hestia außerdem eine dauerhafte Ablagerung oder ein Restmaterialkonto. Ihre Umwandlung in rein visuelle Partikel wäre dieselbe Masselücke, die beim Schutt bereits als Problem benannt ist.

In der ersten Stufe bleibt die tragende Stammgeometrie bis zum Bruch im Voxelraster. Kleine Blatt- und Zweigbewegungen dürfen rein visuell sein. Große sichtbare Stammbiegungen würden passende Kollisionen und Schatten benötigen und sind mit einem unveränderten Kollisionsraster nicht physikalisch deckungsgleich. Bereits abgetrennte aktive Teile können einen aggregierten Luftwiderstand erhalten; dafür wird kein zusätzlicher Körper erzeugt. Ein Windwechsel darf nicht ungeprüft alle ruhenden Trümmer der Szene aufwecken.

### 4.6 Auswahl und Wirkung von Blitzeinschlägen

Der National Weather Service nennt Höhe, Spitzenform und Isolation als wichtige Einflussgrößen; Metall ist kein pauschaler Blitzmagnet. Daraus folgt eine brauchbare Auswahlheuristik, aber kein elektrostatischer Feldlöser. [S11]

1. Eine Gewitterzelle erzeugt ein zeitlich und räumlich festgelegtes Entladungsereignis.
2. Für eine Bodenentladung werden im begrenzten Fußabdruck beispielsweise höchstens 128 Kandidaten aus einem räumlichen Index gesammelt: Baumkronen, Masten, Dachkanten, Felsspitzen und zusätzliche Bodensamples. Bereits diese Vorauswahl ist deterministisch: Indexzellen und Kandidaten werden nach festem räumlichem Schlüssel und stabiler ID besucht und erst danach begrenzt. Eine beliebige Indexreihenfolge mit anschließender Sortierung der ersten 128 Treffer genügt nicht.
3. Ein ganzzahliges Gewicht verbindet lokale Prominenz, freie Exposition, Spitzenform und Abstand zum Entladungskern. Ein positiver Grundwert für freie Bodensamples verhindert die falsche Regel „immer der höchste Baum“.
4. Auswahl und Gleichstände hängen von `world_seed`, Zell-ID, Ereignisnummer und stabiler Kandidaten-ID ab. Kandidaten werden vor der Auswahl kanonisch sortiert.
5. Der tatsächliche Treffpunkt wird gegen die aktuelle Geometrie geprüft. Ist das Ziel inzwischen zerstört, gilt eine festgelegte Ersatzregel im selben Bereich; die Entscheidung wird protokolliert.
6. Der Treffer erzeugt ein verbindliches `LightningStrike` mit Ziel, Tick und begrenztem Wärme-/Schadensbudget. Licht, sichtbarer Kanal und zeitversetzter Donner lesen dieses Ereignis.

Ein Blitz wird nicht einfach in eine beliebige Kugelgranate umbenannt. Für Holz passt zunächst eine längliche Schadenszone entlang der Stammrichtung, die das bestehende Bruchmuster löst. Wärme, Materialleitung und eventuelle lokale Abplatzung können die Wirkung unterscheiden; eine vollständige Stromausbreitung oder Brandsimulation ist nicht Teil dieser ersten Stufe. Werte für mechanische und thermische Energie sind explizite Szenenparameter und werden nicht aus dem dimensionslosen Entladungsindikator als reale Blitzenergie ausgegeben.

Mehrere Nachentladungen eines Flashes können denselben Kanal verwenden. Eine sichtbare Blitzlinie darf keine zusätzliche Zerstörung auslösen. Ereignisse außerhalb des genauen Wirkungsbereichs bleiben entfernte Darstellung gemäß der nachfolgend festgelegten Fernbereichsregel.

## 5. Wiederholbarkeit, Nachladen und Überlast

### 5.1 Was der deterministische Vertrag enthalten muss

**Gleicher Seed allein reicht nicht.** Ein Replay benötigt Seed, Modell- und Materialversion, Tabellenhash, Startzustand, geordnete Weltbefehle, Aktivierungsereignisse und die gleiche Simulationszeitfolge. Zufallswerte werden nach Domänen getrennt erzeugt, beispielsweise für Zellbildung, Böen, Blitze, Einschlagwahl und reine Darstellung. Ein zusätzlicher sichtbarer Regentropfen darf den nächsten Blitzeinschlag nicht verschieben.

Für den Wetterkern empfehle ich Ganzzahlbestände, festgelegte Festkommarundung, kanonische Zellen-/Flussreihenfolgen und vorab gespeicherte Tabellen. Der bestehende Threefry-Ansatz ist dafür anschlussfähig. Eine Rust-Neufassung des analytischen Antriebs darf nicht ungeprüft dieselben Float-Ergebnisse wie JavaScript versprechen; entweder wird auch dieser Antrieb deterministisch definiert oder sein quantisierter Ausgabezeitverlauf ist Teil des Replays.

Es sind drei Prüfniveaus zu unterscheiden:

- **Wetterzustand und Mengen:** Ziel ist bitgleiche Wiederholung bei identischem Zustand und denselben Eingaben, auch zwischen WASM und nativ.
- **Weltänderungsereignisse:** Identische Treffer- und Bruchentscheidungen erfordern identische Geometrie sowie identische Freigabereihenfolge.
- **Rapier-Posen und Renderbilder:** Plattformübergreifende Bitgleichheit wird nicht ohne eigene Nachweise zugesagt; Bilder werden mit Toleranzen geprüft.

**[Codebefund im ZIP]** `World::step()` in `physics.rs`, ab Zeile 425, verwendet `now_ms()` für Deadlines und die Freigabe von Arbeit. Der 2.3b-Bericht dokumentiert außerdem schwankende Fragmentzahlen und nennt Zeitbudgetabhängigkeit als vermutete Ursache eines Teils dieser Schwankung. Ein deterministischer Wetterkern macht diese bestehende Strecke nicht automatisch deterministisch. [Z1]

**[Entwurf]** Entscheidungen mit Weltwirkung werden nach festen Arbeitskontingenten und logischen Ereignis-IDs abgearbeitet. Messzeit dient der Diagnose, nicht der Auswahl des Bruchresultats. Reicht die Hardware nicht, sinkt die Geschwindigkeit der simulierten Zeit nach der bestehenden Überlastpolitik. Alternativ können tatsächliche Freigabeticks im Ereignisprotokoll gespeichert werden; das ermöglicht die Wiederholung dieses aufgezeichneten Laufs, aber keinen allein aus Seed und Eingaben neu berechneten identischen Lauf.

### 5.2 Speicherung und Regionsgrenzen

Die erste Stufe rechnet eine feste Wetterregion mit offenen Rändern. Einströmende Wassermenge wird aus einem versionierten Außenprofil bestimmt und als Import gebucht, ausströmende als Export. Bei zwei aktiven Nachbarregionen gehört jede gemeinsame Fläche genau einem Flussbesitzer; eine Menge wird einmal von A nach B übertragen und nicht zusätzlich als äußerer Import verbucht.

Checkpoints enthalten Atmosphäre, Gewitterzustände, Böenphasen, Prozessreste, Oberflächenbestände, Traggraphzustände samt Kronenwasser, Transferkonten und Ereignisnummern. Am einfachsten werden sie an einer vollständigen Wettergrenze erzeugt. Soll mitten im Wetterjob gespeichert werden, müssen auch Arbeitsbuffer, Cursor und bereits ausgeführte Teiloperationen gespeichert werden.

Für die erste Stufe gilt eine konkrete Pausenregel: Eine Region wird an einer vollständigen Wettergrenze eingefroren. Bei Wiederaktivierung bleiben ihre Bestände und IDs erhalten; Geburtsticks, Ereignistermine und ausstehende Ankünfte werden um die dokumentierte Pausendauer verschoben. Restlaufzeiten bleiben damit gleich, alte Regenpakete werden nicht plötzlich sämtlich überfällig. Der großräumige Antrieb wird ab der aktuellen globalen Zeit abgetastet. Die Wettergeschichte der Abwesenheit wird ausdrücklich ausgelassen; Änderungen der Vorgaben werden mit den festgelegten begrenzten Anpassungsraten übernommen.

Ein gemeinsamer Fluss zwischen aktiven Nachbarn benötigt denselben globalen logischen Zeitschritt. Eine pausierte Region gilt bis zur Aktivierung als äußere Randbedingung, nicht als gleichzeitig erreichbarer Wasserbesitzer. Alternative für spätere genauere Simulation: Vor dem Austausch bis zur aktuellen Zeit nachrechnen, wofür die Randbedingungen der Abwesenheit gespeichert sein müssen. Das ist nicht konstant billig. Eine neue, noch nie simulierte Region erhält einen deterministischen Anfangszustand zur Aktivierungszeit; ihre zuvor sichtbare analytische Fernkulisse enthält keine simulierte Boden- oder Wassergeschichte.

### 5.3 Bewusste Regel für entfernte Weltwirkungen

Der ExecPlan beschränkt volle Physik, Wasser und Wetterwirkung auf den Simulationsbereich und beschreibt die weitere Welt als statisch. Diesen Umfang übernimmt die erste Stufe: Außerhalb des genauen Oberflächenbereichs gibt es keine individuellen neuen Pfützen, Schneeschichten oder Sturmschäden. Dort sichtbarer Niederschlag wird als äußerer Export bilanziert. Bereits existierende entladene Bestände bleiben gespeichert. [Z1] (ExecPlan, Architekturregel 6)

**Sichtbare Konsequenz:** Ein vorher nicht aktiver Ort kann beim Betreten unveränderten Boden besitzen, obwohl aus der Ferne Regen darüber sichtbar war. Das ist eine Grenze dieses Umfangs und muss bewusst akzeptiert werden. Soll jede entfernte Fläche Wettergeschichte erhalten, braucht Hestia zusätzlich einen groben persistenten Boden-/Schneespeicher mit Rekonstruktion beim Nachladen. Ein stündlicher Verlauf nach dem Prinzip von Vintage Story wäre dafür ein späterer Ausbau, keine kostenlose Eigenschaft des vorgeschlagenen Basiskerns. [S6]

Die Aktivierung wird von der Position des Simulationszentrums und der Simulationspolitik bestimmt, nicht vom Blickwinkel oder der Grafikeinstellung. Ein Aktivierungsjournal macht denselben Lauf reproduzierbar; es macht die Welt noch nicht unabhängig von beliebig unterschiedlichen Aktivierungsverläufen.

### 5.4 Begrenzte Arbeit statt unbeschränkter Sturmkaskade

Ein Wetterjob hat eine feste Maximalzahl Zellen und Unterteilungen. Variable Arbeit wie neue Oberflächen oder Brüche erhält feste Kontingente. Anfangs können beispielsweise höchstens vier neue schwere Wetterbruchaufträge pro Simulationssekunde zugelassen werden; zusätzliche Aufträge bleiben geordnet in der Warteschlange oder werden bei identischem Ziel deterministisch zusammengeführt. Das ist ein Ausgangsparameter, kein ermitteltes Optimum.

Kein halbfertiger Wetterpuffer wird publiziert. Falls ein Job selbst mit den festgelegten Grenzen nicht zum vorgesehenen Commit fertig ist, wird die simulierte Zeit angehalten oder verlangsamt; sie springt nicht unbemerkt weiter. Massen verbleiben beim bisherigen Besitzer. Warteschlangenalter und zurückgestellte Schäden müssen in der Diagnose sichtbar sein.

Alle neu entstehenden Bruchstücke teilen sich das vorhandene globale Physikbudget. Die im Nutzerkontext genannten ungefähr 270 bewegten Körper sind keine Freigabe für weitere 270 Wetterkörper. Der ZIP-Bericht nennt den Budgetbruch konkret bei 265 bis 274 bewegten Körpern; der Sprengplatz verwendet bereits eine operative Grenze von 150 wachen Körpern. Schon ein fallender großer Baum kann beim Aufschlag zahlreiche Folgefragmente erzeugen. [Z1] (Bericht 2.3b und `physics.rs`)

## 6. Darstellung passend zu den Zielbildern

Die beigefügten Bilder sind **Gestaltungsreferenzen**, keine Messung einer vorhandenen Runtime. Sichtbar sind große helle Wolkenmassen, klare Luft im Nahbereich, blauer Dunst in der Entfernung, harte Terrassenkanten und dichte, teils breite Baumkronen. Daraus leite ich folgende Umsetzung ab.

**Wolken:** Die Atmosphäre liefert Wasserpfad, Bedeckung, Basis und Obergrenze. Daraus entstehen wenige volumetrische Schichten und zusätzliche Gewittervolumen. Wiederholbare, weltgebundene Rauschdetails formen die Silhouette; die drei Simulationsschichten müssen dabei nicht als drei sichtbare Platten erscheinen. Die Detaildarstellung entscheidet weder Niederschlagsmenge noch Blitzzeitpunkt.

**Licht:** Eine gemeinsame grobe Wolkentransmission verändert direkte Sonne, Himmelsbeleuchtung und Wasserreflexion. Sonst könnte dunkler Starkregen unter einer unverändert hellen Mittagssonne liegen. Die vorhandenen voxelbasierten Sonnenschatten werden mit dem Wolkenschatten kombiniert. Eine kleine Transmissionskarte ist billiger als eine zusätzliche vollständige Wolkenverfolgung für jeden Voxelschattenstrahl. Diese Konsistenz folgt als Entwurfsprinzip aus der RDR2-Referenz; die konkrete Karte ist unser Vorschlag. [S4]

**Niederschlag:** Ein begrenzter kameranaher Partikelbereich erzeugt Regenstreifen, Flocken oder Hagelkörner. Entfernte Schauer erscheinen als Volumen oder Schleier. Partikeldichte, Fallrichtung und Bodenspritzer lesen denselben Niederschlagssnapshot. Keine CPU-Kollision und kein Rapier-Körper pro Tropfen. Gebäudeschutz kommt aus derselben Empfangsgeometrie wie die Weltwirkung.

**Oberflächen:** Nässe verändert materialabhängig Farbe und Rauheit. Echte kleine Wasserbestände erhalten Spiegelung und Wellenringe; ein Glanzparameter allein gilt nicht als Pfütze. Schnee bedeckt empfangende Flächen und verändert lokal ihre Höhe, während Felskanten und Voxelstruktur erkennbar bleiben. Breite Kronen reagieren mit langsamer Hauptbewegung, Blätter mit schnellerer kleiner Bewegung.

**Qualitätsstufen:** Die untere Stufe kann geschichtete Wolkenflächen und einfachen Höhennebel verwenden. Die mittlere Stufe beginnt beispielsweise bei 480 × 270 Wolkenpixeln für ein 1920 × 1080-Bild, 16 bis 24 Schritten und zeitlicher Wiederverwendung. Starke Wetterwechsel, Blitze, Kamerawechsel und neue Geometrie begrenzen oder verwerfen die Historie, damit keine alten Wolkenkanten oder Lichtspuren stehen bleiben. Die Qualitätsstufe verändert nur die Projektion, nicht Weltwasser oder Schäden.

**[Berechnung]** 480 × 270 × 24 ergeben bereits 3.110.400 Dichtesamples pro Bild. Zusätzliche Lichtproben können diese Arbeit vervielfachen. Deshalb sind Leerraumüberspringen, frühes Abbrechen und eine grobe Sonnen-Transmissionskarte im ersten Renderer wichtiger als sehr viele Strahlschritte. WebGPU kann diese Rechnungen ohne Hardware-Raytracing ausführen; damit ist ihre Laufzeit noch nicht belegt.

## 7. Kostenabschätzung

### 7.1 Speicher aus dem vorgeschlagenen Layout

**[Berechnung]** Es gilt `1 MiB = 1.048.576 Byte`. Die Tabellenwerte wurden mit Python nachgerechnet. Sie sind Nutzdaten beziehungsweise explizite Reserven und keine Messung des Browserheaps.

| CPU-/WASM-Daten | Rechnung | Speicher |
|---|---|---:|
| Atmosphärenpuffer ohne Randzellen | 64² × 3 × 32 B × 2 | 0,750 MiB |
| Atmosphärenpuffer einschließlich eines Zellrandes | 66² × 3 × 32 B × 2 | 0,798 MiB, ersetzt vorige Zeile |
| Säulenmetadaten | 64² × 64 B | 0,250 MiB |
| Flüsse, Atmosphärenreste und Arbeitsfelder | Reserve einschließlich veränderlicher Metadaten-/Gewitterkopien | 1,000 MiB |
| 32 Gewitterobjekte | Budget von jeweils 512 B | 0,016 MiB |
| Eine Oberflächenlage | 512² × 48 B | 12,000 MiB |
| Zusätzliche Oberflächensätze | Höchstens 131.072 × 48 B | 6,000 MiB |
| Vier 32-Bit-Prozessreste je Oberflächensatz | 393.216 × 16 B | 6,000 MiB |
| Oberflächenindex, schmutzige Bereiche, freie Slots | Geplante Reserve | 4,000 MiB |
| Baumübersicht und Tragabschnitte | 5.000 × 64 B + 512 × 16 × 48 B | 0,680 MiB |
| Transfer-/Ereigniswarteschlangen | Geplante Reserve | 1,000 MiB |
| **Summe dieses Nutzbudgets** | Randzellenpuffer nur einmal gezählt | **rund 31,74 MiB** |

Als anfängliche reservierte WASM-Kapazität sind dafür **40 bis 56 MiB** plausibel, einschließlich Verwaltungs- und Allokationsreserve. Das ist eine Budgetentscheidung. Die kleine Atmosphären-Arbeitsreserve setzt voraus, dass Richtungsflüsse gestreamt oder passweise verarbeitet werden und nicht alle denkbaren Zwischenfelder gleichzeitig existieren. Terrain, bestehende Physik, eigentlicher Wasserlöser, gespeicherte Weltregionen und Render-Meshes kommen hinzu.

Die Oberflächengrenze von 393.216 Datensätzen ist eine echte Kapazitätsgrenze. Bei sehr vielen gestapelten oder klein zerstörten Flächen werden zuerst identische Patches zusammengelegt. Reicht das nicht, werden neue Detailbereiche in kanonischer Reihenfolge zurückgestellt und ihre Mengen in einem gröberen verantworteten Reservoir gehalten. Gegebenenfalls muss der genaue Wirkungsbereich verkleinert werden. Mengen löschen oder unbekannte Dächer als offen behandeln ist keine zulässige Entlastung.

**Skalierung:** 512 × 512 m genauer Oberfläche benötigen bei unveränderter 0,5-m-Auflösung viermal so viele Datensätze, also allein 48 MiB für die erste Lage. Würde schon der 256 × 256-m-Bereich überall mit einzelnen 0,125-m-Oberflächen und 48 B pro Datensatz geführt, wären es **192 MiB**. Die Oberflächenaggregation ist daher wesentlich für den Entwurf.

| Zusätzliche GPU-Daten der mittleren Wetterstufe | Rechenansatz | Speicher |
|---|---|---:|
| Zwei Wolkenfarbpuffer | 480 × 270 × RGBA16F × 2 | 1,978 MiB |
| Zwei Wolkentiefenpuffer | 480 × 270 × R16F × 2 | 0,494 MiB |
| Wolken-Sonnentransmission | 512² × R16F | 0,500 MiB |
| Niederschlagspartikel | 65.536 × 32 B | 2,000 MiB |
| Eine Oberflächenprojektion | 512² × RGBA8 | 1,000 MiB |
| Wettertexturen, Rauschdaten und weitere Hilfspuffer | Geplante Reserve | 2 bis 6 MiB |
| **Zusätzliches Wetter-GPU-Budget** | Ohne vorhandene Bild-/Terrainpuffer | **rund 8 bis 12 MiB** |

Bei mehreren sichtbaren Oberflächenhöhen wird eine Atlas- oder Seitenzuordnung benötigt. Die einzelne Oberflächenprojektion in der Tabelle ist kein Beweis, dass alle Höhlen und Dächer in eine Textur passen.

### 7.2 Rechenarbeit und erwartbare Zeitbereiche

**Alle folgenden Millisekundenwerte sind [Schätzung], keine gemessenen Ergebnisse.** Sie beschreiben einen Startkorridor für einen optimierten Rust/WASM-Entwurf auf dem genannten Laptop. Häufigkeit meint Simulationszeit; bei Überlast läuft diese langsamer als die Echtzeit.

| Arbeit | Größenordnung | Geschätzte reine Rechenzeit je Aktualisierung | Über 60 Ticks gemittelt |
|---|---|---:|---:|
| Atmosphäre und einfache Mikrophysik | 12.288 Zustände, normal ein Transportunterschritt, 1 Hz | 0,5 bis 3 ms pro Wettersekunde | 0,008 bis 0,050 ms/Tick |
| Oberflächen ohne Neuaufbau der Topologie | Bis 262.144 gewöhnliche Patches, 1 Hz | 2 bis 12 ms pro Wettersekunde | 0,033 bis 0,200 ms/Tick |
| Baumlast | Bis 512 × 16 Abschnitte, 10 Hz | 0,2 bis 1,5 ms je Lastaktualisierung | 0,033 bis 0,250 ms/Tick |
| Gewitterlogik, grobe Baumprüfung, Transfers, Snapshotprojektion | Bis 32 Zellen, 5.000 einfache Baumchecks/s aus Caches, begrenzte Ereignisse | Stark von Buchungsformat abhängig | 0,020 bis 0,100 ms/Tick |
| **Normale laufende Wetterarbeit** | Ohne Wasserbewegung und neue Brüche | Nach Verteilung | **etwa 0,1 bis 0,6 ms/Tick** |

Dieser Korridor gilt für eine gewöhnliche Oberflächenlage und einen Transportunterschritt. Bei voller Kapazität von 393.216 Oberflächensätzen steigt allein deren proportionaler oberer Anteil von 0,20 auf 0,30 ms/Tick. Vier Transportunterschritte, sämtliche groben Baumchecks und Neuaufbau der Schutz-/Empfangsgeometrie gehören in einen eigenen maximalen Lastfall; der Normalbereich ist keine Garantie für diesen Fall.

Die reine Amortisierung genügt nicht: Ohne Aufteilung könnte die Oberflächenaktualisierung zwölf Millisekunden in einem einzigen Schritt belegen. Deshalb werden feste Teilmengen über die 60-Hz-Ticks verteilt. **Abnahmeziel:** zusätzliche Wetter-CPU-Zeit im Normalfall p95 höchstens 1 ms pro Tick, maximale Teiljobzeit separat berichten. Kosten neuer Geometrie und nachfolgender Zerstörung werden zusätzlich ausgewiesen.

Für die mittlere Darstellung ist zunächst ein **GPU-Zielkorridor** von etwa `0,8 bis 2,0 ms` auf der RTX PRO 500 und `1,5 bis 4,0 ms` auf der Arc Pro 140T anzusetzen. Dieser Korridor ist eine besonders unsichere Schätzung. Auflösung, Wolkenfüllgrad, Historienverwerfung, Transparenz und Speicherbandbreite können ihn deutlich überschreiten. Die niedrige Stufe muss deshalb ohne volumetrisches Raymarching funktionieren.

**Nicht in diesen Wetterzahlen enthalten:** Wasserabfluss, Meshing großer Schneemengen, neue Collider, Baumstürze, Folgeschäden, GPU-Stalls und bereits bestehendes Licht. CPU- und GPU-Zeiten werden nicht zu einer scheinbaren sicheren Gesamtbildzeit addiert. Sie müssen im gemeinsamen Szenario gemessen werden.

### 7.3 Der eigentliche Kostentreiber ist oft die Weltreaktion

**[Berechnung]** `20 mm/h` Regen über einem Quadratkilometer ergeben `20.000 m³/h` Wasser. Selbst auf 256 × 256 m sind es etwa `0,364 m³/s`. Eine korrekt arbeitende Wetterrechnung kann dadurch viele Wasserzellen aktivieren, obwohl ihre eigenen Atmosphärenkosten klein bleiben. Senkenbilanzen und gebündelte Transfers sind entscheidend; die Wassermenge darf nicht zur Einhaltung eines Budgets reduziert werden.

**[Belegte Projektmessung, nicht hier neu gemessen]** Der ZIP-Bericht nennt Licht-p95 bis etwa 3,04 ms auf RTX und 3,50 ms auf Arc in seinen Lastfällen sowie Physikspitzen bei Aufprall und Bruch. Diese Messungen rechtfertigen keinen pauschalen freien Rest von mehreren Millisekunden für jedes Wetter. Der neue gemeinsame Lastfall muss Regenabfluss, Wolken, Wind und vorhandene Zerstörung gleichzeitig enthalten. [Z1]

## 8. Verifikation mit Playwright und nativer Referenz

Der Browser bleibt die maßgebliche Zielumgebung. Dieselbe rustbasierte Wetterlogik läuft zusätzlich als native Referenz; Tests dürfen keinen separaten vereinfachten JavaScript-Producer einsetzen. Eine Teststeuerung wird ausdrücklich freigeschaltet und erscheint nicht im normalen Produktpfad.

| Fall | Konkrete Prüfung |
|---|---|
| Geschlossene Wasserbilanz | Geschlossene Ränder, definierter Anfangsbestand, Regen/Verdunstung/Gefrieren/Schmelze; Differenz exakt null für gebuchte Milligrammbestände einschließlich Transferkonten; Raten- und Energiereste separat prüfen |
| Schwacher Regen | 0,01 mm/h über lange Simulationszeit; die aufsummierte Menge entspricht dem Soll und verschwindet nicht durch Rundung |
| Regen auf Dach mit neuem Loch | Genau ein Empfänger pro feiner Säule; nach dem Zerstörungs-Commit fällt der freigegebene Flächenanteil nach unten |
| Nasse bewegte Platte | Wasser bleibt beim neuen Körper oder erscheint als gebuchtes Abtropfen; keine Verdopplung beim Rückführen ins Raster |
| Schneedecke und Schmelze | Dichteänderung verändert Höhe, nicht Wasseräquivalent; vollständige Schmelze liefert exakt dieselbe Masse an den Wasserbesitzer |
| Hagel | Repräsentative Schäden und Partikel ändern den bilanzierten Hagelbestand nicht zusätzlich |
| Sturm | Gleiche Böe trifft benachbarte Bäume; geschwächter Querschnitt bricht früher, Folgefragmente beachten das gemeinsame Limit |
| Blitz | Gleicher Zustand erzeugt gleiche Ereignis-ID und Ziel-ID; Auswahl verändert sich nicht durch Bildrate oder Partikelqualität |
| Speichern/Laden | Save kurz vor Regenankunft oder Blitz; Restore führt jeden Transfer und jede Weltänderung genau einmal aus |
| Wetterregionen und Streaming | Fluss über gemeinsame Grenze wird einmal gebucht; Entladen verliert keinen Bestand; Wiederholen desselben Aktivierungsjournals liefert denselben Hash |
| Unterschiedliche Bildraten | 20, 60 und 144 Bilder/s, gleiche Anzahl Simulationsticks und gleiche Befehle; Wetter- und Bilanzhash identisch |
| Überlast und unbekannte Geometrie | Einfügen von Bruchlast, Backlog und ausstehenden Oberflächen; keine halbfertigen Commits, keine verlorenen Mengen, Wartezeiten ausgewiesen |

Wetterhashes werden aus autoritativen Zuständen und Modellversionen gebildet, nicht aus GPU-Partikelpositionen oder Bildpixeln. Für deterministische Referenztests werden feste Arbeitskontingente verwendet. Messungen der Render- und Arbeitszeit bleiben zusätzliche Telemetrie.

Auf dem Laptop sind RTX und Arc getrennt zu messen, im sichtbaren Chrome, mit Aufwärmphase und wiederholten gleichartigen Läufen. Zu berichten sind p50/p95/Maximum der Wetterjobs, Gesamtphysikzeit, GPU-Wetterzeit, Wasseraktivität, neue Körper, Queuealter und simulierter Zeitfaktor. Ein bestandenes Regenvideo ohne Bilanzprüfung reicht ebenso wenig wie ein korrekter Hash ohne sichtbare Browserintegration.

## 9. Risiken, offene Entscheidungen und Reihenfolge

### 9.1 Priorisierte Risiken

| Priorität | Risiko | Konsequenz / Gegenmaßnahme |
|---|---|---|
| Sehr hoch | Zeitbudgetabhängige Bruchfreigabe im heutigen V2-Kern | Seedgleiches Wetter garantiert keine identischen Sturmschäden; feste Arbeitskontingente oder aufgezeichnete Freigabeticks erforderlich |
| Sehr hoch | Mehrere Besitzer derselben Wassermenge | Reservierungen, Regenpakete, Fluid-Zellen und Oberflächen brauchen transaktionale Transfers und genau eine Bilanz |
| Sehr hoch | Sturm erzeugt viele Folgefragmente | Intakte Bäume aggregiert halten, seltene Brüche zulassen, gemeinsames Körperlimit und dauerhaften Restmaterialpfad verwenden |
| Hoch | 0,5-m-Oberflächen glätten Dächer, Höhlen und kleine Löcher | Mehrere Empfangsflächen und feine Masken; Kapazitätsgrenzen ehrlich behandeln |
| Hoch | Schnee/Nässe außerhalb des Wirkungsbereichs werden erwartet | Statische Fernbereichsregel ausdrücklich entscheiden oder zusätzlichen persistenten Bodenzustand finanzieren |
| Hoch | Ungeprüfte Hestia-Atmosphärenparameter | Referenzdruck, Zusammensetzung, Schwere, Wärmeparameter, Taglänge und Wolkenhöhen konsistent festlegen |
| Hoch | Erstes Wetterbild sieht billig aus, gute Stufe überlastet die Arc | Rendering getrennt profilieren; niedrige Stufe ohne Volumenverfolgung anbieten |
| Mittel | Sättigung und latente Wärme schwingen an Schwellen | Feste kleine Iteration, Energie-/Mengenreste, Hysterese und definierte Unterteilung |
| Mittel | Geänderte LUTs oder Materialdaten zerstören Replay-Kompatibilität | Versionieren, alte Zustände migrieren oder alte Modellversion zur Wiederholung mitführen |
| Mittel | Wassermengen stimmen, meteorologische Formen wirken falsch | Drei-Schichten-Grenze anerkennen; Aufwind-, Schicht- und Wolkenparameter gegen feste visuelle Szenarien kalibrieren |

### 9.2 Noch zu entscheiden

1. Soll der entfernte Boden gemäß ExecPlan statisch bleiben oder überall Wettergeschichte erhalten? Der vorliegende Startentwurf verwendet die erste Regel.
2. Ist Wiederholung desselben aufgezeichneten Laufs ausreichend, oder müssen gleiche Eingaben auf verschiedener Hardware dieselben Weltbrüche erzeugen? Für den Wetterzustand wird letzteres angestrebt, für den heutigen gesamten Physikkern ist es noch offen.
3. Welche physikalischen Planetendaten gelten für Hestia? Die Küstenfixture reicht dafür nicht aus.
4. Wie viel Wirkungsradius und wie viele gleichzeitig belastete Bäume trägt die Zielhardware zusammen mit Wasser und Zerstörung? 256 × 256 m und 512 detaillierte Bäume sind Messstartwerte.
5. Wie wird massetragender kleiner Holzbruch dauerhaft abgelegt? Ohne diese Entscheidung bleiben Sturmschäden trotz korrekter Wetterbilanz materialseitig unvollständig.
6. Welche Wolkenqualität muss die Arc mindestens erreichen? Dafür gibt es noch keinen Wetterbenchmark.

### 9.3 Empfohlene Umsetzungsschritte

**Erstens:** Planetendaten, Wasserbesitzer, Tickumrechnung und Determinismusvertrag festlegen. Den neuen Wettervertrag versionieren und die heutige analytische Abfrage als klar abgegrenzten Antrieb anbinden.

**Zweitens:** Atmosphäre mit Dampf, Flüssigkeit und Eis, konservative Transfers, reservierte Verdunstung und echten Regen bauen. Erst geschlossene Bilanz und Dachloch prüfen, dann Wasserabfluss anbinden.

**Drittens:** Oberflächentemperatur, Schnee, Schmelze und wiederholbares Speichern ergänzen. Dabei Oberflächenkapazität und Neuaufbau nach Zerstörung messen.

**Viertens:** Traggraphen, gemeinsames Windfeld und begrenzte Bruchaufträge ergänzen. Zuerst wenige beschädigte Bäume, dann der dichte Wald unter gleichzeitiger Physiklast.

**Fünftens:** Gewitterlebenszyklus, Hagel, Blitzauswahl und Ereignisbindung ergänzen. Schaden, Licht und Donner müssen dasselbe Ereignis konsumieren.

**Sechstens:** Die mittlere Wolken- und Niederschlagsdarstellung aufsetzen und den gemeinsamen Lastfall auf beiden Grafikkarten messen. Erst danach einen größeren Wirkungsbereich, entfernte Wettergeschichte oder ein lokales dreidimensionales Wolkenexperiment erwägen.

## 10. Quellenliste

### Repository, unveränderlich gepinnt

Alle C-Quellen beziehen sich auf den oben genannten Branch-HEAD. Angaben zu vorhandenen Tests bezeichnen gelesenen Testcode, keine hier neu ausgeführten Testläufe.

- **[C0]** [Repository-Commit und vollständiges Wettermodellverzeichnis](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model).
- **[C1]** [weather.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/weather.ts), insbesondere Zeilen 15, 27, 37 und 47.
- **[C2]** [climate.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/climate.ts), insbesondere Zeilen 19, 28, 33, 59 und 62.
- **[C3]** [synoptic.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/synoptic.ts), insbesondere Zeilen 6, 18 und 42.
- **[C4]** [authoredCoast.json](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/authoredCoast.json), Atmosphärenprofil und synthetische Klimaparameter.
- **[C5]** [contracts.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/contracts.ts), insbesondere Zeile 122 und der diagnostische ReadView ab Zeile 175; [contractsTypes.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/contractsTypes.ts).
- **[C6]** [hvpWeather.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/hvpWeather.ts), Wolkenmaske, Projektion, Exposition und Abfragepipeline.
- **[C7]** [planetaryMacro.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/world-generation/planetaryMacro.ts); [macroProfile.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/macroProfile.ts).
- **[C8]** [numerics.mjs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/numerics.mjs); [canonical.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/celestial/canonical.ts).
- **[C9]** [hvpBootstrap.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hvp/hvpBootstrap.ts#L3266); [visualEffects.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hestia-prototype/presentation/visualEffects.ts); [framePasses.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hestia-prototype/presentation/framePasses.ts).
- **[C10]** [persistence/time.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/persistence/time.ts); [physics/tick.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hestia-prototype/physics/tick.ts).
- **[C11]** [weather-hvp-read-view.test.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/tests/unit/weather-hvp-read-view.test.ts); [hvpFramePasses.test.ts](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/tests/unit/hvpFramePasses.test.ts).

### Aktueller Kern aus der beigefügten ZIP

- **[Z1]** [Hestia-Engine-V2-Gesamtexport-bis-Paket-2.3b-unter-30-MB(9).zip](https://chatgpt.com/library?file_id=libfile_fde3_f-3f3e6fa43d648191ae3f644311748dc8_85d48a295cd48191910a57a5794afbfb&account_id=personal), Identität und Prüfsumme am Anfang dieses Berichts. Gelesene relevante Dateien: `docs/hestia/engine-v2/ExecPlan.md`, `Phase-2.md`, `phase-2/2.3b/BERICHT.md`, `engine/hestia-core/src/lib.rs`, `physics.rs`, `material.rs`, `impact.rs` und `wasm.rs`. Zeitbudgetabhängige Freigabe insbesondere `physics.rs`, `World::step`, ab Zeile 425; geplantes Wetter in ExecPlan, Phase 5, ab Zeile 237. Der Berichts-Messcommit `08c57483` und der Exportcommit sind ausdrücklich unterschiedliche Kennungen.

### Veröffentlichungen und Entwicklerquellen

- **[S1]** Torsten Hädrich, Miłosz Makowski, Wojtek Pałubicki, Daniel T. Banuti, Sören Pirk, Dominik L. Michels: *Stormscapes: Simulating Cloud Dynamics in the Now*, ACM TOG 39(6), Artikel 175, SIGGRAPH Asia 2020. [DOI](https://doi.org/10.1145/3414685.3417801), [Autorenprojekt](https://computationalsciences.org/publications/haedrich-2020-stormscapes.html), [Original-PDF](https://wp.faculty.wmi.amu.edu.pl/papers/Haedrich.etal-2020-Stormscapes.pdf). Besonders Seite 3 zu warmen Wolken, Implementierung und Tabelle 1 zu Laufzeiten und Zeitschritten.
- **[S2]** Jorge Alejandro Amador Herrera, Torsten Hädrich, Wojtek Pałubicki, Daniel T. Banuti, Sören Pirk, Dominik L. Michels: *Weatherscapes: Nowcasting Heat Transfer and Water Continuity*, ACM TOG 40(6), Artikel 204, SIGGRAPH Asia 2021. [DOI](https://doi.org/10.1145/3478513.3480532), [Autorenprojekt](https://www.computationalsciences.org/publications/amador-herrera-2021-weatherscapes.html), [Original-PDF](https://computationalsciences.org/publications/amador-herrera-2021-weatherscapes/amador-herrera-2021-weatherscapes.pdf). Besonders Abschnitte 4 und 5 sowie Seite 10, Tabelle 1; Laufzeittabelle im Original-PDF visuell geprüft.
- **[S3]** Sören Pirk, Till Niese, Torsten Hädrich, Bedrich Benes, Oliver Deussen: *Windy Trees: Computing Stress Response for Developmental Tree Models*, ACM TOG 33(6), Artikel 204, SIGGRAPH Asia 2014. [DOI](https://doi.org/10.1145/2661229.2661252), [Autorenprojekt](https://graphics.uni-konstanz.de/publikationen/Pirk2014WindyTreesComputing/index.html), [Autoren-PDF](https://storage.googleapis.com/pirk.io/papers/Pirk.etal-2014-WindyTrees.pdf). Besonders Abschnitt 5.2 zu Bruch und Abschnitt 7 mit Tabelle 1.
- **[S4]** Fabian Bauer, Rockstar: *Creating the Atmospheric World of Red Dead Redemption 2: A Complete and Integrated Solution*, SIGGRAPH 2019, Advances in Real-Time Rendering. [Offizielle Kursseite und Abstract](https://advances.realtimerendering.com/s2019/), [verlinkte Folien](https://advances.realtimerendering.com/s2019/slides_public_release.pptx). Inhaltlich verifiziert ist hier die Kursbeschreibung; die Präsentationsdatei konnte nicht ausgewertet werden.
- **[S5]** Vintage Story: [offizielle Weather-Dokumentation](https://wiki.vintagestory.at/Weather) und [Entwicklerankündigung des Wettersystems](https://www.vintagestory.at/forums/topic/1383-the-stormy-weathers-update-v112-pre1/). Wiki-Spielregeln sind keine meteorologischen Konstanten.
- **[S6]** Anego Studios: [WeatherSimulationRegion.cs, Commit 0cd7da3e4f6e7faba7bcd7f56be4a9a144a1c088](https://github.com/anegostudios/vsessentialsmod/blob/0cd7da3e4f6e7faba7bcd7f56be4a9a144a1c088/Systems/Weather/WeatherSimulationRegion.cs), insbesondere stündliche Schneehistorie, Eckstützwerte und Ereignisbehandlung.
- **[S7]** Anego Studios: [WindPattern.cs, derselbe Commit](https://github.com/anegostudios/vsessentialsmod/blob/0cd7da3e4f6e7faba7bcd7f56be4a9a144a1c088/Systems/Weather/Model/Impl/WindPattern.cs) und [WeatherDataSnapshot.cs](https://github.com/anegostudios/vsessentialsmod/blob/0cd7da3e4f6e7faba7bcd7f56be4a9a144a1c088/Systems/Weather/WeatherDataSnapshot.cs).
- **[S8]** Anego Studios: [Repository mit Nutzungsbedingungen des öffentlich lesbaren Essentials-Codes](https://github.com/anegostudios/vsessentialsmod).
- **[S9]** NOAA/NSSL: [Hail Forecasting](https://www.nssl.noaa.gov/education/svrwx101/hail/forecasting/) und NOAA: [Thunderstorm Hazards: Hail](https://www.noaa.gov/jetstream/hail), zu Aufwind, unterkühltem Wasser und Schmelzen auf dem Fallweg.
- **[S10]** NASA Glenn Research Center: [Drag Equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/), zu Luftwiderstand, Bezugsfläche und Widerstandsbeiwert.
- **[S11]** National Weather Service: [Lightning Myths and Facts](https://www.weather.gov/safety/lightning-myths); NOAA/NSSL: [Lightning FAQ](https://www.nssl.noaa.gov/education/svrwx101/lightning/faq/), zu Einschlagmerkmalen und Grenzen einfacher Höchstpunktregeln.

### Nachvollziehbarkeit der eigenen Rechnungen

Die Speicherrechnung verwendet ausschließlich die angegebenen Datensatzgrößen und Anzahlen; die Zeitkorridore wurden daraus **nicht** als gemessene Performance abgeleitet. Die wichtigsten Nachrechnungen lassen sich mit folgendem Python-Code wiederholen:

```python
MiB = 2**20
print("Atmosphäre mit Rand:", 66**2 * 3 * 32 * 2 / MiB)
print("Oberfläche Grundlage:", 512**2 * 48 / MiB)
print("Oberfläche fein:", (256 / 0.125)**2 * 48 / MiB)
print("Wolkenfarbhistorie:", 480 * 270 * 8 * 2 / MiB)
print("Volle Wasserzelle in Litern:", 0.125**3 * 1000)
print("1 mm/h auf 0,25 m² in mg/s:", 0.001 * 0.25 * 1e9 / 3600)
print("20 mm/h auf 1 km² in m³/h:", 0.020 * 1000**2)
```

[C0]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model
[C1]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/weather.ts
[C2]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/climate.ts
[C3]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/synoptic.ts
[C4]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/authoredCoast.json
[C5]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/contracts.ts
[C6]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/hvpWeather.ts
[C7]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/world-generation/planetaryMacro.ts
[C8]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/weather/model/numerics.mjs
[C9]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/hestia-prototype/presentation/visualEffects.ts
[C10]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/src/persistence/time.ts
[C11]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/660fa69fab70dfa9cdde0d306da73e520a20e63e/apps/weltraum-browser/tests/unit/weather-hvp-read-view.test.ts
[Z1]: https://chatgpt.com/library?file_id=libfile_fde3_f-3f3e6fa43d648191ae3f644311748dc8_85d48a295cd48191910a57a5794afbfb&account_id=personal
[S1]: https://wp.faculty.wmi.amu.edu.pl/papers/Haedrich.etal-2020-Stormscapes.pdf
[S2]: https://computationalsciences.org/publications/amador-herrera-2021-weatherscapes/amador-herrera-2021-weatherscapes.pdf
[S3]: https://storage.googleapis.com/pirk.io/papers/Pirk.etal-2014-WindyTrees.pdf
[S4]: https://advances.realtimerendering.com/s2019/
[S5]: https://wiki.vintagestory.at/Weather
[S6]: https://github.com/anegostudios/vsessentialsmod/blob/0cd7da3e4f6e7faba7bcd7f56be4a9a144a1c088/Systems/Weather/WeatherSimulationRegion.cs
[S7]: https://github.com/anegostudios/vsessentialsmod/blob/0cd7da3e4f6e7faba7bcd7f56be4a9a144a1c088/Systems/Weather/Model/Impl/WindPattern.cs
[S8]: https://github.com/anegostudios/vsessentialsmod
[S9]: https://www.nssl.noaa.gov/education/svrwx101/hail/forecasting/
[S10]: https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/
[S11]: https://www.weather.gov/safety/lightning-myths
