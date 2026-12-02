# Browser-Messreihe für Harte Grenzen

## Lauf starten

Aus `apps/weltraum-browser` mit einem bereits gebauten Produkt-Preview, sichtbarem Chrome und der RX 7900 XTX ausführen. `HESTIA_LIMITS_PREVIEW_DIR` kann auf den absoluten Preview-Ordner zeigen. Ohne die Variable verwendet der Test `dist`. Der Host-Launcher hält den gemeinsamen Mess-Lock und protokolliert Fremdlast und Netzbetrieb in `host.jsonl`. Für jeden Versuch einen neuen Ausgabeordner setzen.

```powershell
$env:HESTIA_LIMITS_PROFILE = 'candidate'
$env:HESTIA_LIMITS_OUT = [IO.Path]::GetFullPath('../../docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/performance/abnahme-rx')
$env:HESTIA_V2_CASE_DIR = Join-Path $env:HESTIA_LIMITS_OUT 'playwright'
& 'C:/IFI_SourceCode/Utils/Python/cpython-3.12.13-windows-x86_64-none/python.exe' -B tests/engine-v2/threads-host.py $env:HESTIA_LIMITS_OUT playwright test --config tests/engine-v2/harte-grenzen.config.ts --repeat-each=3
node tests/engine-v2/harte-grenzen-report.mjs $env:HESTIA_LIMITS_OUT | Set-Content -Encoding utf8 (Join-Path $env:HESTIA_LIMITS_OUT 'matrix.md')
node tests/engine-v2/harte-grenzen-report.mjs $env:HESTIA_LIMITS_OUT --json | Set-Content -Encoding utf8 (Join-Path $env:HESTIA_LIMITS_OUT 'matrix.json')
node tests/engine-v2/harte-grenzen-report.mjs $env:HESTIA_LIMITS_OUT --csv | Set-Content -Encoding utf8 (Join-Path $env:HESTIA_LIMITS_OUT 'langschritte.csv')
```

Für den Ausgangsvergleich `HESTIA_LIMITS_PROFILE=base` und einen eigenen Ordner wählen. Dieses Profil misst mit dem belegten SIMD6-Kern aus `a78e2053` je einen Lauf F4, Kugelfall und Hallendach. Dem Basisaufruf wurde kein `--repeat-each` übergeben.

## Messmethode

- F1–F6 verwenden die Stadtfälle der Produktroute. F4 hält den festen Vergleichsschritt 900 fest, läuft bis zur ersten Abfrage ohne wache Körper und ohne wartende Freigaben weiter und erfasst im nächsten Schritt den Endhash. Der Zustand wird in 30er-Blöcken abgefragt. Für die Druckfälle gehen die historischen Eingabepläne in die Startnachricht des Produkt-Workers. Dessen geladene WASM-Datei, tatsächliche Threadzahl und Replay-Eingaben werden geprüft.
- Der Kugelfall verwendet 120 Kugeln über 1.800 Schritte und der Dachschnittfall die 600 Schnitte der Phase 2.3d. Der Stoßtest reicht 20 Kugeln mit Radius 16 im selben ersten Schritt ein. Die Mittelpunkte sind die ersten 20 des Kugelfallrasters. Die alte Belastungsbeschreibung nennt Anzahl und Radius, jedoch keine Koordinaten. Haufen 800 läuft mit 3.600 Schritten über die normale Haufenroute.
- Der Kern läuft schrittweise in Blöcken zu höchstens 30 Simulationsschritten. Die schlechteste Sekunde ist das Maximum der gleitenden Summe der Kernzeit über 60 Schritte. Für G2 wird diese Summe durch 60 geteilt. GPU-Zeiten gehören zu tatsächlich gerenderten Bildern, die mehrere Simulationsschritte zusammenfassen können. Die Serie misst keinen 60-Hz-Produktlauf.
- Jede `*.steps.json.gz` enthält die unbearbeiteten Worker-Schrittberichte, Worker-Zeitmarken, die GPU-Bildfolge und die Bilanzabweichungen pro Schritt. Langschritte über 16,7 ms stehen zusätzlich mit Teilzeiten in der jeweiligen `*.json`. Auf der ersten SIMD6-Wiederholung zeigen drei PNGs den Zustand vor dem Eingriff, nach 120 Schritten sowie am Laufende.
- Die Partikelfraktion ist `fragmentParticleCellsTotal / fragmentCellsTotal`. Beide kumulierten Zähler umfassen Geländeablösungen einschließlich gestaffelter Freigaben sowie Körperbrüche beim Aufprall. Der gleichzeitig vorhandene Partikelbestand wird zusätzlich auf die Startzellenzahl bezogen. Der Bewegungsschritt ist der erste Bericht mit `movingBodies > 0` nach dem ersten Eingabeschritt.

## Ausgangsstand a78e2053

**PASS** für drei Verhaltensläufe im sichtbaren Chrome 158.0.8127.89. Alle verwendeten WASM-Bytes hatten SHA-256 `33c54fc83906fef34da3fe1577b1a3da29363b086303c55dc9985b85cc7aa1e4`. Der nicht emulierte Adapter war AMD Radeon RX 7900 XTX, Geräte-ID `0x744c`, mit GPU-Zeitstempeln. Die Fremdlast lag in 18 Host-Proben zwischen 7,03 und 33,59 Prozent, im Mittel bei 22,49 Prozent. Die Zeitwerte dienen der Diagnose.

| Fall | Erste Bewegung | Verzögerung ab erster Eingabe | Bruchstückzellen als Partikel | Partikelbestand / Startzellen |
|---|---:|---:|---:|---:|
| [F4](base-rx/F4/simd-6t-1.json) | 49 | 19 Schritte | 14,7266 % | 0,9872 % |
| [Kugelfall](base-rx/hall-spheres/simd-6t-1.json) | 2 | 1 Schritt | 50,3209 % | 23,2952 % |
| [Hallendach](base-rx/hall-roof/simd-6t-1.json) | 15 | 14 Schritte | 0,0005 % | 0,0196 % |

Die beiden vorausgehenden Startversuche erzeugten keine Schritt- oder Bilddaten. Beim ersten erhielt der Playwright-Launcher die Option `--config` ohne das erforderliche Unterkommando `test`. Beim zweiten blockierte die verwaltete Ausführung den Socket zu `127.0.0.1:5188`. Der zweite Versuch wurde beendet, bevor Chrome startete. [Erster Versuch](base/host.jsonl) · [Zweiter Versuch](base-run/host.jsonl) · [Hostmessung der abgeschlossenen Läufe](base-rx/host.jsonl)

## Vorläufiger Kandidat

Zwei SIMD6-Läufe nutzten die vorläufige WASM-Datei `bed48b069dd838d2ab231ddb113255597edac53b6ff85a6caaac1b72a13cc649`. Die Fremdlast lag zwischen 10,58 und 27,77 Prozent, im Mittel bei 17,15 Prozent. Diese Serie liefert eine Funktionsprüfung vor der finalen Matrix. [Hostmessung](candidate-smoke/host.jsonl)

| Fall | Höchste Kernzeit | Schlechteste 60 Schritte im Mittel | Schritte über 16,7 ms | Bilanzverstöße | Implizite Verlustzellen mit Ereignis |
|---|---:|---:|---:|---:|---:|
| [F4](candidate-smoke/F4/simd-6t-1.json) | 16,975 ms | 3,409 ms | 1 | 0 | 1.235 |
| [20 Kugeln](candidate-smoke/sphere-burst/simd-6t-1.json) | 11,225 ms | 3,742 ms | 0 | 0 | 8 |

F4 bewegte sich erstmals in Schritt 74. Die Bruchstück-Partikelfraktion betrug 11,3268 Prozent am festen Schritt 900 und 14,3109 Prozent am Laufende. Beide Fälle hielten die Arbeitseinheiten pro Schritt ein.

Der Stoßtest endete im alten Harness mit einer fehlgeschlagenen A1-Assertion. Erwartet waren insgesamt 20 angenommene Eingriffe. Der Kern zählte 20 externe Eingaben und 45 intern aus Aufprall entstandene Geländeeingaben. Nach Abgleich der gespeicherten Schrittberichte sind 65 von 65 Angeboten angenommen und die Warteschlange ist leer. Der korrigierte Harness prüft die separaten 20 externen Eingaben und gleicht die gesamte Warteschlange in jedem Schritt ab. [DOM beim ursprünglichen Fehler](candidate-smoke/playwright/harte-grenzen-sphere-burst-simd-6t/error-context.md)

## Vorherige Messreihe auf Kandidat 2

Playwright lief 132 Fälle im sichtbaren Chrome auf der RX 7900 XTX. 126 Tests bestanden, davon 114 der 120 Pflichtläufe und alle zwölf zusätzlichen Hallendachläufe. Sechs Läufe brachen im Stoßtest mit `Error: unreachable` während des Fortschaltens zwischen Schritt 120 und Schritt 600 ab. Betroffen waren alle drei Wiederholungen in beiden SIMD-Bauarten. Beide Scalar-Bauarten beendeten alle Stoßtests. Die abgebrochenen Läufe haben keine vollständigen Schritt- oder Enddaten. [Playwright-Konsole](candidate-rx/playwright-console.txt) · [Matrix](candidate-rx/matrix.md) · [Maschinenlesbare Matrix](candidate-rx/matrix.json)

| Prüfpunkt | Befund |
|---|---|
| G1 · Kernzeit | **FAIL** für 16,7 ms als Obergrenze. 1.357 fertige Schritte darüber, längster 32,160 ms in F3 Scalar6, Wiederholung 2, Schritt 32. Die Matrix verlinkt auf jede vollständige Langschrittliste und die Teilzeiten. |
| G2 · schlechteste Sekunde | **PASS** für den Zahlenwert in allen neun SIMD6-Läufen. F4 3,381–4,101 ms, Kugelfall 5,284–7,355 ms und 600 Dachschnitte 3,923–4,029 ms je Schritt im schlechtesten gleitenden 60er-Fenster. |
| G3 · Arbeitseinheiten | **PASS** in allen 142.212 vollständig erfassten Schritten, davon 139.332 Pflichtschritte. Maximum 6.000 Einheiten. Die sechs abgebrochenen Stoßtests bleiben offen. |
| G4 · Bilanz und Ereignisse | **PASS** für Zell-, Massen- und Ereignisbilanz in allen 142.212 vollständig erfassten Schritten. Insgesamt 9.756 implizite Verlustzellen mit Ereignis. Die sechs abgebrochenen Stoßtests bleiben offen. |
| G7 · Partikelfraktion | F4 steigt von 14,7266 auf 22,1316 Prozent bei Schritt 900 und am jeweiligen Laufende (Schritt 1.111 → 1.231). Der Kugelfall sinkt von 50,3209 auf 28,5697 Prozent bei Schritt 1.800. |

Die neun G2-Werte gelten für die gemessene Hostlast. Bei 118 der 126 abgeschlossenen Läufe überlappt mindestens ein Fremdlastwert von mehr als 15 Prozent. Der Höchstwert betrug 44,94 Prozent. Damit fehlt die vollständige Zeitabnahme auf ruhigem Rechner. [Hostmessung](candidate-rx/host.jsonl)

Bei gleichem SIMD6-Modus verschob sich die erste Bewegung in F4 von Schritt 49 auf 74 und nach der Hallendachsprengung von Schritt 15 auf 82. Im Kugelfall blieb sie bei Schritt 2. Die 600 Dachschnitte zeigten innerhalb ihres Messfensters in keinem SIMD6-Lauf einen bewegten Körper. [F4, Kandidat](candidate-rx/F4/simd-6t-1.json) · [Hallendach, Kandidat](candidate-rx/hall-roof/simd-6t-1.json) · [Dachschnitte, Kandidat](candidate-rx/hall-roof-cuts/simd-6t-1.json)

| Bauart | Geladene WASM-SHA-256 |
|---|---|
| Scalar seriell | `9ada7e59bdbf2bf6c7374c47e5577c49ff81a6f09767be98dee0456e165c2966` |
| SIMD seriell | `5b937a18f1240429bacd4adfd0052173ca1c18ffd09d3101f1a53089a9481a15` |
| Scalar sechs Threads | `519a9507960544e03b59b2dcec90ae57a68380ee52abcc12175ad834525358f2` |
| SIMD sechs Threads | `0c59a98f6a49a6f10c1a5afab19ea9043717f821494fc7e60544ad091c8b5425` |

## Lieferstand

Auf den vier korrigierten WASM-Dateien wurden im sichtbaren Chrome auf der RX 7900 XTX alle 120 Pflichtläufe und zwölf zusätzliche Hallendachläufe vollständig erfasst. Playwright meldete 131 bestandene Tests und einen G2-Fehler, Exitcode 1 nach 12,9 Minuten. Alle zwölf Stoßtests liefen durch, auch die sechs SIMD-Läufe. Pro Fall und Bauart stimmten die Prüfsummen aller drei Wiederholungen am festen Vergleichsschritt und am Laufende überein. [WASM-Identitäten](../kern/lieferstand/wasm.json) · [Konsolenprotokoll](lieferstand-rx/playwright-console.txt) · [Matrix](lieferstand-rx/matrix.md) · [Matrix als JSON](lieferstand-rx/matrix.json)

| Prüfpunkt | Befund im Lieferstand |
|---|---|
| G1 · Kernzeit | **FAIL** für 16,7 ms als Obergrenze. 1.280 Langschritte, darunter 1.041 beim seriellen Haufen 800. Längster Schritt 68,885 ms in Haufen 800 Scalar seriell, Wiederholung 2, Schritt 563. Seine Physikphase dauerte 67,820 ms. Bei 1.273 Langschritten war `physicsStepMs` der größte ausgewiesene Hauptphasenwert, bei sieben `damageMs`. Die Schritte samt allen Teilzeiten bleiben pro Lauf verlinkt. |
| G3 · Arbeitseinheiten | **PASS** in allen 148.692 erfassten Schritten, davon 145.812 Pflichtschritte. Maximum 6.000 Einheiten. |
| G4 · Bilanz und Ereignisse | **PASS** für Zell-, Massen- und Ereignisbilanz in allen 148.692 Schritten. Insgesamt 6.654 implizite Verlustzellen mit 29.840,625 kg liefen über Ereignisse. Der über Schrittgrenzen ausstehende Aufprallbestand war in dieser Matrix durchgehend null. |

**G2 FAIL in einem von neun SIMD6-Läufen.** Die Tabelle zeigt das Mittel je Schritt im langsamsten Fenster aus 60 aufeinanderfolgenden Schritten. Bei 120 der 132 Läufe überlappte mindestens eine Hostprobe mit mehr als 15 Prozent Fremdlast. Der Höchstwert betrug 41,42 Prozent. Im überschreitenden Kugelfall lag die höchste überlappende Fremdlast bei 26,66 Prozent. [Hostmessung](lieferstand-rx/host.jsonl)

| Fall | Lauf 1 | Lauf 2 | Lauf 3 |
|---|---:|---:|---:|
| F4 | 3,020 ms | 2,983 ms | 2,813 ms |
| Kugelfall | **8,400 ms** | 7,304 ms | 7,016 ms |
| 600 Dachschnitte | 4,026 ms | 3,854 ms | 3,776 ms |

**A und B.** Beim Stoßtest gingen alle 20 externen Kugeln in Schritt 1 ein. In allen zwölf Läufen wurden die ersten Zellen in Schritt 2 entfernt, die anfängliche Warteschlange war in Schritt 41 erstmals vollständig abgearbeitet und das älteste Angebot wartete 38 Schritte. Erste Körperfreigabe und Bewegung waren in Schritt 105 und 106. Die längste gemessene Kernzeit des Stoßtests lag bei 18,830 ms. In F4 wurden bei Eingabe in Schritt 30 sofort Zellen entfernt, mit erster SIMD6-Körperfreigabe in Schritt 97 und erster Bewegung in Schritt 107. Gegenüber der Basis bewegte sich F4 58 Schritte später, das Hallendach 67 Schritte später (15 → 82) und der Kugelfall einen Schritt später (2 → 3). Innerhalb des 600-Schritt-Fensters meldete der SIMD6-Dachschnittfall keine Körperfreigabe und keine Bewegung. [Abarbeitung je Lauf](lieferstand-rx/matrix.md#beginn-und-abarbeitung-der-wirkung)

**G7.** In F4 stieg die Bruchstück-Partikelfraktion bei Schritt 900 von 14,7266 auf 15,1871 Prozent. Am jeweiligen Laufende stieg sie von 14,7266 auf 20,2702 Prozent (Schritte 1.111 → 1.201). Im Kugelfall stieg die Fraktion bei Schritt 1.800 von 50,3209 auf 66,6077 Prozent. Die Zahl der Bruchstück-Partikelzellen sank dort von 33.631 auf 23.336 und der gleichzeitig vorhandene Partikelbestand von 34.380 auf 23.652, bei 66.833 → 35.035 insgesamt gezählten Bruchstückzellen. [F4- und Kugelfallabgleich](lieferstand-rx/matrix.md#bewegung-und-partikelfraktion-bei-gleichem-simd6-modus)

## Vorprüfung der Zeitfenster

F4 und Kugelfall liefen je dreimal im sichtbaren Chrome auf der RX 7900 XTX mit SIMD und sechs Threads. Die geladene WASM-Datei trug die SHA-256 aus `kern/abgabe/wasm.json` mit Präfix `4e4ae967`. Playwright meldete fünf bestandene Tests und einen G2-Fehler, Exitcode 1 nach 55,2 Sekunden. G3 und G4 bestanden in allen sechs Läufen. [WASM-Identitäten](../kern/abgabe/wasm.json) · [Konsolenprotokoll](pruefung-zeitfenster/playwright-console.txt) · [Matrix](pruefung-zeitfenster/matrix.md)

| Fall | Lauf 1 · vorher → neu | Lauf 2 · vorher → neu | Lauf 3 · vorher → neu |
|---|---:|---:|---:|
| F4, langsamstes 60er-Fenster je Schritt | 3,020 → 2,614 ms | 2,983 → 2,600 ms | 2,813 → 2,307 ms |
| F4, Maximum `connectivityMs` | 17,460 → 6,535 ms | 18,300 → 6,260 ms | 13,375 → 4,585 ms |
| Kugelfall, langsamstes 60er-Fenster je Schritt | 8,400 → **8,226 ms** | 7,304 → 7,992 ms | 7,016 → 7,485 ms |

Die drei F4-Läufe blieben bei maximal 16,265 ms. Damit gab es in F4 keinen Langschritt über 16,7 ms. Der einzige Langschritt der Vorprüfung lag im ersten Kugelfall-Lauf bei 17,265 ms, darin 15,985 ms für `physicsStepMs`. Auch dessen schlechtestes Fenster (Schritte 1.657–1.716) war von der Physikphase geprägt. Im Mittel entfielen 7,034 ms auf `physicsStepMs` mit 5,881 ms Rapier-Zeit, 0,807 ms auf `releaseMs` und 0,189 ms auf `returnMs`. Die Schadens- und Zusammenhangsphase meldeten in diesem Fenster null Zeit. Die höchste überlappende Fremdlast der drei Kugelfallläufe betrug 21,10, 24,02 und 16,10 Prozent. [Schrittzeiten und Teilphasen](pruefung-zeitfenster/hall-spheres/simd-6t-1.json) · [Hostmessung](pruefung-zeitfenster/host.jsonl)

Für den automatischen Start der vollständigen Matrix mussten alle sechs G2-Werte das 8-ms-Ziel erfüllen und die F4-Zusammenhangsspitzen ausbleiben. Die F4-Bedingung ist erfüllt. Der erste Kugelfall liegt 0,226 ms über dem G2-Ziel. Die vollständige Matrix erfordert daher eine neue Freigabe.

## Endstand

Playwright lief auf den vier eingefrorenen Endstand-WASM-Dateien im sichtbaren Chrome auf der RX 7900 XTX mit Exitcode 0. Alle 120 Pflichtläufe und zwölf zusätzliche Hallendachläufe bestanden die gesetzten Testassertionen in 11,8 Minuten. Die G1-Überschreitungen wurden separat erfasst. Pro Fall und Bauart stimmten die Prüfsummen aller drei Wiederholungen am festen Vergleichsschritt und am Laufende überein. [WASM-Identitäten](../kern/endstand/wasm.json) · [Konsolenprotokoll](endstand-rx/playwright-console.txt) · [Messmatrix](endstand-rx/matrix.md) · [Matrix als JSON](endstand-rx/matrix.json)

| Prüfpunkt | Endstand |
|---|---|
| G1 · Kernzeit | **FAIL** für 16,7 ms als Obergrenze. 578 Langschritte in Pflichtläufen und einer im zusätzlichen Hallendachfall. Bei allen 578 war `physicsStepMs` der größte ausgewiesene Hauptphasenwert. Das Maximum von 57,910 ms trat in Haufen 800 SIMD seriell, Wiederholung 1, Schritt 504 auf. Davon entfielen 57,335 ms auf `physicsStepMs`. |
| G3 · Arbeitseinheiten | **PASS** in 147.792 erfassten Schritten, davon 144.912 Pflichtschritte und 2.880 zusätzliche Hallendachschritte. Maximum 6.000 Einheiten. |
| G4 · Bilanz und Ereignisse | **PASS** in allen 147.792 Schritten. Ereignisse erfassten 8.946 implizite Verlustzellen mit 37.898,4375 kg. Der über Schrittgrenzen ausstehende Aufprallbestand war in dieser Matrix durchgehend null. |

Beim zusätzlichen Hallendachlauf Scalar6, Wiederholung 2, dauerte der Langschritt 17,835 ms. Größter ausgewiesener Teilwert war `impactBodyPlanningMs` mit 17,550 ms. Die weiteren Maxima außerhalb der Physik lagen bei 14,100 ms für `damageMs`, 13,605 ms für `stabilityMs`, 13,555 ms für `returnMs`, 13,230 ms für `connectivityMs` und 4,325 ms für `directEditsMs`. [Langschritte und Teilzeiten](endstand-rx/matrix.md#langschritte-über-167-ms) · [Phasenmaxima](endstand-rx/matrix.md#phasenmaxima-außerhalb-der-physik)

**G2 PASS in allen neun SIMD6-Läufen.** Angegeben ist jeweils das Mittel je Schritt im langsamsten Fenster aus 60 aufeinanderfolgenden Schritten. Die Fremdlast der 471 Hostproben lag zwischen 1,59 und 27,50 Prozent, im Mittel bei 14,83 Prozent. Bei 98 der 132 Läufe überlappte mindestens eine Probe mit mehr als 15 Prozent Fremdlast. [Hostmessung](endstand-rx/host.jsonl)

| Fall | Lauf 1 | Lauf 2 | Lauf 3 |
|---|---:|---:|---:|
| F4 | 2,771 ms | 2,465 ms | 2,442 ms |
| Kugelfall | 5,731 ms | 5,760 ms | 5,532 ms |
| 600 Dachschnitte | 3,821 ms | 3,573 ms | 3,500 ms |

**A und B.** In allen zwölf Stoßtests wurden 20 externe Kugeln in Schritt 1 eingereicht. Die erste Zellabnahme lag in Schritt 2, die anfängliche Warteschlange war in Schritt 41 abgearbeitet. Das älteste Angebot wartete 38 Schritte. Erste Körperfreigabe und Bewegung waren in Schritt 105 und 106. In F4 wurden bei Eingabe in Schritt 30 sofort Zellen entfernt, mit erster SIMD6-Körperfreigabe in Schritt 100 und erster Bewegung in Schritt 110. Gegenüber der Basis bewegte sich F4 61 Schritte später (49 → 110) und das Hallendach 67 Schritte später (15 → 82). Der Kugelfall blieb bei Schritt 2. Im 600-Schritt-Fenster der SIMD6-Dachschnitte wurde kein Körper freigegeben oder bewegt. [Abarbeitung je Lauf](endstand-rx/matrix.md#beginn-und-abarbeitung-der-wirkung)

**G7.** In F4 stieg die Bruchstück-Partikelfraktion bei Schritt 900 von 14,7266 auf 18,3045 Prozent. Am jeweiligen Laufende stieg sie von 14,7266 auf 22,4404 Prozent (Schritte 1.111 → 1.381). Im Kugelfall sank sie bei Schritt 1.800 von 50,3209 auf 28,5697 Prozent. Die Zahl der Bruchstück-Partikelzellen sank dort von 33.631 auf 4.810 und der gleichzeitig vorhandene Partikelbestand von 34.380 auf 5.135. [F4- und Kugelfallabgleich](endstand-rx/matrix.md#bewegung-und-partikelfraktion-bei-gleichem-simd6-modus)

## Abnahmestand mit korrigierter Collider-Buchung

Playwright lief auf den vier eingefrorenen Abnahme-WASM-Dateien im sichtbaren Chrome auf der RX 7900 XTX mit Exitcode 0. Alle 120 Pflichtläufe und zwölf zusätzliche Hallendachläufe bestanden die gesetzten Testassertionen in 12,7 Minuten. Die G1-Überschreitungen wurden separat erfasst. Pro Fall und Bauart stimmten die Prüfsummen aller drei Wiederholungen am festen Vergleichsschritt und am Laufende überein. [WASM-Identitäten](../kern/abnahme/wasm.json) · [Konsolenprotokoll](abnahme-rx/playwright-console.txt) · [Messmatrix](abnahme-rx/matrix.md) · [Maschinenlesbare Matrix](abnahme-rx/matrix.json)

| Prüfpunkt | Abnahmestand |
|---|---|
| G1 · Kernzeit | **FAIL** für 16,7 ms als Obergrenze. 1.323 Langschritte in Pflichtläufen. Bei allen war `physicsStepMs` der größte gemessene Hauptphasenwert. Das Maximum von 36,465 ms trat im seriellen Scalar-Kugelfall, Wiederholung 2, Schritt 1.687 auf. Davon entfielen 35,725 ms auf `physicsStepMs`. |
| G3 · Arbeitseinheiten | **PASS** in 147.432 Schritten, davon 144.552 Pflichtschritte und 2.880 zusätzliche Hallendachschritte. Maximum 6.000 Einheiten. Die Collider-Buchung wurde für alle Schritte aus den Gzip-Rohdaten nachgerechnet. |
| G4 · Bilanz und Ereignisse | **PASS** in allen 147.432 Schritten. Ereignisse erfassten 8.946 implizite Verlustzellen mit 37.898,4375 kg. Der über Schrittgrenzen ausstehende Aufprallbestand war in dieser Matrix durchgehend null. |

Die CSV enthält Zeilen für alle 1.323 Langschritte mit Fall, Bauart, Wiederholung, Schritt, Gesamtdauer und allen aufgezeichneten Teilzeiten. Der Abgleich mit den Einzelläufen bestätigte jede Zeile und jeden Teilzeitwert. Die höchsten gemessenen Teilzeiten außerhalb der Physik waren `damageMs` 13,140 ms, `returnMs` 12,905 ms, `connectivityMs` 12,650 ms und `stabilityMs` 11,845 ms. Die Aufprallbruchplanung erreichte am Hallendach maximal 9,245 ms bei 9,490 ms Gesamtzeit (SIMD seriell, Wiederholung 1, Schritt 146). Im vorigen Endstand lag ihr Maximum in einem Hallendachlauf bei 17,550 ms. [Alle Langschritte als CSV](abnahme-rx/langschritte.csv) · [Phasenmaxima](abnahme-rx/matrix.md#phasenmaxima-außerhalb-der-physik)

Der gemessene Zeitrest `totalMs - physicsMs` lag in keinem der 144.552 Pflichtschritte und in keinem der 2.880 zusätzlichen Schritte über 16,7 ms. Sein Maximum lag in F3 SIMD6, Wiederholung 2, Schritt 36 bei 13,150 ms (13,170 ms gesamt, 0,020 ms Rapier, größte ausgewiesene Teilphase `damageMs` mit 13,140 ms). Das zusätzliche Hallendach erreichte maximal 11,945 ms Rest in SIMD6, Wiederholung 1, Schritt 15. Dort war `damageMs` mit 11,930 ms die größte ausgewiesene Teilphase. Der Rest enthält auch gemessene Unterbrechungen und Overhead. [Zeitrest je Umfang](abnahme-rx/matrix.md#zeitrest-nach-abzug-der-rapier-zeit)

**Collider-Buchung PASS.** In jedem Schritt galt `650 × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten`. Die 13.794 abgeschlossenen Operationen waren sämtlich vollständige Blockform- oder Nahtoperationen. Sie verteilen sich auf 4.920 Schritte mit Colliderarbeit und 8.966.100 Collider-Einheiten, genau 650 je Operation. Über alle 132 Läufe waren es 28.428.492 Rückführungseinheiten und 289.592.340 gesamte Arbeitseinheiten. In F4 wurden bei 1.446 vollständigen Operationen 939.900 Collider-Einheiten gebucht. [Zähler je Fall](abnahme-rx/matrix.md#arbeitseinheiten-für-rückführungskollider)

F4 SIMD6, Wiederholung 1, belegt die Korrektur bei ausgelastetem Budget. In den Schritten 363 und 364 nutzten beide Builds alle 3.000 verfügbaren Einheiten. Der Vorgänger meldete in jedem der beiden Schritte 500 Rückführungseinheiten und Colliderzeiten von 0,130 bzw. 0,065 ms. Der Abnahmestand meldet je eine abgeschlossene vollständige Collider-Operation und je 650 Collider- sowie Rückführungseinheiten, mit Colliderzeiten von 0,155 bzw. 0,070 ms. In Schritt 365 wechselte ein Körper mit 93 Rückführungseinheiten und ohne weitere Collider-Operation. Der alte Bericht hatte noch keinen Operationszähler. [Vorgänger-Rohdaten](endstand-rx/F4/simd-6t-1.steps.json.gz) · [Abnahme-Rohdaten](abnahme-rx/F4/simd-6t-1.steps.json.gz)

**G2 PASS in allen neun SIMD6-Läufen.** Angegeben ist jeweils das Mittel je Schritt im langsamsten Fenster aus 60 aufeinanderfolgenden Schritten. Die Fremdlast der 511 Hostproben lag zwischen 4,41 und 47,54 Prozent, im Mittel bei 18,21 Prozent. Bei 124 der 132 Läufe überlappte mindestens eine Probe mit mehr als 15 Prozent Fremdlast. [Hostmessung](abnahme-rx/host.jsonl)

| Fall | Lauf 1 | Lauf 2 | Lauf 3 |
|---|---:|---:|---:|
| F4 | 3,039 ms | 2,650 ms | 3,013 ms |
| Kugelfall | 5,663 ms | 7,185 ms | 5,724 ms |
| 600 Dachschnitte | 4,056 ms | 4,049 ms | 3,727 ms |

**A und B.** In allen zwölf Stoßtests wurden 20 externe Kugeln in Schritt 1 eingereicht. Erste Zellabnahme, Ende der anfänglichen Warteschlange, erste Körperfreigabe und erste Bewegung lagen in den Schritten 2, 41, 105 und 106. Das älteste Angebot wartete 38 Schritte. F4 begann in Schritt 110 zu bewegen (Basis 49), mit sofortiger Zellabnahme in Schritt 30 und erster Freigabe in Schritt 100. Das Hallendach bewegte sich erstmals in Schritt 82 (Basis 15), der Kugelfall in Schritt 2 wie in der Basis. Im 600-Schritt-Fenster der SIMD6-Dachschnitte wurde kein Körper freigegeben oder bewegt. [Abarbeitung je Lauf](abnahme-rx/matrix.md#beginn-und-abarbeitung-der-wirkung)

**G7.** F4 steigt gegenüber der Basis von 14,7266 auf 18,3045 Prozent beim festen Schritt 900 und am jeweiligen Laufende auf 22,4404 Prozent. Der Kugelfall sinkt bei Schritt 1.800 von 50,3209 auf 28,5697 Prozent. Diese F4- und Kugelfallwerte entsprechen dem Vorgänger-Endstand. [Vergleich](abnahme-rx/matrix.md#bewegung-und-partikelfraktion-bei-gleichem-simd6-modus)
