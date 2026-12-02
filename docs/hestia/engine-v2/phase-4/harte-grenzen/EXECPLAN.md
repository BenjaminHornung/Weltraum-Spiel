# ExecPlan für harte Schrittgrenzen

## Ziel und Ausgangspunkt

Ausgangspunkt ist Zusammenführung 2 auf `a78e2053`. Maßgeblich sind Abschnitt 5 des Standberichts und die Befunde 2 bis 5 zu Paket 2.3d. Bei 20 gleichzeitigen Kugeln wurden 244.092 Einheiten bei einem Soll von 6.000 beobachtet. Im Viadukt beanspruchten Standprüfung und Körperbildung einzelne Schritte für sich.

## Umsetzung und Zuständigkeit

1. Der Rust-Kern führt Eingriffe in Eingangsreihenfolge und bewahrt Arbeit zwischen Schritten. Der Schrittbericht belegt Annahme, Rückstau, Alter und verbrauchte Arbeit.
2. Standprüfung, Freigabe und Körperaufbau behalten ihren Fortschritt. Der Scheduler gibt Bruchplanung und Rückführung in jedem Schritt Zeit. Entscheidend für die Reihenfolge ist der Simulationszustand.
3. Der Kern entscheidet über Partikel und Materialverluste. Der Worker überträgt den Stoff zum Renderer. Bei der Übertragung von Teilmengen muss die Bilanz auch im Zwischenzustand stimmen.
4. Native Regressionen und die vier WASM-Bauarten prüfen. Im sichtbaren RX-Chrome dieselben Fälle zuerst gegen die Basis und dann gegen den Kandidaten messen. Das Ziel umfasst Wandzeit, Arbeitseinheiten, Zellbilanz, Wiederholung, Aufzeichnung und Bildkontrollen.

## Grenzen und Risiken

Standregel, Tragfähigkeit, Schuttschicht, Stoffwerte, Physikbibliothek und Zahl der Arbeiter bleiben außerhalb des Pakets. Geänderte Veröffentlichungsschritte können Aufprall und Endwelt verschieben. Durchschnitte können einen einzelnen Überlauf verdecken. Eine Prüfsumme benötigt einen festgelegten Endschritt und die zugehörige WASM-Datei.

## Fortschritt und Abnahme

Die Ausführung, tatsächlichen Prüfkommandos, Rohdaten und offenen Gates stehen in `ERGEBNIS.md`. Ein Arbeitsschritt mit unvollständiger Eigentumsübertragung oder falscher Bilanz sperrt die fachliche Abnahme. Stand und Ausgangsrevision sind über getrennte Git-Refs wiederherstellbar. Lieferung ausschließlich auf dem Feature-Branch.
