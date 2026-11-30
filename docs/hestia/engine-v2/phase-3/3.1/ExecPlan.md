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

## Nachweise
Das Browserbild muss aus derselben Startkamera stammen. Eine Pflanzen-ID zählt im Bild, sobald sie mindestens ein sichtbares Pixel belegt. Die separate Zeitmessung umfasst Gelände, Pflanzen, Licht, Wasser und geänderte Schattenkarten. Stand und Zahlen kommen in den Zwischenbericht.
