# Hestia R: Wiederholung der Forschungsprobe

## Veröffentlichung in diesem Forschungsbranch

Der Forschungsbericht und die beiden ZIP-Archive werden mit gesonderter Nutzerfreigabe vom 1. Dezember 2026 in `research/hestia-reports-2026-12-01` veröffentlicht. Die Aussagen im Bericht über den reinen Lesezugriff beziehen sich auf die abgeschlossene Forschungsphase vor dieser Freigabe. Bericht und ZIPs sind bytegleich mit der gelieferten Fassung. Die neun Bilddateien liegen zusätzlich unter `hestia_r/images/`, damit der Bericht auf GitHub angezeigt werden kann.

## Lieferung und wichtigste Grenze

Dieses Paket enthält den ausgeführten Forschungsstand vom 1. Dezember 2026.
Der Bericht heißt `Hestia_Regel_R_Bericht_2026-12-01.md` und liegt neben dem
Ordner `hestia_r`. Beide ZIPs in **denselben Zielordner** entpacken:

- `Hestia_R_Code_und_Eingaben_2026-12-01.zip`: Code, Tests, unveränderte
  Referenzquellen, vollständige verwendete Eingaben und eingefrorene Kataloge.
- `Hestia_R_Messungen_und_Bilder_2026-12-01.zip`: Rohrechnungen, Zeugen,
  Zusatzprüfungen, Ereignisse, Voxelzustände, neun CPU-Bilder und Prüfprotokolle.

Die Dateien im GitHub-Repository wurden nicht verändert. Diese Probe ist kein
integrierter Rust-, WASM-, Rapier- oder Browserlauf. R_full erfüllt das Ziel auf
den 27 alten unabhängigen Stufen, übersieht jedoch 11 von 15 unzulässigen feinen
Balken. Am Wohnblock ist kein Geschosseinsturz entstanden. Die Tragfähigkeit
des nach Fugenöffnung berührenden Körpers bleibt ungeklärt.

Alle `results/` sind ausgeführte Daten. `data/city_reference/` enthält dagegen
auch ausdrücklich archivierte ursprüngliche Eingaben und Ergebnisse. Ein
archiviertes Quellenurteil wurde nicht als neuer Solverlauf ausgegeben.

## Umgebung

Gemessene Versionen: Python 3.12.14, NumPy 2.3.5, SciPy 1.17.0, Pillow 13.0.0.
Die exakten Python-Abhängigkeiten stehen in `requirements.txt`. Der optionale
native Höhendurchlauf benötigt einen lokalen C++17-Compiler. Er wird aus dem
mitgelieferten `native_sweeps.cpp` gebaut. Es ist kein vorkompiliertes Objekt
erforderlich. Die Python-Ausführung bleibt verfügbar, braucht für große
Höhendurchläufe aber deutlich länger.

Alle folgenden Befehle im **Elternordner von `hestia_r`** ausführen. Für lokale
Imports und vergleichbare Threadzahl:

```bash
export PYTHONPATH="$PWD:$PWD/hestia_r${PYTHONPATH:+:$PYTHONPATH}"
export OPENBLAS_NUM_THREADS=1
export OMP_NUM_THREADS=1
python -m pip install -r hestia_r/requirements.txt
python hestia_r/native_sweeps.py --build
```

Der `pip`-Schritt ist nur erforderlich, wenn die drei Bibliotheken fehlen. Die
gelieferten Experimente wurden mit bereits vorhandenen Bibliotheken gerechnet.
Die Renderer-Schrift DejaVu Sans wird, wenn vorhanden, verwendet; andernfalls
nimmt Pillow seine Standardschrift. Das verändert die Physik nicht.

## Gespeicherte Resultate prüfen, ohne Optimierer neu zu starten

```bash
python hestia_r/verify_delivery.py
python -m unittest discover -s hestia_r/tests -v
python hestia_r/cases.py
python hestia_r/run_reference.py --scope audit
python hestia_r/evaluate.py
python hestia_r/build_report.py
```

`verify_delivery.py` vergleicht alle ausgelieferten Dateien gegen
`package_manifest.json`, liest die Hauptzählungen, prüft die Zahl der Bilder
und die vorhandenen Massen-/Ereignisnachweise. Vor dem nativen Build ausführen,
wenn ausschließlich die originalen Paketdateien auf Bytegleichheit geprüft
werden sollen. Das Build schreibt den lokalen Buildbeleg neu.

Der nativen Regressionstest ist ohne gebaute Bibliothek ausdrücklich
übersprungen. In der gelieferten abschließenden Suite wurde die Bibliothek
gebaut und der Test ausgeführt. Die Testzahl und vollständige Ausgabe stehen
in `evidence/final_test_receipt.json` und `evidence/final_tests.log`.

`cases.py` prüft einen vorhandenen Katalog. Es friert ihn ohne ausdrückliches
`--replace` nicht neu ein. Die Versionen 1, 2 und 3 sind mit ihren tatsächlichen
Zeitpunkten erhalten. Bei eigenen neuen Versuchen eine Kopie des Pakets
verwenden, damit Originalzeugen und Bericht erhalten bleiben.

## Statische Experimente neu rechnen

Die folgenden Befehle ersetzen ihre jeweiligen lokalen Ergebnisdateien.
Referenzläufe haben getrennte Zeitlimits pro innerem und äußerem LP. Je nach
Maschine können neue Zeitlimitfälle auftreten. Ein neues `unknown` muss stehen
bleiben, bis ein separat gespeicherter gültiger Zeuge oder eine gültige äußere
Grenze die Einzellast klärt. Es gibt keine Garantie für identische Laufzeiten,
LP-Basen oder zeitabhängige Lokalisierungen.

```bash
python hestia_r/run_reference.py --scope small
python hestia_r/run_reference.py --scope small-unit --alternate-backend --time-limit 30
python hestia_r/baseline.py --scope small
python -m hestia_r.run_rules --scope small --sweep-backend native

python hestia_r/run_reference.py --scope city
python hestia_r/run_reference.py --scope city-unit --alternate-backend --time-limit 30
python hestia_r/baseline.py --scope city
python hestia_r/city_ds.py
python -m hestia_r.run_rules --scope city --workers 3 --sweep-backend native
python hestia_r/base_additional.py

python hestia_r/run_reference.py --scope asymmetric --time-limit 30
python hestia_r/span_study.py
python hestia_r/span_study.py --rules-only
python hestia_r/cost_probe.py --with-rule --sweep-backend native
python hestia_r/evaluate.py
python hestia_r/build_report.py
```

`city_ds.py` verwendet im ursprünglichen gespeicherten Lauf den Python-Sweep.
Er kann für eine zusätzliche ausdrücklich gekennzeichnete Wiederholung mit
dem bereits geprüften nativen Backend aufgerufen werden:

```bash
python -c 'from hestia_r import native_sweeps, city_ds; native_sweeps.enable(); city_ds.run_city()'
```

Das ändert das Backend, nicht die D/S-Materialzuordnung. Der rohe gespeicherte
Lauf wird dadurch lokal überschrieben; Originaldateien vorher kopieren.

`--resume` ist bei den Hauptreferenzen und R verfügbar. Es übernimmt nur
passende eigene Ergebnisse mit geprüften Eingabe-/Quellhashes. Nicht mit einem
frischen vollständigen Neuversuch verwechseln. Die affine Zusatzprüfung ist
ein exakter positiver Zeuge derselben Basisaufgabe. Sie verändert die 18
ursprünglichen `unknown`-Zeilen des Wohnblocks nicht.

Die asymmetrische Dicke-5-Referenz bleibt im ausgelieferten Ergebnis
**ungeklärt**. Ihr R-Zertifikat ist kein unabhängiger Referenzerfolg. Die zwei
asymmetrischen Fälle und die zwei äußeren symmetrischen Stützenvarianten sind
gezielte spätere Ergänzungen, nicht die unangetastete 26er-Prüfmenge.

## Voxelbewegung und Bilder wiederholen

```bash
python -m hestia_r.collapse --extra-actions 10
python -m hestia_r.render_collapse
python hestia_r/results/collapse_full_columns_runner.py
```

Der erste Befehl führt die originalen Fußabrisse und nötigenfalls den klar
getrennten Zusatzversuch bis zum ersten R-Befund aus. Der letzte entfernt
gesondert alle Originalzellen der acht vollständigen EG-Stützen. Bauteilgruppen
werden nur zur Auswahl manueller Entnahmen verwendet. Die Statik, tatsächliche
Trennung und Körperbildung kennen keine Geschosse oder vorgegebenen Risse.

Großer gespeicherter Fußlauf: 72 Ereignisse, erste R-Fugenöffnung bei zusätzlichem
Eingriff 16, genau 268 gemeldete Fugen, zwei Komponenten, null Fallweg, null
Aufpralle, `kinematic_rest_contact_statics_unresolved`. Der vollständige
Stützenlauf entfernt 2.016 Zellen/9.450 kg ohne R-Befund. Neun Hauptbilder liegen
in `images/`; ihre genauen Zustände in `results/collapse_states/`.

Die Hauptlaufquelle wurde unverändert in
`evidence/executed_sources/collapse.py` gesichert, die Ganzstützenquelle in
`evidence/executed_sources/collapse_full_columns.py`. Nach diesen Läufen wurden
zwei anhand konkreter Regressionen gefundene Grenzfälle korrigiert: Abschluss
bei einem ersten Fall genau in Aktion 8, sowie strikt größere statt größer-oder-
gleicher Aufprallenergie. Die großen Ergebnisse haben null Aufpralle und sind
von diesen nicht betretenen Zweigen unverändert. Manifest und Verifikations-
dateien dokumentieren die genauen Quellenunterschiede. Keine pauschale
Bytegleichheit der aktuellen und ausgeführten Collapse-Quelle wird behauptet.

Ein neuer R-Lauf kann am Zeitlimit einen anderen Teil der Achsen fertig lösen
und dadurch eine andere heuristische Bruchfläche wählen. Die gespeicherten
Fugen sind exakt wiederzugeben; ihre Auswahl ist kein Beweis einer eindeutigen
physikalischen Erstrissstelle. Ein Kontakt zwischen bereits bewegten Körpern
ist hier nicht allgemein gelöst. Berührung ohne Fallspalt wird nicht zu einem
erfundenen Aufprall gemacht.

## Dateien und Begriffe

| Datei/Ordner | Bedeutung |
|---|---|
| `bounded.py` | Kleine vollständige rationale Grundform, numerische Kandidaten mit exakter Prüfung |
| `bounded_sweep.py` | Separate vollständige exakte Alternative O(n² log n) |
| `bounded_affine.py` | Linearer ausreichender positiver Zeuge; Scheitern bleibt unknown |
| `rule_r.py` | Beide Höhenrichtungen, begrenzte Fugen, gekoppelte Achsscheiben, Originalfugen-Nachweis |
| `incremental.py` | Tatsächlich örtlicher Geometriecache; globale LP-Nachführung noch nicht integriert |
| `baseline.py` | Treuer Nachbau der heutigen ersten Zell-Trennentscheidung und originales kleines D/S |
| `run_reference.py` | Unveränderte Referenz, beobachtende Zeugenaufnahme, unabhängige Kontrollen, separate Zusatzläufe |
| `data/github_exact/` | Bytegenaue GitHub-Quellen; andere Arbeitskopien haben teils eine zusätzliche Leerzeile |
| `data/case_catalog*.json` | Einfrierung, kanonische Identität und Quellenaliase |
| `results/evaluation*.json,csv` | Deduplizierte Wertung, Not-checked- und Primär-/Zusatzstatus |
| `results/reference*.json` | Frische Primärreferenzen, Solverzeugen und gesonderte Zusatzprüfungen |
| `results/span_study.json` | Alle 24 feinen Balken, drei Vergleichsformen und Referenz |
| `results/cost_probe.json` | 300.000 Zellen, gezählte Arbeit und örtlicher/freier Cachevergleich |
| `results/collapse_events.*` | Vollständige Ereignisfolge mit Bilanz |
| `images/collapse_01.png` bis `_09.png` | Reale CPU-Darstellungen gespeicherter Zustände |

`complete=false` ist kein Standnachweis. Ein gültiger positiver Überlastbefund
kann trotzdem bereits vorhanden sein. `no_finding` ist nur das Ausbleiben eines
Widerspruchs in den implementierten notwendigen Prüfungen. Die Stadtwertung
vergleicht verschiedene innere Modelle und wird deshalb als Modellabweichung
bezeichnet. Der Bericht endet mit der vollständigen Liste **Nicht gemacht**.

Unfertige verworfene Entwicklungsläufe und lokale Python-/Compiler-Caches sind
nicht Teil der Lieferung. Die ausgeführten finalen Quellen, Rohdaten und
einschlägigen roten/grünen Regressionsprotokolle bleiben enthalten.
