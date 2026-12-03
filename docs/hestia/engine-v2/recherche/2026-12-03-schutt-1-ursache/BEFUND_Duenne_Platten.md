# Befund: Dünne Bodenplatten, Durchdringen und Stützebene (Stand 16:52 UTC)

Vorbemerkung des Planers (03.12.2026 abends): Versuch eines Unteragenten, gebaut in einer Kopie des Kerns außerhalb des Repositorys. Der Bericht spricht den Planer mit „du" an; „dein Viadukt-Fehler" ist der Befund in `BEFUND_Bodenplatte.md`. Der Planer hat die Rohausgaben der Zusatzläufe (Zeitscheiben, Vorgriff, Viadukt, Verlustereignisse) und die Kurztabelle gelesen, die 48 Zeilen der breiten Reihe mit Vorgriff durchgezählt und drei Fundstellen am Quelltext nachgelesen (`shape_never_ccd_swept`, `physics_substeps`, die Rechnung des Vorgriffs in `pair_update.rs`).

Drei Einordnungen des Planers:
- Der Unterschied zwischen dem nativen Lauf und dem WASM-Lauf am Viadukt (Abschnitt 0, Satz 1 und Abschnitt 7) kommt aus der Bauart. Der Befund des Planers stammt vom ausgelieferten WASM des Stands `87f242df` (mit und ohne SIMD), dieser Versuch lief nativ auf `3fed6c06`. Alle rechnen mit einer Zeitscheibe, aber mit anderen Zahlen; der Viadukt zerbricht deshalb anders.
- Der Schalter für die Zeitscheiben stellt die ganze Szene auf „Bauwerk" um. Darin stecken neben den Zeitscheiben weitere Sonderregeln, zum Beispiel die Messung der Eindringtiefe in jeder Scheibe. Die Mehrzeit am Viadukt (Abschnitt 3) ist deshalb eine Obergrenze für die Zeitscheiben allein.
- Der Vorgriff (Abschnitt 8) rechnet nur mit der Fahrt eines Körpers, nicht mit seiner Drehung (`pair_update.rs`, Zeile 336 bis 351). Am Viadukt kam das Durchdringen aus Fahrt und Drehung zusammen. Am WASM-Fall hat der Planer danach nachgemessen: Der Vorgriff reicht dort, ändert aber den Ablauf des Einsturzes (`BEFUND_Bodenplatte.md`, letzter Abschnitt).

Kennzeichen: GEMESSEN = selbst gelaufen, BELEGT = am Quelltext gesehen, VERMUTET = Schluss ohne Messung.
Alle Messungen: nativ, Release, Kern Stand 3fed6c06 mit deinen Zählern, ohne Merkmal `threads`.
Rohdaten, Testmodul und Patches: `rohdaten/duenne_platten/` in diesem Ordner.

## 0. Das Wichtigste in sechs Sätzen
1. GEMESSEN: Dein Viadukt-Fehler (1461 Zellen unter 0 m bei Schritt 180) tritt in meinem nativen Lauf NICHT auf. Ich nutze `World::city_view` wie `diag_city_cases`; dein Skript lief über WASM (`World.voxel_scene`). Mein größter Körper ist Nr. 75 mit 13.699 Zellen, nicht Nr. 43 mit 10.130. Zellen unter 0 m: überall 0, Verlust 0.
2. GEMESSEN: In kleinen Fallwelten (Heightfield, Dicke 1 bis 10 Zellen) schlägt nur die um 30 Grad gekippte Platte (32x8x32) bei 20 m/s (und vereinzelt 10 m/s) durch. Würfel und ungekippte Platte halten, auch bei 1 Zelle Dicke und 20 m/s.
3. GEMESSEN: Mehr Dicke hilft nicht verlässlich. Gekippte Betonplatte, 20 m/s: verlorene Zellen 1532 (Dicke 1), 1090 (2), 4228 (3), 3894 (4), 5354 (6), 7362 (10).
4. GEMESSEN: Die Fallwelten laufen mit `structure = false`, also immer mit einer Zeitscheibe. Erzwinge ich Zeitscheiben (bis 8), geht in allen sechs Zeilen kein einziges Teil durch (0 unter 0 m, 0 verloren).
5. GEMESSEN: Die feste Stützebene bei y = 0 (als großer Quader, nicht als Halbraum) senkt die Verluste stark, aber nicht auf null: 3 bis 9 Zellen gehen in einzelnen Fällen noch verloren.
6. BELEGT (Quelltext): `ccd_enabled(true)` bei Voxelkörpern ist wirkungslos, weil Voxelformen nie als bewegte Form gesweept werden.

## 1. Szenenart und Zeitscheiben (Zusatzfrage 1)
- BELEGT: `World::heightfield` baut `TerrainKind::Sprengplatz` (physics.rs `landscape_loader`). `is_structure_scene` ist dafür falsch. Das gilt für alle meine Fallversuche; die Stadt (`city_loader`) hat ebenfalls `Sprengplatz`, also structure falsch.
- GEMESSEN: `report.physics_substeps` (Anzahl Physikschritte je Welt-Schritt) ist im Maximum 1 in allen Standardläufen (Spalte `scheiben_max` in den Rohdaten). Im Viadukt-Lauf ebenfalls 1.
- Schalter in der Kopie: `HESTIA_DIAG_SUBSTEPS=1` lässt `is_structure_scene` wahr liefern (Patch testmodul_und_scheiben_schalter.patch).

## 2. Messreihe Teil 1 (ohne Änderung am Kern)
Methode: Welt = `World::heightfield(7, Höhe t je Spalte, Stoff 1)`, 512x512 Spalten. Körper: Würfel 8x8x8 oder Platte 32x8x32, Mitte der Welt, Start 1 m über der Bodenoberseite, Anfangsgeschwindigkeit nach unten. Zellen unter 0 m = Zellmitten (Pose mal lokale Zellmitte) mit y < 0, über ALLE Körper (auch Bruchstücke). 300 Schritte. Stoffe: Beton (Nr. 9, 2400 kg/m³), Holz (Nr. 13, 600), dazu Stahl (Nr. 10) nur ungekippt in `roh_teil1_ohne_ebene.txt` (ältere Version, dort kein Durchschlag). Zusätzlich 30 Grad Kippung um die x-Achse (Kante/Ecke trifft zuerst), weil die ungekippten Fälle alle hielten. Insgesamt 192 Läufe, davon 19 mit Durchschlag (unter 0 m oder Verlust).

Tabelle, nur die Läufe mit Durchschlag. Zelle = Zellen unter 0 m / verlorene Zellen (ohne Ebene | mit Ebene).

Gekippte Platte (30 Grad), Beton. Dicke t in Zellen, Aufprall v0 in m/s:
| t | 5 | 10 | 15 | 20 |
|---|---|---|---|---|
| 1 | 0/0 \| 0/0 | 0/0 \| 2/0 | 0/0 \| 0/0 | 1549/1532 \| 37/0 |
| 2 | 0/0 \| 0/0 | 0/0 \| 0/0 | 0/0 \| 0/0 | 1090/1090 \| 13/3 |
| 3 | 0/0 \| 0/0 | 617/1072 \| 186/9 | 0/0 \| 0/0 | 3925/4228 \| 17/8 |
| 4 | 0/0 \| 0/0 | 118/118 \| 2/0 | 0/0 \| 0/0 | 3481/3894 \| 3/0 |
| 6 | 0/0 \| 0/0 | 0/0 \| 0/0 | 0/0 \| 0/0 | 4915/5354 \| 0/0 |
| 10 | 0/0 \| 0/0 | 196/196 \| 0/0 | 0/0 \| 0/0 | 6502/7362 \| 0/0 |

Gekippte Platte (30 Grad), Holz:
| t | 5 | 10 | 15 | 20 |
|---|---|---|---|---|
| 1 | 0/0 \| 0/0 | 10/10 \| 0/0 | 0/0 \| 0/0 | 317/315 \| 37/1 |
| 2 | 0/0 \| 0/0 | 0/0 \| 0/0 | 0/0 \| 0/0 | 404/401 \| 0/0 |
| 3 | 0/0 \| 0/0 | 0/0 \| 0/0 | 0/0 \| 0/0 | 2053/2475 \| 17/1 |
| 4 | 0/0 \| 0/0 | 100/100 \| 0/0 | 0/0 \| 0/0 | 2500/4120 \| 0/0 |
| 6 | 0/0 \| 0/0 | 0/0 \| 0/0 | 0/0 \| 0/0 | 3677/4623 \| 0/0 |
| 10 | 0/0 \| 0/0 | 506/506 \| 0/0 | 0/0 \| 0/0 | 4070/5821 \| 20/9 |

Nicht in der Tabelle (alle 0/0, auch mit Ebene): Würfel (gekippt und ungekippt, alle Dicken, Beton und Holz) und ungekippte Platte. Einzige Ausnahme: Würfel Beton, Dicke 10, 20 m/s, ungekippt: 6 Zellen unter 0 m ohne Ebene, 0 mit Ebene.
Alle Zeilen einzeln: `roh_teil1_tilt0_ohne_ebene.txt`, `roh_teil1_tilt30_ohne_ebene.txt`, `roh_teil2_tilt*_mit_ebene.txt`; Kurzfassung `tabelle_kurz.txt`.

Aufprallgeschwindigkeit: Der Schritt-vor-Kontakt-Wert liegt bei v0 + 0,3 bis 0,5 m/s (z. B. 10 -> 10,5; 20 -> 20,1). Der Körper steht nach einem Schritt fast still (Beispiel Würfel, v0 20: vy -20,14 -> +0,17).

Was NICHT aussagekräftig ist:
- "größte Eindringtiefe" und "Zellen im festen Gelände" sind bei hohem Tempo verfälscht: Der Aufprall zerstört Gelände (Krater; terrain_cells fällt bis um 11.360) und zerlegt den Körper. Dann sinken Bruchstücke legitim in den Krater. Verlässlich sind nur "unter 0 m" und "verloren". Die Tiefe steht trotzdem in den Rohdaten (`max_tiefe_zellen`).
- "Körper nach 300 Schritten": Das Ausgangsstück ist meist früh weg (zerbrochen oder ins Gelände zurückgeführt, Spalte `entfernt_bei`, typisch Schritt 6 bis 55). Ich verfolge deshalb alle Körper; das Ende der Ausgangspose steht in der Spalte `Ende`.
- Leichter Stoff (Holz) schlägt NICHT weniger durch als Beton (bei 20 m/s ähnlich viele Zellen). VERMUTET: nicht die Masse, sondern die Geometrie (Kante trifft zuerst) entscheidet.

## 3. Zusatzfrage: Zeitscheiben erzwingen (GEMESSEN, native Fallwelt, Beton, Platte 30 Grad, ohne Stützebene)
Zellen unter 0 m / verloren / größte Eindringtiefe (Zellen) / Zeitscheiben max:
| Dicke | v0 | eine Scheibe (Standard) | Scheiben erzwungen (structure wahr) |
|---|---|---|---|
| 2 | 10 | 0 / 0 / 0,6 / 1 | 0 / 0 / 0,2 / 5 |
| 2 | 20 | 1090 / 1090 / 32,0 / 1 | 0 / 0 / 0,1 / 8 |
| 3 | 10 | 617 / 1072 / 31,4 / 1 | 0 / 0 / 0,9 / 5 |
| 3 | 20 | 3925 / 4228 / 35,0 / 1 | 0 / 0 / 0,0 / 8 |
| 10 | 10 | 196 / 196 / 38,5 / 1 | 0 / 0 / 5,8 / 4 |
| 10 | 20 | 6502 / 7362 / 42,7 / 1 | 0 / 0 / 6,6 / 8 |
(Tiefe bei Dicke 10 ist Krater, siehe oben.) Das Durchschlagen ist also ein Zeitschritt-Problem (zu große Bewegung je Schritt für die Kontaktprüfung), kein Dickenproblem. Rohdaten: `roh_zusatz_scheiben0.txt`, `roh_zusatz_scheiben1.txt`.
Hinweis: nur 6 Läufe, ein Stoff, eine Kippung. Für eine breite Aussage fehlen die anderen Zeilen.

Viadukt F4 nativ, 600 Schritte, ohne Stützfläche, mit erzwungenen Scheiben (GEMESSEN): größte Zahl Körperzellen unter 0 m: 0 (über alle Schritte geprüft); Scheiben max 8; Ende Schritt 600: fest 2.847.881, lose 8582, Körper 156 (61.216 Z.), verloren 0; Prüfsumme 2aadbd4cfeb08279; p50 21,9 ms, p95 51 ms, max 81 ms je Schritt (Standard ohne Scheiben: p50 10,1, p95 14,6, max 20,6 ms; ohne Scheiben Prüfsumme cc281fd725a97515). Aussagekraft: gering, da der Fehler nativ ohnehin nicht auftritt (siehe 0). Rohdaten: `roh_zusatz_F4_scheiben*.txt`.

## 4. Teil 2: Stützebene
Änderung (Patch `stuetzebene.patch`, in `WorldLoader::new` nach dem Anlegen von `physics`): ein fester Quader, Halbbreiten 500/50/500 m, Oberseite bei y = 0, Reibung 0,8. In der Kopie nur aktiv mit `HESTIA_DIAG_PLANE=1` (für A/B-Vergleich); für den echten Einbau die `if`-Zeile entfernen.
- GEMESSEN, wichtig: Ein Halbraum (`halfspace`) geht NICHT. Er führt zu einem Panic in vendor/parry3d/.../contact_manifolds_voxels_shape.rs:288 "Unsupported collision pair", weil Voxel-gegen-Form die andere Form als Support-Map braucht und ein Halbraum keine hat. Der Quader geht.
- GEMESSEN: Tabelle oben. Von 19 Durchschlägen bleiben 10 mit je 2 bis 186 Zellen kurz unter 0 m und 0 bis 9 verlorene Zellen; 9 sind sauber. Die Schnellzeile: 20 m/s, gekippt: 3925 -> 17 Zellen unter 0 m (Dicke 3). Während des Aufpralls tauchen Zellen kurz (1 Schritt) in die Ebene ein (bis 186 Zellen, Dicke 3, 10 m/s), werden aber heraus gedrückt.
- Warum noch 3 bis 9 Zellen verloren gehen (GEMESSEN, Ereignisse in `roh_zusatz_verlust_mit_ebene.txt`): Alle Verlustereignisse sind einzelne Zellen mit Körper-Nummer 0 (das sind lose Pakete/Schutt, keine Körper), Grund BelowFloor, Höhe y zwischen -0,035 und -0,0004 m. Es sind also Schuttzellen, die höchstens 3,5 cm unter 0 m liegen; die Stützebene gilt nur für Körper-Kollider. VERMUTET (nicht am Quelltext geprüft): Die Pakete haben ihre eigene Bodenprüfung bei y = 0 und werden gelöscht, sobald ihre Mitte knapp darunter liegt. Das bestätigt deine Vermutung für die Richtung "Pakete, die die Stützebene nicht kennen", aber nicht die Größenordnung "tief unter 0 m": die Pakete liegen nur Millimeter bis Zentimeter darunter.
- Bleiben Körper im dünnen Boden stecken? GEMESSEN: Zahl der Körperzellen in festem Gelände am Ende ist mit und ohne Ebene ähnlich (16 bzw. 18 von 192 Läufen mit Rest > 0, Werte 1 bis 562). Die Ebene verhindert das Steckenbleiben also nicht und verursacht es nicht; Krater und Bruchstücke verfälschen die Zahl.
- Viadukt F4 mit Stützebene, 600 Schritte (`diag_city_cases`, GEMESSEN, zweimal gelaufen, gleiche Prüfsumme): Ende Schritt 600: fest 2.854.000, lose 4863, Körper 138 (48.398 Z.), Paketzellen 37.031, direkt 1730, verloren 0, Bilanzfehler 0, Prüfsumme bf977f9cc904fc0e. Zeit p50 7,2 / 7,1 ms, p95 13,9 / 12,8 ms, max 22,6 ms. Ohne Ebene (gleiche Binärdatei): fest 2.856.467, lose 8377, Körper 163, verloren 0, Prüfsumme cc281fd725a97515, p50 10,05 ms. Die Ebene verändert den Ablauf (andere Prüfsumme), aber sie ist deterministisch. Zellen unter 0 m: mit und ohne Ebene 0 (nur bei Schritt 180 mit Ebene 74 Zellen unter 0,25 m, kurz).
  Das beweist NICHT, dass die Ebene den echten Viadukt-Fehler behebt, weil er hier nicht auftritt.

## 5. Urteil zur Abhilfe
- Die Stützebene ist eine wirksame Notbremse gegen das Durchfallen in die Leere (GEMESSEN: 19 -> 10 Restfälle, Verluste von tausenden auf höchstens 9 Zellen), aber kein Ersatz für Zeitscheiben: GEMESSEN lösen erzwungene Zeitscheiben alle sechs getesteten Zeilen vollständig (0/0).
- Die Ebene kennt nur y = 0 und ändert nichts an Körpern, die im Krater oder zwischen Bruchstücken stecken.
- Der Einbau braucht einen Quader, keinen Halbraum.
- Dein Hinweis zu `physics_substeps` ist plausibel und wird von der Messung gestützt. Kosten: im Viadukt etwa doppelte Schrittzeit (p50 21,9 statt 10,1 ms).

## 6. Teil 3: Wie kommt die Durchdringung zustande (BELEGT, gelesen; kurz)
- Kontakte Voxel gegen Voxel (vendor/parry3d/src/query/contact_manifolds/contact_manifolds_voxels_voxels.rs): Es werden nur Voxel vom Typ Vertex und Edge betrachtet (und Vertex/Edge/Face der Gegenseite), Face-gegen-Face und Interior erzeugen keine Kontakte (Zeilen um 205 bis 260). Jedes Voxel wird zu einem "kanonischen Quader" erweitert (`CanonicalVoxelShape::from_voxel_with_domain`, contact_manifolds_voxels_shape.rs um Zeile 340 bis 410): In Richtungen, in denen die Fläche NICHT frei ist (Nachbar vorhanden), wird der Quader bis zum Rand der Domäne unendlich verlängert. Nur freie Flächen (`state.free_faces()`) liefern Normalen.
- Auflösung: Für jedes Paar rechnet `contact_manifold_cuboid_cuboid` mit der geringsten Eindringtiefe; Punkte mit Eindringung werden verworfen, wenn die Gegenrichtung besser wäre (`test_dist < pt.dist`, Zeilen um 270). VERMUTET (aus dem Code geschlossen, nicht experimentell belegt): Ist ein Körper tiefer als die halbe Plattendicke eingedrungen, ist die Unterseite die nähere freie Fläche und der Körper wird nach unten ausgestoßen. Das passt zu "dünner Boden, schnell, Kante zuerst".
- Nähte (`join_voxel_faces`, physics.rs 6212, ruft `collider_work::join_voxel_face_range`): markiert Flächen zwischen zwei Blöcken als nicht frei. Dadurch verlängern sich die kanonischen Quader über Blocknähte und es gibt keine Geisterkanten. Ob das beim Durchdringen mitspielt, habe ich nicht gemessen. VERMUTET: Nein, die Fallwelt hat überall dieselbe Dicke und scheitert trotzdem.
- CCD: vendor/rapier-r03/src/dynamics/ccd/sweeps.rs `shape_never_ccd_swept` (um Zeile 100) enthält `Voxels`; die Doku in ccd_solver.rs (Zeilen 15 bis 25) sagt dasselbe für Netz-Formen. Eine Voxelform wird nie als schnelle Form gesweept. `ccd_enabled(self.haufen.is_some())` (physics.rs 5854) ist für Voxelkörper wirkungslos. Kosten: das CCD ist "nach dem Löser, Geschwindigkeit unverändert, kein Neulösen" (Doku), aber für Voxel unnutzbar, daher keine Kosten und kein Nutzen. Die kleinen Zeitscheiben (`physics_substeps`) sind der vorhandene Ersatz.

## 7. Offen / nicht gemacht
- Der echte Viadukt-Fehler ist nativ NICHT reproduziert. Offen: Was unterscheidet `voxel_scene` (WASM) von `city_view` (nativ)? VERMUTET: andere Stepping-/Scheibenlogik oder Gleitkomma. Prüfen: dasselbe Skript gegen die gebaute WASM-Datei mit `HESTIA_DIAG_PLANE`-Äquivalent.
- Die Verlust-Ursache bei der Ebene (Pakete) ist am Quelltext nicht verfolgt (nur Messung der Ereignisse).
- Nur 2 Stoffe (plus Stahl ungekippt), 2 Kippwinkel (0, 30), eine Körperform je Größe. Keine 3-Zellen-feinen Dicken zwischen 4 und 6.
- Zeitscheiben-Test: nur 6 Zeilen, kein Test für andere Kippungen oder 10-Zellen-Lagen mit Ebene gleichzeitig.
- Testmodul: `diag_platte.rs` (Kindmodul von physics, Eintrag per Patch `testmodul_und_scheiben_schalter.patch`); Läufe z. B. `DICKEN=2,3 VEL=20 MAT=9 KOERPER=p TILT=30 HESTIA_DIAG_PLANE=1 cargo test ... diag_platte_reihe -- --nocapture`.

## 8. Weicher Vorgriff (soft CCD) statt Zeitscheiben (Stand 16:58 UTC)
1. BELEGT: Das Feld gibt es: vendor/rapier-r03/src/dynamics/rigid_body.rs:617 (`set_soft_ccd_prediction`), :2091 (Builder `soft_ccd_prediction`), :2159. Es wird in vendor/rapier-r03/src/geometry/narrow_phase/pair_update.rs:327-343 ausgewertet: Die Vorhersageweite eines Paares (`effective_prediction_distance`, Zeile 329, weitergereicht um Zeile 443) wird um den Weg der Geschwindigkeit (auf `soft_ccd_prediction/dt` begrenzt) erweitert. BELEGT: Die Voxel-Voxel-Kontakte nutzen den `prediction`-Parameter (contact_manifolds_voxels_voxels.rs: `local_aabb().loosened(prediction/2)`, `half_ext*_in_*` mit `+ prediction`, `contact_manifold_cuboid_cuboid(..., prediction, ...)`). Es baut.
2. Schalter in der Kopie: `HESTIA_DIAG_SOFTCCD=<Meter>` bei `insert_prepared_fragment` direkt nach `.ccd_enabled` (gilt für alle neuen Körper, auch Bruchstücke). Patch: testmodul_scheiben_softccd_schalter.patch (ersetzt die ältere Patch-Datei).
3. GEMESSEN, eine Zeitscheibe (`scheiben_max=1` in den Rohdaten), Platte 30 Grad, Beton, ohne Stützebene. Zellen unter 0 m / verloren / Tiefe in Zellen:
| Dicke | v0 | ohne | 0,5 m | 2,0 m |
|---|---|---|---|---|
| 2 | 10 | 0/0/0,6 | 0/0/0,2 | 0/0/0,2 |
| 2 | 20 | 1090/1090/32,0 | 0/0/0,1 | 0/0/0,1 |
| 3 | 10 | 617/1072/31,4 | 0/0/0,3 | 0/0/0,3 |
| 3 | 20 | 3925/4228/35,0 | 0/0/0,1 | 0/0/0,1 |
| 10 | 10 | 196/196/38,5 | 0/0/6,0 | 0/0/6,0 |
| 10 | 20 | 6502/7362/42,7 | 0/0/6,0 | 0/0/6,0 |
(Tiefe 6,0 bei Dicke 10 ist Krater, wie in Abschnitt 2.) Beide Werte liefern gleiche Zahlen. Breiter geprüft mit 0,5 m: alle 48 Zeilen gekippte Platte (Beton und Holz, Dicke 1 bis 10, 5 bis 20 m/s): keine Zelle unter 0 m, kein Verlust (`roh_softccd_breit_0.5.txt`). Ja: der weiche Vorgriff verhindert das Durchschlagen in diesen Fällen bei einer Zeitscheibe.
4. Viadukt F4 nativ, 600 Schritte, 0,5 m, eine Zeitscheibe, zwei Läufe (GEMESSEN): Schrittzeit p50 11,1 / 12,0 ms, p95 17,4 / 21,6 ms, max 20,6 / 31,3 ms (Vergleich ohne: 10,05 / 14,56 / 20,6; Zeitscheiben: 21,9 / 51 / 81). Zellen unter 0 m: 0 über alle Schritte; verloren 0; Prüfsumme c14631f2e4b15adc (in beiden Läufen gleich, also deterministisch). Der Ablauf ändert sich gegenüber ohne (cc281fd725a97515). Einschränkung: Der Fehler tritt nativ ohnehin nicht auf (Abschnitt 0), daher beweist F4 nur die Kosten, nicht die Wirkung. Zeiten schwanken wegen parallelem Rechnerbetrieb. Rohdaten: roh_softccd_*.txt.
5. VERMUTET: Der Kostenaufschlag liegt bei etwa 10 bis 40 Prozent (p50), sehr viel unter den Zeitscheiben. Der Wert 2,0 m wurde in F4 nicht gemessen und könnte durch größere Broad-Phase-Arbeit teurer sein; 0,5 m reicht in der Reihe. Offen: Wirkung gegen den echten WASM-Fehler (nicht reproduziert), andere Kippwinkel/Stoffe, Stahl.
