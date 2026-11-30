# Formale Abnahme 2.3c

## Abschluss der Messung am 30. November 2026

Alle **64 regulären und vier Halbtaktläufe** sind auf RTX und Arc mit Netzbetrieb und exklusiver Messsperre abgeschlossen. Der vermessene Commit ist `e022cf2eb1869bdc4bd176d54267d7b2a0a33eb8`. Die Zeitvorgaben sind teilweise verfehlt.

| Reihe | Gültige Läufe | Schritte | Über 16,7 ms | Über 25 ms | Längster Schritt | Höchstes Mittel über 60 Schritte | Kleinster Zeitlupenfaktor |
|---|---:|---:|---:|---:|---:|---:|---:|
| Normales Tempo | 64 | 125.567 | 67 | 2 | 28,1 ms | 9,55 ms | 0,867 |
| Halbes Worker-Tempo | 4 | 9.621 | 60 | 11 | 41,4 ms | 14,94 ms | 0,683 |

63 der 64 regulären Läufe hielten die Grenzen von 25 ms je Schritt und 8 ms für die schlechteste Sekunde ein. Der dritte RTX-Lauf mit zehn Kugeln verfehlte beide. Das Haus auf der Arc blieb in allen drei regulären Läufen zwischen 5,06 und 5,31 ms im teuersten 60er-Fenster. Alle 16 Ruhevergleiche zwischen regulärer Beleuchtung und Lichtkontrolle waren auf beiden Seiten stabil. [Einzelwerte, Reaktionszeiten, Fremdlast und Prüfsummen](abnahme-04-ergebnis/bericht.md) · [Vergleich der sechs Kugelläufe](ZEHN-KUGELN-04.md)

| Halbtaktfall | Gemessener Faktor vor / nach dem Lauf | Über 16,7 ms | Über 25 ms | Längster Schritt | Schlechteste Sekunde | Kleinster Zeitlupenfaktor |
|---|---:|---:|---:|---:|---:|---:|
| Halle RTX | 2,00 / 2,07 | 6 | 1 | 28,9 ms | 5,26 ms | 0,950 |
| Halle Arc | 2,10 / 2,08 | 6 | 2 | 30,0 ms | 5,57 ms | 0,933 |
| Haus RTX | 1,89 / 2,17 | 5 | 2 | 34,0 ms | 10,43 ms | 0,883 |
| Haus Arc | 1,88 / 2,19 | 43 | 6 | 41,4 ms | 14,94 ms | 0,683 |

Die Drosselung galt dem identifizierten Windows-Thread des Simulations-Workers. Eine Rechenprobe auf diesem Thread bestätigte die Verlangsamung vor und nach jedem gültigen Lauf. Der erste Halbtaktversuch mit der Halle auf der Arc verfehlte die Endkalibrierung mit Faktor 2,209 und wurde wiederholt. In der regulären Serie wurde der erste Arc-Plattenlauf nach einer zusätzlichen Eingabe in Schritt 810 wiederholt. Beide Fehlversuche sind in den Daten enthalten.

Der Befund vom langsameren Prüfrechner trat bei Halle und Haus wieder auf. Im Halbtakt dauerte der Hallenschritt 492 auf der Arc 25,2 ms, davon 0,1 ms für Rapier und 25,1 ms im Rückführungspfad. Beim Haus auf der Arc entfielen in Schritt 725 von 41,4 ms insgesamt 39,0 ms auf die Rückführung und 0,1 ms auf Rapier. Die Rückführungslogik prüfte oder bereitete Körper vor. In diesen beiden Schritten wurde kein Körper an das Gelände übergeben.

Fable 5.2 High hat den Rückführungspfad anhand der Quellen und Schrittberichte gegengeprüft. In der Halle verbraucht Schritt 492 das gesamte Arbeitsbudget. Im Haus bleibt in den Schritten 725 und 733 Budget übrig, obwohl der Rückführungspfad lange dauert. Die Rasterung und die anschließende Auflageprüfung teilen sich einen Zeitmesser. Welcher Teil wie lange braucht, lässt sich aus dieser Reihe nicht einzeln ablesen. Ein Folgeversuch sollte Rasterung, Blockersuche und Auflageprüfung getrennt messen. Der vermessene Kern bleibt unverändert.

| Rohdatenindex | SHA-256 |
|---|---|
| [Hauptreihe](abnahme-23c-04/raw.json) | `5e2ff1327fe72f4b5cc244e1537a9e39e03c078abe02bd17ebf4a79ecbbec764` |
| [Halbtaktreihe](abnahme-23c-halb-04/raw.json) | `a33f223851e3fa0fbb379afe269c96fb3ccde59ac1816c42bba8e227d33deadf` |

## Frühere Versuche und Diagnosewerte

Der Paketstand ist `a38f7a4dd8bed7b3bee478129410be43e01d02d7`. Die Versuche mit dem Messläufer `25681601ec35e657a75df8f984ad927b6fadfdbf` verlangten höchstens 15 % Fremdlast. Am 30. November 2026 hat der Eigentümer diese Grenze für die weitere Abnahme aufgehoben. Ab `abnahme-23c-04` dokumentiert der Läufer die tatsächliche Fremdlast vor, während und nach jedem Fall. Er startet bei jeder Last. Netzbetrieb, exklusive Messsperre, Hardwareadapter, Wiederholungen und die Grenzwerte der Simulation gelten weiterhin. Die frühere Wertung jedes Versuchs bleibt erhalten.

Die Hauptreihe ist unter `abnahme-23c-01` angelegt. Die separate Zusatzreihe verwendet `abnahme-23c-halb-01`. Pro GPU sind ein Lauf für die Halle und einer für das Haus vorgesehen. Der Helfer begrenzt den Simulations-Worker mit abwechselnden Lauf- und Wartezeiten von je 1 ms. Eine Rechenprobe auf diesem Thread muss vor und nach dem Lauf eine Verlangsamung von Faktor 1,8 bis 2,2 belegen. Die gemessenen Faktoren und Rohwerte stehen bei einem gültigen Fall in `worker-cpu.json`.

## Vergleichswerte aus der Diagnose vor der Abnahme

Die Tabelle beruht auf den eingecheckten Einzelproben `23c-opt-rtx` und `23c-opt-arc` bei rund 38 % Fremdlast. Die schlechteste Simulationssekunde ist das teuerste Fenster aus 60 aufeinanderfolgenden Schritten. Für die Zeitlupe zählen ganze Echtzeitsekunden im Beobachtungsfenster. Reaktion zählt die Schritte vom Eingriff bis zum ersten Körper und zur ersten Bewegung.

| GPU | Fall | >16,7 ms | >25 ms | Maximum ms | Schlechteste Sekunde Ø ms | Min. Zeitlupe | Reaktion Körper / Bewegung |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| RTX | M | 1 | 0 | 17,2 | 4,17 | 1,000 | 5 / 6 |
| RTX | Halle | 0 | 0 | 14,9 | 2,38 | 1,000 | 49 / 49 |
| RTX | Turm | 0 | 0 | 14,2 | 1,36 | 1,000 | 28 / 28 |
| RTX | Platte | 1 | 0 | 19,8 | 1,94 | 1,000 | 49 / 49 |
| RTX | Haus | 1 | 0 | 22,2 | 5,99 | 0,983 | 8 / 9 |
| RTX | Zehn Kugeln | 2 | 0 | 18,7 | 7,64 | 0,983 | 6 / 7 |
| Arc | M | 1 | 0 | 21,8 | 4,45 | 1,000 | 5 / 6 |
| Arc | Halle | 1 | 0 | 16,8 | 2,70 | 1,000 | 49 / 49 |
| Arc | Turm | 0 | 0 | 15,5 | 1,31 | 1,000 | 28 / 28 |
| Arc | Platte | 1 | 0 | 20,4 | 2,03 | 1,000 | 49 / 49 |
| Arc | Haus | 1 | 0 | 20,3 | **9,01** | 0,983 | 8 / 9 |
| Arc | Zehn Kugeln | 6 | 0 | 18,2 | 6,99 | 0,983 | 6 / 7 |

## Prüfsummen

| Bauart | SHA-256 der WASM-Datei |
| --- | --- |
| Scalar | `b32e6377c2bf46474be62a2453ce5e955a7087e048f431470a9bc2d8b6265a16` |
| SIMD | `351686edbd22e9b4dea18dd69a40d50c620b7f8d489345223879ff39aca2f144` |

## Abnahmeversuche am 30.11.2026

Beide Reihen endeten vor dem ersten Szenenlauf mit Exitcode 1. Die Netzüberwachung meldete `AC power lost or unknown`. Windows bestätigte um 19:01:26, 19:01:28 und 19:01:30 Uhr Akkubetrieb. Damit liegen für die formale Abnahme und den Halbtaktversuch keine gültigen Schrittzeiten, Reaktionszeiten oder Verlangsamungsfaktoren vor.

| Reihe | Gültig / vorgesehen | Nachweis | SHA-256 der Rohdatei |
| --- | ---: | --- | --- |
| Normales Tempo | 0 / 64 | [Fehlversuch und Hostdaten](abnahme-23c-01/raw.json) | `5dcfa88c860812a3c6f3c317747a540dc841eb188cb0bd2b1b268f0794f35dba` |
| Halbes Worker-Tempo | 0 / 4 | [Fehlversuch und Hostdaten](abnahme-23c-halb-01/raw.json) | `6e092587a9e4e0a4739caca8a006559e8fcb7aab99a095c72290e22c9a7d179c` |

Vor dem Abbruch der Hauptreihe erfasste der Messläufer 33 Laststichproben von 8,375 bis 59,3125 %. Die Halbtaktreihe enthielt einen unplausiblen Windows-Leistungszähler über 100 % und eine weitere Probe über 15 %. Die Rohdateien bewahren auch diese Werte.

### Zweiter Versuch bei wiederhergestelltem Netzbetrieb

Die Versuche auf `fad0e857b2011ff20a9f4b4f372ea804ab5a742a` liefen nacheinander. Die Fremdbrowserprüfung schlug in allen 299 Stichproben an. Beide Reihen endeten jeweils nach 602 Sekunden vor dem Start der ersten Szene mit Exitcode 1. Die Hauptreihe hatte in 80 von 151 Stichproben höchstens 15 % Fremdlast, die Halbtaktreihe in 13 von 148. Alle Stichproben bestätigten Netzbetrieb.

| Reihe | Gültig / vorgesehen | Rohdaten | SHA-256 |
| --- | ---: | --- | --- |
| Normales Tempo | 0 / 64 | [Hauptreihe](abnahme-23c-02/raw.json) | `4d0a3d9b3ba208bb7103659fe163ee01a212d2053cbf581077875edc913b74b0` |
| Halbes Worker-Tempo | 0 / 4 | [Halbtaktreihe](abnahme-23c-halb-02/raw.json) | `9207e4660c2cf16720aa4774a06cb58338218ccf0f135b4ddb65e9ede7378c65` |

Die beiden Reihen endeten unter der früheren Lastregel ohne gültigen Fall. Für die spätere Reihe `abnahme-23c-04` gilt die oben dokumentierte Entscheidung des Eigentümers.

Auch die dritte Reihe wurde noch nach der ursprünglichen Regel gewertet. Sie enthält 23 Versuche, davon 17 mit Browserrohdaten und keinen nach der damaligen Regel gültigen Lauf. Die Versuche wurden nicht nachträglich umgewertet. SHA-256 der unveränderten Indexdatei ist `32a68e7c72af9ee4e3ed19da043a31f57bcd6060b0589e9c44a4e46e16d57398`. [Rohdaten der dritten Reihe](abnahme-23c-03/raw.json)
