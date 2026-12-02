# Hestia · Luftraster 1 · Rauch und Nebel füllen Räume

**Belegt:** Stand 02.12.2026. Eigenständige C++20-Rechenprobe auf dem originalen Stadtblock, ohne Änderung des Rust-Kerns. Grundlage: E9 und „Nebel, Wolken und wandernde Sonne“ im [Projektstand][Q1]; Szene und HCIT-Lader aus `a78e2053` [Q2][Q3]. Begleitpaket: `Luftraster_Rauch.zip`.

## Empfehlung

**Annahme, Empfehlung:** Für den Weltzustand den gleichzeitigen Nachbarausgleich verwenden: Er überträgt Mengen örtlich durch vorhandene und neue Durchgänge. Die erheblich billigere Abstandsfüllung erzeugt kompakte Wolken, verteilt vorhandenen Rauch beim Umbau aber sofort neu.

**Gerechnet:** Beide Verfahren bewahren die Bilanz exakt; alle zehn Konfigurationen sind im zweiten Lauf vollständig bytegleich. Die Hauptfälle des Nachbarausgleichs brauchen im Mittel 0,58 bis 2,56 ms je Schritt, maximal 56,388512 ms Wandzeit. Eine Freigabe für 60 Hz auf Zielrechnern ist damit nicht belegt.

## 1. Was eine Luftzelle wissen muss

**Belegt:** Der Kern ist 512 × 128 × 512 Voxel groß; HCIT v1 enthält 78.055 X-Läufe und 2.946.022 feste Voxel. Glas ist ebenfalls belegt. Das Luftraster hat 128 × 32 × 128 = 524.288 Zellen von 0,5 m. Originaldatei und SHA-256 stehen in `data/provenance.json`; der Lader folgt [Q3].

**Gerechnet:** Eine einzige Dichte samt sechs offenen Flächen kann durch eine innenliegende dünne Wand lecken: Ihre getrennten Luftteile würden künstlich verbunden. Hier benötigen 59 Grobzellen zwei getrennte Teile, keine mehr. Jeder zusammenhängende Luftteil erhält deshalb eine eigene Menge je Art.

**Annahme:** Zulässige Durchlässe bieten mindestens 0,25 × 0,25 m achsparallelen freien Querschnitt. Dazu dienen leere 2 × 2 × 2 Feinwürfel auf dem 0,125-m-Raster. Achsbenachbarte Ursprünge verbinden sich durch einen freien 3 × 2 × 2-Bereich. Ihre lokalen Komponenten bilden Luftteile; Verbindungen über Grobzellgrenzen werden gezählt.

**Gerechnet:** Dadurch bleibt eine 0,25-m-Öffnung auch bei versetzter Lage zum groben Raster offen. Eine geschlossene Wand von 0,125 oder 0,25 m bleibt dicht. Die 24 Wandfälle und 48 Öffnungsfälle mit drei Achsen und vier Rasterversätzen bestehen. Bei 0,25 m wurde auch tatsächlicher Mengentransport geprüft, nicht nur Erreichbarkeit.

**Annahme, Grenze:** Jeder freie Würfelursprung zählt als wirksamer Volumenanteil von 1/512 m³, nicht als acht Anteile des überlappenden Prüf-Würfels. Diese Erosion verkleinert die Luft nahe Wänden. Eine 0,25 m breite Röhre bleibt offen, erhält aber nur einen Querschnittsanteil statt vier. Physisches und wirksames Volumen sind getrennte Größen; ein genauer Luftdurchsatz ist damit nicht modelliert.

**Gerechnet:** Vor dem Loch gibt es 466.681 ganz freie, 23.542 teilweise belegte und 34.065 ganz belegte grobe Zellen. Physisch frei sind 30.608.410 Feinvoxel; wirksam sind 30.071.013 Anteile, 1,756 % weniger. 39 teilweise freie Grobzellen haben keinen zulässigen 0,25-m-Luftraum. Diese Zahlen sind für die ganze Stadt; in engen Räumen ist die relative Verkleinerung größer (`initial_geometry` in den Ergebnis-JSONs).

## 2. Zwei Verfahren mit denselben Regeln

**Annahme:** Beide Verfahren nutzen dieselbe Belegung, Quelle, Öffnung, Ausdünnung und geschlossene Außenränder. Rauch außerhalb eines Gebäudes bleibt im Kern. Wind und Auftrieb fehlen. Artenfolge: Nebel, Rauch, Staub. Stadtläufe speisen Rauch ein; Gegenproben rechnen alle drei Arten.

**Annahme:** Bei festem Takt von 60 Hz liefert die Quelle in Schritt 1 bis 300 je 65.536 Einheiten, insgesamt 19.660.800. Die Mengeneinheit ist frei gewählt, keine kalibrierte Rußmasse. Das 5-s-Bild liegt vor dem Loch in Schritt 301; das 20-s-Bild 15 s nach Quellenende und Öffnung.

### A: Füllen nach Abstand

**Annahme:** Eine Breitensuche ordnet Luftteile nach Abstand zur Quelle, dann Zellindex und Teilmaske. Jeder Schritt weist die vorhandene Menge neu zu: höchstens 1.024 Einheiten je wirksamem Volumenanteil, zuletzt der Rest. Dieses Vergleichsmodell behauptet keine Übereinstimmung mit fremdem Spielcode.

**Gerechnet:** Nach einer vollständigen Entfernungsschicht mit Kapazität für 19.660.800 Einheiten endet die Suche. Größere Mengen werden abgewiesen. Über 720 Schritte bleibt das Ergebnis zur vollständigen Suche identisch. Ein Loch kann entfernte Mengen sofort umverteilen; Ausdünnung verkleinert die Form bei weitgehend gleicher innerer Zieldichte.

### B: Ausgleich zwischen Nachbarn

**Annahme:** Für jeden verbundenen Teil wird seine alte Menge M und sein wirksames Volumen v gelesen. Eine Verbindung besitzt a freie Feinverbindungen. Der Übertrag vom dichteren zum dünneren Teil ist:

```text
q = floor(a · abs(Mi · vj − Mj · vi) / (8 · vi · vj))
```

**Gerechnet:** Überträge werden gesammelt und gleichzeitig gebucht, jeweils mit identischem Abzug und Zugang. Besucht werden Teile mit Menge und ihre Nachbarn. Höchstens 6v ausgehende Feinverbindungen begrenzen die Ausgabe auf 3/4 der alten Menge; sie bleibt nichtnegativ. Für zwei freie Grobzellen gilt `q = floor(abs(Mi − Mj)/32)`.

**Annahme:** Der Faktor 1/8 ist ein Spielparameter. Im freien regelmäßigen Raster entspricht er rechnerisch einer Ausbreitungsstärke von ungefähr 0,469 m²/s. Das ist keine Messung realen Rauchs. Das Abrunden kann kleine Dichteunterschiede stehen lassen; bei zwei vollen Zellen fließt eine Differenz unter 32 Mengeneinheiten nicht mehr.

### Ausdünnung und Wandloch

**Annahme:** Nach dem Transport werden aus demselben M und r `L = min(M, floor((M+r)/4096))` und `r_neu = (M+r) mod 4096` berechnet; danach wird L ausgebucht. Bei Menge null wird auch r null. Große Mengen haben rechnerisch etwa 47,31 s Halbwertszeit. Die Restrechnung verhindert dauerhaft stehenbleibende einzelne Einheiten.

**Gerechnet:** `eingespeist = im Raster + ausgedünnt` gilt in allen 24.000 Stadtschritten mit Fehler 0. Beim Loch werden alte Luftteile samt Mengen und Zerfallsresten genau einmal übernommen, bei Vereinigung addiert. Neue freie Stellen erzeugen keine Menge. Innerhalb eines Luftteils wird sofortige gleichmäßige Mischung angenommen.

**Gerechnet:** Betroffen sind nur Würfelursprünge in `[Lochminimum−1, Lochmaximum)`: acht Grobzellen im Haus, vier im Schuppen. Der lokale Aufbau stimmt in 27 Geometriefällen exakt mit vollständigem Neuaufbau überein. Alte Einträge bleiben inaktiv erhalten; dauernder Umbau braucht Wiederverwendung oder Verdichtung.

## 3. Stadtversuch und Schnittbilder

**Belegt:** Wohnhaus b besitzt ein offenes Erdgeschoss; gewählt ist das Treppenhaus unter dem Podest mit Loch in der Seitenwand. Der Schuppen hat bereits innere und äußere Türöffnungen. Der Viaduktfall liegt frei unter dem Deck. Dokumentation: `data/scene_info.json`, `images/scene_overview.png` [Q2].

**Annahme:** Feinvoxel-XYZ, Kästen einschließlich Minimum und ausschließlich Maximum. Quellen bezeichnen Prüf-Würfelursprünge. Versuchsparameter:

| Fall | Quelle | Neues Loch ab Schritt 301 |
|---|---|---|
| Wohnhaus b, Treppenhaus | (226,22,94) | (232,20,92) bis (234,24,96) |
| Schuppen, hinterer linker Raum | (190,22,438) | (188,20,450) bis (192,24,452) |
| Unter dem Viadukt | (314,22,266) | keines |

**Gerechnet:** Je Loch verschwinden 32 feste Voxel: 0,5 × 0,5 m Öffnung durch 0,25 m Wand. Die 0,25-m-Öffnungen prüfen Grenztests. Drei Fallbilder in `images/` zeigen beide Verfahren nach 1, 5 und 20 s, waagerecht und senkrecht, mit gleicher logarithmischer Dichteskala und Originalwänden. Die 20-s-Bilder enthalten das Loch. Es sind Datenschnitte, keine Engine-Aufnahmen.

**Gerechnet:** Lebende Menge und Ausdünnung nach 20 s, jeweils Hauptfall mit Loch beziehungsweise Viadukt ohne Loch (`*_run1.csv`; Lauf 2 identisch):

| Fall | Verfahren | Im Raster | Ausgedünnt | Summe |
|---|---|---:|---:|---:|
| Haus | Abstand | 15.216.159 | 4.444.641 | 19.660.800 |
| Haus | Nachbarn | 15.222.233 | 4.438.567 | 19.660.800 |
| Schuppen | Abstand | 15.216.173 | 4.444.627 | 19.660.800 |
| Schuppen | Nachbarn | 15.219.833 | 4.440.967 | 19.660.800 |
| Viadukt | Abstand | 15.216.140 | 4.444.660 | 19.660.800 |
| Viadukt | Nachbarn | 15.227.434 | 4.433.366 | 19.660.800 |

**Gerechnet:** Örtliche ganzzahlige Zerfallsreste erklären die kleinen Mengenunterschiede trotz gleicher Quellen; beide Bilanzen bleiben vollständig.

**Gerechnet:** Gegenläufe behalten die Wand intakt. „Außen“ heißt außerhalb der Messbox: Haus `[212,14,66]..[234,38,102]`, Schuppen `[172,12,404]..[236,40,452]`. Teilmengen werden nach gleichmäßigem Teilvolumen ganzzahlig zugeordnet. Nach 20 s:

| Fall / Verfahren | Außen, Wand intakt | Außen, neues Loch | Zunahme durch Loch |
|---|---:|---:|---:|
| Haus / Abstand | 3.911.910 | 7.611.747 | 3.699.837 |
| Haus / Nachbarn | 8.358.395 | 9.393.366 | 1.034.971 |
| Schuppen / Abstand | 0 | 1.254.094 | 1.254.094 |
| Schuppen / Nachbarn | 1.162.520 | 1.768.246 | 605.726 |

**Gerechnet:** Im ersten Lochschritt steigt die Außenmenge bei Abstand um 2.759.491 Einheiten im Haus und 2.859.334 im Schuppen, bei Nachbarn um 15.075 beziehungsweise 7.919. Darin stecken Mischung und Ausdünnung, kein isolierter Luftstrom. Beim Abstandsmodell sinkt der Außenanteil im Schuppen später wieder. Der Nachbarausgleich verteilt weiter; sein Gegenlauf belegt auch den Austritt durch vorhandene Türen.

## 4. Aufwand und Speicher

**Belegt:** Native Messung: geteilter AMD EPYC 9V74, Linux, g++ 14.2.0 `-O3`, ein Thread, zwei aufeinanderfolgende Läufe je Konfiguration. Gemessen: Quelle, Transport, Zerfall, Änderungszählung, beim Loch auch Geometrie und Abstandssuche. Ausgenommen: Schreiben, Zustandsvergleich, Bilder, räumliche Auswertung. Nachweise: `results/environment.json`, CSVs.

**Gerechnet:** Zusammenfassung beider Wiederholungen der Hauptfälle. „Schlechteste Sekunde“ ist das größte Mittel über 60 aufeinanderfolgende Schritte innerhalb eines Laufs. Alle Spitzen sind enthalten; geändert zählt eine grobe Zelle mit geänderter Menge, reine Restzähleränderungen zählen nicht:

| Fall / Verfahren | Mittel ms | Schlechteste Sekunde ms/Schritt | Maximum ms | Geänderte Zellen Mittel / Maximum |
|---|---:|---:|---:|---:|
| Haus / Abstand | 0,022 | 0,089 | 3,584 | 24 / 386 |
| Haus / Nachbarn | 1,013 | 3,057 | 42,940 | 4.638 / 9.150 |
| Schuppen / Abstand | 0,025 | 0,129 | 3,353 | 8 / 126 |
| Schuppen / Nachbarn | 0,575 | 1,616 | 3,522 | 2.800 / 5.305 |
| Viadukt / Abstand | 0,013 | 0,027 | 0,818 | 1 / 2 |
| Viadukt / Nachbarn | 2,563 | 6,256 | 56,389 | 10.660 / 16.665 |

**Gerechnet:** Der Lochschritt mit Nachbarausgleich kostet 2,62 bis 3,21 ms im Haus und 2,33 bis 2,88 ms im Schuppen. Unter dem Viadukt sind zuletzt 28.293 Luftteile aktiv. Betriebssystemanteile an den Wandzeitspitzen wurden nicht getrennt erfasst. Zielhardware und WASM sind nicht gemessen.

**Annahme, Datenvertrag:** Indizes laufen X, dann Y, dann Z. Gespeichert werden Mengen; die Dichte ist `M/v`. Ganzzahlfelder werden beim Austausch einzeln Little Endian geschrieben, keine rohen Compilerstrukturen. Die folgende Belegung entspricht der Referenz:

| Datensatz | Felder | Bytes |
|---|---|---:|
| Jede grobe Zelle | freie Durchgangsmaske u64; erster Luftteil u32; physisch frei, wirksam frei, Teilzahl, Flags je u8 | 16 |
| Jeder Luftteil | Teilmaske u64; Zellindex u32; 3 Mengen u32; 3 Zerfallsreste u32; Volumen u8; 3 Nullbytes | 40 |
| Jede Verbindung | zwei Teilindizes u32; Zahl freier Feinverbindungen u32 | 12 |
| Normale Zelle mit einem Luftteil | Zellkopf plus Luftteil | 56 |
| Jeder zusätzliche getrennte Teil | weiterer Luftteil | +40 |

**Gerechnet:** Anfangs 490.243 Luftteile, 1.435.881 Verbindungen: Zellköpfe plus Teile logisch 26,70 MiB. Mit Nachbarlisten und Arbeitsfeldern sind 124,9 bis 125,0 MiB dauerhaft reserviert, davon 32 MiB Feinweltkopie. Das unterschätzt den Gesamtbedarf um temporäre Felder und Allokatorverwaltung. Prozessspitze: 259,42 MiB einschließlich vollständiger Zustandsprüfung, kein reiner Rasterbedarf.

**Annahme, Einbaugrenze:** Für die Engine die vorhandene Voxelbelegung abfragen und kompakte Nachbarlisten verwenden. Diese Einsparung ist noch nicht gemessen. Je Art muss die globale lebende Menge im u32-Rahmen bleiben oder der Vertrag auf u64 erweitert werden. Quellen bei ausgeschöpftem Rahmen ausdrücklich ablehnen oder in einem sichtbaren Konto halten, niemals still abschneiden. Bei v ≤ 64 und a ≤ 16 bleiben die Transportprodukte unter 2⁴²; i64 genügt.

## 5. Wiederholbarkeit und Lieferumfang

**Gerechnet:** Alle zehn Laufpaare stimmen byteweise überein: je Schritt Mengen, Reste, Konten und Schrittindex; bei Aufbau und Öffnung vollständige Belegung und Graph. Dazu bestehen 960 Schritte gegen vollständige Kantenrechnung mit 128-Bit-Produkten und umgekehrten Reihenfolgen, 64 nahe der u32-Grenze und 720 zum BFS-Präfix. Speicher-/Suchoptimierungen ändern keinen der 20 Zustandsprüfwerte.

**Belegt:** Entscheidungen verwenden ganze Zahlen, feste Raster und Ordnungen; Uhren liefern nur Messdaten. E9 verlangt gleiche Weltzustände auf allen Geräten [Q1]. Geprüft sind native Wiederholungen und Reihenfolgen auf einem Rechner, keine Geräte- oder WASM-Gegenläufe.

**Belegt:** Das ZIP enthält Code, Gegenproben, Originalszene, Schnittbilder und Rohdaten. `README.md` nennt die Befehle. Rund 2 GB vollständige Prüfströme entstehen beim Wiederholen; geliefert sind Prüfsummen und Vergleichsergebnisse. `.air` dient den Bildern, nicht vollständigem Speichern/Laden.

[Q1]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md
[Q2]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/apps/weltraum-browser/src/engine-v2/city/city-block.json
[Q3]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/engine/hestia-core/src/structure/voxel_scene.rs

## Nicht gemacht

**Belegt:** Kein Einbau in Rust/WASM oder WebGPU; keine Zielhardware-Messung, kein Wind, Druckstoß, thermischer Auftrieb, echte Rauchchemie oder Staubabsinken. Keine getrennten Stadtbilder für Nebel und Staub. Kein Öffnen und anschließendes Schließen, keine bewegten Wände, keine fortlaufende Verdichtung alter Graphplätze, kein vollständiger Speicher-/Ladeweg und keine Lastprobe mit vielen gleichzeitigen Quellen. Keine Behauptung physikalisch genauer Volumen oder Durchflusszeiten.
