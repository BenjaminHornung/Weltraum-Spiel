# Hestia: Wetterfeld, ein Zustand für alle Wirkungen

**Belegt:** Grundlage ist STAND.md mit E9, E10 und „Nebel, Wolken und wandernde Sonne“, gelesen am 02.12.2026, Commit `302f9d43996f9c960d70ea1f4c636e2efd7051ae`. [S1]

**Kennzeichnung:** **Belegt** = Projektstand. **Gerechnet** = Code, Rechnung oder ausgeführter Versuch. **Annahme** = Vorschlag oder gesetzter Spielwert.

## 1. Ergebnis

**Gerechnet:** Ein global adressiertes, ganzzahliges Wetterfeld liefert gemeinsam Bewölkung, Wolkenunterkante, Regen, Nebelneigung, Grundwind und Gewitterstärke. Zwei getrennte Prozesse haben einen vollständigen Spieltag berechnet. **395.448.032 unmittelbar verglichene Bytes stimmen überein.** Die Lieferung enthält Datenvertrag, ausführbaren Python-Code, eine unabhängige C++-Naturrechnung, drei Kartenbilder und Rohdaten. [D1–D4]

**Annahme:** Dieses Steuerfeld eignet sich als Grundlage für Hestia. Die örtlichen Systeme lesen dieselben Werte und berechnen ihre Wirkung im Welt- oder Luftraster. Die Wetterzahlen sind Spielparameter ohne meteorologische Kalibrierung.

**Belegt:** E9 trennt Weltgeschehen von Geräteleistung und Darstellung. E10 nennt übertragbare Zustände und eine gemeinsame Bauart mit SIMD. Der frühere Nebelversuch kennt keine Wände; ein gemeinsames Luftraster ist Leitgedanke des Planers. [S1]

## 2. Zustand und Datenvertrag

**Annahme:** 64 × 64 Zellen mit 250 m Abstand bilden ein **16 × 16 km großes Fenster**. Globale Zellnummern erlauben Abfragen außerhalb, ohne umlaufenden Rand. Beim Verschieben bleiben dieselben Weltpositionen gleich. Das feine 64-m-Gebiet ist davon unabhängig.

**Annahme:** Eingabe: `(Modellversion, Startwert, Spieltick, sortiertes Befehlslog)`. Ein Tick dauert 1/60 Spielsekunde. Die Rechneruhr dient nur der Messung. Koordinaten sind ganze Zentimeter, auch negativ. Probe: Startwert `20261202`, Fenster und Beobachter bei `(0,0)`.

**Annahme:** Sieben Kanäle je Zelle: Die Windkomponenten tragen Richtung und Stärke; Gewitter erhält einen zusätzlichen Wert.

| Kanal | Speicherung | Einheit und zugelassener Bereich |
|---|---|---|
| Bewölkung | u16 | 0..10000, entspricht 0..100 % |
| Wolkenunterkante | u16 | 400..3000 m über festem Weltnull |
| Regenrate | u16 | 0..60000 µm/h, entspricht 0..60 mm/h |
| Nebelneigung | u16 | 0..10000 |
| Wind x, Wind z | je i16 | je −3000..3000 cm/s |
| Gewitterstärke | u16 | 0..10000 |

**Gerechnet:** **14 Byte je Zelle**, 56 KiB je Feld, 112 KiB für zwei Zeitstützfelder. Niederwertiges Byte zuerst, ohne Auffüllbytes, z außen, x innen. Einzelheiten stehen in `DATENVERTRAG.md`. Der übertragbare JSON-Zustand mit zwei Befehlen braucht 482 Byte; die Raster sind daraus berechenbar. [D1, D4]

## 3. Wandern und Ändern ohne Gerätezufall

**Annahme:** Vier räumlich und zeitlich geglättete Zahlenfelder liefern großräumige Feuchte, kleinere Strukturen, Nebelneigung und Konvektion. Ihre Stützabstände sind 8, 2, 5 und 3 km; die Zeitabstände 6, 2, 4 und 3 Stunden. Ein fester Höhenwind verschiebt die Muster mit x=3 m/s und z=0,9 m/s. Der Grundwind am Boden folgt eigenen Regeln.

**Gerechnet:** Ein Hash aus Startwert, globalem Ort, Zeitblock und Kanalnummer ersetzt den veränderlichen Zufallsgenerator. Die Abfragereihenfolge ist gleichgültig. Vier Zahlenfelder mit je acht Eckwerten kosten 32 Hashauswertungen je Wetterstützzelle. [D4]

**Annahme:** Stützwerte entstehen an vollen Spielminuten. Für jeden benötigten Tick zuerst x, dann z zwischen vier Zellmittelpunkten mischen, danach die zwei Zeitstützwerte. Diese enthalten nur Naturwerte; Eingriffe kommen erst beim tatsächlichen Tick hinzu.

**Annahme:** Mit `Q=65536` lautet die ganzzahlige Mischung `L(a,b,u)=floor((a*(Q−u)+b*u)/Q)`. Räumliches Rauschen und Befehlsrampen verwenden `S(u)=floor(u²*(3Q−2u)/Q²)`, mit u zwischen 0 und Q. Alle Zwischenwerte sind signed 64 Bit; jede Division rundet gegen minus unendlich. Ein Rust-Port muss diese Rundung ausdrücklich übernehmen. Die normale vorzeichenbehaftete Division reicht bei negativen Werten nicht.

**Gerechnet:** **296 Prüfvektoren mit 2072 Kanalwerten** stimmen zwischen C++ und Python überein, einschließlich negativer Gitterkanten, Minutenwechsel und größter zugelassener Orte und Zeiten. Die Überlaufprüfung meldete keinen Fehler. Beide Rechenwege liefen auf demselben Linux-Rechner. Rechengrenzen stehen im Datenvertrag. [D3, D4]

**Annahme:** Klar, bewölkt, Regen, Gewitter und Morgennebel bezeichnen Wertebereiche. Regen wächst aus Feuchteüberschuss, Gewitter zusätzlich aus Konvektion. Wind, Wolkenbasis und Regen verändern sich gemeinsam. Faktoren und Schwellen sind Spielwerte.

## 4. Was an einem Ort folgt

**Annahme:** **Grundwind:** x/z-Komponenten sind der Außenrand für das lokale Windmodell. Stärke: ganzzahlige Quadratwurzel; Richtung: normierter Ganzzahlvektor, bei Windstille null. Häuser lenken den Wind erst im Hindernismodell um.

**Annahme:** **Regen:** Die Rate gilt über einer waagerechten Fläche. Der Empfänger führt bei der Umrechnung in Wassermenge einen ganzzahligen Rest mit. Dächer und Abfluss gehören zum Regen- und Wassermodell; das Wetterfeld ist kein Wasservorrat.

**Annahme:** **Nebel:** Neigung, Morgenfenster, Wind, Bewölkung, Außenraumanteil und Geländehöhe bestimmen einen Extinktionskoeffizienten in `10^-6 m^-1`. Morgenfenster: Anstieg 02 bis 05 Uhr, voll bis 06 Uhr, Abfall bis 09 Uhr. Über 80 m über Gelände ist der Bodennebel null. Der Beobachter steht im offenen Außenraum.

**Gerechnet:** Außenraumanteil null ergibt keinen direkten Nebeleintrag. Der Anteil muss aus der Welt kommen; Transport durch Türen übernimmt das Luftraster. Getestet ist die Übergabe, kein Haus. [D4]

**Annahme:** **Wolkenschatten:** Acht Höhenlagen von 500 bis 4000 m werden sonnenwärts abgetastet. Jede Quelle fragt das globale Wetter am eigenen Ort ab. Unterkante und 1000 m Dicke bestimmen die weich begrenzte Schicht. Anteilig über dem Boden liegende Lagen und schräge Weglänge zählen mit. Acht positive rationale Abschwächungen werden in Höhenreihenfolge multipliziert.

**Belegt:** Der Projektstand nennt für 2000 m Wolkenhöhe und 10° Sonnenhöhe einen Schattenversatz von rund 11,3 km. Ein zentriertes 16-km-Fenster reicht dafür bereits nicht aus. [S1]

**Gerechnet:** Die Probe fragt Wolkenquellen auch jenseits der 8-km-Fensterkante ab. Ein künstlicher Wolkenfall prüft die sonnenwärtige Richtung und eine Quelle außerhalb des Fensters. Nachts ist die direkte Sonnenstärke in allen 43.201 geprüften Sekundensätzen exakt null. [D2, D4]

**Annahme:** Die Sonne folgt einem ganzzahligen Demonstrationsbogen von 06 bis 18 Uhr. Am Horizont werden Reichweite begrenzt und direkte Sonne weich ausgeblendet. Die effektive Transmission steigt dabei auf 100 %; dieser Nachtwert hat keine optische Bedeutung. Schichtzahl und Abschwächung sind grobe Näherungen ohne geprüfte Lichtqualität.

## 5. Wetter durch Regel oder Spieler setzen

**Annahme:** Ein Befehl enthält eindeutige ID, Starttick, Einblendung, Haltedauer, Ausblendung, räumliche Mitte, zwei Abstände und sämtliche Zielwerte. Die Fläche ist ein Quadrat mit weichem Rand. Zeitrampen dauern mindestens eine Spielminute, der räumliche Übergang mindestens 250 m. Am Start, am Ende und am äußeren Rand ist das Gewicht genau null.

**Annahme:** Sortieren nach Starttick und dann ID. Jeder Befehl mischt sein Ziel in das bisherige Ergebnis. Bei gleichem Tick kommt die größere ID zuletzt; mit vollem Gewicht setzt sie ihr Ziel durch. Doppelte IDs und ein 65. Befehl werden zurückgewiesen. Die feste Loggrenze dieses Versuchs ist 64.

**Gerechnet:** `Weather.schedule` erlaubt nur zukünftige Spielticks. Laden stellt Version, Startwert, Tick und Log aus kanonischen Bytes wieder her. Reihenfolge, verspätete Befehle, Überlappungen und Speichern während eines Eingriffs sind getestet. Künftige Befehle ändern keine früheren Wetterwerte. [D4]

**Annahme:** Für späteren Mehrspielerbetrieb vergibt die zuständige Weltinstanz Tick und ID und verteilt denselben Datensatz. Ankunftszeit und Rechneruhr dürfen den Start nicht ersetzen. Der Versuch enthält keine solche Netzwerkzuständigkeit.

**Gerechnet:** Im Abnahmetag sind zwei Eingriffe enthalten: Befehl 10 von **12:00 bis 13:30**, davon je 30 Minuten Einblenden, Halten und Ausblenden, setzt innen 96 % Wolken, 28 mm/h Regen und 85 % Gewitterstärke. Befehl 11 von **18:00 bis 19:15** blendet einen ruhigeren, trockenen Zielzustand ein und wieder aus. Der quadratische Bereich um 13 Uhr stammt aus Befehl 10. Außerhalb dieser Einflüsse folgt das Wetter dem Startwert. [D1, D4]

## 6. Rechenversuch über 24 Spielstunden

**Gerechnet:** Beide Läufe starten in eigenen Python-Prozessen. Verglichen werden die Bytes unmittelbar, zusätzlich werden SHA-256-Werte gebildet. Die Laufzeitdaten werden getrennt geführt; sie steuern keine Entscheidung. Die vier exportierten Datendateien stimmen ebenfalls byteweise überein. [D1]

| Gerechneter Vergleich | Umfang je Lauf | Ergebnis |
|---|---:|---|
| Natur- und Befehlsfeld, 64² Zellen | 1441 volle Minutenstützen, 165.277.412 Byte einschließlich Kopf | bytegleich |
| Örtliches Wetter, Wind und Nebel | 5.184.001 Werte im 60-Hz-Takt, 228.096.520 Byte einschließlich Kopf | bytegleich |
| Örtlicher Wolkendurchlass und Sonnenwert | 86.401 Sekundenwerte, 2.074.100 Byte einschließlich Kopf | bytegleich |

**Gerechnet:** SHA-256-Werte stehen in `data/replay_metrics.json`. Der Feldvergleich prüft sämtliche Minutenstützen, dazwischen gilt die Interpolation samt Log. Alle 4.096 Zellen wurden nicht in jedem Zwischen-Tick neu berechnet. Die örtliche Wetterreihe wurde tatsächlich für jeden Tick gerechnet. [D1]

**Gerechnet:** Alle fünf geforderten Wetterlagen kommen am Beobachter vor. Der Morgennebel und das erste Gewitter entstehen bereits vor den gesetzten Nachmittagsbefehlen. Beispiele aus den Minutendaten: [D2]

| Spielzeit | Einordnung | Wolken | Regen | Grundwind | Nebel β |
|---|---|---:|---:|---:|---:|
| 00:00 | klar | 0 % | 0 mm/h | 0,92 m/s | 0 m⁻¹ |
| 04:00 | Morgennebel | 35,94 % | 0 mm/h | 1,63 m/s | 0,013215 m⁻¹ |
| 09:00 | bewölkt | 50,01 % | 0 mm/h | 0,64 m/s | 0 m⁻¹ |
| 10:00 | Regen | 88,31 % | 7,091 mm/h | 5,45 m/s | 0 m⁻¹ |
| 13:00 | gesetztes Gewitter | 96 % | 28 mm/h | 12,64 m/s | 0 m⁻¹ |

**Gerechnet:** Tageshöchstwerte am Ort: 30,365 mm/h Regen, 13,43 m/s Wind, 0,020026 m⁻¹ Nebel. Angebotene Regenhöhe insgesamt: **81,466 mm**. Der Prüftag ist sehr nass; Häufigkeit und Menge sind nicht an reale Klimadaten angepasst. [D1, D2]

**Gerechnet:** Größte Änderung zwischen benachbarten örtlichen 60-Hz-Ticks: Bewölkung 0,02 Prozentpunkte, Regen 0,002 mm/h, jede Windkomponente 0,01 m/s, Wolkenbasis 1 m und Nebel β 0,000067 m⁻¹. Der größte gemessene Sekundenschritt der effektiven Sonnen- beziehungsweise Wolkentransmission ist 0,58 Prozentpunkte. Quantisierung bleibt sichtbar, aber es gibt keine Umschaltung ganzer Wetterlagen. Die Richtungsanzeige kann bei nahezu stillstehendem Wind stark drehen; maßgeblich sind die kleinen Komponenten. [D1, D2]

**Gerechnet:** 19 Randfallprüfungen bestehen: unter anderem negative Orte, Zahlenbereiche, Windstille, Minuten- und Befehlsgrenzen, künftige Eingriffe, Laden, überlappende Fenster und Wolkenschatten. Drei PNGs zeigen sechs Tagesstände, den Stundenatlas von 0 bis 24 Uhr und die örtliche Zeitreihe. [D4]

## 7. Speicher und Rechenzeit

**Gerechnet:** Linux auf AMD EPYC 9V74, Python 3.12.16, NumPy 2.3.5, GCC 14.2.0; kein Hestia-Zielrechner. Messungen liefen nacheinander. Systemlast steht in den Rohdaten; eine stille Umgebung ist nicht zugesichert. [D1, D3]

| Gerechnete Größe | Ergebnis |
|---|---:|
| Zwei gepackte 64²-Zeitstützfelder | 112 KiB Nutzdaten |
| Zwei entsprechende Python-int64-Arbeitsfelder | 448 KiB, ohne temporäre Arrays |
| Vollständiger Versuch, Lauf A / B | 97,40 / 99,63 s |
| Höchster gemessener Prozessspeicher, A / B | 38,38 / 38,72 MiB |
| Python: neue Natur- und Befehlskarte, Median A / B | 3,24 / 3,31 ms |
| Python: längste solche Karte, A / B | 36,14 / 57,22 ms |
| C++: 64²-Naturkarte, 240 Messungen, Median / Maximum | 1,502 / 6,099 ms |
| C++: direkte Naturabfrage, 1000 Messungen, Median / Maximum | 1,953 / 15,824 µs |

**Gerechnet:** Die gesamte Python-Laufzeit enthält auch Lichtabfragen, Hashes, Bytevergleich beziehungsweise Dateischreiben und Datenexport. Der native Vergleich misst nur das Naturfeld, ohne Eingriffe, Nebel, Schatten, Serialisierung oder WASM. Seine Zeiten belegen deshalb keine vollständigen Engine-Schrittzeiten. [D1, D3]

**Annahme:** Beim Einbau zwei Naturstützfelder zwischenspeichern und die nächste Minute früh in festen Portionen vorbereiten, etwa 64 Zellen je Tick. Befehle erst örtlich einblenden. Globale Hash- und Schattenabfragen je feiner Voxelzelle vermeiden. Portionierung und Budget müssen im Rust/WASM-Kern gemessen werden.

## 8. Nachweise und Dateien

- **Belegt [S1]:** [STAND.md am gelesenen Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md), E9, E10, „Nebel, Wolken und wandernde Sonne“ sowie die sechs kleinen Folgeaufträge vom 02.12.
- **Gerechnet [D1]:** `data/replay_metrics.json`, `data/field_key_hashes.csv`, `data/checkpoint.json` im ZIP.
- **Gerechnet [D2]:** `data/local_minute.csv`, `data/hourly_maps.npz`, `data/analysis_summary.json`, Auswertung samt Schwellen in `code/analyze_results.py`, drei PNGs in `maps/`.
- **Gerechnet [D3]:** `data/native_comparison.json`, `data/native_vectors.csv`, `data/native_benchmark.json` und die C++-Quellen in `code/`.
- **Gerechnet [D4]:** `code/weather.py`, `code/run_experiment.py`, `code/test_weather.py`, `data/tests.txt`; Einheiten und Rechenfolge in `DATENVERTRAG.md`, Wiederholung in `README.md`.

## Nicht gemacht

**Gerechnet, Umfangsgrenze:** Kein Einbau in Hestia, kein Rust/WASM- oder Browserlauf, kein Test auf Ryzen 7950X3D oder Core Ultra 7 255H und kein Beweis der Laufzeit auf diesen Geräten. Zwei Prozesse und die C++-Gegenrechnung ersetzen diese Prüfung nicht.

**Annahme, offen:** Keine Atmosphäre aus Druck, Temperatur und Wasserbilanz; keine Jahreszeiten, Gebirgseffekte, realen Klimadaten oder kalibrierte Regenhäufigkeit. Keine reale Astronomie, keine Blitzereignisse und kein Donner. Die Gewitterstärke ist ein gemeinsamer Eingang für spätere Ereignisse.

**Gerechnet, Umfangsgrenze:** Keine Häuser, kein Regenschatten, keine Nässe, keine Pfützen und keine lokale Strömung oder Nebelausbreitung. Keine Netzwerkverteilung, dauerhafte Logverdichtung, vollständige Kostenprüfung mit 64 aktiven Befehlen oder harte Schrittbudget-Abnahme. Keine vollständige 60-Hz-Lichtberechnung und keine vollständige 60-Hz-Abfrage aller 4096 Wetterzellen. Keine geprüfte WebGPU-Bildqualität.
