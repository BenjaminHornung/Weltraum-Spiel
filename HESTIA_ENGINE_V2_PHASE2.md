# Hestia Engine V2 – Ergebnis Phase 1 und Konkretisierung Phase 2

Stand: 2026-11-28 · Ergänzt `docs/hestia/engine-v2/ExecPlan.md`
Zielablage: `docs/hestia/engine-v2/Phase-2.md`. Der ausführende Agent trägt die Entscheidungen unten zusätzlich ins Fortschrittsprotokoll des ExecPlans ein.

## 1. Ergebnis Phase 1

Alle Messungen auf dem Laptop (Intel Core Ultra 7 255H, RTX PRO 500, Arc Pro 140T). Auf dem Desktop (7950X3D, RX 7900 XTX) ist nichts gemessen.

| Test | Belegt | Offen |
|---|---|---|
| V1 Physik | Änderungen am Gelände sind mit der Voxel-Form 2- bis 14-mal billiger als mit Dreiecksnetzen (5.000 Zellen: 5–7 ms statt 12–13 ms; 3.200 Zellen in 120 Blöcken: 2,8 ms statt 39,7 ms). | Szenen ohne Haufen und ohne sich berührende Bruchstücke. |
| V3 Darstellung | WebGPU läuft im Browser auf beiden Grafikkarten unter Playwright. Eine Blockänderung ist nach 1 bis 2 Bildern eingereicht. Sichtbare Flächen als Meshes kosten 0,5 ms, voll verfolgt 5,9 ms. | Keine echte 3D-Blockstruktur, Licht unbeschleunigt. |
| V3b Licht | Auf echter Blockstruktur mit Überhang, Höhle und gedrehtem Körper: halbe Auflösung mit gezieltem Zurücksetzen 1,1 ms (RTX) und 4,6–5,6 ms (Arc); Speicher pro Voxelfläche 0,3–0,7 ms (RTX) und 1,5–4,0 ms (Arc). Nach einer Blockänderung ist das Licht im ersten Bild korrekt. | Szene nur 32 × 16 × 32 m. Viele bewegte Körper und 1 km Sichtweite nicht gemessen. |
| V2 Kern | 72 von 72 Referenzfällen stimmen. Derselbe Rust-Kern läuft nativ und als WASM im Worker unter Playwright; der Bau ist wiederholbar. Ein Einzelschnitt wird vollständig in einem Simulationsschritt verarbeitet (längster Schritt im Browser 5,4 ms). Nach einer Granate liegt die schlechteste Sekunde bei 3,1–3,3 ms pro Schritt. | Siehe die zwei Grenzen unten. |

### Zwei Grenzen aus V2

1. **Der Schritt, in dem die Bruchstücke entstehen, dauert im Browser 62 ms (Quaderverbund) bis 86 ms (Voxel-Form).** Rund 30 ms sind Kernarbeit (Änderung erzeugen 12 ms, Zusammenhang 9,5 ms, Bruchstücke bilden 2–5 ms, Übergabe 6 ms). 27 bis 52 ms braucht die Physik für den ersten Kontakt von 77 sich berührenden Körpern. Nativ ist der Schritt etwa halb so lang.
2. **200 gleichzeitig bewegte unregelmäßige Bruchstücke kosten im Mittel 11 bis 13 ms pro Schritt**, mit 52 bis 97 Schritten über 16,7 ms je Lauf. Das liegt über dem vorgeschlagenen Budget von 8 ms und im Mittel unter Echtzeit. Der Kern lief dabei ohne SIMD und auf einem Thread.

### Weitere Befunde

- Im Haufen verließen 20 bis 26 Körper die Mulde und fielen außerhalb ins Leere. Der Haufen war mit 4,4 m höher als die Wände mit 3 m. Ob einzelne Körper durch die Wand gingen, ist nicht entschieden.
- Bruchstücke als Voxel-Form oder Quaderverbund: kein klarer Sieger. Im Browser ist der Quaderverbund in beiden Szenen schneller, nativ im Haufen die Voxel-Form.
- Die aktive Physikdatei des heutigen Produkts lässt sich aus den Quellen im Repository nicht bytegleich nachbauen. Der Kern-Test baut Rapier 0.36.0 und Parry 0.31.1 aus den archivierten Quellen mit Lockfile.
- Speicher pro Voxelfläche erzeugt Schattenkanten in Voxelstufen. Halbe Auflösung erzeugt glatte Kanten.

## 2. Entscheidungen

Der Eigentümer hat am 27.11.2026 die Architektur freigegeben („die beste nehmen", Bedingung: läuft im Browser, mit Playwright testbar). Auf dieser Grundlage gilt ab Phase 2:

| Nr. | Entscheidung | Grund |
|---|---|---|
| D1 | Der Simulationskern wird in Rust gebaut, direkt mit Rapier verbunden, und läuft im Browser als WASM in einem eigenen Worker. | V2: Korrektheit, Wiederholbarkeit und Einzelschnitt in einem Schritt belegt. Die verfehlten Zeitgrenzen sind Aufgaben für Staffelung und Überlastregel, kein Gegenbeleg. |
| D2 | Gelände verwendet die Voxel-Form. Bruchstücke verwenden zunächst den Quaderverbund. | V1 und V2. Die Wahl für Bruchstücke wird nach dem Einschalten von SIMD einmal nachgemessen. |
| D3 | Sichtbare Flächen werden als Meshes dargestellt. | V3: 0,5 ms statt 5,9 ms bei gleicher Sichtbarkeit von Änderungen. |
| D4 | Sonnenschatten und Umgebungsverdeckung rechnen in halber Auflösung mit gezieltem Zurücksetzen (Verfahren 2b). Der Speicher pro Voxelfläche (Verfahren 3) dient als Stufe für schwache Grafikkarten und später als Träger für indirektes Licht. | V3b: 2b hängt an der Pixelzahl, verträgt bewegte Körper und bewegte Sonne ohne Sonderfall und liefert glatte Schattenkanten. |
| D5 | Festes Material bricht entlang eines vorgegebenen Bruchmusters je Stoff (Fugen aus einem Voronoi-Raster, aus einem Startwert wiederholbar erzeugt). Eine Änderung löst die Fugen in ihrer Schadenszone. | So entstehen aus massivem Material überhaupt Bruchstücke. In V2 erprobt. |
| D6 | Die Physik wird aus Quellen mit Lockfile gebaut. Dieser Bau ist künftig die Referenz. | Die heutige Physikdatei ist nicht nachbaubar. |
| D7 | Der alte Schnittpfad wird nicht weiterentwickelt. Er bleibt startbar, bis Phase 3 abgenommen ist. | Rollback-Regel im ExecPlan. |

### Budgets (ersetzen die Tabelle im ExecPlan)

| Größe | Wert |
|---|---|
| Simulationstakt | 60 Schritte pro Sekunde, fest |
| Lastklassen S und M | kein Simulationsschritt über 16,7 ms; schlechteste Sekunde im Mittel höchstens 8 ms |
| Überlast (mehr gleichzeitig bewegte Körper, als das Budget trägt) | Die Bildrate bleibt stabil. Die Simulation darf kurz langsamer als Echtzeit laufen. Untergrenze und Obergrenze der aktiven Körper werden in Paket 2.2 gemessen festgelegt. |
| Änderung sichtbar | höchstens 2 Bilder nach dem Simulationsschritt |
| Licht, Stufe Schatten | höchstens 4 ms Grafikkartenzeit auf der RTX PRO 500, höchstens 8 ms auf der Arc Pro 140T, bei 1920 × 1080 |
| Unabhängigkeit von der Bildrate | Schrittzeiten bei auf 20 Bilder pro Sekunde gedrosselter Darstellung weichen höchstens 10 % ab |

Alle Werte gelten für den Laptop. Sie werden nach einem Lauf auf dem Desktop ergänzt, nicht ersetzt.

## 3. Phase 2 in Paketen

Jedes Paket endet mit etwas, das im Browser läuft und von Playwright gemessen wird. Reihenfolge wie nummeriert. Höchstens zwei Agenten schreiben gleichzeitig, in getrennten Ordnern; Messläufe nie gleichzeitig.

### Ablageorte

| Was | Wo |
|---|---|
| Rust-Kern | `engine/hestia-core/` (neu, eigener Ordner auf oberster Ebene) |
| Browser-Anbindung, Worker, Darstellung | `apps/weltraum-browser/src/engine-v2/` |
| Tests | `apps/weltraum-browser/tests/engine-v2/` |
| Messdaten und Berichte | `docs/hestia/engine-v2/phase-2/<paket>/` |
| Adresse im Browser | `/?engineV2=<gelände>`, getrennt von der bisherigen Hestia-Ansicht |

Paket- und Lockdateien der Browser-Anwendung bleiben unverändert, solange es technisch geht. Wenn eine Änderung nötig wird: anhalten und berichten.

### Paket 2.1 – Durchstich „Sprengplatz"

Ziel: Das erste sichtbare Ergebnis. Ein Klick löst im Browser eine Granate aus, Bruchstücke fallen, alles läuft im neuen Kern.

1. Den Kern aus `spikes/engine-v2-v2-kern/` nach `engine/hestia-core/` überführen, mit klarer Schnittstelle: Welt anlegen, Änderungen einreichen, Schritt ausführen, Zustand lesen (Lage der Körper, Liste geänderter Blöcke).
2. Bau mit dokumentierten Befehlen. WASM einmal ohne und einmal mit SIMD bauen und beide messen.
3. Simulations-Worker mit festem Takt und eigener Uhr. Der Hauptthread reicht nur Eingaben weiter und holt den jeweils neuesten Zustand ab. Es gibt keinen Weg, auf dem die Darstellung die Simulation anhält.
4. Minimale Darstellung über WebGPU: Meshes je geändertem Block, Körper, Licht nach Verfahren 2b aus `spikes/engine-v2-v3b-licht/`.
5. Testgelände „Sprengplatz": 64 × 16 × 64 m, massives Material mit Bruchmuster, Kamera frei beweglich, Klick setzt eine Granate (Lastklasse M) an der getroffenen Stelle.
6. Playwright-Test: öffnet das Gelände, löst Einzelschnitt und Granate aus, liest Schrittzeiten und Bildzeiten.

Abnahme:

- Einzelschnitt und Granate laufen im Browser und sind sichtbar.
- Lastklasse S: kein Schritt über 16,7 ms.
- Lastklasse M: Messwerte berichtet. Die Grenze „kein Schritt über 16,7 ms" ist erst in Paket 2.2 fällig.
- Dieselben Läufe mit auf 20 Bilder pro Sekunde gedrosselter Darstellung; Abweichung der Schrittzeiten berichtet.
- Zeit vom Simulationsschritt bis zum eingereichten Bild berichtet.
- Vergleich WASM mit und ohne SIMD berichtet; danach einmalige Nachmessung Voxel-Form gegen Quaderverbund für Bruchstücke.

### Paket 2.2 – Gestaffelte Freigabe und Überlastregel

Ziel: Kein Schritt über 16,7 ms in den Lastklassen S und M, und ein definiertes Verhalten bei Überlast.

1. **Freigabewarteschlange.** Entfernte Zellen wirken sofort. Abgetrennte Teile bleiben zunächst Teil des Geländes und werden über die folgenden Schritte nach Zeitbudget als Körper freigegeben. Jede Zelle gehört zu jedem Zeitpunkt genau einem Besitzer, Gelände oder Körper.
2. Zusammenhangsprüfung und Erzeugen großer Änderungen dürfen sich über Schritte verteilen, wenn sie das Budget sprengen.
3. **Überlastregel.** Messen, wie viele gleichzeitig bewegte Körper das Budget trägt. Darüber: Simulation läuft kurz langsamer als Echtzeit, mit Untergrenze.
4. **Trümmerregeln.** Kleinteile unter einer Zellzahl werden reine Darstellungspartikel. Ruhende Körper schlafen. Lange ruhende Trümmer werden wieder Gelände. Obergrenze aktiver Körper.
5. Mulde mit Wänden deutlich über der Haufenhöhe, um die Frage „über die Wand oder durch die Wand" zu entscheiden.

Abnahme: Lastklasse M ohne Schritt über 16,7 ms im Browser. Haufen mit stabiler Bildrate und dokumentiertem Zeitlupenfaktor. Kein Körper verlässt die geschlossene Mulde.

### Paket 2.3 – Aufprallschäden und Einsturz

Ziel: Ein Bauwerk verliert seine Stützen, fällt, und beschädigt sich selbst und den Boden.

1. Stofftabelle als Daten: Dichte, Festigkeit, Größe des Bruchmusters.
2. Kontaktkräfte aus der Physik erzeugen Änderungen an Körper und Gelände, wenn sie die Festigkeit überschreiten.
3. Testgelände „Einsturz": eine einfache Halle mit rund 200.000 Zellen auf Boden (Lastklasse L).

Abnahme: Die Halle stürzt nach Entfernen der Stützen ein, Boden und Halle zeigen Schäden, Masse bleibt bis auf entfernte Kleinteile erhalten, Budgets nach der Überlastregel eingehalten.

### Paket 2.4 – Große Welt

Ziel: Der Kern trägt die Größenordnung der Zielbilder.

1. Speicher in Entfernungsstufen von 0,125 m bis 2 m und gröber, laufend nachgeladen.
2. Simulationsbereich um den Spieler; Größe gemessen festlegen.
3. Vorlagen für Pflanzen und Bäume mit eigenen Daten erst bei Beschädigung.
4. Speichern und Laden an Schrittgrenzen.

Abnahme: Ein 1 km großes Testgelände lädt, der Spieler bewegt sich hindurch, Änderungen bleiben nach Speichern und Laden erhalten, Speicherbedarf berichtet.

### Paket 2.5 – Abschluss Phase 2

Bericht über alle Pakete, Aktualisierung von ExecPlan und Entscheidungsindex. Der alte Schnittpfad bleibt bis zur Abnahme von Phase 3 startbar.

## 4. Offene Punkte

- Licht bei 1 km Sichtweite und bei vielen bewegten Körpern. Wird in Phase 3 mit Messung gebaut.
- Gewinn durch SIMD und durch mehrere Threads im Kern. Wird in Paket 2.1 und 2.2 gemessen.
- Verhalten auf Bildschirmen über 60 Hz. Bisher lief jeder Test mit 60 Hz.
- Messung auf dem Desktop.
- Körper, die die Mulde verlassen: Überlauf oder Durchtritt.
