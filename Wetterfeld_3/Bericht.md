# Hestia · Wetterfeld 3 · Wetterlagen über Tage

**Belegt:** Auftrag vom 03.12.2026, E9/E10 und die geforderten Wetter-Einträge aus `STAND.md`, Stand-Commit `9d88bb5f`. Grundlage: Wetterfeld 2 auf Berichte-Commit `105efb7e`. [S1, S2]

**Annahme:** Kennzeichnung: belegt = Quelle; gerechnet = Code, Rechnung oder Bildprüfung; Annahme = Spielregel/Auswertung. Eine Kennzeichnung vor einer Tabelle gilt für alle Werte.

## 1. Ergebnis und klare Grenze

**Gerechnet:** Alle drei Profilmittel und alle 15 Ortsmittel treffen die Zielbänder. Gemäßigt: **46,80 % regenfreie Tage**, **1,41 Ereignisse/Regentag**, **8,29 d mittleres Trockenmaximum**, **4,72 % Nebelzeit**. Python/C++-Gegenrechnung und Wiederholung stimmen. [D1, D3]

**Gerechnet:** Eine vollständige Einzelreihenabnahme wird verfehlt: Gemäßigt liegen nur **63/100 im Regenzeitband** und **58/100 im Mengenband**, trocken **75/100 unter 1 % Regenzeit**. Feucht besteht beide Bänder in 100/100 Reihen. Auch der Gitterknick besteht das mittlere Maß, aber nicht jede nahezu trockene Ganzzahl-Einzelprobe. Diese Grenzen bleiben offen. [D1, D2]

## 2. Bauart und langsame Lage

**Gerechnet:** Erhalten bleiben reine Funktion, 250-m-/Minutenstützen, lineare Zeitmischung, runde/ovale Befehle mit Drift, sieben Kanäle und 14 Byte. Ort, Version `hestia-weather-integer-v3/<profil>-1`, Startwert, Tick und sortiertes Log reichen. Alte Aufzeichnungen behalten v1/v2. [D4]

**Annahme:** Ein zweites Feld mit **400 km Knotenabstand und drei Tagen zwischen Zeitstützen** beschreibt die Lage. Es wandert mit `(0,5;0,15)` m/s. Ganzzahliges Wertrauschen aus v1, rationale Drehung und ein Startwert-abhängiger Zeitversatz bestimmen es. Es verschiebt Wolken und Nebelfeuchte und öffnet ein weiches Feuchtetor für Regen. [D4]

**Annahme:** Der regenbildende Nahanteil wird gestreckt: Faktor **12 für gemäßigt/trocken**, **4 für feucht**. Das verlängert die sonst kurzen Schauer. Schnelles Rauschen bleibt für Stärke, Wind und Konvektion. Musterbewegung und Luftgeschwindigkeit sind getrennt. [D4, D5]

**Annahme:** Quadratische Regenregel aus v2, danach Lagetor und schneller Stärkefaktor. Alle Ganzzahloperationen und Profilwerte sind versioniert und im Datenvertrag festgehalten. Einstellung nur an acht Startwerten, ohne reale Klimakalibrierung. [D4, D5]

## 3. Abnahme und Zählweise

**Gerechnet:** Je Profil **20 Startwerte × 60 Tage × 5 Orte**, also 100 Reihen und 6.000 Ortstage. Insgesamt 300 Reihen und 18.000 Ortstage. Die acht Einstell- und 20 Prüfstartwerte sind vorher festgelegt und auch von den 28 dokumentierten v2-Startwerten getrennt. Keiner wurde ersetzt; nach dem Freeze erfolgte keine Nachstellung. [D1, D5]

**Annahme:** Orte 0 bis 4, x/z in km: `(0;0)`, `(1,50013;2,75019)`, `(-3,10017;1,20003)`, `(7,00031;-4,00011)`, `(50;0)`. Der letzte liegt genau 50 km entfernt. Die Orte sind korreliert, keine 100 unabhängigen Startwerte.

**Annahme:** Regen ist **jede Rate über null**. Ein regenfreier Tag hat keinen nassen Tick. Ereignisse sind zusammenhängende nasse Phasen ohne Lückenverschluss, auch über Mitternacht. „Je Regentag“ zählt berührende Ereignisse; Starts stehen separat in den Daten.

**Gerechnet:** Aus 86.401 Minutenstützen je Reihe werden Regenmenge, Nass-Ticks, Ereignisgrenzen und Trockenpausen **exakt für 60 Hz** ermittelt. 1.011 direkte Vergleiche mit vollständigen Tickreihen bestanden. Nebel und Gewitter werden ausdrücklich jede Minute gezählt. [D1, D4]

**Annahme:** Gleich lange Reihen werden gleich gewichtet. Trockenmaxima werden zuerst je Reihe bestimmt, dann gemittelt. Die mittlere beobachtete Pause enthält gekennzeichnete Randstücke; die zusätzliche vollständig beobachtete Pause lässt sie weg. Eine links schon laufende Regenphase zählt als beobachtetes Ereignis.

## 4. Zeitstruktur

**Gerechnet:** Vollständige Abnahme mit unbenutzten Prüfstartwerten. [D1]

| Profil | Tage ohne Regen % | Ereignisse/Regentag | Ø Ereignis h | Ø beobachtete Trockenphase d | Ø längste Trockenphase d |
|---|---:|---:|---:|---:|---:|
| gemäßigt | 46,80 | 1,41 | 3,76 | 1,42 | 8,29 |
| feucht | 0,62 | 4,10 | 1,62 | 0,20 | 1,29 |
| trocken | 94,78 | 1,17 | 3,29 | 19,93 | 39,12 |

**Gerechnet:** Mittlere vollständig beobachtete Trockenpausen: gemäßigt **1,392 d**, feucht **0,198 d**, trocken **10,490 d**. Beim trockenen Profil tragen dazu nur 77 Reihen bei; acht Reihen bleiben die gesamten 60 Tage regenfrei. Ereignisdauern und Ereignisquotienten des trockenen Profils beruhen deshalb auf 92 Reihen. Starts je Regentag: **1,219 / 3,798 / 1,066** in der Reihenfolge gemäßigt/feucht/trocken. [D1]

**Gerechnet:** Einzelne Trockenmaxima streuen: gemäßigt **4,12 bis 19,29 d**, feucht **0,73 bis 3,27 d**, trocken **17,15 bis 60 d**. Die 60-Tage-Werte sind am Beobachtungsende begrenzt. Es wird keine längere vollständige Dürre behauptet. `trockenphasen_einzelreihen.png` zeigt alle 100 Reihen je Profil. [D1]

**Gerechnet:** v2-Gegenprobe, Einstellstartwert 281650400, 60 Tage, fünf Orte: gemäßigt **0 % regenfreie Tage**, **10,29 Ereignisse/Regentag**, **14,18 min je Ereignis**, **0,637 d Trockenmaximum**, bei **9,964 % Regenzeit und 3,039 mm/Tag**. Der alte Fehler ist nachgestellt. [D5]

## 5. Regenbänder und alle fünf Orte

**Belegt:** Regenziele aus Wetterfeld 2: gemäßigt 8 bis 12 % und 2 bis 4 mm/Tag; feucht 20 bis 30 % und 8 bis 15 mm/Tag; trocken unter 1 %, ohne Mengenband. [S2]

**Gerechnet:** Mittel, Einzelreihenspannweite und Zahl innerhalb des Regenbands. [D1]

| Profil | Regenzeit Ø % | Bereich % | Im Zeitband | Menge Ø mm/Tag | Bereich mm/Tag | Im Mengenband |
|---|---:|---|---:|---:|---|---:|
| gemäßigt | 10,137 | 4,97 bis 15,20 | 63/100 | 3,174 | 1,15 bis 6,07 | 58/100 |
| feucht | 25,376 | 22,56 bis 28,93 | 100/100 | 12,028 | 8,89 bis 14,51 | 100/100 |
| trocken | 0,732 | 0,00 bis 4,23 | 75/100 | 0,193 | 0,00 bis 2,47 | kein Zielband |

**Gerechnet:** Alle fünf Orte bestehen als Mittel ihrer jeweils 20 Startwerte. „Trockenmax.“ ist das Mittel der 20 Einzelmaxima. Sämtliche Ereignis- und Nebelwerte stehen zusätzlich in `summary.json`. [D1]

| Profil | Ort | Regenfreie Tage % | Regenzeit % | mm/Tag | Trockenmax. d |
|---|---:|---:|---:|---:|---:|
| gemäßigt | 0 | 45,08 | 10,60 | 3,23 | 7,59 |
| gemäßigt | 1 | 48,75 | 10,00 | 3,24 | 8,74 |
| gemäßigt | 2 | 47,00 | 9,74 | 3,27 | 8,03 |
| gemäßigt | 3 | 46,17 | 10,42 | 3,31 | 8,25 |
| gemäßigt | 4 (50 km) | 47,00 | 9,93 | 2,82 | 8,82 |
| feucht | 0 | 0,67 | 25,54 | 12,08 | 1,24 |
| feucht | 1 | 0,50 | 25,47 | 12,06 | 1,30 |
| feucht | 2 | 0,83 | 24,93 | 12,12 | 1,33 |
| feucht | 3 | 0,58 | 25,28 | 12,06 | 1,34 |
| feucht | 4 (50 km) | 0,50 | 25,67 | 11,81 | 1,26 |
| trocken | 0 | 95,50 | 0,58 | 0,17 | 40,31 |
| trocken | 1 | 94,75 | 0,66 | 0,12 | 38,65 |
| trocken | 2 | 95,67 | 0,68 | 0,14 | 40,09 |
| trocken | 3 | 94,17 | 0,89 | 0,30 | 38,28 |
| trocken | 4 (50 km) | 93,83 | 0,85 | 0,23 | 38,30 |

**Gerechnet:** Eine zusätzliche Schwelle von mindestens 0,1 mm/h verändert gemäßigt auf **7,223 % Regenzeit**, **56,13 % regenfreie Tage**, **1,288 Ereignisse/Regentag** und **9,349 d Trockenmaximum**. Diese Diagnose ersetzt nicht die unveränderte Primärdefinition. Die Menge bleibt das Integral aller nativen Regenraten. Die Schwellenwahl ist also sichtbar relevant. [D1]

## 6. Nebel und Gewitter

**Annahme:** Nebel zählt am Boden im Freien ab β=0,001 m⁻¹, wie in v2. „Gewitterminute“ zählt Stärke mindestens 1000/10000. Das sind Auswerteschwellen und noch keine Blitzereignisse. [D4]

**Gerechnet:** Gemäßigte Nebelzeit **4,724 %**, Einzelreihen **3,741 bis 5,822 %**, Ortsmittel **4,688 bis 4,774 %**. Somit bestehen auch alle 100 Einzelreihen das Nebelziel 3 bis 8 %, ohne Verwendung dieser Prüfstartwerte zum Einstellen. Feucht hat 15,699 %, trocken 0,557 %; dafür gab der Auftrag kein neues Nebelziel vor. [D1]

**Gerechnet:** Gewitterstärke hängt von feuchter Lage, regenbildender Feuchte und Konvektion ab. Von jeweils 6.000 Ortstagen verteilen sich die Gewitterminuten so. Letzte Spalte: Anteil aller Gewitterminuten im nassesten Tagesviertel. Bei gleichmäßiger Verteilung wären es 25 %. [D1]

| Profil | 0 min | 1–15 min | 16–60 min | 61–180 min | über 180 min | Anteil im nassesten Viertel % |
|---|---:|---:|---:|---:|---:|---:|
| gemäßigt | 3911 | 216 | 580 | 979 | 314 | 86,33 |
| feucht | 326 | 153 | 887 | 3649 | 985 | 38,91 |
| trocken | 5941 | 7 | 25 | 22 | 5 | 100,00 |

**Gerechnet:** In gemessenen Minuten regenfreier Tage ist jede Gewitterstärke null. Stärke ab 1000 kommt in der Minutenmessung nie bei Regenrate null vor. Kleinere positive Werte treffen durch Kanalmischung/Rundung dennoch auf Regenrate null: **734 / 1764 / 6 Minuten**, gemäßigt/feucht/trocken. „Gewitter nur bei Regen“ wäre zu weit gefasst. [D1]

**Gerechnet:** `zeitstruktur_und_gewitter.png` zeigt alle 20 Prüfstartwerte am Ursprung über alle 60 Tage mit festen Farbskalen. Im feuchten Profil gibt es an **5.674/6.000 Tagen** Gewitteraktivität ab 1000; das ist häufig. Die Konzentration auf nassere Tage ist nachgewiesen, eine realistische Gewitterhäufigkeit wurde nicht eingestellt. [D1]

## 7. Gitterknick vor und nach der Änderung

**Annahme:** Maß `K = Mittel(|f(s+h)-2f(s)+f(s-h)| auf Nähten) / Mittel(dasselbe an s±50 m)`. Echte Nähte liegen bei **125 m + 250 m*k**, nicht bei den Zellmitten. Zusätzlich wird gegen die Mittellinien bei 250 m*k verglichen. Prüfung: sechs feste Startwerte, sechs Zeiten, alle Profile, beide Achsen, h=5 und 10 m; je Gruppe 20.736 Nahtpunkte. Regen und Wolken werden getrennt bewertet, kein Prüfpunkt wird weggefiltert. [D2]

**Gerechnet:** Die bilineare Mischung wird durch begrenzte Polynome fünften Grades ersetzt. Gemeinsame Tangenten und zweite Ableitungen null ergeben eine ideale C2-Fläche ohne Überschwingen. Ganzzahlige Untereinheiten werden am Ende auf den Bytekanal gerundet. Linearer Verlauf bleibt linear. Aufwand: **16 statt 4 Naturknoten**, unveränderte Ausgabegröße. [D2, D4]

**Gerechnet:** Bereiche der vorab festgelegten gepoolten K-Werte, öffentliche Ganzzahlausgabe. Beide Verfahren benutzen jeweils exakt dieselben Naturknoten. [D2]

| Knotensatz | Kanal | Bilinear gegen ±50 m | Neu gegen ±50 m | Neu gegen Zellmitte |
|---|---|---:|---:|---:|
| v2 | Wolken | 5,150–13,398 | 0,618–0,913 | 0,773–0,927 |
| v2 | Regen | 11,386–94,526 | 0,118–0,689 | 0,217–0,789 |
| v3 | Wolken | 3,149–7,635 | 0,827–0,961 | 0,892–0,961 |
| v3 | Regen | 4,906–14,537 | 0,488–0,867 | 0,540–0,912 |

**Gerechnet:** Alle gepoolten Maße bestehen 1,5. Von 432 v3-Regen-Einzelfällen sind 248 Quotienten definiert; 184 haben Kontrollsumme null. **Fünf erreichen 2,0**, bei zweiten Differenzen von genau **1 µm/h**: viermal eine Stelle unter 576 Punkten, einmal 20. Kein Fall wurde entfernt. Feine Zwischenwerte bleiben in jedem definierten Regen-Einzelfall unter 0,1211; die öffentliche Ausgabe bleibt quantisiert. [D2]

**Gerechnet:** Regenkarten ohne sichtbare 250-m-Stufen: Integerabfragen, 10-m-Pixel, gleiche Skalen, keine Bildglättung. Nasse Lage/Regenmaximum nur zur Illustration gewählt; Prüfpunkte unverändert. Die gesättigte Wolkenkarte belegt allein keine Wolkengüte. [D2]

## 8. Außenwerte, Python/C++ und Wiederholung

**Gerechnet:** Python/C++ liefern `boundary_values` und `core_boundary`: Wind cm/s, Nebelziel 10⁻⁶ m⁻¹, Regen µm/h. Je 64-m-Kern vier Seiten à 128 Flächenmitten, Abstand 0,5 m; geprüft samt Koordinaten, Nachbarflächen, Höhe und Außenraumanteil. [D3, D4]

**Annahme:** β ist optische Dichte, kein Wassergewicht. Nebel wird bei Einströmung über offene Flächen übernommen. Regen geht an den Regenschatten, nicht als zusätzlicher Eintrag auf jede Seitenfläche. Vertikaler Außenwind bleibt null. [D4]

**Gerechnet:** C++-Gegenrechnung: **25.589 Requests, 431.853 Integerwerte**, 13.766 gepackte Zellen, 72 komplette Kernränder und 18 gemeinsame Flächenpaare. Alle Profile, negative/maximale Eingaben, Drift und überlappende Befehle sind enthalten. Zwei native Requestläufe sind roh bytegleich; Rückwärtsabfragen stimmen nach Rückordnung. UBSan bleibt ohne Meldung. Eine vollständige Python/C++-Reihe mit **86.401 Stützen und 1.209.614 Bytes** ist ebenfalls gleich. [D3]

**Gerechnet:** Zwei vollständige native Klimaabnahmen: **25.920.300 siebenkanalige Minutenstützen, 362.884.200 unmittelbar verglichene Bytes je Gesamtlauf**, identisch. Weltquellen, Messcode, Probeauswahl und Binary sind über Prüfsummen gebunden. Gemeinsamer SHA-256: [D1]

`b4fb818e7923fb3b34ab0808eff71b12947ab47dd453c5cb4c34724cc0cbfe23`

**Gerechnet:** Verglichen wurden Minutenstützen; daraus folgen die exakten Regen-Tickmetriken. Kein vollständiger 60-Hz-Bytestrom wurde gespeichert. 19 Vertragstests und sechs räumliche Tests bestanden. Nachrechnen: `README.md`. [D3, D4]

## 9. Belege und Lieferung

- **Belegt [S1]:** [STAND.md, gelesener Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5ff48ef24d61619cd8dd5a1711b6a7dfe1/docs/hestia/engine-v2/STAND.md), E9/E10, Wetterfeld, Wetterfeld 2, Planer-Auswertung vom 03.12.
- **Belegt [S2]:** [Wetterfeld 2, Ausgangsstand](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/105efb7e8c016d30890e9f57565acb812af82886/Wetterfeld_2); Archiv- und Quellprüfsummen in `data/source_context.json`.
- **Gerechnet [D1]:** `data/acceptance/`: Reihen, Tage, Intervalle, Zusammenfassung, Schwellenprobe und Replay; Zeitbilder in `maps/`.
- **Gerechnet [D2]:** `data/grid/`, Karten samt Zellbytes, `code/measure_grid.py`, `spatial.py`, `SPATIAL_CONTRACT.md`.
- **Gerechnet [D3]:** `data/native_comparison.json`, Requests/Ergebnisse; C++-Quelle und Gegenprüfer in `code/`.
- **Gerechnet [D4]:** `code/weather.py`, `climate.py`, `metrics.py`, Tests, `DATENVERTRAG.md`, unveränderte v1/v2-Basis.
- **Gerechnet [D5]:** `data/calibration.json`, `training_exact/`, Versuchsdesign, Freeze, `baseline_time_structure*` und Baseline-Runner.

**Gerechnet:** Lieferung ausschließlich `Wetterfeld_3/Bericht.md` und ein ZIP mit Code, Vertrag, Rohdaten, Karten und `MANIFEST.sha256`. Die übrigen Repository-Pfade werden nicht geändert.

## Nicht gemacht

**Gerechnet, Umfangsgrenze:** Kein Einbau in Hestia, kein Rust/WASM-/Browserlauf, kein Zielgerätetest, keine harte Zeitabnahme oder Netzwerkanbindung. Kein vollständiger Python-Nachlauf der 300-Reihen-Matrix, sondern die genannte ganze Reihe plus Prüfsatz. C++-Checkpoint-Serialisierung und Wolkenschatten wurden nicht erweitert.

**Annahme, offen:** Keine reale Atmosphäre, Jahreszeiten, Topografie, Temperatur-/Wasserbilanz oder Rückwirkung aus Boden/Feuer. Kein Luftraster-Löser, Regenschatten, Blitz oder Donner. Keine garantierten Regenbänder je Startwert und kein garantierter Ganzzahl-Knickquotient unter 1,5 je Einzelkarte. Randstücke belegen keine vollständige Dürredauer über das Beobachtungsfenster hinaus.
