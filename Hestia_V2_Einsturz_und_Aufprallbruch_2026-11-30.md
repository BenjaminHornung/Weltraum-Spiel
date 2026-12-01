# Hestia Engine V2: glaubwürdiger Einsturz und gestufter Aufprallbruch

## 1. Empfehlung in fünf Sätzen

Ich empfehle eine ereignisgesteuerte Standprüfung auf einem groben Graphen aus zusammenhängenden Materialbereichen, die Fundamentverbindungen sowie eine angenäherte Weitergabe von Gewicht und Biegemoment prüft. Verliert ein Bereich seinen Halt, soll er zunächst als möglichst großer zusammenhängender Starrkörper fallen, während nur tatsächlich überlastete Verbindungen geöffnet werden. Beim Aufprall soll ein gemeinsam bilanziertes Energiebudget entscheiden, welche zusätzlichen Bruchflächen entstehen und welche Teile anschließend eine feinere Stufe des Voronoi-Musters erhalten. Die Verfeinerung muss an gemessene Kosten für Kollisionsformen, Kontakte und neue Körper gebunden sein, denn die beobachteten ungefähr 270 bewegten Teile sind keine sichere Betriebsgrenze. Als Vorbilder eignen sich die vereinfachte Lastweitergabe von Red Faction, die Trennung von feiner Geometrie und grobem Strukturmodell bei The Finals sowie die Bruchhierarchie von Blast, ohne dafür sofort einen vollständigen Spannungs- oder Verformungssolver einzubauen.

**Stand:** 30. November 2026. **Ergebnisart:** Recherche und Architekturvorschlag, keine Implementierung. **Umfang:** Simulationskern, Zerstörung und ihre Kosten; kein Gameplay.

### Wie Aussagen gekennzeichnet sind

- **Belegt:** direkt in einer angegebenen Primärquelle oder im bereitgestellten Export nachgelesen.
- **Archivmessung:** vorhandene Messdaten des Exports, hier geprüft, aber nicht neu ausgeführt.
- **Vorschlag:** eine neu empfohlene Hestia-Regel, keine Behauptung über den internen Code eines anderen Spiels.
- **Annahme / Schätzung:** ein noch zu kalibrierender Parameter oder ein ausdrücklich hypothetisches Kostenmodell.
- **Offen:** mit den geprüften Quellen nicht zuverlässig beantwortbar.

Der aktuelle Kern wurde aus der ZIP untersucht. Deren `LIESMICH.txt` nennt `feature/hestia-engine-v2-phase-2-3b` und Commit `1a115d774ccbdcff30b8febc261686c26dca7d76`; das ist die Herkunftsangabe des Exports, keine hier vorgenommene Verifikation eines GitHub-Branches. Der im Auftrag genannte ältere öffentliche Branch wurde nicht als Quelle für den neuen Kern verwendet. Es wurden keine Repositorydateien geändert und keine neuen Laufzeitbenchmarks behauptet. [H1]

## 2. Vergleich der Optionen

### 2.1 Was die genannten Systeme tatsächlich belegen

Die Titel verwenden unterschiedliche Geometrie- und Physikmodelle. Ihr Einsturzverhalten lässt sich deshalb als Entwurfsmuster vergleichen, nicht als direkt austauschbares Modul für eine Voxel-Engine.

| System und belegter Stand | Wie Halt beziehungsweise Versagen bestimmt wird | Bruch und bewegte Teile | Übertragbarer Nutzen für Hestia | Grenze des Belegs |
|---|---|---|---|---|
| **Teardown**, Entwicklerinterview 2025 und offizielle Modding-Dokumentation | Gustafsson beschreibt Zusammenhang ohne allgemeine Traglastberechnung: Auch ein Haus an einem einzelnen verbleibenden Voxel kann halten. Einige Gebäudeteile verwenden physikalische Gelenke. | Die API unterscheidet statische und dynamische Bodies; Formen können durch Zerstörung getrennt und neuen Bodies zugeordnet werden. | Bestehende zusammenhängende Voxelgruppen zunächst als größere Körper bewegen. | Keine veröffentlichte konkrete Suchdatenstruktur oder allgemeine Energiebruchformel; die Aussage über fehlende Statik ist auf das Interview datiert. [Q01] [Q02] |
| **7 Days to Die**, direkte Entwicklerbeiträge zu Alpha 17/18 | Masse und Stabilitätswerte beeinflussen Unterstützung. Eine zu schwere seitlich befestigte Zugbrücke konnte versagen, obwohl Auflegen auf eine Blockreihe funktionierte. | Das Entwicklerbeispiel belegt masseabhängiges Versagen; der Übergang zu bewegten Einzel- oder Verbundkörpern sowie aktuelle Sekundärbruchregeln bleiben offen. | Einfache, material- und richtungsabhängige Tragregeln können ein verständliches Ergebnis liefern. | Häufig zitierte Bedrock-, MaxLoad- und Spannweitenformeln stammen in den geprüften Fundstellen überwiegend aus Community-Erklärungen; hier keine Ausgabe als verifizierter aktueller Solver. [Q03] [Q04] |
| **Medieval Engineers**, Entwicklerblog 2015 und offizielle Features | Eigener Echtzeit-Algorithmus für Strukturintegrität zusätzlich zu Havok Destruction; Unterstützung von unten und seitlich, Unterschiede nach Material und Beschädigung. | Teile großer statischer Konstruktionen werden beim Versagen zu dynamischen Bruchstücken. | Standprüfung und Bewegung getrennt halten; Tragfähigkeit kann sinken, bevor eine vollständige geometrische Abtrennung vorliegt. | Gleichungen, Lastverteilung und Aufprallbruchgesetz sind nicht offengelegt; weder FEM noch ein bestimmter Graphsolver sind damit nachgewiesen. [Q05] [Q06] |
| **Red Faction: Guerrilla**, Volition-Vortrag 2011 | Schichtweise Lastweitergabe: vorhandene Last, Masse, Schwerpunkt und Hebelarm werden gegen Unterstützung geprüft; mehrere Stützen teilen Last. Der Vortrag beschreibt ausdrücklich Vereinfachungsfaktoren. | Nach weiterem Abbrechen erneut prüfen; Arbeit über mehrere Frames verteilen. Masse, Material, Größe und Geschwindigkeit beeinflussen Zerstörung. | Das unmittelbar passendste Vorbild für eine günstige erste Standregel. | Die später im Vortrag gezeigte Erweiterung auf mehrere Objekte wird hier nicht ungeprüft dem ursprünglichen Guerrilla zugeschrieben; keine belegte Formel für Bruchtiefe aus Joule. [Q07] [Q08] |
| **ABRISS**, direktes Entwicklerinterview 2022 | Eigene Ergänzungen zur Unity-Standardphysik; der genaue Statikalgorithmus bleibt offen. | Ein intaktes Ziel kann als ein Stellvertreter vorliegen, der beim Aufprall durch die tatsächlichen Blöcke ersetzt wird; geschickte Unterteilung begrenzt aktive Teile, sehr kleine Trümmer werden GPU-Partikel. | Große zusammenhängende Formen spät und lokal verfeinern. | Kein Nachweis einer bestimmten Energiegleichung, Baumstruktur oder Bindungsberechnung. [Q09] |
| **The Finals**, GDC 2024, Werkzeugbeschreibung 2026 | Ein eigener Starrkörper-Constraintsolver wertet einen gröberen Strukturgraphen aus; der Vortrag nennt einen dünn besetzten direkten Solver mit Cholesky-Zerlegung. | In Houdini vorbereitete Bruchgeometrie; feine Zerstörung und gröbere Strukturrechnung sind getrennt. Größere zusammenhängende Trümmer und Aufprallketten sind auch offiziell dokumentiert. | Strukturauflösung unabhängig von Voxel- und Bruchauflösung wählen. | Aufwendiger als die vorgeschlagene Lastheuristik; der belegte historische Stand erklärt spätere Erweiterungen nicht vollständig. [Q10] [Q11] [Q12] [Q13] |
| **NVIDIA Blast**, geprüfte Dokumentation 5.0.6 | Die Stress-Erweiterung verteilt Kräfte iterativ über einen Bindungsgraphen; Zug, Druck und Scherung haben getrennte Grenzen. | Gebrochene Bindungen erzeugen Inseln; eine vorbereitete Chunkhierarchie ermöglicht weitere Unterteilung. | Explizite Bindungen, Materialgrenzen, grobe Struktur und feinere Nachkommen als getrennte Daten. | Blast liefert keine fertige Rapier-/Browserintegration; der dokumentierte Stresssolver ist bereits eine vereinfachte mechanische Rechnung, keine bloße Zusammenhangssuche. [Q14] [Q15] [Q16] |

### 2.2 Drei Unterschiede, die die Entscheidung bestimmen

**Zusammenhang ist noch keine Tragfähigkeit.** Die Teardown-API kann nach verbundenen Teilen trennen; die Modding-Anleitung verlangt Flächenkontakt und beschreibt Probleme bei nur über Kanten beziehungsweise Ecken verbundenen Voxeln. Das belegt eine geometrische Verbindungsvoraussetzung, keine ausreichende Tragreserve. [Q02] [Q17]

**Ein vorbereiteter Bruch ist kein vorgegebener Einsturzfilm.** Bei Blast können viele noch verbundene Chunks zu einem Actor gehören; erst beschädigte Bindungen bestimmen die entstehenden Inseln. Die Hierarchie bestimmt mögliche kleinere Stücke, nicht deren vorab festgelegte Bewegung. [Q15] Für Hestia folgt daraus als eigener Entwurf: Das Voronoi-Muster darf vorbereitet sein, während Freigabe, Fallrichtung und spätere Teilung aus den Ereignissen entstehen.

**The Finals ist kein Beleg dafür, dass reine Konnektivität genügt.** Der GDC-Vortrag zerlegt Verbindungsimpulse in materialgewichtete Anteile für Zug/Druck, Scherung und Biegung. Die Ausgangsstruktur wird als standsicher angenommen; eine Verbindung bricht, wenn ihr neuer Belastungskennwert den anfänglichen Wert plus Zuschlag überschreitet. Grobe Graphen, getrennte Strukturregionen und eine über mehrere Frames aufgeteilte Zerlegung begrenzen die Kosten. „Inkrementell“ belegt hier zeitliche Aufteilung, nicht automatisch eine Aktualisierung nur geänderter Matrixspalten. [Q10]

**Eigene Entscheidung:** Diese Baseline-Regel würde ich für frei veränderliches Hestia-Gelände nicht zum Standard machen. Sonst wird eine anfänglich unmögliche Konstruktion allein dadurch legitimiert, dass sie zuerst gespeichert wurde. Für bewusst gestaltete Kulissen könnte ein solcher Modus später sinnvoll sein.

**Spätere Erweiterung:** Embarks Update vom 20. Oktober 2026 ergänzt nachgebende und sich biegende Strukturen, physikgestützte Aufhängungen, Druckwellen sowie wachsende Trümmerhaufen. Die Patchnotes nennen eine aktualisierte Physikengine, legen aber keine neuen Solvergleichungen oder Laufzeitbudgets offen. Der erläuterte GDC-Stand beschreibt deshalb eine historische Architektur; die genaue Berechnung der erweiterten Kollapsbewegung bleibt offen. [Q22]

### 2.3 Blast übernehmen oder nur das Prinzip?

**Belegt:** Blast-Kern und Toolkit sind von Physik und Darstellung unabhängig; Collision Shapes, Bodies und deren Integration liefert die Anwendung. Die Stress-Erweiterung braucht Knotenmasse und -lage sowie korrekte feste Randbedingungen oder Gegenkräfte. Ohne sie verhält sich eine vollständig unter Schwerkraft stehende Struktur wie im freien Fall. Die Dokumentation nennt einen mit der Iterationszahl steigenden Rechenaufwand und warnt, dass die Graphreduktion experimentell ist. [Q14] [Q16] [Q18]

**Empfehlung:** Zunächst die Datenaufteilung übernehmen, keinen zusätzlichen C++-Stack in den Rust/WASM-Kern einbauen. Ein späterer Vergleich mit Blast oder einem eigenen groben Constraintsolver ist sinnvoll, wenn die Fehlfälle der einfachen Regel das gewünschte Bild sichtbar begrenzen. Eine Browserportierung von Blast ist durch die genannten Quellen weder als unmöglich noch als fertig unterstützt belegt.

## 3. Konkreter Vorschlag für Hestia

### 3.1 Was im Export vorhanden ist

| Bereich | Tatsächlicher Bestand | Konsequenz |
|---|---|---|
| Kern und Physik | Rust/WASM; `dt = 1/60`; Rapier **0.36.0**, Parry **0.31.1** laut Lockfile, eingebunden über lokale angepasste Quellen | Auf den bestehenden Kern aufsetzen; keine Aussage, dass unveränderte öffentliche Crates denselben Stand ergeben. |
| Raster | 0,125 m pro Zelle, 16³ Zellen pro Speicherblock | Ein Block misst 2 m pro Seite, ist aber weder automatisch Bauteil noch Starrkörper. |
| Zusammenhang | `structure.rs::build_labels` und `ConnectivitySearch`; ein Kontakt zur Ebene `y = 0` gilt als Verankerung | Ereignisorientierte Suche ist bereits vorhanden; Tragfähigkeit und allgemeine Anker fehlen. |
| Material | `densityKgM3`, `strengthN`, `fractureCells`, teilweise `compressionStrengthRatio` | `strengthN` ist eine Kraft, keine Spannung und keine Bruchenergie. Neue Parameter brauchen eigene Einheiten. |
| Bruchmuster | `sprengplatz.rs::Voronoi` und `FracturePlan`, materialabhängig und mit reproduzierbarem Seed | Aktuell ein flaches Muster, noch kein Baum grober und feiner Bruchstufen. |
| Aufprall | `impact.rs::sample`: positives Kontaktimpulsmaß geteilt durch `dt`, Mindestschließgeschwindigkeit 0,75 m/s; je Paar ein stärkstes geeignetes Manifold | Geeignete Kontakt- und Bewegungsdaten existieren, eine Energiebilanz fehlt. |
| Aufprallzone | Kraftabhängiger Radius bis 32 Zellen, also 4 m; weitere Fugen verbrauchen keine Energie | Ein größerer Radius allein löst weder Energiebilanz noch sinnvolle Fragmentgrößen. |
| Rückführung | Ruhende Körper können wieder gerastert werden; `weld_insert` verbindet sie mit Nachbarn | Das verschweißt Trümmer strukturell; für realistischere Auflager ist eine neue Eigentums-/Kontaktregel nötig. |

**Belegt im Export:** `Cargo.toml`, `Cargo.lock`, `materials.json` sowie `structure.rs`, `impact.rs`, `sprengplatz.rs`, `fragment.rs`, `physics.rs`, `retirement.rs` und `simulation.worker.ts`. [H1]

Der vorhandene Bericht 2.3b bezeichnet die Annahme, dass weitergehender Bruch „Statik“ brauche, selbst als Vermutung. Daraus folgt keine bewiesene Notwendigkeit einer vollständigen Statikberechnung. Umgekehrt wäre es ebenso unbelegt, mit einem Energiebudget allein korrekten Biegebruch eines langen Turms zu versprechen. [H1]

### 3.2 Vier Auflösungen getrennt halten

**Vorschlag:**

1. **Speicher:** unverändert 16³-Zellen-Blöcke.
2. **Zusammenhang:** bestehende exakte Zell- und Fugenverbindungen, blockweise beschleunigt.
3. **Tragmodell:** wenige gröbere, jeweils tatsächlich zusammenhängende Materialbereiche und ihre Kontaktquerschnitte.
4. **Bewegung:** ein Rapier-Körper je frei beweglicher zusammenhängender Gruppe, nicht je Tragknoten.

Als **Anfangsannahme** eignet sich ungefähr 0,5 m Kantenlänge für kompakte Tragbereiche, entsprechend 4³ Zellen. Dünne Wände, Materialwechsel, Fugen und enge Hälse müssen feinere Bereiche erzwingen. Ein nur einen Voxel breiter Hals darf nicht im Mittelwert eines massiven Nachbarblocks verschwinden. Größere unbeschädigte Gebiete können gröbere Zusammenfassungen behalten; vorbereitete kleinere Bruchbereiche bleiben zunächst nur Daten.

**Invariante beim Neuaufbau:** Jeder Tragknoten ist eine exakte zusammenhängende Teilmenge desselben Eigentümers und Materials. Neue Grenzen zwischen Tragknoten bekommen intakte Bindungen, soweit dort zuvor Kohäsion bestand. Alte offene Fugen bleiben offen; neue Labels erzeugen weder Bruch noch neue Kohäsion. Schaden wird über erhaltene Zellflächen und stabile Hierarchiereferenzen übertragen. Eine Fraktur-ID bleibt unabhängig vom veränderlichen Topologielabel. Wird ein bislang grober Bereich getrennt, kann seine korrekte Neuzuordnung weit über die unmittelbar geänderten Speicherblöcke hinausreichen.

Für dichte Landschaften ist eine vollständig ausgerollte Graphkopie jeder Zelle ungeeignet. Tiefes intaktes Gelände braucht komprimierte Zusammenfassungen. Erst exponierte, geschnittene oder ausgehöhlte Bereiche werden genauer dargestellt. Eine unveränderte Randzusammenfassung darf nur verwendet werden, wenn ihre Verbindungen zu einem gültigen Anker weiterhin zertifiziert sind. Ein Suchradius oder das Ende eines geladenen Chunks ist kein Fundament.

### 3.3 Datenstrukturen

Die folgenden Namen sind **Entwurf**, keine bereits vorhandenen Typen:

```text
StructureNode:
    stable_id, owner_id, topology_revision
    material_id, voxel_spans
    mass_kg, center_local_m
    incident_bonds
    anchor_kind                    // none, certified_world, owner_frame
    state                          // attached, dynamic, settled, pending

Bond:
    stable_id, node_a, node_b
    face_spans                     // genaue erhaltene Zellflächen
    centroid_local_m, normal
    area_m2, section_modulus_m3
    compression_capacity_N, tension_capacity_N
    shear_capacity_N, moment_capacity_Nm
    fracture_work_J, intact_fraction
    kind                           // cohesive; bearing separat behandeln

FractureNode:
    stable_id, parent_id, child_range, depth
    seed, voxel_spans, bounds_local
    internal_bonds, material_id

ImpactReceipt:
    episode_id, contact_island_id, simulation_step
    body_ids_and_generations, topology_revisions
    contact_patches_local
    granted_J, reserved_J, spent_J, expired_J
    affected_fracture_nodes

SupportWork:
    source_revisions, dirty_domains, phase, queue, cursor
    anchor_ranks, accumulated_force_N, accumulated_moment_Nm
    proposed_bond_breaks, mandatory_detached_components
    overload_counters_and_last_checked_steps, next_confirmation_step

FractureWork:
    receipt_id, phase, frontier, pending_partition, preparation_cursor
    reservation_token, admission_token, source_revisions
    inherited_episode_ids, material_lineage
```

Zusätzlich benötigt ruhendes gerastertes Trümmermaterial eine **Eigentümerkennung und ein Auflagerzertifikat**. Eine bloß wieder eingefügte Materialzelle reicht nicht, weil benachbarte Zellen im heutigen Modell automatisch zusammenhängen. An der Grenze zwischen losem Trümmer und Untergrund darf keine neue zugfeste Verbindung entstehen.

Materialdaten ergänzen um Druck-, Zug- und Schergrenzen in Pascal, eine effektive Biegegrenze, eine Brucharbeit je neuer Rissfläche in J/m² und optional eine spezifische Zerkleinerungsarbeit in J/kg. Die Werte sind zunächst **zu kalibrierende Simulationsparameter**. Reale Materialdaten dürfen Orientierung geben, ersetzen aber weder Geometrie- noch Skalenkalibrierung.

### 3.4 Regel A: Standprüfung nach jeder relevanten Änderung

> **Regel A:** Eine befestigte Struktur bleibt statisch, wenn sie einen gültigen Anker erreicht und die angenäherten Lasten an den tragenden Verbindungen deren Kapazität nicht überschreiten; andernfalls werden überlastete Fugen geöffnet und neu ungestützte zusammenhängende Gruppen als ganze Starrkörper freigegeben.

Das ist **vereinfachte Statik als Lastheuristik**, keine Lösung des vollständigen elastischen Gleichgewichts. Eine reine Schwerpunktprüfung der gesamten geerdeten Komponente wäre ungeeignet: Sie könnte Gelände, mehrere Gebäude und eine enorme Grundplatte gemeinsam enthalten.

#### Welche Ereignisse lösen die Prüfung aus?

Entfernte oder hinzugefügte Zellen, geöffnete Fugen, geänderte Materialmasse beziehungsweise Festigkeit, Verlust eines Fundaments, veränderte Auflager und später relevante Wasser-, Schnee- oder Windlasten. Reine Darstellungsänderungen lösen nichts aus. Ein bereits laufender Kollaps reiht die betroffene Region nach jeder neuen Trennung erneut ein.

#### Günstige Lastweitergabe

1. Gültige Fundamentknoten als Quellen einer Breitensuche setzen.
2. Alle nicht erreichbaren Gruppen als ungestützt bestimmen.
3. Erreichbaren Knoten ihren Abstand im Graphen zu den Quellen zuweisen.
4. Lasten von hohem zu niedrigem Abstand weiterreichen; nur Kanten zu einem kleineren Abstand gelten in diesem Durchlauf als Lastpfade.
5. Gibt es mehrere Lastpfade, Last proportional zu einem festen positiven Gewicht verteilen, als Startwert etwa erhaltene Verbindungsfläche geteilt durch Knotenabstand.
6. Kraft und Moment an jeder Verbindung mit ihren Kapazitäten vergleichen.

Diese Orientierung erzeugt einen gerichteten Graphen ohne Zyklen. Ein frei schwebender Ring kann sich somit nicht selbst zu einem Fundament erklären. Die Kehrseite: gleichrangige oder längere alternative Wege werden teilweise ignoriert, besonders bei Bögen und Rahmen.

#### Momente korrekt weiterreichen

Für Knoten `i` mit Schwerpunkt `c_i`, Verbindungspunkt `p_e` und Gewichtsanteil `w_e`:

```text
F_e = w_e * F_i
M_e = w_e * (M_i + cross(c_i - p_e, F_i))

F_parent += F_e
M_parent += M_e + cross(p_e - c_parent, F_e)
```

`F_i` beginnt bei `mass_i * gravity + external_force_i`, `M_i` bei einem gegebenen äußeren Moment. Alle Größen verwenden denselben lokalen Bezug und SI-Einheiten. Das Verschieben des Momentenbezugspunkts darf nicht entfallen. Die Formeln erhalten die weitergereichten Kraft- und Momentensummen, garantieren aber noch keine richtige Verteilung auf mehrere Auflager.

Die Flächennormale wird von Kind zu stützendem Elternknoten orientiert. Der normale Kraftanteil trennt Druck und Zug; der übrige Anteil ist Schub. Eine bewusst einfache kombinierte Auslastung lautet:

```text
ratio(demand, capacity):
    if demand == 0: return 0
    if capacity == 0: return infinity
    return demand / capacity

u = max(ratio(compression_N, compression_capacity_N),
        ratio(tension_N, tension_capacity_N))
    + ratio(shear_N, shear_capacity_N)
    + ratio(length(moment_Nm), moment_capacity_Nm)
```

Beanspruchungen und Kapazitäten sind nichtnegativ; eine Umsetzung braucht skalenpassende Toleranzen. Eine unbelastete verbotene Lastart trägt null bei, eine belastete mit Kapazität null unendlich. Kraftkapazitäten können aus Spannung mal Fläche entstehen. Die zunächst skalare Momentkapazität ist eine kalibrierte richtungsunabhängige Ersatzgrenze. Biegespannung mal Widerstandsmoment beschreibt dagegen nur den entsprechenden Biegeanteil, nicht zugleich Torsion. Das Widerstandsmoment muss den tatsächlichen verbleibenden Querschnitt berücksichtigen; dessen umschließendes Rechteck würde Löcher und getrennte dünne Stege überschätzen.

**Anfangsannahme für die Kalibrierung:** `u > 1,2` in drei aufeinanderfolgenden Prüfungen an verschiedenen Simulationsschritten löst einen Bruch aus, `u > 2` sofort; bei `u < 1` wird der Überlastzähler zurückgesetzt. Pro Fuge und Simulationsschritt zählt höchstens eine Prüfung. Noch unbestätigte Überlast plant ausdrücklich eine Folgeprüfung ein, auch ohne weitere Zelländerung. Diese Hysterese ist eine Stabilisierung gegen Modellrauschen, kein Naturgesetz. Bei Prüfungen in drei aufeinanderfolgenden 60-Hz-Schritten beträgt das Zeitfenster ungefähr 50 ms; eine längere Arbeitswarteschlange verlängert es. Ein vollständig verlorener Anker wartet nicht auf diese Hysterese.

#### Pseudocode für Regel A

```text
on_structural_change_request(change):
    stage_change_against_current_physical_revision(change)
    invalidate_work_caches(change.blocks, change.faces, dependent_certificates)
    enqueue_or_merge_support_work(change.structural_domain, staged_revision)

resume_support_work(work, operation_budget):
    if not source_revisions_match(work):
        discard_uncommitted_stages_and_restart(work)

    if work.phase == Graph:
        resume_rebuild_nodes_bonds_and_anchor_bfs(work, operation_budget)
        if work.phase_incomplete: return Pending
        if work.has_uncertified_boundary:
            request_boundary_refinement_or_loading(work)
            return Pending
        work.require_dynamic_components(work.unreachable)  // auch ohne Bruch
        initialize_load_accumulators_once(work)
        work.phase = Loads

    if work.phase == Loads:
        for node in resumable_reverse_bfs_order(work):
            if node.is_certified_anchor: continue
            parents = intact_bonds_to_lower_rank(node)
            weights = normalized_area_over_length(parents)
            for bond, parent, w in resumable_parent_cursor(work, parents):
                Fe = w * F[node]
                Me = w * (M[node] + cross(node.center - bond.point, F[node]))
                u = utilization(bond, Fe, Me)
                record_overload_at_most_once_this_step(bond, u)
                F[parent] += Fe
                M[parent] += Me + cross(bond.point - parent.center, Fe)
                if operation_budget.exhausted: return Pending
        work.phase = Plan

    if work.phase == Plan:
        resume_staging_at_most_one_critical_break_per_region(work)
        resume_connectivity_of_staged_topology(work, operation_budget)
        if work.phase_incomplete: return Pending
        work.require_dynamic_components(work.newly_unreachable)
        work.phase = Prepare

    if work.phase == Prepare:
        prepare_all_required_dynamic_components_incrementally(work)
        if work.phase_incomplete: return Pending
        work.phase = Commit

    if not source_revisions_match(work):
        discard_uncommitted_stages_and_restart(work)
        return Pending
    commit_atomically(work)                        // Fugen, Collider, Eigentum
    if work.topology_changed: enqueue_changed_regions_again()
    if work.has_unconfirmed_overload:
        schedule_confirmation_no_earlier_than_next_step(work.domain)
    return Stable_or_Changed
```

Jede Phase und jede Schleife ist mit Cursor fortsetzbar; abgeschlossene Schritte werden beim Fortsetzen nicht erneut addiert. Die Revisionen umfassen Topologie, Material, Lasten und Anker-/Auflagerzustand. Überlastentscheidungen und Zähleränderungen gehören zu diesem Zustand, werden erst mit gültigem Commit übernommen und bei zwischenzeitlicher Änderung verworfen. `initialize_load_accumulators_once` setzt `F = mass * gravity + external_force` und `M = external_moment_about_center`. Die Phasen müssen dieselbe Operationsquote beachten, auch wenn sie im Pseudocode als Hilfsfunktionen stehen. Als Startgrenze genügen höchstens zwei Bruchwellen pro bearbeiteter Region und Tick; die insgesamt erforderliche Zahl kann größer sein.

#### Fundament, Auflager und ruhende Trümmer

Ein kohäsiver Anschluss kann Zug und Moment übertragen. Ein bloßer Bodenkontakt kann das nicht automatisch. Für die erste Ausbaustufe sollten frei liegende, kippende und nur an anderen Körpern anlehnende Teile von Rapier getragen werden. Nur nach nachgewiesenem Ruhestand dürfen sie als eigene lose Rastergruppe mit gespeicherten tragenden Kontakten zurückgeführt werden. Ändert sich eines dieser Auflager, wird die Gruppe wieder geweckt.

Eine Schwerpunktprojektion innerhalb des Stützpolygons ist für einen einfachen starren Körper auf einer ebenen, drucktragenden Unterlage ein nützlicher Zusatztest. In diesem Spezialfall darf die konvexe Hülle der tatsächlich tragfähigen Kontaktpatches das Stützpolygon bilden, auch über Lücken zwischen den Patches. Daraus entstehen jedoch keine zusätzlichen Kontakte oder Tragkräfte in diesen Lücken; die Kapazitäten der wirklichen Auflager müssen ausreichen. Der Test ersetzt weder eine Zugverankerung noch Reibung, mehrere Höhenlagen oder die Belastbarkeit der Unterlage.

Für andere Schwerkraftrichtungen zählt der lokale Schwerkraftvektor, nicht die Weltachse `y`. Bei nahezu null Schwerkraft entfällt die Eigengewichtslast; geometrisch abgetrennte Teile bleiben trotzdem dynamische Körper. Beschleunigte Schiffe benötigen später ein eigenes Bezugssystem mit passenden Trägheitslasten.

### 3.5 Regel B: Energie begrenzt die Bruchtiefe beim Aufprall

> **Regel B:** Ein Aufprall öffnet nur so viele zusätzliche Bindungen einer lokalen Bruchhierarchie, wie durch neu verfügbare Aufprallenergie bezahlt werden können; nach jeder Teilung erhalten die Kinder gemeinsam höchstens die verbleibende Energie, und weitere Verfeinerung erfolgt nur bei ausreichendem Arbeits- und Körperbudget.

„Tiefe“ hat dabei zwei Bedeutungen: **Hierarchietiefe** bestimmt, wie klein Stücke werden; **räumliche Bruchtiefe** bestimmt, wie weit sich die beschädigte Zone vom Auftreffort in den Körper ausbreitet. Die zweite Größe darf nicht mit einem pauschalen Radius gleichgesetzt werden.

#### A. Geeignete Energie statt einer bloßen Kraftschwelle

Für einen Kontakt mit Einheitsnormale `n` von A nach B:

```text
rA = pA - centerA
rB = pB - centerB
vA_contact = vA + cross(omegaA, rA)
vB_contact = vB + cross(omegaB, rB)
closing_speed = max(0, dot(vA_contact - vB_contact, n))

k = inv_mass_A + inv_mass_B
    + dot(cross(rA, n), inv_inertia_A_world * cross(rA, n))
    + dot(cross(rB, n), inv_inertia_B_world * cross(rB, n))

if k <= 0: return NoDynamicImpact
effective_mass = 1 / k
normal_energy = 0.5 * effective_mass * closing_speed^2
```

Feste Körper tragen inverse Masse und inverse Trägheit null bei. Für ein isoliertes zentrales Treffen einer festen Wand wird daraus die bekannte translatorische Energie. Ein streifender oder außermittiger Kontakt erhält einen anderen Wert; gemeinsame Fluggeschwindigkeit zweier Körper allein erzeugt keinen Aufprall. Die Effektivmasse und Kontaktkinematik folgen der üblichen Starrkörper-Impulsrechnung. [Q19]

**Eigene Näherung:** Für ein isoliertes, reibungsfreies Normalereignis beträgt der Verlust `(1 - restitution²) * normal_energy`; der als Bruch nutzbare Anteil ist `eta` mal dieser Wert. `eta` verteilt dissipierte Energie auf Bruch statt Wärme, Schall und weitere Verformung und wird genau einmal angewandt. Der Ausdruck ist keine exakte Bilanz eines Stapels mit vielen Kontakten. Solche Kontaktwerte dienen dort nur zur Erkennung und räumlichen Gewichtung, nicht als addierbare Energiereservoire.

Rapier liefert Kontaktimpulse beziehungsweise Kraftmeldungen. Eine Kraftmeldung ist keine Bruchenergie; die Dokumentation beschreibt die Summe von Kontaktkraftbeträgen und den Zugriff auf die zugrunde liegenden Kontaktpunkte und Impulse. [Q20] Im aktuellen Hestia werden außerdem beide Kollisionsseiten als getrennte `ContactLoad` ausgegeben. Würde jede Seite die volle Energie erhalten, wäre sie schon bei einem einfachen Treffer doppelt verfügbar. [H1]

#### B. Ein gemeinsames Reservoir gegen Mehrfachzählung

**Vorschlag:** Kontaktpaare zu einer Kontaktgruppe zusammenfassen, sobald sie mindestens einen dynamischen Körper gemeinsam haben. Verschiedene feste Gelände-Collider verbinden ansonsten unabhängige Ereignisse nicht zu einer Weltgruppe. Jeder dynamische Teilnehmer geht vollständig und genau einmal in die Gruppenbilanz ein. Pro Gruppe und Simulationsschritt wird bei einem neuen tatsächlichen Stoß höchstens ein Energiereservoir gefüllt; Ereignis- und Abstammungskennungen verhindern, dass ein Bodytausch denselben Stoß als neues Ereignis anmeldet.

Als Budget dient der für diesen Stoß abgegrenzte Verlust, bei angenäherten Arbeitswerten ausdrücklich nur ein **geschätztes Verlustbudget**:

```text
available_loss_J = max(0,
    kinetic_energy_before
    + external_work_during_step
    - kinetic_energy_after
    - separately_accounted_nonfracture_losses)

group_budget_J = eta * available_loss_J   // eta in [0, 1], genau einmal
```

Die kinetische Energie enthält Translation **und Rotation**. Die Arbeitsbilanz muss Gravitation, Antriebe, Dämpfung, bewegte kinematische Gegenflächen und gegebenenfalls Wasser berücksichtigen. Ruhekontakt-, Reibungs- und andere Verluste außerhalb des definierten Bruchkanals werden abgezogen; sonst könnte ein kleiner neuer Treffer den Energieverlust eines ganzen Stapels für Bruch freigeben. Am saubersten sind Zustände unmittelbar vor und nach dem Impulsabschnitt; mit nur Vor-/Nach-Tick-Snapshots wird die äußere Arbeit angenähert und der Wert muss als solcher markiert werden. Solverkorrekturen und gespeicherte elastische Energie sind weitere Fehlerquellen. **Diese Bilanz existiert im Export noch nicht.** Ein Diagnosesignal protokolliert unplausible und negative Rohwerte vor dem Begrenzen auf null.

Die Kontaktkandidaten gewichten ausschließlich, wo das begrenzte Budget eingesetzt wird; räumlich identische Patches werden vor der Normalisierung zusammengefasst. Beide Materialseiten teilen es mit nichtnegativen Anteilen, deren Summe höchstens eins ist. Eine bloße Vervielfachung derselben Manifolds erhöht bei unveränderten Körperzuständen somit nicht das Gesamtbudget. Ändert eine Collideraufteilung das tatsächliche Solverergebnis, kann sich auch der gemessene Verlust ändern; völlige Geometrieunabhängigkeit ist damit nicht bewiesen. Ein steifer Treffer gegen eine weiche Wand und ein weiches Bruchstück gegen harten Boden können unterschiedliche Anteile erhalten; die Aufteilung ist zu kalibrieren.

Ein bleibender Ruhekontakt erzeugt kein neues Aufprallereignis. Ein neuer tatsächlicher Stoß darf wieder Energie beitragen, etwa nach Abheben und erneutem Auftreffen. Ein Restbetrag aus einem früheren Stoß wird lediglich für dessen bereits geplante Bruchfortsetzung reserviert; er wird nicht beliebig lange für spätere Ereignisse angespart. Bereits in Rapier dissipierte Energie wird beim Erzeugen der Kinder nicht ein zweites Mal von deren Geschwindigkeit abgezogen.

#### C. Kosten einer zusätzlichen Bruchstufe

Die Bildung neuer Rissflächen benötigt Arbeit; die energetische Betrachtung von Rissbildung hat ihre klassische Grundlage bei Griffith. [Q21] Die folgende konkrete Kostenregel ist dagegen ein **Hestia-Vorschlag**:

```text
fracture_cost_J = G_effective_J_per_m2 * new_crack_area_m2
                 + q_incremental_J_per_kg * newly_processed_mass_kg
```

`G_effective` gilt hier pro neu geöffneter Trennfläche zwischen zwei Teilen und enthält bereits die Konvention für beide entstehenden Oberflächen. Bereits offene Fugen kosten nicht erneut Energie. Der optionale zweite Term beschreibt zusätzliche Zerkleinerungs- oder plastische Arbeit; dieselbe Volumenarbeit darf nicht unbemerkt bei jeder Hierarchiestufe nochmals belastet werden. Für den ersten Prototyp reicht der Flächenterm mit dokumentierter Kalibrierung.

Eine große mögliche Bruchfläche wird also nicht durch denselben Schwellenwert bezahlt wie eine kleine. Ebenso erhält nicht jedes Kind erneut das gesamte `0.5 * m * v²` seines Elternkörpers. Voronoi-Zellen allein liefern keine Brucharbeit: Die Hierarchie benötigt explizite interne Bindungen und deren erhaltene Flächen.

#### D. Echte Hierarchie und örtliche Ausbreitung

Ein möglicher Start ist `grobe Teile → mittlere Teile → feine Teile`, beispielsweise charakteristische Längen um 1 m, 0,5 m und 0,25 m. Die feinste erlaubte Darstellung bleibt durch die 0,125-m-Zellen begrenzt. Diese Längen sind **Entwurfsparameter**, keine gemessenen Idealwerte.

Kinder müssen eine disjunkte und vollständige Unterteilung ihres Elternteils bilden. Neue Seeds werden aus stabilem Objektseed, Eltern-ID und Stufe abgeleitet. Ein global neu gewürfeltes Voronoi-Muster nach jedem Treffer würde alte Fugen, Identitäten und gespeicherten Schaden verändern.

Die Auswahl beginnt an den getroffenen Materialbereichen und wandert über innere Bindungen nach außen. Eine räumliche Priorität aus Entfernung im Material, Auftreffrichtung und Materialübergängen bevorzugt den Kontaktbereich. Entlang bereits leerer Räume gibt es keine automatische Energieübertragung. Ein großes gesundes Reststück bleibt zusammen, wenn nur seine Ecke getroffen wird. Erst wenn das Restbudget weitere Flächen bezahlt, breitet sich der Bruch tiefer aus.

Für ein stark vereinfachtes homogenes Beispiel mit Querschnitt `A` und effektiver Arbeit je geschädigtem Volumen `w` ergibt sich `d_max ≈ E / (w * A)`. Das ist nur eine Dimensions- und Plausibilitätskontrolle. Im eigentlichen Modell bestimmen Bindungsflächen und Hierarchie den Verlauf; der Wert ersetzt keinen Penetrations- oder Wellensolver.

#### Pseudocode für Regel B

```text
after_rapier_step(pre_state, post_state, contacts):
    groups = group_contacts_by_shared_dynamic_bodies(contacts)
    for group in groups_in_stable_order:
        candidates = new_closing_impact_candidates(group, pre_state,
                         episode_registry, inherited_material_lineages)
        if candidates.empty: continue
        candidates = merge_equivalent_contact_patches(candidates)
        E_loss = estimate_or_measure_contact_loss(group, pre_state, post_state)
        E_group = eta * max(0, E_loss)
        receipt = issue_group_receipt_once(group, simulation_step, E_group)
        assign_nonduplicated_shares(receipt, candidates, both_material_sides)
        enqueue_fracture_work_with_persistent_frontier(receipt)

resume_fracture(work, operation_budget):
    if not generations_and_revisions_match(work):
        cancel_uncommitted_reservations_and_preparation(work)
        remap_receipt_to_descendants_without_copying_energy_or_expire(work)
        return Pending

    while operation_budget.available:
        if work.phase == Select:
            node = pop_next_eligible_node(work.persistent_frontier)
            if node.none: return Done
            work.begin_partition(node)             // Cursor bleibt gespeichert
            work.phase = Partition

        if work.phase == Partition:
            resume_partition_preparation(work, operation_budget)
            if work.partition_incomplete: return Pending
            work.cost = cost_of_new_interfaces(work.pending_partition)
            work.phase = Reserve

        if work.phase == Reserve:
            if work.cost > work.receipt.unreserved_energy:
                retain_coarser_topology_and_advance_frontier(work)
                continue
            if not can_admit_estimated_shape_body_and_contact_costs(work):
                defer_without_changing_topology(work)
                return Pending
            work.reservation_token = reserve_energy_once(work.id, work.cost)
            work.admission_token = reserve_admission_once(work.id)
            work.phase = Shapes

        if work.phase == Shapes:
            resume_child_shapes_and_mass(work, operation_budget)
            if not work.ready_for_commit: return Pending
            work.phase = Commit

        if work.phase == Commit:
            if not revisions_and_admission_still_valid(work):
                cancel_uncommitted_reservations_and_revalidate(work)
                return Pending
            atomically:
                set_child_poses_and_velocity_field_from_current_parent(work)
                inherit_episode_ids_and_material_lineage(work.children)
                replace_parent_with_connected_children(work)
                consume_reserved_energy_once(work.reservation_token)
                transfer_remaining_shares_without_copying(work.receipt)
            schedule_child_refinement_no_earlier_than_next_step(work)
            advance_frontier_and_set_phase_Select(work)
```

Partition, Energie- und Kostenreservierung, Colliderbau und Commit haben gespeicherte Phasen und eine stabile Transaktions-ID. Ein Fortsetzen nach unterbrochenem Colliderbau darf weder erneut Energie reservieren noch dieselbe Arbeit nochmals als unbezahlt ablehnen. Beim Bodytausch bleiben Ereignis- und Materialabstammung erhalten; Ruhekontakte werden dadurch nicht neu vergütet. Über alle Aufträge desselben Reservoirs gilt `verbraucht + reserviert + verfallen + frei = ursprünglich zugeteilt`. Übertragene Anteile stehen dem Elternauftrag nicht mehr zur Verfügung. Kinder erhalten `not_before_step = current_step + 1`; auch andere wartende Aufträge müssen diese Sperre beachten.

Nicht bezahlte oder aus Leistungsgründen nicht zugelassene zusätzliche Feinbrüche verändern die Topologie nicht. Schon anderweitig tatsächlich abgetrennte Komponenten fallen nicht unter diese optionale Verfeinerung. Ein Elternkörper mit mehreren bereits unverbundenen Teilen darf nicht zur Kosteneinsparung als künstlich starrer Verbund weitergeführt werden.

#### Zahlenbeispiel, ausdrücklich keine Materialkalibrierung

Ein kompakter Würfel von 1 m³ mit der vorhandenen Steindichte von 2.400 kg/m³ fällt ohne Luftwiderstand 2 m. Seine Energie vor dem Aufprall beträgt `m*g*h = 47.088 J`. Bei angenommenem Rückprallkoeffizienten 0,2 und `eta = 0,25` bleiben im isolierten Normalmodell ungefähr **11.301 J** als Bruchbudget. ([H1], eigene Rechnung)

Für dieses Rechenbeispiel sei `G_effective = 1.000 J/m²` und der Volumenterm null. Eine idealisierte regelmäßige Teilung in acht halbgroße Würfel öffnet 3 m² innere Trennfläche und kostet 3.000 J. Die nächste vollständige Stufe kostet zusätzlich 6.000 J, die folgende weitere 12.000 J. Das Budget würde rechnerisch zwei, aber nicht drei vollständige Stufen erlauben. Ein lokaler Treffer würde in der vorgeschlagenen Regel nur einen Teil dieser Fläche öffnen.

Die Zahl möglicher Teile wächst dabei von 1 auf 8, 64 und 512. Genau deshalb ist ausreichende Energie allein noch keine Freigabe für alle Kinder: Der zulässige räumliche Bereich und die Kosten neuer bewegter Teile begrenzen die tatsächlich ausgeführte Stufe.

### 3.6 Gemeinsamer Ablauf und konkrete Eingriffspunkte

```mermaid
flowchart TD
    A["Zell-, Fugen- oder Laständerung"] --> B["Region und Anker aktualisieren"]
    B --> C["Standprüfung und Lastheuristik"]
    C --> D{"Halt verloren?"}
    D -->|Ja| E["Große zusammenhängende Körper freigeben"]
    D -->|Nein| F["Statische Struktur behalten"]
    E --> G["Rapier-Schritt und Kontakte"]
    G --> H["Gemeinsames Aufprallenergiebudget"]
    H --> I{"Weitere Bruchstufe bezahlbar und zulässig?"}
    I -->|Ja| J["Kinder vorbereiten und atomar einsetzen"]
    J --> B
    I -->|Nein| K["Aktuelle Teile weiter simulieren"]
    K --> G
```

Der ganze Entscheidungsweg bleibt im Rust-Kern des Workers. WebGPU erhält Geometrie- und Transformänderungen; für die Standprüfung sind weder GPU-Readbacks noch Hardware-Raytracing nötig. Das ist ein vorgeschlagener Integrationsweg, kein neuer Benchmark.

| Bestehende Stelle | Notwendige Ergänzung |
|---|---|
| `structure.rs` | Tragbereiche, Anker- und Eigentumsdaten sowie Bindungsquerschnitte an bestehende Fugen und Labels anbinden. |
| `apply_direct_edits` / `release_fragments` | Auslösende Zelländerung und zwingende Freigaben gemeinsam vorbereiten; der heutige direkte Editpfad veröffentlicht die Entfernung bereits vor vollständiger Freigabe. |
| `physics.rs::advance_damage` | Auch reine Fugenänderungen bearbeiten: Der aktuelle frühe Rücksprung bei leerer Liste entfernter Zellen würde sie sonst blockieren. |
| `impact.rs::sample` und `PendingImpact` | Kontaktgruppe, Ereignis-ID, Normale, lokale Trefferlage, Revision und Energiebuchung erhalten; beide Seiten gemeinsam abrechnen. |
| `sprengplatz.rs::FracturePlan` | Flaches Muster um stabile Unterteilungen und nur neu geöffnete Bindungen ergänzen. |
| `prepare_body_impact` / `apply_body_impact` | Fortsetzbare Planung, reservierte Energie und revisionsgeprüften atomaren Wechsel verbinden. |
| `return_body` / `Terrain::insert` / `weld_insert` | Lose Rückführung von tragfähigem Verschweißen unterscheiden; bloß `weld_insert` umzubenennen reicht nicht. |
| `StepReport` | Graphgröße, geprüfte Bindungen, Bruchwellen, zugeteilte/verbrauchte Energie, Wartedauer, neue Körper, Colliderbau und Kontaktkosten ausgeben. |

Die genannten Bestandsstellen wurden im Export gelesen. Insbesondere sind für Bauwerksänderungen und Teile der Körperbruchvorbereitung heute unbegrenzte Deadlines vorhanden. Eine einzige Bruchgeneration pro Tick beseitigt diese Lastspitzen nicht, wenn die Generation selbst sehr groß ist. [H1]

**Überlastvertrag:** Beliebig große sofortige Änderungen, eine harte Körperobergrenze und sofort korrekt fallende unabhängige Teile lassen sich nicht zugleich garantieren. Bei tragender Topologie umfasst die vorbereitete Transaktion bereits die auslösende Zell-/Fugenänderung und alle dadurch zwingenden Eigentumswechsel. Bis zum gemeinsamen Commit bleibt die vorherige physikalische Revision gültig; der Änderungsauftrag ist als ausstehend sichtbar. Eine erst nach bereits veröffentlichter Entfernung gestartete Prüfung erfüllt diesen Vertrag nicht. Passt die notwendige Freigabe grundsätzlich nicht ins Echtzeitbudget, muss Hestia einen ausdrücklich gemeldeten langsameren Simulationsbetrieb oder eine definierte physikalische Vereinfachung zulassen. Optionalen Feinbruch zuerst auszusetzen hilft, löst diesen Grundkonflikt aber nicht für beliebige Eingaben.

## 4. Kostenabschätzung in Rechenzeit und Speicher

### 4.1 Was tatsächlich gemessen wurde

**Archivmessung, nicht neu ausgeführt:** Die zweite Messreihe zu Paket 2.3b enthält drei Wiederholungen und insgesamt 48 Fälle. Ihre SIMD-WASM-SHA256 stimmt mit der im Export enthaltenen Binärdatei überein. [H1]

| Kennzahl | RTX PRO 500 | Arc Pro 140T | Interpretation |
|---|---:|---:|---|
| Haufen 800: erste Überschreitung von 16,7 ms bei bewegten Körpern | 265–269 | 267–274 | Herkunft der zusammenfassenden Zahl „rund 270“. |
| Haufen 800: geringste Körperzahl einer Überschreitung innerhalb desselben Laufs | 156–179 | 173–180 | Die Zahl allein reicht als Lastindikator nicht. |
| Haufen 800: GPU-Bildzeit p95, Median der Wiederholungen | 2,10 ms | 5,03 ms | Rendering kann weiter ungefähr 60 Bilder/s erreichen, während die Simulation langsamer läuft. |
| Haufen 800: Lichtzeit p95, Median | 1,67 ms | 2,60 ms | Dieses GPU-Budget ist keine freie CPU-Reserve für Strukturprüfung. |
| Halle/Turm: kritische Aufprall- und Bruchschritte | zusammen etwa 34–53 ms im Browser | zusammen etwa 34–53 ms im Browser | Auch bei deutlich weniger als 270 Körpern können Vorbereitung und Übergabe teuer sein. |

Der Haufenpfad deaktiviert Aufprallschäden. Seine Körperzahlen dürfen deshalb nicht als bewiesene Reserve für zusätzliche Frakturarbeit verwendet werden. Die Standardlimits im Code betragen 150 wache Körper im Sprengplatz und 240 bei Halle/Turm; „wach“ und die enger definierte Metrik „bewegt“ sind zudem verschiedene Größen. [H1]

### 4.2 Aufwand je Änderung

Definitionen: `D` geänderte Speicherblöcke, `V` tatsächlich untersuchte Zellen, `V_reclassified` durch Knotenneubildung zusätzlich neu zugeordnete Zellen, `N` Strukturknoten, `B` Bindungen im neu zu prüfenden Bereich, `K` Bruchwellen, `P` gelesene Kontaktpunkte, `H` besuchte Hierarchieknoten, `R` neu vorbereitete Starrkörper.

| Arbeit | Aufwand | Was die Schranke nicht einschließt |
|---|---|---|
| Lokale Zell-/Fugenlabels erneuern | ungefähr `O(4096 * D + betroffene Grenzflächen)` | Noch keine Neuzuordnung eines über mehrere Blöcke reichenden Tragbereichs. |
| Geteilte grobe Tragbereiche neu bilden | zusätzlich mindestens `O(V_reclassified)` plus lokale Bindungsarbeit | `V_reclassified` kann weit größer als `4096 * D` sein. |
| Zusammenhang, Ankerabstände und ein Lastdurchlauf | `O(N + B)` | Exakte Neubildung zu grob gewordener Knoten muss vorher erfolgen. |
| Standprüfung mit `K` Bruchwellen | `O(K * (N + B))` zusätzlich zur Geometriearbeit | Ein Kaskadenereignis ist insgesamt nicht garantiert linear. |
| Kontaktgruppen und Energiekandidaten | `O(P)` zuzüglich Gruppierung; Union-Find nahezu linear | Körperdaten und Arbeitsbilanz müssen verfügbar sein. |
| Hierarchieauswahl | `O(H log H)` mit Prioritätsqueue, bei festen Entfernungsbändern näher an `O(H)` | Noch keine Zellzuordnung, Masseneigenschaften oder Collision Shapes. |
| Materialisieren, Teilkomponenten, Masse und Trägheit | mindestens `O(V + lokale Bindungen)` | Voronoi-Suche kann pro Zelle mehrere Kandidaten prüfen. |
| Colliderbau und Einsetzen | `sum(C_shape(child_geometry)) + C_insert(R)` | Für den angepassten Parry-Voxelpfad ist hier keine neue empirische Kostenformel nachgewiesen. |
| Folgende Rapier-Schritte | abhängig von wachen Körpern, Kontaktpaaren, Kontaktpunkten und Collidergeometrie | Die Folgekosten können den Auswahlaufwand deutlich übersteigen. |

**Schlechtester Fall:** Nach dem Entfernen der letzten Stütze muss die gesamte erreichbare Struktur neu klassifiziert werden. Bricht pro Welle nur eine weitere Verbindung, können bis zu `B` Neubewertungen entstehen, also im ungünstigen Fall `O(B * (N + B))`. Eine Begrenzung pro Tick verteilt diese Arbeit, sie beseitigt sie nicht. Eine naive erneute Suche über sämtliche Weltvoxel wäre bei dichten Landschaften entsprechend noch teurer.

### 4.3 Millisekunden: transparentes Rechenmodell

Für die neuen Regeln liegen **keine** Hestia-Messungen vor. Die folgende Tabelle ist eine Kapazitätsrechnung, kein Versprechen für den Core Ultra 7 255H.

Annahmen: kompakte Arraydaten, mittlerer Knotengrad sechs, also ungefähr `B = 3N`; vier äquivalente Durchläufe über Knoten und Bindungen; 25–100 ns je äquivalentem Besuch. Letzteres ist bewusst nur eine angenommene Durchsatzspanne. Eine anders aufgebaute Datenstruktur, Cachefehler, Materialverfeinerung oder teure Vektoroperationen können sie überschreiten.

| Neu geprüfter Graph | Äquivalente Besuche | Reine Grapharbeit aus dieser Annahme |
|---:|---:|---:|
| 256 Knoten, 768 Bindungen | 4.096 | 0,10–0,41 ms |
| 1.000 Knoten, 3.000 Bindungen | 16.000 | 0,40–1,60 ms |
| 10.000 Knoten, 30.000 Bindungen | 160.000 | 4–16 ms |

Ein vollständig neu gelesener 16³-Block kostet bei separat angenommenen 20–100 ns pro Zelle weitere 0,08–0,41 ms. Acht solche Blöcke ergeben 0,66–3,28 ms. Das Modell enthält keine vollständige Voronoi-Neuberechnung, kein Kopieren großer Fragmentlisten, keinen Colliderbau und keine Kosten der neuen Kontakte. Es zeigt vor allem: **Auch eine lineare Methode kann das 16,67-ms-Budget überschreiten, wenn der bearbeitete Bereich groß genug ist.**

**Vorgeschlagener Beginn der Budgetkalibrierung:** höchstens ungefähr 1 ms pro Tick für Standprüfungsarbeit und 1 ms für optionale Bruchplanung reservieren, jeweils nur, wenn die gemessene Restzeit des bestehenden Kerns es zulässt. Kleine Änderungen sollen innerhalb eines bis dreier Simulationsschritte bewertet sein; große Ereignisse bekommen eine messbare Wartedauer. Diese Zahlen sind Ziele für Versuche, keine nachgewiesenen Laufzeiten.

Ein fester Testmodus verwendet reproduzierbare Operationsquoten und feste Qualitätsparameter. Ein adaptiver Laufmodus darf optionale Feinheit reduzieren, muss seine Entscheidungen aber protokollieren. Sonst führt ein anderer Rechner unbemerkt zu einem anderen Bruchbild und Performancevergleiche vermischen Arbeit mit Qualität.

### 4.4 Speicher

**Vorgeschlagene kompakte Anordnung**, noch kein gemessenes Rust-Layout:

| Datensatz | Ansatz | Inhalt / Ausschlüsse |
|---|---:|---|
| Strukturknoten | 64 Byte je Knoten | IDs, Masse, Lage, Zustände und Indizes; keine eigene Kopie aller Voxel. |
| Bindung | 96 Byte je Bindung | Endpunkte, Flächenreferenz, Lage, Normale, Querschnitt, Kapazitäten, Brucharbeit und Zustand. |
| Adjazenz | 8 Byte je Bindung | Zwei u32-Verweise, einer pro Richtung. |
| Last-/Sucharbeit | 64 Byte je Knoten | Kraft und Moment in f64 plus Rang, Cursor-/Queueanteile. |
| Hierarchiemetadaten | ungefähr 32 Byte je Hierarchieknoten | Nur Beziehungen/Indizes; Geometrie und Seeds bei Bedarf. |
| Zellzuordnung im aktiven Bereich | 2–4 Byte je Zelle | Kompakte lokale Referenz oder breitere Eigentums-/Knotenkennung; kein pauschales Weltarray. |

Bei `B = 3N` ergeben allein Graph, Adjazenz und Arbeitsspeicher `128N + 104B = 440N` Byte:

| Knoten | Bindungen | Basisspeicher |
|---:|---:|---:|
| 1.000 | 3.000 | 0,42 MiB |
| 10.000 | 30.000 | 4,20 MiB |
| 16.384 | 49.152 | 6,88 MiB |

Eine Million, genauer 1.048.576, aktive Vollzellen entsprächen bei durchschnittlich 64 Zellen pro Strukturknoten den letzten 16.384 Knoten. Hinzu kämen 2–4 MiB Zellzuordnung sowie Hierarchie, Flächenspannen, Ereignisbuchungen, Arbeitskopien und Reserven. **Etwa 10–18 MiB zusätzlicher Speicher** ist dafür ein Planungsbereich unter günstiger kompakter Organisation, keine Obergrenze. Die Bytesätze setzen Arraydaten und ausgelagerte variable Bereiche voraus; das vollständige Rust-Layout muss vor einer Kapazitätszusage gemessen werden.

Voronoi-Nachbarschaften haben nicht zwingend Grad sechs. Bei Grad zwölf wären allein die Basisdaten für 10.000 Knoten bereits etwa 7,17 MiB. Größere reale Datensätze, Hashmaps oder doppelte Arbeitsstände können das vervielfachen. Bestehende Terrain-, Mesh-, Rapier- und GPU-Daten sind in diesen Zusatzwerten nicht enthalten.

Die vorhandene Sprengplatz-Grundplatte umfasst 8.388.608 Zellen. Ein zusätzlicher u32-Eintrag pro Grundzelle würde dort bereits **32 MiB** belegen. ([H1], eigene Rechnung) Deshalb sind lokale Zuordnung, komprimierte Fundamentports und bedarfsgerechte Graphen wesentlich.

Bei einer vollständigen Hierarchie mit Verzweigung acht ist die Zahl aller Baumknoten ungefähr `8/7` der Blattzahl; die Metadaten sind deshalb beherrschbar. Vollständige Voxelkopien je Ebene kosten dagegen ungefähr `Zellzahl * Ebenenzahl`, und vollständige vorbereitete Collider können das Speichermodell dominieren. Kindergeometrie daher erst bei Bedarf erzeugen und unveränderte Zellbereiche referenzieren.

## 5. Risiken, Fehlfälle und offene Fragen

### 5.1 Wann Regel A falsch auslöst oder einen Einsturz verpasst

| Fall | Möglicher Fehler | Konsequenz für den Entwurf |
|---|---|---|
| Bogen, Fachwerk, geschlossener Rahmen | **Falscher Einsturz:** längere oder gleichrangige Lastwege fehlen im BFS-Modell. | Als bekannte Modellgrenze führen; später gleichrangige Gruppen oder kleinen lokalen Gleichgewichtslöser vergleichen. |
| Zwei weit auseinanderliegende Stützen unter einer Platte | **Zu früher Bruch:** die einfache Momentaufteilung belastet beide Verbindungen ungünstig, obwohl ein günstiges Kräftepaar möglich wäre. | Symmetrische Referenzfälle kalibrieren; keine exakte Lastverteilung behaupten. |
| Dünner Hals innerhalb eines groben Knotens | **Ausbleibender Bruch:** es gibt dort gar keine ausgewertete Verbindung. | Nach Schnitten lokale Knotenteilung erzwingen; exakte Außenpatches allein genügen nicht. |
| Ein Voronoi-Bereich wird durch einen Schnitt zu zwei Inseln | **Künstlicher Halt:** derselbe Labelwert wird als eine Einheit behandelt. | Jede aktuelle Struktur- und Körpergruppe muss zusammenhängend sein. |
| Stütze entfernt, Auswertung verwendet alte Revision | **Falscher Halt oder falscher Bruch.** | Quelle und Commit revisionsprüfen; Änderungen zusammenführen oder Arbeit neu beginnen. |
| Schlafender Schutt wird fest verschweißt | **Ausbleibender Einsturz:** lose Steine bauen dauerhaft zugfeste Brücken. | Eigentum, Auflage und Kohäsion trennen; zunächst auch schlafende Rapier-Körper behalten. |
| Hohe dünne Säule unter Druck | **Ausbleibendes Knicken:** reine Kapazität ohne Geometrieinstabilität überschätzt die Säule. | Schlankheitsheuristik wäre eine weitere Näherung; korrektes Knicken ist nicht Teil der ersten Regel. |
| Verankerter Balkon, dessen Schwerpunkt außerhalb der Standfläche liegt | **Falscher Einsturz bei reinem Standpolygon-Test.** | Zug- und Momentkapazität der Verankerung prüfen. |
| Suche erreicht ungeladenes Gebiet | **Falscher Halt oder unnötiger Einsturz.** | Ergebnis `unknown`, bis gültige Randzusammenfassung oder Nachladen vorliegt. |
| Wasser, Schnee, Wind oder ein aufliegender Körper ändern Last ohne Zelländerung | **Prüfung unterbleibt.** | Last- und Auflageränderungen als eigene Ereignisse registrieren; dieselbe Masse nicht zugleich als Knotenmasse und äußere Last zählen. |

### 5.2 Wann Regel B falsch auslöst oder Bruch verpasst

| Fall | Möglicher Fehler | Gegenmaßnahme / verbleibende Grenze |
|---|---|---|
| Ein Dach trifft acht Gelände-Collider zugleich | **Zu viel Bruch:** isolierte Paarenergien zählen dieselbe Bewegung mehrfach. | Gemeinsames Reservoir über gemeinsam beteiligte dynamische Körper. |
| Vater wird geteilt, Kinder berühren weiter denselben Boden | **Künstliche Bruchkaskade:** neue IDs werden für neue Stöße gehalten. | Ereignis- und Abstammungskennung mitvererben; kurze numerische Trennung reicht nicht als neuer Stoß. |
| Sehr schwerer Körper steht ruhig auf dem Boden | **Falscher Dauerbruch bei Kraftschwelle.** | Annäherung und neu verfügbare Energie verlangen; Eigenlastversagen gehört in Regel A. |
| Zwei Objekte fliegen schnell gemeinsam | **Falscher Bruch bei Weltgeschwindigkeit.** | Relative Kontaktgeschwindigkeit verwenden. |
| Stark rotierender Balken trifft seitlich | **Zu wenig oder falsch verteilter Bruch bei nur translatorischer Energie.** | Kontaktpunktgeschwindigkeit und Weltträgheit berücksichtigen. |
| Streifender Treffer mit Scherwirkung | **Zu wenig Bruch**, wenn ausschließlich Normalenergie zählt. | Tangentialen Anteil später begrenzt aus Reibarbeit ergänzen; nicht pauschal volle tangentiale Energie anrechnen. |
| Intakter Kontakt wurde vollkommen elastisch simuliert | **Kein Bruch**, weil keine Dissipation für das nachgelagerte Modell übrig bleibt. | Material-Restitution konsistent kalibrieren; echte Kopplung von Bruch und Kontaktantwort wäre ein späterer Ausbau. |
| Weicher Boden oder Wasser bremst stark | **Zu viel Bruch**, wenn gesamte verlorene Energie dem festen Körper zugeteilt wird. | Medien- und Materialanteile unterscheiden; Druck-/Schleifarbeit nicht automatisch als neue Bruchfläche werten. |
| Langer Schaft trifft am Ende auf | **Bruch nur nahe dem Ende**, obwohl reale Biegung in der Mitte versagen würde. | Lokale Energieheuristik kann das verfehlen; grobe Impuls-/Spannungsausbreitung wäre gezielt zu vergleichen. |
| Duktile Stahlstruktur | **Unplausibles sprödes Zerbröseln.** | Voronoi-Trennung bildet plastische Biegung und Restverbindungen nicht automatisch ab. |
| Sehr schneller kleiner Körper | **Fehlender Treffer** durch unzureichende zeitliche Kollisionsauflösung. | Passende CCD-/Substep-Konfiguration zuerst sichern; eine Bruchregel repariert keinen ausgelassenen Kontakt. |
| Verschiedene Materialauflösung oder neue Bruchstufe | **Andere Gesamtfestigkeit**, obwohl das Bauteil gleich bleibt. | Neue Flächen, Grenzflächenkonvention und bereits verbrauchte Arbeit über Stufen konsistent halten. |

### 5.3 Zwei besonders relevante Grenzen für Wasser und dichte Landschaften

**Partikel sind nicht automatisch belangloser Staub.** Eine Hestia-Steinzelle mit 0,125 m Kantenlänge und 2.400 kg/m³ hat bereits 4,6875 kg Masse. Die vorhandene Grenze „unter acht Zellen“ kann bis zu sieben Zellen beziehungsweise rund **32,8 kg Stein** in den Partikelpfad schicken. ([H1], eigene Rechnung) Für sichtbare Effekte kann das genügen, für Wasserverdrängung, Auflager und spätere Stapel ist es ein erheblicher Modellverlust. Kosmetischer Staub sollte deshalb vorzugsweise zusätzlich gerendert werden, während relevante Materialmasse eine grobe physikalische Repräsentation behält.

**Große Stücke schonen das Körperbudget, nicht automatisch jedes andere Budget.** Ein einziger riesiger Voxel-Collider kann teuer neu aufgebaut werden, viele Kontakte erzeugen und eine große Mesh-/Lichtaktualisierung auslösen. Darum müssen Datenumfang, Kontaktdichte und Übergabespitzen neben der Körperzahl gemessen werden. Ein zusätzlicher Solver verschiebt diesen Engpass nicht von selbst.

### 5.4 Offene Entscheidungen

1. **Materialziel:** Welche Stoffe sollen spröde brechen, welche zunächst biegen, knicken oder reißen? Die erste Regel ist besonders für Mauerwerk, Stein und kompakte Bauteile geeignet.
2. **Ankervertrag:** Was gilt außerhalb der heutigen Testebene als dauerhaftes Fundament, etwa bei Höhlen, Planeten und frei fliegenden Schiffen?
3. **Rückführung:** Darf Schutt beim Rastern bewusst verschweißen, oder muss lose Auflage erhalten bleiben? Für den hier empfohlenen Eindruck ist Letzteres nötig.
4. **Energiequalität:** Reicht eine kalibrierte Vor-/Nach-Tick-Näherung, oder werden Impulsabschnitt und äußere Arbeit so erfasst, dass das Reservoir besser überprüfbar ist?
5. **Überlast:** Welche Verzögerung großer Änderungen und welche zeitweise Simulationsverlangsamung sind akzeptabel? Eine feste 60-Hz-Schrittweite garantiert keine 60 Schritte je realer Sekunde.
6. **Wiedergabe:** Müssen verschiedene Geräte exakt dieselbe Topologie erzeugen, oder sind protokollierte Qualitätsstufen zulässig? Zeitabhängige Abbruchentscheidungen dürfen diese Frage nicht unbemerkt beantworten.

### 5.5 Gezielter Prüfplan für eine spätere Implementierung

Diese Tests sind **vorgeschlagen, nicht ausgeführt**. Die vorhandenen Playwright-Szenarien Halle, Turm, Haufen und wiederholte Kugeländerungen liefern einen Ausgangspunkt. [H1]

| Prüffall | Fachliches Kriterium | Aufzuzeichnende Größen |
|---|---|---|
| Letzte Stütze weg | Ein zusammenhängender oberer Teil wird dynamisch, bevor optionaler Feinbruch entsteht. | Revision, Eigentumswechsel, Wartezeit, Körperzahl. |
| Sehr schmaler Restquerschnitt | Größere Masse oder größerer Hebelarm erhöht bei gleicher Geometrie die berechnete Auslastung. | Kräfte, Momente, Querschnitt, ausgelöste Fuge. |
| Symmetrische und asymmetrische Zweistützenbrücke | Spiegelung des Falls liefert spiegelbildliche Entscheidungen; Abweichungen dokumentieren. | Lastaufteilung, betroffene Bonds. |
| Frei schwebender Ring | Keine gegenseitige Selbstverankerung, auch bei null Schwerkraft. | Ankerstatus und Komponenten. |
| Gleicher Fall auf einen oder viele Boden-Collider | Gesamt-Bruchbudget bleibt innerhalb derselben physikalischen Obergrenze. | Gruppenzuordnung, Kandidatensumme, Reservoir, Verbrauch. |
| Fallhöhen 0,5 / 2 / 8 m | Bei sonst gleichen idealen Bedingungen wächst die verfügbare Fallenergie im Verhältnis 1:4:16; die endliche Hierarchie darf stufig reagieren. | Vor-/Nachenergie, zugeteilte Joule, neue Fläche, Tiefe. |
| Kind berührt nach Split weiter den Boden | Kein neuer Energiebonus nur wegen neuer Body-ID. | Episode, Abstammung, bereits verbrauchte Energie. |
| Ruhender schwerer Stapel | Kein wiederholter Aufprallbruch allein aus dauernder Normalkraft. | Annäherung, Ereigniszahl, Standlast. |
| Schutt zurückführen, Unterlage entfernen | Trümmer werden nicht zu unendlich festen Brücken und werden bei verlorenem Auflager geweckt. | Eigentumsgruppen, Auflagerzertifikate, Aktivierung. |
| Großes zusammenhängendes Ereignis | Keine ungemeldete Deadline-Ausnahme; Planung, Commit und nächste Physikschritte separat messbar. | p50/p95/p99/Maximum, längste Wartedauer, Simulationszeitfaktor. |

Reine Kernfälle können native und WASM dieselben Seeds und Operationsquoten verwenden. Der Browsernachweis muss in Chrome mit WebGPU und dem realen Worker laufen; Playwright beobachtet tatsächliche Revisionen, Topologie und Renderübergaben. Headless-Softwaregrafik liefert keinen Vergleichswert für den genannten Laptop. Für Performance und Qualität sind identischer Eingangszustand, identische Last, gleicher Bau und protokollierte Qualitätsentscheidungen erforderlich.

**Empfohlene Reihenfolge:** zuerst Anker-/Fugenvertrag und große zusammenhängende Freigabe absichern, danach Standheuristik, anschließend gemeinsames Energiereservoir und lokale Hierarchie. Erst wenn definierte Fehlfälle verbleiben, einen groben Stress- oder Constraintsolver als gezielten Vergleich hinzunehmen.

## 6. Quellenliste mit Links

Alle Webquellen wurden für diesen Bericht am 30. November 2026 recherchiert. Veröffentlichungsstand und Aussageumfang sind getrennt angegeben. Community-Wikis und fremde Nachbauten dienten gegebenenfalls als Suchhinweise, nicht als technische Belege.

### Spiele und Entwicklerberichte

- **Q01:** Dennis Gustafsson, *Software Engineering Daily*, Folge 1772, veröffentlicht 2. Januar 2025. [Offizielles Interviewtranskript][Q01]. Fehlende allgemeine Strukturintegrität: 10:50–11:47; einzelne Gebäudeteile mit Joints: 22:06; Zusammenhangssuche: 22:48. Aussagen direkt vom Entwickler, zeitlich begrenzt auf das Interview.
- **Q02:** Tuxedo Labs, [offizielle Teardown-Scripting-API][Q02], aufgerufene Fassung 2.2.0. Abschnitte zu Body, Shape und `SplitShape`. API-Verträge, keine Offenlegung sämtlicher interner Algorithmen.
- **Q03:** Gazz, Fun Pimps Staff, [*Drawbridge collapsing in A18*, Beitrag 4][Q03], 17. Oktober 2019. Direkte Entwicklerantwort zu Masse, seitlicher Befestigung und Auflage. Der Direktabruf lieferte 403; der Suchindex gab den eindeutig zugeordneten Beitrag samt Autor und Datum wieder. Historischer Alpha-18-Beleg.
- **Q04:** Gazz, Fun Pimps Staff, [*Metal Trussing*, Beitrag 7][Q04], 25. Februar 2019. Bestätigung, dass Alpha 17 Masse/SI in Blockdaten ausweist. Die ausführlichen Tragregeln anderer Beiträge dieses Threads werden ausdrücklich nicht Gazz zugeschrieben.
- **Q05:** Marek Rosa, [*Medieval Engineers*][Q05], 13. Januar 2015, Abschnitt zur Entwicklung. Eigener SI-Algorithmus plus Havok Destruction; keine veröffentlichten Solvergleichungen.
- **Q06:** Keen Software House, [*Medieval Engineers: Features*][Q06], Abschnitte „Structural integrity / Destruction“ und „Multiple construction types“. Qualitative Tragregeln sowie Übergang von statischen Konstruktionen zu dynamischen Bruchstücken.
- **Q07:** Eric Arnold, Volition, [*Living in a Stressful World: Real-time Stress Calculation for Destroyable Environments*, GDC 2011][Q07]. Originalfolien im offiziell verlinkten frei zugänglichen Video visuell geprüft: etwa 07:00 Budget, 09:00–16:00 Schichten/Lasten, 18:00 Warteliste. Spätere Erweiterungen und historische Kosten sind kein Hestia-Benchmark.
- **Q08:** Rick White, Volition, [direktes Interview bei Destructoid][Q08], 14. Mai 2009. Physische Schadenseinflüsse; keine konkrete Energie- oder Bruchtiefenformel.
- **Q09:** Johannes Knop, Randwerk, [*Breaking the results in ABRISS: build to destroy*][Q09], direktes Entwicklerinterview bei Game Developer, 7. März 2022. Standardphysik, aktive Unterteilung, Stellvertreter und GPU-Partikel.
- **Q10:** Måns Isaksson, Embark, [*Engineering Mayhem: Technical Deep-Dive into Environmental Destruction in THE FINALS*, GDC 2024][Q10]. Originalfolien und englische Untertitel geprüft: 11:00 Solver, 12:30 Lastanteile, 13:00 Baseline, 15:30–17:00 Vereinfachungen. Die separate PDF war nicht abrufbar.
- **Q11:** Elliot Forslund, [*Optimising 3D object destruction tools for improved performance and designer efficiency in video game development*][Q11], Bachelorarbeit, Blekinge Institute of Technology, Juni 2023, bei Embark entstanden. Kapitel 2.4.4 und 2.4.6, gedruckte Seiten 8–10. PDF lokal gelesen; Werkzeug-/Baking-Zeiten nicht als Laufzeitwerte verwendet.
- **Q12:** Adrian Björkerud, Embark, [*Making the Procedural Buildings of THE FINALS Using Houdini*][Q12], SideFX, 11. Februar 2026. Primärdarstellung der Asset- und Frakturvorbereitung.
- **Q13:** Embark, [*Season 8: Game Time*][Q13], 10. September 2025, Abschnitte „Smooth Destruction“ und „Kyoto Upgrades“. Belegt weiterentwickelte Aufprallketten und zusammenhängende Trümmer, keine konkrete Energiegleichung.
- **Q17:** Tuxedo Labs, [offizielle Teardown-Modding-Anleitung][Q17]. Hinweise zu Flächenverbindung und problematischen kleinen Einschlüssen; qualitativer Geometrievertrag.
- **Q22:** Embark, [*PRIME TIME*][Q22], 20. Oktober 2026, Abschnitt „Dynamism | Destruction Overhaul“. Offizieller Nachweis weiterer Kollapsformen; keine Offenlegung des geänderten Solvers.

### Bibliotheken und mechanische Grundlagen

- **Q14:** NVIDIA, [*Stress Solver (NvBlastExtStress)*][Q14], geprüfte Dokumentation 5.0.6. Iterative Bindungslasten, Randbedingungen, dynamische Körper und Iterationskosten.
- **Q15:** NVIDIA, [*Blast Introduction*][Q15], Dokumentation 5.0.6. Chunkhierarchie, Supportgraph, World-Bonds, Inselbildung und untergeordnete Chunks.
- **Q16:** NVIDIA, [*ExtStressSolverSettings*][Q16]. Getrennte Spannungsgrenzen und ausdrücklich eingeschränkte Graphreduktion. Versionsbezogene Dokumentation, keine Aussage zur Leistungsfähigkeit eines eigenen WASM-Ports.
- **Q18:** NVIDIA, [*Low Level API (NvBlast)*][Q18]. Abgrenzung von Zerstörungslogik, Kollisionsgeometrie und Physikintegration.
- **Q19:** David Baraff, [*Rigid Body Simulation II: Nonpenetration Constraints*][Q19], SIGGRAPH-Kursnotizen 1997, insbesondere Abschnitt 8 und Gleichung 8–18. Primärgrundlage für Kontaktgeschwindigkeit und Effektivmasse; keine Quelle für die hier entworfene Hestia-Frakturregel.
- **Q20:** Dimforge, [*Rapier: Advanced collision detection*][Q20], offizielle Rust-Dokumentation. Kontaktpaare, Manifolds, Kontaktimpulse und Kraftmeldungen. Die aktuellen Web-APIs wurden nicht ungeprüft mit den angepassten lokalen Hestia-Abhängigkeiten gleichgesetzt.
- **Q21:** A. A. Griffith, [*The Phenomena of Rupture and Flow in Solids*][Q21], 1921, insbesondere Abschnitt 2; Originalaufsatz als Hochschul-PDF. Grundlage der energetischen Betrachtung neuer Rissflächen. Die konkrete Kombination mit Zerkleinerungsarbeit, Kontaktreservoir und Hierarchie in diesem Bericht ist eigener Entwurf.

### Hestia-Export und lokale Nachweise

**H1:** [Bereitgestellter Gesamtexport bis Paket 2.3b][H1]. Archiv-SHA256:

```text
7cdca74f6a9d1859e9564d1f73a5c16f8da9b9e205de7a706dd3421375207d6f
```

Besonders relevante Pfade **innerhalb des Archivs**:

| Beleg | Archivpfad |
|---|---|
| Herkunft / Stand | `LIESMICH.txt` |
| Kern und Abhängigkeiten | `engine/hestia-core/Cargo.toml`, `engine/hestia-core/Cargo.lock` |
| Materialdaten | `engine/hestia-core/materials.json`, `engine/hestia-core/src/material.rs` |
| Fugen, Zusammenhang, y=0-Anker | `engine/hestia-core/src/structure.rs` |
| Aufprallmessung | `engine/hestia-core/src/impact.rs` |
| Voronoi-Muster | `engine/hestia-core/src/sprengplatz.rs` |
| Masse und Trägheit | `engine/hestia-core/src/fragment.rs` |
| Übergabe, Limits, Rückführung | `engine/hestia-core/src/physics.rs`, `engine/hestia-core/src/retirement.rs` |
| Worker und Darstellung | `apps/weltraum-browser/src/engine-v2/simulation.worker.ts`, `protocol.ts`, `index.ts` |
| Paketbericht | `docs/hestia/engine-v2/phase-2/2.3b/BERICHT.md` |
| Ausgewertete Messreihe | `docs/hestia/engine-v2/phase-2/2.3b/paket-23b-02/raw.json` |

Die Messreihe nennt Commit `08c57483431a94d2bc2aa33746f6233126525740` plus Arbeitsbaumstatus. Die Übereinstimmung der Mess-Binärdatei mit dem Export wurde über die SIMD-WASM-SHA256 `769b2f708767e429328525a5732a192e31780136e69ee2a55d57ddd228269a64` geprüft. Das ist keine Behauptung, sämtliche Messungen seien auf einem sauberen Git-Commit erfolgt. Die lokalen Cargo-Pfadabhängigkeiten unter `handoff/` fehlen im Export; ein vollständiger Neubau aus dieser ZIP wurde nicht vorgenommen.

[Q01]: https://softwareengineeringdaily.com/wp-content/uploads/2024/12/SED1772-Teardown.txt
[Q02]: https://teardowngame.com/modding/api.html
[Q03]: https://community.thefunpimps.com/threads/drawbridge-collapsing-in-a18.14914/
[Q04]: https://community.thefunpimps.com/threads/metal-trussing.12178/
[Q05]: https://blog.marekrosa.org/2015/01/medieval-engineers_22/
[Q06]: https://www.medievalengineers.com/features/
[Q07]: https://gdcvault.com/play/1014658/Living-in-a-Stressful-World
[Q08]: https://www.destructoid.com/interview-rick-white-producer-of-red-faction-guerrilla/
[Q09]: https://www.gamedeveloper.com/design/breaking-results-abriss-build-destroy
[Q10]: https://gdcvault.com/play/1034280/Engineering-Mayhem-Technical-Deep-Dive
[Q11]: https://www.diva-portal.org/smash/get/diva2:1776335/FULLTEXT02.pdf
[Q12]: https://www.sidefx.com/community/making-the-procedural-buildings-of-the-finals-using-houdini/
[Q13]: https://www.reachthefinals.com/patchnotes/800
[Q14]: https://docs.omniverse.nvidia.com/kit/docs/blast-sdk/latest/docs/api/extensions/ext_stress.html
[Q15]: https://nvidia-omniverse.github.io/PhysX/blast/docs/api/introduction.html
[Q16]: https://nvidia-omniverse.github.io/PhysX/blast/_build/docs/blast-sdk/latest/struct_nv_1_1_blast_1_1_ext_stress_solver_settings.html
[Q17]: https://www.teardowngame.com/modding/
[Q18]: https://docs.omniverse.nvidia.com/kit/docs/blast-sdk/latest/docs/api/api_ll_users_guide.html
[Q19]: https://www.cs.cmu.edu/~baraff/sigcourse/notesd2.pdf
[Q20]: https://rapier.rs/docs/user_guides/rust/advanced_collision_detection/
[Q21]: https://mbarkey.eng.ua.edu/courses/AEM644/Griffith1921fracture.pdf
[Q22]: https://www.reachthefinals.com/patchnotes/12-00
[H1]: https://chatgpt.com/library?file_id=libfile_fde3_f-35163a9666188191ba6c646a64dc6c4d_85d48a295cd48191910a57a5794afbfb&account_id=personal
