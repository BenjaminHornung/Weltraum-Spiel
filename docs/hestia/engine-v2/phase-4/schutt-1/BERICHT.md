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

## Einbau in den Weltschritt

Der native Kernstand ist `16fdd1f5`. Der Weltschritt bietet dem Schutt zuerst ein Sechstel der verfügbaren Einheiten an. Nach Eingriffen, Freigaben und Körperarbeit erhält er weitere freie Einheiten. Ein neu eingesetzter Körper wird nach der nächsten Aktualisierung von Rapiers räumlichem Index für Ablageziele sichtbar. Solange diese Aktualisierung aussteht, wartet die zweite Schuttportion.

Die Flugbahn prüft feste und lose Voxel sowie den Boden. Bei der Ablage und beim Rutschen hält Rapiers vorhandene Formabfrage den Platz eines Körpers frei. Für den Kontakt von Körpern mit ruhendem Schutt aktualisiert der Kern nur geänderte 4 × 4 × 4 große Ausschnitte. Änderungen erscheinen über dieselben Belegungs- und Stoffdaten wie reguläres Gelände. Die Anzeige liest Flugpakete in jedem Schritt an der Kernposition und beendet ihre Darstellung mit dem Ende des Pakets.

| Weltschrittprüfung | Ergebnis |
|---|---|
| Materialkonten | PASS in den gezielten nativen Tests. Eine Kugel entfernte feste und lose Zellen. Getrennte Unterbodenverluste aus Körper und Flugpaket, ein ruhendes Haufenkonto und der Übergang vom noch nicht erzeugten Material in einen Körper schlossen je Stoff in Zellen und Kilogramm. |
| I · Freigabe und Rückführung | PASS. Derselbe zweistoffige Körper mit 75 Zellen wurde einmal freigegeben und in Schritt 46 einmal zurückgeführt. Über loser Unterlage lagen in Schritt 166 alle 271 Zellen als ruhender Schutt vor (196 ursprüngliche und 75 zurückgeführte). Über fester Unterlage wurden die 75 Körperzellen wieder fest. In beiden Läufen blieb die Bilanz in jedem Schritt geschlossen. |
| Große Rückführung | PASS. 20.736 Zellen wurden in sechs Arbeitsabschnitten vorbereitet. Die teuerste Portion kostete 4.801 von 6.000 Einheiten. Bei der Übergabe gingen sämtliche Zellen in den Paketbestand über. |
| F · Gleichzeitige Eingriffe und Überlast | PASS. 20 Radius-16-Kugeln und der Überlasttransfer von 100.000 festen Zellen waren in Schritt 69 abgearbeitet. Beide Arbeiten überlappten sich. Spitze 5.993 von 6.000 Einheiten bei geschlossener Bilanz je Stoff. |
| G · Untergraben | PASS. Ein Kugelschnitt nahm die feste Stütze weg. Die außerhalb der Kugel liegende Schuttzelle fiel, wurde erneut abgelegt und ruhte in Schritt 14. |
| H · Körper auf Schutt | PASS in zwei nativen Läufen. Nach Schritt 21 lagen alle 5.000 Zellen um und auf dem 2.000-Zellen-Körper. Höchstgeschwindigkeit 0,961279 m/s, Spitze 5.991 Einheiten. Im Gegenversuch entfernte die Kugel genau 400 lose Stützzellen. Der Körper wachte in Schritt 2 auf und sank von 0,1233 auf 0,0728 m. |

[Rückführung](rohdaten/rueckfuehrung-weltschritt.txt) · [Materialkonten und Aufprall](rohdaten/bestand/materialbilanz-native.txt) · [Eingriffe und Untergraben](rohdaten/eingriff-weltschritt.txt) · [Körperkontakt](rohdaten/cargo-H-kollision-final.log) · [WASM-Anzeigeprüfung](rohdaten/wasm-anzeige-smoke.txt)

### Drei eingeschlossene Zellen im Hausfall

Im ersten integrierten Scalar-Lauf blieb der Hausfall bis Schritt 14.400 ohne Ruhefenster. Seit Schritt 889 änderte sich am Gelände nichts mehr. Drei sichtbare Pakete mit je einer Zelle waren weiterhin vorhanden und kosteten zusammen sechs Einheiten je Schritt. Der Bestand schloss mit 78.740 festen, 4.505 losen, drei paketierten und 1.728 direkt entfernten Zellen. Die SIMD-Bahn erreichte bereits in Schritt 612 Ruhe.

Eine instrumentierte Wiederholung protokollierte die Rohbelegung vor und nach der Rückführung in Schritt 372. Körper 3 hinterließ einen Ablagerest bei `[106,23,48]`, Körper 66 zwei bei `[70,34,60]` und `[77,34,83]`. Vor der Rückführung waren die drei Zielzellen und alle 18 direkten Nachbarn frei. Derselbe Vorgang trug in alle 21 Zellen festen Stoff 5 ein und reihte die drei überschüssigen Zellen erst danach zur Ablage ein. Damit hatte er sämtliche Wege selbst verschlossen. [Scalar bis Schritt 14.400](rohdaten/haus-ruhe-scalar.json) · [SIMD](rohdaten/haus-ruhe-simd.json) · [Belegung beim Commit](rohdaten/haus-ruhe-rohbytes.json)

Der Kern reserviert den nächsten erreichbaren freien Platz jetzt vor der gemeinsamen Veröffentlichung, wenn die Rückführung die Saat oder einen ihrer Ausgänge besetzt. Festes Gelände sperrt die Suche. Für denselben Vorgang vorgemerkte feste Zellen können vor der Veröffentlichung passiert werden und scheiden als Ablageziel aus. Die gestaffelte Suche und die Prüfung der Reservierungen zählen zum Budget.

Im erneuten WASM-Lauf erreichte das Scalar-Haus ab Schritt 703 vollständige Ruhe. In Schritt 3.600 waren 78.768 Zellen fest, 4.480 lose, keine in Körpern oder Paketen. SIMD erreichte Ruhe in Schritt 547 mit 80.526 festen und 2.722 losen Zellen. In beiden Fällen wurden 1.728 Zellen direkt entfernt, implizite Verluste blieben null. [Scalar nach Korrektur](rohdaten/haus-nach-vorplanung-scalar.json) · [SIMD nach Korrektur](rohdaten/haus-nach-vorplanung-simd.json)

**FAIL in der bisherigen nativen Hausprüfung.** Vom ersten 30-Schritt-Ruhefenster bis zur endgültigen Ruhe vergingen 155 Schritte bei einer Grenze von 120. Ab Schritt 512 standen die Körper zunächst still. In Schritt 565 kehrten weitere 33 Körper mit 1.586 Schuttzellen zurück. Dabei wachten 44 Körper wieder auf. Ab Schritt 640 waren sämtliche Pakete abgelegt. Nach der letzten Rückführungsvorbereitung blieb das Haus ab Schritt 667 für 2.934 Schritte stabil. [Zeitverlauf und ursprüngliche Grenze](rohdaten/haus-ruhe-nativ.txt)

Der vollständige native Release-Testlauf meldete 135 bestandene Bibliothekstests, die eine verfehlte Hausfrist und zehn standardmäßig ausgeblendete Messproben. Die drei Integrationstests zu laufendem Schaden bestanden. Alle vier WASM-Bauarten wurden zweimal gebaut, jeweils mit identischem SHA-256. Der Produktbuild und die Paketdarstellung für beide seriellen WASM-Arten bestanden. [Nativer Gesamtlauf](rohdaten/weltschritt-final.txt) · [WASM-Bau](rohdaten/wasm-bau-final.txt) · [Anzeige Scalar](rohdaten/anzeige-nach-vorplanung-scalar.txt) · [Anzeige SIMD](rohdaten/anzeige-nach-vorplanung-simd.txt)
