# Paket 3.3 · Stadtblock

Die Stadtroute `/?engineV2=stadtblock` lädt den originalen S01 mit 64 × 64 m Grundfläche. Die Ausgangsszene besteht die Standregel in Scalar und SIMD. Von den sechs vorgesehenen Spielfällen ist der Containerstapel im sichtbaren Chrome auf der RX 7900 XTX physikalisch geprüft.

## Ursache beim Laden

Im Stand `59a65661` stimmten Bodenverbindung und Gesamtmassenschwerpunkt. Beim Prüfen der lokalen Reichweite behandelte der Import sämtliche verbundenen Teile als eine einzige Gruppe. Dadurch war der Bezug für ein Bauteil der Fußabdruck am Untergrund, auch wenn ein benachbartes, bereits getragenes Teil es auf seiner eigenen Höhe berührte. Eine gesonderte Prüfung des Untergrunds bestand. Im Gesamtmodell schlug die bisherige Reichweitenregel anschließend weiter fehl.

Der Import erhält jetzt zusätzlich die Kennzeichnung der 37 angefügten Gruppen. Der Kern prüft die wirklichen Kontaktflächen jedes zusammenhängenden Teilstücks. Ein angefügtes Teil kann kein weiteres Teil tragen. Eine Gruppe ohne Verbindung zu einem bereits getragenen Teil oder zum Boden bleibt unbestätigt. Der Gesamtschwerpunkt berücksichtigt weiterhin alle Zellmassen. Die geometrische Prüfung gilt für das unberührte Originalmodell beim Laden.

| Gleiche Eingabe | Vorher | Jetzt |
|---|---|---|
| Belegte Zellen / Gruppen | 2.946.022 / 286 | 2.946.022 / 286 |
| Bodenverbindung Scalar / SIMD | ja / ja | ja / ja |
| Standregel Scalar / SIMD | nein / nein | ja / ja |

Der Vergleich verwendete die veröffentlichten alten WASM-Dateien und die neuen Module mit derselben HCIT-Datei. Geometrie, Materialwerte und Seed sind identisch. 53 native Bibliothekstests und drei Integrationstests bestanden. Die acht Replay-Endprüfsummen blieben erhalten. [Ladevergleich](nachpruefung/ladevergleich.json) · [Native Tests](nachpruefung/native.txt) · [Importnachweis](importe/STADTBLOCK.md)

## Spielfälle im sichtbaren Chrome

| Fall | Abnahme | Ergebnis |
|---|---|---|
| Granate im Erdgeschoss | NOT RUN | Kein physischer Stadtlauf oder Bildnachweis. |
| Hausstützen einzeln entfernen | NOT RUN | Kein physischer Stadtlauf oder Bildnachweis. |
| Tank sprengen | NOT RUN | Kein physischer Stadtlauf oder Bildnachweis. |
| Viaduktstütze entfernen | NOT RUN | Kein physischer Stadtlauf oder Bildnachweis. |
| Containerstapel umwerfen | PASS mit virtuellem Greifer | Drei der fünf frei simulierten Container kippten nach der Freigabe. |
| Dauerfeuer auf eine Fassade | NOT RUN | Kein physischer Stadtlauf oder Bildnachweis. |

Die Gebäude sind im Browser statische Voxelgeometrie. Für die fünf offenen Fälle gibt es keine Schrittzeiten, Partikelanteile oder Aussagen zum Einsturzverhalten.

| P03 · fünf Originalcontainer | Kern p95 | Kern max. | Schritte bis Ruhe | Endlage |
|---|---:|---:|---:|---|
| Sanfter Schubs | 0,20 ms | 13,50 ms | 189 | Fünf aufrecht |
| Virtueller Greifer, bei 45° losgelassen | 0,20 ms | 0,20 ms | 220 | Zwei seitlich, einer kopfüber, zwei überwiegend aufrecht |

Alle 74.240 Stahlzellen blieben erhalten. Die fünf starren Spielkörper haben eine vereinfachte Hüllbox und dieselbe fiktive Masse. Der Partikelanteil beträgt in diesem Modus konstruktionsbedingt 0 %. Der Greifer legt nur die Freigabepose fest. Anschließend berechnet Rapier Fall, Kontakte und Endlagen. Im SIMD-Kernlauf überschritt der erste Container die Kippschwelle im 81. Schritt. Der Vorversuch mit Freigabe bei 90° zeigte nur den Fall bereits gedrehter Körper und ist separat abgelegt. [Finale Bildfolgen und Einzelzeiten](browser/p03-greifer-final/ABNAHME.md) · [Scalar und SIMD](nachpruefung/wasm-city.ndjson) · [90°-Vorversuch](browser/p03-greifer-01/VORVERSUCH.md)
