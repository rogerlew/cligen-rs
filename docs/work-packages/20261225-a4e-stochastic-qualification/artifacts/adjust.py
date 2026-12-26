"""Study-only adjustment on sealed selections. Keep the original rows intact."""

import os
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from datetime import date

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from common import HERE, KERNEL, X, digest, read, save, sha, station
from sample import control, joint

from fixtures import moisture_tests


def pressures(*columns):
    x = np.column_stack(columns)
    if not np.all(np.isfinite(x) & (x > -237.3)):
        raise ValueError("pressure domain")
    data = "".join(" ".join(map(str, row)) + "\n" for row in x)
    out = subprocess.check_output([KERNEL], input=data, text=True)
    return np.fromstring(out, sep=" ").reshape(x.shape).T


def endpoints(lo, hi, td):
    h = (hi - lo) / 2
    d = (hi + lo) / 2 - td
    if np.any(h < 0) or np.any(d <= 0):
        raise ValueError("invalid reconstructed thermal state")
    delta = h * h / (h + d)
    cold, warm, a, b = pressures(lo, hi, td - delta, td + delta)
    p, q = cold - a, warm - b
    low, high = 100 * b / warm, 100 * a / cold
    if not np.all(
        (0 < low)
        & (low <= high)
        & (high <= 100)
        & (0 <= p)
        & (p <= q)
        & (cold > p)
        & (warm > q)
    ):
        raise ValueError("unordered or invalid pressure")
    return {
        "rhmin_pct": low,
        "rhmax_pct": high,
        "vpdmin_pa": p,
        "vpdmax_pa": q,
        "vp_cold_pa": a,
        "vp_warm_pa": b,
    }


def fraction(r, k):
    return k * r / (1 - r + k * r)


def solar_scale(r, maximum, target):
    if not np.mean(maximum * (r == 1)) < target < np.mean(maximum * (r > 0)):
        raise ValueError("infeasible solar")
    left, right = 0.0, 1.0

    def energy(k):
        return np.mean(maximum * fraction(r, k))

    while energy(right) < target:
        right *= 2
    for _ in range(64):
        k = (left + right) / 2
        if energy(k) < target:
            left = k
        else:
            right = k
    assert abs(energy(k) - target) < 1e-9
    return k


def coefficients(x, maximum, target):
    lo, hi, s, td = x.T
    mid = (lo + hi) / 2
    center = (target[0] + target[1]) / 2
    assert target[2] > 0 and center > target[4] and np.mean(hi - lo) > 0
    return [
        center - mid.mean(),
        target[2] / np.mean(hi - lo),
        solar_scale(np.minimum(1.0, s / maximum), maximum, target[3]),
        (center - target[4]) / np.logaddexp(0, mid - td).mean(),
    ]


def project(root, i, source, arm, parent):
    dates = [date(r["year"], r["month"], r["day_of_month"]) for r in source]
    maxima = read(root / "fit" / str(i) / "solar.json")

    def axes(days):
        return np.array([d.month for d in days]), np.array(
            [maxima[d.timetuple().tm_yday] for d in days]
        )

    m, sun = axes(dates)
    lo, hi, s, td = np.array(
        [
            [r["tmin_c"], r["tmax_c"], r["solar_langley_day"] * 0.04184, r["tdew_c"]]
            for r in source
        ]
    ).T
    if arm == "balance":
        month, maximum = m, sun
        x = np.column_stack([lo, hi, s, td])
    else:
        path = X / "inputs" / str(i)
        assert digest(path) == read(HERE / "admission.json")["sites"][i]["normalized"]
        days, values = zip(
            *[(date.fromisoformat(dt), row[1:5]) for dt, row in read(path) if row]
        )
        month, maximum = axes(days)
        x = np.array(values)
    target = station(i)
    params = np.array(
        [
            coefficients(x[month == j], maximum[month == j], target[j - 1])
            for j in range(1, 13)
        ]
    )
    offset, scale, k, factor = params[m - 1].T
    mid = (lo + hi) / 2
    h = scale * (hi - lo) / 2
    d = factor * np.logaddexp(0, mid - td)
    low, high = mid + offset - h, mid + offset + h
    solar = (
        sun
        * fraction(np.array([min(1.0, r["unbounded_ratio"]) for r in source]), k)
        / 0.04184
    )
    if arm == "dew":
        low, high, solar = [
            parent[k].to_numpy() for k in ("tmin_c", "tmax_c", "solar_langley_day")
        ]
    dew = (low + high) / 2 - d
    out = dict(
        tmin_c=low,
        tmax_c=high,
        tdew_c=dew,
        solar_langley_day=solar,
        **endpoints(low, high, dew),
    )
    assert np.isfinite(solar).all() and min(solar) >= 0
    return params.tolist(), out


def run(job):
    root, arm, r = job
    if "parent_failure" in r:
        return r
    idx = r["index"]
    i = r["scenario"][0]
    src = root / "refit" / str(idx)
    folder = root / arm / str(idx)
    folder.mkdir(parents=True)
    par = src / "weather.cli.parquet"
    path = src / "joint.study.parquet"
    assert (
        digest(path) == r["seal"]["parquet_sha256"]
        and digest(par) == r["seal"]["parent_sha256"]
    )
    os.link(par, folder / par.name)
    table = pq.read_table(path)
    rows = table.to_pylist()
    params, out = project(root, i, rows, arm, pq.read_table(par))
    identity = {
        "profile": f"a4e_{arm}_v1",
        "input": digest(path),
        "target": station(i).tolist(),
        "coefficients": params,
        "algorithm": digest(HERE / "adjust.py"),
        "kernel_vectors": digest(
            HERE.parents[1]
            / "20261224-a4b-stochastic-calibration/artifacts/vectors.json"
        ),
        "parent": digest(par),
        "seed": r["seal"]["seed"],
        "fit": r["seal"]["fit_sha256"],
    }
    meta = joint.encode(identity)
    run_id = sha(meta)
    for j, row in enumerate(rows):
        row.update({k: v[j] for k, v in out.items()})
        row.update(
            run_id=run_id,
            generation_profile=identity["profile"],
            humidity_method="two_state_v1",
        )
    schema = pa.schema(
        [
            *table.schema,
            pa.field("vp_cold_pa", pa.float64(), False),
            pa.field("vp_warm_pa", pa.float64(), False),
        ],
        metadata={b"a4e.study": meta},
    )
    file = folder / path.name
    pq.write_table(pa.Table.from_pylist(rows, schema=schema), file, compression="zstd")
    stored = pq.read_table(file)
    assert (
        stored.schema.equals(schema, check_metadata=True) and stored.to_pylist() == rows
    )
    assert (
        sha(b"".join(map(control.packed, stored.to_pylist())))
        == r["seal"]["protected_sha256"]
    )
    return {
        "index": idx,
        "scenario": r["scenario"],
        "seal": dict(
            run_id=run_id,
            profile=identity["profile"],
            source_run=r["seal"]["run_id"],
            parquet_sha256=digest(file),
            **{
                k: r["seal"][k]
                for k in [
                    "days",
                    "parent_sha256",
                    "process_sha256",
                    "protected_sha256",
                    "depth_counts",
                ]
            },
        ),
    }


if __name__ == "__main__":
    moisture_tests(endpoints, solar_scale)
    for arm in sys.argv[1:]:
        assert arm in ("center", "balance", "dew")
        jobs = []
        for name in ("first", "second"):
            root = X / name
            records = read(root / "refit/manifest.json")
            records = (
                records[36:]
                if arm == "dew"
                else records[:36]
                if arm == "balance"
                else records
            )
            jobs.extend((root, arm, r) for r in records)
        with ProcessPoolExecutor(12) as pool:
            result = list(pool.map(run, jobs))
        assert result[: len(records)] == result[len(records) :]
        for name in ("first", "second"):
            save(X / name / arm / "manifest.json", result[: len(records)])
