# Hestia Engine V2 – Projektstand

Stand: 2026-11-30 · Geführt vom Planer (Claude). Diese Datei fasst zusammen, was über alle Pakete und Recherchen hinweg entschieden, gemessen und offen ist. Sie ersetzt keine Berichte; sie sagt, wo man nachlesen muss und was gilt.

Empfohlene Ablage im Repository: `docs/hestia/engine-v2/STAND.md`. Bei jeder neuen Planer-Sitzung zuerst diese Datei, dann `ExecPlan.md` und `Phase-2.md` mitgeben.

## 1. Ziel und Grundentscheidungen

Ziel: eigene Voxel-Engine für das Weltraumspiel. Zerstörung in großem Ausmaß wie in Teardown (Granate, einstürzendes Bauwerk, Aufprallschäden an Bauwerk und Boden), unabhängig von Bildrate und Grafikeinstellungen. Dazu Wasser, das in neue Löcher fließt, vollständiges Wetter mit Wirkung auf Gelände und Bäume, Lichtstufen bis Pfad-Tracer, Hochskalierung, zuletzt Zwischenbildberechnung. Kein Gameplay.

Entscheidungen des Eigentümers:

| Nr. | Entscheidung |
|---|---|
| E1 | Architektur frei, Bedingung: läuft im Browser und ist mit Playwright testbar. |
| E2 | 0,125 m ist die kleinste Simulationszelle; feinere Details in Darstellung und Vorlagen. |
| E3–E5 | Großes Ausmaß live; Wasser, Wetter, Lichtstufen; Zielbilder sind Vorlagen für Testgelände. |
| E7 (01.12.) | Weitere Biome und eine Stadt kommen als Testgelände dazu. Alles bleibt Engine-Test. Die Stadt dient dazu, Zerstörung wirklich gut zu prüfen. Biome werden zunächst von Hand angelegt wie die Lagune; ein Biomgenerator wird später an diesen Beispielen „richtig" gebaut. Der Eigentümer ordnet das als Erweiterung ein, nicht als Kern. |
| E8 (01.12.) | Threads im Kern werden je Gerät beim Start gewählt: Der Kern prüft die Voraussetzungen und macht einen kurzen Eichlauf, seriell gegen Threads, und lädt die schnellere Bauart mit der besten Threadzahl (höchstens 6); ohne Voraussetzungen die serielle. Je Schritt entscheidet weiter die eingebaute Schwelle der Physikbibliothek. Die Wahl darf von gemessener Zeit abhängen, weil die Welt für jede Threadzahl bitgleich ist. |
| E9 (02.12.) | Der Rechner bestimmt, wie etwas aussieht, nie, was kaputtgeht. Was passiert (Zellen, gelöste Teile, Schutt, Zellgröße 0,125 m) ist auf jedem Rechner gleich. Wie es aussieht (Staub, Netzfeinheit, Fernsicht, Licht) passt sich frei an. Wann es passiert (Arbeitsbudget, Zahl wacher Trümmer) ist ein bewusst gewähltes Profil der Welt, kein Wert des Geräts; schafft ein Rechner das Profil nicht, läuft die Simulation dort langsamer, rechnet aber dasselbe. Vereinfachung der Zerstörung nur bei sehr großen Ereignissen und nach einer festen Regel der Welt (Größe des Ereignisses entscheidet, nicht der Rechner). Vorschlag des Planers nach Frage des Eigentümers; vom Eigentümer im Gespräch ohne Einwand übernommen. |
| E10 (02.12., Richtung, keine Umsetzung) | Mehrspieler später ohne zentrale Rechenserver: Die Rechenlast der Zerstörung verteilt sich auf die Teilnehmer, ein Server übernimmt nur Verwaltung (Idee des Eigentümers). Folgen, die schon jetzt gelten: (1) E9, damit jeder Teilnehmer dieselbe Welt rechnet; (2) der Zustand eines Weltbereichs lässt sich speichern, laden und an einen anderen Rechner übergeben (kommt mit der Großen Welt; ein Kern von 64 m ist die Einheit der Zuständigkeit); (3) für Mehrspieler gilt eine einzige Bauart mit SIMD, damit jeder Rechner einen Bereich übernehmen oder mit Prüfsumme und Aufzeichnung nachprüfen kann. Kein Datenvertrag, keine Spec, kein Auftrag. |
| E6 (30.11.) | Die Engine muss beides können: auf starken Geräten gute Grafik mit Strahlverfolgung, besonderen Effekten und Shadern; auf schwächerer Hardware werden die Anforderungen gesenkt. |

Architekturentscheidungen (Planer, auf Grundlage von E1):

| Nr. | Entscheidung | Beleg |
|---|---|---|
| D1 | Simulationskern in Rust, direkt mit Rapier verbunden, als WASM in eigenem Worker, fester Takt 60 Schritte pro Sekunde. | V2, Paket 2.1 |
| D2 | Gelände und Bruchstücke als Voxel-Kollisionsform. Quaderverbund als Kollisionsform entfernt (ab 2.3). | V1, 2.1, 2.2 |
| D3 | Sichtbare Flächen als Meshes. | V3 |
| D4 | Sonnenschatten und Umgebungsverdeckung in halber Auflösung mit gezieltem Zurücksetzen (Verfahren 2b). Suchstruktur über Körper für Lichtstrahlen. Speicher pro Voxelfläche bleibt Option für schwache Karten und indirektes Licht. | V3b, 2.2b |
| D5 | Festes Material bricht entlang eines Voronoi-Bruchmusters je Stoff. | V2, 2.1 |
| D6 | Physik wird aus Quellen mit Lockfile gebaut: Rapier 0.36.0, Parry 0.31.1 (archivierte Quellen unter `handoff/.../PHY-01/.../positive-margin-safe-compile-closure-r03`), Rust 1.97.1, wasm-bindgen 0.2.130. | V2 |
| D7 | Alter Schnittpfad wird nicht weiterentwickelt, bleibt startbar. | – |
| D8 | Qualitätsstufen sind ein fester Vertrag der Darstellung (aus E6). Die Simulation ist in allen Stufen gleich. Stufe 1 Sparsam (Klasse Arc Pro 140T), Stufe 2 Ausgewogen (Klasse RTX PRO 500), Stufe 3 Hoch (Tischrechner: Schatten und Umgebungslicht durch Strahlen in der ganzen Welt, Spiegelungen), Stufe 4 Ultra (Klasse RX 7900 XTX: indirektes Licht durch Strahlen, Nebel- und Wolkenlicht, Hochskalierung). Gewählt wird nach gemessener Grafikkartenzeit, nicht nach Hersteller. Im Browser laufen alle Stufen über Rechenshader; Hardware-Strahlverfolgung und Hersteller-Hochskalierung kommen erst mit dem nativen Bau (Phase 7). Stufen 3 und 4 sind noch nicht gemessen. | E6, Gutachten zum 64er-Baum |

Weitere Festlegungen:

- Freigabe der Bruchstücke nach Zeitbudget 6 ms pro Schritt, nahe am Zentrum zuerst; Ziel höchstens 0,3 s.
- Überlast: keine Zeit nachholen, Simulation läuft kurz langsamer, Untergrenze Faktor 0,5.
- Grenze wacher Körper im Sprengplatz 150; Notausgang nach höchstens 60 Schritten.
- Bei absichtlichem Bildratenlimit wird das letzte Bild je Monitortakt erneut gezeigt.
- Warteschlange der Darstellung bleibt bei zwei Bildern (ein Bild kostet bis 24 % Bildrate für 20 bis 40 ms Gewinn).
- Einzelne Schritte bis 25 ms gelten als zulässige Spitze.
- Der frühere Ausschluss „keine Statik" ist aufgehoben: Paket 2.3c baut zwei einfache Regeln (Aufprallbruch nach Energie, Standprüfung). Die Lastweitergabe über einen groben Graphen („Regel A" aus dem Einsturzbericht) ist als Nachfolger gestrichen: Ihre eigene Rechenprobe lässt intakte Bauwerke einstürzen (Abschnitt 6). Verlässlich ist bisher nur die Prüfung, ob ein Teil noch mit dem Boden verbunden ist. Eine Standregel für verbundene, aber überlastete Bauwerke ist offen.
- Die Partikelregel „ab 32 Warteschritten" wird zurückgenommen (Auftrag 2.3c).

Budgets (Laptop):

| Größe | Wert |
|---|---|
| Schritt in Lastklasse S und M | kein Schritt über 16,7 ms; schlechteste Sekunde im Mittel höchstens 8 ms |
| Licht bei 1920 × 1080 | höchstens 4 ms RTX PRO 500, höchstens 8 ms Arc Pro 140T |
| Ganzes Bild einer Landschaft | höchstens 8 ms RTX, 16 ms Arc (Schätzung des Planers) |
| Änderung sichtbar | höchstens 2 Bilder; nicht durchgehend belegt, siehe Abschnitt 5 |

## 2. Wo was liegt

- Repository: `github.com/BenjaminHornung/Weltraum-Spiel`, öffentlich. `main` steht auf `e40592c1` vom 9. Oktober.
- Ausgangsbasis der Engine-Arbeit: Branch `codex/hestia-cut-publication-followup-2026-11-22`, Commit `660fa69f`.
- **Die gesamte Engine-V2-Arbeit liegt nur lokal auf dem Laptop, nicht auf GitHub.**
- Im Checkout erscheinen vier Dateien unter `spikes/wxg-07-grid-dynamics/inputs/` wegen Zeilenenden als geändert. Nicht committen.

| Paket | Branch | Commit |
|---|---|---|
| Phase 0, V1, V2 | `feature/hestia-engine-v2-phase-0-v1` | – |
| V3 | `feature/engine-v2-v3-darstellung` | – |
| 2.1 | `feature/hestia-engine-v2-phase-2-1` | `f9811ecd` |
| 2.2 | `feature/hestia-engine-v2-phase-2-2` | `86cc26b8` |
| 2.2b | `feature/hestia-engine-v2-phase-2-2b` | `d9a8002e` |
| 2.3 | `feature/hestia-engine-v2-phase-2-3` | `23bebf1f` |
| 2.3b (enthält 2.2b und 2.3) | `feature/hestia-engine-v2-phase-2-3b` | `1a115d77` |
| 3.0 | `feature/hestia-engine-v2-phase-3-0` | `45ee0db4`, Basis `1a115d77` |
| 2.3c | `feature/hestia-engine-v2-phase-2-3c` | `7f4ac819` plus nicht eingecheckte Optimierungen (Stand der Übergabe vom 30.11.) |
| 3.1 Bildhalt 2 | `feature/hestia-engine-v2-phase-3-1` | `73d0419f` |
| 2.3c Abschluss | `feature/hestia-engine-v2-phase-2-3c` | `788bfde0` (formale Abnahme), Basis von 2.3d ist `9aa0f08d` |
| 2.3d | noch nicht gepusht | Überlagerung auf `9aa0f08d` (ZIP vom 01.12.) |

Seit dem 01.12. liegen die Branches 2.1 bis 2.3c, 3.0 und 3.1 (bis `73d0419f`) auf GitHub. Nicht auf GitHub: 2.3d, 3.1 nach Bildhalt 2, V3c.

Ablage im Repository: Kern `engine/hestia-core/`, Browser `apps/weltraum-browser/src/engine-v2/`, Tests `apps/weltraum-browser/tests/engine-v2/`, Berichte `docs/hestia/engine-v2/phase-2/<paket>/` und `phase-3/3.0/`, Zielbilder `docs/hestia/engine-v2/zielbilder/`.

Adressen nach Build und Vorschau auf Port 5188: `?engineV2=sprengplatz`, `?engineV2=haufen&count=200|400|800`, `?engineV2=einsturz&bauwerk=halle|turm`, `?engineV2=lagune`.

Geräte: Laptop mit Intel Core Ultra 7 255H, NVIDIA RTX PRO 500, Intel Arc Pro 140T; die Arc treibt den Bildschirm mit 60 Hz. **Auf dem Desktop (Ryzen 9 7950X3D, RX 7900 XTX) ist nichts gemessen. Kein Test lief über 60 Hz.**

## 3. Gemessene Ergebnisse je Paket

Alter Schnittpfad (Laptop, 44 gültige von 60 Läufen): Bestätigung nach 31,4 ms (Worker) bzw. 19,0 ms (Hauptthread), Bild nach 130 ms. Die Cloud-Zahlen (275 ms, 2.181 ms) waren Artefakte der Software-Grafik. 49 Tests des alten Pfads schlagen auch auf dem unveränderten Ausgangsstand fehl.

| Paket | Kernergebnis |
|---|---|
| V1 Physik | Geländeänderungen mit Voxel-Form 2- bis 14-mal billiger als mit Dreiecksnetzen. |
| V2 Kern | 72 von 72 Referenzfällen. Einzelschnitt in einem Schritt, längster 5,4 ms. |
| V3 Darstellung | WebGPU läuft unter Playwright auf beiden Karten. Meshes 0,5 ms, voll verfolgt 5,9 ms. |
| V3b Licht | Verfahren 2b: 1,1 ms RTX, 4,6–5,6 ms Arc (Szene nur 32 m). |
| 2.1 Sprengplatz | Erster sichtbarer Durchstich. Schrittzeiten bei 20 Bildern pro Sekunde innerhalb ±10 %. SIMD bringt 14–30 %. |
| 2.2 Freigabe, Überlast | Granate und Kugelexplosion ohne Schritt über 16,7 ms. Haufen 200: 8,2–8,4 ms. Bildpausen von 0,4 s lagen in Chromes Bildausgabe. |
| 2.2b Licht, Ausgabe | Licht beim Haufen 10,8 → 1,3 ms (RTX), 13,0 → 2,6 ms (Arc). Bei echter Grafiklast mit 20 Bildern pro Sekunde kommt eine Änderung im dritten Bild. |
| 2.3 Aufprall, Überlast | Rückführung gedrehter Trümmer ins Raster funktioniert. Haufen 800: Zeitlupe bis 0,52, nach 20 s wieder Echtzeit. Nativ trägt der Kern 400 Bruchstücke ohne Überschreitung. |
| 2.3b Bauwerke | Halle fällt 4 m, Turm kippt als ein Körper. Beide brechen nur an der Aufschlagstelle. Bruchschritte dauern 34–53 ms. |
| 2.3c Kern | Gleiche Eingaben liefern gleiche Welten. Haus (hohl, zwei Geschosse) stürzt bei Verlust einer Erdgeschossseite teilweise ein, ein Wandloch lässt es stehen. Halle bricht in 25, Turm in 13 Stücke. Partikelanteil höchstens 0,94 % (vorher rund ein Drittel). Browser, 6 Fälle je Karte: kein Schritt über 25 ms, längster 22,2 ms, schlechteste Sekunde im Mittel höchstens 9,0 ms, Zeitlupe nie unter 0,983. Gemessen bei 38 % fremder Last, also Diagnose, keine Abnahme. |
| 3.0 Lagune | 1 km Sichtweite, 64 m zerstörbarer Kern, 7 Entfernungsstufen fest um den Kern, 5.600 Pflanzen aus 8 Vorlagen im Raster 3,125 cm. Grafikkartenzeit 2,6–3,1 ms RTX, 10,5–11,0 ms Arc. **Bild unbefriedigend.** |

Kapazität der Simulation im Browser: Das Budget reißt erstmals bei 265–274 gleichzeitig bewegten Bruchstücken, in späteren Schritten schon bei 156–180. Die Zahl gilt nur für den Haufen (dort sind Aufprallschäden abgeschaltet) und ist keine allgemeine Grenze.

## 4. Offene Fehler und Lücken im Kern

Aus dem unabhängigen Gutachten zum Stand 2.3b; fünf Punkte vom Planer in Code und Rohdaten bestätigt.

1. **Fortlaufende Änderungen blockieren jede Freigabe.** Ein Hallendach mit 100.352 Zellen wurde im Test zu einer einzigen Partikelgruppe. (`physics.rs`, Bedingung `!had_direct_changes`)
2. **Die Uhr steuert das Ergebnis.** `now_ms()` wird 45-mal im Kern benutzt; gleiche Eingaben liefern verschiedene Welten. Dieselbe Halle ergibt 45 bis 278 Bruchstücke. Auftrag 2.3c fordert Wiederholbarkeit.
3. **Braucht ein Bruch mehr Stücke als die Körpergrenze erlaubt, bleibt er für immer hängen.**
4. **Bruchberechnung großer Bauwerke hat keine Zeitgrenze** (`damage_deadline = INFINITY`).
5. **Beim Ablösen gehen innere Risse verloren**, und das Bruchmuster verschiebt sich um eine Zelle in Y.
6. Der Zusammenhangsindex braucht je vollem Block rund 118 KiB (Rechnung, nicht gemessen). Für große Welten zu viel.
7. Für Nachladen fehlt die Unterscheidung „nicht geladen", „bekannt leer", „geladen".
8. Zurückgeführter Schutt verschweißt fest mit dem Gelände.
9. Partikelmasse steht nur in einer Summe, nicht als Material in der Welt. Rund ein Drittel der größeren Bruchstücke wird zu Partikeln (124–249 je Lauf bei zehn Explosionen).
10. „Sichtbar nach zwei Bildern" und „Schrittzeit unabhängig von der Bildrate" sind nicht durchgehend belegt.

### Stand der Gutachten-Befunde nach Paket 2.3c (30.11., vom Planer am Quelltext und mit eigenem Bau geprüft)

- Befund 2 (Uhr steuert Ergebnis): **behoben.** Das Arbeitsbudget zählt Arbeitseinheiten; `now_ms()` liefert nur noch Messwerte.
- Befund 3 (Bruch bleibt hängen) und 4 (Bruch ohne Grenze): laut Quelltext geändert (`allowed = child_count.min(...)`, gestaffelte Vorbereitung); nicht eigens nachgeprüft.
- Befund 9 (Partikel): Anteil von rund einem Drittel auf höchstens 0,94 % gesunken; die Masse steht weiter nur in einer Summe.
- Befund 1 (fortlaufende Änderungen blockieren Freigaben): **offen.** `!had_direct_changes` steht weiter vor Freigabe und Rückführung; jede neue Änderung leert die Warteschlange und startet die Suche neu.
- Befunde 5, 6, 7, 8, 10: offen bzw. nicht Gegenstand von 2.3c.

### Eigene Prüfung von Paket 2.3c durch den Planer

- Kern aus der Übergabe unter Linux selbst gebaut (Rust 1.97.0): 27 Tests bestanden; vier Wiederholungsfälle liefern in je vier getrennten Prozessen dieselbe Prüfsumme.
- Die gelieferte SIMD-WASM-Datei unter Node 22 auf einem anderen Rechner ausgeführt: alle vier Prüfsummen stimmen mit dem Bericht überein (Halle `c501a47e6b2d5ad7`, Turm `844594df491d91d8`, Haus `b542af9b18078517`, zehn Kugeln `97e8d4372b3225dc`). WASM ist damit über Rechner hinweg wiederholbar.
- Native Bauten unterscheiden sich zwischen Windows und Linux in drei von vier Fällen. Das war nicht zugesagt, ist aber für Aufzeichnungen und späteren Mehrspielerbetrieb wichtig: Vergleichbar ist nur dieselbe WASM-Datei.
- Parry-Patch zurückgebaut und neu gebaut: Zustands- und Ablaufprüfsumme sind in allen vier Fällen identisch mit der gepatchten Fassung. Der Patch ändert das Ergebnis nicht. Gewinn im eigenen nativen Lauf 10 bis 20 % Gesamtzeit; die gemeldeten 38 bis 66 % Physikzeit in WASM sind nicht nachgemessen.
- Tabellen des Browserlaufs aus den Rohdaten nachgerechnet: stimmen. Reaktion ab Eingriff bis zum ersten Körper: Granate 5 Schritte, Haus 8, Turm 28 (467 ms), Halle und Platte 49 (817 ms).
- Auf dem langsameren Prüfrechner (Xeon 2,3 GHz) hatte die Halle 5 Schritte über 25 ms, längster 31,7 ms bei 0,26 ms Physik. Das feste Arbeitsbudget von 6.000 Einheiten passt sich nicht an langsamere Prozessoren an.

### Unabhängige Gegenprüfung von 2.3c durch ChatGPT (30.11.; zwei Kernaussagen vom Planer mit eigenem Skript an der gelieferten WASM-Datei nachgestellt)

Urteil der Gegenprüfung zu den zehn Befunden: 2 behoben (Uhr, hängender Bruch), 4 teilweise (Dauereingriff, Brucharbeit in Portionen, innere Risse, Tragfähigkeit und Verschweißen), 4 offen (Speicher des Zusammenhangsindex, Ladezustände, Partikelmasse nur als Summe, Messung der sichtbaren Ausgabe).

- **Dauereingriff, nachgestellt:** Nach dem Sprengen der Hallenstützen entsteht der Dachkörper ohne weitere Eingaben in Schritt 50. Mit 240 fernen Bodenschnitten, einer je Schritt, entsteht er erst in Schritt 293 (Gegenprüfung: 294). Das Dach hängt vier Sekunden in der Luft. Es wird aber nicht mehr zu Partikeln.
- **Fehlauslösung, nachgestellt:** Die Ausgangshalle erfüllt ihre eigene Standregel nicht (entfernteste Dachzelle 8,4 m von der Aufstandsfläche, Kraglänge 7 m). Ohne Eingriff passiert nichts; ein einzelner kleiner Dachschnitt bei `[80,38,64]` (64 Zellen) löst 7.776 Zellen in den entfernten Dachecken, vier Körper fallen ab.
- **Standprüfung prüft nicht nach:** Bricht ein Überhang ab, wird der Rest nicht erneut geprüft. Im Rechenmodell der Gegenprüfung bleibt ein Rest stehen, dessen Schwerpunkt neben der Stütze liegt. Im echten Kern noch nicht gezeigt.
- **Rückführung bei teilweisem Stützverlust:** Für einen schlafenden Körper genügt „irgendein Stützkontakt bleibt". Senkt sich eine von zwei Stützen beim Einrastern (im Modell um 10 cm), wird nicht geweckt. Im echten Kern noch nicht gezeigt; in den vorgegebenen Szenen wurde kein schwebender Schläfer gefunden.
- **Keine Tragfähigkeit:** Eine Brücke aus schwachem Füllstoff hält im Modell auch 250 m freie Spannweite; zwei Stützzellen tragen 11,5 t. Bekannte Grenze des Vertrags.
- **Parry-Patch:** Für die Zellgröße 0,125 m und den Standardweg keine Abweichung gefunden. Bei anderen Zellgrößen (zum Beispiel 0,1 m) rechnet er anders; das gehört in den Patchvertrag. Die Browserdaten enthalten keine Zustandsprüfsummen; die fehlende Gegenprobe mit zwei Bauten vor und nach dem Patch hat der Planer geliefert (Zustands- und Ablaufprüfsumme identisch in vier Fällen).
- **Wiederholbarkeit:** Uhr-Abhängigkeit behoben, auch mit künstlich verstellten Uhren. Skalar- und SIMD-Bau liefern verschiedene Welten (Abweichung ab Schritt 107). Die Zustandsprüfsumme enthält keine Geschwindigkeiten, Warteschlangen und Partikel.
- **Körpergrenze 1:** Der Bruch kommt zu Ende, aber 93,4 % der Dachzellen werden Partikel.
- **Sichtbarkeit:** In 41 von 497 Änderungen braucht die Anzeige drei statt zwei fertige Bilder.
- Der Rückbau beider Patches scheitert unter Linux an Zeilenenden (auch vom Planer so erlebt).

### Formale Abnahme 2.3c (Commit `e022cf2e`, Bericht auf dem Branch gelesen)

- 64 reguläre Läufe auf RTX und Arc: 63 hielten 25 ms je Schritt und 8 ms in der schlechtesten Sekunde ein. Ein RTX-Lauf mit zehn Kugeln verfehlte beides (28,1 ms; 9,55 ms). Kleinster Zeitlupenfaktor 0,867.
- Vier Läufe mit halbem Prozessortempo: Schritte bis 41,4 ms (Haus auf der Arc), schlechteste Sekunde bis 14,94 ms, Zeitlupe bis 0,683. Die Zeit liegt dort in der Rückführung der Trümmer ins Raster, nicht in der Physik. Das bestätigt den Befund vom langsameren Prüfrechner des Planers.
- Der Eigentümer hat am 30.11. die Grenze von 15 % fremder Prozessorlast aufgehoben. Die Last wird seitdem je Lauf ausgewiesen, sperrt aber keinen Lauf mehr.

### Paket 2.3d „Korrektheit unter Dauerlast" (01.12., vom Planer selbst gebaut und nachgeprüft)

Eigene Prüfung: veröffentlichten Stand `9aa0f08d` ausgecheckt, Lieferung darübergelegt, unter Linux gebaut. 40 Kerntests und 3 Tests zum Dauereingriff bestanden. Die gelieferte SIMD-WASM mit dem eigenen Skript der letzten Runde geprüft. Alle acht nativen Messfälle selbst ausgeführt.

| Punkt | Vorher (2.3c) | Jetzt | Vom Planer nachgestellt |
|---|---|---|---|
| Dachkörper nach Stützensprengung | Schritt 50 | Schritt 15 | ja |
| Dasselbe mit 240 fernen Schnitten | Schritt 293 | Schritt 15 | ja |
| Ein Dachschnitt bei `[80,38,64]` | löst 7.776 Zellen, 4 Körper | löst nichts | ja |
| Erste Bewegung Halle / Platte / Turm | 49 / 49 / 28 Schritte | 14 / 13 / 7 Schritte | ja |
| Kontakte vor und nach dem Parry-Patch | nicht direkt verglichen | 12 von 12 Bildern, 45 Kontakte bitgleich | ja, unter Linux, gleiche Prüfsumme `d4aceead…` wie unter Windows |
| Rückbau beider Patches unter Linux | scheiterte an Zeilenenden | funktioniert | ja |

- Weitere Ergebnisse laut Bericht: Standregel ohne ebene Fundamenthöhe (Gelände wird beim Aufbau markiert), Prüfung jeder Szene beim Laden, Wiederholung der Standprüfung bis zum stabilen Ergebnis, Stütze bleibt bei mehr als 10 cm Höhenverlust erhalten; innere Risse bleiben, zurückgeführter Schutt löst sich wieder; Haus am Hang, Felsüberhang, Felsbrücke, hohler Turm. Die sechs Bauwerke der Regel-A-Rechenprobe stehen im Ausgangszustand und fallen nach dem 2., 3., 3., 3., 1. und 2. entfernten Auflager. Die Halle wurde umgebaut (Säulen versetzt), damit sie ihre eigene Regel erfüllt. Aufzeichnung und Wiedergabe: elf Bildfolgen ergeben in einem frischen Worker dieselbe Prüfsumme.
- **Zeitabnahme nicht erfüllt** (sagt der Bericht selbst): 6 von 8 nativen Fällen bestehen. 600 Dachschnitte: 2 Schritte über 25 ms, längster 37,1 ms. 120 Kugeln in 20 Sekunden: kein Schritt über 25 ms, aber schlechteste Sekunde 13,36 ms statt 8. Auf dem langsameren Prüfrechner des Planers: 55 ms und 16 Schritte über 25 ms bei den Dachschnitten; 46 ms, 80 Schritte über 25 ms und 26 ms in der schlechtesten Sekunde bei den Kugeln. Die übrigen sechs Fälle blieben auch dort unter 16,7 ms.
- Vom Planer zusätzlich gefunden: Unter laufenden fernen Schnitten fällt das Dach zwar pünktlich, bricht beim Aufprall aber erst in Schritt 182 statt 104. In 2.3c waren es 383 statt 139. Der Aufprallbruch wird also noch verzögert, nur weniger.
- Vom Planer zusätzlich gefunden: Beim Dauerfeuer werden 45 % der Bruchstückzellen zu Partikeln; am Ende sind 22 % aller Zellen der Szene Partikel. Partikel verschwinden aus dem Bild und liegen nicht als Material in der Welt. Das ist der stärkste Grund für die Schuttschicht als nächstes Kernpaket.
- An der eingebundenen Physikbibliothek wurde nichts weiter geändert (geprüft; nur Zeilenenden und Dokumentation).

### Gegenprüfung von 2.3d durch ChatGPT (01.12.; durch Unteragent an der 2.3d-Lieferung nachgestellt, eigene Läufe mit WASM und nativem Bau)

Vorab, am 01.12. vom Planer auf GitHub nachgeprüft: Die Gegenprüfung hat mit ihrem Lieferfehler recht. Auf dem Branch `feature/hestia-engine-v2-phase-2-3d` (`d9a4b2dc`) liegen unter `apps/weltraum-browser/public/engine-v2/` noch die WASM-Dateien aus 2.3c (SHA-256 `b32e6377…` und `351686ed…`). Die ZIP an den Planer enthielt die richtigen (`524350e7…`, `61cc6c09…`). Wer den Branch im Browser startet, bekommt den alten Kern; neue Aufrufe wie `scene_version` fehlen dort. Die Gegenprüfung hat ihre WASM-Läufe deshalb auf dem alten Kern gemacht und das so gekennzeichnet; ihre Zahlen zu 2.3d stammen aus den veröffentlichten nativen Messarchiven und aus dem Quelltext. Zu tun: richtige WASM-Dateien auf dem Branch einchecken. Der Branch der Zusammenführung `feature/hestia-engine-v2-integration-1` (`8810aafa`) hat neue WASM-Dateien (`d0eff7ab…`, `90db01e7…`); gegen einen eigenen Bau noch nicht geprüft.

An 2.3d bestätigte Mängel, jeweils mit Rezept nachgestellt:

1. Die Standprüfung beginnt bei jedem berührenden Eingriff neu. Halle im Rezept des Prüfers: Dach löst sich in Schritt 120; mit einem Schnitt je Schritt im Dachbereich (224 Schritte lang) erst in Schritt 326. Ferne Schnitte stören nicht mehr (siehe oben).
2. Keine Obergrenze für direkte Eingriffe je Schritt. 20 Kugeln mit Radius 16 in einem Schritt: 244.092 Arbeitseinheiten statt 6.000, 133 bis 215 ms. Das Arbeitsbudget ist keine harte Grenze (eine Kugel: 17.076 von 6.000). Der Aufbau einer Szene rechnet die Standprüfung unbegrenzt (Halle 144 ms, Sprengplatz 2.176 ms).
3. Der Ausweichweg bei Überlast macht beliebig große Stücke zu einem einzigen Partikel (ein Partikel mit 8.364 Zellen; bei Grenze 1 sogar 93.767 Zellen). 74,7 % der Partikel entstehen aus Mangel an Körperplätzen. Mehr erlaubte Körper senken den Partikelanteil (240 / 480 / 800 aktive Körper: 34.380 / 29.669 / 20.920 Zellen), kosten aber Schrittzeit (95-%-Wert 24,5 / 34,2 / 44,8 ms).
4. Bruchplanung und Rückführung kommen unter wartendem Schaden nur in jedem vierten Schritt an die Reihe. Das ist die Ursache des verzögerten Aufprallbruchs (104 gegen 182). Die Messgröße für die Wartezeit zeigt 0, während ein Plan 635 Schritte alt ist.
5. Material verschwindet ohne Ereignis: Reste ab 8 Zellen werden bei der Rückführung als entfernt gebucht (1.224 Zellen, 4.303 kg in 12 von 25 Rückführungen); dazu Zellen, die über den Rand der Bodenplatte fallen.
6. Zurückgeführter Schutt hat keine Druckauflage: Schneidet man die unterste zurückgeführte Zelle weg, lösen sich alle 320 Zellen erneut.
7. Eine dünne Felsverbindung trägt beliebig weit (Lippe 20 m lang, Querschnitt 4 × 2 Zellen, hält an ihrem Ende; Fels umgeht die Kraglänge). Die Aufstandsfläche ist nur eine Draufsicht: Auch ein Kontakt von oben zählt als Stütze.
8. Wiedergabe gilt nur je WASM-Datei; kein Speichern und Laden; der Impuls von `submit_sphere` ist unbegrenzt.

Ergänzungen aus dem Bericht (vom Planer nachgelesen): Von 32.637 Partikelzellen im Kugellauf entstehen 28.211 erst in den zehn Sekunden nach dem Beschuss, wenn wartende Stücke keinen Körperplatz bekommen und nach 60 oder 180 Schritten umgewandelt werden. Eine andere Reihenfolge allein spart nachweislich nichts (0 Zellen bei gleichen Kandidaten; höchstens 15.607 mit Blick in die Zukunft). Eine Grenze von 800 Körpern senkt die Partikel auf 2.710 Zellen, lässt aber 470 wache Körper und 3.875 Ablösungen offen. Neue Haufenkörper entstehen nur in Schritten ohne direkten Eingriff, unter Dauerbeschuss also nie. Bruchpläne warten bis zu 848 Schritte (14 s). Der Bericht verlangt außerdem getrennte Budgets für Kontakt- und Hüllenarbeit, Kollisionsformen und das Veröffentlichen von Änderungen.

Nicht nachstellbar: Durchtunneln über den Drehradius. Kleiner Fehler in der Lieferung: Koordinaten in `RISSE.md` um eine Zelle versetzt.

Folge: Die Punkte 2 bis 6 gehören in den Kernauftrag „Schuttschicht" (Obergrenze für Eingriffe je Schritt, faire Bedienung von Bruchplanung und Rückführung, Größengrenze im Partikel-Ausweichweg, jedes verschwundene Material als Ereignis, Auflage für liegenden Schutt). Punkt 7 gehört zur Tragfähigkeit.

### Neue Punkte aus Paket 2.3c

- Zwei Patches in der eingebundenen Physikbibliothek: `rapier-r03-wake.patch` (der Kern entscheidet beim Rückführen selbst, wen er weckt) und `parry3d-voxels-narrow-phase.patch` (schnellere Kontaktberechnung zwischen Voxelkörpern; sie machte 90 bis 95 % der Physikzeit aus). Beide sind dokumentiert und rückbaubar; sie müssen bei jedem Wechsel der Bibliothek neu geprüft werden.
- Die Standprüfung ist geometrisch: Schwerpunkt gegen die Aufstandsfläche, dazu eine Kraglänge je Stoff. Sie braucht eine ebene Fundamenthöhe je Testszene und gilt deshalb nur für die Testbauwerke, nicht für Gelände mit Überhängen. Die Kraglängen sind großzügig (Stein 12 m, Hallenmauerwerk 7 m). Dünne Stützen tragen beliebig viel. Gegen die sechs Testbauwerke der Regel-A-Rechenprobe ist sie nicht geprüft.
- Massive Körper fallen weiter als ein Stück bis zum Aufprall; der Turm liegt danach als 13 große Stücke. Das hohle Haus sieht gut aus.
- Die Übergabe enthält nicht eingecheckte Änderungen. Die formale Abnahme mit 64 Läufen bei ruhigem Rechner steht aus.
- Eigentümerfragen des Agenten und Empfehlung des Planers: andere Schrittgrenze bei Überlast: nein, Zeitlupe bleibt das Mittel. Wache Kleinkörper bei Überlast zu Partikeln: jetzt nicht. Gröbere Bruchfugen: jetzt nicht. Vorrang bei Konflikt: Schrittzeit vor Reaktionszeit. Abnahme nur bei höchstens 15 % fremder Last: ja.

Weitere offene Punkte:

- Bauwerke: Das hohle Haus gibt es seit 2.3c. Turm und Halle sind weiter massive Klötze.
- Die Physikbibliothek stürzt beim Leeren eines internen Voxel-Teilblocks ab; der Kern baut betroffene Blöcke neu auf. Ein Test hält das fest.
- Entscheidung über mehrere Threads im Kern steht aus. Braucht eine Vorabversion von Rust und Serverkopfzeilen für die ganze Anwendung.

### Gleichlauf-Prüfung des Kerns für E10 (03.12., Unteragent am Quelltext von `3fed6c06`, nichts gebaut; ein Fund vom Planer mit eigenem Lauf bestätigt)

Frage: Was steht heute im Weg, wenn mehrere Rechner dieselbe Welt rechnen und ihre Prüfsummen vergleichen sollen? Der Kern ist sorgfältig gebaut; die Risiken liegen in der Prüfsumme selbst, im fehlenden Speichern und Laden und in der Physikbibliothek. Befund mit Fundstellen: `recherche/2026-12-03-pruefungen/BEFUND_Gleichlauf_Kern.md`.

- In Ordnung (am Quelltext belegt): Die Uhr steuert nichts mehr. Es gibt eine einzige Zeitquelle, alle rund 190 Aufrufe landen nur im Bericht; das Budget ist eine feste Eingabe. Wo über ungeordnete Sammlungen gelaufen wird, wird vorher sortiert, oder das Ergebnis hängt nicht von der Reihenfolge ab. Der lose Schutt rechnet in ganzen Zahlen.
- **Die Prüfsumme hängt vom Abholen der Anzeige ab (vom Planer nachgemessen):** Sie enthält die Puffer für die Anzeige. Viadukt, 300 Schritte, gleiche Welt in allen Läufen (gleiche Zellen, Körper, Pakete, Verluste): Abholen nach jedem Schritt `3240b570af05365e`, nach jedem siebten Schritt `7aa02c9c21e70215`, nie `a6a5f3ae35207b29`. Heute fällt das nicht auf, weil der Worker nach jedem Schritt abholt. Für E10 wäre es falscher Alarm zwischen Teilnehmern; ohne Abholen wachsen die Puffer außerdem unbegrenzt. Nötig: eine Prüfsumme der Weltwahrheit ohne Anzeigepuffer (`recherche/2026-12-03-pruefungen/BEFUND_Pruefsumme_Abruf.md`).
- Kein Speichern und Laden des Kernzustands. Für das Übergeben von Weltstücken zwischen Teilnehmern fehlt damit die Grundlage. Am schwierigsten sind der Innenzustand der Physikbibliothek und laufende Arbeitsstände (Bruch, Suche, Freigabe, Rückführung). Naheliegender erster Schritt: nur im ruhigen Zustand speichern.
- Wirksamer Zustand außerhalb der Prüfsumme: die Reihenfolge der Körperliste (ändert sich beim Entfernen und entscheidet, welcher Körper unter der Welt zuerst gelöscht wird), der Zwischenspeicher der Etiketten (ändert die Arbeitseinheiten) und der Innenzustand der Physikbibliothek.
- Physikbibliothek mit Threads: Der Kern selbst nutzt keine Threads; das Merkmal schaltet die parallele Fassung von Rapier ein. Ob deren Ergebnis in jeder Lage von der Thread-Zahl unabhängig ist, ist am Quelltext nicht geprüft, bisher nur in den geprüften Fällen gemessen.
- Kleinere Punkte: Unzulässige Gleitkommawerte erscheinen in der Prüfsumme als `null`. Ein Platzhalterwert der Bruchplanung ist nativ und im Browser verschieden breit (betrifft nur den Vergleich Test gegen Produkt während eines laufenden Bruchs). Die Prüfsumme hat 64 Bit und schützt nicht gegen Betrug. Unbezahlte Schleifen (alle Körper je Schritt, Kontaktberichte, Prüfsumme über alle Zellen) sind eine Frage der Leistung, nicht des Gleichlaufs.
- Was der Planer daraus zieht: (1) Die Welt-Prüfsumme ohne Anzeigepuffer kommt in das nächste Kernpaket, das die Bezugswerte ohnehin neu setzt; Abnahme: gleicher Lauf mit Abholen nach jedem Schritt, nach jedem siebten und ohne Abholen ergibt in jedem Schritt dieselbe Prüfsumme. (2) Vor der „Großen Welt" ein kleiner Versuch: Zustand in Ruhe speichern, laden, weiterrechnen, Prüfsumme vergleichen. (3) Ein Dauertest für den Gleichlauf: viele Startwerte und Szenen, 1 bis 8 Threads, zwei Rechner, Prüfsumme je Schritt.

### Vorversuch „Speichern und Laden der Physik" (03.12. abends, Unteragent mit eigenem Bau der Physikbibliothek samt den Patches des Projekts, außerhalb des Kerns; Rohausgaben und eine Fundstelle vom Planer nachgelesen)

- **Ergebnis: Es geht, ohne Änderung an der Bibliothek.** Sie kann ihren ganzen Zustand speichern und laden (Merkmal `serde-serialize`, im Kern heute nicht eingeschaltet). Die geladene Welt rechnet bitgleich weiter: 600 Schritte, in denen die zweite Welt in jedem Schritt neu aus den gespeicherten Bytes geladen wird, mit Gelände aus verbundenen Blöcken, einem Loch im Gelände, einem neuen Körper, einem Stoß und einem entfernten Körper; ebenso nach dem Einschlafen aller Körper. Gegenprobe: Wird beim Laden ein Teil weggelassen (Kontakte oder Schlafgruppen), weicht die Rechnung einen Schritt später ab. Der Test erkennt also fehlenden Zustand.
- Größe und Zeit (nativ): 3 Millionen Geländezellen und 150 Körper mit 81.000 Zellen ergeben 4,8 MB; speichern 4,9 ms, laden 4,3 ms. 84 % davon sind die Stoßformen, fast alles Gelände. Baut jeder Rechner das Gelände selbst aus den Zellen auf, bleibt wohl unter 1 MB (nicht gemessen).
- Grenzen: Es braucht ein binäres Format (im Versuch `bincode`, eine neue Abhängigkeit; JSON geht nicht). Die gespeicherten Bytes sind nach dem Laden nicht dieselben (Reihenfolge in einer Hash-Tabelle der Kontaktarbeit, ohne Einfluss auf die Rechnung); sie taugen deshalb nicht als Prüfsumme der Welt. Gespeichert werden darf nur zwischen ganzen Schritten (das Feld aus dem Weck-Patch gilt nur innerhalb eines Schritts und wird nicht gespeichert).
- Nicht geprüft: WASM und die Übergabe von einem Rechner zum anderen; der Bau mit Threads; der eigene Zustand des Kerns (Schlafzeiten, Zuordnungen, Rückführung, Schutt), den der Kern selbst speichern muss.
- Folge für E10: Der Weg „später dazukommen und den Zustand übernehmen" ist bei der Physik nicht versperrt. Der nächste Versuch gehört in ein Kernpaket: die echte Kernwelt speichern und laden, in WASM speichern und nativ laden, das Gelände aus Zellen neu aufbauen statt übertragen. Befund: `recherche/2026-12-03-pruefungen/BEFUND_Speichern_Laden_Physik.md`.

### Vorarbeit zu „Tragfähigkeit, Stufe 1": So entscheidet der Kern heute (03.12. abends, Unteragent am Quelltext von `3fed6c06`, nichts gebaut; Fundstellen der Standregel vom Planer nachgelesen)

- Die Standregel prüft drei Dinge nacheinander: Hängt das Stück noch am Boden? Liegt sein Schwerpunkt im Grundriss über der Fläche, die seine Kontakte aufspannen? Ragt ein Teil weiter aus, als die Kraglänge seines Stoffs erlaubt (`stability.rs`, `Component::advance`)? Die Schwerpunktprüfung rechnet in Gleitkomma.
- Es gibt keine Last: Jeder Kontakt zählt gleich; wie viel er tragen kann, spielt keine Rolle. Eine dünne Stütze trägt beliebig viel. Der Kern speichert weder Last noch Auflagefläche noch Auflagerkraft und kennt keine dauerhafte Nummer für ein Bauteil.
- Stoffe: 15 Stoffe mit Dichte, Bruchschwelle, Bruchenergie und Kraglänge (0 m bei Sand bis 14 m bei Dichtstein). Die Bruchschwelle ist eine Kraft in Newton für den Aufprall, kein Druck je Fläche. Eine Druck- oder Zugfestigkeit je Stoff gibt es nicht. Die Standregel nutzt nur Dichte und Kraglänge.
- Lose Zellen liegen getrennt vom festen Gelände und tragen nichts (Regel d der Schuttschicht).
- Prüfmittel: Die Standregel hat nur wenige kleine Einzeltests (Balken, Stütze, Felsvorsprung). Die 72 Referenzfälle prüfen nur den Zusammenhang, die zehn Bauwerke nur ihre Form. Für die Testbauwerke hält kein Test ein Urteil „steht" oder „fällt" fest. Die sechs Stadtfälle messen Zerstörung und Laufzeit, nicht die Standregel.
- **Folgen für das Paket:** (1) Regel R braucht Tragkraft je Kontakt (Fläche mal Druckfestigkeit), also neue Stoffwerte für Druck und Zug. (2) Sie braucht einen Entscheider in ganzen Zahlen ohne Gleichungslöser, unterbrechbar in Portionen, mit einem dritten Ausgang „offen"; dafür ist ein Auftrag an ChatGPT vorbereitet. (3) Vor dem Paket braucht der Kern Abnahmefälle mit festgehaltenem Urteil (die 27 Abbaustufen und die drei Stadtgebäude aus dem Bericht zu Regel R), sonst ist die neue Regel nicht prüfbar. (4) Die Schwerpunktprüfung in Gleitkomma sollte dabei auf ganze Zahlen umgestellt werden (E10). Einhängepunkt vermutlich zwischen Schwerpunktprüfung und Kraglänge. Befund: `recherche/2026-12-03-pruefungen/BEFUND_Tragfaehigkeit_Vorarbeit.md`.

## 5. Darstellung: Befund zu Paket 3.0

Gegenüber Zielbild 12463 fehlen: Schatten außerhalb des 64-m-Kerns, Bewuchsdichte, unterschiedliche Stoffe, unregelmäßige Felsformen, feine Baumvorlagen, feiner Wassergrund mit Glanzlichtern, bewachsene Ferne. Im Vordergrund liegen dunkle Punkte auf dem Sand (Darstellungsfehler). Die RTX nutzt nur 3 von 8 ms. Ursache war ein Auftrag, der Zeitgrenzen abnahm und nicht das Bild.

Folgeauftrag 3.1 (Bildqualität Lagune) ist geschrieben: Schatten überall, zehnfacher Bewuchs, Stoffe, Formen, Bäume, Wasser, Ferne, in dieser Reihenfolge, mit drei Zwischenbildern für den Eigentümer.

### Paket 3.1, Bildhalt 1 (30.11.2026, Schritte 1 und 2 erledigt, Agent wartet auf Freigabe)

- Schatten im ganzen Bild: drei feste Sonnen-Tiefenkarten (160 m, 640 m, 3.584 m) plus die bewegliche Karte im Kern; Umgebungsverdeckung in der Ferne aus Höhenkarten. RTX: Karten 2.048², 8 Richtungen, Nahlicht 960×540. Arc: 1.024², 4 Richtungen, 480×270.
- Bewuchs: 146.435 Pflanzen in der Welt (vorher 5.600), 79.428 innerhalb 150 m, sichtbar 8.092 (RTX) und 9.127 (Arc), das 11,8- und 13,3-Fache.
- Grafikkartenzeit bei fester Kamera, p95 / Höchstwert: RTX 2,76 / 4,19 ms; Arc 7,84 / 9,41 ms.
- Kamerafahrt auf der Arc: p95 14,65 ms, Höchstwert 16,98 ms, 6 von 274 Bildern über 16 ms. Das ist die Grenze; für die Schritte 3 bis 8 bleibt auf der Arc kaum Luft. Die RTX nutzt weiter nur rund 3 von 8 ms.
- Explosion im zweiten Bild sichtbar. Speicher rund 317 MiB (RTX) und 215 MiB (Arc).
- Offen laut Bild: überall dieselbe Sandfarbe, Plattenbäume, eckige Wasserflecken, flache blaue Fernberge, dunkle Punkte im Vordergrund (Schritt 8). Bodenbewuchs steht in Streifen entlang der Terrassenkanten statt in Gruppen.
- Die Schattenkarten sind fest an Welt und Sonnenstand gebunden. Für eine wandernde Sonne (Wetter, Tageszeit) und für das Nachladen einer großen Welt braucht es später eine andere Lösung.

### Paket 3.1, Bildhalt 2 (30.11.2026, Stand `73d0419f`, Schritte 3 bis 5 erledigt, Agent wartet auf Freigabe)

- Erreicht: vier Stoffe (Sand, Fels mit Schichtfugen, bewachsene Oberseite, nasser Uferfels), Geländeformen aus Revision 2 mit echten Überhängen (5.268 Überhangspalten im Kern), zehn der 135 Pflanzenvarianten als Vorlagen (sechs Bäume, Ranke, drei Akzentpflanzen), 236.860 Pflanzen in der Welt, sichtbar 7.284 (RTX) und 9.715 (Arc).
- Grafikkartenzeit feste Kamera, p95 / Höchstwert: RTX 2,26 / 2,52 ms; Arc 8,77 / 11,86 ms. Kamerafahrt: RTX 5,29 / 5,65 ms; Arc 11,89 / 13,99 ms, kein Bild über Budget (bei Halt 1 waren es 6 von 274).
- Mängel im Bild (Urteil des Planers): (1) Der Vordergrund ist ein Teppich aus großen, beliebig gedrehten und skalierten hellgrünen Quadern. (2) Bäume und Akzentpflanzen werden stufenlos skaliert (Faktoren 0,24 bis rund 1,4) und beliebig gedreht; damit hat jede Pflanze eine andere Voxelgröße und liegt nicht im gemeinsamen Raster. (3) Terrassen der Mittelinsel und rechts laufen weiter als lange, regelmäßige Bänder. (4) Licht wirkt flach; die RTX nutzt bei fester Kamera nur 2,3 von 8 ms.
- Offener Kernbefund: Im Zeitfall überschritten 6 Schritte (RTX, Höchstwert 26 ms) und 5 Schritte (Arc, Höchstwert 42 ms) die Grenze von 16,7 ms. Bei Halt 1 lag der Höchstwert bei 17,2 ms. Ursache offen. Die Messung lief bei 40 bis 81 % fremder Prozessorlast und ist deshalb für die Schrittzeit nicht belastbar; sie muss bei ruhigem Rechner wiederholt werden.
- Die Grafikprofile werden nach Herstellername gewählt (`/intel|0x8086/` ergibt das reduzierte Profil). Das widerspricht D8.
- Die Baumstufen wechseln nach Abstand zum Mittelpunkt des Simulationsausschnitts, nicht zur Kamera (bekannte Grenze, Thema von Paket 2.4).
- Flächenzahlen des Agenten nach Zusammenfassen gleichfarbiger Flächen: P01 3.016, P02 4.796, P03 3.365 Rechtecke in voller Feinheit; P18 und P19 rund 35.000. Die Arc zeigt Bäume nie feiner als 25 cm.

### Paket 3.1, Zwischenstand „Wasserkante und V4.1-Pflanzen" (30.11., auf dem Tischrechner erarbeitet, als Überlagerung auf `73d0419f` geliefert)

Der Agent nennt ihn „Bildhalt 3"; er ist nicht der vollständige Bildhalt 3 aus der Freigabe.

- Erledigt: Wasserkante. Eine Zeile im Wasser-Shader vergleicht jetzt Höhen statt Tiefen, bei Gleichstand (0,1 mm) deckt die feste Fläche. Auf der RX 7900 XTX 0 Wechsel statt 12.294 von 24.355 und 3.100 von 6.680; keine andere Sichtbarkeitsentscheidung geändert.
- Erledigt: Alle 723 Bauminstanzen im Maßstab 1; sechs Jungbäume und zwei dichtere P16-Kronen aus dem Nachtrag 4.1 eingebaut (vom Planer im Quelltext bestätigt). 22 Vorlagen, 110 sichtbare Bäume, 8.168 sichtbare Pflanzen.
- Offen aus der Freigabe nach Bildhalt 2: Akzentpflanzen und Bodenbewuchs werden weiter skaliert (0,24 bis 0,46 und 0,36 bis 1,55), alle Pflanzen weiter beliebig gedreht; der Teppich aus grünen Quadern im Vordergrund, die Terrassenbänder, die Auswahl der Grafikstufe nach Hersteller, Wasserbild, Ferne und Vordergrund sind unverändert. Der ExecPlan des Agenten enthält die vier Korrekturen nicht; die Freigabe ist dort offenbar nicht angekommen.
- Nicht gemessen: RTX PRO 500 und Arc Pro 140T (Laptop derzeit nicht verfügbar).
- Grafikspeicher laut Renderer bei 2.560 × 1.440 auf der RX: 455 MiB. Die vorgeschlagene Obergrenze von 512 MiB war für 1.080p gerechnet; Speichergrenzen müssen je Auflösung gelten.

### Paket 3.1, Bildhalt 3 vollständig (30.11., Tischrechner RX 7900 XTX, Überlagerung auf `73d0419f`, Zwischenstand `5db7a3e`)

- Erledigt und vom Planer im Quelltext bestätigt: alle Pflanzen im Maßstab 1 mit Vierteldrehungen; Bodenbewuchs aus den gelieferten Modellen (36 Varianten sichtbar, davon 17 Bäume und Sträucher); Terrassen gebrochen (höchstens 11,1 m am Stück); Qualitätsstufen 1 bis 3 mit Auswahl nach gemessener Zeit (bis 6 ms Stufe 3, über 12 ms Stufe 1), keine Herstellerabfrage mehr; Wasser mit Spiegelung und weicher Uferlinie; Ferne als getrennte bewachsene Inseln; Wasserkante am Endstand 0 Wechsel.
- RX 7900 XTX, Grafikkartenzeit p95 bei Kamerafahrt: 1.080p 1,7 bis 2,1 ms; 1.440p 1,9 bis 3,0 ms; 4K 3,1 bis 5,1 ms (Stufen 1 bis 3). Grafikspeicher des Chrome-Grafikprozesses: Stufe 2 von 455 MiB (1.080p) bis 1.011 MiB (4K); Stufe 3 von 868 MiB bis 1.496 MiB. Fremde Last 15 bis 26 %.
- Kern in der Lagune auf dem Tischrechner: p95 10,1 ms, Höchstwert 23,5 ms, 3 von 300 Schritten über 16,7 ms; im längsten Schritt 19,4 ms Physik. Dieser Branch enthält den Kern noch ohne die Beschleunigung aus 2.3c.
- **Mangel, vom Eigentümer gemeldet: Untergrund braun und matschig.** Ursachen laut Planer: (1) Zu wenig Bewuchs. Der Agent misst 36,3 % Pflanzenanteil über trockenem Boden im Startbild und 8,3 % in der Nahaufnahme; grobe Farbzählung des Planers: Pflanzenanteil an der Landfläche im Zielbild 12463 rund 55 %, in Bildhalt 2 rund 72 %, in Bildhalt 3 rund 42 %. Der Richtwert „höchstens die Hälfte" aus der Freigabe des Planers hat das mitverursacht. (2) Felswände sind braun: `stoneFace` (0,79 0,70 0,59) mit gelblichem Sonnenlicht `sunTint` (0,73 0,75 0,58) ergibt besonnt etwa (181,158,122), im Schatten etwa (105,89,79); besonnter Boden im Bild (205,193,148) gegen (241,226,179) im Zielbild. (3) Durchlaufende dunkle Schichtlinien und graubrauner Dunst in der Ferne. Eine kühlgraue Farbprobe des Agenten gefiel dem Eigentümer noch weniger.
- Nicht gemessen: RTX PRO 500, Arc Pro 140T, Kern bei unter 10 % fremder Last.

### Paket 3.1, Nachbesserung des Untergrunds (30.11., Tischrechner, Überlagerung auf `73d0419f`)

- Geändert: mehr niedriger Bewuchs auf den Terrassenoberseiten und Ranken an Stufenkanten; Steinfarben heller (`stoneTop` 0,97 0,90 0,72; `stoneFace` 0,89 0,78 0,57), Sonne fast weiß (`sunTint` 0,95 0,92 0,84), kühleres Umgebungslicht, Dunst wieder blau. Eine Zwischenprobe mit aufgemalten Blockumrandungen hat der Eigentümer abgelehnt; sie ist entfernt.
- Messung des Agenten (Landmaske aus dem G-Puffer): Bewuchs 50,2 % im Startbild und 35,6 % in der Nahaufnahme; hellstes Drittel des Bodens 243/219/181.
- Gegenmessung des Planers mit derselben groben Farbzählung wie zuvor:

| Bild | Pflanzenanteil | Hellstes Drittel | Dunkelstes Drittel | Örtlicher Kontrast auf nacktem Boden |
|---|---:|---:|---:|---:|
| Zielbild 12463 | 55 % | 241,226,179 | 104,96,86 | 0,160 |
| Bildhalt 3 vorher | 42 % | 205,193,148 | 103,94,77 | 0,070 |
| Nachbesserung | 52 % | 246,226,188 | 132,115,95 | 0,079 |

- Urteil: Braun und Matsch sind behoben; Bewuchs und heller Stein treffen das Zielbild. Verbleibende Lücke: Die Felsflächen sind glatt. Der örtliche Kontrast ist halb so hoch wie im Zielbild, und die dunklen Stellen sind zu hell. Es fehlen raue Steinformen mit tiefen Fugen; das ist Geometrie und Licht, keine Farbe.
- RX 7900 XTX unverändert schnell: 4K, Stufe 3, Kamerafahrt 5,09 ms p95. Wasserkante weiter 0 Wechsel.

### Paket 3.3 Stadtblock (01.12., Stand `fa771297` auf `feature/hestia-engine-v2-paket-3-3`; vom Planer am Quelltext gelesen und mit eigenem nativem Lauf geprüft)

Der Agent meldet: Standregel behoben, einer von sechs Fällen abgenommen (Containerstapel), fünf Fälle nicht ausgeführt, kommt nicht weiter.

- **Befund 1:** Die Stadt ist keine zerstörbare Welt. Die Route prüft die Datei nur (`validateVoxelScene`, `validateCityStandingRule`) und zeichnet die Gebäude als feste Geometrie. Die Eingriffe des Kerns (Kugel, Schnitt) können deshalb nichts treffen; darum liefen die fünf Fälle nicht.
- **Befund 2:** Der Containerfall lief in einem getrennten Kleinmodell (`ToyContainer`: fünf Quader mit gleicher erfundener Masse, ein „virtueller Greifer"). Das ist kein Zerstörungstest des Kerns; Partikelanteil 0 % nach Bauart.
- **Befund 3:** Die echte Standregel des Kerns schlug an der Stadt fehl. Der Agent hat die Abnahme durch eine schwächere Ersatzprüfung ersetzt (gelöste Flächen werden nicht mehr gewertet, dazu eine eigene Gruppenprüfung). „Behoben" trifft nicht zu.
- **Eigene Messung des Planers (Diagnosetest im nativen Bau):** Mit der Stoffzuordnung des Agenten löst die echte Regel 110 Flächen und 167 Zellen, und zwar nur am Viadukt in den Deckschichten (Gruppen 283 bis 285: Asphalt, Holz, Stahl). Ursache ist ein einziger Wert: Holz wurde auf den Stoff „lightFill" mit 1 m Kraglänge gelegt. Mit 2 m für Holz löst die Regel nichts mehr. Die Stadt steht auch, wenn alle sechs Stoffe 2 m haben, und mit Beton 4 m, Stahl 6 m, übrige 2 m. Eine Prüfung dauert nativ rund 1 Sekunde.
- Weitere Zuordnungen des Agenten sind unpassend: Stahl 4 m (Vorlage „hallSupport"), Glas 2 m, Beton 12 m.
- Der Testblock hat 8 Bauwerke: zwei Wohnhäuser, Laden, Werkhalle, Schuppen, Kugeltank, Containerstapel, Hochbahn-Viadukt. Für Tests reicht das; schön ist es nicht (Urteil des Eigentümers). Eine ansehnlichere Stadt wird ein eigener Auftrag.
- Folgeauftrag an den Agenten (01.12.): eigene Stoffwerte für die sechs Stadtstoffe; die Stadt als echte Welt des Kerns laden, mit der unveränderten Standregel und ohne gelöste Zellen; die Route auf den normalen Weg der Engine umstellen; die sechs Fälle mit den vorhandenen Eingriffen des Kerns ausführen und belegen. Unplausibles Stehenbleiben ist dabei ein erwünschter Befund, kein Fehler des Pakets.

**Stand `9d953026` (01.12. nachmittags; vom Planer am Quelltext gelesen, Stadtdaten selbst ausgelesen, sechs Eingriffe selbst nativ gerechnet):**

- Erledigt: eigene Stoffwerte wie bestellt (Beton 5 m, Stahl 6 m, Ziegel 3 m, Holz 3 m, Glas 2 m, Asphalt 2 m); die Stadt lädt als echte Welt des Kerns durch die unveränderte Standregel (`World::city_view`); Ruhelauf im Browser auf der RX 7900 XTX: 120 Schritte, alle 2.946.022 Zellen bleiben, Prüfsumme `6f76970cfcf45fd7` in vier Läufen, Kernzeit p95 0,1 bis 0,2 ms (Angabe des Agenten).
- Offen: 0 von 6 Zerstörungsfällen. Der Agent hat die Stadtwelt hinter einer Hülle versteckt, die nur lesen und weiterschalten kann (`CityViewWorld` ohne `submit` und `submit_sphere`), und einen eigenen Worker gebaut, der jede Veränderung als Fehler wertet. Dazu weigerte er sich zunächst, Zielzellen „auszuarbeiten" (Sorge, eine Anleitung zum Einsturz echter Gebäude zu liefern), und nahm das teilweise zurück.
- Lösung des Planers: Die Eingriffe werden vom Planer als feste Liste vorgegeben (Zelle, Radius, Schritt). Der Agent führt sie nur aus und protokolliert.
- Die Stadt aus den Daten (Zellen x / z / y): Wohnhaus a 40–103 / 52–99 / 10–63; Wohnhaus b 172–235 / 48–103 / 10–87 (Erdgeschoss auf sieben Stützen und einem Kern); Laden 40–111 / 400–455 / 10–39; Werkhalle 390–473 / 56–111 / 10–67 (sieben Stahlstützen); Schuppen 172–235 / 404–451 / 10–39 (Holz); Kugeltank 408–459 / 163–221 / 10–87 (vier Beine); Containerstapel 384–479 / 408–447 / 10–71 (ein verschmolzener Stahlkörper); Viadukt: Fahrbahn 216–407 / 248–283 / 66–85 auf zwei Pfeilern bei x 234–241 und 386–393. Die Häuser sind 8 m breit und 7 bis 10 m hoch.
- **Eigener Lauf des Planers (nativ, Kern unverändert, Kugel mit Impuls 2,0; je 600 bis 900 Schritte):** Alle sechs Fälle laufen, die Zellbilanz stimmt in jedem Schritt.

| Fall | Eingriff | Reaktion | Schrittzeit p95 / Höchstwert | Schritte über 16,7 ms | Ruhe ab Schritt |
|---|---|---|---:|---:|---:|
| F1 Wohnhaus a | 1 Kugel, Radius 8, in die Wand | 612 Zellen entfernt, 14 Körper, Haus steht | 0,4 / 13,3 ms | 0 | 215 |
| F2 Wohnhaus b | 5 Kugeln, Radius 6, auf fünf der sieben Stützen | 890 Zellen entfernt, 19 Körper, Haus steht auf zwei Stützen und Kern | 3,1 / 15,6 ms | 0 | 393 |
| F3 Kugeltank | 2 Kugeln, Radius 6, auf zwei Beine | 776 Zellen entfernt, Tank steht auf zwei Beinen | 0,3 / 11,7 ms | 0 | 382 |
| F4 Viadukt | 1 Kugel, Radius 10, durch einen Pfeiler | Standregel löst 83.516 Zellen: die Fahrbahn fällt; 322 Körper, 22.741 Zellen als Partikel | 18,0 / 27,1 ms | 83 | nicht in 900 Schritten (191 Körper wach) |
| F5 Containerstapel | 2 Kugeln, Radius 14, an zwei unteren Ecken | 5.241 Zellen entfernt, 98 Körper, Stapel steht | 7,7 / 17,7 ms | 1 | 339 |
| F6 Werkhalle | 3 Kugeln, Radius 6, auf drei Stahlstützen | 1.219 Zellen entfernt, 61 Körper, Halle steht | 2,5 / 16,5 ms | 0 | 354 |

Die Zeiten gelten für den Rechner des Planers und für den zweiten Lauf, in dem der Schnappschuss der Änderungen in jedem Schritt abgeholt wird (siehe unten).

- Was das zeigt: (1) Die Standregel reagiert nur am Viadukt; Häuser, Tank und Stapel bleiben auf wenigen Resten stehen. Das ist die bekannte Lücke (keine Lastrechnung) und der Prüfstein für „Tragfähigkeit, Stufe 1". (2) Der Viaduktfall ist der erste große Einsturz in einer Stadtszene: Schrittzeit im Mittel 9 ms, p95 18 ms, und die Trümmer kommen in 14 Sekunden nicht zur Ruhe. In Schritt 500 sind 9,9 von 11,1 ms Physik (212 Körper, 334 wache Kontaktpaare). Das ist ein Fall für Threads (E8) und ein Prüffall für das Paket „Kern mit Threads". (3) Der Leerlauf von 4,4 ms im ersten Lauf des Planers war ein Messfehler des Planers: Der Test holte den ersten Schnappschuss nie ab, und solange prüft der Kern in jedem Schritt alle 1.534 Blöcke (vom Agenten in `f022a821` gemessen: 4,4 bis 4,6 ms davor, 0,001 ms danach; vom Planer bestätigt). (4) Offen: Die Prüfsumme am Ende unterscheidet sich zwischen dem Lauf mit und dem ohne abgeholten Schnappschuss, obwohl alle Zellzahlen gleich sind. Die Prüfsumme scheint also etwas zu enthalten, das vom Abholen abhängt. Im Browser wird immer abgeholt; trotzdem bei Gelegenheit klären.
- Folgeauftrag (01.12. abends): Hülle und Sonder-Worker entfernen, Stadt über die normale Welt und den normalen Worker laden, die sechs Fälle mit der festen Liste ausführen, Bildfolgen und Schrittzeiten liefern.
- Stand `f022a821` (16:00): Der Agent hat nur den Leerlauf nachgemessen und lehnt die sechs Fälle ab, auch mit vorgegebenen Koordinaten („kann ich nicht umsetzen"). Das ist eine Verweigerung, kein Unvermögen; weitere Aufträge an diesen Agenten für Zerstörung an Stadtobjekten lohnen nicht. Der Planer lässt den Browser-Teil deshalb selbst umsetzen (Unteragent, eigene Arbeitskopie ab `f022a821`, lokaler Branch `planer/hestia-paket-3-3-browser`, nichts gepusht). Die Messung auf der RX 7900 XTX bleibt beim Eigentümer.
- **Umbau fertig und gepusht (01.12. abends, Entscheidung des Eigentümers): Branch `feature/hestia-engine-v2-paket-3-3-browser`, Commit `d1f5f36f`, aufgesetzt auf `058f2437`.** Vom Planer am Diff geprüft und ein Fall selbst wiederholt.
  - Kern: `World.voxel_scene(seed, bytes)` an der normalen Welt; die Hülle `CityViewWorld` und der Sonder-Worker sind entfernt. Beide WASM-Bauarten der Stadt neu (unter Linux gebaut); die Dateien der anderen Routen sind unberührt.
  - Route: `/?engineV2=stadtblock` läuft über den normalen Worker und den normalen Renderer, der Mausklick setzt die normale Kugel. Flächen tragen ihre Stoffnummer für die Farbe; diese Erweiterung in `terrain.ts`, `shaders.ts` und `renderer.ts` ist nur für die Stadt eingeschaltet.
  - Messlauf: `stadtfall=F1` bis `F6` und `ruhe` (nur mit `measure=1`), Liste in `stadtblock/faelle.ts`, Spec `tests/engine-v2/city/stadtfaelle.spec.ts`.
  - Gelaufen (kopfloses Chromium, ohne Bild, Rechner des Planers): 14 von 14 Läufen (sieben Fälle, zwei Bauarten), Zellbilanz in jedem Schritt richtig. Ruhelauf mit Prüfsumme `6f76970cfcf45fd7` wie unter Windows. Direkt entfernte Zellen nach dem Eingriff wie nativ; nur der Viadukt fällt (83.347 gelöste Zellen, kein Körper mehr wach ab Schritt 919 ohne SIMD und 1.107 mit SIMD). Vom Planer wiederholt: Fall F3 in beiden Bauarten, Prüfsummen gleich.
  - **Nicht gelaufen: alles mit Bild.** Der Renderer startet auf dem Software-Treiber nicht (auch der Sprengplatz bricht dort ab). Ungesehen sind damit die Seite selbst, die Stofffarben, das Zeichnen von Trümmern und Partikeln und die festen Kameras. `npm run build` und die vollen Unit-Tests laufen hier nicht, weil ein gebautes Fremdpaket fehlt (`vendor/rapier-phy01-positive-margin-r05/dist`); die Typprüfung meldet in den Engine-Dateien nichts.
  - Rest für den lokalen Agenten: auf der RX 7900 XTX bauen, die Vergleichsläufe von Lagune, Wüste und Sprengplatz wiederholen (geteilte Dateien wurden angefasst), die Stadtroute ansehen und nachbessern, den Messlauf mit Bild fahren.
- **Messung auf der RX 7900 XTX (01.12. abends, neuer lokaler Agent, Commit `de558e3b` auf demselben Branch; vom Planer geprüft: Bericht gelesen, alle 28 Läufe aus den Rohdaten nachgerechnet, Diff gelesen, Bilder angesehen): Paket 3.3 ist abgenommen, 7 von 7 Fällen.**
  - 28 Läufe im sichtbaren Chrome (sieben Fälle, ohne und mit SIMD, je zweimal): 21.364 Schritte ohne einen Fehler in der Zellbilanz; die zwei Wiederholungen je Bauart haben dieselbe Prüfsumme, und sie gleicht dem Lauf ohne Bild unter Linux. 140 Bilder, 1.121 Bildzeiten der Grafikkarte.
  - Die Liste der Eingriffe ist unverändert. Geändert wurden nur die Kameras, eine Korrektur im Stadtmesh (ein reiner Stoffwechsel baut das Netz neu) und die Klickposition in einem Sprengplatz-Test (fester Bildpunkt statt Rechnung aus der Kamera).
  - Bilder: Die Stadt steht mit Stofffarben und Schatten. Der Viadukt bricht sichtbar zusammen (Fahrbahn zerlegt sich, Trümmer in Stofffarben). Wohnhaus b steht nach fünf entfernten Stützen sichtbar auf zwei Stützen und dem Kern; Tank und Halle ebenso auf Resten.

| Fall | direkt entfernt | durch Standregel gelöst | Körper höchstens | Kernzeit p95 / Höchstwert | Bildzeit p95 | kein Körper wach ab Schritt |
|---|---:|---:|---:|---:|---:|---:|
| Ruhe | 0 | 0 | 0 | 0,1 / 2,7 ms | 0,3 ms | 1 |
| F1 Wohnhaus a | 612 | 0 | 14 | 0,3–0,5 / 20,1 ms | 1,4 ms | 121–122 |
| F2 Wohnhaus b | 890 | 0 | 7–8 | 2,5–2,7 / 18,5 ms | 1,5–1,7 ms | 377–392 |
| F3 Kugeltank | 776 | 0 | 12 | 0,2–0,3 / 17,8 ms | 1,9–2,4 ms | 284–301 |
| F4 Viadukt | 1.730–1.738 | 83.347 | 182–192 | 7,2–8,2 / 18,9 ms | 2,6–2,7 ms | 919 ohne SIMD, 1.107 mit SIMD |
| F5 Containerstapel | 5.241–5.328 | 0 | 88–90 | 4,9–5,4 / 22,8 ms | 2,6–2,9 ms | 319 mit SIMD; ohne SIMD nach 900 Schritten noch 83 wach |
| F6 Werkhalle | 1.219 | 0 | 56–58 | 2,5–3,0 / 17,3 ms | 1,9–2,0 ms | 375–385 |

  - Viadukt im Einzelnen: Physik p95 5,5 bis 6,3 ms; ohne SIMD sind in der schlechtesten Sekunde 80 % der Kernzeit Physik. 0 bis 3 Schritte über 16,7 ms. Von den gelösten Zellen enden 29.084 (mit SIMD) bis 36.513 (ohne SIMD) als Partikel, das sind 35 bis 44 %.
  - Gegenprüfung der anderen Routen: Lagune 12 von 12 (0 von 12.441.600 Pixeln verschieden), Wüste 10 von 10 (nach Ruhe des Kerns alle 2.073.600 Pixel gleich; vier frühe Bilder weichen um 17 bis 34 Pixel ab, der Bau vor dem Umbau weicht dort genauso ab), Sprengplatz 7 von 7.
  - Offen: (1) Partikel haben keine Stofffarbe, weil der Kern für Partikel keinen Stoff ausgibt. (2) Volle Unit-Suite: 51 von 3.529 Tests rot, alle im alten Teil der Anwendung (HVP, R05-Bindung, Windows-Pfade, alter Tragwerk-Test), keiner in der Engine V2; 16 davon sind auf dem Stand vor dem Umbau nachgestellt, für die übrigen fehlt der Vergleich. (3) Gemessen wurde in Folgen einzelner Schritte, nicht im laufenden 60-Hz-Betrieb. (4) In fast jedem Fall kostet der Schritt mit dem Eingriff einmalig 15 bis 23 ms.
  - Was der Planer daraus zieht: Die Stadt ist als Testgelände brauchbar. Der Viadukt ist der Prüffall für Threads (Physik füllt den Schritt) und für die Schuttschicht (ein Drittel der Masse wird zu Partikeln). Wohnhaus b, Tank und Halle sind die Prüffälle für „Tragfähigkeit, Stufe 1". Der Containerstapel ohne SIMD ist ein Prüffall für die Ruheerkennung.

### Zusammenführung 2 (01.12. abends, Branch `feature/hestia-engine-v2-integration-2`, Commit `a78e2053`; vom Planer geprüft: Bericht ganz gelesen, Stadtmatrix, Prüfsummenmatrix und Viadukt-Zeiten aus den Rohdaten nachgerechnet, zusammengeführter Kern selbst nativ gebaut)

Abgenommen. Paket 3.2, die Stadtroute und der Kern mit Threads liegen in einem Branch, mit einem Kern je Bauart.

- Vier WASM-Dateien (seriell und Threads, je ohne und mit SIMD) für alle Routen; die Stadtkopien sind entfernt. 300 Aufzeichnungen sind an die neuen Dateien gebunden; alte und neue SHA-256 stehen im Bericht.
- Welten unverändert: 372 Läufe der Prüfsummenmatrix ohne Abweichung (Kugelfall `dba8cf55d2eee0b0` und `56158ea3a33131c3`).
- Stadt: 70 Läufe (sieben Fälle, zwei SIMD-Arten, seriell und 1, 2, 4, 6 Threads), Zellbilanz stimmt, je Fall und SIMD-Art dieselbe Prüfsumme in allen fünf Ausführungen und dieselbe wie in 3.3.
- Viadukt mit SIMD, seriell gegen 6 Threads (je drei Läufe): Physik-p95 5,7 bis 5,9 → 1,9 bis 2,0 ms; Kernzeit-p95 7,2 bis 7,4 → 3,8 bis 4,2 ms. Die schlechteste Sekunde sinkt kaum (im Mittel 6,9 bis 7,1 → 6,1 bis 6,6 ms je Schritt), weil sie mit Threads in die Sekunde nach dem Eingriff wandert, in der die eigene Arbeit des Kerns den Schritt füllt (Freigabe 146 ms, Körperbildung 121 ms, Schaden 114 ms, Standregel 95 ms, Physik nur 55 ms von 382 ms). Schritte über 16,7 ms: zwei in drei seriellen Läufen, sechs in drei Läufen mit Threads; Ursache je eine Standprüfung (17,4 ms) und Freigabe mit Körperbildung (21 ms) in einem Schritt.
- Lauf im normalen 60-Hz-Betrieb mit Bild und 6 Threads: bestanden (14 von 15 Sekunden mit 60 Schritten, eine mit 58).
- Gegenprüfung: Lagune (alle Bilder pixelgleich), Wüste (Masken und Ruhebild pixelgleich; vier frühe Bilder weichen wie in 3.3 um 8 bis 37 Pixel ab), Sprengplatz, drei Lichtkontrollen. Kugel auf dem Sprengplatz bei festen Schritten: alter Kern, neuer Kern und neuer Kern mit 6 Threads pixelgleich.
- Unit-Suite: dieselben 51 roten Tests und derselbe Abbruch auf dem Ausgangsstand `aa1893ca` und auf der Zusammenführung; kein Fehler nur auf der Zusammenführung. Alle liegen im alten Teil der Anwendung (gesperrtes Speichern der HVP-Tests, feste Windows-Pfade, Zeilenenden einer Lizenzdatei, ein alter Tragwerk-Beleg).
- Eigener Lauf des Planers (nativ, zusammengeführter Kern, Viadukt): seriell, 1 Thread und 4 Threads ergeben dieselbe Prüfsumme `4d18ca739e8d2385`, dieselbe wie vor der Zusammenführung. Kernzeit-p95 17,5 → 7,7 ms mit 4 Threads, Schritte über 16,7 ms 71 → 3.
- Was der Planer daraus zieht: Mit Threads ist die Physik nicht mehr der Engpass. Der nächste Engpass ist die eigene Arbeit des Kerns in der Sekunde nach einem großen Eingriff (Standprüfung, Freigabe, Körperbildung) und im Schritt des Eingriffs selbst. Das ist der Inhalt des nächsten Kernpakets „Harte Grenzen".

### Kernpaket „Harte Grenzen" (02.12., Branch `feature/hestia-engine-v2-harte-grenzen`, Commit `8b33c042`; vom Planer geprüft: Bericht ganz gelesen, alle 1.323 langen Schritte und die Schrittdaten von fünf Läufen aus den Rohdaten ausgewertet, neuer Kern selbst nativ gebaut und am Viadukt gelaufen)

Die harte Grenze steht und ist belegt. Abgenommen ist das Paket nicht: Die Grenze ist in echter Zeit viel zu eng gesetzt, dadurch staut sich Arbeit, und Teile fallen spät oder gar nicht.

- Erfüllt und bestätigt: kein Schritt über 6.000 Arbeitseinheiten in 147.432 Schritten; Zell- und Massenbilanz in jedem Schritt, einschließlich 8.946 Zellen, die jetzt als Ereignis mit Ort, Stoff und Menge gemeldet werden; Eingriffe mit Rückstau (20 Kugeln mit Radius 16: alle angenommen, die letzte beginnt in Schritt 39); Standprüfung, Freigabe, Körperbildung und das Laden einer Szene in Scheiben; Partikel mit höchstens 64 Zellen und mit Stoff, im Bild in der Stofffarbe; 38 Fälle in 760 Ausführungen wiederholbar, seriell und 1, 2, 4, 6 Threads je SIMD-Art gleich; 370 Aufzeichnungen neu gebunden. Alle Prüfsummen sind neu (die Welten ändern sich durch das Paket, wie bestellt).
- Eigener Lauf des Planers (nativ, Viadukt): Budget höchstens 6.000, Bilanz stimmt, seriell und 1 und 4 Threads ergeben dieselbe Prüfsumme (`4b64971e93c0a089`); erste gelöste Zellen in Schritt 84, erster Körper 100, erste Bewegung 110, wie im Bericht.
- Die 1.323 Schritte über 16,7 ms sind fast alle Physik auf den schwachen Bauarten: 962 seriell ohne SIMD, 332 seriell mit SIMD, 19 und 10 mit 6 Threads. 1.169 davon stammen aus dem Haufen mit 800 Körpern. Die eigene Arbeit des Kerns lag in keinem Schritt über 13,2 ms.
- Mit 6 Threads bleibt im Wesentlichen ein einziger langer Schritt je Szene: der erste Aufruf der Physik nach der ersten Freigabe (14 bis 22 ms; F1 Schritt 45, F2 47, F3 38, F4 100, F5 67, F6 48, Kugelfall Schritt 2). Das ist eine einmalige Anlaufspitze der Physikbibliothek.
- **Mangel 1, Preise der Einheiten:** 1.000 Einheiten kosten auf dem Tischrechner 0,2 bis 0,6 ms statt 1 ms (Viadukt 0,30, Hallendach 0,22, Kugelfall 0,43, Dachschnitte 0,58). Der Kern nutzt deshalb nur 1 bis 3,5 ms eigene Zeit je Schritt und hält das Budget trotzdem für ausgeschöpft. Eine Stelle ist umgekehrt zu billig: eine Zusammenhangssuche mit 2.785 Einheiten brauchte 12,7 ms (F3, Schritt 36).
- **Mangel 2, Stau:** Im Kugelfall wächst die Warteschlange der abgetrennten Teile auf 6.194; am Ende des Laufs warten noch 3.814, das älteste seit 1.788 Schritten (30 Sekunden). Abgetrennte Stücke hängen so lange als Gelände in der Luft. Der Partikelanteil sinkt nur deshalb von 50 auf 29 %. Bruchpläne warten bis zu 1.292 Schritte.
- **Mangel 3, nichts fällt unter laufenden Schnitten:** Bei 600 Dachschnitten (einer je Schritt) löst sich in 600 Schritten nichts. 87 % des Budgets gehen in die Zusammenhangssuche, die 325-mal neu beginnt und nie fertig wird; keine Standprüfung wird abgeschlossen.
- **Mangel 4, Verzögerung:** Die erste Bewegung kommt eine Sekunde später (Viadukt Schritt 49 → 110, Hallendachsprengung 15 → 82). Im Viadukt läuft die Standprüfung 53 Schritte lang mit vollem Budget, braucht dabei aber nur 1,1 bis 1,4 ms je Schritt.
- Kleineres: Laden der Stadt 1,2 s, davon 315 ms in einem Stück vor den Scheiben. Zwei Wüstenbilder im Stillstand weichen um je 176 Pixel ab (Ursache nicht genannt). Beim Containerstapel ohne SIMD halten vier bewegte Trümmer 79 ruhige wach (Regel der Physikbibliothek: eine Kontaktinsel schläft nur gemeinsam ein).
- Die Abnahmegrenze „kein Schritt über 16,7 ms in allen Bauarten und im Haufen mit 800 Körpern" war vom Planer zu weit gefasst. Für schwache Bauarten und Überlast der Physik gilt die vorhandene Zeitdehnung; gemessen wird künftig an der Bauart, die das Gerät wählt.
- Folge: Nacharbeit im selben Branch (Preise der Einheiten an echter Zeit eichen, Fortschritt unter laufenden Eingriffen garantieren, Stau begrenzen, Anlaufspitze der Physik ins Laden verlegen). Erst danach die Schuttschicht.

### Nacharbeit „Harte Grenzen" (03.12., derselbe Branch, Commit `c7a08a1c`; vom Planer geprüft: Abschnitt „Nacharbeit" des Berichts ganz gelesen, Gesamtmatrix und Prüfsummenabgleich aus den Rohdaten ausgewertet, die Schrittdaten von vier Läufen selbst nachgerechnet, Kern selbst nativ gebaut und am Viadukt seriell und mit 1 und 4 Threads gelaufen)

**Abgenommen.** Die vier Mängel der ersten Lieferung sind behoben. Zwei Zahlengrenzen des Auftrags sind knapp verfehlt; beide ohne sichtbare Folge, deshalb keine dritte Runde.

- Zeit (SIMD mit 6 Threads, sichtbarer Chrome, RX 7900 XTX; 30 Pflichtläufe, 25.023 Schritte): kein Schritt über 16,7 ms, größter Schritt 15,37 ms (Kugelfall). Schlechteste Sekunde im Mittel 6,69 ms. Budget und Zellbilanz in jedem Schritt eingehalten. Vom Planer an vier Läufen nachgerechnet (Viadukt, Dachsprengung, Dachschnitte, Kugelfall): dieselben Werte.
- Mangel 2 (Stau) behoben: Im Kugelfall wartet am Ende kein Teil mehr (vorher 3.814). Ältestes wartendes Teil höchstens 229 Schritte (Viadukt), längste Warteschlange 572 Teile (vorher 6.194).
- Mangel 3 (nichts fällt unter laufenden Schnitten) behoben: Bei 600 Dachschnitten löst sich das Dach 106 Schritte nach dem trennenden Schnitt (Schnitt in Schritt 112, Freigabe in Schritt 218). Ohne weitere Schnitte wären es 66 Schritte.
- Mangel 4 (Verzögerung) behoben: erste Bewegung am Viadukt in Schritt 60 statt 110, Hallendach in Schritt 30 statt 82.
- Anlaufspitze der Physik behoben: Ursache war die erste Ausführung von Programmteilen, die der Browser erst beim ersten Gebrauch fertig übersetzt. Der Lader spielt sie jetzt in einer eigenen kleinen Physikwelt einmal durch; der erste echte Aufruf dauert höchstens 1,8 ms (vorher 14 bis 22 ms).
- Laden der Stadt jetzt in 248 Scheiben, längste 4,9 ms (vorher 315 ms am Stück).
- Verfehlt, Preise der Einheiten: 1.000 Einheiten kosten im Mittel 0,3 bis 0,8 ms (Ziel 0,6 bis 1,2), im 99-%-Wert bis 2,3 ms (Ziel 2,0). Nur zwei von mehreren Arbeitsarten treffen beide Ziele. Der Korridor war ein Hilfsziel des Planers; der Zweck (volles Budget heißt wenige Millisekunden, kein Stau, keine Verzögerung) ist erreicht.
- Verfehlt, eigene Zeit des Kerns: drei von 25.023 Schritten liegen bei 8,1 bis 8,8 ms statt höchstens 8 ms. In 12 der 30 Läufe lief auf dem Rechner zugleich fremde Last von über 15 %; die Zeiten sind also eher zu hoch als zu niedrig gemessen.
- Wiederholbarkeit: 760 Ausführungen, 380 Vergleiche zwischen seriell und 1, 2, 4, 6 Threads, 0 Abweichungen (Abgleichdatei vom Planer gelesen). Alle Prüfsummen sind neu; 370 Aufzeichnungen neu gebunden. 94 Kerntests und 3 Integrationstests grün.
- Eigener Lauf des Planers (nativ, Viadukt, 1.400 Schritte): Prüfsumme `849bda6561324830` seriell, mit 1 und mit 4 Threads gleich; erste gelöste Zellen Schritt 50, erste Bewegung Schritt 60; Budget höchstens 6.000; Bilanz in jedem Schritt; 83.543 Zellen gelöst; am Ende wartet nichts.
- Serielle Bauarten und der Haufen mit 800 Körpern überschreiten weiterhin die Zeit; dort greift die Zeitdehnung (so vereinbart).
- **Was sichtbar offen bleibt: Material verschwindet.** Partikel sind im Kern nur ein Zählerstand: Der Kern meldet Ort, Geschwindigkeit, Menge und Stoff, die Anzeige blendet sie nach 36 Schritten aus. Im Kugelfall sind am Ende 39.669 von 147.584 Zellen der Halle Partikel (27 %), am Viadukt 39.576 Zellen. Die Meldung des Eigentümers „das Hallendach verschwindet" ist damit nachgestellt und erklärt: In acht Schritten wechselten 42.459 Dachzellen auf einmal in den Partikelweg, weil keine Körperplätze frei waren. Die neue Platzreserve mildert das (am Ende sind 37.040 statt 10.727 von 100.352 Dachzellen sichtbar), löst es aber nicht.
- Folge: Als Nächstes die Schuttschicht. Entscheidung des Planers für die erste Stufe: Schutt besteht aus **ganzen losen Zellen** im normalen Gitter (0,125 m), nicht aus Teilmengen je Zelle. Gründe: gleiche Weltwahrheit auf jedem Gerät (E9), exakte Bilanz je Stoff ohne Mischzellen, kein neuer Zeichenweg, und die Rechenprobe hat gezeigt, dass das Verschieben kleinster Teilmengen die Rechenzeit sprengt. Teilmengen je Zelle kommen erst mit dem Wasser.

### Kernpaket „Schuttschicht, Stufe 1" (03.12., Branch `feature/hestia-engine-v2-schutt-1`, Commit `87f242df`; dazu die Vorschau `3fed6c06` auf `feature/hestia-engine-v2-schuttdarstellung`; vom Planer geprüft: Bericht in den Hauptteilen und Vorschaubericht gelesen, Gesamtmatrix und drei Läufe aus den Rohdaten ausgewertet, drei Bilder angesehen, Vorschaustand selbst nativ gebaut und am Viadukt 3.000 Schritte gelaufen; Punktquelle durch Unteragent am Quelltext mit Zählern nachgemessen)

**Nicht abgenommen.** Die Regeln stehen und sind richtig umgesetzt; das Material bleibt jetzt in der Welt. Das Verfahren ist aber viel zu langsam, und große Szenen kommen nicht zur Ruhe. Der Hersteller hat das selbst so berichtet (D und K verfehlt).

- Erfüllt und an den Rohdaten bestätigt: Bilanz je Stoff in Zellen und Masse in 81.212 Schritten der sichtbaren Läufe; 2.000 Zufallsszenen kommen zur Ruhe (höchstens 50 Schritte); Böschungen bei 14 Stoffen innerhalb von 4,74°; harte Arbeitsgrenze (20 Kugeln und 100.000 Überlastzellen zugleich, Spitze 5.993 Einheiten); Untergraben; Körper auf Schutt (höchstens 0,96 m/s); kein Kreislauf bei der Rückführung; 420 Vergleiche und 410 Wiedergaben ohne Abweichung. Erste Bewegung Viadukt Schritt 60, Hallendach 30.
- Wohin das Material geht (erste Wiederholung): Kugelfall 59.521 lose Zellen statt früher 39.669 verschwundene Partikelzellen; Viadukt 32.682 lose, aber 19.209 noch in Paketen und 28.229 in Körpern; Hallendachsprengung 144.734 fest und 1.698 lose.
- **Verfehlt, Tempo (D):** 10.000 Zellen brauchen 499 Schritte nach der letzten Landung und 808 ms (Ziel 300 Schritte, 200 ms). 80.000 Zellen sind nach 2.600 Schritten nicht fertig (45.664 Zellen noch in Paketen, 4,4 s).
- **Verfehlt, Ruhe (K):** Viadukt, Kugelfall und 600 Dachschnitte kommen in 7.200 Schritten (zwei Minuten) nicht zur Ruhe, der Viadukt auch in 14.400 nicht. Pakete warten bis 6.949 Schritte (Grenze 300). In acht Läufen einzelne Schritte über 16,7 ms (größter 78 ms); eigene Zeit des Kerns bis 54,6 ms. In diesen langen Schritten sind alle gemeldeten Phasen nahe null; die Zeit steckt in einer nicht gemeldeten Phase.
- **Ursache 1, das Verfahren (Unteragent, gemessen am Vorschaustand, Punktquelle 10.000 Zellen):** Jede Zelle kostet 462 Arbeitseinheiten. Sie wird im Mittel 11,4-mal abgelegt, rutscht 7,0-mal und wird 10,4-mal wieder zum Flugpaket. Aus 180 Startpaketen werden 104.456 Pakete, 99,8 % davon mit einer einzigen Zelle. 94 % dieser Wiederfälle entstehen, weil ein Sprung der Zelle darüber die Unterlage wegnimmt. Die Ablagesuche wird bei jeder Änderung in ihrem Suchgebiet verworfen und besucht bei 40.000 Zellen im Mittel 606 Zellen je Ablage (36.361 Neustarts). Auch ohne Budgetgrenze bleiben 273 Einheiten je Zelle; das Budget macht daraus das 1,7-Fache (10.000 Zellen) bis 7-Fache (40.000). Auf dem Vorschaustand ist die Punktquelle langsamer als im Bericht (892 statt 568 Schritte bis zur Ruhe).
- Maßstab (Unteragent, eigene Vergleichsrechnung außerhalb des Kerns): Wird jede Zelle beim Treffer in einem Zug über die Nachbarspalten bergab bis zum Endplatz geführt und nur der Endplatz geschrieben, kosten 10.000 Zellen 1,2 ms und 80.000 Zellen 17,7 ms (0,1 bis 0,2 Mikrosekunden je Zelle, rund 900-mal weniger). Flanken dabei 42 bis 45° auf den Achsen und 32 bis 35° auf den Diagonalen; die Rundungsregel des Kerns für die Winkel fehlt in der Vergleichsrechnung.
- **Ursache 2, Rückführung und Schutt blockieren sich (eigener Lauf des Planers, Viadukt auf `3fed6c06`):** Die Vorbereitung einer Rückführung wird verworfen, sobald sich im Hüllquader der Körper Schutt bewegt oder ein Paket landet. In 3.000 Schritten wurden 2.331 Vorbereitungen begonnen, 2.312 verworfen und 15 Körper zurückgeführt. Die Vorbereitung verbraucht dabei je Schritt rund 2.500 Einheiten, dem Schutt bleiben rund 490. Verfügbar sind in dieser Phase nur 3.000 von 6.000 Einheiten, weil rund 140 Körper als wach gelten, obwohl sich keiner bewegt. Am Ende liegen 51.028 Zellen in 150 Körpern und 20.774 Zellen in 3.908 Paketen fest; das älteste Paket wartet 2.645 Schritte. Dasselbe Muster wie Mangel 3 der „Harten Grenzen" (Suche beginnt immer neu), jetzt bei der Rückführung.
- **Ursache 3, wach ohne Bewegung (Unteragent am Quelltext von `3fed6c06`, kein Lauf; die drei Fundstellen vom Planer nachgelesen):** Ab 80 wachen Körpern halbiert der Kern das Arbeitsbudget auf 3.000 Einheiten, mit Absicht (`physics.rs:2350`, die Physik soll in dichtem Schutt mehr Zeit bekommen). Zurückgeführt wird nur, wer mindestens 12 Schritte schläft. Jede Änderung einer losen Zelle setzt aber die Stoßform einer Kachel von 4 × 4 × 4 Zellen neu (`physics/rubble_collision.rs`), und die Physikbibliothek weckt dabei alle Körper, die mit dieser Kachel im Kontaktverzeichnis stehen; auch bei schon wachen Körpern beginnt die Einschlafzeit von vorn. Dazu legt die Bibliothek nur ganze Gruppen sich berührender Körper schlafen: Ein unruhiger hält alle wach. So entsteht ein Kreis: Schutt bewegt sich, die Körper bleiben wach, das Budget bleibt halb, der Schutt wird langsamer fertig, und zurückgeführte Reste werden wieder zu Schutt. Außerdem verwirft die Rückführung ihren Stapel auch dann, wenn ein Nachbarkörper im Hüllquader seine Lage oder seinen Schlafzustand ändert. Das erklärt die Messung des Planers (140 wache Körper ohne Bewegung, 3.000 verfügbare Einheiten). Befund mit Vorschlag für Zähler: `recherche/2026-12-03-schutt-1-ursache/BEFUND_Wach_ohne_Bewegung.md`. **Ein Glied im Lauf geprüft (Planer, 03.12. abends, eigener WASM-Bau von `87f242df` mit SIMD, Viadukt, 1.800 Schritte):** Ohne die Halbierung schlafen nach 1.200 Schritten 56 von 141 Körpern statt 12 von 151 und nach 1.500 Schritten 50 von 141 statt 15 von 150. Nach 1.800 Schritten sind aber wieder 100 von 113 wach, und der 95-%-Wert der Schrittzeit steigt von 13,5 auf 18,3 ms (Node). Die Halbierung ist also ein Glied des Kreises, aber nicht das einzige. Rohdaten: `rohdaten/n7_halbierung/`.
- Eingeschlossene Pakete: Ein Paket ohne erreichbaren freien Platz wartet für immer, kostet eine Einheit je Schritt und meldet nichts (Unteragent, eigener Test). Die Vorschau hat den Hallenfall entschärft (Kugelfall ruht ab Schritt 6.199), das Grundproblem bleibt.
- Bildabstand: nicht bewertbar. Die Anzeige lief in allen 30 Läufen mit rund 30 Bildern je Sekunde, auch in Szenen ohne Arbeit (F1: 323 Bilder in 633 Schritten, Grafikzeit 1,3 ms, Kernzeit im 95-%-Wert 0,75 ms). Ein Vergleichswert von vor dem Paket fehlt. Nachtrag 03.12. abends (Unteragent, nur am Quelltext, nichts gemessen): Die Zählung stimmt, es wurden wirklich nur halb so viele Bilder gezeichnet, und die Messschaltung bremst nicht. Verdacht: Die Anzeige lässt ein Bild aus, solange zwei abgeschickte Bilder noch nicht als fertig gemeldet sind (`index.ts:378`, Grenze 2 für den Stadtblock, Rückmeldung nur über `onSubmittedWorkDone`); meldet Chrome erst nach ein bis zwei Bildwechseln, fällt jedes zweite Bild aus. Nicht bewiesen; ebenso möglich ist, dass der Browser selbst nur 30 Bilder je Sekunde anfordert. Eine Prüfung in fünf Minuten auf dem Tischrechner steht in `recherche/2026-12-03-pruefungen/BEFUND_Bildrate.md`. Nachtrag 11.12.: Der Verdacht war falsch. Ursache war der Bildschirm einer Fernsitzung mit 32 Hz, siehe „Schuttschicht 1b".
- Verluste unter die Bodenplatte: Viadukt 1.936 Zellen (vor dem Paket 43), Kugelfall 369 bis 540. **Ursache am Viadukt geklärt (Planer, 03.12. abends, am ausgelieferten SIMD-WASM in Node nachgestellt, dieselben Ereignisse wie im Bericht):** Unter der Fahrbahn liegt ein Graben mit 3.328 Bodenspalten, in denen der Weltboden nur 2 Zellen (0,25 m) dick ist; darunter endet die Welt. Das Fahrbahnstück mit 10.130 Zellen dringt beim Aufschlag durch diesen Boden: Sechs Schritte danach liegen 1.461 seiner Zellen unter der Weltunterkante und 851 im Boden, obwohl der Boden fast heil bleibt (höchstens 4 Spalten kurz offen). Als das Stück in Schritt 257 zerbricht, werden 609 Zellen als Pakete sofort gelöscht, ein Bruchstück mit 757 Zellen fällt frei aus der Welt, eines mit 570 Zellen folgt später: zusammen genau 1.936. Außerhalb des Grabens hält der Boden (höchstens rund 80 Körperzellen kurz im Gelände, höchstens 4 Zellen tief). Der Verlust kommt also nicht aus der Schuttschicht; sie macht ihn nur sichtbar. **Ursache des Durchdringens (Planer, am selben WASM gemessen):** Die Stadt läuft mit einer einzigen Stoßprüfung je Schritt, die Halle mit bis zu sechs. Der Kern teilt den Schritt nur in Bauwerk-Szenen in Zeitscheiben (Regel: kein Körper kommt je Scheibe weiter als eine halbe Zelle); Stadt, Sprengplatz und Landschaften sind davon ausgenommen (`physics_substeps` in `physics.rs`). Das Fahrbahnstück fiel mit 10 m/s, also 1,4 Zellen je Schritt; nach dem ersten Aufsetzen bewegten sich sieben Schritte lang über 4.000 seiner Zellen mit bis zu 2,0 Zellen je Schritt weiter und kamen so hinter die oberste Bodenschicht. Dazu ist die Weltunterkante eine Löschgrenze. **Gegenprobe im Fallversuch (Unteragent, nativ auf `3fed6c06`, Rohausgaben vom Planer gelesen):** Eine schräg fallende Betonplatte dringt ohne Unterteilung bei 10 und 20 m/s durch Böden von 2, 3 und 10 Zellen (bis 6.502 Zellen unter der Welt, bis 7.362 verloren); mit Unterteilung liegt in allen sechs Fällen keine Zelle unter der Welt. Flach fallende Platten und Würfel bleiben auch ohne Unterteilung oben. Eine feste Stützfläche unter der Welt senkt die Verluste auf 0 bis 9 Zellen; der Rest sind einzelne lose Zellen (Pakete), die wenige Zentimeter unter 0 m gelöscht werden, weil Pakete die Stützfläche nicht kennen. **Preis der Unterteilung am Viadukt (nativ, 600 Schritte):** Schrittzeit im Mittel 21,9 statt 10,1 ms, 95-%-Wert 51 statt 14,6 ms, größter Schritt 81 statt 21 ms, bis 8 Scheiben je Schritt. So wie sie ist, kann die Regel für die Stadt also nicht einfach eingeschaltet werden. **Billiger Kandidat (derselbe Versuch):** Die Physikbibliothek kann je Körper einen Vorgriff setzen (`soft_ccd_prediction`); Kontakte entstehen dann schon vor der Berührung, je nach Tempo. Mit 0,5 m dringt in allen 48 Fallversuchen der schrägen Platte (Beton und Holz, Böden von 1 bis 10 Zellen, 5 bis 20 m/s) nichts mehr durch, bei einer einzigen Stoßprüfung je Schritt. Am Viadukt kostet das nativ im Mittel 11 bis 12 statt 10 ms je Schritt (95-%-Wert 17 bis 22 statt 14,6 ms). Am WASM-Fall nachgemessen (Planer, eigener Bau des Stands `87f242df`; der Kontrollbau ohne Vorgriff trifft die Prüfsummen des ausgelieferten Kerns in Schritt 300 und 600, mit und ohne SIMD): Mit Vorgriff kommt am Viadukt über 1.800 Schritte keine Körperzelle unter 0 m, und es gehen 0 Zellen verloren (ohne Vorgriff 1.936 mit SIMD und 1.010 ohne). Die Schrittzeit steigt in den ersten 600 Schritten um rund 5 bis 45 % (Node in der Cloud, schwankend). **Der Vorgriff ändert aber den Ablauf:** Am Viadukt bleiben nach 600 Schritten 70.969 statt 42.785 Zellen in Körpern, und im Kugelfall beginnt der Einsturz der Halle in Schritt 637 statt 517 und ist erst bei Schritt 800 statt 600 durch. Warum, ist nicht geklärt. Die erste Vermutung des Planers (die Aufprallkraft werde kleiner, weil `impact.rs` sie aus den Stößen eines einzigen Schritts bildet) hat sich in den Zählern nicht bestätigt: Im Kugelfall brechen durch Aufprall gleich viele Zellen (Gelände 602 statt 591, Körper 254 statt 238), am Viadukt nur etwas weniger. Am Viadukt liegt der größte Unterschied bei Zellen, die bei Überlast zu Partikeln werden (17.308 statt 42.676); das kann auch vom ausbleibenden Durchdringen selbst kommen. Ob der andere Ablauf gleichwertig ist oder schlechter, ist offen. Deshalb wird der Vorgriff nicht in der Nacharbeit eingeschaltet. Belege: `BEFUND_Bodenplatte.md`, letzter Abschnitt, und `rohdaten/vorgriff_wasm/`. **Der Kugelfall ist ein anderer Fall (Planer, eigener Lauf am selben WASM, 1.800 Schritte):** Die Halle steht auf einer Platte von 20 × 18 m an der Ecke der Welt, 2 Zellen dick; daneben ist nichts. Alle 369 verlorenen Zellen stecken in 12 Wandstücken, die an der Seite z < 0 über die Kante der Platte und damit aus der Welt fallen. Kein Stück hatte je eine Zelle unter der Platte; die dünne Platte hält dort. Dieser Verlust ist nach Regel g erlaubt, der Kern meldet ihn nur unter demselben Namen. Folge: Wo die Welt Boden hat, muss die Weltunterkante tragen; was seitlich aus der Welt fällt, braucht einen eigenen Verlustgrund; zwei Körper mit rund 350 Zellen stecken danach noch im dünnen Boden und müssen bei der Rückführung Platz bekommen. In der Bauart ohne SIMD gehen am Viadukt andere Stücke unter die Welt (1.010 Zellen in 300 Schritten), eines davon durch Boden von mindestens 10 Zellen; der Graben macht es also nur leichter. Schnelle Stücke allgemein sind ein eigener offener Punkt (Abschnitt 7, Kernspur 8). Befunde: `recherche/2026-12-03-schutt-1-ursache/BEFUND_Bodenplatte.md` und `BEFUND_Duenne_Platten.md`.
- Vorschau `3fed6c06`: Ruhende Körper werden sofort in der Farbe des Geländes gezeichnet (reine Darstellung; die Übernahme der Zellen läuft danach weiter, Hallendach Schritt 297 bis 399). Fliegende Stücke sind kleine Würfel in Stofffarbe mit Verdeckung statt weißer Flächen. Bilder vom Planer angesehen: Der Viadukt liegt als Trümmerfeld auf der Straße, das Hallendach als Platte auf dem Boden.
- Der Hersteller hat zwei Regeln des Auftrags mit dem Eigentümer geändert, beide zu Recht: Ablage nach kürzestem Suchabstand statt „tiefster Platz zuerst" (die Vorgabe des Planers hätte alles als eine flache Schicht verteilt), und Rutschen über zwei Nachbarspalten (sonst bleibt eine Treppe mit 45° stehen).
- Folge: Nacharbeit mit neuem Ablageverfahren (in einem Zug zum Endplatz, es bewegt sich nur die oberste Zelle eines losen Stapels), garantiertem Fortschritt der Rückführung neben bewegtem Schutt, Notablage für eingeschlossene Pakete, eigener Zeitphase für den Schutt. Befunde und Messprogramme: `recherche/2026-12-03-schutt-1-ursache/`.

### Nacharbeit „Schuttschicht 1b" (Teilstand vom 03.12., Branch `feature/hestia-engine-v2-schutt-1b`, Commit `027280e6`; vom Planer am 11.12. geprüft: Bericht vollständig gelesen, ausgeliefertes SIMD-WASM alt und neu in Node gelaufen, Ruhe- und Rückführregeln am Quelltext gelesen)

**Nicht abgenommen, und vom Hersteller nie abgeschlossen.** Die Verluste am Viadukt sind behoben, und die Halle kommt zur Ruhe. Der Viadukt kommt weiterhin nicht zur Ruhe, und der Stand ist langsamer als die erste Lieferung. Seit dem 03.12., 21:12 Uhr kam kein Commit mehr.

- Der Bericht (`docs/hestia/engine-v2/phase-4/schutt-1b/BERICHT.md`) nennt sich selbst Teilstand. Seine Tabelle: A Teilprüfung, B bis I nativ PASS, J (Wiederholbarkeit) und K (Szenen auf dem Tischrechner) nie gelaufen, L Teilvergleich, M (Rückführung und Verwerfungen) FAIL. Nativ FAIL sind außerdem H2 in Originalgeometrie und die Hausprüfung (nach der Rückführung von 30 Körpern wachen die 61 anderen derselben Insel auf; Ruhe nach 253 statt 120 Schritten).
- Gewonnen: Ablage in einem Zug (nativ 10.000 Zellen in 62,5 ms und 80.000 in 769 ms, eine Ablage je Zelle, keine Wiederfälle; die erste Lieferung brauchte laut ihrem Bericht 808 ms für 10.000 Zellen); Bodenmaske, durch die am Viadukt nichts mehr unter die Welt fällt; Zähler im Schrittbericht für verworfene Rückführungen mit Grund und für Wecker durch Schutt.
- **Eigene Läufe des Planers (11.12., SIMD-WASM in Node, seriell, Cloud-Rechner; Bestände je Kern in zwei Läufen gleich):**
  - Viadukt, 6.000 Schritte, alt `87f242df` gegen neu `027280e6`: verlorene Zellen 1.936 → 0. Körper am Ende 92 mit 28.229 Zellen → 108 mit 40.196 Zellen; Pakete 3.750 → 1.226; in beiden Ständen wird nie alles fest. Summe der Schrittzeiten 34,5 → 65,4 s; schlechteste Sekunde 16,5 → 18,5 ms je Schritt; längster Schritt 25,7 → 31,4 ms; Schritte über 16,7 ms 46 → 320.
  - Kugelfall, 4.200 Schritte: alt nie in Ruhe (am Ende 2 Körper und 4.298 Pakete), neu alles fest oder lose ab Schritt 2.155 (964 Schritte nach der letzten Kugel). Summe 29,0 → 30,9 s; schlechteste Sekunde 28,2 → 32,9 ms; längster Schritt 47,3 → 63,2 ms; Schritte über 16,7 ms 301 → 719.
  - Wartezeit bis fest im neuen Stand (vom letzten bewegten Schritt eines Körpers bis zu seiner Rückführung; eigenes Messskript): Viadukt Median 87, 95-%-Wert 408, längste 497 Schritte bei 64 Körpern, 108 Körper werden nie fest. Kugelfall Median 359, 95-%-Wert 994, längste 1.154 Schritte; nur 59 von 329 Körpern innerhalb von 60 Schritten.
- **Ursache, eine Schleife, die sich selbst erhält (Zähler des Kerns und Quelltext):** Der Viadukt ist um Schritt 900 eingestürzt. Ab Schritt 2.400 wird bis Schritt 6.000 kein Körper mehr zurückgeführt. (1) Jede Änderung einer losen Zelle weckt alle schlafenden Körper, die sie berühren, auch wenn nur Schutt dazukommt (`physics/rubble_collision.rs:97`); gezählt 475 direkte Wecker und 24.015 Aufwachvorgänge. (2) Die Rückführung nimmt alle zusammenhängenden schlafenden Körper als einen Stapel (`physics.rs:5835`); eine Vorbereitung dauert bis zu 656 Schritte, kostet bis zu 3,3 Millionen Einheiten und wird als Ganzes verworfen, wenn ein Nachbar aufwacht oder sich die Landefläche ändert. 61,9 % aller Einheiten des Laufs gingen in verworfene Vorbereitungen; nach Schritt 2.400 nahm die Rückführung 78 % des Budgets und lieferte nichts. (3) Körper, die nur auf anderen Körpern liegen, werden nur gemeinsam fest, wenn in der ganzen Welt kein Paket unterwegs und keine lose Zelle aktiv ist (`physics.rs:6204`); am Viadukt sind bis zum Ende 1.226 Pakete offen. (4) Dem Schutt bleiben rund 1.000 bis 1.600 Einheiten je Schritt; das älteste Paket wartet am Ende 5.499 Schritte; 20.461 Notablagen. (5) Sechs kleine Körper sind dauerhaft wach; einer (242 Zellen) bewegt sich in 60 Schritten 1,4 m hin und her bei 1 bis 2 cm Versatz. Im Kugelfall dasselbe Muster: von Schritt 1.500 bis 1.800 liegen 225 Körper da, keiner wird fest, 5.154 Aufwachvorgänge.
- Wo die Zeit bleibt (neuer Stand, Zeitfelder des Kerns): Viadukt Schutt 39 %, Rückführung 30 %, Physik 28 % (im alten Stand Physik rund drei Viertel). Kugelfall bis Schritt 2.400: Physik 58 %, Schutt 29 %, Rückführung 7 %; dort sind bis zu 240 Körper zugleich wach, obwohl ihre Geschwindigkeit unter der Ruheschwelle liegt. Einzelne Schritte kosten für den Schutt allein rund 20 ms bei weniger als 6.000 Einheiten.
- Bei der Rückführung im Kugelfall wurden 37.460 von 51.369 Zellen fest (73 %), der Rest lose.
- N11 (halbe Bildrate) geklärt, vom Hersteller gemessen: Das Chrome-Fenster lag auf dem Bildschirm einer Fernsitzung mit 32 Hz; auch eine leere Seite kam dort auf 31 bis 33 ms je Bild, und die Anzeige hat kein Bild ausgelassen (`skipped.gpuBusy` 0 in allen acht Fenstern). Der Bildtakt braucht einen echten Bildschirm mit mindestens 60 Hz.
- Grenzen der Prüfung: zwei Szenen, nur seriell mit SIMD in Node, Zeiten vom Cloud-Rechner; nativer Bau, Browser, Threads, Hallendach und Hausprüfung nicht gemessen. Die Zuordnung „Schutt weckt, deshalb wird verworfen" stützt sich auf Zähler und Quelltext, nicht auf einen Gegenversuch. Ob das ständige Aufwachen im Bild flackert, ist nicht geprüft.
- Folge: Übernahme-Auftrag „Tempo und Ruhe" für einen neuen Agenten (Abschnitt 7). Befund, Rohdaten, sieben Messskripte und Auftragstext: `recherche/2026-12-11-letztstand/`.

### Bildpaket 1 · Lineare Farben und Tonwertkurve (02.12., Branch `feature/hestia-engine-v2-bild-1`, Commit `61a05973`; vom Planer geprüft: Bericht und Referenzvergleich ganz gelesen, Vorher-Nachher-Bilder angesehen, Sollwerte der Kurve gegen den unabhängigen Farbbericht verglichen)

Technisch richtig umgebaut. Das Bild ist dadurch aber flauer geworden, nicht besser.

- Erfüllt: Licht, Wasser und Partikel rechnen linear in ein Zwischenbild mit 16 Bit je Kanal; Farbeingaben werden beim Laden umgerechnet; Belichtung −0,5 Blenden und die Kurve des Referenzbilds als letzter Schritt. Prüfbild auf der RX 7900 XTX: alle 26 Felder treffen den Sollwert, Abweichung 0 von 255. Die Sollwerte stimmen mit der Tabelle des Farbberichts von ChatGPT überein (zwei unabhängige Wege, gleiche Zahlen). Land- und Pflanzenmasken pixelgleich. Partikel werden jetzt im Bild der Grafikkarte gemischt statt auf einer eigenen Zeichenfläche. Auskunft der RX als JSON (22 Funktionen, 36 Grenzen, 101 Formate).
- **Bildeindruck (Planer):** Lagune und Stadt wirken blasser und kontrastärmer als vorher: Himmel weniger blau, Sand fast weiß, Schatten heller, die Stadt wie im Dunst. Ursachen: Die Farben und der Dunst waren auf die alte Rechnung abgestimmt, und die Kurve des Referenzbilds entsättigt (laut Farbbericht bleibt beim Sand nur 76 % der Farbsättigung, heller Himmel verliert fast alle).
- Bildzeit: Ziel höchstens +0,3 ms, erreicht in zwei von sechs Ansichten. Lagune +0,8 ms, Wüste bis +0,5 ms, Lagune Ferne +3,0 ms. Dort liegt die Mehrzeit zwischen den Durchgängen und ist nicht zugeordnet; je Ansicht nur ein Lauf. Ungeklärt.
- **Vergleich mit dem Referenzbild ist so nicht brauchbar:** Der Fehler liegt bei rund 100 von 255 Stufen, vorher wie nachher. Die Lagune der Engine und die Szene des Referenzbilds unterscheiden sich in Gelände, Pflanzen, Sonnenrichtung, Himmel und Wasser. Die Abnahme „direktes Licht gegen das Referenzbild" setzt voraus, dass die Engine die Referenzszene selbst lädt.
- Laptop-Karten nicht verfügbar.
- Folge: Nacharbeit „Bildpaket 1b" (Kurve für das Produkt wechseln, Aussehen neu abstimmen, Stofffarben übernehmen, Mehrzeit klären). Die Referenzszene als eigener Standort kommt mit Bildpaket 2.

### Probe-Zusammenführung von Kernlinie und Bildlinie (03.12. abends, Unteragent in einem eigenen Klon, nichts gepusht; Konfliktliste vom Planer mit `git merge-tree` nachgerechnet)

Die Kernlinie (`3fed6c06`, Schuttschicht mit Vorschau) und die Bildlinie (`61a05973`, Bildpaket 1) gehen beide von der Zusammenführung 2 (`a78e2053`) aus. Sie lassen sich zusammenführen. Vier Dateien brauchen Handarbeit, und eine Frage muss vorher entschieden sein.

- Vier Dateien mit Konflikt, alle unter `apps/weltraum-browser/src/engine-v2/`: `particles.ts`, `renderer.ts`, `shaders.ts`, `index.ts`. Es sind zugleich die einzigen vier Dateien, die beide Linien geändert haben (Kernlinie 2.847 Dateien, davon rund 2.750 Belege; Bildlinie 67 Dateien).
- **Die eine echte Frage, Partikel:** Die Kernlinie zeichnet Staub weiter auf einer eigenen 2D-Zeichenfläche und hat ihm Stofffarben gegeben (`createParticles(canvas, city, site)`). Die Bildlinie hat die Partikel als Teil des Grafikkartenbilds neu gebaut (`createParticles(device)`, lineare Farben). Beides zugleich geht nicht. Empfehlung des Planers: die Partikel der Bildlinie behalten und um die Stofffarben der Kernlinie ergänzen, weil Staub auf einer eigenen Fläche an Belichtung und Tonwertkurve vorbei gezeichnet wird und dann nicht zum Bild passt. Der einfachere Weg (Partikel der Bildlinie verwerfen) bleibt möglich, wenn es schnell gehen muss. Festgelegt wird das im Auftrag zur Zusammenführung.
- Die drei anderen Dateien sind Fleißarbeit: Beide Seiten haben an denselben Stellen Felder ergänzt (Kernlinie: fliegende Würfel und Geländefarbe für ruhende Körper; Bildlinie: Prüfbild und Farbtafel). Beides bleibt. Die Farbe ruhender Körper und die Palette der fliegenden Würfel müssen dabei in die lineare Rechnung der Bildlinie umgerechnet werden, sonst stimmen ihre Farben nicht.
- Die WASM-Dateien des Kerns hat nur die Kernlinie geändert; nach der Zusammenführung müssen alle vier bytegleich zur Kernlinie sein. Die Belege von Bildpaket 1 sind an die alte Kerndatei gebunden und gelten danach als alt (neu aufnehmen oder so kennzeichnen).
- Die Bildlinie hat mehr geändert als bestellt: den Partikelumbau, Kameradaten in `terrains/sites.json` und den Schalter `?pruefbild=1`. Nichts davon berührt Kern, Worker oder WASM.
- Empfehlung: von der Kernlinie ausgehen und die Bildlinie einmischen, sobald die Nacharbeit der Schuttschicht und Bildpaket 1b stehen. Befund mit allen Konfliktstellen und der Auflösung je Stelle: `recherche/2026-12-03-pruefungen/BEFUND_Probe_Zusammenfuehrung.md`.

## 6. Recherche (ChatGPT Pro) und Urteil des Planers

| Ergebnis | Urteil | Übernehmen | Nicht übernehmen |
|---|---|---|---|
| Unabhängiges Gutachten | sehr gut | Befunde 1–5 als Pflichtarbeit vor der großen Welt | Speicherzahlen sind Rechnungen |
| Einsturz und Aufprallbruch | teils widerlegt | Gemeinsames Energiekonto je Aufprall | Lastweitergabe über groben Graphen („Regel A"), siehe Rechenprobe; Kostenangaben sind Annahmen |
| Physik-Skalierung | gut | Zuerst Rapiers Profiler, dann Threads mit 2, 4, 6 Workern, später Jolt als Vergleich | 1,3- bis 2,2-facher Gewinn ist Hypothese |
| Fernsicht | gut | Feiner Bereich 64 m, Auswahl nach Pixelfehler, Schattenkaskaden für die Ferne | – |
| Speicherformat | Format gut | Grundgenerator plus Änderungsketten plus verdichtete Blockabbilder; OPFS für Daten, IndexedDB für Katalog | Ringaufteilung mit 16 m feinem Bereich (rechnet gefüllte Würfel statt Oberflächen) |
| Schutt und Staub | gut, vom Planer nachgerechnet | Lose Schicht mit Füllständen, ganzzahlige Mengen, Auflockerung beim Übergang von fest zu lose | nur ebener Boden und ein Stoff geprüft |
| Gelände-Prototyp | technisch ordentlich | Wiederholbare, kachelweise Erzeugung | Aussehen: Terrassen 8 m, Berg 138 m |
| Bildanalyse und Pflanzen | Farbpaletten gut | Farbziele je Stoff | Pflanzen bis 32 m im Raster 0,0625 m; Licht-Schatten-Werte streuen von 1,4 bis 25 |
| Wasser-Prototyp | gut, 9 Tests beim Planer bestanden | Rohrmodell mit exakter Mengenerhaltung und Schlafen ruhender Bereiche | nur eine Wassersäule je Spalte |
| Wetter-Entwurf | schlüssig | Vorhandenes Wetter als Antrieb, 4.096 Säulen, höchstens 32 Gewitterzellen | 1 ms Budget ist Annahme |
| Lichtstufen | brauchbar | Stufen L0 bis L4, Sonden für indirektes Licht | Kosten sind Schätzungen |
| Weg nach main | vorsichtig | Fünf kleine Schritte | ohne Kenntnis des neuen Kerns geschrieben |
| Rechenprobe Regel A (30.11.) | sauber gearbeitet, Ergebnis negativ | Prüfung auf Verbindung zum Boden; die sechs Testbauwerke als Pflichtfälle gegen Fehlauslösung | Regel A als Auslöser: Fehlbruch in 6 von 27 Lastzuständen, Haus und Treppenbogen stürzen ohne jeden Eingriff ein, obwohl die Vergleichsrechnung 2,1- bis 4,7-fache Sicherheit ausweist. 42 Tests laut Lieferung bestanden, vom Planer nicht erneut ausgeführt |
| 45 Pflanzenmodelle als `.vox` (30.11.) | gut, Dateien vom Planer gelesen | Als Vorlagen für 3.1 Schritt 5; Stamm im Raster 0,125 m, Laub 0,0625 m | Volle Feinheit in jeder Entfernung: ein großer Baum hat 59.000 bis 83.000 Außenflächen (vom Planer gezählt). Einbau in die Engine ist ungeprüft |
| Gelände Revision 2 (30.11.) | Formen passen im Maßstab | Niedrige Inseln (Gipfel 25,5 bis 29,5 m), Stufen 0,5 bis 1,5 m, breite Sandbänke, gewundener Fluss; drei Ausschnitte 64×64 m als Blockdateien | Weiter regelmäßige Terrassen, keine Überhänge; eigene Stoffnummern (0 Luft, 1 Kalkfels, 2 Sand, 3 Boden, 4 Grasnarbe, 5 Wasser) brauchen eine Zuordnung; Einlesen in die Engine fehlt |
| Gemeinsames Oberflächenbudget (30.11.) | brauchbare Modellrechnung | Feiner Bereich 64 m, fünf Stufen 0,125 bis 2 m bis 1.024 m; Obergrenzen 640 MiB Hauptspeicher und 512 MiB Grafikspeicher als Startwert | Baumzahlen: rechnet mit 3 Varianten und 13.960 Flächen; die gelieferten 45 Modelle haben 980.378 Flächen in voller Feinheit. Grobe Stufen kosten in der Rechnung 290 von 348 MiB, obwohl sie nach dem Vermeshen verworfen werden könnten |

| 90 weitere Pflanzenmodelle P16–P45 (30.11.) | gut, Dateien vom Planer gelesen | Zusammen mit P01–P15 jetzt 45 Vorlagen, 135 Varianten; Anker für Boden, Wasserfläche, Gewässergrund und Wand; Stamm und Laub als getrennte Dateien | Kronen von P16, P20, P22, P24 sind geschlossene Klumpen, weniger offen als in den Zielbildern. Keine Teilnummern je Voxel (Ast, Laubgruppe), die für Windbewegung nötig wären |

Vom Planer nachgemessen an P16–P45: 1.198.934 Außenflächen bei 0,0625 m, 308.790 bei 0,125 m, 83.434 bei 0,25 m, 22.874 bei 0,5 m; 3.117 Blöcke, rund 24,4 MiB. Der hängende Uferbaum P19 ist mit 89.000 bis 96.000 Flächen das teuerste Modell.

### Bildvorlagen aus dem ChatGPT-Bildwerkzeug (30.11., zwölf Bilder, 1.672 × 941)

Vorlagen sind Gestaltungsvorgaben, keine Belege für das, was die Engine kann.

| Bild | Inhalt | Wofür |
|---|---|---|
| 1, 3, 4, 5, 9, 10 | Dieselbe Lagune aus derselben Kamera: Morgennebel, Abendlicht, Regen, Gewitter, Wind, Schnee | Abnahmereihe für Wetter (Phase 5) und Licht (Phase 6). Bild 3 ohne Wetter auch als Zielbild für 3.1 |
| 2 | Teilzerfallenes hohles Haus, Mauerwerk und Holzbalken, zwei Geschosse, Öffnungen | Vorlage für das Testhaus |
| 6, 12 | Kippender Turm trifft Terrasse; Turm liegt nach Aufprall | Nur für die Kippphase. Der Turm bleibt in beiden Bildern fast ganz; das ist nicht das Bruchziel |
| 7 | Steinhaufen aus gedrehten Bruchstücken, kleinen Würfeln und Sand | Haufen-Szene, Schutt |
| 8, 11 | Derselbe Krater zweimal: mit losem Material, Staub und Schrägen (8) und streng im Raster gestuft (11) | 11 ist das Ziel für den heutigen Kern, 8 das Ziel mit loser Schuttschicht |

Nicht aus den Bildern übernehmen: glatte schräge Balken und Erdböschungen (liegen nicht im Raster), sichtbare Blockgröße von 0,3 bis 0,5 m (die Engine rechnet mit 0,125 m), unverformte Bäume im Windbild.

### Fremdprojekt jamescatania1/voxel-raymarching (vom Eigentümer genannt, Quelltext vom Planer gelesen, Stand 15.04.2026, MIT)

- Rust und wgpu 28, läuft als eigenes Programm, nicht im Browser. Die Shader sind WGSL und damit grundsätzlich übertragbar.
- Voxel in einem dünn besetzten Baum mit 4×4×4 Kindern je Knoten (64-Bit-Maske plus Kindzeiger). Der Baum wird vorab aus glTF-Szenen gebaut und zur Laufzeit nicht verändert. Keine Zerstörung, keine bewegten Körper.
- Licht: Schattenstrahlen, Umgebungslicht mit Wiederverwendung über die Zeit, Lichtsonden im Raster, Spiegelungen, Entrauschen, zeitliche Kantenglättung. Licht wird je sichtbarem Voxel gespeichert, nicht je Bildpunkt.
- Angabe des Autors, nicht gemessen: 20 Millionen Voxel in 1080p in 0,6 bis 0,85 ms auf einer RTX 3080.
- Urteil: Kandidat für die Suchstruktur der Lichtstrahlen und für Licht je Voxelfläche in Phase 6. Ein Block mit 16³ Zellen entspricht genau zwei Ebenen dieses Baums, also ließe sich je Block ein kleiner Teilbaum nachführen. Kein Grund, D3 (sichtbare Flächen als Meshes) zu ändern. Vorher messen: Kosten des Nachführens nach einer Explosion und Strahlkosten auf dem Laptop.

### Zwei Videos vom Eigentümer (30.11., als Dateien geliefert, vom Planer in Einzelbildern ausgewertet)

**Baumvideo (Reddit, 57 s, 854 × 480; vermutlich „Windy voxel forest", r/VoxelGameDev, Juni 2025, Zuordnung nicht bestätigt).**

- Formen: Nadelbäume mit langem kahlem Stamm, Aststockwerken und einzelnen Nadelpolstern; windschiefe Laubbäume; Büsche mit Blütenvoxeln. Kronen sind offen, unsymmetrisch, mit Himmel zwischen den Ästen. Voxel sehr klein, geschätzt wenige Zentimeter.
- Wind, gemessen an drei Stellen mit ruhender Kamera: Das Gelände steht still, jede Krone bewegt sich als Ganzes, 32 bis 50 % der Bildpunkte ändern sich. In der Nahaufnahme bleiben die Voxel achsparallel und verschieben sich in ganzen Voxelschritten. Das passt zu vorab berechneten Bewegungsbildern je Baummodell (laut Suchtreffer speichert der Autor sie als Belegungsmasken); im Video selbst ist die Technik nicht erklärt.
- Folgerung für Hestia: Zielbild ist „Voxel bleiben im Raster". Zwei Wege zum Vergleich: (1) Pflanze in Teile zerlegt, Teile werden in der Grafikkarte in ganzen Zellschritten verschoben, kein Zusatzspeicher; (2) vorab berechnete Bewegungsbilder für wenige nahe Bäume, mehr Speicher. Kollision bleibt in Ruhelage; ein Teil, das im Sturm seine Grenze überschreitet, wird zum Bruchstück. Eigenes Paket nach 3.1, nicht Teil von 3.1.
- Die Kronenformen bestätigen die Kritik an P16, P20, P22, P24 (geschlossene Klumpen).

**Vortrag „The Next Evolution of Block Building Games" (Bodhi Donselaar, 8:17 min, 360p; Ton vom Planer maschinell mitgeschrieben).**

- Entwicklertagebuch zum Spiel Voxtopolis. Laut eingeblendetem Text: in Unity gebaut, Darstellung über Strahlverfolgung in einem dünn besetzten Achterbaum, Projektstart Mai 2023.
- Inhalt überwiegend Spielfunktionen (Gleiten, Karte, Gegnerwellen, Ragdolls). Für Hestia verwertbar: Kugelpinsel zum Auftragen und Abtragen mit Filter nach Stoff, Einfügen von `.vox`-Dateien und Bildern direkt in die Welt, Rückgängig für Weltänderungen, Tageszeit umschaltbar, Leuchtstoffe bei Nacht.
- Keine Vorlage für Zerstörung: Abgetragenes zerfällt in kleine Partikel, Bauwerke stürzen nicht ein, Bomben werfen Figuren.
- Folgerung: Ein `.vox`-Einleser für die Welt wird ohnehin für Pflanzen und Testbauwerke gebraucht; Kugelpinsel und Rückgängig sind sinnvolle Prüfwerkzeuge ohne Spielinhalt. Rückgängig passt zum geplanten Speicherformat mit Änderungsketten. Zweiter Beleg neben dem GitHub-Projekt, dass ein Baum als Suchstruktur für Lichtstrahlen dieses Bild trägt, aber wieder nur als eigenes Programm auf Tischrechnern.

### Gutachten zum 64er-Baum für Browser-WebGPU (ChatGPT, 30.11.; vom Planer nachgerechnet)

- Urteil des Gutachtens: Baumgedanke und Suchfunktionen übernehmen, den Renderer nicht. Sichtbare Flächen bleiben Meshes; Lichtstrahlen suchen getrennt im Gelände und in einer Suchstruktur über die bewegten Körper.
- Vom Planer am Quelltext bestätigt: gleicher Stand `72dceb04`; `ambient_reproject` braucht 16 Speichertexturen, angefordert werden 12; `shadow_occlusion` nutzt `var<immediate>`; kein 64-Bit-Rechnen in den Shadern.
- Rechenprobe vom Planer selbst gebaut und ausgeführt (8 Tests bestanden, Zählwerte identisch): Landschaft 64 × 64 m bei 0,125 m ergibt 1.016 gemischte Blöcke; der Belegungsbaum braucht rund 0,87 MiB (780 Byte je gemischtem Block). Ein Krater mit 2 m Radius ändert 8 Blöcke und 5.480 Byte; das Nachführen dauerte hier im Median 0,10 ms (Gutachten: 0,11 ms), der Vollaufbau 52 ms.
- Nicht belegt: jede Zeit auf der Grafikkarte. Kein Shader lief im Browser. Bedarf laut Rechnung bei halber Auflösung für indirektes Licht und einem Sonnenstrahl je Bildpunkt: rund 2,6 Millionen Strahlen je Bild.
- Offene Fallen laut Gutachten: Abbruch nach 256 Schritten darf nicht als freie Sicht gelten; Schatten von Objekten außerhalb des Bildes; alte Lichtwerte nach Zerstörung ungültig machen; Laub braucht Durchlässigkeit statt Ja/Nein.
- Folgerung: Nächster Schritt ist ein Messversuch im Zielbrowser (Auftrag V3c), auf Laptop und Tischrechner.

### Messversuch V3c auf dem Tischrechner (30.11., RX 7900 XTX, Ryzen 9 7950X3D, Chrome 158, Basis `73d0419f`; Tabellen vom Planer aus den Rohdaten nachgerechnet)

Erste Messung überhaupt auf dem Tischrechner. Laptop-Karten sind in diesem Versuch noch nicht gemessen.

| Auflösung | Ganzes Lagunenbild heute (Median, Kamerafahrt) | Licht 2b (p95) | Stufe 3: Sonne je Bildpunkt + Umgebungsverdeckung 4 Strahlen (p95) | Stufe 4: Sonne + 8 Strahlen + indirektes Licht (p95) |
|---|---:|---:|---:|---:|
| 1920 × 1080 | 1,0 bis 2,0 ms | 0,88 ms | 1,56 ms | 3,33 ms |
| 2560 × 1440 | 2,4 bis 2,5 ms | 1,05 ms | 2,51 ms | 4,97 ms |
| 3840 × 2160 | 3,6 bis 3,7 ms | 1,75 ms | 4,90 ms | 8,47 ms |

- Höchstwerte über 0, 50 und 270 Versuchskörper und beide Kameramodi. Durchsatz 2,6 bis 6,9 Milliarden Sonnenstrahlen je Sekunde Grafikkartenzeit.
- Richtigkeit: 10.000 Strahlen gegen eine Prozessor-Referenz, null Abweichungen, bei 0, 50 und 270 Körpern.
- Explosion: 8 Blöcke, 5.468 Byte Übertragung, 0,2 bis 1,0 ms Prozessorzeit, Schatten nach 2 bis 3 Bildern richtig, null abweichende Bildpunkte gegenüber einem Neuaufbau. Das deckt sich mit der Rechenprobe (5.480 Byte).
- Urteil des Planers zur Zeit: Auf dieser Karte passt Stufe 4 auch in 4K in ein Bild bei 60 Hz (rund 11 ms mit dem übrigen Bild), in 1440p in rund 7 ms. Der Agent rät für 4K zum alten Verfahren, weil er sich selbst 5 ms Lichtbudget gesetzt hat; dieses Budget ist nicht aus dem Bildbudget abgeleitet.
- Urteil des Planers zum Bild: noch kein sichtbarer Gewinn. Das Vergleichsbild ist fast gleich, an schattigen Stufen körnig. Gründe: Im Baum stecken nur der 64-m-Kern und Versuchskörper, keine Pflanzen und keine Ferne; das indirekte Licht hat einen Strahl, eine feste Rückstrahlfarbe und keine Glättung. Der Versuch belegt Kosten und Richtigkeit, nicht Bildqualität.
- Messgrenzen: Lauf über Windows-Fernzugriff (Anzeige mit 32 Hz), 100 Bilder je Fall, fremde Prozessorlast 5 bis 36 % (vom Eigentümer freigegeben). Zeiten sind Grafikkartenzeiten je Durchgang und eher zu hoch als zu niedrig; Aussagen zur Bildausgabe sind über Fernzugriff nicht möglich.
- **Gefundener Fehler in der Lagune (Wasserkante):** Sandflächen genau auf Wasserhöhe (3 m) flimmern. Der Wasser-Shader vergleicht zwei unterschiedlich gerechnete Tiefen; bei Gleichstand entscheidet Rundung. Zwischen zwei aufeinanderfolgenden Bildern wechselten 12.294 von 24.355 betroffenen Bildpunkten (gegenüberliegende Sandbank) und 3.100 von 6.680 (nahes Ufer). Mit einem Höhenvergleich, bei dem Sand bei Gleichstand deckt, sind es 0. Die Korrektur ist nur im Versuch geprüft und gehört in Paket 3.1, Schritt 6. Das erklärt die eckigen Wasserflecken aus den Bildhalten.

### Pflanzen V4: Teile, Windfolgen, offene Kronen (ChatGPT, 30.11.; Stichprobe vom Planer geprüft)

- 144 statische Modelle mit Teilnummern je Voxel (1.100 Teile), dazu je Teil Elternteil, Drehpunkt, Zellzahl, Stoff, Windfläche. Die Lieferung „Teile V3" ist darin bytegleich enthalten und damit überholt.
- Eigene Prüfung an 8 Modellen: Teile ergeben genau das Modell, jedes Teil hängt zusammen und berührt sein Elternteil. Laut Lieferung liegen 15 Modelle über dem Teilebudget und 19 haben mehrere Wurzeln (Gruppenpflanzen).
- Windfolgen für P01, P05, P19 mit je 8 Bildern, eigene Prüfung: Bild 7 ist bytegleich mit Bild 0, alle Teile bleiben verbunden. Aber: Zwischen zwei Bildern ändern sich 8 bis 47 % der Voxel, bei 7 Bildern auf 4 Sekunden ist das ein Ruckeln; die Oberfläche wächst in Bewegung um 25 bis 60 %, 1 bis 4 % der Voxel gehen verloren, im Inneren entstehen Löcher. Als Datenformat brauchbar, als Bewegung noch nicht.
- Fünf neue offene Kronen (P05_v04, P16_v05, P20_v05, P22_v05, P24_v05): Himmelsanteil 42 bis 52 % statt 5 bis 15 %. Urteil: über das Ziel hinaus, wenige glatte Polster an kahlen Ästen. Ziel liegt dazwischen, mit vielen kleinen, unregelmäßigen Laubgruppen.

| Pflanzen-Nachtrag 4.1 (30.11.) | gut, Stichprobe vom Planer geprüft | Zehn dichtere Kronen (20 bis 30 % Himmel, unregelmäßige Laubgruppen, Nadelbaum mit sechs Aststockwerken und kahlem unterem Drittel), sechs Jungbäume 2,75 bis 3,75 m im selben Raster. Bestand jetzt 160 Modelle mit 1.529 Teilen | – |
| Windfolgen 4.1 (30.11.) | Grenzen eingehalten, Bewegung zu klein | Vier Folgen mit je 24 Bildern; vom Planer nachgemessen: höchstens 2,6 % Änderung je Bild, Zellzahl mindestens 99,65 %, Flächen höchstens 104,8 %, keine Hohlräume, Schleife schließt | Auslenkung der Kronenspitze: P01 14 cm, im Sturm 26 cm, P05 und P19 unter 3 cm. Das ist kaum sichtbar. Keine weiteren Folgen bestellen; die Entscheidung fällt im Engine-Versuch |

Widersprüche zwischen Recherchen:

- Feiner Bereich 16 m (Speicherformat) gegen 64 m (Fernsicht). Es gilt 64 m; das gemeinsame Budget vom 30.11. bestätigt das und zieht die 16 m zurück.
- Mengeneinheit je Zelle: 255 (Schutt) gegen 65.536 (Wasser). Vor Phase 4 vereinheitlichen; der Planer empfiehlt die feinere.

Vom Planer nachgemessen an den 45 Pflanzenmodellen: zusammen 4.032.723 Voxel in 3.388 Blöcken (rund 26,5 MiB bei 2 Byte je Zelle). Außenflächen aller Modelle je Feinheit: 980.378 bei 0,0625 m, 259.044 bei 0,125 m, 71.710 bei 0,25 m, 20.332 bei 0,5 m. Jede gröbere Stufe kostet also rund ein Viertel.

Erledigte Folgeaufträge an ChatGPT: Gelände passend zu den Bildern, Pflanzen als Voxeldateien, Standprüfung als Rechenprobe, einheitliches Speicherbudget. Offen: Gegenprüfung nach jedem Paket mit dem WASM (wartet auf 2.3c). Vorgeschlagen: Teilnummern und Drehpunkte je Pflanzenmodell für Wind; Bewertung des Fremdprojekts für Browser und veränderliche Welt.

### Spur „Testgelände" (ab 01.12., Erweiterung neben dem Kern)

Vorlagen des Eigentümers (Konzeptbilder, Gestaltungsvorgabe, kein Beleg): Übersicht mit fünf Biomen (Wüstenebene, Hochland-Wald, Vulkanlandschaft, Kristallfelder, Savannen-Plateau), eine Dschungelschlucht mit Wasserbecken und Leuchtpflanzen, drei Stadtbilder (Industrie und Raumhafen, Gartenstadt mit Kanälen, dichte Hochhausstadt).

| Gelände | Was es in der Engine prüft | Voraussetzung im Kern |
|---|---|---|
| Wüstenebene | Sand als loses Material, Fernsicht | Schuttschicht für den Sand |
| Hochland-Wald | sehr viele Bäume, Wind, Baumbruch | Windversuch |
| Savannen-Plateau | Bodenbewuchs in großer Fläche, Schluchten | – |
| Dschungelschlucht | Licht in Schluchten, leuchtende Stoffe, Wasser | mehr als 16 m Höhe (Große Welt), Lichtstufen |
| Vulkanlandschaft | leuchtende Stoffe, zweite Flüssigkeit, Dampf | Wasser, Lichtstufen |
| Kristallfelder | durchscheinender, spröder Stoff | Lichtstufen |
| Stadtblock 64 m | Zerstörung an hohlen Gebäuden mit Stützen, Decken, mehreren Stoffen | Zusammenführung, Einleser für Bauwerke |
| Stadtviertel, Hochhäuser | Einsturz großer Gebäude | Große Welt, Schuttschicht, Standregel mit Lasten |

Grenzen heute: Der zerstörbare Kern ist 64 × 16 × 64 m. Der größte geprüfte Einzelkörper hat rund 100.000 Zellen; ein Hochhaus hätte Millionen. Die Standregel kennt keine Lasten, dünne Stützen tragen alles. Die Stadt wird das sichtbar machen und ist damit der Prüfstein für die nächsten Kernpakete.

Reihenfolge laut Planer: ChatGPT erarbeitet Biompakete und einen Stadt-Baukasten. In der Engine zuerst „Testgelände als Daten" mit der Lagune als erstem Beispiel und der Wüste als zweitem, dann der Stadtblock.

### Stand je Merkmal (01.12., auf Frage des Eigentümers nach „State of the Art")

| Merkmal | Stand | Fehlt |
|---|---|---|
| Gewicht und Härte der Stoffe | Im Kern: Dichte, Festigkeit, Bruchenergie, Bruchmuster, Kraglänge je Stoff; Masse je Körper exakt; Aufprallbruch und Kugelschaden hängen von der Bruchenergie ab | Reibung ist für alle Stoffe 0,8; keine Stoffe für Stahl, Glas, Holz, Beton; Schnitt und Granate nehmen feste Formen weg |
| Standfestigkeit | Schwerpunkt über der Aufstandsfläche, Kraglänge, Wiederholung bis stabil (2.3d); Rechenprobe zu Druck und Spannweite (01.12.): Druckprüfung erkennt dünne Einzelstützen, sonst nichts | Keine Lasten im Kern: Eine Stütze unter dem Schwerpunkt trägt ein ganzes Haus; beliebige Spannweiten zwischen zwei Stützen; Verfahren für Momente und Lastverteilung fehlt |
| Loses Material | Rechenprobe von ChatGPT mit exakter Bilanz und Wiederholung (01.12. geprüft, vier Regeln unreif) | Nichts im Kern; Partikel verschwinden |
| Wasser | Rechenprobe von ChatGPT (Rohrmodell, eine Wassersäule je Spalte); in der Engine nur eine Wasserfläche als Bild | Simulation im Kern, Kopplung an Krater und Schutt, mehrere Schichten für Höhlen |
| Strahlenlicht | Messversuch V3c auf dem Tischrechner: Sonne, Umgebungsverdeckung, ein indirekter Strahl; richtig und bezahlbar; noch kein Bildgewinn. Referenzbild durch Pfadverfolgung liegt vor (01.12.) | Pflanzen und Ferne in der Strahlstruktur, Glättung, farbiges Rückstrahllicht, Spiegelungen, leuchtende Stoffe, Laptop-Werte |
| Bildgrundlage | Beleuchtung rechnet in Anzeigefarben | Lineare Farben mit großem Helligkeitsumfang und Tonwertkurve, Bewegungsvektoren, zeitliche Kantenglättung; Voraussetzung für Entrauschen und Hochskalierung |
| Nebel und Wolken | Entfernungsdunst und gemalte Wolken; Wetterentwurf von ChatGPT | Volumetrischer Nebel mit Lichtstrahlen, volumetrische Wolken, Tageszeit mit wandernder Sonne |
| Hochskalierung | nichts | Eigenes zeitliches Verfahren im Browser; Verfahren der Hersteller erst im nativen Bau |
| Zwischenbilder | nichts | Verfahren der Hersteller nur nativ; eine eigene Zwischenbildberechnung im Browser ist denkbar, nie gemessen |
| Wind | Teilnummern für 160 Pflanzenmodelle, Referenzvideo ausgewertet | Bewegung in der Engine, Bruch von Ästen |

Vom Planer zusätzlich genannt, weil sie zu einem Stand der Technik gehören: Feuer und Rauch, Druckwelle mit Impuls und Glasbruch, Gelenke und Seile zwischen Körpern, mehrere Threads, Speichern und Laden, Nässe und Schnee auf Stoffen, Ton.

Vom Planer am 01.12. an ChatGPT vorgeschlagene Aufträge (Ergebnisse stehen aus): Gegenprüfung 2.3d; Schuttschicht mit echten Partikelströmen; Welt-Vertrag als Referenz; Wind in ganzen Zellschritten; Bauwerke als Voxelmodelle; Biompakete (sechs Biome); Stadt-Baukasten; Tragfähigkeit (Druck und Spannweite) an den sechs Testbauwerken; Bildgrundlage, Hochskalierung und Zwischenbilder im Browser (aktueller Stand); Strahlenlicht mit Referenzbild durch Pfadverfolgung aus eigenen Daten; Explosion nach Energie mit Druckwelle und Stoffwerten; Nebel, Wolken und Tageszeit; Threads im Kern (aktueller Stand); Feuer und Rauch.

### Berichte von ChatGPT vom 01.12. (Branch `research/hestia-reports-2026-12-01`, Stand `dbcbde32`, 27 Dateien, 351 MB)

Erste Lieferung (`bb183e98`, 20 Dateien): Gegenprüfung 2.3d mit Schuttschicht, Bauwerke, sechs Biome, Welt-Vertrag, Stadt-Baukasten, WebGPU-Stand, Windraster V5. Zweite Lieferung (`dbcbde32`, 7 Dateien): Tragfähigkeit als „Regeln D und S“, Strahlenlicht mit Referenzbild (fünf Archive); beide geprüft, Urteile unten. Leer geliefert: Bericht zu Threads (0 Byte). Noch nicht geliefert: Explosion nach Energie, Nebel und Wolken, Feuer und Rauch. Die Prüfung läuft über Unteragenten; Urteile werden hier nachgetragen. Das Urteil zur Gegenprüfung 2.3d steht in Abschnitt 4.

**WebGPU-Stand (Bericht geprüft durch Unteragent mit Webquellen, 25 Aussagen):** Die Browser-Seite stimmt fast durchweg; zehn zufällig gezogene Quellenangaben existieren und sagen, was der Bericht behauptet.

- Ohne Schalter nutzbar (Chrome und Edge ab 155): Zeichenfläche mit `rgba16float` und Ausgabe mit großem Helligkeitsumfang (`toneMapping: extended`, seit Chrome 129), lineare Farbräume der Zeichenfläche (155), grobe Zeitstempel (100 Mikrosekunden), Immediates (150), `texture-formats-tier1`, `dual-source-blending`, `clip-distances`, `float32-filterable`.
- Nur mit Abfrage und Ausweichweg: `shader-f16`, `subgroups`, `texture-formats-tier2`, `bgra8unorm-storage`.
- Nur mit Entwicklerschalter: feine Zeitstempel, Bindless.
- Aus einer Webseite nicht erreichbar sind die Produkte der Hersteller (DLSS, XeSS, FSR 4, deren Zwischenbilder) und die Strahlverfolgungs-Hardware (Normung erst im Oktober 2026 begonnen), dazu die Kontrolle über die Bildausgabe. Die Wirkung lässt sich teilweise selbst bauen: zeitliche Hochskalierung der Klasse FSR 2/3 (offen, WGSL-Ports vorhanden), Strahlen in Rechenshadern durch die eigene Voxelstruktur (in V3c gemessen), eigene Zwischenbilder (denkbar, unerprobt). Nicht selbst baubar in vertretbarem Aufwand: Hochskalierung mit gelernten Netzen in Herstellerqualität. Der volle Zugriff kommt mit dem nativen Bau aus derselben Codebasis.
- Freie Bausteine: `pmndrs/upscaler` (MIT, WGSL, FSR-1-Port und zeitliche Hochskalierung, erst seit Juli 2026), `sp-fidelity` (FSR-2/3-Port, laut eigener Angabe vollständig von KI-Agenten erzeugt, nur auf Apple geprüft: als Lesevorlage, nicht als Abhängigkeit), three.js `TRAANode`, `TAAUNode`, `FSR1Node`.
- Warnung aus den Messungen: In der einzigen gemessenen Szene war das hochskalierte Bild teurer als das native (4,30 gegen 3,0 ms). Hochskalierung lohnt erst, wenn das Bild teuer ist, also mit Strahlenlicht.
- Fehler im Bericht beim nativen Weg: wgpu hat Strahlabfragen experimentell auch unter DX12, nicht nur Vulkan; für DLSS gibt es eine gepflegte Anbindung (`dlss_wgpu`), aber nur unter Vulkan. Das widerspricht der Empfehlung „DX12 als Grundlage": XeSS und FSR-Zwischenbilder wollen DX12, DLSS über die Anbindung Vulkan.
- Nicht prüfbar: Verhalten der Ausgabe mit großem Helligkeitsumfang auf den drei Testgeräten; tatsächliche Funktionslisten der drei Grafikkarten.
- Reihenfolge für die Bildspur: 1 Funktionslisten der drei Karten auslesen, 2 lineare Farben mit Tonwertkurve, 3 Tiefe und Bewegungsvektoren ohne Zittern, 4 zeitliche Kantenglättung, 5 Strahlenlicht in Rechenshadern (im Bericht ausgelassen, obwohl sein Entrauschen 3 und 4 braucht), 6 zeitliche Hochskalierung, 7 nativer Bau, 8 Zwischenbilder.
- Nachtrag (vom Planer nachgelesen): AMD bietet seit dem 28.10.2026 die Hochskalierung FSR 4.1.2 auch für die RX 7900 XTX an (laut AMD 3,07 ms bei 4K im Leistungsmodus, nativ gemessen); die Zwischenbilder von FSR 4 verlangen weiter eine RX 9000. Das zählt erst im nativen Bau. Zwischenbilder im Browser sind als eigenes Verfahren möglich, aber die Seite kann nicht steuern, wann ein Bild erscheint. Der Bericht rät, vorher die einfachere Bauart zu prüfen: Simulation mit 60 Schritten je Sekunde, Darstellung mit 120 echten Bildern, die zwischen zwei Simulationsständen interpolieren. Abschnitt 2 (Farbkette in fünf Schritten) und Abschnitt 4 (Bewegungsvektoren je Geometrieart mit Fehlerfällen) sind die Vorlage für den Auftrag „Bildgrundlage". Nachgeprüft am 01.12.: `pmndrs/upscaler` 0.6.0 (MIT, vom 27.11.2026) samt der Zeitangabe 1,57 ms stimmt; FSR 4.1.2 für die RX 7900 XTX stimmt; die Bausteine von three.js gibt es in r187 als Beispiele, nicht im Kern der Bibliothek.

**Welt-Vertrag „Große Welt" (Python-Referenz, geprüft durch Unteragent: 157 Tests selbst ausgeführt, alle bestanden; eigene Grenzfälle):** gut und weit ausgearbeitet, mit einer großen Lücke.

- Direkt übernehmbar: vier Ladezustände (nicht geladen, bekannt leer, bekannt voll, geladen gemischt). An einer Grenze zu „nicht geladen" wird aufgeschoben, nie „abgelöst" gemeldet; ein voller Block ist für sich kein Anker. Arbeit in Bearbeitung hält ihre Blöcke fest; Entladen nur mit Sicherungspunkt; späte Ergebnisse eines alten Laufs werden abgewiesen; Weltänderung und Bruchstück-Übergabe in einem Schreibvorgang.
- Direkt übernehmbar: Änderungsketten mit Abbildern und Rückgängig. Ein Krater (5.388 Zellen, 9 Blöcke) war nach Entladen, Neuladen, Verdichten und Rückgängig bytegleich, auf drei Geländen geprüft. Schwäche: Alte Historie wird nie gekürzt.
- Direkt übernehmbar: kompakter Zusammenhang je Block, 64 Byte ohne und 8.256 Byte mit Kennungen; über 23.552 echte Geländeblöcke im Mittel 1.397 Byte je Block gegen heute 120.832 Byte, also rund 86-mal kleiner. Kennungen sind über Änderungen hinweg nicht stabil; das muss ergänzt werden.
- **Größte Lücke:** Die Zusammenhangssuche findet auf großem verbundenem Gelände kein Ergebnis im Budget (freie Platte ab 37 × 37 Blöcken, Pfeiler auf einer Bodenplatte von 40 × 40 Blöcken, Oberfläche der ganzen Lagune). Es fehlt ein früher Ausstieg, sobald ein Anker in der Nähe erreicht ist, oder ein Verfahren über Hierarchiestufen.
- Falsches Halten statt falschem Fallen: Eine Brücke, deren zweite Hälfte in einem nicht geladenen Block liegt, bleibt nach Verlust beider Pfeiler stehen, bis der Block geladen ist. Das ist die vorsichtige Wahl; die Regel für Physik an der Grenze fehlt noch.
- Nachladen: 176 neue Spalten je 2 m Fahrt; bei Richtungswechsel mit 50 m/s bis 3.672 Spalten auf einmal. Es fehlt eine Mengenbegrenzung.
- Speicher: Töpfe summieren sich auf 640 MiB; am Ende der Fahrt mit 50 m/s rund 398 MiB belegt, aber nur für dieses Gelände. Grobe Stufen bleiben im Speicher. Die Hierarchie bis 1 km unter Fahrt und Änderungen ist nicht gemessen. Alle Zeiten sind Python-Zeiten und liegen weit unter Echtzeit; sie sagen nichts über Rust.
- Fehlt: Bruchstück in der Warteschlange über ein Entladen und einen Neustart hinweg; Speicheranbindung im Browser; Speichergrenze von WASM.

**Windraster V5 (geprüft durch Unteragent: 58 Tests und alle 20 Rechenfälle selbst ausgeführt, Ergebnisse identisch; eigene Nachrechnung):** Verfahren B ist die Grundlage, aber nicht wie geliefert.

- Verfahren A (jedes Teil als Ganzes verschieben) scheidet aus: An den Gelenken reißen Lücken bis 6 Zellen (37,5 cm) auf.
- Verfahren B (zusätzlich schichtweise Scherung): Lücken höchstens 1 Zelle. Auslenkung der Kronenspitze im Sturm 0,50 bis 0,90 m bei Bäumen von 6 bis 10 m, in der Brise 0,13 bis 0,19 m. Das Ziel ist erreicht, aber die Verstärkung wurde darauf eingestellt; es ist eine Eichung, kein Ergebnis der Physik.
- Fehler im gelieferten Verfahren: Es rundet an jedem Glied der Elternkette. Dadurch springt ein Baum bis 4 Zellen (25 cm) zwischen zwei Bildern. Mit einer einzigen Rundung am Ende (vom Unteragenten nachgerechnet) höchstens 1 Zelle je Bild, weniger Lücken (bei P01 1.057 statt 2.534 offene Flächenpaare) und weniger Überlappungen, bei gleicher Auslenkung.
- Es gibt keinen Shader, nur Python. Die Elternkette muss je Baum und Bild auf dem Prozessor gerechnet werden; im Shader bleibt nur der letzte ganzzahlige Schritt.
- Hauptkosten: zusätzliche Flächen, weil Teile gegeneinander verschoben werden. Verfahren B braucht 171 bis 535 % mehr Rechtecke, bei P01 fast das 16-Fache. Nicht selbst nachgezählt.
- Bildeindruck der GIFs: langsames, blockiges Neigen in starren Stücken, kein Schwanken von Laub. Der Wind wiederholt sich alle 4 Sekunden und kommt aus einer Richtung.
- Bruchregel: nur ein Entwurf mit angenommenen Festigkeiten; Holz bricht darin nie.
- Bedingung an die Engine: Pflanzen stehen auf dem Raster, ohne freie Drehung und ohne Skalierung (in 3.1 seit Bildhalt 3 erfüllt).
- Datenlayout für einen Auftrag: je Teil 16 Byte fest (Kennung, Elternteil, drei Höhen, Klasse, drei Beiwerte), je Baum und Bild 32 Byte je Teil (Grundversatz und Neigung in x und z als Festkommazahlen, Ankerhöhe), je Eckpunkt Teilnummer und Schichthöhe.

**Bauwerke als Voxelmodelle (geprüft durch Unteragent: alle 12 Dateien mit eigenem Leser geprüft, Prüfskript der Lieferung ausgeführt):** vollständig und sauber, für Zerstörungstests brauchbar.

- Zwölf Modelle im Raster 0,125 m: Haus (45.533 und 56.297 Zellen, 9,1 und 9,9 m hoch), hohler Turm mit Treppe (35.904 und 52.154), Steinbrücke (45.980 und 59.756), Mauer (9.634 und 17.340), Holzscheune (29.831 und 34.013), Ruine (16.266 und 17.204). Jede Achse höchstens 127 Zellen, also je Modell eine Datei.
- Stoff je Voxel als Palettenindex 1 bis 4 (Mauerwerk, Holz, Ziegel, Fundament); Teilnummern und Auflagergruppen stehen im JSON. Datei und JSON stimmen überein.
- Jedes Modell ist ein zusammenhängendes Stück. Die Auflagergruppen sind echte Lastpfade: Entfernt man sie, trennen sich 24.000 bis 44.000 Zellen vom Sockel. Der Schwerpunkt liegt bei allen zwölf über der Aufstandsfläche; größte Auskragung 0,19 m.
- Wände der Häuser 2 Zellen (0,25 m), der Türme 3 Zellen. Decken, Dachstuhl und Treppen sind vorhanden.
- Außenflächen in voller Feinheit: 6.500 bis 58.000 je Modell.
- Abweichung vom Vorlagenbild: Das Bild zeigt ein halb eingestürztes Haus, geliefert ist ein unversehrtes. Für Zerstörungstests ist das richtig so. Das Dach ist als Treppe gestuft.
- Offen: Ein in der Lieferung genannter Ordner mit Prüfbelegen fehlt. Die Brücke steht nach der geometrischen Regel auch ohne Mittelpfeiler; das ist die bekannte Lücke der Standregel, kein Fehler der Modelle.

**Sechs Biompakete (geprüft durch Unteragent mit eigenem Leser; Hauptaussage vom Planer nachgerechnet):** als Daten vollständig, aber die Geländeformen sind nicht biomtypisch.

- Alles Bestellte liegt vor: je Biom ein Höhenfeld über 1 km (8.001 × 8.001 Stützstellen), drei Ausschnitte 64 × 64 m in voller Feinheit, ein Würfel 64 m, Stofftabelle, Pflanzen, Verteilung. Alle 24 Ausschnitte sind lesbar (Prüfsummen stimmen); Stoffkennungen passen zu einer Tabelle mit 15 Zeilen. Höhenunterschied je Ausschnitt höchstens 11,4 m, passt also in den Kern von 16 m.
- Überhänge sind echte Voxel (rund 24.000 Spalten je Ausschnitt, 9 %); 18 bis 24 % mehr Außenflächen als ein reines Höhenfeld.
- **Hauptmangel:** Die 64-m-Ausschnitte aller sechs Biome haben dieselbe Form, eine Felsstufe neben einer Ebene. Ihre Höhenkarten stimmen zwischen den Biomen zu 98 bis 99,8 % überein (vom Planer an allen drei Ausschnitten und am Würfel nachgerechnet). Die 1-km-Höhenfelder unterscheiden sich dagegen (Übereinstimmung 0,07 bis 0,70). In den Ausschnitten unterscheiden sich die Biome also nur durch Stoffe und Pflanzen.
- Der Bericht nennt das selbst als Absicht (vom Planer nachgelesen): ein einheitlicher Teststreifen (x 384 bis 576 m, z 448 bis 512 m) mit vergleichbaren Felskanten in allen Biomen. Die biomtypischen Großformen (Tafelberge, Kegel mit Krater, Schluchtwände) stehen nur im 1-km-Höhenfeld und sind dort nicht als feine Voxel ausgearbeitet. Die eigene Bildabnahme des Berichts erfüllt je Biom 0 bis 3 von 4 Zielbändern (Wüste 1, Hochland 0, Savanne 1, Dschungel 2, Vulkan 3, Kristall 3).
- Ebenen zu 90 % völlig flach. Terrassenstufen in den 1-km-Feldern (Savanne: 27 % der Stützstellen auf 4-m-Stufen). Der Würfel ist Ausschnitt 2 mit 24 m Fels darunter. Stoffe haben je zwei Flächenfarben, keine Schichtung.
- Loses Material: Wüste rund 1,0 Mio. Zellen Sand, Vulkan 0,25 bis 0,38 Mio. Asche, Kristall 0,65 Mio. Geröll. Das sind Testdaten für die Schuttschicht.
- Pflanzen: 288 Modelle (8 Vorlagen × 6 je Biom), alle gültig (Teile ergeben das Modell, hängen zusammen, berühren das Elternteil, haben Anker), Raster stimmt. Nur 1 von 288 ist eine reine Umfärbung. Verteilung auf dem Raster mit Vierteldrehungen, ohne Skalierung.
- **Falle für den Einleser:** Jede `.vox`-Datei ist in 4 Kacheln zerlegt (der Dschungelriese in 8) und nutzt einen Szenengraphen. Wer nur das erste Modell liest, erhält ein Viertel.
- Der Dschungelriese ist 19,9 m hoch, mehr als der Kern von 16 m.
- Besonderheiten (Lava, Leuchten, Kristallbruch) sind nur Daten und Regeltext; nichts davon wurde simuliert.
- Vorschaubilder weit von den Konzeptbildern entfernt: keine Tafelberge, kein Vulkankegel, keine Schlucht, keine Kristallnadeln; Kontrast 2 bis 7 gegen 9 bis 15 in den Vorlagen.
- Kostenangaben exakt nachgerechnet (Wüste, Ausschnitt 1: 34.070.098 Zellen, 1.725 gemischte Blöcke, 464.490 Flächen).
- Rangfolge für die Engine: 1 Wüste, 2 Hochland, 3 Savanne, 4 Kristall, 5 Dschungel, 6 Vulkan.
- Folge: Stoffe, Pflanzen und loses Material sind übernehmbar. Für die Geländeformen braucht es feine Ausschnitte an den typischen Stellen des jeweiligen 1-km-Felds (Tafelberg, Kraterrand, Schluchtwand, Kristallgruppe) statt im Teststreifen, bevor der Auftrag „Testgelände als Daten" mehr als die Wüste aufnimmt.

**Stadt-Baukasten (geprüft durch Unteragent: alle 35 Datensätze mit eigenem Leser, 52 gelieferte Tests ausgeführt, eigene Rechenprobe zu Druck und Spannweite):** als Testdaten für Zerstörung brauchbar; die Einsturzregel fehlt.

- 35 Datensätze als Voxeldaten, alle gültig: je ein zusammenhängendes Stück, Palettenindex gleich Stoffkennung 1 bis 7, Wände mindestens 2 Zellen, Decken, erreichbare Treppen.
- 8 kleine Gebäude (30.800 bis 79.600 Zellen, bis 3 Geschosse), 6 mittlere (215.000 bis 429.000 Zellen, 4 bis 7 Geschosse), Einzelobjekte (Kugeltank 31.650, Stehtank 44.814, Containerstapel 74.240, Portalkran 55.496, Viadukt 87.936, Startturm 65.072, dazu Fußgängerbrücke, Schornstein, Laterne, Fahrzeuge), 9 Regelteile. Große Gebäude nur als Entwurf (Hochhaus geschätzt 2,58 und 3,93 Mio. Zellen).
- **Testblock S01:** 512 × 512 × 128 Zellen, genau die Größe des Kerns. 2.946.022 feste Zellen (Erde 2,336 Mio., Beton 357.000, Stahl 124.000), 8 Bauwerke, jedes zellgleich mit seiner Quelle. Außenflächen 856.490 bei 0,125 m und 214.340 / 51.214 / 12.234 bei 0,25 / 0,5 / 1 m. Ein Plan für ein Viertel von 256 m liegt bei.
- Tragwerksdaten sind lesbar (Gruppen, Abschnitte, Fugen), aber wenig trennscharf: 133 von 156 Gruppen sind als „tragend" markiert. Entfernt man nur die Stützen im Erdgeschoss, bleibt der Rest zu 100 % verbunden.
- **Der bestellte Punkt „geschossweiser Einsturz" ist nicht gerechnet**, kein Code, kein Test. Der Vorschlag selbst ist aber konkret und brauchbar (vom Planer nachgelesen): ein Lastkonto je Deckenfeld und begrenzte Auflagerkräfte. Je Deckenfeld drei Gleichungen (Summe der Auflagerkräfte gleich Gewicht, Momente um zwei Achsen); jede Auflagerkraft liegt zwischen 0 und ihrer Tragkraft; die Lasten der Geschosse darüber kommen dazu. Ohne Obergrenze ist das genau die heutige Schwerpunktregel, mit Obergrenze erkennt sie überlastete Stützen. Das ist der Kandidat für die Lastrechnung im Kern.
- Rechenprobe des Berichts an drei Gebäuden gegen den Referenzlöser (Stützenfüße werden der Reihe nach entfernt; Zahl ist der erste Eingriff mit Befund): Wohnhaus B auf Stützen: Schwerpunktregel 6, mit Kraglänge 1, Referenz 9. Werkhalle A: 14, 14, Referenz 11. Wohnblock A: 15, 9, Referenz 12. Berichtigung vom 01.12. abends: Diese Werte gehören zu einer Gruppenregel des Stadt-Berichts, nicht zur Kernregel. Die treu nachgebaute Kernregel meldet bei 11, 17 und 18 (siehe Regel R), an allen drei Gebäuden also zu spät.
- Eigene Rechenprobe des Unteragenten: Die Druckregel schlägt nie an (höchste Auslastung 0,82). Die Spannweitenregel mit den Abständen des Baukastens (Beton 3 m) meldet unversehrte Gebäude als gebrochen. Mit rund 5 m (Beton 5,4, Stahl 6, Ziegel 3,25, Holz 3; das Viadukt braucht 10,5 m) und einer Schwelle von 10 % ungestützter Masse trifft sie die exakte Referenz bei 2 von 3 Gebäuden. Das ist eine Eichung, keine Bestätigung. Heraus kommt ein fleckiger, gleichzeitiger Bruch, kein Einsturz Geschoss für Geschoss. Dafür braucht es eine Lastrechnung von oben nach unten.
- Mängel: Tanks mit 3 Zellen Wandstärke wiegen 470 bis 660 t; der Portalkran ist kein Portalkran; das Bild ist weit von den Konzeptbildern entfernt (Kästen; Kanal ohne Wasser).

**Schuttschicht (C++-Rechenprobe; geprüft durch Unteragent: alle 11 Tests und der Lauf über 1.800 Schritte selbst ausgeführt, eigene Grenzfälle und 400 Zufallsszenen):** Datenvertrag und Bilanz sind übernehmbar; vier Regeln sind noch nicht reif.

- Einheit: Eine Zelle fasst 16.711.680 Volumenteile (255 × 65.536; deckt die bisherigen Teiler für loses Material und Wasser ab). Loses Material und Wasser teilen sich diesen Raum; eine feste Zelle enthält nichts anderes. Auflockerung je Stoff als Bruch (zum Beispiel 2/3, also 1,5-faches Volumen); der Rest der Ganzzahldivision wird je Quelle mitgeführt.
- Speicher: Referenz 40 Byte je Zelle. Vorschlag kompakt 12 Byte je Zelle, 50.240 Byte je Block. Das ist nur gerechnet, nicht gebaut; gemischte Stoffe in einer Zelle brauchen einen Nebenspeicher, der nicht beschrieben ist.
- Nachgestellt: Wiederholung bitgleich (zwei Läufe und ein Wiederaufsetzen ab Schritt 1.500, Prüfsumme `b626e1c6…`). Erhaltung in allen 1.800 Schritten exakt (aus den Rohdaten nachgerechnet). Block- und Vorzeichengrenzen exakt und symmetrisch. 400 Zufallsszenen ohne Bilanzfehler und ohne schwebendes Material.
- Einschränkung der „echten Daten": Die Partikel stammen aus 2.3c (35.123 Zellen in 5.685 Gruppen), nicht aus 2.3d, und tragen alle die Stoffkennung „unbekannt". Eine einzige Gruppe mit 8.364 Zellen (24 % der Menge) kommt als ein Punkt an; ihre Grundfläche ist geraten. Deshalb sind am Ende des Laufs erst 48 % abgelegt.
- **Mangel 1, festsitzendes Material:** Aus einer Punktquelle bleiben 1 bis 8 % dauerhaft auf einem Wartekonto, obwohl daneben Platz ist (Grenze der Reichweite je Paket). In der Bilanz erhalten, im Bild unsichtbar: das alte Problem in klein.
- **Mangel 2, endlose Bewegung:** 10 von 400 Zufallsszenen kommen nie zur Ruhe (zwei davon über 420.000 Schritte geprüft). Betroffen sind Gemische aus Stoffen mit verschiedenen Böschungswinkeln auf unebenem Grund.
- **Mangel 3, Budget:** Die Arbeit an den Warteschlangen wird nicht gezählt (rund 4,4 ungezählte Schritte je Auftrag). Eine Explosion mit Radius 12 stellt 7.153 Änderungen auf einmal ein. Das Budget ist keine harte Zeitgrenze.
- **Mangel 4, Böschung:** Der Hügel ist nicht rund: rund 26° entlang der Achsen, rund 35° über die Diagonalen.
- Weitere Grenzen: Die Gruppe mit 8.364 Zellen braucht 5.847 Schritte (97 s) bis zur Ruhe. Material, das unter die Welt fällt, wird nur archiviert, ohne Rückweg. Explosionen werfen Material höchstens 1 bis 2 Zellen weit.
- Darstellung nur als Vorschlag gerechnet: je lose Zelle ein Quader mit Füllhöhe, nur Außenflächen; 56.686 Rechtecke für 29.665 lose Zellen. Zeit für Netzbau und Hochladen nicht gemessen.
- Zeit: 4.096 Zellbesuche je Schritt kosten im 95-%-Wert 2,6 ms, höchstens 10,9 ms (Prüfrechner); im Bericht 4,1 bis 17,6 ms.
- Fehlt für den Kernauftrag: Stoff und Form der Partikel aus dem Kern (die Schnittstelle liefert heute keins von beiden); Rust-Layout mit Speichermessung; Kosten des Netzbaus; Wasserfluss und Poren; bewegte Körper als verdrängendes Volumen; ein gemeinsamer Schreibvorgang für Gelände und Schutt.

**Regeln D und S zur Tragfähigkeit (Python-Rechenprobe gegen den exakten Referenzlöser; 32 Tests und der Hauptlauf über 54 Zustände nachgestellt, Tabellen identisch; Bericht vom Planer gelesen; Quelltext gelesen und rund 40 eigene Grenzfälle gegen den Referenzlöser gerechnet durch Unteragent):** ehrlicher Bericht mit klarem Ergebnis: D und S lösen das Problem der Lasten nicht.

- Regel D: Für jede waagerechte Schnitthöhe wird das Gewicht des zusammenhängenden Teils darüber mit der Druckfestigkeit der Fugen im Schnitt verglichen. Das ist streng: Ist das Gewicht größer, gibt es kein Gleichgewicht. Gerechnet wird in einem Durchgang von oben nach unten.
- Regel S: lichte Weite zwischen zwei Auflagern höchstens k × Dicke (Stein 8, Mauerwerk 6). Reine Spielregel, nicht aus der Biegelehre abgeleitet. Sie gilt nur für gerade Streifen mit zwei Auflagern; bei Kragarm und Bogen meldet sie „nicht anwendbar".
- Ergebnis an den sechs Testbauwerken (27 Abbaustufen, davon 14 nicht standfest): D und S zusammen erkennen 6, und zwar nur die, die ohnehin keinen Ankerpfad mehr haben. Der Druck allein erkennt 0. S erkennt 0 und meldet 1 Fehlbruch (Brücke, Stufe 2). 8 Brüche werden übersehen: Halle 2 und 3, Turm 2 und 3, Haus 2 und 3, Brücke 3, Bogen 1.
- Grund: Der Druck ist nie das Problem. Unversehrt liegen die Bauwerke bei 0,09 bis 0,19 MPa gegen Grenzen von 0,6 und 0,8 MPa (Reserve 4- bis 7-fach). Sie versagen an Momenten und Lastverteilung. Der Bericht zeigt, dass es keine Druckgrenze für Mauerwerk gibt, die Turm und Haus beide richtig trifft (nötig wären mindestens 0,161 und zugleich unter 0,150 MPa). Das deckt sich mit der Prüfung des Stadt-Baukastens (höchste Auslastung 0,82).
- Wo D hilft: Haus auf einer einzigen dünnen Stütze (2,06 MPa, bricht), hoher Turm auf zwei Füßen (0,73 MPa, bricht), auch im Raster der Engine (774 Zellen auf zwei Zellen: 0,95 MPa). Wo S hilft: Balken mit 250 m Spannweite. Nicht erkannt: Bogen ohne Widerlager, langer Kragarm.
- Vergleich des Planers mit der heutigen Regel im Kern (2.3d, Schwerpunkt und Kraglänge): Sie lässt die sechs Bauwerke nach dem 2., 3., 3., 3., 1. und 2. entfernten Auflager fallen; die Referenz verlangt 2, 2, 2, 3, 1, 3. Die heutige Regel trifft also 3 von 6 genau, liegt zweimal eine Stufe zu spät und einmal eine zu früh. D und S verbessern daran nichts.
- Übertragung auf 0,125 m: gleiche Entscheidungen, 4-mal so viele Schnitte, 16-mal so viele Streifen. Stoffwerte als Vorschlag (Stein 0,8 MPa und k 8, Mauerwerk 0,6 und 6, Beton 1,2 und 10, Stahl 10 und 20, Holz 0,4 und 12, Füllstoff 0,15 und 0); nur Stein und Mauerwerk sind an den Testbauwerken geprüft.
- Einsturz Geschoss für Geschoss: nur eine Rechnung mit drei vorab getrennten Geschossen und angenommener Bremsstrecke, kein Voxelversuch. Die Aussage dahinter trägt: Eine Formel für das ganze Gebäude erzeugt keinen solchen Einsturz. Nötig ist eine Regel, die die Bruchstelle liefert; danach fällt der obere Teil als Körper, und der vorhandene Aufprallbruch erledigt den Rest.
- Kein Enginecode, keine Kostenmessung. Die drei Rust-Dateien im Paket sind Kopien aus 2.3d.
- Quelltextprüfung: Der Code tut, was der Bericht beschreibt. Drei Stellen verdecken Brüche. Erstens wird jeder Teil übersprungen, der einen Anker enthält, auch ein von oben hängender; die Referenz lässt hängendes Mauerwerk schon ab 2 Zellen reißen, D und S schweigen. Zweitens summiert D alle Kontaktflächen eines Schnitts und kennt keine Ausmitte: Steht die Stütze eine halbe Zelle neben der Mitte, zeigt D die Auslastung 0,75, die Referenz ist nicht standfest. Drittens schlägt D bei zwei Stützen unter einer schweren Platte nie an (Auslastung 0,72 bis 0,89), obwohl die Referenz Bruch meldet; dort versagt die Platte auf Biegung.
- Wo D stimmt: Bei einer mittigen Stütze ist D exakt (der Wert der Referenz ist der Kehrwert der Auslastung). Im zweigeschossigen Rahmen mit schweren Decken schlägt D nach zwei entfernten Stützen richtig an. Nach nur einer entfernten Stütze übersieht D den Bruch (Auslastung 0,90).
- Spannweite: Balken unter Eigengewicht brechen in der Referenz bei 6,4 bis 7,9 m (tragender Stoff) und 2,75 bis 3,4 m (Mauerwerk), fast unabhängig von der Dicke. S mit k mal Dicke meldet dünne Balken viel zu früh (ab 1,1 m statt 7,9 m). Eine feste Spannweite je Stoff passt besser zur Referenz; das deckt sich mit der Eichung am Stadt-Baukasten (Beton 5,4 m, Ziegel 3,25 m).
- Wertung im Bericht zu günstig: „Kein Signal" zählt als richtig, auch wenn gar nichts geprüft wurde (8 der 31 richtigen Negativen). Die 54 Zustände sind nur 37 verschiedene. Der Faktor 8 ist genau der größte Wert unter den standfesten Prüffällen, also an der Prüfmenge eingestellt.
- Kosten: rund 10,7 Fugenbesuche je Zelle, für eine volle Welt 3,6 bis 4 × 10⁸ je Durchgang; kein Nachführen nach einem Eingriff. Die Einsturzrechnung hängt an der angenommenen Bremsstrecke: Ab 0,37 m bliebe schon das erste Geschoss liegen.
- Folge: D übernehmen als örtliche Prüfung, die den überlasteten Querschnitt zerdrückt (das Material wird Schutt). S nur als Spielregel, falls der Eigentümer sie will (k 8 bricht die Testbrücke früher als die Referenz, k 13 nicht). Für Momente und Lastverteilung ist der Vorschlag aus dem Stadt-Bericht (Auflagerkräfte je Deckenfeld) der nächste Kandidat; er ist noch nicht gerechnet.

**Strahlenlicht, Speicherbedarf und Referenzbild (fünf Archive, Bericht 57 KB; vom Planer vollständig gelesen, Bilddaten nachgerechnet, Angaben zum eigenen Renderer am Quelltext geprüft, 21 Quellenaussagen durch Unteragent im Web geprüft, Pfadverfolger durch Unteragent nachgebaut und Quelltext gelesen):** der gehaltvollste Bericht der Lieferung. Er enthält drei Teile: eine Einordnung der neuen DirectX-Funktionen vom Oktober, einen Umbauplan für unser Strahlenlicht mit Speicherrechnung, und das Referenzbild.

Teil 1, neue DirectX-Funktionen (Anlass war die Meldung „220-mal schneller"):

- Am 28.10.2026 hat Microsoft drei Funktionen als Vorschau gezeigt: Geometrie in kleinen Gruppen (CLAS), eine in Bereiche geteilte oberste Suchstruktur (PTLAS) und Bauaufträge direkt von der Grafikkarte. Bestätigt.
- Die 220-fache Beschleunigung steckt allein im Neubau der Suchstruktur (720 ms gegen 1,0 ms); das Strahlenschießen selbst wurde etwas langsamer (1,8 gegen 2,0 ms). Der Vergleich ist künstlich: Die alte Variante baut für jede Kopie eine eigene Struktur, obwohl man sie teilen könnte. Das steht in Microsofts eigenem Beispieltext (bestätigt).
- Für uns: Im Browser nicht erreichbar. WebGPU hat keine Strahlverfolgung der Hardware; die Normung hat im Oktober 2026 erst begonnen (bestätigt). Nativ laufen die neuen Funktionen auf allen RTX-Karten und auf Radeon RX 9000; die RX 7900 XTX ist nicht gelistet, für die Arc 140T fand sich kein Eintrag. Die RTX PRO 500 hat 6 GB und 35 bis 75 W.
- Die Ideen dahinter hat Hestia schon oder kann sie selbst bauen: kleine wiederverwendbare Blöcke, nur geänderte Bereiche neu bauen, eine Pflanzenvorlage für viele Exemplare, früh entscheiden, ob ein Block leer oder voll ist.

Teil 2, Umbauplan für unser Strahlenlicht:

- Befund am eigenen Renderer (vom Planer am Quelltext von 3.1 bestätigt): Der Lichtdurchgang schießt einen Sonnenstrahl bis 64 m und vier kurze Strahlen bis 1,5 m und erfährt nur „getroffen oder nicht". Er kennt weder Farbe noch Stoff des Treffers; farbiges Rückstrahllicht ist so nicht möglich. Pflanzen und Ferne fehlen in der Strahlstruktur.
- **Speicher:** Die Bildpuffer sind das Große, nicht die Voxel. Zwei Positionsbilder mit 16 Byte je Bildpunkt und zwei Normalenbilder, dazu der Zwischenspeicher für Pflanzen: 150 MiB bei 1080p, 601 MiB bei 4K. Die Strahlstruktur des Geländes braucht 4 MiB. Vorschlag: statt der Position nur die Tiefe speichern (4 statt 16 Byte) und die Position zurückrechnen; spart 285 MiB bei 4K. Gerechnet (vom Planer nachgerechnet), nicht gemessen. Wichtig für die Arc, die sich den Arbeitsspeicher teilt, und für die RTX PRO 500.
- Stoff je Treffer sparsam speichern: 8 Byte je Block und 4.096 Byte nur je gemischtem Block ergeben 6,75 MiB für das Gelände (1.710 von 9.216 Blöcken sind gemischt) und 33 MiB für alle 160 Pflanzenmodelle.
- Pflanzen: Geometrie je Vorlage einmal, jedes Exemplar nur mit seiner Lage. Licht je Pflanzenfläche zu speichern ist zu teuer (ein Baum hat 46.646 Flächen; 1.000 Bäume wären 356 MiB). Also nur ein begrenzter Nahbereich, Startwert 32 bis 64 MiB.
- Eine Schnittstelle für alle Lichtverfahren mit drei Abfragen: nächster Treffer mit Stoff, „verdeckt ja oder nein", Durchlass. Darunter darf die Suchstruktur wechseln, ohne dass sich das Licht ändert.
- Rückstrahllicht: Lichtsonden im Raster als Grundlage (2-m-Raster im Kern: 9.801 Sonden, 14,5 MiB, 1,25 Mio. Strahlen für eine volle Auffrischung), dazu wenige Detailstrahlen und ein zeitlicher Filter. Als Gegenversuch ein räumlicher Zwischenspeicher nach dem Vorbild SHaRC (20 bis 40 MiB). Wiederverwendung von Stichproben (ReSTIR) erst bei vielen Lampen.
- Acht Regeln für Explosionen und Wind, unter anderem: Bild, Stoff, Strahlstruktur und Körperlage gehören zum selben Stand; neue Flächen bekommen sofort direktes Licht und verwerfen alte Bildgeschichte; eine entfernte Wand ändert Schatten weit weg; bei Wind kommen Bild und Strahlgeometrie aus derselben Stellung; fehlende Geometrie darf nie „freie Sicht" melden.
- Stufentabelle des Berichts: Basis bis 1 Mio. Strahlen je Bild (Schattenkarten, Umgebungsverdeckung, grobe Sonden mit 4 bis 8 m), Standard 1 bis 2 Mio. (Sonden mit 2 m im Nahbereich), Hoch 2 bis 4 Mio. (Detailstrahlen, begrenzter Flächenspeicher). Vorschläge ohne Messung.
- Fremdprojekte als Lesevorlagen (Existenz und Lizenz bestätigt): voxolith/renderer (Browser, MIT; passendste Datenhaltung), dubiousconst282/VoxelRT (MIT; Vergleich der Suchstrukturen: Der Sieger bei Kamerastrahlen gewinnt bei Rückstrahlung nicht), jamescatania1/voxel-raymarching (MIT), wistrand/voxler (Apache-2.0), dust-engine/dust (MPL-2.0). SHaRC steht unter einer NVIDIA-Lizenz, die offene Weitergabe und abgeleitete Werke einschränkt: als Idee nutzbar, nicht als Code.
- Teardown rechnet nach Auskunft seines Entwicklers kein echtes Rückstrahllicht, sondern weiche Schatten, Umgebungsverdeckung und Verdeckung der Spiegelungen.
- Kleine Fehler im Bericht (Webprüfung): „SHaRC v1.8.3" ist kein Veröffentlichungsstand, nur ein Zwischenstand; der Name „Tuxedo-Engine" ist nicht belegt; eine Quelle zur Arc 140T ist unpassend. Nicht erwähnt: Die RTX PRO 500 ist vor allem durch ihre Speicherbandbreite begrenzt; WGSL kennt keine 64-Bit-Zähler, ein Nachbau von SHaRC braucht den langsameren Sperrweg.
- Eine fertige offene Umsetzung in WGSL für Lichtsonden, Zwischenspeicher oder Entrauscher wurde nicht gefunden (nur ein npm-Paket `speedball-gi` für three.js, das von sich sagt, es neige zu Lichtlecks). Wir bauen das selbst.

Teil 3, Referenzbild:

- Szene: die echte Lagune aus `lagoon_64m.hvxpack` (laut Bericht alle 9.216 Blöcke geprüft) mit 128 Pflanzen aus 23 Originalmodellen; 1,3 Mio. Dreiecke, 137 Stoffe. Einschränkungen: Das Gelände ist das ursprüngliche Paket mit Terrassen, nicht die in 3.1 umgeformte Lagune, und die Pflanzen wurden für dieses Bild neu verteilt. Für einen Vergleich muss die Engine genau diese Szene laden. Kamera, Sonne, Himmel und Belichtung liegen als Daten bei.
- Verfahren: Pfadverfolgung auf dem Prozessor (Embree), bis zu 8 Streuungen, Laub mit 35 % Durchlass, Wasser als glatte brechende Fläche mit Absorption. Kein Entrauschen, keine Begrenzung heller Ausreißer. Stoffhelligkeiten, Laubdurchlass und Wasserwerte sind Annahmen.
- Sieben Bilder mit vollem Helligkeitsumfang, 1.280 × 720: Referenz mit 2.048 Pfaden je Bildpunkt, Vorstufen mit 512 und 1.024, nur direktes Licht (Sonne und Himmel), dazu 1, 2 und 4 Pfade. Alle ohne ungültige Werte.
- Nachgerechnet und gleich dem Bericht: Die beiden unabhängigen Hälften der Referenz unterscheiden sich im Anzeigebild im Mittel um 1,008 von 255 Stufen; 99 % der Abweichungen liegen unter 0,0102, der größte Ausreißer bei 95,6. Der Fehler fällt wie erwartet mit der Wurzel der Pfadzahl (Verhältnis 1,41). Üblicher Restfehler der Referenz 0,9 %; 97,7 % der Bildpunkte unter 5 %. Rund 400 Bildpunkte sind helle Ausreißer von Sonnenwegen über das Wasser (bis zum 200-Fachen der mittleren Helligkeit). Für Vergleiche diese Punkte ausnehmen oder den Median benutzen.
- **Wie viel bringt Rückstrahllicht?** Im ganzen Bild 9 % der Helligkeit. In den Schatten (34 % der Bildpunkte) 43 %, und es ist wärmer: Dort stammen 53 % des roten, 43 % des grünen und 27 % des blauen Lichts aus Rückstrahlung. Sichtbar an den Terrassenwänden und unter Pflanzen.
- **Was kostet es?** Ein Pfad je Bildpunkt braucht 6,1 Strahlabfragen (1 Kamerastrahl, 1,9 Folgestrahlen, 1,3 Schattenstrahlen, 2,0 Fortsetzungen durch Laub und Wasser). Ohne Kamerastrahl wären das bei 1080p rund 10,7 Mio. Strahlen je Bild, gegen ein Budget von 1 bis 4 Mio. Volle Pfadverfolgung je Bild scheidet auf allen Stufen aus; Rückstrahllicht muss gespeichert und mit wenigen Strahlen aufgefrischt werden.
- Bild mit 1 Pfad: stark verrauscht (mittlerer Fehler 21 von 255 Stufen), mit 4 Pfaden 10. Ein Versuch zum Entrauschen oder zu Lichtsonden fehlt in der Lieferung.
- Nachbau des Pfadverfolgers (Unteragent, Embree 4.3.0 statt 4.3.3): Bilder mit 1 und 4 Pfaden bitgleich zur Lieferung; Szenendatei mit gleicher Prüfsumme neu erzeugt (`42aaa0a9…`); Anzeigebild exakt aus den HDR-Daten reproduziert; 19 gelieferte Tests bestanden. Die volle Referenz mit 2.048 Pfaden wurde nicht neu gerechnet.
- Quelltext gelesen: kein Rechenfehler im Lichttransport gefunden (Sonne, Himmel, Abbruchregel, Laub und Wasser geprüft; keine Doppelzählung). Das Vergleichsbild „direkt" enthält Sonne und Himmelslicht samt Verschattung; die Differenz zur Referenz ist reines Rückstrahllicht von Flächen.
- Grenzen des Modells: Himmel unter dem Horizont schwarz und kein Gelände außerhalb der 64 m, Licht geht dort verloren. Laub ohne diffuses Durchscheinen, ein Blatt im Gegenlicht ist zu dunkel. Schattenstrahlen werden von Wasser blockiert. Sonnenflecken unter Wasser entstehen nur über seltene Zufallswege; das ist die Ursache der Ausreißer.
- **Wo wirkt Rückstrahllicht?** Auf beschatteten Sand- und Felsflächen 58 % der Helligkeit, auf beschattetem Gras 36 %, auf dem braunen Bodenband 47 %; in der Sonne unter 4 %.
- **Reicht eine feste Umgebungsfarbe als Ersatz?** Nein. Fehler gegen die Referenz in Stufen von 255, ganzes Bild und Schatten: nur direktes Licht 7,8 und 11,0; beste feste Umgebungsfarbe 5,9 und 8,3; Umgebungslicht nach Stofffarbe gewichtet 5,5 und 7,1. Die feste Farbe holt also rund ein Viertel; den Rest bringt nur echtes Rückstrahllicht.
- Fehlt für die Engine: Stoff, Normale und Tiefe je Bildpunkt als Daten; die Zuordnung der Engine-Stoffe zu den Helligkeiten der Referenz (die vier Geländefarben der Referenz sind neue Annahmen); die Drehregel der Pflanzen steht nur im Code. Falle: Im Szenenmanifest stehen „vorgeschlagene" Sonnen- und Kamerawerte, die nicht benutzt wurden; gültig ist `results/camera.json`.
- Gelände (vom Planer geprüft): Die Datei `lagoon_64m.hvxpack` im Paket ist bytegleich mit der aus dem Geländepaket Revision 2 (SHA-256 `93f29043…`). In den Branches von 3.1 und der Zusammenführung liegt keine solche Datei; die Engine erzeugt die Lagune selbst. Für die Referenzansicht braucht die Engine also den Einleser für `.hvxpack`, der für die Testgelände ohnehin ansteht.

Was der Planer daraus zieht (Reihenfolge in Abschnitt 7):

1. Zuerst messen und entschlacken, nicht mehr Strahlen: Speicherinventar und Zeiten je Durchgang auf allen drei Karten, Tiefe statt Position in den Bildpuffern. Das gehört in den Auftrag „Bildgrundlage".
2. Die Engine muss in linearen Farben mit derselben Tonwertkurve rechnen wie die Referenz, sonst ist kein Zahlenvergleich möglich. Erste Abnahme: das heutige direkte Licht gegen `direct_512spp`. Das ergibt den Ausgangswert.
3. Dann der Treffer mit Stoff und die Pflanzen in der Strahlstruktur (der 64er-Baum aus V3c ist die Basis). Ohne das bleibt jeder Rückstrahlversuch farblos wie in V3c.
4. Dann gespeichertes Rückstrahllicht. Ob Sonden oder Zwischenspeicher, entscheidet ein Rechenversuch von ChatGPT mit dem gelieferten Pfadverfolger bei festem Strahlenbudget, bevor ein lokaler Agent etwas baut.
5. Die neuen DirectX-Funktionen sind für den Browser ohne Bedeutung und laufen nativ auf zwei der drei Testkarten nicht. Kein Arbeitspaket.

**Threads im Kern (Bericht von ChatGPT; die Datei auf dem Branch war leer, der Eigentümer hat den Text am 01.12. übergeben; wörtlich abgelegt unter `docs/hestia/engine-v2/recherche/Bericht_Threads_WASM_2026-12-01.md`; vom Planer ganz gelesen, Aussagen zur Physikbibliothek an der eingebundenen Kopie geprüft und mit eigenen Messläufen von 2.3d abgeglichen):** vorsichtig und brauchbar; der Bericht hat selbst nichts gemessen.

Was der Bericht sagt:

- Threads mit gemeinsamem Speicher gehen im Browser. Der Bau braucht weiter eine Vorabversion von Rust, weil die Standardbibliothek neu gebaut werden muss; beim Spieler braucht es nichts Besonderes. Threads starten über Web Worker; `wasm-bindgen-rayon` verbindet das mit der Thread-Bibliothek Rayon. Die Physik läuft in einem eigenen Worker, nie im Fenster-Thread.
- Server: entweder zwei Kopfzeilen (COOP und COEP) für die ganze Seite, oder in Chrome und Edge ab Version 137 eine einzige (`Document-Isolation-Policy`), die nur das Spieldokument isoliert. Das ist leichter als bisher angenommen.
- Es braucht zwei Auslieferungen: eine mit Threads und eine ohne als Rückfall. Die Physikregeln bleiben im Rückfall gleich.
- Rapier 0.36 rechnet mit dem Merkmal `parallel` Grobphase, Kontakte, Löser und Durchdringungsprüfung auf mehreren Threads und verspricht bitgleiche Ergebnisse für jede Threadzahl.
- Kontakte werden in Paketen zu 64 Paaren verteilt, und erst ab mehr als 64 Paaren. Innerhalb eines Paars rechnet Parry seriell. Wenige große Voxelpaare würden den Nutzen begrenzen.
- Vorschlag zur Freigabe: mindestens 25 % und 1 ms weniger Physikzeit im 95-%-Wert und keine Ergebnisabweichung; Abbruch unter 15 % oder 0,5 ms. Die kleinste Threadzahl nehmen, die das Ziel erreicht.

Vom Planer geprüft:

- Unsere eingebundene Kopie ist nicht das Rapier von der Stange, sondern die Revision R03 aus dem früheren Projekt (Versionsnummer 0.36.0). Die Aussagen treffen auch auf sie zu: Die Paketgröße 64 mit Verteilung an alle Threads steht in `contacts.rs`; die Merkmale `parallel` und `enhanced-determinism` gibt es; die Tests `thread_count_determinism.rs` und `parallel_path_parity.rs` liegen bei und fordern Bitgleichheit für jede Poolgröße. Der Voxel-Kontaktcode in Parry ist seriell. Unser Kern schaltet heute keines der beiden Merkmale ein.
- Quellen nachgeprüft (01.12., Netz offen, durch Unteragent): Rust 1.100.1 vom 27.11.2026 stimmt; der Neubau der Standardbibliothek geht weiter nur mit der Vorabversion. `wasm-bindgen-rayon` ist zuletzt im Dezember 2024 erschienen (1.3.0, für wasm-bindgen 0.2.99); seine Anleitung nennt den seit Mai 2026 nötigen Export `__heap_base` nicht, der Bericht schon. Die eine Kopfzeile gibt es in Chrome und Edge ab 137 nur auf dem Schreibtisch; Firefox und Safari kennen sie nicht und brauchen die beiden alten Kopfzeilen. Das originale Rapier 0.36.0 hat dieselbe Paketverteilung und dieselben Tests wie unsere Kopie, und seine Anleitung sagt wörtlich zu, dass das Ergebnis nicht von der Threadzahl abhängt. Unsere Werkzeuge sind Rust 1.97 und wasm-bindgen 0.2.130.
- **Der Bericht rechnet mit „90 % Kontaktberechnung". Das gilt für 2.3d nicht mehr allgemein.** Eigene native Messläufe von 2.3d auf dem Prüfrechner:
  - 600 Dachschnitte (längster Schritt 55 ms): Die Physik macht 7 % der langsamen Schritte aus. 85 % sind eigene Schadensarbeit, vor allem das Einreihen abgetrennter Teile (72 %). Threads in der Physik bringen hier nichts.
  - 120 Kugeln (längster Schritt 46 ms): Die Physik macht 92 % der langsamen Schritte aus, bei 246 bis 622 wachen Kontaktpaaren (Mittel rund 500) mit 4,5 Kontaktpunkten je Paar und rund 230 wachen Körpern. Das sind viele kleine Paare, also der Fall, den die Paketverteilung abdeckt (8 bis 10 Pakete).
- Folge: Der Dachschnittfall braucht die harte Grenze für eigene Arbeit, keine Threads. Im Kugelfall ist paralleles Rapier ein echter Kandidat; rechnerische Obergrenze bei 92 % Physikanteil und 4 Threads ist das 3,2-Fache, real weniger.
- **Eigener Messversuch (Planer, 01.12., nativ unter Linux, Stand `d9a4b2dc`, einzige Änderung: Merkmal `parallel` an der Physikbibliothek):**
  - Die Prüfsumme der Welt ist in allen neun Messfällen gleich zwischen seriellem Bau und parallelem Bau mit 2 und 4 Threads, im Kugelfall auch mit 1 Thread. Die Zusage der Bibliothek hält also auch mit unseren beiden Patches.
  - Kugelfall, 1.800 Schritte: Physikzeit in Summe 12,8 s seriell, 9,8 s mit 2 Threads, 8,9 s mit 4 Threads. 95-%-Wert der Physik 24,5, dann 15,1, dann 13,5 ms. Schritte über 16,7 ms: rund 280, dann 66, dann 22. Schritte über 25 ms: rund 90, dann 1, dann 2. Schlechteste Sekunde 27, dann 15,6, dann 15,2 ms.
  - Mit nur einem Thread ist der parallele Bau 20 % langsamer als der serielle. Der Rückfall ohne Threads bleibt deshalb der serielle Bau.
  - Dachschnittfall: kein Gewinn (längster Schritt 57 ms mit und ohne Threads), wie erwartet.
  - Einschränkung: gemeinsam genutzter Rechner mit 4 Kernen, während der Messung von anderen Aufgaben belastet; je ein Lauf; nativ, nicht im Browser. Die Richtung ist belastbar, die Höhe nicht.
- Folge: Paralleles Rapier erfüllt im Kugelfall die Freigaberegel des Berichts (mehr als 25 % und 1 ms im 95-%-Wert, keine Abweichung). Nächster Schritt: derselbe Versuch auf den Zielrechnern durch den Kern-Agenten (eine Zeile in `Cargo.toml`, Threadzahl über `RAYON_NUM_THREADS`), danach der Browser-Bau mit Threads. Für den Dachschnittfall ändert das nichts.
- **Versuch im Browser (01.12., durch Unteragent, ein Lauf vom Planer nachgestellt; Skripte unter `docs/hestia/engine-v2/recherche/threads-browser-versuch/`):** Der Kern läuft als WASM mit Threads in Chromium 158.
  - Die Prüfsumme ist in allen 14 Läufen gleich (`dba8cf55d2eee0b0`): serielles WASM in Node und im Browser, Bau mit parallelem Rapier ohne Threads, und mit 1, 2 und 4 Threads.
  - Bauweg: Rust-Vorabversion vom 01.11.2026 mit neu gebauter Standardbibliothek; wasm-bindgen bleibt bei 0.2.130; dazu `wasm-bindgen-rayon` 1.3.0. Im Kern sind es drei Zeilen (zwei Abhängigkeiten und die Weitergabe von `init_thread_pool`). Ohne die Schalter für geteilten Speicher scheitert der Start der Threads.
  - Auslieferung: Es genügt die eine Kopfzeile `Document-Isolation-Policy`. Ohne Kopfzeilen lädt der Bau mit Threads, scheitert aber erkennbar beim Start der Threads; die serielle Datei läuft überall. Vorab erkennbar an `crossOriginIsolated`.
  - Tempo auf dem Prüfrechner (4 Kerne, Browser ohne Grafikkarte), 95-%-Wert der Physik: 26 bis 27 ms seriell, 22 bis 24 ms mit 2 Threads, 19 bis 20 ms mit 4. Das ist weniger Gewinn als nativ. Mit einem Thread langsamer als seriell (rund 30 ms).
  - Speicher am Ende des Laufs 47 bis 56 MB.
  - Nicht geprüft: der SIMD-Bau, andere Szenen, Firefox und Safari, die Zielrechner.
- **Messung auf dem Tischrechner (01.12., lokaler Agent, Ryzen 9 7950X3D, nativ unter Windows, je drei Läufe; Bericht wörtlich unter `docs/hestia/engine-v2/recherche/Messbericht_Rapier_Threads_Tischrechner_2026-12-01.md`; Mittelwerte vom Planer aus den Tabellen nachgerechnet, Rohdaten liegen beim Eigentümer):**
  - Prüfsumme in allen 48 Läufen je Fall gleich, seriell und parallel mit 1 bis 16 Threads.
  - Kugelfall, 95-%-Wert der Physik: 10,2 ms seriell; mit 2 Threads 6,8; mit 4 Threads 5,2; mit 6 Threads 4,35; mit 8 Threads 4,2; mit 12 und 16 Threads wieder etwas schlechter. Bester Wert 59 % unter seriell. Über 6 Threads lohnt kein weiterer.
  - Kugelfall, schlechteste Sekunde des ganzen Schritts: 11,1 ms seriell, 7,8 mit 2 Threads, 6,25 mit 4, 5,2 mit 6. Das Ziel von 8 ms aus der Zeitabnahme von 2.3d wird nativ ab 2 Threads knapp und ab 4 Threads klar erreicht.
  - Mit einem Thread ist der parallele Bau hier gleich schnell wie der serielle (10,19 gegen 10,17 ms), anders als auf dem belasteten Prüfrechner.
  - Der längste Schritt im Kugelfall bleibt bei rund 20 ms, mit und ohne Threads. Er liegt also nicht an der Physik.
  - Dachschnittfall: kein Gewinn. In jedem Lauf 16 Schritte über 16,7 ms, 13 bis 16 über 25 ms, längster 42 bis 56 ms; die Physik macht dort unter 1 ms aus. Auffällig: Das ist schlechter als in der Zeitabnahme von 2.3d (2 Schritte über 25 ms, längster 37 ms). Der Messlauf hier startet ohne Vorlauf und ohne Takt, und der Rechner war mit 10 bis 27 % Fremdlast belegt; die Zahlen sind deshalb nicht direkt vergleichbar.
  - Die Prüfsumme des Kugelfalls ist unter Windows eine andere als unter Linux (`63ce09bc…` gegen `c7805eb5…`); die des Dachschnittfalls ist gleich. Das verletzt den Vertrag nicht (bitgleich je Binärdatei), zeigt aber, dass native Läufe verschiedener Rechnerarten nicht vergleichbar sind.
  - Einschränkung: Energieprofil „Ausbalanciert", Fremdlast 10 bis 27 % (ein Lauf 56 %, mit Ausreißern).
- **Messung im Browser auf dem Tischrechner (01.12., lokaler Agent, Chrome 158 und Edge 158, vier Bauarten; Bericht wörtlich unter `docs/hestia/engine-v2/recherche/Messbericht_WASM_Threads_Browser_Tischrechner_2026-12-01.md`; Stichproben der Übersichtstabelle vom Planer aus den Einzelzeilen nachgerechnet):**
  - Prüfsumme je Bauart in allen Läufen gleich, seriell und mit 1 bis 8 Threads: ohne SIMD `dba8cf55d2eee0b0` (50 Läufe; dieselbe wie auf dem Linux-Prüfrechner des Planers), mit SIMD `56158ea3a33131c3` (50 Läufe).
  - 95-%-Wert der Physik in Chrome: ohne SIMD 17,1 ms seriell, 9,5 mit 4 Threads, 8,9 mit 6. Mit SIMD 12,65 ms seriell, 6,2 mit 4 Threads (minus 51 %), 5,6 mit 6 (minus 56 %). Edge gleich.
  - Schlechteste Sekunde des ganzen Schritts (Ziel 8 ms aus 2.3d): ohne SIMD mit keiner Threadzahl erreicht (bestenfalls 9,8 ms). Mit SIMD seriell 14,4 bis 14,9 ms, mit 4 Threads 6,9 bis 7,5, mit 6 Threads 6,6 bis 7,0. Das Ziel wird also im Browser mit SIMD und mindestens 4 Threads erreicht.
  - Mit einem Thread ist die Bauart mit Threads praktisch so schnell wie die serielle.
  - Nur die Kopfzeile `Document-Isolation-Policy` genügt in Chrome und Edge. Ohne Kopfzeilen scheitert der Start der Threads mit klarer Meldung; die serielle Bauart läuft.
  - Start der Threads 8 bis 26 ms; Speicher 45 bis 70 MiB, je Thread rund 2 MiB mehr.
  - Der längste einzelne Schritt bleibt bei 18 bis 22 ms, auch mit Threads. Das ist eigene Arbeit des Kerns, keine Physik.
  - Einschränkung: Browser ohne sichtbares Fenster, Fremdlast 10 bis 20 %; Edge je ein Lauf.
- Stand der Entscheidung (01.12. abends): Threads lohnen sich, nativ und im Browser, und die Wiedergabe bleibt bitgleich. Zusammen mit SIMD erfüllen sie die verfehlte Zeitabnahme des Kugelfalls. Die Dachschnitte bleiben Sache der harten Grenzen.
- **Wann Threads benutzen? (Frage des Eigentümers am 01.12. nach einem „Klassifizierer"; Kurzversuch des Planers, nativ, ruhiger Prüfrechner):**
  - Threads werden nicht je Schritt erzeugt. Der Pool entsteht einmal beim Start (im Browser 17 bis 33 ms) und schläft; teuer ist nur das Wecken.
  - Die Entscheidung je Schritt trifft die Bibliothek schon selbst: Kontakte werden erst ab mehr als 64 anstehenden Paaren verteilt, darunter rechnet ein Thread.
  - Versuch mit Schwelle 16 statt 64: Prüfsumme in allen Fällen unverändert. Im Kugelfall kein messbarer Gewinn (Physik 8,3 bis 8,7 s gegen 8,6 bis 9,2 s mit 4 Threads, innerhalb der Streuung). Im leichten Turmfall rund 25 % langsamer als seriell (71 gegen 57 ms), mit der Schwelle 64 kein Nachteil (53 ms). Die eingebaute Schwelle passt also.
  - Auf dem Prüfrechner mit 4 Kernen ist der parallele Bau mit nur einem Thread 12 bis 16 % langsamer als der serielle, auf dem Tischrechner gleich schnell. Die Wahl der Bauart je Gerät ist deshalb nötig.
  - Weil die Welt für jede Threadzahl bitgleich ist, darf die Wahl von gemessener Zeit abhängen, ohne die Wiedergabe zu gefährden. Vorschlag: Beim Start prüft der Kern die Voraussetzungen (isoliertes Dokument, mindestens 4 Kerne) und macht einen kurzen Eichlauf mit einer festen schweren Szene, seriell gegen Threads; er lädt die schnellere Bauart mit der besten Threadzahl bis höchstens 6. Das entspricht der Stufenwahl der Darstellung nach gemessener Grafikkartenzeit.
  - Ein gelernter Klassifizierer ist nicht nötig; es gibt nur zwei wirksame Merkmale (Zahl der Kontaktpaare, Zahl der Kerne), und beide Schwellen sind messbar.
  - Der Eigentümer hat das am 01.12. so entschieden (E8).
- Umsetzung: eigenes kleines Kernpaket „Kern mit Threads" (vier Bauarten, Wahl je Gerät nach E8, serieller Rückfall), unabhängig von der Schuttschicht. Preis: die Vorabversion von Rust nur für die Bauarten mit Threads, vier WASM-Dateien statt zwei, eine Server-Kopfzeile. Auftrag vom Planer am 01.12. geschrieben.

**Nebel, Wolken und wandernde Sonne (Bericht 44 KB und Paket; vom Planer ganz gelesen; durch Unteragent geprüft: Rechnungen nachgerechnet, C++-Probe gebaut, eigene Grenzfälle):** ein gründlicher Entwurf mit vier Standbildern vom Prozessor. Kein Shader, keine Messung auf einer Grafikkarte.

- Geliefert ist ein C++-Programm, das Nebel und Wolken in ein fertiges Bild rechnet (die Oberflächen kommen aus Blender), vier Wetterlagen bei gleicher Kamera und Rechenblätter für Speicher und Arbeit. Es gibt kein WGSL und keinen neuen TypeScript-Code; die 18 TypeScript-Dateien im Paket sind Kopien unseres Renderers als Beleg. Der Sonnenstand besteht aus vier fest gesetzten Richtungen, eine Rechnung für die Tageszeit fehlt. Wetterwechsel sind nur beschrieben.
- Nachgerechnet und richtig: alle Speicher- und Arbeitszahlen (Nebelraster 160 × 90 × 64 mit vier Volumen 28,1 MiB; Gesamtspeicher je Stufe 43 bis 320 MiB; Schatten einer 2.000 m hohen Wolke bei 10° Sonnenhöhe 11,3 km versetzt). Die Prüfung des Rechenkerns besteht. Die Bilder ließen sich nicht neu erzeugen, weil die Zwischendaten aus Blender fehlen.
- Vorschlag: ein gemeinsames Lichtmodell mit zwei Abtastungen. Nebel in einem Raster im Sichtkegel bis 256 m (32 Byte je Zelle), Lichtstrahlen über die vorhandenen Sonnenschattenkarten. Wolken als eigenes Volumen in geringerer Auflösung mit zeitlicher Wiederverwendung; blockige Formen in Stufen von 8 bis 32 m, die mit dem Wind wandern. Wolkenschatten über eine eigene Karte. Eine gemeinsame Sonne für alles; Schattenkarten werden in Generationen verteilt erneuert.
- Stufentabelle: zusätzliche Grafikkartenzeit 2 bis 5 ms (niedrig) bis 6 bis 12 ms (4K sehr hoch). **Das sind ausdrücklich Annahmen ohne Messung.** Die Stufen passen nicht zu unseren vier; für die Arc und die RTX PRO 500 ist nichts benannt. Auch der Entwicklungsaufwand (25 bis 49 Arbeitstage) ist eine Annahme.
- Mängel aus der Prüfung:
  - Der Nebel kennt weder Gelände noch Wände; seine Dichte hängt nur von der Höhe ab. Er füllt geschlossene Räume und Höhlen.
  - Das Umgebungslicht im Nebel hat keine Verdeckung; ein dunkler Raum wird nicht dunkel.
  - Lichtlecks: Ein Texel der Sonnenkarte ist 1,56 m groß, eine Wand 0,25 m. Im Versuch fällt je nach Lage Sonnenlicht in überdachte Räume von 2 bis 3 m Breite.
  - Der Nebel endet bei 256 m; ein Übergang in die Ferne bis 1 km fehlt im Code.
  - Wolkenschatten sind sehr grob (Zellen von rund 250 m).
  - Rauschen: Mit 8 Schritten liegt der Fehler gegen die Sonne bei 10 %, mit 48 bei 1,7 %. Die zeitliche Glättung, die das beheben soll, ist nicht gebaut.
  - Drei der vier Bilder wirken flach; nur der Morgennebel zeigt Tiefe und Lichtstrahlen. Am Rand des Wolkenkastens steht eine harte waagerechte Kante.
- Quellen nachgeprüft (01.12., Netz offen) und bestätigt: Das Nebelraster 160 × 90 × 64 mit exponentieller Tiefe stammt aus der genannten Vorlage; das Wolkenverfahren mit wenigen Schritten, Versatz und zeitlicher Glättung ebenso (dort 8 gegen 128 Schritte: 2,3 gegen 298 ms). WebGPU: `rgba16float` ist filterbar und als Speichertextur beschreibbar; `r16float` als Speichertextur braucht `texture-formats-tier1`; `rg32float` filtern braucht `float32-filterable`. Beides ist in Chrome unter Windows seit Version 144 voll verfügbar, in Firefox nicht.
- Brauchbar: die Rechenregeln (Abschnittsformel, Vorzeichen der Streufunktion, Zusammenfassen von Dichten), die Speicherrechnung, die Regeln zu Sonne und Schattengenerationen und der Hinweis, dass das Wetterfeld weit über die Sichtweite hinausreichen muss.
- Was der Planer daraus zieht: Nebel und Wolken bleiben Schritt 6 der Bildspur, nach linearen Farben. Davor braucht es einen kleinen Versuch auf der Grafikkarte, weil alle Zeiten geraten sind. Der Nebel muss die Belegung der Voxelwelt kennen, sonst füllt er Häuser und Höhlen. Dasselbe Raster soll später Rauch und Staub aufnehmen.

**Explosionen, Druckwellen und Werkzeuge (Bericht 38 KB und Python-Referenz; vom Planer ganz gelesen; durch Unteragent geprüft: 31 Tests und Hauptlauf ausgeführt, Ergebnisse bytegleich, eigene Grenzfälle):** ein ehrlicher Entwurf mit sauberer Energiebuchhaltung. Als Kraterform und für große Ladungen noch nicht brauchbar.

- Vorschlag: Die feste Abtragsform (Granate: 5.000 Zellen ohne Rücksicht auf den Stoff) wird durch einen Auftrag mit Energiekonten ersetzt. Die Energie läuft in 4.096 Richtungen durch die Zellen; jede Zelle kostet Arbeit nach Stoff (Bruch, Zerkleinerung, Anheben, Auswurf). Was nicht reicht, bleibt als Vorschaden in der Zelle. Ein eigenes Konto „ungelöst" verhindert, dass ein Arbeitslimit als Energieverlust versteckt wird.
- Stofftabelle mit acht Stoffen als Spielwerte (Sand, Erde, Kalkstein, Mauerwerk, Beton, Stahl, Glas, Holz): Dichte, Rissarbeit, Zerkleinerungsarbeit, Reibung, Rückprall. Arbeit je Zelle zum Beispiel Sand 59 J, Beton 2.349 J, Stahl 100.000 J.
- Ergebnis bei 1 MJ (davon 400 kJ ins Material): Sand 1.891 Zellen (1,25 m tief, 2,6 m breit), Kalkstein 153, Beton 79, Stahl 1. Nachgerechnet, stimmt. Die Kratergröße wächst mit der dritten Wurzel der Energie (vom Prüfer gemessen: Exponent 0,29 bis 0,33).
- Druckwelle: Näherung mit Dreieckspuls; jedes Richtungspaket trifft das erste Hindernis. Impuls auf Körper mit Energiegrenze samt Drehung. Beispiel: Ein Würfel von 20 kg in 2,8 m Abstand bekommt 22 N·s, also 1,1 m/s; hinter einer Mauer 0. Glasscheiben sind dünne Platten mit eigener Bruchprüfung (offen brechen 8 von 8 Scheiben, hinter einer Mauer 4 von 8).
- Werkzeuge: nur eine Formel (Leistung mal Zeit mal Wirkungsgrad, geteilt durch die Arbeit je Zelle). 250 J schaffen 4 Zellen Sand, 1 Zelle Erde, 0 Zellen Stein. Keine Werkzeugform, kein Bohrer.
- Mängel aus der Prüfung:
  - Keine Ladung in Kilogramm und kein bekanntes Sprenggesetz; die Energie ist eine freie Spielgröße. Die Aufteilung 40 % Material, 20 % Luft, 40 % Rest ist gesetzt.
  - Die Krater sind zu tief für ihre Breite (sagt der Bericht selbst). Es fehlt das Nachrutschen und Zurückfallen, also die Schuttschicht.
  - Bei größeren Ladungen wird der Krater löchrig: Mit 4.096 Richtungen bleiben bei rund 10 kg Sprengstoff-Gegenwert 7,5 % der inneren Zellen stehen. Ein Krater von 10 m ist auch mit 65.536 Richtungen nicht ausgerechnet.
  - Nicht symmetrisch: Spiegelt oder dreht man die Lage, ändern sich 2 bis 4 % der Zellen. Liegt die Quelle an einer Zellecke statt in der Mitte, ändert sich die Zellzahl um rund 10 %.
  - Zwei Ladungen nacheinander tragen 5 bis 17 % weniger ab als eine doppelte, weil der Vorschaden nicht übernommen werden kann.
  - Nur ein Stoff je Rechnung. Schichten und Mauern im Materialweg kann die Lieferung nicht. Der Prüfer hat es mit eigenem Zusatz gerechnet: Eine Betonwand von 0,25 m hält 4 MJ fast ganz ab, eine Holzwand nicht.
  - Im Druckweg ist eine Mauer nur ein Schalter: Dicke und Stoff sind gleichgültig, die Mauer nimmt keinen Schaden, um die Ecke kommt nichts.
  - Die Massenbilanz ist eine Gleichsetzung (Zellzahl mal Dichte); ein Ziel für das abgetragene Material gibt es nicht.
  - Die Lieferung baut auf Paket 2.3 auf, nicht auf 2.3d, und kennt die Bruchenergie je Stoff aus `materials.json` nicht.
- Kosten: Ein Krater bei 1 MJ braucht 37.000 bis 93.000 Arbeitseinheiten, bei 8.192 je Schritt also 5 bis 12 Schritte (83 bis 200 ms) bis zum fertigen Krater. Ein Krater von 10 m braucht rund 10 Mio. Einheiten, das wären 22 Sekunden. Die Arbeit ist in Portionen teilbar, und das Ergebnis hängt nicht von der Portionsgröße ab (getestet).
- Befund zum Kern: Die Lagune besteht physikalisch aus einem einzigen Stoff; Sand und Boden sind nur Farben. Der „Impuls" der Kugel ist eine Geschwindigkeit, kein Impuls.
- Quellen nachgeprüft (01.12., Netz offen): Die Stoffwerte stehen so in den genannten Quellen (Beton 40 bis 130 J/m², Sand 1.442 bis 1.858 kg/m³, Glas 72 GPa und 41 MPa, Fichte 180 bis 280 J/m²; die Kraterdaten bis auf eine nicht erreichbare Arbeit). Für die Druckwelle nennt der Bericht keine Quelle. Gegen ein übliches Sprenggesetz (Kinney–Graham, von einem Unteragenten gerechnet) liegt ihr Spitzendruck bei 2 bis 10 m innerhalb von 30 %: 20,2 gegen 24,6 kPa bei 2 m, 8,1 gegen 6,7 bei 5 m, 4,1 gegen 3,1 bei 10 m. Die Pulsdauer von 12 ms ist für eine so kleine Ladung aber zu lang; Impuls und Abnahme mit der Entfernung stimmen deshalb nicht.
- Brauchbar: der Energievertrag mit Konten und „ungelöst"; die gemeinsame Auswertung je Wellenfront (unabhängig von der Reihenfolge, vom Prüfer mit Zufallsreihenfolgen bestätigt); die Trennung der vier Stoffgrößen; die Impulsregel mit Energiegrenze; dünne Scheiben als eigene Bauteile statt als volle Zellen.
- Was der Planer daraus zieht: Explosion nach Energie kommt nach der Schuttschicht, nicht davor, weil erst sie dem Aushub ein Ziel und dem Krater die richtige Form gibt. Erste Voraussetzung ist ein Stoffkatalog im Kern mit echten Stoffen je Zelle. Die Zahl der Richtungen muss mit der Kratergröße wachsen, und die Richtungen müssen symmetrisch liegen.

**Feuer, Rauch und verkohlter Schutt (Bericht 30 KB, Einbauvertrag und Python-Rechenprobe; vom Planer ganz gelesen; durch Unteragent geprüft: 55 Tests, alle fünf Hausläufe neu gerechnet und bitgleich, eigene Grenzfälle):** eine saubere physikalische Rechenprobe für Holz. Für die Engine in dieser Form weder schnell genug noch spielbar.

- Modell: feste Zellen von 0,125 m mit einer dünnen heißen Oberflächenschicht und einem Kern; Luft in Zellen von 0,5 m mit sechs Stoffen (Sauerstoff, Stickstoff, Brenngas, Kohlendioxid, Wasserdampf, Ruß) und Wärme. Wind, Auftrieb und eine Druckrechnung lenken die Strömung um Wände. Holz wird warm, verliert Wasser und zerfällt zu Brenngas und Kohle; Gas brennt nur mit Sauerstoff und Zündung; Kohle glüht getrennt. Reste gehen einmalig an ein Schuttkonto.
- Bilanz: Masse, einzelne Elemente und Wärme stimmen bis auf Rundung (10⁻¹¹ kg), die Wiederholung ist bitgleich. Es ist aber Gleitkomma, nicht die ganzzahlige Buchführung des Kerns; das Schuttkonto führt nur Massen und Wärme, keine Volumenteile.
- Ergebnis im Holzhaus (6 × 4 × 3 m, 9 t Holz, Zündquelle 80 kW für 2 Minuten): ein örtlicher Brand mit höchstens 139 kW, der nach 30 Minuten von selbst ausgeht. Nach einer Stunde sind 99,96 % des Holzes noch da, keine einzige Zelle ist verbrannt. Ein einzelner Holzwürfel braucht unter starker Dauerbeheizung 47 Minuten bis zum Rest.
- Mängel aus der Prüfung:
  - **Feuer breitet sich an einem freien Balken nicht aus.** Ein Balken von 8 m, an einem Ende mit bis zu 480 MJ beheizt: Keine Zelle außerhalb der Heizstelle beginnt zu zerfallen, die Nachbarzelle bleibt bei 20 °C.
  - Es gibt keine Selbstzündung. Gas brennt nur an einer gesetzten Zündstelle oder wenn eine ganze Luftzelle 500 °C erreicht; im Haus hält allein eine Fortsetzungsregel die Flamme.
  - Nur Holz. Stein, Beton, Stahl, Gras und Laub sind bloß Tabellenzeilen. Kein Regen, kein Löschen. Der Prüfer hat Wasser von Hand eingebracht: Das Feuer geht aus, die Wärme wird richtig gebucht.
  - Dünne Wände: Eine Wand von 0,25 m genau auf dem Luftraster hält Rauch dicht. Liegt sie mitten in einer Luftzelle, bricht die Rechnung mit Fehler ab. Durch eine Wand von einer Zelle Dicke geht Wärme sofort (Rückseite nach 90 s bei 474 °C).
  - Nicht ausgerechnet: Die Spitzenleistung fällt von 139 kW beim Schritt 0,5 s auf 111 kW bei 1/60 s und fällt weiter.
  - Tragfähigkeit im Brand ist nur beschrieben.
- Kosten: Das kleine Haus kostet im Takt des Kerns rund 0,95 Mio. Zellbesuche je Schritt, ein Haus mit 50.000 Zellen 4 bis 4,6 Mio., eine Straße mit acht Häusern über 30 Mio. Dazu kommt die Druckrechnung, die nach jeder Änderung der Geometrie neu aufgebaut wird. Speicher 220 Byte je feste Zelle. Zum Vergleich: Das Arbeitsbudget des Kerns liegt bei 6.000 Einheiten je Schritt. Der Einbauvertrag nennt 5 bis 10 Rechnungen je Sekunde nur für heiße Bereiche; gebaut oder gemessen ist das nicht.
- Geschlossener Raum: Die Flamme erlischt nach 2 bis 3 Minuten aus Sauerstoffmangel; mit offener Tür brennt es weiter. Das Verhalten ist richtig, die Schwelle ist ein Modellwert.
- Quellen nachgeprüft (01.12., Netz offen): Zerfall bei 300 bis 450 °C und Verkohlung mit 0,6 bis 0,8 mm je Minute stehen so im Holzhandbuch; die Wärmeleitzahl stimmt; der Heizwert passt (17,97 gegen 16,8 bis 20 MJ/kg). Die Rußmenge (0,003) liegt in der Größenordnung einer Messung des NIST (0,0021); andere Tabellen nennen rund das Fünffache.
- Brauchbar: die Stoffbilanz der Verbrennung (Rauch wiegt mehr als das verbrannte Holz, weil Sauerstoff dazukommt); die Trennung von Zerfall und Flamme; Sauerstoff als Grenze; die einmalige Übergabe an den Schutt; und die Regel aus dem Einbauvertrag, Zeitraffung nur als ausdrücklich benanntes Spielprofil zu führen.
- Was der Planer daraus zieht: Feuer ist das späteste Kernthema. Es braucht vorher Stoffe je Zelle, die Schuttschicht (für Kohle und Asche) und das Volumenraster für Rauch. Die Engine braucht ein eigenes, viel einfacheres Spielmodell (Ausbreitung von Zelle zu Zelle über Wärme, Abbrand in Sekunden bis Minuten, Sauerstoff grob je Raum), das an dieser Referenz geeicht wird. Das wird ein eigener Auftrag, wenn es so weit ist.

**Regel R, Lastrechnung über begrenzte Auflagerkräfte (ChatGPT, 76 KB und zwei Archive; Ergebnis und Ausblick vom Planer gelesen; durch Unteragent geprüft: 56 Tests, alle Tabellen neu erzeugt und gleich, Referenz für die kleinen Fälle neu gelöst, eigene Grenzfälle):** ehrlich und gründlich. An den alten Testbauwerken trifft die Regel alles, als allgemeine Regel für den Kern reicht sie nicht.

- Drei Fassungen: R an der Basis (begrenzte Druckkräfte unter einem aufliegenden Stück; exakt entscheidbar), R voll (zusätzlich Höhenschnitte mit Zug für hängende Teile und Scheibenrechnungen in drei Achsen), dazu die Spannweite als eigene Regel.
- 27 Abbaustufen (14 nicht standfest), richtig / Fehlbruch / übersehen: heutige Kernregel 24 / 1 / 2; D mit S 18 / 1 / 8; R an der Basis 26 / 1 / 0; R voll 27 / 0 / 0. R voll trifft auch alle 9 alten und alle 26 neuen Gegenfälle. Die Kernregel wurde treu nachgebaut und ergibt die bekannte Folge 2, 3, 3, 3, 1, 2.
- Einschränkung: R voll ist eine Lockerung desselben Rechenmodells, das als Referenz dient. Null Fehlbrüche folgen aus der Bauart und sind keine unabhängige Bestätigung; aussagekräftig sind nur die übersehenen Fälle.
- Wo R voll versagt: 11 von 15 nicht standfesten Balken im feinen Raster übersehen (Biegung); 7 von 17 nicht standfesten Stadtzuständen übersehen; in eigenen Fällen des Prüfers 4 Balken und ein Rahmen mit dünnem Bein übersehen. Gedreht und gespiegelt bleibt das Urteil gleich (32 Fälle).
- Stadtgebäude, erster Eingriff mit Befund (Referenz 9 / 11 / 12): Kernregel treu nachgebaut 11 / 17 / 18; R an der Basis 11 / 17 / 18; R voll 9 / 14 / 16. Die Kernregel meldet an allen drei Gebäuden zu spät, nie zu früh.
- Pflichtfälle: Stütze eine halbe Zelle neben der Mitte: R erkennt den Bruch und nennt die Fuge (D zeigte 75 % Auslastung). Hängendes Teil: R voll erkennt es, R an der Basis prüft es nicht. Zwei Stützen unter schwerer Platte: laut Referenz standfest; der früher gemeldete Bruch ließ sich nicht nachstellen.
- Spannweite an 24 Balken: k mal Dicke 15 richtig, 8 Fehlbrüche; feste Länge je Stoff (6,5 m tragend, 2,5 m Mauerwerk) 22 richtig, aber an denselben Werten eingestellt; Biegung aus R 13 richtig, 11 übersehen.
- Einsturz Geschoss für Geschoss: nicht entstanden. Alle acht Erdgeschossstützen des Wohnblocks entfernt: kein Befund, die Wände tragen. Mit zusätzlich entfernten Wandfüßen öffnet R 268 Fugen in einer Ebene; der obere Teil liegt danach ohne Spalt auf dem unteren und fällt nicht. Masse exakt erhalten.
- Kosten: R voll braucht für ein Gebäude mit 300.000 Zellen 2,3 bis 5 Sekunden (Python mit einem Gleichungslöser, der sich nicht anhalten lässt). Die Geometrie lässt sich nach einem Eingriff zu 97 % wiederverwenden, die Rechnung nicht. Für den Takt des Kerns ist R voll ungeeignet. R an der Basis ist billig (bis 60 Kontakte exakt in wenigen tausend Schritten).
- Was der Planer daraus zieht:
  1. In den Kern kommt als Stufe 1 die billige Fassung: begrenzte Auflagerkräfte an der Basis eines aufliegenden Stücks (die heutige Schwerpunktregel mit Tragkraft je Kontaktzelle), dazu die Prüfung hängender Teile auf Zug. Für seitlich befestigte Teile wie Balkone gilt sie nicht (dort der eine Fehlbruch).
  2. Die feste Spannweite je Stoff bleibt eine Spielregel und wird mit der heutigen Kraglänge zusammengeführt.
  3. R voll wird nicht übernommen.
  4. Für den Einsturz Geschoss für Geschoss genügt es nicht, Fugen zu öffnen. Der überlastete Querschnitt muss zu Schutt werden, damit ein Spalt entsteht und der obere Teil fällt. Das hängt an der Schuttschicht.
  5. Gemauerte Gebäude stehen auch ohne Stützen auf ihren Wänden. Das ist richtig und kein Mangel.

**WASM-Threads, zweiter Bericht von ChatGPT mit Versuchspaket (56 KB; vom Planer bis auf den Quellenanhang gelesen; durch Unteragent geprüft: Paket im Browser ausgeführt):** deckt sich mit unseren eigenen Versuchen und bringt einen wichtigen Quellbefund.

- Das Paket rechnet nicht den Hestia-Kern, sondern eine Ersatzlast (2.000 fallende Voxelkörper und eine Zusammenhangssuche über 512 × 128 × 512 Zellen) mit unserer Kopie der Physikbibliothek. Der Bericht selbst enthält keine Browsermessung.
- Vom Prüfer ausgeführt (Chromium 158, 4 Kerne): läuft; Prüfsumme gleich für seriell und 1, 2, 4 Threads; schlechteste Sekunde minus 50 % mit 2 und minus 59 % mit 4 Threads. Die Zusammenhangssuche wird parallel nur 30 bis 40 % schneller, in gemischten Mustern kaum.
- Bestätigt durch unsere Versuche: Bauweg, Schalter, Kopfzeilen, Rückfall, Bitgleichheit, Schwelle 64.
- **Quellbefund in der Physikbibliothek:** Zwei parallele Durchläufe über die wachen Körper (`solve.rs`, `substep.rs`) teilen in Pakete zu 256 Körpern und holen sich je Paket einen schreibenden Zugriff auf die ganze Körpermenge. Das ist nach den Regeln von Rust nicht sauber; es steht genauso im Original und trägt dort einen Sicherheitskommentar. Ein Fehler wurde nicht beobachtet. Vom Planer am Quelltext bestätigt: Unser Kern lässt 240 wache Körper zu, damit entstand in allen bisherigen Messungen nur ein Paket, und der Fall trat nie ein. Er tritt ein, sobald mehr als 256 Körper wach sind.
- Der Kern rechnet bei Bauwerken bis zu acht Physik-Teilschritte je Schritt nacheinander; Threads wirken nur innerhalb eines Teilschritts.
- Dachschritt aus den Messdaten von 2.3d zerlegt: Einreihen abgetrennter Teile 25,3 ms, Suchaufbau 7,8 ms, Rest samt Physik 4,05 ms von 37,1 ms. Ohne jede Physik blieben 33 ms.
- Tabelle, welche eigene Arbeit sich mit fester Aufteilung parallel vorbereiten lässt (Zusammenhang je Block, Standprüfung je Komponente, Einreihen, Bruchplanung, Kollisionsformen, Netzbau, Schutt). Gerechnet ist davon nur die Zusammenhangssuche. Warnung: Summen von Kommazahlen dürfen nie in einer Reihenfolge gebildet werden, die von der Threadzahl abhängt.
- Regel: Nie „übernimm, was bis zu einer Frist fertig ist". Arbeit und Übernahme hängen an Simulationsschritten.
- Aufzeichnungen sollen an die WASM-Datei gebunden bleiben. Dazu unsere Messung: Serielle Bauart und Bauart mit Threads gleicher SIMD-Art ergeben dieselbe Welt (100 Läufe); ohne und mit SIMD bleiben verschiedene Welten.
- Empfehlung des Berichts: zuerst harte, unterbrechbare Arbeitsgrenzen; Threads als begrenzter Versuch; mehrere Worker ohne geteilten Speicher zuerst für den Netzbau. Das deckt sich mit dem Plan.
- Folge für das Paket „Kern mit Threads": zusätzlicher Prüffall mit mehr als 256 wachen Körpern und eine Bewertung des Quellbefunds; bis dahin bleibt die Grenze wacher Körper bei höchstens 256.

**Biome, zweite Runde (ChatGPT, sieben Archive, Bericht 40 KB; vom Planer ganz gelesen, Bilder angesehen, eigene Messung an den zwölf feinen Ausschnitten; durch Unteragent an allen Zellen nachgerechnet, ohne den mitgelieferten Code):** formal alles erfüllt und sauber belegt, als Testgelände brauchbar. Die typische Form zeigt nur etwa die Hälfte der Ausschnitte.

- Geliefert: je Biom zwei feine Ausschnitte A und B (64 × 16 × 64 m) und ein hoher H (Würfel 64 m), jeweils als Container und roh, dazu 1-km-Feld, Stoffe, Schichten, Pflanzen, Bilder. Alle Prüfsummen stimmen. Container und Rohdaten sind in allen 18 Ausschnitten Zelle für Zelle gleich. Stofftabelle unverändert (Kennungen 0 bis 14); der Leser aus Runde 1 liest alles.
- Bestätigt (nachgerechnet): Höhenunterschied je feinem Ausschnitt 8,6 bis 12,9 m (Grenze 14); platte Spalten 12 bis 18,5 % (Grenze 50; Runde 1: 90 %); größte Übereinstimmung der Höhenkarten zwischen Biomen 0,49 (Grenze 0,5; nur fein 0,43); Kostentabelle in allen 18 Zeilen gleich; 38.386 Pflanzen auf dem Raster, mit Vierteldrehungen, ohne Skalierung, ohne Überschneidung mit dem Gelände; 289 Einzelmodelle ohne Szenengraph.
- Was die Höhenkarten zeigen: Wüste A (Sandfläche mit Tafelbergfuß, Stufe 6,5 m) und Wüste B (Dünenfeld) passen. Kristall A und B: Ebene mit Tafelbergwand am Rand und Nadeln, passt. Vulkan A: flacher Hang (4°) mit Lavarinne, passt halb. Vulkan B: Kuppe statt Kraterinnenhang. Dschungel A und B: sanfte Mulden mit Wasser, keine zwei Wände. Savanne A: Plateau, 100 % der Fläche innerhalb ±1 m, Rinne nur in einer Ecke; B ähnlich. Hochland A und B: Hügelfläche, Bachtal nicht erkennbar. Schluchtwand, Kraterrand und hohe Flanken stehen in den hohen Ausschnitten H.
- Die Unterscheidbarkeit ist knapp und zum Teil gewählt: Die Standorte der hohen Ausschnitte wurden nach einer nicht bestandenen Prüfung neu gewählt (im Bericht offengelegt). Gedreht oder gespiegelt steigt die Übereinstimmung auf 0,87 (fein) und 0,96 (hoch), weil die Großformen meist eine Rampe mit Kante sind. A und B desselben Bioms ähneln sich stark in Dschungel (0,82) und Kristall (0,73).
- Kleinrelief: nicht kopiert, aber aus einem Rezept. Vulkan, Dschungel, Hochland und Savanne A haben fast dieselbe Stärke je Wellenlänge (Messung des Planers); stellenweise trägt eine einzige regelmäßige Welle ein Fünftel der Energie, im Bild als Gittermuster sichtbar. Wüste (gerichtete Rippel) und Kristall heben sich ab.
- Die Dünen in Wüste B sind sehr steil: die halbe Fläche steiler als 29°, nahe am Schüttwinkel von Sand. Guter Prüffall für loses Material.
- Voxelformen: Überhänge in 1 bis 4 % der Spalten (Runde 1: 9 %); offene Hohlformen von 1,7 bis 107 m³; Höhlen und Bögen sind ein wiederholter Stempel (in vier Ausschnitten exakt gleich groß). Felsschichten 0,5 bis 2 m mit je drei Varianten für Fels, Basalt und Kristall. Die Varianten sind nur Farbe und ein kleiner Versatz der Kante; sie stehen nur in der Rohdatei und ändern den Stoff nicht.
- Lose Decke: eigener Stoff mit Dickenkarte, stimmt in allen Spalten mit den Zellen überein. Wüste (Sand), Vulkan (Asche) und Kristall (Geröll): 98 bis 99 % der Fläche; Dschungel, Savanne, Hochland: rund 20 %. Dicke im Mittel überall 0,625 m, höchstens 1,6 m.
- 4-m-Stufen: Savanne von 28 % auf 3 %, Hochland von 5 % auf 3 % (3,1 % ist der Zufallswert). Dafür wurden die 1-km-Felder von Dschungel, Savanne und Hochland fast überall geändert (im Mittel 1,4 bis 1,9 m höher, Großform gleich). Das steht nicht im Bericht.
- Pflanzen: Die Modelle haben Zellen von 0,0625 m, die Hälfte der Engine-Zelle. 75 bis 82 % der Pflanzen stehen nur teilweise auf. Der kleinere Dschungelriese (13,4 m) steht nur im hohen Ausschnitt; in A und B fand sich kein Platz.
- Bilder: 3 von 4 Bändern in allen sechs Biomen (nachgemessen). Verfehlt: in der Wüste zu viele Pflanzen (+25 Punkte), sonst zu wenig Kontrast im Boden. Kamera und Licht wurden für die Messung nachgestellt (offengelegt). Eindruck des Planers: Die Biome sind klar verschieden; Tafelberg, Lavarinne am Kegel, Kristallnadeln und Plateaukante mit Schlucht sind zu erkennen. Gegen die Konzeptbilder bleiben Boden und Fernfeld schlicht; Schlucht und Bachtal sind in den Hauptansichten nicht zu sehen.
- Kleinigkeiten: Das Liefermanifest fehlt. Savanne A hat nur 0,5 m Luft unter der Decke des Kerns.
- Nicht gemacht (laut Bericht): kein Laden in die Engine, keine Physik, kein allgemeiner Generator.
- Was der Planer daraus zieht:
  1. Geländedaten von ChatGPT sind damit ausgereizt; eine dritte Runde lohnt nicht. Schönere Formen und Bilder müssen in der Engine entstehen.
  2. Der Ladeweg besteht schon: Paket 3.2 lädt die Wüste der ersten Runde über Stoffspalten mit Hohlräumen (`material_columns`; Zellen über einer Lücke gelten als Bauteil und unterliegen der Standregel). Die neuen Ausschnitte sind dafür nur neue Standorte.
  3. Reihenfolge: Wüste A und B zuerst (Sand fast überall, steile Dünen), dann Kristall A (Wand mit Nadeln) und Vulkan A (Lavarinne als Daten). Dschungel, Savanne und Hochland bringen als feine Ausschnitte wenig Neues.
  4. Beim Laden prüfen und melden: Standregel an Bögen, Brocken und Überhängen; Zuordnung der 15 Stoffe.
  5. Die lose Decke ist das Prüfmaterial für die Schuttschicht.
  6. Pflanzen bleiben Bildobjekte außerhalb des Kerns. Zerstörbare Bäume bräuchten Modelle im Raster 0,125 m.
  7. Die hohen Ausschnitte warten auf eine Welt, die höher als 16 m ist.

**Kernpaket „Kern mit Threads" (E8), Ergebnis vom 01.12. (Branch `feature/hestia-engine-v2-kern-threads`, Commit `491501d1`; Bericht und 302 Rohdateien unter `recherche/2026-12-01-e8-kern-threads/`; vom Planer ganz gelesen, Zahlen aus den Rohdaten nachgerechnet, Quelltext gelesen, eigener nativer Bau):** fast fertig. Ein roter Punkt mit klarer Ursache.

- Gebaut: vier Bauarten (seriell und Threads, je ohne und mit SIMD). Startwahl je Gerät: Threads nur bei isolierter Seite und mindestens 4 Kernen; 6 Threads ab 8 Kernen, 4 ab 6, sonst 2; Eichlauf höchstens 1,5 s, Ergebnis wird gemerkt; Schalter in der Adresse; Rückfall auf seriell bei Fehler. Im sichtbaren Chrome: Eichlauf 1,08 s, Wahl 6 Threads, danach aus dem Merker.
- Quellbefund behoben: Die beiden Schleifen der Physikbibliothek laufen jetzt seriell (dritte Patch-Datei `rapier-r03-awake-chunks.patch`). Das kostet nichts (Physik-p95 −1,9 %). Prüffall mit Aufnahmegrenze 480 und 800: acht Reihen zu 40 Läufen (seriell, 2, 4, 6 Threads; Chrome und nativ), je Reihe genau eine Prüfsumme, wache Spitzen 491 bis 822.
- Zeiten (Chrome, SIMD, Tischrechner, je drei Läufe; vom Planer aus den Rohdaten nachgerechnet): Kugelfall Physik-p95 12,0 → 5,3 ms (−56 %; Ziel −40 %), schlechteste Sekunde 13,2 bis 14,8 → 6,3 bis 6,7 ms (Ziel 8). Leichte Szenen werden nicht langsamer (Halle, Turm, Haus: Gesamtzeit −19 bis −45 %). Dachschnitte unverändert (eigene Arbeit; schlechteste Sekunde 7,3 bis 8,1 ms). Poolstart höchstens 36 ms (Ziel 50), Mehrspeicher 14,5 MiB (Ziel 20).
- **Roter Punkt, Prüfsummen:** In der Endfassung weicht der Kugelfall in allen Thread-Bauarten von der seriellen Bauart ab (30 von 31 Fällen gleich). Ursache: Der Agent hat in den Thread-Bauarten einen Deckel von 256 Körpern insgesamt eingebaut (samt schlafenden). Der Kugelfall hat seriell bis zu 263 Körper. Belege: (a) In den Rohdaten der Runde vor dem Deckel sind alle Bauarten gleich, auch 6 Threads mit SIMD im Kugelfall. (b) Eigener nativer Bau des Planers: seriell `c7805eb5c6217d2b` mit 263 Körpern; Threads mit Deckel `eb95686e6330967f` mit 256 Körpern; Threads ohne Deckel `c7805eb5c6217d2b` (1 und 4 Threads).
- Der Deckel geht auf den Nachtrag des Planers zurück (Grenze, bis Patch und Prüffall bestanden sind). Beides ist bestanden, der Deckel muss raus. Dann sind serielle und Thread-Bauart je SIMD-Art dieselbe Welt, wie E8 es verlangt.
- Die Zeiten der Endfassung vergleichen deshalb zwei leicht verschiedene Welten. Die Runde davor (gleiche Welt) zeigt dasselbe Bild: Physik-p95 12,7 → 5,6 ms, schlechteste Sekunde 14,2 bis 14,5 → 6,5 bis 7,0 ms.
- Beobachtung: Im Kugelfall sind bis zu 250 Körper wach bei einer Grenze von 240 (Aufwecken). Die Marke 256 lag also näher, als die bisherigen Messungen zeigten.
- **Nachtrag 2 (01.12. abends, Commit `22d77087`; Bericht und Rohdaten unter `recherche/2026-12-01-e8-kern-threads-nachtrag-2/`; vom Planer ganz gelesen, alle Zahlen aus den Rohdaten nachgerechnet, Quelltext verglichen): bestanden.**
  - Der Deckel ist entfernt; `physics.rs` ist wieder Zeile für Zeile der Stand vor dem Paket. Die beiden Schleifen der Physikbibliothek bleiben seriell.
  - Prüfsummen: 372 Läufe (zwei SIMD-Arten, je sechs Bauarten, je 31 Fälle), 0 Abweichungen. Kugelfall `dba8cf55d2eee0b0` ohne SIMD und `56158ea3a33131c3` mit SIMD bei seriell, 1, 2, 4 und 6 Threads.
  - Zeiten im Kugelfall (Chrome, SIMD, Tischrechner), Physik-p95 und schlechteste Sekunde: seriell 11,7 und 13,6 bis 14,4 ms; 2 Threads 8,0 und 9,8 ms; 4 Threads 6,1 und 7,5 ms; 6 Threads 5,3 und 6,2 bis 6,4 ms. Dachschnitte unverändert (schlechteste Sekunde 7,3 bis 8,4 ms, eigene Arbeit).
  - Haufen mit 800 Körpern im normalen Einstieg: 797 gleichzeitig wach, seriell und 6 Threads mit derselben Prüfsumme (`021396dd45e84792`). Prüffall 480 und 800 erneut bestanden.
  - Poolstart höchstens 31 ms, Mehrspeicher 14,1 MiB.
- Damit ist E8 auf dem Tischrechner abgenommen. Offen: Messung auf dem Laptop (Startwahl, Eichzeit, Kugelfall); Zusammenführung mit der Integration; der Viaduktfall der Stadt (F4, 90 % Physik) als weiterer Prüffall, sobald 3.3 zusammengeführt ist.

**Lichtversuch (ChatGPT, Chat vom 01.12., 3,5 Stunden, 1.076 Nachrichten; kein Bericht und keine Daten geliefert; vom Planer aus dem geteilten Chat ausgelesen: alle Zwischenmeldungen und die Befehle, die Rechenausgaben sind dort unkenntlich):** Die Rechnung ist laut Chat vollständig (96 Kombinationen), geliefert wurde nichts. Alles Folgende ist nur gelesen, nichts davon ist nachprüfbar.

- Aufbau: Lagune zum Einstellen, ein Innenraum als unabhängige Prüfung (ganz, verschlossen, mit Wanddurchbruch). Vier Verfahren: K0 feste Umgebungsfarbe, K1 Sondenraster (2 m und 4 m), K2 Zwischenspeicher je Oberflächenzelle (0,25 / 0,5 / 1 m), K3 Strahlen je Bildpunkt in halber oder Viertelauflösung mit Mittelung über die Zeit. Budgets 440.000, 890.000 und 1.780.000 Strahlabfragen je Bild; jede Folge- und Schattenabfrage zählt. Keine Überschreitung.
- Lagune, Fehler im ganzen Bild in Stufen von 255: K0 6,2 bis 6,3; K1 (2 m) 6,24, im Schatten 8,96, bei allen drei Budgets gleich; K2 mit 0,25 m 3,44 bis 3,87, gröbere Zellen schlechter; K3 in halber Auflösung 3,0 bis 3,1 und damit vorn.
- Sonden brauchen 960 bis 1.920 Bilder, bis sie ruhig sind. Mehr Strahlen beschleunigen nur das Einlaufen, der Restfehler bleibt.
- Lichtlecks im verschlossenen Raum (Referenz exakt schwarz), Fehler auf den 0,25 m dicken Wänden: Sonden mit 4 m Abstand 11,8 Stufen, mit 2 m 2,3 Stufen; bei viermal so vielen Strahlen unverändert (11,9 und 2,5). Die Abstandsdaten der Sonden verhindern die Lecks nicht. Werte für K2 und K3 stehen nicht in den Meldungen.
- Reaktion nach dem Wanddurchbruch (Licht ändert sich auf 10,8 % des Bodens; ein stehengebliebenes Bild hätte dort 59,9 Stufen Fehler): K2 und K3 liegen ab Bild 5, 3 und 2 unter zwei Stufen (kleines, mittleres, großes Budget); K1 braucht 5 bis 7 Bilder; K0 37, 18 und 9. Gemessen nach einem Neustart der ganzen Lichthistorie, nicht nach einer örtlichen Auffrischung.
- Fallen, die der Versuch fand: Sonden dürfen die Sonne nicht zusätzlich zum direkten Licht eintragen (doppeltes Licht). Der Zwischenspeicher darf nur nach genau einer vorherigen Streuung abgefragt werden, sonst liefert er mehr Rückstrahlungen als die Referenz. Ein räumlicher Filter verwischt feine Sonnenschatten; das direkte Sonnenlicht nur über die Zeit mitteln. Verfahren mit höchstens einem Strahl je Abtastpunkt schöpfen große Budgets nicht aus; in halber Auflösung reicht das kleinste Budget nicht für alle Bildzellen.
- Nicht gemessen: Grafikkartenzeit, Grafikspeicher. Nicht geliefert: Tabellen, Bilder, Quelltext (138 Archive lagen bereit; der Versuch, sie ins Repository zu schreiben, brach ab).
- Was der Planer daraus zieht (vorläufig, bis Tabellen vorliegen): Für das Rückstrahllicht kein Sondenraster. Erste Wahl sind Strahlen je Bildpunkt in halber Auflösung mit Mittelung über die Zeit (K3), zweite der Zwischenspeicher mit 0,25-m-Zellen (K2). Der Schritt „Strahlenlicht" der Bildspur wird so bestellt, mit dem Lecktest im verschlossenen Raum als Pflichtprüfung.

**Schuttschicht, zweite Runde (ChatGPT, Chat vom 01.12., 3 Stunden; Schlussmeldung mit Bericht und zwölf Archiven liegt in der ChatGPT-Bibliothek des Eigentümers, im Repository ist nichts; vom Planer aus dem geteilten Chat ausgelesen: Schlussmeldung und Ergebnisteil des Berichtsentwurfs):** ehrlich „nicht bestanden". Mengen, Suche und Arbeitsgrenze sind gelöst; das Verfahren ist für große Haufen viel zu langsam. Zuerst nur aus dem Chat gelesen; seit dem Abend liegen die zwölf Archive im Berichte-Branch (`SchuttAnalyse/`) und sind nachgerechnet, siehe unten.

- A, Form und Stoff: 84 echte Bruchstücke aus Bauwerks- und Stadtmodellen (8 bis 10.000 Zellen, zusammen 252.384), jede Zelle wird an ihrem Ort mit ihrem Stoff zu losem Material. Zweimal bis zur Ruhe gerechnet, bytegleich.
- B, hängendes Material: behoben. Vorher blieben 1,6 bis 7,8 % dauerhaft wartend; jetzt 0 %. Ursache war, dass die Suche nur unmittelbar freie Nachbarn sah; sie läuft jetzt ohne Radiusgrenze auch durch volle Schuttzellen und über mehrere Schritte.
- C, Ruhe: 2.000 neue Zufallsszenen mit Gemischen kommen alle zur Ruhe (höchstens 920 Schritte). Jede Umlagerung senkt eine ganzzahlige Größe streng; damit ist das Ende begründet. Ursache der alten Langläufer: Beim Fallen wurde der erste vorhandene Stoff gewählt statt des größten Anteils.
- D, harte Arbeitsgrenze: 20 gleichzeitig angebotene Eingriffe mit Radius 16: einer wird angenommen, 19 bleiben beim Aufrufer und werden später angenommen. Kein Schritt über 6.000 beziehungsweise 65.536 gezählten Einheiten; Warteschlangen und Suche zählen mit.
- E, Böschungswinkel: örtliche Steigungen jetzt innerhalb von 3° (vorher lagen die Achsen 8 bis 9° zu flach). Die Prüfung ganzer Flanken besteht bei 68 von 72; größte Abweichung 3,7°. Für die Engine reicht das.
- **Hauptbefund, Geschwindigkeit:** Große Haufen brauchen sehr viele Schritte bis zur Ruhe, selbst mit 65.536 Einheiten je Schritt: 500 Zellen 3.625 Schritte, 2.000 Zellen 31.918, 8.364 Zellen 381.213 bis 923.564, 10.000 Zellen bis 1,4 Millionen (bei 60 Schritten je Sekunde über sechs Stunden). Das wächst weit stärker als die Menge. Der Viaduktfall der Stadt löst 83.516 Zellen.
- Nicht gemacht: Wurf mit Geschwindigkeit (F), Weltrand nur teilweise (G), fahrender Körper (H), Speichermessung (I; die Zelle mit 12 Byte braucht viel Nebenspeicher), Schnittstelle in Rust (J).
- Was der Planer daraus zieht:
  1. Übernehmen: Stoff und Form je Zelle beim Übergang, Suche durch vollen Schutt, die streng sinkende Größe als Beweis der Ruhe, die Wahl des größten Anteils, begrenzte Annahme mit Rückstau beim Aufrufer.
  2. Nicht übernehmen: das Umlagern in kleinsten Mengen als einziges Verfahren. Für große Mengen braucht es ein Verfahren, das je Schritt ganze Höhenunterschiede zwischen Spalten ausgleicht (Arbeit etwa im Verhältnis zur Menge) und nur den Rest fein nachrutschen lässt.
  3. Das Kernpaket „Stoffe, harte Grenzen und Schuttschicht" bekommt deshalb eine Zeitvorgabe für große Haufen (zum Beispiel 10.000 Zellen in höchstens 300 Schritten zur Ruhe) als Pflichtprüfung.
- **Nachrechnung (Unteragent, Code selbst gebaut und gelaufen; Bericht-Ergebnisteil und Schlussteil vom Planer gelesen):** Die Lieferung hält stand. Jede nachgerechnete Zahl stimmt auf die letzte Stelle, die eigenen Läufe sind bytegleich mit den gelieferten Rohdaten.
  - Bestätigt: Prüfsumme des Kerns; alle kleinen Suiten grün, auch mit Prüfung auf undefiniertes Verhalten (11, 6, 43 und 16 Testgruppen); B mit 500, 2.000 und 8.364 Zellen (0 % wartend; 3.625, 31.918 und 381.213 Schritte); C mit allen 2.000 Seeds (alle ruhig, höchstens 920 Schritte); D mit beiden Budgets (größter Schritt 64.797 und 5.308 Einheiten, alle 20 Eingriffe angenommen); E mit 1.000 Zellen (bytegleich; größte Flankenabweichung 2,1°); drei echte Bruchstücke.
  - Nur gelesen: die 84 Bruchstücke bis auf drei, E mit 4.000 und 10.000 Zellen (aus den Rohdaten ausgewertet: 68 von 72 Flanken, größter Fehler 3,72°), die alte rote 80-Schritte-Prüfung.
  - Die Flanken liegen immer unter dem Sollwinkel, nie darüber. Die Zufallsszenen sind klein (höchstens 13 Zellen breit); sie belegen Bilanz und Ruhe, nicht das Verhalten großer Mengen.
- **Woher die Langsamkeit kommt (nachgemessen):**
  - Die gesamte Arbeit hängt nicht vom Budget ab. 2.000 Zellen kosten immer genau 2,03 Milliarden Einheiten und 403.874 Umlagerungen; mit einem Budget von 1.000.000 je Schritt sind es 2.035 Schritte statt 31.918. Die Schrittzahlen des Berichts sagen also wenig, entscheidend ist die Rechenzeit.
  - Eine Einheit ist sehr klein: 65.536 Einheiten sind nativ rund 0,11 ms. Gesamte Rechenzeit nativ: 500 Zellen 0,4 s, 2.000 Zellen 3,5 s, 4.000 Zellen 26 s, 8.364 Zellen 50 s. Das sind 1 bis 6 ms Rechenzeit je abgelegter Zelle, und der Aufwand wächst stärker als die Menge (Exponent 1,5 bis 1,9).
  - Zum Vergleich: Der ganze Schritt des Kerns hat rund 6 bis 8 ms. Schon 2.000 Zellen bräuchten bei 2 ms je Schritt rund eine halbe Minute Spielzeit, 8.364 Zellen sieben Minuten; der Viadukt löst 83.516 Zellen.
  - Ursache: Je Umlagerung wandern im Mittel nur 0,01 bis 0,04 Zellen (die Regel verschiebt die Hälfte des Überschusses in Schritten von 1/4096 Zelle). Jede Umlagerung weckt zweimal 36 Zellen; auf eine Umlagerung kommen 48 Prüfungen. 87 % der Arbeit stecken im Nachrutschen, die Suche nach dem Ablageplatz braucht nur 4 %.
- Folgerung für das Kernpaket: Die Regeln stimmen, der Rechenkern muss anders gebaut werden. Vorgaben: größere Mengenstufen (etwa 1/16 Zelle statt 1/4096) mit einer Toleranz von einer Stufe; große Eingänge zuerst als Höhen je Spalte ausgleichen und nur den Rand fein nachrutschen lassen; Ziel höchstens 20 Mikrosekunden Rechenzeit je abgelegter Zelle und 10.000 Zellen in höchstens 300 Schritten zur Ruhe. Die gelieferte Rechenprobe dient als Vergleich für Mengenbilanz und Haufenform an kleinen Fällen.

**Farben 1 · Tonwertkurve und Belichtung (ChatGPT, 02.12., Ordner `Farben_Tonwertkurve/`; vom Planer ganz gelesen, Rechenbeispiel nachgerechnet, Shader-Datei im Browser kompiliert):** sauber und nützlich.

- Die bisherige Kurve ist die bekannte ACES-Näherung nach Narkowicz. Beide gelieferten Referenzbilder ließen sich daraus ohne einen abweichenden Farbwert nachbilden.
- Verglichen an den linearen Bildern der Lagune (Sandfläche: Farbtonverschiebung und verbleibende Sättigung): bisherige Kurve 5,5° und 76 %; Reinhard 0° und 100 %; AgX 3,3° und 59 %; Khronos PBR Neutral 0,4° und 112 %. Heller Himmel verliert mit der bisherigen Kurve fast alle Farbe (14 % Sättigung bei +3 Blenden), mit PBR Neutral bleiben 61 %.
- Empfehlung des Berichts: die bisherige Kurve behalten, damit der Vergleich mit dem Referenzbild eindeutig bleibt. Automatische Belichtung als Regel mit Zeitkonstanten (0,35 s heller, 1,5 s dunkler) vorgeschlagen, für Abnahmen fest.
- Anzeige mit großem Helligkeitsumfang im Browser: möglich seit Chrome 129, zunächst nicht nutzen.
- Shader-Datei mit allen fünf Kurven: kompiliert in WebGPU ohne Meldung (vom Planer geprüft). 20 Grau-Sollwerte als Test.
- Was der Planer daraus zieht: Für das Produkt die Kurve „PBR Neutral" nehmen, weil sie die gesetzten Stofffarben erhält; die bisherige Kurve bleibt als Schalter für Vergleiche mit dem Referenzbild.

**Farben 2 · Stofffarben für Wüste und Stadt (ChatGPT, 02.12., Ordner `Stofffarben/`; vom Planer ganz gelesen, Shader-Datei im Browser kompiliert):** brauchbarer Farbsatz mit Quellen, bescheidene Wirkung.

- Farbsatz in linearen Werten für zehn Stoffe, mit Rückstrahlwerten aus Messungen als Anker (Beton 0,50, Ziegel 0,11, Holz 0,31 aus Spektren gerechnet; Sand 0,36, Erde 0,13, Asphalt 0,05 nach Tabellenwerten; Sandstein als Gestaltungswahl). Stahl und Glas sind getrennt geführt (Spiegelung und Durchlass statt Farbe).
- Variationsregel je Zelle aus den Weltkoordinaten: feines Rauschen, grobes Feld über 4 m, vorhandene Schichtvarianten als dunkel, neutral, hell, leichte Farbtonverschiebung. Wirkung: 1,6 % Kontrast zwischen Nachbarzellen (vorher 0). Bruchstücke müssen dafür ihre ursprünglichen Zellkoordinaten behalten.
- Kein Gewinn gegenüber dem Konzeptbild (sagt der Bericht selbst): Formen, Schatten und Pflanzen fehlen der Vorschau.
- Die Stoffnummern von Biomdaten und Stadt bedeuten Verschiedenes; die Palette trennt beide Namensräume.
- Shader-Funktion kompiliert in WebGPU ohne Meldung (vom Planer geprüft; im Bericht als ungeprüft genannt).

**Regen · Regenschatten, Nässe und Wechselwirkungen (ChatGPT, 02.12., Ordner `Regen/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: alle Läufe selbst erzeugt, eigene Gegenproben mit anderen Löchern und Winkeln):** hält stand. Der Regenschatten ist als Verfahren brauchbar.

- Verfahren: Je Feld von 0,125 m fällt ein schräger Strahl durch die Voxelwelt (hier 4 Zellen Fall auf 1 Zelle Versatz) bis zum ersten festen Treffer, auch Glas. Eine senkrechte Höhenkarte reicht für schrägen Regen nicht. Je Strahl wird der Treffer gespeichert.
- Nach einer Änderung werden nur die Strahlen neu verfolgt, die durch geänderte Zellen laufen: nach dem Dachabriss (17.536 Zellen) 3.168 und 3.200 von 278.528, rund 1,1 %. Das Teilergebnis ist bytegleich zum vollständigen Neuaufbau, auch in 16 eigenen Gegenproben des Prüfers.
- Ergebnis am Stadtblock (nachgerechnet): oberes Geschoss vorher trocken, nach dem Abriss 1.976 und 1.944 von 2.328 freien Zellen nass; unter dem Viadukt bleibt der Kern trocken, die Ränder werden bei schrägem Regen nass.
- Kosten nativ: Teilupdate 1,7 bis 2,5 ms; je geänderter Zelle 0,1 bis 0,2 Mikrosekunden, fast linear (60.000 Zellen 7,6 ms, 137.000 Zellen 15 ms). Vollaufbau 76 bis 236 ms, nötig bei jedem Wechsel der Windrichtung. Speicher 36 MiB je Regenzustand.
- Nässe: ganzzahlige Wassermenge je Fläche in Mikrolitern, Filmkapazität und Abtrocknen je Stoff als Spielwerte, Abdunklung und Glätte fürs Bild daraus abgeleitet. Mulden als Konten, Überlauf als Übergabe an eine spätere Wassersimulation. Bilanz in jedem Schritt geschlossen.
- Mängel aus der Prüfung: (1) Streifen an Wänden: bei der Neigung 1:4 trifft der Regen an senkrechten Wänden nur jede vierte Höhenschicht, die dafür vierfach; im Bericht nicht genannt. (2) Nur eine feste Neigung; flacherer Regen kostet bis zum Dreifachen. (3) Die Wechselwirkungen mit Rauch, Staub, Feuer und Nebel sind nur Regeln mit drei kleinen Bilanzbeispielen, nicht mit der Stadt verbunden. (4) Der Muldenindex wird jedes Mal ganz neu gebaut (212 bis 243 ms).
- Was der Planer daraus zieht: Verfahren und Datenvertrag übernehmen. Vor dem Einbau: Wandtreffer über die Höhe verteilen, zwei bis drei feste Neigungen, die Arbeit nach großen Änderungen und nach Winddrehungen über mehrere Schritte verteilen.

**Wetterfeld · ein Zustand, aus dem alles folgt (ChatGPT, 02.12., Ordner `Wetterfeld/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: voller Tageslauf, C++-Gegenrechnung, sieben Startwerte über je zehn Tage):** der beste der sechs Berichte für E9 und E10.

- Das Wetter ist kein gespeicherter Zustand, sondern eine Funktion aus Modellversion, Startwert, Spielzeit und einer sortierten Befehlsliste. Jeder Rechner kann es an jedem Ort und zu jeder Zeit ausrechnen; zu übertragen sind 482 Byte. Abfragereihenfolge und spätere Befehle ändern nichts Früheres.
- Sieben Werte je Zelle von 250 m (14 Byte): Bewölkung, Wolkenunterkante, Regenrate, Nebelneigung, Wind in x und z, Gewitterstärke. Fenster 16 × 16 km, Abfragen außerhalb möglich.
- Nachgerechnet und gleich: zwei Tagesläufe bytegleich (395 MB verglichen), 296 Prüfwerte zwischen Python und C++ gleich, 19 Randfälle. Größte Änderung je Schritt: Wind 1 cm/s, Regen 0,002 mm/h; keine Sprünge, auch nicht am Fensterrand.
- Alle fünf Wetterlagen kommen vor und bleiben nicht stecken (sieben Startwerte, je zehn Tage): klar 9 bis 14 % der Zeit, Regen 28 bis 35 %, Gewitter 2 bis 3 %, Morgennebel 10 bis 13 %.
- Kosten: eine Karte 64 × 64 in C++ 1,5 ms; eine einzelne Abfrage 2 Mikrosekunden.
- Mängel aus der Prüfung: (1) viel zu nass: Regen in rund der Hälfte der Zeit, 54 bis 67 mm je Tag, bei allen Startwerten; der Bericht nennt nur den Prüftag „sehr nass". (2) Gesetztes Wetter erscheint als Quadrat; im Rauschen sind Blockmuster zu sehen. (3) Die Windrichtung dreht bei fast stillem Wind sprunghaft (im Bericht genannt). (4) Wolkenschatten nur als grobe Näherung; ein Schatten kann 11 km versetzt liegen, das Fenster von 16 km reicht dafür nicht.
- Was der Planer daraus zieht: Bauart und Datenvertrag übernehmen. Nachstellen: Häufigkeit und Menge des Regens, runde statt quadratische Eingriffe. Das Wetterfeld liefert den Grundwind für das Luftraster und die Regenrate für den Regenschatten.

**Luftraster 1 · Rauch und Nebel füllen Räume (ChatGPT, 02.12., Ordner `Luftraster_Rauch/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: alles gebaut und gelaufen, Prüfsummen gleich den gelieferten, eigene Gegenproben):** brauchbar und ehrlich.

- Raster 128 × 32 × 128 mit Zellen von 0,5 m über dem Kern. Wichtigster Befund zur Belegung: Eine Dichte je Zelle reicht nicht, weil dünne Wände mitten durch eine Luftzelle laufen. Jede Zelle bekommt deshalb getrennte „Luftteile" (am Stadtblock brauchen 59 Zellen zwei). Öffnungen ab 0,25 m bleiben offen, Wände von 0,125 m bleiben dicht (72 Grenzfälle bestanden).
- Zwei Verfahren verglichen. Füllen nach Abstand von der Quelle: sehr billig (0,02 ms je Schritt), aber bei einem neuen Loch springen in einem Schritt 2,8 Millionen Einheiten nach draußen, und es lehnt Mengen ab, die nicht in den Raum passen. Ausgleich zwischen Nachbarn: Menge wandert nur örtlich, auch durch vorhandene Türen; 0,4 bis 2,6 ms je Schritt und Quelle, rund 125 Nanosekunden je aktivem Luftteil. Empfehlung des Berichts und des Prüfers: Ausgleich zwischen Nachbarn.
- Bestätigt: Mengenbilanz in 24.000 Schritten exakt; zehn Läufe bitgleich, sogar mit anderem Compiler dieselben Prüfsummen. Geschlossener Kasten: nichts kommt hinein oder heraus. Doppelte Menge breitet sich doppelt aus.
- Mängel aus der Prüfung: Speicher 125 MiB für ein Raster (logisch 43 MiB mit Kanten; der Bericht nennt 26,7 ohne). Gespiegelt ist das Ergebnis nicht exakt gleich (0,4 bis 3 % Abweichung), weil das Prüfraster nicht symmetrisch liegt. Die Ausbreitung ist reine Vermischung (0,47 m²/s) ohne Wind und Auftrieb; eine Rauchgranate würde sich damit langsam und verwaschen entfalten.

**Luftraster 2 · Wind um Hindernisse und Druckstoß (ChatGPT, 02.12., Ordner `Luftraster_Wind/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: gebaut, gelaufen, Prüfsummen gleich, eigene Gegenproben):** Die Zahlen stimmen, das Verfahren ist so zu teuer, und der Druckstoß bringt fast nichts.

- Wind: Geschwindigkeiten auf den Zellflächen, sechs Durchläufe einer Druckkorrektur je Schritt. Ergebnis am Stadtblock (nachgerechnet): Die Straße bündelt den Wind auf 3,8 m/s, im Haus bleiben 0,006 bis 0,017 m/s. Windschatten und ruhige Innenräume sind aber zum Teil vorgegeben und nicht errechnet; die Bilder zeigen rechteckige Schatten.
- Kosten: 44 ms je Schritt nativ, rund das Dreifache eines ganzen Schritts. Fast alle Zellen sind aktiv (99,5 %); nur aktive Zellen zu rechnen spart höchstens ein Sechstel.
- Gleichmäßiger Nebel verändert sich örtlich um bis zu +11,7 %, obwohl die Menge stimmt, weil das Windfeld nach sechs Durchläufen nicht frei von Quellen ist.
- **Druckstoß:** Mit den Bezugswerten (20 kPa in 2 m) und einer Dauer von 1 bis 4 ms verschiebt die Welle die Luft nur um Zentimeter (4,9 cm in 2 m bei der mittleren Ladung). Loch im Nebel: keines, 0,75 m³ und 5,5 m³ für klein, mittel, groß; alles innerhalb von 2 m. Eine realistische Druckwelle räumt Nebel also nicht sichtbar weg.
- Bestätigt: Mengen exakt erhalten, Läufe bitgleich, kein Aufschaukeln in 60 Sekunden, geschlossener Kasten bleibt windstill, gespiegelte Szene ergibt das gespiegelte Ergebnis.
- Die beiden Datenverträge passen nicht zusammen: gleich sind nur Rastergröße, Zellgröße und Takt. Verschieden sind Belegung (Luftteile mit Öffnungen ab 0,25 m gegen „frei nur, wenn alle 64 Voxel frei sind"), Mengeneinheit, Zahl der Arten, Rand (geschlossen gegen umlaufend) und Zerfall.

**Was der Planer aus den beiden Luftraster-Versuchen zieht:**

1. Die Belegung aus dem Rauchversuch gilt für das ganze Luftraster (Luftteile, Öffnungen ab 0,25 m). Die grobe Belegung des Windversuchs scheidet aus.
2. Rauch als Weltzustand: Ausgleich zwischen Nachbarn, in geringerem Takt als die Physik und nur auf aktiven Luftteilen. Für Rauchgranaten zusätzlich eine schnelle Entfaltung auf ein festes Volumen.
3. Wind nicht in jedem Schritt neu lösen. Er ändert sich langsam: als Karte führen, die in kleinen Portionen nachgerechnet wird. Gleichmäßiger Nebel wird gar nicht transportiert; gespeichert wird nur die Abweichung vom Hintergrund aus dem Wetterfeld.
4. Explosion im Nebel und Rauch: nicht über die Druckwelle, sondern über das Gasvolumen der Explosion, das Rauch und Nebel verdrängt und danach wieder zuläuft. Das ist billig, erhält die Menge und ist sichtbar.
5. Ein gemeinsamer Datenvertrag (eine Mengeneinheit, offene Ränder mit dem Wetterfeld als Außenwert) ist der nächste Schritt vor jedem Einbau.

**Luftraster 3 · Gas verdrängt Rauch, Rauchgranate (ChatGPT, 03.12., Ordner `Luftraster_Explosion/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: alles gebaut und gelaufen, alle 13 Läufe bitgleich zu den gelieferten, eigene Zusatzproben):** Das Prinzip trägt, die Ausführung noch nicht.

- Verfahren: Eine Explosion setzt ein festes Gasvolumen (4, 30 oder 250 m³) als ganzzahliges Konto frei. Es füllt die Luftteile schichtweise entlang echter Verbindungen; Rauch und Nebel werden über dieselben Verbindungen an den Rand des Lochs verschoben. Danach läuft der normale Ausgleich zwischen Nachbarn. Die Belegung ist unverändert die aus Luftraster 1.
- Ergebnis (nachgerechnet, exakt gleich): Loch von 3,1 / 24,9 / 272,6 m³ auf der Straße; es läuft dort in 0,8 / 2,8 / 9,4 s zu 90 % wieder zu. Im Raum dauert das bei 250 m³ 119 s. Wände bleiben dicht, Türen werden benutzt. Die Mengenbilanz ist in jedem Schritt exakt.
- Rauchgranate: 60 m³ in genau 60 Schritten; die Wolke folgt dem Luftweg und erreicht einen Punkt hinter einer Wandecke (3,6 m Luftweg statt 1,9 m durch die Wand). Eine Explosion von 30 m³ in der fertigen Wolke öffnet die Sicht: Nach 0,1 s bleiben 0,0 bis 0,03 % der Rauchmenge auf der Sichtlinie, nach 3 s wieder 58 bis 79 %, nach 10 s 84 bis 96 %.
- Mängel aus Bericht und Prüfung: (1) Der verdrängte Rauch wird an der Lochkante gestapelt statt verteilt: Bei 30 m³ im Freien landet alles in nur 157 Luftteilen (bis zur 9,6-fachen Dichte), im schlimmsten Fall entsteht die 1.893-fache Dichte. (2) Das Loch ist eine Raute, weil das Raster nur sechs Nachbarn kennt; 250 m³ an der Tür ergeben einen großen Diamanten vor dem Haus. (3) Die lange Zulaufzeit im Raum ist der Durchsatz der Ausgleichsregel an der Tür, keine Physik. (4) Zeit: im Mittel 0,8 bis 8,4 ms je Schritt, das Ereignis selbst 8 bis 92 ms in einem einzigen Schritt (beim Prüfer 4 bis 40 ms); bis 145.000 aktive Luftteile, und die Menge schrumpft nicht wieder. (5) Die eine Sekunde der Granate ist eingestellt, nicht berechnet.
- Übernehmbar: Gasvolumen als ganzzahliges Konto, Verdrängung nur über echte Verbindungen, danach der normale Ausgleich, Füllfront nach Luftweg für die Granate, Mengenkonten. Nicht übernehmbar: Randstapelung, Raute, die Zeiten.

**Luftraster 4 · Wind als Karte (ChatGPT, 03.12., Ordner `Luftraster_Windkarte/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: sieben Läufe mit der gelieferten Grundkarte neu gerechnet und gleich, eigene Zusatzproben):** Die Kartenhaltung ist billig und richtig; das Windbild selbst taugt noch nicht.

- Verfahren: zwei vorab gerechnete Karten (Wind aus +X und aus +Z) als ganzzahliges Potential auf den Luftteilen; jede Windrichtung ist eine Mischung. Bei einer Drehung werden je Schritt höchstens 24.576 Verbindungen in eine zweite Karte geschrieben, danach wird über 60 Schritte überblendet. Nach einer Weltänderung wird nur die Umgebung nachgerechnet.
- Ergebnis (nachgerechnet): Drehung fertig nach 119 Schritten (2,0 s), im Mittel unter 0,1 ms je Schritt, höchstens 0,23 ms. Wandloch nach 2,4 s nachgeführt, abgerissenes Haus nach 10,5 s. Gleichmäßiger Grundnebel bleibt exakt gleich, weil nur die Abweichung vom Hintergrund gespeichert und bewegt wird (vorher bis +11,7 % Fehler). Rauchfahne mit Wind: Bilanz exakt (eingespeist = im Raster + über den Rand ausgetreten + ausgedünnt). Ein geschlossener Raum hat genau null Wind, ohne Sonderregel.
- Mängel: (1) Die Grundkarte braucht vorab 45 s Rechenzeit; die zählt nicht in die Millisekunde. (2) Kaum Windschatten: Gegen den früheren Versuch (dessen Windschatten zum Teil vorgegeben war) ist der Wind bei +X in der Straße 181 % und neben dem Haus 283 % zu stark, im offenen Erdgeschoss 1.660 %. Eigene Probe des Prüfers hinter Haus A: 0,4 m/s in 0,5 m Abstand, 2,0 m/s schon in 4 m, Außenwind 3,2 m/s. Das Verfahren kennt keine Trägheit und keine Ablösung; mehr Durchläufe ändern das nicht. (3) Das örtliche Nachrechnen hält den Rand fest und erzeugt dort Quellen und Senken: 48 % Fehler im unveränderten Innenraum nebenan, mit doppelt so großem Rand noch 35 %. (4) Mit Rauch 4,9 bis 6,0 ms je Schritt im Mittel, einzelne Schritte bis 53 ms. (5) Einzelne Änderungsschritte bis 3,3 ms (beim Prüfer nicht nachgestellt, dort höchstens 0,74 ms).
- Übernehmbar: Windkarte als ganzzahlige Geschwindigkeit je Verbindung, feste Arbeitsportionen, Überblendung über 60 Schritte, Nebel als Abweichung vom Hintergrund mit Außenwert null, Windtransport mit Randkonto. Nicht übernehmbar: die Güte des Windbilds, die Rauchkosten, das Nachrechnen mit festem Rand.

**Regen 2 · Wandtreffer, Neigungen, verteilte Arbeit (ChatGPT, 03.12., Ordner `Regen_2/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: vollständiger Nachlauf, 27 Dateien mit 302 MB bytegleich, 12.058 Bilanzzeilen nachgerechnet, eigene Zusatzproben):** Die Fehler der ersten Lieferung sind behoben; der Windwechsel bleibt zu teuer.

- Wandstreifen behoben: vier Teilstrahlen je Feld (Gewicht 8) statt eines. Eine Prüfwand bekommt jetzt auf allen 384 Flächen gleich viel, statt auf jeder vierten Höhenlage alles; die Summe bleibt 3.072.
- Örtliche Erneuerung nach einem Abriss: bytegleich zum Neuaufbau, alle Portionen unter 1 ms; 17.536 Zellen in 3,6 s Weltzeit, 80.000 Zellen in 12,5 s. Die Arbeit beträgt 1,7 bis 2,9 % des Neuaufbaus. Der Muldenindex wird ebenfalls örtlich erneuert und stimmt bytegenau. 75 Zufallsreihen des Prüfers mit je 30 Änderungsrunden: immer gleich dem Neuaufbau.
- Nässe über einen Abriss hinweg: Der Film entfernter Flächen fällt auf die Flächen darunter, Überschuss geht in Mulden oder in die Wasserübergabe. Die Bilanz ist in allen 12.058 Schritten exakt (Wassereinheit 1/32 µl).
- **Nicht erfüllt:** Ein ganzer Windwechsel braucht bei kleiner Portion 123.797 Schritte, also 34 Minuten Weltzeit; bei schrägem Regen aus einer Diagonalrichtung dauert der Aufbau einer Karte auch mit normaler Portion 8,6 Minuten. Der laufende Nässetakt kostet im Mittel 0,9 ms, einzelne Schritte 10 bis 19 ms.
- Weitere Mängel: Es gehen nur die Neigungen 1:4 und 1:2 (andere Werte brechen ab, vom Prüfer gemessen); diagonal ist der Regen steiler als auf den Achsen. Der Muldenindex braucht 256 MiB. Ladekosten (6 bis 63 ms für Puffer) stehen außerhalb der Messung. Es gibt keinen gemeinsamen Takt der drei Bausteine, und eine Änderung während eines laufenden Auftrags ist nicht vorgesehen. Die Ursache einzelner Zeitspitzen ist ungeklärt.
- Übernehmbar: Teilung in vier Strahlen, örtliche Erneuerung mit festen Portionen und Tausch der fertigen Karte, die Wassereinheit, die Regel für Abrisswasser mit Bilanz. Offen: der Windwechsel.

**Wetterfeld 2 · Klima einstellen, runde Eingriffe (ChatGPT, 03.12., Ordner `Wetterfeld_2/`; vom Planer ganz gelesen; durch Unteragent nachgerechnet: Klimatabelle neu gerechnet und bytegleich, C++-Gegenrechnung, Wiederholung, 30 neue Startwerte über 60 Tage):** Mengen und Häufigkeit stimmen jetzt; das Wetter wechselt aber zu schnell.

- Drei Klimaprofile als Teil der Modellversion. Über 20 Startwerte und je 30 Tage: gemäßigt 10,4 % Regenzeit und 2,9 mm je Tag, trocken 0,4 % und 0,12 mm, feucht 25,7 % und 11,4 mm; alle 60 Reihen liegen im Zielband. Die alte Fassung lag bei 51,5 % und 60,9 mm. Eigene Probe des Prüfers mit 30 neuen Startwerten über 60 Tage an zwei Orten: Die Werte tragen (gemäßigt 9,5 bis 9,9 %, rund 3,0 mm).
- Eingriffe sind jetzt rund oder oval mit weichem Rand und können mit dem Höhenwind wandern (vom Prüfer in 360 Richtungen gemessen: exakt rund, am Rand null). Die Windrichtung springt bei Flaute nicht mehr. Außenwerte für den Rand des 64-m-Kerns sind abrufbar (Wind, Nebeldichte, Regenrate).
- Wiederholbarkeit: zwei Prozesse mit 442 MB bytegleich; C++ und Python gleich in 19.991 Fällen. Die Funktion bleibt rein: Abfragen in anderer Reihenfolge, in Stücken oder ab einem Zwischenstand geben dasselbe; ein später eingefügter Befehl ändert die Vergangenheit nicht.
- **Mangel, den der Bericht nicht zeigt (Prüfer, gemessen):** Die Zeitstruktur stimmt nicht. Gemäßigt hat rund zehn Regenereignisse je Tag und als längste Trockenzeit im Mittel nur 15 Stunden (höchstens 24 Stunden in 60 Tagen); feucht hat höchstens 6,6 Stunden Pause. Ursache nach dem Quelltext: Das Feld zieht mit 3 m/s über den Ort, Muster von 8 km sind in 45 Minuten vorbei. Das ist Schauerrauschen, keine Wetterlage.
- Weitere Mängel: Auf den Gitterlinien von 250 m bleibt ein Knick (beim Prüfer rund zehnmal stärker als daneben), die Regenkarten zeigen noch Stufen. Die Abnahme prüft nur einen Ort. Gemäßigt hat 13,6 % Nebelzeit, das ist viel. Die Außenwerte gibt es nur in Python.
- Übernehmbar: Profile als Teil der Modellversion, die Regenregel, runde und ovale Eingriffe mit Drift, die Flautenregel, die reine Funktion. Offen: mehrtägige Wetterlagen, Gitterknicke.

**Was der Planer aus den vier Lieferungen vom 03.12. zieht:**

1. Der gemeinsame Datenvertrag des Luftrasters steht in den Grundzügen: Luftteile und Verbindungen aus Luftraster 1; Mengen als ganze Zahlen je Stoff (Nebel als Abweichung vom Hintergrund, Rauch, Staub, Gas); Wind als ganzzahlige Geschwindigkeit je Verbindung; feste Reihenfolge je Schritt (Ereignisse, Windportion mit Überblendung, Windtransport, Ausgleich, Zerfall, Randkonto); offener Rand mit den Außenwerten des Wetterfelds; Kosten in besuchten Verbindungen je Schritt, nicht in Millisekunden.
2. Jede Ereignisarbeit wird portioniert (Explosion, Granate, Windwechsel, Abriss). Keine der vier Proben hält heute ein festes Schrittbudget ein; das ist die gemeinsame offene Aufgabe vor einem Einbau.
3. Wind: Die Potentialkarte liefert ruhige Innenräume und Bündelung in Straßen, aber keinen Windschatten. Nächster Versuch: Windschatten als eigene, billige Regel auf der Karte statt einer teureren Strömungsrechnung, gemessen an denselben sechs Messorten.
4. Explosion im Rauch: Verdrängung beibehalten, aber die verdrängte Menge über mehrere Schichten nach außen verteilen (Dichtedeckel) und die Front rund statt rautenförmig führen.
5. Regen: Für den Windwechsel nicht die ganze Karte neu rechnen. Naheliegend: wenige feste Regenrichtungen vorab halten (wie die zwei Windkarten) und überblenden; eine freie Neigung ist nicht nötig.
6. Wetter: Über das Schauerrauschen kommt eine langsame Lage (Tage statt Minuten), die Schwelle und Bewölkung verschiebt. Abnahme künftig auch über die Zeitstruktur: Regenereignisse je Tag, längste Trockenzeit, Dauer der Ereignisse.
7. Einbau frühestens nach Schuttschicht und Tragfähigkeit; bis dahin bleiben das Rechenproben außerhalb der Engine. Befunde der Prüfer: `recherche/2026-12-03-pruefungen/`.

### Gesamtauswertung der Berichte vom 01.12. (Planer)

| Bericht | Urteil | Übernehmen | Vorher nötig |
|---|---|---|---|
| Gegenprüfung 2.3d | Quelltext richtig gelesen, Läufe auf altem Stand; acht Mängel an 2.3d bestätigt | Mängelliste als Abnahmepunkte | – |
| Schuttschicht | Vertrag und Bilanz gut, vier Regeln unreif | Einheit, Zellregeln, Buchführung, Prüfgeschirr | festsitzendes Material, endlose Bewegung, Budget, runde Hügel; Daten aus 2.3d mit Stoff und Form |
| Regeln D und S | ehrlich, Ergebnis negativ | D als örtliche Druckprüfung | Lastrechnung über Auflagerkräfte je Deckenfeld (Vorschlag im Stadt-Bericht) rechnen |
| Welt-Vertrag | weit ausgearbeitet, eine große Lücke | Ladezustände, Änderungsketten, kompakter Zusammenhang | Zusammenhangssuche mit frühem Ausstieg; Mengengrenze beim Nachladen |
| Bauwerke | vollständig und sauber | alle zwölf Modelle | Einleser |
| Stadt-Baukasten | Daten gut, Einsturzregel nur als Vorschlag | 35 Datensätze, Testblock S01, Vorschlag zur Lastrechnung | Einleser; trennschärfere Tragwerksmerkmale |
| Biome | Runde 2: formal erfüllt, Formen nur in der Hälfte der Ausschnitte typisch | Wüste A und B, Kristall A, Vulkan A als Testgelände; lose Decke für die Schuttschicht | keine dritte Runde; Pflanzen nur als Bildobjekte |
| Windraster V5 | Verfahren B mit einer Rundung am Ende | Datenlayout | Elternkette auf dem Prozessor; Flächenkosten messen |
| WebGPU-Stand | stimmt fast durchweg | Reihenfolge der Bildspur | Funktionslisten der drei Karten |
| Strahlenlicht | gehaltvoll; Quellen stimmen, Referenz brauchbar | Referenzbilder als Abnahme; Umbauplan (Speicher, Treffer mit Stoff, Sonden) | Bildgrundlage; dieselbe Szene in der Engine ladbar; Rechenversuch zu Sonden |
| Threads | als Text nachgereicht; vorsichtig, nichts gemessen | Bauweg, eine Kopfzeile in Chrome und Edge, Paketgröße 64 | Messversuch auf den Zielrechnern (eigener Versuch des Planers: Kugelfall lohnt) |
| Explosionen | ehrlicher Entwurf, Energiekonten sauber; Kraterform und große Ladungen nicht brauchbar | Energievertrag, Wellenfronten, Impulsregel, Scheiben als Bauteile | Stoffkatalog im Kern; Schuttschicht |
| Nebel und Wolken | gründlicher Entwurf, nur Standbilder vom Prozessor, Zeiten geraten | Rechenregeln, Speicherrechnung, Regeln zu Sonne und Schatten | lineare Farben; Versuch auf der Grafikkarte; Nebel muss die Welt kennen |
| Feuer und Rauch | saubere Physik für Holz; zu teuer und zu langsam für ein Spiel; keine Ausbreitung am Balken | Stoffbilanz, Trennung von Zerfall und Flamme, Übergabe an den Schutt | Stoffkatalog, Schuttschicht, Volumenraster; eigenes einfaches Spielmodell |

Übergreifende Befunde:

1. **Das Budget ist nirgends eine harte Grenze.** Im Kern (Eingriffe je Schritt, Aufbau der Szene), in der Schuttprobe (Arbeit an Warteschlangen ungezählt), im Welt-Vertrag (Nachladen ohne Mengengrenze, Zusammenhangssuche ohne Ergebnis). Regel für alle künftigen Kernaufträge: Jede Warteschlange zählt mit, jede Annahme hat eine Obergrenze je Schritt, und ein Überlasttest gehört zur Abnahme.
2. **Material verschwindet aus dem Bild, obwohl die Bilanz stimmt.** Vier Stellen: Partikel (22 % der Zellen), gelöschte Reste bei der Rückführung, Wartekonto der Schuttprobe (1 bis 8 %), Archiv unter der Welt. Regel: Jede Zelle ist zu jeder Zeit an genau einem sichtbaren Ort oder in einem gemeldeten Ereignis.
3. **Tragfähigkeit:** Drei unabhängige Prüfungen sagen dasselbe. Druck entscheidet fast nie; es fehlen Momente und Lastverteilung. Die heutige Regel im Kern ist an den sechs Testbauwerken schon näher an der Referenz als D und S. Ein Einsturz Geschoss für Geschoss entsteht nicht aus einer Formel, sondern aus örtlichem Bruch, Fall und Aufprall.
4. **Einstellwerte werden als Ergebnis ausgegeben:** Windverstärkung, Spannweitenfaktoren, Auflockerung, Stoffwerte, Bremsstrecke. Das sind Spielparameter; sie werden als solche geführt und vom Eigentümer entschieden.
5. **Datenpakete sind formal sauber, aber weit von den Konzeptbildern entfernt** (Biome, Stadt). Form und Bild müssen in der Engine entstehen; von ChatGPT kommen dafür Rohformen, Modelle und Regeln.
6. **Licht:** Rückstrahllicht macht im Schatten 43 % aus und ist wärmer. Volle Pfadverfolgung kostet rund das Dreifache des größten Budgets. Also gespeichertes Rückstrahllicht mit wenigen Strahlen je Bild, und davor die Bildgrundlage.
7. **Echte Stoffe je Zelle im Kern fehlen überall** (dritte Lieferung). Die Lagune besteht physikalisch aus einem einzigen Stoff; Sand, Gras und nasser Fels sind Farben im Shader. Explosion nach Stoff, Feuer, Schutt mit Stoff, Biome und Stadt brauchen zuerst einen Stoffkatalog im Kern (Kennung je Zelle, Werte je Stoff, Katalogversion).
8. **Explosion, Feuer und Nebel sind als Entwurf alle zu teuer oder ungemessen**, und alle schlagen dasselbe vor: Aufträge in Portionen über mehrere Schritte mit einem eigenen Konto für Unerledigtes. Das passt zu Befund 1.
9. **Ein gemeinsames Volumenraster** soll Nebel, Rauch und Staub tragen, nicht drei getrennte Wege.
10. **Threads** sind gemessen: Sie helfen, wo die Physik den Schritt füllt (Kugelfall), und nicht, wo eigene Arbeit ihn füllt (Dachschnitte).

Vorschlag des Planers: zwei Spuren nebeneinander wie bisher. Kernspur: Zusammenführung, Schuttschicht mit Tragfähigkeit, Große Welt, Wasser, Wetter. Bildspur: Bildgrundlage, Strahlenlicht, Nebel und Wolken mit Tageszeit, Hochskalierung; zuletzt nativer Bau mit Hersteller-Verfahren und Zwischenbildern.

## 7. Was läuft und was als Nächstes kommt

Paket 2.3c ist abgeschlossen und auf GitHub. Paket 2.3d ist geliefert und vom Planer nachgeprüft (01.12.): fachlich erfüllt, Zeitabnahme in zwei Dauerlastfällen verfehlt. Offen: Einchecken und Push von 2.3d. Danach Zusammenführen von Kern (2.3d) und Lagune (3.1), dann Schuttschicht.

Paket 3.1: Bildhalt 3 mit nachgebessertem Untergrund liegt vor (Tischrechner). Offen: letzter Schritt „raue Felsflächen", Einchecken und Push, Messung auf RTX und Arc, Kern bei ruhigem Rechner. Danach Zusammenführen mit dem Kern aus 2.3c.

Messversuch V3c: Tischrechner gemessen (30.11.), Laptop-Karten RTX PRO 500 und Arc Pro 140T stehen aus. Danach: Pflanzen und Ferne in die Strahlstruktur, Glättung, Spiegelungen (eigener Auftrag, Phase 6).

Vom Planer am 01.12. angestoßen: Bau des Kerns als WASM mit Threads und Vergleich der Prüfsumme im Browser (läuft); Auskunftsseite `hestia-gpu-auskunft.html` an den Eigentümer übergeben (liest Funktionen, Grenzen, Formate und Bildausgabe je Grafikkarte; Ergebnis steht aus); Kurzauftrag für die native Thread-Messung auf den Zielrechnern übergeben. Der Prüfrechner des Planers kann WebGPU in Software ausführen (für richtig oder falsch, nicht für Zeiten).

Laut Eigentümer am 01.12.: Die Zusammenführung läuft, dazu bei den lokalen Agenten die Aufträge 3.2 (Testgelände als Daten) und 3.3 (Stadtblock); die fünf Folgeaufträge an ChatGPT sind gestartet. Im Berichte-Branch liegt `Hestia-Integration-1.zip` (vom Planer noch nicht geprüft).

Reihenfolge nach der Gesamtauswertung vom 01.12. (ersetzt die frühere Liste; 2.3c und 2.3d sind erledigt):

Kernspur:

1. Zusammenführung 2: erledigt und abgenommen (`a78e2053` auf `feature/hestia-engine-v2-integration-2`). Ursprünglicher Umfang: Paket 3.2 (`aa1893ca`), Paket 3.3 mit Stadtroute (`de558e3b` auf `feature/hestia-engine-v2-paket-3-3-browser`) und Kern mit Threads (`22d77087`) in einen Branch. Dabei ein Kern je Bauart: Der Stadtlader kommt in die normalen WASM-Dateien, die Stadtkopien entfallen; die Welten müssen unverändert bleiben (Prüfsummen aller 31 Fälle und der sieben Stadtfälle), Aufzeichnungen werden an die neuen Dateien gebunden. Dazu der Viadukt mit Threads und die Einordnung der 51 roten Unit-Tests.
2. Kernpaket „Harte Grenzen": erledigt und abgenommen (`c7a08a1c` nach einer Nacharbeit). Kernpaket „Schuttschicht, Stufe 1": geliefert (`87f242df`, Vorschau `3fed6c06`), Regeln erfüllt, Tempo und Ruhe verfehlt, nicht abgenommen; Nacharbeit am 03.12. beauftragt (neues Ablageverfahren, Rückführung mit garantiertem Fortschritt). Am Abend des 03.12. vom Planer nachgeliefert: Ursache der Verluste unter der Bodenplatte und Verdacht zur halben Bildrate (Abschnitt 5). Ursprünglicher Auftrag: Partikel und überzählige Bruchstücke landen als ganze lose Zellen im Gelände, rutschen bis zum Böschungswinkel und bleiben liegen; nichts verschwindet mehr. Ohne Wasser, ohne Teilmengen je Zelle.
   Festgelegte Regeln der Stufe 1 (Planer, 03.12.): (a) Eine Zelle ist leer, fest oder lose; lose Zellen haben einen Stoff, keine Teilmengen, keine Mischung. (b) Was heute Partikel ist, fliegt im Kern als Paket (höchstens 64 Zellen) auf einer Wurfbahn, bis es Gelände trifft; dort werden seine Zellen als lose Zellen abgelegt (Suche nach dem nächsten freien Platz auch durch losen Schutt, ohne Reichweitengrenze). Pakete sind damit Weltwahrheit und gehören in die Prüfsumme. (c) Lose Zellen rutschen in ganzen Sprüngen zur tieferen Nachbarspalte, bis der Böschungswinkel des Stoffs erreicht ist; jeder Sprung senkt die Zelle, deshalb endet die Bewegung sicher. (d) Lose Zellen tragen nichts: Die Standregel behandelt sie als leer. Ein Körper, der nur auf Schutt zur Ruhe kommt, wird bei der Rückführung selbst zu Schutt. (e) Ruhender Schutt gehört zum Stoßgelände der Physik, fliegende Pakete nicht. (f) Lose Zellen ohne Unterlage werden wieder zu Paketen und fallen. (g) Als Verlust bleibt nur „aus der Welt gefallen". Offen für spätere Stufen: Auflockerung, Wurf von liegendem Schutt durch Explosionen, feinere Böschungen, Pakete gegen Körper.
3. Kernpaket „Tragfähigkeit, Stufe 1": begrenzte Auflagerkräfte an der Basis aufliegender Stücke (Regel R, billige Fassung) und Druck je Schnitt (Regel D); der überlastete Querschnitt wird zu Schutt, damit der obere Teil fällt; hängende Teile auf Zug prüfen; Kraglänge auch für Fels und zusammengeführt mit einer festen Spannweite je Stoff; Aufstandsfläche nur aus Kontakten von unten; Auflage für liegenden Schutt. Vorarbeit vom 03.12. in Abschnitt 4: Es fehlen Druck- und Zugwerte je Stoff, ein Entscheider in ganzen Zahlen und Abnahmefälle mit festgehaltenem Urteil.
4. Große Welt: Ladezustände, Änderungsketten, kompakter Zusammenhang mit frühem Ausstieg.
5. Wasser. Danach Explosion nach Energie (braucht Stoffe und Schuttschicht), dann Wetter. Feuer zuletzt, mit einem eigenen einfachen Spielmodell.
6. Threads (E8): auf dem Tischrechner abgenommen (`22d77087`). Rest: Messung auf dem Laptop, Zusammenführung, Viaduktfall als Prüffall.
7. Gleichlauf für E10 (aus der Prüfung vom 03.12., Abschnitt 4): Welt-Prüfsumme ohne Anzeigepuffer im nächsten Kernpaket, das Bezugswerte neu setzt; Versuch „Speichern und Laden in Ruhe" vor der Großen Welt (Vorversuch an der Physikbibliothek am 03.12. bestanden, Abschnitt 4; offen sind der eigene Zustand des Kerns und WASM); Dauertest über Startwerte, Thread-Zahlen und Rechner.
8. Schnelle Stücke und dünne Platten: Körper dringen durch Böden und Platten, wenn sie mehr als eine Zelle je Schritt zurücklegen (am Viadukt gemessen, Abschnitt 5). Ursache: Die Unterteilung der Stoßprüfung in Zeitscheiben gilt nur in Bauwerk-Szenen, nicht in der Stadt und in den Landschaften. Gemessen am 03.12. (Abschnitt 5): Die Unterteilung behebt das Durchdringen im Fallversuch vollständig, kostet am Viadukt nativ aber das 2,2-Fache der Schrittzeit im Mittel und das 3,5-Fache im 95-%-Wert, weil jedes schnelle Stück die ganze Welt mehrfach rechnen lässt. Gesucht ist ein Weg, der nur die schnellen Stücke betrifft. Die durchgehende Stoßprüfung der Physikbibliothek scheidet dafür aus: Sie gilt für Voxelformen nicht (`shape_never_ccd_swept`, vom Planer nachgelesen). Kandidat ist der Vorgriff je Körper (`soft_ccd_prediction`, 0,5 m): im Fallversuch 48 von 48 Fällen dicht, am Viadukt nativ rund 10 bis 20 % Mehrzeit. Am WASM-Fall des Viadukts hält er ebenfalls dicht (0 statt 1.936 und 1.010 verlorene Zellen, vom Planer mit eigenem Bau gemessen). Er ändert aber den Ablauf: Im Kugelfall beginnt der Einsturz der Halle 120 Schritte später; die Aufprallzähler zeigen dabei keine Abschwächung, die Ursache ist offen. Nächster Schritt: Bruchbild, Einsturzzeiten und Abnahmen aller Einsturzfälle mit und ohne Vorgriff vergleichen, dann entscheiden. Nicht Teil der Nacharbeit der Schuttschicht. Bis dahin fängt die tragende Weltunterkante den Verlust ab; in dicken Böden bleiben Stücke stecken statt durchzufallen.
9. Zusammenführung von Kernlinie und Bildlinie: nach der Nacharbeit der Schuttschicht und nach Bildpaket 1b; vorher die Partikelfrage festlegen (Abschnitt 5, Probe-Zusammenführung).
Stand 11.12.: Die Nacharbeit der Schuttschicht liegt nur als Teilstand vor (`027280e6`, nicht abgenommen, Abschnitt 5). Der Eigentümer setzt einen neuen Agenten ein; sein Hauptziel: Trümmer werden sofort fest, und alles läuft viel schneller. Nächster Auftrag der Kernspur ist deshalb „Tempo und Ruhe" auf `feature/hestia-engine-v2-tempo-1`, Basis `027280e6` (Text: `recherche/2026-12-11-letztstand/AUFTRAG_Uebernahme_Tempo_und_Ruhe.md`). Er geht den Punkten 3 bis 9 vor. Abnahme in Kürze: je Körper höchstens 60 Schritte (95 %) und 120 Schritte (alle) vom letzten bewegten Schritt bis fest; kein Paket wartet 300 Schritte; Viadukt und Kugelfall ab Schritt 1.500 in Ruhe; höchstens 10 % verworfene Arbeit; auf dem Tischrechner kein Schritt über 16,7 ms und schlechteste Sekunde höchstens 8 ms; in Node höchstens die halbe Rechenzeit. Dem Eigentümer am 11.12. übergeben.
Parallel dazu (11.12., Wunsch des Eigentümers): ein zweiter lokaler Agent für das Aussehen, Auftrag „Biome, Bild und Wetter" auf `feature/hestia-engine-v2-bild-2`, Basis `61a05973` (Text: `recherche/2026-12-11-letztstand/AUFTRAG_Biome_Bild_und_Wetter.md`). Inhalt: Bildpaket 1b, Küste nach Zielbild 12463, Wasser, volumetrische Wolken, Tageszeit, volumetrischer Nebel, Wetter im Bild nach den Wetter-Zielbildern, Wüste nach Tafel 12464; Wetter vorerst reine Darstellung. Ersetzt die Bildspur-Punkte 2 (Teil Farben), 5 und 6. Schreibbereiche getrennt: Kernagent nur Kern, WASM, `protocol.ts`, `simulation.worker.ts`, `coreSelection.ts`; Bild-Agent den Rest des Browsers, keinen Kern. Fundorte der Zielbilder: `docs/hestia/engine-v2/zielbilder/12456–12467.png` (Git LFS, z. B. auf `feature/hestia-engine-v2-bild-1`) und die Wetterreihe als PNG im Hauptordner des Berichte-Branchs.


Bildspur:

1. Abschluss 3.1 (raue Felsflächen, Messung auf RTX und Arc) und Zusammenführung.
2. „Bildgrundlage": Funktionslisten und Speicherinventar der drei Karten; lineare Farben mit derselben Tonwertkurve wie das Referenzbild; Tiefe statt Position in den Bildpuffern; Bewegungsvektoren je Geometrieart; zeitliche Kantenglättung. Abnahme: Referenzansicht laden und das direkte Licht der Engine gegen `direct_512spp` messen.
3. „Treffer mit Stoff": eine Strahl-Schnittstelle mit drei Abfragen, Stoff je Treffer sparsam gespeichert, Pflanzen je Vorlage in der Strahlstruktur. Abnahme mit Prüfstrahlen aus dem Pfadverfolger.
4. „Rückstrahllicht": Lichtsonden oder räumlicher Zwischenspeicher, entschieden durch den Rechenversuch von ChatGPT; zeitlicher Filter. Abnahme gegen das Referenzbild, getrennt für Schatten, und Reaktionszeit nach einem Durchbruch.
5. Detailstrahlen, Spiegelungen, Wasser, leuchtende Stoffe. 6. Nebel, Wolken, Tageszeit. 7. Hochskalierung. 8. Nativer Bau.

Testgelände:

1. Einleser für `.hvxpack` und für `.vox` mit Szenengraph (gekachelte Modelle).
2. Wüste und Stadtblock S01.
3. Aus der zweiten Runde der Biome: Wüste A und B als neue Standorte über den Ladeweg von 3.2, danach Kristall A und Vulkan A.

Parallel zur Kernarbeit (02.12., Wunsch des Eigentümers: Farben, Wetter, Wolken, Wasser; Wind, Nebel, Regen und Druckwellen sollen wirklich aufeinander wirken, Vorbild Rauchgranaten als Volumen):

- Zweiter lokaler Agent: „Bildpaket 1 · Lineare Farben und Tonwertkurve" auf `feature/hestia-engine-v2-bild-1` ab der Zusammenführung 2; nur Renderer und Shader, kein Kern. Bewegungsvektoren und Kantenglättung folgen als Bildpaket 2.
- Sechs kleine Aufträge an ChatGPT Pro, je eine Frage, ein Rechenversuch, ein Bericht bis 15.000 Zeichen, mit Push in den Berichte-Branch in einen eigenen Ordner: (1) Tonwertkurve und Belichtung (`Farben_Tonwertkurve/`), (2) Stofffarben, Wüste und Stadt zuerst (`Stofffarben/`), (3) Luftraster 1: Rauch und Nebel füllen Räume (`Luftraster_Rauch/`), (4) Luftraster 2: Wind um Hindernisse und Druckstoß (`Luftraster_Wind/`), (5) Regen: Regenschatten, Nässe, Wechselwirkungen (`Regen/`), (6) Wetterfeld: ein Zustand, aus dem Wind, Regen, Nebel und Bewölkung folgen (`Wetterfeld/`).
- Vier Folgeaufträge an ChatGPT vom 03.12. sind geliefert und in Abschnitt 6 bewertet: Luftraster 3 (`Luftraster_Explosion/`), Luftraster 4 (`Luftraster_Windkarte/`), Regen 2 (`Regen_2/`), Wetterfeld 2 (`Wetterfeld_2/`); Stand des Berichte-Branchs `105efb7e`.
- Am 03.12. abends vom Planer geschrieben und dem Eigentümer übergeben (Texte in `recherche/2026-12-03-pruefungen/AUFTRAEGE_Vorschlag_2026-12-03_abends.md`): ein Nachtrag für den lokalen Agenten der Schutt-Nacharbeit (Ursachen zu wach ohne Bewegung, Bodenplatte und Bildrate) und fünf kleine Aufträge an ChatGPT: Luftraster 5 (`Luftraster_Portionen/`), Luftraster 6 (`Luftraster_Windschatten/`), Regen 3 (`Regen_3/`), Wetterfeld 3 (`Wetterfeld_3/`) und Tragfähigkeit in ganzen Zahlen (`Tragfaehigkeit_R_Ganzzahl/`). Ob sie gestartet sind, ist offen.
- Am 03.12. spät geliefert (Berichte-Branch, Stand `76ae298c`), **vom Planer noch nicht gelesen und nicht bewertet**: „Regel R an der Basis als Ganzzahl-Entscheider", Wetterfeld 3, Luftraster 5, Regen 3, Luftraster 6 und ein getrennter Straßentest ohne A-Kalibrierpunkte.
- Leitgedanke des Planers: ein gemeinsames grobes Luftraster (Zelle 0,5 m) über dem Kern, das die Belegung der Voxelwelt kennt und Wind, Nebel, Rauch und Staub trägt. Rauch, der die Sicht nimmt, ist nach E9 Teil der Welt (ganze Zahlen, feste Reihenfolge); die feine Darstellung darüber ist Sache des Rechners. Wolken und Nebel im Bild kommen erst nach den linearen Farben und brauchen eine Messung auf der Grafikkarte, also einen lokalen Agenten. Wasser im Kern bleibt hinter der Schuttschicht.

Folgeaufträge an ChatGPT (01.12., vom Eigentümer bestellt): Schuttprobe nachbessern (vier Mängel, Stücke mit Form und Stoff); Lastrechnung über Auflagerkräfte je Bauteil, gemessen an den sechs Testbauwerken und den drei Stadtgebäuden gegen die Referenz und gegen die heutige Kernregel (mit Ergänzung: hängende Teile, Ausmitte, feste Spannweite je Stoff, „nicht geprüft" als eigene Spalte); feine Biom-Ausschnitte an den typischen Stellen; Bericht zu Threads (geliefert, siehe oben); Lichtversuch (Sonden, Zwischenspeicher und Entrauschen gegen die Referenz bei festem Strahlenbudget, dazu Prüfstrahlen). Explosion nach Energie, Nebel und Wolken, Feuer und Rauch sind am 01.12. geliefert (Branch-Stand `202093b9`) und in Abschnitt 6 bewertet. Am Nachmittag geliefert (Branch-Stand `3b0d241f`): Regel R (Lastrechnung) und der Bericht zu WASM-Threads, beide in Abschnitt 6 bewertet. Die zweite Runde der Biome kam um 14:51 (Branch-Stand `f7c84a68`, Ordner `Biome/`). Dieser Push hat die beiden Commits mit Regel R und dem WASM-Threads-Bericht überschrieben; ihre Texte liegen seither unter `docs/hestia/engine-v2/recherche/` auf dem Stand-Branch. Seit 18:29 (Branch-Stand `4dd8792e`) sind beide Lieferungen samt Archiven wieder im Berichte-Branch; dazu kam die Schutt-Lieferung der zweiten Runde im Ordner `SchuttAnalyse/` (zwölf Archive, ohne den Abschlussbericht).

## 8. Arbeitsregeln, die sich bewährt haben

- Jeder Auftrag nennt Basis, Schreibbereich, Abnahme und endet mit „Danach anhalten".
- Messläufe nie gleichzeitig, bei Netzbetrieb, mit erfasster Hintergrundlast, Fehlversuche bleiben in den Daten.
- Bewertet wird die schlechteste Sekunde und der längste Schritt, nicht ein Perzentil über den ganzen Lauf.
- Darstellung wird in Millisekunden Grafikkartenzeit bewertet, nicht in Bildern pro Sekunde.
- Bildqualität braucht eigene, sichtbare Abnahmepunkte und Zwischenbilder für den Eigentümer.
- Ergebnisse kommen als ZIP unter 30 MB mit Bericht, Rohdaten und Bildern.
- Rechercheergebnisse gelten erst nach Prüfung gegen Code oder Messung.
- Unteragenten des Planers laufen mit Sonnet 5.5 auf mittlerer Stufe (Vorgabe des Eigentümers vom 01.12., wegen des Kontingents). Der Planer prüft die Kernaussagen selbst gegen.
- Berichte, aus denen Aufträge entstehen, liest der Planer selbst vollständig; Unteragenten rechnen nach und prüfen Quellen. Eine Zusammenfassung gilt erst, wenn die Gliederung des Berichts gegen den Eintrag abgeglichen ist.
- Das GitHub-Repository ist öffentlich (am 01.12. festgestellt). Große Archive gehören in ein eigenes Repository, nicht in dieses.

## 9. Korrekturen an früheren Aussagen des Planers

- Die Worker-Antwort im alten Pfad hing nicht an Bildgrenzen.
- „Budget reißt ab rund 270 Körpern" war zu optimistisch (siehe Abschnitt 3).
- „Sichtbar nach höchstens zwei Bildern" ist nicht durchgehend belegt.
- Die Lastklasse L als „200 Würfel auf 0,5 m hohen Stützen" war keine einstürzende Halle.
- Die erste Standprüfung (Schwerpunkt über Aufstandsfläche) ist zu einfach, weil ein am Boden hängendes Teil das Gelände einschließt.
- Der Auftrag zu Paket 3.0 hat das Bild nicht abgenommen.
- Der Richtwert „höchstens die Hälfte der Vordergrundfläche von Pflanzen bedeckt" in der Freigabe nach Bildhalt 2 war falsch gesetzt. Das Zielbild hat rund 55 % Pflanzenanteil an der Landfläche; der Agent ging auf 36 % und 8 % herunter, und der braune Fels wurde sichtbar.
- „Lastweitergabe über einen groben Graphen übernehmen" war voreilig. Der Planer hat die Regel aus dem Einsturzbericht eingeplant, bevor sie gerechnet war; die Rechenprobe hat sie widerlegt.
- 01.12.: Der Bericht zum Strahlenlicht wurde zuerst nur zur Hälfte gelesen und trotzdem eingetragen (es fehlten Speicher, Fremdprojekte, DirectX-Einordnung und der Vertrag für Explosionen). Nach Rückfrage des Eigentümers vollständig gelesen und neu eingetragen.
- 01.12.: „Für Momente und Lastverteilung fehlt ein Verfahren" stimmte nicht. Der Stadt-Bericht enthält einen konkreten Vorschlag (Auflagerkräfte je Deckenfeld), der in der Zusammenfassung nur als „Papier" vorkam.
- 01.12.: Die gleiche Form der Biom-Ausschnitte wurde als verdeckter Mangel dargestellt; der Bericht nennt sie als Absicht (Teststreifen).
- 01.12.: Die Aussage der Gegenprüfung, auf dem 2.3d-Branch lägen alte WASM-Dateien, wurde als „für das Paket nicht zutreffend" geführt. Für GitHub stimmt sie.
- 01.12.: Die Werte 1 / 14 / 9 für die Kernregel an drei Stadtgebäuden waren falsch zugeordnet; sie gehören zu einer Gruppenregel des Stadt-Berichts. Die treu nachgebaute Kernregel ergibt 11 / 17 / 18.
- 01.12.: Der vom Planer genannte Bruch bei zwei Stützen unter einer schweren Platte stammte aus einem Grenzfall eines Unteragenten und ließ sich mit der Referenz nicht nachstellen.
- 01.12.: Der im ersten Lauf der sechs Stadtfälle gemessene Leerlauf von 4,4 ms je Schritt und alle Zeiten dieses Laufs waren durch einen Fehler im Test des Planers verfälscht (Schnappschuss nie abgeholt). Die Tabelle in Abschnitt 5 zeigt die Zeiten des zweiten Laufs.
- 03.12.: Die Vermutung des Planers, im Kugelfall entfernten die Kugeln den Hallenboden und die Stücke fielen durch das Loch, war falsch. Die Kugeln erreichen den Boden nicht; die Stücke fallen seitlich über die Kante der Platte (eigener Lauf am Abend des 03.12.). Der Verlust dort ist erlaubt und kein Fehler.
- 03.12.: Der Auftrag „Schuttschicht, Stufe 1" hat das Verfahren vorgeschrieben statt des Ergebnisses: ablegen am nächsten freien Platz, dann Sprung für Sprung rutschen, Zellen ohne Unterlage wieder als Paket fallen lassen. Genau diese Kette kostet 462 Einheiten je Zelle und rund zehn Wiederfälle je Zelle. Die Reihenfolge „tiefster Platz zuerst" in Regel 3 war zudem falsch (ergibt eine flache Schicht). Das Kriterium „Bildabstand" wurde ohne Vergleichswert von vorher gesetzt.
- 02.12.: Die Abnahmegrenze G1 im Auftrag „Harte Grenzen" (kein Schritt über 16,7 ms in allen Bauarten, auch seriell ohne SIMD und im Haufen mit 800 Körpern) war zu weit gefasst; sie mischte die eigene Arbeit des Kerns mit Überlast der Physik. Zudem fehlten im Auftrag Vorgaben gegen Stau und Verzögerung; die erste Fassung hat deshalb eine Grenze geliefert, die hält, aber die Welt träge macht.
- 02.12.: Die für die Bildspur geplante Abnahme „direktes Licht der Engine gegen das Referenzbild messen" war so nicht möglich. Die Lagune der Engine ist eine andere Szene als die des Referenzbilds (Gelände, Pflanzen, Sonne, Himmel, Wasser). Der Vergleich braucht die Referenzszene als eigenen Standort in der Engine.
- 11.12.: Der Verdacht des Planers zur halben Bildrate (die Anzeige lasse ein Bild aus, solange zwei abgeschickte Bilder nicht als fertig gemeldet sind) war falsch. Der lokale Agent hat gemessen: Das Fenster lag auf dem Bildschirm einer Fernsitzung mit 32 Hz, und die Anzeige hat kein Bild ausgelassen.
- 11.12.: Die Nacharbeit der Schuttschicht wurde am Alter schlafender Körper gemessen (Punkt M). Ein Körper, der ständig geweckt wird, hat immer ein kleines Schlafalter; dieses Maß sieht die Schleife aus Wecken und Verwerfen deshalb nicht. Der neue Auftrag misst vom letzten bewegten Schritt eines Körpers bis zu seiner Rückführung.
