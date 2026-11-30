# Übergabe an den Planner · Lagune und weitere Biome

Paket 3.0 hat einen festen zerstörbaren Nahbereich und eine rein visuelle Umgebung. Für die Abnahme gelten 8 ms auf der RTX und 16 ms auf der Arc je GPU-Bild. Eine Empfehlung für spätere Qualitätsstufen ändert diese Vorgabe nicht. Die Messwerte und Bildschirmfotos stehen im [Bericht](BERICHT.md).

## Bildentscheidung mit Opus 5.5 High

Opus hat den ersten Browserstand mit 12463 und 12461 verglichen. Die Berge nahmen zu viel Raum ein. Heller Dunst und Himmelsreflexe überdeckten die Farbunterschiede der Inseln und des Grundes. Die Bäume hatten plattenförmige Kronen, und die gleichmäßig verstreuten Pflanzen ließen die Felsstufen leer wirken.

In 3.0 sind die Inselhöhen, der Blick über die Bucht, die Wolken, die unregelmäßigen Kronen und die gestuften Wurzeln überarbeitet. Pflanzengruppen entstehen aus Seed, Höhe relativ zum Wasser, Hangneigung und Mindestabstand. Der Test verwendet eine echte Uferstelle. Es gibt keine für den Test freigehaltene Pflanzlücke. Tiefenabsorption und Grundbewuchs machen das flache Wasser lesbarer. Die statischen Kronen dämpfen die direkte Einstrahlung auf den Boden.

## Architekturentscheidung mit Fable 5.2 High

**Geländehoheit.** Im Nahbereich liefert allein die Kernbelegung die darzustellenden Flächen. Die gemeinsame Höhenfunktion liefert die ursprüngliche Erdoberfläche für beide Seiten der Grenze. Der Fernrenderer darf keine Explosion in seinem eigenen Modell nachbauen. Für Paket 2.4 sollte der Planner eine Weltquelle mit konservativ heruntergerechneten Kacheln und einem Änderungsweg für persistente Eingriffe festlegen.

**Material und Biom trennen.** In 3.0 enthält das Biomprofil Licht- und Wasserparameter sowie die Palette. Die Verfahren zum Mischen von Sonnenlicht, Dunst, Uferschaum und Absorption bleiben für weitere Landschaften verwendbar. Inselanordnung, Bestandsdichte und Pflanzenvorlagen gehören zum Geländeinhalt. Mit dem nächsten Biom sollte sich zeigen, welche weiteren Standortregeln tatsächlich gemeinsam sind. Sobald Material die Zerstörung beeinflusst, brauchen Kern und Renderer eine dauerhafte Stoffidentität. Heute kann ein Bruchstück beim Ortswechsel eine andere Darstellungsfarbe annehmen.

**Entfernungsstufen.** Die sieben Stufen liegen im Durchstich um das feste Simulationsquadrat. Beim freien Flug wandern sie noch nicht mit. Für 2.4 empfiehlt Fable kamerazentrierte Stufen nach projizierter Pixelgröße, mit stabilen Übergängen und gemeinsamem Test für Hin- und Rückflug. Maßstab sind tatsächlich sichtbare Tiefen und Übergänge im Bild.

**Pflanzen und Wasser.** Die feinen Vorlagen werden instanziert. Sichtprüfung, Materialpalette und Abschattung sollen zwischen Biomen geteilt werden. Für spätere Zerstörung braucht eine Pflanze eine dauerhafte Identität, eine Bodenverankerung und eine private Kopie ihrer Vorlage beim ersten Schaden. Der Planner sollte auch den Fall eines weggesprengten Fundaments prüfen. Die statische Abschattung in 3.0 ist eine Näherung für die feste Sonne. Bewegliche Schatten, Wind, Terrainspiegelungen, Lichtbrechung und Wasserfüllstände sind eigene Arbeitspakete. Eine rein gezeichnete Wasserfläche kann auch in einem frisch entstandenen Krater sichtbar werden.

**GPU-Kosten.** Getrennte Zeiten für Gelände, Pflanzen, Licht, Komposition und Wasser beibehalten. Fable empfiehlt für spätere Hardwarestufen zusätzlich eine Zielbildrate und eine Messung des Preises der Warteschlangentiefe. Kleinere G-Buffer, etwa eine Rekonstruktion der Position aus der Tiefe, könnten Speicher sparen. Vor dieser Änderung müssen Licht-Historie, Präzision im Fernbereich und der Zwei-Bilder-Nachweis erneut geprüft werden.

## Zweite Farbprüfung und offene Abnahme

Die [Farbvorgabe](FARBVORGABE.md) enthält Fables zweite Bildkritik, 16 markierte Referenzproben und die Nachmessung am fertigen Bild. Der Sand passt an der Prüfstelle auf wenige sRGB-Stufen. Die Felskappe ist noch zu ockerfarben, der Fernberg zu grau. Für den nächsten Bildschritt haben unregelmäßige Terrassen, unterschiedlich aufgebaute Baumkronen und erkennbare Riffgruppen Vorrang. Die gemeinsamen Shader erhalten Stoffwerte und Umgebungsparameter aus dem Biomprofil.

Die Explosion ist innerhalb von zwei Compositor-Bildern sichtbar. Die Zeitgrenzen je GPU-Bild und je Physikschritt sind offen. Details und Einzelzeiten stehen im [Abnahmebericht](BERICHT.md). Für den Kernauftrag den echten Ufertreffer mit Seed 17845293, x = 12 m und z = 42 m beibehalten. Für die Darstellung die vier frühen RTX-Bilder und die beiden Arc-Ausreißer anhand der Einzelzeiten verfolgen.

## Umgesetzte Nacharbeit

Die Nacharbeit umfasst gebrochene Felsschichten, gegabelte Baumkronen, Holzsträucher, größere Riffgruppen mit Algenrändern und einen stärkeren blauen Ferndunst. Der Renderer bündelt statische Geländeflächen. Die [Nachmessung](NACHMESSUNG-FORMEN.md) ersetzt die oben genannten GPU-Zahlen für den aktuellen Stand. Darin sind auch die weiterhin sichtbaren Unterschiede zur Vorlage beschrieben.

## Nächste belastbare Vergleiche

1. Eine zweite Landschaft mit demselben Schattierungsweg und anderem Profil aufbauen. Prüfen, welche Unterschiede sich allein durch Daten ausdrücken lassen.
2. Bei einem Flug über den Nahbereichsrand dieselben Landmarken hin und zurück verfolgen. Sichtbare Tiefe, geometrische Lücken und Änderungen nach der Rückkehr protokollieren.
3. Eine Explosion direkt unter einer Pflanze auslösen. Darstellung, Bodenverankerung, Besitzwechsel und Wasser getrennt abnehmen, sobald diese Funktionen umgesetzt sind.
4. Qualitätsstufen auf beiden Grafikkarten mit identischer Kamera und demselben Weltstand messen. Empfehlungen für zusätzliche Stufen getrennt von den 3.0-Budgets entscheiden.
