# Bauwerke, Geländeauflage und Standprüfung

## Referenzgeometrie

Quelle ist `Hestia_Regel_A_Python_Prototyp_2026-11-30.zip`, SHA-256 `e1673a6c5c223e0a80c52b1660e73b66a0cca26f65ea23f5a9208f6c6278b898`. Die sechs Definitionen und Auflager stehen in `rule_a_prototype/scenes.py`, SHA-256 `1f065d8cf759bd70d37a9ae427e48b4f6fa3821ff922089cf86cf95fd8b553b4`. Der Rust-Test verwendet die separat gespeicherten Würfel und Auflager aus `rule_a_prototype/outputs/results.json` als Vergleich.

Ein Python-Würfel `(x,y,z)` umfasst genau 64 Weltzellen. Seine kleinste Weltzelle ist `[64 + 4*x, 2 + 4*y, 48 + 4*z]`. Zu dieser Koordinate kommen auf jeder Achse die Offsets 0 bis 3 hinzu. Eine Weltzelle misst 0,125 m. Die Gruppen in der Tabelle sind in Aufrufreihenfolge für `submit_support_group(index)` angegeben. Der erste Index ist 0. Die Bereiche schließen beide Grenzen ein.

| Welt-ID und Bauwerk | Würfel / Weltzellen | Geometrie im Prototyp | Gruppen in Python-Koordinaten |
|---|---:|---|---|
| 6 Halle | 69 / 4.416 | Vier Eckstützen bis y=5, Flachdach bei y=6 | Säulenfüße bei y=0 mit (x,z) = (0,0), (8,0), (8,4), (0,4). Je 64 Weltzellen. |
| 7 Turm | 160 / 10.240 | Außenring 4 × 4, zwölf Wandlagen und Deckplatte | Drei Ringwürfel je Sockelviertel bei y=0. Vorn links, vorn rechts, hinten rechts, hinten links. Die Teilung liegt bei x=2 und z=2. Je 192 Weltzellen. |
| 8 Haus | 173 / 11.072 | Zwei Geschosse, Decken bei y=4 und 8, Tür und Fenster als Öffnungen | Fundament bei y=0. Front z=0 mit x=0..6, links x=0 mit z=1..3, hinten z=4 mit x=0..6, rechts x=6 mit z=1..3. 448, 192, 448 und 192 Weltzellen. |
| 9 Brücke | 135 / 8.640 | Fahrbahn 15 × 3, zwei seitliche Brüstungen und vier Querauflager | Jeweils y=0 und z=0..2. Die x-Werte sind 5, 9, 0, 14. Je 192 Weltzellen. |
| 10 Treppenbogen | 84 / 5.376 | Elf Säulenschnitte mit überlappenden Höhen, zwei Würfel tief | Linke Basis x=0..1, rechte Basis x=9..10, jeweils y=0 und z=0..1. Je 256 Weltzellen. |
| 11 Überhang | 84 / 5.376 | Platte 12 × 3 mit Rückwand und zwei Hilfsstützen | Äußere Stütze (x,z)=(10,1), innere (6,1), jeweils y=0..5. Danach Rückwandbasis x=0..1, y=0, z=0..2. Je 384 Weltzellen. |

Die Quellenklasse `structural` verwendet im Spiel `stone`, die Quellenklasse `masonry` verwendet `hallMasonry`. Die bereits vorhandenen Materialregeln bestimmen den Verlauf im Spiel. Die Daten aus dem Prototyp liefern die Geometrie und die Eingriffsgruppen.

Der Geometrieabgleich prüft alle 64 Weltzellen jedes Würfels und jede Gruppenzugehörigkeit. Über die nach Python-(x,y,z) sortierten Tupel wird FNV-1a/32 berechnet. Das vierte Byte enthält den Gruppenindex oder 255. Die unabhängig aus dem archivierten JSON berechneten Prüfsummen lauten in ID-Reihenfolge `0ef99a22`, `188e632d`, `8ba69ee1`, `d9c72423`, `2747506d`, `24d780d1`.

## Viergeschossiger Hohlturm und unebenes Gelände

| Welt-ID | Geometrie in Weltzellen | Eingriff |
|---|---|---|
| 12 Hohlturm | Wie Massivturm 3 ab [112,2,56], außen 24 × 96 × 24. Vier Geschosse zu 24 Zellen. Außenwände und jede Geschossdecke sind je zwei Zellen dick. | Gruppe 0 entfernt die belegten Sockelzellen mit x=112..125 und y=2..9. Gruppe 1 umfasst den Rest desselben Sockels. |
| 13 Haus am Hang | Fundament ab [64,6,48]. Die Geländehöhe steigt quer zum Haus nach jeweils vier x-Zellen um eine Zelle. | Gruppe 0 entfernt die unteren Wandzellen bis einschließlich y=13. |
| 14 Felsüberhang | Der Fels trägt die Platte auf Höhe y=18. Acht x-Zellen der Felslippe liegen über Luft und sind seitlich mit dem Fels verbunden. Vierzehn von vierzig x-Zellen der Platte ragen noch weiter vor. | Gruppe 0 entfernt die unterste aufliegende Plattenschicht. |
| 15 Felsbrücke | Linker Fels bis y=16, rechter bis y=10. Der rechte Brückenfuß gleicht den Höhenunterschied aus. | Gruppe 0 entfernt links die Auflageschicht bei y=17, Gruppe 1 rechts die Fußschicht bei y=11. |

## Standregel und Rückprüfung

Die Szenen markieren ihre Geländevolumina beim Aufbau. Eine intakte Geländesäule liefert sofort einen Pfad zum Weltboden. Seitlich angebundene Felszellen können denselben Boden über intakte gemeinsame Flächen erreichen. Die Suche folgt diesen Flächen im Schrittbudget. Eine vollends abgetrennte Felsgruppe zählt mit ihrer eigenen Masse zur Struktur. Der Kern merkt sich die geprüften Felszellen und die Höhe der benutzten Bodensäulen. Ein Eingriff tiefer in derselben Säule kann den bisherigen Nachweis aufheben. Zurückgekehrte Körper oberhalb des Weltbodens erhalten dieselbe Standprüfung wie Bauwerke.

Die Stützfläche entsteht aus den tatsächlich verbundenen Zellflächen. Der Kern projiziert ihre Eckpunkte in die x/z-Ebene. Eine Seitenfläche trägt in dieser Projektion eine Linie bei. Nach einer Teilabtrennung merkt sich die Suche die Zellen auf der verbleibenden Seite jeder neuen Fuge. Diese Komponenten laufen mit dem Schrittbudget erneut durch die Standregel, bis kein weiterer Bruch mehr entsteht. Vollständig abgelöste Teile gehen in die bestehende Zusammenhangssuche.

Beim Laden durchläuft jede Strukturkomponente dieselbe Regel. Der Weltkonstruktor prüft sowohl lose Komponenten ohne Auflager als auch freizugebende Fugen. Die große Halle 2 und die niedrige Platte 5 nutzen jetzt Säulen bei x=62 und 95 sowie z=46 und 79. Jede Säule misst weiterhin 3 × 3 Zellen im Grundriss. Der größte Abstand eines Dachzellmittelpunkts zur Stützfläche beträgt `sqrt(2) × 37,5 × 0,125 m = 6,629 m`. Die Materialgrenze beträgt 7 m. Beim kleinen Sprengplatzaufbau sitzt der 384-Zellen-Kopf jetzt ab [34,36,34]. Sein Schwerpunkt liegt mit dem 64-Zellen-Fuß innerhalb der Auflage.

Der native Balkenfall entspricht `audit23c/stability/model_results.json`, Eintrag `overhang_shed_leaves_tipping_remainder`. Er verwendet den Seed 17.845.293, den dort angegebenen Balken aus `lightFill` und die entfernte Zelle [22,4,0]. Die Standprüfung erhält je Aufruf 16 Arbeitseinheiten. Der Test verlangt zuerst vier abgetrennte Zellen und anschließend den Bruch des verbundenen Rests aus 17 Zellen. Er prüft die tatsächlichen vier Zellgruppen der Zusammenhangssuche mit Größen 1, 3, 8 und 9.

## Beobachtungen aus dem integrierten nativen Lauf

Der Konsolenauszug des integrierten Rust-Release-Tests enthält die betroffenen Prüffälle und die vorhandenen Hallen- und Turmmessungen. [stand-nativ.txt](stand-nativ.txt), SHA-256 `ba75ac3822a20adb3d9c282138d42e0c07d0e7906c912e31482c7a5dbeddf1ec`.

| Fall | Geprüftes Ergebnis |
|---|---|
| Referenzgeometrie | Alle sechs Prüfsummen für Geometrie und Auflager stimmten. |
| Erhöhte Auflagen | Auf zwei verschieden hohen Felsen blieb die Struktur stehen. Nach Verlust des linken Kontakts lösten sich alle 42 Strukturzellen. |
| Seitlich getragene Felslippe | Die intakte Seitenfuge trug den Balken. Nach dem Öffnen der Fuge erkannte die Standprüfung die Kipplage der 37 Zellen aus Lippe, Balken und verbliebener Stütze und gab die Bodenfuge frei. |
| Lokales Hallenloch | Der Cut bei [80,38,64] entfernte 64 Zellen. Die Standregel löste keine weiteren Zellen. Alle vier weit vom Loch entfernten Dachecken blieben belegt. Der bestehende Hallentest zur Ablösung des gesamten Dachs nach der Stützensprengung bestand ebenfalls. |
| Audit-Balken | Erst vier Zellen, anschließend 17. Die freigegebenen Gruppen enthielten 1, 3, 8 und 9 Zellen. Der Test prüfte das Arbeitslimit nach jedem Aufruf. |
