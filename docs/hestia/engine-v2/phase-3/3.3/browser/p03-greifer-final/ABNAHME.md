# Stadtblock und Containerstapel · Endabnahme

Historischer Versuch am früheren Stand. Die Gruppenprüfung und der separate Greiferversuch zählen für die geforderte Abnahme jeweils nicht. [Berichtigter Ergebnisbericht](../../ERGEBNIS.md)

**2 von 2 Produkttests bestanden.** Im sichtbaren Chrome 158.0.8127.37 auf der Radeon RX 7900 XTX meldeten beide Prüfungen der geladenen S01-Geometrie `true`. Die Kamera zeigte den ganzen Stadtblock und beide Aktionen. Auch nach Rückkehr über den echten Browsercache blieb der Hinweis „Standregel der Ausgangsszene bestanden. Der Containerstapel ist beweglich.“ sichtbar. [Browserfenster mit Bedienfeld](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtfenster.png) · [Rückkehrprotokoll](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/zurueck.json)

| Aktion | Eingabe und beobachtetes Ergebnis | Kernschritte bis Ruhe | Kernzeit p95 / max. | WASM-Aufruf p95 / max. |
|---|---|---:|---:|---:|
| Stapel anstoßen | Der sanfte Schubs bewegte fünf Container. Alle fünf kamen aufrecht zur Ruhe. | 189 | 0,20 / 13,50 ms | 0,20 / 13,60 ms |
| Stapel drehen und loslassen | Der Greifer drehte den frischen Stapel aktiv auf 45°. Nach der Freigabe und der weiteren simulierten Drehung lagen zwei Container seitlich, einer kopfüber. Zwei blieben überwiegend aufrecht. | 220 | 0,20 / 0,20 ms | 0,20 / 0,20 ms |

Beim Loslassen standen alle fünf Hochachsen bei 45°. In Ruhe lagen sie in Instanzreihenfolge bei rund 0°, 180°, 97°, 11° und 97°. Die tatsächliche Drehung zwischen Freigabe und Ruhe betrug rund 45°, 135°, 52°, 56° und 52°. Beide Läufe erhielten alle 74.240 Zellen. Der Kern meldete null Partikel. [Greiferprotokoll mit Posen und Einzelzeiten](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/greifer.json) · [Schubsprotokoll](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/stadtblock.json)

### Bildfolge des Greifers

[Stapel vor Eingabe](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/greifer-vorher.png) · [Aktiv gedreht, Schritt 0](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/greifer-gedreht.png) · [Frei in Bewegung, Schritt 5](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/greifer-bewegung.png) · [Ruhe, Schritt 220](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/greifer-ruhe.png)

Die Nahkamera blieb für die ganze Folge fest. Bei Schritt 0 ist die angehobene, geneigte Geometrie über dem sichtbaren Sockel zu sehen. Das Ruhebild zeigt eine deutlich niedrigere, breitere Anordnung und die nun freie Sicht auf den Baukörper dahinter. Die teilweise verdeckten Einzelorientierungen stammen aus den jeweiligen Kernposen. [Schubs vor Eingabe](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/vorher.png) · [Schubs in Bewegung](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/bewegung.png) · [Schubs in Ruhe](stadtblock-Stadtblock-Über-7187b-egung-Ruhe-und-freie-Kamera/ruhe.png)

Die GPU-Lichtkontrolle ergab für die Stadt 33.479 und für die Container 43.235 Bodenpixel, die beim Ausschalten der jeweiligen Verschattung direktes Sonnenlicht erhielten. Null geprüfte Pixel wurden dabei dunkler. Die sichtbaren Produkttests nutzten das SIMD-WASM mit SHA-256 `ab4f36a5f8f4cf0bfeadbe011aba91916fabdf06ca287d8f1e5c38afb12cf210`. Die mitgebaute Scalar-Datei hatte SHA-256 `daf901bb4b8939eb3afd9634a86f103f034b9c8b7011c8b58385abc10acdaa55`. Produktbundle `index-BOCB23gQ.js`, SHA-256 `2c444f7f198dc837f4f1ef9f6e249102298fcb53d9b9f9d72fef2cc5abf25fe7`. [Lichtmessung](shadows-Stadt-und-Kisten-w-fd2bc-bare-Schatten-auf-den-Boden/schatten.json)
