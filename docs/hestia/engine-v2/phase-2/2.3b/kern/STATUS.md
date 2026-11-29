# Kernstatus 2.3b

Die [Schnittstelle](../SCHNITTSTELLE.md) beschreibt die Exportnamen, Szene-IDs und neuen Trefferkoordinaten für den Browser-Agenten.

## Diagnose Überlast · 30.11.2026

### Befund aus der Browserreihe

Die WASM-Reihe stammt von `75941797`. Der RTX-Hallenlauf 02 uncapped hatte auch mit 45 Aufprallfragmenten eine anhaltende Last. In Schritt 3.809 schliefen alle 19 Restkörper. Die Rückführung nahm 73,4 ms ein. Rapier meldete 0 ms. Der RTX-Turmlauf 03 uncapped blieb auch mit 103 Aufprallfragmenten im gleichen Zustand. In Schritt 4.879 entfielen 44,7 ms auf die Rückführung und 0 ms auf Rapier. In beiden Schritten gab es keine abgeschlossene Rückführung und keinen anstehenden Aufprallschaden. [Browserreihe](../paket-23b-01/raw.json)

Der Kern rasterte den großen Restkörper vollständig, bevor er dessen Aufwand mit dem Budget verglich. Ein verworfener Versuch begann im nächsten Schritt erneut. Das erklärt die dauerhafte Last auch bei der üblichen Fragmentzahl.

Der Turm erzeugte zunächst 103 Fragmente. Im RTX-Lauf 01 uncapped folgten 13 Schritte später 73 aus einer weiteren Teilung. Im Arc-Lauf 01 bei 20 FPS verarbeitete der Kern den ersten Bodenschaden im relativen Schritt 141 nach Freigabe des Turms und den Körperbruch in Schritt 142. Im RTX-Lauf 01 uncapped kam die Teilung in Schritt 141 und der Boden folgte in Schritt 142. Der alte Vorrang hing an der Parität des absoluten Schritts. Die Uhr konnte die Verarbeitung zusätzlich verschieben. Mit der alten Paritätsregel produziert die Fehlerprobe bei einem um einen Schritt verschobenen Start eine andere Schadensfolge.

Bei den zehn Kugeln lagen zehn Schritte in den Rohberichten über 16,7 ms. Sechs enthielten Freigabe und Collider-Neuaufbau. Drei enthielten Rückführung ohne Freigabe. Der verbleibende Schritt 800 im RTX-Lauf 02 brauchte 17,5 ms in Rapier und 17,7 ms insgesamt. Der längste Schritt war 822 im selben Lauf mit 20,9 ms insgesamt, 16,3 ms Physik und 4,4 ms Rückführung. Die Meldung von Rapier-Zeit allein erlaubt keine Zuordnung zu Solve, Kontaktsuche oder Unterbrechung des Workers.

### Änderungen

- Die Rückführung prüft den Mindestaufwand vor dem Rastern. Große Körper oberhalb des maximalen Zeitfensters bleiben mit ihrer Masse und Kollisionsform als schlafende Voxel-Körper in Rapier. Die Diagnose meldet dafür `retainedLargeBody`. Bei zulässiger Größe kann die Rasterplanung bei Ablauf des Budgets abbrechen. Der Körper behält bis zur vollständigen Übergabe alle Zellen.
- In Halle und Turm läuft die Schadensfolge nach Simulationsschritten. Wenn Boden- und Körperschaden ausstehen, bearbeitet der Kern einen Bodenschaden vor dem nächsten Körperschaden. Die absolute Schrittnummer und die CPU-Reserve bestimmen diese Reihenfolge nicht mehr. Rückführung startet dort, sobald alle Körper schlafen und keine Schäden mehr anstehen.
- Bei großen Bauwerkskörpern bereitet der Kern die Aufprallteilung im Kontaktschritt vor. Im zugehörigen späteren Schritt ersetzt er den Körper und übergibt die Collider. `impactBodyPlanningMs` und `impactBodyTransferMs` melden beide Anteile. Die Übergabe bleibt atomar, damit jede Zelle ihren Besitzer behält.
- Bei einer Physikreserve ab 8 ms lässt der Sprengplatz 5 ms Abstand für Schwankungen. Die Freigabe erhält weniger Zeit. Die Rückführung wartet auf sinkende Physiklast.

### Fehlerproben

- Ohne Prüfung des Mindestaufwands versuchte der Testkern, 20.736 Zellen eines schlafenden Körpers auf einmal zurückzuführen. Der Test schlug mit einer statt null Rückführungen fehl.
- Mit der alten Paritätsregel änderte sich die Schadensfolge bei einem um einen Schritt verschobenen Start. Der wiederhergestellte Kern erzeugt in der nativen Prüfung bei beiden Startschritten und künstlich erhöhter Physikreserve dieselben Ereignisse. Die Halle zählt 45 Aufprallfragmente, der Turm 103.

### Prüfung vor dem Folgeversuch

Die ungetaktete SIMD-Diagnose lief in Node über je 1.600 Bauwerksschritte und 3.481 Sprengplatzschritte. Sie prüfte die Zell- und Massenbilanz in jedem Schritt. Die Bauwerkszahlen stimmten mit der nativen Ablaufprüfung überein. Nach Schritt 750 kostete dort kein Schritt mehr als 16,7 ms.

| Szenario | Aufprallfragmente | Schritte > 16,7 ms | Längster Schritt | Schlechteste 60 Schritte im Mittel |
|---|---:|---:|---:|---:|
| Halle | 45 | 5 | 35,7 ms | 4,25 ms |
| Turm | 103 | 7 | 39,9 ms | 8,08 ms |
| Zehn Kugeln | 0 | 3 | 19,3 ms | 10,07 ms |

Beim Turm lagen 21,3 ms Vorbereitung in Schritt 172. Die Übergabe folgte in Schritt 174 mit 4,2 ms und 35,6 ms Rapier-Zeit. Die Hallenvorbereitung dauerte 30,2 ms in Schritt 89. Die Übergabe dauerte 8,1 ms in Schritt 91. Die großen Einzelspitzen bleiben sichtbar, obwohl der Kern die beiden Arbeitsanteile getrennt ausführt.

Beim Sprengplatz kamen die drei verbleibenden Ausreißer aus Physik und Freigabe. Der längste enthielt 16,94 ms Physik und 2,17 ms Freigabe. Die Rückführung trug in dieser Probe zu keinem Ausreißer bei. Die längste Wartezeit blieb 60 Schritte. Die Warteschlange war am Ende leer, der Notausgang gab 186 Fragmente frei. Die 16,7-ms-Grenze für die zehn Kugeln bleibt damit offen. Die Zeitlupen-Untergrenze von 0,5 und die Browserzeiten der neuen Bauart gehören in den getakteten Lauf des Controllers.

## Folgeversuch mit zehn Kugeln · 30.11.2026

Je eine ungetaktete SIMD-Diagnose in Node mit 3.481 Schritten, 120 Schritten Abstand zwischen den Treffern, 6 ms Arbeitsbudget, Partikelschwelle 8 und Körperlimit 150. Ein neuer Treffer führte in der Basisprobe alte Fragmente zurück in die Zusammenhangsprüfung. Beim siebten Treffer war das älteste Fragment bereits 52 Schritte alt. Bei der Freigabe in Schritt 741 lag der Höchstwert bei 72 Schritten. Der 60-Schritte-Vorrang greift bei freigabefähigen Fragmenten in der Warteschlange.

| Basisschritt | Gesamt | Physik im Vorschritt | Physik | Andere Arbeit |
|---|---:|---:|---:|---|
| 602 | 17,43 ms | 7,65 ms | 9,36 ms | 7,91 ms Zusammenhangsprüfung |
| 721 | 17,01 ms | 8,88 ms | 11,18 ms | rund 5,82 ms Edit und weitere Kernarbeit, sechs geänderte Blöcke |
| 546 | 16,72 ms | 12,37 ms | 11,72 ms | rund 5,00 ms übrige Kernarbeit, darin Aufprallersatz mit drei neuen Körpern |

Alle drei Basisschritte meldeten 0 ms Freigabe aus der Warteschlange. Bei einer Physikzeit ab 11,67 ms im Vorschritt lassen Reserve und Sicherheitsabstand höchstens das Mindestfenster von 0,25 ms. Die reguläre Freigabe berechnet Kosten für neue Körper und Collider-Blöcke. Der 60-Schritte-Vorrang umgeht dieses Budget. Der Aufprallersatz läuft über einen eigenen Pfad und kann sein Startbudget überschreiten. In beiden Proben gab es je einen Schritt mit mindestens zwei neuen Körpern ab 384 Zellen. Keiner davon war ein Ausreißer. Der Partikel-Notausgang blieb in der Basisprobe bei höchstens 16,60 ms Gesamtzeit. Der betreffende Schritt 545 brauchte 12,37 ms für Physik und 4,04 ms für Freigabe, davon 3,69 ms für Collider.

Der Sprengplatz gibt Fragmente ab 32 Warteschritten auch unterhalb des Körperlimits budgetiert als Partikel frei. Unter den wartenden Kandidaten bleiben kleine, bei gleicher Größe weiter entfernte Fragmente zuerst an der Reihe. Der 60-Schritte-Vorrang bleibt bestehen. In der Änderungsprobe folgte auf 13 Physikschritte ab 11,67 ms weder ein neuer Körper noch eine Collider-Freigabe über 0,1 ms oder ein Notausgang.

| Ergebnis | Basis | Änderung |
|---|---:|---:|
| Schritte über 16,7 ms | 3 | 0 |
| Längster Schritt | 17,43 ms | höchstens 15,70 ms |
| Längste Wartezeit | 72 Schritte | 41 Schritte |
| Notausgang, Fragmente / Schritte | 231 / 20 | 133 / 24 |
| Längster Schritt mit Notausgang | 16,60 ms | 11,87 ms |
| Wartende Fragmente am Ende | 0 | 0 |
| Fehler in Zell- oder Massenbilanz | 0 | 0 |

Die Änderung bleibt im Kern. Die Node-Probe erfüllt beide Grenzen. Die Browserabnahme steht aus. Der Regressionstest prüft, dass die Freigabe ohne Budget wartet, ein 31 Schritte altes Fragment als Körper freigibt und ein 32 Schritte altes als Partikel. Mit einer absichtlich auf 33 erhöhten Schwelle meldete der Test null statt einer Partikelfreigabe. Nach der Wiederherstellung bestand er.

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

Nativ, in Scalar und in SIMD fiel das ungeteilte Dach rund 3,99 m vor dem ersten schädigenden Dachkontakt. Danach entstanden 45 Physikfragmente. Der Turm lag in beiden WASM-Proben bei 90,2° mit seiner tiefsten Spitzecke auf rund 0,22 m, bevor er sich in Schritt 144 in 103 Körper teilte. Die Zell- und Massenbilanz blieb in allen Bauwerksproben exakt.

| Einzelwelle mit 6 ms Arbeitsbudget | Scalar | SIMD |
|---|---:|---:|
| M, 5.000 entfernte Zellen | 21 Schritte | 16 Schritte |
| Kugel, 4.992 entfernte Zellen | 18 Schritte | 15 Schritte |

Die ungetaktete SIMD-Probe mit zehn Treffern vor der Turm-Nacharbeit entfernte 59.559 Zellen. Beide damaligen Funktionsproben endeten mit leerer Warteschlange und exakter Bilanz. Kein Körper fiel unter die Welt.

| Zehn Treffer | Nativ | SIMD |
|---|---:|---:|
| Längste Wartezeit ab erkannter Abtrennung | 20 Schritte | 38 Schritte |
| Längste Welle ab Treffer | 23 Schritte | 44 Schritte |
| Wellen mit höchstens 18 Schritten | 6 von 10 | 5 von 10 |
| Notausgang Fragmente / Schritte | 156 / 10 | 137 / 9 |

`build.ps1 test` meldete 17 grüne Tests und `72/72 Referenzfälle stimmen`. Native, Scalar und SIMD bauten. Beide WASM-Smokes bestanden M, Kugel, Halle und Turm.

Am Körperlimit kann der Kern den Notausgang ab zehn Warteschritten nutzen. Ab 60 Warteschritten hat ein freigabefähiges Fragment Vorrang vor dem geschätzten Arbeitsbudget.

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
| Scalar | `e555279bc184b2e0e07146dc5f532172ae0aa4f55f9411b7c934eac3f7da4488` |
| SIMD | `769b2f708767e429328525a5732a192e31780136e69ee2a55d57ddd228269a64` |

## Threads · lokale Bestandsaufnahme

Unter `C:/IFI_SourceCode/Utils/Rust/rustup-home/toolchains` liegt nur Stable. `rust-src` dieses Toolchains und `wasm-bindgen-rayon` fehlen im geprüften Bestand. Rayon 1.12.0 und rayon-core 1.13.0 liegen im Cargo-Cache. Das gepinnte Rapier bietet `parallel` mit Rayon und `parry3d/parallel`.

Der spätere Browser-Bau braucht eine festgelegte Nightly-Version mit `rust-src`, `wasm32-unknown-unknown`, eine mit Atomics neu gebaute Standardbibliothek (`-Z build-std=panic_abort,std`) und geteilten WASM-Speicher. `wasm-bindgen-rayon` initialisiert den Thread-Pool nach dem Web-Bindgen-Start. Der Browser braucht dafür Cross-Origin Isolation. Die Kompatibilität mit dem gepinnten Rapier und wasm-bindgen 0.2.130 bleibt zu prüfen. Die Umsetzung wartet auf Freigabe. [Cargo-Dokumentation](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std), [wasm-bindgen-rayon](https://github.com/RReverser/wasm-bindgen-rayon#building-rust-code)
