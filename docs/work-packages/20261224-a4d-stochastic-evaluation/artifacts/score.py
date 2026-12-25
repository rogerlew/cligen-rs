"""Score sealed runs. No access to scoring data from the simulator."""

from concurrent.futures import ProcessPoolExecutor
from datetime import date
from functools import lru_cache
import json
import sys
from unittest.mock import patch

import numpy as np
import pyarrow.parquet as pq

from inputs import HERE, TMP, SITES, check, sha, companion, encode, DAY
import evaluate as ev


def conditional_average(flags, mask):
    return float(flags[mask].mean()) if mask.any() else None


def events(x, adjacent):
    rain, low, high = x[:, :3].T
    wet = rain > 0
    return dict(
        n=len(rain),
        wet=int(wet.sum()),
        ge1=int((rain >= 1).sum()),
        total_mm=float(rain.sum()),
        wet_mm_p50_p95_p99_max=np.quantile(rain[wet], [0.5, 0.95, 0.99, 1]).tolist(),
        pww=conditional_average(wet[1:], wet[:-1] & adjacent),
        pwd=conditional_average(wet[1:], (~wet[:-1]) & adjacent),
        hot_dry=int(((high >= 30) & ~wet).sum()),
        warm_wet=int(((low >= 10) & wet).sum()),
        cold_wet=int(((low <= 0) & wet).sum()),
    )


def load(i, name):
    site = SITES[i]["id"]
    r = json.loads((HERE / "inputs.json").read_bytes())[site]["inputs"][name]
    payload = (TMP / f"{i}-{name}.rows").read_bytes()
    check(sha(payload) == r["rows_sha256"], "reference drift")
    dates, rows = zip(
        *[(date.fromisoformat(d), v) for d, v in json.loads(payload) if v is not None]
    )
    adjacent = np.array([b - a == DAY for a, b in zip(dates, dates[1:])])
    check(len(dates) == r["valid"] and adjacent.sum() == r["pairs"], "mask mismatch")
    return dates, np.array(rows), adjacent


def stats(dates, x, adjacent):
    months = np.array([d.month for d in dates])
    results = []
    for m in range(1, 13):
        select = months == m
        ix = np.flatnonzero(adjacent & select[1:]) + 1
        results.append(
            dict(
                n=int(select.sum()),
                pairs=len(ix),
                mean=[float(v[select].mean()) if select.any() else None for v in x.T],
                lag=[ev.corr(v[ix], v[ix - 1]) for v in x.T],
            )
        )
    return results


def error(a, b):
    out = {}
    for k in ("mean", "lag"):
        values = []
        for j in range(len(a[0][k])):
            valid = [
                abs(m[k][j] - n[k][j])
                for m, n in zip(a, b, strict=True)
                if None not in (m[k][j], n[k][j])
            ]
            values.append(
                dict(months=len(valid), mae=float(np.mean(valid)) if valid else None)
            )
        out[k] = values
    return out


def summarize(i, dates, x, bounds, kind):
    with patch.object(ev, "STATION", SITES[i]["station"].split("/", 1)[1]):
        pooled, months = ev.summarize(dates, x, bounds, kind)
    pooled["events"] = events(x, np.ones(len(x) - 1, dtype=bool))
    return pooled, months


@lru_cache(maxsize=3)
def targets(i):
    _, donors = companion(i)
    bounds = {}
    for m in range(1, 13):
        depth = [v["rain_mm"] for v in donors if v["wet"] and v["date"].month == m]
        bounds[m] = (min(depth), max(depth))
    refs = {}
    for tag in ("power", "prism", "gridmet", "ghcn"):
        dates, x, adj = load(i, tag)
        r = dict(events=events(x, adj))
        if tag in ("power", "prism"):
            r["summary"], r["monthly"] = summarize(i, dates, x[:, :7], bounds, tag)
        if tag in ("power", "gridmet"):
            r["rh"] = stats(dates, x[:, -2:], adj)
        if tag == "ghcn":
            r["point"] = stats(dates, x[:, :3], adj)
        refs[tag] = r
    return bounds, refs


def score(args):
    root, record = args
    idx = record["index"]
    i, n, family, burn = record["scenario"]
    bounds, refs = targets(i)
    folder = root / str(idx)
    result = dict(index=idx, scenario=record["scenario"])
    if "parent_failure" in record:
        return dict(**result, parent_failure=record["parent_failure"])
    monthly = []
    for name, file, key in [
        ("a4a", "weather.cli.parquet", "parent_sha256"),
        ("a4c", "joint.study.parquet", "parquet_sha256"),
    ]:
        path = folder / file
        check(sha(path.read_bytes()) == record["seal"][key], "unsealed")
        rows = pq.read_table(path).to_pylist()
        dates, x = ev.convert(rows, name == "a4a")
        adj = np.ones(len(x) - 1, dtype=bool)
        agg, months = summarize(i, dates, x, bounds, name)
        monthly.append(months)
        if name == "a4a":
            rh = np.array([[r["rhmin_pct"], r["rhmax_pct"]] for r in rows])
            result["storms"] = {
                k: np.quantile(
                    [r[k] for r in rows if r["precip_mm"] > 0], [0.5, 0.95, 0.99, 1]
                ).tolist()
                for k in ("duration_h", "time_to_peak_fraction", "peak_intensity_ratio")
            }
        else:
            cold, warm, _ = ev.pressure(x)
            rh = 100 * (1 - x[:, [6, 5]] / np.column_stack([warm, cold]))
            for cat in ("below", "above"):
                check(
                    agg[cat]["n"] == record["seal"]["depth_counts"][cat],
                    "support mismatch",
                )
        # Keep invalid endpoint proxies visible. Never clamp or remove them.
        agg["invalid_rh_proxy"] = int(
            (
                (rh[:, 0] <= 0)
                | (rh[:, 1] <= 0)
                | (rh[:, 1] > 100)
                | (rh[:, 0] > rh[:, 1])
            ).sum()
        )
        rh_stats = stats(dates, rh, adj)
        agg["rh_mae"] = {
            k: error(rh_stats, refs[k]["rh"]) for k in ("power", "gridmet")
        }
        agg["point_mae"] = error(stats(dates, x[:, :3], adj), refs["ghcn"]["point"])
        result[name] = agg
    check(
        result["a4a"]["events"]["wet"] == result["a4c"]["events"]["wet"], "wet support"
    )
    result["errors"] = {
        k: ev.compare([refs[k]["monthly"], *monthly]) for k in ("power", "prism")
    }
    (folder / "monthly.json").write_bytes(encode(monthly))
    result["monthly_sha256"] = sha((folder / "monthly.json").read_bytes())
    return result


if __name__ == "__main__":
    root = TMP / sys.argv[1]
    raw = (root / "manifest.json").read_bytes()
    check(
        sha(raw) == json.loads((HERE / "checks.json").read_bytes())["manifest_sha256"],
        "audit missing",
    )
    with ProcessPoolExecutor(max_workers=8) as pool:
        results = list(pool.map(score, [(root, r) for r in json.loads(raw)]))
    (root / "scores.jsonl").write_bytes(b"".join(map(encode, results)))
    (root / "reference.json").write_bytes(
        encode({s["id"]: targets(i)[1] for i, s in enumerate(SITES)})
    )
