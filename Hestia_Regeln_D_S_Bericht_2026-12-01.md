# Hestia Engine V2: Rechenprobe der Regeln D und S

Einzelbericht zum vollständigen ZIP-Paket. Quell- und Datenpfade beziehen sich auf dessen Verzeichnis `hestia_ds`. Alle numerischen Ergebnis- und Fehlfalltabellen sind auch hier enthalten.

**Stand: 1. Dezember 2026.** Eigenständiges, ausgeführtes Python-Paket mit unverändertem Regel-A-Referenzsolver. Bericht, Quelltext, Tests und vollständige Fehlfalltabellen sind enthalten.

## 1. Ergebnis und Entscheidung

**D ist als zusätzliche Prüfung enger Druckquerschnitte brauchbar. S erkennt offensichtlich zu lange, beidseitig gestützte Balkenfelder. Beide zusammen ersetzen keine Prüfung von Momenten, Kragarmen, Bögen und Lastumlagerung.**

Bei den 27 jeweils frisch aufgebauten Abbaustufen der sechs Originalbauwerke erzeugt die untersuchte Kombination **einen Fehlbruch und acht übersehene Brüche**. Die acht korrekt erkannten unzulässigen Eingänge über beide Serien zusammen werden sämtlich schon durch fehlende Ankerpfade erkannt. Positive Auflagefläche plus Drucküberschreitung liefert in den ursprünglichen 54 Eingängen keinen zusätzlichen Treffer. In den neun neuen Gegenfällen erkennt D dagegen die dünne Mittelstütze und den schweren Turm auf zwei Füßen; S erkennt die 250-m-Spannweite. Der Bogen nach Widerlagerverlust und der lange Kragarm bleiben für D/S ohne Bruchsignal.

Diese Fehlerzahlen bewerten **D und S als isolierte Auslöser** gegen das alte Kapazitätsmodell. Sie sind keine gemessenen Fehlerzahlen der vollständigen aktuellen Kombination aus Schwerpunkt, Kraglänge, D, S, Kontaktphysik und Aufprallbruch. Der aktuelle Schwerpunkt- und Kragtest kann einige dieser Fälle bereits erkennen. Umgekehrt gelten beim Referenzsolver andere Auflagerannahmen als bei einem reinen Druckkontakt.

Für eine Ergänzung der Engine empfehle ich:

1. D lokal an inneren Querschnitten ergänzen und einen überlasteten Querschnitt als Bruchkandidaten melden.
2. S zunächst als begrenzte Plausibilitätsregel für erkennbare Balken- und Deckenstreifen einsetzen. `nicht anwendbar` darf nie `stabil` bedeuten.
3. Die bestehende Zusammenhangssuche, Schwerpunkt- und Kraglängenprüfung beibehalten, ihre Lagerannahmen aber ausdrücklich von den fixierten LP-Ankern trennen.
4. Geschossweisen Einsturz über lokale Trennflächen und nachfolgende Fall-/Aufprallereignisse herstellen. Ein einziges globales Ja/Nein für die gesamte verbundene Gebäudemasse kann das nicht leisten.

## 2. Belegt, gerechnet und Annahme

| Kennzeichnung | Inhalt in dieser Lieferung |
|---|---|
| **Belegt** | Originalarchiv, sechs unveränderte Geometrien, Abbaugruppen, Parameter, Quellhashes und dokumentierter V2.3d-Quellstand. |
| **Gerechnet** | Neu ausgeführte Referenzaufrufe, D-/S-Werte für alle 54 Eingänge, neun Gegenfälle sowie zwei ergänzende Türme im Engine-Raster, Fehlfallzahlen, Parametervergleich, Rasterprobe und Ereignisprobe. Der hohe feine Turm bleibt in der LP-Referenz wegen Zeitlimits ungeklärt; ein separater Druckschnitt schließt sein Gleichgewicht aus. |
| **Annahme** | Konkrete geometrische S-Definition, ihre Faktoren 8 und 6, vier bisher unkalibrierte Stoffprofile, Vorsegmentierung und Abbremslänge der Geschossprobe. |

Ein berechnetes Ergebnis ist immer an sein Modell gebunden. Die Referenz prüft zulässige Kräfte und Momente in einem gebundenen Würfelgraphen. Sie ist kein vollständiger Nachweis für reale Gebäude.

### Gesicherte Ausgangsbasis

Das wiedergefundene Archiv `Hestia_Regel_A_Python_Prototyp_2026-11-30.zip` hat SHA-256 `e1673a6c5c223e0a80c52b1660e73b66a0cca26f65ea23f5a9208f6c6278b898`. Alle 35 Einträge seines Manifests stimmen. Die unveränderten Quellen liegen vollständig unter vendor/rule_a (`hestia_ds/vendor/rule_a/README.md` im ZIP).

Die sechs Szenen sind Halle auf vier Säulen, hohler Turm, zweigeschossiges Haus, Brücke, treppenförmiger Bogen und Überhang mit Hilfsstützen. Es sind die Modelle der Regel-A-Probe, nicht die separat beauftragten neuen Haus-, Scheunen- oder Stadtmodelle.

| Szene | Analysewürfel | ursprüngliche Anker | Abbaugruppen | Originalprofil | Abmessungen x × y × z |
|---|---:|---:|---:|---|---|
| Halle | 69 | 4 | 4 | structural | 4,5 × 3,5 × 2,5 m |
| Turm | 160 | 12 | 4 | masonry | 2,0 × 6,5 × 2,0 m |
| Haus | 173 | 20 | 4 | masonry | 3,5 × 4,5 × 2,5 m |
| Brücke | 135 | 12 | 4 | structural | 7,5 × 3,5 × 1,5 m |
| Bogen | 84 | 8 | 2 | masonry | 5,5 × 4,5 × 1,0 m |
| Überhang | 84 | 8 | 3 | structural | 6,0 × 3,5 × 1,5 m |

Quelle: Originaldefinition scenes.py (`hestia_ds/vendor/rule_a/scenes.py` im ZIP), rekonstruierte Eingänge (`hestia_ds/inputs.json` im ZIP).

Ein Analysewürfel ist 0,5 m groß. Ein solcher Würfel entspricht geometrisch 4 × 4 × 4 Hestia-Zellen zu 0,125 m. Für den identischen Referenzvergleich bleibt das alte Analysemodell unverändert; die feine Rasterprobe steht in Abschnitt 10.

### Exakte Wiederholung statt eines neuen Ersatzsolvers

Aus dem Archiv wurden sämtliche Eingangszellen, intakten Fugen, ursprünglichen Anker und bisherigen Fugenbrüche wiederhergestellt. **54 von 54 Graphsignaturen stimmen**, mit **37 verschiedenen Graphen**. Die unveränderte Funktion `reference.reference` wurde für diese 37 Graphen neu ausgeführt. Beide Lastfaktorgrenzen reproduzieren das Archiv mit maximaler absoluter Abweichung **0,0**. Die Umgebung entspricht der ursprünglichen Rechnung: Python 3.12.14, NumPy 2.3.5 und SciPy 1.17.0. Beleg: unabhängige Reproduktion (`hestia_ds/evidence/original_reference_reproduced.json` im ZIP), Solverprotokoll (`hestia_ds/evidence/solver_reproduction.txt` im ZIP).

Zusätzlich lief der gesamte Vergleich erneut mit frischen Referenzen. Sein vollständiger Stand vor den im Review ergänzten Eingabeschutzprüfungen bleibt unter full_fresh_probe_before_review.json (`hestia_ds/evidence/full_fresh_probe_before_review.json` im ZIP) erhalten. Die Schutzkorrekturen ändern keine hier berichtete Entscheidung.

### Verhältnis zum geprüften Rust-Stand

Der geprüfte Featurebranch V2.3d ist auf Commit `d9a4b2dcd55a620f79827aba9d4d45d284b58749` festgehalten. Seine Standprüfung verwendet Schwerpunkt und konvexe Hülle tatsächlicher Kontakte sowie stoffabhängige Kraglängen. Gelände muss einen nachgewiesenen Pfad zum Weltboden haben. Die Rust-Szenen bestätigen den SHA-256 des Originalarchivs und erweitern jeden alten Würfel auf 64 feine Zellen.

Allerdings verwendet Rust andere Materialprofile: `stone` und `hallMasonry`; letzteres hat dort 1.800 kg/m³, im alten Python-Vergleich sind es 2.000 kg/m³. `strengthN` ist außerdem keine ohne Weiteres austauschbare Pascal-Angabe. Diese Parameter wurden nicht in den Vergleich hineingemischt. Gepinnte Quelllinks und die Abgrenzung zum Darstellungszweig stehen im Quellenindex (`hestia_ds/docs/SOURCE_INDEX.md` im ZIP).

## 3. Was die Vergleichsrechnung tatsächlich entscheidet

Jeder freie Würfel erhält drei Kraft- und drei Momentengleichungen. Jede intakte Fuge darf Druck, Zug, Schub und ein Koppelmoment übertragen. Alle Fugen dürfen an der Lastumlagerung teilnehmen, auch solche, die Regel A wegen gleicher BFS-Ränge nicht belastet hat. Anker sind vollständig fixierte Körper mit unbegrenzten Weltreaktionen.

Maximiert wird der gemeinsame Eigengewichts-Lastfaktor λ. Die originale innere L1- und äußere L∞-Rechnung liefert Grenzen für das euklidische Kapazitätsmodell:

\[
\lambda_- \le \lambda_{\mathrm{euklidisch}} \le \lambda_+.
\]

Bei λ₋ ≥ 1 ist ein zulässiges nominales Gleichgewicht belegt. Bei λ₊ < 1 ist es ausgeschlossen. Ein die Schwelle überdeckendes Intervall mit λ₋ < 1 ≤ λ₊ oder ein numerischer Widerspruch bleibt ungeklärt; der Code berücksichtigt dabei seine ausgewiesenen numerischen Toleranzen. Während des Solverlaufs werden der berechnete Kraft-/Momentenzeuge sowie Gleichgewichts- und Kapazitätsresiduen geprüft; der Optimiererstatus allein reicht nicht. Die Ergebnisdatei speichert die Validitätsflags, Residuen und das obere Zertifikat, standardmäßig aber nicht den vollständigen Kraft-/Momentenvektor. Originalreferenz (`hestia_ds/vendor/rule_a/reference.py` im ZIP), [SciPy-Schnittstelle](https://docs.scipy.org/doc/scipy-1.17.0/reference/optimize.linprog-highs.html).

Die Methode ist exakt dieselbe wie in der Regel-A-Probe. Das bedeutet nicht, dass die beiden normbasierten Grenzen immer gleich sind oder dass ein elastischer, geometrisch nichtlinearer Solver vorliegt. Nicht enthalten sind unter anderem Knicken, elastische Verformungsverträglichkeit, trockene einseitige Reibkontakte und reale Bruchenergie. Ein negatives Ergebnis bestimmt auch nicht die richtige Bruchfuge oder die Größe des zwingend fallenden Fragments.

Die alte verzögerte Regel-A-Politik von 1,2-fachen Kapazitäten entspricht der Referenzschwelle 1/1,2. Bei diesen 54 Eingangstopologien ändern sich die zulässig/unzulässig-Labels durch diese alternative Schwelle nicht. Die Ereigniszählung der früheren Regel-A-Lieferung wird trotzdem nicht mit den jetzigen Zustandssignalen vermischt.

## 4. Regel D: Druck mit tatsächlich vorhandenen Kontaktflächen

### 4.1 Formel

Für ein betrachtetes oberes Teil U und seine tragenden Kontaktflächen F gilt:

\[
W_U = g\sum_{v\in U}\rho_v a^3,
\qquad
C_D(U)=\sum_{f\in F} A_f\,\phi_f\,f_{c,f}.
\]

\[
D(U)=[W_U>C_D(U)].
\]

Bei einem einheitlichen Stoff reduziert sich das auf die angefragte Form `Masse × g > Auflagefläche × Druckfestigkeit × Sicherheitsmultiplikator`. W und C sind Kräfte in Newton; kg darf nicht direkt mit N verglichen werden. `φ` ist hier ein Festigkeitsmultiplikator mit 0 < φ ≤ 1. Wer stattdessen einen üblichen Sicherheitsdivisor γ ≥ 1 verwenden will, setzt φ = 1/γ. Eine vermeintlich sichere Multiplikation mit γ = 2 würde die Tragfähigkeit verdoppeln und hätte die entgegengesetzte Wirkung.

Für ein gemischtes Kontaktpaar wäre der schwächere wirksame Druckwert maßgebend. Der Code summiert die expliziten Druckkapazitäten der Fugen, kann also unterschiedliche Fugenwerte verarbeiten. Die gelieferten Originalgeometrien sind jedoch jeweils homogen. Im exakten Vergleich gelten unverändert 0,8 MPa für `structural` und 0,6 MPa für `masonry`, ohne zusätzliche Abminderung.

### 4.2 Welche Teile und welche Flächen?

Nur die gesamte Kontaktfläche am Gebäudeboden zu prüfen reicht nicht. Ein breites Fundament kann eine einzige dünne Stütze im Inneren verdecken. Deshalb betrachtet D jede waagerechte Schnitthöhe und die zusammenhängenden Teile oberhalb dieses Schnitts. Es summiert deren vollständige Masse sowie die **intakten horizontalen Fugen durch den Schnitt**. Seitenflächen, bloße Kantenkontakte und geöffnete Fugen tragen zu diesem Druckquerschnitt nichts bei.

Die Teilmenge wird nicht durch manuell gesetzte Geschossnamen oder nachträgliche Szenen-Sonderfälle bestimmt. Ein Bauteil kann auf diese Weise innerhalb einer noch vollständig verbundenen Gesamtstruktur als überlastet auffallen. Teile mit einem fixierten Anker werden von diesem konkreten Druckschnitt ausgelassen, weil die originale Referenz an diesem Anker unbegrenzte Reaktionen zulässt.

Bei null verbliebener Auflage ist zwischen einer leeren Szene und einer vorhandenen ankerlosen Komponente zu unterscheiden. Letztere erhält bereits durch die Zusammenhangssuche das Signal C. In den Ergebnisdateien steht deshalb `D_pressure` ausschließlich für positive Fläche mit Kapazitätsüberschreitung und `D = C oder D_pressure`. Ein kompletter Auflagerverlust wird nicht als neu entdeckte Materialquetschung ausgegeben.

### 4.3 Was dieser Schnitt beweist und was nicht

**Gerechnet/begründet:** Unter der alten Schwerkraft- und Fugensemantik ist `W > Summe der nominalen Druckkapazitäten` ein hinreichender Grund für ein negatives Gleichgewichtsurteil. Man summiert die vertikalen Kraftgleichungen aller Würfel des oberen Teils. Innere Kräfte heben sich paarweise auf. Alle verbleibenden Fugen durch den horizontalen Schnitt können zusammen höchstens C_D nach oben übertragen. Das Gewicht W muss aber ausgeglichen werden. Ist W größer, existiert kein zulässiges Gleichgewicht des unveränderten Graphen.

Ein bestandener Schnitt ist nur eine notwendige Teilbedingung. Die tatsächliche Reaktionsverteilung kann einzelne Stellen überlasten, obwohl die gesamte Fläche rechnerisch ausreicht. Exzentrische Lasten, Zug, Biegung, Schub und Knicken bleiben offen. Bei zwei Auflagern mit x₁ < x₂ beeinflusst die Schwerpunktlage beispielsweise die Reaktionen: `R₁ = W(x₂−x_G)/(x₂−x₁)` und `R₂ = W−R₁`. Die bloße Summe der Auflageflächen enthält diese Verteilung nicht.

Wird für D eine zusätzliche Abminderung φ < 1 eingesetzt, die in der Vergleichsreferenz fehlt, gilt der Ausschlussnachweis zunächst nur für diese abgeminderte Kapazität. Die Hauptauswertung verwendet unverändert die nominalen Originalkapazitäten; die spätere Spielparametertabelle ergibt nach Multiplikation wieder dieselben wirksamen Grenzen.

Abgetrennte Pfeilerreste, die noch am Dach hängen, können an höheren Schnitten zusätzliche Kontaktkapazität erscheinen lassen. Das macht diese notwendige Prüfung schwächer; es erzeugt keinen positiven Tragfähigkeitsbeweis. Die Basis- und die anderen inneren Schnitte werden weiter geprüft. Ohne eine Lastwegzuweisung darf man nicht beliebig einzelne Kontaktflächen aus der Summe entfernen und die dadurch entstehende Überlast als zwingend ausgeben.

### 4.4 Daten und Aufwand

Benötigt werden Zellmasse, Höhenlage, intakte Nachbarfugen, horizontale Kontaktfläche und Ankerkennung. Das sind Größen aus den ohnehin besuchten Zellen und ihren Flächen. **Die drei bloßen Gesamtsummen Masse, Kontaktfläche und projizierter Grundriss reichen dennoch nicht.** Die Information muss nach Höhe und oberem Zusammenhang erhalten bleiben.

Die Implementierung aktiviert Zellen von oben nach unten, vereinigt verbundene Teile und führt Massen- und Kontaktflächensummen weiter. Erst die vollständig verarbeitete Ebene wird geprüft. Ein Teil der Ebene allein könnte einen künstlichen Engpass vortäuschen. So wird keine vollständige Zusammenhangssuche für jede Höhe benötigt. Es bleiben zusätzliche lineare Hilfsdaten und Sortierarbeit. Gemessene Pythonlaufzeiten wären keine Zusage für die Hestia-Echtzeitkosten.

## 5. Regel S: lichte Spannweite und gebundene Dicke

### 5.1 Eindeutige, prüfbare Konkretisierung

S wird hier auf gerade, zusammenhängende x- oder z-Streifen in einer Höhenlage angewendet. Zwei Auflager zählen nur dann als direkte Auflager, wenn intakte vertikale Zellketten bis zu ursprünglichen Ankern führen. Ein Pfeilerschaft, dessen Fuß entfernt wurde und der noch am Dach hängt, wird dadurch nicht zum Auflager.

Zwischen zwei ein Zelle breiten Auflagern an den Positionen i und j ist die lichte Weite:

\[
L_{\mathrm{frei}}=(j-i-1)a.
\]

Die Auflagermitten zu verwenden würde jeweils eine Zellkante zu viel zählen. Lücken im Bauteil oder gebrochene horizontale Fugen unterbrechen den Streifen.

Die Grenze lautet:

\[
L_{\max}(m,t)=k_m t,\qquad S=[L_{\mathrm{frei}}>k_m t].
\]

Die lineare Dickenregel ist eine **angenommene Spielregel**. Sie wird hier nicht aus Biegetheorie abgeleitet. Bereits bei einem einfachen Eigengewichtsbalken hängt die Tragweite auch von Last, Dichte, Lagerungsart und Biegefestigkeit ab. Eine reine Material-/Dickenregel reagiert insbesondere nicht auf zusätzliche Last, solange die Geometrie unverändert bleibt.

Im untersuchten Vergleich gilt k_structural = 8 und k_masonry = 6. Damit lösen alle intakten Originalbauwerke nicht aus. Ein kleinerer k-Wert ist nicht automatisch genauer; Abschnitt 8 zeigt den entstehenden Fehlbruchhandel.

### 5.2 Dicke ohne falsche Verstärkung

t ist der kleinste durchgängig gebundene vertikale Querschnitt auf dem Weg zwischen den Auflagern. Gezählt wird oberhalb und unterhalb der gescannten Lage. Würde nur nach oben gezählt, erschiene jede oberste Lage eines dicken Balkens als eigenständiger dünner Balken.

Benachbarte Höhenlagen werden nur zu einem dickeren Querschnitt zusammengefasst, wenn beide vertikalen Seitenverbindungen und die dazwischenliegenden horizontalen Fugen intakt sind. Eine unverbundene obere Lage oder eine seitliche Brüstung vergrößert die Dicke der mittleren Fahrbahn nicht. Beim Brückenmodell haben die Randstreifen mit Brüstung 1 m Höhe, der mittlere Fahrbahnstreifen bleibt 0,5 m dick.

### 5.3 Nicht anwendbar ist ein eigenes Ergebnis

Mit nur einem Auflager gibt es kein beidseitig gelagertes Feld mehr. Das kann aus einem zuvor schon langen Feld einen gefährlichen Kragarm machen. S meldet dann `not_applicable`, keinen positiven Stabilitätsbefund und keine Spannweite von null.

Der treppenförmige Bogen hat in dieser Definition kein geeignetes beidseitiges gerades Feld. Er wird von S weder bestätigt noch verworfen. Ein globaler Abstand zwischen den Fundamenten wäre dafür eine andere, wesentlich gröbere Regel und würde den Bogen fälschlich wie einen geraden Balken behandeln. Bogenwirkung erfordert unter anderem einen geeigneten Druckpfad und die Aufnahme des Horizontalschubs; die FHWA beschreibt diese Abhängigkeit von Widerlagern und Anschlüssen ausdrücklich. [Primärquelle](https://www.fhwa.dot.gov/publications/research/infrastructure/structures/04098/14.cfm).

Auch Platten mit punktförmigen Eckauflagern werden von direkten axialen Streifen nur teilweise erfasst. S ist hier eine explizit begrenzte Heuristik und keine allgemeine Erkennung aller Tragstrukturen.

## 6. Vergleich aller ursprünglichen Lastzustände

**Zähleinheit ist ein Eingangszustand.** Ein Fehlbruch bedeutet: D/S fordert einen Bruch, obwohl die Referenz ein Gleichgewicht belegt. Ein übersehener Bruch bedeutet: D/S liefert kein Bruchsignal, obwohl die Referenz Gleichgewicht ausschließt. Es wird nicht behauptet, die Referenz kenne eine eindeutige Bruchkante. Die Ereignisfehlerzahlen der alten Regel-A-Läufe werden nicht erneut als D/S-Fehler gezählt.

Bei S wird neben dieser Einsatzbilanz die Anwendbarkeit ausgewiesen. Nicht anwendbares S liefert im Gesamteinsatz kein Bruchsignal. Ein dadurch unerkannter unzulässiger Zustand erscheint deshalb unter Übersehen, ohne dass daraus ein expliziter S-Stabilitätsbeweis gemacht wird.

### 6.1 Jeweils frisch aufgebaute kumulative Abbaustufen

27 Zustände: 13 nominal zulässig und 14 unzulässig; keine unbestimmte oder leere Topologie. Jede Stufe beginnt mit dem Original plus kumulativ entfernten Auflagergruppen. Vorherige algorithmische Brüche werden nicht übernommen.

| Regel | Richtig ausgelöst | Fehlbruch | Übersehen | Richtig ohne Signal | Ungeklärt | Leer |
|---|---|---|---|---|---|---|
| Nur Ankerpfad C | 6 | 0 | 8 | 13 | 0 | 0 |
| Nur Drucküberschreitung | 0 | 0 | 14 | 13 | 0 | 0 |
| D einschließlich Auflagerverlust | 6 | 0 | 8 | 13 | 0 | 0 |
| S allein | 0 | 1 | 14 | 12 | 0 | 0 |
| C oder S | 6 | 1 | 8 | 12 | 0 | 0 |
| D oder S | 6 | 1 | 8 | 12 | 0 | 0 |


Die acht verbleibend verankerten, von D oder S übersehenen Zustände sind Halle k=2,3; Turm k=2,3; Haus k=2,3; Brücke k=3; Bogen k=1. Der einzige Fehlbruch ist Brücke k=2.

### 6.2 Eingänge der ursprünglichen fortlaufenden Regel-A-Folge

27 Zustände: 20 zulässig, 2 unzulässig und 5 leer. Hier werden die **bereits früher durch Regel A erzeugten Resttopologien** exakt wiederverwendet. So ist der Bezug zur Originalprobe nachvollziehbar. Es handelt sich nicht um eine neue D/S-Einsturzfolge; eine solche würde nach ihrem ersten abweichenden Bruch andere spätere Eingänge erhalten.

| Regel | Richtig ausgelöst | Fehlbruch | Übersehen | Richtig ohne Signal | Ungeklärt | Leer |
|---|---|---|---|---|---|---|
| Nur Ankerpfad C | 2 | 0 | 0 | 20 | 0 | 5 |
| Nur Drucküberschreitung | 0 | 0 | 2 | 20 | 0 | 5 |
| D einschließlich Auflagerverlust | 2 | 0 | 0 | 20 | 0 | 5 |
| S allein | 0 | 1 | 2 | 19 | 0 | 5 |
| C oder S | 2 | 1 | 0 | 19 | 0 | 5 |
| D oder S | 2 | 1 | 0 | 19 | 0 | 5 |


Die beiden unzulässigen Eingänge haben bereits ankerlose Komponenten: Haus k=1 und Überhang k=3. Der erneute S-Fehlbruch betrifft wieder Brücke k=2. Er ist in dieser Serie ein eigener Tabellenzustand, aber keine unabhängige Wiederholung desselben Experiments.

### 6.3 Gemeinsame Buchhaltung, ohne Stichprobenbehauptung

| Regel | Richtig ausgelöst | Fehlbruch | Übersehen | Richtig ohne Signal | Ungeklärt | Leer |
|---|---|---|---|---|---|---|
| Nur Ankerpfad C | 8 | 0 | 8 | 33 | 0 | 5 |
| Nur Drucküberschreitung | 0 | 0 | 16 | 33 | 0 | 5 |
| D einschließlich Auflagerverlust | 8 | 0 | 8 | 33 | 0 | 5 |
| S allein | 0 | 2 | 16 | 31 | 0 | 5 |
| C oder S | 8 | 2 | 8 | 31 | 0 | 5 |
| D oder S | 8 | 2 | 8 | 31 | 0 | 5 |


### 6.4 Abdeckung von S


| Serie | S prüfbar | S nicht anwendbar | Unzulässig, S prüfbar | Unzulässig, S nicht anwendbar | Davon leer |
|---|---|---|---|---|---|
| Neu aufgebaut | 15 | 12 | 4 | 10 | 0 |
| Originalfolge | 10 | 17 | 0 | 2 | 5 |


Für die neu aufgebauten Abbaustufen hat S ein Feld in 15 von 27 Zuständen. Vier dieser prüfbaren Zustände sind unzulässig und werden verpasst; weitere zehn unzulässige Zustände besitzen kein geeignetes S-Feld. Damit sind die 14 verpassten Brüche keine Behauptung, S habe 14 positive Stabilitätsnachweise geliefert.

![Alle 54 Entscheidungen](Hestia_Regeln_D_S_Uebersicht_2026-12-01.png)

## 7. Vollständige Zustandstabellen

`k` bezeichnet die Anzahl bereits angeforderter Auflagergruppen. Die genauen Zelllisten und Gruppenbezeichnungen stehen in inputs.json (`hestia_ds/inputs.json` im ZIP) und in der CSV. `D=A0` heißt fehlender Ankerpfad. `S=n.a.` heißt kein geeignetes beidseitiges Feld. `S=OK` ist nur eine bestandene Spannweitenprüfung, kein Gleichgewichtsnachweis. Die Spalte p ist der höchste **endliche innere Schnittdruck**, auch wenn zusätzlich eine ganze Komponente ankerlos ist.

Quellen: Alle_Zustaende.csv (`hestia_ds/outputs/Alle_Zustaende.csv` im ZIP), Fehlfaelle.csv (`hestia_ds/outputs/Fehlfaelle.csv` im ZIP), vollständige Messgrößen und Zertifikate (`hestia_ds/outputs/results.json` im ZIP).


### 7.1 Neu aufgebaute Abbaustufen


| Bauwerk | k | Würfel | Referenz | λ-Grenzen | p [MPa] | D | max L/t | S | D oder S |
|---|---|---|---|---|---|---|---|---|---|
| Halle | 0 | 69 | zulässig | [4,1820; 4,1820] | 0,1913 | kein | 7,0 | OK | passend |
| Halle | 1 | 68 | zulässig | [2,2404; 2,3001] | 0,2551 | kein | 7,0 | OK | passend |
| Halle | 2 | 67 | unzulässig | [0,6970; 0,6970] | 0,3826 | kein | 7,0 | OK | übersehen |
| Halle | 3 | 66 | unzulässig | [0,1494; 0,2091] | 0,7652 | kein | n. a. | n.a. | übersehen |
| Halle | 4 | 65 | unzulässig | [0,0000; 0,0000] | 0,1795 | A0 | n. a. | n.a. | passend |
| Turm | 0 | 160 | zulässig | [4,9591; 4,9591] | 0,1210 | kein | 2,0 | OK | passend |
| Turm | 1 | 157 | zulässig | [2,5570; 2,6254] | 0,1613 | kein | 2,0 | OK | passend |
| Turm | 2 | 154 | unzulässig | [0,5220; 0,5220] | 0,2420 | kein | 2,0 | OK | übersehen |
| Turm | 3 | 151 | unzulässig | [0,0775; 0,1459] | 0,4840 | kein | n. a. | n.a. | übersehen |
| Turm | 4 | 148 | unzulässig | [0,0000; 0,0000] | 0,1112 | A0 | n. a. | n.a. | passend |
| Haus | 0 | 173 | zulässig | [4,7207; 4,7222] | 0,1195 | kein | 5,0 | OK | passend |
| Haus | 1 | 166 | zulässig | [1,8131; 1,8680] | 0,1195 | kein | 5,0 | OK | passend |
| Haus | 2 | 163 | unzulässig | [0,4808; 0,6582] | 0,1501 | kein | 2,0 | OK | übersehen |
| Haus | 3 | 156 | unzulässig | [0,0510; 0,0510] | 0,5003 | kein | 1,0 | OK | übersehen |
| Haus | 4 | 153 | unzulässig | [0,0000; 0,0000] | 0,1195 | A0 | n. a. | n.a. | passend |
| Brücke | 0 | 135 | zulässig | [6,6300; 6,6300] | 0,1207 | kein | 4,0 | OK | passend |
| Brücke | 1 | 132 | zulässig | [4,2131; 4,2131] | 0,1609 | kein | 8,0 | OK | passend |
| Brücke | 2 | 129 | zulässig | [2,1397; 2,1397] | 0,2413 | kein | 13,0 | Bruch | Fehlbruch |
| Brücke | 3 | 126 | unzulässig | [0,2072; 0,2072] | 0,4827 | kein | n. a. | n.a. | übersehen |
| Brücke | 4 | 123 | unzulässig | [0,0000; 0,0000] | 0,1089 | A0 | n. a. | n.a. | passend |
| Bogen | 0 | 84 | zulässig | [3,2176; 3,2176] | 0,0932 | kein | n. a. | n.a. | passend |
| Bogen | 1 | 80 | unzulässig | [0,0493; 0,0493] | 0,1864 | kein | n. a. | n.a. | übersehen |
| Bogen | 2 | 76 | unzulässig | [0,0000; 0,0000] | 0,0834 | A0 | n. a. | n.a. | passend |
| Überhang | 0 | 84 | zulässig | [4,6646; 4,6646] | 0,1118 | kein | 4,0 | OK | passend |
| Überhang | 1 | 78 | zulässig | [2,6987; 2,6987] | 0,1194 | kein | 4,0 | OK | passend |
| Überhang | 2 | 72 | zulässig | [1,0194; 1,0194] | 0,1295 | kein | n. a. | n.a. | passend |
| Überhang | 3 | 66 | unzulässig | [0,0000; 0,0000] | 0,1177 | A0 | n. a. | n.a. | passend |


### 7.2 Originalfolge, identische Eingänge


| Bauwerk | k | Würfel | Referenz | λ-Grenzen | p [MPa] | D | max L/t | S | D oder S |
|---|---|---|---|---|---|---|---|---|---|
| Halle | 0 | 69 | zulässig | [4,1820; 4,1820] | 0,1913 | kein | 7,0 | OK | passend |
| Halle | 1 | 68 | zulässig | [2,2404; 2,3001] | 0,2551 | kein | 7,0 | OK | passend |
| Halle | 2 | 2 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Halle | 3 | 1 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Halle | 4 | 0 | leer | leer | 0,0000 | kein | n. a. | n.a. | leer |
| Turm | 0 | 160 | zulässig | [4,9591; 4,9591] | 0,1210 | kein | 2,0 | OK | passend |
| Turm | 1 | 157 | zulässig | [2,5570; 2,6254] | 0,1613 | kein | 2,0 | OK | passend |
| Turm | 2 | 6 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Turm | 3 | 3 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Turm | 4 | 0 | leer | leer | 0,0000 | kein | n. a. | n.a. | leer |
| Haus | 0 | 173 | zulässig | [4,7207; 4,7222] | 0,1195 | kein | 5,0 | OK | passend |
| Haus | 1 | 20 | unzulässig | [0,0000; 0,0000] | 0,0294 | A0 | n. a. | n.a. | passend |
| Haus | 2 | 10 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Haus | 3 | 3 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Haus | 4 | 0 | leer | leer | 0,0000 | kein | n. a. | n.a. | leer |
| Brücke | 0 | 135 | zulässig | [6,6300; 6,6300] | 0,1207 | kein | 4,0 | OK | passend |
| Brücke | 1 | 132 | zulässig | [4,2131; 4,2131] | 0,1609 | kein | 8,0 | OK | passend |
| Brücke | 2 | 129 | zulässig | [2,1397; 2,1397] | 0,2413 | kein | 13,0 | Bruch | Fehlbruch |
| Brücke | 3 | 3 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Brücke | 4 | 0 | leer | leer | 0,0000 | kein | n. a. | n.a. | leer |
| Bogen | 0 | 84 | zulässig | [3,2176; 3,2176] | 0,0932 | kein | n. a. | n.a. | passend |
| Bogen | 1 | 4 | zulässig | ∞ | 0,0000 | kein | n. a. | n.a. | passend |
| Bogen | 2 | 0 | leer | leer | 0,0000 | kein | n. a. | n.a. | leer |
| Überhang | 0 | 84 | zulässig | [4,6646; 4,6646] | 0,1118 | kein | 4,0 | OK | passend |
| Überhang | 1 | 78 | zulässig | [2,6987; 2,6987] | 0,1194 | kein | 4,0 | OK | passend |
| Überhang | 2 | 72 | zulässig | [1,0194; 1,0194] | 0,1295 | kein | n. a. | n.a. | passend |
| Überhang | 3 | 66 | unzulässig | [0,0000; 0,0000] | 0,1177 | A0 | n. a. | n.a. | passend |


## 8. Warum die Fehler nicht allein durch andere Grenzwerte verschwinden

### Brücke: erst Fehlbruch, dann kein prüfbares Feld

Die mittlere Fahrbahn ist 0,5 m dick. Die Folge der maßgebenden beidseitigen lichten Weiten ist 2 m, 4 m und 6,5 m. Die zugehörigen L/t-Verhältnisse sind 4, 8 und 13. Die nominalen Referenzreserven betragen etwa 6,63, 4,21 und 2,14. Alle drei Zustände sind im alten Kapazitätsmodell zulässig.

Mit k=8 wird die 6,5-m-Spannweite zu einem Fehlbruch. Mit k=7 wären es schon zwei Fehlbrüche, in den Abbaustufen 1 und 2. Mit k≥13 verschwinden diese beiden Fälle. Das verbessert die Referenztreue auf diesem kleinen Datensatz, erhöht aber die erlaubte Spannweite. Nach dem Verlust des dritten Auflagers verbleibt nur noch ein Endauflager. Dann wird die Referenz unzulässig, während S unabhängig von der Wahl eines endlichen k nicht mehr anwendbar ist.

Die 250-m-Testbrücke bleibt selbst bei k=13 klar jenseits der Grenze. Die Entscheidung zwischen k=8 und k=13 sollte deshalb als Spielentscheidung und Validierungsfrage sichtbar bleiben. Sie wird hier nicht nachträglich als empirisch ermittelter Baustoffwert ausgegeben. Alle Kombinationen stehen in sensitivity.json (`hestia_ds/outputs/sensitivity.json` im ZIP).

### Druck: ein belegter Widerspruch für eine einzige Mauerwerkskonstante

Unter den noch verankerten Originalzuständen müsste eine einzige Druckgrenze für Mauerwerk:

- mindestens **0,161320 MPa** erlauben, um den zulässigen Turm nach der ersten Sockelentfernung zu halten;
- kleiner als **0,150093 MPa** sein, um das unzulässige Haus nach der zweiten Fundamententfernung zu erkennen.

Beide Anforderungen sind unvereinbar. Es gibt für dieses skalare D-Kriterium keine Materialkonstante, die beide Fälle korrekt trennt. Eine neue Sicherheitszahl löst den fehlenden Momenten- und Lastverteilungsbezug nicht.

Beim strukturellen Originalprofil existiert auf diesem kleinen Bestand zwar ein nachträgliches Trennintervall von 0,255060 bis ausschließlich 0,382590 MPa. Eine Grenze in diesem Bereich würde diese konkreten alten Zustände besser treffen. Das wäre eine nachträgliche Anpassung an die Antworten und kein Beweis, dass die Druckregel den tatsächlichen Versagensmechanismus erkannt hat. Der faire Hauptvergleich behält deshalb 0,8 bzw. 0,6 MPa bei.

## 9. Die fünf geforderten Gegenfalltypen, in neun Varianten

Die neun Gegenfälle im ursprünglichen 0,5-m-Analyseraster wurden mit derselben Originalreferenz und unveränderten Profilen gelöst. Für diese neun Fälle wurden sämtliche inneren und äußeren Optimierungen erfolgreich abgeschlossen. Koordinaten erzeugt counterexamples.py (`hestia_ds/counterexamples.py` im ZIP), Rohdaten stehen in Gegenfaelle.csv (`hestia_ds/outputs/Gegenfaelle.csv` im ZIP) und counterexample_references.json (`hestia_ds/outputs/counterexample_references.json` im ZIP). Zwei zusätzliche Türme auf genau zwei 0,125-m-Enginezellen werden anschließend getrennt ausgewiesen, einschließlich eines LP-Zeitlimits.

| Gegenfall | max p [MPa] | D-Bruch | S-Bruch | Referenz | λ-Grenzen |
|---|---|---|---|---|---|
| Haus auf schlanker Mittelstütze | 2,0601 | ja | n.a. | unzulässig | [0,2399; 0,2399] |
| Haus mit breitem Fundament und schlanker Stütze | 2,0601 | ja | n.a. | unzulässig | [0,2399; 0,2399] |
| Gerade Brücke mit 250 m lichter Spannweite | 0,3178 | nein | ja | unzulässig | [0,0043; 0,0043] |
| Hoher Turm auf zwei diagonalen Fußwürfeln | 0,7259 | ja | n.a. | unzulässig | [0,8265; 0,8265] |
| Niedriger Turm auf denselben diagonalen Füßen | 0,1962 | nein | n.a. | zulässig | [3,0581; 3,0581] |
| Treppenbogen mit beiden Widerlagern | 0,0932 | nein | n.a. | zulässig | [3,2176; 3,2176] |
| Treppenbogen nach Verlust des linken Auflagers | 0,1864 | nein | n.a. | unzulässig | [0,0493; 0,0493] |
| Überhang nach Abbau beider Hilfsstützen | 0,1295 | nein | n.a. | zulässig | [1,0194; 1,0194] |
| Langer Kragarm ohne Hilfsstützen | 0,2472 | nein | n.a. | unzulässig | [0,1359; 0,1359] |


### 9.1 Haus auf dünner Mittelstütze

Das Originalhaus wird angehoben, erhält eine zusätzliche Bodenplatte und steht auf einem einzigen 0,5 × 0,5 m breiten Stützenquerschnitt. Der höchste Druck beträgt **2,0601 MPa** gegenüber 0,6 MPa erlaubtem Mauerwerksdruck. D löst aus. S besitzt kein zweites Auflager. Die Referenz ist mit λ≈0,23985 unzulässig.

Eine zweite Variante verbreitert nur das fixierte Fundament auf 35 Würfel, lässt die Engstelle darüber unverändert. Der kritische innere Druck bleibt exakt gleich. Ein bloßer Quotient aus Gebäudemasse und gesamter Fundamentfläche würde diesen Unterschied verschleiern; die Schnittprüfung tut es nicht.

### 9.2 Brücke mit 250 m freier Spannweite

Der Test ist ein gerader, 0,5 m breiter und 0,5 m dicker massiver Streifen mit ausreichend breiten Endauflagerzonen. Die lichte Weite zwischen den inneren Auflagerkanten beträgt exakt **250 m**. Der gesamte Streifen einschließlich Auflagerlängen ist 260 m lang. Es ist kein Bogen, Fachwerk oder Seiltragwerk.

Die breite Auflage begrenzt den maximalen Druck auf **0,317844 MPa**, somit unter 0,8 MPa: D bleibt ruhig. S findet L/t=500 bei erlaubten 8 und löst aus. Die Referenz liefert λ≈0,0042919 und bestätigt fehlendes Gleichgewicht des langen massiven Balkenmodells. Dieses Ergebnis darf nicht zu der Behauptung verkürzt werden, jede denkbare 250-m-Brücke müsse brechen.

### 9.3 Turm auf zwei Zellen

Beim hohen Turm bleiben zwei diagonal gegenüberliegende ursprüngliche 0,5-m-Fußwürfel erhalten. Der Druck steigt auf **0,72594 MPa**, D löst gegen 0,6 MPa aus; λ≈0,82651. Beim verkürzten Turm mit derselben Zweizellenauflage beträgt er nur **0,1962 MPa**; D löst nicht aus und die Referenz bestätigt λ≈3,0581.

„Zwei Zellen“ ist daher für sich kein Bruchkriterium. Fläche, Zellmaß, Masse, Lage und Material zählen. Die zwei Zellen der obigen Hauptprobe sind zwei Analysewürfel zu 0,5 m. Ergänzend wurden deshalb zwei weitere Türme mit genau zwei diagonalen Fußzellen im tatsächlichen 0,125-m-Engine-Raster berechnet. Ihr Grundriss ist jeweils 0,5 × 0,5 m. Der hohe Turm ist 8,125 m hoch, der niedrige 0,5 m. Die Auflagerfläche beträgt in beiden Fällen zusammen **0,03125 m²**.

| Zusatz-Turm | Enginezellen | max p [MPa] | D-Bruch | S-Bruch | Original-LP | Druckschnitt: λ höchstens |
|---|---|---|---|---|---|---|
| hoch | 774 | 0,946665 | ja | n.a. | ungeklärt, Zeitlimit | 0,633804 |
| niedrig | 42 | 0,049050 | nein | n.a. | zulässig | 12,232416 |


Beim hohen Turm beträgt das Gewicht oberhalb der Auflager **29.583,28125 N**. Die beiden Kontakte können nach dem unveränderten Mauerwerksprofil zusammen höchstens **18.750 N** nach oben übertragen. Die Summe der vertikalen Gleichgewichtsbedingungen liefert damit unabhängig vom Optimierungslauf **λ ≤ 0,633803933 < 1**. D löst aus. Diese Aussage betrifft denselben festen Graphen und dieselbe Druckkapazität.

Die beiden unveränderten LP-Läufe für diesen hohen Turm erreichten jeweils ihr 30-s-Zeitlimit. Ihr Ergebnis bleibt in den Rohdaten ausdrücklich **unknown**. Der separate Druckschnitt wird weder als erfolgreich abgeschlossener LP-Lauf ausgegeben noch in die ursprünglichen Fehlerzahlen der 54 Eingänge eingerechnet. Beim niedrigen Turm schließen beide LP-Läufe ab; sie bestätigen λ≈12,232416. Sein Druck von 0,04905 MPa bleibt unter der Grenze. S ist bei beiden Türmen nicht anwendbar.

Die Zusatzprobe ist ausführbar mit `python fine_tower_probe.py`. Geometrie, beide rohen Solverstatus, Druckschnitt und Quellhashes stehen in fine_tower_probe.json (`hestia_ds/outputs/fine_tower_probe.json` im ZIP). Das LP-Zeitlimit ist Teil des protokollierten Befunds; seine Wiederholung kann je nach Laufzeitumgebung anders ausfallen.

Ein schlanker Turm kann außerdem knicken, während seine mittlere Druckspannung noch zulässig ist. Der alte Referenzsolver enthält diesen Mechanismus ebenfalls nicht. D gegen diese Referenz zu testen belegt daher keine Knickprüfung. [MIT: Stability and Buckling](https://ocw.mit.edu/courses/16-20-structural-mechanics-fall-2002/3b23795511db23968351d780075760c0_ho5.pdf).

### 9.4 Bogen

Der intakte Treppenbogen ist mit λ≈3,2176 zulässig, nach Entfernung eines Widerlagerfußes mit λ≈0,0493 unzulässig. Der höchste Druck liegt trotzdem nur bei 0,18639 MPa. D erkennt das Versagen nicht; S ist in beiden Zuständen nicht anwendbar. Die bestehende Schwerpunktprüfung kann diesen speziellen asymmetrischen Fall unabhängig davon erkennen.

### 9.5 Kragplatte

Der ursprüngliche Überhang ohne Hilfsstützen besitzt 5 m freie Auskragung und bleibt unter den alten festen Anschlussannahmen gerade zulässig: λ≈1,01937. Das ist ein wichtiger positiver Kontrollfall. S soll ihn nicht allein wegen eines fehlenden zweiten Auflagers als geprüft stabil ausgeben.

Eine zweite Platte verlängert die freie Auskragung auf 15 m, bei unveränderter Rückwand, Querschnittsdicke und Materialkapazität. Die Referenz fällt auf λ≈0,13592. D bleibt mit 0,247212 MPa unter 0,8 MPa, S bleibt nicht anwendbar. Der Fehler ist fehlende Biege-/Kragprüfung, nicht zu geringer mittlerer Druck.

## 10. Werte je Stoff und Übertragung ins 0,125-m-Raster

### 10.1 Vorgeschlagene Spielparameter

Alle Werte in der folgenden Tabelle sind ausdrücklich **Spielparameter**. Die effektiven Druckgrenzen von Stein und Mauerwerk erhalten das alte Vergleichsmodell. Die Dichten und Werte der übrigen vier Profile sind vorgeschlagene Startwerte, nicht an zusätzlichen Originalbauwerken nachgewiesen. Beton bedeutet hier eine abstrahierte bewehrte Tragwirkung; Bewehrung wird nicht separat gerechnet. Holz ist nicht anisotrop modelliert, Stahlvoxeln fehlen reale Profil- und Knickeffekte.

Es gilt überall φ=0,5, entsprechend γ=2. Die Tabelle zeigt sowohl die unverminderte Spielzahl f_c als auch den wirksamen Wert φf_c. Für Stein und Mauerwerk verwendet S die schon geprüften Faktoren 8 und 6. Die S-Faktoren der übrigen vier Profile sind vorgeschlagene, noch nicht an diesen Originalbauwerken geprüfte Startwerte. Die Materialkalibrierung rechnet das Eigengewicht bei einer anderen Dichte neu; eine schwere Stahlzuordnung kann dadurch tatsächlich mehr Druck erzeugen.

| Stoff | ρ kg/m³ | f_c MPa | wirksam MPa | k für Lmax=k·t | Originalkalibrierung |
|---|---|---|---|---|---|
| Stein | 2400 | 1,60 | 0,80 | 8 | ja, zugeordnet |
| Mauerwerk | 2000 | 1,20 | 0,60 | 6 | ja, zugeordnet |
| Beton | 2400 | 2,40 | 1,20 | 10 | nein, Startwert |
| Stahl | 7850 | 20,00 | 10,00 | 20 | nein, Startwert |
| Holz | 600 | 0,80 | 0,40 | 12 | nein, Startwert |
| Füllstoff | 1200 | 0,30 | 0,15 | 0 | nein, Startwert |


Lose Füllstoffe erhalten k=0, also keine frei überspannende Fläche. Das ersetzt keine Schüttwinkel- oder Reibungsregel und erlaubt nicht, einen Füllstoff-Kragarm ohne zweites Auflager automatisch zu halten. Füllstoff wird keinem der sechs tragenden Originalmodelle zugeordnet. Die Anforderung „kein Ausgangsbauwerk fällt“ wird für die festgelegte reale Zuordnung geprüft, nicht durch eine künstliche Tragfähigkeit von losem Füllmaterial erzwungen.

### 10.2 Nachweis für alle sechs Ausgangsbauwerke

| Bauwerk | Zuordnung | max p MPa | D-Grenze MPa | D-Reserve | max L/t | S-Grenze | Ergebnis |
|---|---|---|---|---|---|---|---|
| Halle | stone | 0,1913 | 0,8 | 4,18 | 7,0 | 8 | kein D/S-Bruch |
| Turm | masonry | 0,1210 | 0,6 | 4,96 | 2,0 | 6 | kein D/S-Bruch |
| Haus | masonry | 0,1195 | 0,6 | 5,02 | 5,0 | 6 | kein D/S-Bruch |
| Brücke | stone | 0,1207 | 0,8 | 6,63 | 4,0 | 8 | kein D/S-Bruch |
| Bogen | masonry | 0,0932 | 0,6 | 6,44 | n. a. | 6 | kein D/S-Bruch |
| Überhang | stone | 0,1118 | 0,8 | 7,15 | 4,0 | 8 | kein D/S-Bruch |


Damit löst im Ausgangszustand keines der sechs Testbauwerke durch D/S aus. Beim Bogen bedeutet dies bestandene D-Prüfung und fehlende S-Anwendbarkeit. Die Referenz bestätigt zusätzlich alle sechs intakten Originale.

### 10.3 Rasterprobe, tatsächlich ausgeführt

Alle sechs intakten Bauwerke wurden auf 0,125 m unterteilt. Ein alter Würfel wird dabei nicht verkleinert, sondern durch 64 neue Zellen mit gleichem Gesamtvolumen ersetzt. Bleibt das gesamte ursprüngliche Ankervolumen fixiert, bleiben Gesamtmasse, fixierte und freie Masse, Schwerpunkt, maximaler D-Druck sowie alle Kombinationen aus Achse, lichter S-Weite und gebundener Dicke erhalten. Die Anzahl geprüfter horizontaler Schnitte wächst um Faktor 4, die Anzahl axialer S-Felder um Faktor 16. Entscheidungen ändern sich nicht.

Als zusätzliche Variante wurden nur die untersten 16 Kinder jedes alten Ankerwürfels fixiert. Damit sind drei Viertel der bisherigen Ankermasse plötzlich freie Masse. Der maximale Druck steigt in fünf Szenen um 7,36 bis 8,83 kPa; beim Haus bleibt ein höher gelegener Engpass maßgebend. Auch hier löst kein intaktes Modell aus. Dies zeigt, warum „gleiche Geometrie“ ohne gleiche Ankerdefinition kein identischer Versuch ist.

Diese Unterteilung ist ein belegter geometrischer D/S-Vergleich. Der vollständige Kräfte-/Momentensolver wurde für das feine Netz nicht neu als mechanisch gleichwertig zertifiziert. Die ursprünglichen Momentkapazitäten skalieren mit dem einzelnen Analysequerschnitt und dürfen nicht ohne weiteren Nachweis als elastisch identische Kontinuumsunterteilung behandelt werden. Rohdaten: scaling.json (`hestia_ds/evidence/scaling.json` im ZIP), Code: scaling.py (`hestia_ds/scaling.py` im ZIP).

## 11. Geschossweiser Einsturz statt eines einzigen kippenden Körpers

### 11.1 Die Entscheidung muss eine Stelle liefern

Ein globales Signal „diese gesamte zusammenhängende Masse ist instabil“ bestimmt noch keine Trennfläche. Wird daraus sofort ein einziger Starrkörper, bleibt ein Umkippen als großes Stück möglich, selbst wenn der auslösende Test D oder S heißt.

Für einen geschossweisen Einsturz braucht der Kern lokale Struktureinheiten und Verbindungen, beispielsweise Deckenfelder, Wandstreifen, Stützen und deren Anschlussflächen. Diese dürfen aus der Geometrie abgeleitet oder im Testbauwerk markiert werden; sie sind zusätzliche Strukturinformation. Die Testregeln sollen kritische Kontakte bzw. Felder zurückgeben, nicht bloß ein globales Boolean.

Der enthaltene D-Code gibt Schnitthöhe, eine repräsentative Zelle und Kennwerte des oberen Zusammenhangs zurück; die vollständige Schnittmenge und ihre Fugen lassen sich daraus und aus dem Graphen rekonstruieren. S gibt Auflager, Achse, Weite und Mindestdicke zurück. Daraus kann ein nachfolgender Bruchschritt Kandidaten bilden. Eine exakt überlastete Summenfläche beweist allerdings nicht, welche einzelne Stütze als Erste brechen muss. Eine Auswahl nach lokalem Druck, Beschädigung oder vorgegebenen Materialregionen bleibt eine zusätzliche Regel.

### 11.2 Erforderliche Ereignisfolge

1. Betroffene lokale Querschnitte und Auflager nach einem Eingriff aktualisieren.
2. Bestätigte überlastete Fugen bzw. ausgewählte Teilflächen öffnen. Gleichstände deterministisch lösen; keine willkürliche Iterationsreihenfolge.
3. Zusammenhang und verbleibende Stützung neu prüfen. Nur die tatsächlich abgetrennten oder lokal freigegebenen Teile zu dynamischen Körpern machen.
4. Der Starrkörpersolver übernimmt Fall und Rotation dieser Teile. Das untere Geschoss bleibt vorerst bestehen, sofern seine aktuelle statische Prüfung besteht.
5. Erst beim tatsächlichen Kontakt die Auftrefflast bzw. das vorhandene Aufprallbruchmodell anwenden. Dadurch kann das nächste Geschoss lokal versagen.
6. Masse und Lasten genau einmal übertragen, Kontakte neu aufbauen und die betroffenen Nachbarn erneut einreihen. Schutt wird nur mit tatsächlich gültigem Kontakt und bewiesener Stützung zu einem neuen Auflager.

Statische Wiederholung allein erzeugt eine Kette von Auflagerverlusten, aber keine durch Schwerkraft erzeugte Aufpralllast. Eine Unterteilung der Körper allein erzeugt ebenso wenig eine mechanisch begründete Bruchentscheidung. Beide Aufgaben bleiben getrennt.

### 11.3 Kleine ausführbare Ereignisprobe

collapse_demo.py (`hestia_ds/collapse_demo.py` im ZIP) enthält drei vorsegmentierte Geschosse mit je 1.000 kg, 3 m Abstand und angenommener lokaler Auflagerkapazität von 100 kN. Vor dem Eingriff liegen die statischen Lasten bei 29,43, 19,62 und 9,81 kN, also unter der Kapazität. Ein ausdrücklich gesetzter äußerer Schnitt löst nur das oberste Geschoss.

Für die Demonstration gilt vollständiges Abbremsen über eine angenommene Strecke s=0,125 m. Für Fallmasse m, Fallhöhe h und Masse des getroffenen Geschosses m_ziel wird die mittlere Kraft angesetzt:

\[
E=mgh,\qquad
F_{\mathrm{mittel}}=(m+m_{\mathrm{ziel}})g+E/s.
\]

Das ist kein Spitzenkraftwert, kein gemessener Rapier-Impuls und keine aus D/S folgende Konstante. Nach jedem Bruch wird eine vollständig abgebremste, inelastisch zusammengefasste Gruppe angenommen, die von Ruhe erneut fällt. Diese Annahme macht die Ereignisprobe nachvollziehbar, aber nicht zu einer realen Stoßsimulation.

| Ereignis | Fallmasse | Fallhöhe | getroffene Masse | angenommene mittlere Kraft | Folge |
|---|---:|---:|---:|---:|---|
| Obergeschoss trifft mittleres Geschoss | 1.000 kg | 3 m | 1.000 kg | 255,06 kN | Mittleres Geschoss bricht |
| Gemeinsame Gruppe trifft unteres Geschoss | 2.000 kg | 3 m | 1.000 kg | 500,31 kN | Unteres Geschoss bricht |
| Gesamtgruppe erreicht Weltboden | 3.000 kg | 3 m | fixierter Boden | keine Bodenzerstörung modelliert | Kommt am Boden an |

Die Masse bleibt bei jedem Ereignis exakt 3.000 kg. Bei 1.000 kN statt 100 kN Auflagerkapazität bleibt die erste auftreffende Gruppe auf dem mittleren Geschoss liegen und die Kette stoppt. Die Tests prüfen, dass ein Aufprallbruch erst nach Ankunft und Aufprallereignis vorkommt. Rohdaten: storey_events.json (`hestia_ds/outputs/storey_events.json` im ZIP).

Für die Engine wäre der nächste Schritt, dieselbe Ereignisordnung an den tatsächlichen Voxelkörpern und Rapier-Kontakten zu prüfen. Aus dieser Demonstration wird keine gelaufene Engineintegration behauptet.

## 12. Validierung und reproduzierbare Ausführung

- **42 Originaltests bestanden**, Originaldateien unverändert und Manifest vollständig geprüft.
- **32 neue Tests bestanden**, darunter Einheiten und strikte Grenzen, innere Engstellen, gebrochene Kontakte, tatsächliche Dicke, fehlende Auflager, negative Koordinaten, leere Szenen, Materialdichte, Referenzbindung, beide Türme auf genau zwei Enginezellen sowie Geschossereignisse.
- Ein unabhängiger Differentialtest verglich D auf **100 deterministisch erzeugten Graphen und 224 Schnitten** mit einer einfachen Brute-Force-Neuberechnung. Darunter waren 89 Graphen mit geöffneten Fugen, 84 unzusammenhängende Graphen und 55 Graphen mit Ankern auf mehreren Höhen. Alle Werte und Auslöser stimmen überein. Eine gezielt eingebrachte Fehlervariante, die ankerhaltige Teile prüft, wurde erkannt.
- Alle sechs intakten Geometrien wurden bei beiden Zellgrößen geprüft.
- Neun Gegenfälle im ursprünglichen Raster wurden mit der unveränderten Referenz gelöst. Bei den zwei ergänzenden Türmen im Engine-Raster wurde der niedrige Turm erfolgreich gelöst; die zwei LP-Läufe des hohen Turms bleiben wegen Zeitlimits unbekannt. Sein separater Druckschnitt liefert einen ausdrücklich getrennten Ausschlussnachweis.
- Ein unabhängiger Code-Review bestätigte die aktuellen Graphsignaturen und die Ergebniszählung. Zwei Erweiterungsfehler wurden danach behoben und mit zuerst fehlschlagenden Tests abgesichert: neue Materialdichten müssen in die Last eingehen; gespeicherte Referenzen dürfen nur zu unveränderten physischen Graphen und Solverquellen wiederverwendet werden.

Der finale Gesamtlauf steht unter final_tests.txt (`hestia_ds/evidence/final_tests.txt` im ZIP), der unveränderte Originaltestlauf unter final_original_tests.txt (`hestia_ds/evidence/final_original_tests.txt` im ZIP). Die PNG-/SVG-Matrix zeigt alle 54 Entscheidungen; sie wurde visuell auf Lesbarkeit geprüft. Berichte und Bilder werden aus den tatsächlich gespeicherten Zahlen erzeugt.

```bash
python -m pip install -r requirements.txt
python -m unittest discover -s tests -v
python run_probe.py
python collapse_demo.py
python scaling.py
python fine_tower_probe.py
python render_results.py
python write_report.py
python verify_artifacts.py
```

`run_probe.py` verwendet standardmäßig frische Referenzaufrufe. Der ausdrücklich markierte Wiederverwendungsmodus prüft Originalgraphsignaturen und Quellen; Gegenfallreferenzen müssen zusätzlich zum aktuellen vollständigen physischen Graphen passen. `reproduce_reference.py` rekonstruiert unabhängig aus den archivierten Regel-A-Ergebnissen die 54 Eingänge und löst sie erneut. Details stehen in README.md (`hestia_ds/README.md` im ZIP).

## 13. Praktische Entscheidung für Hestia

**D als lokale zusätzliche Ablehnungsprüfung weiterverfolgen. S mit expliziter Gültigkeit und getrenntem Kragfall behandeln.** Die positiven Gegenfälle zeigen Nutzen, die ursprünglichen Fehler zeigen die Grenze.

Ein ausgebliebenes D- oder S-Signal ist kein Grund, eine andere negative Prüfung zu überstimmen. Umgekehrt sollte S mit k=8 die ursprüngliche Brücke nicht als mechanisch widerlegtes Modell verwerfen, wenn der ausdrücklich gewählte Vergleich deren Gleichgewicht bestätigt. Wer diesen früheren Bruch als Spielregel will, muss ihn als solche Entscheidung kennzeichnen. k=13 entfernt den konkreten Brückenfehlbruch, löst aber die acht verbleibenden Verpasser nicht.

Für den geschossweisen Einsturz ist der wesentliche Umbau die örtliche Bruchausgabe samt Strukturseparation und späterem Aufprall, nicht das Austauschen einer einzigen Gesamtgebäudeformel. Die Lieferung belegt die Rechenregeln und ihre Grenzen. Das lokale `game-dev`-Programm war in dieser Umgebung nicht installiert; es gibt deshalb keinen Game Development Studio-Run, keine GPU-Aufnahme und keinen neuen Hestia- oder Rapier-Leistungsbeleg.

## Quellen

1. Originalpaket und genaue Quellstände (`hestia_ds/docs/SOURCE_INDEX.md` im ZIP), einschließlich Library-IDs und GitHub-Commit.
2. Originalgeometrien (`hestia_ds/vendor/rule_a/scenes.py` im ZIP), Originalmaterial-/Graphmodell (`hestia_ds/vendor/rule_a/core.py` im ZIP), Originalreferenz (`hestia_ds/vendor/rule_a/reference.py` im ZIP).
3. Eigene vollständige Berechnung (`hestia_ds/outputs/results.json` im ZIP), 54 Zustände als CSV (`hestia_ds/outputs/Alle_Zustaende.csv` im ZIP), Fehlfalltabelle (`hestia_ds/outputs/Fehlfaelle.csv` im ZIP), Gegenfälle (`hestia_ds/outputs/Gegenfaelle.csv` im ZIP).
4. [SciPy 1.17.0: linprog/HiGHS](https://docs.scipy.org/doc/scipy-1.17.0/reference/optimize.linprog-highs.html), nur als Beleg der Optimiererschnittstelle.
5. [MIT 16.20: Stability and Buckling](https://ocw.mit.edu/courses/16-20-structural-mechanics-fall-2002/3b23795511db23968351d780075760c0_ho5.pdf), Abgrenzung von Druckquetschen und Knicken.
6. [FHWA: Arch Bearing Pads and Arch Connections](https://www.fhwa.dot.gov/publications/research/infrastructure/structures/04098/14.cfm), Widerlager, Horizontalschub und Anschlussannahmen.
