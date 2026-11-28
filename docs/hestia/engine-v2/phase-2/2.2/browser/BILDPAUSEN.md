# Bildpausen bei 20 FPS

Drei kurze M-Smokes mit derselben Szene und Kamera. Chrome `158.0.8127.89`, 1920 × 1080, SIMD/Voxels, WASM `748ecc73bfc6d28e97390af0d6cbfaa8997c21d5be7dcec4f837e0fac06fd6fb`. Jeweils 240 Schritte ab Eingabe. Alle drei Playwright-Smokes bestanden.

| Adapter und Variante | Längster Abstand zwischen Submits | Erster Änderungs-Submit | Sollintervalle bis Änderungs-Submit |
|---|---:|---:|---:|
| RTX PRO 500 mit Timestamp-Queries | 476,0 ms | 53,1 ms | 2 |
| Arc Pro 140T mit Timestamp-Queries | 506,5 ms | 56,4 ms | 2 |
| RTX PRO 500 ohne Timestamp-Queries | 478,4 ms | 52,5 ms | 2 |

Die Änderung erreichte in allen drei Smokes den nächsten Submit innerhalb des Zwei-Bilder-Ziels. Die langen Pausen lagen nach dem ersten Änderungsbild. Sie entsprechen rund 9–10 Sollintervallen. Eine Änderung direkt vor einer solchen Pause kann das Ziel verfehlen.

## Belegt

- **RTX-Power-State:** `nvidia-smi` war auf 50 ms eingestellt und lieferte im Median alle 63 ms eine Probe. Während der RTX-Pausen meldete es P4 oder P5 und kein aktives Clock-Event. Eine 436-ms-Pause begann bei 2.250 MHz. Die Proben innerhalb der Lücke meldeten 2.220 MHz, P4 und rund 9,2 W. Im Leerlauf vor dem Test meldete die RTX P8 bei 180 MHz und deaktivierter Anzeige.
- **Arc:** Die integrierte Arc meldete dieselbe Art Pause auf dem aktiven Anzeigeadapter. Bei der 506,5-ms-Lücke wurden die GPU-Pässe des vorherigen Bildes mit 9,8 ms gemessen. Queue-Abschluss und Readback kamen nach 516,8 bzw. 516,9 ms.
- **Timestamp-Readback:** Der RTX-Kontrolllauf meldete `timestampQuery=false`. Der API-Trace enthält null `mapAsync`-Aufrufe. Er hatte dennoch eine Lücke von 478,4 ms und einen Queue-Abschluss erst nach 479,0 ms.
- **Renderer-Aufrufe:** Alle drei Renderpipelines waren je Lauf mindestens 650 ms vor dem ersten Submit fertig. Während des Tests wurde keine weitere Pipeline erzeugt. Über alle drei Läufe brauchte `createBuffer` höchstens 0,3 ms und `writeBuffer` höchstens 0,4 ms auf dem Hauptthread. Die langen Lücken begannen frühestens 193 ms nach Freigabe des ersten Körpers.
- **Mainthread und Backpressure:** Während allen sieben Lücken über 100 ms im Beobachtungsfenster wurden 25–30 Worker-Veröffentlichungen mit höchstens 0,4 ms Abstand zum Schrittende empfangen. Kein RAF-Callback wurde dort durch die GPU-Backpressure ausgelassen. In diesen Lücken fehlen RAF-Callbacks, während der Hauptthread weiterhin Worker-Nachrichten verarbeitet.

## Schlussfolgerung

Ein tief schlafender RTX-Adapter, eine RTX→Arc-Kopie und Timestamp-Readback sind als notwendige Ursache dieser Pausen widerlegt. Die NVML-Abfrage erfasst P-States und Takte als Stichproben. Sie kann kurze Hardwareübergänge zwischen Stichproben übersehen. Der API-Trace trennt den CPU-Aufwand der Renderer-Aufrufe von GPU-Wartezeit. Treiberinterne Arbeit und der genaue Wartepunkt im gemeinsamen Browser-/Compositorpfad bleiben offen.

Die Ergänzung besteht aus einem optionalen Playwright-Trace und dem Kontrollschalter für einen Smoke ohne Timestamp-Queries. Diese Schalter greifen nur beim Funktions-Smoke.

## Rohdaten

- RTX mit Queries [Browser](frame-pause-smokes/rtx/playwright/sprengplatz-Messfall-grenade/browser.json), [API-Trace](frame-pause-smokes/rtx/playwright/sprengplatz-Messfall-grenade/gpu-trace.json), [NVIDIA-Stichproben](frame-pause-smokes/rtx/nvidia.csv)
- Arc [Browser](frame-pause-smokes/arc/playwright/sprengplatz-Messfall-grenade/browser.json), [API-Trace](frame-pause-smokes/arc/playwright/sprengplatz-Messfall-grenade/gpu-trace.json)
- RTX ohne Queries [Browser](frame-pause-smokes/rtx-no-timestamps/playwright/sprengplatz-Messfall-grenade/browser.json), [API-Trace](frame-pause-smokes/rtx-no-timestamps/playwright/sprengplatz-Messfall-grenade/gpu-trace.json), [NVIDIA-Stichproben](frame-pause-smokes/rtx-no-timestamps/nvidia.csv)

## Wartepunkt im Chrome-Trace

**Belegt:** Der GPU-Hauptthread `CrGpuMain` bleibt in `SkiaOutputSurfaceImplOnGpu::SwapBuffers` hängen. Die beiden Submit-Abstände betrugen 449,4 und 421,9 ms. Darin verbrachte Chrome 441,2 bzw. 419,0 ms in `SwapBuffers`, davon 440,7 bzw. 418,6 ms in `DXGISwapChainImageBacking::Present`. Der Trace über CDP enthält `toplevel`, `viz`, `cc`, `gpu`, `blink`, die Detailkategorien für GPU, Viz und Timeline sowie `benchmark`. Die Browserzeit und der Trace wurden über einen gemeinsamen User-Timing-Marker ausgerichtet. [Chrome-Trace](chrome-pause-smokes/baseline-1/sprengplatz-Messfall-grenade/chrome-trace.json.gz), [Browser-Rohdaten](chrome-pause-smokes/baseline-1/sprengplatz-Messfall-grenade/browser.json)

| Thread | Während der beiden `Present`-Abschnitte |
|---|---|
| `CrGpuMain` | Blockiert in `Present`. Kein separater WebGPU- oder Dawn-Task auf diesem Thread im blockierten Intervall. |
| `GpuVSyncThread` | 25 bzw. 23 VSync-Schlafintervalle um 17–18 ms. Die VSync-Uhr läuft weiter. |
| `VizCompositorThread` | Pro Pause noch ein externes `OnBeginFrame`, kein `Display::DrawAndSwap`. Externe BeginFrames setzen mit dem Ende von `Present` wieder ein. |
| `Compositor` und `CrRendererMain` | Der Compositor protokolliert verworfene Frames. Auf Renderer-Main läuft je Pause zunächst noch ein RAF-Callback. 27 bzw. 25 Worker-Nachrichten werden deserialisiert. Die nächsten Zeichenaufrufe folgen nach Rückkehr aus `Present`. |

**Offen:** Der Trace endet an der DXGI-Aufrufgrenze. Welche Bedingung Windows, DWM oder der Treiber dort abwartet, ist aus dem Trace nicht ableitbar. Die Timeline zeigt den Zusammenhang zwischen dem blockierten Swap, der unterbrochenen BeginFrame-Weitergabe und dem RAF-Ausfall.

## A/B-Smokes

Zwei kurze M-Smokes je Variante, je 240 Simulationsschritte ab Eingabe, RTX PRO 500, 1920 × 1080, identische WASM-Revision wie oben. Die statische Projektion lässt Körper-Meshes, Posen, Körperlicht-Uploads und Partikel aus. Sie verarbeitet weiter Geländeänderungen. Alle zehn Funktions-Smokes bestanden. Die Lücken über 100 ms sind separat ausgewiesen, da das Zwei-Intervall-Ziel eine eigene Abnahmebedingung ist.

| Variante | Längste Submit-Lücken je Lauf | Längste RAF-Lücken je Lauf | Submit-Lücken über 100 ms |
|---|---:|---:|---:|
| 20 FPS, Ausgangszustand | 449 / 486 ms | 418 / 463 ms | 2 / 3 |
| Ungedrosselt | 24 / 25 ms | 19 / 19 ms | 0 / 0 |
| 20 FPS, Timer vor einer einzelnen RAF-Anforderung | 481 / 470 ms | 458 / 460 ms | 2 / 3 |
| 20 FPS, Geländeprojektion ohne Körper und Partikel | 441 / 449 ms | 407 / 421 ms | 3 / 4 |
| 20 FPS, gepoolte Vertex-Buffer und verzögerte Freigabe | 482 / 480 ms | 460 / 462 ms | 2 / 3 |

Im Ausgangszustand gab es 19 bzw. 21 `destroy()`-Anforderungen bei mindestens einem noch offenen Submit. Die betroffenen Ressourcen können noch von vorangegangenen RenderBundles referenziert sein. Die Zahl zeigt offene Abschlüsse, keinen zeitgleichen Speicherzugriff der GPU. Der Pool-Test verschob die Freigabe bis zum Queue-Abschluss, rundete Vertex- und Storage-Größen auf Zweierpotenzen und verwendete 277 bzw. 265 Vertex-Buffer erneut. Die Anlagemengen sanken von 424/412 auf 157/158. Trotzdem blieben die Pausen bestehen. Mehrere lange Lücken begannen ohne `destroy()` im Umkreis von 20 ms um den letzten Submit.

**Ergebnis:** Timer-Drosselung, dynamische Projektion und Buffer-Lebensdauer erklären die Pausen nicht als notwendige Ursache. Ungedrosselt blieb der getestete Pfad flüssig. Die Diagnose-Varianten sind auf Funktions-Smokes begrenzt. Für 20 FPS bleibt die Abnahme der Bildstabilität offen. Der erste Änderungs-Submit lag in allen acht gedrosselten Smokes innerhalb von zwei 50-ms-Sollintervallen. [Rohdaten aller A/B-Smokes](chrome-pause-smokes/)

## DirectComposition und Präsentationstakt

Je zwei kurze M-Smokes mit 240 Schritten ab Eingabe auf der RTX PRO 500. Chrome `158.0.8127.89`, 1920 × 1080, SIMD/Voxels, dieselbe WASM-Revision wie oben. Alle vier Läufe enthalten einen CDP-Trace. Die separate Diagnosekonfiguration setzt `--disable-direct-composition` ausschließlich für A. Chrome meldete den Schalter in beiden Läufen. B verwendet nur den expliziten URL-Zusatz `&fps=20&measure=1&present=every-vsync`.

| Variante | Längste Lücke der Szenen-Submits | Längste Lücke der Canvas-Submits | Erster Änderungs-Submit |
|---|---:|---:|---:|
| A, DirectComposition aus | 465,7 / 475,0 ms | 465,7 / 475,0 ms | 469,9 / 20,1 ms |
| B, letztes Bild auf übersprungenen RAFs kopieren | 58,8 / 57,4 ms | 26,5 / 26,6 ms | 30,3 / 16,6 ms |

**Belegt:** A wechselte von `DXGISwapChainImageBacking::Present` zu `SkiaOutputDeviceDawnD3D11BltMode::Present1`. Der alternative Pfad blockierte weiterhin bis zu 462,6 und 466,5 ms. Im ersten A-Lauf dauerte der Änderungs-Submit zehn 50-ms-Sollintervalle. B zeichnete pro Lauf 80 neue Szenenbilder und reichte 145 Kopien derselben Szenenbilder ein. Das ergab 20,1 bzw. 20,0 Szenenbilder pro Sekunde. Der Trace zeigt je 225 Aufrufe von `DXGISwapChainImageBacking::Present`, die längsten dauerten 0,6 bzw. 0,4 ms. Beide B-Smokes hielten die Zwei-Intervall-Grenze für das Änderungsbild und die 100-ms-Grenze zwischen Szenenbildern ein.

**Einordnung:** Die beiden Vergleiche sprechen für den Präsentationstakt als Auslöser der kurzen Reproduktion. Die Blockade tritt auch im DXGI-Blt-Pfad auf. Damit ist DirectComposition allein keine notwendige Voraussetzung. Der DXGI-Trace erklärt nicht, worauf DWM oder der Treiber bei seltener Präsentation wartet. Die Blit-Variante ist ein Opt-in für die Diagnose. `frames` enthält weiter nur Szenenbilder und `repeatedPresents` die zusätzlichen Kopien. Der Messläufer und seine Playwright-Konfiguration verwenden weiter den normalen Pfad.

- A [Lauf 1](present-smokes/direct-off-1/sprengplatz-Messfall-grenade/browser.json), [Trace 1](present-smokes/direct-off-1/sprengplatz-Messfall-grenade/chrome-trace.json.gz), [Lauf 2](present-smokes/direct-off-2/sprengplatz-Messfall-grenade/browser.json), [Trace 2](present-smokes/direct-off-2/sprengplatz-Messfall-grenade/chrome-trace.json.gz).
- B [Lauf 1](present-smokes/every-vsync-1/sprengplatz-Messfall-grenade/browser.json), [Trace 1](present-smokes/every-vsync-1/sprengplatz-Messfall-grenade/chrome-trace.json.gz), [Lauf 2](present-smokes/every-vsync-2/sprengplatz-Messfall-grenade/browser.json), [Trace 2](present-smokes/every-vsync-2/sprengplatz-Messfall-grenade/chrome-trace.json.gz).
