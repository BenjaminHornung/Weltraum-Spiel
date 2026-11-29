# Paket 2.3b · Schnittstelle Kern und Browser

Stand 29.11.2026. Ergänzt den [Vertrag aus 2.3](../2.3/SCHNITTSTELLE.md).

- `new World(seed, 2)` lädt die Halle. `new World(seed, 3)` lädt den Turm. Die Browser-Routen sind `?engineV2=halle` und `?engineV2=turm`.
- `world.submit_structure_blast()` löst genau eine Explosion am Bauwerksfuß aus. `submit_remove_supports()` ist der bisherige Name für denselben Auftrag. Die Initialgeometrie enthält keine gelösten Fugen.
- Halle. Dachvorderkante bei Zelle `[24,34,8]`, Größe `[112,8,112]`. Die vier Stützen beginnen bei X 72 oder 86, Z 56 oder 70 sowie Y 2. Jede ist `[3,32,3]` groß. Der Boden endet auf der Höhe 0,25 m. Die Dachunterseite liegt 4 m darüber. Die Sprengung ist ein Zylinder mit Radius 14 bei X/Z `[80,64]` und Y 2 bis 33.
- Turm. Fuß bei `[112,2,56]`, Größe `[24,96,24]`. Die Fußsprengung hat Radius 17 bei X/Z `[124,68]` und erfasst Y 2 bis 9. Der freie Turmrest erhält einen seitlichen Impuls am Fuß. Der Boden erstreckt sich in Kipprichtung nach −X.
- Sprengplatz. Die Grundplatte belegt Y 0 bis 31. M und Kugel beginnen bei `[112,51,80]`, S bei `[34,32,34]`, M-floor bei `[256,31,256]`. `repeat-sphere` übernimmt die Folge aus 2.3 und addiert zu jeder Y-Koordinate 20. Radius 14, Impuls 2, Abstand 120 Schritte, danach 2.400 Schritte Ruhe.
- `configure_work(6, 8, 150)` setzt das Sprengplatzbudget und die Obergrenze wacher Körper. Bei erreichtem Körperlimit kann der Notausgang ab 10 Warteschritten greifen, damit danach noch Zeit für die Collider-Übergabe bleibt. Bei 60 Schritten hat die Freigabe abgelaufener Fragmente Vorrang vor dem Arbeitsbudget. Der Notausgang wählt zuerst kleine Fragmente. Bei gleicher Zellzahl gehen die weiter vom Änderungszentrum entfernten vor.
- `StepReport.impactBodyFragments` zählt in diesem Schritt als Physikkörper freigegebene Fragmente einer Aufprallteilung. `impactBodyCells` und `impactTerrainCells` zählen weiter die abgesplitterten Zellen.
