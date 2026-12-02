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

## Nacharbeit ab 8b33c042

Maßgeblich sind der Abschnitt „Kernpaket Harte Grenzen“ in `STAND.md` bei `7d284304` und die dort ausgewerteten RX-Läufe. Der bisherige Ergebnisbericht und seine Rohdaten bleiben als Ausgangsvergleich erhalten.

1. Zehn disjunkte Arbeitspreise anhand tatsächlicher Arbeit, Zeit und Einheiten im isolierten Ausgangsstand messen. Auf denselben Szenen die festen Preise prüfen, einschließlich langsamer Einzeloperationen. Unterbrochene Arbeit und Zeitmessung dürfen die deterministischen Entscheidungen nicht beeinflussen.
2. Fortlaufende Schnitte und Bruchpläne bis zur wirklichen Übergabe verfolgen. Den Schnitt, der das Dach trennt, durch identische abgeschnittene Eingabefolgen ermitteln. Die Altersprüfung zählt auch bereits begonnene Arbeit und die noch ans Gelände gebundenen Zellen. Absolute erste Bewegung in F4 und bei der Hallendachsprengung erfassen.
3. Die erste Aktivierung von dynamischen Körpern mit und ohne Aufwärmen vergleichen. Den Testlauf während des Ladens vom Produktweltzustand isolieren. Dekodierung und Aufbau des echten Stadtpakets über den Produktlader in Scheiben messen, einschließlich der längsten Einzelzeit.
4. Verhaltensprüfungen nativ ausführen, alle vier WASM-Bauarten bauen und die tatsächlich geladenen Dateien prüfen. Die maßgebliche sichtbare RX-Serie läuft dreimal je Fall mit SIMD6. Serielle Bauarten und der Haufen mit 800 Körpern liefern getrennte Vergleichswerte. Fremdlast über 15 % je Lauf kennzeichnen.
5. Für alle 38 Fälle beide Wiederholungen und fünf Threadzahlen je SIMD-Art prüfen und Aufzeichnungen neu binden. Lagune, Wüste, Sprengplatz und Licht auf dem ausgelieferten Stand prüfen sowie die Wüstenabweichung am gleichen Simulationszustand untersuchen. Zahlen, Rohdaten und PASS/FAIL je Auftragspunkt nach `ERGEBNIS.md` übernehmen. Auf dem bestehenden Feature-Branch liefern.

Bei einer Budget- oder Bestandsverletzung wird der verursachende Übergang vor der Endmessung korrigiert. Verfehlte Zeit- und Altersziele werden mit Schritt, Lauf und Arbeitsphase festgehalten. Frühere Läufe und Prüfsummen bleiben auf ihren tatsächlichen Quellstand bezogen.
