# Schuttschicht, Stufe 1

Ausgangsstand ist `c7a08a1c`. Der Auftrag legt drei Abschnitte fest. Zuerst werden die Schuttregeln im nativen Kern geprüft, danach folgen die Kopplung an den Weltschritt und die Messungen im sichtbaren Chrome auf der RX 7900 XTX.

## Reihenfolge bei der Ablage

Die native Gegenprobe legte 625 Pakete mit je 64 Zellen auf einen ebenen Boden mit 512 × 512 Plätzen. Bei weltweit tiefstem Platz zuerst belegten die 40.000 Zellen eine einzige Schicht von 0,125 m. Ihre Oberfläche hatte an allen acht Flanken 0° Neigung. Selbst mit der Höhe bis zum ersten unbedeckten Boden ergaben sich nur 0,5064° bis 0,5070°. Zum Vergleich wurden für geschütteten Quarzsand 34,8° gemessen. [Rust-Gegenprobe](rohdaten/ablage.rs) · [Ausgabe](rohdaten/ablage.txt) · [Schüttversuch, Tabelle 3](https://www.mdpi.com/1996-1944/10/6/635)

Der Auftraggeber bestätigte daraufhin als Reihenfolge den kürzesten erreichbaren Suchabstand ab der letzten freien Zelle, bei Gleichstand die tiefste Lage und danach die Koordinate. Die Prüfung aller acht Flanken mit der ursprünglichen Winkeltoleranz gilt weiter. [Stoffwinkel und Quellen](rohdaten/stoffwinkel.md)

## Rutschen und Körperkontakt

Bei der ersten Böschungsprobe blieb eine Treppe mit 45° stehen. Bei einem Höhenunterschied von einer Zelle liegt der nächste freie Platz **über** der Nachbarspalte auf Höhe der bewegten Zelle. Jeder unmittelbare Nachbarsprung hätte dort null Höhenverlust. Der Auftraggeber erlaubte deshalb einen geprüften Weg über zwei Nachbarspalten mit mindestens einer ganzen Zelle Gesamtabstieg. Die ursprünglichen stoffabhängigen Winkeltoleranzen bleiben bestehen.

Der erste Rapier-Versuch mit einem 2.000-Zellen-Körper zeigt, warum die Ablage das Körpervolumen berücksichtigen muss. 1.576 Ablagen im Körpervolumen beschleunigten ihn auf 17,813637 m/s. Die nächste Variante sperrte solche Ziele, ließ Schutt oberhalb des Körpers jedoch wieder fallen. Nach 600 Schritten waren noch 3.204 Zellen in Paketen. Im dritten Versuch zählte der belegte Raum als körperliche Unterlage für ruhenden Schutt. Von 5.000 Zellen lagen bei Ruhe in Schritt 462 insgesamt 1.280 oberhalb und 3.720 daneben. Der Körper erreichte höchstens 0,000003 m/s. Als 1.600 lose Stützzellen entfernt wurden, wachte der Körper im ersten Physikschritt auf und fiel 0,500001 m. Diese Werte wurden mit der nativen Koppelprobe gemessen. [Erste Kopplung](rohdaten/koerper/rapier-direkte-kopplung.txt) · [Ablagesperre](rohdaten/koerper/rapier-ablagesperre.txt) · [Geometrische Unterlage](rohdaten/koerper/rapier-koerperauflage.txt)

## Drei Zeitspitzen des Ausgangsstands

| Szene und Schritt | Eigene Zeit, Lauf 1 | Lauf 2 | Lauf 3 |
|---|---:|---:|---:|
| F2, 270 | 8,275 ms | 2,440 ms | 2,865 ms |
| Kugelfall, 1 | 8,110 ms | 6,400 ms | 6,235 ms |
| 20 Kugeln, 4 | 8,840 ms | 4,030 ms | 4,530 ms |

Alle drei Überschreitungen fielen in Lauf 1. In den neun untersuchten Läufen gab es 9.900 Schritte. Bei den 20 Kugeln kosteten 905 Einheiten Kollideraufbau am selben Schritt 5,295 / 1,035 / 1,205 ms. Die Bedingung für eine zusätzliche Messung von Vorbereitung und Einhängen trat nicht ein. Der Auslöser des einmalig erhöhten Werts bleibt offen. [Zeitanteile, Daten und Auswertung](rohdaten/zeitspitzen/README.md)

## Voxel-Kontakte im Hallen-Replay

Zwei native Wiederholungen mit je 1.320 Schritten ergaben bei dynamischen Körpern je 535 Voxel-Paaraufrufe und 237 Aufrufe der teureren Quader-Kontaktberechnung. 72 Aufrufe betrafen Paare, deren Gitter bei einer Toleranz von 0,0001 in Rotation und Zellversatz übereinstimmten. Bei Nulltoleranz waren es null. Alle 72 hatten auf dem gerundeten Raster keine gemeinsame belegte Zelle.

| Ergebnis für die 72 Aufrufe | Anzahl je Lauf |
|---|---:|
| Kontaktpunkt mit Abstand ≤ 0 | 58 |
| Ausschließlich prädiktive Kontaktpunkte | 7 |
| Kein Kontaktpunkt | 7 |

Ein Filter auf leere Bitmaskenschnittmenge würde 65 Kontaktberechnungen mit Ergebnis verwerfen. Bei den übrigen sieben Paaren hatte Parry die teure Quaderabfrage bereits vermieden. Damit entfällt der vorgeschlagene Filterversuch für diesen Replay. Mit und ohne Zählung blieben Zustandsprüfsumme `e77533bbc423aec2` und Ablaufprüfsumme `7121d1c775a987ca` identisch. [Messstellen, Wiederholungen und Rohdaten](rohdaten/kontakt/README.md)

## Wohin ging das Material

Endbestand der vorhandenen SIMD6-Läufe in Zellen. Alle drei Wiederholungen jeder Szene haben dieselben Endbestände. Die 25.023 Schrittbilanzen des Ausgangsstands schließen auch in Kilogramm. Er führte kein eigenes Schuttkonto. Bei allen zehn Endständen waren keine Zellen mehr zur Erzeugung vorgemerkt. [Drei Läufe je Szene, Massen, Verlustgründe und Prüfsummen](rohdaten/bestand/ausgangsbilanz.json)

| Szene | Schritt | Anfang | Fest | Körper | Partikel | Direkt entfernt | Implizit verloren |
|---|---:|---:|---:|---:|---:|---:|---:|
| F1 | 600 | 2.946.022 | 2.944.742 | 596 | 72 | 612 | 0 |
| F2 | 900 | 2.946.022 | 2.944.816 | 147 | 169 | 890 | 0 |
| F3 | 900 | 2.946.022 | 2.945.183 | 0 | 63 | 776 | 0 |
| F4 | 901 | 2.946.022 | 2.874.022 | 30.651 | 39.576 | 1.730 | 43 |
| F5 | 900 | 2.946.022 | 2.935.590 | 4.992 | 199 | 5.241 | 0 |
| F6 | 900 | 2.946.022 | 2.943.622 | 966 | 215 | 1.219 | 0 |
| Kugelfall | 1.800 | 147.584 | 76.363 | 6.760 | 39.669 | 23.855 | 937 |
| 20 Kugeln | 600 | 147.584 | 121.592 | 959 | 866 | 24.151 | 16 |
| 600 Dachschnitte | 600 | 147.584 | 45.777 | 72.190 | 8.561 | 21.056 | 0 |
| Hallendachsprengung | 240 | 147.584 | 46.056 | 100.351 | 25 | 1.152 | 0 |

In F4 gingen 43 Zellen bei der Rückführung verloren. Im Kugelfall waren es 28 bei der Rückführung und 909 unter der Bodenplatte. Bei den 20 Kugeln lagen alle 16 Verluste unter der Bodenplatte.

## Native Kernprüfung

Der Flug verwendet 20 Festkomma-Nachkommabits pro Zellkoordinate. Eine bezahlte Portion prüft bis zu acht überquerte Voxel. Weitere Portionen können dieselbe Flugstrecke noch im selben Schritt abschließen. Beim Wiederaufnehmen einer Strecke wird auch die aktuelle Zelle erneut geprüft. Aus demselben Aufschlagspunkt gestartete Ablagesuchen teilen ihren Suchstand. Ablage und Rutschen verwenden ausschließlich deterministische Kosten. Für die Zwischenwinkel wird die zulässige Höhendifferenz auf einer Kante ganzzahlig gerundet. Die Richtung der Rundung ergibt sich aus den räumlichen Koordinaten der beiden Endpunkte und dem Bruchteil der Sollsteigung.

| Prüfung | Nativer Befund vor dem Einbau |
|---|---|
| A · Bilanz | In der Punktquelle blieb die Summe aus losem und paketiertem Material in jedem Schritt erhalten. Der Weltnachweis je Stoff folgt im gekoppelten Lauf. |
| B · Zufallsszenen | PASS. Alle 2.000 Szenen mit echtem Paketflug, gemischten Stoffen, Mulden und Wänden erreichten Ruhe. Maximum 50 Schritte bei 128 Einheiten. Die ergänzende Bodenprobe ohne Flug brauchte höchstens 8 Schritte bei 64 Einheiten. |
| C · 10.000 Zellen | PASS. Die echte Punktquelle erreichte in Schritt 568 Ruhe. Alle 10.000 Zellen lagen als Schutt vor, bei null Paketen und null aktiven Zellen. |
| D · Geschwindigkeit | FAIL nativ. Nach 300 Schritten seit der letzten Quelllandung waren noch 2.137 von 10.000 Zellen in Paketen. Ruhe erst nach 499 Schritten und 511,742 ms. Beim 80.000er-Fall verblieben nach 1.200 Schritten 56.590 Zellen in Paketen. Die gemessenen 1.363,945 ms reichen bis zu dieser Frist. Die vielen wieder fallenden Einzelzellen und konkurrierenden Ablagesuchen verbrauchten wiederholt das volle Budget. |
| E · Böschung | PASS. Alle 14 Stoffe mit je 40.000 Zellen und acht Flanken lagen in Toleranz. Größte Sollabweichung 4,74° bei Holz, größter Unterschied Achse zu Diagonale 3,81° bei lightStone. |
| F · Überlast | Die reine Schuttprobe verteilte 100.000 Zellen zweier Stoffe unter einer Teilgrenze von 3.000 Einheiten. Die Kombination mit den 20 Eingriffen erfordert den Weltschritt. |
| G · Untergraben | PASS in der Grubenprobe. Zwei verschiedenartige Zellen wurden zu Paketen und landeten wieder. Ruhe in Schritt 14, Stoffbilanz in jedem Schritt. |
| H · Körper | PASS in der nativen Rapier-Koppelprobe. Der Körper blieb beim Ablagern unter 1 m/s und fiel nach dem Entfernen der Unterlage. |
| I · Rückführung | Die native Rasterprüfung gab über losem Schutt beide geprüften Zellen in die Schuttschicht, über fester Unterlage beide zurück ins feste Gelände. Der vollständige Freigabe- und Rückführungszyklus ist im Weltschritt zu prüfen. |

[Flug, Durchquerung einer dünnen Wand, C/D/G und Schrittkosten](rohdaten/flugpakete-native-cursorfix.txt) · [Native Kernfälle](rohdaten/kern-nativ-freigabe.txt) · [14 Haufen mit allen acht Höhenprofilen](rohdaten/cargo-E-bodenprofile-final.log) · [Frühere Winkelfehler](rohdaten/native-E-bodenprofile-quantisiert.log)
