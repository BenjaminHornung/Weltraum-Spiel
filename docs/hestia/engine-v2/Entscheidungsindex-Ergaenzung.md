# Ergänzung zum Voxel-World-Entscheidungsindex

Stand 2026-11-27. Grundlage sind die Eigentümerentscheidungen E1 bis E5 im [ExecPlan](ExecPlan.md). Der [bestehende Entscheidungsindex](../../architecture/voxel-world-decision-and-supersession-index.md) bleibt die Quelle für den bisherigen Stand.

| Bisherige Festlegung | Geltung für Hestia Engine V2 |
| --- | --- |
| Browser-first mit Three.js | Der Browser und automatisierbare Browsertests bleiben Pflicht. Die Wahl der Darstellung ist offen. |
| Grafikpapier vom 09.10.2026 stellt Raytracing-Stufen und einen eigenen WebGPU-Pfad zurück | V2 prüft WebGPU und sieht Ray-/Path-Tracing in Stufen vor. Qualitätsstufen und Hysterese aus dem Grafikpapier bleiben vorgesehen. |
| 10 ms bis zur bestätigten Physikrevision und 250 ms bis zum Bild | Die bisherigen Klickziele werden durch die Budgets im ExecPlan abgelöst. Die vorgeschlagenen Werte werden in Phase 1 kalibriert. |

Die kleinste Simulationszelle bleibt 0,125 m. Die Zielbilder dienen als [Vorlagen für Engine-Testgelände](zielbilder/). Sie belegen den Auslieferungsstand nicht.
