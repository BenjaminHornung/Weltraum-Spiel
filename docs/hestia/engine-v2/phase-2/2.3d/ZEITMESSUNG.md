# Native Zeitmessung des finalen 2.3d-Kandidaten

Beide Reihen verwendeten die EXE mit SHA-256 `633b14220dbfbc56fb5aaec783948bec881072ac8ccc0b8ecff3df1706856ea0`. Eingriff in Schritt 61, gleiche Eingaben, gleicher Startwert, gleicher Endschritt je Wiederholung. In der ersten Reihe erfüllten 6 von acht Fällen alle Zeitgrenzen, in der Wiederholung 6 von acht. Alle acht Endhashes stimmten zwischen den Reihen überein. Das Arbeitskonto sowie die Zell- und Massenbilanz stimmten auf jedem einzelnen Schritt.

Die Reaktion zählt die Schritte seit dem ersten Eingriff. Der Eingriffsschritt hat den Abstand null. Die schlechteste Sekunde ist das teuerste zusammenhängende Fenster aus 60 Schritten. Die Fremdlast wird nach der Entscheidung des Eigentümers ausgewiesen.

| Reihe | Fall | Schritte | >16,7 ms | >25 ms | Maximum ms | Schlechteste Sekunde ms/Schritt | Reaktion bis Bewegung | Fremdlast max. % | Ergebnis |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | halle | 660 | 0 | 0 | 14,16 | 2,83 | 14 | 24,06 | bestanden |
| 1 | platte | 660 | 0 | 0 | 12,00 | 1,00 | 13 | 17,88 | bestanden |
| 1 | turm | 660 | 0 | 0 | 6,08 | 1,03 | 7 | 19,38 | bestanden |
| 1 | hall-continuous | 660 | 0 | 0 | 12,38 | 2,93 | 14 | 28,25 | bestanden |
| 1 | hall-empty-commands | 660 | 0 | 0 | 12,60 | 2,52 | 14 | 25,75 | bestanden |
| 1 | hall-impact-pressure | 960 | 0 | 0 | 11,95 | 2,55 | 14 | 23,62 | bestanden |
| 1 | hall-roof-cuts | 660 | 15 | 2 | 37,14 | 7,62 | 112 | 31,81 | grenzwert-verfehlt |
| 1 | hall-spheres | 1860 | 7 | 0 | 22,28 | 13,36 | 1 | 20,81 | grenzwert-verfehlt |
| 2 | halle | 660 | 0 | 0 | 11,21 | 2,29 | 14 | 29,62 | bestanden |
| 2 | platte | 660 | 0 | 0 | 8,62 | 0,88 | 13 | 18,94 | bestanden |
| 2 | turm | 660 | 0 | 0 | 6,31 | 1,03 | 7 | 23,88 | bestanden |
| 2 | hall-continuous | 660 | 0 | 0 | 11,27 | 2,96 | 14 | 11,25 | bestanden |
| 2 | hall-empty-commands | 660 | 0 | 0 | 11,34 | 2,39 | 14 | 13,75 | bestanden |
| 2 | hall-impact-pressure | 960 | 0 | 0 | 11,17 | 2,37 | 14 | 17,75 | bestanden |
| 2 | hall-roof-cuts | 660 | 14 | 2 | 34,64 | 7,69 | 112 | 24,19 | grenzwert-verfehlt |
| 2 | hall-spheres | 1860 | 4 | 0 | 21,28 | 13,36 | 1 | 16,25 | grenzwert-verfehlt |

## Zustandsprüfsummen

| Fall | Endhash beider Läufe |
|---|---|
| halle | `61d33a2549eaec9e` |
| platte | `25392fb7f2252208` |
| turm | `aabefee3014984e3` |
| hall-continuous | `1d7b0e8754f676c4` |
| hall-empty-commands | `61d33a2549eaec9e` |
| hall-impact-pressure | `c16bd2bb932e9b49` |
| hall-roof-cuts | `01edb132b498a493` |
| hall-spheres | `3063c67d911ed52a` |

## Rohdaten im Export

Der Ordner `nachweise/nativ/` enthält die Originalmanifeste, alle Hoststichproben und die vollständigen Schrittberichte. Die folgenden Prüfsummen gehören zu den beiden Originalmanifesten.

- Reihe 1, `2026-11-30T22-04-14.100Z-65a1745f-5fa2-4b85-b708-d2354615fa9e`: `48d8d217e8bb7bbf4db5a6eb1d1f6c89c2778125c3ec9a5c9a98464abff0fa5c`.
- Reihe 2, `2026-11-30T22-11-01.178Z-1312c58d-de74-43bb-98b8-52ad6cd3a118`: `86a8c631714c229e20e82bc6cc64fbdc9705ec59a8a10f5d5aca5f58289bcfde`.
