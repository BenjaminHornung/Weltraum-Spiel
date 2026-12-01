# Hestia Engine V2 · Physikspitzen im Browser begrenzen (Analyse Fable)

Stand: 2026-11-30 · nur gelesen, keine Builds, keine Läufe · Worktree `feature/hestia-engine-v2-phase-2-3c`, Stand `7f4ac819` plus Nacharbeit Collider-Vorbereitung (`native-02/BERICHT.md`, Browserläufe `23c-collider-*` und `23c-collider-repeat-*`)

## Kurzantwort

**Eine harte Grenze für die Wandzeit eines Physikschritts gibt es im Browser nicht, wohl aber eine für die Arbeit je Schritt — und die aktuellen Browserdaten zeigen, wo die reproduzierbaren >25-ms-Spitzen wirklich entstehen.** Im neuesten Zehn-Kugel-Doppellauf (RTX und Arc, 4.127 zustandsgleiche Schritte) laufen **83 wache Körper** im laufenden Betrieb mit **6,1–9,3 ms** Physikzeit (max. 13,6 ms). Alle **acht reproduzierbaren Schritte über 25 ms** (`min(RTX, Arc) = 26,2–35,1 ms`, davon `20,6–30,4 ms` Physik) treten bei nur **27–42 wachen Körpern** auf — und **jeder einzelne davon fügt fünf neue Körper gleichzeitig ein** (`LOW_LOAD_RELEASE_BODIES_PER_STEP = 5`). Kein einziger Schritt mit 0 bis 4 neuen Körpern liegt in beiden Läufen über 25 ms (`max min = 21,8 ms`). Bei den Bauwerken liegt nur der atomare 25-Fragmente-Aufprallbruch der Halle an der Grenze (`min = 25,0 ms`, `23,0 ms` Physik); Haus, Turm und Platte bleiben reproduzierbar bei ≤ 19,0 ms.

Daraus folgt eine Reihenfolge in drei Stufen:

1. **Messen, was in der Physikzeit steckt, und Einfüge-Batches + Lastprognose an den echten Kosten eichen (2.3c).** Rapiers eingebaute Zeitzähler (`profiler` mit `web-time`, auch in WASM nutzbar) sind in der Kopie vorhanden, aber aus. Sofort sichtbar ist bereits der größte Hebel: `ReleasePhysicsLoad` unterschätzt die Erstkontaktkosten frisch eingefügter Körper (`pred = 9.099–10.740` gegenüber Limit `17.000`, obwohl 5 neue Körper ~16–20 ms zusätzliche Rapier-Zeit auslösen) und das Ersetzen der Geländeblock-Collider (`ColliderChanges::SHAPE`) invalidiert das Contact-Recycling aller anderen wachen Körper an demselben Block.
2. **Die zwei Kostentreiber angehen, die aus der Voxel-Form folgen (2.3c als Versuch, sonst 2.4).** Erstens erzwingt eine volle Kontaktberechnung eines Voxelpaars den vollständigen Neuaufbau des Lösergraphen (`OUTCOME_FULL_COMPOSITE`). Zweitens wächst `contact_manifolds_voxels_voxels` mit der Zahl der Ecken und Kanten — und frisch getrennte Voronoi-Bruchflächen liegen vollflächig als gezackte Treppen aneinander.
3. **Reserve durch Zeitstaffelung im Simulationsbereich und mehrere Threads (2.4 oder später).** Der Löser dieser Rapier-Fassung ist laut Quelltext über Kontaktfärbung, sortierte Übergänge und Work-Stealing (`StageSync`) gezielt für deterministische Parallelität gebaut.

Zwei Dinge muss der Eigentümer entscheiden, weil sie Regeln berühren: was oberhalb der Lastgrenze geschieht (nur Zeitlupe als erklärter Überlastzustand oder zusätzlich Lastabwurf über Partikel) und ob Fugen auf einem Zweierraster liegen dürfen.

## 0. Grundlage

| Was | Stand |
|---|---|
| Kern | `engine/hestia-core/src/physics.rs` (Stand `7f4ac819` + Collider-Nacharbeit), Funktionen `step_physics`, `physics_substeps`, `ReleasePhysicsLoad`, `install_terrain_colliders`, `apply_prepared_impact` |
| Physik | `engine/hestia-core/vendor/rapier-r03` und `vendor/parry3d` (Rapier 0.36.0, Parry 0.31.1, ein Hestia-Patch für gezieltes Wecken laut `PATCHES.md`) |
| Zahlen | `2.3c/kern/STATUS.md`, `2.3c/native-02/BERICHT.md`, Browser-Rohdaten `23c-collider-repeat-rtx`/`arc` und `23c-collider-rtx`/`arc`, sowie `vorberechnung-fable/BERICHT.md` |
| Nicht vorhanden | Eine Aufteilung der Physikzeit in Grobphase, Kontaktberechnung, Inseln, Graphpflege und Löser. Alle Einzelanteile innerhalb von `physicsMs` sind deshalb Schätzungen. |

Kennzeichnung: **[belegt]** = aus Quelltext, Status oder Rohdaten direkt ablesbar. **[vermutet]** = plausibel, nicht gemessen.

## 1. Was die Spitze heute ausmacht

- **Reproduzierbare Spitzen im Browser sind heute Einfüge-Spitzen, nicht Dauerlast [belegt].** In den aktuellen Browserläufen `23c-collider-repeat-rtx` und `-arc` (4.127 gemeinsame, zustandsgleiche Schritte):
  - **0 bis 4 neue Körper** (4.061 Schritte): **0** reproduzierbare Schritte > 25 ms (`max min(RTX, Arc) = 21,8 ms`, `max minPhys = 19,8 ms`). Selbst bei **83 wachen Körpern** und **2.756 Kontaktpunkten** (Schritte 1.064–1.073, `newBodies = 0`) dauert die Physik nur **6,1–9,3 ms** (max. 13,6 ms).
  - **5 neue Körper** (66 Schritte): **alle 8 reproduzierbaren Schritte > 25 ms** (`minTot = 26,2–35,1 ms`, `minPhys = 20,6–30,4 ms`, `pred = 9.099–10.740`). Direkt daneben brauchen dieselben ~42 bewegten Körper zwei Schritte später ohne Einfügen nur **8,8–12,7 ms** (`newBodies = 0`, Schritte 314–318) statt **28,1–28,8 ms** (`newBodies = 5`, Schritte 311–312). Das Einfügen von fünf frisch gelösten Körpern addiert also **~16–20 ms reine Rapier-Zeit** (~3–4 ms je Körper).
  - **Bauwerke (`23c-collider-rtx`/`arc`)**: **0** Schritte > 25 ms in beiden Läufen. Einziger Grenzfall ist der atomare 25-Fragmente-Aufprallbruch der **Halle** in Schritt 157 (`minTot = 25,0 ms`, `rTot = 33,8 ms`, `minPhys = 23,0 ms`, `newBodies = 25`). **Haus** bleibt reproduzierbar bei ≤ 19,0 ms (4–5 Teilschritte bei ~86–94 wachen Körpern), **Turm** bei ≤ 7,1 ms, **Platte** bei ≤ 6,5 ms.
- **Hintergrundlast verzerrt Einzelmessungen massiv [belegt].** Im Kernstatus brauchten zwei aufeinanderfolgende Schritte mit fast gleichen Zählern (101/102 Körper, 458/463 Paare) bei 89 % Last 217,7 ms vs. 20,3 ms; auch im aktuellen Zehn-Kugel-Browserlauf liefen fremde Browser mit (Einzelspitze 75,8 ms RTX vs. 35,1 ms reproduzierbares Minimum).
- **Warum Einfügen so teuer ist [belegt aus Quelltext].** (a) Jeder neue Körper startet mit Abstand 0 bündig im Krater an gezackten Voronoi-Fugen, ohne `VoxelsShapeContactManifoldsWorkspace`. (b) `install_terrain_colliders` ruft `set_shape` auf (`ColliderChanges::SHAPE`); laut `pair_update.rs:120–125` sperrt `SHAPE` das Contact-Recycling für **alle** bestehenden Kontaktpaare an diesem 16³-Block, erzwingt also volle Voxel-Voxel-Kontaktberechnung auch für bereits wache Nachbarkörper. (c) Jede volle Voxel-Paar-Berechnung erzwingt einen Neuaufbau des Lösergraphen (`OUTCOME_FULL_COMPOSITE`).
- **Teilschritte gelten nur in Bauwerksszenen [belegt].** `physics_substeps` gibt im Sprengplatz immer 1 zurück. Seit `80eadc08` prüft `step_physics` nach jedem Teilschritt erneut, ob noch ein Hindernis im Restweg liegt (Haus spart 130–358 Durchläufe, hat aber bei Aufschlag noch 4–5 Teilschritte).
- **Ziel und Gegenziel [belegt].** M ist seit `7f4ac819` in **18 Schritten** frei (Einzelkugel in 15, Haus erster Körper in 8). Genau die dafür nötige höhere Freigaberate (`LOW_LOAD_RELEASE_BODIES_PER_STEP = 5`) erzeugt bei zehn Kugeln die 8 reproduzierbaren Spitzen über 25 ms. Freigabedauer und Einfügespitze ziehen direkt gegeneinander.

## 2. Was die Rapier-Kopie hergibt [belegt aus dem Quelltext]

| Befund | Stelle | Bedeutung |
|---|---|---|
| Zeitzähler je Phase sind eingebaut (nutzen `web-time`, also auch in WASM lauffähig): Grobphase, Kontaktberechnung, Inselbau, Pflege des Lösergraphen, Löser, CCD; dazu Zahl der Kontaktpunkte und Zwangsbedingungen | `src/counters/`, `timer.rs`, Schalter `profiler` in `crates/rapier3d/Cargo.toml` | Die fehlende Aufteilung der Physikzeit ist ein Schalter und ein paar Berichtsfelder entfernt — auch im Browser. |
| Eine volle Kontaktberechnung für ein Voxelpaar erzwingt den vollständigen Neuaufbau des Lösergraphen | `narrow_phase/pair_update.rs` (`OUTCOME_FULL_COMPOSITE`), `narrow_phase/contacts.rs` (`force_full_rebuild`) | Für einfache Formen pflegt Rapier den Graphen schrittweise. Für Voxel nicht. Solange sich irgendein Körper bewegt, wird der Graph über alle wachen Kontakte in jedem Schritt neu gebaut. |
| Kontakte werden wiederverwendet, solange sich ein Paar kaum bewegt hat — außer bei `ColliderChanges::SHAPE` | `pair_update.rs:115–174`, `contact_recycling`, Schwelle 0,05 | Ruhige Paare kosten im Normalbetrieb keine Kontaktberechnung mehr. **Aber:** Sobald `install_terrain_colliders` per `set_shape` einen Geländeblock ersetzt, verlieren alle anliegenden wachen Körper für diesen Schritt das Recycling. |
| Voxel gegen Voxel prüft nur Ecken- und Kantenvoxel, läuft aber über alle Voxel im Überlappungsbereich und führt je Paar eine Hashtabelle | `parry3d/src/query/contact_manifolds/contact_manifolds_voxels_voxels.rs` | Die Kosten wachsen mit der Zackigkeit der Oberfläche. Ebene Flächen sind fast frei, Treppen sind teuer. |
| Zusätzliche Löser-Teilschritte je zusammenhängender Kontaktgruppe | `RigidBody::set_additional_solver_iterations`, `island_manager/substep_groups.rs` | Mehr Genauigkeit nur für eine Gruppe ist möglich. Die Kontaktberechnung wird dabei nicht wiederholt. |
| CCD für Voxelformen ist vorhanden | `parry3d/src/query/shape_cast/shape_cast_voxels_shape.rs`, `nonlinear_shape_cast_voxels_shape.rs` | Gezielte CCD für einzelne schnelle Körper ist technisch möglich; der Haufen nutzt sie schon. |
| Der Löser färbt Kontakte und löst gleichfarbige parallel; „Ergebnis hängt nur von der Färbung ab" | `dynamics/solver/staged_island_solver/mod.rs` | Parallelität auch innerhalb einer großen Insel, mit zugesagter Wiederholbarkeit. |
| Übergänge werden sortiert angewandt, „gleich zwischen serieller und paralleler Fassung" | `pair_update.rs`, `contacts.rs` | Stützt dieselbe Zusage für die Kontaktberechnung. |
| Eine Insel schläft nur, wenn alle Mitglieder schlafbereit sind | `island_manager/persistent.rs` (`finish_sleep_scan`) | Ein rollender Körper hält den ganzen Haufen wach. |
| `RigidBody::sleep()` setzt die Geschwindigkeit auf null | `dynamics/rigid_body.rs` | Schlaf per Befehl ist die verbotene Abkürzung. Zulässig bleibt nur Rapiers eigene Schlafentscheidung. |
| Der Kern wiederholt bei Teilschritten den ganzen Rapier-Durchlauf für alle Körper | `physics.rs` (`step_physics`) | Ein schneller Körper vor einem Hindernis verteuert den Schritt für alle. |
| Kein Abschnitt `[profile.release]`, kein Nachoptimieren der WASM-Datei | `engine/hestia-core/Cargo.toml`, `build.ps1` | Der Bau nutzt die Voreinstellungen von Cargo. |

## 3. Optionen

### Übersicht

| Nr. | Option | Wirkung auf die 25-ms-Spitze | Aufwand | Risiko | Wiederholbarkeit | Paket |
|---|---|---|---|---|---|---|
| P0 | Physikzeit je Phase messen, Arbeitsmaß danach eichen | keine direkte; Voraussetzung für alles Weitere | klein | gering | unberührt | 2.3c |
| P1 | Entwurfsziel halbe Grenze, Abnahme auf ruhigem Rechner | macht die Grenze erst prüfbar | klein | gering | unberührt | 2.3c |
| P2 | Bau und Speicher: Optimierung über das ganze Programm, Speicher vorab anfordern | 5–20 % auf alles, einzelne Ausreißer weniger **[vermutet]** | klein | gering | Ergebnis soll gleich bleiben, per Hash prüfen | 2.3c |
| P3 | Teilschritte nur für die betroffene Kontaktgruppe, oder gezielte CCD | hoch in Bauwerksszenen, null im Sprengplatz | mittel | mittel (Durchdringen) | fest nach Regel | 2.3c |
| P4 | Zulassung nach geeichter Arbeit; Einfügen aus teuren Schritten heraushalten | hoch für Einfügespitzen | klein bis mittel (läuft) | gering | fest nach Regel | 2.3c |
| P5 | Fugen auf Zweierraster | mittel bis hoch für bewegte Paare **[vermutet]** | klein | Optik ändert sich | fest; neue Hashes | 2.3c als Versuch, Entscheidung |
| P6 | Lastabwurf: wache Kleinkörper zu Partikeln, wenn die Grenze reißt | einzige harte Bremse nach oben | mittel | sichtbar; Stützverlust | fest nach Regel | Entscheidung; 2.3c oder 2.4 |
| P7 | Lösergraph für Voxelpaare schrittweise pflegen (Patch in der Kopie) | unbekannt, möglicherweise hoch bei vielen ruhigen wachen Kontakten | groß | hoch (Kern von Rapier) | muss neu nachgewiesen werden | 2.4, nur nach P0 |
| P8 | Schlaf innerhalb einer Insel (Ruheschicht) | hoch auf die Zahl wacher Körper | groß | hoch; berührt AGENTS.md | fest, aber anderes Verhalten | später, Entscheidung |
| P9 | Zeitstaffelung nach Abstand im Simulationsbereich | hoch für ferne Trümmer | mittel bis groß | mittel | fest, wenn Spielerposition Eingabe ist | 2.4 |
| P10 | Mehrere Threads | Faktor 2–3 bei freien Kernen **[vermutet]** | groß | mittel | laut Quelltext gleich; nachzuweisen | 2.4 oder später |
| P11 | Gröbere Kollisionsvoxel für kleine oder ferne Körper | mittel bis hoch | mittel | sichtbar (Spalte, Überlappung) | fest | 2.4, Entscheidung zu D2 |
| P12 | Rapier-Parameter (Iterationen, Vorhersage, Inselteilung) | gering | klein | mittel | fest; neue Hashes | nicht empfohlen |
| P13 | Überlast als erklärter Zustand | senkt keine Arbeit; ändert, was als Verstoß zählt | klein | gering | unberührt | Entscheidung |
| P14 | Mehrere Physikwelten in eigenen Workern | hoch bei getrennten Schauplätzen, null bei einer Insel | sehr groß | hoch | fest, aber anderes Ergebnis | später |

### P0 · Physikzeit je Phase messen

Rapier misst Grobphase, Kontaktberechnung, Inselbau, Graphpflege, Löser und CCD selbst. Die Zähler sind hinter dem Schalter `profiler` und werden mit `counters.enable()` aktiv. Der Kern müsste den Schalter in `Cargo.toml` setzen und die Werte in den Schrittbericht übernehmen.

Dazu drei Zähler, die nichts kosten und wiederholbar sind: voll berechnete Paare, wiederverwendete Paare, Schritte mit vollständigem Neuaufbau des Lösergraphen. Rapier unterscheidet diese Fälle bereits intern (`OUTCOME_*`).

Der Kernstatus stellt selbst fest, dass sich die Spitzen aus den heutigen Zählern nicht erklären lassen. Von dieser Aufteilung hängt ab, ob P5, P7 oder P12 überhaupt die richtige Stelle treffen:

- Dominiert die Kontaktberechnung, wirken P5 und P11.
- Dominiert die Graphpflege, wirkt P7.
- Dominiert der Löser, wirken weniger Kontaktpunkte und P10.

Die Zeitzähler rufen die Uhr auf und gehören deshalb nur in Diagnosebauten. Sie ändern kein Ergebnis.

### P1 · Entwurfsziel halbe Grenze

In der Serie `paket-23c-02` dauerte dieselbe Rechnung bei 29–82 % Hintergrundlast 1,3- bis 1,7-mal so lang wie bei 9–13 %; Einzelschritte bei über 85 % Last das Drei- bis Zehnfache. Der Rechner hat Leistungs- und Sparkerne; auf welchem der Worker läuft, bestimmt die Seite nicht.

Vorschlag: Die Lastgrenze so legen, dass der teuerste zugelassene Schritt auf ruhigem Rechner höchstens 12 ms Physik braucht. Die Abnahme „kein Schritt über 25 ms" gilt für Läufe unter einer festen Lastschwelle (der Kernstatus nennt 15 %). Läufe darüber sind Diagnose.

Das ist keine Technik, sondern die Voraussetzung dafür, dass die Grenze entscheidbar ist.

### P2 · Bau und Speicher

- **Bau.** `Cargo.toml` hat keinen Abschnitt `[profile.release]`. Optimierung über das ganze Programm (`lto = "fat"`, `codegen-units = 1`) ist für Rapier üblich, weil viele kleine Funktionen über Crate-Grenzen aufgerufen werden. Ein Nachoptimieren der WASM-Datei mit `wasm-opt` wäre ein neues Werkzeug im Bau und nur sinnvoll, wenn es unter `Utils` verfügbar ist.
- **Speicher.** Wächst der WASM-Speicher mitten im Schritt, kostet das einzelne Millisekunden **[vermutet]**. Beim Einfügen neuer Körper legt Parry je Voxelpaar Arbeitsdaten an; der Quelltext merkt selbst an, dass die Liste der Kontaktflächen in jedem Schritt neu angelegt wird. Beim Start einmal einen großen Block anfordern und freigeben verhindert Wachstum im Betrieb.

Wirkung 5–20 % auf alle Phasen **[vermutet]**. WASM rechnet Gleitkomma streng nach Norm, und Rust ordnet Rechnungen nicht um; die Zustands-Hashes sollten gleich bleiben. Das ist per Hashvergleich zu prüfen. Kleiner Aufwand, deshalb vor allem anderen.

### P3 · Teilschritte nur für die betroffene Gruppe

Heute: Braucht ein schneller Körper vor einem Hindernis n Teilschritte, läuft der ganze Rapier-Durchlauf n-mal für alle wachen Körper. Die längsten Hausschritte im Kernstatus hatten zwei und fünf Teilschritte (61 ms nativ, 34 ms SIMD).

Zwei Wege, das auf den betroffenen Körper zu begrenzen:

- **Gezielte CCD.** `ccd_enabled` nur für Körper setzen, deren Weg im Schritt eine halbe Zelle übersteigt und deren überstrichene Hülle etwas trifft (diese Prüfung hat der Kern schon). Rapier begrenzt dann die Bewegung dieses Körpers auf den Auftreffzeitpunkt. Alle anderen rechnen einmal.
- **Löser-Teilschritte je Gruppe.** `set_additional_solver_iterations` für den schnellen Körper. Nur seine Kontaktgruppe löst feiner. Das wiederholt die Kontaktberechnung nicht und verhindert Durchdringen allein nicht; es ergänzt CCD, ersetzt sie nicht.

Wirkung: In Bauwerksszenen sinkt die Physik eines Schritts mit n Teilschritten für alle unbeteiligten Körper auf ein n-tel. Im Sprengplatz null, dort gibt es keine Teilschritte.

Risiko: Die Turmspitze durchschlug mit einem Schritt den 0,25 m dicken Boden; daran hängt die heutige Lösung. CCD für einen Voxelkörper mit 50.000 Zellen kann selbst teuer sein. Prüfstein bleibt die Eindringgrenze von 0,25 m in Halle, Turm, Haus und Platte. Die Regel ist fest und hängt nur vom Zustand ab.

### P4 · Zulassung nach geeichter Arbeit (und Aufprallbruch-Staffelung)

Die Lastprognose bei der Freigabe gibt es seit V5 (`ReleasePhysicsLoad::with_new_body` in `physics.rs:421–441`: Stützstellen für die Grundlast, vier Einheiten je aktivem Kontaktpunkt, fünf je potenzieller Kontaktfläche neuer Körper, Limit `17.000`, `LOW_LOAD_RELEASE_BODIES_PER_STEP = 5`).

Die aktuellen Browserdaten (`23c-collider-repeat-rtx`/`arc` und `23c-collider-rtx`/`arc`) zeigen präzise, wo sie noch zu kurz greift:

- **Erstkontaktkosten deutlich höher gewichten und an P0 eichen.** In allen 8 reproduzierbaren >25-ms-Schritten der zehn Kugeln lag `releasePredictedPhysicsUnits` bei nur `9.099–10.740` (weit unter `17.000`), obwohl fünf neue Körper bei 27–42 wachen Körpern ~16–20 ms zusätzliche Rapier-Zeit auslösten. Mit höchstens 2–3 neuen Körpern ab ~20 wachen Körpern (oder stärkerem Gewicht auf neue Körper + betroffene Geländeblöcke) wäre in beiden Browserläufen kein einziger Schritt reproduzierbar über 25 ms geblieben.
- **Geländeblock-Wechsel als Kostentreiber berücksichtigen.** Das Ersetzen eines Geländeblock-Colliders per `set_shape` hebt das Contact-Recycling aller anderen wachen Körper an diesem Block für diesen Schritt auf. Je mehr wache Körper denselben Block berühren, desto teurer wird das Freigeben aus genau diesem Block.
- **Atomare Aufprallbrüche (Halle Schritt 157: `newBodies = 25`, `minPhys = 23,0 ms`).** `apply_prepared_impact` (`physics.rs:2056–2076`) fügt alle Stücke eines gebrochenen Großkörpers auf einmal ein. Bei 25 Stücken kratzt das bereits an 25 ms. Hier gilt derselbe Hebel: grobe Erstteilung in weniger Stücke (z. B. 12–16 statt 25) oder zweistufiges Weiterbrechen beim nächsten Aufprall.
- **Das Gegenziel offen entscheiden.** M erreicht die 18 Schritte mit `LOW_LOAD_RELEASE_BODIES_PER_STEP = 5` (bei 0–51 Körpern in einer einzelnen Welle, ohne Vorlast). Bei zehn Kugeln laufen dagegen Wellen in bestehende wache Körper hinein. Eine lastabhängige Obergrenze je Schritt (z. B. 5 neue Körper nur bei ≤ 15 wachen Körpern, 3 bei 16–30, 1–2 darüber) könnte **beides** zugleich einhalten: M in 18 Schritten (weil M kalt startet) und zehn Kugeln unter 25 ms **[vermutet]**.

### P5 · Fugen auf Zweierraster

Die Kontaktberechnung für Voxel prüft Ecken- und Kantenvoxel. Eine schräge Bruchfläche im 0,125-m-Raster ist eine Treppe, in der jede Stufe eine Kante ist. Liegen die Fugen auf einem Raster von zwei Zellen, hat dieselbe Fläche halb so viele Stufen, und Parry fasst die ebenen Stücke dazwischen zusammen.

Umsetzung: Die Region einer Zelle aus den halbierten Zellkoordinaten bestimmen (`Voronoi::region`, `material_region` in `sprengplatz.rs`). Die Zellen selbst bleiben 0,125 m groß, jede Zelle gehört weiter genau einem Besitzer, die Bruchstücke bleiben Voxelformen. D2 und D5 sind dem Wortlaut nach nicht berührt: Das Muster bleibt ein Voronoi-Raster aus einem Startwert.

Wirkung **[vermutet]**: deutlich weniger Paarprüfungen für bewegte und neu eingefügte Körper, damit vor allem auf die Einfügespitze. Ob das die Spitze trägt, zeigt P0 (Anteil der Kontaktberechnung).

Risiko: Das Bruchbild wird gröber gestuft. Das ist sichtbar und Sache des Eigentümers. Alle Hashes ändern sich; innerhalb eines Builds bleibt es wiederholbar. Der Versuch ist klein und lässt sich mit einem Schalter in der Stofftabelle gegen den heutigen Stand messen.

### P6 · Lastabwurf über Partikel

Die Zulassung begrenzt neue Körper. Sie begrenzt nicht, wie viele Schläfer eine Explosion oder ein nachrutschender Haufen weckt. Ohne ein Ventil nach oben ist die Arbeit je Schritt nicht hart begrenzt, nur wahrscheinlich.

Vorschlag: Übersteigt die geeichte Arbeit die Grenze über mehrere Schritte, werden die kleinsten wachen Körper zu Partikeln, die nichts stützen und am weitesten vom letzten Eingriff entfernt sind. Die Massenbilanz bleibt exakt (Partikelbestand). Die Auswahl hängt nur vom Zustand ab.

Regeln: Die Festlegung vom 30.11. lautet „Partikel nur für Teile unter 8 Zellen und als Notausgang bei erreichter Grenze wacher Körper". Heute greift der Notausgang nur für wartende Teile. Ihn auf bereits wache Kleinkörper auszudehnen ist eine Auslegung, die der Eigentümer bestätigen muss. Spielraum ist da: Bei den zehn Kugeln werden 0,94 % der Bruchstückzellen zu Partikeln, erlaubt sind 10 %.

Risiko: Ein Körper verschwindet sichtbar. Wird ein stützender Körper gewählt, rutscht der Haufen nach und weckt mehr, als entlastet wurde; deshalb die Bedingung „stützt nichts".

### P7 · Lösergraph für Voxelpaare schrittweise pflegen

Rapier hält für den Löser einen Graphen aller Kontakte samt Färbung vor und ändert ihn sonst nur dort, wo sich ein Paar geändert hat. Bei Voxelpaaren sind die Kontaktflächen nach einer vollen Berechnung nicht stabil nummeriert; deshalb wird der Graph dann ganz neu gebaut. Bei 3.336 Kontaktpunkten und mindestens einem bewegten Körper geschieht das in jedem Schritt.

Wie teuer das ist, ist unbekannt. P0 zeigt es (Zähler für die Graphpflege). Ist es ein großer Anteil, erklärt das, warum viele ruhige, aber wache Körper teuer sind, obwohl ihre Kontakte wiederverwendet werden.

Abhilfe wäre ein Patch in der eigenen Kopie: stabile Nummern für die Kontaktflächen eines Voxelpaars, damit die schrittweise Pflege greift. Das ist ein Eingriff in den Kern von Rapier, weit größer als der Weckpatch. D6 lässt dokumentierte Patches in der Kopie zu; die Wiederholbarkeit und alle Abnahmen müssten neu nachgewiesen werden. Nur nach P0 und nicht in 2.3c.

### P8 · Schlaf innerhalb einer Insel

Anteilig 83 % der Physikzeit bei den zehn Kugeln entfielen auf Körper, die fast ruhen, aber wach sind (Messbasis). Sie bleiben wach, weil eine Insel nur als Ganzes schläft. Der Kern hat die Wartezeit schon auf 125 ms gesenkt.

Der nächste Schritt wäre, dass die untersten, vollständig gestützten Körper eines Haufens schlafen dürfen, während oben noch etwas rollt, und erst geweckt werden, wenn sich ihre Kontaktkraft merklich ändert. Das ist ein Umbau von Rapiers Schlaf- und Weckregeln.

Bewertung: Die Wirkung auf die Zahl wacher Körper wäre groß. Das Risiko auch: Wird zu spät geweckt, hängen Trümmer in der Luft. Und es berührt AGENTS.md. Ein Körper, der nach unserer Regel statt nach Rapiers Regel einschläft, bekommt die Geschwindigkeit null gesetzt. Ob das eine zulässige Schlafregel oder die verbotene Abkürzung ist, muss der Eigentümer entscheiden. Der verworfene Versuch mit geringerer Löserauflösung für ruhige Gruppen mahnt zur Vorsicht: Er hielt Körper länger wach und machte es teurer. Nicht vor 2.4.

### P9 · Zeitstaffelung nach Abstand

Innerhalb einer Rapier-Welt lassen sich Inseln nicht verschieden oft rechnen. Dafür bräuchte es einen Patch, der eine Insel in einem Schritt auslässt und ihre Geschwindigkeiten behält.

- **Ruhige Inseln seltener rechnen** bringt wenig. Voll ruhige Inseln schlafen inzwischen nach rund acht Schritten ein; in der Messbasis lagen 2 % der Physikzeit in Schritten ohne bewegten Körper. Gemischte Inseln lassen sich nicht auslassen.
- **Ferne Inseln seltener rechnen** setzt voraus, dass „fern" Teil der Simulation ist. Die Kamera ist Darstellung. Mit dem Simulationsbereich um den Spieler aus Paket 2.4 wird die Spielerposition eine Eingabe je Schritt, und dann ist eine Staffelung in Ringen der natürliche Entwurf: innen voller Takt, außen halber Takt, dahinter statisch (das steht schon als Grundsatz 6 im ExecPlan).

Eine Insel im halben Takt läuft in halber Geschwindigkeit; das ist dieselbe Zeitlupe, die die Überlastregel schon erlaubt, nur örtlich. Trifft ein Körper aus dem vollen Takt auf sie, muss sie nach fester Regel in den vollen Takt wechseln. Keine Pose und keine Geschwindigkeit wird gesetzt. Gehört nach 2.4.

Einen Schritt über zwei Takte zu verteilen bringt dagegen nichts: Die neuen Posen kommen genauso spät.

### P10 · Mehrere Threads

Die Kopie enthält durchgehend parallele Pfade: Kontaktberechnung je Paar, Graphpflege, Löser mit gefärbten Kontakten auch innerhalb einer Insel. Der Quelltext sagt zu, dass das Ergebnis nur von der Färbung abhängt und Übergänge sortiert angewandt werden. Das wäre mehr, als Rapier sonst bietet, und passt zur Regel der Wiederholbarkeit. Nachgewiesen ist es für WASM nicht; der Nachweis ist ein Hashvergleich zwischen serieller und paralleler Fassung.

Voraussetzungen im Browser:

- Gemeinsamer Speicher zwischen Workern verlangt eine abgeschottete Seite (Kopfzeilen COOP und COEP). Das ändert die Vite-Konfiguration und schränkt fremde Inhalte auf der Seite ein.
- Rust baut Threads für WASM nur mit einer nightly-Toolchain. Die lässt sich auf ein Datum festlegen; der Bau bleibt wiederholbar, ist aber nicht mehr der stabile Compiler.
- `StageSync` (`staged_island_solver/sync.rs`) arbeitet mit Work-Stealing und Straggler-Fast-Forward (ein verdrängter Worker hält die anderen nur für seinen aktuell geclaimten Batch auf, nicht für die ganze Etappe); beim Warten spinnt `sync()` bis 10.000 Durchläufe und gibt dann mit `yield_now()` ab. Sind die Kerne stark belegt, kann es trotzdem schlechter laufen als ein Thread **[vermutet]**. Die Spitzen unter 85 % Hintergrundlast würde es nicht heilen.

Wirkung auf ruhigem Rechner Faktor 2 bis 3 **[vermutet]**. Beides, Kopfzeilen und Toolchain, ist in 2.3c ausgeschlossen (`SCHNITTSTELLE.md`). Sinnvoll als eigener Versuch in 2.4: erst der Hashvergleich nativ mit eingeschaltetem `parallel`, dann der Browser.

### P11 · Gröbere Kollisionsvoxel

Ein Körper mit 0,25-m-Voxeln als Kollisionsform hat ein Viertel der Oberflächenvoxel und entsprechend weniger Paarprüfungen. Die Form bliebe eine Voxelform, D2 wäre dem Wortlaut nach erfüllt. Dem Sinn nach nicht: Sichtbare Zellen und Kollisionsform weichen bis zu einer halben Zelle voneinander ab, Körper lägen mit Spalt oder Überlappung aufeinander, und die Rückführung ins Raster arbeitet mit den feinen Zellen.

Für ferne Körper im Simulationsbereich (2.4) ist das vertretbar, weil der Fehler dort nicht sichtbar ist. Für nahe Körper nicht. Braucht eine Entscheidung zu D2. P5 erreicht einen Teil derselben Wirkung, ohne dass Form und Bild auseinanderfallen.

### P12 · Rapier-Parameter

| Parameter | Stand | Bewertung |
|---|---|---|
| Löser-Teilschritte (`num_solver_iterations`) | 4 | Weniger senkt nur den Löseranteil. Der Versuch für ruhige Gruppen wurde verworfen: Körper blieben länger wach, die Summe wacher Kontaktpaare stieg von 434.067 auf 685.274. |
| Kontaktvorhersage (`normalized_prediction_distance`) | 0,02 | Kleiner: weniger vorzeitige Kontakte, aber Paare ohne Kontakt werden öfter voll berechnet und schnelle Körper dringen tiefer ein. Wirkung offen, Risiko für die Eindringgrenze. |
| Wiederverwendung (`normalized_contact_recycle_distance`) | 0,05 | Schon großzügig; ruhige Paare werden wiederverwendet. |
| Wartezeit vor erneuter Inselteilung (`SPLIT_RETRY_COOLDOWN`) | 16 Schritte | Betrifft nur Reste, die die örtliche Teilung nicht klärt. Kleiner Wert könnte abgelöste Gruppen früher schlafen lassen; Wirkung klein **[vermutet]**. |
| CCD-Teilschritte (`max_ccd_substeps`) | 1 | Nur mit P3 von Belang. |
| Inselgröße | kein Parameter in dieser Fassung | Entfällt. |

Kein Parameter begrenzt die Arbeit je Schritt. Als Feineinstellung nach P0, nicht als Lösung.

### P13 · Überlast als erklärter Zustand

Zeitlupe senkt die Arbeit eines Schritts nicht. Ein Schritt mit 40 ms Physik dauert 40 ms, gleich wie schnell die Simulation läuft. Ein Regler, der die Überlastregel „gezielt nutzt", kann deshalb keine Spitze vermeiden. Er kann nur festlegen, wann eine Spitze kein Verstoß ist.

Diese Lage gibt es schon: Der Haufen mit 800 Körpern läuft mit Zeitlupe bis 0,517 und gilt als bestanden. Die Frage ist, welche Fälle als Überlast zählen.

Vorschlag zur Entscheidung: Überlast ist erklärt, wenn die geeichte Arbeit über der Grenze liegt (P0, P1). In erklärter Überlast gilt je Schritt die doppelte Zeit bei Zeitlupe mindestens 0,5; außerhalb gelten 25 ms. Die Erklärung hängt nur vom Zustand ab, nicht von gemessener Zeit, und ändert kein Ergebnis. Für eine ruhige Darstellung bei 30 Schritten je Sekunde müsste der Renderer zwischen Posen zwischenrechnen; das gehört dem zweiten Auftrag.

Den festen Takt von 60 Schritten ganz auf 30 zu senken wäre dieselbe Wirkung als Dauerzustand und widerspricht der Budgetfestlegung.

### P14 · Mehrere Physikwelten in eigenen Workern

Schauplätze, die sich nicht berühren können (die zehn Kugeln liegen 9 m auseinander), bekämen je eine eigene Rapier-Welt in einem eigenen Worker. Das braucht weder gemeinsamen Speicher noch nightly.

Der Preis: Gelände und Eingriffe müssen in jede Welt gespiegelt werden. Nähern sich zwei Schauplätze, müssen Körper mit ihren Zellen zwischen Welten wandern und verlieren dabei die gemerkten Kontaktkräfte. Das Ergebnis weicht von einer gemeinsamen Welt ab, bleibt bei fester Regel aber wiederholbar. Für Halle, Turm und Haus (eine Insel) bringt es nichts. Sehr großer Aufwand; nur erwägen, wenn P10 scheitert.

## 4. Ausgeschlossen

| Idee | Grund |
|---|---|
| Physik auf der Grafikkarte | Widerspricht D1 (Kern in Rust mit Rapier als WASM). Verschiedene Grafikkarten runden verschieden; RTX und Arc lieferten verschiedene Abläufe. Das Zurücklesen kostet ein bis zwei Bilder. |
| Konvexe Hüllen oder Quader für kleine Körper | Widerspricht D2 (endgültig am 29.11.). Der Quaderverbund verfehlte in 2.2 die Schrittgrenze bei der Kugel. |
| Körper per Befehl schlafen legen oder festsetzen | `sleep()` setzt die Geschwindigkeit auf null. Das ist die in AGENTS.md verbotene Abkürzung. |
| Kontakte zwischen frisch gelösten Nachbarn zunächst abschalten | Die Stücke fielen ineinander; beim Einschalten käme die Korrektur als Stoß. |
| Einen Physikschritt über zwei Takte verteilen | Die Posen kommen genauso spät; für das Bild ist es derselbe lange Schritt. |

## 5. Empfehlung

### In Paket 2.3c

1. **P0** zuerst. Ein Diagnosebau mit Rapiers Zeitzählern und den drei Paarzählern; zehn Kugeln, M und Haus je einmal auf ruhigem Rechner. Danach steht fest, ob Kontaktberechnung, Graphpflege oder Löser die Spitze trägt.
2. **P2** parallel dazu. Kostet wenig und wirkt auf alles.
3. **P1** als Regel festhalten: Lastgrenze so, dass der teuerste zugelassene Schritt auf ruhigem Rechner 12 ms Physik braucht; Abnahme nur unter der Lastschwelle.
4. **P4** an den aktuellen Browserdaten und P0 nachschärfen: Erstkontaktkosten in `ReleasePhysicsLoad` höher gewichten, Geländeblock-Wechsel einpreisen, `LOW_LOAD_RELEASE_BODIES_PER_STEP = 5` auf geringe Wachzahlen (z. B. ≤ 15 wache Körper) begrenzen und den 25-Fragmente-Erstbruch der Halle im Blick behalten. (Die vorherigen Kernmaßnahmen aus `80eadc08`/`7f4ac819` – bedingte Teilschritte, 125-ms-Schlaf, M in 18 Schritten – sind bereits gelandet.)
5. **P3** für die Bauwerksszenen, mit der Eindringgrenze als Prüfstein.
6. **P5** als Versuch hinter einem Schalter, wenn P0 die Kontaktberechnung als Hauptanteil zeigt. Übernahme erst nach Sichtprüfung durch den Eigentümer.

Bleibt danach auf ruhigem Rechner ein Schritt über 25 ms, ist es der Einfügeschritt bei M. Dann ist die Frage nicht mehr technisch, sondern welches der beiden Ziele nachgibt: 18 Schritte Freigabe oder 25 ms.

### In Paket 2.4

P9 (Staffelung mit dem Simulationsbereich), P10 (Threads, beginnend mit dem Hashvergleich nativ), P7 (nur wenn P0 die Graphpflege als großen Anteil zeigt), P11 für ferne Körper.

### Später oder nur nach Entscheidung

P8, P14.

### Entscheidungen für den Eigentümer

| Frage | Betrifft |
|---|---|
| Was geschieht oberhalb der Lastgrenze: nur Zeitlupe, oder dürfen wache Kleinkörper zu Partikeln werden? | P6, P13 |
| Gilt in erklärter Überlast eine andere Schrittgrenze als 25 ms? | P13 |
| Dürfen Fugen auf einem Zweierraster liegen (gröber gestuftes Bruchbild)? | P5 |
| Welches Ziel hat Vorrang, wenn beide nicht zugleich gehen: M in 18 Schritten oder kein Schritt über 25 ms? | P4 |
| Ist ein Patch für Parry oder ein größerer Patch für Rapier in der eigenen Kopie zulässig? | P7, P8 |
| Sind COOP/COEP-Kopfzeilen und eine nightly-Toolchain für einen Thread-Versuch zulässig? | P10 |

## 6. Belegt und vermutet

| Aussage | Stand |
|---|---|
| Reproduzierbare >25-ms-Spitzen in `23c-collider-repeat-rtx`/`arc` (8 von 4.127 Schritten, alle mit `newBodies = 5`, `minPhys = 20,6–30,4 ms`, `pred = 9.099–10.740`), 0 Schritte > 25 ms für `newBodies ≤ 4` und `6,1–9,3 ms` bei 83 wachen Körpern ohne Einfügen | belegt (Rohdaten `23c-collider-repeat-*`) |
| Bauwerke `23c-collider-rtx`/`arc`: 0 reproduzierbare Schritte > 25 ms; Halle Schritt 157 (`newBodies = 25`) bei `min = 25,0 ms` (`23,0 ms` Physik), Haus ≤ 19,0 ms | belegt (Rohdaten `23c-collider-*`) |
| `ColliderChanges::SHAPE` sperrt Contact-Recycling für alle Paare des geänderten Blocks (`pair_update.rs:120–125`) | belegt (Quelltext) |
| Gleiche Zähler, 20 ms gegen 218 ms bei 89 % Last; 458 Paare und 3.336 Punkte bei 101 wachen Körpern | belegt (Kernstatus) |
| Befunde zur Rapier-Kopie in Abschnitt 2 (inkl. `StageSync` Work-Stealing und `profiler`/`web-time`) | belegt (Quelltext); Zusagen zur Wiederholbarkeit im parallelen Betrieb stehen in Kommentaren und sind nicht geprüft |
| Keine Teilschritte im Sprengplatz | belegt |
| Anteile von Kontaktberechnung, Graphpflege und Löser an der Physikzeit | unbekannt; dafür P0 |
| Wirkung von P2, P5, P10 und gestaffelter Einfügegrenze (5 nur bei ≤ 15 wachen Körpern) | vermutet |
| Wirkung von P3 | aus der Zahl der Teilschritte gerechnet; Kosten gezielter CCD für große Voxelkörper vermutet |
| Kosten des vollständigen Graph-Neuaufbaus | unbekannt |
| Speicherwachstum als Ursache einzelner Ausreißer | vermutet |
