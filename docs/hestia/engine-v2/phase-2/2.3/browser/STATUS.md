# Paket 2.3 · Browser

`/?engineV2=einsturz` zeigt die Halle. Die Schaltfläche **Stützen entfernen** und die Taste X senden denselben einmaligen Edit. `/?engineV2=haufen` startet mit 200 Körpern. `&count=400` und `&count=800` wählen die größeren Mulden. Der Worker verwendet Voxel-Collider über den neuen WASM-Konstruktor.

## Aktueller Funktions-Smoke auf beiden GPUs

Der Build inklusive R05 bestand. Die Hashes von Scalar und SIMD stimmen in `public`, `dist` und im Kernstatus überein. Der sichtbare Browser bestand auf der RTX PRO 500 und der Arc Pro 140T je sieben Fälle mit SIMD `7d5de8b80bdd049ae88020100fa97377d69ffb40f09f44b4191da38b4248110e`. Die beiden Läufe dauerten zusammen rund vier Minuten. Rohdaten und Bilder liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23-current/`.

In beiden Läufen von `repeat-sphere` wurden 3.541 Schritte erfasst. Die Freigabewarteschlange war am Ende leer. Zell- und Massenbilanz gingen je Schritt exakt auf. Die längste Wartezeit betrug auf beiden GPUs 241 Schritte.

| GPU | Physikkörper Höchststand → Ende | Gelände-Rückführungen | Längster Schritt | Notausgang Fragmente / Schritte | Aus der Physikwelt entfernte Körper / Zellen |
| --- | ---: | ---: | ---: | ---: | ---: |
| RTX PRO 500 | 177 → 60 | 178 / 238 (74,8 %) | 15,3 ms | 82 / 5 | 5 / 147 |
| Arc Pro 140T | 146 → 3 | 202 / 206 (98,1 %) | 13,5 ms | 111 / 8 | 10 / 305 |

Beide Läufe hielten die Schrittgrenze von 16,7 ms ein. Die RTX verfehlte das Ziel von 80 % Gelände-Rückführungen.

## Frühere Funktions-Smokes auf der RTX PRO 500

`npm run build` lief mit TypeScript, Vite und beiden R05-Schritten durch. Vite meldete die Größenwarnung für Chunks über 500 kB. Sichtbarer Chrome 158.0.8127.89 bestand alle sieben Tests auf der RTX PRO 500. Das verwendete SIMD-WASM hat den SHA-256-Hash `ea3a96b637c9a442de9aa5581166e7050bf0c24c21ff100721b77f6aa9194f77`. Die Hashes von SIMD und Scalar stimmen in `public`, `dist` und im Kernstatus überein.

Mit dem Standardbudget gab die Kugel 45 Körper in 14 Schritten frei. Der längste Schritt im Freigabefenster dauerte 20,3 ms. M gab 52 Körper in 12 Schritten frei. Der längste Schritt dauerte 14,2 ms. Beide Änderungen erschienen im nächsten eingereichten Szenenbild. Die Zahlen stammen je aus einem kurzen Funktionslauf.

Haufen gab 200, 400 und 800 Körper frei. Alle Austrittszähler blieben bei null. Der 800er-Haufen meldete in einer Sekunde 29 Schritte und lag damit beim Faktor 0,483. Beim Einsturz entfernte der Kern 3.200 Stützzellen. Aufprall beschädigte 222 statische Zellen und 168 Körperzellen. Zell- und Massenbilanz hatten keine Abweichung.

Rohdaten und Bilder liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23-final/`. Der Ordner enthält die Aufnahmen vor, während und nach dem Einsturz sowie für `/`, `?hestiaPrototype=1` und `?surfaceLab=1`. Die Rückkehr zur Echtzeit und die Budgets auf beiden GPUs bleiben für die Messreihe offen.

### Früherer Funktions-Smoke für 2c mit 720 Ruheschritten

Der Build bestand mit R05. Der einzelne Chromium-Test bestand auf der RTX PRO 500 mit SIMD `b0a71a50d4921c7324bca7847f3fb88326bbb6da37921c57266747e3ffe45b33`. Alle zehn Treffer lagen auf den vereinbarten Schritten. Der Lauf erfasste 1.861 Schritte.

- Nach den Ruheschritten waren 277 Physikkörper vorhanden. Der Höchststand lag bei 290. Die Zahl wacher Körper sank vom Höchststand 238 auf 152.
- Am Ende wartete kein abgetrenntes Teil auf die Freigabe. Die längste Wartezeit betrug 240 Schritte. 30 Körper wurden zurückgeführt. Die größte Abweichung zwischen einem Körper und seinem Geländeanteil betrug 159 Zellen beziehungsweise 745,3125 kg. Die Bilanz einschließlich Partikeln ging je Schritt exakt auf.
- Die Schrittgrenze wurde im Smoke verfehlt. Drei Schritte lagen über 16,7 ms. Der längste dauerte 33,9 ms.

Endbild und Rohdaten liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-23-2c/sprengplatz-Messfall-repeat-sphere/`.

## Messreihe

26 Fälle pro Runde, 78 bei drei Wiederholungen. Chrome startet pro Fall neu. Die Reihenfolge beginnt pro Runde an einer anderen Stelle.

| Fälle pro GPU | Bildrate | Arbeitsbudget |
| --- | --- | --- |
| Kugel, M | ungedrosselt | Kernvorgabe 6 ms, 2 ms und 10 ms |
| Zehn Kugelexplosionen | ungedrosselt | Kernvorgabe |
| Haufen 200, 400 und 800 | ungedrosselt | Kernvorgabe |
| Einsturz | ungedrosselt | Kernvorgabe |
| Kugel, Einsturz | 20 Szenenbilder/s | Kernvorgabe |

Die 20-FPS-Fälle wiederholen den letzten Canvas-Inhalt zu den übrigen Monitortakten (`present=every-vsync`). Die Bildlücken beziehen sich auf neu eingereichte Szenenbilder. Der Drosselvergleich verwendet pro GPU und Szene den Fall mit Kernvorgabe. Der Läufer verwendet die gemeinsame Sperre mit 2.1 und 2.2, kontrolliert Netzbetrieb, GPU und fremde Prozesse und speichert die Hintergrundlast.

- Kugel und M laufen mindestens 300 Schritte. Die Freigabedauer beginnt mit dem ersten Verarbeitungsschritt und endet, wenn mindestens ein Körper freigegeben wurde und die Freigabewarteschlange samt Vorarbeit leer ist. Solange Arbeit aussteht oder keine Freigabe stattfindet, bleibt die Dauer leer. Rohdaten enthalten auch den letzten Freigabeschritt und den längsten Schritt im Freigabefenster.
- `repeat-sphere` löst im Worker zehn Kugeln vor den Schritten 61 bis 1.141 im Abstand von 120 Schritten aus. Die feste Zellliste steht im Spec. Die Auswertung umfasst Schritt 1 bis 3.541 einschließlich der 2.400 Ruheschritte. Sie vergleicht die Körperzahl am Ende mit dem Höchststand, prüft das Ziel von 80 % Gelände-Rückführungen und weist Abweichungen vom Schrittbudget als Abnahmebefund aus. Das Endbild heißt `repeat-sphere-after.png`.
- Für jede Szene enthalten die Browser-Rohdaten Körperzahlen, die maximale und mittlere Wartezeit abgeschlossener Freigaben, das Alter des ältesten wartenden Fragments und alle Rückführungsbelege. Die Zusammenfassung enthält zudem die Zahl der Schritte und Fragmente am Notausgang sowie die Körper und Zellen, die der Kern unterhalb von y = −1 m aus der Physikwelt entfernt hat. Der Schrittbericht enthält keinen Zähler für noch vorhandene Körper unter y = 0.
- Haufen läuft mindestens 1.800 Schritte, Einsturz mindestens 1.200. Für den Abschluss müssen der Haufen vollständig freigegeben und die letzten 120 Schritte ohne bewegte Körper oder ausstehende Änderungsarbeit sein. Dazu kommen drei volle Sekunden mit jeweils mindestens 59 Schritten. 59 statt 60 toleriert einen Takt an der Fenstergrenze. Nach 210 Sekunden beendet der Test die Beobachtung und kennzeichnet die verbleibende Arbeit oder die fehlende Rückkehr zur Echtzeit.
- Für Haufen zeigt die Auswertung Schrittzeiten in Gruppen von 25 bewegten Körpern, den ersten Schritt über 16,7 ms und die kleinste dabei beobachtete Körperzahl. Die Auswertung pro voller Sekunde umfasst Zeitlupenfaktor, eingereichte Szenenbilder und Bildlücken. Austritte bleiben in der Serie als Messwert erhalten. Der Funktions-Smoke prüft auf null Austritte.
- Für Einsturz kommen Bilanz und Schäden aus dem Kern. Direkte Entnahmen und Partikel bleiben in der Bilanz sichtbar. Der Kern zählt Aufprallschäden an statischen Zellen gemeinsam für den Boden und stehengebliebene Hallenteile. Schäden an bewegten Hallenteilen erscheinen als Körperschäden. Der Test fordert das Foto während des Falls an, sobald ein Bild mit mindestens 20 aktiven Hallenteilen eingereicht wurde und sich Teile bewegen. Die Rohdaten enthalten den Schritt und das Zeitfenster der Aufnahme.

Aus `apps/weltraum-browser` im 2.3-Worktree starten. Die Reihe mit diesem Befehl erst nach Freigabe durch den Controller ausführen.

```powershell
$toolchain = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64'
$env:Path = "$toolchain;$env:Path"
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
& "$toolchain/node.exe" "$toolchain/node_modules/npm/bin/npm-cli.js" run build
& "$toolchain/node.exe" ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port 5188 --strictPort
```

Manueller Start unter `http://127.0.0.1:5188/?engineV2=einsturz`. Den manuellen Preview-Server vor Playwright beenden. Playwright startet für jeden Lauf seinen eigenen Server.

```powershell
& "$toolchain/node.exe" ./node_modules/@playwright/test/cli.js test --config playwright.engine-v2.config.ts
& "$toolchain/node.exe" ./tests/engine-v2/run.mjs --tag=paket-23-rtx-arc-01 --repeats=3
```

Die Beobachtungsfenster benötigen bei Echtzeit mindestens rund 22 Minuten insgesamt. Mit Browserstarts, Screenshots und längerer Abklingzeit sind 35–50 Minuten plausibel. Mehrere Fälle am Beobachtungslimit können die Reihe deutlich verlängern.
