"""Repeat the fixed high-population sphere test in isolated native processes."""
import hashlib
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


def main(binaries, out, repeats):
    out.mkdir(parents=True, exist_ok=True)
    tasks = [(lanes, limit, threads, repeat) for lanes in (4, 8)
             for limit in (480, 800) for threads in (0, 2, 4, 6) for repeat in range(1, repeats + 1)]
    modules = {}
    for lanes in (4, 8):
        for variant in ("serial", "threaded"):
            exe = binaries / f"rapier{lanes}-{variant}.exe"
            with exe.open("rb") as file:
                modules[lanes, variant] = exe, hashlib.file_digest(file, "sha256").hexdigest()

    def run(task):
        lanes, limit, threads, repeat = task
        exe, digest = modules[lanes, "threaded" if threads else "serial"]
        env = os.environ.copy()
        env.pop("RAYON_NUM_THREADS", None)
        if threads:
            env["RAYON_NUM_THREADS"] = str(threads)
        raw = subprocess.check_output([exe, "hall-spheres", "probe", f"--active-limit={limit}"], env=env)
        data = json.loads(raw)
        assert data["activeLimit"] == limit and len(data["stepTimes"]) == 1800
        assert data["balanceErrorSteps"] == 0
        peak = max(max(s["activeBodies"], s["activeBodiesBeforePhysics"]) for s in data["stepTimes"])
        row = {"simdLanes": lanes, "limit": limit, "threads": threads, "repeat": repeat,
               "binarySha256": digest, "hash": data["stateHash"], "awakePeak": peak}
        with (out / f"native-{lanes}-{limit}-{threads}-{repeat}.json").open("x", encoding="utf-8") as file:
            json.dump(row, file)
        return row

    with ThreadPoolExecutor(max_workers=4) as executor:
        rows = list(executor.map(run, tasks))
    for lanes in (4, 8):
        for limit in (480, 800):
            group = [r for r in rows if r["simdLanes"] == lanes and r["limit"] == limit]
            assert len(group) == 4 * repeats
            hashes = sorted({r["hash"] for r in group})
            minimum = min(r["awakePeak"] for r in group)
            print(f"SIMD{lanes} limit {limit}: {len(group)} runs, min awake peak {minimum}, hashes {hashes}", flush=True)
    assert all(r["awakePeak"] > 256 for r in rows)


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 10)
