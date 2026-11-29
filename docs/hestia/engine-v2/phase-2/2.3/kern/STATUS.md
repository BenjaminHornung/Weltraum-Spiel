# Kern für Paket 2.3

Der Worker-Vertrag vom 29.11.2026 steht in [SCHNITTSTELLE.md](../SCHNITTSTELLE.md).

- Sprengplatz: `new World(17845293n)`.
- Haufen: `new World(17845293n, 1, 400)` oder `new World(17845293n, 1, 800)`.
- Einsturz: `new World(17845293n, 2)`, danach `world.submit_remove_supports()`. Die Halle steht über x 2 bis 27 m und z 2 bis 14,5 m. Das Gelände beginnt bei y 0.
- `configure_work(workBudgetMs, particleThreshold, activeLimit)` setzt das Kernbudget vor dem ersten Schritt.

Scalar und SIMD liegen in `apps/weltraum-browser/public/engine-v2/{scalar,simd}/`. Bruchstücke verwenden Voxel-Collider. Der Referenztest prüft die exakte Quaderzerlegung weiter.

## Freigabe und Haufen

Das Freigabebudget beträgt standardmäßig 6 ms. Der Kern zieht eine Physikreserve aus den jüngsten Schritten und 2 ms zusätzlichen Puffer vom Schrittziel ab. Die erste Charge enthält höchstens zwei Körper, damit der erste Kontaktaufbau klein bleibt. Danach begrenzen die verbleibende Zeit und der geschätzte Aufwand die Charge. Der Kern sortiert innerhalb einer Freigabewelle nach der nächsten belegten Zelle eines Fragments zum Änderungszentrum. Er erneuert jeden betroffenen Gelände-Collider je Charge einmal.

Haufen 400 und 800 verwenden 16 m und 20 m breite Mulden mit 11 m und 12 m Wandhöhe über dem Boden. Die Wände sind jeweils 1,5 m stark. Bis zu zwei bzw. vier Körper starten je Schritt, wenn unterhalb von 6 m über dem Muldenboden eine freie Startposition liegt. Die verfügbare Einwurffläche reicht bis 0,25 m an die Innenwand heran. Der Kern berücksichtigt dafür die Größe und Drehung des Körpers. Zuvor erreichten die temporären Stapel fast den Rand. In einer 800er-Probe gerieten zwei Körper schrittweise in den Boden. Steifere statische Kontakte verhinderten diese Austritte nicht. Die niedrigere Einwurfhöhe begrenzt die Belastung aus wiederholten hohen Stürzen. CCD, Austrittszählung und die getrennten Zähler für bewegte und wache Körper bleiben aktiv. Im Haufen bleiben Aufprallzerlegung und Rückführung für die reine Physikkalibrierung aus.

## Einsturz und Aufprall

`materials.json` führt Dichte, Kontaktkraftgrenze und Abmessungen des Bruchmusters je Material. Der Kern speichert die Stoff-ID an jeder belegten Zelle. Einsturz verwendet getrennte Materialien für Dach und Wände, Stützen und Boden.

Die Halle übernimmt das L-Dach mit 200 × 1.000 Zellen, die 3.200 Stützzellen und zwei Bodenschichten. Das Gelände nutzt einen lokalen Boden mit 144 Bodenblöcken. Die 4.063 statischen Blöcke der synthetischen L-Referenz sind daher kein Lastmerkmal dieser Szene. `submit_remove_supports()` entfernt die tragenden Zellen sofort und löst anschließend die Fugen zwischen den Dachfeldern.

Der Kern summiert die normalen Rapier-Kontaktimpulse je Kontaktfläche und teilt sie durch die Schrittdauer. Für Schaden muss die Annäherung in Normalenrichtung mindestens 0,75 m/s betragen. Jede betroffene Zelle prüft die Kraft gegen ihre Materialgrenze. Der Aufprall löst Fugen in einem Radius von drei Zellen. Splitter zählen als Partikel. Die übrigen Teile laufen durch den Zusammenhangsindex. Kindkörper übernehmen die Pose und die Geschwindigkeit ihres Schwerpunkts vom bisherigen Körper.

Die Bilanz enthält den Zellbestand und die Masse in kg. Sie zählt Gelände, Körper, abgetragene Partikel, direkt entfernte Zellen sowie beim Haufen den noch nicht eingeworfenen Vorrat. Geänderte Körper und Partikel behalten die ursprüngliche Stoffmasse.

## Nacharbeit 2c

Das Aufnahmelimit zählt wache Körper. Rapier kann bei Kontakt bereits vorhandene Körper aufwecken. Das Weltprotokoll meldet die Gesamtzahl als `bodyCount`. Ist das Limit 240 Warteschritte nach festgestellter Abtrennung noch erreicht, gibt der Kern das Fragment im nächsten verfügbaren Budget als Partikel frei. Die Wartezeit bleibt bei einer erneuten Geländeanalyse erhalten. `releaseWaitMaxSteps` und `releaseWaitMeanSteps` zählen alle freigegebenen Fragmente einschließlich Partikeln. `oldestQueuedWaitSteps` zeigt das Alter des ältesten noch wartenden Fragments.

Rapier entscheidet weiter über Schlaf und Aufwachen. Für Trümmer außerhalb der Haufen-Kalibrierung beträgt die lineare Schlafreferenz eine Zelle pro Sekunde (0,125 m/s). Rapier prüft den tatsächlichen Versatz der Pose und entscheidet gemeinsam für jeden Kontaktverbund. Die lineare Dämpfung von 0,35 und die Winkeldämpfung von 4,0 bauen Restbewegung ab. Nach 30 Schlafschritten prüft der Kern die Trümmer von unten nach oben. Körper mit alleiniger Auflage auf einem anderen Physikkörper warten auf ein neues Kontaktergebnis nach dessen Rückführung. Pro Schritt sind nach abgeschlossenem Geländeumbau und Freigabe bis zu vier Rückführungen im verfügbaren Arbeitsbudget möglich. Betroffene Gelände-Collider werden nach der Charge gemeinsam aufgebaut.

Der Kern überträgt Zellmitten aus der aktuellen Pose ins Raster. Bei einer Kollision sucht er freie Zellen bis zu zwei Zellschritte entfernt. Hüllquader grenzen die Suche ein. Die Kollisionsprüfung verwendet die belegten Voxel anderer Körper und Rapiers Kontakttoleranz von 5 mm. Nur Zellen mit Flächenanschluss ans Gelände bleiben im Raster. Die übrigen gehen mit ihrer Masse an Partikel. `returnTransfers` zeigt die Aufteilung je Körper. `returnStats` enthält Summen, größte und mittlere Abweichung zum Geländeanteil sowie tatsächlichen Verlust oder Zugewinn über Gelände- und Partikelanteil zusammen.

Der Abnahmefall `repeat-sphere` läuft mit Seed `17845293`, Radius 14 Zellen und Impulsparameter 2. Der erste Treffer erfolgt vor Schritt 61, die folgenden im Abstand von 120 Schritten (2 s Simulationszeit). Die Zellfolge ist `[112,31,80]`, `[184,11,136]`, `[256,11,136]`, `[328,11,136]`, `[184,11,208]`, `[256,11,208]`, `[328,11,208]`, `[184,11,280]`, `[256,11,280]`, `[328,11,280]`. Auf den letzten Treffer folgen 2.400 Schritte Ruhezeit (40 s Simulationszeit). Die Probe endet bei Schritt 3.541. Mindestens 80 % der zurückgeführten und am Ende noch vorhandenen Körper sollen Gelände geworden sein. Der Kern zählt dazu Rückführungen mit mindestens einer Geländezelle. Die Prüfung kontrolliert außerdem die Warteschlange, die Bilanz und im Browser die Schrittgrenze.

## Geprüft

- Nativ `72/72 Referenzfälle stimmen` und `13 passed; 0 failed`.
- Drei Fehlerproben ließen die jeweilige Assertion scheitern. Ohne Partikeleintrag fehlten in der Einsturzbilanz 17 Zellen. Ohne Festigkeitsvergleich beschädigte ein schwacher Rapier-Kontakt den Boden. Ohne Sortierung kam ein weiter entferntes Fragment vor einem näheren. Rückbau und Tests auf den Endständen sind abgeschlossen.
- Scalar und SIMD führten M mit 5.000 direkt entfernten Zellen und 52 Körpern aus. Sphere entfernte 4.992 Zellen und erzeugte 45 Körper. Beide Fälle gaben bis zu sechs Körper je Schritt frei. Beide WASM-Smokes gaben das gesamte Dach frei, entfernten 3.200 Stützzellen und beobachteten Aufprallschäden an Boden und Körpern bei geschlossener Bilanz.
- Die SIMD-Funktionsproben mit Startwert 17845293 erreichten bis Schritt 1400 die volle Belegung beider Mulden. Die drei Austrittszähler blieben jeweils bei 0. Die Höhe am Ende betrug 4,31 m für 400 Körper und 4,63 m für 800 Körper.
- Der 2c-Regressionstest ließ vor der Änderung 206 abgetrennte Fragmente in der Warteschlange. Zwei einzelne Fehlerproben bestätigten die Prüfung auf das Zählen wacher Körper und auf den Rückgang der Körperzahl. Die Schlussprüfung umfasst die Rückführung gedrehter Körper, die Freigabe unter Überlast und die Zell- und Massenbilanz je Schritt.
- Der Stapeltest prüft die Reihenfolge und alle Zellen beider Ebenen. Der dritte, fallende Körper bleibt dynamisch. Ohne Prüfung der tragenden Auflage und mit Reihenfolge nach ID schlug der Test mit `[1, 2]` statt `[2, 1]` fehl.
- Die neuen Fehlerproben schlugen am Ersatz eines unveränderten Nachbar-Colliders und an der belegten Kapazität durch einen unter die Welt gefallenen Körper fehl. Nach dem Rückbau waren beide Tests grün.

### Funktionsproben zur Rückführung vor der Budgetnacharbeit

Die native Ausgangsprobe mit 12 s Ruhezeit endete bei 307 Restkörpern. 231 waren wach und 76 schliefen. 28 Körper schliefen seit 20, 22 seit 22, einer seit 35 und 25 seit 114 Schritten. Damit erreichte keiner die damalige Schwelle von 120 Schlafschritten. Es gab bei keinem Restkörper einen Rückführungsversuch. 293 bewegten sich unter 0,05 m/s und 0,1 rad/s. 37 Körper bestanden aus 8–15 Zellen. Einzeller und Körper mit 2–7 Zellen gab es keine. Die Rasterprobe fand bei 298 Körpern mindestens eine unbelegbare Zielzelle. Bei 50 Körpern war keine Zelle mit Geländeanschluss platzierbar.

Rapier ließ die Kontaktverbünde erst schlafen, wenn alle Kontaktpartner ruhig waren. In einer Zwischenprobe mit 24 s Ruhezeit lag SIMD bei 68 % Gelände-Rückführungen. Bei 40 s mit den endgültigen Dämpfungswerten erreichten die drei ungetakteten Funktionsproben das Ziel von 80 %. Sie liefen ab Schritt 1 bis Schritt 3.481 und entfernten je 57.228 Zellen direkt. Die Freigabewarteschlange war jeweils leer. Zell- und Massenbilanz waren in jedem Schritt exakt. Die Verteilung zwischen Körpern und Partikeln kann sich mit der Laufzeit pro Schritt ändern.

| Bauart | Körper Höchststand → Ende | Körper ins Gelände / Rückführungen und Rest | Zellen ins Gelände / an Partikel bei Rückführung | Rest wach / schlafend | Rest unter y=0 | Rest mit 8–15 Zellen |
|---|---:|---:|---:|---:|---:|---:|
| Nativ | 260 → 36 | 288 / 327 (88,1 %) | 39.209 / 932 | 36 / 0 | 8 | 7 |
| Scalar | 251 → 31 | 260 / 291 (89,3 %) | 36.270 / 684 | 31 / 0 | 11 | 4 |
| SIMD | 232 → 24 | 284 / 308 (92,2 %) | 39.573 / 454 | 24 / 0 | 8 | 7 |

Die endgültigen Restkörper waren alle wach und hatten damit eine aktuelle Schlafdauer von null. Zwei Scalar-Körper hatten früher je einen Versuch und warteten damals auf einen tragenden Körper. Alle anderen Restkörper hatten keinen Rückführungsversuch. Es gab keine Restkörper mit weniger als 8 Zellen. Die Körper unter y=0 blieben dynamisch. Die Einzeldaten mit Körper-ID, Schlafdauer, Geschwindigkeit, Versuchen und Rasterprobe stehen in [RESTKOERPER.json](RESTKOERPER.json). `placementNoRoomCells` zählt fehlenden Platz und `placementUnsupportedCells` fehlenden Geländeanschluss. Die Rasterprobe beeinflusst den Simulationszustand nicht.

### Schrittbudget und Notausgang

Der RTX/Browser-Smoke mit der früheren SIMD-Bauart hatte 3 von 1.861 Schritten über 16,7 ms. Keiner der drei Schritte enthielt einen neuen Edit oder eine Rückführung. Die längste Zeit eines Schritts mit Edit betrug 9,3 ms. Der Notausgang gab bei erreichter Körpergrenze 18 Fragmente in Schritt 1.262 und 7 in Schritt 1.382 als Partikel frei. [Browser-Rohdaten](../../../../../../apps/weltraum-browser/evidence/playwright-output/engine-v2-23-2c/sprengplatz-Messfall-repeat-sphere/browser.json)

| Schritt | Gesamt | Rapier-Physik | Freigabe | Collider-Übergabe innerhalb der Freigabe | Rückführung | Neue Körper |
|---|---:|---:|---:|---:|---:|---:|
| 440 | 33,9 ms | 33,3 ms | 0 | 0 | 0 | 0 |
| 909 | 17,2 ms | 15,0 ms | 2,0 ms | 1,9 ms | 0 | 6 |
| 914 | 18,8 ms | 15,0 ms | 3,6 ms | 3,5 ms | 0 | 3 |

Die Physikreserve übernimmt hohe Schrittzeiten und sinkt danach um höchstens 0,55 ms pro Schritt. Mit den vorherigen Browserwerten hätte die Freigabe in Schritt 909 rechnerisch noch 0,67 ms und in Schritt 914 noch 0,47 ms erhalten. Die Planung reserviert zusätzlich je neuem Körper und je betroffenem Gelände-Collider Zeit. Die Rückführung verwendet dieselbe Blockreserve. Der Kern erneuert Nachbar-Collider, wenn sich eine gemeinsam belegte Voxel-Fläche ändert. Unveränderte Nachbarformen behalten ihre Kontakt-Caches. In Schritt 440 entfielen 33,3 der 33,9 ms auf den Rapier-Aufruf. Die vorhandene Zeitmessung unterscheidet dort Rechenzeit und Unterbrechung des Workers nicht.

Kleine Partikelgruppen können weiterlaufen, wenn der nächste Körper an der Obergrenze wartet. Bei einer erneuten Abtrennung erhalten ältere Fragmente Vorrang. Abseits der wartenden Blöcke führt der Kern bei Überlast bereits schlafende Körper früher zurück. Vollständig unter y = −1 m fallende Trümmer gibt er außerhalb der Haufen-Kalibrierung ans Partikelkonto ab. Das spart Physikplätze und bleibt getrennt vom Notausgang.

Die folgenden ungetakteten Funktionsproben auf den endgültigen Bauarten verwendeten 6 ms Arbeitsbudget und das Aufnahmelimit von 96 wachen Körpern. Alle Warteschlangen waren am Ende leer. Die vollständige Zell- und Massenbilanz stimmte in jedem Schritt.

| Bauart | Körper Höchststand → Ende | Längste Wartezeit | Notausgang Fragmente / Schritte | Unter die Welt gefallen |
|---|---:|---:|---:|---:|
| Nativ | 172 → 0 | 241 Schritte | 23 / 4 | 7 Körper |
| Scalar | 160 → 39 | 243 Schritte | 39 / 5 | 7 Körper |
| SIMD | 168 → 0 | 241 Schritte | 17 / 2 | 8 Körper |

Das Warteziel bleibt verfehlt. In der nativen Funktionsprobe standen 912 Schritte lang gleichzeitig Fragmente an und mindestens 96 Körper waren wach. Die frühere Rückführung bei gefüllter Warteschlange schloss dort 143 Körper ab. Das reicht für die weitere Freigabe unterhalb der 240-Schritt-Schwelle noch nicht aus. Die gepaarten Browserdaten für Schrittzeiten und Wartezeiten müssen aus dem getakteten Lauf auf diesem Stand kommen.

### Bau

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
foreach ($mode in @('test','native','wasm-scalar','wasm-simd')) {
    & $pwsh -NoProfile -File engine/hestia-core/build.ps1 $mode
}
& $node engine/hestia-core/wasm-smoke.mjs scalar
& $node engine/hestia-core/wasm-smoke.mjs simd
```

| WASM | SHA-256 |
|---|---|
| Scalar | `3e6df446ea203d4353204ace1bb814b4b9ba34e326513acfb2e29f9028d1bf52` |
| SIMD | `7d5de8b80bdd049ae88020100fa97377d69ffb40f09f44b4191da38b4248110e` |

### Messbefehle für den Controller

```powershell
$exe = Join-Path (Get-Location) 'engine/hestia-core/target/release/sprengplatz.exe'
& $exe M 361 '--budgets=2,4,6,8,10'
& $exe sphere 361 '--budgets=2,4,6,8,10'
& $exe einsturz 1200
& $exe haufen400 2400
& $exe haufen800 3600
& $exe repeat-sphere 3541
& $node engine/hestia-core/wasm-calibrate.mjs simd sphere 361 '2,4,6,8,10'
& $node engine/hestia-core/wasm-calibrate.mjs simd haufen800 3600
& $node engine/hestia-core/wasm-calibrate.mjs simd repeat-sphere 3541
```

Jedes Budget legt eine frische Welt an. Das Programm gibt die Dauer der ersten Freigabewelle in Schritten, den längsten Schritt sowie Rohdaten je Schritt aus. Für den Vergleich mit der Browser-Zeitlupe verwendet der Controller die Browserprotokolle.

## Offen

Die gemeinsame Messreihe prüft die Ziele von 2a und 2b sowie die Grenze von 16,7 ms pro Browserschritt im Zehn-Treffer-Fall.
