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

Weitere Festlegungen:

- Freigabe der Bruchstücke nach Zeitbudget 6 ms pro Schritt, nahe am Zentrum zuerst; Ziel höchstens 0,3 s.
- Überlast: keine Zeit nachholen, Simulation läuft kurz langsamer, Untergrenze Faktor 0,5.
- Grenze wacher Körper im Sprengplatz 150; Notausgang nach höchstens 60 Schritten.
- Bei absichtlichem Bildratenlimit wird das letzte Bild je Monitortakt erneut gezeigt.
- Warteschlange der Darstellung bleibt bei zwei Bildern (ein Bild kostet bis 24 % Bildrate für 20 bis 40 ms Gewinn).
- Einzelne Schritte bis 25 ms gelten als zulässige Spitze.
- Der frühere Ausschluss „keine Statik" ist aufgehoben: Paket 2.3c baut zwei einfache Regeln (Aufprallbruch nach Energie, Standprüfung). Nachfolger soll die Lastweitergabe über einen groben Graphen aus dem Einsturzbericht sein.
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

Weitere offene Punkte:

- Bauwerke sind massive Klötze, kein hohles Haus. Auftrag 2.3c baut eines.
- Die Physikbibliothek stürzt beim Leeren eines internen Voxel-Teilblocks ab; der Kern baut betroffene Blöcke neu auf. Ein Test hält das fest.
- Entscheidung über mehrere Threads im Kern steht aus. Braucht eine Vorabversion von Rust und Serverkopfzeilen für die ganze Anwendung.

## 5. Darstellung: Befund zu Paket 3.0

Gegenüber Zielbild 12463 fehlen: Schatten außerhalb des 64-m-Kerns, Bewuchsdichte, unterschiedliche Stoffe, unregelmäßige Felsformen, feine Baumvorlagen, feiner Wassergrund mit Glanzlichtern, bewachsene Ferne. Im Vordergrund liegen dunkle Punkte auf dem Sand (Darstellungsfehler). Die RTX nutzt nur 3 von 8 ms. Ursache war ein Auftrag, der Zeitgrenzen abnahm und nicht das Bild.

Folgeauftrag 3.1 (Bildqualität Lagune) ist geschrieben: Schatten überall, zehnfacher Bewuchs, Stoffe, Formen, Bäume, Wasser, Ferne, in dieser Reihenfolge, mit drei Zwischenbildern für den Eigentümer.

## 6. Recherche (ChatGPT Pro) und Urteil des Planers

| Ergebnis | Urteil | Übernehmen | Nicht übernehmen |
|---|---|---|---|
| Unabhängiges Gutachten | sehr gut | Befunde 1–5 als Pflichtarbeit vor der großen Welt | Speicherzahlen sind Rechnungen |
| Einsturz und Aufprallbruch | gut | Lastweitergabe über groben Graphen; gemeinsames Energiekonto je Aufprall | Kostenangaben sind Annahmen |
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

Widersprüche zwischen Recherchen:

- Feiner Bereich 16 m (Speicherformat) gegen 64 m (Fernsicht). Es gilt 64 m.
- Mengeneinheit je Zelle: 255 (Schutt) gegen 65.536 (Wasser). Vor Phase 4 vereinheitlichen; der Planer empfiehlt die feinere.

Laufende Folgeaufträge an ChatGPT: Gegenprüfung nach jedem Paket mit dem WASM, Gelände passend zu den Bildern, Pflanzen als Voxeldateien, Standprüfung als Rechenprobe, einheitliches Speicherbudget. Dazu Bildvorlagen für Wetter, Zerstörung, Pflanzen, Testhaus und Wasser.

## 7. Was läuft und was als Nächstes kommt

Läuft: Paket 2.3c (Kern: Wiederholbarkeit, Aufprallbruch nach Energie, Standprüfung, hohles Haus, Partikelregel zurück).

Reihenfolge danach:

1. Ergebnis 2.3c prüfen, auch mit der ChatGPT-Gegenprüfung.
2. Paket „Korrektheit unter Dauerlast": Gutachten-Befunde 1, 3, 4, 5 und 8.
3. Paket 3.1 Bildqualität Lagune (parallel möglich, anderer Schreibbereich).
4. Paket 2.4 Große Welt, mit Ladezuständen, mitwandernden Entfernungsstufen und Speicherformat aus der Recherche.
5. Versuch mit mehreren Threads.
6. Schutt als liegenbleibendes Material, dann Wasser (Phase 4), Wetter und Bäume (Phase 5), Lichtstufen (Phase 6), Hochskalierung und nativer Bau (Phase 7).

## 8. Arbeitsregeln, die sich bewährt haben

- Jeder Auftrag nennt Basis, Schreibbereich, Abnahme und endet mit „Danach anhalten".
- Messläufe nie gleichzeitig, bei Netzbetrieb, mit erfasster Hintergrundlast, Fehlversuche bleiben in den Daten.
- Bewertet wird die schlechteste Sekunde und der längste Schritt, nicht ein Perzentil über den ganzen Lauf.
- Darstellung wird in Millisekunden Grafikkartenzeit bewertet, nicht in Bildern pro Sekunde.
- Bildqualität braucht eigene, sichtbare Abnahmepunkte und Zwischenbilder für den Eigentümer.
- Ergebnisse kommen als ZIP unter 30 MB mit Bericht, Rohdaten und Bildern.
- Rechercheergebnisse gelten erst nach Prüfung gegen Code oder Messung.

## 9. Korrekturen an früheren Aussagen des Planers

- Die Worker-Antwort im alten Pfad hing nicht an Bildgrenzen.
- „Budget reißt ab rund 270 Körpern" war zu optimistisch (siehe Abschnitt 3).
- „Sichtbar nach höchstens zwei Bildern" ist nicht durchgehend belegt.
- Die Lastklasse L als „200 Würfel auf 0,5 m hohen Stützen" war keine einstürzende Halle.
- Die erste Standprüfung (Schwerpunkt über Aufstandsfläche) ist zu einfach, weil ein am Boden hängendes Teil das Gelände einschließt.
- Der Auftrag zu Paket 3.0 hat das Bild nicht abgenommen.
