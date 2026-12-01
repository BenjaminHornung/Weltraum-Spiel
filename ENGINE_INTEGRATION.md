# Einbauvertrag für Hestia Engine V2

Dieser Vertrag ist ein Vorschlag. Die Python-Rechenprobe ändert das Spiel nicht.

## 1. Versionsbasis

- 0,125 m und 16³ Zellen sind in Paket 3.1 bereits Quellvertrag.
- Paket 3.1 basiert im Kern auf 2.3b. Die Stand-, Energiebruch-, Riss- und Replay-Fortschritte von 2.3c/d müssen ausdrücklich zusammengeführt werden.
- Aktuelle Gesteins-/Hallenmaterialien sind keine Brandstofftabelle. Visuelle Sand-/Gras-/Felsauswahl im Shader bestimmt keine Verbrennbarkeit.
- Vorhandene Gewichtung von Arbeitsbudgets ist nicht gleich der hier getrennt erfassten Zell-/Flächenbesuchszahl.

## 2. Autoritative Zustände

Jede kalte, unveränderte Zelle behält ihren kompakten Materialeintrag. Nur thermisch veränderte Zellen benötigen Zusatzdaten:

```text
ThermalCell:
  owner / localCellIndex / materialProfileVersion
  dryFuelMass, moistureMass, charMass, ashMass
  surfaceEnergy, coreEnergy
  exposedFaceMask, charDepth[6], effectiveLoadSection[6]
  attachment / lastThermalTick
```

Ein Brennstoffvoxel muss nach Teilabbrand nicht geometrisch verschwinden. Kollisions-/Renderbelegung und tatsächliche Masse sind getrennt. Keine Berechnung aus `rho * fullCellVolume`, sobald die Zelle teilverbrannt ist.

Mehrseitige thermische Fronten dürfen ebenfalls keine Masse doppelt umwandeln. Für eine ursprünglich würfelförmige Zelle mit Kantenlänge `h` hat der verbleibende quaderförmige Kern geometrisch das Volumen `V_core = max(h-d_x_minus-d_x_plus,0) * max(h-d_y_minus-d_y_plus,0) * max(h-d_z_minus-d_z_plus,0)`. Der neue Brennstoffverlust folgt aus der Volumendifferenz, nicht aus sechs unbeschränkt aufsummierten Tiefen. Die Rechenprobe besitzt nur einen effektiven Oberflächenmassenfluss und einen gemeinsamen Vorratsbegrenzer, keine solche vollständig aufgelöste Frontgeometrie.

```text
GasVolume:
  airConnectivityComponent, freeVolume, sixOpenFaceAreas
  oxygenMass, nitrogenMass, volatileMass, carbonDioxideMass
  vapourMass, sootMass, sensibleEnthalpy
  faceVelocities / pressurePotential / revision
```

Mehrere getrennte Luftbereiche in derselben groben Zelle dürfen keinen gemeinsamen Vorrat teilen. Entweder Subvolumina je Zusammenhangskomponente führen oder lokal verfeinern. Ein gemittelter Porositätswert allein ist nicht ausreichend. Die Testhausgeometrie vermeidet diesen Sonderfall durch Ausrichtung und prüft das ausdrücklich.

## 3. Materialprofile

| Stoffgruppe | Wärme und Zündung | Stoffübergang | Mechanik |
|---|---|---|---|
| Trockenes Bauholz | Oberflächenwärme, Kernleitung, temperatur-/wärmestromabhängige Pyrolyse; Gas braucht O₂ und Zündung | Holz → Brenngas + Char + Mineralrest | Restquerschnitt und Verbindungen schwächen |
| Feuchtes/frisches Holz | Zusätzlich fühlbare Erwärmung und Verdampfungswärme; Feuchte auf Trockenbasis | Wasser → Dampf; danach gleicher Holzpfad | Feuchte nicht als fester Zündaufschlag behandeln |
| Blätter, Gras, Rinde | Eigenes Oberflächen-/Masseverhältnis und eigene Messparameter | Ähnliche organische Zustände, andere Raten/Ausbeuten | Kein voller Holzklotz je dünnem Blatt |
| Haftende Holzkohle | Sauerstofflimitierte Oberflächenoxidation; Glut möglich | Char + O₂ → CO₂; Mineralrest verbleibt | Schützt zunächst; Riss/Verbindungsverlust löst Brocken |
| Lose Holzkohle/Asche | Temperatur und Restbrennstoff beim Transfer erhalten | Glut kann weiter oxidieren; Asche ist inert | Gruppierter Schutt mit tatsächlicher Restmasse |
| Stein, Beton, Ziegel, Sand, Glas | Im Basisprofil nicht brennbar; speichern/leiten Wärme | Kein erfundener Brenngas-/Rußquellterm | Thermischer Bruch/Abplatzen bzw. Glasbruch nur mit eigenem Modell |
| Stahl | Im Basisprofil keine Holzverbrennung; starke Wärmeleitung | Keine Holz-Kohle-Umwandlung | Temperaturabhängige Tragfähigkeit und Ausdehnung brauchen eigene Kurven |
| Organische Erde, Kunststoffe, Beschichtungen | Eigene Profile erforderlich | Nicht stillschweigend wie Stein oder Holz behandeln | Materialabhängig |

Die Rechenprobe rechnet das Holz-/Char-Profil. Die übrigen Zeilen spezifizieren den Ausbau und sind nicht als kalibrierte Stoffsimulation implementiert.

## 4. Fester Simulationsablauf

1. Geometrie- und Materialänderungen einer bestätigten Revision übernehmen. Luftkomponenten, offene Flächen und betroffene thermische Nachbarn aktualisieren.
2. Wind und Auftrieb integrieren. Für quantitative Raumbrandströmung variable Dichte, thermische Expansion und Druckbedingung zusammen lösen.
3. Spezies und Enthalpie über gemeinsame Flächenflüsse transportieren. Courant-Bedingung über ALLE ausströmenden Flächen prüfen.
4. Feststoff-Wärmeleitung und Oberflächenkonvektion/Strahlung austauschen. Jeder Wärmestrom ist Quelle auf einer und Senke auf der anderen Seite.
5. Wasser verdampfen, Holz pyrolysieren, Brenngase oxidieren, Char oxidieren. Vor jedem Umsatz Brennstoff, Sauerstoff und verfügbare Wärme begrenzen.
6. Tragenden Restquerschnitt, Bindungen und Auflager aktualisieren. Nur tatsächlich geänderte Bereiche in die bestehende Zusammenhangs-/Standprüfung einreihen.
7. Abgelöste Bereiche samt Masse, Wärme, Feuchte und Restbrennstoff genau einmal an Körper/Schutt übertragen. Die Python-Probe prüft diese Übergabe als Ledger, keine Fallbewegung.
8. Materialzustand, Quellen und Geometrieänderungen zusammen committen. Abgeleitete Renderdaten interpolieren zwischen bestätigten Zuständen.

Für eine genauere Integration kann Strang-Splitting eingesetzt werden. Die gelieferte Referenz nutzt bewusst eine nachvollziehbare erste Operatorfolge und misst deren Zeitschrittempfindlichkeit.

### Dichtevariable Strömung als Produktionsziel

Für Raumbrandströmung muss die Gasdichte mit Temperatur, Zusammensetzung und thermodynamischem Druck zusammenpassen: `rho = p0 * Mbar/(R*T)`. Die Gasphase braucht dazu molare Eigenschaften; Ruß bleibt als transportierte Partikelmasse getrennt. Das Holz-Brenngassurrogat der Referenz besitzt bereits eine Elementbilanz, aber noch kein validiertes Gasgemisch für diese Zustandsgleichung.

Die Divergenzvorgabe folgt aus Kontinuität und Zustandsgleichung, einschließlich Brennstoff-/Dampf-Massenquellen, thermischer Ausdehnung und gegebenenfalls Änderung des thermodynamischen Drucks. Die Korrektur des Prädiktorfeldes kann als `div((dt/rho)*grad(pi)) = div(u_star) - S` formuliert werden, wobei `S` genau diese thermodynamische Divergenzvorgabe ist. Öffnungsflächen, Wandgeschwindigkeiten, Randbedingungen und getrennte Luftkomponenten gehören in dieselbe diskrete Flussbilanz.

Offene Gebiete koppeln an den Umgebungsdruck. Ein geschlossener Raum darf durch die Projektion keine kostenlose Luftquelle erhalten; sein thermodynamischer Druck muss zum Gesamtvolumen und Wärme-/Stoffinhalt passen. Ein neu freigelegter Voxel erhält keine spontan erzeugte Umgebungsluft. Bestehende Gasmassen verteilen sich durch die Druck-/Strömungslösung in das hinzugewonnene Volumen. Die aktuelle Referenz erhält beim Öffnen die Masse, besitzt aber noch nicht diese thermodynamische Expansion.

## 5. Mechanik

Die heiße Holzkernzone und die verbleibende unverkohlte Querschnittsfläche tragen. Char erhält im einfachen Spielprofil keine Zug- oder Biegetragfähigkeit. Eine vollständig verkohlte Zelle wird lose. Vorzeitiges Abfallen durch Risse ist ein gesondertes mechanisches Kriterium, keine universelle Temperaturgrenze.

Für einen rechteckigen Balken ergibt die gewählte Restgeometrie `b_eff = max(0,b-d_left-d_right)` und `h_eff = max(0,h-d_top-d_bottom)`. Gewicht skaliert nicht gleich Biegewiderstand: eine geometrische Querschnittsprüfung muss die Lage des entfernten Materials berücksichtigen. Aus einem einzigen Massenanteil lässt sich keine allgemeine Tragfähigkeit ableiten. Die bestehende Schwerpunkt-/Kragregel ist weiterhin keine Spannungsrechnung.

Bei dynamischen Körpern nach Massenverlust Schwerpunkt und Trägheit aus Restmengen neu summieren. Collider-Masse nicht zusätzlich zur expliziten Masse zählen. Für abgelöste Teile aus einer Rotation zunächst `v_child = v_parent + omega × r_child`; Impulsüberträge müssen die entfernte Masse berücksichtigen. Ein bereits bewegter Körper darf durch den thermischen Umbau nicht stillgesetzt werden.

## 6. Bild und Spielverhalten

- Flammenlicht und Emission folgen tatsächlicher lokaler Wärmefreisetzung, nicht nur dem Flag „warm“.
- Rauchopazität folgt Rußmassendichte über `alpha = 1-exp(-k_ext*rho_soot*pathLength)`. Kein willkürlicher Massenverlust zur Bildberuhigung.
- Wasserdampf ist als Gas überwiegend unsichtbar; sichtbare weiße Wolken brauchen zusätzlich Kondensation/Aerosole. Das fehlt in der Referenz.
- Der Wind ist derselbe Weltwind, der auch Pflanzen beeinflusst. Das Feuer erzeugt zusätzlich lokale thermische Strömung.
- Rußablagerung, Funkenflug und weiterbrennender bewegter Schutt wären eigene konservative Quell-/Senkenpfade. Sie werden nicht durch bloße Partikelgrafik ersetzt.
- Zeitbeschleunigung ausdrücklich als Spielprofil ausweisen. Stilles Vervielfachen des Abbrands bei real behaupteten Materialwerten vermeiden.

## 7. Arbeit, Speicher und Streaming

Für die Produktion heiße Oberflächen und betroffene Blöcke aktiv halten, keine vollständige Weltabtastung. Kalte Nachbarn werden bei Wärmeeintrag aktiviert. Rauchvolumen in Tiles mit Halo führen; die Halo-Breite muss dem größtmöglichen Fluss während des Teilzeitschritts genügen.

Bei Lastspitzen zuerst optische Details verringern. Die physikalische Zeit nicht mit einer ungültig großen Schrittweite vorziehen. Gültige Alternativen sind konservative Vergröberung, weniger aktive Fernvolumina mit bilanziertem Regionalmodell oder nachholbare, deterministisch begrenzte Teilaufgaben. Nicht geladene Nachbarn sind keine kostenlose Sauerstoffquelle und kein offener Rauchabfluss.

Beim Wechsel 0,5 → 1 → 2 m Massen und Energie summieren. Die gemeinsame Grenzfläche führt einen einzigen Fluss; bei feiner/coarser Nachbarschaft müssen die feineren Flüsse denselben groben Betrag ergeben. Sichtbarkeit und Simulation sind getrennt: ein unsichtbarer oder entladener Brand muss gespeichert oder durch ein ausdrücklich bilanziertes Regionalmodell ersetzt werden.

Gas und Feststoff brauchen keine 60 identischen Vollschritte pro Sekunde. Eine anfängliche Zielplanung wäre 5–10 Hz für thermische Oberflächen und adaptive Gasunterteilungen. Diese Frequenzen und ein Millisekundenbudget sind erst in Rust/WASM im Zielbrowser zu messen. Die Python-Zellbesuche belegen keine freie Zeit im bereits belasteten 2.3d-Pfad.

## 8. Abnahmekriterien für die echte Engine

1. Geschlossene Bilanztests für jede Spezies, Elemente und vereinbarte Energieform.
2. Dünne Wände, geschlossene Räume, kleine Öffnungen, geteilte Luftkomponenten.
3. Trocken/feucht, kein Sauerstoff, abkühlender Pilot, Glut ohne Gasflamme.
4. Fallender brennender Balken, erneuter Schnitt, Rückrastern und weiterer Abbrand.
5. Save/Load während eines offenen thermischen Commits; Replay mit identischen Eingaben.
6. Schrittweiten- und Gitterverfeinerung; Vergleich gegen geeignete Messdaten/FDS-Fälle.
7. Reale Browsermessung: CPU-Zeit, Worker-Latenz, Speicher, aktiver Arbeitsumfang, schlechtester Schritt. Bestehende Interaktionsziele bleiben ein eigener Gate.
