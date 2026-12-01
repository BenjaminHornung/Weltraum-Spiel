# Ein Testgelände hinzufügen

Der Schlüssel in `src/engine-v2/terrains/sites.json` bestimmt die Browseradresse. Der Eintrag `"wueste": "wueste-site"` lädt `wueste-site.json` für `/?engineV2=wueste`. Das Standortdokument liefert Geländeprofil, Pflanzenverteilung, Kameras, Grundstoffe und Umgebung. Kern und Renderer laden denselben Standort.

| Daten | Verwendung |
|---|---|
| `profile` | Benennt eine Datei `*-profile.json`. Das Lagunenprofil beschreibt die Inseln, Terrassen und Felskörper. Volumenprofile enthalten den Namen des Blockassets, den Ursprung und die festen Stoff-IDs. |
| `ground` | `blockMaterialNames` übersetzt die lokalen IDs in Namen der Kernstofftabelle. `blockMaterials` enthält die RGB-Grundfarben. `blockEmission` kann einzelnen IDs emittierte Farbe zuweisen. Die Lagune benutzt ihre höhenabhängige Küstenpalette. |
| `plants` | Benennt eine Datei `*-plants.json`. Sie enthält entweder Verteilungsregeln oder gelieferte Positionen mit Modellverweisen, Drehungen und eigener Palette. `null` ergibt ein Gelände ohne Pflanzen. |
| `light`, `sky`, `haze`, `water` | Sonnenrichtung und Lichtfarben, Himmelsfarben und Wolkendeckung, Dunstbeginn und Dichte sowie optionale Wasserfläche. Bei `water: null` entfällt der Wasserdurchgang. |
| `camera`, `cameras` | Auge und Ziel in lokalen Metern. Ein optionaler horizontaler Öffnungswinkel bleibt beim Ändern der Fenstergröße erhalten. Benannte Posen sind mit `&kamera=patch_01` usw. erreichbar. |

Die drei Wüstenpatches enthalten exakte Materialspalten. Der aktive 64-m-Ausschnitt kommt aus der mittleren Lieferung. Das Außenmesh nutzt den gelieferten Höhenraster bis an seine Grenzen. Außerhalb der drei Materialpatches weist die Lieferung den Höhen keinen Stoff zu. Dort verwendet die Darstellung die Grundfarbe des Standorts. Der Kern führt nur das innere Volumen dynamisch nach. Die mitgelieferten Pflanzen behalten ihren Maßstab und ihre vom Autor gesetzte Orientierung.

Die Verzeichnisnamen `lagoon*` stammen vom ersten Testgelände. Für einen Standort mit unterstütztem Datenformat genügt ein Eintrag im Katalog mit den zugehörigen Datendateien. Neue physikalische Verhaltensweisen oder neue Profilformate erfordern eine Erweiterung des jeweiligen Einlesers.
