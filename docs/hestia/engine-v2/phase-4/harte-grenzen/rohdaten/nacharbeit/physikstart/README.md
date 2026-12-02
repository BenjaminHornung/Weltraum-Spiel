# Ursache der ersten Rapier-Spitze

Die Kontrolle lädt für jede Kombination einen frischen Node-Prozess mit sechs Rayon-Arbeitern. Verwendet wurde das unveränderte threaded-SIMD-WASM aus `8b33c0425e5b897a149d0d1e728c2450e40a3265` unter Windows x64, Node 26.13.0 und V8 14.6.202.34-node.40. [Rohdaten](node-v8-8b33c042.jsonl)

- WASM SHA-256 `b1bd11d7e28c542a1e947d1af4c9c6570f90f353254764efe3112bfe51048396`
- JavaScript-Glue SHA-256 `627d705e4714deef702b99a695cce2c16f21bbca5bab95b0eef25614e43b6a39`

In allen Varianten läuft die eigentliche Messszene frisch und mit gleichem Seed und Eingabeplan. Der statische Kontrolllauf macht vorher zwölf Schritte ohne Körper. Der Fluglauf erreicht vorher drei Schritte mit frei fliegenden Körpern und null Kontaktpunkten. Die Kontaktprobe erreicht vorher in einer eigenen Hallenszene zwei wache Körper und 50 Solver-Kontaktpunkte. Die letzte Variante schaltet die verzögerte Kompilierung in V8 aus und lässt die Vorprobe aus. [Messskript](probe.mjs)

| Vorprobe | Dacherstfreigabe Schritt 82, 0 Kontaktpunkte (Physik / Kern ms) | Erster Dachkontakt Schritt 139, 4 Kontaktpunkte (Physik ms) | Hallenkugel Schritt 2, 50 Kontaktpunkte (Physik / Kern ms) |
|---|---:|---:|---:|
| Keine | 8,736 / 9,709 | 3,126 | 19,817 / 27,797 |
| Statische Szene | 12,488 / 13,617 | 3,877 | 20,010 / 28,799 |
| Freier Flug | 0,100 / 0,959 | 3,639 | 4,694 / 11,667 |
| Voxelkontakt | 0,097 / 0,660 | 0,810 | 0,307 / 2,633 |
| V8 kompiliert vorab | 0,060 / 0,240 | 0,752 | 0,464 / 4,453 |

Der erste aktive Körper und der erste Voxelkontakt lösen Kosten auf unterschiedlichen Codepfaden aus. Nur beim Kontaktversuch werden beide vor der Messszene ausgeführt. V8 verschiebt mit Vorabkompilierung rund 34–39 ms in die Modulkompilierung. Die beiden Endhashes sind je Szenerie in allen fünf Varianten gleich (`18f8fe20c47d20cf` und `c2ce16cd8891f12a`). Dieser Versuch isoliert die Ursache am alten WASM. Die Lade- und Freigabezeiten des Produktpatches benötigen einen eigenen Browserlauf.

## Reproduktion

Im Repo-Stamm ausführen. Optional kann der Pfad eines getrennt aufbewahrten Ordners mit dem alten threaded-SIMD-Bundle nach den beiden Fallargumenten angegeben werden.

```powershell
$probe = 'docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/nacharbeit/physikstart/probe.mjs'
foreach ($target in 'roof','contact') {
    foreach ($mode in 'cold','static','flight','contact') {
        node $probe $mode $target
    }
    node --no-wasm-lazy-compilation $probe eager $target
}
```
