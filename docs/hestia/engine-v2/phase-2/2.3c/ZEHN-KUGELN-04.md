# Zehn Kugeln unter gemessener Fremdlast

Fable 5.2 High verglich die sechs regulären RTX- und Arc-Läufe in `abnahme-23c-04` anhand der Schrittberichte und der Hostprotokolle. Der dritte RTX-Lauf zählt vollständig. In Schritt 73 verfehlte er die 25-ms-Grenze mit 28,1 ms und in Schritt 916 mit 25,1 ms. Das Mittel seines teuersten Fensters aus 60 Schritten betrug 9,55 ms bei einem Ziel von 8 ms.

| Lauf | Längster Schritt in ms | Teuerstes 60er-Fenster in ms je Schritt |
|---|---:|---:|
| RTX 1 | 15,7 | 5,86 |
| RTX 2 | 21,1 | 7,95 |
| RTX 3 | 28,1 | 9,55 |
| Arc 1 | 16,9 | 6,19 |
| Arc 2 | 14,8 | 6,00 |
| Arc 3 | 15,7 | 6,15 |

Schritt 73 fügte in allen sechs Läufen fünf Körper hinzu. Der Kern meldete jeweils 32 wache Körper, 171 Kontaktpaare, einen Physik-Teilschritt und 5.487 Arbeitseinheiten. In den fünf anderen Läufen dauerte derselbe Schritt 10,9 bis 12,7 ms. Im dritten RTX-Lauf dauerten auch andere Kernschritte und die Renderarbeit auf dem Hauptthread länger. Das teuerste Sekundenfenster lag bei allen sechs Wiederholungen in derselben Phase der Simulation.

Die beiden langsameren RTX-Läufe hatten je rund 19,5 % mittlere Fremdlast, zeigten aber unterschiedliche Schrittzeiten. Aus den vorhandenen Proben lassen sich CPU-Takt, Temperatur und Kernzuordnung für den einzelnen Schritt nicht bestimmen. Eine Änderung der Zulassung neuer Körper wäre ein gesonderter Versuch. Sie könnte die Reaktion verzögern und müsste sowohl die Spitzen als auch das teuerste Sekundenfenster verbessern.

[Gesamte Hauptreihe](abnahme-23c-04/raw.json)
