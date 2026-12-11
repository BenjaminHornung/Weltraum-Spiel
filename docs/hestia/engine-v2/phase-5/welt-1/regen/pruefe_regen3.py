#!/usr/bin/env python3
"""Read-only checksum, balance, quality, and exact-boundary checks for Regen 3."""

from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import math
import struct
import subprocess
import zipfile
from fractions import Fraction
from pathlib import Path


EXPECTED_ARCHIVE_SHA256 = "a2331281bfb9102dbb5bbe910d4cb7859e0e6e5cf20b68a999afd070aa4fdb4d"
EXPECTED_REGEN2_SHA256 = "ac0d9eb6a0c0be1dc8f5ba550745b30477b122215529bf1a1c3ce498cf642d13"
FRACTION_SCALE = 1 << 28
EXPECTED_STRICT_WINDOW = {
    "faces": 1152,
    "positive_reference_faces": 612,
    "zero_reference_faces": 540,
    "reference_flux_q4096": 2394368,
    "blend_flux_q4096": 2554828,
    "absolute_error_q4096": 389148,
    "false_wet_faces": 153,
    "bad_positive_gt25_faces": 38,
}


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def qtext(archive: zipfile.ZipFile, root: str, relative: str) -> bytes:
    return archive.read(f"{root}/{relative}")


def face_flux_exact(x: int, z: int, face: int, visible: int, total: int = 16) -> int:
    """Independent integer form of the contract's final-floor face flux."""
    if total == 0 or visible > total:
        raise ValueError("bad sample count")
    if face == 0:
        return 4096 * visible // total
    component = abs(x) if face == 1 and x > 0 else 0
    component = abs(x) if face == 2 and x < 0 else component
    component = abs(z) if face == 3 and z > 0 else component
    component = abs(z) if face == 4 and z < 0 else component
    norm2 = x * x + z * z
    if not component or not visible or not norm2:
        return 0
    right = (4096 * visible * component) ** 2
    low, high = 0, 4096 // 4 + 1
    while low + 1 < high:
        middle = (low + high) // 2
        lhs = (4 * total * middle) ** 2 * norm2
        if lhs <= right:
            low = middle
        else:
            high = middle
    return low


def exact_ray_cells(start: tuple[Fraction, Fraction, Fraction], velocity: tuple[int, int, int],
                    bounds: tuple[int, int, int]) -> list[tuple[int, int, int]]:
    """Trace positive-length voxel intervals with exact rational boundary times."""
    cell = [math.floor(p) for p in start]
    for axis, speed in enumerate(velocity):
        if speed < 0 and start[axis].denominator == 1:
            cell[axis] -= 1
    position = list(start)
    current_time = Fraction(0)
    path: list[tuple[int, int, int]] = []
    for _ in range(128):
        if not (0 <= cell[0] < bounds[0] and 0 <= cell[1] < bounds[1] and 0 <= cell[2] < bounds[2]):
            break
        path.append(tuple(cell))
        crossing_times: list[Fraction | None] = []
        for axis, speed in enumerate(velocity):
            if speed > 0:
                boundary = Fraction(cell[axis] + 1)
                crossing_times.append((boundary - position[axis]) / speed)
            elif speed < 0:
                boundary = Fraction(cell[axis])
                crossing_times.append((boundary - position[axis]) / speed)
            else:
                crossing_times.append(None)
        candidates = [t for t in crossing_times if t is not None and t > current_time]
        if not candidates:
            break
        next_time = min(candidates)
        tied = [axis for axis, t in enumerate(crossing_times) if t == next_time]
        for axis in tied:
            cell[axis] += 1 if velocity[axis] > 0 else -1
        current_time = next_time
    return path


def check_edge_cases() -> list[dict[str, object]]:
    # A centered diagonal sample reaches x/y/z boundaries together. Cells touched
    # only at that point must not intercept it; a positive-length cell must.
    path = exact_ray_cells((Fraction(5, 2), Fraction(1), Fraction(5, 2)), (-1, 4, -1), (5, 6, 5))
    grazing_blocker = (1, 2, 2)
    positive_blocker = (2, 2, 2)
    assert grazing_blocker not in path
    assert positive_blocker in path

    # Diagonal side-face flux lies just above 724 and below 725 in Q4096.
    diagonal_flux = face_flux_exact(1, 1, 1, 16, 16)
    assert diagonal_flux == 724
    assert (4 * 16 * diagonal_flux) ** 2 * 2 <= (4096 * 16) ** 2
    assert (4 * 16 * (diagonal_flux + 1)) ** 2 * 2 > (4096 * 16) ** 2
    return [
        {
            "case": "point_only_grazing_at_triple_boundary",
            "setup": "one 4x4 midpoint at (2.5,1,2.5), ray (-1,+4,-1); blockers at (1,2,2) and (2,2,2)",
            "visited_cells": [list(p) for p in path],
            "grazing_blocker_visited": grazing_blocker in path,
            "positive_length_blocker_visited": positive_blocker in path,
            "result": "PASS: grazing cell does not block; positive-length cell does",
        },
        {
            "case": "diagonal_side_flux_integer_floor_boundary",
            "setup": "direction (1,1), -X face, 16/16 samples, exact Q4096 integer comparisons",
            "floor_q4096": diagonal_flux,
            "lower_bound_holds": (4 * 16 * diagonal_flux) ** 2 * 2 <= (4096 * 16) ** 2,
            "next_integer_exceeds": (4 * 16 * (diagonal_flux + 1)) ** 2 * 2 > (4096 * 16) ** 2,
            "result": "PASS: floor is exactly 724, no floating-point square root",
        },
    ]


def decode_face(key: int) -> tuple[int, int, int, int]:
    cell = key // 6
    return cell % 512, (cell // 512) % 128, cell // (512 * 128), key % 6


def quality_checks(archive: zipfile.ZipFile, root: str) -> dict[str, object]:
    raw = qtext(archive, root, "quality/run2/quality_raw.bin")
    if raw[:4] != b"R3Q1":
        raise AssertionError("quality raw magic mismatch")
    case_count, scale = struct.unpack_from("<II", raw, 4)
    if (case_count, scale) != (72, 4096):
        raise AssertionError(f"unexpected quality header: {case_count=} {scale=}")
    offset = 12
    selected: dict[str, int] = {}
    selected_all: dict[str, int] | None = None
    cases_checked = 0
    computed_cases: dict[tuple[int, int, int], dict[str, int]] = {}
    for _ in range(case_count):
        region, sector, position, dx, dz, weight, count, has64 = struct.unpack_from("<IIIIIIII", raw, offset)
        offset += 32
        dx = dx - (1 << 32) if dx >= (1 << 31) else dx
        dz = dz - (1 << 32) if dz >= (1 << 31) else dz
        totals = {"faces": 0, "reference": 0, "blend": 0, "l1": 0, "false_wet": 0, "false_wet_flux": 0,
                  "bad_positive": 0, "reference_positive": 0, "reference_zero": 0}
        strict = {"faces": 0, "reference": 0, "blend": 0, "l1": 0, "false_wet": 0, "false_wet_flux": 0,
                  "bad_positive": 0, "reference_positive": 0, "reference_zero": 0}
        for _face in range(count):
            key, direct, blend, direct64 = struct.unpack_from("<IHHH", raw, offset)
            offset += 10
            if not has64 and direct64 != 65535:
                raise AssertionError("missing direct64 values must use sentinel 65535")
            delta = abs(int(blend) - int(direct))
            for dest in (totals,):
                dest["faces"] += 1
                dest["reference"] += direct
                dest["blend"] += blend
                dest["l1"] += delta
                if direct == 0:
                    dest["reference_zero"] += 1
                    dest["false_wet"] += blend > 0
                    dest["false_wet_flux"] += blend
                else:
                    dest["reference_positive"] += 1
                    dest["bad_positive"] += 4 * delta > direct
            x, y, z, face = decode_face(key)
            in_strict = region == 2 and sector == 0 and position == 1 and face == 0 and 104 <= x <= 127 and 0 <= y <= 15 and 52 <= z <= 99
            if in_strict:
                strict["faces"] += 1
                strict["reference"] += direct
                strict["blend"] += blend
                strict["l1"] += delta
                if direct == 0:
                    strict["reference_zero"] += 1
                    strict["false_wet"] += blend > 0
                    strict["false_wet_flux"] += blend
                else:
                    strict["reference_positive"] += 1
                    strict["bad_positive"] += 4 * delta > direct
        if region == 2 and sector == 0 and position == 1:
            selected_all = totals
            selected = {
                "faces": strict["faces"],
                "positive_reference_faces": strict["reference_positive"],
                "zero_reference_faces": strict["reference_zero"],
                "reference_flux_q4096": strict["reference"],
                "blend_flux_q4096": strict["blend"],
                "absolute_error_q4096": strict["l1"],
                "false_wet_faces": strict["false_wet"],
                "bad_positive_gt25_faces": strict["bad_positive"],
                "false_wet_flux_q4096": strict["false_wet_flux"],
            }
        computed_cases[(region, sector, position)] = totals
        cases_checked += 1
    if offset != len(raw):
        raise AssertionError(f"quality raw has {len(raw)-offset} trailing bytes")
    expected_subset = {key: selected.get(key) for key in EXPECTED_STRICT_WINDOW}
    if expected_subset != EXPECTED_STRICT_WINDOW:
        raise AssertionError(f"strict downwind window mismatch: {selected}")
    if selected_all is None:
        raise AssertionError("target quality case missing")
    if selected_all["false_wet"] != 497 or selected_all["faces"] != 7680:
        raise AssertionError(f"full shadow-region result changed: {selected_all}")
    region_names = {"wall": 0, "house_a": 1, "shadow_ground": 2}
    csv_rows = 0
    with archive.open(f"{root}/quality/run2/quality_metrics.csv") as stream:
        for row in csv.DictReader(io.TextIOWrapper(stream, encoding="utf-8", newline="")):
            key = (region_names[row["region"]], int(row["sector"]), int(row["position"]))
            got = computed_cases[key]
            pairs = (("faces", "faces"), ("reference_flux_q4096", "reference"),
                     ("blend_flux_q4096", "blend"), ("absolute_error_q4096", "l1"),
                     ("false_wet_faces", "false_wet"))
            for csv_name, actual_name in pairs:
                if int(row[csv_name]) != got[actual_name]:
                    raise AssertionError(f"quality CSV/raw mismatch at {key} {csv_name}")
            csv_rows += 1
    if csv_rows != case_count:
        raise AssertionError(f"quality CSV case count mismatch: {csv_rows}")
    return {
        "case_count": cases_checked,
        "quality_csv_rows_recomputed": csv_rows,
        "raw_bytes": len(raw),
        "strict_downwind_rectangle": selected,
        "strict_false_wet_percent_of_dry": round(100 * selected["false_wet_faces"] / selected["zero_reference_faces"], 6),
        "strict_false_wet_mass_ul": round(selected["false_wet_flux_q4096"] / 4096, 6),
        "full_shadow_region_faces": selected_all["faces"],
        "full_shadow_region_false_wet_faces": selected_all["false_wet"],
        "full_shadow_region_false_wet_percent_of_dry": round(100 * selected_all["false_wet"] / selected_all["reference_zero"], 6),
    }


def trace_checks(archive: zipfile.ZipFile, root: str) -> list[dict[str, object]]:
    results = []
    ramp_values: list[int] = []
    for case in range(3):
        name = f"evidence/run1/{case}/trace.csv"
        with archive.open(f"{root}/{name}") as stream:
            reader = csv.DictReader(io.TextIOWrapper(stream, encoding="utf-8", newline=""))
            rows = 0
            max_abs_balance = 0
            blend_bad = 0
            for row in reader:
                rows += 1
                left = int(row["input"]) * FRACTION_SCALE + int(row["input_fraction"])
                right = sum(int(row[k]) for k in ("film", "evaporated", "stored", "handoff", "deferred", "boundary_transfer")) * FRACTION_SCALE
                right += int(row["deferred_fraction"])
                delta = left - right
                max_abs_balance = max(max_abs_balance, abs(delta))
                if int(row["blend_w"]) + int(row["blend_nw"]) != 65536:
                    blend_bad += 1
                if case == 0 and 3600 <= int(row["tick"]) <= 3719:
                    ramp_values.append(int(row["blend_nw"]))
            if rows == 0 or max_abs_balance != 0 or blend_bad != 0:
                raise AssertionError(f"trace failed {name}: {rows=} {max_abs_balance=} {blend_bad=}")
            results.append({"case": case, "trace": name, "rows": rows, "max_abs_balance_numerator": max_abs_balance,
                            "bad_blend_rows": blend_bad})
    if len(ramp_values) != 120 or ramp_values[0] != 546 or ramp_values[-1] != 65536 or not all(
        later > earlier for earlier, later in zip(ramp_values, ramp_values[1:])
    ):
        raise AssertionError(f"120-tick ramp mismatch: {ramp_values[:2]} ... {ramp_values[-2:]}")
    results.append({"case": "NW ramp", "ticks": len(ramp_values), "first_weight": ramp_values[0],
                    "last_weight": ramp_values[-1], "strictly_increasing": True})
    return results


def regen2_input_check(archive_path: Path, regen3_inputs: dict[str, dict[str, object]],
                       regen3_payloads: dict[str, bytes]) -> dict[str, object]:
    payload = archive_bytes_from(archive_path, "Regen_2/Hestia_Regen_2_Referenz.zip")
    got_archive_hash = sha256(payload)
    if got_archive_hash != EXPECTED_REGEN2_SHA256:
        raise AssertionError(f"Regen 2 archive SHA-256 mismatch: {got_archive_hash}")
    checked = {}
    with zipfile.ZipFile(io.BytesIO(payload)) as archive:
        for relative, expected in regen3_inputs.items():
            member = f"Hestia_Regen_2/inputs/{relative}"
            data = archive.read(member)
            result = {"bytes": len(data), "sha256": sha256(data)}
            if result["bytes"] != expected["bytes"] or result["sha256"] != expected["sha256"] or data != regen3_payloads[relative]:
                raise AssertionError(f"Regen 2/3 input differs: {relative}")
            result["same_as_regen3_input"] = True
            checked[relative] = result
    return {"bytes": len(payload), "sha256": got_archive_hash, "inputs_match_regen3": checked}


def archive_bytes_from(path, key):
    if path.exists():
        return path.read_bytes()
    return subprocess.check_output(["git", "-C", str(Path(__file__).parent), "show",
                                    "76ae298c0b1f5342623d5fc8050ec6f0cef82a19:" + key])


def run(archive_path: Path, regen2_path: Path) -> dict[str, object]:
    archive_bytes = archive_bytes_from(archive_path, "Regen_3/Hestia_Regen_3_Referenz.zip")
    archive_hash = sha256(archive_bytes)
    if archive_hash != EXPECTED_ARCHIVE_SHA256:
        raise AssertionError(f"archive SHA-256 mismatch: {archive_hash}")
    with zipfile.ZipFile(io.BytesIO(archive_bytes)) as archive:
        infos = archive.infolist()
        names = [entry.filename for entry in infos]
        if len(names) != len(set(names)):
            raise AssertionError("duplicate ZIP paths")
        roots = {Path(name).parts[0] for name in names if name}
        if len(roots) != 1:
            raise AssertionError(f"unexpected ZIP roots: {roots}")
        root = roots.pop()
        for info in infos:
            parts = Path(info.filename).parts
            if Path(info.filename).is_absolute() or ".." in parts or ((info.external_attr >> 16) & 0o170000) == 0o120000:
                raise AssertionError(f"unsafe archive entry: {info.filename}")

        manifest = json.loads(qtext(archive, root, "manifest.json"))
        declared = {entry["path"]: entry for entry in manifest["files"]}
        actual = {Path(name).relative_to(root).as_posix() for name in names if not name.endswith("/") and name != f"{root}/manifest.json"}
        if actual != set(declared):
            raise AssertionError(f"manifest paths differ: missing={sorted(set(declared)-actual)[:5]} extra={sorted(actual-set(declared))[:5]}")
        bad = []
        for relative, expected in declared.items():
            payload = qtext(archive, root, relative)
            got_hash = sha256(payload)
            if len(payload) != expected["bytes"] or got_hash != expected["sha256"]:
                bad.append(relative)
        if bad:
            raise AssertionError(f"manifest verification failed: {bad[:5]}")

        sources = json.loads(qtext(archive, root, "quellen.json"))
        input_results = {}
        input_payloads = {}
        for relative, expected in sources["inputs"].items():
            payload = qtext(archive, root, f"inputs/{relative}")
            input_payloads[relative] = payload
            result = {"bytes": len(payload), "sha256": sha256(payload), "expected_bytes": expected["bytes"],
                      "expected_sha256": expected["sha256"]}
            if result["bytes"] != result["expected_bytes"] or result["sha256"] != result["expected_sha256"]:
                raise AssertionError(f"input checksum mismatch: {relative}")
            input_results[relative] = result

        basin_results = []
        for run_number in (1, 2):
            for case in ("roof", "stress80k"):
                prefix = f"basin/data/run{run_number}/{case}/after/"
                actual_basins = qtext(archive, root, prefix + "basins.bin")
                reference_basins = qtext(archive, root, prefix + "reference-basins.bin")
                if actual_basins != reference_basins:
                    raise AssertionError(f"basin/reference bytes differ: run{run_number}/{case}")
                basin_results.append({"run": run_number, "case": case, "bytes": len(actual_basins),
                                      "sha256": sha256(actual_basins), "byte_equal_reference": True})

        repeatability = json.loads(qtext(archive, root, "evidence/repeatability.json"))
        included_pairs = []
        for entry in repeatability["files"]:
            first = f"{root}/evidence/run1/{entry['path']}"
            second = f"{root}/evidence/run2/{entry['path']}"
            if first in names and second in names:
                a, b = archive.read(first), archive.read(second)
                included_pairs.append({"path": entry["path"], "bytes": len(a), "equal": a == b})
                if a != b:
                    raise AssertionError(f"included repeatability pair differs: {entry['path']}")

        result = {
            "archive": {"file": archive_path.name, "bytes": len(archive_bytes), "sha256": archive_hash,
                        "zip_entries": len(infos), "manifest_files": len(declared), "manifest_verified": len(declared)},
            "inputs": input_results,
            "regen2_baseline": regen2_input_check(regen2_path, input_results, input_payloads),
            "basin_after_vs_reference": basin_results,
            "repeatability_claim": {"report_files": repeatability["file_count"],
                                    "reported_bytes_per_run": repeatability["compared_bytes_per_run"],
                                    "reported_all_equal": repeatability["all_equal"],
                                    "paired_files_present_in_archive": len(included_pairs),
                                    "present_pairs": included_pairs,
                                    "limitation": "The archive omits most full-state pairs and run2 trace files; the 370,814,683-byte all-equal claim cannot be independently recomputed from this delivery."},
            "run1_balance_and_blend": trace_checks(archive, root),
            "quality": quality_checks(archive, root),
            "own_edge_cases": check_edge_cases(),
            "scope": "Read-only recomputation. No delivered simulation, compiler, timer, browser, or external dependency executed.",
        }
    return result


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("archive", nargs="?", type=Path, default=Path(__file__).with_name("Hestia_Regen_3_Referenz.zip"))
    parser.add_argument("--regen2", type=Path, default=Path(__file__).with_name("Regen_2_Referenz.zip"))
    parser.add_argument("--out", type=Path, default=Path(__file__).with_name("regen3_pruefung.json"))
    args = parser.parse_args()
    result = run(args.archive, args.regen2)
    args.out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"archive_sha256": result["archive"]["sha256"], "manifest_files_verified": result["archive"]["manifest_verified"],
                      "quality_strict_false_wet": result["quality"]["strict_downwind_rectangle"]["false_wet_faces"],
                      "trace_rows": sum(x.get("rows", 0) for x in result["run1_balance_and_blend"]), "out": str(args.out)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
