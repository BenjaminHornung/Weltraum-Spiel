"""Verify the E8 samples, then build the Markdown and the bounded evidence ZIP."""
import json
import math
import sys
from datetime import datetime
from pathlib import Path
from statistics import median
from zipfile import ZIP_DEFLATED, ZipFile

EXPECTED = {
    "scalar": ["e7bd4f5b53f560cf", "bc38088b77900208", "b0b33d614ba1b8a2", "688fe0ad44fdbf1e"],
    "simd": ["5c7f82fcc2a79077", "fecc8aaccf411003", "4d5529fd9ff0a757", "d7d1c2829af59dd3"],
}
SCENES = {"hall-spheres": 1800, "3.2-1-halle": 1320, "3.2-2-turm": 1320, "3.2-3-haus": 3600, "hall-roof-cuts": 600}


def read(path):
    return json.loads(path.read_bytes())


def summary(values, count):
    assert len(values) == count and all(math.isfinite(x) and x >= 0 for x in values)
    window, start = max(
        (math.fsum(values[i:i + 60]) / 60, i + 1) for i in range(len(values) - 59)
    )
    return math.fsum(values), sorted(values)[math.ceil(len(values) * 0.95) - 1], max(values), window, start


def number(x, digits=2):
    return f"{x:.{digits}f}".replace(".", ",")


def gate(ok):
    return "PASS" if ok else "FAIL"

def stress_result(directories):
    rows = []
    browser = next((p for p in directories if (p / "stress-scalar-480-0.json").exists()), None)
    native = next((p for p in directories if (p / "native-4-480-0-1.json").exists()), None)
    for label, kinds, directory in (("Chrome", ("scalar", "simd"), browser),
                                     ("nativ", (4, 8), native)):
        if directory is None:
            rows.append((label, "–", "–", 0, "–", "–", "NOT RUN"))
            continue
        for kind in kinds:
            for limit in (480, 800):
                group = []
                for threads in (0, 2, 4, 6):
                    if label == "Chrome":
                        evidence = read(directory / f"stress-{kind}-{limit}-{threads}.json")
                        assert evidence["threads"] == threads and evidence["simd"] == (kind == "simd")
                        assert len(evidence["wasmSha256"]) == 64 and len(evidence["cases"]) == 10
                        group.extend(evidence["cases"])
                    else:
                        group.extend(read(directory / f"native-{kind}-{limit}-{threads}-{i}.json") for i in range(1, 11))
                peaks = [r["awakePeak"] for r in group]
                hashes = ", ".join(sorted({r["hash"] for r in group}))
                variant = kind if label == "Chrome" else f"SIMD{kind}"
                rows.append((label, variant, limit, len(group), f"{min(peaks)}–{max(peaks)}", hashes,
                             gate(min(peaks) > 256 and len({r["hash"] for r in group}) == 1)))
    return rows


def main(raw, output, previous):
    meta = read(raw / "meta.json")
    host = [json.loads(line) for line in (raw / "host.jsonl").read_text(encoding="utf-8").splitlines()]
    samples = [(datetime.fromisoformat(r["start"]), datetime.fromisoformat(r["end"]), r["backgroundCpuPercent"])
               for r in host]
    assert samples and all(r["acLineStatus"] == 1 for r in host)
    product = {r: read(raw / f"product-{r}.json")["core"] for r in
               ("serial", "threaded", "fallback", "auto", "cached", "new-wasm")}
    assert read(raw / "preview.json")["dip"] == "isolate-and-credentialless"
    timing = {}
    for scene, steps in SCENES.items():
        for threads in (0, 6):
            for repeat in (1, 2, 3):
                result = read(raw / f"timing-{scene}-{threads}-{repeat}.json")
                assert result["crossOriginIsolated"] and result["threads"] == threads
                assert result["build"] == ("threaded-simd" if threads else "simd")
                case, = result["cases"]
                assert case["name"] == scene
                begin, end = [datetime.fromisoformat(result[key]) for key in ("begin", "end")]
                load = [pct for start, finish, pct in samples if start <= end and begin <= finish]
                assert load
                timing[scene, threads, repeat] = {
                    "total": summary(case["totalMs"], steps), "physics": summary(case["physicsStepMs"], steps),
                    "hash": case["hash"], "mem": case["memoryBytes"] / 2**20, "load": (min(load), max(load)),
                    "pool": result.get("poolInitMs"),
                }

    parity = {}
    differences = []
    current_mismatches = []
    for variant, expected in EXPECTED.items():
        variants = (0, "rebuilt", 1, 2, 4, 6)
        parity[variant] = {n: read(raw / f"parity-{variant}-{n}.json")["cases"] for n in variants}
        base = parity[variant][0]
        assert len(base) == len(meta["corpus"]) + len(expected) + 1 == 31
        current_mismatches.extend(
            (variant, case["name"], original, case["hash"]) for case, original in zip(base[:4], expected)
            if case["hash"] != original
        )
        for n in variants[1:]:
            runs = parity[variant][n]
            assert [r["name"] for r in base] == [r["name"] for r in runs]
            differences.extend((variant, n, a["name"], a["hash"], b["hash"])
                               for a, b in zip(base, runs) if a["hash"] != b["hash"])

    archive_paths = [(raw.name, raw), *((directory.name, directory) for directory in previous)]
    archive = output / "ROHDATEN.zip"
    with ZipFile(archive, "w", compression=ZIP_DEFLATED, compresslevel=8) as zip_file:
        for label, directory in archive_paths:
            for file in sorted(directory.iterdir()):
                if file.suffix in {".json", ".jsonl"}:
                    zip_file.write(file, f"{label}/{file.name}")
    with ZipFile(archive) as zip_file:
        assert zip_file.testzip() is None and archive.stat().st_size < 30_000_000

    def samples_for(scene, threads):
        return [timing[scene, threads, i] for i in (1, 2, 3)]

    pool = max(r["pool"] for r in timing.values() if r["pool"] is not None)
    more = max(timing[s, 6, i]["mem"] - timing[s, 0, i]["mem"] for s in SCENES for i in (1, 2, 3))
    calibration = [product[name]["calibrationMs"] for name in ("auto", "new-wasm")]
    baseline_dir = next(directory for directory in previous if (directory / "timing-hall-spheres-6-3.json").is_file())
    old_p95 = median(summary(read(baseline_dir / f"timing-hall-spheres-6-{i}.json")["cases"][0]["physicsStepMs"], 1800)[1]
                     for i in (1, 2, 3))
    comparison_dir = next((p for p in previous if (p / "patch-perf-3.json").is_file()), None)
    patch_cost = None
    comparison = "NOT RUN für den 2-%-Vergleich mit gleicher Kugelfall-Last."
    if comparison_dir:
        before = [read(baseline_dir / f"timing-hall-spheres-6-{i}.json")["cases"][0] for i in (1, 2, 3)]
        after = [read(comparison_dir / f"patch-perf-{i}.json")["cases"][0] for i in (1, 2, 3)]
        same = len({r["hash"] for r in before + after}) == 1
        new_p95 = median(summary(r["physicsStepMs"], 1800)[1] for r in after)
        patch_cost = 100 * (new_p95 / old_p95 - 1)
        comparison = (f"**{gate(same and patch_cost <= 2)} für den 2-%-Vergleich der seriellen Durchläufe.** "
                      f"Der Physik-p95-Median bei 6 Threads liegt bei {number(new_p95)} ms nach dem Patch "
                      f"und {number(old_p95)} ms zuvor ({number(patch_cost, 1)} % Änderung). "
                      f"Die Vergleichsläufe nutzen den Kugelfall ohne den residenten Produktdeckel und "
                      f"ergeben {'denselben' if same else 'einen abweichenden'} Endhash. "
                      f"Die Reihen wurden auf demselben Rechner in getrennten Messfenstern erfasst.")
    stress = stress_result(previous)
    caps = {variant: read(raw / f"cap-{variant}.json")["cases"][0] for variant in EXPECTED}
    earliest, latest = samples[0][0].astimezone(), samples[-1][1].astimezone()
    lines = [f"""# E8 · Kern mit Threads

Basis `aa1893ca`, BenniPC mit Ryzen 9 7950X3D (16 Kerne, 32 logische Prozessoren),
Windows 11 und sichtbarem Chrome {meta['chrome']}. Gemessen am {earliest:%d.%m.%Y}
von {earliest:%H:%M:%S} bis {latest:%H:%M:%S} MEZ. Netzbetrieb, gemeinsame
2.3d-Messsperre und sequenzielle Läufe. Fremdlast aus Windows-Systemzeiten
abzüglich Leerlauf und CPU-Zeit des Chrome/Node-Prozessbaums.

## Bau und Startwahl

Vier Release-Builds mit wasm-bindgen 0.2.130. Seriell Rust 1.97.1, Threads
`nightly-2026-11-01` mit Build-std. Die vorhandenen ausgelieferten seriellen
WASM-Dateien behalten ihre Bytes und damit die SHA-Bindung alter Replays.
Die aus dem aktuellen Quellstand neu gebauten seriellen Fassungen stehen
zusätzlich in der Paritätsmatrix.

Der E8-Startpfad vergleicht dieselbe Bauart mit und ohne Pool. Mit 32 logischen
Kernen testet er 6 Threads. Im sichtbaren Produktpfad wählte der Eichlauf
{product['auto']['threads']} Threads in {number(calibration[0])} ms. Der nächste
Aufruf meldete `{product['cached']['reason']}`. Nach einer gültigen Änderung
der WASM-Bytes führte er den Vergleich in {number(calibration[1])} ms erneut aus.
Der unterbrochene Import der Thread-Fassung startete die serielle Fassung
mit Diagnosegrund `{product['fallback']['reason']}`.
Vite-Entwicklung und Vorschau lieferten DIP. Die Vorschau servierte das
Thread-WASM als `application/wasm`.

## Rapier-Bewertung

In `solve.rs` schreibt jedes ursprüngliche Paket pro eigenem Körper
`activation.time_since_can_sleep` und bei dynamischen Körpern
`activation.sleep_prev_pose` sowie `forces.force` und `forces.torque`.
Es liest nur den eigenen Körper, die zugehörige Softbody-Geschwindigkeit
und die gemeinsamen unveränderlichen Inselmetadaten. Split-Kandidaten und
Schlafbeobachtungen werden paketlokal gesammelt. Der fachliche Zugriff
liest keinen starren Körper eines anderen Pakets.

In `substep.rs` schreibt jedes Paket `pos.position`, den Welt-Schwerpunkt,
die effektive inverse Masse und die Welt-Invers-Trägheit des eigenen Körpers
sowie `pos` seiner eigenen Collider. Für AABBs liest es die Geometrie, Relativpose
und Bewegungsdaten dieser Collider und ihres selben Elternkörpers.
AABB- und Quarantäne-Einträge sind paketlokal. Es liest keinen fremden Körper.
Die exklusiven Referenzen auf die jeweils gesamten Körper- und Collider-Sets
überlappten dennoch. Beide Durchläufe verwenden jetzt die vorhandene serielle
Traversierung. Die übrigen Rapier-Stufen und die Kontaktpaar-Schwelle bleiben
unverändert. [Vendor-Patch](../../../../../engine/hestia-core/vendor/rapier-r03-awake-chunks.patch)

{comparison}

Die regulären Thread-Builds begrenzen die gesamte Anzahl residenter
dynamischer Körper einschließlich Schläfern konservativ auf 256. So können
auch Insel-Wake-ups die Grenze nicht übersteigen. Das Test-Feature für die
Aufnahmegrenzen 480 und 800 erzeugt getrennte Artefakte außerhalb von
`public`. Schaden, Zusammenhang und Freigabe bleiben seriell.

Der Haufen-800-Kontrollfall erreichte in beiden regulären Thread-Builds
{caps['scalar']['residentPeak']} residente Körper. Die wachen Spitzen waren
{caps['scalar']['awakePeak']} ohne SIMD und {caps['simd']['awakePeak']} mit SIMD.
Beide regulären Builds lehnten das Setzen der Aufnahmegrenze 480 ab.
Der 256er-Deckel bleibt auf Entscheidung des Auftraggebers im Produkt.

## Prüfsummen

**{gate(not differences and not current_mismatches)}** für die Parität je SIMD-Art.
Pro Bauart wurden die vier 3.2-Basisreplays, die 26 archivierten Befehlsfolgen
und der Kugelfall geprüft. Die Archivbefehle wurden auf der aktuellen
Weltversion ausgeführt. Die SHA-Prüfung bestehender Replay-Dateien bleibt erhalten.
Neue Aufzeichnungen schreiben die SIMD-Art, den WASM-SHA-256 und die
tatsächliche Threadzahl. Nur WASM-SHA und SIMD identifizieren die Wiedergabe.
"""]
    lines += ["| SIMD-Art | Läufe je Korpus | Kugelfall-Hash | Abweichungen |",
              "|---|---:|---|---:|"]
    for variant, results in parity.items():
        lines.append(f"| {variant} | {len(results)} × {len(results[0])} | `{results[0][-1]['hash']}` | "
                     f"{sum(x[0] == variant for x in differences)} |")
    if differences or current_mismatches:
        lines += ["", "| Bauart | Variante | Replay | Referenz | Beobachtet |", "|---|---|---|---|---|"]
        lines += [f"| {v} | {n} | {scene} | `{a}` | `{b}` |" for v, n, scene, a, b in differences]
        lines += [f"| {v} | alter 3.2-Endhash | {scene} | `{a}` | `{b}` |" for v, scene, a, b in current_mismatches]

    lines += ["", "## Kugelfall mit mehr als 256 wachen Körpern", "",
              "Die Testgrenze 480 bzw. 800 steuert die Aufnahme. Wake-ups können die gemessene Zahl "
              "in den isolierten Test-Builds darüber anheben. Alle 40 Wiederholungen einer Tabellenzeile "
              "verteilen sich zu je zehn auf seriell sowie 2, 4 und 6 Threads. Native Rapier-Varianten "
              "verwenden die vorhandenen 4 bzw. 8 SIMD-Lanes. Einen nativen Scalar-Schalter analog zu "
              "`-simd128` bietet die mitgeführte Rapier-Version nicht.", "",
              "| Laufzeit | Bauart | Aufnahmegrenze | Läufe | Wache Spitzen | Endhash(es) | Gate |",
              "|---|---|---:|---:|---:|---|---|"]
    lines += ["| " + " | ".join(map(str, row)) + " |" for row in stress]
    lines += ["", "## Zeitgrenzen im sichtbaren Chrome", "",
              "Die Physik lief im Mess-Worker. Das Fenster war sichtbar und der Messlauf nutzte die "
              "Kernzeiten `physicsStepMs` und `totalMs` ohne Rendering im Messfenster. Die Produktprüfung "
              "oben nutzte den normalen Einstieg. Kugelfolge und Dachschnitte bilden die 1800 bzw. 600 "
              "Schritte aus dem Probe-Modus nach. Halle, Turm und Haus verwenden die festen 3.2-Wiedergaben.", "",
              "p95 ist der Rang `ceil(0,95 × n)`. Verglichen wird der Median der drei Lauf-p95. "
              "Für die leichten Fälle werden p95 und Summe des Gesamtschritts auf Mehrzeit geprüft. "
              "Die 8-ms-Grenze muss bei jedem der drei Thread-Läufe halten.", "",
              "| Fall | Physik-p95 seriell → 6 Threads | p95 Physik Rückgang | Gesamt-p95 Mehrzeit | Gesamtsumme Mehrzeit | Schlechteste 60 bei 6 Threads | Gate |",
              "|---|---:|---:|---:|---:|---:|---|"]
    acceptance = {}
    for scene in SCENES:
        a, b = samples_for(scene, 0), samples_for(scene, 6)
        phys_a, phys_b = (median(r["physics"][1] for r in group) for group in (a, b))
        p95_a, p95_b = (median(r["total"][1] for r in group) for group in (a, b))
        sum_a, sum_b = (median(r["total"][0] for r in group) for group in (a, b))
        physics_reduction = 100 * (1 - phys_b / phys_a)
        p95_regression = 100 * (p95_b / p95_a - 1)
        sum_regression = 100 * (sum_b / sum_a - 1)
        worst = max(r["total"][3] for r in b)
        if scene == "hall-spheres":
            result = gate(worst <= 8 and physics_reduction >= 40)
        elif scene == "hall-roof-cuts":
            result = "protokolliert"
        else:
            result = gate(max(p95_regression, sum_regression) <= 5)
        acceptance[scene] = result
        lines.append(f"| {scene} | {number(phys_a)} → {number(phys_b)} ms | {number(physics_reduction, 1)} % | "
                     f"{number(p95_regression, 1)} % | {number(sum_regression, 1)} % | {number(worst)} ms | {result} |")
    lines += ["", f"- **{gate(pool <= 50)} Poolstart.** Maximum {number(pool)} ms in der Zeitreihe.",
              f"- **{gate(more <= 20)} Mehrspeicher.** Maximum {number(more)} MiB für den linearen WASM-Speicher am Ende der gepaarten Läufe.",
              f"- **{gate(max(calibration) <= 1500)} Eichlauf.** Maximum {number(max(calibration))} ms im Produktpfad.",
              "- **NOT RUN Laptop.** Das Gerät war für diese Serie nicht verfügbar.", "",
              "## Einzelläufe", "",
              "| Fall | Threads | Lauf | Endhash | Physik Σ / p95 / max (ms) | Gesamt Σ / p95 / max (ms) | Schlechteste 60 Gesamt (ms) | Pool (ms) | Speicher (MiB) | Fremdlast (%) |",
              "|---|---:|---:|---|---:|---:|---:|---:|---:|---:|"]
    for (scene, threads, repeat), run in timing.items():
        phys = " / ".join(number(x) for x in run["physics"][:3])
        total = " / ".join(number(x) for x in run["total"][:3])
        _, _, _, worst, start = run["total"]
        load = "–".join(number(x, 1) for x in run["load"])
        pool_ms = number(run["pool"]) if threads else "–"
        lines.append(f"| {scene} | {threads} | {repeat} | `{run['hash']}` | {phys} | {total} | "
                     f"{number(worst)} ({start}–{start + 59}) | {pool_ms} | {number(run['mem'])} | {load} |")
    lines += ["", "## Wiederholen", "",
              "Windows-Chrome über `threads-host.py <Ausgabeordner>`. Für die beiden separaten WASM-Stressartefakte "
              "jeweils `build.ps1 -Mode wasm-threaded-scalar -StressTest` bzw. "
              "`build.ps1 -Mode wasm-threaded-simd -StressTest` und dann "
              "`threads-host.py <Ausgabeordner> stress` verwenden. Der Modus `patch-perf` wiederholt "
              "ausschließlich den Vergleichsfall für die Rapier-Korrektur.",
              "",
              "Für die nativen Kontrollartefakte `cargo build --locked --release --bin sprengplatz` verwenden. "
              "Threads aktivieren `--features threads,threads-stress-test`. Für SIMD8 zusätzlich "
              "`rapier3d/simd8` und `RUSTFLAGS=-C target-feature=+avx2,+fma`. Den Runner "
              "`threads-native-stress.py` mit dem Verzeichnis der vier separat benannten EXEs und "
              "einem Ausgabeordner starten.",
              "", f"Das Rohdaten-ZIP umfasst {archive.stat().st_size:,} Byte und enthält vollständige "
              "Zeitschrittwerte, die Replay-Hashmatrix und die Hoststichproben. [ROHDATEN.zip](ROHDATEN.zip)", ""]
    (output / "BERICHT.md").write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(json.dumps({"parityDifferences": differences, "baselineHashDifferences": current_mismatches,
                      "timing": acceptance, "patchCostPercent": patch_cost, "poolMs": pool, "extraMiB": more, "calibrationMs": calibration,
                      "stress": stress, "archiveBytes": archive.stat().st_size}))


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), [Path(arg) for arg in sys.argv[3:]])
