# Harte Grenzen im Hestia-Kern

Basis ist die Zusammenführung 2 auf `a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf`. Die Abnahme gilt jeweils für die im Lauf gespeicherte WASM-SHA-256 und Threadzahl.

**Am 2. Dezember 2026 hielten alle gemessenen Schritte das Einheitenbudget und die Zellbilanz ein. Die Obergrenze für die gesamte Kernzeit wurde verfehlt.** Im Stoßtest blieben alle 20 Eingriffe erhalten. Von 147.432 geprüften Schritten überschritten 1.323 die Zeitgrenze. Das Maximum war 36,465 ms. Die schlechtesten Sekundenmittel mit SIMD und sechs Threads betrugen in F4 höchstens 3,039 ms, im Kugelfall 7,185 ms und bei den 600 Dachschnitten 4,056 ms je Schritt. [Zeitmatrix und Schrittdaten](rohdaten/performance/abnahme-rx/matrix.md) · [WASM-Identitäten](rohdaten/kern/abnahme/wasm.json)

## Eingriffe, Standprüfung und Freigabe

Der FIFO puffert Eingaben. Ein Angebot zählt einmal beim Eingang, eine Annahme einmal beim Beginn seiner Bearbeitung. Ein bereits begonnener Eingriff steht unter `editsInProgress`. `editsWaiting` zählt die noch nicht begonnenen Eingriffe. `oldestEditWaitSteps` misst deren Alter. Aufpralle können weitere Geländeeingriffe in dieselbe Schlange stellen. Die Aufzeichnung weist die externen Eingaben gesondert aus.

| Schritt im Stoßtest, erster SIMD6-Endlauf | Angeboten | Angenommen | Wartend | In Arbeit | Ältestes wartendes Angebot in Schritten | Einheiten | In diesem Schritt entfernte Zellen |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 20 | 1 | 19 | 1 | 1 | 3.000 | 0 |
| 2 | 0 | 0 | 19 | 1 | 2 | 6.000 | 1.280 |
| 38 | 0 | 0 | 1 | 1 | 38 | 6.000 | 10 |
| 39 | 0 | 1 | 0 | 1 | 0 | 6.000 | 710 |
| 41 | 0 | 0 | 0 | 0 | 0 | 6.000 | 717 |

Die letzte der 20 Kugeln beginnt in Schritt 39 und endet in Schritt 41. Bis Schritt 600 wurden einschließlich späterer Aufpralle 61 von 61 Angeboten angenommen. Auch der einzelne Radius-16-Eingriff ist teilbar. A2 benötigt für ihn keine Ausnahme. [Einzellauf und Aufzeichnung](rohdaten/performance/abnahme-rx/sphere-burst/simd-6t-1.json)

Der Kern scannt betroffene Zellen und bereitet Blockkollider in Scheiben vor. Erst mit der Übernahme einer vorbereiteten Teilmenge wechseln Gelände und Kollision zusammen. Unterbrochene Suchläufe behalten Saatzellen, lokale Labels, Komponenten und den Stand der geometrischen Prüfung. Die Freigabe ordnet abgetrennte Teile nach Ablösealter, quadriertem Abstand zum Eingriff und Position in Z/Y/X-Reihenfolge. Der Körper übernimmt seine Zellen erst, wenn Form, Masseneigenschaften und Geländeblöcke vorbereitet sind.

Der vollständige Kollideraufbau für einen Block kostet 650 Einheiten. Reicht das zulässige Budget dafür grundsätzlich nicht, baut der Kern die Form räumlich in 50 Abschnitten zu je 13 Einheiten auf. Hinzukommende Rückführungszellen haben weitere Abschnitte. Einen vorhandenen Nahtübergang kann der Kern ebenfalls in 50 Abschnitten bearbeiten. Fehlt der Nachbar oder die Form, endet die Prüfung nach 13 Einheiten. Bei Änderungen am Ausgangsblock oder seinen Nahtpartnern verwirft der Kern den veralteten Zwischenstand. Die Tests vergleichen auch die resultierenden Rapier-Flächen bei 250 und 500 Einheiten mit dem vollständigen Aufbau.

Bei Körpern ab 20.000 Zellen darf die Aufprallbruchplanung höchstens 4.000 der verfügbaren Einheiten je Schritt nutzen. Kleinere Eingabebudgets bleiben vollständig nutzbar. Die getrennte Übergabe eines fertig geplanten Bruchs behält ihren eigenen Kostenansatz. Die nativen Gegenproben umfassen das 100.352-Zellen-Dach und das Haus mit kleineren Fragmenten. [Regressionsläufe](rohdaten/kern/abnahme/rx-native.txt)

Für Körperbruch und Rückführung steht bei konkurrierender Arbeit jeweils ein Sechstel der verfügbaren Einheiten bereit. Ungenutzte Einheiten stehen in demselben Schritt anderen Arbeiten zur Verfügung. `oldestPlanWaitSteps` berücksichtigt laufende, vorgemerkte und aus Aufprallen entstandene Pläne. Die logischen Einheiten bestimmen die Reihenfolge. Die gemessene Wandzeit beeinflusst sie nicht.

Im ersten SIMD6-Endlauf für F4 arbeiteten Körperbruch und Rückführung in 692 Schritten gemeinsam, während Eingriffe, Schaden oder Freigaben anstanden. In Schritt 303 verbrauchten sie 500 bzw. 302 Einheiten. Der älteste Plan war in Schritt 968 bereits 647 Schritte alt. Im Kugelfall wurden in Schritt 1.302 sogar 1.292 Schritte Wartezeit gemeldet. Die reservierte Arbeitszeit garantiert einer langen Folge von Plänen keine kurze Gesamtlatenz. [F4-Schrittfolge](rohdaten/performance/abnahme-rx/F4/simd-6t-1.steps.json.gz) · [Kugelfall-Schrittfolge](rohdaten/performance/abnahme-rx/hall-spheres/simd-6t-1.steps.json.gz)

Beim Laden verwendet der Produkt-Worker denselben Prüfer wie die synchronen Konstruktoren. Er bereitet Saatzellen, Strukturregionen, Standprüfung, gegebenenfalls Einregelung, Kollider und Nähte in Scheiben von höchstens 768 Einheiten vor. Dazwischen gibt er die Worker-Ereignisschleife frei. Erst nach gültiger Prüfung und vollständigem Aufbau veröffentlicht er die Szene. Eingabedekodierung und Terrain-Erzeugung laufen davor, die Ausgabe des ersten Schnappschusses danach. Der erste Rapier-Aufruf ist atomar. Die Ready-Diagnose erfasst die Dauer der Eingabevorbereitung und des Rapier-Aufrufs separat.

| Szene, erster SIMD6-Endlauf | Ladescheiben | Max. Einheiten je Scheibe | Längste Scheibe | Eingabedekodierung und Vorbereitung vor den Scheiben | Standprüfung kumuliert | Ladezeit einschließlich Freigabe der Ereignisschleife |
|---|---:|---:|---:|---:|---:|---:|
| Stadt F4 | 3.262 | 768 | 8,865 ms | 314,845 ms | 397,680 ms | 1.207,130 ms |
| Hallendachsprengung | 459 | 768 | 5,660 ms | 11,975 ms | 68,505 ms | 134,000 ms |

Die Stadt-Eingabevorbereitung bleibt damit ein langer Aufruf vor dem ersten Simulationsschritt. Die begrenzte Standprüfung löst diesen Teil des Szenenstarts nicht. [F4-Ladediagnose](rohdaten/performance/abnahme-rx/F4/simd-6t-1.json) · [Hallendach-Ladediagnose](rohdaten/performance/abnahme-rx/hall-roof/simd-6t-1.json)

## Partikel und verlorene Zellen

Bei fehlendem Körperplatz bleibt ein Teil zunächst Gelände. Nach der Wartefrist von 60 Schritten, bei größeren Teilen 180 Schritten, darf es in Pakete mit höchstens 64 Zellen zerfallen. Für die atomare Übergabe zu große Geländekomponenten benutzen nach 180 Schritten denselben Ausweg. Die tatsächliche Zellzahl bleibt erhalten. Der Kern gruppiert jedes Paket nach Stoff und liefert Zellzahl, Stoffkennung, Schwerpunkt und Geschwindigkeit. Der Renderer verwendet die Stofffarbe der Szene.

Die sichtbare Stadtprüfung verfolgte ein Partikel mit sieben Asphaltzellen durch Kern, Worker und Canvas. In Schritt 123 kam Kernstoff 14 als Szenenpalette 6 an. Der Renderer zeichnete mit `#374248`. Am Pixel (1393, 434) wurde RGBA (54, 66, 72, 220) gelesen. [Messdaten](rohdaten/referenzen/g6-abnahme/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikelmaterial.json) · [Gerendertes Partikelbild](rohdaten/referenzen/g6-abnahme/browser/hard-limits-scenery-Stadtblock-Partikelmaterial-im-Canvas/partikel-canvas.png)

Jede implizite Entfernung erscheint unter `implicitLosses` mit Grund (`returnRemnant` oder `belowFloor`), Körperkennung, Weltposition in Metern, Stoffkennung, Zellzahl und Masse. Gleichartige Zellen desselben abgehenden Körpers dürfen ein gemeinsames Ereignis am Schwerpunkt bilden. Der Schrittvergleich summiert die Ereignisse gegen den eigenen Verlustbestand. Die vollständige Bilanz ist Anfangsbestand = Gelände + Körper + Partikel + direkte Entfernung + impliziter Verlust + Haufenvorrat.

| Reales Ereignis, jeweils erster SIMD6-Endlauf | Schritt | Körper / Stoff | Ort in m (X, Y, Z) | Zellen | kg |
|---|---:|---|---|---:|---:|
| F4, unter die Bodenplatte gelangt | 253 | 104 / 9 | 38,814 / −2,570 / 35,594 | 522 | 2.446,875 |
| 20 Kugeln, Rest bei der Rückführung | 210 | 34 / 5 | 11,745 / 5,038 / 5,137 | 10 | 35,15625 |

[F4-Rohdaten](rohdaten/performance/abnahme-rx/F4/simd-6t-1.steps.json.gz) · [Stoßtest-Rohdaten](rohdaten/performance/abnahme-rx/sphere-burst/simd-6t-1.steps.json.gz)

Kann ein vorbereiteter Körperbruch selbst mit einer ganzen Arbeitsscheibe nicht auf einmal übergeben werden, bleibt sein Restbestand im Körperkonto. Der Schrittbericht schlüsselt ihn unter `pendingImpactCells` und `pendingImpactMassKg` auf. Die Rückführung bereitet zunächst Seiten, Materialänderungen und Kollision vor. Eine zu große Rückführungsgruppe wird von unten nach oben auf tragfähige Teilgruppen geprüft. Ein Körper, der auch einzeln nicht hineinpasst, bleibt beim Physikkern. Andere rückführbare Gruppen können weiterarbeiten.

## Unterwegs nachgewiesene Fehler

| Versuch | Beobachtung | Korrektur und Nachweis |
|---|---|---|
| 20 Kugeln mit Radius 16 | In beiden SIMD-Bauarten führte derselbe veraltete Kontakt in Schritt 271 zum Abbruch. Rapier hatte den Kollider bereits entfernt und bereinigte die Kontaktkante erst im nächsten Physikschritt. | Die Rückführung prüft, ob die Kontaktpartner noch existieren. Serieller und Sechs-Worker-SIMD-Prüfbau erreichten Schritt 600 mit identischer Prüfsumme und 26 durch Ereignisse erklärten Verlustzellen. [Fehler und Gegenprobe](rohdaten/kern/simd-stossfehler.json) |
| Bild- und Klickkontrolle | Lagune veröffentlichte nur 212 von 2.553 Belegungsblöcken, Wüste keinen ihrer 5.395. Die Zellbestände im Kern waren korrekt. Im sichtbaren Bild fehlte das Gelände unter dem Klick. | Beide Massenimporte pflegen beim Schreiben der Materialplätze auch ihre Belegungsbits. Der Vergleich mit den Basisbytes prüft die veröffentlichten Indizes und alle Bits. [Fehlerdaten](rohdaten/referenzen/g6-candidate2/terrain-initial.ndjson) · [Gegenprobe](rohdaten/referenzen/g6-lieferstand/terrain-initial.json) |
| Nominelle Kolliderkosten | Eine ganze Blockoperation mit dem Nominalsatz 650 konnte bei dichter Rückführung nur die 500 Einheiten der Teilscheibe belasten. In F4 SIMD6, Wiederholung 1, wurden in den Schritten 363 und 364 insgesamt je 3.000 Einheiten und jeweils 500 für die Rückführung verbucht. Die alte Diagnose zählt die ausgeführten Blockoperationen nicht separat. | Bei gleicher Eingabe und gleicher Gesamtsumme von 3.000 gehen in beiden Schritten jetzt jeweils 650 Einheiten an eine vollständige Kollideroperation. Die Übernahme folgt gesondert in Schritt 365 mit 93 Einheiten. [Vorher](rohdaten/performance/endstand-rx/F4/simd-6t-1.steps.json.gz) · [Nachher](rohdaten/performance/abnahme-rx/F4/simd-6t-1.steps.json.gz) |

## Containerstapel F5 ohne SIMD

Auf der Basis waren ab Schritt 280 bis einschließlich 900 durchgehend 83 von 86 Körpern wach, bei seit Schritt 140 leerer Freigabewarteschlange. Die erneute Wiedergabe mit der aufgezeichneten Scalar-WASM-Datei erreichte denselben Endhash `7ea76e537be85044`. In Schritt 900 meldete sie 79 ruhige und vier bewegte wache Körper, 286 wache Kontaktpaare und 1.700 Solver-Kontaktpunkte. Bei 72 wachen Körpern lag der Schlafzähler bereits bei mindestens 0,5 s, bei zehn unter 0,125 s, darunter vier mit Zählerstand null. Rapier prüft die Bewegung der Kollisionshülle und schläft eine Kontaktinsel erst ein, wenn alle Mitglieder gleichzeitig schlafberechtigt sind. Damit können einzelne weiter bewegte Fragmente ihre ruhigen Kontaktpartner wach halten. Welcher einzelne Kontakt die jeweilige Korrektur auslöst, ist im Export offen. Beide SIMD-Basisläufe schliefen ab Schritt 319. [Scalar-Verlauf](../../phase-3/3.3/faelle/F5/rx/scalar-1.json) · [Integration 2](../../integration-2/rohdaten/stadt/F5/scalar-0t-1.json) · [Timer und Kontaktzahlen der Wiederholung](rohdaten/F5-basis.json)

## Vergleich auf der RX 7900 XTX

**G1 ist verfehlt.** Im sichtbaren Chrome 158.0.8127.89 auf der RX 7900 XTX beendeten alle 120 Pflichtläufe und alle zwölf zusätzlichen Hallendachläufe ihre Schrittfolge. Von 144.552 Pflichtschritten überschritten 1.323 die Grenze von 16,7 ms. Alle 2.880 zusätzlichen Schritte blieben darunter. In allen Langschritten war die Physikphase der größte gemessene Teilwert. Den Höchstwert erreichte der serielle Scalar-Kugelfall in Wiederholung 2, Schritt 1.687, mit 36,465 ms. Die Physikphase dauerte dort 35,725 ms, davon 34,125 ms im Rapier-Aufruf. [Alle Langschritte mit Teilzeiten als CSV](rohdaten/performance/abnahme-rx/langschritte.csv) · [Laufmatrix mit Rohdaten](rohdaten/performance/abnahme-rx/matrix.md)

**G2 ist im Messwert erfüllt.** Alle neun schlechtesten Sekundenmittel liegen unter 8 ms. **G3 und G4 sind erfüllt.** Alle 147.432 erfassten Schritte hielten ihre jeweils verfügbare Einheitenzahl ein. Das absolute Maximum betrug 6.000. Die Zell- und Massenkonten stimmen in jedem Schritt einschließlich 8.946 durch Ereignisse erklärter Verlustzellen mit 37.898,4375 kg über alle Wiederholungen.

| Szene, je drei Läufe pro Bauart | Scalar seriell max. ms | SIMD seriell max. ms | Scalar 6 Threads max. ms | SIMD 6 Threads max. ms | Schritte >16,7 ms | Geprüfte Schritte | Schlechteste Sekunde SIMD6 je Lauf, ms/Schritt |
|---|---:|---:|---:|---:|---:|---:|---|
| F1 | 18,475 | 16,425 | 23,940 | 18,310 | 6 | 7.200 | – |
| F2 | 17,630 | 16,775 | 19,110 | 14,955 | 4 | 10.800 | – |
| F3 | 17,990 | 16,580 | 22,745 | 17,120 | 5 | 10.800 | – |
| F4 · Viadukt | 20,390 | 16,785 | 24,325 | 18,285 | 8 | 14.952 | 3,039 / 2,650 / 3,013 |
| F5 · Containerstapel | 18,115 | 16,480 | 21,095 | 14,720 | 4 | 10.800 | – |
| F6 | 16,560 | 14,110 | 21,110 | 22,115 | 3 | 10.800 | – |
| Kugelfall | 36,465 | 22,635 | 28,305 | 23,820 | 118 | 21.600 | 5,663 / 7,185 / 5,724 |
| 600 Dachschnitte | 9,280 | 10,830 | 9,340 | 9,080 | 0 | 7.200 | 4,056 / 4,049 / 3,727 |
| 20 Kugeln mit Radius 16 | 18,980 | 21,950 | 14,595 | 13,180 | 6 | 7.200 | – |
| Haufen 800 | 26,520 | 26,045 | 17,670 | 28,715 | 1.169 | 43.200 | – |
| Hallendachsprengung, Zusatzlauf | 10,470 | 11,650 | 12,575 | 12,035 | 0 | 2.880 | – |

Die unabhängige Auswertung der Kolliderzähler fand in 4.920 Schritten mit Kolliderarbeit 13.794 abgeschlossene vollständige Operationen. Die zugehörigen 8.966.100 Einheiten entsprechen exakt 650 je Operation. Es gab in keinem Schritt eine Unterbuchung gegenüber diesem Satz. In F4 entfielen 939.900 Einheiten auf 1.446 vollständige Operationen. Die nativen Kleinbudgettests prüfen zusätzlich die räumlich unterteilten Operationen. [Maschinenlesbarer Abgleich](rohdaten/performance/abnahme-rx/matrix.json)

Der in der Zusammenführung genannte Richtwert für einen ruhigen Rechner beträgt höchstens 15 % Fremdlast. Von den 132 Läufen überlappten 124 mindestens eine höhere Probe. Die 511 Hostproben reichten von 4,41 % bis 47,54 %, bei einem Mittel von 18,21 %. Die Zeitabnahme unter durchgehend ruhiger Hostlast bleibt offen. [Hostproben](rohdaten/performance/abnahme-rx/host.jsonl) · [Chrome-Protokoll](rohdaten/performance/abnahme-rx/playwright-console.txt)

Die Messung verwendet den sichtbaren Chrome und den echten WebGPU-Adapter. Der Kern läuft im Produkt-Worker. Eine rollende Sekunde umfasst 60 Simulationsschritte. Teilzeiten wie Freigabe und Körperbildung überlappen sich. [Messmethode und Basisläufe](rohdaten/performance/README.md)

Der Stoßtest bietet alle 20 Kugeln in Schritt 1 mit Radius 16 und Impuls 2 an. Für die Mittelpunkte verwendet er die ersten 20 Rasterpositionen des Hallen-Kugelfalls. Der historische Fehlerbericht legt die Mittelpunkte nicht fest. Haufen 800 läuft über 3.600 Schritte. Die erste Bewegung ist der erste Bericht mit mindestens einem bewegten Körper. F4 hat einen festen Vergleichspunkt in Schritt 900 sowie einen getrennten Endpunkt nach dem Einschlafen. Die Hallendachsprengung mit einem Eingriff und die 600 einzelnen Dachschnitte sind getrennte Fälle.

Der gemessene Zeitrest `totalMs − physicsMs` lag in **allen 147.432 Schritten unter 16,7 ms**. Sein Maximum betrug 13,150 ms in F3, SIMD6, Wiederholung 2, Schritt 36. Von 13,170 ms gesamt entfielen dort 0,020 ms auf Rapier und 13,140 ms auf die Schadensphase. Im zusätzlichen Hallendachfall lag der größte Rest bei 11,945 ms. Die Aufprallbruchplanung erreichte bei diesem Fall höchstens 9,245 ms gegenüber 17,550 ms im vorherigen Stand. Der Zeitrest enthält die umgebende Kernarbeit, Messaufwand und mögliche Laufzeitunterbrechungen. [Auswertung aller Schritte](rohdaten/performance/abnahme-rx/matrix.md)

### Erste Bewegung und Partikelanteil

| Szene, SIMD mit 6 Threads | Erste Bewegung vorher → nachher | Verschiebung | Vergleichspunkt | Kumulierte Fragmentzellen als Partikel vorher → nachher | Aktueller Partikelbestand / Anfangszellen vorher → nachher |
|---|---:|---:|---|---:|---:|
| Viadukt F4 | 49 → 110 | +61 Schritte | Schritt 900 | 14,7266 % → 18,3045 % | 0,9871 % → 1,0151 % |
| Viadukt F4 | 49 → 110 | +61 Schritte | jeweiliges Ende, 1.111 → 1.381 | 14,7266 % → 22,4404 % | 0,9872 % → 1,4178 % |
| Kugelfall | 2 → 2 | 0 Schritte | Schritt 1.800 | 50,3209 % → 28,5697 % | 23,2952 % → 3,4794 % |
| Hallendachsprengung | 15 → 82 | +67 Schritte | Schritt 240 | – | – |

Bei den 600 fortlaufenden Dachschnitten trat in allen drei SIMD6-Läufen bis einschließlich Schritt 600 weder eine Freigabe noch eine erste Körperbewegung auf. [Einzelne Dachschnitte](rohdaten/performance/abnahme-rx/matrix.md)

Für den kumulierten Anteil zählt der Kern die Partikelzellen aus Geländeablösungen und Aufprallbrüchen bezogen auf alle dabei verarbeiteten Fragmentzellen. In F4 sind es bei Schritt 900 jetzt 29.729 von 162.414 gegenüber früher 28.884 von 196.135. Im Kugelfall sind es 4.810 von 16.836 gegenüber 33.631 von 66.833. Zu einer gegebenen Zeit vorhandene Partikel können zusätzlich aus anderen Quellen wie direkten Aufprallabsplitterungen stammen. [Basis](rohdaten/performance/base-rx) · [F4](rohdaten/performance/abnahme-rx/F4/simd-6t-1.json) · [Kugelfall](rohdaten/performance/abnahme-rx/hall-spheres/simd-6t-1.json) · [Hallendach](rohdaten/performance/abnahme-rx/hall-roof/simd-6t-1.json)

### Zeitliche Gegenversuche vor dem Endstand

| Stand | Vergleich bei gleichem Eingabeplan | Beobachtung |
|---|---|---|
| Nach den ersten Budgetänderungen | 132 Versuche, davon 126 mit Enddaten | Sechs SIMD-Abbrüche beim Kugelstoß. F4 und weitere Stadtfälle zeigten noch Langschritte in der eigenen Standprüfung. [Matrix](rohdaten/performance/candidate-rx/matrix.md) |
| Mit korrigierten Kontakten, Terrain und getrennter erster Aktivierung | Alle 132 Läufe mit Enddaten | Alle 148.692 Schritte hielten Einheiten und Bilanz ein. In 1.280 Schritten wurde die Zeitgrenze überschritten. Der Kugelfall erreichte im schlechtesten SIMD6-Fenster 8,400 / 7,304 / 7,016 ms. In F4 allein kostete die Zusammenhangssuche in Schritt 85 wiederholt über 17 ms. [Matrix](rohdaten/performance/lieferstand-rx/matrix.md) |
| Kleinere Suchportion bei ruhender Stadt, zwei Körper beim ersten Aktivieren eines Bauwerks | Drei SIMD6-Läufe in F4 und drei im Kugelfall | In F4 sank das Maximum der Zusammenhangssuche auf 4,585 bis 6,535 ms, alle drei Läufe blieben unter 16,7 ms. Im Kugelfall erreichte das schlechteste Fenster 8,226 / 7,992 / 7,485 ms. Im ersten Fenster entfielen im Mittel 7,034 ms auf die Physikphase einschließlich der kernseitigen Kontakt- und Kollisionsprüfungen. [Einzelläufe](rohdaten/performance/pruefung-zeitfenster/matrix.md) |

Der Endstand behält die kleinere Suchportion für ruhendes Landschaftsgelände einschließlich Stadtblock bei. Bei Landschaften wird die erste Aktivierung auf einen folgenden Schritt und zunächst einen Körper begrenzt. Testbauwerke dürfen vorbereitete Körper wieder im Entdeckungsschritt freigeben, sofern deren Arbeit vollständig in die verbleibenden Einheiten passt. Die erste Gruppe umfasst dort höchstens zwei Körper. Damit lässt sich die frühere, gemessene Bauwerksfreigabe mit der neuen Begrenzung der städtischen Zusammenhangssuche kombinieren.

## Bezugsprüfsummen und Wiedergabe

**G5 ist erfüllt.** Die 31 bisherigen Fälle und die sieben Stadtfälle wurden auf den vier ausgelieferten WASM-Dateien geprüft. Jede SIMD-Art lief seriell und mit 1, 2, 4 und 6 Threads, jede Kombination zweimal. Innerhalb jeder SIMD-Art stimmen alle fünf Threadzahlen und beide Wiederholungen überein. Alle 380 Endprüfsummen haben sich gegenüber Zusammenführung 2 geändert. [Vollständiger Abgleich je Threadzahl](rohdaten/referenzen/g5-abnahme/abgleich.json)

Von den 760 Ausführungen waren 370 Wiedergaben einer neu gebundenen Aufzeichnung im frischen Produkt-Worker. Beim E8-Kugellastfall liefen Erst- und Zweitversuch mit dem ursprünglichen Lastwerkzeug. Die Serien enthalten die aufgezeichneten Befehle, Bautyp, WASM-Identität und Endprüfsumme. [Aufzeichnungen für SIMD mit sechs Threads](rohdaten/referenzen/g5-abnahme/referenzen-simd-6t-aufzeichnungen.json) · [Wiedergaben](rohdaten/referenzen/g5-abnahme/referenzen-simd-6t-wiedergabe-2.json) · [Zweiter E8-Versuch](rohdaten/referenzen/g5-abnahme/referenzen-simd-6t-druckprobe-2.json) · [Alle Bauarten](rohdaten/referenzen/g5-abnahme)

Die Tabelle vergleicht dieselben historischen Endschritte. Bei F4 endete der Integrationslauf ohne SIMD in Schritt 931, mit SIMD in Schritt 1.111. Der feste Vergleichspunkt in Schritt 900 ergibt ohne SIMD `3f1b36bed6646145` → `9004fcf91121718d`, mit SIMD `8307ca3ec731013b` → `5bbd7c592ed7ac76`. Für den Anteil der Partikel am tatsächlichen Ruheende läuft der neue SIMD6-Zeitversuch darüber hinaus bis Schritt 1.381. Die neue Stadt-Ruhereferenz in Schritt 120 wird zugleich von der nativen Prüfung, Node und beiden sichtbaren Browserfällen bestätigt. [Native Prüfung](rohdaten/referenzen/g5-abnahme/native-stadt-ruhe.txt) · [Node](rohdaten/referenzen/g5-abnahme/wasm-city.ndjson) · [Sichtbarer Chrome](rohdaten/referenzen/g5-abnahme/stadt-ruhe-consumer)

| Fall | Endschritt (Scalar / SIMD bei Abweichung) | Scalar alt | Scalar neu | SIMD alt | SIMD neu |
|---|---:|---|---|---|---|
| 3.2-1-halle | 1320 | `e7bd4f5b53f560cf` | `378f7e0ab848c79f` | `5c7f82fcc2a79077` | `6bef6d819879c281` |
| 3.2-2-turm | 1320 | `bc38088b77900208` | `285a4979d9283370` | `fecc8aaccf411003` | `d3b3bc42aef636fc` |
| 3.2-3-haus | 3600 | `b0b33d614ba1b8a2` | `44635fda83287cc5` | `4d5529fd9ff0a757` | `a1214737dadde60e` |
| 3.2-4-sprengplatz | 3481 | `688fe0ad44fdbf1e` | `02e71ac554b441ef` | `d7d1c2829af59dd3` | `dc2f0955d3826794` |
| Archiv-1 | 907 | `9d1ea3093ec3166a` | `774ae6835558b814` | `9d1ea3093ec3166a` | `774ae6835558b814` |
| Archiv-2 | 570 | `a58bce174db140a8` | `9efbff2785221c5e` | `f9113d9b138984f1` | `0b11509ab0e2088b` |
| Archiv-3 | 919 | `0127a884fa339114` | `4f7a70493b9a9516` | `0127a884fa339114` | `4f7a70493b9a9516` |
| Archiv-4 | 580 | `0591005e41652170` | `0b27422f2a14b46c` | `e53226403f1f8730` | `358423c5fe63cc94` |
| Archiv-5 | 226 | `51a473c77d21b07d` | `04f827b50ba4f22a` | `12350e97aaea990a` | `7f779de358326fc6` |
| Archiv-6 | 46 | `6bfd79d79f520eac` | `6fed2e5e9a5582f6` | `276e2817c986cb40` | `a97015ce0a35f0de` |
| Archiv-7 | 155 | `c3b643c6faeade16` | `ec84807c5fcd46bc` | `a701bad011865123` | `5ebc4c3d151ba6ce` |
| Archiv-8 | 511 | `a0d213e6dfb1db65` | `c9834cb7476758b3` | `224d516e4fad31f3` | `66d0d94dc7c87c2b` |
| Archiv-9 | 76 | `fed211b361dcd70f` | `0a234bad7c9f1b74` | `fed211b361dcd70f` | `b1aec0102e9c4bc9` |
| Archiv-10 | 119 | `3575db2adda2b002` | `5c5d3177c917231a` | `6002d1ecccf44147` | `255a6f27de1e7716` |
| Archiv-11 | 241 | `c11686659e8bc7b7` | `3c0bcd4d78da17b5` | `b37b5bff58d8ae91` | `4de9ed89091218b1` |
| Archiv-12 | 315 | `e42c74d3502dfe98` | `0aeab90fcb2e6268` | `211d5e98ade296a1` | `de4da0bc76f397eb` |
| Archiv-13 | 368 | `585e92ae30ec54ce` | `6c60c7345f23f1b3` | `406cceabef56b1ce` | `976802d06533594a` |
| Archiv-14 | 135 | `e830e5ae8afe29e0` | `ebee4c24b96a830a` | `89ce390c547c468c` | `3f2e171ca7f57d6d` |
| Archiv-15 | 279 | `b49611a49ff3ea61` | `cb592811b2fcca38` | `b3b21cd0067a3677` | `2ebf78cf0f909100` |
| Archiv-16 | 226 | `51a473c77d21b07d` | `04f827b50ba4f22a` | `12350e97aaea990a` | `7f779de358326fc6` |
| Archiv-17 | 46 | `6bfd79d79f520eac` | `6fed2e5e9a5582f6` | `276e2817c986cb40` | `a97015ce0a35f0de` |
| Archiv-18 | 155 | `c3b643c6faeade16` | `ec84807c5fcd46bc` | `a701bad011865123` | `5ebc4c3d151ba6ce` |
| Archiv-19 | 511 | `a0d213e6dfb1db65` | `c9834cb7476758b3` | `224d516e4fad31f3` | `66d0d94dc7c87c2b` |
| Archiv-20 | 76 | `fed211b361dcd70f` | `0a234bad7c9f1b74` | `fed211b361dcd70f` | `b1aec0102e9c4bc9` |
| Archiv-21 | 119 | `3575db2adda2b002` | `5c5d3177c917231a` | `6002d1ecccf44147` | `255a6f27de1e7716` |
| Archiv-22 | 241 | `c11686659e8bc7b7` | `3c0bcd4d78da17b5` | `b37b5bff58d8ae91` | `4de9ed89091218b1` |
| Archiv-23 | 315 | `e42c74d3502dfe98` | `0aeab90fcb2e6268` | `211d5e98ade296a1` | `de4da0bc76f397eb` |
| Archiv-24 | 368 | `585e92ae30ec54ce` | `6c60c7345f23f1b3` | `406cceabef56b1ce` | `976802d06533594a` |
| Archiv-25 | 135 | `e830e5ae8afe29e0` | `ebee4c24b96a830a` | `89ce390c547c468c` | `3f2e171ca7f57d6d` |
| Archiv-26 | 279 | `b49611a49ff3ea61` | `cb592811b2fcca38` | `b3b21cd0067a3677` | `2ebf78cf0f909100` |
| hall-spheres | 1800 | `dba8cf55d2eee0b0` | `b4b3139c8997445a` | `56158ea3a33131c3` | `e6e398bf4e4324e1` |
| Stadt-ruhe | 120 | `6f76970cfcf45fd7` | `7fd9c552ee0ef1b9` | `6f76970cfcf45fd7` | `7fd9c552ee0ef1b9` |
| Stadt-F1 | 600 | `722bea622a69ad52` | `dee98c0c758ad486` | `d0c961354dbcf915` | `d7747e8babad596e` |
| Stadt-F2 | 900 | `ef2ee1c1780589d3` | `45c1117034e8a3f8` | `238ce9d3f02f427d` | `89d2e6aae5d195d5` |
| Stadt-F3 | 900 | `d8c1f8636aacff8b` | `1217102a566038e3` | `6af1eb1b0efea21e` | `a4fe8a109d554c59` |
| Stadt-F4 | 931 / 1111 | `ee13dc00ec2d9393` | `0bec027e2fae6d72` | `e3f714c2ae4ca55e` | `ea805e44c9d0790c` |
| Stadt-F5 | 900 | `7ea76e537be85044` | `3ee6af553f1e7db1` | `b20be0270e06ac0a` | `4a7310e4dba3f00a` |
| Stadt-F6 | 900 | `cc045e7ce39f5092` | `a6899bfbd83f840d` | `f8071bb6f70b1244` | `94ea94b2de45e86f` |

## Gegenprüfung der Szenen und Beleuchtung

Auf den vier ausgelieferten WASM-Dateien wurden zwölf Galerieansichten und alle 21 Produktprüfungen erfolgreich ausgeführt. Der Vergleich enthält auch Bildabweichungen gegenüber der Zusammenführung 2. [Pixel-, Zeit- und Eingriffsdaten](rohdaten/referenzen/g6-abnahme/abgleich.json) · [Exakte Startbelegung](rohdaten/referenzen/g6-abnahme/terrain-initial.json)

| Kontrolle | Ergebnis auf der RX |
|---|---|
| Lagune | Die sechs 1080p-Farbbilder und ihre Masken stimmen pixelgenau mit der Basis überein. Die größte absolute Änderung beim GPU-p95 beträgt 2,049 ms. Der reale Klick traf die Zelle (95, 38, 335). Der Kern nahm den Eingriff in Schritt 2 entgegen und entfernte 4.935 Zellen über die Schritte 3–7. |
| Wüste | Alle sechs Masken stimmen mit der Basis überein. Frühe Farbaufnahmen unterscheiden sich um 0–624 Pixel. Beide Bilder im Stillstand unterscheiden sich jeweils um 176 Pixel von der Basis. Der Sandklick traf (213, 41, 180). Auf das Angebot in Schritt 400 folgten 6.213 entfernte Zellen in Schritt 401–408 und 1.381 geänderte Bildpunkte im untersuchten Ausschnitt. |
| Sprengplatz | Der gleich getaktete Kugelversuch ergab seriell und mit sechs Threads 4.992 entfernte Zellen sowie den Endhash `44d48af3c1a6bd90`. Die vier Bilder stimmen zwischen den beiden SIMD-Ausführungen pixelgenau überein. Im Vergleich zur Basis unterscheiden sich zur jeweiligen Aufnahme 0 / 14.175 / 11.702 / 14.188 Pixel. |
| Licht | Alle drei Wiederholungskontrollen für Haus, Sprengplatz und flachen Fernblick am Sprengplatz ergaben intern null abweichende Pixel. |

## Bau und native Prüfungen

| Prüfung | Ausgeführt | Ergebnis |
|---|---|---|
| Rust | `cargo test --offline --locked --release --manifest-path engine/hestia-core/Cargo.toml -- --test-threads=4` | PASS, 74 Bibliothekstests und drei Tests mit fortlaufenden Eingriffen. Der getrennte native Stadt-Zeitversuch ist in der Standardsuite als ignoriert markiert. [Protokoll](rohdaten/kern/abnahme/rx-native.txt) |
| Produkt-WASM | `engine/hestia-core/build.ps1 -Mode wasm-<Bauart>` für scalar, simd, threaded-scalar und threaded-simd | PASS, vier Release-Bauten. Die SHA-256 der ausgelieferten Dateien in `public` und der im Produkt-Preview kopierten Dateien in `dist` stimmen überein. [Vier SHA-Paare](rohdaten/kern/abnahme/wasm.json) |
| WASM-Verhalten | `node engine/hestia-core/wasm-smoke.mjs scalar` und `node engine/hestia-core/wasm-smoke.mjs simd` | PASS, je fünf Fälle über den echten WASM-Einstieg. Granate und Kugel entfernen 5.000 bzw. 4.992 Zellen. [Scalar](rohdaten/kern/abnahme/rx-smoke-scalar.txt) · [SIMD](rohdaten/kern/abnahme/rx-smoke-simd.txt) |
| Browserprodukt | `npm run build` in `apps/weltraum-browser` | PASS, TypeScript und Vite. [Protokoll](rohdaten/kern/abnahme/rx-browser.txt) |

Die nativen Regressionen prüfen auch einen eingereichten Radius-16-Eingriff vor 19 Folgeeingaben, einen Aufprallbruch bei nur 250 Einheiten, eine zu große Rückführungsgruppe neben einem rückführbaren Körper, die Altersordnung über schrittweises Einreihen und die Ablehnung einer instabilen Eingangsszene. Die Bildkontrolle sowie Last-, Wiederholungs- und Wiedergabeprüfungen benutzen die ausgelieferten WASM-Dateien.

Der Vergleich verwendet die Stoffwerte, die geometrischen Standkriterien und die eingebundene Rapier-/Parry-Version der Zusammenführung 2. Die eigene Arbeit läuft auf dem bestehenden Simulations-Worker. Die Threadzahl in den Tabellen bezeichnet den vorhandenen Physikpool. Der neue Ladeablauf gibt zwischen Scheiben die Ereignisschleife dieses Workers frei.
