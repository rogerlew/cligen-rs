"""Evaluate withheld station-hours and whole missing days on their original support."""

import argparse
import json
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd

from .hourly_fixture import AXIS, CORE, TARGET
from .hourly_source import ROOT
from .score import metrics


def score(root, out):
    with duckdb.connect(str(root / "hourly-dev-truth.duckdb"), read_only=True) as db:
        truth = (
            db.execute("select * from truth_hours order by utc")
            .fetchdf()
            .set_index("utc")
        )
    result = pd.read_parquet(out / "hourly.parquet").set_index("utc_start")
    if not result.index.equals(AXIS) or not result.station.eq(TARGET).all():
        raise ValueError("incorrect output axis")
    hourly = {}
    timed = {}
    for key, col in zip(CORE, ["temperature_2m", "precipitation"]):
        sub = result.loc[truth.index]
        if sub[key + "_observed"].any():
            raise ValueError("target value was not hidden")

        def compare(selected, key=key, sub=sub, col=col):
            return {
                tag: metrics(
                    truth[key].to_numpy()[selected],
                    sub[v].to_numpy()[selected],
                    key == "precipitation",
                )
                for tag, v in [("model", col), ("era5", key + "_era5")]
            }

        hourly[key] = compare(slice(None))
        timed[key] = {
            str(n): compare((truth.duration == n).to_numpy())
            for n in sorted(truth.duration.unique())
        }
    truth.index = truth.index - pd.Timedelta(hours=8)
    groups = truth.resample("D")
    complete = groups.size().eq(24)
    actual = groups.agg({"temperature": ["min", "max"], "precipitation": ["sum"]}).loc[
        complete
    ]
    actual.columns = ["MIN_TEMP", "MAX_TEMP", "PRECIP"]
    baselines = {}
    for name in ["weppcliff", "phigi_daily"]:
        comp = pd.read_csv(out / (name + ".csv"), dtype={"YYYYMMDD": str})
        comp.index = pd.to_datetime(comp.YYYYMMDD, format="%Y%m%d")
        baselines[name] = comp.loc[actual.index]
    v2 = pd.read_parquet(out / "spokane.cli.parquet")
    if v2.shape != (1096, 23) or v2.source_observed.any():
        raise ValueError("unexpected v2 readback")
    v2.index = pd.to_datetime(
        {"year": v2.year, "month": v2.month, "day": v2.day_of_month}
    )
    if not v2.index.equals((AXIS - pd.Timedelta(hours=8))[::24]):
        raise ValueError("incorrect v2 calendar")
    forecasts = v2.rename(
        columns={"tmin_c": "MIN_TEMP", "tmax_c": "MAX_TEMP", "precip_mm": "PRECIP"}
    )
    for k, v in [("MIN_TEMP", np.min), ("MAX_TEMP", np.max), ("PRECIP", np.sum)]:
        a = (
            result["precipitation" if k == "PRECIP" else "temperature_2m"]
            .to_numpy()
            .reshape(-1, 24)
        )
        if not np.allclose(forecasts[k], v(a, axis=1), rtol=0, atol=1e-10):
            raise ValueError("hourly and daily series disagree")
    baselines["model"] = forecasts.loc[actual.index]
    daily = {
        key: {
            tag: metrics(actual[key].to_numpy(), frame[key].to_numpy(), key == "PRECIP")
            for tag, frame in baselines.items()
        }
        for key in actual
    }
    scores = {"hourly": hourly, "daily": daily, "hourly_by_gap_length": timed}
    (out / "scores.json").write_text(
        json.dumps(scores, indent=2, allow_nan=False) + "\n"
    )
    print(json.dumps({"hourly": hourly, "daily": daily}, indent=2))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    p.add_argument("--out", type=Path, required=True)
    score(**vars(p.parse_args()))
