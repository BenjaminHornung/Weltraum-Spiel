# Rückführung bei der ersten Verwendung

Im sichtbaren RX-Pilot belegt F2 in Schritt 94 für die Rückführung 4,180 ms bei 495 Einheiten. Die Collider-Aufbereitung belegt separat 0,785 ms bei 492 Einheiten. In diesem Schritt wird kein Körper zurückgegeben. Die atomare Rückgabe von vier Körpern folgt in Schritt 95. Dort belegt die Rückführung 1,030 ms bei 208 Einheiten. [RX-Pilot](../pilot-rx/F2/simd-6t-1.json)

Die Kontrolle startet für jede Variante einen frischen Node-Prozess mit sechs Rayon-Arbeitern. Sie lädt die identische Stadtdaten-Datei und das threaded-SIMD-WASM aus dem RX-Pilot. Eingaben, Arbeitsgrenzen und Endschritt stammen aus dessen Aufnahme. [Messskript](probe.mjs) · [Rohdaten](f2-pilot-node-v8.jsonl)

- Node 26.13.0 und V8 14.6.202.34-node.40 unter Windows x64
- WASM SHA-256 `187ce13d4e794bdfd0a72d8be2af3cb026c437ac55d8d74efbebc094bcecd907`
- Stadtdatei SHA-256 `29c4a8695e4b7f6266da0bae25956f20362fc06f9f234f4b7ab00eb15130e46c`

| Variante | Modulkompilierung ms | Schritt 94 Rückführung / Kern ms | Schritt 95 Rückführung / Kern ms |
|---|---:|---:|---:|
| Kalt | 5,022 | 5,358 / 9,171 | 1,433 / 6,347 |
| V8 kompiliert vorab | 50,922 | 0,389 / 4,317 | 0,141 / 4,967 |
| Zweite Welt nach echter F2-Rückführung | 4,511 | 0,312 / 4,300 | 0,164 / 4,520 |

Alle drei Läufe erreichen am Schritt 900 den RX-Hash `12b569df773665cc`. Die Vorprobe der dritten Variante endet in ihrer eigenen Welt bei Schritt 98 mit Hash `b5417cf49e94eb0a`. Die Arbeitsmengen in Schritt 94 und 95 bleiben konstant. Das stützt verzögerte V8-Kompilierung als Ursache des größten Teils dieser beiden Spitzen. Der Tarif für wiederholte Rasterarbeit benötigt davon getrennte Messwerte.

Der Produktpatch nutzt eine kleine isolierte Ladeprobe. Der native Test belegt aktive Voxelkontakte, blockierte Rasterplätze und vier bilanzierte Zellen, die den echten Rückführungspfad bis zur Veröffentlichung durchlaufen. Die Lade- und Arbeitszeit des Patches wird separat im Produkt geprüft. [Nativer Test](../kern/rueckfuehrung-starttest.txt)

## Wiederholte Rasterarbeit

F5 belegt im selben RX-Pilot in Schritt 278 für die Rückführung 7,665 ms bei 5.999 Einheiten. Eine separate Node-Profiler-Stichprobe auf denselben WASM- und Stadtdaten erfasste bei abgeschalteter Lazy-Kompilierung in diesem Schritt weiterhin 8,186 ms bei 5.999 Einheiten. Das erfasste Fenster (Schritte 270 bis 360) enthielt 120 von 134 Stapelproben unter der Rückführung. Die prominentesten konkreten Unteraufrufe der Rasterphase waren `nearest_free`, `Blocker::overlaps`, Voxelbereichssuche und Parrys exakte Quader-Schnitttests. Die Profiler-Zeiten dienen der Zuordnung, da die Stichprobe die Laufzeit beeinflusst. [F5 im RX-Pilot](../pilot-rx/F5/simd-6t-1.json)

## Reproduktion

Im Repo-Stamm ausführen. Die Befehle lesen das unveränderte Pilot-Bundle aus `../Harte-Grenzen-Nacharbeit-Pilot/dist`. Ein anderer Ordner mit denselben Artefakten kann als zweites Argument nach der Variante angegeben werden.

```powershell
$probe = 'docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/nacharbeit/rueckfuehrungsstart/probe.mjs'
node $probe cold
node --no-wasm-lazy-compilation $probe eager
node $probe warmed
```
