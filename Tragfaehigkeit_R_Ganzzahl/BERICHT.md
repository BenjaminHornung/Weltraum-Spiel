# Hestia: Regel R an der Basis in ganzen Zahlen

**[Annahme]** Stand 03.12.2026. Kennzeichnung je Absatz/Tabelle/Liste: **[Belegt]** Quelle, **[Gerechnet]** Rechnung/Versuch, **[Annahme]** Modell-/Einbauregel.

## 1. Ergebnis und Grenze

**[Gerechnet]** Unterbrechbarer Entscheider in Python und C++20, ohne LP oder allgemeinen Gleichungslöser. Ausgänge: **Y = trägt, N = trägt nicht, O = offen**. Innerhalb des Zahlenvertrags entscheidet er bis 64 Kontakte mit positiver Tragkraft vollständig. Darüber sucht er begrenzte Beweise; erfolglose Suche bleibt offen. Ausgaben mit Beweis und Arbeitszählern sind in Python/C++ bytegleich. Alle 76 veröffentlichten Basis-R-Urteile wurden reproduziert.

**[Gerechnet]** N beweist Unmöglichkeit im **senkrechten Mittelpunkt-Kontaktmodell**. Der Fehlbruch `old_cantilever_snapshot_02` hat 66 freie Würfel einschließlich Rückwand, sechs untere Kontakte und **keinen Seitenkontakt**. Ein Seitenkontaktfilter hilft hier nicht. Die Referenz erlaubt zusätzlich Zug und lokale Fundamentmomente. Der Fall bleibt in der Wertung.

**[Annahme]** N darf nur bei gültigem Kontaktmodell einen Bruch auslösen. Für beliebige gebundene Bauwerke ist „keine Fehlbrüche“ weiterhin nicht erfüllt; eine allgemeine Erkennung unpassender Stücke fehlt.

## 2. Quellen und Vergleich

**[Belegt]** [STAND, E9/E10 und Tragfähigkeit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5ff48ef24d61619cd8dd5a1711b6a7dfe1/docs/hestia/engine-v2/STAND.md) und [Befund zur Kernregel](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5ff48ef24d61619cd8dd5a1711b6a7dfe1/docs/hestia/engine-v2/recherche/2026-12-03-pruefungen/BEFUND_Tragfaehigkeit_Vorarbeit.md). Die Kernregel summiert Masse/Momente in Gleitkomma und berücksichtigt keine Kontakttragkraft.

**[Belegt]** Basisdaten sind der [R-Bericht samt README, beiden Archiven und D/S-Bericht](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/105efb7e8c016d30890e9f57565acb812af82886) sowie die [15 Engine-Stoffe](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/engine/hestia-core/materials.json). Hashes: `work/corpus.json`, `MANIFEST.json`.

**[Gerechnet]** Neu extrahiert: 79 freie Komponenten, 297.812 untere Kontakte. Stadt-Geometrie-Hashes sowie Komponenten- und Kontaktzahlen stimmen mit dem Archiv überein; die zweite Extraktion ist bytegleich. Ursprüngliche Profile und Raster bleiben erhalten: kleine Fälle 0,5 m, Stadt 0,125 m. Belege: `work/corpus.json`.

**[Belegt]** Kern-, Basis-R- und Referenzurteile stammen aus den Archiven. Die Stadtreferenz nutzt starre Bauteilgruppen; Abweichungen sind Modellvergleiche. Die 18 ursprünglich offenen Wohnblockläufe und späteren affinen Zeugen bleiben getrennt; verglichen wird die vervollständigte Berichtsspalte.

## 3. Zahlenvertrag und Verfahren

**[Annahme]** Masse in 1/512 kg, horizontale Position in 1/16 m, Kraft in 1/51200 N; Schwerkraft fest 981/100 m/s². Für eine Zelle 0,125 m und ganzzahlige Dichte `rho` gilt `W_Zelle=981*rho`, für eine volle Fuge `c=800*sigma` mit Festigkeit `sigma` in Pa. Bei zwei Stoffen zählt die kleinere Festigkeit. Im alten 0,5-m-Raster werden Gewicht und Fläche mit 64 bzw. 16 multipliziert.

**[Gerechnet]** Eingabe sind `W`, `Mx=Σ W_Zelle*x`, `Mz=Σ W_Zelle*z`. Der Schwerpunkt bleibt als Zähler `Mx,Mz` mit Nenner `W` ungerundet. Gesucht werden **reelle Kräfte**, gerechnet wird nur mit ganzen Zahlen:

`0 <= f_i <= c_i;  Σf_i=W;  Σx_i*f_i=Mx;  Σz_i*f_i=Mz`.

**[Gerechnet]** Mit `v_i=(1,x_i,z_i)`, `b=(W,Mx,Mz)` gilt für jede ganze Normale `a` notwendig:

`L=Σmin(0,c_i*(a·v_i)) <= a·b <= U=Σmax(0,c_i*(a·v_i))`.

**[Gerechnet]** Verletzung beweist Unmöglichkeit durch Summieren der Einzelgrenzen, ohne Toleranz. Bis 64 aktive Kontakte wird vollständig geprüft: Rang 3 braucht alle nichtverschwindenden `v_i×v_j`; jede Begrenzungsfläche hat eine solche Normale. Rang 2 prüft die gemeinsame Ebene und je Punkt `(x_i,-1,0)`, bei konstantem x stattdessen `(z_i,0,-1)`. Rang 1 prüft Schwerpunkt und Gesamtkapazität, Rang 0 die Nulllast. Nullkapazitäten zählen nicht zum Rang; doppelte Orte sind erlaubt. Beweis: `work/math_review.md`.

**[Annahme]** Die feste Reihenfolge für größere Mengen ist:

1. Gesamtkapazität und Rang prüfen.
2. Positivzeuge `f_i=c_i*W/Σc_i`: beide Momente durch Kreuzmultiplikation exakt prüfen.
3. Kontakte um die Mitte ihres Begrenzungsrechtecks in links/mittig/rechts und vorne/mittig/hinten teilen: höchstens neun Gruppen. Alle Ein-, Zwei- und Dreierauswahlen versuchen. Je gewählter Gruppe gilt gleiche Einzelkraft, begrenzt durch ihre kleinste Kontaktkapazität; sonst Kraft null.
4. Ohne Zeuge: zwölf Ungleichungen aus `(1,0),(0,1),(1,1),(1,-1)` und jeweils unterem Rand, Mitte, oberem Rand des projizierten Rechtecks. Ohne Gegenbeweis bleibt offen.

**[Gerechnet]** Gruppenkräfte nutzen feste 1×1-, 2×2- und 3×3-Determinantenformeln mit ganzzahligen Zählern/Nennern. Division und Rest ersetzen das gefährliche Produkt `Kapazität*Nenner`. Singuläre Auswahlen werden übersprungen; das kann zusätzliche offene Fälle erzeugen. Quelltexte: `work/decider.py`, `work/decider.cpp`.

**[Gerechnet]** Offen kann beides verbergen: Je 23 Kontakte bei `(0,0),(4,1),(1,5)` mit Kapazität 1 und Last `(1,2,4)` bleiben offen, obwohl die ungetestete Normale `(19,-4,-3)` Unmöglichkeit beweist. An denselben drei Orten je 22 Kapazitäten 10 plus einer Kapazität 1 und Last `(100,100,100)` bleiben ebenfalls offen, obwohl Gesamtkräfte `1200/19,400/19,300/19` auf den starken Kontakten tragen. Beide Fälle: `work/math_audit_results.json`.

## 4. Hängende Teile

**[Annahme]** Hängende Stücke nutzen Zugkapazitäten der **oberen, noch gebundenen** Fugen. Ihre Zugkraft wirkt dem Gewicht entgegen. Geöffnete Fugen und neue Berührungen bekommen keinen Zug. Seitenbefestigungen und ungeklärte Mischformen bleiben im vorgeschlagenen Einbau offen.

**[Gerechnet]** 36 Hängerprüfungen mit oberer Ankerzelle, intakter/geöffneter Fuge, zwei Dichten und drei Festigkeitsstufen stimmen mit der direkten Kraftsumme und Kontaktorientierung überein. Die 76 Pflichtzustände haben keine oberen Kontakte.

**[Gerechnet]** Bei 4.000 Pa Zug trägt eine Fuge 3.200.000 Krafteinheiten. Eine Mauerwerkszelle mit Dichte 2.000 wiegt 1.962.000 Einheiten: eine Zelle trägt, zwei tragen nicht. Mit Engine-Dichte 1.800 wiegen zwei Zellen 3.531.600 Einheiten und tragen ebenfalls nicht. Bei +30 % steigt die Kapazität auf 4.160.000: beide Zweizellenfälle tragen. Quelle: `work/evidence/tension_material_results.json`.

## 5. Stoffvorschlag und Empfindlichkeit

**[Annahme]** Spielmodell-Startwerte in ganzen Pa, nicht kalibriert und nicht aus `strengthN` abgeleitet. Fugenkräfte in der gewählten Einheit: `800*Wert`. Lose Zellen sind als Auflage ausgeschlossen.

| ID | Stoff | Druck Pa | Zug Pa |
|---:|---|---:|---:|
| 0 | air | 0 | 0 |
| 1 | stone | 800000 | 320000 |
| 2 | denseStone | 800000 | 320000 |
| 3 | lightStone | 400000 | 160000 |
| 4 | lightFill | 150000 | 0 |
| 5 | hallMasonry | 600000 | 4000 |
| 6 | hallSupport | 1200000 | 96000 |
| 7 | hallFloor | 1200000 | 96000 |
| 8 | sand | 0 | 0 |
| 9 | Beton | 1200000 | 96000 |
| 10 | Stahl | 10000000 | 10000000 |
| 11 | Glas | 800000 | 80000 |
| 12 | Ziegel | 600000 | 4000 |
| 13 | Holz | 400000 | 240000 |
| 14 | Asphalt | 150000 | 15000 |

**[Annahme]** Stein/Mauerwerk übernehmen R-Profile, Dichtstein den Steinwert, Leichtstein die Hälfte. Beton/Stahl/Holz/Füllstoff nutzen D/S-Druckvorschläge. Zug/Druck-Verhältnisse aus Stadtprofilen: Beton 2/25, Stahl 1, Holz 3/5, Glas/Asphalt 1/10. Hallenstütze/-boden nutzen Beton, Glas Steindruck, Asphalt Füllstoffdruck. Füllstoff hat keinen Zug, Sand keine feste Tragfähigkeit. Herleitung/Quellen: `work/materials_proposal.json`.

**[Belegt]** Abweichende Dichten in kg/m³: Mauerwerk alt/Engine 2.000/1.800, Holz Stadt/Engine 550/600. Für Stadt-Erde fehlt ein eigener Engine-Stoff.

**[Annahme]** Nur die getrennte Vorschlagsvariante nutzt Engine-Dichten und bildet Erde auf `lightFill` ab, einschließlich Dichte 1.600 auf 1.200. Die Basisspalte bleibt unverändert.

**[Gerechnet]** Bei 70/100/130 % Kontaktkapazität ändern sich in beiden Materialvarianten **0 von 76 Urteilen**. Das gilt nur für diese Geometrien; die Hänger wechseln. Weitere 84 Grenzproben prüfen Druck/Zug der 14 nichtleeren Stoffe bei drei Stufen. Maximale Zellzahlen: `work/evidence/tension_material_results.json`. Die Pflichtmenge kalibriert die Stoffe nicht.

## 6. Vergleichstabellen

**[Belegt]** Alte Regeln archiviert; **[Gerechnet]** Ganzzahlspalte gegen dieselbe Referenz (`evidence/corpus_results.json`):

| Menge und Regel | Richtig | Fehlbruch | Übersehen | Offen |
|---|---:|---:|---:|---:|
| 27 Stufen: heutige Kernregel | 24 | 1 | 2 | 0 |
| 27 Stufen: Basis-R Bericht | 26 | 1 | 0 | 0 |
| 27 Stufen: Ganzzahl | 26 | 1 | 0 | 0 |
| 49 Stadtzustände: heutige Kernregel | 35 | 0 | 14 | 0 |
| 49 Stadtzustände: Basis-R Bericht | 35 | 0 | 14 | 0 |
| 49 Stadtzustände: Ganzzahl | 35 | 0 | 14 | 0 |

**[Gerechnet]** Erste auslösende Stufe, mit archivierter Referenz/Kernregel (`evidence/corpus_results.json`):

| Bauwerk | Referenz | Kernregel | Ganzzahl-R |
|---|---:|---:|---:|
| Halle | 2 | 2 | 2 |
| Turm | 2 | 3 | 2 |
| Haus | 2 | 3 | 2 |
| Brücke | 3 | 3 | 3 |
| Bogen | 1 | 1 | 1 |
| Kragarm | 3 | 2 | 2 |
| Wohnhaus B | 9 | 11 | 11 |
| Werkhalle A | 11 | 17 | 17 |
| Wohnblock A | 12 | 18 | 18 |

**[Gerechnet]** Alle neun intakten Ausgangszustände tragen im Basismodell. Die 14 übersehenen Stadtzustände bestehen nur den **Basistest**, während die Bauteilreferenz versagt. Innere Engpässe und Biegung fehlen.

## 7. Arbeit, Portionen und Wiederverwendung

**[Annahme]** Eine logische Einheit zählt einen Zellbesuch, Kontaktbeitrag oder eine begrenzte Einrichtung/Kandidatenprüfung. Diese Versuchspreise sind keine Prozessorzyklen oder Millisekunden. Kontaktreihenfolge ist fest, bei Extraktion z/y/x; der Schnappschuss bleibt während der Prüfung unverändert.

**[Gerechnet]** Mengenabhängige Entscheiderschleifen pausieren nach jeder Einheit. Y braucht einen vollständigen Zeugen oder kleinen Test, N eine vollständig summierte Ungleichung. Budgetende pausiert ohne neues Urteil; der Auftrag wird fortgesetzt. Endstatus O folgt nach erfolgloser Suche oder bei verletztem Zahlenvertrag.

**[Gerechnet]** Für `K` eingelesene, `n` aktive Kontakte kostet der große Fall höchstens `K+13n+155`, bei `K=n` also `14n+155` Einheiten; proportionaler Zeuge: `K+2`. Kleiner Rang 3: höchstens `K+1+n(n-1)(n+2)/2`; bei 64 Kontakten 133.121, davon 129.024 Facetten-Kontaktbesuche.

**[Gerechnet]** Ausgeführte Quaderläufe: bekannte Stückzugehörigkeit, Dichte 2.400, volle Auflage. Sammlung plus Entscheider, Budget 6.000:

| Zellen | Maße in Zellen | Zellbesuche | Kontakte / Kontaktbesuche | Gesamtarbeit | Portionen |
|---:|---|---:|---:|---:|---:|
| 1000 | 10×10×10 | 1000 | 100 / 100 | 1102 | 1 |
| 30000 | 50×20×30 | 30000 | 1500 / 1500 | 31502 | 6 |
| 300000 | 100×30×100 | 300000 | 10000 / 10000 | 310002 | 52 |

**[Gerechnet]** Portionen 1/17/6.000/unbegrenzt ergeben gleiche Resultanten und Urteile. 52 Schritte bei exklusivem Budget und 60 Hz entsprechen 0,87 s Simulationszeit. Größte Pflichtprüfung: 17.935 Einheiten für 8.960 Kontakte, drei Portionen. Bei fertigen Eingabesummen besucht der Entscheider keine Stückzellen.

**[Gerechnet]** Entfernen einer oberen Eckzelle lässt die Quader verbunden. Masse/Momente wurden durch je eine Subtraktion nachgeführt, Kontakte wiederverwendet und vollständig neu geprüft. Beweise stimmen mit dem Neuaufbau überein. Warm/kalt: 210/1.209, 3.014/33.013, 20.010/320.009 Einheiten. Quelle: `work/evidence/workload.json`.

**[Annahme]** Wiederverwendbar: nachgeführte Zell-/Blocksummen, unveränderte Kontakte und bei festem Rahmen ihre Gruppen. Teilungen verlangen neue Zugehörigkeiten; neue Rechteckgrenzen können alle Gruppen, neue Schwerpunkte die Lastverteilung ändern. Veraltete Ergebnisse sind zu verwerfen oder nachzuprüfen. Ein Engine-Cache fehlt.

## 8. Überlauf und unabhängige Prüfung

**[Annahme]** Zahlenvertrag: `K<=2^25`, `|x|,|z|<=1024`, `0<=c_i<=10^12`, `0<=W<=2^25*7850*981`, `|Mx|,|Mz|<=1024*W`. Außerhalb: O mit Grund `domain`. Auch Stadt-Stahl mit +30 % liegt im Vertrag.

**[Gerechnet]** Konservative Zwischenwertgrenzen, hergeleitet in `work/math_review.md`. Vor dem Multiplizieren muss auf i128 erweitert werden:

| Größe | Betragsgrenze | Typ |
|---|---:|---|
| Gewicht / erste Momente | <2^48 / <2^58 | i64 |
| Kapazitätssumme / gewichtete Positionssumme | <2^65 / <2^75 | i128 |
| Facetten-Supportsumme | <2^88 | i128 |
| Proportionaler Zeugenvergleich | <2^123 | i128 |
| Gruppendeterminante / Cramer-Zähler | <2^98 / <2^121 | i128 |
| Nachprüfung der drei Zeilen bei zwei Gruppen | <2^121 | i128 |

**[Gerechnet]** i128 reicht unter diesem Vertrag, i64 allein nicht. Zwei Gruppen nutzen immer einen Minor mit Zählzeile. Kapazitätsgewichtete Gruppen und `c*Determinante` werden vermieden. Nur der externe Zeugenprüfer darf größere Ganzzahlen verwenden.

**[Gerechnet]** Python/C++: 5.602 Replay-Fälle, 22.910 Ausführungen bytegleich. Enthalten: 474 Material-/Kapazitätsvarianten, 1.264 gedrehte/gespiegelte Pflichtkomponenten, 3.744 Zusatzvarianten, 120 Zug-/Stoffproben. Budgetvergleich: Zusatzfälle 1/17/6.000/unbegrenzt, Pflichtkorpus 1/6.000. C++-Überlaufprüfung und Prüfung auf undefiniertes Verhalten ohne Befund. Belege: `work/cpp_checks/verification.json`.

**[Gerechnet]** Ein unabhängiges ganzzahliges Vertex-Orakel prüfte 1.235 Fälle ohne Facettentest oder LP: 0 falsche Entscheidungen, 0 ungültige Zeugen, 76 offene Fälle. Bestanden: 3.336 D4-Prüfungen, 81 Kontaktpermutationen, 93 Portionsprüfungen (`work/math_audit_results.json`). D4 umfasst acht horizontale Drehungen/Spiegelungen bei fester Schwerkraft. Invariant ist das **Endurteil**; Beweiswahl und Arbeit dürfen variieren.

## Nicht gemacht

**[Belegt]** Kein Enginecode geändert, kein Kernlauf, keine neuen Referenz-LP-Lösungen; keine Rust-/WASM-/Browserintegration. Keine 16,7-ms-Abnahme oder Eichung der Arbeitspreise. Quaderprobe ohne Zusammenhangssuche, Eingabezerlegung und Speicherreservierung. Python-Kontaktlisten müssen unverändert bleiben; Revisionierung und Speichern/Laden laufender Aufträge fehlen. Keine allgemeine Statik, inneren Druckschnitte, Biegung, Schub, Knicken, Kraglängenregel, Schuttbildung oder Einsturzfolge. Keine Stoffkalibrierung oder automatische Behebung des Kragarm-Fehlbruchs. Umfangsprüfung: `work/math_review.md`.
