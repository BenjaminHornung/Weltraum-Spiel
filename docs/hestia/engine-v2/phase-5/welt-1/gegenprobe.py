"""Independent acceptance windows and accounting on the supplied traces."""
import csv
import io
import json
from collections import defaultdict
from statistics import mean
from zipfile import ZipFile
from quellen import git, REV, verify


def archive(folder):
    files = git("ls-tree", "-r", "--name-only", REV, folder).decode().splitlines()
    path, = (p for p in files if p.endswith(".zip"))
    data = git("show", REV + ":" + path)
    verify(data)
    return ZipFile(io.BytesIO(data))


def rows(z, path):
    return csv.DictReader(io.TextIOWrapper(z.open(path), encoding="utf-8"))


def weather():
    z = archive("Wetterfeld_3")
    root = "Hestia_Wetterfeld_3/data/"
    queries = z.read(root+"native_requests.txt").decode().splitlines()
    answers = z.read(root+"native_results.txt").decode().splitlines()
    q = 65536
    def smooth(w):
        x = max(0, min(w, q))
        return x*x*(3*q-2*x)//(q*q)
    checked = 0
    edge = {}
    for query, answer in zip(queries, answers, strict=True):
        if not query.startswith("W "):
            continue
        x,zpos,t,seq,start,rise,hold,fall,cx,cz,a,b,inner,co,si,den,drift = map(int,query.split()[1:18])
        dt = max(0,min(t-start,rise+hold+fall))
        cx += drift*(300*dt//60)
        cz += drift*(90*dt//60)
        dx,dz = x-cx,zpos-cz
        u = abs((dx*co+dz*si)//den)
        v = abs((-dx*si+dz*co)//den)
        radius = (min(a,u)*q//a)**2+(min(b,v)*q//b)**2
        weight = smooth((q*q-radius)*q//(q*q-(inner*q//10000)**2))
        fade = min(smooth(dt*q//rise),smooth((rise+hold+fall-dt)*q//fall))
        expected = [weight*fade//q,cx,cz]
        assert expected == list(map(int,answer.split()))
        checked += 1
        if (seq,x,zpos,t) in [(10,-25000,0,7199),(11,458000,335400,7199)]:
            edge[str(seq)] = expected
    assert edge == {"10":[65536,0,0],"11":[0,18000,5400]}
    directory = "Hestia_Wetterfeld_3/data/acceptance/"
    series = defaultdict(list)
    for r in rows(z, directory + "intervals.csv"):
        if r["profile"] == "temperate" and r["kind"] == "events":
            series[r["seed"], r["location"]].append((int(r["start_tick"]), int(r["end_tick"])))
    day = 60 * 86400
    result = []
    for r in rows(z, directory + "series.csv"):
        if r["profile"] != "temperate":
            continue
        spans = series[r["seed"], r["location"]]
        assert sum(b-a for a, b in spans) == int(r["rain_ticks"])
        for start in [0, 30*day]:
            end = start + 30*day
            wet = [(max(a, start), min(b, end)) for a, b in spans if a < end and b > start]
            gaps = [b-a for a, b in zip([start]+[b for _, b in wet], [a for a, _ in wet]+[end])]
            assert min(gaps) >= 0
            result.append((100*(1-sum(gaps)/(end-start)), max(gaps)/day,
                           sum(start <= a < end for a, _ in spans)/30))
    return dict(commandVectors=checked, boundaries=edge, windows=len(result), rainPercent=mean(v[0] for v in result),
                longestDryDays=mean(v[1] for v in result), eventsPerDay=mean(v[2] for v in result),
                outsideRainBand=sum(not 8 <= v[0] <= 15 for v in result))


def wind():
    lines = defaultdict(dict)
    for r in rows(archive("Luftraster_Windschatten"), "results/lines.csv"):
        lines[r["axis"] + r["line"]][float(r["distance_m"])] = float(r["shade_m_s"]) / (13107/4096)
    # The probe centres straddle the requested measurement planes.
    return {key: {str(d): mean([values[d-.25], values[d+.25]]) for d in (2, 8)}
            for key, values in lines.items()}


def air():
    z = archive("Luftraster_Portionen")
    base = "Luftraster_Portionen/results/"
    cases = json.loads(z.read(base+"summary.json"))["cases"]
    steps = at_cap = late = control = 0
    for name in [*cases, "control_door", "control_outdoor", "control_room"]:
        for r in rows(z, base+name+".csv"):
            assert r["hash_a"] == r["hash_b"] and int(r["work_units"]) <= 30000
            at_cap += int(r["work_units"]) == 30000
            if name.startswith("control_"):
                control += 1
            else:
                steps += 1
            late = max(late, int(r["max_service_gap"]))
    return dict(pairedSteps=steps, controlPairs=control, fullBudgetIncludingControls=at_cap, maxServiceGap=late)


def rain():
    z = archive("Regen_3")
    out = []
    for i in range(3):
        path = f"Hestia_Regen_3/evidence/run1/{i}/trace.csv"
        peak = 0
        for r in rows(z, path):
            assert int(r["input"]) == sum(int(r[k]) for k in ("film","evaporated","stored","handoff","deferred"))
            assert int(r["blend_w"])+int(r["blend_nw"]) == 65536
            peak = max(peak, int(r["deferred"]))
        out.append(dict(ticks=int(r["tick"]), peakDeferred=peak, remaining=int(r["deferred"])))
    return out


if __name__ == "__main__":
    print(json.dumps(dict(weather=weather(), wind=wind(), air=air(), rain=rain()), indent=2))
