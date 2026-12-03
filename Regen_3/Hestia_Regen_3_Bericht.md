# Hestia · Regen 3: Windwechsel ohne Neuaufbau

[Belegt] 03.12.2026. **Belegt** bezeichnet Quelle/Quelltext, **Gerechnet** Rechnung oder Messung, **Annahme** eine gewählte Modellregel. MiB sind 1.048.576 Bytes.

## 1. Ergebnis

[Gerechnet] **Der reine Windwechsel gelingt ohne Kartenaufbau in 120 Schritten, also 2 s Weltzeit. Neun Karten passen gepackt in 3,00 MiB. Der Muldenindex bleibt einschließlich alter Revision unter 32 MiB. Eine Einbaufreigabe ergibt sich trotzdem nicht:** Die Mischung bewässert direkt trockene Schattenflächen, die örtliche Erneuerung aller Karten dauert Minuten, und die gemessene 1-ms-Grenze wird verfehlt. Die Nässebilanz ist exakt; ihre zeitliche Regel ist gegenüber Regen 2 verändert.

[Belegt] Zuerst gelesen: [STAND mit E9, Regen, Regen 2 und Planerauswertung][Q1], danach [Regen_2/][Q2]. Wiederverwendet: HCIT-Szene/Leser, Flächenschlüssel, Stoffwerte, Muldenregel und örtlicher Muldenalgorithmus. Die Regenabtastung und die zeitliche Nässebehandlung sind ausdrücklich neue Modellfassungen. Herkunft: `quellen.json`.

[Gerechnet] Unveränderte Stadt: 512 × 128 × 512 Zellen, 125 mm Kante, 2.946.022 feste Zellen. Beide Abrisslisten entsprechen Regen 2. Gemeinsam reserviert: 558.402 Flächen einschließlich späterer Empfänger. Eingabeprüfsumme: `quellen.json`.

## 2. Gehaltene Karten, Neigung und Windwechsel

[Annahme] Gehalten werden senkrechter Regen sowie W, NW, N, NE, E, SE, S, SW. „W“ bedeutet Bewegung nach +X. Jede schräge Richtung `(a,b)` steht für `(a, -4√(a²+b²), b)`. Damit ist die räumliche Neigung in **allen acht Richtungen exakt 1:4**. Die senkrechte Karte ist eine eigene Richtung.

[Belegt] Zellgrenzzeiten werden durch u128-Quadrate verglichen: etwa `16(a²+b²)·nx²` gegen `a²·ny²`, ohne angenäherte Wurzel. Vorbereitete Pfade und direkter Löser stimmen in Gegenproben für neun gehaltene und 24 Zwischenrichtungen sowie verschiedene Portionen überein (`quality/rain3.hpp`).

[Annahme] Eine Fläche besitzt 4 × 4 feste Mittelpunktsproben. Belegte Zellen einschließlich Glas sperren den Strahl; reine Punkt-/Kantenkontakte sperren ihn nicht. Gespeichert wird nur die sichtbare Anzahl 0..16. Aus Richtung, Seite und Anzahl folgt der Fluss in 1/4096 der freien waagerechten Dosis. Seine letzte Abrundung verliert weniger als eine solche Einheit.

[Gerechnet] Neun Gewichte summieren sich stets zu 65.536. NW steigt in 120 Aktualisierungen von 0 auf 65.536; keine Karte wird neu aufgebaut. Gemischt werden die Flüsse der nächsten Richtungen. Die Güteprobe richtet ihre Gewichte ganzzahlig auf den Zielazimut aus. Auch senkrecht/schräg ist ohne Neuaufbau mischbar.

[Annahme] Die Zwei-Sekunden-Zusage gilt für **Gewichte und neu zugeordneten Modellregen**.

[Gerechnet] Gespeicherte Filme werden verzögert nachgeführt; ihr größter Besuchsabstand beträgt in den Stadtläufen 273 Schritte = 4,55 s. Eine vollständige sichtbare Filmreaktion binnen 2 s ist damit nicht belegt.

## 3. Speicher

[Gerechnet] Je Karte: u16-Fluss 1,07 MiB; u8-Probenzahl 0,53 MiB; tatsächlich implementierte fünf Bits **349.003 Bytes = 0,33 MiB**, einschließlich Reservebyte. Ein-/Auspacken ist geprüft.

| Bestandteil | Tatsächlich reserviert |
|---|---:|
| Neun aktive gepackte Karten | 3,00 MiB |
| Aktive und vorbereitete Karten zusammen | 5,99 MiB |
| Karten einschließlich Änderungslisten und Objekten | 25,16 MiB |
| Gemeinsame Flächenschlüssel | 8,36 MiB; Nutzinhalt 2,13 MiB |
| Räumliche Flächenlisten / vorbereitete Strahlpfade | 2,92 / 0,51 MiB |
| Nässezustand / Empfänger-Metadaten | 59,64 / 2,66 MiB |
| Mulden samt Arbeitsraum / zusätzliche alte Kennungen | 23,66 / 4,53 MiB |

[Gerechnet] Die Mulden benötigen zusammen **28,19 MiB** statt früher 256 MiB allein für die zwei dichten Karten. Zwei Szenenpuffer benötigen zusätzlich 64 MiB. Höchster Prozessspeicher über Laden, Versuch und Kontrollen: 207,08 MiB. Das ist keine Engine-Gesamtspeichermessung.

[Gerechnet] Der erste Aufbau aller neun Grundkarten samt Reserven dauerte hier 35,06 s; die Flächen-/Pfadvorbereitung zusätzlich 0,682 s. Diese Ladearbeit liegt außerhalb der Schrittzeiten. Die wiederholten Prozesse laden dieselbe geprüfte Grundkarte.

## 4. Güte gegen direkt gerechnete Zwischenrichtungen

[Annahme] „Direkt“ bedeutet exakte Strahlentscheidungen für dieselben 16 Proben, **keine exakte kontinuierliche Flächenintegration**.

[Gerechnet] Geprüft werden `(5,1)`, `(12,5)`, `(3,2)` in allen acht Sektoren, insgesamt 72 Fensterfälle und 1.169.472 Flächenvergleiche. Alle Einzelwerte stehen in `quality/run2/quality_raw.bin`; Format und Auswertung liegen daneben.

[Gerechnet] Beispiel `(12,5)`, also Bewegung `(12,-52,5)`, zwischen W und NW. Dosis: 1 µl auf einer ganz freien waagerechten Zellfläche. L1 ist die Summe der absoluten Fehler je Fläche, geteilt durch die direkte Gesamtmenge.

| Fenster | Direkt / Mischung in µl | L1 | >25 % bei positiver Referenz | Falsch nass bei Referenz null |
|---|---:|---:|---:|---:|
| Prüfwand | 88,594 / 81,844 | 7,619 % | 0 / 384 | 0 / 0 |
| Haus A | 3.957,102 / 3.909,260 | 2,653 % | 106 / 9.202 | 14 / 31.462 |
| Boden hinter der +X-Wand | 584,563 / 623,737 | 16,253 % | 38 / 612 | 153 / 540 |

[Belegt] Prüfwand: 384 Flächen. Haus A: exponierte Flächen in x=40..103, y=12..95, z=52..99, einschließlich Unter-/Rückseiten. Der feste Ausschnitt dahinter umfasst obere Bodenflächen x=104..127, z=52..99, y=0..15: 1.152 Flächen. Er schließt den weiteren diagonalen Schatten an der +Z-Seite nicht ein.

[Annahme] Bei R>0 zählt `4·|M-R| > R` als Fehler über 25 %. Bei R=0 ist relativer Fehler undefiniert; M>0 zählt gesondert als falsch nass.

[Gerechnet] Beide Arten zusammen betreffen **0 %, 0,295 % und 16,580 % aller Flächen**; auf den in mindestens einem Verfahren nassen Flächen: 0 %, 1,302 % und 24,967 %.

[Gerechnet] Von den 540 direkt trockenen Flächen hinter der +X-Wand werden **153 = 28,333 %** falsch nass; dort landen 65,662 µl unerwünschtes Wasser. Im größeren Bodenring um das Haus sind es je nach Zwischenrichtung 41,97 bis 59,73 % der jeweils trockenen Flächen. Einzelne Flächen wechseln von null auf Vollregen. Die freie Wand hat schon ohne Schatten rund 7,61 % zu wenig Seitenfluss: In der Mitte eines 45°-Sektors hat der gemischte Horizontalvektor nur rund 92,39 % des Sollbetrags. Gleiche Neigung der gehaltenen Karten beseitigt diesen Mischfehler nicht.

[Gerechnet] 16 gegen 64 Proben bei `(12,5)`: Wand 0 %, Haus A 0,007428 %, Bodenring 0,006024 % L1. Dort dominiert der Mischfehler; das ist keine allgemeine Schranke. Bild: `quality/quality_shadow.png`.

## 5. Abrisse, feste Arbeit und gemeinsamer Takt

[Annahme] Ereignisse werden in Eingangsreihenfolge abgearbeitet. Benutzte und als Windziel benötigte Karten kommen zuerst, innerhalb dieser Gruppe aufsteigende Richtungs-ID. Danach folgen die übrigen. Ein konservativer Schattenraum und räumliche Flächenlisten begrenzen die örtliche Nachrechnung. Ein Strahl kann mitten in seinem Weg pausieren. Die Arbeitsgeometrie bleibt während einer Strahlrechnung unverändert.

[Belegt] Je Schritt: bis 16.384 Regen-Einheiten, 512 Mulden-Einheiten einschließlich Freigabe, 2.048 Empfänger-Einheiten, 2.048 Einheiten für Muldenkapazitäten, 4.096 Rückkopier-Einheiten. Nässe: bis 256 aktive und 2.048 umlaufende Besuche, höchstens ein zusätzlicher überlebender Empfänger je Hauptbesuch. Die wenigen Schleifen über neun Karten bzw. 64 Muldenkonten sind zusätzlich fest begrenzt. Keine Uhr entscheidet über Arbeit; Reservierung, Sortierung und volle Kontrollen liegen beim Laden oder im Prüfprogramm.

[Gerechnet] Gleiche Schrittzahlen in beiden Läufen. Angabe jeweils Schritte ab Anforderung einschließlich des ersten Schritts und daraus berechnete Weltzeit:

| Abriss | W gerechnet | NW gerechnet | Alles gemeinsam freigegeben | Mit vollständiger Nachpflege fertig |
|---|---:|---:|---:|---:|
| 17.536 Zellen | 1063 / 17,72 s | 3152 / 52,53 s | 13193 / 219,88 s | 13546 / 225,77 s |
| 80.000 Zellen | 1409 / 23,48 s | 4441 / 74,02 s | 18290 / 304,83 s | 18643 / 310,72 s |

[Gerechnet] **Kartenbereitschaft bedeutet noch keine Freigabe.** Der Tausch wartet auf alle Karten, Mulden und Empfänger. Örtliche Endkarten und Mulden sind bytegleich zur Vollrechnung. Die minutenlange Wartezeit ist für einen Einbau unbrauchbar; der reine Windwechsel löst diese Arbeit nicht aus.

[Gerechnet] Im gemeinsamen Prüffall trifft der zweite Abriss bei Takt 3610 ein, zehn Schritte nach dem ersten. Er löscht 64 weitere Zellen bei x=40..103, y=40, z=52 im selben Haus. Der erste Auftrag bleibt erhalten. Der zweite startet in Takt 17146, wird in 20771 gemeinsam freigegeben und ist in 21122 vollständig gepflegt. NW wird beim zweiten Auftrag zuerst gerechnet. Die lange FIFO-Wartezeit wird nicht als schnelle Reaktion ausgegeben.

## 6. Nässe, Mulden und Bilanz

[Annahme] Einheit bleibt 1/32 µl; Kapazitäten und Trocknungswerte bleiben aus Regen 2. Neun kumulierte Regenintegrale erlauben das Nachführen einer besuchten Fläche. Noch nicht verbuchter Regen und Bruchteile stehen in einem offenen Konto. Das neue Modell addiert den Intervallregen, begrenzt einmal den Film und trocknet anschließend für das vergangene Intervall. **Das ändert die zeitliche Reihenfolge gegenüber Regen 2.**

[Gerechnet] Synthetische Vergleichsprobe ohne Stadtgeometrie gegen eine vollständige unabhängige Referenz: 550.886 einzeln geplante Flächen, 17 exakt zusammenfassbare Stoff-/Flussgruppen, Windrampen und Regenpausen. Beim Profil 256 + 2.048 beträgt der Film-L1-Fehler im gespeicherten Zustand 1,075 %; nach ausdrücklichem Nachführen auf denselben Zeitpunkt noch 0,572 %. Größter Flächenfehler danach 35,75 µl, vorher einschließlich Verzug 166,53 µl. Bei 1.024 + 8.192 sind es danach 0,139 % und 8,94 µl. Das sind Testfälle, keine allgemeine Schranke. Quelle: `wet/city_comparison_*.json`.

[Belegt] Muldenregel, Kennung und örtlicher Algorithmus bleiben unverändert; ersetzt wird der dichte Speicher. Beide ursprünglichen Abrisse stimmen mit Regen 2 und der Vollrechnung überein. Geprüft: 240 Änderungsrunden, Teilung, Vereinigung, Bodenloch und Seitenwiederverwendung. 8.192 Seiten je Hauptpuffer und 4.096 für die Altrevision sind feste Kapazitätsgrenzen.

[Belegt] Beim gemeinsamen Tausch werden alte Integrale und alte Muldenkennungen aufbewahrt. Spät verbuchter alter Regen darf weder eine erst neu entstandene Mulde noch deren erst neu geschaffenen Speicherraum benutzen. Ein gezielter Gegenfall fand diesen Fehler; Epochenkennung und gespeicherter alter Freiraum beheben ihn. Film entfernter Flächen fällt zur vorbereiteten festen Oberseite darunter. Verschwindende Mulden übergeben Wasser ausdrücklich weiter.

[Gerechnet] In jeder ausgegebenen Zeile gilt exakt, einschließlich der ganzzahligen Bruchzähler:

`Eingang = Film + verdunstet + Mulden + Wasserübergabe + Außenabfluss + unterwegs + noch zu verbuchen`.

[Gerechnet] Flächensummen, offene Integrale, Überlauf und Transfers werden ebenfalls geprüft. Bilanzfehler: **null**. Noch nicht verbuchtes Wasser bleibt ausdrücklich im offenen Konto.

[Annahme] Erhalten wird der tatsächlich zugeführte **abgetastete Modellregen**. Die neue Flächenquadratur konserviert nicht automatisch dieselbe unabhängige Himmelszuflussmenge wie die alten Aperturstrahlen. Diese Änderung wird nicht durch die korrekte Nässebilanz aufgehoben.

## 7. Zeiten, Wiederholung und Lieferung

[Belegt] Native Cloud-Messung, Linux, g++ 14.2.0, C++17 `-O3`, ein Thread. Prozessorbezeichnung je Lauf in `cpuinfo.txt`. Feste Arbeitsmengen in beiden Prozessen; Wand- und Thread-Prozessorzeit stehen getrennt in den Rohdaten. Ausgaben und Kontroll-Neuaufbauten zählen nicht als Simulationsschritt.

[Gerechnet] Größter beobachteter Schritt beider abschließender Läufe, Zahl der Nässeüberschreitungen zusammen, schlechtestes vollständiges 60-Schritt-Fenster als Mittel:

| Fall | Ganzer Takt max. | Nässe max. | Nässe >1 ms | Schlechteste Sekunde, ganzer Takt |
|---|---:|---:|---:|---:|
| Dach | 12,898 ms | 4,654 ms | 10 | 0,580 ms |
| 80.000 | 6,748 ms | 3,674 ms | 25 | 0,685 ms |
| Doppeländerung | 10,196 ms | 10,145 ms | 90 | 0,704 ms |

[Gerechnet] **Kein Schritt über 1 ms: nicht erfüllt.** Auch die früheren Profile verfehlten das Ziel; dort wurden Nässe-Spitzen bis 146,549 ms erfasst. Alle Rohzeiten bleiben erhalten. Die Ursachen der Spitzen sind nicht abschließend bestimmt. Feste Arbeit und niedrige Mittelwerte ersetzen diesen fehlenden Nachweis nicht.

[Gerechnet] Zwei getrennte abschließende Prozesse: **21 Dateien mit 370.814.683 Bytes je Lauf direkt byteweise gleich**. Verglichen werden Karten, Geometrie, Mulden, vollständiger Nässezustand samt Resten und Wartelisten, Muldenkonten, Scheduler-/Speicherseitenzustand und Ablauf-/Bilanzzeilen. Zusätzlich sind die drei in `quality/repeatability.json` aufgeführten Güteausgaben zweier Prozesse bytegleich. Ergebnisse und Prüfsummen: `evidence/repeatability.json`, `quality/repeatability.json`.

[Belegt] ZIP: Quellen, Eingabe, Vertrag, Rohdaten, Bild und `run_experiment.py`. Aufruf: `python3 run_experiment.py --out reproduziert`. Große Zustände werden neu erzeugt; ihre Hashes/Größen liegen bei. Vorläufe sind getrennt gekennzeichnet.

## Quellen

[Belegt] Q1: Projektstand/E9. Q2: Vorgänger. Neue Daten: die genannten ZIP-Dateien.

[Q1]: https://github.com/BenjaminHornung/Weltraum-Spiel/blob/9d88bb5ff48ef24d61619cd8dd5a1711b6a7dfe1/docs/hestia/engine-v2/STAND.md
[Q2]: https://github.com/BenjaminHornung/Weltraum-Spiel/tree/105efb7e8c016d30890e9f57565acb812af82886/Regen_2

## Nicht gemacht

[Belegt] Kein Engine-Einbau, Rust/WASM/Browserlauf oder Zielgeräte-Nachweis. Keine eingehaltene 1-ms-Grenze, keine schnelle Freigabe nach Abriss und keine Filmreaktion binnen 2 s. Keine exakt kontinuierliche Flächenintegration, keine global identische Himmelsbilanz gegenüber Regen 2 und keine identische zeitliche Filmregel. Kein beliebiger Ausbau der vorab bekannten Flächen-/Empfängerreserve; keine allgemeine Wasserregel für neu gebaute, dadurch verdeckte Flächen. Keine Tropfenflugzeit, Spritzer, gebogenen Wege, bewegten Trümmer, Versickerung oder allgemeine Wasserströmung. Keine neue Kopplung an Rauch, Staub, Feuer oder Nebel.
