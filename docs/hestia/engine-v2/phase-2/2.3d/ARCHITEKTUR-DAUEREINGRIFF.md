# Standprüfung bei wiederholten Kugeln

Fable 5.2 hat mit Denkstufe High unabhängig die erste integrierte Fassung, die Schrittberichte von `hall-spheres` und die Suchpfade im Kern geprüft. Der Befund gilt für den Zwischenstand vor der Änderung an der Priorität der Schadensaufträge.

Im Lauf mit 120 Kugeln über 1.200 Schritte blieben ab Schritt 11 Stand- und Zusammenhangsarbeit offen. Zwischen den Kugeln verbrauchte die Standprüfung wiederholt neun Schritte mit je 6.000 Einheiten. Nach rund 6,9 Millionen Einheiten und 57.737 entfernten Zellen war noch kein Körper freigegeben. Die zwei Wiederholungen endeten mit dem Hash `a1697d378605c071` und exakter Bilanz. Beim Dachschnitt entstand der erste bewegte Körper in Schritt 227. Die Zahl der Körper allein belegt den Suchfortschritt beim Kugelfall nicht. Das Lochgitter kann weiterhin an den Stützen hängen.

Ein späterer Architekturversuch kann die Standprüfung auf einer festen Geländerevision abschließen. Dazu müsste der Kern die für diese Suche nötigen früheren Zellen und Fugen speichern. Vor jeder Freigabe müssen die tatsächliche Auflage und die aktuellen Zellbesitzer stimmen. Ein positives Kippurteil nach einer zwischenzeitlichen Reparatur anzuwenden wäre eine eigene Spielregel und bedürfte einer Entscheidung. Ein solches Journal müsste auch in die Zustandsprüfsumme eingehen, sobald es eine spätere Entscheidung beeinflusst.

Für den kleineren Umbau gilt als Gegenprobe, dass Suchaufträge bereits während des Beschusses fertig werden, der Nachlauf die offenen Arbeiten abbaut und beide Wiederholungen dieselbe Bilanz und denselben Endzustand liefern. Der Nachlauf allein reicht zum Nachweis des Fortschritts unter Eingabe nicht aus.

## Gegenlauf und weitere Architekturfrage

Im instrumentierten nativen Gegenlauf bewegte sich der erste Körper in Schritt 2. Bis Schritt 1.200 hatte der Kern 182 von 195 aufgenommenen Bruchplänen verarbeitet. Die 13 übrigen standen in der Warteschlange. Nach 600 weiteren Schritten waren alle 228 inzwischen aufgenommenen Pläne fertig. Ein Körper war noch wach. Der Lauf endete mit dem Hash `411373f7bfc4eb9c` und korrekter Bilanz in jedem Schritt.

Fable hat mit derselben Denkstufe die Zeitreihe dieses Laufs geprüft. In den Schritten 242 bis 301 dauerte ein Schritt im Mittel 15,98 ms. Auf Rapier entfielen 14,09 ms bei durchschnittlich 128 bewegten Körpern und 6,28 Physik-Teilschritten. Die Zahl wacher Körper allein erklärte die Schwankung schlecht. Die höchste Einzelspitze hatte eine andere Ursache. In Schritt 1.118 entfielen 24,96 der 51,05 ms auf den Aufbau der Suchlisten und 13,45 ms auf die Warteschlange.

Als Vergleich dient eine deterministische Zulassung nach bewegten Körpern und Teilschritten des Vorschritts. Prüfpunkte sind die Dauer der schlechtesten Sekunde, die Verzögerung bis zur Freigabe und der Anteil der Partikel. Die 25-ms-Grenze, die exakte Bilanz und der Durchdringungsschutz gelten weiter. Die genannten Zeiten stammen aus einer Diagnose ohne formale Lastfreigabe.

Die geänderte Deduplizierung der Suchlisten und der Zellvergleich mit allen früheren Entfernungen erhielten den Endhash in zwei Läufen. Das Weglassen früher entfernter Koordinaten änderte ab Schritt 252 die Freigabewarteschlange. Eine Koordinate kann durch Rückführung wieder belegt sein. Diese Variante ist verworfen.

Der Versuch mit einem neuen Körper je acht Schritte unter hoher Last verschlechterte die schlechteste Sekunde auf 18,00 und 17,60 ms. Beim Vergleichsstand waren es rund 15 ms. Beide Läufe erreichten einen identischen Endzustand, die Partikelzahl sank von 38.305 auf 32.793 Zellen. Die Zeitwerte sprechen gegen diesen Freigabetakt. Der Erhalt des Körperplatzes für ein Bruchstück eines bereits wachen Elternkörpers ist eine separate Korrektur. Ein nativer Test bildet den Fall mit einem wieder geweckten Nachbarn und dem Limit eins ab.

[Vergleichszahlen, Rohdaten und SHA-256](diagnose/vergleich.json)

## Grenze der weltweiten Physik-Teilschritte

Mit einem konservativen Drehradius aus der tatsächlich belegten Voxelbox sank die Zahl der Rapier-Durchläufe im Kugelfall von 6.080 auf 3.412. Die beiden nativen Proben endeten mit dem Hash `63ce09bc25ee1e4d`. Beide blieben unter 25 ms je Schritt. Die schlechtesten 60 Schritte lagen bei 11,05 und 11,18 ms. Im ersten Lauf endete dieses Fenster in Schritt 307. Im Mittel rechnete der Kern dort mit 142 bewegten Körpern und 3,75 Teilschritten. Rapier benötigte 10,08 ms je Simulationsschritt.

Fable 5.2 hat die Daten aus dem ersten Lauf gegengeprüft. Ein Körper, der aus vier Metern Höhe fällt, erreicht ohne Dämpfung etwa 8,9 m/s. Für eine Strecke von höchstens einer halben Voxelzelle je Teilschritt sind bei 60 Hz bereits drei Teilschritte erforderlich. Im gemessenen Fenster belief sich die Rechenzeit außerhalb von Rapier auf rund 1 ms. Die Diagnose belegt die Einhaltung des 8-ms-Ziels noch nicht.

Eine kleine weitere Option wäre eine Prognose der relativen Bewegung für Körperpaare. Sie hilft nur, soweit die zusätzlichen Teilschritte tatsächlich von gemeinsam bewegten Körpern ausgelöst werden. Ein größerer Versuch könnte nur die betroffenen Kontaktgruppen häufiger rechnen oder gezielte kontinuierliche Kollisionserkennung verwenden. Beides verlangt eigene Nachweise für Aufprallbruch, Eindringtiefe und Wiederholbarkeit. Die Halbzellengrenze bleibt bestehen.

Der eingebundene Rapier-Fork schließt `TypedShape::Voxels` in `shape_never_ccd_swept` ausdrücklich vom normalen CCD-Sweep aus. Ein CCD-Versuch mit diesen Formen erfordert daher zusätzliche Entwicklungsarbeit. [Rapier-Quelle](../../../../../engine/hestia-core/vendor/rapier-r03/src/dynamics/ccd/sweeps.rs)

## Offene Befunde nach der Zeitabnahme

Fable 5.2 High prüfte die Rohdaten des finalen Dachschnittlaufs. In Schritt 587 entfielen von 37,14 ms insgesamt 25,26 ms auf das Einreihen abgelöster Teile und 7,83 ms auf den Suchaufbau. In der späten Schnittfolge wurden Teile wiederholt zunächst eingereiht und vom nächsten Eingriff wieder ungültig. `fragment_distance` vergleicht belegte Zellen mit den gesammelten Eingriffszentren. Sein eigener Anteil an den 25,26 ms ist bisher unbekannt. Als Folgetest kommen ein getrennter Zähler und eine exakte, räumlich begrenzte Minimumsuche infrage. Ein Vergleich müsste identische Abstände, Reihenfolgen und Endhashes liefern. Die Simulation wurde nach der Zeitabnahme nicht dafür geändert.

Für den Kugelfall belegen die zusätzlichen 225 Kontrollrechnungen, dass relative Translationsgeschwindigkeit von Körperpaaren und die Normalgeschwindigkeit an nachweislich ebenem Boden im teuersten Diagnosefenster keine der globalen Teilschrittentscheidungen ändern. Der endgültige Zeitlauf erreichte 13,36 ms statt 8 ms. Ein eigener Folgeauftrag könnte die Zeit in Rapier weiter aufteilen und untersuchen, wie sich schnelle Kontaktgruppen getrennt von ruhigen Körpern rechnen lassen. Geschwindigkeiten, Kollisionen und Bilanz müssten dabei überprüfbar bleiben. [Belege zur Bodenspur und den 225 Entscheidungen](NATIVE-DAUER-WINKEL.zip)
