"""Score frozen controls and candidates on the same development reference."""

from datetime import date
import json
import subprocess
import sys
import numpy as np
import pyarrow.parquet as pq

from control import STATION, read
from preflight import BASE, CASES, HERE, KERNEL, ROOT, axis, check, companion, sha

FIELDS = ["tmin_c", "tmax_c", "range_c", "solar_mj", "td_c", "vpdmin_pa", "vpdmax_pa"]


def corr(x, y):
    if len(x) < 2 or np.ptp(x) == 0 or np.ptp(y) == 0:
        return None
    return float(np.corrcoef(x, y)[0, 1])


def station():
    lines = (ROOT / "fixtures" / STATION).read_text().splitlines()

    def series(prefix):
        (line,) = [line for line in lines if line.strip().startswith(prefix)]
        return np.array(line.split()[-12:], dtype=float)

    low, high, td = [
        (series(name) - 32) * 5 / 9 for name in ["TMIN AV", "TMAX AV", "DEW PT"]
    ]
    return np.column_stack([low, high, high - low, series("SOL.RAD") * 0.04184, td])


def describe(rows):
    if not len(rows):
        return {"n": 0, "mean": None, "std": None, "quantiles": None}
    return dict(
        n=len(rows),
        mean=rows.mean(axis=0).tolist(),
        std=rows.std(axis=0).tolist(),
        quantiles=np.quantile(rows, [0.05, 0.5, 0.95], axis=0).tolist(),
    )


def convert(rows, parent):
    dates = [date(r["year"], r["month"], r["day_of_month"]) for r in rows]
    values = np.array(
        [
            [
                r["precip_mm"],
                r["tmin_c"],
                r["tmax_c"],
                r["solar_langley_day"] * 0.04184,
                r["tdew_c"],
                0.0 if parent else r["vpdmin_pa"],
                0.0 if parent else r["vpdmax_pa"],
            ]
            for r in rows
        ]
    )
    return dates, values


def pressure(values):
    text = "".join(f"{r[1]} {r[2]} {r[4]}\n" for r in values)
    raw = subprocess.check_output([KERNEL], input=text, text=True)
    p = np.array([list(map(float, line.split())) for line in raw.splitlines()])
    check(p.shape == (len(values), 3) and np.all(p > 0), "pressure")
    return p.T


def summarize(dates, values, bounds, kind):
    check(all((d - dates[0]).days == i for i, d in enumerate(dates)), "scoring gap")
    cold, warm, vp = pressure(values)
    rain, lo, hi, srad, td, a, b = values.T
    if kind == "a4a":
        a, b = np.maximum(cold - vp, 0.0), np.maximum(warm - vp, 0.0)
    check(np.all((a >= 0) & (b >= a)), "endpoints")
    rows = np.column_stack([lo, hi, hi - lo, srad, td, a, b])
    months = np.array([d.month for d in dates])
    limits = np.array([bounds[m] for m in months])
    wet = rain > 0
    below = wet & (rain < limits[:, 0])
    above = rain > limits[:, 1]
    failures = (cold <= a) | (warm <= b)

    def outside(mask, gap):
        return dict(
            n=int(mask.sum()),
            max_gap_mm=float(gap[mask].max()) if mask.any() else None,
            mean_depth_mm=float(rain[mask].mean()) if mask.any() else None,
            mean_weather=rows[mask].mean(axis=0).tolist() if mask.any() else None,
            nonpositive=int(failures[mask].sum()),
        )

    def one(mask):
        dry, rainy = rows[mask & ~wet], rows[mask & wet]
        ix = np.flatnonzero(mask)
        lag = ix[ix > 0]
        return dict(
            all=describe(rows[mask]),
            wet=describe(rainy),
            dry=describe(dry),
            wet_dry=(rainy.mean(axis=0) - dry.mean(axis=0)).tolist()
            if len(rainy) and len(dry)
            else None,
            amount=[corr(rain[mask & wet], x) for x in rainy.T],
            pairs=len(lag),
            lag=[corr(x[lag], x[lag - 1]) for x in rows.T],
            joint=[corr(a[mask], b[mask])],
            below=outside(mask & below, limits[:, 0] - rain),
            above=outside(mask & above, rain - limits[:, 1]),
            td_below=int((td[mask] < lo[mask]).sum()),
            cold_gt=int((vp[mask] > cold[mask]).sum()),
            cold_eq=int((vp[mask] == cold[mask]).sum()),
            warm_gt=int((vp[mask] > warm[mask]).sum()),
            warm_eq=int((vp[mask] == warm[mask]).sum()),
            zero_min=int((a[mask] == 0).sum()),
            zero_max=int((b[mask] == 0).sum()),
            nonpositive=int(failures[mask].sum()),
            nonpositive_cold=int((a[mask] >= cold[mask]).sum()),
            nonpositive_warm=int((b[mask] >= warm[mask]).sum()),
        )

    month_stats = [one(months == m) for m in range(1, 13)]
    result = one(np.ones(len(dates), dtype=bool))
    departure = np.array([s["all"]["mean"][:5] for s in month_stats]) - station()
    result["station_mean_mae"] = np.abs(departure).mean(axis=0).tolist()
    return result, month_stats


def compare(groups):
    errors = {}
    for key in ["mean", "std", "wet_dry", "amount", "lag", "joint"]:

        def extract(record):
            return record["all"][key] if key in ("mean", "std") else record[key]

        summary = []
        for j in range(1 if key == "joint" else len(FIELDS)):
            triples = []
            for group in zip(*groups, strict=True):
                values = [extract(r) for r in group]
                if all(v is not None and v[j] is not None for v in values):
                    triples.append([v[j] for v in values])
            mae = [None, None]
            if triples:
                x = np.array(triples)
                mae = np.abs(x[:, 1:] - x[:, 0:1]).mean(axis=0).tolist()
            summary.append(dict(months=len(triples), a4a=mae[0], a4c=mae[1]))
        errors[key] = summary
    return errors


def score(root):
    seal = json.loads((HERE / "seal.json").read_bytes())
    meta, donors = companion()
    bounds = {}
    for m in range(1, 13):
        wet = [r["rain_mm"] for r in donors if r["date"].month == m and r["wet"]]
        bounds[m] = (min(wet), max(wet))
    held, receipt = axis("temporal_validation")
    reference, months = summarize(
        list(held), np.array(list(held.values())), bounds, "prism"
    )
    expected = json.loads((HERE / "fixtures.json").read_bytes())[
        "validation_outside_by_month"
    ]
    check(
        {
            str(j + 1): cat
            for j, s in enumerate(months)
            for cat in ["below", "above"]
            if s[cat]["n"]
        }
        == expected
        and reference["below"]["n"] == 1
        and reference["above"]["n"] == 3,
        "validation extremes",
    )
    results = {}
    records = {"prism": months}
    for i, case in enumerate(CASES):
        folder = root / case
        control, _ = read(folder, i)
        path = folder / "joint.study.parquet"
        check(sha(path.read_bytes()) == seal[case]["parquet_sha256"], "unsealed")
        study = pq.read_table(path).to_pylist()
        output = {}
        sets = [months]
        for kind, rows in [("a4a", control), ("a4c", study)]:
            output[kind], stats = summarize(*convert(rows, kind == "a4a"), bounds, kind)
            records[case + "-" + kind] = stats
            sets.append(stats)
            for cat in ("above", "below"):
                check(
                    output[kind][cat]["n"] == seal[case]["depth_counts"][cat],
                    "depth mismatch",
                )
        output["mae"] = compare(sets)
        results[case] = output
    detail = b"".join(
        (
            json.dumps(
                dict(group=k, month=i + 1, **s), allow_nan=False, separators=(",", ":")
            )
            + "\n"
        ).encode()
        for k, series in records.items()
        for i, s in enumerate(series)
    )
    (root / "monthly.jsonl").write_bytes(detail)
    report = dict(
        fields=FIELDS,
        fit_sha256=meta["logical_sha256"],
        validation=receipt,
        prism=reference,
        cases=results,
        monthly_sha256=sha(detail),
        seal_sha256=sha((HERE / "seal.json").read_bytes()),
    )
    (root / "quality.json").write_text(
        json.dumps(report, indent=2, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    score(BASE / sys.argv[1])
