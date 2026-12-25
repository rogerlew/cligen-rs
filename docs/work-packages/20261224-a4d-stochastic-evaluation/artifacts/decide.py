"""Apply the fixed scientific gate. Do not average sites, durations, or RNGs."""

from statistics import median
import json
from collections import defaultdict
from inputs import TMP, HERE, check, sha, SITES
import evaluate as ev

TARGETS = {"tmin_c": 0, "tmax_c": 1, "td_c": 4, "solar_mj": 3}


def station_delta(x):
    return {
        k: x["a4c"]["station_mean_mae"][j] - x["a4a"]["station_mean_mae"][j]
        for k, j in TARGETS.items()
    }


def decide(records):
    valid = [r for r in records if "parent_failure" not in r]
    check(len(valid) >= 2, "insufficient paired runs")
    station = {k: median(station_delta(r)[k] for r in valid) for k in TARGETS}
    failed = [k for k, v in station.items() if v > 0.5]
    change = {}
    missing = []
    for metric in ["mean", "lag", "amount"]:
        change[metric] = []
        for j in range(7):
            cells = [r["errors"]["power"][metric][j] for r in valid]
            if any(c["months"] != 12 for c in cells):
                missing.append(metric + "-" + ev.FIELDS[j])
                change[metric].append(None)
            else:
                change[metric].append(median(c["a4c"] - c["a4a"] for c in cells))
    wins = {k: sum(d is not None and d < 0 for d in ds) for k, ds in change.items()}
    power_ok = (
        not missing
        and wins["lag"] >= 4
        and wins["amount"] >= 4
        and max(change["mean"]) <= 0
    )
    invalid = sum(r["a4c"]["nonpositive"] for r in valid)
    i, n, f = records[0]["scenario"][:3]
    return dict(
        site=SITES[i]["id"],
        years=n,
        family=f,
        n=len(valid),
        complete=len(valid) == 3,
        station_delta=station,
        failed_station=failed,
        station_pass=not failed,
        power_delta=change,
        improved_fields=wins,
        power_missing=missing,
        power_pass=power_ok,
        nonpositive=invalid,
        physical_pass=not invalid,
        replicates=[dict(id=r["index"], station_delta=station_delta(r)) for r in valid],
    )


def main():
    data = (TMP / "first/scores.jsonl").read_bytes()
    manifest = json.loads((HERE / "manifest.json").read_bytes())
    records = list(map(json.loads, data.splitlines()))
    groups = defaultdict(list)
    failures = []
    for x, m in zip(records, manifest, strict=True):
        check((x["index"], x["scenario"]) == (m["index"], m["scenario"]), "case")
        if "parent_failure" in m:
            check(x["parent_failure"] == m["parent_failure"], "unrecorded failure")
            failures.append(x["index"])
        else:
            for family in ("a4a", "a4c"):
                check(x[family]["events"]["n"] == m["seal"]["days"], "coverage")
            check(
                x["a4a"]["events"]["total_mm"] == x["a4c"]["events"]["total_mm"],
                "rain changed",
            )
        groups[tuple(x["scenario"][:3])].append(x)
    check(len(groups) == 12 and len(records) == 36, "replicates")
    results = [decide(group) for group in groups.values()]
    gates = dict(
        complete_matrix=not failures,
        station=all(r["station_pass"] for r in results),
        external_product=all(r["power_pass"] for r in results),
        endpoint_pressure=all(r["physical_pass"] for r in results),
        independent_point_humidity_and_radiation=False,
    )
    report = dict(
        disposition="PASS" if all(gates.values()) else "HOLD",
        gates=gates,
        failed_parents=failures,
        fields=ev.FIELDS,
        scores_sha256=sha(data),
        groups=results,
    )
    print(json.dumps(report, indent=2, allow_nan=False))


if __name__ == "__main__":
    main()
