"""Additional descriptive endpoints, independent readback and hourly support."""

import csv
from concurrent.futures import ProcessPoolExecutor

import numpy as np
import pandas as pd
import pyarrow.parquet as pq
from common import HERE, KEYS, STAGE, X, digest, read, save, station
from hourly import STRICT, temperature

WEATHER = ["tmin_c", "tmax_c", "tdew_c", "solar_langley_day"]
FIELDS = ["Tmin_C", "Tmax_C", "TD_C", "solar_MJ_m2_day"]
PROTECTED = [
    "year",
    "month",
    "day_of_month",
    "sim_day_index",
    "precip_mm",
    "duration_h",
    "time_to_peak_fraction",
    "peak_intensity_ratio",
    "wind_velocity_m_s",
    "wind_direction_deg",
]
OBS = ["Tmin_C", "Tmax_C", "TD_C", "RHmin_pct", "RHmax_pct", "VPDmin_Pa", "VPDmax_Pa"]


def sat(t):
    return 611 * np.exp(17.3 * t / (237.3 + t))


def kmws(name):
    root = X / "hourly-review"
    src = root / ("run1" if name == "first" else "run2") / "kmws.csv"
    pins = read(HERE / "hourly.json")
    assert digest(src) == pins["paired_sha256"]
    frame = pd.read_csv(src, parse_dates=["utc_bin"]).set_index("utc_bin")
    assert frame.index.is_unique and frame.index.is_monotonic_increasing
    vapor = sat(frame.dew_c)
    saturation = sat(frame.tmp_c)
    frame["rh"] = 100 * vapor / saturation
    frame["vpd"] = saturation - vapor
    days = frame.resample("D")
    complete = days.size() == 24
    assert complete.sum() == pins["masks"]["pair"]["days"]
    daily = days.agg(
        {
            "tmp_c": ["min", "max"],
            "dew_c": "mean",
            "rh": ["min", "max"],
            "vpd": ["min", "max"],
        }
    )[complete]
    daily.columns = OBS
    monthly = daily.groupby(daily.index.month)
    manual = {k: [0, 0] for k in ["rain", "snow", "mixed"]}
    for year, rec in pins["files"].items():
        path = root / "raw" / (year + ".csv")
        assert digest(path) == rec["sha256"]
        with path.open() as f:
            for r in csv.DictReader(f):
                if not r.get("MW1"):
                    continue
                code, q = r["MW1"].split(",")
                t, a = temperature(r["TMP"], "TMP")
                d, b = temperature(r["DEW"], "DEW")
                if None in (t, d) or d > t or not {q, a, b} <= STRICT:
                    continue
                for kind, codes in {
                    "rain": (60, 61, 62, 63, 64, 65, 80, 81, 82),
                    "snow": (70, 71, 72, 73, 74, 75, 85, 86),
                    "mixed": (68, 69, 83, 84),
                }.items():
                    if int(code) in codes:
                        manual[kind][0] += 1
                        manual[kind][1] += int(abs(t) <= 20)
    summary = {
        "complete_days": monthly.size().tolist(),
        "manual_total_near": manual,
        "fields": OBS,
        "means": monthly.mean().values.tolist(),
    }
    save(X / name / "kmws.json", summary)
    return summary


def occurrence(frame):
    a = frame.precip_mm.values
    wet = a > 0
    lo, hi = frame.tmin_c.values, frame.tmax_c.values
    m = frame.month.values
    out = {}
    for j, key in enumerate(("DJF", "MAM", "JJA", "SON")):
        use = (m % 12) // 3 == j
        near = use & wet & (abs((lo + hi) / 2) <= 2)
        row = {
            "days": int(use.sum()),
            "wet": int((use & wet).sum()),
            "near": int(near.sum()),
            "near_mm": float(a[near].sum()),
            "cold": int((use & wet & (lo <= 0)).sum()),
            "warm": int((use & wet & (lo >= 10)).sum()),
        }
        for kind, ix in [("wet", use & wet), ("dry", use & ~wet), ("near", near)]:
            row[kind + "_td_c"] = (
                float(frame.tdew_c.values[ix].mean()) if ix.any() else None
            )
        out[key] = row
    return out


def targets(i):
    doc = read(STAGE / KEYS[i].replace(".par", ".station.json"))["parameters"]
    t = doc["temperature"]
    y = np.column_stack(
        [
            t["minimum_mean"],
            t["maximum_mean"],
            t["dew_point_mean"],
            doc["solar_radiation"]["mean_daily"],
        ]
    ).astype(float)
    y[:, :3] = (y[:, :3] - 32) / 1.8
    y[:, 3] *= 0.04184
    np.testing.assert_allclose(y, station(i)[:, [0, 1, 4, 3]], rtol=0, atol=1e-12)
    return y


def normals(frame, i):
    x = frame.groupby("month")[WEATHER].mean().to_numpy()
    x[:, 3] *= 0.04184
    error = x - targets(i)
    return {
        "monthly": x.tolist(),
        "departure": error.tolist(),
        "mae": abs(error).mean(0).tolist(),
    }


def diagnose(frame, i):
    lo, hi, td = frame[WEATHER[:3]].to_numpy().T
    c, w, v = sat(lo), sat(hi), sat(td)
    if frame.vpdmin_pa.isna().all():
        a, b = np.maximum(c - v, 0.0), np.maximum(w - v, 0.0)
    else:
        a, b = frame.vpdmin_pa.values, frame.vpdmax_pa.values
    low, high = 100 * (1 - b / w), 100 * (1 - a / c)
    if "vp_cold_pa" in frame:
        h = (hi - lo) / 2
        d = lo + h - td
        for k, p in [
            ("vp_cold_pa", lo - d * d / (d + h)),
            ("vp_warm_pa", hi - d * (2 * h + d) / (d + h)),
        ]:
            np.testing.assert_allclose(frame[k], sat(p), rtol=0, atol=1e-9)
        np.testing.assert_allclose(
            [low, high], [frame.rhmin_pct, frame.rhmax_pct], atol=1e-9, rtol=0
        )
    out = normals(frame, i)
    out.update(
        seasons=occurrence(frame),
        above_tmin=int((v > c).sum()),
        above_tmax=int((v > w).sum()),
        nonpositive=int(((a >= c) | (b >= w)).sum()),
        invalid_rh=int(((low <= 0) | (high > 100) | (low > high)).sum()),
        zero_min=int((a == 0).sum()),
        zero_max=int((b == 0).sum()),
        vp_scalar_mean_pa=float(v.mean()),
        min_endpoint_pa=float(min((c - a).min(), (w - b).min())),
        typed_traces=int(((frame.precip_mm > 0) & (frame.precip_mm < 0.05)).sum()),
    )
    if i == 1:
        out["hourly_comparable"] = (
            pd.DataFrame(np.column_stack([lo, hi, td, low, high, a, b]))
            .groupby(frame.month.values)
            .mean()
            .to_numpy()
            .tolist()
        )
    return out


def analyze(job):
    root, idx = job
    i = (idx - 100) // 12
    parent = read(root / "parents/manifest.json")[idx - 100]
    if "parent_failure" in parent:
        return {"index": idx, "failure": parent["parent_failure"]}
    path = (
        root
        / "parents"
        / str(idx)
        / ("weather.cli.parquet" if i < 3 else "tahoe.cli.parquet")
    )
    assert digest(path) == parent["parquet"]
    df = pq.read_table(path).to_pandas()
    assert np.array_equal(df.sim_day_index, np.arange(1, len(df) + 1))
    comparison = {"index": idx, "control": diagnose(df, i)}
    for arm in (
        ["station", "refit", "center", "balance"]
        if i < 3
        else ["refit", "center", "dew"]
    ):
        entry = next(r for r in read(root / arm / "manifest.json") if r["index"] == idx)
        seal = entry["seal"]
        data = root / arm / str(idx) / "joint.study.parquet"
        assert digest(data) == seal["parquet_sha256"]
        cand = pq.read_table(data).to_pandas()
        assert (cand.run_id == seal["run_id"]).all()
        for k in PROTECTED:
            assert df[k].values.tobytes() == cand[k].values.tobytes()
        if arm == "dew":
            for k in ["tmin_c", "tmax_c", "solar_langley_day"]:
                assert df[k].values.tobytes() == cand[k].values.tobytes()
        summary = diagnose(cand, i)
        if i < 3:
            result = read(root / arm / "scores.json")[idx - 100]
            assert summary["nonpositive"] == result["a4c"]["nonpositive"]
            for label, stats in [("a4a", comparison["control"]), ("a4c", summary)]:
                np.testing.assert_allclose(
                    stats["mae"],
                    np.array(result[label]["station_mean_mae"])[[0, 1, 4, 3]],
                    atol=1e-10,
                    rtol=0,
                )
        if arm in ("station", "refit"):
            rng = np.random.PCG64(20261224 + idx)
            rng.advance(len(df))
            assert rng.state == seal["stream_end"]
        else:
            assert not summary["invalid_rh"] and not summary["nonpositive"]
        comparison[arm] = summary
    if i == 1:
        obs = np.array(read(root / "kmws.json")["means"])
        for key, v in comparison.items():
            if key != "index":
                v["kmws_mae"] = (
                    abs(np.array(v["hourly_comparable"]) - obs).mean(0).tolist()
                )
    return comparison


def additional():
    for name in ("first", "second"):
        kmws(name)
        with ProcessPoolExecutor(8) as pool:
            save(
                X / name / "additional.json",
                list(pool.map(analyze, [(X / name, i) for i in range(100, 138)])),
            )
    for path in ("kmws.json", "additional.json"):
        assert digest(X / "first" / path) == digest(X / "second" / path)


if __name__ == "__main__":
    additional()
