# Paket 3.1 · Bildqualität der Lagune

## Ziel und Umfang
Erster Halt nach den Punkten 1 und 2. Beide Referenzbilder und die Berichte des Stands 45ee0db4 dienen als Vergleich. Kamera, Weltstartwert und Ausgabegröße entsprechen 3.0.

## Arbeitsschritte
1. Gelände und Pflanzen in der gesamten gezeichneten Welt als Schattenwerfer und Empfänger behandeln. Die lokale Geometrie nach Eingriffen aktualisieren.
2. Den Bestand in Gruppen auf Terrassen und unter Bäumen verdichten. Niedrige Horste ergänzen die bestehenden Vorlagen für diesen Bewuchs. Den Bestand im 150-m-Kreis und tatsächlich sichtbare Pflanzen anhand ihrer Bildpixel mit dem Ausgangsstand vergleichen.
3. Zeit- und Sichtprüfungen bei 1920 × 1080 auf RTX und Arc getrennt durchführen. Das Vergleichsbild zu 12463 dem Eigentümer vorlegen und auf Freigabe warten.

## Fortschritt
Punkte 1 und 2 sind implementiert. Der Produktionsbuild, die Messungen auf RTX und Arc sowie die Pixelzählungen sind im [ersten Bildhalt](HALT-1.md) dokumentiert. Der Eigentümer hat am 30. November die Fortsetzung mit den Punkten 3 bis 5 freigegeben.

Für den zweiten Halt zuerst die vier Stoffe projizieren und im echten G-Puffer prüfen, danach die Stufenparameter aus Terrain-Revision 2 und die räumliche Belegung für Überhänge übernehmen. Anschließend die VOX-Baumvorlagen einbinden. Die Startkamera, der Seed und die getrennten Zeit- und Sichtprüfungen bleiben mit dem ersten Halt vergleichbar.

## Nachfolgende Haltepunkte
Der zweite Bildhalt umfasst die vier Stoffe, Felsformen und sechs Baumvorlagen. Der [Bericht und die Bildvergleiche](HALT-2.md) dokumentieren die Ergebnisse. Für Wasser, Ferninseln und den Vordergrund (6–8) ist die nächste Bildfreigabe des Eigentümers vorgesehen.

Der [Zwischenstand für Bildhalt 3](HALT-3.md) dokumentiert den korrigierten Ufer-Tiefentest aus Schritt 6 und den V4.1-Pflanzen-Nachtrag. Die zwei Uferbereiche sind auf der RX 7900 XTX geprüft. Der Nachweis auf RTX und Arc steht aus.

## Bildhalt 3 · Weiterarbeit ab `5db7a3e`

1. Die gelieferten Pflanzengitter und die Perspektiven aus dem Zwischenstand übernehmen. Vordergrund bewerten, sichtbare Modelle zählen und die Stufen an rechter Wand und Mittelinsel mit dem Lagunen-Seed prüfen.
2. Wasser und Ferne im bestehenden G-Puffer zeichnen. Die Sichtbarkeitsprüfung an beiden Sandufern wiederholen. Die Qualitätswahl nur im Renderer anwenden. Die Simulation behält ihre Startdaten und ihren Takt.
3. Die RX 7900 XTX mit festen und fahrenden Kameras in drei Auflösungen und drei Stufen messen. Grafikkartenzeit per Timestamp-Query und Speicher über WDDM und die Renderer-Inventur erfassen. Den Kern separat um eine Explosion messen. Fremdlast von mindestens 10 % macht die Kernmessung ungültig. Fehlversuche erhalten.
4. Sechs Browseraufnahmen und die Vergleiche zu 12463 und Bild 3 in den Bericht aufnehmen. Die Befehle für den Laptop dokumentieren. Mit diesem Bildhalt endet die Arbeit.

Die RX-Matrix, Qualitätsroute, Uferprüfung und Kernmessung unter freigegebener Systemlast sind im [Bildhalt 3](HALT-3.md) dokumentiert. Die flachen Höhenwechsel der Mittelinsel und der Einwand zum braunen Untergrund sind im Bildvergleich nachvollziehbar. Der Bericht enthält die Bedingungen für die ausstehenden Laptop- und Ruhewerte.

## Nachweise
Das Browserbild muss aus derselben Startkamera stammen. Eine Pflanzen-ID zählt im Bild, sobald sie mindestens ein sichtbares Pixel belegt. Die separate Zeitmessung umfasst Gelände, Pflanzen, Licht, Wasser und geänderte Schattenkarten. Stand und Zahlen kommen in den Zwischenbericht.

## Felsrelief auf dem abgenommenen Untergrund

1. Die Kernbelegung des dokumentierten Untergrunds für Seed 17845293 sichern. Vorsprünge und Einschnitte in den belegten Felszellen erzeugen und ihre Zerstörung an einer nachweislich getroffenen Wandstelle prüfen.
2. Gelieferte Pflanzen an echten Absätzen platzieren. Die Helligkeit benachbarter Bodenpixel, das dunkelste Farbdrittel und den Pflanzenanteil für dieselben Kameras mit derselben Maske auswerten.
3. Die drei Ansichten in Stufe 2 und 3 aufnehmen. Auf der RX 7900 XTX bei 1080p und 2160p messen, die Kernkosten vor und nach der Änderung vergleichen und den geprüften Stand auf dem Feature-Branch veröffentlichen.

Die nachträglich beanstandeten Überhänge sind behoben. Die vollständige RX-Matrix, der Vergleich der Belegung und die offene Rauheitsschwelle sind im [Felsrelief-Bericht](FELSRELIEF.md) dokumentiert.
