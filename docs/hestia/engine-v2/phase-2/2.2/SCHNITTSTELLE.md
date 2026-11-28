# Paket 2.2 · Arbeitsvertrag Kern ↔ Browser

Stand: 2026-11-28 · Erweitert [2.1/SCHNITTSTELLE.md](../2.1/SCHNITTSTELLE.md) für Paket 2.2 aus [Phase-2.md](../../Phase-2.md) mit den Ergänzungen des Eigentümers im ExecPlan-Fortschrittsprotokoll. Was hier nicht geändert ist, gilt aus 2.1 weiter. Der Kern-Agent trägt die genauen Namen und Felder ein, sobald sie stehen, mit Datum; der Browser-Agent arbeitet dagegen.

## Schreibgrenzen

Wie in 2.1, Dokumente unter `docs/hestia/engine-v2/phase-2/2.2/kern/` bzw. `.../2.2/browser/`. Messdaten unter `docs/hestia/engine-v2/phase-2/2.2/<lauf-tag>/`. `package.json`, `package-lock.json`, Vite-/TS-Konfiguration und der alte Schnittpfad bleiben unverändert; sonst anhalten und melden.

## Fachliche Regeln

1. **Besitz.** Jede Zelle gehört zu jedem Zeitpunkt genau einem Besitzer: Gelände oder genau einem Körper. Entfernte Zellen sind ab dem Änderungsschritt weg. Abgetrennte Teile bleiben Gelände (statisch, sichtbar, kollidierend), bis sie freigegeben werden.
2. **Freigabewarteschlange.** Abgetrennte Teile werden über die folgenden Schritte nach Zeitbudget als Körper freigegeben. Zusammenhangsprüfung und Erzeugen großer Änderungen dürfen sich über Schritte verteilen. Ziel: kein Simulationsschritt über 16,7 ms bei M und Kugelexplosion im Browser.
3. **Änderungsarten.** `Grenade` bleibt als feste Lastklasse M aus 2.1 eigener Messfall (5.000 Zellen an `[112,31,80]`, Definition unverändert). Neu ist `Sphere { center, radius, impulse }`: entfernt genau die belegten Zellen in der Kugel, kein Auffüllen auf eine Sollzahl, radialer Impuls auf die daraus freigegebenen Bruchstücke (vom Kugelzentrum weg, abnehmend mit Abstand). Werte für den Messfall dokumentieren.
4. **Trümmerregeln.** Teile unter einer Zellzahl werden reine Darstellungspartikel (keine Rapier-Körper). Ruhende Körper schlafen. Lange ruhende Trümmer werden wieder Gelände. Obergrenze aktiver Körper. Alle Schwellen sind benannte Werte im Kern und im Bericht dokumentiert.
5. **Überlastregel.** Gemessen wird, wie viele gleichzeitig bewegte Körper das Budget trägt. Darüber läuft die Simulation kurz langsamer als Echtzeit, mit Untergrenze (Zeitlupenfaktor dokumentiert). Die Bildrate der Darstellung bleibt stabil.
6. **Haufen.** Testgelände `TerrainKind::Haufen`, Adresse `/?engineV2=haufen`: 200 unregelmäßige Bruchstücke (aus dem Bruchmuster, 50–500 Zellen, wie V2) fallen in eine geschlossene Mulde, deren Wände deutlich höher sind als der fertige Haufen. Kein Körper darf die Mulde verlassen; der Kern zählt Austritte über Wand und durch Wand getrennt.

## Erweiterungen der Schnittstelle (vom Kern zu konkretisieren)

- `StepReport` zusätzlich: freigegebene Körper in diesem Schritt, Länge der Freigabewarteschlange, offene Zusammenhangsarbeit, aktive (wache) Körper, Partikel, zu Gelände zurückgeführte Körper, Teilzeiten der verteilten Arbeit.
- `WorldChanges` zusätzlich: Partikel (Startlage, Geschwindigkeit, Zellzahl) für die Darstellung; zu Gelände zurückgeführte Körper erscheinen als `removed_ids` plus geänderte Blöcke.
- Kern-Konfiguration: Zeitbudget je Schritt für verteilte Arbeit, Partikelschwelle, Obergrenze aktiver Körper.

## Browser

- `/?engineV2=haufen` zusätzlich zu `sprengplatz`; Schalter wie in 2.1. Vorgabe `shape=voxels` (D2 geändert).
- Worker-Zeitregel nach überlangem Schritt (Nachholen oder Verlangsamen) wird festgelegt, begründet und gemessen; Zeitlupenfaktor = Simulationszeit / Echtzeit je Sekunde.
- Sichtbarkeit in Bildern: Zahl der Darstellungsbilder vom Schrittende bis zum eingereichten Bild, das die Änderung zeigt, auch bei `fps=20`.
- Messläufer: Kugelexplosion, M, Haufen; beide Formen mit SIMD; RTX PRO 500 und Arc Pro 140T (Adapter pro Fall geprüft).
