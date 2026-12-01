"""Windows host sampling for the headed Chrome E8 runs."""
import ctypes
import json
import os
import shutil
import subprocess
import sys
import time
from ctypes import wintypes
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
WIN = ctypes.WinDLL("kernel32", use_last_error=True)
WIN.CreateFileW.argtypes = (
    wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, wintypes.LPVOID,
    wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE,
)
WIN.CreateFileW.restype = wintypes.HANDLE
WIN.CreateJobObjectW.argtypes = (wintypes.LPVOID, wintypes.LPCWSTR)
WIN.CreateJobObjectW.restype = wintypes.HANDLE
WIN.AssignProcessToJobObject.argtypes = (wintypes.HANDLE, wintypes.HANDLE)
WIN.QueryInformationJobObject.argtypes = (
    wintypes.HANDLE, ctypes.c_int, wintypes.LPVOID, wintypes.DWORD, wintypes.LPVOID,
)
WIN.TerminateJobObject.argtypes = (wintypes.HANDLE, wintypes.UINT)
WIN.CloseHandle.argtypes = (wintypes.HANDLE,)


class JobAccounting(ctypes.Structure):
    _fields_ = [
        ("user", ctypes.c_int64), ("kernel", ctypes.c_int64),
        ("period_user", ctypes.c_int64), ("period_kernel", ctypes.c_int64),
        ("faults", wintypes.DWORD), ("processes", wintypes.DWORD),
        ("active", wintypes.DWORD), ("terminated", wintypes.DWORD),
    ]


def check(ok):
    if not ok:
        raise ctypes.WinError(ctypes.get_last_error())
    return ok


def snapshot(job):
    power = (ctypes.c_ubyte * 12)()
    check(WIN.GetSystemPowerStatus(ctypes.byref(power)))
    if power[0] != 1:
        raise RuntimeError(f"AC check failed, ACLineStatus={power[0]}")
    idle, kernel, user = (ctypes.c_uint64() for _ in range(3))
    check(WIN.GetSystemTimes(ctypes.byref(idle), ctypes.byref(kernel), ctypes.byref(user)))
    stats = JobAccounting()
    check(WIN.QueryInformationJobObject(job, 1, ctypes.byref(stats), ctypes.sizeof(stats), None))
    return datetime.now(timezone.utc), kernel.value + user.value, idle.value, stats.kernel + stats.user


def sample(log, old, new):
    capacity, idle, own = (end - start for start, end in zip(old[1:], new[1:]))
    if capacity > 0:
        print(json.dumps({
            "start": old[0].isoformat(timespec="milliseconds"), "end": new[0].isoformat(timespec="milliseconds"),
            "acLineStatus": 1, "backgroundCpuPercent": 100 * max(0, capacity - idle - own) / capacity,
        }), file=log, flush=True)


def main(out, options):
    out.mkdir(parents=True, exist_ok=True)
    common = subprocess.check_output(
        ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], cwd=HERE, text=True,
    ).strip()
    lock_path = Path(common).parent / ".hestia-engine-v2-2.1-measure.lock"
    lock = WIN.CreateFileW(str(lock_path), 0xC0000000, 0, None, 4, 0x80, None)
    if lock == ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        job = check(WIN.CreateJobObjectW(None, None))
        try:
            node = shutil.which("node")
            if options[:1] == ["playwright"]:
                cli = HERE.parents[1] / "node_modules" / "@playwright" / "test" / "cli.js"
                gate = ('process.stdin.once("data", () => { process.stdin.pause(); '
                        'const [, cli, ...args] = process.argv; process.argv = [process.execPath, cli, ...args]; require(cli); });')
                argv = [node, "-e", gate, str(cli), *options[1:]]
            else:
                argv = [node, str(HERE / "threads-evidence.mjs"), str(out), *options]
            with (out / "host.jsonl").open("x", encoding="utf-8") as log, subprocess.Popen(
                argv, env={**os.environ, "HESTIA_MEASURE_GATE": "1"}, stdin=subprocess.PIPE,
            ) as process:
                try:
                    check(WIN.AssignProcessToJobObject(job, int(process._handle)))
                except OSError:
                    process.kill()
                    raise
                try:
                    previous = snapshot(job)
                    time.sleep(0.75)
                    current = snapshot(job)
                    sample(log, previous, current)
                    previous = current
                    process.stdin.write(b"1")
                    process.stdin.close()
                    while True:
                        try:
                            code = process.wait(timeout=1.5)
                        except subprocess.TimeoutExpired:
                            current = snapshot(job)
                            sample(log, previous, current)
                            previous = current
                        else:
                            time.sleep(0.75)
                            sample(log, previous, snapshot(job))
                            return code
                finally:
                    if process.poll() is None:
                        WIN.TerminateJobObject(job, 1)
        finally:
            WIN.CloseHandle(job)
    finally:
        WIN.CloseHandle(lock)


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]).resolve(), sys.argv[2:]))
