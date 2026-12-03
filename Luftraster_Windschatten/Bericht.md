# Hestia · Luftraster 6 · Windschatten und Nachrechnen ohne festen Rand

**Belegt:** 03.12.2026. Kennzeichnung für Text und Tabellen: **Belegt** = Quelle/Code, **Gerechnet** = Messung, **Annahme** = Modellwahl/Empfehlung.

**Belegt:** Alle Simulationsentscheidungen sind ganzzahlig und fest geordnet. Fließkomma dient nur der Auswertung. Genannte Messdateien liegen im ZIP unter `results/`, die Kurve unter `images/`.

## 1. Antwort

**Gerechnet:** Die Regel erzeugt langen Windschatten und trifft A im Mittel besser. Sie überträgt sich nicht auf B: bei +Z unten 567 % zu schnell, oben 81 % zu langsam. Rückströmung wird nicht richtig getroffen. Die Rauchverteilung bleibt trotz exakter Bilanz fehlerhaft.

**Gerechnet:** Nachrechnung ohne festen Innenrand: nach beiden Eingriffen und bei beiden Winden unter 10 % Fehler in A; lange Weltzeit bis zur fertigen Karte. Beim Abriss betrifft die Arbeit fast das ganze Raster.

**Annahme:** Kartenhaltung und Arbeitsportionen weiterverwenden. Diese Schattenregel wegen falscher Richtungen und falscher Behandlung von B noch nicht einbauen.

## 2. Unabhängiger Maßstab

**Belegt:** Zuerst E9, Luftraster 2/4 und Planerfazit in [STAND][S] gelesen. Eingaben: [Windkarte][K] und [frühere Windrechnung][W], Stand `105efb7e`. Herkunft/SHA-256: `data/provenance.json`. Alte Windwerte dienen nicht als Sollwerte.

**Gerechnet:** Unveränderte Belegung: 128×32×128 Zellen à 0,5 m, 490.243 Luftteile, 1.435.881 Verbindungen, 59 Zellen mit zwei Teilen. Durchlässe ab 0,25 m bleiben erhalten. +X/+Z bezeichnet positive Geschwindigkeit; Außenwert überall 13107/4096 = 3,199951 m/s.

**Annahme:** Eigene isotherme Finite-Volumen-Rechnung: Dichte, drei Impulskomponenten, aktuelle Selbstadvektion, Druck, Viskosität. Kein vorgegebener Schatten. Luft haftet an Festflächen; oben kein Durchtritt, tangential frei; seitliche Randknoten halten Außenwind/-dichte. Die Potentialkarte kennt keine Wandreibung.

**Annahme:** Schallgeschwindigkeit 16 m/s, Außendichte 1 kg/m³, dynamische Vektorviskosität 0,5 kg/(m·s), zusätzlich numerische Diffusion. Das Modell enthält Trägheit, ist aber weder inkompressibel noch als Atmosphärenmodell validiert. Lokale Pseudozeit sucht nur die stationäre Lösung; ihre transienten Mengen sind nicht exakt erhalten.

**Belegt:** Q24-Zustand und Divisionsreste. Vier aufeinanderfolgende 512er-Fenster müssen erfüllen: maximaler Massenrest ≤1/512 Außendichte/s, Impulsrest ≤1/256 Außendichte·m/s², Δu≤1/256 m/s, Δρ≤1/8192. Selbsttests: Ruhe, antisymmetrische Massenflüsse, ein/vier Threads gleich. Grundlagen: [Strömung][C], [Erhaltung][F].

**Gerechnet:** Beide Richtungen erfüllen alle Schwellen; „stationär“ gilt innerhalb dieser Restgrenzen:

| Wind | Iterationen | Zeit 1 / 2, s | Dichte / Außendichte | höchste Machzahl | letzte Änderung, m/s |
| --- | --- | --- | --- | --- | --- |
| +X | 17.920 | 280,9 / 279,2 | 0,916 bis 1,073 | 0,328 | 0,000527 |
| +Z | 20.992 | 351,6 / 296,6 | 0,932 bis 1,074 | 0,336 | 0,000534 |

**Gerechnet:** +X: maximaler Massenrest 0,000187/s, Volumendivergenz bis 0,1353/s. Dichte- und Volumenfluss unterscheiden sich. Innenraumgeschwindigkeiten liegen unter der globalen Änderungsschwelle; ihre Prozentfehler nur zusammen mit m/s lesen. Belege: `ref_*.csv/json`.

## 3. Billige geometrische Regel

**Annahme:** Belegte Feinvoxel werden auf 16 Querstrahlen projiziert; auch dünne vollständige Wände sperren alle Strahlen. H/W sind zusammenhängende belegte Streifenhöhen/-breiten, d der Zellmittenabstand. L=λ(H+W)/2, t=d/L, Defizit D=b(1−t)²(1+2t) für t<1, sonst null; b=gesperrter Flächenanteil. Größtes Defizit gewinnt; 3×3-Filter 1:2:1 glättet quer/vertikal. Der Auslauf hat an beiden Enden Steigung null.

**Annahme:** Faktor je Luftteil s=1−aD, gleich für Teile derselben Grobzelle. Kantenwind wird mit dem Mittel beider Endfaktoren multipliziert, ohne Vorzeichenwechsel. Zellmittel können sich dabei drehen. Die Regel ist eine Näherung, keine Strömungslösung.

**Gerechnet:** Nur zehn A-Punkte je Richtung, 0,25…4,75 m hinter der Fassade bei 2,25 m Höhe, gehen in den Fit ein. Von 102 Sätzen gewinnt λ=8, a=1, beide am oberen Suchrand. Ziel: ganzzahlige Betragsfehlerquadrate mit Integerwurzel. B/Straßenmittel werden nicht zum Fit benutzt. 6 A+X-Punkte überlappen die Straße; zusätzliche getrennte Probe auf 594 Zellen: +1495,2 % ohne, -52,8 % mit Regel (`street_disjoint.json`). Faktorbildung batch/portioniert bitgleich.

## 4. Sechs Messorte und drei Nachlauflinien

**Belegt / gerechnet:** Gleiche historische Auswahl, ungewichtet: 600/200/200/280/497/642 Zellen. Tabellen: Mittel der Beträge in m/s, Fehler=100·(Karte−Referenz)/Referenz, ungerundet berechnet. RMS=Wurzel aus dem Mittel der Quadrate.

| Wind | Ort | Referenz | ohne Regel | Fehler | mit Regel | Fehler |
| --- | --- | --- | --- | --- | --- | --- |
| +X | Straße | 0,1283 | 2,0583 | +1504,6 % | 0,0607 | -52,7 % |
| +X | Ostseite A | 0,0270 | 1,2718 | +4617,4 % | 0,0220 | -18,4 % |
| +X | Westseite A | 1,0046 | 1,2322 | +22,7 % | 1,2322 | +22,7 % |
| +X | Südseite A | 1,4403 | 3,6500 | +153,4 % | 3,4205 | +137,5 % |
| +X | Innen A, EG | 0,0013 | 0,0065 | +387,4 % | 0,0003 | -81,1 % |
| +X | Offenes EG B | 0,0837 | 2,6417 | +3055,8 % | 0,3145 | +275,7 % |
| +Z | Straße | 3,4355 | 3,8484 | +12,0 % | 3,8484 | +12,0 % |
| +Z | Ostseite A | 2,2391 | 4,2347 | +89,1 % | 3,9672 | +77,2 % |
| +Z | Westseite A | 1,8057 | 4,0513 | +124,4 % | 3,7939 | +110,1 % |
| +Z | Südseite A | 0,0893 | 1,4383 | +1510,3 % | 0,0208 | -76,8 % |
| +Z | Innen A, EG | 0,0012 | 0,0027 | +127,4 % | 0,0012 | -0,3 % |
| +Z | Offenes EG B | 0,6349 | 3,1975 | +403,6 % | 2,3645 | +272,4 % |

**Gerechnet:** Ostseite A bei +X: trotz Regel 220 % Vektor-RMS-Fehler. 78 % der Referenzzellen strömen rückwärts; die Regel erzeugt keine umgekehrten Kantenflüsse.

**Belegt:** Drei Linien: A bei Y=2,25 m, B bei 2,25/5,25 m. +X: A X=13,25…21,25, B 29,75…41,75, Z=9,25 m. +Z: A X=8,75, Z=12,75…24,75; B X=25,25, Z=13,25…25,25 m. Abstand 0,5 m. Nur erste zehn A-Punkte eingestellt. A+X endet vor B; kein ungestörter Nachlauf.

**Gerechnet:** Linienmittel in m/s und Prozentfehler:

| Wind | Linie / Höhe | Referenz | ohne Regel | Fehler | mit Regel | Fehler |
| --- | --- | --- | --- | --- | --- | --- |
| +X | A, 2,25 m | 0,0457 | 1,7111 | +3640,8 % | 0,0500 | +9,3 % |
| +X | B, 2,25 m | 0,0706 | 2,3241 | +3192,9 % | 0,0888 | +25,8 % |
| +X | B, 5,25 m | 0,1699 | 2,2467 | +1222,7 % | 0,0752 | -55,7 % |
| +Z | A, 2,25 m | 0,1020 | 2,2381 | +2093,4 % | 0,1016 | -0,5 % |
| +Z | B, 2,25 m | 0,2365 | 2,7568 | +1065,7 % | 1,5775 | +567,0 % |
| +Z | B, 5,25 m | 0,4481 | 2,4441 | +445,4 % | 0,0849 | -81,0 % |

**Belegt:** Alle 142 Punkte mit m/s und Prozent: `lines.csv`, Kurven: `wake_lines.png`; Vektorfehler zusätzlich in `regions.csv`. Der passende Mittelwert bei A verdeckt Profilfehler.

## 5. Nebel und Rauch: Menge bleibt, Ortsfehler bleibt möglich

**Belegt:** Gebertransport unverändert: q=trunc(m·|u_q|·Fläche/(30720·Volumen)). Derselbe Transfer wird abgezogen und addiert, auch nach Begrenzung. Rand und Zerfall haben Konten; Nachbarausgleich bleibt aktiv. Geändert wurde nur die Arbeitszählung.

**Gerechnet:** Impliziter Hintergrund mit Abweichung null: örtlicher Fehler 0 % über 20 s. Gegenprobe: 1024 Einheiten je Volumenanteil direkt transportieren, konstantes Außenreservoir. Nach 5 s, Anfangsdichte=100 %:

| Wind | Feld | kleinste Dichte, % | größte Dichte, % | RMS-Fehler, % |
| --- | --- | --- | --- | --- |
| +X | Strömung | 95,13 | 105,67 | 1,43 |
| +X | ohne Regel | 94,74 | 105,90 | 1,15 |
| +X | mit Regel | 29,73 | 334,39 | 19,60 |
| +Z | Strömung | 94,48 | 104,78 | 1,77 |
| +Z | ohne Regel | 97,28 | 103,60 | 1,11 |
| +Z | mit Regel | 37,19 | 404,51 | 25,81 |

**Annahme:** Dc/Dt=−c·div(u): Abschwächung erzeugt Verdichtung/Verdünnung. Die kompressible Referenz verändert Dichte ebenfalls. Impliziter Hintergrund hilft nur bei Abweichung null. Keine Positivitätsgarantie für beliebige negative Abweichungen. Diffusion: [Geberregel][U].

**Belegt:** Rauchquelle (17,25;2,25;9,25) m, 300 Schritte à 65.536 Einheiten, weiter bis 20 s. Nur Wind wird getauscht. L1=Summe absoluter Teilmengenfehler/eingespeiste Menge. Größter Ortsfehler=maximale Dichtedifferenz/größte Referenzdichte; keine Division durch leere Zellen.

**Gerechnet:** Rauch gegen das neue Referenzfeld:

| Wind | Karte | L1 nach 5 s, % | L1 nach 20 s, % | größter Ortsfehler, % | Schwerpunktfehler 20 s, m |
| --- | --- | --- | --- | --- | --- |
| +X | ohne Regel | 130,76 | 111,32 | 99,3 | 29,90 |
| +X | mit Regel | 9,45 | 59,52 | 44,9 | 6,62 |
| +Z | ohne Regel | 53,29 | 69,59 | 114,1 | 15,90 |
| +Z | mit Regel | 45,59 | 62,01 | 187,8 | 10,43 |

**Gerechnet:** Exakte Rauchkonten mit Regel nach 20 s:

| Wind | eingespeist | im Raster | Randkonto | Zerfall | Bilanzfehler |
| --- | --- | --- | --- | --- | --- |
| +X | 19.660.800 | 14.723.403 | 536.911 | 4.400.486 | 0 |
| +Z | 19.660.800 | 11.629.594 | 3.704.148 | 4.327.058 | 0 |

**Gerechnet:** Bilanzfehler null in allen 22.800 endgültigen Stoff-/Hintergrundschritten einschließlich Wiederholungen. Das belegt Erhaltung, nicht Ortsgenauigkeit.

## 6. Nachrechnung ohne festgehaltenen Innenrand

**Annahme:** Geänderte Teile und Nachbarn starten eine Warteschlange (FIFO). Bei flächengewichtetem Rest >4 Potentialeinheiten von 2²⁰ werden Teil und Nachbarn erneut besucht. Die Front wächst ohne Innenrand. Ab 367.683 vorgemerkten Teilen, drei Vierteln der Anfangsknotenzahl, folgen portionierte volle Durchläufe. Vollständige Abschlussprüfung; fertige Karte über 60 Schritte überblenden.

**Belegt:** Höchstens 24.576 Einheiten/Kantenbesuche je Potentialschritt, einschließlich toter Kanten, Aktivierung und Audit. Topologie: eigene feste Voxel-/Zell-/Flächenportionen. Schattenaufbau noch rasterweit, höchstens 24.576 Kandidaten je Schritt; danach Zielkarte und 60 Blendschritte. Vorab-/Offlinekosten separat.

**Gerechnet:** Loch 0,5×0,5×0,5 m: 64 Voxel; Abriss: 61.920 Voxel, Fundament bleibt. Danach ist A derselbe ehemalige Raumkasten. Fehler=100·RMS(Vektordifferenz)/RMS(Vollrechnung); gleiche Zellen, kleine Nenner bleiben enthalten.

| Eingriff / Wind | Grundkarte: Schritte | Weltzeit, s | EG ohne, % | OG ohne, % | EG mit, % | OG mit, % |
| --- | --- | --- | --- | --- | --- | --- |
| Wandloch +X | 43134 | 718,9 | 0,062 | 1,464 | 0,391 | 0,000 |
| Wandloch +Z | 43134 | 718,9 | 0,065 | 1,689 | 0,153 | 0,000 |
| Abriss A +X | 542928 | 9048,8 | 0,002 | 0,002 | 0,002 | 0,002 |
| Abriss A +Z | 542928 | 9048,8 | 0,002 | 0,002 | 0,002 | 0,002 |

**Gerechnet:** Loch: 825.053.247 Kantenbesuche, 249.117 aktivierte Luftteile; Vollkontrolle 3840 + 256 Durchläufe in 64,1 s; Schattenteil weitere 3353…3428 Schritte. Abriss: 7.900.300.856 Kantenbesuche, 475.361 aktivierte Luftteile; Vollkontrolle 2816 + 256 Durchläufe in 34,0 s; Schattenteil weitere 3352…3427 Schritte. Schattenaufbau ist eine separat gemessene Folgestufe. Der reine FIFO-Abrisspilot wurde wegen hoher Arbeit verworfen; Trace/Grund bleiben erhalten.

**Gerechnet:** Volle Kontrollen starten separat mit der alten Basis und rechnen das gesamte geänderte Raster. Ziel 2 blieb im Lochfall im Integerzyklus bei Rest 4; Pilot separat erhalten. Endgültig Rest≤4 vor/nach 256 Zusatzsweeps. Deren Drift im Lochfall: EG 0,0119 %, OG 0,2251 %. Stabil innerhalb der Integerauflösung, kein beliebig genauer Maßstab.

## 7. Kosten, Speicher und Wiederholung

**Belegt:** Geteilter Xeon Platinum 8573C, Linux, g++14.2 `-O3`; Referenz vier Threads, sonst seriell. Messprozesse nacheinander. Erste Referenz mit `-march=native`, Wiederholung ohne. Fremdlast/Unterbrechungen bleiben enthalten. Kein Zielgerät oder Browser.

**Gerechnet:** Kalibrierung 1,652 s; Faktoren für beide Richtungen 0,226 s. 153.537.276 Belegungs- plus 4.194.304 Zellkandidaten; Kartenbildung 2.871.762 Kanten. Grundpotentiale exakt wiederverwendet; belegte Vorrechnung des Vorgängers 45,36 s auf anderem Rechner.

**Gerechnet:** Referenz: 1.435.881 Kanten je Iteration, zusätzlich 35/41 volle Restprüfungen. Portabler Lauf: im Mittel 15,58/14,13 ms je Iteration für +X/+Z, einschließlich Restprüfungen.

**Gerechnet:** Alle endgültigen Läufe, Wandzeit im Rechenschritt ohne Trace/Export; schlechteste Sekunde=größtes Mittel über 60 Schritte:

| Arbeit | Mittel, ms | schlechteste Sekunde, ms | längster Schritt, ms |
| --- | --- | --- | --- |
| Faktoren, beide Richtungen | 0,032 bis 0,033 | 0,112 | 1,496 |
| Kantenkarte, beide Richtungen | 0,102 bis 0,225 | 0,319 | 2,240 |
| Nachrechnung Wandloch | 0,559 bis 0,598 | 2,831 | 78,072 |
| Nachrechnung Abriss | 0,133 bis 0,133 | 6,582 | 207,450 |
| Rauch, alle sechs Felder | 4,222 bis 8,587 | 55,502 | 553,743 |
| Direkter Nebel, sechs Felder | 96,732 bis 119,892 | 180,200 | 1032,775 |
| Schatten nach Eingriffen | 0,029 bis 0,164 | 5,587 | 331,559 |
| Impliziter Nebelhintergrund | 0,000 bis 0,000 | 0,001 | 0,060 |

**Gerechnet:** Abriss, Tick 42.291: 207,45 ms Wandzeit/207,42 ms CPU; gleiche numerische Wiederholung 0,0797/0,0795 ms. Ursache ungeklärt, kein unportionierter Pfad gefunden; `review.json`.

**Gerechnet:** Stofftransport unportioniert, bis 8.098.380 Kantenbesuche/Schritt einschließlich Duplikatprüfungen und Transferbuchung. Er bleibt teuer.

**Gerechnet:** Speicher: Graph samt Feinwelt 104,86 MiB, Potential/Wind 16,00 MiB, zwei Faktoren 1,87 MiB, Faktoraufbau temporär 4,00 MiB. Nachrechnung zusätzlich 3,00…3,37 MiB. Stoffarbeitsdaten bis 70,47 MiB, Transport-Prozessspitze 195,7 MiB. Referenz zusätzlich 75,97 MiB Solverkapazität. Spitzen enthalten Vorab/Ausgabe.

**Gerechnet:** 77 binäre Paare und 26 nichtzeitliche Tracepaare exakt gleich: Referenzen, Karten, Änderungen, Vollkontrollen, Stoffläufe. Größen/SHA/Bytebelege: `verification.json`. Große Zustände, Änderungsfelder/-traces fehlen im ZIP; `reproduce.py` erzeugt sie. Kein Beleg für andere Rechner/WASM.

[S]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5ff48ef24d61619cd8dd5a1711b6a7dfe1/docs/hestia/engine-v2/STAND.md
[K]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/105efb7e8c016d30890e9f57565acb812af82886/Luftraster_Windkarte
[W]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/105efb7e8c016d30890e9f57565acb812af82886/Luftraster_Wind
[C]: https://doc.cfd.direct/notes/cfd-general-principles/incompressible-flow
[F]: https://doc.cfd.direct/notes/cfd-general-principles/conservation-and-boundedness
[U]: https://doc.cfd.direct/notes/cfd-general-principles/upwind-scheme

## Nicht gemacht

**Belegt:** Kein Engine/Rust/WASM/WebGPU, Zielgerät, Turbulenzmodell, Gitterverfeinerung, Naturabgleich oder Parameterempfindlichkeit der Referenz. Keine freien Windrichtungen, gleichzeitigen Eingriffe, schließenden Öffnungen oder bewegten Trümmer. Kein gemeinsamer Abriss-/Rauchlauf, schnellerer Stofftransport oder harte ms-Garantie. Strömungsreferenz nur für unveränderte Stadt; Änderungsprüfung gegen die vollständige Rechnung derselben Kartenregel.
