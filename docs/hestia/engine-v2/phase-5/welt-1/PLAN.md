# Welt 1 · Arbeitsplan und Datenvertrag

## Ziel und Grenzen

Die Umwelt folgt je 64-m-Bereich dem abgeschlossenen Schritt des Rechenkerns. Grundlage ist Bild 1 bei 61a05973. Die Physik, ihre Ausgaben, die drei gesperrten TypeScript-Dateien und Browser-Abhängigkeiten bleiben unberührt. Keine Spielregeln. E9 trennt die verbindliche Rechnung von der Grafik.

## Eigentum und Reihenfolge

1. Der Hauptfaden empfängt einmal ready und danach jeden Schritt aus simulation.worker.ts. Er gibt die Geländeanteile von Changes unverändert an umwelt/umwelt.worker.ts weiter. Keine Übertragung der Puffer, die der Renderer noch braucht.
2. engine/hestia-umwelt übernimmt vollständige 16³-Blöcke in der Reihenfolge des Kerns. Achsen X, Y nach oben, Z. Index x + 16 y + 256 z, Bit 0 zuerst. Zellkante 125 mm. Ein Stoffbyte je Block oder 4096 je gemischtem Block. Die Kennung bezieht sich auf den jeweiligen Standort. Fehlende Stoffauskunft bleibt unbekannt.
3. Schritt 0 ist die Startbelegung. Auf Schritt N folgt genau N+1. Bei Lücken oder Wiederholungen Fehler melden. Das Budget zählt Arbeit in der Simulation. Uhr und Grafikkarte entscheiden ausschließlich über Messung und Darstellung.
4. Eine feste Zelle sperrt 16.711.680 Volumenteile. Schutt und Wasser teilen diese Menge. Die Basis hat kein Feld für lose Mengen. Für den Folgeeinbau braucht es Zellindex, Stoff und Volumenteile je Änderung, einschließlich Leerung. Keine Ableitung aus Partikelpositionen.
5. Sicherungspunkte müssen Identität, Takt, ausstehende Arbeit und Divisionsreste enthalten. Nur vollständig geprüfte Abbilder übernehmen. Bei Fehler bleibt der vorherige Stand gültig.

## Phasen, Prüfung und Rückweg

- [x] 0 Quellen vor Einbau prüfen. Vier Nachrechnungen, Standort und Vorherbild, eigener Worker, Speichern, Laden und Node-Gegenprobe.
- [x] 1 Bildgrundlage und Küste mit den Farb- und Kontrastmaßen der Vorlage prüfen. H scheitert am Kontrast.
- [x] 2 Krater, Becken, Überhang und Verdrängung durch feste Zellen geprüft. Lose Mengen fehlen in der Eingabe. F verfehlt.
- [x] 3 Wetter über 30 Tage und Tageszeit im Browser geprüft. Zwei Einzelwerte außerhalb des Regenbands.
- [x] 4 Luft an sechs Windlinien, Wand, Ecke und Nebel geprüft. Kartenwechsel dauert 1.694 Schritte.
- [x] 5 Nässe, Schnee, Gewitter und Pflanzenwind geprüft. Beim Gewitter übersteigt die Umweltzeit die Grenze.
- [x] 6 Wüstenstandort und zweite Landschaftsgeneration. Kernrand und Wiederholung mit zwei Seeds geprüft.
- [ ] 7 Kopplungsvertrag mit Prüffällen. A bis N über die Endfassung wiederholen.

Pro Stufe einen abgegrenzten Git-Stand veröffentlichen. Nach Fehlern bleiben frühere Messungen dem jeweiligen Stand zugeordnet. Rückweg über den letzten geprüften Stand im eigenen Branch. Die Umwelt darf keinen Rückkanal in die Physik erhalten. Risiken sind veraltete Eingaben, Überlauf der Volumenkonten, unbeschränkte Arbeit, Doppelzählung der Sonne und Licht durch geschlossene Wände.

## Ablaufprotokoll

11.12.2026 · Bildbasis und Zielbilder geprüft. Der historische Git-Verweis f9811ec fehlt im lokalen Verlauf. Die gelieferten Objekte der beiden aktuellen Branchspitzen lassen sich direkt unter ihren vollständigen Kennungen lesen. DevToolbox steht in dieser Sitzung nicht zur Verfügung. Ersatz sind dieser Plan, Git-Diff, gezielte Laufprüfungen und Rohdaten im Berichtsordner. Zeitmessungen halten die mit dem Kernagenten vereinbarte exklusive Dateisperre.
