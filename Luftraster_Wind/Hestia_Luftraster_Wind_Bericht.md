# Hestia · Luftraster 2: Wind und Druckstoß

02.12.2026 · Rechenprobe, kein Einbau in die Engine

**Kennzeichnung:** **B = belegt** durch genannte Quelle oder Vorgabe; **G = gerechnet** mit dem mitgelieferten Programm; **A = Annahme**, einschließlich Modellwahl und Empfehlung. Die Kennzeichnung vor einem Absatz oder einer Tabelle gilt für den ganzen folgenden Block.

## 1. Antwort und Empfehlung

**A:** Empfehlung: ein gemeinsames ganzzahliges Luftraster mit Geschwindigkeiten auf den Zellflächen. Die Probe verwendet sechs feste Druckdurchläufe; ihre Fehlergrenze entscheidet später über die Einbaufassung. Der kurze Druckstoß bekommt einen getrennten, zeitlich integrierten Transportanteil. Er darf nicht anschließend wieder durch die Druckkorrektur entfernt werden.

**G:** Die Probe lenkt Wind um die echten Stadtgebäude, erzeugt Windschutz und lässt Wohnhaus A innen fast ruhig. Nebel und Rauch behalten ihre Gesamtmenge exakt. Die vollständige Rechnung ist auf dem verwendeten Cloud-Prozessor für 60 Hz zu teuer: 39,3 bis 46,1 ms je Schritt im Mittel, schon ohne Stoß. **A:** Diese Fassung deshalb als nachvollziehbare Referenz übernehmen, nicht unverändert in den 60-Hz-Kern.

**G:** Die mittlere Modellladung erzeugt höchstens 0,75 m³ Nebel unter halber Ausgangsdichte, die große 5,50 m³; die kleine kein solches Loch. Die Zellmitten der anfänglichen 50-%-Löcher liegen sämtlich unter 2 m. **A:** Die Lochgröße hängt damit wesentlich vom angenommenen Nahbereich ab. Die Druckanker bestätigen sie nicht.

## 2. Grundlage und Windverfahren

**B:** Gelesen wurden E9, „Windraster V5“ und „Explosionen, Druckwellen und Werkzeuge“ aus [STAND.md][stand]. E9 verlangt denselben Weltzustand auf jedem Rechner. V5 behandelt die Verformung von Bäumen, keinen Wind um Gebäude. Der bisherige Explosionsentwurf hatte eine nicht abgesicherte Pulsdauer. Die Stadtszene und der HCIT-Leser stammen unverändert aus Commit `a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf` [Stadtdateien][city], [Format][hcit].

**G:** Eingelesen: 78.055 X-Läufe, 2.946.022 feste Voxel. Das Luftraster enthält 466.681 freie und 57.607 gesperrte Zellen. Die SHA-256-Herkunft steht im Manifest.

**A:** Eine 0,5-m-Zelle ist nur frei, wenn alle 4³ Quellvoxel frei sind. Das macht dünne Wände dicht; Glas bleibt fest. **G:** Dadurch gehen 2,42 % des ursprünglichen freien Luftvolumens verloren. Eine kleine Hallecke wird zusätzlich abgeschlossen. Die echte Haustür von A bleibt als 1 m breite, 1,5 m hohe Öffnung erhalten. Haus B hat unten eine offene Stützenkonstruktion und zählt dort nicht als geschlossener Innenraum.

**B:** Das MAC-Verfahren speichert die Geschwindigkeiten auf Flächen und die Druckwerte in Zellmitten. Die Druckkorrektur zieht einen Druckgradienten ab und vermindert die Divergenz; feste Wände haben keinen Normalfluss [Bridson/Müller-Fischer][fluid].

**A:** Die Probe benutzt eine einfache Variante:

1. Zielwind 3 m/s entlang +X oder +Z. Zwei ganzzahlige Dreiecksböen verändern ihn zusammen um höchstens 0,5 m/s. Ihre Perioden sind 997 und 487 Welt-Ticks.
2. Der Zielwind erholt sich hinter einem Hindernis über 16 Luftzellen, also 8 m. Unter Dächern ist die Dämpfung stärker. Diese Windschutzlänge ist eingestellt, nicht als Naturwert errechnet.
3. Geschwindigkeit an den Zielwert annähern; Divergenz bilden; sechs Jacobi-Durchläufe mit dem vorigen Druckfeld als Start; Druckgradient abziehen. An Wänden existiert keine Transportfläche.
4. Nebel und Rauch über dieselben Flächen bewegen. Die Rechnung verwendet die Menge auf der zufließenden Seite und zusätzliche Nachbarmischung von 1/512 je Tick. Jeder Transfer wird einmal abgezogen und einmal addiert.

**A:** Es gibt keine Geschwindigkeitsadvektion und keine berechnete Wirbelschleppe. Der Windschutz ist teilweise vorgegeben; die seitliche Umlenkung entsteht aus Geometrie und Druckkorrektur. Die Periodik an X/Z schließt die Mengenbilanz; oben und unten ist das Feld dicht. Das entspricht einem wiederholten Testblock, nicht einer offenen Atmosphäre.

**G:** Gemittelte Geschwindigkeit nach 60 s, über die im JSON festgelegten freien Messzellen:

| Messgebiet | Wind +X, m/s | Wind +Z, m/s |
|---|---:|---:|
| Straße zwischen A und B | 0,723 | 3,772 |
| Östlich neben A | 0,327 | 3,972 |
| Nördlich neben A | 3,279 | 1,248 |
| Südlich neben A | 3,137 | 0,713 |
| Innenraum A, Erdgeschoss | 0,006 | 0,017 |

**G:** Bei +Z wird der Wind in der Straße auf 3,77 m/s gebündelt. Bei +X liegt dieselbe Straße im Schutz von A. Die Innenraumwerte bleiben in beiden Richtungen weit unter dem Außenwind. Die Schnittbilder `01_wind.png` zeigen beide Richtungen mit derselben Farbskala, die Hindernisse und die tatsächlichen Geschwindigkeitsrichtungen.

## 3. Druckstoß ohne künstlich verlängerten Puls

**B:** Vorgabe sind 20 kPa in 2 m, 8 kPa in 5 m und 4 kPa in 10 m. **G:** Alle drei Punkte liegen genau auf `P(r) = 40.000 Pa·m / r`. **A:** Die Probe übernimmt diese Kurve, begrenzt sie im unkalibrierten Nahbereich auf 80 kPa und beendet sie bei 16 m. Sie stellt keinen Zusammenhang zu Kilogramm Sprengstoff oder realer Ladungsenergie her.

**A:** Drei ausdrücklich gesetzte Spielmodellladungen:

| Modell | Druckfaktor | Positive Dreiecksphase | Druckspitzen in 2 / 5 / 10 m |
|---|---:|---:|---:|
| S | 0,5 | 1 ms | 10 / 4 / 2 kPa |
| M | 1 | 2 ms | 20 / 8 / 4 kPa |
| L | 2 | 4 ms | 40 / 16 / 8 kPa |

**B:** Für eine fortschreitende ebene Schallwelle gilt die Näherung `u = p/(ρc)` [MIT][acoustic]. **A:** Hier werden `ρ = 1,2 kg/m³`, `c = 343 m/s`, radiale Richtung und eine positive Dreiecksphase angenommen. Das ist eine Näherung für den Transport, keine vollständige Stoßwellenphysik, besonders nicht im Nahbereich.

**G:** Die Druckfläche eines Dreieckspulses beträgt `I = P·T/2`; die daraus abgeleitete Verschiebung `d = I/(ρc)`. Für M sind das 4,86 cm in 2 m, 1,94 cm in 5 m und 0,97 cm in 10 m. S hat ein Viertel, L das Vierfache dieser Werte. Die Ankunft in 10 m erfolgt nach rund 29,15 ms.

**A:** Die Druckfläche wird zwischen zwei Zeitgrenzen analytisch integriert. So bleibt ein 1–4-ms-Puls auch bei 16,67-ms-Weltschritten kurz. Ganzzahlige Sichtstrahlen prüfen die Belegung: Eine Wand sperrt, eine Öffnung lässt den direkten Anteil durch. Reflexion und Beugung fehlen.

**G:** Quelle: `(17,25; 2,25; 9,25) m`, 4,25 m vor Haus A. 117.984 Flächen erhalten einen direkten Puls. Hinter der Wand ist er null; die Wand-/Türprüfung lässt durch eine Öffnung wieder den Referenzdruck zu. Die Formelschecks treffen alle Druckanker und erhalten die Druckfläche bei 60-Hz- und 1-µs-Unterteilung.

**A:** Der Nebeltransport unterteilt die ersten vier Welt-Ticks fest in je 128 kurze Abschnitte. Das begrenzt den Abfluss je Abschnitt; dieser Grenzwert wird geprüft. **G:** Größte einzelne Flächenverschiebung: 6.428/65.536 einer Zellbreite. **A:** Die gerundeten Verschiebungen verlieren je aktivem Abschnitt weniger als eine Q16-Einheit. Exakt ist das Druckintegral, nicht jede gerundete Verschiebung. Der Druckstoß wird nicht als dauerhafte Windgeschwindigkeit gespeichert.

## 4. Nebelloch und Rauch

**B:** Konservativer Transport bucht denselben Fluss auf beiden Seiten einer Fläche; innere Flüsse heben sich in der Gesamtbilanz auf [Clawpack][finite]. **G:** Aus `∂q/∂t + ∇·(qu)=0` folgt: Bei gleichmäßigem Nebel und exakt divergenzfreiem Wind bleibt die Dichte konstant. Ein Windfeld allein erzeugt dann kein Loch. In dieser Probe bewirkt ausschließlich der zusätzliche expansive Puls die starke Verdünnung.

**A:** „Loch“ bedeutet freie Luftzellen mit weniger als 50 % Ausgangsnebel. Das Volumen ist Zellzahl × 0,125 m³. Der angegebene Durchmesser gehört einer gleich großen Kugel, nicht einer gemessenen kreisförmigen Kante. „Zugelaufen“ heißt: Die mittlere Dichte der am Anfang betroffenen Zellen erreicht wieder 90 % des gleichzeitigen Kontrolllaufs und hält das für mindestens 1 s. Das ist eine lokale Messung; der Wind kann die Verdünnung wegtragen.

**G:** Ergebnisse am Stadtblock, +X-Wind, je 60 s, zwei Wiederholungen:

| Modell | Größtes 50-%-Loch | Kugeldurchmesser | 90-%-Zulauf | Größter Abstand betroffener Zellmitten am Anfang |
|---|---:|---:|---:|---:|
| S | 0 m³ | 0 m | kein 50-%-Loch | keine |
| M | 0,75 m³, 6 Zellen | 1,13 m | 2,27 s | 0,50 m |
| L | 5,50 m³, 44 Zellen | 2,19 m | 4,18 s | 1,12 m |

**A:** Die anfänglichen Löcher entstehen unter 2 m und sind nur wenige Zellen breit. Ihre Größe ist modellabhängig und unteraufgelöst. Negative Druckphase, Quellgas und Tropfenverdampfung fehlen. Die Wiederfüllzeit hängt auch von der Mischung und der numerischen Verbreiterung des einfachen Transports ab. Sie ist keine Vorhersage für wirklichen Nebel.

**A:** Die Rauchprobe beginnt als kalte Wolke von 4 m Radius nahe der Quelle, ohne Auftrieb und Nachschub. **G:** Nach 0,1 s beträgt die Summe der absoluten örtlichen Rauchmengenänderungen gegenüber der Kontrolle 1,13 % / 4,72 % / 19,65 % für S/M/L. Nach 2 s sind es 0,93 % / 3,86 % / 16,03 %. Diese Kennzahl zählt Abnahme und Zunahme; sie ist kein Rauchverlust. Die Rauchmenge bleibt exakt erhalten. Die Bilder vergleichen die berechnete Dichte mit der gleichzeitig transportierten Kontrollwolke.

## 5. Erhaltung, Wiederholung, Stabilität und Kosten

**G:** Wind +X/+Z und alle drei Druckstoßvarianten wurden je zweimal über 3.600 Schritte gerechnet. Enddaten sind bytegleich; je Wind stimmen 61 Zustandsprüfsummen, je Ladung 66. Alle übrigen protokollierten Ladungswerte stimmen in jedem der 3.600 Schritte überein. Laufzeiten sind ausgenommen. Nebel- und Rauchbilanz werden in jedem Schritt geprüft. Alle Mengenfehler sind exakt 0, alle Mengen bleiben nichtnegativ; kein Windlimit und kein Mengenlimiter wurde ausgelöst. Die Druckstoß-Unterintervalle halten ihre Abflussgrenze. Die Prüfsummen enthalten Geschwindigkeit, Druckkorrektur und beide Stofffelder; Konfiguration und Eingabedateien stehen zusätzlich im SHA-256-Manifest.

**G:** An den Messpunkten bleibt die größte Flächenkomponente unter 6,78 m/s. Der Höchstwert des mittleren Geschwindigkeitsquadrats aus 40–60 s liegt in beiden Richtungen unter dem aus 10–30 s: kein gemessenes Aufschaukeln. Größte protokollierte Restdivergenz 0,167 s⁻¹, größtes Luftzellen-RMS 0,0036 s⁻¹. Bei +Z erreicht der örtliche Kontrollnebel zwischenzeitlich 111,74 % seiner Anfangsdichte. Gleichmäßiger Kontrollnebel ist nach 60 s bei +X örtlich zwischen 92,92 und 107,62 % seiner Anfangsdichte; die mittlere Dichte bleibt exakt 100 %. Der RMS-Fehler beträgt 1,42 %. **A:** Das ist der räumliche Fehler der billigen Druckkorrektur und des Transports, kein Verlust von Nebel. Sechs Durchläufe machen das Feld nicht exakt divergenzfrei. Ungewichtetes Jacobi hat außerdem einen möglichen alternierenden Fehlermodus; der konkrete 60-s-Lauf ersetzt keine allgemeine Stabilitätsgarantie.

**G:** Nativ gemessen, ein Thread, AMD EPYC 9V74, g++ 14.2.0 mit `-O3`. Erst 600 feste Wind-Anlaufschritte, danach je 3.600 gemessene Schritte. Läufe nacheinander. Gemeinsame Cloud-Umgebung; kein Zielgerät und kein WASM. Messung umfasst Wind und beide Stofftransporte, aber nicht Bildausgabe, CSV-Schreiben, Prüfsummen oder Szenenaufbau. Druckstoßkosten sind getrennt erfasst.

**G:** Zeiten je Schritt in ms, jeweils Spannweite der zwei Läufe. Für eine Ladung werden ihre gemessenen Teilzeiten für Wind, Stofftransport und Puls addiert.

| Fall | Mittel | Mittel der schlechtesten Sekunde | Längster Schritt |
|---|---:|---:|---:|
| +X ohne Stoß | 39,3 bis 43,3 | 47,1 bis 51,5 | 134,4 bis 239,2 |
| +Z ohne Stoß | 44,7 bis 46,1 | 56,0 bis 56,2 | 307,6 bis 309,9 |
| +X, Modell S | 40,6 bis 44,0 | 48,4 bis 52,2 | 119,2 bis 238,7 |
| +X, Modell M | 40,4 bis 44,1 | 47,9 bis 52,7 | 110,3 bis 239,6 |
| +X, Modell L | 40,8 bis 44,7 | 47,3 bis 53,8 | 106,7 bis 241,3 |

**G:** Der feste Aufbau der Druckstrahlen kostet rund 85 bis 86 ms pro Ereignis. Ein Windschritt bearbeitet sechs Mal 524.288 Druckzellen und mehrfach 1.375.172 freie Flächen. Diese Arbeit ist nicht auf die gerade sichtbare Region begrenzt. **A:** Für den Einbau zuerst langsam veränderlichen Grundwind seltener nach einem festen Weltprofil aktualisieren oder vorbereitete Richtungsfelder prüfen; die Nebelarbeit räumlich begrenzen. Ein Zeitbudget des Geräts darf das Ergebnis nach E9 nicht ändern. Ein Gewinn dieser Änderungen ist hier nicht gemessen.

## 6. Datenvertrag und Lieferung

**A:** `DATA_CONTRACT.md` legt fest: Index `x + 128*(y + 32*z)`, Y nach oben; Flächengeschwindigkeiten als `i32` in 1/4096 m/s; Druckkorrektur als `i32`-Geschwindigkeitspotential, ausdrücklich nicht Pa; getrennte `i64`-Mengen für Nebel und Rauch. Ein Stoß führt Quelle, Starttick, Druckkurve, Dauer in µs und Q16-Verschiebung. Persistenter Zustand: Welt-/Profilversion, Belegungsrevision, Tick, Geschwindigkeiten, Druckstartfeld, Stoffmengen und aktive Ereignisse. Reihenfolge Z/Y/X, dann Flächen X/Y/Z; Division gegen null; keine parallelen Summen.

**G:** Im ZIP: Code, HCIT, Luftmaske, Messorte, Rohdaten, Auswertung, Schnittdaten und vier PNGs. `README.md` nennt die Wiederholung. Vollständige Momentaufnahmen werden dabei neu erzeugt; ihre Schnitte liegen bei. **A:** Bei Geometrieänderungen müssen Maske und Flächen dieselbe Weltrevision erhalten. Eingeschlossener Nebel darf nicht gelöscht werden; dieser Wechsel ist nicht implementiert.

**A:** Der Code ist eine Referenz für die festgelegten Fälle. Vor beliebigen Konzentrationen braucht das Produkt im allgemeinen Mengenlimiter eine breitere Zwischenzahl; in den gemessenen Fällen wurde dieser Zweig nie ausgeführt. Eine allgemeine Bibliotheksfreigabe wäre deshalb verfrüht.

## Quellen

**B:** Projektstand und HCIT belegen die Szenenaussagen; die Primärquellen belegen die Rechenverfahren, keine eingestellte Windschutzlänge, Pulsdauer oder Spiel-Lochgröße.

[stand]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/302f9d43996f9c960d70ea1f4c636e2efd7051ae/docs/hestia/engine-v2/STAND.md
[city]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/apps/weltraum-browser/src/engine-v2/city
[hcit]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf/engine/hestia-core/src/structure/voxel_scene.rs
[fluid]: https://www.cs.ubc.ca/~rbridson/fluidsimulation/fluids_notes.pdf
[acoustic]: https://ocw.mit.edu/courses/2-067-advanced-structural-dynamics-and-acoustics-13-811-spring-2004/7205763216206e817961d01f0cf67793_lect_3_5.pdf
[finite]: https://www.clawpack.org/riemann_book/html/Approximate_solvers.html

## Nicht gemacht

**B:** Nicht Bestandteil dieser Lieferung: Änderungen am Engine-Code. **G:** Nicht ausgeführt: Rust-/WASM-Bau, Browser- und Zielgerätemessung, Rechnervergleich, bewegte Trümmer und laufende Änderungen der Belegung. **A:** Nicht modelliert: echte Turbulenz, Reflexion und Beugung, negative Druckphase, heißes Quellgas, Wandbruch, Rauchauftrieb, Nebelverdampfung, offener Rand mit Nachbarkernen. Die Modellladungen sind keine realen Sprengstoffladungen.
