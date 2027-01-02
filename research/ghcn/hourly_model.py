"""Direct hourly estimation at Spokane from masked GHCNh reports and ERA5."""

import argparse
import json
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd
from sklearn.ensemble import ExtraTreesClassifier, ExtraTreesRegressor

from .era5 import hourly
from .hourly_fixture import AXIS, CORE, TARGET
from .hourly_source import ROOT
from .prism import CELL
from .prism import predictors as prism_predictors


def training_data(db, era):
    with duckdb.connect(str(db), read_only=True) as c:
        data = c.execute("select * from inputs order by utc,station").fetchdf()
    target = data.loc[data.station == TARGET].set_index("utc")
    if not pd.DatetimeIndex(target.index).equals(AXIS):
        raise ValueError("target calendar")
    time = era.index
    if not (time + pd.Timedelta(hours=8)).equals(AXIS):
        raise ValueError("ERA5 clock")
    features = [
        np.sin(2 * np.pi * time.hour / 24),
        np.cos(2 * np.pi * time.hour / 24),
        np.sin(2 * np.pi * time.day_of_year / 365.25),
        np.cos(2 * np.pi * time.day_of_year / 365.25),
    ]
    for col in [
        "temperature_2m",
        "precipitation",
        "dew_point_2m",
        "wind_speed_10m",
        "shortwave_radiation",
    ]:
        features.append(era[col].to_numpy())
    for col in CORE:
        donors = data[data.station != TARGET].pivot(
            index="utc", columns="station", values=col
        )
        # Eligibility and summaries use donor reports alone.
        donors = donors.loc[:, donors.notna().mean() >= 0.8].reindex(AXIS)
        if donors.shape[1] < 2:
            raise ValueError("insufficient donor coverage")
        fallback = era[
            "temperature_2m" if col == "temperature" else "precipitation"
        ].to_numpy()
        features.append(donors.count(axis=1).to_numpy())
        for v in [donors.mean(axis=1), donors.median(axis=1), donors.max(axis=1)]:
            features.append(np.where(v.isna(), fallback, v.to_numpy()))
        if col == "precipitation":
            features.append(
                ((donors > 0).sum(axis=1) / donors.count(axis=1)).fillna(0).to_numpy()
            )
    return target, np.column_stack(features)


def impute(y, features, grid, key):
    y = np.asarray(y, dtype=float)
    ok = np.isfinite(y)
    if not len(y) or not ok[0] or not ok[-1]:
        raise ValueError("outside observed bounds")
    if not np.isfinite(features).all():
        raise ValueError("nonfinite predictors")
    result = y.copy()
    if ok.all():
        return result
    params = {
        "n_estimators": 100,
        "max_features": 0.85,
        "min_samples_leaf": 4,
        "random_state": 42,
        "n_jobs": 3,
    }
    if key == "precipitation":
        positive = ok & (y > 0)
        if min(positive.sum(), (ok & ~positive).sum()) < 30:
            raise ValueError("insufficient rain observations")
        model = ExtraTreesClassifier(**params).fit(features[ok], y[ok] > 0)
        prob = model.predict_proba(features[~ok])[:, 1]
        amount = ExtraTreesRegressor(**params).fit(features[positive], y[positive])
        result[~ok] = np.where(prob >= 0.5, amount.predict(features[~ok]), 0.0)
    elif key == "temperature":
        model = ExtraTreesRegressor(**params).fit(features[ok], y[ok] - grid[ok])
        result[~ok] = grid[~ok] + model.predict(features[~ok])
    else:
        raise ValueError(key)
    if not np.isfinite(result).all() or not np.array_equal(result[ok], y[ok]):
        raise ValueError("observation mismatch")
    return result


def build(root, out, prism=False):
    era = pd.concat(
        [
            hourly(root.parent / "era5", TARGET, 47.4175, -117.5264, y, -8)
            for y in range(2019, 2022)
        ]
    )
    target, predictors = training_data(root / "hourly-features.duckdb", era)
    metadata = {}
    if prism:
        daily, metadata["prism"] = prism_predictors(root.parent / "prism" / CELL)
        predictors = np.column_stack([predictors, daily])
    result = era.copy()
    for col, k in zip(CORE, ["temperature_2m", "precipitation"]):
        result[k] = impute(target[col], predictors, era[k].to_numpy(), col)
        result[col + "_observed"] = target[col].notna().to_numpy()
        result[col + "_era5"] = era[k].to_numpy()
    result["dew_point_2m"] = np.minimum(result.temperature_2m, result.dew_point_2m)
    result["utc_start"] = AXIS
    result["station"] = TARGET

    def block(x):
        return np.asarray(x).reshape(-1, 24)

    def avg(x):
        return block(x).mean(1)

    angle = np.radians(era.wind_direction_10m)
    direction = (
        np.degrees(
            np.arctan2(
                avg(era.wind_speed_10m * np.sin(angle)),
                avg(era.wind_speed_10m * np.cos(angle)),
            )
        )
        % 360
    )
    weather = pd.DataFrame(
        {
            "date": era.index[::24].date,
            "precip_mm": block(result.precipitation).sum(1),
            "tmin_c": block(result.temperature_2m).min(1),
            "tmax_c": block(result.temperature_2m).max(1),
            "tdew_c": avg(result.dew_point_2m),
            "wind_velocity_m_s": avg(era.wind_speed_10m),
            "wind_direction_deg": direction,
            "solar_langley_day": avg(era.shortwave_radiation) * 86400 / 41840,
            "source_observed": False,
        }
    )
    out.mkdir(parents=True, exist_ok=False)
    result.rename_axis("local_standard_start").reset_index().to_parquet(
        out / "hourly.parquet", index=False
    )
    weather.to_parquet(out / "site.prn.parquet", index=False)
    # Daily comparators see a missing aggregate whenever a contributing hour is absent.
    t = block(target.temperature)
    pd.DataFrame(
        {
            "YYYYMMDD": era.index[::24].strftime("%Y%m%d"),
            "PRECIP": block(target.precipitation).sum(1),
            "MIN_TEMP": t.min(1),
            "MAX_TEMP": t.max(1),
            "SO_RAD": weather.solar_langley_day,
        }
    ).to_csv(out / "masked.csv", index=False)
    (out / "site.json").write_text(
        json.dumps(
            {
                "station": TARGET,
                "lat": 47.4175,
                "lon": -117.5264,
                "elevation": 691.0,
                "utc_offset": -8,
                "first": 2019,
                "last": 2021,
                **metadata,
            },
            indent=2,
        )
        + "\n"
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument(
        "--prism",
        action="store_true",
        help="add daily PRISM predictors for development only",
    )
    build(**vars(p.parse_args()))
