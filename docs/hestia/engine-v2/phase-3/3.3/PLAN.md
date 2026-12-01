# Paket 3.3 · Stadtblock

Grundlage sind die integrierte Engine und der gelieferte S01-Stadtblock. Das Spielfeld umfasst 64 × 64 m mit 0,125 m Zellmaß. Der Import erhält je Zelle das Material und die numerische Gruppe.

1. Das VOX-Gitter importieren und gegen die unabhängigen Material- und Gruppenraster des Lieferarchivs prüfen. Die Darstellung verwendet den vorhandenen G-Puffer.
2. Den vollständigen Block beim Laden prüfen. Im Bericht getrennt angeben, welche Standregel der Kern tatsächlich ausführt.
3. Die Stadt in der Übersicht zeigen und den gelieferten Containerstapel P03 an seinem Originalstandort erproben. Pose, Bewegungsfolge, Schrittzeit, Zellbilanz und Partikel stammen aus dem Kern.
4. Die Route im regulären Browserbuild prüfen, Bildfolge und Befunde sichern und auf einem eigenen Feature-Branch veröffentlichen.

## Nachprüfung am veröffentlichten Stand 59a65661

1. Das widersprüchliche Ladeergebnis reproduzieren und die Zuständigkeit für Spielgelände und platzierte Modelle mit den Lieferdaten vergleichen. Für jede Vergleichsmessung Geometrie, Materialien und Seed festhalten.
2. Zusätzlich zum ursprünglichen Schubs eine getrennte Greiferaktion auf denselben fünf Spielcontainern prüfen. Die Eingabepose und die anschließende Bewegung unter den tatsächlichen Kontakten gesondert erfassen.
3. Den normalen sichtbaren Chrome-Lauf mit frischem Produktbuild auf der RX wiederholen. Für jeden angeforderten Fall angeben, welche Eingabe, Bildfolge und Zeitmessung tatsächlich vorliegt.
