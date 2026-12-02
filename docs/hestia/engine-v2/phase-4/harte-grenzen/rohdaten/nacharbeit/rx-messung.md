# RX-Messung für die Nacharbeit

## Vorher · Instrumentierter Stand

Die Preisprobe misst den Scheduler von `8b33c042` mit zusätzlicher Zeit- und Einheiteninstrumentierung. Zehn Fälle liefen einmal mit SIMD und sechs Threads im sichtbaren Chrome auf der RX 7900 XTX durch. Playwright meldete zehn bestandene Tests in 56,1 Sekunden. Die geladene WASM-Datei hatte SHA-256 `2dda23aaaae303e9e29029dc7e1a3549bcb2f9943499a35f9c1a33f362522389`. Für alle zehn Fälle stimmen feste und letzte Schrittzahl, Prüfsummen und Eingabefolge mit der früheren Abnahmematrix überein. [Vorher-Matrix](arbeit-vorher-rx/matrix.md) · [Maschinenlesbare Fenster](arbeit-vorher-rx/matrix.json) · [Ausgangs-Abnahmematrix](../performance/abnahme-rx/matrix.md)

In jedem Lauf überlappte mindestens eine Hostprobe mit mehr als 15 Prozent Fremdlast. Die Höchstwerte je Lauf lagen zwischen 20,26 und 34,97 Prozent. Die Tabelle gibt die gemessene Verteilung unter dieser Fremdlast an. [Hostproben](arbeit-vorher-rx/host.jsonl)

| Arbeitsart | Vollständige Fenster | P50 ms je 1.000 Einheiten | P99 ms je 1.000 Einheiten |
|---|---:|---:|---:|
| Eingriffe | 343 | 0,443 | 2,355 |
| Standprüfung | 1.050 | 0,346 | 1,251 |
| Zusammenhang | 1.036 | 0,432 | 1,194 |
| Suchvorbereitung | 1.281 | 0,417 | 0,945 |
| Körperplanung | 59 | 0,100 | 2,114 |
| Körperbildung | 425 | 0,035 | 0,556 |
| Freigabe | 819 | 0,057 | 0,803 |
| Collider-Bau | 1.033 | 0,310 | 1,258 |
| Rückführung | 959 | 0,336 | 1,366 |
| Aufprallbruch | 118 | 0,479 | 1,725 |

Die Fenster beginnen pro Fall und Arbeitsart neu und schließen ab 1.000 gebuchten Einheiten. Zeitfenster können gemessene Zeit ohne neue Einheiten enthalten. Der kurze Rest am Ende bleibt separat ausgewiesen. Die Fenster- und Restsummen wurden gegen die gemessene Gesamtzeit und die exakten Einheiten für jede Arbeitsart abgeglichen. In allen Vorher-Schritten stimmten die Summen der Arbeitsarten und der separat ausgewiesenen Einheiten mit den gesamten Arbeitseinheiten überein. In diesen zehn Szenen fielen keine separat ausgewiesenen Einheiten an.

Die ältere Abnahmematrix liefert eigene Arbeitszähler für Eingriffe, Zusammenhang, Standprüfung, Körperaufprall, Rückführung und Rückführungskollider. Zusammenhang und Standprüfung teilen sich Zeitfelder für einzelne Vorbereitungsschritte. Für Freigabe, Körperbildung und verschiedene Vorbereitungen fehlen zu den alten Zeitfeldern isolierte Arbeitszähler. Die instrumentierte Probe ergänzt diese Lücken mit den zehn getrennten Arbeitsarten. [Archivierte Abnahmedaten](../performance/abnahme-rx/matrix.json)

## Prüfumfang

Das Profil `arbeit` misst die zehn Szenen F1–F6, Kugelfall, 600 Dachschnitte, 20 Kugeln Radius 16 und Hallendachsprengung einmal mit SIMD6. Der Messlauf verwendet das isoliert gebaute Produkt-Preview der Preisprobe. `HESTIA_LIMITS_PREVIEW_DIR` zeigt auf dessen absolutes `dist`-Verzeichnis.

Das Profil `pilot` misst die zehn Szenen und das B-Kontrollpräfix einmal mit SIMD6. Das Profil `nacharbeit` schaltet die zehn Szenen und das B-Kontrollpräfix je dreimal manuell mit SIMD6. Es misst außerdem alle zehn Szenen in Scalar seriell und SIMD seriell je dreimal mit laufender Produkt-Uhr. Neun Haufen-800-Läufe ergänzen die drei Bauarten und drei Wiederholungen mit laufender Produkt-Uhr. Die laufende Uhr verarbeitet dieselben geplanten Eingaben. Die einsekündigen Worker-Fenster erfassen erreichte Schritte relativ zu 60 Sollschritten. Die Matrix weist Minimum, Mittel und Anzahl der Fenster mit weniger als 60 Schritten aus. Sie zeigt die separat aus der größten Kernzeitsumme über 60 Schritte berechnete theoretische Zeitdehnung. Bei laufender Uhr protokolliert jedes verfügbare Bild seinen tatsächlich beobachteten Schritt.

F4 sichert bei laufender Uhr den festen Replay-Hash in Schritt 900. Danach sucht der Test alle 30 Schritte nach dem ersten Schritt ohne aktive Körper und ohne wartende Freigaben, höchstens bis Schritt 3.600. Der nächste vom Worker gelieferte Replay-Hash hat seine eigene Schrittzahl. Die Matrix protokolliert den Ruheprüfpunkt, den Hash-Schritt sowie die zusätzlichen Schritte und Millisekunden. Wiederholungen vergleichen den festen Hash und den letzten Hash bei gleicher Endschrittzahl.

Die Kontrollläufe nutzen dasselbe Terrain wie die 600 Dachschnitte. Sie beobachten die Belegung der Schnittmitte `[132, 38, 16]` über das Terrain-Delta des Produkt-Workers. Die erste Übergabe an den Fragmentbestand wird getrennt vom Angebot und von der Übernahme des Schnitts protokolliert. D zählt die erste Bewegung und E misst die Rapier-Zeit ab der ersten Körperfreigabe. Die Prüfungen erhalten alle Rohdaten und kennzeichnen Läufe mit mehr als 15 Prozent Fremdlast.

## Ausführung

Aus `apps/weltraum-browser` mit freiem Host-Messfenster, den freigegebenen WASM-Hashes und dem Nominalpreis für eine vollständige Rückführungs-Collider-Operation des jeweiligen Builds ausführen. Für Vorher werden `arbeit`, der separate Preview-Pfad und genau eine Wiederholung verwendet. Die Endmessung führt zuerst die 33 Pflicht- und Kontrollläufe mit `--grep 'simd-6t' --grep-invert 'haufen800'` und dann die 69 Uhrläufe mit `--grep 'haufen800|scalar-0t|simd-0t'` aus. Beide Teilgruppen schreiben dieselbe Matrixstruktur und getrennte Hostlogs. Für die gemeinsame Auswertung werden die Hostproben anhand der Start- und Endzeiten den einzelnen Läufen zugeordnet.

```powershell
$env:HESTIA_LIMITS_PROFILE = 'nacharbeit'
$env:HESTIA_LIMITS_RETURN_COLLIDER_UNITS = '<Preis des eingefrorenen Builds>'
$env:HESTIA_LIMITS_OUT = [IO.Path]::GetFullPath('../../docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/nacharbeit/kandidat-rx')
$env:HESTIA_V2_CASE_DIR = Join-Path $env:HESTIA_LIMITS_OUT 'playwright'
& 'C:/IFI_SourceCode/Utils/Python/cpython-3.12.13-windows-x86_64-none/python.exe' -B tests/engine-v2/threads-host.py $env:HESTIA_LIMITS_OUT playwright test --config tests/engine-v2/harte-grenzen.config.ts --repeat-each=3
node tests/engine-v2/harte-grenzen-report.mjs $env:HESTIA_LIMITS_OUT | Set-Content -Encoding utf8 (Join-Path $env:HESTIA_LIMITS_OUT 'matrix.md')
node tests/engine-v2/harte-grenzen-report.mjs $env:HESTIA_LIMITS_OUT --json | Set-Content -Encoding utf8 (Join-Path $env:HESTIA_LIMITS_OUT 'matrix.json')
node tests/engine-v2/harte-grenzen-report.mjs $env:HESTIA_LIMITS_OUT --csv | Set-Content -Encoding utf8 (Join-Path $env:HESTIA_LIMITS_OUT 'langschritte.csv')
```

## Technikprobe · laufende Produkt-Uhr

F4 und Kugelfall liefen je einmal in sichtbarem Chrome auf der RX 7900 XTX mit der archivierten seriellen SIMD-Datei aus `8b33c042` (SHA-256 `6d926e312c12b920cc8553c54fe4edc773c69e291f546976b9181fbda83048c3`). Playwright meldete zwei bestandene Tests in einer Minute. In beiden Fällen stimmten WASM-Hash, Ablauf der Eingaben und vollständiges Replay am festen Schritt mit der archivierten manuellen Messung überein. Kugelfall stimmte auch am Endschritt 1.800 überein. F4 erreichte das Ruhekriterium bei 1.380 und sicherte den abschließenden Live-Hash bei 1.383, gegenüber 1.381 in der manuellen Aufzeichnung. Von Schritt 900 bis 1.383 vergingen weitere 8.070 ms. [Uhrmatrix](uhrprobe-alt-rx/matrix.md) · [Konsole](uhrprobe-alt-rx/playwright-console.txt) · [Archivierte Abnahmedaten](../performance/abnahme-rx/matrix.md)

| Szene | Gemessene Uhrfenster | Wenigste Schritte pro Fenster | Mittlere erreichte Rate | Fenster unter 60 Schritten | Schritte über 16,7 ms | Höchste Fremdlast |
|---|---:|---:|---:|---:|---:|---:|
| F4 | 23 | 59 | 99,855 % | 2 | 0 | 30,140 % |
| Kugelfall | 30 | 50 | 98,444 % | 8 | 32 | 38,885 % |

Beide Läufe sind wegen Fremdlast über 15 Prozent gekennzeichnet. Die Technikprobe belegt den laufenden Messweg mit dem Altstand vor der neuen Messmatrix. [Hostproben](uhrprobe-alt-rx/host.jsonl)

## Preis-Pilot

Zehn Pflichtläufe und das B-Kontrollpräfix liefen sichtbar mit SIMD6 auf der RX 7900 XTX durch. Playwright meldete sechs bestandene und fünf wegen Zeitgrenzen fehlgeschlagene Tests. Alle elf Rohdatensätze und 33 Bilder liegen vor. Der Pilot verwendete den Nominalpreis 164 je voller Rückführungs-Collider-Operation und die WASM-SHA-256 `187ce13d4e794bdfd0a72d8be2af3cb026c437ac55d8d74efbebc094bcecd907`. [Matrix](pilot-rx/matrix.md) · [Alle Teilwerte](pilot-rx/matrix.json) · [Konsole](pilot-rx/playwright-console.txt)

**G1 FAIL** in Hallendach Schritt 5 bei 24,955 ms Gesamtdauer. **G2 FAIL** in acht Pflichtschritten aus fünf Fällen. Jeder dieser Schritte schöpfte die 6.000 verfügbaren Einheiten aus. Vor der Physik meldete jeder null wache Körper. Die Zuordnung in der Tabelle zeigt gemessene Teilzeiten mit ihren Buchungen. [Rohdaten der G2-Schritte](pilot-rx/matrix.md#g2-einzelschritte-über-8-ms-restzeit) · [G1-CSV](pilot-rx/langschritte.csv)

| Fall | Schritt | Rest nach Rapier (ms) | Größte gemessene Arbeitsarten (ms / Einheiten) | Überlappende Fremdlastprobe |
|---|---:|---:|---|---:|
| F2 | 94 | 8,185 | Rückführung 4,180 / 495 und Standprüfung 3,190 / 5.013 | 21,54 % |
| F4 | 51 | 12,050 | Zusammenhang 12,040 / 6.000 | 19,14 % |
| Kugelfall | 1 | 11,420 | Zusammenhang 5,630 / 3.030, Eingriff 2,860 / 1.785 und Collider-Bau 1,040 / 1.008 | 1,37 % |
| 20 Kugeln | 1 | 9,775 | Eingriff 5,660 / 4.357 und Collider-Bau 1,240 / 1.152 | 15,21 % |
| Hallendach | 1 | 11,275 | Eingriff 5,130 / 618 und Collider-Bau 4,380 / 5.382 | 15,58 % |
| Hallendach | 4 | 10,630 | Zusammenhang 6,660 / 3.656 und Collider-Bau 2,580 / 1.957 | 15,58 % |
| Hallendach | 5 | 24,895 | Zusammenhang 24,870 / 6.000 | 15,58 % |
| Hallendach | 6 | 11,185 | Freigabe 5,550 / 4.114 und Zusammenhang 5,270 / 1.886 | 15,58 % |

**G3 und G5 PASS.** Das größte 60er-Mittel lag bei 6,215 ms im Kugelfall. Die 10.201 Schritte einschließlich Kontrolle hielten Budget und Zell-, Massen- und Ereignisbilanz ein. Die 1.564 vollständig abgeschlossenen Rückführungs-Collider-Operationen kosteten zusammen 256.496 Einheiten. Sieben der elf Läufe überlappten mindestens eine Hostprobe über 15 Prozent. [Hostproben](pilot-rx/host.jsonl) · [Collider-Buchung](pilot-rx/matrix.md#arbeitseinheiten-für-rückführungskollider)

**B–E PASS im Pilot.** Der Trennschnitt wurde in beiden Läufen bei Schritt 112 angeboten und bei 124 übernommen. Die erste Übergabe von 3.584 Zellen lag bei Schritt 179 unter fortlaufender Eingabe und bei 175 im Kontrolllauf. Das höchste beobachtete Alter eines Teils oder Plans lag bei 231 Schritten in F4. Der Kugelfall endete mit exakt null wartenden Teilen und Gelände-Zellen bei 39,6037 Prozent Bruchstück-Partikelfraktion. F4 bewegte sich erstmals in Schritt 55, die Hallendachsprengung in 18. In allen zehn Pflichtläufen folgte der erste Rapier-Aufruf im Schritt der ersten Körperfreigabe. Sein Maximum lag im Kugelfall bei 1,595 ms. [B-Nachweis](pilot-rx/matrix.md#b--trennschnitt-und-kontrollpräfix) · [Maße C–E](pilot-rx/matrix.md#c-d-und-e--freigabe-und-physik)

## Zweiter Preis-Pilot

Alle zehn Pflichtläufe und das B-Kontrollpräfix lieferten Rohdaten im sichtbaren Chrome auf der RX 7900 XTX. Der Preview verwendete die Threaded-SIMD-WASM-Datei `d209f60eb477c7f659f81037b0a4a68d713de0f513f16306f4fd820cb5c114a7`. Playwright meldete vier bestandene und sieben fehlgeschlagene Tests. Der damalige Test beanstandete unter anderem 1.832 Schritte mit ausdrücklich unvollständiger Bestandszählung. Er verglich dort die konservative Obergrenze für Teile mit den bereits nachgewiesenen Zellen. Die korrigierte Regel vergleicht beide Werte ausschließlich bei exakter Zählung. Sie wurde auf alle gespeicherten Rohdaten erneut angewandt. Ursprüngliches Konsolenprotokoll und Einzelergebnisse bleiben erhalten. [Matrix mit Neuauswertung](pilot2-rx/matrix.md) · [Maschinenlesbarer Abgleich](pilot2-rx/matrix.json) · [Ursprüngliche Konsole](pilot2-rx/playwright-console.txt)

**G1 PASS** in allen zehn Pflichtläufen. Der längste Schritt dauerte 14,080 ms. **G2 FAIL** in vier Schritten aus drei Pflichtfällen. Die mit den konkreten Schritten überlappenden Fremdlastproben lagen jeweils unter 15 Prozent. Zehn der elf gesamten Läufe überlappten auch höhere Proben. [Alle G2-Teilzeiten](pilot2-rx/matrix.md#g2-einzelschritte-über-8-ms-restzeit) · [Hostmessung](pilot2-rx/host.jsonl)

| Fall | Schritt | Rest nach Rapier (ms) | Größte gemessene Arbeitsarten (ms / Einheiten) | Überlappende Fremdlastprobe |
|---|---:|---:|---|---:|
| 600 Dachschnitte | 405 | 9,955 | Freigabe 9,625 / 3.200 | 14,51 % |
| 20 Kugeln | 78 | 9,625 | Standprüfung 9,560 / 3.428 | 12,20 % |
| Hallendach | 1 | 8,075 | Collider-Bau 2,440 / 2.614, Eingriff 2,235 / 293 und Zusammenhang 1,305 / 673 | 11,64 % |
| Hallendach | 92 | 8,295 | Aufprallbruch 8,260 / 4.000 | 11,64 % |

**G3 FAIL** im Kugelfall mit 8,073 ms je Schritt im 60er-Fenster 995–1.054. Die direkt gemessene Rapier-Zeit lag im Mittel bei 4,607 ms, die Physikphase einschließlich Wrapper bei 6,253 ms. In diesem Fenster waren vor der Physik bis zu 386 Körper wach. Die überlappenden Fremdlastproben lagen bei 10,05 und 12,86 Prozent. Die übrigen neun Pflichtfälle hielten das 8-ms-Mittel. [Kugelfall](pilot2-rx/hall-spheres/simd-6t-1.json)

**B–E PASS in der Rohdatenauswertung.** Der volle Dachschnittlauf folgt Angebot 112, Übernahme 119 und erster Übergabe 214. Die Kontrolle ohne Folgeeingaben folgt 112, 119 und 177. In beiden Fällen wurden erstmals 3.584 Zellen aus dem Gelände übernommen. Das höchste Teile- oder Planalter lag im Kugelfall bei 232 Schritten. Bei Schritt 1.800 waren dort exakt null Teile und null Zellen übrig. Die kumulierte Bruchstück-Partikelfraktion lag bei 53,9972 Prozent. Bei Schritt 600 der Dachschnitte waren 4.121 wartende Gelände-Zellen nachgewiesen. Die Teilzahl war noch unvollständig. F4 bewegte sich erstmals bei 64, das Hallendach bei 28. Der erste Rapier-Aufruf lag jeweils im Schritt der ersten Körperfreigabe. Der höchste Wert lag bei 2,530 ms in F1. [B sowie C–E](pilot2-rx/matrix.md#b--trennschnitt-und-kontrollpräfix)

**G5 PASS.** Die Budget-, Zell-, Massen- und Ereignisbilanz stimmte in allen 8.941 Schritten einschließlich Kontrolle. Die 1.646 vollständigen Rückführungs-Collider-Operationen kosteten zusammen 269.944 Einheiten zum Nominalpreis 164. [Collider-Buchung](pilot2-rx/matrix.md#arbeitseinheiten-für-rückführungskollider)

## Dritter Preis-Pilot

Zehn Pflichtläufe und ein B-Kontrolllauf bestanden im sichtbaren Chrome auf der RX 7900 XTX mit SIMD6. Playwright meldete 11 bestandene Tests in 55,8 Sekunden. Die gemessene WASM-SHA-256 lautet `3dd4628dd269a2ff3c00ee97e410525eeadb289eb1bba4865aa9b633581461f4`. Sieben der elf Läufe überlappten mindestens eine Hostprobe über 15 Prozent. Der größte Fremdlastwert lag bei 86,24 Prozent in F1. [Matrix](pilot3-rx/matrix.md) · [Maschinenlesbarer Bericht](pilot3-rx/matrix.json) · [Hostmessung](pilot3-rx/host.jsonl)

In den zehn Pflichtläufen betrugen die Maxima 14,970 ms Kernzeit für G1 (F1), 7,140 ms Zeitrest für G2 (Dachschnitt Schritt 257) und 6,450 ms im schlechtesten 60er-Mittel für G3 (Kugelfall). G5 bestand in allen 8.941 Schritten einschließlich Kontrolle. Die 2.447 vollständigen Rückführungs-Collider-Operationen kosteten genau 401.308 Einheiten zum Nominalpreis 164. Ereignisse verbuchten 809 Verlustzellen mit 3.221,09375 kg. [G1–G5 je Fall](pilot3-rx/matrix.md#nacharbeit-g1g5-und-g9-je-simd6-pflichtlauf)

**B–E PASS im dritten Pilot.** Angebot und Übernahme des Trennschnitts lagen bei 112 und 120. Der volle Lauf übergab erstmals 3.584 Zellen bei 217 (105 nach Angebot), die Kontrolle bei 178 (66 nach Angebot). Das höchste Teile- oder Planalter lag bei 238 Schritten im Kugelfall. Er endete mit exakt null wartenden Teilen und Gelände-Zellen bei 64,9197 Prozent Bruchstück-Partikelfraktion. F4 bewegte sich erstmals in Schritt 60 und das Hallendach in Schritt 30. Der erste Rapier-Aufruf lag in allen zehn Szenen im Schritt der ersten Körperfreigabe. Sein Maximum betrug 2,125 ms in F6. [B-Nachweis](pilot3-rx/matrix.md#b--trennschnitt-und-kontrollpräfix) · [C–E je Fall](pilot3-rx/matrix.md#c-d-und-e--freigabe-und-physik)

**A erreicht den Zielkorridor bei zwei der zehn Arbeitsarten.** Suchvorbereitung misst P50/P99 0,606/1,068 ms je 1.000 Einheiten, Körperplanung 0,836/1,494 ms. Die übrigen acht Arbeitsarten liegen mit mindestens einem der beiden Perzentile außerhalb des Zielkorridors. Die Messreihe weist diese Abweichungen separat aus. [Gemessene Fenster und A-Zielkorridor](pilot3-rx/matrix.md#a--kalibrierung-je-arbeitsart)

## Unterbrochene Abnahmeserie

Auf dem Stand `de1f358845eb45b91ec1a92f150bd3bcc9210d5e1f71ac6c8bb0685882cbdbf6` (Threaded-SIMD) wurden alle zehn Pflichtszenen einmal in den drei Bauarten erfasst. Eine bestätigte Lücke im Alterszähler bei schon begonnenen Mehrblock-Eingriffen und die Hallenmeldung führten zum Abbruch nach dem 30. Szenenlauf. Die übrigen Wiederholungen, Haufen 800 und die B-Kontrollläufe fehlen für diesen Stand. Die bis dahin gemessenen Rohdaten, Grenzverletzungen und Einträge für fehlende Läufe bleiben erhalten. [Matrix](abnahme-rx/matrix.md) · [Maschinenlesbarer Bericht](abnahme-rx/matrix.json) · [Alle 170 Langschritte](abnahme-rx/langschritte.csv) · [Konsole](abnahme-rx/playwright-console.txt)

Die normale Gerätewahl wählte auf der RX 7900 XTX bei `hardwareConcurrency=32` durch Kalibrierung SIMD und sechs Threads. Die URL setzte keine Kernparameter. Der geladene Hash stimmte mit der eingefrorenen Threaded-SIMD-Datei überein. [Gerätewahl](geraet-rx/geraet.json) · [Sichtbarer Produktlauf](geraet-rx/geraet.png)

**G1 und G3 in den zehn erfassten SIMD6-Pflichtläufen bestanden.** Das größte Schrittmaximum lag bei 10,460 ms in F3, das höchste 60er-Mittel bei 6,317 ms im Kugelfall. **G2 verfehlt** der Kugelfall in Schritt 1.419 mit 8,165 ms Restzeit (7,855 ms Rückführung) und der Dachschnitt in Schritt 258 mit 8,425 ms Restzeit (4,155 ms Collider-Bau, 1,565 ms Freigabe und 1,235 ms Zusammenhang). Sieben SIMD6- und 18 serielle Läufe überlappten mehr als 15 Prozent Fremdlast. [G1–G5 je Pflichtlauf](abnahme-rx/matrix.md#nacharbeit-g1g5-und-g9-je-simd6-pflichtlauf)

**G4 bleibt unvollständig.** Der Trennschnitt wurde bei 112 angeboten und bei 120 übernommen. Er gab bei 219 erstmals 3.584 Gelände-Zellen frei. Der B-Kontrolllauf fehlt. Die beobachteten C-Alter lagen bei höchstens 255 Schritten im Kugelfall. Dieser endete bei 1.800 mit exakt null wartenden Teilen und Gelände-Zellen. Der altersbedingte Abbruch betrifft die Aussagekraft des C-Zählers. D erreichte Bewegung in F4 bei 60 und bei der Hallendachsprengung bei 30. Bei E hatte F6 mit 1,660 ms die längste erste Rapier-Zeit. **G5 bestand** in allen 8.341 erfassten Pflichtschritten und in den 17.225 Schritten der 20 seriellen Vergleiche. [B–E](abnahme-rx/matrix.md#b--trennschnitt-und-kontrollpräfix) · [Collider-Buchung](abnahme-rx/matrix.md#arbeitseinheiten-für-rückführungskollider)

Die 20 seriellen Vergleiche liefen getaktet. Scalar meldete 130 Langschritte und SIMD 40. Kugelfall erreichte am festen Endschritt 1.800 eine Bruchstück-Partikelfraktion von 71,5327 Prozent gegenüber 28,5697 Prozent im Archiv. F4 erreichte bei Schritt 900 eine Fraktion von 18,8693 Prozent gegenüber 18,3045 Prozent. [Uhrfenster G7](abnahme-rx/matrix.md#g7--serielle-vergleichsläufe-und-haufen-uhrläufe) · [Partikelvergleich](abnahme-rx/matrix.md#bewegung-und-partikelfraktion-bei-gleichem-simd6-modus)

Die Hallenmeldung wurde separat auf der exakten seriellen Nutzer-URL bis über Schritt 3.600 geprüft. Eine reale Betätigung des Sprengbuttons sowie der Kontrolllauf ohne Eingriff wurden mit GPU-Frames, Körpermitgliedschaften, Geländebilanz und beiderseits bestätigten Replay-Endhashes erfasst. [Hallenprobe](halle-nutzermeldung/README.md)

## Endmessung · SIMD6-Pflicht- und Kontrollläufe

Die normale Gerätewahl wählte bei 32 logischen CPUs sichtbar auf der RX 7900 XTX SIMD und sechs Threads per Kalibrierung, ohne Kernparameter in der URL. Geladen wurde `2cbad26544dce52a215e42c8ca19c2a02bdd48d10d2f94ed96f441c3c8c68ef6`. Der Ruhe-Replayhash in Schritt 120 war `4639df4734530c99`. [Gerätewahl](endgeraet-rx/geraet.json) · [Produktbild](endgeraet-rx/geraet.png)

Die drei Wiederholungen der zehn Pflichtszenen und drei B-Kontrollen ergaben 33 vollständige Rohdatensätze. Playwright meldete 30 bestandene und drei an G2 gescheiterte Fälle. **G1 PASS** mit null Schritten über 16,7 ms und einem globalen Maximum von 15,370 ms in Kugelfall 3. **G3 PASS** mit maximal 6,687 ms je Schritt im 60er-Fenster 201–260 von Kugelfall 1. Zwölf der 33 Läufe überlappten mehr als 15 Prozent Fremdlast. [SIMD6-Daten vor den Uhrläufen](endmessung-rx/simd6-zwischenmatrix.json) · [Konsole](endmessung-rx/playwright-console-simd6.txt)

| G2 · Fall, Wiederholung, Schritt | Rest nach Rapier (ms) | Größte gemessene Arbeitsarten (ms) | Fremdlast während des Schritts |
|---|---:|---|---:|
| F2, 1, 270 | 8,275 | Standprüfung 6,930, Collider 0,635, Eingriffe 0,605 | 16,147 % |
| Kugelfall, 1, 1 | 8,110 | Eingriffe 2,610, Collider 1,620, Zusammenhang 1,545 | 35,288 % |
| 20 Kugeln, 1, 4 | 8,840 | Collider 5,295, Eingriffe 3,160, Freigabe 0,310 | 2,514 % |

**G4 PASS.** B bot den Trennschnitt in allen Wiederholungen bei 112 an, übernahm ihn bei 120 und löste die ersten 3.584 Zellen bei 218 ab. In allen drei Kontrollen lag die Ablösung bei 178. Die Abstände ab Angebot betragen 106 bzw. 66 Schritte. Bei C lag das längste beobachtete Teile- oder Planalter bei 230 Schritten in F4. Kugelfall endete in allen Wiederholungen bei Schritt 1.800 mit exakt null wartenden Teilen und Gelände-Zellen sowie null Endalter für Teile und Pläne. D erreichte erste Bewegung in F4 bei 60 und bei der Hallendachsprengung bei 30. E maß den ersten Rapier-Aufruf jeweils im Schritt der Freigabe. Sein Maximum lag in F2, Lauf 3, Schritt 51 bei 1,770 ms, mit Wrapper 1,875 ms. [SIMD6-Einzelwerte](endmessung-rx/simd6-zwischenmatrix.json)

**G5 PASS.** Budget, Zellen, Masse und Verlustereignisse stimmten in 25.023 Pflichtschritten und 1.800 Kontrollschritten. Die Pflichtläufe verbuchten zusammen 2.988 Verlustzellen mit 10.655,859375 kg. Die 5.136 voll gebuchten Rückführungs-Collider-Operationen kosteten genau 657.408 Einheiten zum Nominalpreis 128. [SIMD6-Einzelwerte](endmessung-rx/simd6-zwischenmatrix.json)

Im identischen festen Vergleichsschritt 900 lag F4 bei 19,5149 Prozent Bruchstück-Partikelfraktion, gegenüber 18,3045 Prozent im Archiv. Kugelfall lag bei 27,8399 Prozent gegenüber 28,5697 Prozent im Vergleichsschritt 1.800. Die Materialverteilung am Endschritt wird getrennt von der bis dahin kumulierten Bruchstückfraktion ausgewiesen. [SIMD6-Archivvergleich](endmessung-rx/simd6-zwischenmatrix.json)

**A FAIL.** Im festgelegten Fensterziel bestehen Zusammenhang mit P50/P99 0,615/1,537 ms und Körperplanung mit 0,795/1,710 ms je 1.000 Einheiten. Acht Arbeitsarten verfehlen mindestens eine Grenze. Die Perzentile und gemessenen Arbeitsmengen stehen vollständig in der Matrix. [A je Arbeitsart](endmessung-rx/matrix.md#a--kalibrierung-je-arbeitsart)

### Produktuhr, Haufen und vollständige Rohdaten

Playwright meldete 69 bestandene Produktuhrläufe in 27,0 Minuten. Zusammen mit den 33 Pflicht- und Kontrollläufen liegen alle 102 Datensätze mit 110.535 Kernschritten vor. Alle 1.113 Langschritte der Gesamtserie stehen in der CSV. Beide Hostlogs enthalten zusammen 1.178 Messproben. Jeder Lauf hat eine überlappende Probe. Die Matrix kennzeichnet 58 Läufe über 15 Prozent Fremdlast. Die Zell-, Massen- und Budgetprüfung zählte keine Verletzung. Alle 15.441 vollständigen Rückführungs-Collider-Operationen kosteten zusammen 1.976.448 Einheiten. [Matrix](endmessung-rx/matrix.md) · [Maschinenlesbarer Bericht](endmessung-rx/matrix.json) · [CSV](endmessung-rx/langschritte.csv) · [Hostmessung](endmessung-rx/host.jsonl) · [Uhrlauf-Konsole](endmessung-rx/playwright-console-produktuhr.txt)

| Gruppe | Läufe | Schritte über 16,7 ms | Kleinster Uhrfaktor | Mittlerer Uhrfaktor | Fenster unter 60 Schritten |
|---|---:|---:|---:|---:|---:|
| Seriell Scalar | 30 | 115 | 80,00 % | 99,47 % | 66 von 438 |
| Seriell SIMD | 30 | 87 | 76,67 % | 99,58 % | 53 von 417 |
| Haufen 800 Scalar seriell | 3 | 648 | 60,00 % | 96,04 % | 39 von 186 |
| Haufen 800 SIMD seriell | 3 | 262 | 71,67 % | 97,82 % | 33 von 182 |
| Haufen 800 SIMD6 | 3 | 1 | 98,33 % | 99,94 % | 6 von 180 |

Die Faktoren stammen aus vollen Sekunden der laufenden Produktuhr. Das Mittel gewichtet jedes Fenster gleich. Alle neun Haufenläufe waren wegen mindestens einer Fremdlastprobe über 15 Prozent markiert. Der einzelne Haufen-SIMD6-Langschritt dauerte 17,260 ms. In F4 erreichte Scalar den Ruheprüfpunkt 1.320 mit rund 7,02–7,06 zusätzlichen Sekunden ab Schritt 900. Serielles SIMD hatte den Ruheprüfpunkt bereits bei 900. Die Hashantwort folgte dort nach 35–56 ms. [Uhrfenster und F4-Weiterlauf](endmessung-rx/matrix.md#g7--serielle-vergleichsläufe-und-haufen-uhrläufe)

Die größte Restzeit nach Rapier war 8,840 ms in den Pflichtläufen und 31,085 ms in den seriellen Vergleichsläufen. Nur Schritt 90 in Kugelfall SIMD seriell, Lauf 2, überschritt nach Abzug von Rapier die 16,7 ms. Der größte benannte Phasenwert dieses Schritts lag bei 30,595 ms für `damageMs`. Die Differenz umfasst auch Zeitmessung und mögliche Unterbrechungen des Workers. [Restwerte und Einzelphasen](endmessung-rx/matrix.md)

Der separate sichtbare Kugelfall auf derselben Endstand-WASM zeigte im größten acht Schritte breiten Überlastfenster 7.901 Partikelzellen. Der alte sichtbare Lauf hatte im entsprechenden Maximum 42.451. Am Schluss verblieben 37.040 Dachzellen als Gelände oder feste Körper. Das Endbild zeigt die verbliebene Geometrie. [Hallenvergleich mit Bildern und Dachbilanz](halle-nutzermeldung/README.md)
