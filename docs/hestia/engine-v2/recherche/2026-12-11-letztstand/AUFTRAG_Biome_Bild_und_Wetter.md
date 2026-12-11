# Auftrag „Biome, Bild und Wetter" (Planer, 11.12.2026)

Auftrag für einen zweiten lokalen Agenten (Stärke: Weltgestaltung, 3D, Aussehen). Er läuft parallel zum Kernagenten mit dem Auftrag `AUFTRAG_Uebernahme_Tempo_und_Ruhe.md`. Der Text im Block ist zum Kopieren gedacht.

```text
AUFTRAG · Hestia Engine V2 · Bildpaket „Biome, Bild und Wetter"
Vom Planer, 11.12.2026. Für einen lokalen Agenten auf dem Tischrechner (Ryzen 9 7950X3D, RX 7900 XTX).

Du bist für das Aussehen der Welt zuständig: Gelände, Pflanzen, Wasser, Himmel, Licht, Nebel und Wetter. Ein zweiter Agent arbeitet gleichzeitig am Rechenkern (Physik, Zerstörung, Tempo). Ihr berührt verschiedene Dateien. Mit dem Eigentümer sprichst du Deutsch, in einfacher Sprache.


1. WORUM ES GEHT

Der Eigentümer hat Zielbilder für eine Voxelwelt: eine helle Lagune mit türkisem Wasser, Terrassen aus hellem Stein, dichtem Bewuchs und Inseln bis zum Horizont, dazu dieselbe Lagune bei Morgennebel, Abendlicht, Regen, Gewitter, Wind und Schnee, und weitere Biome. Die Engine zeigt heute eine Lagune, die in die Richtung geht, aber deutlich flacher, blasser und ärmer aussieht. Wolken sind gemalt, Nebel ist Entfernungsdunst, Wetter gibt es im Bild nicht.

Dein Auftrag:
  1. Die Küste (Lagune) so weit bringen, dass sie neben den Zielbildern besteht.
  2. Wasser, Himmel, volumetrische Wolken, volumetrischen Nebel und Tageszeit einbauen.
  3. Wetter im Bild: Regen, Nässe, Gewitter, Wind, Schnee, gesteuert über einen Wetterzustand.
  4. Ein zweites Biom (Wüste) nach dem Konzeptbild in dieselbe Qualität bringen.
Bei allem bleibt die Welt eine Voxelwelt: sichtbare Würfel, keine glatten Schrägen.


2. DAS PROJEKT IN KÜRZE

- Repository: github.com/BenjaminHornung/Weltraum-Spiel. Lies zuerst AGENTS.md; die Regeln dort gelten.
- Engine: Browser, TypeScript, WebGPU (WGSL), unter apps/weltraum-browser/src/engine-v2/. Der Rechenkern ist Rust als WASM im Worker (engine/hestia-core). Er ist die Wahrheit über die Welt: welche Zelle wo liegt, was bricht, was fällt. Du zeichnest diese Welt nur. Entscheidung E9 des Eigentümers: Der Rechner jedes Spielers entscheidet, wie es aussieht, nie, was bricht oder wo etwas liegt.
- Zellen sind 0,125 m groß. Pflanzen liegen in einem feineren Raster von 3,125 cm. Die Lagune hat 1 km Sichtweite und einen zerstörbaren Kern von 64 m.
- Wichtige Dateien (Stand der Bildlinie): lagoonScene.ts, lagoonTerrain.ts, lagoonLandscape.ts, lagoonRocks.ts, lagoonPlants.ts, lagoonPlantModels.ts, lagoonSky.ts, lagoonShaders.ts, lagoonQuality.ts, landscapeShadows.ts, voxelLighting.ts, biomeAppearance.ts, colorSpace.ts, displayTransform.ts, particles.ts, renderer.ts, shaders.ts, terrains/sites.json (Farben, Licht, Dunst, Kameras je Standort, darunter die Kamera „referenz"), terrains/lagune-*.json, terrains/wueste-*.
- Rollen: Der Planer (in der Cloud) schreibt Aufträge und prüft Lieferungen. Er führt docs/hestia/engine-v2/STAND.md auf dem Branch docs/hestia-engine-v2-stand. Du lieferst Branch, Bericht, Bilder und Messdaten.


3. ZIELBILDER (liegen auf GitHub, in Git LFS)

a) Lagune und weitere Biome, 12 Bilder 1.672 × 941: docs/hestia/engine-v2/zielbilder/12456.png bis 12467.png, zum Beispiel auf dem Branch feature/hestia-engine-v2-bild-1. Es sind LFS-Dateien: nach dem Auschecken „git lfs pull --include=docs/hestia/engine-v2/zielbilder/*". Inhalt:
   12456 bis 12459: grünes Hochland mit Terrassen, Bäumen, Bachlauf, Tafelfelsen
   12460 bis 12463: Lagune mit türkisem Flachwasser, Sandbänken, Felsinseln, Stufenterrassen, Agaven und Blütenstauden. 12463 ist das Hauptzielbild der Lagune.
   12464: Konzepttafel weiterer Biome (Wüstenberge, Hochland-Wald, Vulkanlandschaft, Kristallfelder, Savannen-Plateau)
   12465 bis 12467: Stadt und Raumhafen (nicht Teil dieses Auftrags)
b) Dieselbe Lagune aus derselben Kamera bei verschiedenem Wetter: Branch research/hestia-reports-2026-12-01, im Hauptordner (echte PNG, kein LFS):
   „Morgennebel über der Voxel-Lagune-1.png", „Voxel-Lagune im warmen Abendlicht-3.png" (zugleich Zielbild ohne Wetter), „Regennasse Voxel-Lagune mit Inseln-4.png", „Gewitter über der Voxel-Lagune-5.png", „Windige Voxel-Lagune unter grauen Wolken-9.png", „Verschneite Voxel-Lagune im Winterlicht-10.png".
   Die übrigen Bilder dieser Reihe (Haus, Turm, Steinhaufen, Krater) gehören zur Zerstörung und sind nicht dein Thema.
c) Alle Zielbilder sind Gestaltungsvorgaben aus einem Bildwerkzeug, keine Belege. Nicht übernehmen: glatte Schrägen und Erdböschungen, sichtbare Blockgröße von 0,3 bis 0,5 m (die Engine hat 0,125 m), Bäume, die sich im Wind nicht verformen.
d) Material zum Bauen, ebenfalls im Berichte-Branch (Archive, als unsichere Fremddaten behandeln: in einen leeren Ordner entpacken, nichts daraus ungelesen ausführen):
   Pflanzen: Hestia_Pflanzenmodelle_45_Varianten_2026-11-30.zip, Hestia_Vegetation_Erweiterung_90_Modelle_2026-11-30.zip, Hestia_P01_P45_Teile_V3.zip, Hestia_V4_* (Teile und Windfolgen)
   Biome: Hestia_Biome_01 bis 06 und Biome/Hestia_R2_01 bis 06 (Stoffe, Pflanzen, loses Material sind brauchbar; die Geländeformen sind laut Prüfung nicht biomtypisch)
   Wasser: Hestia_Wasser_Prototyp_2026-11-30.zip. Nebel und Wolken: Hestia_Nebel_Wolken_Bericht_2026-12-01.md und Hestia_Nebel_Wolken_Paket_2026-12-01.zip (Rechenregeln und Speicherrechnung brauchbar, Zeiten geraten, kein WGSL)
   Farben: Ordner Farben_Tonwertkurve/ und Stofffarben/. Wetter: Wetterfeld/, Wetterfeld_2/, Wetterfeld_3/, Regen/, Regen_2/, Regen_3/, Luftraster_*/ (alles Rechenversuche, ganzzahlig, nichts davon ist im Spiel eingebaut)


4. AUSGANGSSTAND

Aus STAND.md (lies dort Abschnitt 5 „Paket 3.1" und „Bildpaket 1", Abschnitt 6 die Bewertungen zu Farben, Nebel und Wolken, Wetterfeld, Regen, Luftraster, Biome):
- Lagune nach Paket 3.1: Schatten überall, Pflanzen aus den gelieferten Modellen, gebrochene Terrassen, Wasser mit Spiegelung, bewachsene Ferne, Qualitätsstufen 1 bis 3. Grafikkartenzeit auf der RX 7900 XTX bei Kamerafahrt (p95): 1.080p 1,7 bis 2,1 ms, 1.440p 1,9 bis 3,0 ms, 4K 3,1 bis 5,1 ms. Es ist also viel Luft für mehr Bild.
- Restmangel laut Planer: Felsflächen glatt, örtlicher Kontrast halb so hoch wie im Zielbild 12463, dunkle Stellen zu hell; es fehlen raue Steinformen mit tiefen Fugen (Geometrie und Licht, nicht Farbe).
- Bildpaket 1 (Branch feature/hestia-engine-v2-bild-1, Commit 61a05973): lineare Farben, 16-Bit-Zwischenbild, Tonwertkurve. Technisch richtig, das Bild wurde aber blasser: Himmel weniger blau, Sand fast weiß, Schatten heller. Offen als „Bildpaket 1b": für das Produkt die Kurve „PBR Neutral" nehmen (die bisherige bleibt als Schalter), Farben und Dunst neu abstimmen, Stofffarben aus dem Bericht übernehmen, die ungeklärte Mehrzeit von bis zu 3 ms in der Lagunen-Ferne klären.
- Wüste: als zweiter Standort geladen (terrains/wueste-*), Aussehen nicht abgestimmt.
- Wolken gemalt, Nebel nur Entfernungsdunst, kein Wetter, keine Tageszeit.


5. BASIS UND SCHREIBBEREICH

- Basis: Branch feature/hestia-engine-v2-bild-1, Commit 61a05973.
- Dein Branch: feature/hestia-engine-v2-bild-2.
- Schreiben darfst du in:
    apps/weltraum-browser/src/engine-v2/ außer protocol.ts, simulation.worker.ts und coreSelection.ts
    apps/weltraum-browser/tests/engine-v2/ (Bild- und Zeitmessungen)
    art/ (Quellen und Exporte für Pflanzen, Felsen, Texturen)
    docs/hestia/engine-v2/phase-5/bild-2/ (Bericht, Bilder, Rohdaten)
- Nicht anfassen: engine/hestia-core/ und die WASM-Dateien unter apps/weltraum-browser/public/engine-v2/ (das ist der Kernagent), main, STAND.md, package.json und Lockfiles. Kein Merge, kein Pull-Request.
- Brauchst du etwas vom Kern (zum Beispiel eine zusätzliche Angabe im Schnappschuss), schreib es als Wunsch in den Bericht, statt den Kern zu ändern.


6. ARBEITSWEISE UND BILDHALTE

Jeder Bildhalt endet mit Push und einem Bildvergleich für den Eigentümer: gleiche Kamera wie das Zielbild, Engine-Bild und Zielbild nebeneinander, dazu vier Sätze, was besser ist und was noch fehlt. Danach weiterarbeiten; der Eigentümer meldet sich, wenn er etwas anders will. Abgelehnte Versuche bleiben im Bericht.

Bildhalt 0, Ausgang. Einen Standort „Lagune Zielbild" anlegen, dessen Kamera dem Blick von 12463 und von „Voxel-Lagune im warmen Abendlicht-3" möglichst nahe kommt (Gelände darf dafür angepasst werden, es ist Testgelände). Vorher-Bilder aus dieser Kamera, aus der Kamera „referenz" und aus der Startkamera, dazu die Grafikkartenzeiten wie unten.

Bildhalt 1, Bildgrundlage (Bildpaket 1b). PBR-Neutral-Kurve für das Produkt, Belichtung, Farben, Himmel und Dunst neu abstimmen, bis Himmel, Wasser und Pflanzen wieder satt sind und Sand nicht ausbrennt. Mehrzeit in der Ferne klären.

Bildhalt 2, Küste. Raue Felsen und Terrassen mit tiefen Fugen und Überhängen im 0,125-m-Raster, Sandbänke und Strand, dichter und abwechslungsreicher Bewuchs (Agaven, Blütenstauden, Farne, Bodendecker, große Schirmbäume), Inseln und Tafelfelsen in der Ferne, Umgebungsverdeckung in Fugen und unter Pflanzen. Zielgrößen: Pflanzenanteil an der Landfläche, Helligkeit der hellsten und dunkelsten Drittel und örtlicher Kontrast nahe an 12463 (Messweg des Planers in STAND.md, Abschnitt 5, „Nachbesserung des Untergrunds"; Werte 12463: 55 %, 241/226/179, 104/96/86, 0,160).

Bildhalt 3, Wasser. Klares Flachwasser mit sichtbarem Grund, Farbverlauf von Türkis zu Tiefblau nach Tiefe, Lichtmuster am Grund, Glanzlichter, weiche Uferlinie mit Schaum, Spiegelung. Die bestehende Wasserkante darf nicht wieder flimmern (Messung „Wechsel an der Wasserkante" bleibt 0).

Bildhalt 4, Himmel, Wolken, Tageszeit. Volumetrische Wolken mit Schatten auf Gelände und Wasser, wandernde Sonne mit Morgen, Mittag, Abend und Nacht, Himmelsfarbe und Licht folgen der Sonne. Ziel: „Voxel-Lagune im warmen Abendlicht-3".

Bildhalt 5, Nebel. Volumetrischer Nebel mit Lichtstrahlen, der in Senken und über Wasser liegt. Der Nebel kennt die Belegung der Voxelwelt und füllt keine geschlossenen Räume. Ziel: „Morgennebel über der Voxel-Lagune-1".

Bildhalt 6, Wetter im Bild. Ein Wetterzustand (Bewölkung, Regenrate, Wind mit Richtung und Stärke, Nebeldichte, Temperatur für Schnee, Blitz) steuert das Bild: Regen mit Streifen und Spritzern, nasse dunklere Flächen mit Glanz und Pfützen, Wellen und Schaum bei Wind, Pflanzen bewegen sich im Wind in ganzen Rasterschritten, Gewitter mit Blitz und Wolkenaufhellung, Schnee als Auflage auf Oberseiten. Ziele: Bilder 4, 5, 9, 10. Der Wetterzustand ist eine Eingabe von außen; ein Prüfschalter darf ihn setzen. Übergänge zwischen Wetterlagen sind weich. Orientierung für die Datenform: Bericht Wetterfeld (Abschnitt 6 im STAND).

Bildhalt 7, Wüste. Den Standort Wüste nach der Tafel 12464 (Wüstenberge) gestalten: Tafelberge und Felsnadeln im Raster, Sand in Dünen-Stufen, trockene Bäume und Sträucher, eigene Farben, Licht und Dunst. Dieselben Wolken, Nebel und Wetter gelten auch hier.

Reihenfolge ist Empfehlung. Wenn ein späterer Bildhalt vom Aussehen her mehr bringt, darfst du tauschen; begründe es im Bericht.


7. ABNAHME

Jede Zeile bekommt PASS, FAIL oder NICHT MESSBAR mit Grund, Zahl und Datei.

A. Zielbildvergleich: Für Lagune (12463 und Bild 3), Morgennebel (1), Regen (4), Gewitter (5), Wind (9), Schnee (10) und Wüste (12464) je ein Engine-Bild aus passender Kamera neben dem Zielbild. Das Urteil trifft der Eigentümer; du lieferst die Tafeln und deine eigene ehrliche Einschätzung je Bild.
B. Messwerte Lagune nahe am Zielbild 12463: Pflanzenanteil 50 bis 60 %, örtlicher Kontrast auf nacktem Boden mindestens 0,13, dunkelstes Drittel höchstens 115 im Mittel der Kanäle.
C. Voxelstil gehalten: Alle Geländeformen liegen im 0,125-m-Raster, Pflanzen im 3,125-cm-Raster, keine glatten Schrägen. Nebel, Wolken, Regen und Schnee sind Darstellung und dürfen weich sein.
D. Zeit (RX 7900 XTX, sichtbarer Chrome, echter Bildschirm mit mindestens 60 Hz, Kamerafahrt über 30 s, je drei Läufe): Grafikkartenzeit p95 bei 1.440p in der höchsten Stufe höchstens 8 ms, bei 4K höchstens 12 ms, mit Nebel und schlechtestem Wetter. Längstes Bild höchstens das Doppelte des p95. In der niedrigsten Stufe bei 1.080p höchstens 4 ms (für die Laptops). Grafikspeicher je Stufe angeben.
E. Kein Einfluss auf den Kern: Die Prüfsummen der Welt in allen Standorten sind vor und nach deinen Änderungen gleich, mit und ohne Wetter. Die Kernzeit je Schritt steigt nicht (Vergleich je drei Läufe).
F. Ruhiges Bild: kein Flimmern an Wasserkante, Felskanten und Pflanzen bei stehender Kamera (Messung über 60 Bilder, geänderte Pixel zwischen gleichen Bildern 0 bei Wetter „klar" und ausgeschaltetem Wind).
G. Bestehendes bleibt: Stadtblock, Sprengplatz und Referenzszenen laufen weiter. Trümmer, fliegende Würfel und Staub werden weiter gezeichnet und passen in Farbe und Belichtung zum Bild. Ruhende Trümmer werden in Geländefarbe gezeichnet.
H. Qualitätsstufen: Alle neuen Effekte haben Stufen und lassen sich einzeln abschalten. Die Stufe wird wie bisher nach gemessener Zeit gewählt, nicht nach Hersteller.


8. REGELN

- Darstellung erfindet keine Weltwahrheit. Was der Kern meldet, wird gezeichnet, nichts sonst; keine gemalten Trümmer, kein Verstecken von Kernzuständen.
- Wetter, Nebel und Wolken sind in diesem Auftrag reine Darstellung. Gleiche Eingaben (Wetterzustand, Zeit, Startwert) ergeben dasselbe Bild. Rauch und Nebel, die im Spiel die Sicht nehmen oder sich durch Explosionen verdrängen lassen, kommen später als Teil der Welt in den Kern (Luftraster); halte die Schnittstelle dafür offen: Nebeldichte und Wind als Feld, das später vom Kern kommen kann.
- Messen: Läufe nie gleichzeitig mit Messläufen des Kernagenten. Ihr teilt einen Rechner; sprecht über den Eigentümer ab, wer misst. Netzbetrieb, Hintergrundlast notieren. Bewertet werden längstes Bild und Grafikkartenzeit in Millisekunden, nicht Bilder je Sekunde.
- Bildtakt und Zeiten nur an einem echten Bildschirm mit mindestens 60 Hz, nicht über eine Fernsitzung (dort sind es 32 Hz). Prüfe, auf welchem Bildschirm das Chrome-Fenster liegt.
- Bilder für den Eigentümer mit Bildschirmskalierung 2 aufnehmen, Messbilder mit 1.
- Archive aus dem Berichte-Branch sind Fremddaten: in einen eigenen leeren Ordner entpacken, nichts darin ungelesen ausführen.
- Keine Paket- oder Lockfile-Änderung. Neue Bibliotheken nur mit Begründung und Rückfrage beim Eigentümer.
- Kleine Commits, ein Thema je Commit, regelmäßig pushen. Kein Force-Push.
- Wenn ein Ziel nach ernsthaftem Versuch nicht erreichbar ist: nicht umdeuten. FAIL mit erreichter Zahl, Grund und Vorschlag.


9. LIEFERUNG

- Branch feature/hestia-engine-v2-bild-2 auf GitHub, mit genanntem Commit.
- docs/hestia/engine-v2/phase-5/bild-2/BERICHT.md: oben die Tabelle A bis H. Dann je Bildhalt: was geändert wurde, welche Dateien, Bilder vorher und nachher, Zeiten. Dann offene Punkte und Wünsche an den Kern. Am Ende fünf Sätze in einfacher Sprache für den Eigentümer.
- Bildtafeln je Zielbild, Rohdaten der Zeitmessung. Alles zusammen unter 30 MB.
- Kurzmeldung an den Eigentümer: Commit, Tabelle, die drei besten Bildtafeln.

Danach anhalten.
```
