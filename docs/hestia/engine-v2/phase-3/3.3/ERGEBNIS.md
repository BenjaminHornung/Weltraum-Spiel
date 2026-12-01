# Paket 3.3 · Stadtblock und Containerstapel

Unter `/?engineV2=stadtblock` lädt der Browser den gelieferten S01-Block mit 64 × 64 m Grundfläche. Die Übersicht zeigt den ganzen Block. Die Containerkamera verfolgt den Stapel aus der Nähe, die freie Kamera erlaubt die eigene Sichtprüfung. Die Szene verwendet den WebGPU-Renderer der Engine.

| Teil der Abnahme | Ergebnis |
|---|---|
| VOX und Gruppen | Der Konverter liest die VOX-Geometrie und die zugehörigen Gruppen. Das Laufzeitformat HCIT enthält 2.946.022 belegte Zellen und 286 Gruppen. Alle 33.554.432 Rasterpositionen stimmen in Material und Gruppe mit der unabhängigen Lieferung überein. [Import und Datenkontrolle](importe/STADTBLOCK.md) |
| Stoffe | Beton, Stahl, Glas, Ziegel, Holz und Asphalt haben eigene IDs in der Kernstofftabelle. Dichte, Festigkeit, Bruchenergie und Kraglänge sind Spielwerte. Die Stadtdatei enthält außerdem die Farbklasse Erde. Für alle fünf beweglichen Container weist das Quellmodell Stahl aus. |
| Laden | **Standregel der unberührten Stadt: FAIL.** Der gesamte S01-Block besteht die mechanische Anfangsprüfung aus 2.3d mit den Spielmaterialien nicht. Die Stadt bleibt deshalb eine Geometrievorschau. Die einfachere Prüfung auf Flächenverbindung zum Boden besteht für den Block und alle 25 gelieferten Einzelvarianten. |
| Containerstapel | Der getrennte Spielversuch verwendet die fünf starren Stahlcontainer des Originalmodells P03 an ihrem Platz in S01. Sie enthalten zusammen 74.240 Zellen. Beim Anstoßen neigen sie sich um bis zu 12,1°. Alle fünf stehen in der Endlage wieder aufrecht. Es entstehen keine Partikel. Das geforderte Umwerfen ist damit nicht erreicht. [Kernlauf und Spielreaktion](kern/PRUEFUNG.md) |
| Gebäude- und Infrastrukturfälle | Die Bauwerke erscheinen als statische Voxelgeometrie. Für die fünf angeforderten Fälle an Haus, Stützen, Tank, Viadukt und Fassade liegen weder eine simulierte Reaktion noch eine Bildfolge oder belastbare Schrittzeiten vor. Das Kollapsverhalten ist offen. |

Die statische Stadt enthält nach dem Herauslösen des Stapels 2.871.782 belegte Zellen. Zusammen mit den beweglichen Containern ergibt das wieder die vollständige Belegung des Imports. Das ursprüngliche Fundament bleibt an seinem Ort. Die früheren Aufnahmen mit zwei kleinen Holzkisten gehören zu einem separaten Vorversuch. [Browsernachweis und Bildfolgen](browser/ABNAHME.md)

Im sichtbaren Chrome auf der RX 7900 XTX ruht P03 nach 189 Kernschritten. Die CPU-Zeit im Kern beträgt 0,10 ms beim 95. Perzentil und 11,50 ms in der Spitze. Die fünf Endpositionen weichen um 1,7 bis 28,1 cm vom Ausgangszustand ab. In der Nahansicht erschweren die einheitlich stahlblauen Flächen die Unterscheidung der fünf Container. Das kräftige Schieben bei geringer bleibender Neigung ist als Spielreaktion dokumentiert. [Messwerte und Vorher-nachher-Bilder](browser/ABNAHME.md)
