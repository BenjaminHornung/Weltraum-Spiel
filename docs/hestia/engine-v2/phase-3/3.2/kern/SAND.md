# Sand im 64-m-Spielgelände

`World.material_id("sand")` liefert aus der eingebetteten Spielmaterialtabelle die neue ID 8. Luft bleibt 0, Stein bleibt 1. `World.heightfield(seed, bytes, basisstoff)` übernimmt das Höhenfeld mit 512 × 512 Spalten zu je 0,125 m. Optionale LGN1-Spannen enthalten weiterhin Stein. `World.lagoon(seed, bytes)` verwendet dieselbe Projektion mit Stein.

Sand erhält die Spielwerte des vorhandenen Füllmaterials `lightFill` für Zellmasse und Fragmentierung. Eine Sandzelle wiegt im Spiel 2,34375 kg. Der Spielparameter `cantileverM` beträgt für Sand 0. Zusammenhängende, senkrecht unterstützte Sandspalten sind verankert. Wird die Unterlage entfernt, beurteilt die bestehende Standprüfung den Überstand anhand der verbliebenen Auflage. Eine benachbarte Spalte verleiht unterhöhltem Sand keine seitliche Felsverankerung. Der Kern berechnet dabei Zellverbände und keine Einzelkornbewegung.

Der native Test `undercut_sand_separates_while_lateral_rock_stays_anchored` unterhöhlt dieselbe Geometrie in Sand und Stein. Der Sand gibt Zellen frei, der Fels bleibt seitlich verankert. `node engine/hestia-core/wasm-heightfield.mjs` prüft ID, Zellbelegung und Masse in beiden ausgelieferten Modulen. Schon diese kleine Prüffläche enthält zwei Geländegrundstoffe und Luft in derselben Säule.

Die normalen Replaydateien sind an den SHA-256 ihres WASM-Moduls und den Hash seiner Materialtabelle gebunden. Die zusätzliche Materialzeile ändert die Materialversion. Der Vergleich mit dem ursprünglichen Modul erfolgt durch getrennte Aufnahmen und Wiedergaben derselben Szenen.

## Spaltenimport der gelieferten Wüste

`World.material_columns(seed, offsets, runs, palette)` verarbeitet 512 × 512 Spalten in der Reihenfolge `x + 512*z`. Die 262.145 Uint32-Offsets zählen Runs. Jeder Uint32-Run enthält die exklusive Endhöhe in den oberen Bits und eine Quellmaterial-ID in den unteren acht Bits. Jede Spalte schließt mit Y=128. Die Uint8-Palette bildet Luft 0, Stein 1 und Sand 3 auf die Kern-IDs 0, 1 und 8 ab. Die Leerräume zwischen den Schichten gehören zum Gelände.

Beim Lieferseed 2101 wurden **33.554.432 Zellen je WASM-Variante** vor Schritt 1 mit dem Browserdatensatz verglichen. Darunter sind 17.996.022 Fels-, 996.953 Sand- und 14.561.457 Luftzellen. Der Initialhash ist für Scalar und SIMD `0ca8b2ab8fec1525`.

Die Lieferung enthält 35 vollständig freischwebende Komponenten mit insgesamt 325 Fels- und 11 Sandzellen. Keine dieser Komponenten berührt den horizontalen Kernrand. Die Standprüfung ermittelt die Trennflächen. Die bestehende Freigabewarteschlange überführt die losen Zellverbände während der folgenden normalen Schritte. Alle Festzellen bleiben bis zum Start erhalten.

| Variante | Erste Freigabe | Erste Rückführung | Beginn der Ruhephase | 60 ruhige Schritte erreicht | Gelände / Körper / Partikel am Ende |
|---|---:|---:|---:|---:|---|
| Scalar | 26 | 69 | 193 | 252 | 18.992.815 / 53 / 107 |
| SIMD | 26 | 69 | 197 | 256 | 18.992.830 / 29 / 116 |

Alle Schritte bilanzierten 18.992.975 Festzellen und 86.692.961,71875 kg. Die numerische Entwicklung nach der ersten Bewegung ist variantenspezifisch. Reproduktion mit `node engine/hestia-core/wasm-material-columns.mjs`. [Rohdaten des Ruhelaufs](material-columns-ruhe.txt)

## Aktuelle Materialien nach der Rückführung

Im Spaltenmodus veröffentlicht `take_changes()` die aktuellen Kernmaterialien der seit der letzten Entnahme geänderten Blöcke. Der erste Abruf enthält lediglich die reguläre Belegung, da der Materialatlas dem Anfangszustand entspricht. Danach liefern `material_block_keys()` die XYZ-Blockschlüssel und `material_block_offsets()` die Bytegrenzen innerhalb von `material_block_values()`. Ein uniformer Block benötigt ein Byte, ein gemischter Block 4.096 Bytes in der Reihenfolge `x + 16*y + 256*z`. Eine vollständig geleerte Belegung liefert ein einzelnes Luftbyte. Für neue Körper gehört jedes Byte aus `body_materials()` zur gleich indizierten Zelle aus `body_cells()`.

In Schritt 72 wurde die ursprünglich leere Zelle `[359,96,249]` bei beiden Varianten mit Sand belegt. Der Prüflauf verglich jede gemeldete Blockzelle mit der aktuellen Kernbelegung und 558 bewegte Körperzellen vor der ersten Rückführung mit ihren ursprünglichen Quellmaterialien pro Variante. [Material- und Körperzellprüfung](material-delta-ruhe.txt)
