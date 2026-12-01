# Gegenprobe mit der ursprünglichen WASM-Prüfvorlage

Die unveränderte Prüfvorlage aus `Hestia_23c_Pruefbelege.zip` lief mit echter Uhr zweimal für jeden Fall und jede Bauart. Jede Wiederholung ergab denselben Endhash und denselben Hash der Schrittfolge. Die Zell- und Massenbilanz stimmte auf jedem geprüften Schritt. Die Schrittzahlen beginnen bei eins.

| Bauart | Fall | Schritte | Erster Körper | Erster Bruch in mehrere Körper | Erste Rückführung | Endzustand |
|---|---|---:|---:|---:|---:|---|
| scalar | hall-baseline | 600 | 15 | 104 | 229 | `9368f89147bd5f15` |
| scalar | hall-continuous | 600 | 15 | 182 | 313 | `ebbef3d884e6b42e` |
| scalar | hall-empty-commands | 600 | 15 | 104 | 229 | `9368f89147bd5f15` |
| scalar | hall-impact-pressure | 900 | 15 | 178 | 411 | `dd48e8bf07489547` |
| scalar | hall-limit1 | 900 | 15 | – | 149 | `759d58d142affd28` |
| simd | hall-baseline | 600 | 15 | 104 | 217 | `11aeeb78cd565516` |
| simd | hall-continuous | 600 | 15 | 182 | 314 | `a11eb06428415ba2` |
| simd | hall-empty-commands | 600 | 15 | 104 | 217 | `11aeeb78cd565516` |
| simd | hall-impact-pressure | 900 | 15 | 178 | 411 | `34c8656b2b0f0112` |
| simd | hall-limit1 | 900 | 15 | – | 149 | `f5aaa17e43133510` |

Bei `hall-limit1` prüft das historische Skript auf mehrere neue Körper. Den tatsächlich abgeschlossenen Bruch mit einem Kindkörper und Partikeln weist der native Integrationstest nach.

Das [Rohdatenarchiv](WASM-GEGENPROBE.zip) enthält sämtliche Eingaben, Schrittberichte und Zusammenfassungen. SHA-256 `d71f1f10d7be28187b5744b4b7c9be6d7961af7240ece95694e509d6a24239fb`.
