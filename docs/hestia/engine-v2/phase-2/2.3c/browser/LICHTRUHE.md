# Stabile Lichtrekonstruktion für Paket 2.3c

## Umsetzung

Der Halbpass berechnet weiterhin eine von vier Abtastpositionen je 2×2-Pixelgruppe. Er speichert jede Probe in ihrem eigenen Slot. Die vier Slots passen in ein `r32uint`-Texel, da Sonnenabschattung binär ist und die vier AO-Strahlen fünf mögliche Werte liefern. Pro Slot genügen fünf Bits für Sonnenlicht, AO und Gültigkeit. Damit ist der Lichtwert jedes Vollbildpixels exakt darstellbar. Die Textur verwendet zwei abwechselnd beschriebene Puffer. Gegenüber den zwei bisherigen `rgba32float`-Texturen sinkt der GPU-Speicherbedarf bei 1920 × 1080 um 12.441.600 Byte (11,87 MiB).

Die Komposition liest die eigene Probe jedes Vollbildpixels. Für fehlende Proben verwendet sie gültige Nachbarproben auf derselben Flächenebene. Die Gewichte hängen vom festen Pixelraster ab. Die Entfernung entlang der Blickachse beeinflusst die Zulassung nicht. Gibt es keinen passenden Nachbarn, berechnet die Komposition die Strahlen am Ausgabepixel. Die neuen Strahlenkosten in der Komposition werden separat berichtet. Nach höchstens vier ruhigen Szenenbildern liegen alle sichtbaren Proben direkt vor. Die vier Phasen laufen weiter.

Bei geänderter Kamera oder Ausgabegröße beginnt die Historie leer. Bei einer Gelände- oder Körperänderung prüft der Halbpass die betroffenen gespeicherten Proben noch im selben Szenenbild. Dazu nutzt er die bisherige räumliche BVH-Prüfung samt 64-m-Sonnenkorridor und 1,5-m-AO-Umgebung. Neu sichtbare Flächen erhalten keinen Lichtwert aus der abgedeckten Fläche. Die Licht-Paritätsprüfung vergleicht die BVH weiter mit dem linearen Lauf und markiert zusätzlich gültige, aber räumlich bereits [veraltete Proben](../../../../../../apps/weltraum-browser/tests/engine-v2/light-parity.ts).

Bei Körpern misst der Renderer Translation und mögliche Oberflächenbewegung durch Drehung gegen den zuletzt für die Historie erfassten Zustand. Ab 0,5 mm invalidiert er die alte und neue Hülle. Das begrenzt den kumulierten Versatz und behandelt `q` und `−q` als dieselbe Orientierung. Raster und Voxelstrahlen erhalten weiterhin die aktuelle Pose.

## Prüfung

Der neue Test liest den WebGPU-Canvas am Ende des tatsächlichen Szenen-RAFs aus. Er prüft fünf aufeinanderfolgende Szenenbilder und verwirft unvollständige oder einfarbige Readbacks. Bei beiden GPUs schlugen die drei Fälle gegen den alten Build an der Pixelprüfung fehl. Der Fernblick richtet die Kamera über die normale Mauseingabe flach auf den Sprengplatz.

Bei 1920 × 1080 lieferten beide GPUs für Haus, Sprengplatz und flachen Fernblick viermal null abweichende Pixel. Die ersten beiden Fälle vergleichen Bild 4 mit Bild 5 bis 8. Beim Fernblick beginnt die Messung nach vier Szenenbildern mit feststehender Kamera.

| GPU und Szene | Licht-p95 alt → neu | Licht und Komposition p95 alt → neu | GPU-Szenenbild p95 alt → neu |
| --- | ---: | ---: | ---: |
| RTX, Haus | 0,62 → 0,55 ms | 0,80 → 0,70 ms | 1,31 → 1,08 ms |
| RTX, Sprengplatz | 0,35 → 0,28 ms | 0,64 → 0,47 ms | 1,15 → 0,72 ms |
| RTX, Fernblick | 0,30 → 0,25 ms | 0,51 → 0,41 ms | 0,77 → 0,57 ms |
| Arc, Haus | 3,41 → 1,50 ms | 4,29 → 2,27 ms | 7,08 → 3,99 ms |
| Arc, Sprengplatz | 2,42 → 1,69 ms | 4,21 → 3,43 ms | 8,91 → 6,87 ms |
| Arc, Fernblick | 1,57 → 1,16 ms | 2,56 → 2,32 ms | 4,81 → 5,79 ms |

Pro Kurzprobe wurden 120 reguläre GPU-Szenenbilder ohne Canvas-Readback ausgewertet. Der frühere Renderer lief mit SIMD `8c2c040…`, der neue mit `25de82c…`. In beiden Proben blieb die jeweilige Szene ohne Eingaben. Die Grafiktakt- und Lastabweichungen dieser kurzen Funktionsprüfungen erlauben keine feinere Laufzeitgarantie.

Licht-Parität auf RTX und Arc bestätigte null Abweichungspixel bei tatsächlich sichtbaren Körperverdeckungen. Das Vergleichsprogramm mit linearem Strahlenlauf ist deutlich teurer und steht außerhalb der obigen Zeitmessung. Die Tabellenrohwerte, Bilder und Prüfungen liegen unter `apps/weltraum-browser/evidence/playwright-output/engine-v2-light-stability/`.

In der ungedrosselten Kugelprobe war der Blockeingriff auf RTX und Arc im ersten nach dem Schritt fertig gemeldeten Szenenbild und im zweiten Compositor-Bild sichtbar. Gemessen bis GPU-Abschluss waren es 24,4 bzw. 34,0 ms. Die zusätzliche Arc-Probe mit 20 Szenenbildern/s zeigte den Eingriff nach 67,8 ms im ersten neuen Szenenbild. Bis dahin wurden zwei Kopien des alten Szenenbilds fertig. Der Compositor-Mitschnitt zeigte die Änderung im vierten Bild. Die zwei Bildarten werden getrennt ausgewiesen.

In der RTX-Funktionsrunde mit aktiven Eingriffen erreichte der Lichtpass höchstens 1,86 ms p95. Licht und Komposition zusammen erreichten in der Kugelprobe 4,21 ms p95. Dieser Wert enthält den zusätzlichen Strahlen-Fallback an neu sichtbaren Kanten und die normale Ausgabe. Die räumliche Lichtrekonstruktion erlaubt hier eine Übergangsphase von bis zu vier Szenenbildern.

Im Ruhefenster nach zehn Kugeln blieb jedes Pixel der fünf aufeinanderfolgenden Szenenbilder auf beiden GPUs gleich. Die zehn Sekunden enthielten keine Posenänderung, Blockmeldung oder Mesh-Erzeugung. Der Lichtpass erreichte 0,32 ms p95 auf der RTX und 1,70 ms auf der Arc. Für Licht und Komposition zusammen waren es 0,52 bzw. 3,23 ms. Beide Kugelläufe meldeten 2,40 % Partikelzellen und eine leere Warteschlange. Die längsten Kernschritte in diesen Funktionsproben überschritten mit 58,6 ms auf RTX und 43,0 ms auf Arc die 25-ms-Grenze. Die Messreihe des Controllers bleibt der Schrittzeit-Abnahme vorbehalten.

Build inklusive R05 und der Licht-Unit-Test (1/1) bestanden. Alle 15 Playwright-Funktionsfälle waren über die Gesamtrunde und die gezielten Nachprüfungen grün. Der Bauwerksvergleich zählt die Bildänderung unterhalb der Bedienelemente, damit er auch den seitlich fallenden Turm erfasst. Die Rückführungsprüfung berücksichtigt die im Kernvertrag ergänzten Entfernungszähler. Sie bilanziert weiterhin jede Rückführung und jeden Schritt.
