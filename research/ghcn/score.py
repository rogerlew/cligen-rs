"""Spokane development pilot only. Score after all predictions are written."""

import argparse
import json
from io import BytesIO
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd

from .archive import DAYS, FIELDS, RAW
from .era5 import fetch, hourly
from .fixture import PILOT


def metrics(y, pred, rain=False):
    if not len(y) or not np.isfinite(pred).all() or not np.isfinite(y).all():
        raise ValueError("missing score inputs")
    error = pred - y
    r = {
        "n": len(y),
        "rmse": float(np.sqrt(np.mean(error**2))),
        "mae": float(np.mean(abs(error))),
        "bias": float(np.mean(error)),
    }
    if rain:
        r.update(
            observed_mm=float(y.sum()),
            estimated_mm=float(pred.sum()),
            wet_hits=int(((y > 0) & (pred > 0)).sum()),
            false_wet=int(((y == 0) & (pred > 0)).sum()),
            false_dry=int(((y > 0) & (pred == 0)).sum()),
        )
    return r


def crn(root, first, last):
    data = []
    for year in range(first, last + 2):
        name = f"CRNH0203-{year}-WA_Spokane_17_SSW.txt"
        url = (
            f"https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/{year}/{name}"
        )
        df = pd.read_csv(
            BytesIO(fetch(url, root / "uscrn" / name)),
            sep=r"\s+",
            header=None,
            usecols=[0, 3, 4, 8, 12],
            dtype={3: str, 4: str},
        )
        if not (df[0] == 4136).all():
            raise ValueError("unexpected site")
        df.index = pd.to_datetime(df[3] + df[4], format="%Y%m%d%H%M")
        data.append(df[[8, 12]])
    return pd.concat(data, verify_integrity=True).replace([-9999, -9999.0], np.nan)


def score(root, out):
    info = json.loads((out / "site.json").read_text())
    if info["station"] != PILOT or info["utc_offset"] != -8:
        raise ValueError("this hourly comparator is specific to Spokane")
    low, high = info["first"], info["last"]
    days = pd.date_range(f"{low}-01-01", f"{high}-12-31", freq="D")
    frame = pd.read_parquet(out / "site.prn.parquet")
    series = pd.read_parquet(out / "hourly.parquet")
    clock = pd.DatetimeIndex(series.local_standard_start)
    if not clock.equals(pd.date_range(days[0], periods=24 * len(days), freq="h")):
        raise ValueError("hour axis mismatch")
    if not pd.DatetimeIndex(frame.date).equals(days):
        raise ValueError("daily axis mismatch")
    grid = pd.concat(
        [
            hourly(root / "era5", PILOT, info["lat"], info["lon"], year, -8)
            for year in range(low, high + 1)
        ]
    )
    comparators = {}
    for tag in ["weppcliff", "phigi_daily"]:
        comp = pd.read_csv(out / f"{tag}.csv", dtype={"YYYYMMDD": str})
        if not np.array_equal(comp.YYYYMMDD, days.strftime("%Y%m%d")):
            raise ValueError("baseline daily axis mismatch")
        comparators[tag] = comp
    with duckdb.connect(str(root / "dev-truth.duckdb"), read_only=True) as db:
        truth = db.execute(
            "select * from truth where station=? order by day_index", [PILOT]
        ).fetchdf()
    observed = crn(root, low, high)
    scores = {"daily": {}, "hourly": {}}
    for field, col, name in zip(
        FIELDS, ["precip_mm", "tmin_c", "tmax_c"], ["PRECIP", "MIN_TEMP", "MAX_TEMP"]
    ):
        sub = truth[truth.element == field]
        ix = days.get_indexer(DAYS[sub.day_index])
        y = sub.actual.to_numpy()[ix >= 0]
        ix = ix[ix >= 0]
        if frame[field + "_observed"].to_numpy()[ix].any():
            raise ValueError("truth visible during fit")
        estimates = {
            "model": frame[col],
            "era5": frame[field + "_era5"],
            "regional": frame[field + "_regional"],
        }
        estimates.update({tag: a[name] for tag, a in comparators.items()})
        scores["daily"][field] = {
            tag: metrics(y, v.to_numpy()[ix], field == "PRCP")
            for tag, v in estimates.items()
        }
    for var, ts, col, keys in [
        ("temperature_2m", clock, 8, ["TMIN", "TMAX"]),
        ("precipitation", clock + pd.Timedelta(hours=1), 12, ["PRCP"]),
    ]:
        # CRN T_CALC covers five minutes ending at t. P_CALC covers (t,t+1h].
        y = observed[col].reindex(ts).to_numpy()
        target_dates = DAYS[truth[truth.element.isin(keys)].day_index]
        eligible = clock.normalize().isin(target_dates)
        ok = eligible & np.isfinite(y)
        scores["hourly"][var] = dict(
            eligible=int(eligible.sum()),
            **{
                tag: metrics(y[ok], src[var].to_numpy()[ok], col == 12)
                for tag, src in [("era5", grid), ("model", series)]
            },
        )
    (out / "scores.json").write_text(
        json.dumps(scores, indent=2, allow_nan=False) + "\n"
    )
    print(json.dumps(scores, indent=2))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=RAW)
    p.add_argument("--out", type=Path, required=True)
    score(**vars(p.parse_args()))
