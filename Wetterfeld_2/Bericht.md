# Hestia · Wetterfeld 2 · Klima einstellen, runde Eingriffe

**Belegt:** Auftrag und Projektstand: E9, E10 und Eintrag „Wetterfeld“, gelesen am 03.12.2026 auf Commit `c58ba96f`. Ausgangspaket: `Wetterfeld/` auf Berichte-Commit `35712c17`. [S1, S2]

**Annahme, Kennzeichnung:** Belegt = Vorgaben/Quellen; gerechnet = Codebefund, Rechnung oder Bildprüfung; Annahme = gewählte Regel/Spielwert. Die Kennzeichnung vor einer Tabelle gilt für alle Werte.

## 1. Ergebnis

**Gerechnet:** Alle drei Profile treffen bei jedem der 20 Startwerte die Regenziele: je 30 Tage ohne Eingriffe am Ort `(0,0)`, somit 600 Tage je Profil. Zwei Prozesse und die unabhängige C++-Gegenrechnung liefern gleiche Werte. Runde und ovale Eingriffe mit weichem Rand und Drift sowie Außenwerte für den 64-m-Kern sind ausführbar. [D1–D5]

**Gerechnet:** Erhalten bleiben globales Feld, 250-m-Zellen, Minutenstützen, Raum-/Zeitmischung und sieben Kanäle mit 14 Byte. Geändert werden Rauschableitung, Profilparameter, Eingriffsmaske und Flautenanzeige. Die Funktion bleibt rein. [D4]

**Gerechnet:** v1 ergibt bei denselben 20 Startwerten und 30 Tagen **51,51 % Regenzeit und 60,93 mm/Tag** im Mittel; Bereiche 49,48 bis 53,32 % und 56,84 bis 69,26 mm/Tag. Der Regenüberschuss ist nachgestellt. [D1]

## 2. Klima einstellen und messen

**Annahme:** Das Profil gehört zur Modellversion: `hestia-weather-integer-v2/temperate-1`, entsprechend `dry-1` oder `humid-1`. Parameteränderungen brauchen eine neue Version. Zustand: Version, Startwert, Tick und sortiertes Log. Ort und Höhe sind Abfrageparameter. Kamera, Rechneruhr und Aufrufreihenfolge beeinflussen nichts. [D4]

**Annahme:** Die Schwelle steuert vor allem die Häufigkeit, der Faktor die Stärke. Am Naturknoten gilt mit Feuchte `m`, Schwelle `T` und Verstärkung `G`:

```text
e = max(m-T, 0)
Regenrate = min(floor(e*e*G/1 000 000), 60 000) µm/h
```

**Annahme:** Parametersätze für Regen, Wolken, Nebel und Gewitter; vollständige Formeln im Datenvertrag. Es sind Spielprofile ohne reale Klimadaten. [D4]

| Profil | T | G | Wolkenversatz | Nebelschwelle | Gewitter von/bis |
|---|---:|---:|---:|---:|---:|
| gemäßigt | 6580 | 3306 | 0 | 4300 | 6600/7800 |
| trocken | 8070 | 17786 | 900 | 7650 | 8070/9200 |
| feucht | 5860 | 2890 | -500 | 3700 | 6300/7500 |

**Gerechnet:** Acht getrennte Startwerte dienten der Regeneinstellung. Danach wurden die Parameter eingefroren und alle 20 vorab festgelegten Prüfstartwerte ausgewertet. Keiner wurde ersetzt. Eine spätere Änderung nur am trockenen Nebelwert ließ alle 60 Regensummen und Regenzeiten exakt gleich. Ablauf und alte Werte sind erhalten. [D1]

**Gerechnet:** „Regenzeit“ zählt jeden Tick mit `rain_um_h > 0`, auch 0,001 mm/h, nach Raum- und Zeitmischung. Je Reihe werden 43.201 Minutenstützen berechnet. Die Zwischenticks werden aus der tatsächlichen Ganzzahlformel exakt summiert und gezählt. Das erfasst 155.520.000 Ticks je Reihe; der letzte Stützwert zählt nicht zusätzlich. [D1]

**Gerechnet:** Die Regenhöhe ist `Summe aller Tickraten / 216 000 000` in mm. Eine unabhängige Probe hat 2.838 Paare von Minutenendwerten mit insgesamt 10.216.800 einzeln berechneten Tickraten verglichen: alle Summen und Regenzeiten stimmen. Das einfache Zählen nasser Minuten hätte beim feuchten Profil bis zu 0,658 Prozentpunkte Fehler ergeben. [D1, D3]

## 3. Ergebnisse aller Startwerte

**Gerechnet:** Mittel und Spannweite über je 20 Startwerte. Die Ziele sind gemäßigt 8 bis 12 % und 2 bis 4 mm/Tag, trocken unter 1 %, feucht 20 bis 30 % und 8 bis 15 mm/Tag. Für die trockene Regenmenge gab der Auftrag keine Grenze vor. [D1]

| Profil | Regenzeit Mittel % | Bereich % | Menge Mittel mm/Tag | Bereich mm/Tag | Startwerte im Ziel |
|---|---:|---:|---:|---:|---:|
| gemäßigt | 10,43 | 9,56 bis 11,58 | 2,893 | 2,385 bis 3,558 | 20/20 |
| trocken | 0,39 | 0,25 bis 0,57 | 0,118 | 0,033 bis 0,226 | 20/20 |
| feucht | 25,69 | 24,19 bis 27,40 | 11,392 | 9,960 bis 13,096 | 20/20 |

**Gerechnet:** Einzelwerte, auf drei Nachkommastellen gerundet. R bedeutet Regenzeit in %, M mittlere Menge in mm/Tag. Ungekürzte Werte, Tickzahlen und ganzzahlige Summen stehen in `data/climate_30days.csv`. [D1]

| Startwert | gemäßigt R | M | trocken R | M | feucht R | M |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 10,925 | 3,044 | 0,352 | 0,226 | 26,666 | 11,915 |
| 1 | 9,829 | 2,618 | 0,365 | 0,140 | 25,666 | 10,585 |
| 2147483647 | 11,118 | 3,518 | 0,567 | 0,195 | 25,441 | 12,774 |
| 1064047248 | 10,148 | 2,639 | 0,318 | 0,105 | 24,834 | 10,726 |
| 1510733705 | 10,600 | 2,989 | 0,361 | 0,070 | 24,640 | 11,646 |
| 964318094 | 9,561 | 2,385 | 0,311 | 0,066 | 24,190 | 9,960 |
| 1818167215 | 10,222 | 2,493 | 0,269 | 0,082 | 26,373 | 10,707 |
| 2032650172 | 10,916 | 3,089 | 0,427 | 0,177 | 25,897 | 11,954 |
| 1815315269 | 10,510 | 3,049 | 0,450 | 0,157 | 25,060 | 11,742 |
| 1347164826 | 11,575 | 3,558 | 0,565 | 0,112 | 27,401 | 13,096 |
| 228487115 | 10,397 | 3,036 | 0,404 | 0,192 | 26,081 | 11,668 |
| 344433576 | 10,548 | 3,304 | 0,527 | 0,178 | 26,312 | 12,124 |
| 1301155521 | 10,243 | 2,990 | 0,448 | 0,169 | 24,968 | 11,367 |
| 943801958 | 10,561 | 2,701 | 0,272 | 0,042 | 26,773 | 11,184 |
| 807550375 | 10,477 | 2,972 | 0,355 | 0,072 | 25,941 | 11,697 |
| 59200084 | 9,653 | 2,436 | 0,247 | 0,044 | 24,782 | 10,242 |
| 1017894397 | 10,883 | 2,785 | 0,337 | 0,047 | 25,697 | 11,540 |
| 1863017202 | 10,632 | 3,091 | 0,475 | 0,108 | 26,880 | 11,867 |
| 959122755 | 9,838 | 2,472 | 0,295 | 0,033 | 24,764 | 10,347 |
| 976306112 | 9,871 | 2,695 | 0,383 | 0,148 | 25,506 | 10,708 |

**Annahme:** Diese Prüfung bestätigt die gewählten Spielwerte für die genannten Startwerte, den Ort und den Zeitraum. Sie garantiert die Grenzen nicht für jeden beliebigen Ort, Startwert oder längeren Zeitraum.

## 4. Gewitter und Morgennebel

**Annahme:** Gewitter braucht genügend Feuchte und Konvektion. Der Nebel folgt weiterhin dem Fenster 02 bis 09 Uhr, mit voller Tageszeitwirkung von 05 bis 06 Uhr; Wind, Wolken und Höhe schwächen ihn ab. Es entstehen keine Blitzereignisse. [D4]

**Gerechnet:** Zusatzmessung in Minutenwerten: Gewitter ab Stärke 1000/10000; Nebel ab β=0,001 m⁻¹, draußen am Boden. Dies sind Auswerteschwellen, keine meteorologischen Beobachtungsdefinitionen. [D1]

| Profil | Gewitterzeit Mittel % | Nebelzeit Mittel % |
|---|---:|---:|
| gemäßigt | 2,616 | 13,558 |
| trocken | 0,055 | 0,464 |
| feucht | 4,360 | 16,506 |

**Gerechnet:** Der erste trockene Nebelwert ergab 6,711 % Nebelzeit. Ziel für seltenen Wüstennebel: höchstens 1 %. Nur an den ursprünglichen acht Einstellstartwerten wurde Schwelle 7650 gewählt, Ergebnis 0,494 %. Mit den bisherigen 20 Prüfstartwerten: 0,259 bis 0,627 %, Mittel 0,464 %. Dieser Nebelnachtest nutzt somit bereits bekannte Startwerte. [D1]

## 5. Runde Eingriffe und Rauschen

**Gerechnet:** `max(abs(dx),abs(dz))` erzeugt das v1-Quadrat. v2 benutzt eine gedrehte Ellipse mit zwei Halbachsen; gleiche Halbachsen ergeben einen Kreis. Eine glatte Rampe über dem quadrierten normierten Radius verbindet die volle Innenfläche weich mit dem Außenrand. Außerhalb gilt Gewicht null. [D4]

**Annahme:** Randzone mindestens 250 m, Zeitrampen mindestens eine Minute. Eine rationale Drehung wie `(3,4,5)` ersetzt Sinusberechnungen. Reihenfolge und Grenze von 64 Befehlen bleiben. [D4]

**Gerechnet:** Das Driftbit lässt die Mitte seit dem Start mit dem bestehenden Höhenwind wandern: 3 m/s nach x und 0,9 m/s nach z. Nach einer Stunde sind das 10,8 und 3,24 km. Andere Befehle bleiben ortsfest. Die Karte `03_eingriffe_und_drift.png` zeigt Quadrat, Kreis und gedrehtes Oval nach 5, 15 und 25 Minuten auf demselben klaren Ausgangsfeld. Die gezeichnete Wirkung wurde direkt gegen die tatsächliche Befehlsanwendung geprüft. [D3, D4]

**Gerechnet:** Je Feld werden zwei gedrehte Gradientenfelder 3:1 gemischt. Grundskalen, Perioden, Hash, Ganzzahlregeln und Höhenwind bleiben; der zweite Anteil hat halben Abstand und halbe Periode. Aufwand: 64 statt 32 Eck-Hashes je Naturknoten. [D4]

**Gerechnet:** `01_naturvergleich.png` zeigt vorher/nachher bei demselben Startwert, Ausschnitt und den vorab gewählten Zeiten 00, 07, 10 und 20 Uhr. Alle Bilder benutzen feste Farbskalen. Die großen achsenparallelen Blockzüge aus v1 treten in diesen vier v2-Karten nicht mehr hervor. `02_rauschform_und_raster.png` zeigt zusätzlich echte Abfragen im Abstand von 62,5 m. Die Darstellung glättet nicht nachträglich; die bilineare Abfrage bleibt Teil des Modells. Die 250-m-Pixel sind bei entsprechender Vergrößerung weiterhin sichtbar. [D3]

**Annahme:** Vier Karten beweisen keine Richtungsfreiheit für alle Fälle. v2 erzeugt bei gleichem Startwert anderes Wetter; alte Aufzeichnungen müssen v1 behalten.

## 6. Flaute ohne springenden Richtungspfeil

**Gerechnet:** Die bisherige Normierung macht aus nur 1 cm/s bereits einen vollen Richtungspfeil. Bei einem Vorzeichenwechsel durch null springt er. Die neue Ausgabe gewichtet die Richtung weich: bis 25 cm/s neutral `(0,0)`, zwischen 25 und 100 cm/s zunehmend sichtbar, ab 100 cm/s vollständig normiert. Die physikalischen Windkomponenten und die Stärke bleiben unverändert. Kein zuletzt gelesener Winkel wird gespeichert. [D3, D4]

**Gerechnet:** Synthetischer Wechsel von -150 bis +150 cm/s mit 1 cm/s je Schritt: größter Anzeigesprung 32767 → 655 Q15-Einheiten. Bis 25 cm/s exakt null. Vergleich: `05_windrichtung_bei_flaute.png`. [D3]

**Annahme:** Unterhalb 1 m/s sind diese Werte ein gewichteter Anzeigepfeil, keine Einheitsrichtung. Der Empfänger darf sie nicht erneut normieren. Bei Windstille bleibt ein physikalischer Winkel undefiniert; eine feste Kompassrichtung wird nicht erfunden.

## 7. Außenwerte am 64-m-Kern

**Gerechnet:** `boundary_values` liefert an beliebigen Weltpunkten und Ticks die vier Werte `(Wind x, Wind z, Nebel β, Regenrate)`. Einheiten: cm/s, cm/s, 10⁻⁶ m⁻¹ und µm/h. `core_boundary` fragt pro Kernseite 128 Flächenmitten mit 0,5 m Abstand ab. Der Löser kann dies je Höhe wiederholen und Ober-/Unterseite direkt abfragen. Die großräumige vertikale Windkomponente ist im Versuch null. [D4]

**Annahme:** β bezeichnet optische Nebeldichte, kein Wassergewicht. Geländeabstand und Außenraumanteil stammen aus dem Luftraster. Nebel wird nur bei einströmender Luft über offene Ränder übernommen. Regenrate geht zum Regenschattenmodell; sie darf nicht auf jeder Kernseite als zusätzlicher Wassereintrag gezählt werden. Räume, Rauch und lokale Strömung werden hier nicht überschrieben.

**Gerechnet:** `04_kernrand_zeitreihe.png` zeigt vier Seitenmitten über einen Tag. Nachbarkerne liefern an 128 gemeinsamen Randpunkten zu sechs Zeiten gleiche Werte. Verschiedene Seiten dürfen sich unterscheiden. Größte Tickänderung am geprüften Minutenwechsel: `(1,1,0,1)` in den Vertragseinheiten. [D3]

## 8. Wiederholung und C++

**Gerechnet:** Zwei getrennte Python-Prozesse haben **442.515.117 Bytes** unmittelbar verglichen: identisch. Enthalten sind sämtliche 2.592.060 Minutenstütz-Abfragen der 60 Klimareihen, zusätzlich ein ganzer Tag mit 5.184.000 echten 60-Hz-Abfragen samt Eingriffen, Richtung und Außenwerten am Punkt `(32 m,0)` in 2 m Höhe, ferner Karten und Kernränder. Die große Vergleichsdatei wird nach der Prüfung gelöscht und kann neu erzeugt werden. [D2]

**Gerechnet:** SHA-256 des direkt verglichenen Stroms:

`4e25801ae5701c8041997c6403731255cd3a8a844cc898b53e0728dd68f30022`

**Gerechnet:** Die unabhängigen C++17-Gleichungen stimmen in **19.991 Prüffällen mit 174.345 Ganzzahlwerten** überein. Dazu kommen 10.070 unabhängig gepackte 14-Byte-Zellen, insgesamt 140.980 Byte. Geprüft sind alle Profile, Rauschen, negative und maximale Orte/Zeiten, Kreis/Oval, Drift, Überlappungen, 64 Befehle, Flaute, Nebel und Außenwerte. Zwei native Läufe vorwärts und einer rückwärts ergeben nach Zuordnung dieselben Werte. Der Überlaufprüfer meldet keinen Fehler. [D5]

**Gerechnet:** 19 Vertragsprüfungen bestehen, etwa zu künftigen Befehlen, Speicherung, Abfragereihenfolge und unveränderlichen Zielen. Zustand mit zwei Befehlen: 620 JSON-Bytes. Prüfstand: Python 3.12.16, NumPy 2.3.5, GCC 14.2.0, Linux x86_64. [D2, D4, D5]

## 9. Belege und Lieferung

- **Belegt [S1]:** [STAND.md, gelesener Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/c58ba96fe732c12e2ee3eea1e654b04ba7eb9a69/docs/hestia/engine-v2/STAND.md), E9, E10, Wetterfeld.
- **Belegt [S2]:** [Ausgangspaket Wetterfeld](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/35712c1737fa0ed7296dc92e63607d093fd16096/Wetterfeld); genaue Quell- und Archivprüfsummen in `data/source_context.json`.
- **Gerechnet [D1]:** `data/climate_30days.csv/.json`, `climate_baseline.csv/.json`, `calibration_*`, `climate_replay.json`; Rechenweg `code/run_climate.py`.
- **Gerechnet [D2]:** `data/replay_metrics.json`; vollständiger Wiederholungslauf `code/run_replay.py`.
- **Gerechnet [D3]:** fünf PNGs in `maps/`, `data/visual_samples.npz`, `visual_metrics.json`; Darstellung und unabhängige Integrationsprobe in `code/plot_results.py`.
- **Gerechnet [D4]:** `code/weather.py`, `climate.py`, `weather_v1.py`, `test_weather.py`; `data/tests.txt`, Datenverträge, `README.md`.
- **Gerechnet [D5]:** `code/weather_native.cpp`, `crosscheck_native.py`; `data/native_comparison.json`, `native_requests.txt`, `native_results.txt`.

**Gerechnet:** `Hestia_Wetterfeld_2_2026-12-03.zip` enthält Bericht, Code, Rohdaten, Karten und `MANIFEST.sha256`. Nur Bericht und ZIP werden nach `Wetterfeld_2/` geschrieben.

## Nicht gemacht

**Gerechnet, Umfangsgrenze:** Kein Einbau in Hestia, kein Rust/WASM- oder Browserlauf, keine Messung auf den Zielgeräten, keine harte Laufzeitabnahme und keine Netzwerkanbindung. Der C++-Vergleich umfasst eine endliche Fallmenge auf einem Linux-Rechner, nicht alle denkbaren Eingaben; JSON-Lader, Kernrand-Geometrie und unveränderte Wolkenschatten sind nicht zusätzlich in C++ portiert.

**Annahme, offen:** Keine reale Atmosphäre, Jahreszeiten, Topografie, Temperatur- oder Wasserbilanz. Keine Wetterrückwirkung aus Boden oder Feuer. Keine Prüfung aller Orte und Startwerte. Keine allgemeine Garantie blockfreier Darstellung auf jeder Vergrößerung und keine WebGPU-Bildabnahme. Keine gespeicherte Windrichtung während völliger Flaute.

**Gerechnet, Umfangsgrenze:** Kein Luftraster-Löser, kein Nebeltransport durch Türen, keine Regenabschattung, keine Wasserbilanz am Kernrand, keine Blitze und kein Donner. Die früheren Wolkenschatten-Näherungen bleiben unverändert. Die zwei vollständigen Tickläufe prüfen einen Ort und ein Profil; die 60 Klimareihen prüfen alle Minutenstützen und integrieren deren Regenausgabe exakt über die Zwischenticks.
