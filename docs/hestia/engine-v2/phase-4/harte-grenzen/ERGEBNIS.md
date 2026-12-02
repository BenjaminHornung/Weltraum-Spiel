# Harte Grenzen im Hestia-Kern

**Nacharbeit ab `8b33c042`.** Auf der RX 7900 XTX blieben alle 25.023 Pflichtschritte unter 16,7 ms. Drei Schritte verfehlten die Grenze von 8 ms eigener Zeit. Zwei von zehn Arbeitsarten trafen beide Preisziele. In der seriellen Halle blieben nach derselben Kugelfolge 37.040 Dachzellen als Gelände oder Körper erhalten, zuvor 10.727. [Auftrag gegen Ergebnis](#auftrag-gegen-ergebnis) · [Hallenbilder und Zellbilanz](#beobachtung-in-der-seriellen-halle)

## Erstes Kernpaket auf Basis der Zusammenführung 2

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

## Nacharbeit ab 8b33c042

Der Vergleich verwendet den gelieferten Stand `8b33c042` und den Prüfbericht im Dokumentationsbranch `7d284304`. Die zehn Arbeitsarten erhielten getrennte Zeit- und Einheitenzähler. Der instrumentierte Ausgangsstand erreichte in allen zehn RX-Fällen die gleichen Eingabefolgen, Endschritte und Prüfsummen wie das ausgelieferte WASM. Die Preise sind feste Quellwerte. Die Uhr dient der Beobachtung. [Messmethode und Ausgangsverteilung](rohdaten/nacharbeit/rx-messung.md) · [Instrumentierung der unveränderten Preise auf 8b33c042](rohdaten/nacharbeit/arbeit-vorher-rx/instrumentierung.patch)

### Auftrag gegen Ergebnis

Die Gerätewahl im sichtbaren Chrome 158.0.8127.89 wählte auf der RX 7900 XTX bei offenem Threadparameter SIMD und sechs Threads. Die Kalibrierung benötigte 653 ms. Die nachfolgenden Pflichtzeiten stammen von drei Wiederholungen pro Szene mit genau dieser WASM-Datei. Einzelschritte, Zeitanteile, Hostproben und die Bilder sind über die Laufmatrix erreichbar. [Normale Gerätewahl](rohdaten/nacharbeit/endgeraet-rx/geraet.json) · [33 maßgebliche Läufe einschließlich Kontrollen](rohdaten/nacharbeit/endmessung-rx/simd6-zwischenmatrix.json)

| Punkt | Ergebnis | Gemessener Befund |
|---|---|---|
| A · Preise | **FAIL** | Zwei von zehn Arbeitsarten erfüllen beide Preisziele. Zusammenhangssuche und Körperplanung bestehen. Die getrennten P50-/P99-Werte stehen unten. |
| B · Fortschritt | **PASS** | Letztes Angebot des Kontrollpräfixes 112, tatsächliche Trennung in Schritt 120. Erste Freigabe mit allen 600 Eingaben in Schritt 218, also 106 Schritte nach Angebot und 98 nach Übernahme. Der angehaltene Kontrolllauf gibt in Schritt 178 dieselben 3.584 Zellen frei. Alle drei Laufpaare stimmen überein. Ein negativer nativer Kontrolllauf nach 111 Angeboten blieb bis zum Abschluss ohne Freigabe. |
| C · Stau | **PASS** | In allen 30 maßgeblichen Läufen höchstens 184 Schritte bis zur Teileübergabe und 230 für einen Plan. Der Kugelfall endet in allen drei Wiederholungen bei Schritt 1.800 mit exakt null wartenden Teilen und null abgetrennten Gelände-Zellen. |
| D · Bewegung | **PASS** | F4 erstmals in Schritt 60 statt 110, das Hallendach in Schritt 30 statt 82. Alle drei Wiederholungen erreichen beide Zielschritte. |
| E · Erste Physik | **PASS** | Der erste Rapier-Aufruf ab Freigabe dauerte höchstens 1,770 ms (F2, Lauf 3). Die Kontrollwelten üben freie Bewegung, Körperkontakt und Voxelkontakt während des Ladens. |
| F · Laden | **PASS** | In jedem der 18 Stadtläufe wurde die Eingabe in 248 Scheiben verarbeitet. Die längste Scheibe dauerte 4,875 ms. Die gesamte Eingabevorbereitung dauerte je Stadtlauf 296,525–387,155 ms. Vorher dauerte ein einzelner Aufruf in F4 314,845 ms. |
| G1 · Kernschritt ≤ 16,7 ms | **PASS** | 0 von 25.023 Pflichtschritten darüber. Maximum 15,370 ms im Kugelfall. |
| G2 · Eigene Zeit ≤ 8 ms | **FAIL** | Drei Pflichtschritte darüber, alle in Wiederholung 1. Maximum 8,840 ms bei 20 Kugeln. Die Teilzeiten und überlappende Fremdlast stehen unten. |
| G3 · Schlechteste Sekunde ≤ 8 ms | **PASS** | Größtes Mittel über 60 aufeinanderfolgende Schritte 6,687 ms im Kugelfall. |
| G4 · Nachweise B–E | **PASS** | Alle drei Kontrollpaare, Altersmaxima, Bewegungs- und ersten Physikzeiten erfüllen die jeweiligen Grenzen. |
| G5 · Arbeit und Zellbilanz | **PASS** | Alle 110.535 aufgezeichneten Schritte innerhalb des tatsächlich verfügbaren Budgets, einschließlich der auf 3.000 reduzierten Schritte. Zell- und Massenbilanz stimmen mit den Verlustereignissen überein. 15.441 vollständige Rückführungs-Kollideroperationen kosteten genau 1.976.448 Einheiten. |
| G6 · Wiederholbarkeit und Aufzeichnungen | **PASS** | 760 Ausführungen, 380 Vergleichszeilen, null Abweichungen innerhalb derselben SIMD-Art. Alle 370 vorhandenen Aufzeichnungen neu gebunden und im Produkt-Worker wiedergegeben. Der Stadt-Ruhewert in Schritt 120 ist nativ, in Node und in beiden sichtbaren seriellen Browserläufen `4639df4734530c99`. [Referenznachweise](rohdaten/nacharbeit/referenzen/README.md) |
| G7 · Serienbauarten und Haufen berichten | **PASS** | 60 serielle Szenenläufe und neun Haufenläufe mit 800 Körpern auf der laufenden Produktuhr. 1.113 Langschritte mit Teilzeiten im CSV. Die reale Simulationsgeschwindigkeit steht unten. G7 hat keine Zeitgrenze für die Abnahme. |
| G8 · Lagune, Wüste, Sprengplatz und Licht | **PASS** | 12 Galerieansichten und 21 Produktprüfungen erfolgreich. 54 Bilder mit dem Ausgangsstand verglichen, keines fehlte. Die historischen 176 Wüstenpixel sind durch getrennten Austausch von Terrain und Körpergeometrie reproduziert. |
| G9 · Fremdlast erfassen und kennzeichnen | **PASS** | 1.178 Hostintervalle. 58 der 102 Läufe hatten wenigstens eine überlappende Fremdlastprobe über 15 %, darunter 12 der 30 maßgeblichen Läufe. Alle sind markiert und in den Zahlen enthalten. Höchster Messwert 43,89 %. |

### Arbeitszeit je 1.000 Einheiten

Pro Szene, Wiederholung und Arbeitsart schließt ein Fenster nach mindestens 1.000 gebuchten Einheiten. Das angefangene letzte Fenster jeder Folge ist separat in den Rohdaten enthalten. Die Tabelle verwendet vollständige, nicht überlappende Fenster aus den zehn Pflichtfällen. P50 und P99 folgen dem nächsthöheren Rang. Die Entscheidung verwendet ungerundete Messwerte. Auf dem instrumentierten Ausgangsstand lief jede Szene einmal, auf dem Lieferstand dreimal. Bei allen zehn Vorher-Läufen überlappte mindestens eine Fremdlastprobe über 15 %. [Ausgangsdaten](rohdaten/nacharbeit/arbeit-vorher-rx/matrix.json) · [Einzelfenster des Lieferstands](rohdaten/nacharbeit/endmessung-rx/simd6-zwischenmatrix.json) · [Begründung der letzten Tarifänderung](rohdaten/nacharbeit/preisannahmen-v4.json)

| Arbeitsart | Fenster vorher | P50 vorher, ms | P99 vorher, ms | Fenster nachher | P50 nachher, ms | P99 nachher, ms | Ziel nachher |
|---|---:|---:|---:|---:|---:|---:|---|
| Eingriff | 343 | 0,443 | 2,355 | 723 | 0,568 | 2,314 | FAIL |
| Standprüfung | 1.050 | 0,346 | 1,251 | 3.480 | 0,607 | 2,161 | FAIL |
| Zusammenhangssuche | 1.036 | 0,432 | 1,194 | 684 | 0,615 | 1,537 | PASS |
| Suchaufbau | 1.281 | 0,417 | 0,945 | 345 | 0,581 | 1,255 | FAIL |
| Körperplanung | 59 | 0,100 | 2,114 | 132 | 0,795 | 1,710 | PASS |
| Körperbildung | 425 | 0,035 | 0,556 | 252 | 0,594 | 1,727 | FAIL |
| Freigabe | 819 | 0,057 | 0,803 | 477 | 0,309 | 1,717 | FAIL |
| Kollideraufbau | 1.033 | 0,310 | 1,258 | 1.908 | 0,525 | 1,771 | FAIL |
| Rückführung | 959 | 0,336 | 1,366 | 4.314 | 0,291 | 0,978 | FAIL |
| Aufprallbruch | 118 | 0,479 | 1,725 | 417 | 0,515 | 1,865 | FAIL |

Bei Freigabe und Rückführung kosten viele kleine Buchungen weniger als der Zielkorridor. Bei Eingriff und Standprüfung liegen einzelne Fenster zugleich über dem P99-Ziel. Ein gemeinsamer Preis für alle Teiloperationen einer solchen Arbeitsart trifft die beiden Grenzen auf den gemessenen Verteilungen nicht. Die Teilpreise etwa für vorbereitete und neu aufgebaute Kollider wurden deshalb getrennt. Ihre Änderung beeinflusst auch die Verteilung von Freigaben, Kontakten und Rückführungen auf die nächsten Schritte.

### Pflichtzeiten, Rückstau und Partikel

| Fall, je 3 × SIMD6 | Schritte gesamt | Kern-Max., ms | Max. eigene Zeit, ms | Größtes 60er-Mittel, ms | Erste Bewegung | Max. erster Rapier-Aufruf, ms |
|---|---:|---:|---:|---:|---:|---:|
| F1 | 1.800 | 7,850 | 6,115 | 1,294 | 48 | 1,515 |
| F2 | 2.700 | 8,410 | 8,275 | 1,563 | 56 | 1,770 |
| F3 | 2.700 | 4,685 | 4,635 | 0,735 | 40 | 0,885 |
| F4 | 2.703 | 8,695 | 7,840 | 3,694 | 60 | 0,615 |
| F5 | 2.700 | 9,380 | 7,775 | 2,801 | 55 | 1,140 |
| F6 | 2.700 | 5,360 | 5,085 | 1,841 | 52 | 1,165 |
| Kugelfall | 5.400 | 15,370 | 8,110 | 6,687 | 3 | 0,720 |
| 600 Dachschnitte | 1.800 | 10,255 | 7,395 | 3,697 | 218 | 0,345 |
| 20 Kugeln Radius 16 | 1.800 | 8,865 | 8,840 | 3,552 | 16 | 0,325 |
| Hallendachsprengung | 720 | 7,935 | 7,750 | 1,343 | 30 | 0,095 |

| Eigene Zeit über 8 ms | Kern / Rapier / Rest, ms | Größte Arbeitsanteile, ms | Überlappende Fremdlast |
|---|---|---|---:|
| F2, Wdh. 1, Schritt 270 | 8,410 / 0,135 / 8,275 | Standprüfung 6,930, Kollider 0,635, Eingriff 0,605 | 16,15 % |
| Kugelfall, Wdh. 1, Schritt 1 | 8,225 / 0,115 / 8,110 | Eingriff 2,610, Kollider 1,620, Zusammenhang 1,545 | 35,29 % |
| 20 Kugeln, Wdh. 1, Schritt 4 | 8,865 / 0,025 / 8,840 | Kollider 5,295, Eingriff 3,160, Freigabe 0,310 | 2,51 % |

Die mittlere Fremdlast eines ganzen Laufs ersetzt die Probe zum Zeitpunkt des einzelnen Schritts nicht. Bei den 20 Kugeln trat die Überschreitung auch bei niedriger gemessener Fremdlast auf. Die drei Überschreitungen enthielten 2.710, 3.746 bzw. 3.938 gebuchte Einheiten. Die Wandzeit ist damit unabhängig vom Bestehen der Einheitenprüfung zu beurteilen.

| Bestand in SIMD6 | Max. nachgewiesene wartende Gelände-Zellen | Wartende Teile / Zellen am Vergleichsschritt | Kumulierte Fragmentzellen als Partikel vorher → nachher | Partikelzellen / Anfangsbestand nachher |
|---|---:|---:|---:|---:|
| F4, Schritt 900 | 84.171 | 0 / 0 | 18,30 % → 19,51 % | 39.576 / 2.946.022 (1,34 %) |
| Kugelfall, Schritt 1.800 | 61.650 | 0 / 0 | 28,57 % → 27,84 % | 39.669 / 147.584 (26,88 %) |
| 600 Dachschnitte, Schritt 600 | 69.696 | 0 / 0 | 7,71 % im Lieferstand | 8.561 / 147.584 (5,80 %) |

Der kumulierte Anteil zählt Übergaben von Fragmentzellen. Eine spätere erneute Zerlegung kann dieselbe Zelle erneut erfassen. Der Partikelbestand ist das Bestandskonto im Vergleichsschritt. Während der Materialisierung eines Beweises kennzeichnet der Bericht eine noch ungenaue Teilzahl ausdrücklich. Am Vergleichsschritt aller drei Fälle ist die Zählung exakt. [F4](rohdaten/nacharbeit/endmessung-rx/F4/simd-6t-1.json) · [Kugelfall](rohdaten/nacharbeit/endmessung-rx/hall-spheres/simd-6t-1.json) · [Dachschnitte](rohdaten/nacharbeit/endmessung-rx/hall-roof-cuts/simd-6t-1.json)

### Neue Bezugsprüfsummen und gebundene Aufzeichnungen

Alle 38 Fälle wurden je SIMD-Art seriell und mit 1, 2, 4 und 6 Threads zweimal ausgeführt. Die 380 Vergleiche ergaben null Abweichungen zwischen den beiden Wiederholungen und zwischen den Threadzahlen derselben SIMD-Art. In jeder der zehn Ausführungen wurden 37 Aufzeichnungen an das zugehörige neue WASM gebunden und im Produkt-Worker wiedergegeben. Der historische Kugellastfall besitzt keine Produktaufzeichnung und lief zweimal im ursprünglichen Lastwerkzeug. Alle 76 seriellen Bezugsprüfsummen unterschieden sich gegenüber `8b33c042`. [Vergleich je Threadzahl einschließlich der Stadtprüfpunkte](rohdaten/nacharbeit/referenzen/g6/abgleich.json) · [Aufzeichnungen und zweite Wiederholungen](rohdaten/nacharbeit/referenzen/g6) · [Native und Node-Prüfung der Stadt-Ruhe](rohdaten/nacharbeit/referenzen/README.md)

<details>
<summary>Alle 31 Kernfälle und sieben Stadtfälle, Stand 8b33c042 → Lieferstand</summary>

| Fall | Endschritt (Scalar / SIMD bei Abweichung) | Scalar alt → neu | SIMD alt → neu |
|---|---:|---|---|
| 3.2-1-halle | 1320 | `378f7e0ab848c79f` → `52cb4cb703ce5315` | `6bef6d819879c281` → `0e544bbf6b7aed10` |
| 3.2-2-turm | 1320 | `285a4979d9283370` → `74db39060f0787a1` | `d3b3bc42aef636fc` → `e7a6e522d3f719d9` |
| 3.2-3-haus | 3600 | `44635fda83287cc5` → `3fa463bb20673bbc` | `a1214737dadde60e` → `55aa7e74dbc2275d` |
| 3.2-4-sprengplatz | 3481 | `02e71ac554b441ef` → `db87c9f86679f00e` | `dc2f0955d3826794` → `7155231464082804` |
| Archiv-1 | 907 | `774ae6835558b814` → `fc15d3bcadf387a4` | `774ae6835558b814` → `fc15d3bcadf387a4` |
| Archiv-2 | 570 | `9efbff2785221c5e` → `42017814c1aec026` | `0b11509ab0e2088b` → `689e4a001657156b` |
| Archiv-3 | 919 | `4f7a70493b9a9516` → `60b9a14b6a763716` | `4f7a70493b9a9516` → `60b9a14b6a763716` |
| Archiv-4 | 580 | `0b27422f2a14b46c` → `596565aa1334cec4` | `358423c5fe63cc94` → `6ebe7c2a467d272c` |
| Archiv-5 | 226 | `04f827b50ba4f22a` → `342b225b0a684b5b` | `7f779de358326fc6` → `11bb4242ad7fa92b` |
| Archiv-6 | 46 | `6fed2e5e9a5582f6` → `0c7196d92926e150` | `a97015ce0a35f0de` → `a019755551577335` |
| Archiv-7 | 155 | `ec84807c5fcd46bc` → `58e03096fe3b22cd` | `5ebc4c3d151ba6ce` → `bd191cbee2ba7ffb` |
| Archiv-8 | 511 | `c9834cb7476758b3` → `11ec5f6758a8a84a` | `66d0d94dc7c87c2b` → `341d9c0de3e4c523` |
| Archiv-9 | 76 | `0a234bad7c9f1b74` → `fa34ca3b852e8b99` | `b1aec0102e9c4bc9` → `2d24d3fa36fb49ab` |
| Archiv-10 | 119 | `5c5d3177c917231a` → `792c5ca86ad75419` | `255a6f27de1e7716` → `cf7026516e816705` |
| Archiv-11 | 241 | `3c0bcd4d78da17b5` → `8768a35e16c52c1c` | `4de9ed89091218b1` → `509276ea7460909d` |
| Archiv-12 | 315 | `0aeab90fcb2e6268` → `f155f8a602645541` | `de4da0bc76f397eb` → `f7d6c617519c2b6e` |
| Archiv-13 | 368 | `6c60c7345f23f1b3` → `a21f22e44195f101` | `976802d06533594a` → `99b75defd3d26968` |
| Archiv-14 | 135 | `ebee4c24b96a830a` → `c2df118cf1244726` | `3f2e171ca7f57d6d` → `b321ee5f19d156e5` |
| Archiv-15 | 279 | `cb592811b2fcca38` → `bcb367159172d915` | `2ebf78cf0f909100` → `ae5162df3938deab` |
| Archiv-16 | 226 | `04f827b50ba4f22a` → `342b225b0a684b5b` | `7f779de358326fc6` → `11bb4242ad7fa92b` |
| Archiv-17 | 46 | `6fed2e5e9a5582f6` → `0c7196d92926e150` | `a97015ce0a35f0de` → `a019755551577335` |
| Archiv-18 | 155 | `ec84807c5fcd46bc` → `58e03096fe3b22cd` | `5ebc4c3d151ba6ce` → `bd191cbee2ba7ffb` |
| Archiv-19 | 511 | `c9834cb7476758b3` → `11ec5f6758a8a84a` | `66d0d94dc7c87c2b` → `341d9c0de3e4c523` |
| Archiv-20 | 76 | `0a234bad7c9f1b74` → `fa34ca3b852e8b99` | `b1aec0102e9c4bc9` → `2d24d3fa36fb49ab` |
| Archiv-21 | 119 | `5c5d3177c917231a` → `792c5ca86ad75419` | `255a6f27de1e7716` → `cf7026516e816705` |
| Archiv-22 | 241 | `3c0bcd4d78da17b5` → `8768a35e16c52c1c` | `4de9ed89091218b1` → `509276ea7460909d` |
| Archiv-23 | 315 | `0aeab90fcb2e6268` → `f155f8a602645541` | `de4da0bc76f397eb` → `f7d6c617519c2b6e` |
| Archiv-24 | 368 | `6c60c7345f23f1b3` → `a21f22e44195f101` | `976802d06533594a` → `99b75defd3d26968` |
| Archiv-25 | 135 | `ebee4c24b96a830a` → `c2df118cf1244726` | `3f2e171ca7f57d6d` → `b321ee5f19d156e5` |
| Archiv-26 | 279 | `cb592811b2fcca38` → `bcb367159172d915` | `2ebf78cf0f909100` → `ae5162df3938deab` |
| hall-spheres | 1800 | `b4b3139c8997445a` → `78a4ec091b5fc709` | `e6e398bf4e4324e1` → `4b67e6bb34f6418f` |
| Stadt-ruhe | 120 | `7fd9c552ee0ef1b9` → `4639df4734530c99` | `7fd9c552ee0ef1b9` → `4639df4734530c99` |
| Stadt-F1 | 600 | `dee98c0c758ad486` → `96f99883a46386e9` | `d7747e8babad596e` → `af3e2d86f15dba22` |
| Stadt-F2 | 900 | `45c1117034e8a3f8` → `c1b0156b3e0e7755` | `89d2e6aae5d195d5` → `a9681854a0d1ff37` |
| Stadt-F3 | 900 | `1217102a566038e3` → `5812e6bdc2fec980` | `a4fe8a109d554c59` → `b211a1d279c9b205` |
| Stadt-F4 | 931 / 1111 | `0bec027e2fae6d72` → `4a0e44d8dae25786` | `ea805e44c9d0790c` → `8b77511ecf750c63` |
| Stadt-F5 | 900 | `3ee6af553f1e7db1` → `547187047a4676cc` | `4a7310e4dba3f00a` → `b76d166b50f65e8a` |
| Stadt-F6 | 900 | `a6899bfbd83f840d` → `5aec6b38837a0cee` | `94ea94b2de45e86f` → `59cf1c20f81b2682` |

</details>


### Zeitdehnung an der laufenden Produktuhr

Ein Echtzeitfenster misst die tatsächlich abgeschlossenen Simulationsschritte innerhalb einer Sekunde. Das Soll sind 60. Erreicht der Worker beispielsweise nur 36, entspricht das 60 % der Sollgeschwindigkeit oder dem 1,67-Fachen der Realzeit für eine simulierte Sekunde bei anhaltender Last. Das ausgewiesene Mittel gewichtet die abgeschlossenen Sekundenfenster. Für F4 sind der feste Replay-Stempel bei 900 und das anschließende beobachtete Ruheende gesondert abgelegt. [Alle Läufe mit Zeitfaktoren](rohdaten/nacharbeit/endmessung-rx/matrix.md) · [Alle 1.113 Langschritte mit Teilzeiten](rohdaten/nacharbeit/endmessung-rx/langschritte.csv) · [Hostintervalle](rohdaten/nacharbeit/endmessung-rx/host.jsonl)

| Gruppe | Läufe | Schritte | > 16,7 ms | Max. Kernzeit, ms | Langsamste Sekunde, Schritte | Erreichte Rate im Mittel | Sekunden unter 60 / alle |
|---|---:|---:|---:|---:|---:|---:|---:|
| Zehn Szenen, seriell Scalar | 30 | 26.285 | 115 | 28,340 | 48 | 99,47 % | 66 / 438 |
| Zehn Szenen, seriell SIMD | 30 | 25.027 | 87 | 46,725 | 46 | 99,58 % | 53 / 417 |
| Haufen 800, seriell Scalar | 3 | 10.800 | 648 | 49,640 | 36 | 96,04 % | 39 / 186 |
| Haufen 800, seriell SIMD | 3 | 10.800 | 262 | 23,370 | 43 | 97,82 % | 33 / 182 |
| Haufen 800, SIMD mit 6 Threads | 3 | 10.800 | 1 | 17,260 | 59 | 99,94 % | 6 / 180 |

Alle neun Haufenläufe überlappten mindestens eine Fremdlastprobe über 15 %. Der serielle SIMD-Kugelfall enthielt in Wiederholung 2 bei Schritt 90 den einzigen Schritt dieser zusätzlichen Gruppen mit über 16,7 ms eigener Zeit. Er dauerte außerhalb von Rapier 31,085 ms. Der zusätzliche Haufen ist im G1-Pflichtumfang ausdrücklich ausgenommen.

### Ursache der ersten Physikspitze

Fünf Kontrollbedingungen mit dem unveränderten WASM trennen die erste aktive Bewegung vom ersten Voxelkontakt. Im Kugelfall dauerte der erste Rapier-Aufruf mit sechs Threads kalt 19,817 ms, nach zwölf Schritten einer statischen Testwelt 20,010 ms und nach freiem Flug 4,694 ms. Eine separate Testwelt mit echten Voxelkontakten senkte ihn auf 0,307 ms. V8 mit vorgezogener WASM-Kompilierung erreichte ohne Testwelt 0,464 ms. Jede Variante lief in einem frischen Node-Prozess. Die Endprüfsummen beider Spielszenen blieben in allen fünf Bedingungen identisch. Damit ist die erste Ausführung der spät kompilierten Bewegungs- und Kontaktpfade als Ursache belegt. Der Produktlader übt beide Pfade in einer getrennten Physikwelt. [Zehn Kontrollläufe, Aufrufe und Rohdaten](rohdaten/nacharbeit/physikstart/README.md)

### Ursache der 176 Wüstenpixel

Auf den vier ausgelieferten WASM-Dateien stimmten die sechs Lagunen-Farbbilder und ihre Masken mit der Basis überein. Der reale Lagunenklick entfernte 4.935 Zellen über die Schritte 2–5. In der Wüste blieben alle Masken identisch. Die beiden neuen Ruhebilder stimmen untereinander überein und unterscheiden sich jeweils in 147 Pixeln von `8b33c042` und in 134 Pixeln von der Zusammenführung 2. Der Sandklick traf (213, 41, 180) und entfernte 6.213 Zellen in Schritt 397–402. Auf dem Sprengplatz bestätigten serielle und Sechs-Thread-SIMD-Ausführung vier pixelgleiche Bildpaare, 4.992 entfernte Zellen und den Endhash `3852cad17dcfb813`. Bei allen drei Lichtkontrollen waren die wiederholten Bilder pixelgleich. [Vergleich der Szenen und Eingaben](rohdaten/nacharbeit/referenzen/g8/abgleich.json)

Der Terrainbestand im stationären Ausschnitt änderte sich bei 77 Sandvoxeln. 46 waren nur im Integrationsstand belegt und 31 nur in `8b33c042`. Außerdem erhielt `8b33c042` einen zusätzlichen schlafenden Körper aus zwölf Sandzellen. Der erste Ablöseschritt hatte sich von 26 auf 87 verschoben. Die archivierten WASM-Ausgaben weisen im neuen Zustand insgesamt 15 weniger Gelände-, zwölf mehr Körper- und drei mehr Partikelzellen aus. [Geometrie und Weltzustände](rohdaten/nacharbeit/referenzen/wueste-ruhe-ursache/geometrie.json)

Mit identischer Kamera und demselben Q2-Renderer reproduzierte jede exportierte Geometrie ihr historisches Vollbild pixelgenau. Tauschte die Probe allein das Gelände, änderten sich 173 Pixel. Tauschte sie allein die Körper, änderten sich 17. Zusammen ergaben sie genau die 176 historischen Pixel an denselben Positionen. Die Einzelzahlen überlappen sich. [Kontrollierter Geometrietausch auf der RX](rohdaten/nacharbeit/referenzen/wueste-ruhe-ursache/renderer-abgleich.json)

### RX-Versuche vor der vollständigen Abnahme

Jeder Versuch enthält die zehn maßgeblichen Szenen einmal mit SIMD und sechs Threads sowie einen angehaltenen Schnittpräfix als Kontrolle. Der Präfix endet bei Angebot 112. Die Zeitwerte in der Tabelle beziehen sich auf die zehn vollständigen Lastfälle.

| Versuch | Beobachtung | Folgerung für den nächsten Stand |
|---|---|---|
| [Pilot 1](rohdaten/nacharbeit/pilot-rx/matrix.md) | Hallendach-Schritt 5 dauerte 24,955 ms, davon 24,870 ms Zusammenhangssuche. Acht Schritte überschritten 8 ms eigene Zeit. | Labelaufbau, Nahtprüfung und geordnete Zellausgabe erhielten eigene, fortsetzbare Höchstzahlen pro Schritt. |
| [Pilot 2](rohdaten/nacharbeit/pilot2-rx/matrix.md) | Das Schrittmaximum sank auf 14,080 ms. Vier Schritte blieben über 8 ms eigener Zeit. Bei den Dachschnitten verbrauchte das Einreihen in Schritt 405 allein 9,625 ms. Der Kugelfall erreichte 8,073 ms im schlechtesten Sekundenmittel. | Einreihen großer Teile nach tatsächlichen Zellbesuchen begrenzt. Die Rückführungsprobe zeigte zusätzlich eine einmalige Kompilierungsspitze: Bei gleichen 495 Einheiten sank der Anteil von 5,358 ms kalt auf 0,312 ms nach Vorwärmung. [Kontrolle](rohdaten/nacharbeit/rueckfuehrungsstart/README.md) |
| [Pilot 3](rohdaten/nacharbeit/pilot3-rx/matrix.md) | Alle elf Browserfälle liefen erfolgreich. Die zehn Lastfälle erreichten höchstens 14,970 ms gesamt, 7,140 ms eigene Zeit und 6,450 ms im schlechtesten Sekundenmittel. Die beiden Preiskriterien trafen gleichzeitig nur zwei der zehn Arbeitsarten. | Billige Distanzvergleiche und teurere Zellarbeit getrennt bewertet. Die vollständige Wiederholungsreihe beurteilt die endgültigen Preise. [Preise und Verteilungen](rohdaten/nacharbeit/preisannahmen-v3.json) |
| [Vierter Zwischenstand](rohdaten/nacharbeit/abnahme-rx/matrix.md) | 30 vollständige Läufe, darunter alle zehn SIMD6-Fälle und 20 serielle Läufe mit der laufenden Produktuhr. Vier der zehn Arbeitsarten erfüllten die Preisziele. In Schritt 1.419 des Kugelfalls lagen 8,165 ms außerhalb von Rapier, davon 7,855 ms Rückführung. Bei den Dachschnitten waren es in Schritt 258 insgesamt 8,425 ms, darunter 4,155 ms Kollideraufbau. | Die Serie endete nach der ersten Gruppe für eine Korrektur des Ablösealters. Der Zweiblock-Test reproduzierte, dass ein bereits begonnener Eingriff den Altersnachweis am zweiten Block verlieren konnte. Der erste Block kann jetzt weiterarbeiten, der zweite wartet auf die Materialisierung. [Fehlerlauf](rohdaten/nacharbeit/kern/started-edit-proof-red.txt) · [Korrekturlauf](rohdaten/nacharbeit/kern/started-edit-proof-green.txt) |

### Beobachtung in der seriellen Halle

Die Hallenadresse mit `simd=1&kernThreads=0` wurde im Zwischenstand für vier unterschiedliche Versuche benutzt. Der serielle SIMD-Kern hatte die SHA-256 `a0d62a8417f90b62ed41e88ea278eaf22d13ace1b2b609e20e9eb62f9c37ec61`. Alle vier begannen mit 147.584 Zellen, davon 100.352 im Dach. Der Körperbestand erfasst im jeweiligen Endschritt noch vorhandene starre Körper. Der Partikelbestand erfasst auch Partikel, deren Darstellung bereits nach 36 Schritten ausgeblendet wurde.

| Automatische Eingabe | Endschritt | Gelände | Körperzellen | Partikelzellen | Durch Eingriff entfernt | Implizite Verluste | Erste Rückführung / übernommene Körper bis Ende |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Eine Dachsprengung](rohdaten/nacharbeit/abnahme-rx/hall-roof/simd-0t-1.json) | 240 | 46.056 | 100.351 | 25 | 1.152 | 0 | – / 0 |
| [120 Kugeln im Abstand von zehn Schritten](rohdaten/nacharbeit/abnahme-rx/hall-spheres/simd-0t-1.json) | 1.800 | 50.180 | 6.638 | 62.012 | 28.035 | 719 | 314 / 116 |
| [600 Dachschnitte](rohdaten/nacharbeit/abnahme-rx/hall-roof-cuts/simd-0t-1.json) | 600 | 45.854 | 72.107 | 8.567 | 21.056 | 0 | 553 / 5 |
| [20 Kugeln mit Radius 16 im selben Schritt](rohdaten/nacharbeit/abnahme-rx/sphere-burst/simd-0t-1.json) | 600 | 121.818 | 782 | 833 | 24.151 | 0 | 187 / 70 |

Bei der einzelnen Dachsprengung fiel das Dach ab Schritt 30. In Schritt 215 ging es in 25 Körper und eine einzelne Dachzelle als Partikel über. Die übrigen 24 Partikelzellen stammten vom Boden. Beim fortlaufenden Kugelfall wurden über die gesamte Folge allein 57.226 Zellen über den Überlastweg zu Partikeln. Die beiden Fälle lassen sich anhand ihrer Eingabefolge und des tatsächlichen Zeitpunkts des Verschwindens unterscheiden.

Ein Klick auf „Explosion auslösen“ in Schritt 16 ergab einen eigenen sichtbaren Kontrolllauf. Das Dach fiel ab Schritt 45, der Bodenaufprall löste den Bruch aus. In Schritt 230 übermittelte der Worker den Abgang des Elternkörpers und alle 25 Kinder in derselben Nachricht. Der unmittelbar folgende GPU-Frame zeigte die Kinder. Die letzte Bewegung war in Schritt 296, alle Kinder schliefen ab Schritt 302. Nach der Ruhefrist von zwölf Schritten arbeitete die Rückführung von Schritt 314 bis 384. Erst dann gingen alle 25 Körper gemeinsam ins Gelände über. Von 100.351 Körperzellen wurden 99.400 wieder Gelände und 951 als Rückführungsrest gezählt. Der Lauf ohne Eingabe behielt sämtliche 147.584 Zellen. [Bilder, vollständige Zellfolgen und Endprüfsummen](rohdaten/nacharbeit/halle-nutzermeldung/README.md)

Die beobachtete Reihenfolge „von vorne nach hinten“ passt zu beiden automatischen Folgen. Am deutlichsten erscheint der beschriebene Effekt im Kugelfall. In den Schritten 761–768 sank die feste Terrainbelegung um 42.459 Zellen. In diesem Fenster verschwand durch neue Eingriffe keine Zelle. Von den 42.461 neu ausgegebenen Partikelzellen gehörten 41.885 zum Dachmauerwerk. Allein in Schritt 765 wechselten 7.110 feste Zellen in den Überlastweg. Bei den Dachschnitten gingen die 6.584 in Schritt 463 freigegebenen Zellen vollständig an Körper 106. In Schritt 512 gingen dagegen 1.536 Zellen an 24 Partikelpakete aus Dachmauerwerk. Die konkrete beobachtete Wiederholung ist unbekannt. [Kugelfall vor dem Wechsel](rohdaten/nacharbeit/halle-nutzermeldung/serielle-folgen/hall-spheres/ziel-758-frame-758.png) · [Kugelfall danach](rohdaten/nacharbeit/halle-nutzermeldung/serielle-folgen/hall-spheres/ziel-808-frame-809.png) · [Beide Bild- und Zellfolgen](rohdaten/nacharbeit/halle-nutzermeldung/serielle-folgen/auswertung.json)

Der Vergleich spielte die 120 archivierten Befehle mit vier seriellen SIMD-Dateien bis Schritt 1.800 ab. Er bestimmt je Variante das eigene stärkste gleitende Fenster aus acht Schritten. Der alte Ablauf reproduzierte den Endhash des sichtbaren Browsers. Alle vier hielten die Zell-, Massen- und Einheitenbilanz in jedem Schritt. Die beiden Rastersuchfolgen unterscheiden sich darin, ob der Kern erst alle Kontaktzellen aufsucht oder von jedem Kontakt aus sofort das verbundene Stück prüft. In beiden Fällen endet die Suche, sobald sämtliche vorgeschlagenen Zellen nachweislich gestützt sind. [Wiederholbares Messskript](rohdaten/nacharbeit/halle-nutzermeldung/kugelfall-replay.mjs)

| Serielle Variante | Dachzellen als Partikel bis Schritt 1.800 | Dachpartikelzellen im stärksten 8er-Fenster | Rückführung von 1.000 / 4.000 Zellen, Schritt | Insgesamt wieder Gelände | Erste / letzte Rückführung |
|---|---:|---:|---:|---:|---:|
| [Beobachteter Zwischenstand](rohdaten/nacharbeit/halle-nutzermeldung/kugelfall-vorher.json) | 60.871 | 41.885 | 1.127 / 1.435 | 4.170 | 314 / 1.549 |
| [Platzreserve ab Alter 30, ursprüngliche Suchfolge](rohdaten/nacharbeit/halle-nutzermeldung/kugelfall-preis-v4-alter30.json) | 38.520 | 7.901 | 800 / 839 | 31.021 | 631 / 1.322 |
| [Platzreserve ab Alter 30, sofortige Verfolgung der Kontaktzellen](rohdaten/nacharbeit/halle-nutzermeldung/kugelfall-preis-v4-alter30-raster.json) | 48.288 | 10.484 | 867 / 955 | 18.438 | 762 / 1.227 |
| [Platzreserve ab Alter 60, sofortige Verfolgung der Kontaktzellen](rohdaten/nacharbeit/halle-nutzermeldung/kugelfall-preis-v4-alter60.json) | 60.353 | 12.290 | 880 / 963 | 7.955 | 772 / 1.146 |

Der Lieferstand verwendet die Platzreserve ab Alter 30 und die ursprüngliche Reihenfolge der Ankersuche. Sobald eine abgetrennte Arbeit wenigstens 30 Schritte alt ist und drei Viertel der Körperplätze belegt sind, können Stücke bis 64 Zellen bereits den Partikelweg nehmen. Ein zusammenhängendes größeres Stück kann seinen freien Platz bis zur eigenen Überlastfrist nutzen. Die Gesamtzahl der Plätze bleibt bei 240. Der Neubau ergab auf denselben 120 Eingaben den Serien-Endhash `a760d5838d5b0c2c` und sämtliche Werte der zweiten Tabellenzeile. Von den 147.584 Anfangszellen waren am Ende 76.363 Gelände-, 6.760 Körper- und 39.669 Partikelzellen. Die Kugeln entfernten direkt 23.855 Zellen, weitere 937 wurden als Verlustereignisse gezählt. Der höchste Acht-Schritt-Verlust an **sichtbarer Dachsubstanz durch Partikel** sank um 81,1 %. Partikel werden weiterhin nach 36 Schritten ausgeblendet. [Serieller Lieferstand einschließlich Umwandlungsfenster](rohdaten/nacharbeit/halle-nutzermeldung/kugelfall-lieferstand.json)

Im erneuten sichtbaren Chrome-Lauf bestätigte der Lieferstand dieselbe Prüfsumme und dieselben 120 Befehle. Von den ursprünglichen **100.352 Dachzellen blieben in Schritt 1.800 insgesamt 37.040 als Gelände oder Körper sichtbar**. Vor der Korrektur waren es 10.727. Die 37.040 setzen sich aus 30.280 festen Geländezellen und 6.760 Körperzellen zusammen. 38.520 weitere Dachzellen gingen in Partikel, 23.855 wurden direkt entfernt und 937 als Rückführungsrest gezählt. Der gesamte Hallenbestand einschließlich Boden und Stützen steht oben separat. Die erste Rückführung übernahm zwei Körper und 134 Zellen in Schritt 631. Der letzte Körper mit 611 Zellen wurde in Schritt 1.322 rückgeführt. Der nächste gezeichnete Frame zeigte diesen Stand in Schritt 1.323. [Sichtbarer Lauf](rohdaten/nacharbeit/halle-nutzermeldung/endstand/hall-spheres/lauf.json) · [Dach vor dem stärksten Wechsel](rohdaten/nacharbeit/halle-nutzermeldung/endstand/hall-spheres/ziel-660-frame-660.png) · [Nach der Ausblendzeit](rohdaten/nacharbeit/halle-nutzermeldung/endstand/hall-spheres/ziel-710-frame-711.png) · [Endbild](rohdaten/nacharbeit/halle-nutzermeldung/endstand/hall-spheres/ende.png)

### Bau des Lieferstands

| Prüfung | Kommando | Ergebnis |
|---|---|---|
| Nativer Kern und Dauerschaden | `cargo test --offline --locked --release --manifest-path engine/hestia-core/Cargo.toml -- --test-threads=4` | 94 Bibliothekstests und drei Integrationstests bestanden. Sechs gesonderte Diagnose- und Szenenläufe sind in der Standardsuite als ignoriert markiert. [Konsolenausgabe](rohdaten/nacharbeit/kern/lieferstand/native-suite.txt) |
| Vier WASM-Bauarten | `engine/hestia-core/build.ps1 -Mode wasm-all` | Alle vier gebaut. Bindings, Worker-Hilfsdateien und WASM sind im öffentlichen Verzeichnis und im ausgelieferten Preview bytegleich. [Bau](rohdaten/nacharbeit/kern/lieferstand/wasm-bau.txt) · [SHA-256 je Datei](rohdaten/nacharbeit/kern/lieferstand/wasm.json) |
| WASM-Einstieg | `node engine/hestia-core/wasm-smoke.mjs scalar` und `node engine/hestia-core/wasm-smoke.mjs simd` | Je fünf bestandene Szenen. Unter SIMD lieferte die Granate 51 Körper, die Hallendachsprengung nach dem Aufprall 25. [Scalar](rohdaten/nacharbeit/kern/lieferstand/wasm-smoke-scalar.txt) · [SIMD](rohdaten/nacharbeit/kern/lieferstand/wasm-smoke-simd.txt) |
| Browserprodukt | `npm run build` in `apps/weltraum-browser` | Produktbau mit TypeScript und Vite bestanden. [Konsolenausgabe](rohdaten/nacharbeit/kern/lieferstand/produkt-bau.txt) |
