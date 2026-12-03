# Befund: Die Prüfsumme der Welt hängt vom Abholen der Änderungen ab

Stand 03.12.2026, Planer. Anlass: Fund 5 der Gleichlauf-Prüfung (`BEFUND_Gleichlauf_Kern.md`), dort am Quelltext belegt. Hier mit eigenem Lauf nachgemessen.

## Messung

Ausgelieferter Kern von `87f242df` (SIMD-WASM ohne Threads, SHA-256 `41806fff62e702da…`), in Node. Stadtfall F4 (Kugel bei Zelle (238, 40, 266), Radius 10, Stoß 2,0 in Schritt 30), 300 Schritte. Vier Läufe, die sich nur darin unterscheiden, wie oft der Aufrufer die Änderungen für die Anzeige abholt. Skript: `rohdaten/hash_abruf.mjs.txt`, Ausgabe: `rohdaten/hash_abruf_ergebnis.txt`.

| Abholen | Prüfsumme Schritt 29 | Schritt 31 | Schritt 300 |
|---|---|---|---|
| `take_changes` nach jedem Schritt | `fd968fa446fa2a56` | `e7b98743e41649d1` | `3240b570af05365e` |
| `take_display_changes` nach jedem Schritt | `fd968fa446fa2a56` | `e7b98743e41649d1` | `3240b570af05365e` |
| `take_changes` nach jedem 7. Schritt | `fd968fa446fa2a56` | `e2c07623d5985f69` | `7aa02c9c21e70215` |
| nie | `578d27fcb6fc54de` | `6b23814c44f9d1ee` | `a6a5f3ae35207b29` |

Die Welt selbst ist in allen vier Läufen gleich. Am Ende stehen überall dieselben Zahlen: 2.859.297 feste Zellen, 762 lose Zellen, 157 Körper mit 82.004 Zellen, 102 Flugpakete, 1.366 verlorene Zellen.

## Urteil

- Die Prüfsumme enthält Puffer, die nur der Anzeige dienen (geänderte Blöcke, neue und entfernte Körper, Partikel). Wer anders abholt, bekommt eine andere Prüfsumme bei gleicher Welt.
- Heute fällt das nicht auf, weil der Worker nach jedem Schritt abholt und alle Vergleiche so laufen.
- Für E10 (mehrere Rechner vergleichen ihre Welt) ist das ein Fehler: Zwei Teilnehmer mit gleicher Welt würden sich gegenseitig als abweichend melden, sobald einer seltener abholt. Ohne Abholen wachsen die Puffer außerdem unbegrenzt.

## Was daraus folgt

Eine eigene Prüfsumme der Weltwahrheit ohne Anzeigepuffer und ohne den Stand „schon gemeldet". Abnahme: derselbe Lauf mit Abholen nach jedem Schritt, nach jedem 7. Schritt und ohne Abholen ergibt in jedem Schritt dieselbe Prüfsumme. Alle Bezugsprüfsummen ändern sich dabei einmal; deshalb gehört das in ein Paket, das die Bezugswerte ohnehin neu setzt, nicht in die laufende Nacharbeit.
