# Auftrag „Welt, Wetter und Wasser" (Planer, 11.12.2026, zweite Fassung)

Auftrag für einen zweiten lokalen Agenten (Stärke: Weltgestaltung, Simulation, 3D, Aussehen). Er läuft parallel zum Kernagenten mit dem Auftrag `AUFTRAG_Uebernahme_Tempo_und_Ruhe.md`. Die erste Fassung (Wetter nur als Bild) ist auf Wunsch des Eigentümers ersetzt: Wetter und Wasser sind echte Simulation. Der Text im Block ist zum Kopieren gedacht.

```text
AUFTRAG · Hestia Engine V2 · „Welt, Wetter und Wasser"
Vom Planer, 11.12.2026. Für einen lokalen Agenten auf dem Tischrechner (Ryzen 9 7950X3D, RX 7900 XTX).

Du baust die Umwelt der Engine: Wetter, Wind, Luft (Nebel, Rauch, Staub), Regen, Nässe, Schnee und Wasser als echte Simulation, dazu Gelände, Pflanzen, Himmel, Licht und Wetter im Bild so, dass es neben den Zielbildern des Eigentümers besteht. Ein zweiter Agent arbeitet gleichzeitig am Rechenkern (Physik, Zerstörung, Tempo). Ihr arbeitet in getrennten Dateien. Mit dem Eigentümer sprichst du Deutsch, in einfacher Sprache.


1. WORUM ES GEHT

Ziel des Eigentümers: eine Voxel-Engine auf dem Stand der Technik. Zerstörung wie in Teardown, dazu Wasser, das in neue Löcher fließt, und vollständiges Wetter mit Wirkung auf Gelände und Pflanzen. Wetter und Wasser folgen festen physikalischen Regeln und laufen auf jedem Rechner gleich ab. Kein Gameplay, es ist ein Engine-Test.

Heute: Wasser ist eine flache Fläche im Bild, Wolken sind gemalt, Nebel ist Entfernungsdunst, Wetter und Wind gibt es nicht. Zu Wetter, Wind, Luft, Regen, Wasser, Nebel, Wolken, Licht, Pflanzen und Biomen liegen geprüfte Rechenversuche und feste Entscheidungen vor (Abschnitt 4). Eingebaut ist nichts davon. Deine Arbeit ist der Einbau auf dieser Grundlage, nicht eine neue Recherche.

Dein Auftrag, in dieser Reihenfolge der Wichtigkeit:
  1. Wasser als Simulation: fließt, füllt Krater und Löcher, die durch Zerstörung entstehen, sammelt sich aus Regen, läuft ab, steht still, wenn es ruht.
  2. Wetter als Simulation: ein Wetterfeld steuert Bewölkung, Regen, Wind, Nebel, Gewitter, Temperatur und Schnee; Tageszeit mit wandernder Sonne.
  3. Luft als Simulation: Wind um Gebäude mit Windschatten, Nebel, der Räume nicht füllt, Rauch und Staub aus Zerstörung, Explosionen verdrängen Nebel und Rauch.
  4. Regen, Nässe, Schnee als Simulation: Regenschatten, nasse Flächen, Pfützen und Abfluss ins Wasser, Schneeauflage und Schmelze.
  5. Alles sichtbar und schön: Küste nach Zielbild, Wasser, volumetrische Wolken, volumetrischer Nebel, Regen, Gewitter, Wind in Pflanzen, Schnee; dazu die Wüste als zweites Biom.
Bei allem bleibt die Welt eine Voxelwelt: sichtbare Würfel im Raster, keine glatten Schrägen.


2. DAS PROJEKT IN KÜRZE

- Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst AGENTS.md; die Regeln dort gelten.
- Engine: Browser, TypeScript, WebGPU (WGSL) unter apps/weltraum-browser/src/engine-v2/. Rechenkern in Rust als WASM in einem Worker (engine/hestia-core, mit Rapier-Physik). Er ist die Wahrheit über feste Zellen, Bruchstücke und losen Schutt. Fester Takt 60 Schritte je Sekunde, Zellen 0,125 m, Pflanzen im Raster 3,125 cm. Die Lagune hat 1 km Sichtweite und einen zerstörbaren Kern von 64 m.
- Entscheidungen des Eigentümers, die für dich gelten:
  E9: Was passiert, ist auf jedem Rechner gleich (Weltwahrheit, ganze Zahlen, feste Reihenfolge). Wie es aussieht, darf jeder Rechner selbst entscheiden. Wasserstand je Zelle, Nässe, Schnee, Rauchmenge, Wind sind Weltwahrheit; Wellen, Gischt, Regentropfen im Bild, Wolkenform im Bild sind Darstellung.
  E10: Später Mehrspieler ohne Rechenserver. Deshalb: bitgleich auf allen Rechnern, Zustand speicher- und ladbar, Arbeit in festen Portionen.
  E6/D8: Qualitätsstufen in der Darstellung nach gemessener Grafikkartenzeit; die Simulation ist in allen Stufen gleich.
- Wichtige Darstellungsdateien (Stand der Bildlinie): lagoonScene.ts, lagoonTerrain.ts, lagoonLandscape.ts, lagoonRocks.ts, lagoonPlants.ts, lagoonPlantModels.ts, lagoonSky.ts, lagoonShaders.ts, lagoonQuality.ts, landscapeShadows.ts, voxelLighting.ts, biomeAppearance.ts, colorSpace.ts, displayTransform.ts, particles.ts, renderer.ts, shaders.ts, terrains/sites.json (Farben, Licht, Dunst, Kameras je Standort), terrains/lagune-*, terrains/wueste-*.
- Rollen: Der Planer (in der Cloud) schreibt Aufträge und prüft Lieferungen gegen Rohdaten und eigene Läufe. Er führt docs/hestia/engine-v2/STAND.md auf dem Branch docs/hestia-engine-v2-stand. Du lieferst Branch, Bericht, Bilder und Messdaten.


3. AUFBAU: EIN EIGENER UMWELT-KERN NEBEN DEM RECHENKERN

Damit ihr euch nicht in die Quere kommt und die Zeitmessungen des Kernagenten sauber bleiben:
- Du baust einen eigenen Rust-Baustein engine/hestia-umwelt/ (eigene Crate, ganze Zahlen, keine Gleitkommazahlen in der Weltwahrheit, keine Abhängigkeit von Rapier). Er läuft als eigenes WASM in einem eigenen Worker (apps/weltraum-browser/src/engine-v2/umwelt/umwelt.worker.ts).
- Eingaben je Schritt: die Schrittnummer und die Zelländerungen des Rechenkerns (fest, lose, leer, mit Stoff). Diese Änderungen kommen schon heute je Schritt beim Hauptfaden an (Feld changes in der Worker-Meldung, protocol.ts); leite sie an deinen Worker weiter. Dazu der Startzustand des Geländes je Standort und die Wetterbefehle. Der Umwelt-Schritt N rechnet nach dem Kern-Schritt N, nie mit Daten aus der Zukunft.
- Ausgaben: Wasser, Nässe, Schnee, Luftfelder und Wetterzustand für die Darstellung, ein Schrittbericht mit Arbeit, Zeit und Bilanzen, eine Prüfsumme der Umwelt.
- Rückwirkungen auf den Rechenkern (Auftrieb von Trümmern, Wind auf Körper, Wasser schwemmt Schutt, Blitz trifft Baum) baust du in diesem Auftrag nicht ein. Du schreibst dafür einen Kopplungsvertrag (welche Daten, welche Reihenfolge, welche Einheiten) mit Prüfcode in deiner Crate. Der Einbau in den Rechenkern ist ein Folgeauftrag, sobald der Kernagent geliefert hat.
- Arbeitsbudget: Die Umwelt hat ein eigenes, festes Budget in Arbeitseinheiten je Schritt (Entscheidungen hängen nie von gemessener Zeit ab). Ziel auf dem Tischrechner: Umwelt-Schritt im Mittel höchstens 1,5 ms, keiner über 4 ms. Große Ereignisse (Explosion, Windwechsel, Abriss, Dammbruch) werden in Portionen verteilt, mit Alter im Bericht, nichts wartet ohne Grenze.
- Wasser außerhalb des 64-m-Kerns ist ein fester Meeresspiegel als Rand; innerhalb des Kerns wird es simuliert. Außerhalb des Kerns gelten Wetter und Darstellung.


4. VORHANDENE RECHERCHE UND FESTLEGUNGEN: ZUERST LESEN, NICHTS DOPPELT BAUEN

Zu fast allem in diesem Auftrag gibt es schon Entscheidungen des Eigentümers, Rechenversuche und Bewertungen des Planers. Sie haben Wochen gekostet. Pflicht:
- Vor jeder Stufe liest du die unten genannten Pakete dieser Stufe und das Urteil des Planers dazu (STAND.md auf Branch docs/hestia-engine-v2-stand: Abschnitt 1 für Entscheidungen, Abschnitt 6 für Urteile). Du baust auf dem auf, was dort „übernehmen" heißt. Was dort als Mangel oder „nicht übernehmen" steht, wiederholst du nicht. Was dort „offen" heißt, ist deine Aufgabe.
- Keine eigene neue Recherche zu einem Thema, das hier steht. Weichst du von einem Paket ab, dann nur mit Grund und Zahl (eigene Messung oder Gegenbeispiel).
- Im Bericht eine Tabelle „Paket → übernommen / geändert / verworfen, mit Grund". Jedes Paket aus dieser Liste kommt darin vor.
- Vier Lieferungen hat der Planer noch nicht bewertet: Wetterfeld_3/, Luftraster_Portionen/, Luftraster_Windschatten/, Regen_3/. Bevor du sie nutzt, prüfst du sie selbst: nachrechnen, Prüfsummen vergleichen, zwei eigene Grenzfälle. Kurzes Urteil in den Bericht.
- Fundort, wenn nicht anders genannt: Branch research/hestia-reports-2026-12-01, Hauptordner. Archive sind Fremddaten: in einen leeren Ordner entpacken, nichts ungelesen ausführen. Python-Proben sind Referenzen; deine Weltwahrheit baust du in Rust mit ganzen Zahlen und prüfst sie gegen die Referenz.

a) Festlegungen, die gelten (STAND.md, Abschnitt 1 und 2)
- E1 bis E10 und D1 bis D8 (wichtig für dich: E2 kleinste Simulationszelle 0,125 m, E6 und D8 Qualitätsstufen, E9 Weltwahrheit gegen Aussehen, E10 Mehrspieler-Folgen: bitgleich, speichern und laden, ein Kern von 64 m als Einheit der Zuständigkeit).
- Gemeinsames Oberflächenbudget (Hestia_V2_Gemeinsames_Oberflaechenbudget_64m_1km_2026-11-30.md): feiner Bereich 64 m, fünf Stufen 0,125 bis 2 m bis 1.024 m. Speichergrenzen gelten je Auflösung (Befund Bildhalt 3), nicht pauschal.
- Mengeneinheit: eine Zelle fasst 16.711.680 Volumenteile (Welt-Vertrag der Schuttprobe, STAND.md Abschnitt 6). Der alte Widerspruch 255 gegen 65.536 ist damit entschieden. Feste Zelle enthält nichts anderes; loser Schutt und Wasser teilen den Raum.
- Messregeln: schlechteste Sekunde, längster Schritt, Grafikkartenzeit in ms; nie zwei Messläufe gleichzeitig; Bildtakt nur an echtem Bildschirm.

b) Wind (Stufe 4 und 5)
- Luftraster_Wind/ (Luftraster 2): Windversuch um Hindernisse und Druckstoß. Übernehmen: die sechs Messorte für Windschatten. Nicht übernehmen: seine grobe Belegung; es gilt die aus Luftraster 1.
- Luftraster_Windkarte/ (Luftraster 4): Wind als Potentialkarte, zwei Karten mit Überblendung über 60 Schritte, nicht in jedem Schritt neu gelöst. Liefert ruhige Innenräume und Bündelung in Gassen, aber keinen Windschatten.
- Luftraster_Windschatten/ (Luftraster 6, noch nicht bewertet): Windschatten als eigene billige Regel auf der Karte, an denselben sechs Messorten. Erst prüfen (siehe oben), dann Grundlage für Abnahme D.
- Großräumiger Wind kommt aus dem Wetterfeld (Außenwert am offenen Rand des Luftrasters), nicht aus einer zweiten Quelle.
- Pflanzen im Wind: Hestia_Windraster_V5_01_Code_Modelle_Daten.zip und _02_GIFs.zip. Verfahren B (Teile verschieben plus schichtweise Scherung) ist die Grundlage, aber mit einer einzigen Rundung am Ende statt an jedem Glied der Elternkette (sonst springt ein Baum bis 25 cm je Bild). Elternkette je Baum auf dem Prozessor oder im Rechenshader, nur der letzte ganzzahlige Schritt im Zeichenshader. Verfahren A scheidet aus (Lücken bis 37,5 cm). Die Verstärkung ist geeicht, nicht physikalisch; die Mehrflächen (171 bis 535 %) selbst nachzählen und in die Grafikkartenzeit einrechnen.
- Teile je Pflanze: Hestia_V4_01_Modelle_Generator.zip und die Nachträge 4.1: 160 Modelle mit 1.529 Teilen, je Teil Elternteil, Drehpunkt, Zellzahl, Stoff, Windfläche. Teile V3 ist darin enthalten und überholt.
- Vorberechnete Windfolgen (Hestia_V4_02_Windfolgen.zip, V4_Nachtrag_02 bis 04): als Datenformat brauchbar, als Bewegung nicht (ruckelt oder kaum sichtbar, Wind wiederholt sich alle 4 s aus einer Richtung). Keine weiteren Folgen bauen; die Bewegung entsteht in der Engine aus dem Wind des Luftrasters.
- Bruch von Ästen und Wind auf Körper sind Rechenkern, also nur Kopplungsvertrag (Stufe 7).

c) Luft: Nebel, Rauch, Staub, Explosion (Stufe 4)
- Luftraster_Rauch/ (Luftraster 1): Belegung mit Luftteilen je 0,5-m-Zelle, Öffnungen ab 0,25 m offen, Wände 0,125 m dicht. Gilt für das ganze Luftraster.
- Luftraster_Explosion/ (Luftraster 3): Explosion als Gasvolumen, das Rauch und Nebel verdrängt und danach zuläuft; Rauchgranate mit schneller Entfaltung. Zu verbessern laut Planer: verdrängte Menge über mehrere Schichten verteilen (Dichtedeckel), Front rund statt rautenförmig.
- Luftraster_Portionen/ (Luftraster 5, noch nicht bewertet): Ereignisarbeit in Portionen. Keine der früheren Proben hielt ein festes Schrittbudget; das ist hier zu lösen.
- Datenvertrag des Luftrasters: STAND.md Abschnitt 6, „Was der Planer aus den beiden Luftraster-Versuchen zieht" (1 bis 5) und „… aus den vier Lieferungen vom 03.12. zieht" (1 bis 6). Reihenfolge je Schritt: Ereignisse, Windportion mit Überblendung, Windtransport, Ausgleich, Zerfall, Randkonto. Kosten in besuchten Verbindungen, nicht in ms. Gleichmäßiger Nebel wird nicht transportiert, gespeichert wird nur die Abweichung vom Hintergrund.
- Hestia_Nebel_Wolken_Bericht_2026-12-01.md und _Paket_2026-12-01.zip: übernehmen die Rechenregeln (Abschnittsformel, Vorzeichen der Streufunktion, Zusammenfassen von Dichten), Speicherrechnung, eine gemeinsame Sonne, Schattenkarten in Generationen erneuert, Wolken blockig in Stufen von 8 bis 32 m mit dem Wind. Bekannte Mängel, die du nicht wiederholst: Nebel kennt keine Wände und füllt Räume; Umgebungslicht im Nebel ohne Verdeckung; Lichtlecks durch Sonnenkarten-Texel von 1,56 m bei 0,25-m-Wänden; Nebel endet bei 256 m ohne Übergang bis 1 km; Wolkenschatten nur 250 m grob; Rauschen ohne zeitliche Glättung; harte Kante am Wolkenkasten. Alle Zeiten darin sind geraten: zuerst ein kleiner Versuch auf der Grafikkarte.
- Hestia_V2_Explosionen_Werkzeuge_Bericht_2026-12-01.md: Krater und Druckwelle auf Körper sind Rechenkern, nicht dein Thema. Für dich: Gasvolumen und Staubquelle einer Explosion; im Kopplungsvertrag die Druckwelle als Eingang ins Luftraster vorsehen.
- Hestia_Feuer_Rauch_Referenz_2026-12-01.zip: Feuer ist das späteste Kernthema, nicht in diesem Auftrag. Aber der Datenvertrag des Luftrasters lässt Platz für weitere Stoffe und Wärme (die Referenz führt sechs: Sauerstoff, Stickstoff, Brenngas, Kohlendioxid, Wasserdampf, Ruß), damit Feuer später ohne Umbau dazukommt. Die Lehre daraus: Wände zwischen Luftzellen dürfen die Rechnung nie abbrechen lassen.

d) Wetter und Tageszeit (Stufe 3)
- Wetterfeld/, Wetterfeld_2/, Wetterfeld_3/ (3 noch nicht bewertet): Wetter als reine Funktion aus Modellversion, Startwert, Spielzeit und sortierter Befehlsliste; sieben Werte je 250-m-Zelle; Klimaprofile; runde Eingriffe. Übernehmen. Offen: mehrtägige Wetterlagen über dem Schauerrauschen (Schwelle und Bewölkung verschieben sich über Tage), Knicke auf den Gitterlinien; Abnahme auch über die Zeitstruktur (Regenereignisse je Tag, längste Trockenzeit, Dauer).
- Hestia_Engine_V2_Wetter_Entwurf_2026-11-30.md: vorhandenes Wetterfeld als Antrieb, 4.096 Säulen, höchstens 32 Gewitterzellen. Übernehmen; das Budget von 1 ms darin ist eine Annahme.
- Wetterfeld muss weit über die Sichtweite reichen (Wolkenschatten bei tiefer Sonne bis 11 km versetzt).

e) Regen, Nässe, Schnee (Stufe 5)
- Regen/, Regen_2/, Regen_3/ (3 noch nicht bewertet): Regenschatten mit vier Teilstrahlen, Wandtreffer und Neigungen, Nässe als Film mit exakter Bilanz (Einheit 1/32 µl), Mulden, örtliche Erneuerung nach Abriss, verteilte Arbeit. Offen: Windwechsel; Lösung laut Planer: wenige feste Regenrichtungen vorhalten und überblenden, keine freie Neigung.
- Schnee: dazu gibt es keine Recherche. Das ist echte Neuarbeit; baue ihn auf denselben Film- und Bilanzregeln wie die Nässe.

f) Wasser (Stufe 2)
- Hestia_Wasser_Prototyp_2026-11-30.zip: Rohrmodell mit exakter Mengenerhaltung und Schlafen ruhender Bereiche, 9 Tests beim Planer bestanden. Übernehmen. Mangel: nur eine Wassersäule je Spalte; du brauchst mehrere Schichten (Höhlen, Räume, Überhänge).
- Schuttschicht (STAND.md Abschnitt 6, „Schuttschicht" und zweite Runde): loses Material mit Füllständen; teilt den Raum mit Wasser. Das Verdrängen baust du über die Kernänderungen ein, nicht durch eigene Schuttrechnung.

g) Licht, Himmel, Farben (Stufe 1 und alle Bildstufen)
- Farben_Tonwertkurve/: Kurve „PBR Neutral" für das Produkt. Stofffarben/: Farbsatz für Wüste und Stadt.
- Hestia_Lichtstufen_WebGPU_Nativ_2026-11-30.md: Stufen L0 bis L4, Sonden für indirektes Licht; Kosten sind Schätzungen.
- Strahlenlicht und Referenzbild (fünf Archive: Hestia_Bilder_und_Bericht.zip mit dem Bericht, Hestia_HDR_Referenz.zip, Hestia_HDR_1_2_4spp.zip, Hestia_HDR_Direkt_und_512.zip, Hestia_Quellen_und_Szene.zip): Referenzbild der Lagune durch Pfadverfolgung; Rückstrahllicht macht in Schatten 43 % der Helligkeit aus und ist wärmer. Nutze es als Maßstab für Licht und Schatten. Übernehmen: die acht Regeln für Explosionen und Wind (Bild, Stoff, Strahlstruktur und Lage aus demselben Stand; neue Flächen sofort mit direktem Licht; bei Wind kommen Bild und Strahlgeometrie aus derselben Stellung; fehlende Geometrie meldet nie freie Sicht).
- Lichtversuch vom 01.12. (nur gelesen, nicht nachprüfbar; STAND.md Abschnitt 6): Strahlen je Bildpunkt in halber Auflösung waren am genauesten; Sonden mit 4 m Abstand lecken in geschlossene Räume. Fallen: Sonne nicht doppelt über Sonden eintragen; räumlicher Filter verwischt Sonnenschatten.
- Hestia_Engine_V2_Fernsicht_WebGPU_2026-11-30.md: feiner Bereich 64 m, Auswahl nach Pixelfehler, Schattenkaskaden für die Ferne.
- Hestia_WebGPU_Stand_2026-12-01.md: was in Chrome ohne Schalter geht (rgba16float, Ausgabe mit großem Helligkeitsumfang, Zeitstempel 100 µs) und was nur mit Abfrage und Ausweichweg (shader-f16, subgroups). Hersteller-Hochskalierung und Hardware-Strahlen gibt es im Browser nicht.

h) Gelände, Pflanzen, Biome (Stufe 1 und 6)
- Hestia_Terrain_Revision_2_2026-11-30.zip: niedrige Inseln (Gipfel 25,5 bis 29,5 m), Stufen 0,5 bis 1,5 m, breite Sandbänke, gewundener Fluss, drei Ausschnitte 64 × 64 m. Passt im Maßstab zur Lagune. Nicht übernehmen: regelmäßige Terrassen.
- Pflanzen: Hestia_Pflanzenmodelle_45_Varianten_2026-11-30.zip und Hestia_Vegetation_Erweiterung_90_Modelle_2026-11-30.zip (45 Vorlagen, 135 Varianten; Stamm 0,125 m, Laub feiner; Anker für Boden, Wasserfläche, Gewässergrund, Wand), dazu V4 und Nachtrag 4.1 (160 Modelle mit Teilen). Bekannte Mängel: Kronen P16, P20, P22, P24 sind geschlossene Klumpen; die fünf „offenen Kronen" sind zu kahl. Ziel liegt dazwischen.
- Biome Runde 1 (Hestia_Biome_01 bis 06, Hestia_Biome_Bericht_DE.md): Stoffe, Pflanzen und loses Material brauchbar; die 64-m-Ausschnitte haben in allen Biomen dieselbe Form, nicht als Gelände übernehmen.
- Biome Runde 2 (Biome/Hestia_R2_01 bis 06): als Testgelände brauchbar. Für die Wüste: Wüste A (Sandfläche mit Tafelbergfuß, Stufe 6,5 m) und Wüste B (Dünenfeld, halbe Fläche steiler als 29°, Prüffall für losen Sand). Kleinrelief stammt aus einem Rezept mit einer regelmäßigen Welle, die als Gittermuster sichtbar ist: nicht kopieren.
- Hestia Biome-Konzepte Übersicht.png ist dieselbe Tafel wie 12464.

i) Speichern, große Welt, Stadt (Rahmen für Abnahme A und L)
- Hestia_V2_Speicherformat_Streaming_2026-11-30.md: Grundgenerator plus Änderungsketten plus verdichtete Abbilder; OPFS für Daten, IndexedDB für den Katalog. Dein Umweltzustand folgt demselben Muster.
- Hestia_Grosse_Welt_Bericht_2026-12-01.md und _Referenz.zip: vier Ladezustände, Entladen nur mit Sicherungspunkt, späte Ergebnisse alter Läufe werden abgewiesen. Der Umweltzustand je 64-m-Kern muss sich genauso speichern, entladen und übergeben lassen (E10).
- Hestia_V2_Stadtbaukasten_v1.zip (Testblock S01, 512 × 512 × 128 Zellen, 8 Bauwerke) und Hestia_Bauwerke_0125m_2026-12-01.zip: fertige Häuser für Windschatten, Rauch in Räumen, Regen unter Dächern. Nutzen statt eigene Prüfhäuser zu bauen. Einsturz und Lastrechnung sind Rechenkern, nicht dein Thema.


5. ZIELBILDER (auf GitHub)

a) docs/hestia/engine-v2/zielbilder/12456.png bis 12467.png, 1.672 × 941, zum Beispiel auf Branch feature/hestia-engine-v2-bild-1. Git LFS: nach dem Auschecken „git lfs pull --include=docs/hestia/engine-v2/zielbilder/*".
   12456 bis 12459: grünes Hochland mit Terrassen, Bäumen, Bachlauf. 12460 bis 12463: Lagune mit türkisem Flachwasser, Sandbänken, Felsinseln, Stufenterrassen; 12463 ist das Hauptzielbild. 12464: Tafel weiterer Biome (Wüstenberge, Hochland-Wald, Vulkan, Kristallfelder, Savanne). 12465 bis 12467: Stadt und Raumhafen (nicht dein Thema).
b) Wetterreihe derselben Lagune, Branch research/hestia-reports-2026-12-01, Hauptordner (echte PNG): „Morgennebel über der Voxel-Lagune-1.png", „Voxel-Lagune im warmen Abendlicht-3.png", „Regennasse Voxel-Lagune mit Inseln-4.png", „Gewitter über der Voxel-Lagune-5.png", „Windige Voxel-Lagune unter grauen Wolken-9.png", „Verschneite Voxel-Lagune im Winterlicht-10.png". Dazu als Zielbild für Wasser im Krater: „Frischer Voxelkrater an der Lagunenterrasse-8.png".
c) Zielbilder sind Gestaltungsvorgaben aus einem Bildwerkzeug, keine Belege. Nicht übernehmen: glatte Schrägen, Blockgröße 0,3 bis 0,5 m, Bäume, die sich im Wind nicht verformen.


6. AUSGANGSSTAND DER DARSTELLUNG

Aus STAND.md, Abschnitt 5 („Paket 3.1", „Bildpaket 1"):
- Lagune: Schatten überall, Pflanzen aus den Modellen, Terrassen, Wasser mit Spiegelung, Ferne, Qualitätsstufen 1 bis 3. Grafikkartenzeit RX 7900 XTX (p95, Kamerafahrt): 1.440p 1,9 bis 3,0 ms, 4K 3,1 bis 5,1 ms. Viel Luft.
- Mangel: Felsflächen glatt, örtlicher Kontrast halb so hoch wie in 12463, dunkle Stellen zu hell.
- Bildpaket 1 (Branch feature/hestia-engine-v2-bild-1, Commit 61a05973): lineare Farben, Tonwertkurve; technisch richtig, Bild aber blasser. Offen („Bildpaket 1b"): Kurve „PBR Neutral" fürs Produkt, Farben und Dunst neu abstimmen, Mehrzeit bis 3 ms in der Ferne klären.
- Wüste als zweiter Standort geladen, Aussehen nicht abgestimmt.


7. BASIS UND SCHREIBBEREICH

- Basis: Branch feature/hestia-engine-v2-bild-1, Commit 61a05973. Dein Branch: feature/hestia-engine-v2-welt-1.
- Schreiben darfst du in:
    engine/hestia-umwelt/ (neu, deine Crate)
    apps/weltraum-browser/public/engine-v2-umwelt/ (deine WASM-Ausgaben)
    apps/weltraum-browser/src/engine-v2/ außer protocol.ts, simulation.worker.ts und coreSelection.ts
    apps/weltraum-browser/tests/engine-v2/ (Mess- und Bildläufe)
    art/ (Quellen und Exporte für Pflanzen, Felsen, Texturen)
    docs/hestia/engine-v2/phase-5/welt-1/ (Bericht, Bilder, Rohdaten)
- Nicht anfassen: engine/hestia-core/ und apps/weltraum-browser/public/engine-v2/ (Rechenkern, Kernagent), protocol.ts, simulation.worker.ts, coreSelection.ts, main, STAND.md, package.json und Lockfiles. Kein Merge, kein Pull-Request.
- Brauchst du vom Rechenkern mehr Angaben, als der Änderungsstrom liefert: als Wunsch in den Bericht, nicht selbst ändern.


8. STUFEN UND BILDHALTE

Jede Stufe endet mit Push und einer Kurzmeldung an den Eigentümer: Bildtafel (Engine-Bild neben Zielbild, gleiche Kamera) oder kurzes Video, dazu vier Sätze, was jetzt geht und was fehlt. Danach weiterarbeiten. Abgelehnte Versuche bleiben im Bericht.

Stufe 0, Ausgang und Gerüst. Zuerst Abschnitt 4: alle Pakete lesen, die vier unbewerteten Lieferungen prüfen, erste Fassung der Tabelle „Paket → übernommen / geändert / verworfen“ in den Bericht. Dann Standort „Lagune Zielbild" mit Kamera nahe 12463 und Bild 3 (Gelände darf angepasst werden, es ist Testgelände). Vorher-Bilder und Zeiten. Crate hestia-umwelt, Worker, Weiterleitung der Kernänderungen, Schrittbericht, Prüfsumme, Speichern und Laden des Umweltzustands, Messskript in Node.

Stufe 1, Bildgrundlage und Küste. Bildpaket 1b (PBR Neutral, Farben, Himmel, Dunst). Raue Felsen und Terrassen mit tiefen Fugen und Überhängen im Raster, Sandbänke, dichter abwechslungsreicher Bewuchs, Umgebungsverdeckung, Inseln in der Ferne. Messwerte nahe 12463 (Messweg in STAND.md, Abschnitt 5, „Nachbesserung des Untergrunds"; Werte 12463: Pflanzenanteil 55 %, hellstes Drittel 241/226/179, dunkelstes 104/96/86, örtlicher Kontrast 0,160).

Stufe 2, Wasser. Simulation im 64-m-Kern mit mehreren Schichten je Spalte, exakter Mengenbilanz, Meeresspiegel als Rand, Schlafen ruhender Bereiche. Ein Krater am Ufer füllt sich sichtbar; ein Loch in einer Wand lässt Wasser auslaufen; loser Schutt verdrängt Wasser (der Welt-Vertrag teilt den Raum). Darstellung: klares Flachwasser mit Grund, Türkis bis Tiefblau nach Tiefe, Lichtmuster am Grund, Glanz, Ufer mit Schaum, Spiegelung, fließendes Wasser mit Strömungsbild. Die Wasserkante flimmert nicht (Wechsel bleiben 0).

Stufe 3, Wetter und Tageszeit. Wetterfeld als reine Funktion mit Klimaprofil und mehrtägigen Wetterlagen. Sonne nach Tageszeit, Himmel und Licht folgen. Volumetrische Wolken aus dem Wetterfeld, die mit dem Höhenwind ziehen und Schatten werfen. Prüfschalter: Wetter und Uhrzeit setzen, Zeit raffen.

Stufe 4, Luft. Luftraster 0,5 m über dem Kern mit Luftteilen. Wind als Karte mit Windschatten hinter Gebäuden und Felsen, Bündelung in Gassen, ruhige Innenräume. Nebel als Abweichung vom Hintergrund des Wetterfelds, der in Senken und über Wasser liegt und Räume nicht füllt; volumetrisch dargestellt mit Lichtstrahlen. Staub aus Zerstörung (aus den Kernänderungen: wo Zellen brechen) und Rauchgranate als Prüfquelle. Explosion verdrängt Nebel und Rauch über ihr Gasvolumen, rund statt rautenförmig, ohne Stapelung am Rand, dann Zulauf.

Stufe 5, Regen, Nässe, Schnee, Gewitter, Wind in Pflanzen. Regenschatten unter Dächern, Bäumen und Überhängen (feste Regenrichtungen, überblendet). Nässe als Film je Fläche, dunkler und glänzend im Bild, Pfützen in Mulden, Abfluss ins Wasser von Stufe 2. Schnee als Auflage auf Oberseiten nach Temperatur, Schmelze ergibt Wasser. Gewitter mit Blitzen als Ereignisse aus dem Wetterfeld (Ort und Zeit gleich auf allen Rechnern), Aufhellung der Wolken. Pflanzen bewegen sich im Wind aus dem Luftraster in ganzen Rasterschritten (Windfolgen V4), Wellen und Schaum nach Windstärke. Regen und Schnee als Teilchen im Bild, schräg nach Wind.

Stufe 6, Wüste. Standort Wüste nach Tafel 12464: Tafelberge und Felsnadeln im Raster, Sand in Stufen, trockene Pflanzen, eigenes Klimaprofil (trocken, heiß, Staubwind). Dieselbe Umwelt läuft dort.

Stufe 7, Kopplungsvertrag. Vertrag für Auftrieb, Wind auf Körper, Wasser schwemmt losen Schutt, Blitz trifft Baum: Daten, Reihenfolge im Schritt, Einheiten, Kosten, mit Prüfcode und Testfällen in deiner Crate. Kein Einbau in den Rechenkern.

Die Reihenfolge der Stufen 3 bis 5 darfst du ändern, wenn es dem Ergebnis dient; begründe es.


9. ABNAHME

Jede Zeile bekommt PASS, FAIL oder NICHT MESSBAR mit Grund, Zahl und Datei.

Simulation:
A. Gleichlauf: Zwei Läufe je Standort (Lagune, Wüste, Stadtblock) über 10 Minuten Spielzeit mit Wetterwechseln, Kugeleingriffen am Ufer, Rauchgranate und Explosion im Nebel ergeben in jedem 600. Schritt dieselbe Umwelt-Prüfsumme. Dasselbe in Node und im Browser. Speichern bei Schritt 18.000, Laden, Weiterlauf: dieselbe Prüfsumme wie ohne Unterbrechung.
B. Bilanzen exakt in jedem Schritt: Wasser (Zufluss Regen und Rand, Abfluss Rand, Verdunstung, Schmelze), Nässe, Schnee, Rauch, Staub, Gas. Jede Abweichung ist FAIL.
C. Wasser folgt der Welt: Krater am Ufer füllt sich bis auf Meereshöhe; ein Becken mit Wandloch läuft bis zur Lochkante aus; nach Ende jeder Bewegung schläft das Wasser (Arbeit nahe null). Bildfolge und Zahlen je Fall.
D. Luft folgt der Welt: Windschatten hinter einem Haus (Wind in 2 m Abstand höchstens 40 % des Außenwinds, in 8 m wieder mindestens 70 %; sechs Messorte wie im Bericht Luftraster_Wind), Innenraum ohne Öffnung windstill und nebelfrei, Rauch erreicht einen Punkt hinter einer Ecke nur über den Luftweg, Explosion öffnet die Sicht im Nebel und der Nebel läuft wieder zu.
E. Wetter: Über 30 Spieltage im Klimaprofil gemäßigt Regenzeit 8 bis 15 %, längste Trockenzeit im Mittel mindestens 2 Tage, Regenereignisse je Tag im Mittel höchstens 3. Alle Wetterlagen (klar, bewölkt, Regen, Gewitter, Nebel, Schnee im kalten Profil) kommen vor.
F. Zeit der Umwelt (Tischrechner, sichtbarer Chrome): im Mittel höchstens 1,5 ms je Schritt, keiner über 4 ms, schlechteste Sekunde im Mittel höchstens 2 ms, auch bei Explosion, Windwechsel und Regen auf frischem Abriss. Der Rechenkern wird nicht langsamer (Kernzeiten mit und ohne Umwelt, je drei Läufe).

Bild:
G. Zielbildvergleich: Tafeln für Lagune (12463, Bild 3), Morgennebel (1), Regen (4), Gewitter (5), Wind (9), Schnee (10), Krater mit Wasser (8) und Wüste (12464). Das Urteil trifft der Eigentümer; du gibst deine ehrliche Einschätzung je Bild dazu.
H. Messwerte Lagune nahe 12463: Pflanzenanteil 50 bis 60 %, örtlicher Kontrast auf nacktem Boden mindestens 0,13, dunkelstes Drittel höchstens 115 im Mittel der Kanäle.
I. Voxelstil: Gelände und Wasserstand im 0,125-m-Raster, Pflanzen im 3,125-cm-Raster, keine glatten Schrägen. Nebel, Wolken, Regen, Gischt dürfen weich sein.
J. Grafikkartenzeit (RX 7900 XTX, echter Bildschirm mit mindestens 60 Hz, Kamerafahrt 30 s, je drei Läufe, mit Nebel und schlechtestem Wetter): p95 bei 1.440p in der höchsten Stufe höchstens 8 ms, 4K höchstens 12 ms, längstes Bild höchstens das Doppelte des p95; niedrigste Stufe bei 1.080p höchstens 4 ms. Grafikspeicher je Stufe.
K. Ruhiges Bild: bei stehender Kamera, klarem Wetter und Windstille 0 geänderte Pixel über 60 Bilder.
L. Bestehendes bleibt: Stadtblock, Sprengplatz, Referenzszenen laufen; die Prüfsummen des Rechenkerns sind mit und ohne Umwelt gleich; Trümmer, fliegende Würfel und Staub passen in Farbe und Belichtung zum Bild.
M. Qualitätsstufen: Jeder neue Bildeffekt hat Stufen und lässt sich einzeln abschalten; Auswahl nach gemessener Zeit, nicht nach Hersteller.

Grundlagen:
N. Vorhandene Recherche: Jedes Paket aus Abschnitt 4 steht in der Tabelle mit übernommen, geändert oder verworfen und Grund. Die vier unbewerteten Lieferungen haben ein eigenes Prüfurteil mit Zahlen. Wo du von einem Paket abweichst, steht die Zahl, die dich dazu gebracht hat. Fehlt ein Paket oder fehlt ein Grund, ist N FAIL.


10. REGELN

- Erst lesen, dann bauen: Gibt es zu einem Teil ein Paket in Abschnitt 4, wird es vor dem Bauen gelesen. Doppelte Arbeit zu bereits Geprüftem ist ein Fehler, keine Fleißarbeit.
- Weltwahrheit nur in ganzen Zahlen mit fester Reihenfolge; keine Entscheidung hängt von gemessener Zeit, Bildrate, Grafikkarte oder Threadzahl ab.
- Darstellung erfindet keine Weltwahrheit: Was Rechenkern und Umwelt melden, wird gezeichnet, nichts sonst.
- Kein vorgetäuschter Fortschritt: kein Wasser, das plötzlich erscheint oder verschwindet, keine Bilanz, die durch Runden stimmt; Reste der Ganzzahldivision werden mitgeführt.
- Messen: nie gleichzeitig mit Messläufen des Kernagenten auf demselben Rechner; Absprache über den Eigentümer. Netzbetrieb, Hintergrundlast notieren. Bewertet werden schlechteste Sekunde, längster Schritt und Grafikkartenzeit in ms, nicht Bilder je Sekunde.
- Bildtakt nur an einem echten Bildschirm mit mindestens 60 Hz, nicht über eine Fernsitzung (dort 32 Hz). Bilder für den Eigentümer mit Skalierung 2, Messbilder mit 1.
- Keine Paket- oder Lockfile-Änderung im Browser. Für die neue Crate nur Rust-Abhängigkeiten, die nötig sind, mit gesperrten Versionen und Begründung.
- Kleine Commits, ein Thema je Commit, regelmäßig pushen. Kein Force-Push.
- Wenn ein Ziel nach ernsthaftem Versuch nicht erreichbar ist: nicht umdeuten. FAIL mit erreichter Zahl, Grund und Vorschlag.


11. LIEFERUNG

- Branch feature/hestia-engine-v2-welt-1 auf GitHub, mit genanntem Commit.
- docs/hestia/engine-v2/phase-5/welt-1/BERICHT.md: oben die Tabelle A bis N, darunter die Tabelle „Paket → übernommen / geändert / verworfen“. Dann je Stufe: Verfahren, Dateien, Zahlen, Bilder. Datenvertrag der Umwelt (Einheiten, Reihenfolge im Schritt, Speicher je Feld). Kopplungsvertrag zum Rechenkern. Offene Punkte. Am Ende fünf Sätze in einfacher Sprache für den Eigentümer.
- Bildtafeln, kurze Videos der Simulation (Krater füllt sich, Nebel nach Explosion, Regen auf Abriss), Rohdaten. Alles zusammen unter 30 MB je Lieferung.
- Kurzmeldung an den Eigentümer: Commit, Tabelle, die drei besten Bildtafeln.

Danach anhalten.
```
