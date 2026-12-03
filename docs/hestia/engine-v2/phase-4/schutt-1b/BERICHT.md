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
