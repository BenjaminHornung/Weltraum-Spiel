# Schuttschicht, Stufe 1

**D und K verfehlt.** Die Stoffbilanz und die Wiederholbarkeit bestanden in der vollständigen gemessenen Matrix. Der 10.000-Zellen-Fall brauchte 499 Schritte seit der letzten Quelllandung und 808,160 ms Schuttrechenzeit. In der sichtbaren RX-Serie verfehlten alle 30 gewerteten Läufe den Bildabstand im 95. Perzentil. Für Viadukt und Kugelfall fehlte weiterhin ein Ruhebild. [Abnahme A–L](#abnahme-al) · [Maschinenlesbare Matrix](rohdaten/abnahme/matrix.json)

Ausgangsstand ist `c7a08a1c`. Der Auftrag legt drei Abschnitte fest. Zuerst werden die Schuttregeln im nativen Kern geprüft, danach folgen die Kopplung an den Weltschritt und die Messungen im sichtbaren Chrome auf der RX 7900 XTX.

## Zwischenstand der Originalabnahme

Für den Weltschrittstand `2e367408` lagen bei diesem Zwischenstand 13 von 30 auswertbaren RX-Läufen über alle zehn Szenen vor. **D und K waren bereits verfehlt.** Jeder der 13 Läufe hatte einen Bildabstand im 95. Perzentil über 16,7 ms. Im Viadukt, im Kugelfall und unter 600 Dachschnitten fehlte nach 7.200 Schritten das Ruhefenster. In der Gesamtserie fehlten noch 17 Wiederholungen. Für J lag zunächst die erste serielle Scalar-Ausführung der neun Zusatzproben vor. Die vollständige Wiederholungsmatrix war noch offen. [Erste RX-Serie](rohdaten/abnahme/rx) · [Nachmessung](rohdaten/abnahme/nachmessung) · [D-Auswertung](rohdaten/abnahme/d/schutt-d.json) · [J-Zusatzproben](rohdaten/abnahme/replays-node)

Im nächsten Zwischenstand lagen 23 von 30 RX-Läufen mit 56.369 ausgewerteten Schritten vor. Alle 23 bestanden die Stoffbilanz. In 17 Läufen meldete der ursprüngliche Prüfcode Ruhe. Die spätere Rohprüfung fand bei zwei dieser 17 Läufe noch laufende Rückführung. Die jeweils zweite Wiederholung von Viadukt, Kugelfall und 600 Dachschnitten bestätigte das verfehlte Ruhefenster. In Node stimmten die beiden seriellen Scalar-Ausführungen für alle neun Zusatzproben überein. [Fortgesetzte RX-Serie](rohdaten/abnahme/nachmessung-rest) · [Node-Konsole](rohdaten/abnahme/replays-node/konsole.txt)

Die Rohdaten dieser Originalabnahme gehören zum Produktpfad der Schuttschicht. Die separate Produktvorschau trägt keine Messwerte zu A–L bei. Überlappende CPU-Fremdlast wird je Originallauf ausgewiesen. Zwei eigene produktfremde GPU-Zeitfenster lassen sich der zweiten und dritten Dachschnittmessung zeitlich zuordnen. Weitere Benutzeraktivität ist zeitlich nicht belegt. [GPU-Zeitfenster](rohdaten/abnahme/begleitlast.json)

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

## D · Punktquelle im sichtbaren Chrome

Gemessen mit SIMD und sechs Threads aus `2e367408`. Die Zeit umfasst Eingabe und Fortschreiben der Schuttschicht. Die Zustandsprüfung folgt nach dem Zeitstempel. Die letzte Landung eines ursprünglich aus 5 m ausgegebenen Pakets und die letzte Landung einer erneut gefallenen Einzelzelle wurden am tatsächlichen Treffer getrennt gezählt.

| Zellen | Letzte Quelllandung | Fristschritt | Lose / noch in Paketen an der Frist | Schuttzeit bis zur Frist | Letzte Beobachtung | Schuttzeit bis dahin | Ergebnis |
|---:|---:|---:|---:|---:|---|---:|---|
| 10.000 | 69 | 369 | 7.863 / 2.137 | 558,760 ms | Ruhe in Schritt 568, alle 10.000 lose | 808,160 ms | FAIL bei 300 Schritten und 200 ms |
| 80.000 | 76 | 1.276 | 23.410 / 56.590 | 2.057,440 ms | In Schritt 2.600 noch 45.664 Zellen in 13.607 Paketen, 8.918 aktive Schuttzellen | 4.387,185 ms | FAIL bei 1.200 Schritten und 1.600 ms |

Die Spitze betrug in beiden Läufen 6.000 Einheiten. Bei 10.000 Zellen fiel die letzte erneut gelöste Einzelzelle im Ruheschritt 568. Bei 80.000 Zellen gab es noch im letzten beobachteten Schritt eine Landung. [Zusammenfassung](rohdaten/abnahme/d/schutt-d.json) · [Jeder Schritt](rohdaten/abnahme/d/schutt-d-simd-6t.json)

## Abnahme A–L

| Prüfung | Urteil | Messbeleg |
|---|---|---|
| A · Stoffbilanz | PASS | 81.212 gewertete RX-Schritte, 981 Schritte aus den drei frühen Hallendach-Endauslesen und 29.445 Schritte aus Präfix- und Langdiagnosen schlossen je Stoff in Zellen und Masse. Die 410 Produkt-Worker-Wiedergaben prüften zusätzlich 262.200 Weltschritte. In den Welt-Zusatzproben F bis I schlossen weitere 5.500 ausgegebene Weltschritte. [Gesamtmatrix](rohdaten/abnahme/matrix.json) · [Wiedergaben](#tatsächliche-produkt-wiedergaben) |
| B · Zufallsszenen | PASS | 2.000 von 2.000 nativen Szenen erreichten Ruhe, spätestens nach 50 Schritten. [Kernfälle](rohdaten/kern-nativ-freigabe.txt) |
| C · 10.000 Zellen | PASS | Sichtbarer SIMD6-Lauf in Schritt 568 mit 10.000 losen Zellen, null Paketen und null aktiven Schuttzellen. [Browserdaten](rohdaten/abnahme/d/schutt-d.json) |
| D · Geschwindigkeit | FAIL | 10.000 Zellen erreichten erst 499 Schritte nach der letzten Quelllandung Ruhe. Die Schuttrechnung kostete 808,160 ms. Für 80.000 Zellen waren an der Frist noch 56.590 Zellen in Paketen. Die Schuttrechnung kostete bis dahin 2.057,440 ms. [Browserdaten](rohdaten/abnahme/d/schutt-d-simd-6t.json) |
| E · Böschungen | PASS | 14 Stoffe mit je 40.000 Zellen und acht Flanken. Größte Sollabweichung 4,74° und größte Achse-Diagonale-Abweichung 3,81°. [Höhenprofile](rohdaten/cargo-E-bodenprofile-final.log) |
| F · Harte Arbeitsgrenze | PASS | 20 gleichzeitige Radius-16-Kugeln überlappten mit dem Transfer von 100.000 Zellen. Abgearbeitet in Schritt 69 mit maximal 5.993 von 6.000 Einheiten. [Weltschrittprüfung](rohdaten/eingriff-weltschritt.txt) |
| G · Untergraben | PASS | Nach Entfernung der festen Stütze fiel die lose Zelle außerhalb der Kugel und lag ab Schritt 14 wieder ruhig. Die Stoffbilanz schloss. [Weltschrittprüfung](rohdaten/eingriff-weltschritt.txt) |
| H · Körper auf Schutt | PASS | 5.000 Zellen auf und neben einem ruhenden 2.000-Zellen-Körper. Höchstgeschwindigkeit 0,961279 m/s. Nach Entfernung von 400 losen Stützzellen wachte der Körper in Schritt 2 auf und sank um 0,0505 m. [Weltschrittprüfung](rohdaten/cargo-H-kollision-final.log) |
| I · Freigabe und Rückführung | PASS | Je eine Freigabe und Rückführung der 75 Körperzellen. Über Schutt lagen alle 271 Zellen ab Schritt 166 lose, über fester Unterlage wurden die 75 Körperzellen wieder fest. [Weltschrittprüfung](rohdaten/rueckfuehrung-weltschritt.txt) |
| J · Wiederholung und Aufzeichnungen | PASS | 420 Vergleiche aus 42 Fällen je Spur, 410 identische Wiedergaben und zehn wiederholte Kugellastfälle. Alle neun Zusatzproben je Spur stimmten ebenfalls nach Entfernen der Zeitwerte in beiden Ausführungen überein. Kein Unterschied innerhalb der jeweiligen SIMD-Art. [J-Abgleich](rohdaten/abnahme/replays/abgleich.json) |
| K · Sichtbare RX-Serie | FAIL | Bei 30 von 30 gewerteten Läufen lag Bildabstand p95 über 16,7 ms. Bei acht Läufen war mindestens ein Kernschritt länger als 16,7 ms. Einschließlich der Hallendach-Korrekturläufe ist Ruhe in 21 von 30 Läufen belegt. Neun Läufe verfehlten das Ruhefenster. [Einzelwerte](#einzelwerte-aller-erfassten-wiederholungen) · [Bildbefund](rohdaten/abnahme/rx/bildsichtung.json) |
| L · Materialverbleib | PASS | Vergleich und tatsächlich gemessener Endstand liegen für alle 30 gewerteten Läufe vor. Neun Endstände liegen vor der Ruhe. Die drei frühen Hallendach-Endstände sind zusätzlich ausgewiesen. [Vergleich und Endbestände](#l--vergleich-und-endbestände-der-originalserie) · [Ausgangsbestand](rohdaten/bestand/ausgangsbilanz.json) |

### Prüfumfang der Stoffbilanz

Die vollständigen Weltprüfungen lesen pro Schritt 15 Stoffzeilen mit Zellzahl und Kilogramm für alle acht Konten. Das gilt auch für die Welt-Zusatzproben F, G, H1, H2 und I. Bei den isolierten Punktquellen mit 10.000 und 80.000 Zellen prüft der Kern stattdessen in jedem Schritt die ausgegebene Steinmenge gegen lose Zellen und Flugbestand. [Welt-Audit](../../../../../apps/weltraum-browser/tests/engine-v2/schutt-audit.mjs) · [Prüfprogramme](../../../../../engine/hestia-core/src/rubble_probe.rs)

B bilanziert in allen 2.000 isolierten Zufallsszenen je Schritt und Stoff die losen und fliegenden Zellen sowie deren aus der Stoffdichte berechnete Masse. E prüft bei jedem der 14 Ein-Stoff-Haufen die Zahl der abgelegten und noch wartenden Zellen fortlaufend, danach acht Flanken und den Endhash. B und E liefern ihre eigenen Prüfergebnisse und Hashes. Ein `null` im Feld für das vollständige Weltschritt-Audit kennzeichnet dort das andere Prüfformat. [Zufallsszenen](../../../../../engine/hestia-core/src/rubble/scene_tests.rs) · [Böschungsprobe](../../../../../engine/hestia-core/src/rubble/ground_tests.rs)

Im J-Abgleich sind die 100 vollständigen Welt-Zusatzläufe mit explizitem Stoffaudit von den 80 isolierten Schutt-Zusatzläufen getrennt. Das Audit der vollständigen Weltberichte prüfte auch die direkten Referenzausführungen und die gesondert wiederholten Druckfälle. Deren Endprüfsummen und die vollständigen 410 Produkt-Worker-Wiedergabeprüfungen werden spurweise getrennt abgelegt. [Abgleich und Rohdatenpfade](rohdaten/abnahme/replays/abgleich.json)

## K · RX-Befunde

Die Kernzeit stammt aus dem Weltschritt. Der Bildabstand kommt aus sichtbarem Chrome. Die gesonderten Projektionstakte für WASM-Ausgabe und JS-Kopien sind im Originallauf verzeichnet. Der längste Bildabstand beweist für sich allein keine Ursache auf Kern- oder GPU-Seite.

D und die auswertbaren RX-Läufe verwenden die SIMD6-Datei mit SHA-256 `b7e20265d1a1c6af00914b077019e56ca8751be891e7e386cfd264406ef2e56f`. Bei den ersten Startversuchen für Viadukt, Kugelfall und Dachschnitte ging der Ausführungskontext beim Auslesen verloren. Diese drei Fehlerbelege enthalten null ausgelesene Schritte. Die nachfolgenden auswertbaren Erfassungen sind davon getrennt. [Viadukt-Startfehler](rohdaten/abnahme/rx/F4/simd-6t-1.partial.json) · [Kugelfall-Startfehler](rohdaten/abnahme/rx/hall-spheres/simd-6t-1.partial.json) · [Dachschnitt-Startfehler](rohdaten/abnahme/rx/hall-roof-cuts/simd-6t-1.partial.json)

- Die 95. Perzentile der Bildabstände lagen zwischen 31,705 und 51,360 ms. Der größte einzelne Bildabstand war 1.053,725 ms im Viadukt. Dort lag auch der größte Kernschritt bei 78,340 ms. Bei 21 der 30 gewerteten Läufe überstieg die gemessene CPU-Fremdlast zeitweise 15 %. [Viadukt](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) · [Fremdlast Erstserie](rohdaten/abnahme/rx/host.jsonl) · [Fremdlast Nachmessung](rohdaten/abnahme/nachmessung/host.jsonl) · [Fremdlast Restserie](rohdaten/abnahme/nachmessung-rest/host.jsonl) · [Fremdlast Korrekturläufe](rohdaten/abnahme/ruhe-korrektur/host.jsonl)
- Der Kugelfall hatte im zweiten Lauf das höchste 60-Schritt-Mittel mit 9,405 ms. Die höchste Eigenzeit im 99,9. Perzentil erreichte F5 mit 14,440 ms bei höchstens 8 ms. Die höchste einzelne Eigenzeit wurde bei den 600 Dachschnitten gemessen und betrug 54,590 ms bei höchstens 12 ms. [Kugelfall](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-2.json) · [F5](rohdaten/abnahme/rx/F5/simd-6t-1.json) · [Dachschnitte](rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.json)
- Die Bewegungsfristen bestanden. Bewegung begann im Viadukt in Schritt 60 bei höchstens 64 und bei der Hallendachsprengung in Schritt 30 bei höchstens 30. Bei den 600 Dachschnitten entfernten alle drei Läufe die markierte Zelle in Schritt 120 und meldeten den ersten tatsächlich freigegebenen Körper in Schritt 218. Die Frist von 120 Schritten bestand mit **98 Schritten**. Im getrennten 112-Schnitt-Präfix wurde der erste Körper bereits in Schritt 178 freigegeben, **58 Schritte** nach dem Schnitt. In beiden Fällen umfasste der freigegebene Körper 3.584 Zellen. Die ursprüngliche Automatik las dafür `stabilityReleasedCells` und meldete erst die spätere Stabilitätsfreigabe in Schritt 325. Das Rohurteil bleibt dokumentiert. Die Tabelle wertet `releasedBodies` für die Körperfreigabe aus. [Viadukt](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) · [Hallendachsprengung](rohdaten/abnahme/rx/hall-roof/simd-6t-1.json) · [600 Schnitte](rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.json) · [112 Schnitte](rohdaten/abnahme/schnittkontrolle/hall-roof-cuts-control/simd-6t-1.json)
- Viadukt, Kugelfall und 600 Dachschnitte verfehlten in allen drei Wiederholungen das 7.200-Schritt-Ruhefenster. Jeweils im ersten Lauf verblieben 3.678, 107 beziehungsweise 1.176 Pakete mit 19.209, 1.007 beziehungsweise 7.608 Zellen. Das höchste beobachtete Wartealter je Szene betrug 6.949, 6.612 beziehungsweise 6.630 Schritte bei höchstens 300. [Viadukt](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) · [Kugelfall](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1.json) · [Dachschnitte](rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.json)
- Bei der Hallendachsprengung meldete der erste Prüfcode ein Ruhefenster bis Schritt 325 beziehungsweise 326, obwohl er die laufende Rückführung ausließ. In allen drei frühen Läufen wurde von Schritt 308 bis zur Endauslese 327 zurückgeführt, zuletzt mit 5.000 Einheiten. Alle 100.351 Zellen lagen zu diesem Zeitpunkt in 25 schlafenden Körpern und keine Rückführung war veröffentlicht. In den Korrekturläufen endete die Rückführungsarbeit mit der Veröffentlichung in Schritt 398. Danach erreichten alle drei das vollständige Ruhefenster. Die übrigen 18 früh beendeten Läufe hatten schon während ihres letzten 30-Schritt-Fensters bis zur Endauslese weder Rückführungsarbeit noch Körper. [Frühes Dach 1](rohdaten/abnahme/rx/hall-roof/simd-6t-1.steps.json.gz) · [Frühes Dach 2](rohdaten/abnahme/nachmessung-rest/hall-roof/simd-6t-2.steps.json.gz) · [Frühes Dach 3](rohdaten/abnahme/nachmessung-rest/hall-roof/simd-6t-3.steps.json.gz) · [Korrekturläufe](rohdaten/abnahme/ruhe-korrektur/hall-roof)

| Bildfall | Vorher | In Bewegung | Ruhebild |
|---|---|---|---|
| Viadukt | [Schritt 1](rohdaten/abnahme/nachmessung/F4/simd-6t-1-vorher-step-1.png) | [Schritt 61](rohdaten/abnahme/nachmessung/F4/simd-6t-1-mitten-step-61.png) | Fehlt. Am Ende waren noch Körper, Schutt und Pakete aktiv. |
| Kugelfall | [Schritt 0](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1-vorher-step-0.png) | [Schritt 32](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1-mitten-step-32.png) | Fehlt. Am Ende waren noch 107 Pakete unterwegs oder warteten auf Ablage. |

Die korrigierte Schnittauswertung liest für jeden Lauf den Freigabeschritt und die Körperzellen direkt aus den Schrittberichten. Der 112er-Kontrolllauf enthält außerdem 632 Schritte mit geschlossener Stoffbilanz. [Schnittauswertung](rohdaten/abnahme/trennschnitt-auswertung.json) · [Präfixlauf](rohdaten/abnahme/schnittkontrolle/hall-roof-cuts-control/simd-6t-1.json)

Die Sichtung der Originalbilder verzeichnet den unterbrochenen rechten Viaduktpfeiler und fallende Stücke unter den Öffnungen im Hallendach. Damit bleibt die Vorgabe eines sichtbaren Schutthaufens im Ruhebild unerfüllt. [Bildsichtung](rohdaten/abnahme/rx/bildsichtung.json)

Zwei getrennte sichtbare Kontrollen nutzten dieselbe RX 7900 XTX parallel zu den Dachschnittläufen. Lauf 2 überlappt von 12:14:33,700 bis 12:14:37,254 UTC mit dem Vorschau-Kontrolllauf. Lauf 3 überlappt von 12:23:01 bis 12:23:05 UTC mit der Kontrolle der Ruhedarstellung. Die Rohzeiten bleiben erhalten und die Läufe sind unten markiert. Der erste Dachschnittlauf verfehlte die Zeit- und Ruhegrenzen ebenfalls. [Begleitlast](rohdaten/abnahme/begleitlast.json) · [Lauf 2](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-2.json) · [Lauf 3](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-3.json)

<!-- rx-einzelwerte -->
### Einzelwerte aller erfassten Wiederholungen

Die Laufnummer verlinkt die Originaldatei. Bei ausbleibender Ruhe zeigt die Tabelle das erfasste Replayende. »Fremdlast« bezeichnet das höchste überlappende CPU-Messintervall. Werte über 15 % sind im Vergleich sichtbar.

| Szene | Lauf | Ruhe / Ende | Kern max. ms | Eigenzeit p99,9 / max. ms | 60er-Mittel max. ms | Bildabstand p95 / max. ms | Wartealter max. | Fremdlast max. % | Verfehlte Kriterien |
|---|---:|---|---:|---|---:|---|---:|---:|---|
| F1 | [1](rohdaten/abnahme/rx/F1/simd-6t-1.json) | 632 / 633 | 6,045 | 6,000 / 6,000 | 1,255 | 33,865 / 104,445 | 4 | 13,136 | Bildabstand |
| F1 | [2](rohdaten/abnahme/rx/F1/simd-6t-2.json) | 631 / 632 | 5,785 | 4,915 / 4,915 | 1,240 | 32,440 / 103,605 | 4 | 9,974 | Bildabstand |
| F1 | [3](rohdaten/abnahme/nachmessung-rest/F1/simd-6t-3.json) | 631 / 632 | 6,655 | 6,605 / 6,605 | 1,287 | 33,500 / 76,600 | 4 | **23,817** | Bildabstand |
| F2 | [1](rohdaten/abnahme/rx/F2/simd-6t-1.json) | 933 / 934 | 5,230 | 4,725 / 4,725 | 2,337 | 34,300 / 103,940 | 6 | **29,121** | Bildabstand |
| F2 | [2](rohdaten/abnahme/rx/F2/simd-6t-2.json) | 933 / 934 | 17,830 | 5,445 / 5,445 | 2,223 | 36,415 / 1.033,185 | 6 | 13,626 | Kernzeit, Bildabstand |
| F2 | [3](rohdaten/abnahme/nachmessung-rest/F2/simd-6t-3.json) | 931 / 933 | 5,120 | 5,060 / 5,060 | 2,125 | 34,655 / 115,435 | 6 | **33,834** | Bildabstand |
| F3 | [1](rohdaten/abnahme/rx/F3/simd-6t-1.json) | 931 / 933 | 4,310 | 4,250 / 4,250 | 0,678 | 32,160 / 98,695 | 4 | 13,800 | Bildabstand |
| F3 | [2](rohdaten/abnahme/rx/F3/simd-6t-2.json) | 931 / 933 | 4,395 | 4,355 / 4,355 | 0,741 | 31,770 / 1.035,635 | 4 | **24,293** | Bildabstand |
| F3 | [3](rohdaten/abnahme/nachmessung-rest/F3/simd-6t-3.json) | 931 / 933 | 3,720 | 3,585 / 3,585 | 0,783 | 32,965 / 96,710 | 4 | **25,349** | Bildabstand |
| F4 · Viadukt | [1](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) | – / 7.207 | 78,340 | 5,870 / 54,210 | 4,717 | 51,360 / 1.053,725 | 6.949 | **23,115** | Ruhe, Kernzeit, Eigenzeit max., Bildabstand, Wartealter, Bilder |
| F4 · Viadukt | [2](rohdaten/abnahme/nachmessung-rest/F4/simd-6t-2.json) | – / 7.203 | 10,135 | 5,425 / 6,870 | 5,664 | 39,900 / 90,100 | 6.945 | **37,683** | Ruhe, Bildabstand, Wartealter |
| F4 · Viadukt | [3](rohdaten/abnahme/nachmessung-rest/F4/simd-6t-3.json) | – / 7.207 | 23,795 | 5,240 / 7,190 | 5,273 | 39,955 / 119,060 | 6.949 | **26,493** | Ruhe, Kernzeit, Bildabstand, Wartealter |
| F5 | [1](rohdaten/abnahme/rx/F5/simd-6t-1.json) | 932 / 933 | 15,790 | 14,440 / 14,440 | 5,769 | 34,670 / 121,435 | 29 | **24,442** | Eigenzeit p99,9, Eigenzeit max., Bildabstand |
| F5 | [2](rohdaten/abnahme/nachmessung-rest/F5/simd-6t-2.json) | 932 / 933 | 15,110 | 9,645 / 9,645 | 6,130 | 34,345 / 110,185 | 29 | **30,019** | Eigenzeit p99,9, Bildabstand |
| F5 | [3](rohdaten/abnahme/nachmessung-rest/F5/simd-6t-3.json) | 932 / 934 | 12,015 | 9,480 / 9,480 | 5,886 | 34,890 / 117,310 | 29 | **18,514** | Eigenzeit p99,9, Bildabstand |
| F6 | [1](rohdaten/abnahme/rx/F6/simd-6t-1.json) | 931 / 932 | 5,700 | 5,345 / 5,345 | 2,405 | 34,170 / 103,990 | 7 | **25,080** | Bildabstand |
| F6 | [2](rohdaten/abnahme/nachmessung-rest/F6/simd-6t-2.json) | 931 / 932 | 6,360 | 5,645 / 5,645 | 2,552 | 34,080 / 110,635 | 7 | **30,662** | Bildabstand |
| F6 | [3](rohdaten/abnahme/nachmessung-rest/F6/simd-6t-3.json) | 932 / 933 | 8,740 | 8,715 / 8,715 | 2,535 | 34,185 / 104,380 | 7 | **18,341** | Eigenzeit p99,9, Bildabstand |
| Kugelfall | [1](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1.json) | – / 7.202 | 28,715 | 7,110 / 15,380 | 8,831 | 37,685 / 1.039,695 | 6.608 | **15,575** | Ruhe, Kernzeit, Eigenzeit max., 60er-Mittel, Bildabstand, Wartealter, Bilder |
| Kugelfall | [2](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-2.json) | – / 7.206 | 13,485 | 6,925 / 11,685 | 9,405 | 36,655 / 64,310 | 6.612 | **26,151** | Ruhe, 60er-Mittel, Bildabstand, Wartealter |
| Kugelfall | [3](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-3.json) | – / 7.206 | 46,785 | 6,485 / 13,375 | 8,598 | 36,950 / 82,695 | 6.612 | **46,224** | Ruhe, Kernzeit, Eigenzeit max., 60er-Mittel, Bildabstand, Wartealter |
| 20 Kugeln | [1](rohdaten/abnahme/rx/sphere-burst/simd-6t-1.json) | 632 / 633 | 8,140 | 5,775 / 5,775 | 5,212 | 33,535 / 80,400 | 137 | 11,104 | Bildabstand |
| 20 Kugeln | [2](rohdaten/abnahme/nachmessung-rest/sphere-burst/simd-6t-2.json) | 631 / 632 | 8,225 | 7,440 / 7,440 | 5,557 | 34,210 / 96,725 | 137 | **21,254** | Bildabstand |
| 20 Kugeln | [3](rohdaten/abnahme/nachmessung-rest/sphere-burst/simd-6t-3.json) | 631 / 632 | 9,270 | 7,825 / 7,825 | 5,676 | 33,865 / 67,730 | 137 | 14,827 | Bildabstand |
| 600 Dachschnitte | [1](rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.json) | – / 7.203 | 55,245 | 11,245 / 54,590 | 5,971 | 37,550 / 1.038,665 | 6.630 | **18,683** | Ruhe, Kernzeit, Eigenzeit p99,9, Eigenzeit max., Bildabstand, Wartealter |
| 600 Dachschnitte | [2](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-2.json) ² | – / 7.202 | 22,715 | 6,655 / 14,035 | 7,090 | 34,840 / 72,215 | 6.629 | **30,052** | Ruhe, Kernzeit, Eigenzeit max., Bildabstand, Wartealter |
| 600 Dachschnitte | [3](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-3.json) ² | – / 7.203 | 37,040 | 6,680 / 8,925 | 7,405 | 34,765 / 65,190 | 6.630 | **32,013** | Ruhe, Kernzeit, Bildabstand, Wartealter |
| Hallendachsprengung | [1](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-1.json) | 459 / 460 | 8,455 | 8,435 / 8,435 | 3,103 | 31,705 / 83,360 | 128 | 8,428 | Eigenzeit p99,9, Bildabstand |
| Hallendachsprengung | [2](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-2.json) | 461 / 462 | 9,200 | 9,150 / 9,150 | 3,192 | 31,780 / 58,380 | 128 | 10,198 | Eigenzeit p99,9, Bildabstand |
| Hallendachsprengung | [3](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-3.json) | 459 / 460 | 6,600 | 6,585 / 6,585 | 2,729 | 32,275 / 67,670 | 128 | 9,846 | Bildabstand |
<!-- /rx-einzelwerte -->

² Separater sichtbarer GPU-Kontrolllauf überlappt dieses Messfenster. [Zeitfenster](rohdaten/abnahme/begleitlast.json)

Die gewertete Serie enthält 36.918 Bildabstände und 81.212 separate Messungen der Anzeigeprojektion. Die längste Projektion dauerte 4,050 ms im dritten Kugelfall in Schritt 4.062. Der größte gemeinsame Wert aus Weltschritt und Projektion lag bei 78,475 ms im ersten Viaduktlauf in Schritt 5.019. Davon entfielen 0,135 ms auf die Projektion. [Kugelfall](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-3.json) · [Viadukt](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json)

### Frühe Hallendach-Endpunkte

Diese drei Auslesepunkte bleiben als Messrohdaten erhalten. Ihre Endprüfsumme ist in Schritt 327 jeweils `72800df5186d8b04`. Der Bestand bestand dort aus 46.056 festen und 25 losen Zellen, 100.351 Körperzellen und 1.152 direkt entfernten Zellen. Flug, nicht erzeugter Bestand und implizite Verluste waren null.

| Lauf | Ursprünglich gemeldetes Fensterende | Ursprünglicher Endschritt | Kern max. ms | Eigenzeit p99,9 / max. ms | Bildabstand p95 / max. ms |
|---|---:|---:|---:|---|---|
| [1](rohdaten/abnahme/rx/hall-roof/simd-6t-1.json) | 325 | 327 | 7,640 | 6,635 / 6,635 | 31,795 / 59,920 |
| [2](rohdaten/abnahme/nachmessung-rest/hall-roof/simd-6t-2.json) | 326 | 327 | 7,660 | 7,535 / 7,535 | 31,890 / 59,470 |
| [3](rohdaten/abnahme/nachmessung-rest/hall-roof/simd-6t-3.json) | 326 | 327 | 12,100 | 12,080 / 12,080 | 31,685 / 68,680 |

In den drei gewerteten Korrekturläufen wurde die letzte Rückführung in Schritt 398 veröffentlicht. Der Kern meldete Ruhe ab Schritt 429. Der Prüfcode erkannte ein vollständiges 30-Schritt-Fenster in 459, 461 und 459. Der Bestand in den Endauslesen 460, 462 und 460 war gleich. 144.734 Zellen waren fest und 1.698 lose. Körper und Flugpakete waren leer. [Lauf 1](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-1.json) · [Lauf 2](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-2.json) · [Lauf 3](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-3.json)

### Verlängerte Diagnose auf der Produktuhr

Die verlängerten Beobachtungen laufen mit demselben SIMD6-WASM. Dünne Live-Zwischenabfragen sichern Verlaufsdaten und Bilder vor dem vollständigen Auslesen. Die 30 Pflichtläufe und ihre Zeiten bleiben getrennt ausgewertet. Das Ruhefenster der Diagnose endet spätestens in Schritt 14.400. Die Endauslese kann weitere bereits ausgeführte Schritte erfassen.

| Szene | Gemessener Endschritt | Ruhe | Fest | Lose | Körper | In Paketen | Direkt entfernt | Implizit verloren | Wartealter max. |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| Viadukt | [14.407](rohdaten/abnahme/verlaengert/F4/simd-6t-1.json) | Nein | 2.862.236 | 33.741 | 28.229 | 18.150 | 1.730 | 1.936 | 14.149 |
| 600 Dachschnitte | [14.406](rohdaten/abnahme/verlaengert/hall-roof-cuts/simd-6t-1.json) | Nein | 59.524 | 12.428 | 48.595 | 6.301 | 20.736 | 0 | 13.833 |

Der verlängerte Viaduktlauf trifft unter demselben WASM die Prüfsumme in Schritt 900 und den Materialvergleich in Schritt 901 der Pflichtserie. Von Schritt 7.207 der ersten Pflichtmessung bis Schritt 14.407 der Diagnose kamen netto 1.059 Zellen zusätzlich ins lose Konto. Feste Zellen, Körperzellen, direkte Entnahme und Unterbodenverluste blieben in diesen beiden Bestandsaufnahmen gleich. Ein Ruhebild fehlt weiterhin. [Vor dem Eingriff](rohdaten/abnahme/verlaengert/F4/simd-6t-1-vorher-step-0.png) · [Bewegung in Schritt 60](rohdaten/abnahme/verlaengert/F4/simd-6t-1-mitten-step-60.png) · [Live-Zwischenabfragen](rohdaten/abnahme/verlaengert/F4/simd-6t-1.progress.jsonl)

Die verlängerten 600 Dachschnitte stimmen in Schritt 600 in Prüfsumme und Bestandskonten mit der Pflichtserie überein. Am Ende lagen noch 970 Pakete und 1.844 aktive lose Zellen vor. Die neue Endprüfsumme dieses verlängerten Verlaufs lautet `0aa83645466c2ef1`, beim Viadukt `4452d84a163dcfd1`. [Dachschnitt-Verlauf](rohdaten/abnahme/verlaengert/hall-roof-cuts/simd-6t-1.progress.jsonl) · [Dachschnitt-Endauslese](rohdaten/abnahme/verlaengert/hall-roof-cuts/simd-6t-1.json) · [Viadukt-Endauslese](rohdaten/abnahme/verlaengert/F4/simd-6t-1.json)

<!-- material-endstaende -->
## L · Vergleich und Endbestände der Originalserie

Alle Konten in Zellen. Die Altzeile und der Vergleich verwenden denselben Schritt. Die Schuttspalte der Altzeile ist mit 0 belegt, weil der Ausgangsstand kein eigenes loses Bestandskonto führte. Partikel des Ausgangsstands sind gebuchte Zellen einschließlich bereits ausgeblendeter Partikel. Die letzte Szenezeile je Lauf beschreibt das gemessene Replayende. Masse in kg und Stoffkonten je Schritt stehen in der jeweiligen Originaldatei.

| Szene | Stand | Schritt | Anfang | Fest | Lose | Körper | Partikel/Pakete | Direkt entfernt | Nicht erzeugt | Implizit verloren |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| F1 | c7a08a1c | 600 | 2.946.022 | 2.944.742 | 0 | 596 | 72 | 612 | 0 | 0 |
| F1 | Vergleich [1](rohdaten/abnahme/rx/F1/simd-6t-1.json) | 600 | 2.946.022 | 2.945.257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Ende nach Ruhe [1](rohdaten/abnahme/rx/F1/simd-6t-1.json) | 633 | 2.946.022 | 2.945.257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Vergleich [2](rohdaten/abnahme/rx/F1/simd-6t-2.json) | 600 | 2.946.022 | 2.945.257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Ende nach Ruhe [2](rohdaten/abnahme/rx/F1/simd-6t-2.json) | 632 | 2.946.022 | 2.945.257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Vergleich [3](rohdaten/abnahme/nachmessung-rest/F1/simd-6t-3.json) | 600 | 2.946.022 | 2.945.257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F1 | Ende nach Ruhe [3](rohdaten/abnahme/nachmessung-rest/F1/simd-6t-3.json) | 632 | 2.946.022 | 2.945.257 | 153 | 0 | 0 | 612 | 0 | 0 |
| F2 | c7a08a1c | 900 | 2.946.022 | 2.944.816 | 0 | 147 | 169 | 890 | 0 | 0 |
| F2 | Vergleich [1](rohdaten/abnahme/rx/F2/simd-6t-1.json) | 900 | 2.946.022 | 2.944.753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Ende nach Ruhe [1](rohdaten/abnahme/rx/F2/simd-6t-1.json) | 934 | 2.946.022 | 2.944.753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Vergleich [2](rohdaten/abnahme/rx/F2/simd-6t-2.json) | 900 | 2.946.022 | 2.944.753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Ende nach Ruhe [2](rohdaten/abnahme/rx/F2/simd-6t-2.json) | 934 | 2.946.022 | 2.944.753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Vergleich [3](rohdaten/abnahme/nachmessung-rest/F2/simd-6t-3.json) | 900 | 2.946.022 | 2.944.753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F2 | Ende nach Ruhe [3](rohdaten/abnahme/nachmessung-rest/F2/simd-6t-3.json) | 933 | 2.946.022 | 2.944.753 | 379 | 0 | 0 | 890 | 0 | 0 |
| F3 | c7a08a1c | 900 | 2.946.022 | 2.945.183 | 0 | 0 | 63 | 776 | 0 | 0 |
| F3 | Vergleich [1](rohdaten/abnahme/rx/F3/simd-6t-1.json) | 900 | 2.946.022 | 2.945.156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Ende nach Ruhe [1](rohdaten/abnahme/rx/F3/simd-6t-1.json) | 933 | 2.946.022 | 2.945.156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Vergleich [2](rohdaten/abnahme/rx/F3/simd-6t-2.json) | 900 | 2.946.022 | 2.945.156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Ende nach Ruhe [2](rohdaten/abnahme/rx/F3/simd-6t-2.json) | 933 | 2.946.022 | 2.945.156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Vergleich [3](rohdaten/abnahme/nachmessung-rest/F3/simd-6t-3.json) | 900 | 2.946.022 | 2.945.156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F3 | Ende nach Ruhe [3](rohdaten/abnahme/nachmessung-rest/F3/simd-6t-3.json) | 933 | 2.946.022 | 2.945.156 | 90 | 0 | 0 | 776 | 0 | 0 |
| F4 · Viadukt | c7a08a1c | 901 | 2.946.022 | 2.874.022 | 0 | 30.651 | 39.576 | 1.730 | 0 | 43 |
| F4 · Viadukt | Vergleich [1](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) | 901 | 2.946.022 | 2.849.719 | 17.287 | 44.375 | 31.545 | 1.730 | 0 | 1.366 |
| F4 · Viadukt | Ende ohne Ruhe [1](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) | 7.207 | 2.946.022 | 2.862.236 | 32.682 | 28.229 | 19.209 | 1.730 | 0 | 1.936 |
| F4 · Viadukt | Vergleich [2](rohdaten/abnahme/nachmessung-rest/F4/simd-6t-2.json) | 901 | 2.946.022 | 2.849.719 | 17.287 | 44.375 | 31.545 | 1.730 | 0 | 1.366 |
| F4 · Viadukt | Ende ohne Ruhe [2](rohdaten/abnahme/nachmessung-rest/F4/simd-6t-2.json) | 7.203 | 2.946.022 | 2.862.236 | 32.681 | 28.229 | 19.210 | 1.730 | 0 | 1.936 |
| F4 · Viadukt | Vergleich [3](rohdaten/abnahme/nachmessung-rest/F4/simd-6t-3.json) | 901 | 2.946.022 | 2.849.719 | 17.287 | 44.375 | 31.545 | 1.730 | 0 | 1.366 |
| F4 · Viadukt | Ende ohne Ruhe [3](rohdaten/abnahme/nachmessung-rest/F4/simd-6t-3.json) | 7.207 | 2.946.022 | 2.862.236 | 32.682 | 28.229 | 19.209 | 1.730 | 0 | 1.936 |
| F5 | c7a08a1c | 900 | 2.946.022 | 2.935.590 | 0 | 4.992 | 199 | 5.241 | 0 | 0 |
| F5 | Vergleich [1](rohdaten/abnahme/rx/F5/simd-6t-1.json) | 900 | 2.946.022 | 2.937.984 | 2.797 | 0 | 0 | 5.241 | 0 | 0 |
| F5 | Ende nach Ruhe [1](rohdaten/abnahme/rx/F5/simd-6t-1.json) | 933 | 2.946.022 | 2.937.984 | 2.797 | 0 | 0 | 5.241 | 0 | 0 |
| F5 | Vergleich [2](rohdaten/abnahme/nachmessung-rest/F5/simd-6t-2.json) | 900 | 2.946.022 | 2.937.984 | 2.797 | 0 | 0 | 5.241 | 0 | 0 |
| F5 | Ende nach Ruhe [2](rohdaten/abnahme/nachmessung-rest/F5/simd-6t-2.json) | 933 | 2.946.022 | 2.937.984 | 2.797 | 0 | 0 | 5.241 | 0 | 0 |
| F5 | Vergleich [3](rohdaten/abnahme/nachmessung-rest/F5/simd-6t-3.json) | 900 | 2.946.022 | 2.937.984 | 2.797 | 0 | 0 | 5.241 | 0 | 0 |
| F5 | Ende nach Ruhe [3](rohdaten/abnahme/nachmessung-rest/F5/simd-6t-3.json) | 934 | 2.946.022 | 2.937.984 | 2.797 | 0 | 0 | 5.241 | 0 | 0 |
| F6 | c7a08a1c | 900 | 2.946.022 | 2.943.622 | 0 | 966 | 215 | 1.219 | 0 | 0 |
| F6 | Vergleich [1](rohdaten/abnahme/rx/F6/simd-6t-1.json) | 900 | 2.946.022 | 2.944.145 | 658 | 0 | 0 | 1.219 | 0 | 0 |
| F6 | Ende nach Ruhe [1](rohdaten/abnahme/rx/F6/simd-6t-1.json) | 932 | 2.946.022 | 2.944.145 | 658 | 0 | 0 | 1.219 | 0 | 0 |
| F6 | Vergleich [2](rohdaten/abnahme/nachmessung-rest/F6/simd-6t-2.json) | 900 | 2.946.022 | 2.944.145 | 658 | 0 | 0 | 1.219 | 0 | 0 |
| F6 | Ende nach Ruhe [2](rohdaten/abnahme/nachmessung-rest/F6/simd-6t-2.json) | 932 | 2.946.022 | 2.944.145 | 658 | 0 | 0 | 1.219 | 0 | 0 |
| F6 | Vergleich [3](rohdaten/abnahme/nachmessung-rest/F6/simd-6t-3.json) | 900 | 2.946.022 | 2.944.145 | 658 | 0 | 0 | 1.219 | 0 | 0 |
| F6 | Ende nach Ruhe [3](rohdaten/abnahme/nachmessung-rest/F6/simd-6t-3.json) | 933 | 2.946.022 | 2.944.145 | 658 | 0 | 0 | 1.219 | 0 | 0 |
| Kugelfall | c7a08a1c | 1.800 | 147.584 | 76.363 | 0 | 6.760 | 39.669 | 23.855 | 0 | 937 |
| Kugelfall | Vergleich [1](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1.json) | 1.800 | 147.584 | 50.734 | 25.057 | 29.609 | 22.877 | 18.938 | 0 | 369 |
| Kugelfall | Ende ohne Ruhe [1](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1.json) | 7.202 | 147.584 | 67.707 | 59.521 | 42 | 1.007 | 18.938 | 0 | 369 |
| Kugelfall | Vergleich [2](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-2.json) | 1.800 | 147.584 | 50.734 | 25.057 | 29.609 | 22.877 | 18.938 | 0 | 369 |
| Kugelfall | Ende ohne Ruhe [2](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-2.json) | 7.206 | 147.584 | 67.707 | 59.521 | 42 | 1.007 | 18.938 | 0 | 369 |
| Kugelfall | Vergleich [3](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-3.json) | 1.800 | 147.584 | 50.734 | 25.057 | 29.609 | 22.877 | 18.938 | 0 | 369 |
| Kugelfall | Ende ohne Ruhe [3](rohdaten/abnahme/nachmessung-rest/hall-spheres/simd-6t-3.json) | 7.206 | 147.584 | 67.707 | 59.521 | 42 | 1.007 | 18.938 | 0 | 369 |
| 20 Kugeln | c7a08a1c | 600 | 147.584 | 121.592 | 0 | 959 | 866 | 24.151 | 0 | 16 |
| 20 Kugeln | Vergleich [1](rohdaten/abnahme/rx/sphere-burst/simd-6t-1.json) | 600 | 147.584 | 121.054 | 2.379 | 0 | 0 | 24.151 | 0 | 0 |
| 20 Kugeln | Ende nach Ruhe [1](rohdaten/abnahme/rx/sphere-burst/simd-6t-1.json) | 633 | 147.584 | 121.054 | 2.379 | 0 | 0 | 24.151 | 0 | 0 |
| 20 Kugeln | Vergleich [2](rohdaten/abnahme/nachmessung-rest/sphere-burst/simd-6t-2.json) | 600 | 147.584 | 121.054 | 2.379 | 0 | 0 | 24.151 | 0 | 0 |
| 20 Kugeln | Ende nach Ruhe [2](rohdaten/abnahme/nachmessung-rest/sphere-burst/simd-6t-2.json) | 632 | 147.584 | 121.054 | 2.379 | 0 | 0 | 24.151 | 0 | 0 |
| 20 Kugeln | Vergleich [3](rohdaten/abnahme/nachmessung-rest/sphere-burst/simd-6t-3.json) | 600 | 147.584 | 121.054 | 2.379 | 0 | 0 | 24.151 | 0 | 0 |
| 20 Kugeln | Ende nach Ruhe [3](rohdaten/abnahme/nachmessung-rest/sphere-burst/simd-6t-3.json) | 632 | 147.584 | 121.054 | 2.379 | 0 | 0 | 24.151 | 0 | 0 |
| 600 Dachschnitte | c7a08a1c | 600 | 147.584 | 45.777 | 0 | 72.190 | 8.561 | 21.056 | 0 | 0 |
| 600 Dachschnitte | Vergleich [1](rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.json) | 600 | 147.584 | 46.092 | 3.921 | 71.877 | 4.958 | 20.736 | 0 | 0 |
| 600 Dachschnitte | Ende ohne Ruhe [1](rohdaten/abnahme/nachmessung/hall-roof-cuts/simd-6t-1.json) | 7.203 | 147.584 | 59.491 | 11.121 | 48.628 | 7.608 | 20.736 | 0 | 0 |
| 600 Dachschnitte | Vergleich [2](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-2.json) | 600 | 147.584 | 46.092 | 3.921 | 71.877 | 4.958 | 20.736 | 0 | 0 |
| 600 Dachschnitte | Ende ohne Ruhe [2](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-2.json) | 7.202 | 147.584 | 59.491 | 11.121 | 48.628 | 7.608 | 20.736 | 0 | 0 |
| 600 Dachschnitte | Vergleich [3](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-3.json) | 600 | 147.584 | 46.092 | 3.921 | 71.877 | 4.958 | 20.736 | 0 | 0 |
| 600 Dachschnitte | Ende ohne Ruhe [3](rohdaten/abnahme/nachmessung-rest/hall-roof-cuts/simd-6t-3.json) | 7.203 | 147.584 | 59.491 | 11.121 | 48.628 | 7.608 | 20.736 | 0 | 0 |
| Hallendachsprengung | c7a08a1c | 240 | 147.584 | 46.056 | 0 | 100.351 | 25 | 1.152 | 0 | 0 |
| Hallendachsprengung | Vergleich [1](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-1.json) | 240 | 147.584 | 46.056 | 25 | 100.351 | 0 | 1.152 | 0 | 0 |
| Hallendachsprengung | Ende nach Ruhe [1](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-1.json) | 460 | 147.584 | 144.734 | 1.698 | 0 | 0 | 1.152 | 0 | 0 |
| Hallendachsprengung | Vergleich [2](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-2.json) | 240 | 147.584 | 46.056 | 25 | 100.351 | 0 | 1.152 | 0 | 0 |
| Hallendachsprengung | Ende nach Ruhe [2](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-2.json) | 462 | 147.584 | 144.734 | 1.698 | 0 | 0 | 1.152 | 0 | 0 |
| Hallendachsprengung | Vergleich [3](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-3.json) | 240 | 147.584 | 46.056 | 25 | 100.351 | 0 | 1.152 | 0 | 0 |
| Hallendachsprengung | Ende nach Ruhe [3](rohdaten/abnahme/ruhe-korrektur/hall-roof/simd-6t-3.json) | 460 | 147.584 | 144.734 | 1.698 | 0 | 0 | 1.152 | 0 | 0 |
<!-- /material-endstaende -->

Im ersten Viadukt-Lauf verlagert sich der Bestand nach dem gemeinsamen Schritt 901 weiter in den Schutt. Das lose Konto wächst bis Schritt 7.207 um 15.395 Zellen. Gleichzeitig steigen die gebuchten Unterbodenverluste um 570 Zellen. Die 43 Altverluste durch Rückführungsreste und die 1.366 neuen Unterbodenverluste am gemeinsamen Vergleichsschritt haben unterschiedliche Ursachen. Im ersten Kugelfall sinkt die direkte Entfernung am Vergleichsschritt gegenüber dem Altstand um 4.917 Zellen. Dieselbe Eingabefolge traf im geänderten Weltverlauf auf einen anderen Materialbestand. [Viadukt](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json) · [Kugelfall](rohdaten/abnahme/nachmessung/hall-spheres/simd-6t-1.json) · [Versiegelte Altbilanz](rohdaten/bestand/ausgangsbilanz.json)

## J · Prüfsummen und Wiederholungen

<!-- rx-pruefsummen -->
### Kurzübersicht der zehn Original-RX-Fälle

Dies sind die ersten auswertbaren Läufe je Szene. Der gemeinsame Vergleichsschritt zeigt beide Prüfsummen, soweit dort ein Hash erfasst wurde. Der letzte Hash stammt vom tatsächlichen Replayende. Unterschiedliche Endschritte sind getrennt angegeben. Eine fehlende Prüfsumme ist eine Datenlücke, auch wenn am Vergleichsschritt Bestände vorliegen.

| Szene | Vergleichsschritt | Ausgangsstand | Schutt im Vergleichsschritt | Schutt-Endschritt | Schutt-Endhash |
|---|---:|---|---|---:|---|
| F1 | 600 | `af3e2d86f15dba22` | `50d6d5af36dfe9bf` | 633 | `127d2959b0869676` |
| F2 | 900 | `a9681854a0d1ff37` | `adf34000648a9db9` | 934 | `d08b18727fa2881e` |
| F3 | 900 | `b211a1d279c9b205` | `2ba019c27f7b3289` | 933 | `4d8b6e049e5e51db` |
| F4 · Viadukt | 901 | `7074aeaf80277879` | – | 7.207 | `11416e7d733292c0` |
| F5 | 900 | `b76d166b50f65e8a` | `99165cd165198ba6` | 933 | `b7a1d2517a23af30` |
| F6 | 900 | `59cf1c20f81b2682` | `3eeda9b89622e16d` | 932 | `5cd938e68d39ee03` |
| Kugelfall | 1.800 | `a760d5838d5b0c2c` | `66ea2cd305f0dc5d` | 7.202 | `b70cf2056b24de6e` |
| 20 Kugeln | 600 | `e2ff08929e281932` | `7f456b974ba3da24` | 633 | `18b5e51a385f0e07` |
| 600 Dachschnitte | 600 | `5c2307bf87d488ef` | `90651389bdfe3c1d` | 7.203 | `e38dd5a4594490b3` |
| Hallendachsprengung | 240 | `a46f870386720626` | `4ca0893a6ab61479` | 460 | `8dfbe79210dd44c6` |
<!-- /rx-pruefsummen -->

Im Viadukt ist zusätzlich der feste Prüfpunkt 900 auf beiden Ständen belegt. Seine Prüfsumme lautet `2cd23eec6c7540a2` auf `c7a08a1c` und `c16b436936c4dab1` im Schutt-Lauf. Die Materialtabelle verwendet den versiegelten Alt-Endschritt 901. [Ausgangsdaten](rohdaten/bestand/ausgangsbilanz.json) · [Schutt-Lauf](rohdaten/abnahme/nachmessung/F4/simd-6t-1.json)

In der RX-Serie stimmen alle drei Wiederholungen jeder Szene an den festen Replay-Endpunkten in ihren Aufzeichnungen und am Zeitpunkt des Materialvergleichs in allen Konten überein. Bei identischem tatsächlich aufgezeichnetem Endschritt stimmen die Endhashes ebenfalls überein. Die ungleich langen Beobachtungen liefern entsprechend unterschiedliche Endhashes. Alle als ruhig beendeten Wiederholungen einer Szene haben identische Endbestände. [Einzelwerte, Laufdateien und Endbestände](#l--vergleich-und-endbestände-der-originalserie)

### Alle 42 Produktfälle je SIMD-Art

Die Altwerte stammen aus der versiegelten Referenzmatrix und den vier zusätzlichen Hallenaufzeichnungen von `c7a08a1c`. Bei diesen vier Fällen ist der alte SIMD-Hash derjenige aus der versiegelten SIMD6-Aufzeichnung. Die Altmatrizen und RX-Aufzeichnungen gehören zu unterschiedlichen Prüfhorizonten. Die neun neuen Schutt-Zusatzproben haben keine historische Entsprechung. [Altmatrix](../harte-grenzen/rohdaten/nacharbeit/referenzen/g6) · [Hallenaufzeichnungen](../harte-grenzen/rohdaten/nacharbeit/endmessung-rx)

<!-- j-fallpruefsummen -->
| Fall | Replayende Scalar / SIMD | Scalar alt | Scalar neu | SIMD alt | SIMD neu |
|---|---:|---|---|---|---|
| 3.2-1-halle | 1.320 | `52cb4cb703ce5315` | `8171546bca204d54` | `0e544bbf6b7aed10` | `f08b84629ac2f1ea` |
| 3.2-2-turm | 1.320 | `74db39060f0787a1` | `d0d20b9ed9884ecc` | `e7a6e522d3f719d9` | `ff3dc99484250864` |
| 3.2-3-haus | 3.600 | `3fa463bb20673bbc` | `3ea74a7ab10481be` | `55aa7e74dbc2275d` | `c3a66c701990ab27` |
| 3.2-4-sprengplatz | 3.481 | `db87c9f86679f00e` | `c868961915828222` | `7155231464082804` | `c7044cca073444b9` |
| Archiv-1 | 907 | `fc15d3bcadf387a4` | `bfdeb9dcf3c3b2bf` | `fc15d3bcadf387a4` | `bfdeb9dcf3c3b2bf` |
| Archiv-2 | 570 | `42017814c1aec026` | `aa43762067365c84` | `689e4a001657156b` | `43323ab32999e0c5` |
| Archiv-3 | 919 | `60b9a14b6a763716` | `cd28ed3bf9965201` | `60b9a14b6a763716` | `cd28ed3bf9965201` |
| Archiv-4 | 580 | `596565aa1334cec4` | `815a5ed5ebe4185c` | `6ebe7c2a467d272c` | `699aadd47bb30af0` |
| Archiv-5 | 226 | `342b225b0a684b5b` | `768c945e01c73aa8` | `11bb4242ad7fa92b` | `7ad6874706d8eae4` |
| Archiv-6 | 46 | `0c7196d92926e150` | `f6711602c6a0b741` | `a019755551577335` | `398b8d0ef397edba` |
| Archiv-7 | 155 | `58e03096fe3b22cd` | `d0d4c90fe9ae4fe4` | `bd191cbee2ba7ffb` | `e0f03be0a1559ff1` |
| Archiv-8 | 511 | `11ec5f6758a8a84a` | `15f28e182687a2bf` | `341d9c0de3e4c523` | `cad0f2f70db9a00c` |
| Archiv-9 | 76 | `fa34ca3b852e8b99` | `b118db9c0660bf8e` | `2d24d3fa36fb49ab` | `e59ed9392bc6f444` |
| Archiv-10 | 119 | `792c5ca86ad75419` | `647c84511353b8e6` | `cf7026516e816705` | `2acbb791947287ba` |
| Archiv-11 | 241 | `8768a35e16c52c1c` | `b7b277d86d77494b` | `509276ea7460909d` | `237490651b67270c` |
| Archiv-12 | 315 | `f155f8a602645541` | `afdecbf3ce5b0047` | `f7d6c617519c2b6e` | `4cada5c816adba0b` |
| Archiv-13 | 368 | `a21f22e44195f101` | `bf92c1700d67b9fe` | `99b75defd3d26968` | `a2633d79c8aa09ec` |
| Archiv-14 | 135 | `c2df118cf1244726` | `985933dab612aa2e` | `b321ee5f19d156e5` | `79960937e34cff46` |
| Archiv-15 | 279 | `bcb367159172d915` | `1ee3c0d5cb7bd835` | `ae5162df3938deab` | `0b131780c095218b` |
| Archiv-16 | 226 | `342b225b0a684b5b` | `768c945e01c73aa8` | `11bb4242ad7fa92b` | `7ad6874706d8eae4` |
| Archiv-17 | 46 | `0c7196d92926e150` | `f6711602c6a0b741` | `a019755551577335` | `398b8d0ef397edba` |
| Archiv-18 | 155 | `58e03096fe3b22cd` | `d0d4c90fe9ae4fe4` | `bd191cbee2ba7ffb` | `e0f03be0a1559ff1` |
| Archiv-19 | 511 | `11ec5f6758a8a84a` | `15f28e182687a2bf` | `341d9c0de3e4c523` | `cad0f2f70db9a00c` |
| Archiv-20 | 76 | `fa34ca3b852e8b99` | `b118db9c0660bf8e` | `2d24d3fa36fb49ab` | `e59ed9392bc6f444` |
| Archiv-21 | 119 | `792c5ca86ad75419` | `647c84511353b8e6` | `cf7026516e816705` | `2acbb791947287ba` |
| Archiv-22 | 241 | `8768a35e16c52c1c` | `b7b277d86d77494b` | `509276ea7460909d` | `237490651b67270c` |
| Archiv-23 | 315 | `f155f8a602645541` | `afdecbf3ce5b0047` | `f7d6c617519c2b6e` | `4cada5c816adba0b` |
| Archiv-24 | 368 | `a21f22e44195f101` | `bf92c1700d67b9fe` | `99b75defd3d26968` | `a2633d79c8aa09ec` |
| Archiv-25 | 135 | `c2df118cf1244726` | `985933dab612aa2e` | `b321ee5f19d156e5` | `79960937e34cff46` |
| Archiv-26 | 279 | `bcb367159172d915` | `1ee3c0d5cb7bd835` | `ae5162df3938deab` | `0b131780c095218b` |
| hall-spheres | 1.800 | `78a4ec091b5fc709` | `075a338cedb72f17` | `4b67e6bb34f6418f` | `669cf1ebe0869330` |
| Stadt-ruhe | 120 | `4639df4734530c99` | `21224104f497cfac` | `4639df4734530c99` | `21224104f497cfac` |
| Stadt-F1 | 600 | `96f99883a46386e9` | `d83f0b1bcb5f31bf` | `af3e2d86f15dba22` | `50d6d5af36dfe9bf` |
| Stadt-F2 | 900 | `c1b0156b3e0e7755` | `9ff8df3912d3cf38` | `a9681854a0d1ff37` | `adf34000648a9db9` |
| Stadt-F3 | 900 | `5812e6bdc2fec980` | `b6e55f85ff16d270` | `b211a1d279c9b205` | `2ba019c27f7b3289` |
| Stadt-F4 | 931 / 1.111 | `4a0e44d8dae25786` | `25440cffdb13035e` | `8b77511ecf750c63` | `a4ec5e8bf01ab086` |
| Stadt-F5 | 900 | `547187047a4676cc` | `272760356345ac0a` | `b76d166b50f65e8a` | `99165cd165198ba6` |
| Stadt-F6 | 900 | `5aec6b38837a0cee` | `68c4253022dabf7f` | `59cf1c20f81b2682` | `3eeda9b89622e16d` |
| Schutt-hall-spheres | 1.800 | `c05156f27cd7cf46` | `f72f56de984687cf` | `a760d5838d5b0c2c` | `66ea2cd305f0dc5d` |
| Schutt-hall-roof-cuts | 600 | `66fc3e3f8819927a` | `ccd4da71112f6241` | `5c2307bf87d488ef` | `90651389bdfe3c1d` |
| Schutt-hall-roof | 240 | `7949fee892c46e27` | `eec20614ec709d75` | `a46f870386720626` | `4ca0893a6ab61479` |
| Schutt-sphere-burst | 600 | `00743fda31ce1eca` | `28aeb63104dda297` | `e2ff08929e281932` | `7f456b974ba3da24` |
<!-- /j-fallpruefsummen -->

Die Neu-Spalten zeigen die Endhashes der direkten seriellen Rechnung. Alle 42 Scalar- und alle 42 SIMD-Endhashes unterscheiden sich am jeweils gleichen Replayende von ihrer Ausgangsprüfsumme. Je SIMD-Art wurden 41 Aufzeichnungen neu gebunden. Die Wiederholungsprüfung vergleicht innerhalb des Schuttstands. [Scalar-Direktrechnung](rohdaten/abnahme/replays/referenzen-scalar-0t-1.json) · [SIMD-Direktrechnung](rohdaten/abnahme/replays/referenzen-simd-0t-1.json) · [Scalar-Aufzeichnungen](rohdaten/abnahme/replays/referenzen-scalar-0t-aufzeichnungen.json) · [SIMD-Aufzeichnungen](rohdaten/abnahme/replays/referenzen-simd-0t-aufzeichnungen.json)

Im ersten vollständig ausgelesenen Produkt-Worker-Wiedergabesatz stimmten alle 41 Endhashes mit den gebundenen Scalar-Aufzeichnungen bei null Zusatzthreads überein. Das Prüfmodul erfasste alle 26.130 `World.step()`-Berichte in Schrittfolge mit geschlossener Bilanz. Der getrennt wiederholte historische Kugellastfall endete beide Male mit `075a338cedb72f17`. Die Abläufe der neun Zusatzproben stimmten in den zwei seriellen Scalar-Browserläufen nach Abzug der Zeitmessungen überein. [Scalar-Wiedergaben](rohdaten/abnahme/replays/referenzen-scalar-0t-wiedergabe-2.json.gz) · [Kugellastprobe](rohdaten/abnahme/replays/referenzen-scalar-0t-druckprobe-2.json) · [Zusatzproben 1](rohdaten/abnahme/replays/referenzen-scalar-0t-schutt-probe-1.json.gz) · [Zusatzproben 2](rohdaten/abnahme/replays/referenzen-scalar-0t-schutt-probe-2.json.gz)


### Tatsächliche Produkt-Wiedergaben

Die Zählung prüft die gemeldete Schrittfolge gegen den jeweiligen Endschritt der gebundenen Aufzeichnung. Neu berechnete Fälle werden vor ihrer zweiten Ausführung bereits sichtbar. »Geprüft« erfordert Übereinstimmung des Endhashs und geschlossene Stoffbilanzen in allen Schritten. Der Kugellastfall läuft als separater zweiter Referenzlauf ohne Produktaufzeichnung.

<!-- j-auditstand -->
| SIMD-Art | Threads | Direkte Fälle | Neu gebunden / je Schritt geprüft | Geprüfte Wiedergabeschritte | Kugellast wiederholt | Zusatzproben |
|---|---:|---|---|---:|---|---|
| Scalar | 0 | [42](rohdaten/abnahme/replays/referenzen-scalar-0t-1.json) | [41](rohdaten/abnahme/replays/referenzen-scalar-0t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-scalar-0t-wiedergabe-2.json.gz) | 26.130 | [PASS](rohdaten/abnahme/replays/referenzen-scalar-0t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-scalar-0t-schutt-probe-2.json.gz) |
| Scalar | 1 | [42](rohdaten/abnahme/replays/referenzen-scalar-1t-1.json) | [41](rohdaten/abnahme/replays/referenzen-scalar-1t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-scalar-1t-wiedergabe-2.json.gz) | 26.130 | [PASS](rohdaten/abnahme/replays/referenzen-scalar-1t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-scalar-1t-schutt-probe-2.json.gz) |
| Scalar | 2 | [42](rohdaten/abnahme/replays/referenzen-scalar-2t-1.json) | [41](rohdaten/abnahme/replays/referenzen-scalar-2t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-scalar-2t-wiedergabe-2.json.gz) | 26.130 | [PASS](rohdaten/abnahme/replays/referenzen-scalar-2t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-scalar-2t-schutt-probe-2.json.gz) |
| Scalar | 4 | [42](rohdaten/abnahme/replays/referenzen-scalar-4t-1.json) | [41](rohdaten/abnahme/replays/referenzen-scalar-4t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-scalar-4t-wiedergabe-2.json.gz) | 26.130 | [PASS](rohdaten/abnahme/replays/referenzen-scalar-4t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-scalar-4t-schutt-probe-2.json.gz) |
| Scalar | 6 | [42](rohdaten/abnahme/replays/referenzen-scalar-6t-1.json) | [41](rohdaten/abnahme/replays/referenzen-scalar-6t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-scalar-6t-wiedergabe-2.json.gz) | 26.130 | [PASS](rohdaten/abnahme/replays/referenzen-scalar-6t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-scalar-6t-schutt-probe-2.json.gz) |
| SIMD | 0 | [42](rohdaten/abnahme/replays/referenzen-simd-0t-1.json) | [41](rohdaten/abnahme/replays/referenzen-simd-0t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-simd-0t-wiedergabe-2.json.gz) | 26.310 | [PASS](rohdaten/abnahme/replays/referenzen-simd-0t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-simd-0t-schutt-probe-2.json.gz) |
| SIMD | 1 | [42](rohdaten/abnahme/replays/referenzen-simd-1t-1.json) | [41](rohdaten/abnahme/replays/referenzen-simd-1t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-simd-1t-wiedergabe-2.json.gz) | 26.310 | [PASS](rohdaten/abnahme/replays/referenzen-simd-1t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-simd-1t-schutt-probe-2.json.gz) |
| SIMD | 2 | [42](rohdaten/abnahme/replays/referenzen-simd-2t-1.json) | [41](rohdaten/abnahme/replays/referenzen-simd-2t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-simd-2t-wiedergabe-2.json.gz) | 26.310 | [PASS](rohdaten/abnahme/replays/referenzen-simd-2t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-simd-2t-schutt-probe-2.json.gz) |
| SIMD | 4 | [42](rohdaten/abnahme/replays/referenzen-simd-4t-1.json) | [41](rohdaten/abnahme/replays/referenzen-simd-4t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-simd-4t-wiedergabe-2.json.gz) | 26.310 | [PASS](rohdaten/abnahme/replays/referenzen-simd-4t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-simd-4t-schutt-probe-2.json.gz) |
| SIMD | 6 | [42](rohdaten/abnahme/replays/referenzen-simd-6t-1.json) | [41](rohdaten/abnahme/replays/referenzen-simd-6t-aufzeichnungen.json) / [41](rohdaten/abnahme/replays/referenzen-simd-6t-wiedergabe-2.json.gz) | 26.310 | [PASS](rohdaten/abnahme/replays/referenzen-simd-6t-druckprobe-2.json) | [9 gleich](rohdaten/abnahme/replays/referenzen-simd-6t-schutt-probe-2.json.gz) |
<!-- /j-auditstand -->

Die ausgeführten Aufzeichnungen lieferten in allen zehn Spuren 41 von 41 passenden Endhashes und geschlossene Stoffkonten für jeden ausgegebenen Schritt. Der erste Browserlauf brach während der zweiten SIMD2-Zusatzprobe mit geschlossenem Seitenkontext ab. Die Fortsetzung ergänzte die ausstehenden Rohdaten. Der Endabgleich enthält 420 direkte Vergleiche, 410 verifizierte Produkt-Wiedergaben, zehn identische Druckwiederholungen, 180 Ausführungen der Zusatzproben und null Abweichungen. Die gesonderte Node-Reihe lieferte zusätzlich zwei übereinstimmende serielle Scalar-Ausführungen der neun Zusatzproben. [Erster Browserlauf](rohdaten/abnahme/replays/konsole.txt) · [Vollständiger Abgleich](rohdaten/abnahme/replays/abgleich.json) · [Node-Konsole](rohdaten/abnahme/replays-node/konsole.txt)
