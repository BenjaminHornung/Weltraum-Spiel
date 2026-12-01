# Paket 2.3c · Browser und Abnahme

## Umsetzung und Prüfung

- [x] Das Haus im bestehenden Einstieg `?engineV2=einsturz` auswählen. Beide Wandaktionen laufen über den Worker. Halle und Turm behalten ihren Einstieg.
- [x] Nur der Takt des Workers hängt von der gemessenen Zeit ab. Der Worker nutzt das Arbeitsbudget des Kern-Defaults. Er übergibt weder Zeitmesswerte noch den alten URL-Parameter `workBudget` an den Kern.
- [x] Die Messfälle mit Massenbilanz, Schritt- und Bildzeiten, Zeitlupenfaktor und Bildnachweisen ergänzen. Für die zehn Kugeln den Partikelanteil aus den kumulativen Kernzählern berechnen.
- [x] Build, Lichttest und Browser-Smokes gegen die Kern-Endfassung `25de82c…` geprüft. Die Messreihe führt der Controller bei Netzbetrieb mit der gemeinsamen Sperre aus.

Die Arbeit folgt [Paket 2.3c im ExecPlan](../../../ExecPlan.md). Der Browser projiziert die Zustände des Kerns. Die Schreibgrenzen stehen im [Arbeitsvertrag](../SCHNITTSTELLE.md).

## Endmessung

Pro GPU laufen Halle, Turm, Platte, die drei Hausfälle, der unberührte Sprengplatz und zehn Kugelexplosionen ungedrosselt. Drei Wiederholungen ergeben 48 reguläre Browserläufe. Die Hallenläufe liegen je GPU direkt nacheinander. Der Worker löst die Explosion vor Schritt 241 aus. Nach 3.600 beobachteten Schritten liest er mit `state_hash()` den Kern-Hash in Schritt 3.840 außerhalb der Schrittzeitmessung. Die Zusammenfassung vergleicht Hash, Schritt und Zahl der Aufprallfragmente und prüft die letzten 120 Schritte auf Stillstand. Danach folgt je Szene und GPU ein Kontrolllauf mit dem vorhandenen Lichtschalter. Insgesamt sind es 64 Browserläufe.

Die Messung des unbeschädigten Hauses umfasst mindestens 60 Sekunden Echtzeit und 3.600 Schritte. Im Funktions-Smoke genügen 240 Schritte. Der Bericht zählt Schritte über 25 ms neben den bisherigen Schritten über 16,7 ms. Für die zehn Kugeln gelten höchstens 10 % Partikelzellen unter den freigegebenen Bruchstückzellen. Direkt entfernte Zellen und spätere Rückführung zählen nicht in diesen Anteil.

Die Platte nutzt `?engineV2=einsturz&bauwerk=platte` und die Hallenkamera. Der Spec prüft die Absenkung aus der Höhe des einzelnen Körpers, null Aufprallschäden und die unveränderten 100.352 Plattenzellen. Pro Fall exportiert der Messläufer die größte `maxTerrainPenetrationM` bis zum Ende der Aufnahme, den zugehörigen Schritt und die Anzahl Schritte über 0,25 m.

Die Mindestbeobachtung einschließlich der Ruhefenster dauert bei Echtzeit etwa 46 Minuten. Einschließlich Browserstarts, Host-Prüfung und Auslaufen der Szenen sind 55–80 Minuten plausibel. Der Messläufer verwendet die gemeinsame Sperre und schreibt nach `docs/hestia/engine-v2/phase-2/2.3c/<tag>/`.

### Ruhefenster und Bildvergleich

Nach dem regulären Lauf schaltet der Spec die Posenmessung im Worker ein und wartet auf 120 Schritte ohne gemeldete bewegte Körper oder neue Partikel. Er beobachtet mindestens 10 Sekunden bei fester Kamera. Erreicht die Szene binnen 30 Sekunden keine Ruhe, zeichnet er ein Vergleichsfenster auf und kennzeichnet es als weiterhin bewegt. Je Sekunde meldet er die größte Translation und Drehung zwischen aufeinanderfolgenden Worker-Posen derselben Körper, neue oder entfernte Körper, übermittelte Blockänderungen, Kernzähler für geänderte und unterdrückte Blöcke sowie neu angelegte Vertexpuffer. Im aktuellen Renderer entspricht ein Vertexpuffer einem neu aufgebauten nichtleeren Gelände- oder Körpermesh. Die Erfassung benutzt den WebGPU-Aufruf im Testbrowser.

Der Spec liest das Canvas in fünf aufeinanderfolgenden Szenenbildern aus und vergleicht Bild n mit n+1 bis n+4. Beim unbeschädigten Haus, unberührten Sprengplatz und nach zehn Kugeln ist dieser Vergleich fest eingebaut und erhält einen eigenen Abnahmewert. Die Rohdaten enthalten für jedes Paar die Zahl aller abweichenden Pixel, die Zahl über 10 RGB-Stufen und die größte Kanalabweichung. Der vorherige Vergleich im Abstand von etwa einer Sekunde konnte dieselbe Lichtphase zweimal treffen und wird nicht für die Lichtruhe-Abnahme verwendet. Der Kontrolllauf nutzt `no-rays-or-dirty-history` und schaltet Terrain- und Körperstrahlen sowie die gezielte Verwerfung der Historie ab. Die Zusammenfassung markiert eine sichtbare Darstellungsänderung bei statischer Projektion nur bei vollständigen Worker-Daten, sichtbarer Seite und ohne Posenänderung, Blockänderung, neue Partikel oder Meshes.

### Vorprüfung der ersten WASM-Fassung

Build inklusive R05 und Lichttest (1/1) bestanden. Die Kurzprüfungen verwendeten SIMD `eeba5cb4f8ede120106c57d455205d7f8399109949db8be1b64783f1a423aee3`. Die Haus-Sprengung entfernte 1.728 Zellen. Der Kern meldete danach über 360 Schritte keine abgetrennten Zellen und keine bewegten Körper. Der Einsturz-Smoke wartet daher auf die Kern-Endfassung. Das einzelne Wandloch blieb lokal. Das unbeschädigte Haus stand auf der Arc über 60,42 s mit 84.976 Geländezellen und ohne Körper.

Die Hallen-Kurzprobe löste in Schritt 241 aus und las in Schritt 600 den Hash `48808257ff470a02`. Der Kern verwendete 6.000 Arbeitseinheiten. Der Turm-Smoke misst die Neigung aus der Worker-Pose. Das Zwischenbild wurde bei 75,3° und einem Körper ausgelöst und lag 124 ms vor dem ersten Schritt mit mindestens 89° Neigung. Der erste Bruch folgte später. Die vorläufige WASM lieferte bei zehn Kugeln 21.440 Partikelzellen unter 66.511 freigegebenen Fragmentzellen und einen längsten Schritt von 82,9 ms. Das sind Funktionsproben des Zwischenstands.

Beim unbeschädigten Haus ergaben beide Arc-Bildpaare null von 2.073.600 Pixeln oberhalb der Schwelle. Die Aufnahmen lagen 1.002,8 bzw. 1.011,3 ms auseinander. Der Zähler erkannte 142 Meshes beim Szenenaufbau und null neue Meshes in jedem Ruhefenster. Es kamen auch keine Blockmeldungen. Das Zittern war dort nicht reproduzierbar. Die Rohdaten und Fotos liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23c-rest-final/`.

Die beiden Arc-Proben nach den zehn Kugeln lieferten auch nach der Wartezeit kein durchgehend ruhiges Fenster. Die folgende Tabelle beschreibt die Vergleichsfenster mit fortgesetzter Bewegung.

| Lichtprofil | Max. bewegte Körper | Max. Translation, auf 60 Schritte/s hochgerechnet | Blockmeldungen | Neue Meshes | Pixel über der Schwelle |
| --- | ---: | ---: | ---: | ---: | ---: |
| Normal | 5 | 2,64 m/s | 30 | 90 | 5.255 (0,253 %) |
| Strahlen und gezielte Historienverwerfung aus | 5 | 3,75 m/s | 38 | 113 | 48 (0,0023 %) |

Posenänderungen und Meldungen aus dem Worker belegen fortgesetzte Simulationsbewegung in beiden Proben. Die unterschiedlichen Bildwerte stammen aus separaten Fenstern mit verschiedenen bewegten Körperzuständen. Der Beitrag des Lichts zur sichtbaren Veränderung bleibt damit offen. Die Rohdaten und Fotos liegen in `engine-v2-23c-repeat-rest-final/` und `engine-v2-23c-repeat-rest-light-control-final/` unter dem Evidence-Verzeichnis.

Die vollständige Playwright-Runde gegen die erste WASM-Fassung hatte 10 grüne Fälle. Auf der Kern-Endfassung bestanden die Hauseingaben, alle übrigen Smokes und die neuen Lichtfälle. [Lichtumbau und Endprüfung](LICHTRUHE.md)

### Prüfung von Platte, Eindringtiefe und Hallen-Hash

Mit SIMD `25de82c…` sank die Platte auf RTX und Arc um 0,49846 m. Der Kern meldete einen Körper mit 100.352 Plattenzellen, null Aufprallfragmente, null Bodenschaden und 0 m Eindringtiefe. Der höchste gemeldete Wert über alle Kurzproben lag beim Haus mit 0,12515 m unter 0,25 m.

Die Hallen-Kurzproben lösten auf beiden GPUs in Schritt 241 aus und meldeten in Schritt 600 den identischen Hash `29bfd1991387876a`. Die Endmessung vergleicht weiterhin Schritt 3.840 und drei Wiederholungen je GPU. Haus unbeschädigt, Sprengplatz unberührt und zehn Kugeln meldeten auf beiden GPUs für alle vier Bildpaare null abweichende Pixel. Auch die Licht-Parität meldete null Abweichungspixel.

Die Offline-Prüfung speiste einmal 0,26 m im Nachlauf und einmal ein abweichendes Ruhebild ein. Beide Fehler senkten die Zahl der bestandenen Wiederholungen von drei auf zwei. Die Browser-Rohdaten und die Bilder liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23c-plate/`.

Build inklusive R05, Licht-Unit-Test und alle 17 Playwright-Funktionsfälle bestanden. Der Altpfad-Smoke bestand im Nachlauf mit 30 Sekunden Wartezeit auf den vollständigen `Ready`-Zustand des SurfaceLab. In der ersten Runde hatte das SurfaceLab innerhalb der vorherigen fünf Sekunden erst 14 von 16 Chunks aufgebaut.

Build, Smoke und Endmessung starten aus `apps/weltraum-browser`. `$node` zeigt auf die installierte Node-22-Toolchain. Der Controller startet den letzten Befehl.

```powershell
& $node (Join-Path (Split-Path $node) 'node_modules/npm/bin/npm-cli.js') run build
& $node ./node_modules/vitest/vitest.mjs run tests/unit/engineV2LightBounds.test.ts
& $node ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
& $node ./tests/engine-v2/run.mjs --tag=paket-23c-01 --repeats=3
```

### Hintergrundlast und Schritte vergleichen

Vor jedem Fall sucht der Messläufer bis zu zwei Minuten lang nach 30 Sekunden mit Stichproben unter 15 % Hintergrund-CPU. Er zieht die Last des eigenen Prozessbaums ab. Nach Ablauf der Frist startet der Fall bei beliebiger CPU-Last. `backgroundCpuByRepeat` zeigt die Last vor und nach jedem gültigen Versuch sowie Mittel und Maximum der Stichproben währenddessen. Die Stichproben und Top-Prozesse bleiben in `raw.json`.

Bei fremdem Chrome oder Playwright wartet der Messläufer weiter. Findet eine Stichprobe einen fremden Prozess während eines Falls, bleibt der Versuch mit Begründung und eigenen Rohdaten erhalten. Der Messläufer wiederholt den Fall am Rundenende. Die Obergrenze von zehn Minuten je Fall umfasst die Wartezeit auf die fremden Prozesse und die durch sie ungültigen Versuche. Die Auswertung verwendet die gültigen Versuche.

Die Bauwerkseingriffe starten im Messmodus in Schritt 241. Die Schrittantwort zählt ab dem ersten im Worker angewandten Eingriff. Ein bereits im Eingriffsschritt erzeugter Körper oder gemeldeter bewegter Körper ergibt 0. Ohne Ereignis bleibt der Wert leer. Arbeitseinheiten, wache Körper, Physik-Teilschritte und verfügbare Kontaktzähler stammen aus den Kernberichten. Je Fall stehen Mittel, p95 und Maximum dieser Zähler in der Auswertung.

`fastestSteps` wählt je Schritt die kleinste Zeit der gültigen Wiederholungen und nennt die Wiederholung. Index 0 entspricht dem ersten Beobachtungsschritt der jeweiligen Wiederholung. Die Auswahl endet, sobald sich Kernberichte oder Änderungsmeldungen unterscheiden. Sie ist eine Untergrenze aus beobachteten Zeiten.
