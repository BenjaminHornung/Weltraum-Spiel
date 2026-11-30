# Bildfolgen der Bauwerkszenen

Die Testszene öffnet über `?engineV2=einsturz&bauwerk=referenzhalle`. Im Feld „Auflager“ die Gruppe wählen und „Auflager entfernen“ drücken. Die Oberfläche zählt ab eins, der Worker übergibt den Index ab null an `World.submit_support_group`.

| Bauwerk | Wert für `bauwerk` | WASM-ID | Gruppen |
|---|---|---:|---:|
| Referenzhalle | `referenzhalle` | 6 | 4 |
| Referenzturm | `referenzturm` | 7 | 4 |
| Zweigeschossiges Referenzhaus | `referenzhaus` | 8 | 4 |
| Referenzbrücke | `referenzbruecke` | 9 | 4 |
| Treppenbogen | `referenzbogen` | 10 | 2 |
| Referenzüberhang | `referenzueberhang` | 11 | 3 |
| Hohlturm | `hohlturm` | 12 | 2 |
| Haus am Hang | `hanghaus` | 13 | 1 |
| Felsüberhang | `felsueberhang` | 14 | 1 |
| Brücke zwischen Felsen | `felsbruecke` | 15 | 2 |
| Massivturm zum Vergleich | `turm` | 3 | Bestehender Turmeingriff |

## Lauf

Den fertig gebauten Browser einschließlich des zu prüfenden WASM-Artefakts verwenden. Aus `apps/weltraum-browser` ausführen.

```powershell
$node = 'C:\IFI_SourceCode\Temp\Hestia\node22-toolchain\node-v22.23.5-win-x64\node.exe'
& $node .\node_modules\@playwright\test\cli.js test --config playwright.engine-v2.config.ts tests/engine-v2/reference-scenes.spec.ts
```

Jeder der elf Fälle schreibt `bildfolge.md`, `bildfolge.json` und die verlinkten PNG-Dateien in sein Playwright-Ausgabeverzeichnis. `HESTIA_V2_CASE_DIR` legt das Stammverzeichnis fest. Für eine einzelne Folge den Filter `--grep "^.*Bildfolge hohlturm$"` ergänzen.

## Messpunkte

1. Der Test lädt die Szene über ihren normalen Einstieg. Er prüft im ersten Kernschritt, dass das Gelände alle Ausgangszellen enthält und keine Arbeit wartet.
2. Der Test entfernt die Auflager in aufsteigender Nummer über die sichtbaren Bedienelemente. Er fotografiert den ersten Schritt mit tatsächlich entfernten Zellen. Vor dem nächsten Eingriff wartet er auf die Verarbeitung. Sobald ein Körper sich bewegt, bleibt die restliche Szene ohne weitere Eingriffe.
3. Der Test erfasst den Bewegungsbeginn und die folgenden 480 Schritte oder 30 ruhige Schritte in Folge. Er speichert bei anhaltender Bewegung ein zweites Bewegungsbild. Bei den Vergleichstürmen prüft er, ob der beim Bewegungsbeginn größte Körper um mindestens zehn Grad kippt. Ein Aufprallbild verlangt einen vom Kern gemeldeten oder verarbeiteten Aufprallschaden. Das Bruchbild verlangt die Übergabe an mehrere neue Körper. Die Rohdaten führen auch einzelne abgesplitterte Zellen auf.
4. Vor jeder Aufnahme wartet der Test auf einen fertigen GPU-Frame des beobachteten Schritts. Die Simulation wartet auf die nächste Schrittanforderung, während Playwright das Browserbild aufnimmt. Die Rohdaten enthalten Schrittberichte, Übergabe-IDs, Pose und ID des größten Körpers sowie SHA-256 für jedes PNG und für die verwendete WASM-Datei. Der Test prüft Zell- und Massenbilanz in jedem Schritt.

Der Einzelschrittbetrieb dient der Zuordnung von Bild und Simulation. Die Lastmessung läuft mit der normalen Worker-Uhr.
