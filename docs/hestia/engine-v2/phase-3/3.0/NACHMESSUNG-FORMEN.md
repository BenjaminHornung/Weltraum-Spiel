# Lagune · Nacharbeit am Bild

Die Vorfassung auf `7a0c6af6` enthielt bereits die Farbkorrektur für den grünen Boden. Diese Nacharbeit setzt die noch offenen Bildänderungen aus Fables Briefing um. Kamera, Startwert 17845293, Zielpunkt der Explosion und Auflösung bleiben für den Vergleich gleich. Durch die neue Geländeform trifft derselbe Bildschirmbereich teilweise andere Flächen.

## Änderungen im Browser

| Beobachtung in 12461 und 12463 | Umsetzung |
|---|---|
| Breite Sandsteinflächen mit unterbrochenen Felskanten | Gesteinsschichten variieren in Dicke und Neigung. Stellenweise bricht die Kante entlang der aus dem Seed erzeugten Fugen ab. Nah- und Fernbereich verwenden dieselbe Höhe. Besonnte Oberseiten erhalten einen helleren Sandton. |
| Unregelmäßige Baumkronen und Bewuchs in mehreren Höhen | Äste gabeln sich unter der Krone. Die beiden Baumarten unterscheiden sich in ihrer Silhouette und behalten ihre jeweilige Laubfarbe auch in der Ferne. Die achte Vorlage ist ein verholzter Busch. Er wächst in Gruppen an Stufen und unter Bäumen. |
| Dunklere Stellen direkt unter Bäumen | Die vorhandene Kronenmaske dämpft neben der Sonne einen Teil des indirekten Lichts. |
| Grund bleibt auch in zusammenhängenden Riffgruppen lesbar | Gestufte Untiefen und größere dunkle Bewuchsflächen wechseln mit Sand. An den helleren Rändern der Gruppen erscheint eine zweite, im Biomprofil definierte Farbe. |
| Blaue Fernberge und Schatten in den Wolken | Das Biomprofil verstärkt den blauen Dunst und den Farbunterschied zwischen Wolkenbasis und beleuchteten Kuppen. Die schmaleren Wolkengruppen lassen mehr Himmel frei. |

Der Renderer fasst die Flächen benachbarter statischer Kernblöcke in Zeichenpuffern zusammen. Eine Änderung erneuert nur die betroffenen Gruppen und die vom vorhandenen Mesher gemeldeten Nachbarblöcke. Damit fällt bei großen Landschaften weniger Arbeit für einzelne Zeichenbefehle an. Die Kernbelegung bleibt für alle zuständigkeitsrelevanten Eingriffe maßgeblich. Andere Landschaften können die Materialfunktionen mit eigenen Farben nutzen. Ein zweites Biom ist in diesem Paket nicht aufgebaut.

[Zielbild, erste Farbkorrektur und Nacharbeit im Vergleich](Zielbild-und-Formen.jpg) · [Browseraufnahme in 1080p](Lagune-Formen.png) · [nach dem Treffer](Explosion-Formen.png) · [an der Grenze des Nahbereichs](Kernkante-Formen.png)

## Farbprüfung am neuen Bild

| Rolle | Befund im Browser, sRGB |
|---|---|
| Stumpfes Oliv | Am rechten Hang 0,29 %, am Mittelhügel 5,27 %, auf der linken Insel 10,77 % und im gesamten Bild 2,09 %. Alle vier Ausschnitte liegen unter Fables Grenzen von 10 / 10 / 18 / 6 %. |
| Fels | Die Felsseite bei (1600,520) ist warm (`#AE8F56`). Durch die neue Terrassenform zeigt auch das alte Messfeld bei (1650,450) jetzt eine **Seite**. Ein Höhenvergleich entlang der Sehstrahlen des rechten Hangs fand 444 aufwärts gerichtete Treffer ab 2 m über Wasser. 407 davon hatten im Bildschirmfoto einen mineralischen Farbton von 20–52°. Ihre Kanalmediane betrugen 240 / 213 / 165. Der Median des Rot-Blau-Verhältnisses lag bei 1,455 im Zielkorridor 1,45–1,75. 250 der 407 Einzelproben lagen darin. |
| Strand und Ufer | Auf dem trockenen Strand bei (216,987) misst das 8-Pixel-Feld `#FFE9AE`. Das alte Sandfeld bei (520,960) liegt jetzt an der Wasserlinie (`#E6F5D7`). Dieses Feld erreicht Grün minus Blau = 30 und Blau = 215. Bei (560,960) liegt jetzt Wasser weiter im Becken. Die dortige Probe liegt mit Grün minus Blau = 36 und Blau = 178 außerhalb der für den hellen Saum vorgeschlagenen Werte (≤ 32 bzw. ≥ 190). |
| Offenes Wasser | `#307E9C` bei (300,650). Blau liegt 30 Stufen über Grün, gegenüber dem Richtwert von mindestens 24. |
| Himmel, Wolke, Ferne | Der Himmel bleibt bei `#79C9FC`. Die Wolke bei (900,120) erreicht `#B2DAF9`, Blau minus Rot = 71. Beim Berg bei (680,320) ergibt `#6FACD6` einen Abstand Blau minus Grün = 42. Beide erreichen die Richtwerte 69 und 32. |
| Blattfarbe | Das alte Kronenfeld bei (1290,300) zeigt jetzt Himmel. An der sichtbaren Kronenseite bei (941,365) ergibt `#3D5712` rund 83° Farbton und 0,34 HSV-Helligkeit. Auf den anderen Baumarten bleibt die blaugrüne Familie sichtbar. |

Für die Oberseitenprobe wurde im Rechteck (1250,405) bis (1880,670) alle sechs Pixel ein Sehstrahl durch die Spaltenhöhen des feinen Rasters gelegt. Der Farbtonfilter schließt verdeckendes Laub weitgehend aus. Die Werte aus dem Screenshot enthalten Licht und Schatten. Durch den geänderten Küstenverlauf lässt sich die Wassertiefe einer Probe aus der Konzeptzeichnung nicht metrisch übernehmen.

## Licht und Detailstufen

Die vier Abtastpositionen der Nahbeleuchtung bleiben erhalten. Wenn alle vier zuletzt denselben Lichtwert ergaben, darf der Shader diesen Wert beim nächsten Bild übernehmen. Er prüft vorher die Blickrichtung, die Fläche und die bestehenden Änderungsbereiche für Schatten und Umgebungsverdeckung. Bei Kamerabewegung, Fenstergrößenwechsel oder einem betroffenen Empfänger berechnet er das Licht neu. Auch die gerenderte Kugelexplosion läuft durch diesen Pfad. Für kleine Pflanzen richtet sich die Detailstufe jetzt zusätzlich nach dem Maßstab. Große Kronen behalten ihre Silhouette über größere Entfernungen.

Im Vergleich mit 12463 sind die Hauptunterschiede weiter sichtbar. Der rechte Hang ist offener, die Felskanten sind geordneter und der Baumbestand besteht aus weniger unterschiedlichen Kronentypen. Unter Wasser sind größere Riffgruppen erkennbar. Das Konzeptbild zeigt stärker gegliederte Riffe, einzelne helle Kanten und tiefere Schatten. Die Aufnahme am Rand des Nahbereichs zeigt einen geschlossenen Übergang. Die Fernstufen bleiben an das Kernquadrat gebunden.

## Endmessung bei 1920 × 1080

Je Karte drei Zeitläufe und drei separate Compositor-Aufnahmen. Alle gültigen Fälle liefen nacheinander. 78 Host-Stichproben bestätigten Netzbetrieb und meldeten insgesamt 13–81 % CPU-Last. Sechs Versuche mit einem fremden Kern- oder Browserlauf wurden ausgeschlossen. Es fehlte kein GPU-Zeitstempel im Auswertungsfenster der sechs Zeitläufe. Startadresse nach dem Build ist `http://127.0.0.1:5188/?engineV2=lagune`.

| Abnahmepunkt | RTX PRO 500 | Arc Pro 140T |
|---|---:|---:|
| Alle GPU-Bilder innerhalb des Budgets | **Verfehlt.** 10 von 1.992 über 8 ms | **Verfehlt.** 1 von 1.945 über 16 ms |
| Maximale GPU-Bildzeit in den drei Zeitläufen | 4,18 / 3,32 / 12,78 ms | 14,62 / 26,81 / 13,69 ms |
| Bildrate in den Zeitläufen | 58,9–59,3 Bilder/s | 52,3–57,0 Bilder/s |
| Explosion innerhalb von zwei Compositor-Bildern | **Erfüllt.** Dreimal Bild 2, 20,2–32,8 ms | **Erfüllt.** Dreimal Bild 2, 22,0–27,4 ms |
| Jeder Kernschritt ≤ 16,7 ms | **Verfehlt.** 2 von 900 darüber, Maximum 20,5 ms | **Verfehlt.** 3 von 900 darüber, Maximum 22,6 ms |
| Schlechteste Folge von 60 Schritten im Mittel ≤ 8 ms | **Erfüllt.** 7,03–7,65 ms | **Erfüllt.** 6,53–7,58 ms |
| Tatsächlich sichtbare Terrainoberfläche | 1.037,0 m | 1.037,0 m |
| Saat, Kugeleingriff und Bewuchs | 5.606 direkt entfernte Zellen, 5.600 Pflanzen aus 8 Vorlagen | Gleicher Seed und gleiche Anzahlen |

Der Kernbereich umfasst 64 × 64 m bei 0,125 m Zellkante. Im Fernbereich liegen die sieben Stufen bei 0,125 / 0,25 / 0,5 / 1 / 2 / 4 / 8 m. Sichtweite, Zelländerung und Instanzen stammen aus der laufenden Szene. Schrittzeiten beziehen sich auf die 300 auf den Klick folgenden Schritte je Zeitlauf. In den zusätzlichen Sichtläufen erreichte ein Arc-Schritt 28,7 ms und ein RTX-Schritt 19,7 ms. Der Nachweis endet am Chrome-Compositor.

| Durchgang, p95-Spanne der drei Zeitläufe | RTX | Arc |
|---|---:|---:|
| Geometrie | 0,51–0,68 ms | 2,54–2,69 ms |
| Licht | 1,00–1,02 ms | 3,40–3,56 ms |
| Wasser | 0,26–0,29 ms | 0,58–0,63 ms |
| Pflanzen | 0,28–0,30 ms | 1,12–1,81 ms |
| Komposition mit Himmel | 0,54–0,55 ms | 1,49–1,68 ms |
| Gesamt | **2,59–3,07 ms** | **10,54–10,98 ms** |

Auf der RTX lagen alle zehn Überschreitungen in den Bildern 14–23 der dritten Runde, vor dem Treffer. Im längsten dieser Bilder entfielen 4,40 ms auf die Geometrie und 2,89 ms auf die Komposition. In einer zusätzlichen RTX-Sichtaufnahme lagen fünf Bilder über 8 ms, das Maximum betrug dort 15,94 ms. Auf der Arc lag das eine lange Bild bei 26,81 ms. Geometrie (7,74 ms) und Pflanzen (5,53 ms) hatten darin die größten einzelnen Passzeiten. Die Gesamtzeit umfasst auch Abstände zwischen den Pässen. Die Daten belegen keine einzelne Treiber- oder Betriebssystemursache.

In zwei gültigen langen Arc-Zwischenläufen vor Lichtwiederverwendung und Pflanzendetailanpassung lagen 117 von 505 bzw. 392 von 479 Bildern über 16 ms. In den Endläufen war es eines. Die Rechenlast des Hosts variierte. Der Vergleich trennt die Wirkungen der beiden Änderungen und der Hintergrundlast nicht. [Zeitreihen des Endstands](Messdaten-Formen.json.gz) · [Messwerte der Zwischenstände](Messvergleich-Zwischenstaende.json)

**Speicher.** Die Ressourcenrechnung des Renderers ergab 130,32–130,34 MiB GPU-Puffer und Texturen, davon 8,70 MiB Ferngeometrie und 0,69 MiB Pflanzenpuffer. Treiber und Swapchain sind ausgenommen. Der lineare WASM-Speicher lag vor dem Treffer bei 23,50 MiB und nach dem Lauf bei 29,06–31,25 MiB.

**Übergabe an den Kernauftrag.** Im längsten Arc-Schritt des Zeitlaufs entfielen 18,1 ms auf Physik und 4,2 ms auf die Freigabe. Bei der RTX waren es 16,4 bzw. 4,1 ms. Der Seed und der Zielpunkt (x = 12 m, z = 42 m) stehen mit den Einzelzeiten in den Messdaten. An Physik, Bruch und Freigabe wurden in dieser Nacharbeit keine Änderungen vorgenommen.

## Build und Kernprüfung

Die abschließende Browser-Regression bestand mit neun Tests für Sprengplatz, Haufen, Halle, Turm und die bisherigen Startpfade. Der Lagunenfall wurde in diesem Aufruf planmäßig übersprungen. Er lief zuvor in den zwölf getrennten GPU- und Sichtprüfungen. Paketmanifest und Lockdatei sind mit der Basis identisch.

Der Produktionsbuild mit TypeScript, Vite und R05-Prüfung bestand. Der Vergleich mit dem WASM-Snapshot prüfte für jeden der beiden Seeds 262.144 Spalten einschließlich aller vier Kanten. Für 17845293 ergaben sich 6.093.593 Zellen, für 781346 waren es 6.663.891. Die Geländefunktion und der Worker verwenden dieselben Spaltenhöhen. Die Kern-Binärdateien stammen unverändert aus der ersten Abnahme. Die Baubefehle stehen im [Hauptbericht](BERICHT.md).
