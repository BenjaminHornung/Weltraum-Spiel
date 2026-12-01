# CPU-Prüfungen auf den finalen WASMs

Alle acht Replays stimmen im Endzustand mit 2.3d (`d9a4b2dc`) überein. Je Fall hat der Prüflauf zwei Durchgänge und vergleicht jeden physischen Schrittbericht ohne Zeitmesswerte. Die SHA-256 im jeweiligen Replay entspricht dem geladenen finalen Modul.

| Szene | Scalar 2.3d | Scalar Integration | SIMD 2.3d | SIMD Integration |
|---|---|---|---|---|
| halle | e7bd4f5b53f560cf | e7bd4f5b53f560cf | 5c7f82fcc2a79077 | 5c7f82fcc2a79077 |
| turm | bc38088b77900208 | bc38088b77900208 | fecc8aaccf411003 | fecc8aaccf411003 |
| haus | b0b33d614ba1b8a2 | b0b33d614ba1b8a2 | 4d5529fd9ff0a757 | 4d5529fd9ff0a757 |
| repeat-sphere | 688fe0ad44fdbf1e | 688fe0ad44fdbf1e | d7d1c2829af59dd3 | d7d1c2829af59dd3 |

Die Rohdaten der finalen Durchgänge stehen in [final](final/). Die gleichnamigen Dateien eine Ebene darüber dokumentieren die Vorprüfung. Die Referenzen liegen in [2.3d/auswertung](../../phase-2/2.3d/auswertung/).

## Ausgeführte Prüfungen

| Prüfung | Ergebnis |
|---|---|
| `node engine/hestia-core/wasm-repeat.mjs VARIANTE halle turm haus repeat-sphere` für scalar und simd | PASS, acht Endhashes |
| `node engine/hestia-core/wasm-smoke.mjs VARIANTE` für scalar und simd | PASS, M, sphere, halle, turm und platte je Variante |
| `node tests/engine-v2/lagune-hoehen.mjs` im App-Ordner | PASS, Seeds 17845293 und 781346, je 262144 Säulen, zusätzlicher Legacy-Heightmap-Test |
| `node tests/engine-v2/fels-unterseiten.mjs BASIS.bin VERWORFEN.bin` im App-Ordner | PASS, sämtliche Felder identisch zur [historischen Messung](../../phase-3/3.1/messungen/fels-basis/unterseitenvergleich.json). Basis und Endstand je 5513 Unterseiten, verworfener Stand 15924 und 10940 zusätzliche gegenüber der Basis. Kern weist den verworfenen Stand mit `unstable initial geometry` ab. |
| `npm run test -- tests/unit/lagoon-plants.test.ts tests/unit/engineV2LightBounds.test.ts` im App-Ordner | PASS, drei Tests |
| `node_modules/.bin/tsc.cmd --project ../../docs/hestia/engine-v2/integration-1/pruefungen/tsconfig.engine-v2.json --pretty false --listFiles` im App-Ordner | PASS, 49 eigene TypeScript-Dateien einschließlich eingebundener Deklarationen und Konfiguration |

Als Basis- und Negativarchiv dienten `phase-3/3.1/messungen/fels-basis/untergrund-17845293.bin` und `phase-3/3.1/messungen/fels-rx-endstand-02/verworfene-belegung.bin`. Die in den Replay-Rohdaten enthaltenen Zeiten stammen aus parallel laufenden Korrektheitsprüfungen. Für den Leistungsvergleich gelten die gesondert erfassten Messläufe.
