# Schuttschicht 1b

Ausgang ist `3fed6c06` mit der Hallenvorschau. Der Vergleich für den Materialbestand ist die ursprüngliche Abnahme in `87f242df`. Die Punktquellen- und Viaduktbefunde stammen aus dem Dokumentationsbranch in `4c36d48c`.

## Arbeitsplan

1. Den Weg jeder losen Zelle bis zu ihrem Endplatz berechnen. Die native Abnahme prüft Zufallsszenen, Punktquellen, Böschungen und untergrabene Säulen.
2. Die Rückführung auf tatsächlich berührte Zellen begrenzen. Im Weltschritt die Stoffbilanz, Schlafdauer, verworfene Einheiten und exklusive Phasenzeiten erfassen.
3. Die Pflichtszenen im sichtbaren Chrome auf der RX 7900 XTX ausführen. Bilder, Bildabstände, Materialbestände und Wiederholbarkeit gegen die bisherigen Aufzeichnungen auswerten.

## Messgrundlage

Der Punktquellentest verwendet nativ und im WASM denselben Eingang. Über 60 Schritte fallen 10.000 oder 80.000 Steinzellen aus fünf Metern Höhe. Die Frist beginnt mit der letzten Landung eines ursprünglich eingespeisten Pakets. Jeder Schritt prüft Stoffbestand und Arbeitsgrenze. Die Zeit umfasst Eingabe und Fortschreiben der Schuttschicht. Bilanz und Serialisierung folgen nach dem Zeitstempel.

Der eigene native Kontrolllauf mit dem Kern aus `3fed6c06` reproduzierte für 10.000 Zellen die 4.623.697 Einheiten und 104.276 Wiederfälle des Planers. Bei der letzten Quelllandung in Schritt 72 kam der Haufen erst in Schritt 892 zur Ruhe. Die gemessene Schuttzeit betrug 940,33 ms. Bei 80.000 Zellen warteten in Schritt 4.000 noch 40.136 Zellen in Paketen. Parallel liefen Entwicklungsarbeiten. Diese Zeiten sind native Vergleichswerte. [Rohdaten beider Kontrollläufe](rohdaten/d-nativ-3fed6c06.txt)

## Native Zwischenmessungen der Punktquelle

| Versuch | Zellen | Letzte Quelllandung | Ruhe | Schuttzeit ms | Ablagen | Gerechnete Rutschsprünge | Spätere Bewegungen | Wiederfälle | Einheiten | Höchste Wartezeit |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Einzelablage | 10.000 | 108 | 160 | 194,23 | 10.000 | 90.671 | 0 | 0 | 593.167 | 71 |
| Einzelablage | 80.000 | 111 | offen bei 4.000 | 12.318,72 | 17.342 | 40.778 | 11.805 | 0 | 23.672.430 | 3.938 |
| Längere Bedienung des vorderen Pakets | 10.000 | 107 | 126 | 167,48 | 10.000 | 90.671 | 0 | 0 | 379.997 | 30 |
| Längere Bedienung des vorderen Pakets | 80.000 | 108 | 2.843 | 4.220,74 | 80.000 | 145.091 | 66.191 | 0 | 16.728.030 | 2.772 |
| Gefundenen Rutschweg vor Notablage beenden | 10.000 | 107 | 131 | 186,96 | 10.000 | 90.671 | 0 | 0 | 380.851 | 16 |
| Gefundenen Rutschweg vor Notablage beenden | 80.000 | 108 | 1.308 | 3.000,71 | 80.000 | 1.400.422 | 442 | 0 | 6.372.123 | 1.042 |

Die längere Bedienung ließ alle 80.000 Zellen zur Ruhe kommen. Die Frist von 1.200 Schritten nach der letzten Quelllandung, die Zeitgrenze von 1.600 ms und die Paketwartezeit von 300 Schritten wurden in diesem Versuch überschritten. Der zweite Versuch lief im optimierten nativen Entwicklungsbau ohne LTO. [Einzelablage](rohdaten/d-nativ-versuch1.txt) · [Geänderte Bedienreihenfolge](rohdaten/d-nativ-bedienung.txt)

Im dritten Versuch löste das Alter eines Pakets die Notablage nur noch aus, solange kein regulärer Rutschweg gefunden war. Bei 80.000 Zellen blieben 438 Notablagen und 442 spätere Bewegungen. Die Ruhefrist wurde genau erreicht. Die Zeit und das Höchstalter überschritten weiterhin ihre Grenzen. Das Aufräumen abgeschlossener Änderungslisten ist in diesem Lauf eingerechnet. [Dritter Versuch](rohdaten/d-nativ-notablage.txt)

Innerhalb einer Schuttscheibe können mehrere Zellen denselben Abstieg nehmen. Der Kern merkt sich die Entscheidung bis zur nächsten Änderung einer beteiligten Spalte. Die feste Geometrie und die Körperposen gelten jeweils für genau diese Scheibe. Die Arbeitsmenge für die vorgeschriebene Prüfung am tatsächlichen Ziel bleibt gebucht.

| 80.000 Steinzellen | Ruhe ab letzter Quelllandung | Schuttzeit ms | Arbeitseinheiten | ms je 1.000 Einheiten im gesamten Lauf | Höchstes Paketalter |
|---|---:|---:|---:|---:|---:|
| Rutschweg erneut berechnen | 1.200 | 3.000,71 | 6.372.123 | 0,471 | 1.042 |
| Gleichen Abstieg je Scheibe wiederverwenden | 580 | 1.165,21 | 3.784.388 | 0,308 | 597 |
| 12 Richtungsproben je Einheit | 287 | 1.107,33 | 1.987.317 | 0,557 | 313 |
| 16 Richtungsproben je Einheit | 255 | 1.220,84 | 1.787.470 | 0,683 | 282 |

Der letzte native Entwicklungsbau erfüllte D für beide Größen. 10.000 Zellen kosteten 125,09 ms und 87.164 Einheiten, alle lagen beim letzten Quelltreffer in Schritt 105. Bei 80.000 Zellen gab es je Zelle eine Ablage, 17,57 berechnete Rutschsprünge und 22,34 Einheiten. 256 Zellen wurden über die Notablage gesetzt. Bei beiden Größen gab es null Wiederfälle. Die Preise sind feste Zahlen im Kern. [Wegwiederverwendung](rohdaten/d-nativ-cache1.txt) · [12 Richtungsproben](rohdaten/d-nativ-eichung.txt) · [16 Richtungsproben](rohdaten/d-nativ-eichung16.txt)

Der native Freigabebau mit LTO reproduzierte für beide Größen die Schritte, Ablagen, Wartezeiten und Einheiten des Entwicklungsbaus. Gemessene Schuttzeit für 10.000 Zellen **73,03 ms**, für 80.000 Zellen **816,77 ms**. Die Stoffbilanz und die Grenze von 6.000 Einheiten wurden in jedem Schritt geprüft. [Freigabebau, beide Punktquellen](rohdaten/d-nativ-freigabebau.txt)

## Native Prüfungen der Schuttregeln

| Prüfung | Urteil | Gemessener Befund |
|---|---|---|
| B · Zufallsszenen | PASS | Alle 2.000 Szenen mit echtem Paketflug kamen zur Ruhe. Höchstens 29 Schritte bei 128 Einheiten. Die ergänzenden 2.000 Bodenproben brauchten bis zu drei Schritte bei 64 Einheiten. |
| C · Vollständige Ablage | PASS | Die native Punktquelle enthielt in Schritt 105 alle 10.000 Zellen als ruhenden Schutt. |
| D · Zeit und Wiederfälle | PASS nativ | Im abschließenden Freigabebau 62,54 ms für 10.000 und 768,81 ms für 80.000 Zellen. Genau eine Ablage je Zelle und null Wiederfälle. Höchstalter einschließlich des Abschlussschritts 1 bzw. 283 Schritte. |
| E · Böschungen | PASS | Alle 14 Stoffe mit je 40.000 Zellen bestanden an allen acht Flanken. Größte Sollabweichung 4,74° bei Stoff 13, größte Flankenspreizung 3,81° bei Stoff 3. |
| G · Untergrabung | PASS | Beide Stoffe sackten bei Wegnahme ihrer Unterlage unmittelbar in ihren jeweiligen Spalten ab. In Schritt 2 lagen beide Zellen ruhig, ohne Paketflug. Auch beim Kugelschnitt im Weltschritt blieb die lose Zelle erhalten. |

Die abschließende native Kernsuite führte 59 Tests erfolgreich aus. Fünf Messproben sind im normalen Filter als ignoriert markiert. Die beiden Punktquellen und die Böschungsreihe wurden separat gestartet. In der Treppenprobe wurden 15 Rutschsprünge über 16 Spalten berechnet, bevor die Zelle am Endplatz geschrieben wurde. Im Weltschritt lag die untergrabene Zelle nach zwei Schritten bei `[24, 0, 24]`. [B, G und Überlast](rohdaten/kern-stufe1-abnahme.txt) · [D im Freigabebau](rohdaten/d-nativ-abnahme.txt) · [E mit Höhenprofilen](rohdaten/flanken-stufe1-abnahme.txt)

Im Zwischenstand des Weltschritts wurde dieselbe Punktquelle zusätzlich mit der WASM-Bauart `threaded-simd` in Node ausgeführt. Sechs Rayon-Worker waren aktiv. Die 10.000 Zellen kosteten 120,57 ms, die 80.000 Zellen 892,61 ms. Das maximale Paketalter in der großen Probe betrug 283 Schritte. Die sichtbare Browserabnahme ist eine eigene Messung. [WASM-Zwischenlauf](rohdaten/d-wasm-node-zwischenlauf.json)

Ein weiterer WASM-Zwischenbau (`7e089ffa`, Node, sechs echte Rayon-Worker) führte alle neun Schuttproben aus. Bei den Punktquellen lagen die Zeiten bei 98,34 und 1.049,97 ms. Die 80.000 Zellen ruhten 255 Schritte nach der letzten Quelllandung, bei einem Paket-Höchstalter von 283. Alle 2.000 Zufallsszenen ruhten spätestens in Schritt 29. Der größte verworfene Anteil eines Einzelfalls betrug dort 1,07 %. B, E, F, G, H1, H2 und I erfüllten ihre fachlichen Kriterien. Alle neun erfüllten M. [Zwischenbau mit Einzelwerten und Prüfsummen](rohdaten/welten-wasm-neun-vorpruefungen.json.gz)

## N7 · 140 wache Körper ohne gemeldete Bewegung

Der Viaduktbefund unterscheidet den Schlafzustand in Rapier und die gemessene Bewegung im Spiel. Ein wacher Körper zählt als ruhig, wenn seine Geschwindigkeit höchstens 0,05 m/s und seine Winkelgeschwindigkeit höchstens 0,1 rad/s beträgt. Die Budgetentscheidung verwendet die Anzahl wacher Körper im vorigen Schritt. Schon ab 80 wachen Körpern reserviert der Kern die Hälfte für die Kontaktphysik. Aus 6.000 werden deshalb auch bei 140 ruhigen, wachen Körpern 3.000 verfügbare Einheiten. Die native Kontaktprobe reproduzierte unnötiges Aufwecken durch den Neuaufbau eines gemeinsamen 4×4×4-Kolliders, wenn sich eine andere Zelle dieses Kolliders änderte.

Die Halbierung bleibt erhalten. In den beiden archivierten F4-Versuchen erhöhte ihre Abschaltung die Schlafenden in Schritt 1.200 von 12 auf 56. In Schritt 1.800 waren trotzdem 100 der 113 Körper wach. Die Schrittzeit im 95-%-Wert stieg von 13,45 auf 18,29 ms. Diese Zahlen wurden aus den Node-Protokollen des Planers nachgerechnet. Der eigene native Versuch lieferte zusätzlich den konkreten Abbruchgrund bei der Rückführung. Eine Änderung eines Nachbarkörpers im Hüllquader beendete in F4 1.886 von 1.957 Vorbereitungen und im Kugelfall 1.637 von 1.707. Die Prüfung der bereits gelesenen Rasterzellen hatte jeweils noch bestanden. [Kontrollbau](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5f/docs/hestia/engine-v2/recherche/2026-12-03-schutt-1-ursache/rohdaten/n7_halbierung/n7_1800_simd-ctrl.txt) · [Vergleichsbau](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5f/docs/hestia/engine-v2/recherche/2026-12-03-schutt-1-ursache/rohdaten/n7_halbierung/n7_1800_simd-ohnehalb.txt)

Der Weckzähler erfasst den direkten Übergang von schlafend zu wach beim Ändern der berührten Zelle. Für bereits wache Körper vergleicht der Kern den Schlafzeitgeber vor dem Kachelwechsel und nach dem Physikschritt. Dieser zweite Zähler beschränkt sich ebenfalls auf Körper mit geometrisch bestätigtem Kontakt zur geänderten Zelle. Wenn im selben Schritt ein weiterer Kontakt auf den Körper einwirkt, lässt sich die Ursache des gemessenen Timerwechsels nicht eindeutig zuordnen.

## Gekoppelte native Proben und Hausprüfung

Im ersten integrierten Stand bestanden F, H und I. Bei H lagen am Ende alle 5.000 Zellen um und auf dem Körper, ohne Überlappung. Bei I wurde derselbe Körper mit 75 Zellen über fester wie über loser Unterlage in Schritt 46 zurückgeführt. Im ersten Fall wurden 75 Zellen fest, im zweiten lagen zusammen mit der ursprünglichen Unterlage 271 lose Zellen vor. [Einzelläufe](rohdaten/fhi-haus-nativ.txt)

In der unveränderten F-Geometrie liegen die 20 losen Markierungen auf y = 0. Nur die jeweils benachbarte Spalte bei x + 1 hat anfangs Boden. Mit der endlichen Unterkante fielen alle 20 Markierungen vor der Bearbeitung ihrer Kugel seitlich aus der Welt. Alle 20 festen Nachbarzellen wurden durch die Kugeln direkt entfernt. Der native Zwischenlauf verarbeitete alle 100.000 Überlastzellen bis Schritt 70, bei höchstens 5.997 Einheiten. Die frühere Zusatzprüfung erwartete für die losen Markierungen ebenfalls 20 direkte Entnahmen und schlug fehl. Die neue Zusatzprüfung verlangt für jede einzelne Startkoordinate genau ein passendes Verlustereignis mit einem Sandvoxel. Budgetgrenze, Ausgangswelt und Eingaben blieben identisch.

**H2 in der ursprünglichen Geometrie · FAIL.** Alle 400 als Schutthaufen vorgesehenen Zellen beginnen über dem absichtlich freien Loch der Bodenplatte. Mit der endlichen Unterkante fallen sie bereits im Vorbereitungsschritt. Die anschließende Kugel trifft dort keinen Haufen. Der Versuch versetzt den Körper nach der Vorbereitung nochmals in den Schlaf. In Schritt 13 geht er in die Rückführung. Damit kann dieser Aufbau das Wecken durch die Kugel nicht mehr nachweisen.

Die gesonderte N7-Kontrolle belastet einen tatsächlich getragenen Haufen. Der erste Eingriff räumt Stein über der ursprünglichen Bodenfläche frei. Darauf liegen anschließend 400 Sandzellen und ein schlafender Körper mit 2.000 Zellen. Ein zweiter Eingriff entfernt alle 400 Sandzellen. Der Schrittbericht zählt das direkte Wecken in Schritt 4. In Schritt 9 war der Körper um 0,0505 m gefallen. Die Bilanz und die Arbeitsgrenze hielten in jedem geprüften Schritt. [Eigener Weltschrittversuch mit getragener Unterlage](rohdaten/h2-gestuetzter-haufen.txt)

H1 setzte auf der ursprünglichen Platte alle 5.000 Zellen in acht Schritten ab. Der Körper blieb mit 0,9613 m/s unter der Grenze von 1 m/s. Die Randkontrolle mit 99 ungestützten Zellen bestätigte, dass sie in ihren offenen Spalten wieder fielen. Vier über der ursprünglichen Bodenmaske liegende Zellen blieben erhalten, auch bei negativen Koordinaten. [H1, ursprüngliches H2 und Maskenkontrollen](rohdaten/n10-bodenmaske-h1-h2-fokussiert.txt)

**Hausprüfung im Zwischenstand · FAIL.** Auf das erste Ruhefenster in Schritt 473 folgte in Schritt 502 ein Commit für 30 Körper. Die verbliebenen 61 Körper wachten auf. In Schritt 585 wurde Körper 120, in Schritt 656 Körper 80 zurückgeführt. Zwei spätere Ruhefenster wurden durch weitere Vorbereitungsarbeit unterbrochen. Der endgültige Ruhebefund ab Schritt 726 hielt bis zum Messende bei 3.600. Das ergibt 253 Schritte bei einer Grenze von 120. [Schrittverlauf](rohdaten/haus-ruhe-ursache-nativ.txt)

Die Einzelmessung an Schritt 502 fand null explizite Weckziele. Auch unmittelbar nach der Übernahme ins Gelände schliefen noch alle 61 Körper. Nach dem folgenden Rapier-Schritt waren alle 61 wach und derselben Kontaktinsel zugeordnet. Zu diesem Zeitpunkt bestanden 158 aktive Körper-Körper-Kontaktpaare. Der genaue Kontakt, an dem das Aufwecken begann, wurde nicht aufgezeichnet. [Messpunkte vor und nach dem Physikschritt](rohdaten/haus-ruhe-ursache-nativ-kurz.txt)

Ein späterer nativer Hauslauf scheiterte früher an der Prüfung auf Eindringtiefe. In Schritt 446 maß sie 0,251 m. Eine Diagnosekopie zeichnete denselben Ablauf bis Schritt 3.600 auf. Die größte Eindringtiefe betrug 0,398 m in Schritt 489. In Schritt 502 änderte sich keine Schuttkachel. Im gesamten Lauf erfasste der Kern 4.755 Kachelwechsel, elf direkt geweckte Schläfer und 13 zurückgesetzte Schlafzeitgeber bei Körpern mit Kontakt zur geänderten Zelle. Das Ruhefenster der Hausprüfung begann und stabilisierte sich in Schritt 703. Bei Messende schliefen alle 17 verbliebenen Körper. Ihr Verbleib ist für die strengere Prüfung der Rückführung gesondert zu beurteilen. [Regulärer Fehler und fortgesetzter Diagnoseverlauf](rohdaten/n7-house-final-current-20261203.txt)

Der gezielte N6-Test prüfte 32.768 gelesene Zellen in 64 Blöcken. Die Validierung brauchte 64 Einheiten, verteilt auf 16 Scheiben, und insgesamt 0,040 ms. Der direkte Vollscan derselben Daten kostete 3,189 ms. Im Weltschritt entfielen 0,035 ms der Rückführungsphase von 12,254 ms auf die Validierung. [Validierung, Reservierung und Replay-Prüfsumme](rohdaten/n6-retirement-validation.txt)

In einer zweiten Probe änderte sich in jedem dieser 64 Blöcke eine echte Geländezelle außerhalb der 32.768 gelesenen Orte. Die Prüfung hielt den Plan gültig und las seine Zellwerte über 8.208 Scheiben zu vier Einheiten erneut. Die 32.832 Einheiten kosteten im Debugbau zusammen 67,37 ms. Der direkte Vollscan derselben Zellwerte kostete 13,45 ms. Die Portionierung begrenzt hier den Spitzenaufwand und erhöht die gesamte Rechenzeit. Bei den Rückführungszählern erfasste eine eigene Probe die Verwerfung zweier Vorbereitungen innerhalb eines Weltschritts. Die sechs Einheiten der aktuellen Validierung gingen einmal in die Summe von 79 verworfenen Einheiten ein. [Zweite Messung und Zählerprüfung](rohdaten/n6-retirement-validation.txt)

### Viadukt und Kugelfall im ersten integrierten nativen Lauf

| Szene | Erste Bewegung | Letzter Schritt | Ruhe | Ältester schlafender Körper | Verworfene Einheiten / eingesetzte Einheiten | Höchste Paketwartezeit |
|---|---:|---:|---|---:|---:|---:|
| F4 | 60 | 6.000 | offen | 564 | 6.636.984 / 20.636.915 (32,16 %) | 5.480 |
| Hallen-Kugelfall | 3 | 3.039 | Ruhefenster bestätigt | 919 | 4.319.215 / 10.332.565 (41,80 %) | 2.198 |

Die Schrittbilanz je Stoff und die Grenze von 6.000 Einheiten hielten bis zum Messende in beiden Läufen. Beide überschritten die Grenzen für Schlafalter, Paketwartezeit und verworfene Arbeit. Von den verworfenen Einheiten entfielen 6.400.852 bzw. 4.054.393 auf die Rückführung. Beim Kugelfall begann das bestätigte Ruhefenster in Schritt 2.920, nach der Frist von 2.400. [Messstände und Verwerfungsursachen](rohdaten/welten-nativ-phase2-candidate-f4-kugelfall.txt)

Im selben F4-Stand warteten in Schritt 3.000 insgesamt 7.887 Pakete. Das älteste stand an Position 2.934. Die beobachteten alten Pakete suchten nach ihrem nächsten freien Notablageplatz. Für diese Pakete war keine Zielzelle durch eine Rückführung reserviert. Eine alternative Bedienreihenfolge stellte ein teilweise geleertes Paket stets hinten an. In F4 sank das Höchstalter von 5.480 auf 4.984 Schritte, im Kugelfall von 2.198 auf 1.786. Dafür stieg die Gesamtarbeit in beiden Szenen. Im Kugelfall kam bis Schritt 7.200 kein bestätigtes Ruhefenster zustande. Die gemessene Variante wurde verworfen. [Warteschlangen und Vergleich bei identischer Suchregel](rohdaten/n5-bedienreihenfolge.txt)

Ein weiterer, vor dem Halt gestarteter Lauf mit dem inzwischen integrierten Kern reproduzierte den Fehlschlag. In F4 stand bei Schritt 6.000 weiter Arbeit aus. Die erste Bewegung trat in Schritt 60 ein, das höchste Schlafalter betrug 898 und das höchste Paketalter 5.585 Schritte. Der Kern verwarf 9.162.410 von 18.687.361 Einheiten (49,03 %). Die Zielprüfung beendete sich mit Exit 101. [Erhaltener Konsolenauszug](rohdaten/welten-nativ-integriert-auszug.txt)

### Zwischenlauf mit tragender Unterkante

| Szene | Ende | Erster Ruheschritt | Höchstes Schlafalter | Höchstes Paketalter | Verworfene Einheiten | Unter der Platte verloren | Seitlich verloren |
|---|---:|---|---:|---:|---:|---:|---:|
| F4 | 24.000 | offen | 20.616 | 2.984 | 1.805.995 / 14.236.252 (12,69 %) | 0 | 0 |
| Kugelfall | 2.083 | 1.964 | 65 | 1.394 | 802.245 / 7.033.885 (11,41 %) | 0 | 642 |

Der native Entwicklungsbau mit der ursprünglichen Bodenmaske erreichte in F4 die erste Bewegung in Schritt 60. In Schritt 6.000 waren alle Pakete und aktiven losen Zellen abgearbeitet. Von da bis Schritt 24.000 blieben genau 34 schlafende Körper mit 16.943 Zellen zurück. Der Kugelfall bestätigte die Ruhe über 120 Schritte. In beiden Szenen schlossen die Bilanzen je Stoff in jedem Schritt. Die gemeinsame Prüfung endete wegen der Alters- und Verwerfungsgrenzen sowie der offenen F4-Rückführung mit Exit 101. [Schrittverlauf, Bestände, Binärhash und Weckzähler](rohdaten/welten-nativ-unterkante-zwischenlauf.txt)

Eine Wiederholung mit derselben Binärdatei reproduzierte in beiden Szenen Endschritt, Bestand, Verwerfungszahlen und Endhash exakt. Ein neu gebauter Zwischenstand führte anschließend auch die letzten F4-Körper zurück. F4 wurde ab Schritt 3.113 ruhig, bei einem Ziel von 1.800. Das höchste Schlafalter betrug 150, das höchste Paketalter 2.523 Schritte. Von 12.805.574 Arbeitseinheiten wurden 543.882 verworfen (4,25 %). Im Kugelfall begann die Ruhe in Schritt 1.745, das höchste Schlafalter betrug 111 und das Paketalter 1.176. Hier wurden 1.049.262 von 6.664.370 Einheiten verworfen (15,74 %). F4 verlor null Zellen, im Kugelfall fielen 380 Zellen seitlich aus der Welt. [Wiederholung mit identischer Binärdatei](rohdaten/welten-nativ-unterkante-wiederholung.txt) · [Neubau und zweite integrierte Messung](rohdaten/welten-nativ-rueckstau.txt)

Der isolierte A/B-Vergleich änderte nur die Behandlung eines bewegten Körpers in der Nachbarschaft einer Rückführung. Beim Wechsel der Nachbarschaft erneuert der Kern die Kontaktprüfung und behält die gültigen Zell- und Platzierungsdaten. Die vollständigen Verwerfungen in F4 gingen dadurch von 1.957 auf 110 zurück, im Kugelfall von 1.707 auf 26. In F4 entfielen noch 1.460.307 von 2.798.747 verworfenen Rückführungseinheiten auf 44 nachträgliche Teilungen zu großer Gruppen. [A/B-Versuch mit Ursachen je Verwerfung](rohdaten/welten-nativ-phase2-ab-nearby.txt)

### Wohin ging das Material im Zwischenstand?

| Szene | Bauart und Ausleseschritt | Zustand | Anfang | Fest | Lose | Körper | Flug | Direkt entfernt | Verloren |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| F4 | RX `87f242df`, Lauf 1, Schritt 7.207 | Messende | 2.946.022 | 2.862.236 | 32.682 | 28.229 | 19.209 | 1.730 | 1.936 |
| F4 | nativ 1b, Schritt 6.000 | Messende | 2.946.022 | 2.858.069 | 43.972 | 37.034 | 5.165 | 1.730 | 52 |
| F4 | nativ mit Unterkante, Schritt 24.000 | Messende | 2.946.022 | 2.873.942 | 53.407 | 16.943 | 0 | 1.730 | 0 |
| Kugelfall | RX `87f242df`, Lauf 1, Schritt 7.202 | Messende | 147.584 | 67.707 | 59.521 | 42 | 1.007 | 18.938 | 369 |
| Kugelfall | nativ 1b, Schritt 3.039 | Ruhe | 147.584 | 85.286 | 40.691 | 0 | 0 | 19.241 | 2.366 |
| Kugelfall | nativ mit Unterkante, Schritt 2.083 | Ruhe | 147.584 | 76.291 | 51.070 | 0 | 0 | 19.581 | 642 |

Jede Zeile verwendet den tatsächlichen Bestand im angegebenen Schritt. Der Bestand an noch nicht erzeugtem Material war überall null. Die native Kandidatenmessung und die archivierte RX-Serie verwenden verschiedene Bauarten. Die L-Abnahme erfordert die drei neuen RX-Läufe je Szene. [Archivierte Vergleichsmatrix](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/87f242df3b681b92a60a9c81cc853740ce4aac26/docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/abnahme/matrix.json)

## N9 · Zeitspitzen in der ersten Lieferung

Über die 30 gewerteten RX-Läufe von `87f242df` enthielten 70.218 Schritte gebuchte Schuttarbeit. Normiert auf 1.000 Einheiten betrug der Median 0,801 ms, das 99-%-Quantil 3,000 ms. Jeder aktive Schritt zählt einmal. Die Einzelwerte je Szene enthalten außerdem die gesamte gemessene Schuttzeit und die Summe der Einheiten. [RX-Kontrollwerte](rohdaten/schuttpreis-rx-87f242df.json)

Die frühere Auswertung der langen Schritte übernahm nur Felder mit dem Suffix `Ms`. Die Schuttzeit stand bereits im verschachtelten Feld `workByKind.loose.ms`. Die beiden archivierten Schrittberichte ergeben folgende Zuordnung.

| Szene und Schritt | Kern ms | Rapier ms | Schutt ms | Schutteinheiten | Rest nach Rapier und Schutt ms |
|---|---:|---:|---:|---:|---:|
| Viadukt 5.019 | 78,340 | 24,130 | 53,955 | 2.980 | 0,255 |
| 600 Dachschnitte 4.883 | 55,245 | 0,655 | 53,980 | 2.977 | 0,610 |

Der Viaduktschritt enthielt 2.784 aktive lose Zellen und 3.856 Pakete. Beim Dachschnitt waren es 1.833 und 1.232. Eine weitere Aufteilung dieser beiden historischen Schuttzeiten auf Suche, Rutschen und Kollideraufbau wurde damals nicht aufgezeichnet. [Viadukt, Lauf 1](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/87f242df3b681b92a60a9c81cc853740ce4aac26/docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/abnahme/nachmessung/F4/simd-6t-1.steps.json.gz) · [Dachschnitte, Lauf 1](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/87f242df3b681b92a60a9c81cc853740ce4aac26/docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.steps.json.gz)

### Preisversuch für belegte Plätze bei der Notablage

Im isolierten nativen F4-Kontrolllauf waren 8.495.451 von 8.744.715 geprüften Plätzen bereits durch feste oder lose Zellen belegt. Der Versuchspreis berechnete für bis zu acht solche Prüfungen eine Einheit. Die Suche behielt ihre Reihenfolge. In F4 sank das höchste Paketalter von 5.665 auf 1.862 Schritte. Nach 24.000 Schritten waren jedoch noch sieben Körper als zurückgehaltene Rastergeometrie vorhanden. Im Kugelfall stieg das höchste Paketalter von 1.142 auf 1.257, trotz kürzerer Zeit bis zur Ruhe. Die Punktquellen bestanden D auch im Versuchsbau. Für den Produktstand bleibt der Preis bei einer Einheit je geprüften Notablageplatz. [Kontroll- und Preisversuch einschließlich Einheiten, Zeiten und Zellverbleib](rohdaten/n9-notablage-tarif.txt)

## N10 · Verluste in der ursprünglichen RX-Serie

| Szene und Stand | Beobachtete Verluste | Zuordnung im Schrittbericht |
|---|---:|---|
| Viadukt vor der Schuttschicht | 43 | Reste bei der Rückführung. |
| Viadukt mit Schuttschicht `87f242df` | 1.936 | Alle aus Beton. Körper 170 verlor 757 Zellen in Schritt 294, Körper 171 weitere 570 in Schritt 1.120. Weitere 609 Zellen kamen aus Flugpaketen. |
| Hallen-Kugelfall `87f242df` | 369 | Ausschließlich Hallenmauerwerk aus Körpern, Schritte 86 bis 473. |

Die drei gewerteten RX-Wiederholungen je Szene stimmen in dieser Aufteilung überein. Alle drei Hallenläufe enthalten 369 Verluste. Die Ereignisse liefern den Ort beim Ausbuchen. Die vorherige Bahn des Körpers und die Geometrie beim ersten Bodenkontakt erfordern eine gesonderte Prüfung. [Ereignisse und Summen je Wiederholung](rohdaten/verluste-rx-87f242df.json)

Der nachgespielte archivierte F4-Lauf mit sechs WASM-Workern reproduzierte die Prüfsummen in den Schritten 900 und 7.207 zweimal. Körper 43 zerbrach in Schritt 257. Seine 10.130 Zellen gingen vollständig in sechs Körper mit 8.912 Zellen und 183 Pakete mit 1.218 Zellen über. Davon starteten 89 Pakete mit 609 Zellen bereits unter y = 0. Bei allen 89 Emissionsorten war in derselben Spalte sowohl auf y = 0 als auch auf y = 1 festes Material vorhanden. Der nächste Schritt buchte diese 609 Zellen aus. [Eigene Archivwiedergabe](rohdaten/n10-archiv-f4-replay.json) · [Emission und Ereignisse](rohdaten/n10-archiv-f4-packet-loss.json)

In den Zellprotokollen des Planers hat das Fahrbahnstück 43 in Schritt 180 bereits 1.461 seiner 10.130 Zellmitten unter der Weltunterkante. Die tiefste liegt bei −0,97 m. Unter dem Graben liegen nur zwei feste Zellen übereinander. Die Stadt verwendet einen Physikteilschritt. In der Halle zeigen die zwölf Ausbuchungen der Überprüfung zusammen 369 Zellen jenseits der vorderen Plattenkante. [Zellmitten Viadukt](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5f/docs/hestia/engine-v2/recherche/2026-12-03-schutt-1-ursache/rohdaten/bodenplatte/f4c.txt) · [Plattenkante Halle](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5f/docs/hestia/engine-v2/recherche/2026-12-03-schutt-1-ursache/rohdaten/bodenplatte/kugelfall2.txt)

### Rückführung von zwei im Boden steckenden Körpern

Zwei schlafende Körper mit je 175 Sandzellen starteten vollständig überlappend mit je einer der beiden festen Steinlagen. In Schritt 176 lagen alle 350 Sandzellen als lose Zellen an 350 verschiedenen freien Orten. Die 4.608 festen Steinzellen blieben erhalten. Es gab weder direkte Eingriffe noch implizite Verluste. Jeder Weltschritt erfüllte die Zell- und Massenbilanz je Stoff und die Arbeitseinheitengrenze. [Testlauf mit beiden Körpern](rohdaten/n10-eingebettete-koerper.txt)

## N11 · Bildtakt ohne Messmodus

| Sichtbarer, fokussierter Chrome auf RX 7900 XTX | Bildabstände | Median ms | p95 ms |
|---|---:|---:|---:|
| Leere Kontrollseite | 149 | 32,70 | 33,20 |
| Geladene F1-Szene ohne ausgeführten Eingriff, ab Schritt 60 | 152 | 32,70 | 33,14 |
| Dieselbe Szene ab Schritt 600 | 152 | 32,97 | 33,31 |

Die Kontrolle verwendete dasselbe Fenster und den Produktuhrtakt von F1. Der erste Messaufbau übergab den geplanten Eingriff mit der Startnachricht. Der Produkt-Worker ignoriert dieses Feld bei ausgeschaltetem Messmodus. Die beiden F1-Werte beschreiben daher die geladene Szene ohne Eingriff. Bereits die leere Seite überschritt die Grenze von 16,7 ms. [Bildabstände, Fensterfokus und GPU](rohdaten/bildtakt/baseline-control-2026-12-03T17-18-02-462Z.json)

**N11 · FAIL auf der aktiven Windows-Anzeige.** Chrome meldete die RX 7900 XTX als Renderer. Die Prozess-ID aus Chrome DevTools und der eindeutige Fenstertitel identifizierten dasselbe Win32-Fenster. Windows ordnete es `DISPLAY17` am Microsoft Remote Display Adapter (`RdpIdd_IndirectDisplay`) zu. Bei 1.920 × 1.200 meldete Windows ausschließlich 32 Hz. Der einzige aktive Anzeigepfad bestätigte 32/1 Hz. Ein dargestelltes Bild pro Auffrischung ergibt bereits 31,25 ms. Der physische Monitor des entfernten Clients ist in dieser Sitzung nicht identifizierbar. In der Kontrollwiederholung lagen die p95-Werte bei 33,50 ms auf der leeren Seite, 33,52 und 33,05 ms in den beiden Fenstern der F1-Szene ohne ausgeführten Eingriff. Für die Abnahme von höchstens 16,7 ms ist ein mit mindestens 60 Hz ausgebender Desktop erforderlich. [Fensterzuordnung, Ausgabemodi und Bildabstände](rohdaten/bildtakt/baseline-control-2026-12-03T17-42-20-510Z.json)

### Produktbildtakt mit bestätigten Eingriffen auf dem Ausgangsstand

| Szene und Fenster | Ohne Messmodus: RAF/s | Bilder/s | p95 Bildabstand ms | Mit Messmodus: RAF/s | Bilder/s | p95 Bildabstand ms |
|---|---:|---:|---:|---:|---:|---:|
| F1, nach Freigabe | 31,42 | 31,42 | 33,08 | 31,26 | 31,26 | 33,07 |
| F1, bestätigte Ruhe ab Messfenster 600 | 30,58 | 30,58 | 33,06 | 31,10 | 31,10 | 33,17 |
| Kugelfall, während der Eingriffe | 30,86 | 30,86 | 33,18 | 30,67 | 30,67 | 33,03 |
| Kugelfall, nach allen Eingriffen, noch aktiv | 30,58 | 30,58 | 33,07 | 31,37 | 31,37 | 33,04 |

Der sichtbare Chrome führte im Ausgangsstand `3fed6c06` in jedem der acht Fenster für jeden Aufruf von `requestAnimationFrame` genau eine Bildeinreichung aus. `skipped.gpuBusy` war in allen acht Fenstern null. In F1 wurden mit und ohne Messmodus in Schritt 30 genau 612 Zellen entfernt, die erste Körperfreigabe folgte jeweils in Schritt 47. In der Halle kamen alle 120 Kugeln an. Sechs Live-Eingaben im Modus ohne Messung wurden einen Schritt später angewandt als der vorgeplante Eingang. Die entfernte Zellzahl je angewandtem Eingriff stimmte überein. Das begrenzt den Vergleich der beiden Hallenverläufe. Der Bildabstand überschritt bereits bei der leeren Kontrollseite die Vorgabe. [Alle acht Messfenster, Eingangsbestätigungen und GPU-Zähler](rohdaten/bildtakt/modusvergleich-2026-12-03T18-13-15-187Z.json)

## Zwischenstand bei der Klärung des Ausgabegeräts

### Natives Ergebnis mit endlicher Bodenmaske und exakten Körperabfragen

| Szene | Erste Bewegung | Erster Ruheschritt / Messende | Max. Schlafalter | Max. Paketalter | Verworfene Einheiten | Unter der Platte / seitlich verlorene Zellen |
|---|---:|---|---:|---:|---:|---:|
| F4 | 60 | 4.111 / 4.230 | 371 | 3.497 | 3.535.436 / 16.543.653 (21,37 %) | 0 / 0 |
| Kugelfall | 3 | offen / 24.000 | 17.488 | 1.716 | 1.180.219 / 24.196.227 (4,88 %) | 0 / 284 |

F4 verfehlte die Ruhefrist 1.800. Im Kugelfall gab es an der Frist 2.400 noch 98 wache Körper ohne gemeldete Bewegung. Ab dem Messpunkt 12.000 blieben sechs schlafende, vom Raster zurückgehaltene Körper mit insgesamt 395 Zellen. Zwischen den Messpunkten 12.000, 18.000 und 24.000 stieg ihr Schlafalter um jeweils 6.000. Die übrigen Bestände blieben erhalten. Jede Körperdiagnose ist in der Rohdatei aufgeführt. [Native Weltschritte, Bestände je Stoff und Einzelkörper](rohdaten/welten-nativ-abnahme.txt)

| Materialverbleib in Zellen | Anfang | Fest | Lose | Körper | Flug | Direkt entfernt | Nicht erzeugt | Verloren |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| F4 · bestätigte Ruhe | 2.946.022 | 2.886.767 | 57.525 | 0 | 0 | 1.730 | 0 | 0 |
| Kugelfall · Messende | 147.584 | 79.317 | 45.614 | 395 | 0 | 21.974 | 0 | 284 |

Der native Freigabebau führte 184 reguläre Tests aus. 182 bestanden. Der ursprüngliche H2-Haufen hatte vor dem Eingriff null der geforderten 400 ruhenden Zellen. Beim Haus überschritt die Eindringtiefe in Schritt 479 mit 0,269 m die zulässige Grenze. Zwölf umfangreiche Proben sind im Standardfilter als ignoriert markiert. [Vollständiger nativer Prüflauf](rohdaten/kern-weltschritt-abnahme.txt) · [Einzelbelege zur F-Geometrie und zum Budget](rohdaten/f-marker-und-budget.txt)

### Teilstand bei der Zuordnung des Bildschirms, vor der nativen Endmessung

Der native Kern von Stufe 1 ist als `605e6011` gepusht. Die folgende Tabelle beschreibt den früheren Zwischenstand. Nach der Zuordnung des Chrome-Fensters hat der Eigentümer die Fortsetzung aller übrigen Prüfungen auf diesem Gerät bestätigt. N11 zählt für diese Sitzung als FAIL.

| Prüfung | Stand | Ausgeführter Nachweis oder offener Teil |
|---|---|---|
| A · Stoffbilanz | Teilprüfung PASS | In beiden integrierten nativen Szenen hielt die Zell- und Massenbilanz je Stoff in jedem Schritt. Die vollständige Browserreihe fehlt. |
| B · Zufallsszenen | PASS nativ | 2.000 von 2.000 Flugproben ruhig, spätestens in Schritt 29. |
| C · Vollständige Ablage | PASS nativ | Alle 10.000 Zellen lagen ruhig. |
| D · Punktquelle | PASS nativ, Browser offen | 62,54 und 768,81 ms nativ. Keine Wiederfälle. |
| E · Böschung | PASS nativ | 14 Stoffe, acht Flanken je Stoff. |
| F · Harte Grenze | PASS nativ | Im kombinierten Überlastfall höchstens 5.993 von 6.000 Einheiten. |
| G · Untergrabung | PASS nativ | Kurze Säulen sanken direkt. |
| H · Körper auf Schutt | PASS nativ | Ablage von 5.000 Zellen und Wecken nach Stützentfernung. |
| I · Rückführung ohne Kreislauf | PASS nativ | Rückführung von 75 Zellen in Schritt 46. |
| J · Wiederholbarkeit | NOT RUN | Eingaben für 42 Bestandsfälle und neun Schuttproben je Spur vorbereitet. Die Kandidatenmatrix und die neu gebundenen Produkt-Replays fehlen. |
| K · Szenen auf RX | NOT RUN | Die Kandidatenreihe im sichtbaren Chrome steht aus. Im zweiten integrierten Unterkantenlauf wurde F4 ab Schritt 3.113 ruhig, der Kugelfall ab 1.745. |
| L · Materialvergleich | Teilvergleich, RX offen | Bestände aus den nativen Zwischenläufen und den beiden archivierten RX-Szenen stehen oben. |
| M · Rückführung und Verwerfungen | FAIL nativ | Im zweiten integrierten Unterkantenlauf war der älteste schlafende Körper in F4 150 und in der Halle 111 Schritte alt. Verworfene Anteile 4,25 % und 15,74 %. Die neun gezielten WASM-Proben bestanden M. |

## Gerätemessung

Der native Kern wurde in `605e6011` und der integrierte Weltschritt in `ac10a7f0` auf dem Feature-Branch veröffentlicht. Die Geräteabnahme verwendet den ausgelieferten WASM-Kern. Eingriffe, Weltparameter und Abholtakt der Änderungen bleiben an die jeweilige Aufzeichnung gebunden.

### Abbruch beim ersten F4-Prüfpunkt

Beim ersten RX-Lauf mit `ac10a7f0` lieferte F4 899 Schrittberichte. Bei der Prüfsumme für Schritt 900 brach der WASM-Kern mit `unreachable` ab. Zu diesem Zeitpunkt enthielt eine laufende Rückführung bereits vorgemerkte Körper. Ihre Rapier-Kennungen bestehen aus Index und Generation. Der Hashschreiber versuchte, diese Zahlenpaare als Schlüssel eines JSON-Objekts zu schreiben. Der korrigierte Hashschreiber verarbeitet sie als sortierte Folge aus Kennung und Rang der Vormerkung. Die Zuordnung bleibt Bestandteil der Prüfsumme. [Ursprünglicher Abbruch und Anzahl erfasster Schritte](rohdaten/rx-ac10a7f0/F4/simd-6t-1.partial.json) · [Schrittberichte des abgebrochenen Laufs](rohdaten/rx-ac10a7f0/F4/simd-6t-1.partial.steps.json.gz)

Im sichtbaren Chrome speicherte `775f596b` den F4-Prüfpunkt 900 mit Hash `57a666b82f72d64e` und lieferte 7.204 Schritte. Der erste bewegte Körper erschien in Schritt 60. Bei Messende flogen noch 5.696 Zellen in 1.076 Paketen. Unterboden- und Seitenverluste betrugen jeweils null. Der ursprüngliche Bildnachweis verlangte zwei Canvas-Ebenen, die aktuelle F4-Ansicht zeichnet die Szene auf einer. Die Aufnahme der Endmessung verwendet genau die im Produkt vorhandenen Ebenen. [F4-Gegenlauf](rohdaten/f4-capture/F4/simd-6t-1.json) · [Isolierter Nachweis des Hashfehlers](rohdaten/f4-capture-pruefsumme.txt)

### Rückführung der sechs verbliebenen Hallenkörper

Der Vergleich mit gleicher nativer Szene fand sechs Körper mit 395 Zellen, die sich gegenseitig als Stützen blockierten. Eine bedingungslose gemeinsame Rückführung räumte die Halle bis Schritt 2.314. In F4 stieg dadurch der Anteil verworfener Arbeit von 21,37 auf 41,35 %. Die übernommene Regel in `027280e6` lässt den gemeinsamen Versuch zu, sobald der Schutt ruht und sämtliche tragenden Kontakte von schlafenden Mitgliedern der aktuellen Rückführungsgruppe stammen. Eine für einen anderen Körper zurückbehaltene Stütze zählt beim nächsten Versuch als extern. Raster- und Kontaktprüfung laufen vor der Übernahme weiter. Im nativen Variantenvergleich räumte die Regel alle 395 Zellen, F4 behielt seinen vorherigen Verlauf. [Vergleich aller drei Varianten einschließlich Materialverbleib](rohdaten/n6-interne-stuetzen.txt)

### Native Endprüfung der Hallenrückführung und des Hauses

Der native Freigabebau von `027280e6` bestätigte die Ruhephasen des Variantenvergleichs. In F4 begann die durchgehend bestätigte Ruhe in Schritt 4.111, im Kugelfall in Schritt 7.091. Beide Fristen wurden verfehlt. Im Kugelfall waren bei Ruhe alle 147.584 Anfangszellen zugeordnet. 79.546 waren fest, 45.780 lose, 21.974 direkt entfernt und 284 seitlich aus der Welt gefallen. In F4 lagen alle 57.525 Schuttzellen bei Ruhe auf dem Gelände. Der älteste schlafende Körper erreichte in F4 371 Schritte, im Kugelfall 264. Die höchsten Paketalter betrugen 3.497 und 1.716 Schritte. [Weltschritte, Verwerfungsgründe und Bestände je Stoff](rohdaten/welten-endstand.txt)

Die native Hausprüfung bestand im Endstand zweimal. Im separat protokollierten Lauf begann die dauerhafte Ruhe bereits im ersten Ruhefenster in Schritt 462 und hielt bis 3.600. Es entstanden 96 Körper, die letzte Lageänderung lag in Schritt 402. Die reguläre native Suite ergab 184 bestandene Tests und einen Fehler im unveränderten H2-Eingang. Zwölf umfangreiche Proben tragen im Standardlauf die Markierung `ignored`. [Native Suite](rohdaten/kern-endstand.txt) · [Hausprüfung mit Bewegungs- und Weckzählern](rohdaten/haus-endstand.txt)

### D · Punktquelle im sichtbaren Chrome

| Zellen | Ruhe nach letzter Quelllandung | Schuttzeit / Grenze | Ablagen je Zelle | Rutschsprünge je Zelle | Wiederfälle je Zelle | Einheiten je Zelle | Max. Paketalter |
|---|---:|---:|---:|---:|---:|---:|---:|
| 10.000 | 0 Schritte | 95,20 / 200 ms | 1 | 9,067 | 0 | 8,716 | 1 |
| 80.000 | 255 Schritte | 965,76 / 1.600 ms | 1 | 17,570 | 0 | 22,343 | 283 |

**D · PASS.** Sechs Threads, SIMD, WASM-SHA `eb4952b1cf28babeffb927b93371530871b1905a8af555f0d28eee141a6aa2e0`. Beide Größen blieben in jedem Schritt innerhalb von 6.000 Einheiten. Im Messzeitfenster betrug die höchste beobachtete Fremdlast 11,07 %. Vor Messbeginn erfasste der Host kurz 22,80 %. [Einzelwerte und Zellzähler](rohdaten/d-browser/schutt-d.json) · [Zeitfenster](rohdaten/d-browser/schutt-d-simd-6t.json) · [Fremdlast](rohdaten/d-browser/host.jsonl)

Der Endbau `027280e6` brauchte im sichtbaren Chrome 99,27 ms für 10.000 Zellen und 990,63 ms für 80.000 Zellen. Die Schrittabstände seit der letzten Quelllandung blieben bei 0 und 255. Jede Zelle wurde einmal abgelegt, keine fiel erneut. **D · PASS.** Die Fremdlast im ersten überlappenden Host-Zeitfenster betrug **20,07 %**. [Endmessung mit Einheiten und Zählern je Zelle](rohdaten/d-browser-final/schutt-d.json) · [Zeitfenster und WASM-Bindung](rohdaten/d-browser-final/schutt-d-simd-6t.json) · [Fremdlast](rohdaten/d-browser-final/host.jsonl)

### Trennschnitt und unveränderte Eingabefolge

Der in Schritt 112 angebotene Trennschnitt traf die anfangs belegte Zelle `[132,38,16]`. Der Kern übernahm ihn in Schritt 120. Der Kontrolllauf mit genau diesem Eingabepräfix gab 3.584 Zellen in Schritt 178 frei. Unter allen 600 Schnitten trat dieselbe erste Freigabe in sämtlichen drei Wiederholungen in Schritt 219 ein. Das ergibt **99 Schritte bei einer Grenze von 120**. [Kontrolllauf und alle drei Wiederholungen](rohdaten/trennschnitt-auswertung.json)

Im ersten Versuch für F6, Wiederholung 3, kamen zusätzlich zum festen Versuchsplan weitere Eingriffe über die offene Spielansicht an. Das Endreplay enthielt 96 Eingriffe. Im Ersatzlauf wurden die drei vorgesehenen Eingriffe wiedergegeben. Der Messaufbau protokollierte weitere Live-Eingaben getrennt. Alle drei gewerteten F6-Wiederholungen hatten am festen Prüfpunkt dieselbe Prüfsumme `873fa0903335c8b9` und erreichten ab Schritt 443 Ruhe. [Ausgeschlossener Lauf mit 96 Eingriffen](rohdaten/rx-zusatzbefehle/F6/simd-6t-3.json) · [Gewertete Wiederholung mit Eingabeprotokoll](rohdaten/rx/F6/simd-6t-3.json) · [Hostlast der Wiederholung](rohdaten/rx/nachmessung/host.jsonl)
