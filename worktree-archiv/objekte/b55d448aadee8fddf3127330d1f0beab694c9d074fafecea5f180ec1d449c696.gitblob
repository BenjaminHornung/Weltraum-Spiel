# Hestia Engine V2 · Rust-Kern · Phase B

**Die Übernahmeregel ist verfehlt.** M verarbeitet die Änderung vollständig in einem Schritt, überschreitet im Browser aber die Einzelgrenze. Der Haufen überschreitet beide Zeitgrenzen und erreicht keine vollständige Ruhe.

Basis `660fa69fab70dfa9cdde0d306da73e520a20e63e`, Branch `feature/hestia-engine-v2-phase-0-v1`. Der Spike koppelt die Zusammenhangssuche und Rapier in derselben Rust-Crate. Für Gelände nutzen beide Varianten Voxel-Collider. Für dynamische Fragmente unterscheiden sie sich in der Colliderform. Die Masse und den Schwerpunkt integrieren beide direkt aus den Zellen. Die Hauptachsen des Trägheitstensors werden in allen Szenen einschließlich Legacy in f64 berechnet und anschließend an Rapier f32 übergeben.

## Entscheidungsregel

| Regelpunkt | Ergebnis |
| --- | --- |
| Alle 72 TypeScript-Referenzdurchgänge stimmen | **Bestanden, 72/72.** Die separate Fugenprüfung besteht mit 1/1. |
| Browser M, Voxel | **Verfehlt.** Alle fünf Mittelwerte liegen unter 8 ms. In jedem Lauf überschreitet der Änderungsschritt 16,7 ms. |
| Browser M, Quaderverbund | **Verfehlt.** Alle fünf Mittelwerte liegen unter 8 ms. In jedem Lauf überschreitet der Änderungsschritt 16,7 ms. |
| Browser Haufen, Voxel | **Verfehlt.** Alle fünf Mittelwerte und längsten Schritte liegen über den Grenzwerten. |
| Browser Haufen, Quaderverbund | **Verfehlt.** Alle fünf Mittelwerte und längsten Schritte liegen über den Grenzwerten. |
| Bau mit dokumentierten Befehlen wiederholbar | **Bestanden.** Natives Release-Programm und Worker-WASM wurden aus dem zunächst fehlenden Verzeichnis `target-phase-b/` gebaut und in der Messreihe verwendet. |

[Hauptläufe als JSON](phase-b-raw.json) · [Geprüfte Zusammenfassung](phase-b-summary.json) · [72-Fall-Vergleich](reference-comparison-phase-b.json) · [Ist](reference-actual-phase-b.json) · [Erwartung](reference-expected.json) · [Frühere Fehlerprobe](reference-comparison-fault.json)

Die Hauptreihe lief am 28.11.2026 von 14:23 bis 14:39 Uhr bei Netzbetrieb auf einem Intel Core Ultra 7 255H mit 16 logischen Prozessoren. Der Browser war Chromium Headless Shell `159.0.8154.6`. Vor allen 60 Läufen wurde die Prozessliste geprüft. Die protokollierten Hostintervalle der Läufe überschneiden sich nicht. Insgesamt wurden 50.440 Schrittzeiten geprüft. Die CPU-Gesamtlast lag vor den Läufen bei 0,5–33,0 %, während der Läufe bei 0,0–66,3 % und danach bei 2,0–31,4 %. Die Stichproben und Top-Prozesse stehen in den Rohdaten.

- SHA-256 des nativen Programms `565a784b3f2b7eec503612fb329a67efbf1d7ae43679bf673cf29d6b5e3cecfa`
- SHA-256 des im Worker geladenen WASM `d0777cf7c9ae956016bcce65ae1ae4250ab0a3616d7895fce78dbb8da51dc8ce`

## Schrittzeiten und Streuung

Zeiten in ms. Angaben als Median [Minimum–Maximum] über fünf Wiederholungen. Ein Einzelwert steht für fünf gleiche Werte in dieser Auflösung. p50 und p95 sind die Mediane der fünf Laufperzentile und dienen nur zur Einordnung.

| Umgebung | Szene | Form | Schlechteste 60 Ø | Längster Schritt | Über 16,7 im Fenster | Über 16,7 im Lauf | p50 / p95 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Nativ | S | Voxel | 0,063 [0,054–0,066] | 0,775 [0,456–1,012] | 0 | 0 | 0,018 / 0,061 |
| Nativ | S | Quader | 0,062 [0,049–0,065] | 1,027 [0,409–1,036] | 0 | 0 | 0,017 / 0,048 |
| Nativ | M | Voxel | 1,542 [1,328–1,650] | 42,905 [42,406–46,474] | 1 | 1 | 0,019 / 0,944 |
| Nativ | M | Quader | 1,648 [1,641–1,910] | 31,031 [29,603–33,359] | 1 | 1 | 0,021 / 1,155 |
| Nativ | Haufen | Voxel | 18,944 [18,336–20,129] | 22,795 [21,421–26,669] | 49 [47–53] | 63 [59–78] | 0,090 / 15,084 |
| Nativ | Haufen | Quader | 19,646 [19,222–19,975] | 29,846 [27,548–30,669] | 45 [43–54] | 78 [61–81] | 0,676 / 15,700 |
| Browser | S | Voxel | 0,208 [0,201–0,225] | 5,385 [5,025–5,690] | 0 | 0 | 0,050 / 0,120 |
| Browser | S | Quader | 0,228 [0,207–0,262] | 6,035 [5,635–7,150] | 0 | 0 | 0,055 / 0,120 |
| Browser | M | Voxel | 3,290 [3,192–3,587] | 86,250 [80,860–86,760] | 1 | 1 | 0,060 / 2,120 |
| Browser | M | Quader | 3,124 [2,963–3,424] | 62,270 [60,200–68,060] | 1 | 1 | 0,060 / 2,835 |
| Browser | Haufen | Voxel | 21,593 [20,778–22,138] | 30,765 [26,875–32,135] | 60 | 97 [95–97] | 0,220 / 17,360 |
| Browser | Haufen | Quader | 17,717 [16,865–17,838] | 26,805 [23,700–28,610] | 34 [28–36] | 60 [52–65] | 0,295 / 15,320 |

S und M endeten in allen 40 Fällen nach 361 Schritten bei bestätigter Ruhe. In S entstand jeweils ein Fragment mit 384 Zellen. M entfernt 5.000 Zellen, löst 8.749 Fugen und übergibt in Schritt 61 jeweils 52 unregelmäßige Fragmente und 25 Einzelzellen an Rapier. Alle 77 Körper schliefen am Ende.

### Änderungsschritt M

| Umgebung | Form | Erzeugen | Anwenden | Zusammenhang | Fragmentbildung | Rapier-Übergabe | Physik | Gesamt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Nativ | Voxel | 6,65 [6,58–8,62] | 0,88 [0,87–0,89] | 6,18 [6,13–6,48] | 1,05 [1,03–3,02] | 3,56 [3,53–3,97] | 24,06 [23,66–26,22] | 42,91 [42,41–46,47] |
| Nativ | Quader | 7,19 [7,04–9,08] | 0,88 [0,88–0,93] | 6,19 [6,03–6,49] | 2,53 [2,36–5,32] | 3,83 [3,49–6,03] | 9,09 [8,98–9,85] | 31,03 [29,60–33,36] |
| Browser | Voxel | 11,88 [11,27–14,94] | 1,33 [1,25–1,38] | 9,46 [9,29–10,09] | 1,87 [1,74–1,89] | 6,15 [5,98–6,46] | 52,50 [51,02–55,04] | 86,25 [80,86–86,76] |
| Browser | Quader | 11,84 [11,05–13,68] | 1,34 [1,25–2,88] | 9,68 [9,19–10,45] | 5,49 [5,28–6,37] | 6,37 [6,29–6,57] | 26,76 [25,03–29,28] | 62,27 [60,20–68,06] |

Die Zusammenhangssuche beschriftete in jedem M-Lauf 12 Blöcke neu. Sie scannte 49.152 Zellplätze, beschriftete 31.864 belegte Zellen, besuchte 157 Komponenten und prüfte 4.472 Zellen an Blockgrenzen. Im Browser betrug der Median der Narrowphase 45,93 ms für Voxel und 18,90 ms für Quader. Der jeweilige Solver-Median betrug 6,04 und 7,28 ms.

| Form | Neue Paare | Aktive Paare | Rohmanifolds | Rohpunkte | Solver-Manifolds | Solver-Punkte |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Voxel | 983 | 328 | 17.936 | 16.432 | 898 | 3.066 |
| Quaderverbund | 514 | 244 | 7.525 | 30.850 | 1.493 | 4.943 |

Diese Kontaktzahlen waren in allen Hauptläufen der jeweiligen M-Variante gleich. Im Folgeschritt entstanden keine neuen Paare. Broadphase, Narrowphase, Inseln, Solver und CCD stehen für beide Schritte im Profil jeder Wiederholung. Der Profiler misst den Kostenanteil der Narrowphase. Die interne Ursache des Zeitunterschieds zwischen den Formen wurde nicht isoliert.

### Speicher

Höchster beobachteter Speicher in MiB als Median [Minimum–Maximum]. Browserwerte zeigen WASM-Linear-Memory und anschließend die Summe der Chromium-Working-Sets.

| Umgebung | Szene | Voxel | Quaderverbund |
| --- | --- | --- | --- |
| Nativ | S | 5,7 [5,6–5,7] | 5,7 [5,7–5,8] |
| Nativ | M | 65,3 [65,0–65,3] | 59,9 [59,9–60,2] |
| Nativ | Haufen | 23,4 [23,3–23,6] | 30,0 [30,0–30,1] |
| Browser | S | 1,5 / 223,7 [223,3–226,8] | 1,6 / 225,5 [223,6–226,2] |
| Browser | M | 55,5 / 280,2 [277,6–280,9] | 50,9 / 275,7 [273,5–276,2] |
| Browser | Haufen | 16,4 / 251,2 [250,7–254,0] | 20,9 / 256,7 [256,3–259,7] |

### Haufen nach 30 s

Die vier Kombinationen lieferten je fünfmal denselben Stabilitätsbefund. Alle 20 Läufe erreichten die Simulationsgrenze. Keine Probe hatte eine Überlappung beim Einsetzen. Die Endprüfungen für Masse, Schwerpunkt, Trägheit und endliche Werte bestanden.

| Umgebung | Form | Schlafen / bewegen sich | Rand / Boden im Lauf verletzt | Ruhen nur auf Fragmenten | Fragmentpaare am Ende | Lagen | Höhe in m |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Nativ | Voxel | 179 / 21 | 24 / 21 | 120 | 396 | 10 | 4,46 |
| Nativ | Quader | 179 / 21 | 22 / 21 | 129 | 411 | 12 | 4,39 |
| Browser | Voxel | 179 / 21 | 26 / 21 | 131 | 406 | 9 | 4,39 |
| Browser | Quader | 180 / 20 | 24 / 20 | 125 | 406 | 11 | 4,67 |

Die erste Randverletzung trat bei Schrittindex 189 bis 197 auf. Die erste Bodenverletzung folgte bei Index 253 bis 278. Alle Körper, die irgendwann unter die Bodenebene gelangten, überschritten auch irgendwann den Rand. Die ausgetretenen Körper bleiben Teil des Lastprofils und der Stabilitätsprüfung. Der jeweilige Austrittspfad durch oder über die Wand ist offen.

| Umgebung | Form | 0,5 s | 1 s | 2 s | 4 s | 8 s | 16 s | 30 s | Maximum |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Nativ | Voxel | 120 | 200 | 200 | 194 | 23 | 21 | 21 | 200 |
| Nativ | Quader | 120 | 200 | 199 | 195 | 38 | 21 | 21 | 200 |
| Browser | Voxel | 120 | 200 | 200 | 194 | 21 | 21 | 21 | 200 |
| Browser | Quader | 120 | 200 | 200 | 196 | 20 | 20 | 20 | 200 |

Die Tabelle zeigt die Zahl der bewegten Körper. Die Rohdaten enthalten den Verlauf für jeden Schritt. Der frei fallende Haufen bildet 120 bis 131 tragende Endlagen ausschließlich auf anderen Fragmenten. Vollständige Ruhe und Begrenzung auf die Mulde wurden in keiner Kombination erreicht.

### Sichtbare Chrome-Kontrollen

Ein separater Lauf je Szene mit Voxel-Form und Chrome `158.0.8127.89` im Headed-Modus. Diese Werte gehen nicht in die fünf Hauptwiederholungen ein.

| Szene | Schlechteste 60 Schritte Ø in ms | Längster Schritt in ms | Über 16,7 ms im Lauf |
| --- | --- | --- | --- |
| S | 0,242 | 6,835 | 0 |
| M | 3,571 | 89,005 | 1 |
| Haufen | 20,426 | 24,790 | 89 |

Der sichtbare Haufen-Lauf hatte nach 30 s 179 schlafende und 131 auf anderen Fragmenten ruhende Körper. 26 Körper überschritten den Rand, 21 unterschritten die Bodenebene. [Sichtbare Rohdaten](phase-b-headed.json), [Zusammenfassung](phase-b-headed-summary.json)


## Haufen aus gebrochenem Material

Der Seed `68800214` setzt für zwei massive Vorratskörper von je 36 × 16 × 36 Zellen ein Raster von 6 × 3 × 6 Voronoi-Keimen. Je Körper entfernt derselbe Änderungsweg wie bei M 64 Zellen. Die Fugenmaske und die Zusammenhangssuche liefern 108 bzw. 109 Fragmente. Drei Stücke verfehlen die Grenzen 50 bis 500 Zellen. Nach deterministischem Mischen bleiben 14 zulässige Stücke als Überschuss zurück. Die 200 ausgewählten Fragmente haben je 54 bis 363 Zellen. Insgesamt sind es 38.617 Zellen. Alle Fragmente haben wenigstens eine fehlende Zelle innerhalb ihrer umschließenden Quaderform. Ihre Formen stammen aus dem Bruch. [Freigabeprobe](a3-pile.json), [Prüfung der Freigabeprobe](a3-gate.json)

| Zellen je Fragment | Anzahl |
| --- | ---: |
| 50–99 | 4 |
| 100–149 | 39 |
| 150–199 | 69 |
| 200–249 | 61 |
| 250–299 | 22 |
| 300–349 | 4 |
| 350–399 | 1 |
| 400–500 | 0 |

Die Mulde ist außen 8 m × 8 m groß. Ihr Boden ist zwei Zellen bzw. 0,25 m dick. Die Voxelwände reichen bis Y = 3 m. Die Winkel um X, Y und Z sowie beide seitlichen Koordinaten kommen aus dem Seed. Die Zentren liegen in einem 3,7 m × 3,7 m großen Bereich über der Öffnung. Pro Schritt werden vier Fragmente eingeworfen. Alle 200 sind nach 50 Schritten bzw. rund 0,83 s eingefügt. Für die Höhe sucht der Kern die erste freie Lage über der Wandoberkante und den aktuell vorhandenen Körpern. Er prüft dazu konservative umschließende Quader. Dadurch kann die Einwurfhöhe auf die aktuelle Lage der anderen Körper reagieren. Die Fragmentformen, Winkel, seitlichen Koordinaten und der Einwurftakt bleiben zwischen den Varianten gleich.

Zwei umschließende Quader dürfen sich bei der Projektion auf X/Z schneiden. Ihre Volumen müssen beim Einsetzen getrennt sein. Zum Gelände besteht Abstand, weil jeder Einwurf vollständig über der Wandoberkante beginnt. Danach bewegt der Solver die Körper frei. Im Freigabelauf liegen 197 Einwürfe über der seitlichen Projektion bereits vorhandener Körper. Alle Einwürfe haben null Volumenüberschneidungen. In jedem der vier Freigabeläufe bewegen sich zeitweise alle 200 Körper gleichzeitig.

## Messaufbau

Jede Kombination aus S, M und Haufen, Voxel-Form und Quaderverbund sowie nativem Prozess und Browser-Worker hat fünf Wiederholungen. Pro Wiederholung startet der Läufer einen neuen Prozess bzw. ein neues Playwright-Chromium. Die Reihenfolge springt in jeder Runde um fünf Positionen durch die zwölf Fälle. Die Startposition rückt pro Runde um eins weiter. Vor jedem Lauf prüft der Läufer die Prozessliste. Eine lokale Dateisperre schützt die Reihe vor einem zweiten Lauf desselben Messskripts.

Die Physik rechnet mit `dt = 1/60 s`. Der Läufer plant die Eingaben im selben Takt. Er behält überfällige Schritte bei. S und M erhalten nach 60 Vorlaufschritten eine kompakte Änderungsbeschreibung. Nach der Änderung laufen mindestens 300 weitere Schritte. Ruhe gilt bei Rapier-Schlaf oder maximal 0,05 m/s und 0,1 rad/s. Das Ende erfordert 30 aufeinanderfolgende ruhige Schritte. Für S und M liegt das technische Sicherheitslimit bei 3.600 Schritten. Für den Haufen gilt die Grenze von 1.800 Schritten bzw. 30 s. Referenzexport, Blockaufbau und Herstellung der Haufen-Rohlinge liegen vor dem Messfenster. Der Einwurf einschließlich Auswahl der Startposition, Collider-Aufbau und Aufprall liegt im Messfenster.

Die Schrittzeit beginnt beim Eingang im Worker oder bei Übergabe an den nativen Kern. Sie endet nach Rapier. Für S und M sind Erzeugung, Anwenden, Zusammenhang, Fragmentbildung, Übergabe und Physik getrennt erfasst. Danach zählt der Spike bewegte Körper und prüft beim Haufen die Grenzen. Die Ruheschwelle und die Zustände pro Schritt stehen im JSON. Ein verlassener Rand wird pro Körper gezählt, sobald belegtes Zellvolumen über die äußere X/Z-Grenze reicht. Die körperbezogene Bodenprüfung zählt belegtes Volumen unter Y = 0. Der Bericht nennt Endbefunde und Verletzungen im gesamten Lauf.

Ausgewertet wird das gleitende 60-Schritt-Fenster mit dem höchsten Mittel. Zu diesem Fenster und dem gesamten Lauf zählt der Läufer Schritte über 16,7 ms. Der längste Schritt gehört zur Entscheidungsregel. p50 und p95 verwenden den aufgerundeten Rang und dienen nur zur Einordnung. Die Host-Telemetrie erfasst CPU-Gesamtlast und Top-Prozesse vor, während und nach jedem Lauf sowie den Netzstatus. Speicher ist das höchste beobachtete Working Set nativ. Im Browser stehen WASM-Linear-Memory und die Summe der beobachteten Chromium-Working-Sets getrennt. Gemeinsam belegte Seiten können in dieser Summe mehrfach vorkommen.

## Rapier-Herkunft

Die exakte Zuordnung der archivierten Quellen zum aktiven R05-WASM ist **nicht belegbar**. Aktives WASM, eingebettete Bytes und archivierte R05-Ausgabe haben SHA-256 `f26e8ca898782fc1d903971bfa5c71a4b92bd7ed4c32df05e677faee9e18d0bb`. Der archivierte Rohbuild hat den Profilwert `9f6a79d440b1d4f102624752109fade394f4460bea8ed7992ea52be3b38efc37`. Der Lockfile trifft mit LF den Profilwert `49d71b43e4c15d137121f19b917d110f28ab6e49334f5b77bf8de1d75fec2762`. Die Eingabeliste für den historischen Quelldigest fehlt. Der Nachbau mit der verfügbaren Toolchain liefert einen anderen Roh-WASM-Hash.

Verwendet werden die archivierten R03-Pfadabhängigkeiten Rapier 0.36.0 und Parry 0.31.1. Parry enthält den Fix für positive Zieldistanzen bei Voxel-Shape-Casts. 0.21.0 bezeichnet den historischen TypeScript-Wrapper. Der Spike verwendet eigene Worker-Exporte, die Rapier-Features `fem` und `profiler`, `web-time` 1.1.0 und wasm-bindgen 0.2.130. Sein Lockfile und der erzeugte WASM-Artefaktstand weichen vom R05-Wrapper ab. [Quellprüfung und genaue Lockfile-Abweichungen](PHASE-A.md), [Hashbelege](r05-hashes.json)

## Reproduktion

Aus der Worktree-Wurzel ausführen. Das portable Rust benötigt das Ziel `wasm32-unknown-unknown` und die portabel installierte CLI `wasm-bindgen 0.2.130`. Die MSVC- und WDK-Pfade setzt `build.ps1`. Die genaue Toolchain-Einrichtung steht im [A2-Bericht](PHASE-A.md#a2-bauen-und-wiederholen). Für eine Wiederholung im gleichen Checkout einen unbenutzten Zielnamen und frische Ausgabenamen wählen.

```powershell
$spike = './spikes/engine-v2-v2-kern'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$target = 'target-phase-b'
& "$spike/build.ps1" native $target
& "$spike/build.ps1" wasm $target
& "$spike/build.ps1" reference-test $target
& $node --experimental-transform-types "$spike/reference.mjs"
& $node "$spike/compare.mjs" $target repeat-b
& "$spike/measure.ps1" -Phase A -Scene Pile -Steps 180 -TargetDirectory $target -Output repeat-a3
& $node "$spike/matrix.mjs" repeat-a3.json $target
& "$spike/measure.ps1" -Phase B -Repeats 5 -TargetDirectory $target -Output repeat-b
& $node "$spike/matrix.mjs" repeat-b.json $target
& "$spike/measure.ps1" -Phase B -Runtime browser -Variant Voxels -Headed -TargetDirectory $target -Output repeat-headed
```

## Frühere Fehlversuche

Der A2-Platten-Haufen bildete 16 weitgehend getrennte Türme mit ebenen Auflageflächen. Dieser Pilot wurde als Haufen abgelehnt. Beim alten Fragment 174 bleibt die Unterscheidung zwischen Überfliegen und Wanddurchtritt offen, weil seine Austritts-AABB am Ost-Rand X = 9,250 m von Y = 1,210 bis 2,341 m reichte und damit die Wandoberkante Y = 1,625 m überspannte. Die Spur belegt den Austritt vor dem Unterschreiten der Bodenebene. [Platten-Pilot](a2-verified-pile.json), [Alter Fehllauf](pilot-final.json), [Bahn mit CCD](a2-verified-legacyccd.json)

Die eigenen Build-Ziele `target-b/` aus dem ersten Bauversuch und `target-a2-verified/` aus A2 wurden nach der Verifikation entfernt. Beide Reihen und ihre JSON-Belege bleiben erhalten. Das einzige verbleibende Build-Ziel ist `target-phase-b/`.
