"""Fixed development diagnostics. No estimator or validation feedback."""

import json
import subprocess
import sys
from hashlib import sha256
import numpy as np

from acquire import BASE, HERE
from contract import digest, encode, solar
from fit import DAY
from preflight import check
from review import load

NAMES = [
    "rain_mm",
    "range_C",
    "solar_MJ",
    "td_C",
    "moisture_min",
    "moisture_max",
    "midpoint_C",
    "solar_ratio",
]


def corr(x, y):
    if len(x) < 2 or np.ptp(x) == 0 or np.ptp(y) == 0:
        return None
    return float(np.corrcoef(x, y)[0, 1])


def summary(rows):
    if not len(rows):
        return dict(n=0, mean=None, quantiles=None, joint=None)
    lo, mid, hi = np.quantile(rows, [0.05, 0.50, 0.95], axis=0)
    a, b = rows[:, 4:6].T
    return dict(
        n=len(rows),
        mean=rows.mean(axis=0).tolist(),
        quantiles=[lo.tolist(), mid.tolist(), hi.tolist()],
        joint=dict(
            r=corr(a, b),
            both_low=int(((a <= lo[4]) & (b <= lo[5])).sum()),
            both_high=int(((a >= hi[4]) & (b >= hi[5])).sum()),
        ),
    )


def compare_pressure(pressure, values, product):
    cold, warm, vp = pressure.T
    _, low, _, _, td, a, b = values.T

    def counts(p):
        return dict(
            cold_gt=int((p > cold).sum()),
            cold_eq=int((p == cold).sum()),
            warm_gt=int((p > warm).sum()),
            warm_eq=int((p == warm).sum()),
        )

    def difference(x, y):
        return dict(
            mean_implied=float(x.mean()),
            mean_native=float(y.mean()),
            bias=float((x - y).mean()),
            mae=float(abs(x - y).mean()),
            r=corr(x, y),
        )

    def diagnostic(p):
        result = counts(p)
        if product == "gridmet":
            derived = np.minimum(100.0, 100.0 * p / cold)
            result.update(
                rhmax_pct=difference(derived, b),
                cap=int((derived == 100).sum()),
                native_100=int((b == 100).sum()),
                cap_native_below_100=int(((derived == 100) & (b < 100)).sum()),
            )
        else:
            result.update(
                cold_pa=difference(np.maximum(0.0, cold - p), a),
                warm_pa=difference(np.maximum(0.0, warm - p), b),
            )
        return result

    result = dict(
        n=len(vp),
        below=int((td < low).sum()),
        raw=diagnostic(vp),
        floor=diagnostic(np.where(td < low, cold, vp)),
    )
    # Floor forces VP >= cold. A3 arithmetic can round equality a step
    # below 100, which is not physical variation for a correlation.
    if product == "gridmet":
        result["floor"]["rhmax_pct"]["r"] = None
    if product == "prism":
        result.update(
            cold_nonpositive=int((cold <= a).sum()),
            warm_nonpositive=int((warm <= b).sum()),
            either_nonpositive=int(((cold <= a) | (warm <= b)).sum()),
        )
    return result


def describe(receipt, days, centers):
    site = receipt["site"]
    product = receipt["product"]
    maxima, _ = solar(site)
    dates = list(days)
    month = np.array([d.month for d in days])
    values = np.array(list(days.values()))
    rain, low, high, srad, td, a, b = values.T
    wet = rain > 0
    ratio = srad / np.array([maxima[d.timetuple().tm_yday] for d in dates])
    rows = np.column_stack((rain, high - low, srad, td, a, b, (high + low) / 2, ratio))
    supports = np.array([centers[m, w] is not None for m, w in zip(month, wet)])
    # Preserve each day's own month/state for lagged residuals.
    features = rows[:, [6, 1, 7, 3, 4, 5]]
    residual = features - np.array(
        [centers[m, w] or [np.nan] * 6 for m, w in zip(month, wet)]
    )
    lag = np.array([False] + [y - x == DAY for x, y in zip(dates, dates[1:])])
    check(int(lag.sum()) == receipt["pairs"], "lag mismatch")
    text = "".join(f"{l} {h} {d}\n" for l, h, d in zip(low, high, td))
    pressure = np.array(
        [
            list(map(float, line.split()))
            for line in subprocess.check_output(
                [BASE / "kernel"], input=text, text=True
            ).splitlines()
        ]
    )
    check(
        pressure.shape == (len(dates), 3)
        and np.isfinite(pressure).all()
        and (pressure > 0).all(),
        "pressure",
    )
    monthly = []
    for m in range(1, 13):
        mask = month == m
        dry_rows, wet_rows = rows[mask & ~wet], rows[mask & wet]
        dry, rainy = summary(dry_rows), summary(wet_rows)
        current = np.flatnonzero(mask & lag)
        links = current[supports[current] & supports[current - 1]]
        monthly.append(
            dict(
                month=m,
                dry=dry,
                wet=rainy,
                ge1=int((rain[mask] >= 1).sum()),
                ge10=int((rain[mask] >= 10).sum()),
                ratio_gt1=int((ratio[mask] > 1).sum()),
                wet_minus_dry=(wet_rows.mean(axis=0) - dry_rows.mean(axis=0)).tolist()
                if len(dry_rows) and len(wet_rows)
                else None,
                amount_r=[corr(wet_rows[:, 0], x) for x in wet_rows[:, 1:].T],
                lag_n=len(current),
                lag_r=[corr(x[current], x[current - 1]) for x in rows.T],
                residual_lag_n=len(links),
                residual_lag_r=[corr(x[links], x[links - 1]) for x in residual.T],
                endpoints=compare_pressure(pressure[mask], values[mask], product)
                if mask.any()
                else None,
            )
        )
    return dict(
        receipt_sha256=digest(receipt),
        n=len(days),
        wet=int(wet.sum()),
        ge1=int((rain >= 1).sum()),
        ge10=int((rain >= 10).sum()),
        ratio_gt1=int((ratio > 1).sum()),
        supported=int(supports.sum()),
        supported_fraction=float(supports.mean()),
        endpoints=compare_pressure(pressure, values, product),
    ), monthly


def compare(phase):
    seal = json.loads((HERE / (phase + "-seal.json")).read_bytes())
    fit = load(phase, "0")
    validation = load(phase, "1")
    results = {}
    data = []
    for key, (r, days) in fit.items():
        partition = seal[key]
        check(digest(r) == partition["receipt_sha256"], "unsealed fit")
        later, held = validation[key]
        check(
            r["lineage"]["cell"] == later["lineage"]["cell"] and max(days) < min(held),
            "split",
        )
        support = partition["support"]
        centers = {(x["month"], x["wet"]): x["center"] for x in support}
        result = dict(
            logical_sha256=partition["logical_sha256"],
            unsupported=[list(c) for c, v in centers.items() if v is None],
        )
        for receipt, series in [(r, days), (later, held)]:
            role = receipt["window"]["role"]
            result[role], months = describe(receipt, series, centers)
            data.extend(encode(dict(key=key, role=role, **m)) for m in months)
        results[key] = result
    payload = b"".join(data)
    (BASE / (phase + "-monthly.jsonl")).write_bytes(payload)
    report = dict(
        columns=NAMES, monthly_sha256=sha256(payload).hexdigest(), results=results
    )
    (BASE / (phase + "-comparison.json")).write_text(
        json.dumps(report, indent=2, sort_keys=True, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    compare(sys.argv[1])
