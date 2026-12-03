# Hestia · Luftraster 4 · Wind als Karte

**Belegt:** 03.12.2026. Eigenständige Rechenprobe, kein Einbau in die Engine. Lieferung: dieser Bericht und `Hestia_Luftraster_Windkarte.zip`.

**Belegt:** Kennzeichnung je folgendem Absatz, Liste oder Tabelle: **Belegt** = Quelle/Vorgabe/Code; **Gerechnet** = eigene Messung; **Annahme** = Modellwahl/Empfehlung. Mengen verwenden die Einheit aus Luftraster 1.

## 1. Antwort

**Gerechnet:** Eine vorbereitete Windkarte ist billig. Die Drehung von +X nach +Z kommt in **119 Schritten, 1,98 s**, vollständig an. Die eigentliche Kartenportion benötigt im Mittel **0,064 bis 0,081 ms**, höchstens **0,233 ms**. Gleichmäßiger Hintergrundnebel bleibt exakt gleich; Rauch und Nebelabweichungen haben Bilanzfehler null. Geschlossene Räume bleiben ohne Innenraumvorgabe windstill.

**Gerechnet:** Drei Grenzen verhindern eine Freigabe: Ein ausgeprägter Nachlauf fehlt. Örtlich festgehaltene Druckränder erzeugen Fehler am Rand der Nachrechnung. Außerdem überschreiten einzelne Änderungsschritte **1 ms**, bis **3,322 ms** in der endgültigen Reihe. Mit dem ursprünglichen Rauchaustausch liegen auch die mittleren Gesamtkosten deutlich über 1 ms.

**Annahme, Empfehlung:** Kartenhaltung, feste Arbeitspakete und impliziten Grundnebel übernehmen. Die örtliche Drucklösung noch nicht einbauen. Ein fester kleiner Rechenrand ersetzt die Nachführung des verbundenen Luftbereichs nicht.

## 2. Grundlage und Rechenregel

**Belegt:** Zuerst gelesen: E9 sowie Luftraster 1, Luftraster 2 und das Planerfazit in [STAND][S]. Eingaben aus Commit `35712c17`: [Rauchversuch][R] und [Windreferenz][W]. Herkunft und SHA-256 stehen in `data/provenance.json`. Die etwa 44 ms der Referenz umfassen Wind und zwei Stofftransporte.

**Gerechnet:** Unveränderte Rauchbelegung: 128 × 32 × 128 Zellen von 0,5 m, anfangs 490.243 getrennte Luftteile und 1.435.881 Verbindungen. 59 Grobzellen haben zwei Luftteile. Übernommene Masken und Öffnungsflächen bewahren dünne Wände und Durchlässe ab 0,25 m.

**Annahme:** Zwei skalare Potentialkarten beschreiben X- und Z-Wind. Je Verbindung zählt ihre wirksame freie Fläche a. Ein innerer Luftteil strebt den flächengewichteten Mittelwert seiner Nachbarn an. Überkorrektur: 7/4. An den seitlichen Außenrändern steht eine lineare Potentialrampe; oben und unten gibt es keinen Außenfluss. Wände besitzen keine Verbindung. Es gibt keine Himmelsmaske, Innenraumkennzeichnung oder Schutzlänge im Windverfahren.

**Annahme:** Potentiale sind i32 mit Skala 1.048.576, Geschwindigkeiten i32 in 1/4096 m/s. Produkte und Summen verwenden i64. Alle Divisionen gehen gegen null. Basisbildung: 4.096 feste Durchläufe, Z/Y/X, dann Luftteile und Verbindungen in gespeicherter Reihenfolge. Geschwindigkeiten entstehen aus Potentialdifferenzen und den beiden Windkomponenten. Das Potential ist ausdrücklich kein Druck in Pa.

**Gerechnet:** Die Basisbildung dauerte **45,36 s**, der Geometrieaufbau davor **273,0 ms**. Das leere Prüfraster trifft den X-Wind exakt, bei null Querkomponenten und Divergenz.

**Annahme:** Bei einer Drehung werden je Weltschritt höchstens 24.576 Kanten in eine zweite Karte geschrieben. Erst wenn die vollständige Karte bereit ist, beginnt eine gemeinsame Überblendung über 60 Schritte. Alle Kanten benutzen denselben Mischfaktor. Die Probe nimmt einen Windauftrag gleichzeitig an; kein Arbeitsschritt endet nach gemessener Zeit.

**Belegt:** Damit folgt das Rechenprofil E9: ganze Zahlen, feste Reihenfolge und Arbeitszahlen. Uhr und Rechnerleistung beeinflussen ausschließlich die Messausgabe.

## 3. Güte an denselben Messorten

**Belegt:** Die alten Boxen und ihre alten freien Zellen werden unverändert ausgewählt, etwa 600 in der Straße und 497 in A-EG. Ausgewertet wird der räumliche Mittelwert des Geschwindigkeitsbetrags. Referenz: gespeicherter Endstand nach 600 Anlauf- und 3.600 Messschritten, letzter Außenwind `12934/4096 = 3,1577 m/s`. Die neue Karte verwendet genau diesen Außenwert.

**Annahme, Vergleichsgrenze:** Die neue Rechnung ist stationär und seitlich offen; die Referenz ist periodisch und böig. Die neue Zellgeschwindigkeit gewichtet vorhandene Verbindungen nach Öffnungsfläche, die alte mittelt vorhandene vollständige Flächen. Deshalb sind die Prozentwerte ein Vergleich zweier Modelle, keine isolierte Fehlerordnung und keine Abweichung von gemessener Wetterphysik.

**Belegt / gerechnet:** Referenzwerte stammen aus dem gelieferten `results_summary.json`; neue Werte und `100 × (Karte − Referenz) / Referenz` aus `results/wind_regions.csv`. Geschwindigkeiten in m/s, Prozentwerte aus ungerundeten Zahlen:

| Messkasten | Ref. +X | Karte +X | Änderung | Ref. +Z | Karte +Z | Änderung |
|---|---:|---:|---:|---:|---:|---:|
| Straße | 0,7229 | 2,0311 | +181,0 % | 3,7715 | 3,7976 | +0,7 % |
| Östlich neben A | 0,3274 | 1,2550 | +283,3 % | 3,9718 | 4,1788 | +5,2 % |
| Westlich neben A | 0,9634 | 1,2160 | +26,2 % | 3,8900 | 3,9979 | +2,8 % |
| Südlich neben A | 3,1366 | 3,6018 | +14,8 % | 0,7131 | 1,4193 | +99,0 % |
| Innen A, Erdgeschoss | 0,0056 | 0,0064 | +15,7 % | 0,0165 | 0,0027 | -83,8 % |
| Offenes Erdgeschoss B | 0,1481 | 2,6068 | +1660,5 % | 0,2512 | 3,1553 | +1156,3 % |

**Gerechnet:** Ruhige Innenräume kommen hier aus der Verbindung zur Außenluft. Ein vollständig geschlossenes Zimmer mit 0,125-m-Wand erreicht **exakt null** Wind, ohne Sonderregel. Im echten A-EG liegen 0,00643 m/s bei +X und 0,00267 m/s bei +Z an. Die relative Abweichung bei +Z entspricht −0,01385 m/s beziehungsweise −0,439 % des Außenwinds.

**Belegt:** In der alten Referenz sind alle überdachten Zellen vom direkten Windantrieb ausgenommen. Zusätzlich gibt es stromaufwärts eine Schutzstrecke von 16 Zellen, also 8 m. Auch das offene Erdgeschoss B erhält diese Dachbehandlung. Diese Vorgaben fehlen vollständig in der neuen Rechnung.

**Gerechnet:** Ohne Schutzlänge bleiben östlich von A bei +X **1,255 m/s**, statt 0,327 m/s in der Referenz. Der Einzelblock zeigt das Problem: direkt davor 1,349 m/s, dahinter 1,468 m/s; in 3 m Abstand 2,948 beziehungsweise 2,956 m/s. Es entstehen also langsame Zonen auf beiden Seiten, aber kein deutlich gerichteter langer Nachlauf. `images/wind_x.png`, `wind_z.png` und `results/checks.json` zeigen die Rechnung.

**Annahme:** Das reine Potentialmodell enthält keine Impulsträgheit, Ablösung oder Turbulenz. Der Befund ist eine Modellgrenze. Mehr Druckdurchläufe ersetzen diese fehlenden Regeln nicht.

## 4. Nach einer Änderung nur die Umgebung

**Annahme:** Weltänderungen werden in drei festen Phasen bearbeitet: höchstens 4.096 Feinvoxelprüfungen, 32 Grobzellenaufbauten oder 512 Flächenkandidaten je Schritt. Danach folgen 128 örtliche Druckdurchläufe in Portionen von 8.192 Grobzellkandidaten. Karte und Übergabe besuchen höchstens 1.024 Zellen je Schritt. Auch übersprungene Kandidaten zählen. Kapazitäten werden vorher reserviert; Weltvektoren werden im Änderungsschritt nicht umkopiert.

**Gerechnet:** Das durchgehende Ostwandloch ist 0,5 × 0,5 m groß und durchstößt 0,5 m Wand: 64 entfernte Voxel, acht betroffene Grobzellen. Haus A wird oberhalb des Bodens entfernt: 61.920 Voxel, 3.094 Grobzellen; Fundamente bleiben. Der ursprüngliche lokale Neuaufbau liefert exakt dieselbe Belegung, Mengen, Reste und Verbindungen.

**Gerechnet:** Nur die folgenden Potentialbereiche werden verändert; außerhalb ändern sich **null** Potentialwerte und **null** Kanten ohne Patchkontakt. Die volle Kontrolle rechnet getrennt weitere 4.096 Durchläufe, außerhalb der örtlichen Laufzeit.

| Änderung | Rand um Eingriff | Nachgerechnete Grobzellen | Anteil am Raster | Topologie fertig | Windauftrag fertig |
|---|---:|---:|---:|---:|---:|
| Wandloch | 4 m | 4.536 | 0,87 % | 0,05 s | 2,43 s |
| Haus weg | 4 m | 22.968 | 4,38 % | 2,65 s | 10,53 s |
| Wandloch, Gegenlauf | 8 m | 25.432 | 4,85 % | 0,05 s | 8,68 s |

**Gerechnet:** Prozente in diesem Abschnitt: 100 × RMS der Vektordifferenz / RMS der vollen Geschwindigkeit, jeweils auf denselben Zellen. Der kleine Lochbereich schneidet den Raum ab. Im unveränderten Messkasten A-EG beträgt der Vektor-RMS-Fehler gegenüber der vollen Rechnung **48,14 %**, mit größerem Rand noch **35,17 %**. Auf exakt denselben Zellen des ursprünglichen 4-m-Patches verbessert er sich von **6,55 auf 5,14 %**. Unterschiedlich große Patchmittel würden den Gewinn überschätzen.

**Gerechnet:** Die lokalen Grenzkanten erzeugen erhebliche Quellen und Senken im Luftfluss. Divergenz-RMS im äußeren Zellring: **0,154/s** beim kleinen Lochbereich und **0,660/s** nach Hausentfernung. Die volle Kontrolle liegt dort bei ungefähr 0,0004/s. Der größere Lochbereich senkt seinen äußeren Ring auf 0,0126/s, hat nach den festen 128 Durchläufen innen aber noch 0,0115/s. Er ist nicht vollständig ausgeglichen. Größter Vektorfehler beim Loch: 3,886 m/s, mit großem Rand 2,823 m/s. Nach Hausentfernung: 0,673 m/s. Belege: `events_analysis.json`, `full_control.json`, `local_error.png`.

**Annahme:** Für einen Einbau muss die Nachrechnung über einen fest abgeschnittenen Rand hinaus fortgesetzt werden können oder ihre Randflüsse müssen passend erhalten werden. Ein größerer fester Kasten allein reicht in dieser Probe nicht.

## 5. Grundnebel bleibt Grundnebel

**Annahme:** Gespeichert und transportiert wird nur die Abweichung δ von einem konstanten Hintergrund. Der Hintergrund beträgt hier 1.024 Einheiten je wirksamem Volumenanteil. Positive und negative Abweichungen liegen getrennt in zwei ganzzahligen Konten. Der Außenwert der Abweichung ist null. Bei δ = 0 gibt es keine aktive Nebelmenge und damit keine Nebeltransporte.

**Gerechnet:** Zwei Läufe zu je 3.600 Schritten mit wiederholten Winddrehungen: jede Nebelabweichung bleibt null, die rekonstruierte Grundmenge bleibt 30.792.717.312 Einheiten. Größter örtlicher Fehler: **0 %**, gegenüber den belegten **+11,74 %** der früheren Referenz. Dieser Gewinn entsteht durch die Zustandsdarstellung, nicht durch einen inzwischen exakt quellenfreien Wind.

**Gerechnet:** Zusätzlich wurden ein positiver und ein negativer Fleck mit je 3.047.424 Einheiten 20 s bewegt. Jede Teilbilanz schließt exakt. Kleinste Dichte: 49,9954 % des Hintergrunds, ohne Abschneiden. Das ist keine allgemeine Positivitätsgarantie für beliebige Nebellöcher.

## 6. Rauchfahne nach 5 und 20 Sekunden

**Annahme:** Die Rauchquelle liegt in der Straße bei `(17,25; 2,25; 9,25) m`. Wie in Luftraster 1 speist sie 300 Schritte lang je 65.536 Einheiten ein und endet dann. Der ursprüngliche Nachbarausgleich und Zerfall bleiben erhalten. Davor kommt konservative Windadvektion über dieselben offenen Verbindungen. Jeder Transfer wird genau einmal abgezogen und addiert; ausgetretener Rauch wird im Randkonto geführt. Kein Auftrieb.

**Gerechnet:** `images/smoke_5s_20s.png` enthält beide verlangten Zeitpunkte, als Säulensumme und waagrechten Schnitt bei 2,25 m, mit gemeinsamer logarithmischer Skala. Es sind Datenschnitte, keine Enginebilder. Der Rauchschwerpunkt wandert in X von 23,18 m nach 5 s auf 54,09 m nach 20 s. Die Fahne reicht am Ende bis an den offenen Rand bei 64 m. Nach 5 s sind 18.960.386 Einheiten im Raster.

**Gerechnet:** Bilanz nach 20 s:

| Konto | Einheiten |
|---|---:|
| Eingespeist | 19.660.800 |
| Noch im Raster | 8.433.021 |
| Über den Rand ausgetreten | 7.048.163 |
| Ausgedünnt | 4.179.616 |
| Bilanzfehler | **0** |

**Gerechnet:** Die Bilanz stimmt in jedem Schritt und in beiden Wiederholungen. Größter advektiver Abflussanteil bei diesem konstanten Wind: 0,6023 der Menge; der zusätzliche Mengenbegrenzer greift nie.

## 7. Zeiten, Speicher und Wiederholung

**Belegt:** Native Messung auf geteiltem AMD EPYC 9V74, Linux, g++ 14.2.0 mit `-O3`, ein Thread. Messläufe nacheinander. Gemessen wird der Update-Kernel, bei Rauch einschließlich Quelle, Transport, Mischung, Zerfall und Randkonto. Ausgenommen sind Anfangsaufbau, Hashbildung, CSV, Bilder, Diagnose und volle Kontrolllösungen. Last und Seriendauer: `environment.json`. Kein Zielgerät, kein WASM.

**Gerechnet:** Wandzeit je Schritt in ms, Spannweite der zwei endgültigen Läufe. Schlechteste Sekunde = größtes Mittel über 60 aufeinanderfolgende Schritte:

| Fall | Mittel | Schlechteste Sekunde | Längster Schritt |
|---|---:|---:|---:|
| Drehung, 180 Schritte | 0,024 bis 0,030 | 0,063 bis 0,080 | 0,197 bis 0,233 |
| Wandloch, 4 m Rand | 0,153 bis 0,183 | 0,293 bis 0,350 | 0,559 bis 1,299 |
| Haus weg, 4 m Rand | 0,317 bis 0,412 | 0,613 bis 0,789 | 1,970 bis 3,121 |
| Wandloch, 8 m Rand | 0,467 bis 0,543 | 0,637 bis 0,794 | 1,642 bis 3,322 |
| Windkarte und Rauch | 4,938 bis 5,966 | 11,249 bis 12,827 | 38,347 bis 52,609 |

**Gerechnet:** Die 1-ms-Vorgabe wird bei der Drehung eingehalten, bei Weltänderungen nicht durchgehend. Die größte endgültige reine Thread-CPU-Zeit eines Windänderungsschritts beträgt 3,318 ms; die Spitzen sind nicht als reine Wartezeit herausgerechnet. Auch frühere Messungen mit größeren Spitzen liegen unter `pilot_before_local_cache_fix/` bei. Rauch benötigt weiterhin eine eigene Optimierung.

**Gerechnet:** Reservierter Speicher der Stadt: 104,86 MiB Geometrie einschließlich 32-MiB-Feinweltkopie, 16,00 MiB Windkarten und 37,60 MiB Skalar-Arbeitsfelder, zusammen **158,46 MiB**. Größte Prozessspitze der beiden Rauchläufe einschließlich Diagnostik: **174,40 MiB**. Reserven und inaktive Geometrieplätze sind mitgezählt.

**Gerechnet:** **Sieben Laufpaare** liefern bytegleiche vollständige Endzustände: Drehung, Rauch, Grundnebel, Nebelflecken, Loch, Haus und großes Lochgebiet. Verglichen sind Geometrie, Mengen, Reste, Nachbarn, Potentiale und Kartenpuffer. Über **14.958** Schritte stimmen außerdem alle protokollierten Werte außer Zeiten. Tickhashes sind Teilprüfungen und kein vollständiger Bytevergleich jedes Zwischenzustands. `validation.json` enthält Größen und SHA-256. Der Test „Drehung, dann örtliche Änderung“ besteht in jedem Schritt.

[S]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/c58ba96fe732c12e2ee3eea1e654b04ba7eb9a69/docs/hestia/engine-v2/STAND.md
[R]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/35712c1737fa0ed7296dc92e63607d093fd16096/Luftraster_Rauch
[W]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/35712c1737fa0ed7296dc92e63607d093fd16096/Luftraster_Wind

## Nicht gemacht

**Belegt:** Kein Engine-, Rust-, WASM-, WebGPU- oder Zielgerätelauf. Kein Profil für beliebig viele gleichzeitige Eingriffe, kein Schließen von Öffnungen, keine bewegten Trümmer, kein Speicher-/Ladevertrag. Rauch während eines Weltumbaus, geänderter Hintergrundnebel und beliebig tiefe Nebellöcher sind nicht geprüft. Keine Wirbelablösung, echte Turbulenz, thermischer Auftrieb oder physikalische Kalibrierung. Keine Behauptung, dass feste Arbeitszahlen eine harte Millisekundengrenze auf allen Geräten garantieren.
