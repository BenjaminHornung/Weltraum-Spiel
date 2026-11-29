# Kernstatus 2.3b

Die [Schnittstelle](../SCHNITTSTELLE.md) beschreibt die Exportnamen, Szene-IDs und neuen Trefferkoordinaten für den Browser-Agenten.

## Szenen und Materialbruch

Die Grundplatte des Sprengplatzes reicht bis 4 m. Radius 14 entspricht 1,75 m. Bei einem Treffer an der Oberfläche bleibt daher ein durchgehender Boden unter der Mulde. S, M und die Kugel am Überhang liegen 20 Zellen höher. Die zehn Treffer und die Ruhezeit bleiben im gleichen Takt.

Die Halle hat eine durchgehende Dachplatte mit 100.352 Zellen. Der Fuß-Edit räumt einmal 1.152 Stützzellen. Der Turm hat 55.296 Bauwerkszellen. Die Sprengung entfernt 4.608 Fußzellen. Der Rest mit 50.688 Zellen erhält einen horizontalen Impuls am Fuß und kippt nach −X. Mit Boden haben die Szenen 147.584 bzw. 108.544 Zellen.

Ein starker Kontakt ab mehr als der achtfachen Materialfestigkeit vergrößert den Bruchradius. Der Kern skaliert ihn mit der Kubikwurzel des Kraftverhältnisses und der größten Musterkantenlänge aus `materials.json`. Der Radius endet bei 32 Zellen. Die aufgetrennten Nachbarflächen folgen den Materialregionen des Voronoi-Musters. Die Aufprallstelle kann zusätzlich Zellen absplittern. Die vorgefertigten Dachfugen aus 2.3 entfallen.

## Turm · Kontaktfolge

Vor der Korrektur traf der Fuß in Schritt 27 bei 17,0° auf den Boden. Der stärkste Messpunkt lag bei Weltkoordinate `[16,782; 0,240; 10,005] m` und 0,00 m über der Schnittfläche. Die Kontaktkraft betrug 24,7 MN. Die Mitte der Turmspitze lag noch auf 11,20 m. Bereits im nächsten Schritt gab es 74 Körper. Im Kontrolllauf mit unterdrücktem Körperschaden richtete sich der Turm nach dem Fußkontakt wieder auf.

Der Kern verteilt Lasten an Stirnflächen schlanker Körper mit dem projizierten Längsanteil auf den geschätzten Materialquerschnitt. Die Druckfestigkeit relativ zur lokalen Bruchfestigkeit steht in `materials.json`. Bei Seitenlast bleibt die lokale Festigkeitsprüfung maßgeblich. Die Winkeldämpfung sinkt mit der Kubikwurzel des Volumens oberhalb von 1 m³. Kleine Bruchstücke behalten die bisherige Dämpfung.

| Schritt | Neigung | Mitte der Spitze | Tiefste Ecke der Spitze | Körper | Kontakt |
|---|---:|---:|---:|---:|---|
| 10 | 10,2° | 12,07 m | 11,81 m | 1 | |
| 31 | 31,5° | 10,42 m | 9,63 m | 1 | Fuß. Maximal 22,0 MN roh, 6,6 kN effektiv am Turm |
| 99 | 56,0° | 7,64 m | 6,39 m | 1 | Fuß. 2,51 MN roh, 1,76 kN effektiv am Turm |
| 120 | 70,0° | 5,46 m | 4,01 m | 1 | |
| 140 | 87,2° | 2,29 m | 0,78 m | 1 | |
| 143 | 90,2° | 1,72 m | 0,22 m | 1 | Schaft. 3,45 MN effektiv am Turm |
| 144 | | | | 103 | Aufprallteilung |

Die Oberfläche des Bodens liegt bei 0,25 m. Der erste Kontakt über der Bruchfestigkeit des Turms von 18 kN lag am unteren Schaft, etwa 0,97 m über der Schnittfläche. Sein Weltpunkt war `[18,246; 0,250; 7,375] m`. Der Fußkontakt zuvor konnte den Boden beschädigen. Im nativen Regressionstest trat der Schaftkontakt mit derselben Pose in Schritt 142 ein. Der Materialpunkt wurde dort auf 0,875 m über der Schnittfläche gerastert. Die Stichproben enthalten Rohkräfte, effektive Kräfte und die Körperzahl vor und nach der Teilung. [Turm-Kontakte](TURM-KONTAKT.json)

## Funktionsproben

Der verschärfte Regressionstest prüft die Orientierung, die tiefste Ecke der Turmspitze und den Materialpunkt beim ersten freigegebenen Körperschaden. Ohne Drucklastverteilung löst der Fußkontakt bei 31,5° den Bruch aus. Mit der früheren festen Winkeldämpfung fehlt der spätere schädigende Schaftkontakt. Beide Fehlerproben schlugen gezielt fehl.

Nativ, in Scalar und in SIMD fiel das ungeteilte Dach 3,993 m vor dem ersten schädigenden Dachkontakt. Danach entstanden 45 Physikfragmente. Der Turm lag in beiden WASM-Proben bei 90,2° mit seiner tiefsten Spitzecke auf rund 0,22 m, bevor er sich in Schritt 144 in 103 Körper teilte. Die Zell- und Massenbilanz blieb in allen Bauwerksproben exakt.

| Einzelwelle mit 6 ms Arbeitsbudget | Scalar | SIMD |
|---|---:|---:|
| M, 5.000 entfernte Zellen | 16 Schritte | 18 Schritte |
| Kugel, 4.992 entfernte Zellen | 13 Schritte | 17 Schritte |

Die ungetaktete SIMD-Probe mit zehn Treffern vor der Turm-Nacharbeit entfernte 59.559 Zellen. Beide damaligen Funktionsproben endeten mit leerer Warteschlange und exakter Bilanz. Kein Körper fiel unter die Welt.

| Zehn Treffer | Nativ | SIMD |
|---|---:|---:|
| Längste Wartezeit ab erkannter Abtrennung | 20 Schritte | 38 Schritte |
| Längste Welle ab Treffer | 23 Schritte | 44 Schritte |
| Wellen mit höchstens 18 Schritten | 6 von 10 | 5 von 10 |
| Notausgang Fragmente / Schritte | 156 / 10 | 137 / 9 |

`build.ps1 test` meldete 14 grüne Tests und `72/72 Referenzfälle stimmen`. Beide WASM-Smokes bestanden M, Kugel, Halle und Turm.

Die gemeinsam gemessene Browser-Grenze von 16,7 ms je Schritt bleibt für den Controller offen. Am Körperlimit kann der Kern den Notausgang ab zehn Warteschritten nutzen. Die äußere Schranke bleibt 60. Eine bereits abgelaufene Freigabe hat Vorrang vor dem geschätzten Arbeitsbudget.

## Bauen und prüfen

```powershell
$pwsh = 'C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe'
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
foreach ($mode in @('test','native','wasm-scalar','wasm-simd')) {
    & $pwsh -NoProfile -File engine/hestia-core/build.ps1 $mode
}
& $node engine/hestia-core/wasm-smoke.mjs scalar
& $node engine/hestia-core/wasm-smoke.mjs simd
& $node engine/hestia-core/wasm-calibrate.mjs simd repeat-sphere 3541
& ./engine/hestia-core/target/release/sprengplatz.exe halle 361
& ./engine/hestia-core/target/release/sprengplatz.exe turm 361
& ./engine/hestia-core/target/release/sprengplatz.exe repeat-sphere 3541
```

Der native Läufer gibt Schrittzeiten, den erreichten Simulationstakt, bewegte Körper, Aufprallfragmente, Bodenschäden und Bilanzabweichungen aus. `releaseWaveSteps` misst jede Welle ab dem Treffer. `releaseWaitMaxSteps` beginnt mit der erkannten Abtrennung.

| WASM | SHA-256 |
|---|---|
| Scalar | `6421707df45cd5e1d34373d87873fc372ca68bd3cb29b1c60100c2023198b47a` |
| SIMD | `2e13b5465caf17b2bb461ad03165ee5e72eb03641ebd68ad4ba74b6588b49f4b` |

## Threads · lokale Bestandsaufnahme

Unter `C:/IFI_SourceCode/Utils/Rust/rustup-home/toolchains` liegt nur Stable. `rust-src` dieses Toolchains und `wasm-bindgen-rayon` fehlen im geprüften Bestand. Rayon 1.12.0 und rayon-core 1.13.0 liegen im Cargo-Cache. Das gepinnte Rapier bietet `parallel` mit Rayon und `parry3d/parallel`.

Der spätere Browser-Bau braucht eine festgelegte Nightly-Version mit `rust-src`, `wasm32-unknown-unknown`, eine mit Atomics neu gebaute Standardbibliothek (`-Z build-std=panic_abort,std`) und geteilten WASM-Speicher. `wasm-bindgen-rayon` initialisiert den Thread-Pool nach dem Web-Bindgen-Start. Der Browser braucht dafür Cross-Origin Isolation. Die Kompatibilität mit dem gepinnten Rapier und wasm-bindgen 0.2.130 bleibt zu prüfen. Die Umsetzung wartet auf Freigabe. [Cargo-Dokumentation](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std), [wasm-bindgen-rayon](https://github.com/RReverser/wasm-bindgen-rayon#building-rust-code)
