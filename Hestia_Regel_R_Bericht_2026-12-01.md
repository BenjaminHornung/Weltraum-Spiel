# Hestia Engine V2: Regel R mit begrenzten Auflagerkräften

**Forschungsbericht vom 1. Dezember 2026**

## 1. Ergebnis und Entscheidung

**[Gerechnet]** Die entwickelte Variante `R_full_candidate` erreicht das verlangte Ziel auf den 27 unabhängigen Abbaustufen der sechs alten Testbauwerke: Sie erkennt alle 14 unzulässigen Zustände und meldet keinen Fehlbruch. Die treu nachgebaute heutige Zellregel liefert die geforderte Folge **2, 3, 3, 3, 1, 2**. R liefert dort **2, 2, 2, 3, 1, 3**, genau wie die Referenz. Grundlage: `results/evaluation.json`, `reference_small.json`, `baselines_small.json` und `rules_small.json` im Archiv.

**[Gerechnet]** Dieses Ergebnis reicht für eine Übernahme in den Kern nicht aus. Auf 24 zusätzlichen Balken im tatsächlichen Raster von 0,125 m übersieht R **11 von 15 laut Referenz unzulässigen Zuständen**. Diese Zustände durchlaufen R ohne Befund, obwohl die Referenz ihre Unzulässigkeit nachweist. Auf den 49 Stadtzuständen weicht R in sieben Fällen von der Bauteilreferenz ab. Dort sind die inneren Modelle verschieden. Die Befunde und ihre Grenzen werden unten getrennt ausgewertet.

**[Gerechnet]** Ein Einsturz des Wohnblocks Geschoss für Geschoss ist nicht entstanden. In der ursprünglichen Folge werden zunächst die Füße aller acht Erdgeschossstützen durchtrennt. R findet dabei keine Überlast. Im getrennten Zusatzversuch mit weiteren entfernten Wandfüßen löst R erstmals bei Eingriff 16 aus. Genau 268 gemeldete Fugen werden geöffnet. Es entstehen zwei tatsächliche Voxelkomponenten, aber der obere Körper liegt ohne Abstand auf unteren Zellen. Bei der untersuchten rein senkrechten Bewegung bleibt der Fallweg null. Die Tragfähigkeit des neuen Druckkontakts ist **ungeklärt**. Auch der gesonderte Lauf mit sämtlichen Originalzellen aller acht Erdgeschossstützen liefert bei 2.016 entfernten Zellen beziehungsweise 9.450 kg keinen R-Befund und keinen Fall. Das ist keine bestandene Einsturzprobe.

**[Annahme: technische Entscheidung]** R ist damit ein brauchbarer Forschungsstand für nachprüfbare Überlastbefunde, aber noch keine ausreichende allgemeine Standregel für die Engine. Der nächste fachliche Schritt muss die verloren gegangene Kopplung zwischen den Schnittfamilien und die Druckkontakte nach einem Fugenbruch betreffen. Neue Materialfaktoren aus den Stadt- oder Balkenergebnissen wurden nicht eingestellt.

### Kennzeichnung und Lesart

**[Annahme: Berichtskonvention]** Jede Aussage ist über ihren Absatz oder die unmittelbar vorangestellte Tabellenbeschreibung gekennzeichnet: **[Belegt]** bedeutet aus einer benannten Quelle gelesen; **[Gerechnet]** bedeutet ausgeführter Lauf, nachgerechneter Datensatz oder ausdrücklich angegebene mathematische Herleitung; **[Annahme]** bedeutet Modellwahl, Adapter, Auslegungsentscheidung oder noch nicht ausgeführter Vorschlag. Bei einer Tabelle gilt die Kennzeichnung für alle ihre Werte. `Kein Befund` bedeutet bei den Heuristiken nicht, dass die volle Zellstatik bewiesen wäre. `Nicht geprüft` wird nie als richtig gezählt.

## 2. Quellen, unveränderte Daten und unterschiedliche Modelle

**[Belegt]** Zuerst wurde der Gesamtstand gelesen. Die verwendeten Branchstände wurden auf folgende Commits festgelegt. Die Dateien, Original-Blobnummern und SHA-256-Prüfsummen stehen vollständig in `data/source_manifest.json`. Die bytegenauen GitHub-Texte liegen in `data/github_exact/`.

| Zweck | Branch | Commit |
|---|---|---|
| Gesamtstand | `docs/hestia-engine-v2-stand` | `396fbe69d3a4248a170438b2792e910a35d112fc` |
| Heutiger Kern | `feature/hestia-engine-v2-phase-2-3d` | `d9a4b2dcd55a620f79827aba9d4d45d284b58749` |
| D/S, Referenz, Stadtpaket | `research/hestia-reports-2026-12-01` | `202093b93e5239cea5cd5eee6e46f4140670695a` |

**[Belegt]** Maßgeblich sind [STAND.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/396fbe69d3a4248a170438b2792e910a35d112fc/docs/hestia/engine-v2/STAND.md), [stability.rs](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/src/stability.rs), [materials.json](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/engine/hestia-core/materials.json), [BAUWERKE.md](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/d9a4b2dcd55a620f79827aba9d4d45d284b58749/docs/hestia/engine-v2/phase-2/2.3d/BAUWERKE.md), die beiden Forschungs-ZIPs und ihre Berichte im [festgelegten Forschungsstand](https://github.com/BenjaminHornung/Weltraum-Spiel/tree/202093b93e5239cea5cd5eee6e46f4140670695a). `sprengplatz.rs`, `structure.rs` und die archivierte `bauwerke.rs` wurden für den Kernnachbau zusätzlich gelesen. Die Stadtabschnitte 8 und 9 wurden ausdrücklich berücksichtigt.

**[Gerechnet]** Die Originaldateien `vendor/rule_a/core.py`, `reference.py`, `scenes.py` und `vendor/ds/rules.py` wurden unverändert ausgeführt. Die 43 eindeutigen alten Zustände wurden jeweils einmal frisch gelöst und auf alle 63 Quellenaliase zurückgeführt, also 54 Verlaufszeilen und neun Gegenfälle. Statusabweichungen: **0**. Größte absolute Abweichung der beiden alten Lastfaktorgrenzen: **0,0**. Das ist in `results/reference_legacy_comparison.json` nachprüfbar.

**[Belegt]** Ein Transportdetail ist dokumentiert: Einige anfangs übernommene Textdateien erhielten eine zusätzliche letzte Leerzeile. Die Arbeitskopien und ihre Hashes bleiben erhalten. Die zusätzlich gesicherten Originalkopien wurden gegen ihre Git-Blobnummern geprüft. Es gab dadurch keine Änderung der Regeln. Im Repository wurde nichts geschrieben, kein Commit erzeugt und nichts gepusht.

### 2.1 Die drei Vergleichsmodelle

**[Belegt]** Die alten kleinen Referenzbauwerke bestehen aus Würfeln mit **0,5 m** Kantenlänge. Die Referenz bilanziert an jeder freien Zelle drei Kräfte und drei Momente. Als Anker markierte ganze Würfel sind fest eingespannt und können unbegrenzte Weltreaktionen aufnehmen. Die Referenz ist ein statisches Kapazitätsmodell, kein elastischer Verformungslöser. Quelle: `vendor/rule_a/core.py` und `reference.py`.

**[Annahme]** Der direkte Vergleich von D/S, R und kleiner Referenz bleibt auf deren ursprünglichem 0,5-m-Raster. Nur der heutige Kernnachbau wird dafür tatsächlich auf 0,125 m aufgelöst. Die spätere feine Balkenserie prüft R und Referenz zusätzlich gemeinsam auf 0,125 m.

**[Gerechnet]** Für den Nachbau der heutigen Kernregel wurde jeder dieser Würfel in **4 × 4 × 4 echte Zellen von 0,125 m** aufgelöst. Die Masse der Fußwürfel bleibt Teil der Struktur. Tatsächliche Bodenflächen liefern ihre projizierten Eckpunkte für die Auflagerhülle. Die Prüfung umfasst den Ankerpfad, den Schwerpunkt über dieser Hülle und die stoffabhängige Reichweite. Die Regionzuordnung folgt auch dem originalen Hash, Jitter und der ursprünglichen Iterationsreihenfolge. Der Nachbau ist in `baseline.py` und seinen Regressionstests enthalten; er ist kein ausgeführter Rust-/WASM-Kern.

**[Annahme]** Für die Stadt stehen die untersten belegten Zellen auf Terrain. Die gelieferten Fundamentzellen bleiben Strukturmasse. Für R sind die Zellen der untersten Lage feste Anker. Quell-Z-oben wird in Forschungs-Y-oben umgerechnet. Die originalen Bauteilgruppen bestimmen ausschließlich, welche Zellen eine Abrissaktion entfernt. R erhält weder Geschossnamen noch Balken-, Wand- oder Deckenmarkierungen.

**[Belegt]** Die archivierte **Stadtreferenz** verwendet dagegen vorab gebildete starre Bauteilgruppen. Sie fixiert ganze Ankergruppen und fasst deren Kontakte zusammen. Ihr inneres Bauteil ist unendlich starr; nichttragende Teile werden nach der Zuordnung des Stadtpakets angebunden. Deshalb sind die Stadtzahlen ein Vergleich zweier Modelle. Es wäre falsch, ihre Abweichungen als streng nachgewiesene Fehlerquote gegenüber demselben zellweisen Statikorakel auszugeben. Quellen: `vendor/city/`, `data/city_reference/` und Stadtbericht, Abschnitte 8 und 9.

**[Gerechnet]** Die zuvor genannten Stadtwerte **1 / 14 / 9** gehören zur gespeicherten **Bauteilregel** des Stadtpakets. Der tatsächliche Zellnachbau liefert unter dem offengelegten Terrainadapter **11 / 17 / 18**. Alle 49 Zustände wurden geprüft. Dabei gab es keinen einzigen geometrischen Überlängenkandidaten; die Abweichung entsteht an der Bodenanbindung und der großen zusammenhängenden Fundamenthülle. Die vollständigen Ergebnisse stehen in `results/baselines_city.json`.

### 2.2 Materialwerte und Einfrierung

**[Belegt]** Die folgenden fiktiven Testprofile wurden aus der alten Referenz übernommen, nicht aus realer Baustatik abgeleitet. `moment_pa` wird im Quellmodell zu einer lokalen Fugenmomentgrenze umgerechnet.

| Profil | Dichte kg/m³ | Druck Pa | Zug Pa | Schub Pa | `moment_pa` Pa |
|---|---:|---:|---:|---:|---:|
| `structural` | 2.400 | 800.000 | 320.000 | 480.000 | 4.800.000 |
| `masonry` | 2.000 | 600.000 | 4.000 | 240.000 | 480.000 |

**[Belegt]** Der heutige Kern verwendet für die alten Szenen `stone` und `hallMasonry`, also 2.400 beziehungsweise 1.800 kg/m³ und Kraglängen von 12 beziehungsweise 7 m. Die Vergleichsreferenz behält 2.000 kg/m³ für `masonry`. Diese Unterschiede wurden nicht stillschweigend angeglichen. Dem Rust-Feld `strengthN` wurde keine erfundene Bedeutung als Druckfestigkeit in Pascal gegeben.

**[Annahme]** Für die Stadt bleiben ihre ursprünglichen Dichten und Druck-, Zug- und Schubwerte erhalten. Ihre lokale Zellmomentgrenze wird vor den Läufen als `min(Druckfestigkeit, Zugfestigkeit) × s³ / 6` festgelegt. An einer Materialgrenze gilt jeweils die kleinere der beiden Kapazitäten. Diese Übertragung vom Stadtmaterial auf einzelne gebundene Zellen ist eine Modellannahme und keine Enginekalibrierung.

**[Gerechnet]** Der eingefrorene kleine Katalog enthält 43 verschiedene alte Graphen, 26 vor ihren Ergebnissen festgelegte neue Prüffälle und zwei später gezielt ergänzte Stützenpositionsvarianten. Sein Falllistenhash lautet `b673ea274463841f7990d7a47274fb99e952bf96357faa58b93d96b9da19c7f8`. Die Vorgängerversionen bleiben erhalten. Zwei weitere asymmetrische Stützenfälle werden separat ausgewiesen. Für R wurde kein Materialwert anhand neuer Fälle oder Stadtresultate angepasst. Die feste Spannweite als Vergleichsregel wurde ausschließlich an den sechs alten Bauwerken bestimmt.

## 3. Grundform: begrenzte Druckkräfte an der Basis

### 3.1 Exakte Aufgabe

**[Annahme]** Ein zusammenhängendes freies Stück erhält pro wirklicher unterer Auflagerfläche einen vertikalen Kraftangriff in deren Mittelpunkt. Für Kontakt i seien die horizontalen Koordinaten `(x_i,z_i)`, die Fläche `A_i` und die Druckfestigkeit `σ_c,i` gegeben. Seine Kapazität ist `c_i=A_i σ_c,i`. Die Zellen haben Fläche `s²`, bei 0,125 m also **0,015625 m²**. Freie Stücke werden nach Entfernen der festen Ankerzellen aus dem Zusammenhang bestimmt.

**[Gerechnet: Herleitung]** Für Gewicht W und Schwerpunkt `(c_x,c_z)` ist die Grundform genau dann zulässig, wenn Kräfte mit folgenden Bedingungen existieren:

\[
0\le f_i\le c_i,\qquad
\sum_i f_i=W,\qquad
\sum_i x_i f_i=Wc_x,\qquad
\sum_i z_i f_i=Wc_z.
\]

**[Gerechnet: Herleitung]** Die letzten beiden Gleichungen sind die beiden horizontalen Momentengleichgewichte. Ohne die Obergrenzen ist dies genau die Schwerpunktbedingung in der konvexen Hülle der **gewählten Angriffspunkte**. Die heutige Kernregel benutzt dagegen die projizierten **Flächenecken**. Bei endlich großen Kontaktflächen sind diese beiden Hüllen nicht identisch. Gebundene Referenzfugen können zusätzlich Zug und lokale Momente tragen. Ein negativer Basisentscheid ist deshalb nur im ausdrücklich eingeschränkten Mittelpunkt-Druckmodell exakt.

**[Gerechnet: Beispiel]** Zwei Punkte bei x=0 und x=2 mit Kapazität je 1 können W=1,5 bei Schwerpunkt x=0 nicht tragen. Das Moment erzwingt die rechte Kraft null. Links wären 1,5 erforderlich, erlaubt ist nur 1. Der Schwerpunkt liegt trotzdem in der Auflagerhülle. Genau diese Information fehlt einer reinen Schwerpunktregel.

### 3.2 Vollständiger exakter Entscheider

**[Gerechnet: Herleitung]** Setze `v_i=(1,x_i,z_i)` und `b=(W,Wc_x,Wc_z)`. Alle zulässigen Resultierenden bilden die Minkowski-Summe `Z=Σ[0,c_i]v_i`, ein dreidimensionales Zonotop. Für eine Richtung n gilt:

\[
L(n)=\sum_i\min(0,c_i n\!\cdot\!v_i),\quad
U(n)=\sum_i\max(0,c_i n\!\cdot\!v_i),\quad
L(n)\le n\!\cdot\!b\le U(n).
\]

**[Gerechnet: Herleitung]** Im vollen Rang genügt es, die Nichtnullrichtungen `v_i × v_j` zu prüfen. Jede Zonotopfacette besitzt eine solche Normale. Für Rang 0, 1 und 2 werden zuerst die Zugehörigkeit zum jeweiligen affinen Träger und dann die verbleibenden Intervall- beziehungsweise Polygonbedingungen geprüft. Damit ist der Test vollständig, auch für eine einzige Stütze, eine gerade Stützenreihe oder doppelte Punkte.

**[Gerechnet]** `bounded.py` enthält die einfache Referenzausführung mit rationaler Arithmetik. Höchstens `n(n−1)/2` Paarnormalen werden gebildet. Für jede werden bis zu n Kontaktbeiträge summiert. Im Rang 3 sind das im ungünstigsten Fall `n²(n−1)/2` Generatorbesuche, also **O(n³)** rationale Rechenoperationen. Rang 2 benötigt höchstens n², Rang 1 höchstens n Generatorbesuche. Dieser einfache Code ist für kleine Auflagerzahlen geeignet, für große Rasterflächen teuer. `Fraction` behandelt Eingabefloats als ihre exakt gespeicherten Binärwerte. Dezimalphysik wird damit nicht nachträglich exakt gemacht.

**[Gerechnet]** Die zusätzlich ausgeführte Variante `bounded_sweep.py` löst dieselbe Aufgabe vollständig in **O(n² log n)** rationalen Operationen. Dazu werden die anderen Kontakte um jeden Kontaktpunkt nach Winkel geordnet. Ein gleitender offener Halbkreis hält die Summen `Σc`, `Σcx`, `Σcz` auf einer Seite jeder Geraden durch zwei Kontakte. Daraus ergeben sich U und L mit drei Skalarprodukten pro Richtung. Punkte auf derselben Geraden liefern null und werden ausdrücklich behandelt. Gleiche Punkte werden zusammengefasst. Ein einzelner Pivot benötigt eine Sortierung und einen linearen Durchlauf; es gibt n Pivots.

**[Gerechnet]** Die gezählten Grenzen sind höchstens `n(n−1)` gerichtete Facettenprüfungen, `2n(n−1)` Fortschritte des Halbkreiszeigers und `n(n−1)` Sortierelemente. Die tatsächlich ausgeführten Vergleichs- und Aggregatzahlen stehen in den Rohdaten. Die Bitlänge der rationalen Zahlen kommt als Kostenfaktor hinzu. Bei 64 nichtkollinearen Kontakten wurden im Vergleich 129.024 Generatorbesuche des einfachen Verfahrens und 4.032 Richtungsprüfungen sowie 12.550 Winkelvergleiche des Sweeps gezählt. Degenerierte und zufällig erzeugte rationale Fälle wurden gegen den einfachen exakten Entscheider geprüft. Der Sweep wurde separat entwickelt und nicht unbemerkt in die bereits gemessene Basisspalte eingesetzt.

### 3.3 Billiger positiver Zeuge und praktischer Suchweg

**[Gerechnet: Herleitung]** Für viele breite Auflager ist ein linearer positiver Nachweis möglich. Bilde die feste 3×3-Matrix `M=Σ c_i v_i v_iᵀ`, löse `Ma=b` rational und setze `f_i=c_i(v_i·a)`. Wenn alle Kräfte zwischen null und c_i liegen, sind die drei Gleichgewichte exakt erfüllt. Es genügen ein Kontaktdurchlauf für neun Matrixeinträge, ein konstantes 3×3-System, ein Durchlauf für die Kräfte und eine unabhängige Kontrolle aller Grenzen und Gleichungen. Dieses Verfahren kostet **O(n)** rationale Arbeit, ist aber nur ein ausreichender positiver Zeuge. Sein Scheitern beweist keinen Bruch. Implementierung: `bounded_affine.py`.

**[Gerechnet]** In den ursprünglichen R-Basisläufen wurden bis 60 Kontakte exakt auf Facetten geprüft. Darüber lieferte ein numerisches LP mit drei Gleichungen einen Kandidaten. Ein negativer Kandidat wird durch eine rationale trennende Richtung nachgeprüft. Ein positiver Kraftvektor wird rationalisiert, mit einer unabhängigen kleinen Kontaktbasis korrigiert und vollständig nachgerechnet. Gelingt diese Kontrolle nicht, bleibt `unknown`, auch bei einem großen numerischen Lastfaktor. Die gesonderten affinen Stadtzeugen stehen in `results/base_additional_witnesses.json`; die ursprünglichen ungeklärten Basisläufe bleiben unverändert erhalten.

**[Annahme: Ausführungsvorschlag]** Für den Kern wäre die Reihenfolge sinnvoll: vorhandenen gültigen Zeugen nachführen, affinen positiven Zeugen versuchen, einen verifizierbaren LP-Kandidaten suchen, bei Bedarf exakten Sweep als begrenzten Hintergrundauftrag rechnen. Ein pauschaler exakter O(n)-Entscheider für jede Auflageranordnung wird hier nicht behauptet. Insbesondere macht eine lineare Prüfung eines Zertifikats dessen Suche nicht automatisch linear.

## 4. Innere Schnitte, Zug und Biegung

### 4.1 Geometrie ohne Bauteilmarkierungen

**[Gerechnet]** R arbeitet auf Koordinaten, Materialnummern, Ankerzellen und offenen Zellflächen. Ein Positivachsen-Nachbaraufbau erzeugt jede vorhandene Fuge einmal. Zwei Union-Find-Durchläufe aktivieren vollständige Höhenlagen: von oben nach unten für obere Teilkörper und von unten nach oben für untere Teilkörper. Jeder neu entstehende zusammenhängende Teil erhält Masse, erste Momente, Ankerzahl und Grenzflächen. Unveränderte identische Teilkörper müssen zwischen zwei Ereignishöhen nicht erneut gespeichert werden. Quelle: `rule_r.py`, `_horizontal_sweeps`.

**[Gerechnet: Herleitung]** Ein oberer Teil ohne inneren Anker muss seine Last über die verbliebenen unteren Schnittflächen weitergeben. Ein unterer Teil, der von oben hängt, braucht entsprechend eine nach oben gerichtete **Zugkraft**. Deshalb wird der Hänger nicht wegen eines Ankers irgendwo im Gesamtgebäude übersprungen. Nur der konkrete Teilkörper mit tatsächlich enthaltenem festen Anker darf eine freie Weltreaktion benutzen. Eine schon getrennte Komponente ohne Anker geht unmittelbar an die Starrkörperbewegung.

### 4.2 Begrenzte Fugenkräfte statt unbegrenzten Zusammenhalts

**[Annahme]** Erhaltene gebundene Fugen dürfen Zug aufnehmen, aber nur bis `C_t=A σ_t`. Für die alten Mauerwerksfälle gilt 4.000 Pa, also bei 0,5 m Kantenlänge beziehungsweise 0,25 m² Fläche **1.000 N Zug je Fuge**. Für `structural` sind es 320.000 Pa. Die Stadtwerte bleiben die ihres Materialkatalogs, einschließlich **null Zug für Erde**. Nach dem Öffnen einer Fuge ist ihre gebundene Zug-, Schub- und Momententragfähigkeit null. Ein neuer Berührungskontakt wird nicht stillschweigend wieder verklebt.

**[Belegt]** Die Referenz teilt Druck, Zug, Schub und lokale Momente auf ein gemeinsames Budget auf. Mit positiver Normalkraft für Druck lautet es:

\[
\frac{\max(f_n,0)}{C_c}+\frac{\max(-f_n,0)}{C_t}
+\frac{\|f_t\|_2}{C_s}+\frac{\|m\|_2}{C_m}\le1,
\qquad C_m=\texttt{moment\_pa}\,s^3/6.
\]

**[Gerechnet: Herleitung]** Damit darf eine Fuge nicht gleichzeitig ihre volle Druck-, volle Schub- und volle Momentenkapazität ausnutzen. Bei verschwindender Kapazität ist die zugehörige Komponente null. Diese gemeinsame Begrenzung ist wesentlich für die Ausmittefälle. Eine Prüfung nur von `W/ΣA` verliert die Momentenwirkung.

### 4.3 Gemeinsame Schnittgleichgewichte

**[Gerechnet]** Die beiden Höhendurchläufe liefern zunächst skalare Kraftengpässe. Druck mit Ausmitte und Biegung werden zusätzlich durch gekoppelte Schnittgleichgewichte geprüft. Für jede Achse werden zusammenhängende Zellen innerhalb einer **eine Zelle dicken Scheibe** geometrisch zusammengefasst. Die Fugen zwischen diesen Scheiben bleiben begrenzt. Alle freien Scheibenkörper einer Achse werden gleichzeitig bilanziert. Dadurch werden unbekannte Auflagerkräfte mitgelöst; eine willkürlich gewählte Basisreaktion wird nicht als einzig mögliche Lösung festgeschrieben.

**[Gerechnet]** Die erhaltenen Gleichungen sind:

| Schnitte senkrecht zu | Erhaltene Gleichgewichte | Biegung beziehungsweise Ausmitte |
|---|---|---|
| Y | Fx, Fy, Fz, Mx, My, Mz | räumliche Kräfte und Momente über waagerechte Schnitte |
| X | Fx, Fy, Mz | Moment in der vertikalen X-Y-Ebene |
| Z | Fz, Fy, Mx | Moment in der vertikalen Z-Y-Ebene |

**[Gerechnet: Herleitung]** Beim echten Kragteil mit einzigem Anschluss liefert das Teilgewicht das Moment `M=W·l` um den Schnitt. Der Querschnitt trägt es durch begrenzte axiale Zug-/Druckkräfte mit ihren Höhenhebeln sowie begrenzte lokale Fugenmomente. Bei beidseitig gestützten Balken muss dagegen der Einfluss beider Auflager im gemeinsamen Gleichgewicht erhalten bleiben. Das ist der Grund für das gekoppelte Verfahren. Eine bloße Prüfung des Gewichts eines äußeren Halbraums würde Balken mit Ankern auf beiden Seiten häufig überspringen.

**[Gerechnet: Herleitung]** Formal ist die Tragfähigkeit eines senkrechten Querschnitts bei vorgegebenen Resultierenden N und V das Maximum von `Σ[(y_i−y_0) N_i + m_i]` über seine Kontaktkräfte und lokalen Fugenmomente, unter den Summenbedingungen für N und V und den gemeinsamen Einzelbudgets. Dem steht das Gewichtsmoment des abgetrennten Stücks abzüglich seiner gemeinsam gelösten Auflagerreaktionen gegenüber. Damit ersetzt die Geometrie und Belastung des jeweiligen Schnitts eine feste stoffabhängige Kraglänge. Die ausgeführte Scheiben-LP bildet diesen Zusammenhang innerhalb ihrer nachfolgend genannten Lockerungen ab.

**[Annahme]** Diese Schnittsysteme sind **äußere Näherungen** des vollständigen Zellmodells. Innere Fugen innerhalb einer zusammengefassten Scheibe begrenzen diese Scheibe nicht mehr. Eine mit einem Anker verbundene Scheibe wird insgesamt festgehalten. X und Z lassen räumliche Gleichungen weg. Y ersetzt die euklidischen Schub- und Momentenbereiche durch äußere LP-Boxbereiche und darf bei mehr als 20.000 horizontalen Kontakten zusätzlich Kapazitäten innerhalb ihrer konvexen Kontakthülle bündeln. Dies erleichtert Gleichgewicht und kann Versagen übersehen. Es darf nicht als vollständiger exakter Druck-mit-Ausmitte-Test jeder ursprünglichen Einzelfuge bezeichnet werden.

**[Gerechnet]** Ein ursprünglicher gültiger Zellgleichgewichtszustand passt in jede dieser äußeren Mengen. Daraus folgt: Ein sauber nachgewiesener Widerspruch ist aussagekräftig. Drei getrennt mögliche Achsgleichgewichte garantieren aber keine einzige gemeinsame Kraftbelegung aller Zellfugen. Genau diese Lücke zeigt sich in den neuen Balkenläufen. Der Ansatz erfüllt den gewünschten geometrischen Zugriff auf alle Schnittrichtungen; er löst die vollständige Kopplung noch nicht.

### 4.4 Überlastnachweis und Ausgabe der Stelle

**[Gerechnet: Herleitung]** Ein numerischer LP-Status allein löst keinen Bruch aus. Aus einem dualen Kandidaten wird eine virtuelle starre Bewegung jeder beteiligten Scheibenkomponente gebildet. An Ankern ist sie null. Die Normale zeigt von a nach b; verwendet werden `v=v_a(p)−v_b(p)` und `ω=ω_a−ω_b`. Für diese relative Geschwindigkeit und Drehgeschwindigkeit an einer Originalfuge ist die maximale innere virtuelle Arbeit

\[
h_i=\max\{0,C_c(n\cdot v),-C_t(n\cdot v),
C_s\|v-(n\cdot v)n\|_2,C_m\|\omega\|_2\}.
\]

**[Gerechnet: Herleitung]** Ist die äußere Lastarbeit größer als `Σh_i`, kann keine innerhalb der Originalkapazitäten liegende Fugenlösung diese Last halten. Das **Maximum**, nicht die Summe der vier Modenkapazitäten, folgt aus dem gemeinsamen Budget. Die Nachprüfung benutzt die ursprünglichen Einzelmassen, Einzelkontakte und Hebel. Nach außen gerundete Grenzen sichern den Vergleich: untere Lastgrenze gegen obere Kapazitätsgrenze. Nicht trennende oder nicht endliche Kandidaten dürfen keinen Bruch auslösen. Ein deutlich unter eins liegender, nicht verifizierter Kandidat wird als ungeklärt gemeldet. Die numerische Absicherung gilt unter den dokumentierten IEEE-Annahmen, nicht als Festigkeitsbeweis für reale Gebäude.

**[Gerechnet]** Die Ausgabe enthält `selected_cut` mit Achse, Lage und tatsächlichen Koordinaten sowie `opened_bonds` als Liste benachbarter Zellpaare. Bei einem skalaren Engpass ist genau dieser Schnitt überfordert. Bei einem gekoppelten Mechanismus belegt das Zertifikat dagegen eine Überlast irgendwo in seinen beteiligten Fugen. Die Auswahl einer bestimmten Ebene mit hoher virtueller Beteiligung ist eine zusätzliche deterministische **Bruchheuristik**. Sie beweist nicht, welche einzelne Fuge physisch zuerst reißt. Diese Unterscheidung ist in jedem solchen Ergebnis gespeichert.

**[Annahme]** Die jetzige Lokalisierung öffnet genau die in `opened_bonds` gemeldeten Fugen auf der ausgewählten Ebene. Das muss nicht die gesamte Ebene sein. Geschosse werden nicht vorab getrennt. Für einen späteren belastbaren Bruchmechanismus braucht es eine zusätzliche Auswahlregel oder ein Energie-/Schädigungsmodell. Auch eine über mehrere Zeitbudgets wechselnde Menge fertig gelöster Achsen kann die ausgewählte Ebene beeinflussen; die gespeicherte Ereignisfolge bleibt nachvollziehbar, aber ein neuer zeitbegrenzter Lauf muss nicht dieselbe heuristische Ebene wählen.

## 5. Wertung, Fallidentität und Referenzstatus

**[Gerechnet]** Die Identität eines Falls enthält belegte Koordinaten, Materialprofil, aktive Anker, offene vorhandene Fugen, Raster und Schwerkraft. Namen und Quellenzeilen erzeugen keinen zusätzlichen Fall. Schon entfernte Fugenendpunkte erzeugen keine künstlich neue Variante. Ein leerer Graph wird separat ausgewiesen. Quelle: `cases.py`, `data/case_catalog*.json`.

| Bestand | Quellenzeilen | Verschiedene Zustände |
|---|---:|---:|
| Unabhängige alte Abbaustufen | 27 | 27 |
| Beide alten Verlaufsserien zusammen | 54 | 37 |
| Neun alte Gegenfälle allein | 9 | 9 |
| Alte Serien plus Gegenfälle zusammen | 63 | 43 |
| Vorab eingefrorene neue Prüfmenge | 26 | 26 |
| Spätere äußere Stützenpositionen | 2 | 2 |
| Kleiner Hauptkatalog | 91 Aliase | 71 |

**[Gerechnet]** Drei der neun alten Gegenfälle sind bereits alte Geometrien. Sie bleiben als Aliase erhalten, werden im Gesamtkatalog aber nicht doppelt gezählt. Die 37 alten eindeutigen Zustände enthalten 15 unzulässige, 21 zulässige und einen leeren Graphen. Die zusätzliche Unzulässigkeit gegenüber den 14 in den 27 Abbaustufen ist `house_sequence_01`, ein bereits durch Regel A veränderter Folgezustand. Tabellen verschiedener überlappender Teilmengen dürfen nicht addiert werden.

**[Annahme: Wertung]** `Richtig` ist die Summe eines richtigen Bruchs und eines richtigen Nichtauslösens gegenüber dem ausgewiesenen Referenzmodell. `Fehlbruch` bedeutet Auslösung bei zulässiger Referenz. `Übersehen` bedeutet eine abgeschlossene Regelprüfung ohne Befund bei unzulässiger Referenz. `Nicht geprüft` bedeutet, dass ohne gültigen positiven Bruchbefund mindestens eine erforderliche Teilprüfung fehlt. Ein gültiger Überlastnachweis bleibt verwertbar, auch wenn eine andere Achse am Zeitlimit endet. Der fehlende Teil bleibt in den Rohdaten sichtbar. Ein ungeklärter Referenzzustand und ein leerer Eingang zählen jeweils in eigener Kategorie.

**[Annahme: regelbezogene Anwendbarkeit]** Beim unveränderten kleinen D/S genügt bereits eine anwendbare D- oder S-Prüfung für einen geprüften Nichtauslöser. Nur wenn weder D noch S anwendbar sind und auch kein kontaktloses Abtrennen vorliegt, steht dort `Nicht geprüft`. Bei R fehlt ohne Bruchnachweis ein geprüftes Gesamtergebnis, sobald eine vorgesehene Teilprüfung offen bleibt. Der Stadt-D/S-Port ist strenger: Ein vorhandenes S-Feld ohne Materialprofil macht einen sonst negativen Gesamtbefund ungeprüft, auch wenn D ausgeführt wurde. Diese Unterschiede bleiben in den einzelnen Anwendbarkeitsspalten sichtbar.

**[Gerechnet]** Die 71 kleinen Primärläufe liefern 42 zulässige, 27 unzulässige, einen ungeklärten und einen leeren Graphen. Für den einen offenen Fall wurde anschließend ein frischer gültiger Einheitslastzeuge gefunden. Die Vergleichsauswertung verwendet deshalb 43 zulässige, 27 unzulässige und einen leeren Zustand. Der primäre `unknown` wurde nicht überschrieben.

**[Gerechnet]** Die 49 unveränderten Stadt-Primärläufe liefern 28 zulässige, zehn unzulässige und elf ungeklärte Zustände. Vier gesonderte frische Einheitslastzeugen und sieben gesondert markierte `highs-ipm`-Läufe klären sie auf **32 zulässige und 17 unzulässige** Zustände. Der maximale Lastfaktor wurde dadurch nicht nachträglich erfunden. Eine gültige Einheitslastlösung genügt für Zulässigkeit; Unzulässigkeit verlangt eine gültige äußere Obergrenze unter eins. Rohstatus, Zusatzstatus, Solververfahren, Restfehler und Zeugen stehen getrennt in `reference_city.json` und `reference_city_unit_rechecks.json`.

## 6. Vier Regeln nebeneinander

### 6.1 Die 27 verlangten Abbaustufen

**[Gerechnet]** Alle Werte dieser Tabelle stammen aus frisch ausgeführten Läufen. Die Referenz enthält 13 zulässige und 14 unzulässige Zustände. Hier gibt es keinen leeren oder ungeklärten Referenzeingang.

| Regel | Richtig | davon Bruch | Fehlbruch | Übersehen | Nicht geprüft | Ref. ungeklärt | Leer |
|---|---|---|---|---|---|---|---|
| Heutige Zellregel | 24 | 12 | 1 | 2 | 0 | 0 | 0 |
| D mit S | 18 | 6 | 1 | 8 | 0 | 0 | 0 |
| R nur Basis | 26 | 14 | 1 | 0 | 0 | 0 | 0 |
| R alle Schnitte mit Biegung | 27 | 14 | 0 | 0 | 0 | 0 | 0 |

**[Gerechnet]** Der erste Eingriff mit Befund ergibt sich wie folgt. Null wäre bereits der Ausgangszustand; hier beginnen alle sechs Reihen ohne Befund. Quelle: `results/evaluation.json`, `small_firsts`.

| Bauwerk | Referenz | Heutige Zellregel | D mit S | R Basis | R alle Schnitte |
|---|---|---|---|---|---|
| Halle | 2 | 2 | 4 | 2 | 2 |
| Turm | 2 | 3 | 4 | 2 | 2 |
| Haus | 2 | 3 | 4 | 2 | 2 |
| Brücke | 3 | 3 | 2 | 3 | 3 |
| Bogen | 1 | 1 | 2 | 1 | 1 |
| Kragarm | 3 | 2 | 3 | 2 | 3 |

**[Gerechnet]** D/S übersieht Halle 2 und 3, Turm 2 und 3, Haus 2 und 3, Brücke 3 und Bogen 1. Brücke 2 ist sein Fehlbruch. R-Basis erkennt auf diesen 27 Zuständen alle unzulässigen Fälle, bricht aber den kurzen Kragarm bei Eingriff 2 zu früh: Sein Druckmodell kann die gebundene Zug-/Momententragwirkung der Referenz nicht nutzen. R mit Biegung beseitigt diesen Fehlbruch im gemessenen Katalog. Dies erfüllt das ausdrücklich auf diese 14 Zustände bezogene Ziel.

### 6.2 Deduplizierte alte Zustände und neun Gegenfälle

**[Gerechnet]** Die folgenden Tabellen sind getrennte Ansichten. Die neun Gegenfälle überlappen mit den alten 37 Zuständen; nur die gemeinsame 43er-Tabelle zählt jeden alten Zustand insgesamt einmal. Ein leerer Zustand bleibt außerhalb von `Richtig`.

**[Gerechnet] 37 eindeutige alte Zustände**

| Regel | Richtig | davon Bruch | Fehlbruch | Übersehen | Nicht geprüft | Ref. ungeklärt | Leer |
|---|---|---|---|---|---|---|---|
| Heutige Zellregel | 33 | 13 | 1 | 2 | 0 | 0 | 1 |
| D mit S | 19 | 7 | 1 | 8 | 8 | 0 | 1 |
| R nur Basis | 35 | 15 | 1 | 0 | 0 | 0 | 1 |
| R alle Schnitte mit Biegung | 36 | 15 | 0 | 0 | 0 | 0 | 1 |

**[Gerechnet] Neun alte Gegenfälle, überlappende Teilmenge**

| Regel | Richtig | davon Bruch | Fehlbruch | Übersehen | Nicht geprüft | Ref. ungeklärt | Leer |
|---|---|---|---|---|---|---|---|
| Heutige Zellregel | 4 | 2 | 1 | 4 | 0 | 0 | 0 |
| D mit S | 7 | 4 | 0 | 2 | 0 | 0 | 0 |
| R nur Basis | 7 | 5 | 1 | 1 | 0 | 0 | 0 |
| R alle Schnitte mit Biegung | 9 | 6 | 0 | 0 | 0 | 0 | 0 |

**[Gerechnet] 43 alte Zustände insgesamt, ohne Doppelzählung**

| Regel | Richtig | davon Bruch | Fehlbruch | Übersehen | Nicht geprüft | Ref. ungeklärt | Leer |
|---|---|---|---|---|---|---|---|
| Heutige Zellregel | 35 | 14 | 1 | 6 | 0 | 0 | 1 |
| D mit S | 24 | 11 | 1 | 9 | 8 | 0 | 1 |
| R nur Basis | 40 | 19 | 1 | 1 | 0 | 0 | 1 |
| R alle Schnitte mit Biegung | 42 | 20 | 0 | 0 | 0 | 0 | 1 |

**[Gerechnet]** Die neun Gegenfälle einzeln, mit ihren ursprünglichen Aliasnamen, stehen hier. `B` heißt Bruchbefund, `K` heißt kein Befund, `NP` heißt nicht geprüft. Die Referenzspalte bedeutet zulässig oder unzulässig im unveränderten Zell-Kapazitätsmodell.

| Alter Gegenfall | Referenz | Kern | D/S | R Basis | R voll |
|---|---|---|---|---|---|
| arch_intact | zulässig | K | K | K | K |
| arch_one_foot | unzulässig | B | K | B | B |
| cantilever_without_props | zulässig | B | K | B | K |
| house_central_pillar | unzulässig | K | B | B | B |
| house_central_pillar_wide_footing | unzulässig | K | B | B | B |
| bridge_clear_250m | unzulässig | K | B | K | B |
| tower_diagonal_feet | unzulässig | K | B | B | B |
| tower_short_diagonal_feet | zulässig | K | K | K | K |
| cantilever_long_without_props | unzulässig | B | K | B | B |

**[Gerechnet]** Die 250-m-Brücke zeigt die Grenze der reinen Basisprüfung: Die Auflager können Gewicht und Gesamtschwerpunkt aufnehmen, während die Referenz und die X-Biegeprüfung das Feldversagen nachweisen. Beim Haus mit breitem Fundament und schlanker Stütze bleibt der innere Hals maßgeblich. Eine größere Grundfläche darf ihn nicht ersetzen. Der lange Kragarm wird durch die Biegeprüfung erkannt, obwohl D/S dort keinen beidseitigen Spannweitenstreifen hat.

### 6.3 Die 26 vorab festgelegten neuen Prüffälle

**[Gerechnet]** Diese Prüfmenge enthält 19 zulässige und sieben unzulässige Referenzzustände. Die Materialwerte wurden danach nicht geändert. Die drei nicht geprüften D/S- und Basisfälle sind die von oben gehaltenen Mauerwerksketten.

| Regel | Richtig | davon Bruch | Fehlbruch | Übersehen | Nicht geprüft | Ref. ungeklärt | Leer |
|---|---|---|---|---|---|---|---|
| Heutige Zellregel | 18 | 0 | 1 | 7 | 0 | 0 | 0 |
| D mit S | 19 | 3 | 3 | 1 | 3 | 0 | 0 |
| R nur Basis | 22 | 4 | 1 | 0 | 3 | 0 | 0 |
| R alle Schnitte mit Biegung | 26 | 7 | 0 | 0 | 0 | 0 | 0 |

**[Gerechnet]** Vollständige Fallliste der eingefrorenen neuen Prüfmenge. λ− und λ+ sind die ursprünglichen unteren und oberen Lastfaktorgrenzen. Für Zulässigkeit genügt λ−≥1 mit gültigem Zeugen, auch wenn ein äußerer Optimierer sein Zeitlimit erreicht. Keine Spalte `K` ist ein globaler Stabilitätsbeweis von R.

| Fallkennung | Referenz | λ− | λ+ | Kern | D/S | R Basis | R voll |
|---|---|---|---|---|---|---|---|
| plate_central_w05 | zulässig | 2,613764 | 2,613764 | K | K | K | K |
| plate_central_w09 | zulässig | 1,477345 | 1,477345 | K | K | K | K |
| plate_central_w13 | zulässig | 1,029665 | 1,029665 | K | K | K | K |
| plate_central_w17 | unzulässig | 0,790208 | 0,790208 | K | B | B | B |
| plate_central_w21 | unzulässig | 0,641112 | 0,641112 | K | B | B | B |
| plate_offset_half_cell | unzulässig | 0,894182 | 0,894182 | K | K | B | B |
| heavy_plate_16x6_t4 | zulässig | 1,386895 | 1,386895 | K | K | K | K |
| heavy_plate_16x6_t5 | zulässig | 1,114063 | 203,873598 | K | K | K | K |
| beam_gap06_t1 | zulässig | 11,020195 | 11,020195 | K | K | K | K |
| beam_gap06_t2 | zulässig | 7,550874 | 7,550874 | K | K | K | K |
| beam_gap12_t1 | zulässig | 4,480738 | 4,480738 | K | B | K | K |
| beam_gap12_t2 | zulässig | 3,416876 | 3,416876 | K | K | K | K |
| beam_gap20_t1 | zulässig | 1,989011 | 1,989011 | K | B | K | K |
| beam_gap20_t2 | zulässig | 1,502754 | 1,502754 | K | B | K | K |
| masonry_wall_door | zulässig | 6,706022 | 6,706022 | K | K | K | K |
| masonry_wall_window | zulässig | 5,028661 | 5,028661 | K | K | K | K |
| frame_two_storeys | zulässig | 2,384487 | 2,384487 | K | K | K | K |
| hanging_masonry_2cells | unzulässig | 0,407747 | 0,407747 | K | NP | NP | B |
| hanging_masonry_3cells | unzulässig | 0,203874 | 0,203874 | K | NP | NP | B |
| hanging_masonry_5cells | unzulässig | 0,101937 | 0,101937 | K | NP | NP | B |
| balcony_wall_attachment | zulässig | 1,499071 | 1,499071 | B | K | B | K |
| arch_wide_stepped | zulässig | 1,669711 | 1,669711 | K | K | K | K |
| tower_leaning_steps | zulässig | 3,148048 | 3,148048 | K | K | K | K |
| plate_fixed_support_w1 | unzulässig | 0,278516 | 0,278516 | K | B | B | B |
| plate_fixed_support_w3 | zulässig | 2,427067 | 2,427067 | K | K | K | K |
| plate_fixed_support_w5 | zulässig | 6,339353 | 6,339353 | K | K | K | K |

### 6.4 Die Pflichtfälle im Einzelnen

**[Gerechnet]** Bei der unveränderten **9×9×3-Platte** auf einer mittigen Stütze steigt die Stützenbreite von 1×1 über 3×3 auf 5×5 Zellen. Die Referenzlastfaktoren steigen ungefähr von **0,2785** über **2,4271** auf **6,3394**. R erkennt die erste Variante am horizontalen Kraftengpass und lässt die beiden größeren Stützen ohne Befund. Die zusätzliche Reihe mit wachsender Plattenbreite bleibt getrennt davon erhalten; sie ersetzt nicht die verlangte wachsende Stützdicke.

**[Gerechnet]** Die **halbe Zelle Ausmitte** liefert D-Auslastung **0,750465**, aber Referenzlastfaktor etwa **0,894182449**. R erkennt die Überlast im Y-Schnittgleichgewicht mit Originalfugen-Nachweis. Die ausgegebene Kandidatenfuge liegt zwischen `[5,0,2]` und `[5,1,2]`. Die reine Drucksumme genügt hier nicht; Kräfte und Momente konkurrieren um die begrenzte Fuge.

**[Gerechnet]** Eine von oben gehaltene Mauerwerkskette mit insgesamt zwei Zellen, einschließlich oberem Anker, benötigt für die freie Zelle **2.452,5 N**. Ihre Fuge hält nur **1.000 N Zug**. R meldet den unteren Teilkörper und genau diese Fuge. Die Referenzobergrenze ist **0,407747197**. Für drei beziehungsweise fünf Gesamtzellen sinkt sie auf **0,203873598** beziehungsweise **0,101936799**. D/S prüft diese Fälle nicht; sie werden nicht als richtige Nichtauslöser gezählt.

**[Annahme]** Für die schweren **16×6-Platten** waren in der Aufgabenbeschreibung Dicke und Druckauslastung genannt, aber keine vollständigen Auflagerkoordinaten. Die eingefrorenen Varianten verwenden zwei 2×2-Stützen bei x=1,2 und x=13,14, jeweils z=2,3. Zwei später separat markierte Varianten setzen die Stützen nach x=0,1 und x=14,15. Das ist eine offengelegte Rekonstruktion, keine Behauptung, den nicht vollständig beschriebenen ursprünglichen Fall identisch getroffen zu haben.

**[Gerechnet]** Diese vier symmetrischen Varianten haben D-Auslastungen **0,721035** beziehungsweise **0,897615**, sind aber in der unveränderten Referenz durch gültige Lastzeugen zulässig. Die unteren Grenzen der ursprünglichen inneren Varianten sind etwa **1,386895** und **1,114063**. Beim äußeren Dicke-5-Fall blieb der Primärmaximierer ungeklärt; der getrennte gültige Last-1-Zeuge hat einen größten normierten Kraft-/Momentenrest von etwa **8,05·10⁻¹⁴**. Aus diesen Geometrien lässt sich der behauptete Schwerplattenbruch nicht ableiten. Es wäre falsch, ihn allein wegen passender D-Auslastung zu behaupten.

**[Annahme]** Die verlangten **zwei ungleich belasteten Stützen** werden zusätzlich mit unveränderten Platten, Materialwerten und Stützenquerschnitten, aber Stützen bei **x=1,2 und x=8,9**, z=2,3, geprüft. Diese beiden Fälle wurden nach Sichtung anderer Ergebnisse gezielt ergänzt. Sie gehören nicht zur unangetasteten 26er-Prüfmenge. Ihre vollständigen Koordinaten wurden vor ihren eigenen Läufen in `data/asymmetric_targets.json` eingefroren.

**[Gerechnet]** Ergebnisse der gesonderten asymmetrischen Ergänzung:

| Fall | D-Auslastung | Referenz | Kern | D/S | R Basis | R voll | eigene R-Obergrenze |
|---|---|---|---|---|---|---|---|
| heavy_plate_asymmetric_t4 | 0,721035 | unzulässig | K | K | B | B | 0,913990288 |
| heavy_plate_asymmetric_t5 | 0,897615 | ungeklärt | K | K | B | B | 0,733048048 |

**[Gerechnet]** Dicke 4 ist mit Referenzgrenzen λ−≈0,913990288047 und λ+≈0,913990288067 unzulässig. D/S und die heutige Zellregel übersehen ihn; beide R-Varianten erkennen die begrenzten ungleichen Auflagerkräfte. R voll lokalisiert einen Y-Mechanismus an Lage 0. Bei Dicke 5 bleibt die **unabhängige Referenz ungeklärt**, auch nach einem frischen Einheitslastversuch und getrenntem IPM-Lauf. Dessen gültiger unterer Zeuge liegt nur bei λ−≈0,733048048281; das äußere LP erreicht sein Zeitlimit. R hat zwar eine eigene geprüfte Obergrenze von etwa 0,733048048281, aber diese wird nicht zum unabhängigen Referenzurteil umetikettiert. Dieser Zustand zählt in keiner Referenz-Erfolgsspalte als richtig. Rohdaten: `results/asymmetric_targets.json`.

**[Gerechnet]** Türwand, breite Fensteröffnung, zweigeschossiger Rahmen, Balkon, neuer Treppenbogen und schiefer Turm sind in der Prüftabelle einzeln enthalten und jeweils mit der Referenz gelöst. In den hier gewählten Größen sind sie zulässig. Das behauptet keine allgemeine Tragfähigkeit dieser Formklassen. Insbesondere ist der Balkon ein Fehlbruch der Druckbasis, während das gebundene Schnittmodell seinen Zug-/Momentenanschluss berücksichtigen kann.

## 7. Spannweite: k mal Dicke, feste Länge und Biegung

**[Annahme]** Diese getrennte Prüfserie verwendet **0,125 m** Zellen, einen Zellenstreifen in der Breite, zwei feste Fußanker, zwei Zellen hohe Endstützen und drei Balkendicken: 0,125, 0,25 und 0,5 m. Für `structural` werden 6,25, 6,5, 7,75 und 8 m lichte Spannweite geprüft; für `masonry` 2,5, 2,75, 3,25 und 3,5 m. Die 24 Geometrien wurden vor den Läufen in `data/span_catalog.json` gespeichert. Falllistenhash: `5f7cc564edcc3dbe09a434ea607499ddbeb9a0b9569e26b6932d9f1214b38533`.

**[Gerechnet]** Die Vergleichsregel `k×Dicke` behält k=8 beziehungsweise k=6. Die feste Spannweite wird ausschließlich aus zulässigen unabhängigen Zuständen der sechs alten Bauwerke gewonnen: kleinste feste Obergrenze, die deren anwendbare zulässige Spannweitenstreifen erhält. Es ergeben sich **6,5 m für structural und 2,5 m für masonry**, mit elf dokumentierten Trainingszeilen. Quelle: `data/fixed_span_training.json` und `results/span_study.json`. Kein Ergebnis dieser 24 neuen Balken wird dazu benutzt.

**[Gerechnet]** Vergleich mit allen frisch gelösten 24 Referenzen. Neun Zustände sind zulässig, 15 unzulässig; kein Referenzlauf bleibt ungeklärt.

| Verfahren | Richtig | richtige Brüche | Fehlbruch | Übersehen | Nicht geprüft |
|---|---|---|---|---|---|
| k × Dicke | 15 | 14 | 8 | 1 | 0 |
| Feste Spannweite aus alten Bauwerken | 22 | 14 | 1 | 1 | 0 |
| R-Schnittbiegung | 13 | 4 | 0 | 11 | 0 |

**[Gerechnet]** Die vollständige Balkentabelle zeigt zugleich die Dickeabhängigkeit. `K` bedeutet kein Auslöser, `B` bedeutet Auslöser.

| Stoff | Länge m | Dicke m | Referenz | λ− | λ+ | k×Dicke | Feste Länge | R |
|---|---|---|---|---|---|---|---|---|
| structural | 6,25 | 0,125 | zulässig | 1,529291 | 1,529291 | B | K | K |
| structural | 6,5 | 0,125 | zulässig | 1,420722 | 1,420722 | B | K | K |
| structural | 7,75 | 0,125 | zulässig | 1,01905 | 1,01905 | B | B | K |
| structural | 8 | 0,125 | unzulässig | 0,959405 | 0,959405 | B | B | B |
| structural | 6,25 | 0,25 | zulässig | 1,155637 | 1,155637 | B | K | K |
| structural | 6,5 | 0,25 | zulässig | 1,07349 | 1,07349 | B | K | K |
| structural | 7,75 | 0,25 | unzulässig | 0,769576 | 0,769576 | B | B | K |
| structural | 8 | 0,25 | unzulässig | 0,724455 | 0,724455 | B | B | B |
| structural | 6,25 | 0,5 | zulässig | 1,009784 | 1,009784 | B | K | K |
| structural | 6,5 | 0,5 | unzulässig | 0,938838 | 0,938838 | B | K | K |
| structural | 7,75 | 0,5 | unzulässig | 0,67553 | 0,67553 | B | B | K |
| structural | 8 | 0,5 | unzulässig | 0,636313 | 0,636313 | B | B | K |
| masonry | 2,5 | 0,125 | zulässig | 1,162532 | 1,162532 | B | K | K |
| masonry | 2,75 | 0,125 | unzulässig | 0,970559 | 0,970559 | B | B | K |
| masonry | 3,25 | 0,125 | unzulässig | 0,705914 | 0,705914 | B | B | B |
| masonry | 3,5 | 0,125 | unzulässig | 0,612471 | 0,612471 | B | B | B |
| masonry | 2,5 | 0,25 | zulässig | 1,185631 | 1,185631 | B | K | K |
| masonry | 2,75 | 0,25 | unzulässig | 0,993229 | 0,993229 | B | B | K |
| masonry | 3,25 | 0,25 | unzulässig | 0,726234 | 0,726234 | B | B | K |
| masonry | 3,5 | 0,25 | unzulässig | 0,63142 | 0,63142 | B | B | K |
| masonry | 2,5 | 0,5 | zulässig | 1,138892 | 1,138892 | K | K | K |
| masonry | 2,75 | 0,5 | unzulässig | 0,958822 | 0,958822 | K | B | K |
| masonry | 3,25 | 0,5 | unzulässig | 0,706551 | 0,706551 | B | B | K |
| masonry | 3,5 | 0,5 | unzulässig | 0,616217 | 0,616217 | B | B | K |

**[Gerechnet]** R übersieht im tragenden Stoff den Balken 7,75 m × 0,25 m sowie 6,5, 7,75 und 8 m × 0,5 m. Im Mauerwerk übersieht R 2,75 m × 0,125 m und alle drei unzulässigen Spannweiten 2,75, 3,25 und 3,5 m bei jeweils 0,25 und 0,5 m Dicke. Alle diese Prüfungen sind abgeschlossen. Das sind **elf echte übersehene Referenzzustände**, keine verdeckten Zeitlimits.

**[Gerechnet: Ursache aus den Gleichungen]** Die X-Scheibe macht den ganzen verbundenen Querschnitt starr. Bei mehrlagigen Balken entfallen dadurch begrenzte Fugen innerhalb des Querschnitts. Axialkräfte können zwischen den Lagen ohne die ursprüngliche begrenzte Schubübertragung umgelagert werden. Die Y-Scheibe macht dagegen ganze horizontale Lagen starr und entfernt deren innere Beschränkungen entlang der Spannweite. Jede Achse kann einen anderen Lastweg benutzen. Zudem fixiert ein Endanker seine ganze zusammengefasste Endscheibe. Beim einlagigen Mauerwerksbalken bleibt gerade diese Auflagerlockerung relevant. Die Z-Scheibe ist bei diesen Streifen insgesamt an Anker angeschlossen und ergänzt keinen freien Gleichgewichtstest.

**[Gerechnet]** Ein Beispiel: Mauerwerk bei 3,5 m Länge und 0,5 m Dicke hat Referenzobergrenze **0,616217**, während die X-Scheibennäherung einen numerischen Faktor **2,700663** erlaubt. Beim tragenden Stoff mit 6,5 m und 0,5 m sind es **0,938838** gegenüber **1,598312**. Eine Materialnachstellung auf diese Fälle würde die Ursache verdecken.

**[Annahme: Entscheidung]** Die feste Spannweite passt in dieser begrenzten neuen Serie besser zur gelieferten Referenz als die jetzige Scheibenbiegung. Sie ist trotzdem kein allgemeines Lastmodell: Sie sieht keine ungleichen Auflagerkräfte, keine lokale Querschnittsschwächung und keinen Hängerzug. Bei Mauerwerk liegt die geprüfte Grenze für alle drei Dicken zwischen 2,5 und 2,75 m. Beim tragenden Stoff sinkt die größte geprüfte zulässige Spannweite mit wachsender Dicke von 7,75 über 6,5 auf 6,25 m. Eine allgemeine Dickenunabhängigkeit ist damit nicht belegt. Dieses Verhalten gehört zum künstlichen diskreten Fugenmodell der Referenz. Eine Übertragung auf reale Balken oder eine allgemeine Auflösungsinvarianz wird nicht behauptet.

## 8. Drei Stadtfolgen

**[Gerechnet]** Jeder der 49 Zustände wurde aus der ursprünglichen NPZ-Datei abzüglich seiner kumulierten ursprünglichen Abrisszellen neu aufgebaut. Dynamisch bereits veränderte Geometrien aus dem Einsturzversuch werden hier nicht verwendet. Ausgangsgrößen: Wohnhaus B **79.616**, Werkhalle A **77.984**, Wohnblock A **274.992** belegte Zellen.

**[Gerechnet]** Erste Eingriffe mit Befund. Die Bauteilreferenz wurde einschließlich gesonderter Nachweise neu gelöst. Die historischen Werte der Gruppenregel stehen nur zur Zuordnung daneben.

| Gebäude | Bauteilreferenz | Kernnachbau | D/S | R Basis | R voll | historische Gruppenregel |
|---|---|---|---|---|---|---|
| Wohnhaus B | 9 | 11 | 11 | 11 | 9 | 1 |
| Werkhalle A | 11 | 17 | 0 | 17 | 14 | 14 |
| Wohnblock A | 12 | 18 | 0 | 18 | 16 | 9 |

**[Annahme]** Für die Stadt-D/S-Spalte wird die ursprüngliche Geometrieprüfung als Array-Port ausgeführt. D verwendet dieselben ursprünglichen Stadt-Druckfestigkeiten wie R. Für S werden die bereits vorgeschlagenen k-Werte Beton 10, Stahl 20, Ziegel 6 und Holz 12 benutzt; bei gemischten Streifen die kleinste vorhandene Grenze. Für Glas, Asphalt und Erde fehlt ein S-Profil. Fehlende anwendbare Profile führen ohne anderweitigen Bruchnachweis zu `Nicht geprüft`. Dieser ausdrücklich erweiterte Stadtlauf ist nicht mit der unveränderten Zweistoff-D/S-Ausführung der alten Fälle gleichzusetzen. Der Port wurde an den 70 nichtleeren homogenen Fällen des 71er-Katalogs auf D-, S- und Zusammenhangsentscheidungen sowie Spannweitenmaße gegen die ursprüngliche Funktion geprüft. Seine relative skalare Schwelle ist 10⁻⁸ statt 10⁻¹⁰ bei Original-D; kein gemessener Stadt-Druckfall liegt nahe der Grenze eins. Bei Beton werden ausdrücklich die Stadtwerte von 25 MPa verwendet, nicht die früher vorgeschlagenen effektiven 1,2 MPa. Eine bytegleiche Stadt-D/S-Ausführung wird nicht behauptet.

**[Gerechnet]** Die folgende Tabelle zählt **Modellabweichungen gegenüber der ursprünglichen Gruppenreferenz**. Die Spaltennamen entsprechen der verlangten Wertung; sie sind keine bestätigte Fehlerquote gegen eine vollständige Stadt-Zellreferenz. Quellen: `results/evaluation_city.csv`, `reference_city.json`, `rules_city.json`, `ds_city.json`.

| Regel | Richtig | davon Bruch | Fehlbruch | Übersehen | Nicht geprüft | Ref. ungeklärt | Leer |
|---|---|---|---|---|---|---|---|
| Heutige Zellregel | 35 | 3 | 0 | 14 | 0 | 0 | 0 |
| D mit S | 15 | 10 | 23 | 7 | 4 | 0 | 0 |
| R nur Basis | 35 | 3 | 0 | 14 | 0 | 0 | 0 |
| R alle Schnitte mit Biegung | 42 | 10 | 0 | 7 | 0 | 0 | 0 |

**[Gerechnet]** Die primäre Basis-LP-Verifikation blieb beim Wohnblock in den Schritten 0 bis 17 ungeklärt. Der numerische Anfangsfaktor war etwa 261,34, aber daraus wurde zunächst kein gültiger rationaler Kraftvektor erzeugt. Die gesonderte affine Nachprüfung liefert für diese Fälle unabhängige exakte positive Basiszeugen, sofern in der Zusatzdatei bestätigt. Die Primärdatei bleibt unverändert. Die Tabellen nennen die zusätzliche Klärung ausdrücklich; ein nur numerischer großer Faktor hätte nicht gezählt werden dürfen.

**[Gerechnet]** Die zusätzliche Basisprüfung klärt **18 von 18** ursprünglich offenen Wohnblockeingängen mit exakten positiven Kraftzeugen. Vor dieser Zusatzprüfung lautete die Stadt-Basiswertung: 23 richtig, 0 Fehlbrüche, 8 übersehen, 18 nicht geprüft. Nach Einbezug der gesonderten Zeugen gilt die oben ausgewiesene Wertung. Es wurde ausschließlich die Beweisfindung für dieselbe Basisaufgabe ergänzt, keine Tragkraft geändert.

**[Gerechnet]** R mit allen Schnittfamilien findet Wohnhaus B ab Schritt 9. Es übersieht gegenüber der Gruppenreferenz Werkhalle A **11, 12, 13** und Wohnblock A **12, 13, 14, 15**. Kein zulässiger Gruppenreferenzzustand erhält einen R-Bruchbefund. Im Wohnblock-Schritt 17 bleibt die Z-Prüfung am Fünf-Sekunden-Limit ungeklärt, aber die Y-Prüfung besitzt bereits einen gültigen Überlastnachweis. Dieser Zustand zählt als richtiger positiver Befund, nicht als vollständig gelöste Gesamtprüfung.

**[Gerechnet]** Im intakten Wohnblock sind sämtliche **112 X-Scheiben** und **80 Z-Scheiben** innerhalb ihrer jeweiligen Ebene mit Ankern verbunden. Diese beiden Familien haben deshalb keine freien Scheibenkörper. Das erklärt eine konkrete Blindstelle: Eine große verbundene Wand-Fundament-Scheibe darf als starrer Ankerkörper beliebige innere Lasten übertragen. Die Y-Prüfung bleibt wirksam, ihre Kontaktbündelung erweitert aber ebenfalls die zulässige Menge. Die verspäteten Befunde passen zu diesen gelockerten Bedingungen; wegen des anderen Gruppenorakels kann ihr Anteil nicht allein aus den Stadtzahlen isoliert werden.

## 9. Wohnblock A: ausgeführte Voxelbewegung und Ereignisse

### 9.1 Aufbau und ausdrücklich gewählte Physik

**[Gerechnet]** Der Lauf beginnt mit allen **274.992** tatsächlich belegten Originalzellen. Es gibt keine vorab getrennten Geschosse. Zusammenhang entsteht ausschließlich aus den sechs Zellnachbarn und den noch geschlossenen Fugen. Die Bewegung läuft auf der CPU in Python mit festem **Δt=1/60 s**. Es wurde kein Rapier-, Worker-, Browser- oder GPU-Lauf ausgeführt. Der Renderer verwendet die gespeicherten echten Voxelzustände.

**[Annahme]** Freie zusammenhängende Stücke sind starre Körper. Es ist ausschließlich senkrechte Translation zugelassen. Durchgehende Kollisionssuche entlang der Bewegung verhindert ein Überspringen dünner Schichten. Getrennte Körper werden nicht allein durch Berührung verklebt. Ein Kontakt ohne freien Abstand liefert keinen erfundenen Fallweg. Rotation, seitliches Ausweichen, Kornbewegung und Volumenverdichtung werden nicht berechnet. Ein Aufprall auf einen bereits bewegten Gegenkörper wird als ungelöst ausgewiesen; ein allgemeiner Impulsstoß zwischen bewegten Körpern ist nicht implementiert.

**[Annahme]** Die Stadtmaterialien besitzen keine direkte Zuordnung zu den `fractureEnergyJKg`-Profilen des Kerns. Deshalb wurde vor dem Lauf die folgende ausdrückliche Zuordnung für den Aufprallversuch gewählt. Die Originaldichten der Stadt bleiben erhalten; nur die Energieschwelle stammt aus `materials.json`. Das ist keine Kalibrierung echter Baustoffe.

| Stadtmaterial | Engineprofil für Energieschwelle | J/kg |
|---|---|---:|
| Beton | `stone` | 12 |
| Stahl | `denseStone` | 16 |
| Glas | `lightFill` | 7 |
| Ziegel | `hallMasonry` | 8 |
| Holz | `lightStone` | 8 |
| Asphalt | `hallFloor` | 8 |
| Erde | `lightFill` | 7 |

**[Annahme]** Bei einem Aufprall wird die kinetische Energie jedes auftreffenden oberen Körpers getrennt und nach Masse auf die unmittelbar berührten Zellen beider Seiten verteilt. Überschreitet ihr Energieanteil je Kilogramm den zugeordneten Wert, werden nur die vorhandenen Fugen dieser betroffenen Zellen geöffnet. Die Masse und das volle Zellvolumen bleiben erhalten. Für jede erstmals brechende Zelle wird Masse mal Energieschwelle einmal als Brucharbeit abgezogen; der verbleibende Anteil wird ausdrücklich als Dämpfung gebucht. Unabhängige Aufpralle teilen ihre Energie nicht miteinander. Eine Fugenöffnung durch statische Überlast ist eine Topologieentscheidung; gespeicherte elastische Energie ist in diesem Modell nicht vorhanden. Die Energieschwelle wird bei **Aufprall**, nicht als erfundene kostenlose Zerkleinerungsenergie im statischen Schritt benutzt.

### 9.2 Ursprüngliche Fußfolge und Zusatzversuch

**[Annahme]** Für die direkte Vergleichbarkeit mit der gelieferten Stadtfolge werden die acht ursprünglichen Erdgeschossstützen zunächst an den jeweils zwei Zellen hohen Fußquerschnitten durchtrennt. Die Auswahl verwendet die originalen Abrissgruppen, die anschließende Statik und Trennung nicht. Das sind Fußdurchtrennungen, nicht das vollständige Wegnehmen der gesamten Stützenlänge. Der unten gesondert beschriebene Zusatzlauf entfernt auch vollständige Stützen.

**[Gerechnet]** Nach den acht Fußdurchtrennungen sind **224 Zellen und genau 1.050 kg** entfernt. Aktiv bleiben **274.768 Zellen mit 1.270.095,3125 kg**, weiterhin in einer Komponente. R meldet in den Zuständen 0 bis 8 keinen Befund. R-Öffnungen, Fallwege und Aufpralle sind jeweils null. Quelle: `results/collapse_events.json`, `collapse_manifest.json`, Snapshot `collapse_05.npz`.

**[Annahme]** Weil die ursprünglichen acht Eingriffe keinen R-Bruch erzeugen, wird für die Untersuchung der Kopplung ein ausdrücklich **getrennter Zusatzversuch** mit weiteren ursprünglichen Auflageraktionen ausgeführt. Die bisherigen Ergebnisse werden dadurch nicht zum Erfolg umgedeutet. Der Zusatzversuch stoppt nach seinem ersten R-Befund und der anschließenden Bewegungsprüfung.

**[Gerechnet]** Kompakte Ereignisliste. Die vollständige Liste enthält alle Prüfungen, Stufenabschlüsse und Bilanzwerte in JSON und CSV. Die angegebenen Zeiten sind Simulationszeitpunkte; es wird kein menschlicher Abriss in Bruchteilen einer Sekunde behauptet.

| Eingriff | Ereignis | entfernte Zellen | Abriss kg | Befund |
|---|---|---|---|---|
| 0 | Anfang | 0 | 0 | kein Befund |
| 1 | F00 · Stütze 01 | 32 | 150 | kein Befund |
| 2 | F00 · Stütze 04 | 32 | 150 | kein Befund |
| 3 | F00 · Stütze 07 | 32 | 150 | kein Befund |
| 4 | F00 · Stütze 08 | 32 | 150 | kein Befund |
| 5 | F00 · Stütze 02 | 16 | 75 | kein Befund |
| 6 | F00 · Stütze 05 | 16 | 75 | kein Befund |
| 7 | F00 · Stütze 03 | 32 | 150 | kein Befund |
| 8 | F00 · Stütze 06 | 32 | 150 | kein Befund |
| 9 | F00 · Außenwand Süd (Zusatz) | 416 | 1.950 | kein Befund |
| 10 | F00 · Außenwand West (Zusatz) | 304 | 1.425 | kein Befund |
| 11 | F00 · Außenwand Ost (Zusatz) | 304 | 1.425 | kein Befund |
| 12 | F00 · Innenwand Arbeits-/Wohnraum (Zusatz) | 312 | 1.462,5 | kein Befund |
| 13 | F00 · Treppenlauf A (Zusatz) | 48 | 225 | kein Befund |
| 14 | F00 · Treppenkern West (Zusatz) | 128 | 600 | kein Befund |
| 15 | F00 · Treppenkern Ost (Zusatz) | 128 | 600 | kein Befund |
| 16 | F00 · Innenwand Nebenraum (Zusatz) | 112 | 525 | Y-Überlast bei 16 |
| 16, Fugenöffnung | 268 gemeldete Fugen; Komponenten 1 → 2 | 0 | 0 | Y-Nachweis; Z ungeklärt |
| 17. Tick | Nullspaltkontakt; Ruhe ohne Tragfähigkeitsnachweis | 0 | 0 | 0 m Fall; 0 Aufpralle |

**[Gerechnet]** Bei Eingriff 16 liefert das Y-System eine nachgeprüfte Lastfaktorobergrenze von etwa **0,061050264**. Die im dynamischen Lauf zeitbegrenzte Z-Prüfung bleibt offen. Der positive Y-Nachweis genügt für die Auslösung; die Gesamtprüfung ist dort nicht vollständig. Die Heuristik wählt **Y-Lage 3**, also die Fläche zwischen den Zellen y=3 und y=4 bei **0,5 m Höhe**. Genau **268** vorhandene Fugen werden geöffnet. Ihre vollständigen Koordinaten stehen in der Ereignisdatei.

**[Gerechnet]** Es entstehen **zwei Komponenten**, davon eine ohne Anker. Die freigesetzte obere Komponente berührt die unteren Zellen bereits bei null Abstand. Der nächste Bewegungsschritt hält sie deshalb ohne Fallweg. Es gibt **keinen Aufprall**, keine Aufprall-Brucharbeit und keine Dämpfungsarbeit. Der Endstatus lautet `kinematic_rest_contact_statics_unresolved`: Kinematisches Aufliegen ohne vorangegangene Fallbewegung; Tragfähigkeit des neuen Kontakts ungeklärt. Das ist kein Nachweis, dass das überlastete Gebäude nun physikalisch steht.

### 9.3 Vollständige Stützenentfernung

**[Gerechnet]** Zusätzlich wurden alle Originalzellen der acht vollständigen Erdgeschossstützen in derselben Reihenfolge entfernt. Dieser gesonderte Lauf verwendet ausdrücklich den auf Gleichheit geprüften nativen Höhendurchlauf, dieselbe R-Regel und dieselbe Bewegungsphysik. Es wurden **2.016 Zellen mit genau 9.450 kg** entfernt. Aktiv bleiben **272.976 Zellen mit 1.261.695,3125 kg**. Alle neun R-Prüfungen einschließlich Anfang sind vollständig und ohne Befund. Es bleibt eine Komponente, ohne Fugenöffnung, Fall oder Aufprall. Massen- und ausgewiesener Energierest sind null. Damit wurde auch die wörtliche vollständige Stützenentfernung ausgeführt. Sie erzeugt ebenfalls keinen Geschosseinsturz. Quellen: `results/collapse_full_columns.json`, `collapse_full_columns_verification.json` und der separate Ereignisordner `collapse_full_columns_run/`.

### 9.4 Masse und Energie

**[Gerechnet]** Die Zellmasse wird als ganzzahliger Dichtesummen-Zähler mit Nenner **512** geführt, weil `0,125³=1/512 m³`. Für den tatsächlich abgeschlossenen ursprünglichen Fuß- und Zusatzlauf gilt exakt:

\[
650826400/512
=646084000/512+4742400/512\;\mathrm{kg}.
\]

**[Gerechnet]** Das sind anfänglich **1.271.145,3125 kg**, zuletzt aktiv **1.261.882,8125 kg** und entfernt **9.262,5 kg**. Der Massenrest ist exakt null. Keine Masse verschwindet durch Fugenbruch. Die mechanische Energiebilanz führt potenzielle Energie, kinetische Energie, Brucharbeit, Dämpfung und mit Abriss exportierte Energie getrennt. Hier sinkt die potenzielle Energie von **95.251.373,34960938 J** auf **95.217.528,84960938 J**; der Abriss exportiert **33.844,5 J**. Die übrigen Terme und der berichtete `float64`-Bilanzrest sind null. Daraus folgt keine allgemeine exakte Gleitkomma-Energiebilanz bei bewegten großen Gebäuden.

**[Gerechnet]** Kleine ausgeführte Physiktests prüfen tatsächlichen Fall, Aufprall, lokale Fugenöffnung, unabhängige Kontakte, Durchgangsverhinderung, gemeinsame freie Bewegung und Masse. Der große Wohnblocklauf aktiviert die Aufprallzerstörung gerade nicht. Der besondere Grenzfall eines ersten Falls bei Eingriff 8 wurde durch eine unabhängige Codeprüfung gefunden und mit einer roten, dann grünen Drei-Zellen-Regression behoben. Der bereits ausgeführte große Lauf mit erstem Befund bei Eingriff 16 ist davon nicht betroffen. Seine ursprüngliche Quelle bleibt in `evidence/executed_sources/collapse.py` archiviert. Eine zweite Grenzkorrektur setzt das vom Auftrag verlangte strikte Überschreiten der Energieschwelle um: unterhalb und genau auf der Schwelle kein Bruch, unmittelbar darüber Bruch. Auch dies ist mit einer roten, dann grünen tatsächlichen Kontaktprüfung belegt. Die beiden großen Läufe ohne Aufprall sind davon nicht betroffen; ihre jeweiligen ausgeführten Quellen bleiben gesichert.

### 9.5 Bilder aus den gespeicherten Zellen

**[Gerechnet]** Die folgenden Bilder sind CPU-Darstellungen gespeicherter NPZ-Zustände. Die Fußabrissfolge, der zusätzliche Eingriff und die tatsächlich geöffneten Fugen sind bezeichnet. Wiederholt unveränderte Höhen sind ein Ergebnis des Laufs. Es wurden keine fallenden Geschosse hinzugemalt. Die Rohzustände, Bilddateien und Renderanweisung sind im Archiv enthalten.

**[Gerechnet] Bild 1: Ausgangszustand: unveränderte Originalzellen.**

![Bild 1: Ausgangszustand: unveränderte Originalzellen](hestia_r/images/collapse_01.png)

**[Gerechnet] Bild 2: Eingriff 1: erster Tick nach Fugenprüfung.**

![Bild 2: Eingriff 1: erster Tick nach Fugenprüfung](hestia_r/images/collapse_02.png)

**[Gerechnet] Bild 3: Eingriff 3: erster Tick nach Fugenprüfung.**

![Bild 3: Eingriff 3: erster Tick nach Fugenprüfung](hestia_r/images/collapse_03.png)

**[Gerechnet] Bild 4: Eingriff 6: erster Tick nach Fugenprüfung.**

![Bild 4: Eingriff 6: erster Tick nach Fugenprüfung](hestia_r/images/collapse_04.png)

**[Gerechnet] Bild 5: EG8 abgeschlossen: acht originale Stützenfüße entfernt.**

![Bild 5: EG8 abgeschlossen: acht originale Stützenfüße entfernt](hestia_r/images/collapse_05.png)

**[Gerechnet] Bild 6: Eingriff 9: erster Tick nach Fugenprüfung.**

![Bild 6: Eingriff 9: erster Tick nach Fugenprüfung](hestia_r/images/collapse_06.png)

**[Gerechnet] Bild 7: Eingriff 11: erster Tick nach Fugenprüfung.**

![Bild 7: Eingriff 11: erster Tick nach Fugenprüfung](hestia_r/images/collapse_07.png)

**[Gerechnet] Bild 8: Eingriff 16: R öffnet 268 konkrete Zellfugen.**

![Bild 8: Eingriff 16: R öffnet 268 konkrete Zellfugen](hestia_r/images/collapse_08.png)

**[Gerechnet] Bild 9: Endzustand nach Eingriff 16: kinematische Ruhe.**

![Bild 9: Endzustand nach Eingriff 16: kinematische Ruhe](hestia_r/images/collapse_09.png)

## 10. Aufwand, örtliche Nachführung und 60 feste Schritte

### 10.1 Was tatsächlich gezählt wurde

**[Annahme]** Ein zusätzlicher Kostenkörper erweitert den originalen Wohnblock um **25.008** Betonfundamentzellen auf genau **300.000 Zellen**. Er dient nur der Kostenmessung und ist kein weiterer bestandener Gebäudefall. Es werden benannte Datenbesuche und Aktualisierungen gezählt. Ein Union-Find-Schritt, ein Fugenbesuch und ein rationales Produkt sind verschiedene Einheiten. Interne primitive HiGHS-Operationen und CPU-Instruktionen werden nicht behauptet.

**[Gerechnet]** Der 300.000-Zellen-Körper besitzt **795.947** innere Fugen. Ein vollständiger R-Aufbau zählt **900.000** Nachbarprüfungen. Beide Höhendurchläufe zusammen zählen **600.000** Aktivierungen, **1.591.894** Vereinigungsaufrufe, **4.741.080** Elternzeigerschritte, **1.591.894** verarbeitete Fugenbeiträge und **256** gespeicherte Schnittprüfungen. Die Buckets enthalten **1.352.643** Sortier-/Scanelemente; die Achsenmasken besuchen **1.591.894** Fugeinträge. Zusammenhang, Scheibenaufbau, Zertifikatkontrolle und LP kommen hinzu. Quelle: `results/cost_probe.json`.

**[Gerechnet]** Die Y-Scheibenprüfung dieses Kostenkörpers hat **177** Komponenten, davon 176 frei. Nach der ausdrücklich optimistischen Bündelung bleiben **233** Kontaktgruppen, **9.835** LP-Variablen, **1.056** Gleichungen und **90.140** Nichtnullwerte. Die X-Prüfung hat **20.593** Variablen, **69** Gleichungen und **87.994** Nichtnullwerte; Z besitzt hier keine freie Scheibenkomponente. Die gelösten LPs benötigten in diesem Lauf **1.211** beziehungsweise **2.606** Iterationen. Aus einer Iterationszahl folgt keine feste Zahl einfacher Maschinenoperationen.

**[Gerechnet]** Auf der geteilten Ausführungsmaschine dauerte die vollständige Prüfung des Kostenkörpers etwa **5,09 s**, nach Entfernen der ersten Stütze etwa **5,02 s**, mit ausdrücklich aktiviertem C++-Höhendurchlauf und weiterhin Python/SciPy für den Rest. Das ist ein Diagnosewert, kein Rust-/WASM-Benchmark und keine 60-Hz-Freigabe. Der isolierte Höhendurchlauf am originalen Wohnblock war in Python etwa **39,45 s** und im optionalen C++-Backend etwa **0,401 s** lang. Alle 250 Datensätze und alle gezählten Arbeitseinheiten dieses Vergleichs waren exakt gleich; außerdem wurden alle 71 kleinen Eingänge verglichen. Quelle: `evidence/native_city_parity.json` und Tests.

**[Belegt]** Die gelieferte D/S-Ausführung baut nach jeder Änderung alles neu auf. Ihre genannte Größe von ungefähr 10,7 Fugenbesuchen pro Zelle beschreibt deren Zählvertrag. Die hier zusätzlich gezählten Matrix-, Sortier-, Zusammenhangs- und rationalen Arbeiten dürfen nicht mit dieser einzelnen Zählart zu einem scheinbaren Beschleunigungsfaktor verrechnet werden. Der neue Vergleich vollständiger gegen örtlichen Geometrieaufbau benutzt dagegen auf beiden Seiten genau denselben Zähler.

### 10.2 Ausgeführte örtliche Nachführung

**[Gerechnet]** `incremental.py` hält für jede Achsenlage ihre zweidimensionalen Komponenten, Massen- und Momentensummen sowie die benachbarten Schnittstellen. Nach einer Zellentfernung werden nur betroffene Ebenen neu verbunden und nur ihre angrenzenden Schnittstellen neu aufgebaut. Nach einer Fugenöffnung werden die beiden anderen Ebenenrichtungen und die betroffene querende Schnittstelle markiert. Unberührte Ebenen bleiben erhalten. Der jeweils resultierende vollständige Cache wurde gegen einen unabhängigen Neuaufbau verglichen; die Signaturen sind gleich.

**[Gerechnet]** Beim Entfernen der ersten ursprünglichen Stütze, **32 Zellen**, ergeben sich folgende Zahlen. Sortiervergleiche und der LP-Löser stehen außerhalb dieses Summenzählers.

| Körper | Zellen | vollständige Geometrieeinheiten | örtliche Einheiten | Ersparnis | gleiche Endsignatur |
|---|---|---|---|---|---|
| Wohnblock A | 274.992 | 17.858.126 | 601.444 | 96,63 % | ja |
| Kostenkörper | 300.000 | 19.576.636 | 651.647 | 96,67 % | ja |

**[Gerechnet]** Auf dem 300.000-Zellen-Körper werden **zehn von 319 Ebenen** und **dreizehn angrenzende Schnittstellen** neu aufgebaut. Für denselben Zustand nach dem Eingriff benötigt der unabhängige Vollaufbau **19.574.252**, die örtliche Reparatur **651.647** Einheiten, also **96,67 %** weniger. Der Vollaufbau des Anfangszustands benötigt 19.576.636 Einheiten. Der separate Sortieraufwandsschätzer sinkt für Anfangsaufbau gegenüber örtlicher Reparatur von **20.268.067** auf **713.861**. Er ist die Summe `m × ceil(log₂(max(2,m)))` über Sortierlisten. Tatsächliche Sortiervergleiche wurden nicht instrumentiert; trotz des historischen Rohfeldnamens `sort_comparison_upper_bound` ist keine obere Grenze für das verwendete Python-Sortierverfahren bewiesen. Dies ist eine tatsächlich implementierte örtliche Geometrienachführung. Die heutige R-Prüfpipeline verwendet diesen Cache noch nicht durchgehend für ihre LP-Matrizen; die globalen LPs werden in den Messläufen neu aufgebaut und gelöst.

**[Gerechnet: Folgerung]** Die Forderung, nach einer Stützenentfernung stets nur wenige lokale Lasten neu zu rechnen, kann allgemein nicht zugesichert werden. Die entfernte Stütze kann Lasten bis zum anderen Ende eines verbundenen Gebäudes verlagern. Im ungünstigsten Fall ist das ganze zusammenhängende Gleichgewichtssystem betroffen. Lokal sind zunächst die Geometrieänderung und ihre Schnittkomponenten; die notwendige Reichweite der Lastnachführung ergibt sich aus deren Verbindungen.

### 10.3 Vorschlag zur Ausführung in Portionen

**[Annahme: noch nicht integrierter Ausführungsplan]** Jede Topologieänderung erhält eine Versionsnummer. Ein Auftrag enthält unveränderliche Eingabedaten dieser Version, seine betroffenen Komponenten und einen fortsetzbaren Bearbeitungszeiger. Beim Anwenden eines Ergebnisses werden Version und Zell-/Fugenidentität erneut geprüft. Ein Ergebnis einer inzwischen veränderten Topologie darf keine falschen Fugen öffnen. Der Worker arbeitet die Warteschlange fair in Portionen ab; Starrkörperbewegung bleibt beim festen Schritt von 1/60 s.

**[Annahme: noch nicht integrierter Ausführungsplan]** Der Ablauf besteht aus fünf fortsetzbaren Aufgaben: örtliche Ebenen reparieren; betroffene reduzierte Zusammenhangskomponente bestimmen; vorhandene Kraftzeugen auf die Änderung prüfen; einen lokalen Gleichgewichts-Reparaturversuch mit festgehaltenen Randkräften rechnen; bei fehlendem Nachweis den Bereich erweitern, erforderlichenfalls bis zur ganzen verbundenen Komponente. Ein misslungener lokaler Reparaturversuch allein ist kein Bruchnachweis. Ein gültiger globaler Zeuge oder ein verifizierter Überlastnachweis kann dagegen übernommen werden.

**[Gerechnet: Budgetbeispiel]** Bei willkürlich gewählten **6.000 gezählten Geometrieeinheiten je Schritt** benötigt der vollständige Cache des 300.000-Zellen-Körpers rechnerisch **3.263 Portionen**, die örtliche Reparatur **109 Portionen**. Bei 60 Schritten pro Sekunde sind das etwa **54,38 s** beziehungsweise **1,82 s** Wartezeit, jeweils ohne Sortierung und LP. Diese Zahlen sind eine Umrechnung des Zählers, keine gemessene Laufzeit bei einem bestimmten Millisekundenbudget. Ein brauchbares Echtzeitbudget muss auf Zielhardware anhand der tatsächlich verwendeten Operationen gewählt werden.

**[Annahme: noch offen]** HiGHS in dieser Python-Ausführung lässt sich nicht an jeder gewünschten Fuge deterministisch anhalten und im nächsten Engine-Schritt exakt fortsetzen. Dafür wären ein geeigneter inkrementeller Löser, gespeicherte Basiszustände und begrenzte Zertifikatsprüfungen nötig. Bis dahin bleibt ein überlastetes beziehungsweise noch ungeprüftes Stück ausdrücklich `pending` oder `unknown`; es wird nicht aufgrund eines abgelaufenen Zeitbudgets für standfest erklärt. Eine vollständig inkrementelle, hart budgetierte R-Gesamtprüfung wurde hier nicht fertiggestellt.

## 11. Wiederholung, Tests und Dateien

**[Gerechnet]** Code, vendorte Originalquellen, alle verwendeten kleinen und großen Eingaben, eingefrorene Kataloge, Solverzeugen, Rohstatus, Auswertung, Ereignisse und Bilder liegen in den beigefügten Archiven. Das README enthält die Befehle in ihrer Abhängigkeitsreihenfolge. Die Quellen verwenden Paket-relative Pfade. Das ursprüngliche Git-Repository ist nicht zur Ausführung des mitgelieferten Pakets erforderlich.

**[Belegt]** Die Rechenumgebung und Quellhashes stehen in den jeweiligen Ergebnisdateien. Verwendet wurden Python 3.12, NumPy 2.3.5 und SciPy 1.17.0. Der optionale lokale C++-Helfer wurde mit C++17, `-O2`, `-fno-fast-math` und `-ffp-contract=off` gebaut. Er wird aus dem beigelegten Quelltext erstellt; seine Bibliothek ist kein notwendiger fremder Download. Die offizielle [SciPy-Dokumentation zu `linprog`/HiGHS](https://docs.scipy.org/doc/scipy/reference/optimize.linprog-highs.html) beschreibt Status, Gleichungen, Grenzen und Toleranzen; die tatsächlich installierte Version ist in den Laufmetadaten festgehalten.

**[Gerechnet]** Die abschließende Testsuite lief mit Rückgabecode **0**. Das Protokoll meldet **56 Tests, alle bestanden**, in 20,06 Sekunden einschließlich Prozessstart auf dieser geteilten Maschine. Befehl: `python3 -m unittest discover -s hestia_r/tests -v`. Vollständiges Protokoll: `evidence/final_tests.log`; Laufbeleg: `evidence/final_test_receipt.json`.

**[Gerechnet]** Die Tests decken unter anderem Rangfälle und winzige rationale Überlast, entartete Kontaktanordnungen, Zug im Hänger, Ausmitte, Basis gegenüber innerem Hals, ein horizontales Schubkraftpaar auf zwei Höhen, Biegung, die treue Sechser-Kernfolge, Fallidentität, lokale Geometrienachführung, native Gleichheit, Energieschwellen und die korrekte Wertung ungeprüfter Zustände ab. Es wurden außerdem die gespeicherten Referenzobergrenzen nachgerechnet und die große Ereignisfolge aus ihren tatsächlichen Zell- und Fugenänderungen geprüft.

**[Belegt]** Ein veralteter Modulkommentar in der eingefrorenen `rule_r.py` nennt für Y noch eine Dreikomponenten-Projektion. Die ausgeführte Implementierung, ihre Regressionsprüfung und dieser Bericht verwenden **sechs** Y-Gleichgewichte. Der Kommentar wurde nach dem Lauf nicht heimlich geändert; die Quelle behält ihren dokumentierten Hash. Die während des dynamischen Laufs ergänzte Basis-Zeugenreparatur in `bounded.py` betrifft ausschließlich `mode=base`, nicht den ausgeführten `mode=full`.

**[Annahme: Folgerung für die nächste Entwicklung]** Eine nächste Regelversion sollte erstens gemeinsam genutzte Fugenbudgets zwischen den Achsmodellen erhalten, zweitens die Ankerwirkung nicht auf ganze große Scheiben ausdehnen und drittens neue Druckkontakte nach einem Bruch statisch und energetisch schließen. Diese Änderungen müssen anschließend wieder auf einer neuen zurückgehaltenen Menge gemessen werden. Die hier entstandenen Balken- und Stadtbefunde sind jetzt bekannte Entwicklungsfälle und dürfen künftig nicht als unangetastete Validierung ausgegeben werden.

## Nicht gemacht

**[Gerechnet: Abgrenzung des ausgeführten Umfangs]** Folgende Leistungen werden mit diesem Bericht ausdrücklich nicht als erledigt ausgegeben:

- **[Gerechnet: Umfang]** Kein Einbau in Hestia, kein Schreiben ins Repository, kein Rust-/WASM-/Rapier-/Worker-Lauf und kein Browserbenchmark.
- **[Gerechnet: Umfang]** Kein vollständiger exakter Gleichgewichtslöser für beliebige 300.000-Zellen-Gebäude. Die vollständige exakte Grundform betrifft begrenzte Druckresultierende; R mit allen Schnitten bleibt eine notwendige Näherung.
- **[Gerechnet: Umfang]** Keine Behebung der elf übersehenen feinen Balkenzustände und der sieben Stadtmodell-Abweichungen durch eine neue allgemeine Regel. Diese Fehlstände werden vollständig benannt.
- **[Gerechnet: Umfang]** Kein statischer globaler Referenzlauf auf allen einzelnen Stadtvoxeln. Die ursprüngliche starre Bauteilreferenz wurde neu gelöst und ihre Modellgrenze offengelegt.
- **[Gerechnet: Umfang]** Kein beobachteter Einsturz des Wohnblocks Geschoss für Geschoss. Kein künstlich erzeugter Fallspalt, keine gelöschten Trümmer und keine vorgetrennten Etagen, um einen solchen Verlauf zu erzwingen.
- **[Gerechnet: Umfang]** Keine Lösung der Tragfähigkeit des neuen Nullspaltkontakts nach dem dokumentierten Wohnblock-Fugenbruch. Dieser Zustand bleibt ausdrücklich ungeklärt.
- **[Gerechnet: Umfang]** Keine große Aufprallzerstörung am Wohnblock gemessen; dort trat kein Aufprall auf. Die Aufprallfunktion wurde an kleinen tatsächlichen Voxelbewegungen geprüft.
- **[Gerechnet: Umfang]** Keine eindeutig physikalisch bewiesene zuerst brechende Einzelfuge aus einem globalen Mechanismus. Die ausgewählte Ebene ist als Bruchheuristik markiert.
- **[Gerechnet: Umfang]** Keine elastische Verformung, kein Knicken, keine Bewehrung, kein räumliches Ausweichen, keine Drehung, keine Reibungsbemessung und keine Volumenverdichtung zerbrochener Zellen.
- **[Gerechnet: Umfang]** Keine vollständig inkrementelle LP-Nachführung und keine hart begrenzte Rechenportion pro 60-Hz-Schritt. Implementiert und gemessen ist die örtliche Geometrienachführung; der weitergehende Ablauf bleibt Vorschlag.
- **[Gerechnet: Umfang]** Keine identische Rekonstruktion eines nicht vollständig mit Koordinaten beschriebenen schweren Zweistützen-Gegenfalls allein aus Plattengröße und D-Auslastung. Gerechnet wurden die vollständig offengelegten symmetrischen und asymmetrischen Varianten.
- **[Gerechnet: Umfang]** Keine Nachstellung von Materialgrenzen anhand der neuen Prüfmengen und keine Behauptung allgemeiner Auflösungsinvarianz zwischen 0,5 m und 0,125 m.
