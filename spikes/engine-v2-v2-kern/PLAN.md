# Phase A

1. R05-Quellen und aufbereitete WASM-Datei an den Hashes prüfen. Dieselben Rust-Bibliotheken per Pfad laden, sofern sie sich bauen lassen.
2. Referenzgeometrien mit den vorhandenen TypeScript-Fixtures erzeugen. Rust und TypeScript vergleichen Mitgliedschaft, Quader und Masseneigenschaften für jeden Durchgang.
3. Die geänderten 16³-Blöcke neu beschriften. Von Nachbarn der entfernten Zellen über belegte Blockflächen bis zum Anker oder zum Ende der Komponente laufen. Die Eigenschaften abgetrennter Fragmente aus ihren Zellen bestimmen.
4. Pro Schritt zuerst Gelände und Körper in Rapier aktualisieren, dann Physik rechnen. Dieselbe Crate nativ und im Dedicated Worker ausführen. Beide Varianten lesen dieselben Szenen.
5. Leere Build-Verzeichnisse, Fehlerprobe mit Rückbau und kurze Probeläufe dokumentieren. Vollständige Messläufe erst nach Freigabe von Phase B.

## Phase A2

1. S und M erhalten eine kompakte Änderungsbeschreibung nach 60 Vorlaufschritten. Den unveränderten M-Ausschnitt samt Fugen und seine Erzeugungszeit belegen.
2. Den Rapier-Profiler für den M-Schritt und seinen Nachfolger auslesen. Die neuen Collider-Paare durch einen Vergleich der Handles zählen.
3. Den Bodendurchbruch mit den Eingaben des zweiten Piloten verfolgen. Eine getrennte CCD-Probe verwendet dieselbe Geometrie.
4. Im Haufen 200 unregelmäßige Körper von 50 bis 500 Zellen in zeitversetzten Gruppen frei fallen lassen. Ruhe, Bodengrenze und Stützketten aus Endlage und Kontakten prüfen.
5. Beide Release-Ziele sauber bauen, die 72 Referenzzeilen erneut vergleichen, kurze Probeläufe durchführen und alte eigene Build-Ordner entfernen. Am Haltepunkt auf die Freigabe für Phase B warten.

## Ersatz für den Platten-Pilot und Phase B

1. Den Haufen aus der Voronoi-Sammeländerung im massiven Zellmaterial erzeugen. Die Zusammenhangssuche liefert die Fragmente. Nach Zellzahl und quaderförmiger Geometrie filtern.
2. Vier zufällig gedrehte und seitlich versetzte Fragmente pro Schritt einwerfen. Ihre umschließenden Quader prüfen den Abstand zum Gelände und zu bereits eingefügten Körpern. Den seitlichen Überdeckungsgrad und die Zahl bewegter Körper protokollieren.
3. Nativ und WASM sauber bauen. 72 Referenzzeilen und die Fugenprüfung verifizieren. Die vier Haufen-Proben müssen alle 200 Einwürfe ohne Überschneidung belegen.
4. Nach diesen Nachweisen die freigegebene Phase B mit fünf verschränkten Wiederholungen starten. Ruheschwelle und Grenzverletzungen auswerten. Sichtbare Chrome-Läufe als separate Kontrollen erfassen.
5. Ergebnisse und Fehlversuche im Spike-Bericht belegen. Danach anhalten.
