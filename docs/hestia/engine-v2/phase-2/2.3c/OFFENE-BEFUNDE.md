# Hestia Engine V2 · Offene Befunde nach Paket 2.3c

Diese Liste gehört in die 2.3c-Export-ZIP. Grundlage sind die [Messungen im Browser und im Kern](native-02/BERICHT.md) sowie [Fables aktualisierte Analyse](vorberechnung-fable/ARCHITEKTUR-PHYSIKSPITZEN.md). Der aktuelle Arbeitsstand baut auf `7f4ac819` auf und umfasst den kürzeren Collider-Aufbau, das Release-Profil (`lto = "fat"`, `codegen-units = 1`) sowie den bit-identischen Parry-Patch ([parry3d-voxels-narrow-phase.patch](../../../../../engine/hestia-core/vendor/parry3d-voxels-narrow-phase.patch)).

## Erledigte Prüfungen (2.3c)

| Thema | Ergebnis |
| --- | --- |
| Rapier-Phasen messen (P0) | **Erledigt.** Temporäre Messung im nativen Kern belegt: `narrow_phase` (`contact_manifolds_voxels_voxels`) beansprucht 89,6–95,0 % der Physikzeit (Solver 4,1–6,8 %, Solver-Graph 0,2–0,5 %, Broadphase 0,3–0,6 %). [Messdaten](native-02/BERICHT.md#rapier-phasenmessung-p0-release-profil-p2-und-bit-identischer-parry-patch) |
| WASM-Build (P2) und Parry-Narrow-Phase | **Umgesetzt und verifiziert.** `lto = "fat"` + `codegen-units = 1` sowie der bit-identische Parry-Voxel-Patch senken die Physikzeit um 38–66 % bei unveränderten Zustands-Hashes in nativ, WASM-Scalar, WASM-SIMD und Browser (4.169/4.169 identische `repeat-sphere`-Schritte). Alle 7 Browser-Fälle auf RTX und Arc liefen mit **0 Schritten über 25 ms** und minimalem Zeitlupenfaktor **0,983** (trotz ~38 % Hintergrundlast). |
| Atomarer Hallenbruch (P4) | **Entschärft.** Der Erstbruch mit 25 Fragmenten sank im Browser von 33,8 ms (RTX) / 25,0 ms (Arc) auf **10,2 ms** (`8,8 ms` Physik) bzw. **10,8 ms** (`9,4 ms` Physik). Eine gröbere Erstteilung ist für 2.3c nicht mehr erforderlich. |

## Weitere Prüfungen

| Thema | Befund und nächster Prüfpunkt |
| --- | --- |
| Vollständige Abnahmeserie (`run.mjs`) | 64 Hauptläufe und vier Worker-Halbtaktläufe sind abgeschlossen. Im regulären Betrieb verfehlte der dritte RTX-Kugellauf die Schritt- und Sekundengrenze. Im Halbtakt überschritten alle vier Fälle 25 ms. Die beiden Hausfälle überschritten auch 8 ms im Sekundenmittel. [Abschlussbericht](ABNAHME.md) |
| Rückführung bei halbem Prozessortempo | Bei der Halle auf der Arc entfielen in Schritt 492 von 25,2 ms insgesamt 25,1 ms auf die Rückführung. Beim Haus auf der Arc waren es bis zu 39,0 ms. Als Folgearbeit den Aufwand vor der tatsächlich abgeschlossenen Übergabe prüfen. |
| Gezielte CCD für Bauwerke (P3) | Bei Bedarf für größere 2.4-Szenen prüfen. Die damaligen Einzelproben lagen bei höchstens 22,2 ms je Schritt und 0,1255 m Eindringtiefe. |

Die Vierergrenze bei hoher Kontaktlast (P4) ist verworfen. Sie verlängerte die Freigabe von 121 auf 165 Schritte und erhöhte die Summe wacher Kontaktpunkte um 12,8 %. [Vorher-Nachher-Vergleich](native-02/BERICHT.md#versuch-mit-kleineren-freigabegruppen)

## Entscheidungen des Eigentümers

Für den Abschluss von 2.3c gelten folgende Entscheidungen:

- Jeder Schritt darf auch bei Überlast höchstens 25 ms dauern. Bei einem Konflikt hat die Schrittzeit Vorrang vor der Reaktionszeit.
- Wache Kleinkörper bleiben Körper. Das bisherige Fugenraster gilt weiter.
- Die ursprüngliche 15-%-Grenze wurde am 30. November 2026 aufgehoben. Die tatsächliche Fremdlast wird für jeden Lauf ausgewiesen. Frühere Fehlversuche behalten ihre damalige Wertung.

## Paket 2.4 und später

| Thema | Voraussetzung |
| --- | --- |
| Ferne Inseln in niedrigerem Takt rechnen (P9) | An den Simulationsbereich koppeln und die Spielerposition als deterministische Eingabe erfassen. Übergänge bei Kollisionen prüfen. |
| Mehrere WASM-Threads (P10) | Freigabe für COOP/COEP und Rust-Nightly. Zuerst nativ nachweisen, dass serieller und paralleler Betrieb dieselben Ergebnisse liefern. |
| Lösergraph inkrementell aktualisieren (P7) | Nur vertiefen, wenn P0 einen hohen Anteil des Graph-Neuaufbaus zeigt. Größeren Patch für die eingebundene Rapier-Kopie gesondert freigeben. |
| Gröbere Kollisionsvoxel für ferne Körper (P11) | Entscheidung zu D2. Spalten, Überlappungen sowie Übergänge und Rückführung ins feine Raster prüfen. |
| Teilinsel-Schlaf und getrennte Physikwelten (P8/P14) | Teilinsel-Schlaf braucht Regeln für Auflage und Wecken. Ein hartes Nullsetzen der Geschwindigkeit fällt außerhalb des heutigen Vertrags. Getrennte Physikwelten erst bei unabhängigen Schauplätzen prüfen. Sie helfen einer einzelnen Kontaktinsel nicht. |

Weniger Solver-Iterationen (P12) verschlechterten die Ruhe bereits im Versuch. GPU-Physik, Quader- oder Hüllkörper als Ersatz für die Voxel-Form und das Verteilen eines einzelnen Physikschritts auf mehrere Takte fallen außerhalb des beschlossenen 2.3c-Designs.
