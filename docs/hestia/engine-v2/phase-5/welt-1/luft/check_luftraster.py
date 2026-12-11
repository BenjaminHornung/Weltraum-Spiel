#!/usr/bin/env python3
"""Verify the two pinned air-grid deliveries without running their code."""

import csv
import hashlib
import io
import json
import subprocess
import zipfile
from decimal import Decimal
from pathlib import Path, PurePosixPath


HERE = Path(__file__).resolve().parent
SOURCE_REV = "76ae298c0b1f5342623d5fc8050ec6f0cef82a19"
Q = 4096  # Wind-map fixed-point scale from the supplied source.


def need(condition, message):
    if not condition:
        raise AssertionError(message)


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def git_blob_id(data):
    header = b"blob " + str(len(data)).encode("ascii") + b"\0"
    return hashlib.sha1(header + data).hexdigest()


def read_json(archive, name):
    return json.loads(archive.read(name).decode("utf-8-sig"))


def archive_manifest(archive, prefix, manifest_name):
    manifest = read_json(archive, manifest_name)
    entries = manifest.get("files", manifest)
    names = archive.namelist()
    relatives = {}
    for name in names:
        if name == manifest_name:
            continue
        need(name.startswith(prefix), f"unexpected archive path: {name}")
        relative = name[len(prefix):]
        p = PurePosixPath(relative)
        need(not p.is_absolute() and ".." not in p.parts and "\\" not in relative,
             f"unsafe archive path: {name}")
        relatives[relative] = name
    need(set(relatives) == set(entries), "archive members differ from its manifest")
    for relative, expected in entries.items():
        actual_name = relatives[relative]
        info = archive.getinfo(actual_name)
        digest = hashlib.sha256()
        with archive.open(actual_name) as source:
            for block in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(block)
        need(info.file_size == expected["bytes"], f"size mismatch: {relative}")
        need(digest.hexdigest() == expected["sha256"], f"sha256 mismatch: {relative}")
    return len(entries)


def project_repo():
    return HERE


def show_archive(repo, source_path):
    return subprocess.run(
        ["git", "-C", str(repo), "show", f"{SOURCE_REV}:{source_path}"],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True,
    ).stdout


def archive_result(raw, filename, expected_blob, prefix, manifest_name):
    blob = git_blob_id(raw)
    need(blob == expected_blob, f"Git blob mismatch: {filename}")
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        need(archive.testzip() is None, f"ZIP CRC failure: {filename}")
        manifest_count = archive_manifest(archive, prefix, manifest_name)
    return {
        "file": filename,
        "bytes": len(raw),
        "git_blob": blob,
        "sha256": sha256_bytes(raw),
        "manifest_entries_rehashed": manifest_count,
        "zip_crc": "PASS",
    }


def member_csv(archive, member):
    return csv.DictReader(io.TextIOWrapper(archive.open(member), encoding="utf-8-sig", newline=""))


def portion_checks(archive):
    root = "Luftraster_Portionen/"
    validation = read_json(archive, root + "results/delivery_validation.json")
    summary = read_json(archive, root + "results/summary.json")
    need(validation["passed"] is True, "portion delivery validation failed")
    need(summary["geometry"]["nodes"] == 490243, "portion node count changed")
    need(summary["geometry"]["edges"] == 1435881, "portion edge count changed")
    need(len(summary["cases"]) == 16, "portion case count changed")

    timeline_rows = 0
    maximum_work = maximum_edges = 0
    paired_ticks = 0
    for name, expected_rows in validation["timelines"].items():
        member = root + "results/" + name + ".csv"
        rows = 0
        for row in member_csv(archive, member):
            rows += 1
            timeline_rows += 1
            work = int(row["work_units"])
            edges = int(row["visited_edges"])
            need(work <= 30000 and edges <= 30000, f"portion budget exceeded in {name}")
            need(row["hash_a"] == row["hash_b"], f"portion repeat diverged in {name}")
            maximum_work = max(maximum_work, work)
            maximum_edges = max(maximum_edges, edges)
            paired_ticks += 1
        need(rows == expected_rows, f"timeline length mismatch: {name}")
    need(timeline_rows == 58140, "unexpected total portion timeline rows")

    for name, case in summary["cases"].items():
        meta = case["meta"]
        need(meta["balance_error"] == 0, f"mass balance error: {name}")
        need(meta["cap_violations_after_group"] == 0, f"density cap exceeded: {name}")
        need(meta["complete_states_exactly_equal"] is True, f"state repeat differs: {name}")
        need(case["max_work_units"] <= 30000, f"summary budget exceeded: {name}")

    density_peaks = {}
    for name in validation["timelines"]:
        if not name.startswith("explosion_"):
            continue
        member = root + "results/" + name + "_metrics.csv"
        peak = Decimal(0)
        for row in member_csv(archive, member):
            value = Decimal(row["max_density_num"]) / Decimal(row["max_density_den"])
            peak = max(peak, value)
        need(peak <= 256, f"reported event density cap exceeded: {name}")
        density_peaks[name] = str(peak)
    need(len(density_peaks) == 9, "expected nine event density series")

    # Independent integer edge cases from the documented floor and atomic-capacity rules.
    floor_cases = [(63, 1, 64, 0), (64, 1, 64, 1)]
    for amount, fill, volume, expected in floor_cases:
        need(amount * fill // volume == expected, "portion floor boundary failed")

    def try_transfer(request, source, capacities):
        before = (source, list(capacities))
        if source < request or sum(capacities) < request:
            return False, before
        left = request
        after = []
        for capacity in capacities:
            moved = min(left, capacity)
            after.append(capacity - moved)
            left -= moved
        need(left == 0, "accepted transfer was not fully placed")
        return True, (source - request, after)

    before = (10, [4, 5])
    accepted, state = try_transfer(10, *before)
    need(not accepted and state == before, "one-unit-short capacity was not atomic")
    accepted, state = try_transfer(10, 10, [4, 6])
    need(accepted and state == (0, [0, 0]), "exact-fit capacity boundary failed")

    return {
        "timeline_rows_rechecked": timeline_rows,
        "paired_tick_hashes_equal": paired_ticks,
        "maximum_work_units": maximum_work,
        "maximum_visited_edges": maximum_edges,
        "cases_with_zero_balance_and_no_cap_violation": len(summary["cases"]),
        "nine_event_density_peaks": density_peaks,
        "boundary_cases": [
            "floor: 63×1/64→0; 64×1/64→1",
            "atomic receiving capacity: request 10 with capacity 9 rejects unchanged; capacity 10 accepts exactly",
        ],
    }


def wind_deficit(projected_rays, length_eighths, distance_eighths):
    if distance_eighths >= length_eighths:
        return 0
    rest = length_eighths - distance_eighths
    return (projected_rays * Q * rest * rest * (length_eighths + 2 * distance_eighths)
            // (16 * length_eighths ** 3))


def trunc_div(numerator, denominator):
    return (abs(numerator) // denominator) * (1 if numerator >= 0 else -1)


def wind_edge(base, left_deficit, right_deficit, depth_sixteenths):
    factor = Q - ((left_deficit + right_deficit) * depth_sixteenths // 32)
    need(0 <= factor <= Q, "wind attenuation factor out of bounds")
    return trunc_div(base * factor, Q)


def wind_checks(archive):
    root = "results/"
    verification = read_json(archive, root + "verification.json")
    summary = read_json(archive, root + "summary.json")
    need(verification["passed"] is True, "wind package verification reports failure")

    names = set(archive.namelist())
    binary_verified = binary_omitted = 0
    partial_pairs = []
    for pair in verification["file_pairs"]:
        first, second = root + pair["first"], root + pair["second"]
        has_first, has_second = first in names, second in names
        if not has_first and not has_second:
            binary_omitted += 1
            continue
        if has_first != has_second:
            partial_pairs.append([pair["first"], pair["second"]])
            continue
        hashes = []
        for member in (first, second):
            digest = hashlib.sha256()
            with archive.open(member) as source:
                for block in iter(lambda: source.read(1024 * 1024), b""):
                    digest.update(block)
            hashes.append(digest.hexdigest())
        byte_count = archive.getinfo(first).file_size
        need(byte_count == pair["bytes"], f"wind pair size mismatch: {pair['first']}")
        need(hashes == [pair["sha256"], pair["second_sha256"]], f"wind pair checksum mismatch: {pair['first']}")
        need(hashes[0] == hashes[1] and pair["byte_equal"] is True, f"wind pair differs: {pair['first']}")
        binary_verified += 1
    need(not partial_pairs, f"partially included binary pairs: {partial_pairs[:2]}")

    trace_verified = trace_omitted = 0
    timer_fields = {"elapsed_ms", "wall_ns", "cpu_ns"}
    for trace in verification["traces"]:
        first, second = root + trace["first"], root + trace["second"]
        has_first, has_second = first in names, second in names
        if not has_first and not has_second:
            trace_omitted += 1
            continue
        need(has_first and has_second, f"partially included trace pair: {trace['first']}")
        left_rows = list(member_csv(archive, first))
        right_rows = list(member_csv(archive, second))
        drop = timer_fields
        left = [{k: v for k, v in row.items() if k not in drop} for row in left_rows]
        right = [{k: v for k, v in row.items() if k not in drop} for row in right_rows]
        need(len(left) == trace["rows_first"] and len(right) == trace["rows_second"],
             f"wind trace length mismatch: {trace['first']}")
        need(left == right and trace["all_non_time_columns_equal"] is True,
             f"wind numerical trace differs: {trace['first']}")
        trace_verified += 1
    need(not partial_pairs, "unexpected partial wind evidence")

    # Recalculate the two adverse B-line errors from raw point samples, not the report table.
    measured = {}
    for line in ("b_low", "b_upper"):
        refs, winds = [], []
        for row in member_csv(archive, root + "lines.csv"):
            if row["axis"] == "z" and row["line"] == line:
                refs.append(Decimal(row["reference_m_s"]))
                winds.append(Decimal(row["shade_m_s"]))
        need(len(refs) == 25, f"expected 25 raw samples for z/{line}")
        reference_mean = sum(refs) / len(refs)
        wind_mean = sum(winds) / len(winds)
        error = (wind_mean - reference_mean) * 100 / reference_mean
        recorded = Decimal(str(summary["lines"]["z"][line]["shade"]["speed_difference_percent"]))
        need(abs(error - recorded) < Decimal("0.000001"), f"wind line metric mismatch: z/{line}")
        measured[line] = str(error.quantize(Decimal("0.001")))
    need(Decimal(measured["b_low"]) > 500, "expected large lower B-line overspeed")
    need(Decimal(measured["b_upper"]) < -80, "expected large upper B-line underspeed")

    # Boundary cases for the integer attenuation formula and fixed-point edge update.
    at_recovery = wind_deficit(16, 64, 64)
    one_cell_inside = wind_deficit(16, 64, 56)
    need(at_recovery == 0 and wind_edge(12000, at_recovery, at_recovery, 16) == 12000,
         "wind recovery boundary changed the unblocked edge")
    need(one_cell_inside > 0, "wind attenuation did not start inside the recovery radius")
    thin_wall = {(0, y, transverse) for y in range(4) for transverse in range(4)}
    thin_wall_rays = sum(
        any((along, y, transverse) in thin_wall for along in range(4))
        for y in range(4) for transverse in range(4)
    )
    full_wall = wind_deficit(thin_wall_rays, 64, 0)
    need(thin_wall_rays == 16 and full_wall == Q, "thin full wall did not block all 16 rays")
    need(wind_edge(12000, full_wall, full_wall, 16) == 0 and
         wind_edge(-12000, full_wall, full_wall, 16) == 0,
         "maximum wind attenuation reversed or retained flow")

    return {
        "recorded_binary_pairs": len(verification["file_pairs"]),
        "binary_pairs_rehashed_and_compared": binary_verified,
        "binary_pairs_omitted_from_compact_archive": binary_omitted,
        "recorded_trace_pairs": len(verification["traces"]),
        "trace_pairs_recompared_without_timers": trace_verified,
        "trace_pairs_omitted_from_compact_archive": trace_omitted,
        "raw_z_b_line_error_percent_recalculated": measured,
        "boundary_cases": [
            f"recovery cutoff: d=L gives D={at_recovery}; at d=L−0.5 m, D={one_cell_inside}",
            f"thin 0.125 m wall across a 0.5 m face: {thin_wall_rays}/16 rays, D={full_wall}/4096; ±12000 edge values both become 0",
        ],
    }


def main():
    repo = project_repo()
    portion_zip = show_archive(repo, "Luftraster_Portionen/Luftraster_Portionen.zip")
    wind_zip = show_archive(repo, "Luftraster_Windschatten/Hestia_Luftraster_Windschatten.zip")
    archives = [
        archive_result(portion_zip, "Luftraster_Portionen.zip",
                       "8ea5a7d7f7fb811f9dc362d84f83aa4f930da5af",
                       "Luftraster_Portionen/", "Luftraster_Portionen/MANIFEST.json"),
        archive_result(wind_zip, "Hestia_Luftraster_Windschatten.zip",
                       "8acdf82d188c287ce0a40496f67162e779576e7c",
                       "", "MANIFEST.json"),
    ]
    with zipfile.ZipFile(io.BytesIO(portion_zip)) as portion_archive:
        portions = portion_checks(portion_archive)
    with zipfile.ZipFile(io.BytesIO(wind_zip)) as wind_archive:
        wind = wind_checks(wind_archive)
    result = {
        "passed": True,
        "scope": "Luftraster 5 und 6, Stufe-0-Paketprüfung; keine Fremdskripte ausgeführt",
        "archives": archives,
        "portionen": portions,
        "windschatten": wind,
    }
    target = HERE / "results.json"
    target.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "passed": result["passed"],
        "manifest_entries_rehashed": sum(x["manifest_entries_rehashed"] for x in archives),
        "portion_timeline_rows": portions["timeline_rows_rechecked"],
        "wind_binary_pairs_rechecked": wind["binary_pairs_rehashed_and_compared"],
        "wind_trace_pairs_rechecked": wind["trace_pairs_recompared_without_timers"],
        "output": target.name,
    }, ensure_ascii=False))


if __name__ == "__main__":
    main()
