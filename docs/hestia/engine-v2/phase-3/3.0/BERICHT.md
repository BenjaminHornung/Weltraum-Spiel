# Paket 3.0 · Lagune

Basis ist `feature/hestia-engine-v2-phase-2-3b` auf `1a115d77`. Der Durchstich läuft auf dem lokalen Branch `feature/hestia-engine-v2-phase-3-0`.

**Aktueller Stand.** Nach der ersten Farbkorrektur wurden auch Geländeformen, Vegetation, Riff, Wolken und Dunst überarbeitet. Die abschließenden Zahlen, Bilder und Unterschiede stehen in der [Nachmessung](NACHMESSUNG-FORMEN.md). Die folgenden Messwerte dokumentieren den Vorgängerstand `7a0c6af6`.

## Aufbau und Prüfplan

1. Eine Höhenfunktion beschreibt die Inseln, den terrassierten Fels und die Sandufer. Der Worker übergibt dem Kern die Höhen der 512 × 512 Spalten im Nahbereich. Eine Spalte entspricht 0,125 × 0,125 m. Die WASM-Welt verwendet die bestehende Sprengplatz-Physik.
2. Der Renderer nutzt die Kernbelegung für den zerstörbaren Nahbereich. Fernterrain und Pflanzen werden ausschließlich gezeichnet. Wasser, Schaum und Wolken sind Darstellungseffekte.
3. Dieselbe Uferstelle wird über einen normalen Mausklick gesprengt. Browser-Zeitstempel, Pixelvergleich und separate Aufnahmen des Chrome-Compositors prüfen unterschiedliche Teile der Bildausgabe.
4. RTX PRO 500 und Arc Pro 140T laufen bei 1920 × 1080 nacheinander mit Netzprüfung, Prozessstichproben und der gemeinsamen Hestia-Messsperre. Maxima und p95 werden getrennt ausgewiesen.

## Kernprüfung

Beide WASM-Varianten wurden neu gebaut. Die 17 nativen Tests und alle 72 Referenzfälle bestanden. Für die Seeds 17845293 und 781346 wurde der Belegungsinhalt des initialen WASM-Snapshots spaltenweise rekonstruiert. Alle 262.144 Spalten je Seed stimmten mit der Höhenkarte überein. Darunter waren jeweils 2.048 Prüfungen an den vier Außenkanten. Die beiden Gelände enthielten 6.643.759 beziehungsweise 6.880.259 feste Zellen.

## Ergebnis

Die Lagune startet unter `http://127.0.0.1:5188/?engineV2=lagune`. Ein Linksklick sprengt eine Kugel aus dem anvisierten Nahgelände. Die Referenzkamera verwendet Startwert 17845293. Über `&seed=781346` lässt sich die zweite geprüfte Landschaft öffnen. Die Höhenprobe erkannte eine vertauschte X/Z-Adressierung im WASM-Snapshot. Nach dem Rückbau des Testfehlers bestanden beide Seeds.

[Zielbild 12463 und Browserbild nebeneinander](Vergleich-12463.jpg) · [Startbild in 1080p](lagune.png) · [nach der Explosion](lagune-nach-explosion.png) · [Blick beim Verlassen des Nahbereichs](kernkante.png)

| Abnahmepunkt bei 1920 × 1080 | RTX PRO 500 | Arc Pro 140T |
|---|---|---|
| GPU je Bild, einschließlich Spitzen | **Verfehlt.** 4 von 1.984 Bildern über 8 ms, Maximum 18,19 ms | **Verfehlt.** 2 von 1.821 Bildern über 16 ms, Maximum 16,64 ms |
| Schrittgrenze 16,7 ms nach der Explosion | **Verfehlt.** 2 Überschreitungen in 900 Schritten, Maximum 18,8 ms | **Verfehlt.** 11 Überschreitungen in 900 Schritten, Maximum 41,5 ms |
| Schlechteste 60 Schritte im Mittel, Ziel ≤ 8 ms | 8,64–10,69 ms | 6,33–11,42 ms |
| Erste sichtbare Änderung, höchstens zwei Bilder | **Erfüllt.** Bild 2 in allen drei Compositor-Aufnahmen, 24,3–37,6 ms | **Erfüllt.** Bilder 2, 1 und 1, 16,9–39,5 ms |
| Zerstörbarer Nahbereich | 64 × 64 m, Klick entfernt direkt 6.347 Zellen | Gleicher Seed, Treffer und Zellzahl |
| Fernbereich und Sichtweite | Gezeichnete Terrainoberfläche in 1.040,5 m nachgewiesen | 1.040,5 m |
| Bildrate der drei Zeitmessungen | 58,6–59,0 Bilder/s | 37,3–52,3 Bilder/s |

Die drei langen Zeitläufe je Karte enthalten je 300 Kernschritte nach dem Klick. Die sechs kürzeren Sichtprüfungen liefen separat mit Chrome-Compositor-Aufnahme. Auch dort traten zu lange Kernschritte auf, bis 39,7 ms auf der RTX und 24,7 ms auf der Arc. Die Sichtprüfung vergleicht das erste veränderte Bild am Treffer mit dem Bild vor dem Klick. Sie erfasst den Compositor vor der physischen Bildschirmausgabe.

### Aufschlüsselung der GPU-Zeit

Spanne der drei p95-Werte je Karte in Millisekunden. Hintergrund, Himmel und das Zusammensetzen der beleuchteten Flächen sind in der Komposition enthalten. Bildzeit und Durchgänge haben jeweils ein eigenes Perzentil.

| Durchgang | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Geometrie von Gelände und Körpern | 0,44–0,45 | 2,96–3,22 |
| Licht | 0,89–0,94 | 3,53–4,70 |
| Pflanzen | 0,44–0,51 | 2,22–4,00 |
| Wasser | 0,27–0,29 | 0,59–0,73 |
| Komposition mit Himmel | 0,45–0,54 | 1,46–1,72 |
| Gesamtes Bild | **2,62–2,89** | **12,01–13,40** |

Auf der RTX lagen alle vier Überschreitungen in den Bildern 11–14 der ersten Runde, vor der Explosion. Im längsten Bild entfielen 8,92 ms auf die Geometrie. Auf der Arc überschritten Bilder 303 und 362 im Nachlauf die Grenze. Im ersten kosteten Licht und Pflanzen zusammen 8,8 ms, im zweiten die Geometrie allein 8,5 ms. Die Rohzeiten erlauben keine eindeutige Zuordnung zu GPU-Takt, Treiber oder Hintergrundlast.

Im längsten Kernschritt der Arc liefen 21,9 ms in der Physik, 14,1 ms in der Freigabe und 4,4 ms in der Zusammenhangsprüfung. Die Transfer-Unterzeiten sind in der Freigabe enthalten. Die Kernmessung verwendet die vorhandenen Sprengplatz-Regeln. Der Auftrag für Physik und Freigabe erhält den reproduzierbaren Treffer (x = 12 m, z = 42 m) und die Einzelzeiten. Eine kleinere Explosion würde diesen Vergleich verändern.

### Gelände, Licht und Speicher

Die sieben Stufen verwenden Zellkanten von 0,125 / 0,25 / 0,5 / 1 / 2 / 4 / 8 m. Kern und Ferngelände teilen die Höhenfunktion und am Außenrand das 0,125-m-Raster. Der Wechsel über den Rand war in der aufgezeichneten Kamerafahrt ohne offenen Spalt. Die Kernkantenprobe prüft die Höhe jeder Randspalte. Die Stufen sind ortsfest. Bei freiem Flug in der Ferne sieht man die gröberen Zellen.

7 Pflanzenvorlagen verwenden ein Raster von 3,125 cm und 3 Detailstufen. Die Szene enthält 5.600 Instanzen. Im Nahbereich läuft die Voxelbeleuchtung 2b. In der Ferne verwendet der Renderer vereinfachtes Sonnenlicht, Dunst und eine statische Abschattung in Reichweite der Kronenmaske. Die transparente Wasserfläche zeigt den Grund und hellen Schaum am Ufer. Wasser und Pflanzen haben in diesem Stand keine eigene Simulation.

Der Renderer zählte am Ende der Läufe **129,17–129,29 MiB** für seine angelegten GPU-Puffer und Texturen. Davon entfielen 7,94 MiB auf Ferngeometrie und 0,67 MiB auf Pflanzenpuffer. Treiberreserve, Ausgabekette und kurzzeitiger Diagnose-Readback sind in dieser Ressourcenrechnung nicht enthalten. Der lineare WASM-Speicher betrug vor der Explosion **24,88 MiB**, danach **27,75–34,69 MiB**. Das ist die Größe des WASM-Speichers einschließlich freier Kapazität.

### Bildvergleich und offene Unterschiede

Im Referenzbild liegen helle Sand- und Ockerflächen zwischen dicht bewachsenen Felsen. Im früheren Browserbild lag fast überall dasselbe stumpfe Grün. Nach der zweiten Bildkritik von Fable 5.2 High sank der Anteil entsättigten Olivs über das gesamte Bild von 14,27 % auf 1,48 %. Die Farbmuster, Koordinaten und verbleibenden Abweichungen stehen in der [Farbvorgabe](FARBVORGABE.md). Die [Planner-Übergabe](PLANER-UEBERGABE.md) enthält die Entscheidungen zur Wiederverwendung in anderen Biomen.

Die Inseln sind noch rundlicher und regelmäßiger terrassiert als in 12463. Hänge und Buchten haben weniger dichten Unterwuchs und weniger tiefe Schatten. Viele Bäume haben ähnliche Silhouetten. Der Meeresgrund ist sichtbar, doch Riffgruppen, Glanzlichter und Schaum wirken gleichförmiger als in der Vorlage. Das Startbild zeigt höhere Berge und größere Wolkenflächen. Das sind sichtbare Unterschiede. Ob mehr Geometrie oder andere Materialparameter das bessere Kosten-Nutzen-Verhältnis liefern, ist offen.

### Messbedingungen und Daten

12 gültige Fälle bei Netzbetrieb und exklusiver Hestia-Messsperre. In Runde 3 erkannte die Prozessüberwachung ein zusätzlich gestartetes `sprengplatz.exe` und brach ab. Die beiden offenen Arc-Fälle liefen anschließend einzeln auf denselben Build-Dateien. Die 80 Host-Stichproben der gültigen Fälle meldeten Netzbetrieb und 12–87 % Gesamt-CPU. Der zusätzliche Prozesszähler für Hintergrundlast lieferte einzelne Werte über 100 % und eignet sich nicht als Anteil der gesamten CPU. Die [komprimierten Messdaten](Messdaten.json.gz) enthalten die gültigen Zeitreihen, die Host-Stichproben, Compositor-Bildvergleiche und den ausgeschlossenen Versuch.

Der erste Versuch `lagune-01` enthielt fehlerhafte Arc-Zeitstempel für einen unbeschriebenen Query-Slot. Die Endmessung verwendet die Abfolge der tatsächlich geschriebenen Abfragen und prüft die Plausibilität gegen das CPU-Zeitfenster bis zum GPU-Abschluss. Im Zeitfenster der sechs langen Läufe fehlte kein Zeitstempel.

Der Produktionsbuild mit TypeScript, Vite und R05-Prüfung bestand. Die Browser-Regression meldete 9 bestandene Tests. Der separate Lagunen-Messfall wurde in diesem Aufruf planmäßig übersprungen und in den zwölf Messfällen ausgeführt. Das Paketmanifest und die Lockdatei sind bytegleich zur Basis.

### Bauen und starten

PowerShell, zuerst aus der Wurzel dieses Worktrees. Die lokale Node-Toolchain enthält Node 22.23.5. Für die Buildskripte des Kerns wird die für Hestia eingerichtete Rust-Toolchain verwendet.

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 test
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-scalar
& $pwsh -NoProfile -File engine/hestia-core/build.ps1 wasm-simd
Set-Location apps/weltraum-browser
$tools = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$node = Join-Path $tools 'node.exe'
$env:Path = "$tools;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
& $node "$tools/node_modules/npm/bin/npm-cli.js" ci --offline
& $node "$tools/node_modules/npm/bin/npm-cli.js" run build
& $node --experimental-strip-types ./tests/engine-v2/lagune-hoehen.mjs
& $node ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
```

Für die Messreihe den eigenen Preview-Server zuerst beenden. Playwright startet seinen eigenen Server auf Port 5188. Einen freien Ausgabenamen wählen.

```powershell
& $node ./tests/engine-v2/run.mjs --suite=lagune --tag=lagune-wiederholung --repeats=3
& $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
```
