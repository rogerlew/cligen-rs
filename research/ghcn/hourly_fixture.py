"""Build the first UTC hourly development fixture with separate masked data and truth."""

import argparse
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd

from .hourly_db import FIELDS, FLAGS, PILOTS
from .hourly_source import ROOT
from .hours import interior, normalize

# Local-standard midnight in Spokane = 08 UTC.
AXIS = pd.date_range("2019-01-01 08:00", "2022-01-01 08:00", freq="h", inclusive="left")
TARGET = PILOTS[0]
CORE = ("temperature", "precipitation")


def gaps(v):
    mask = v.isna().to_numpy()
    return np.flatnonzero(np.diff(np.r_[False, mask, False])).reshape(-1, 2)


def hide(x):
    """Mask whole local days plus shorter sensor outages, without using values to choose dates."""
    rng = np.random.default_rng(20261226)
    joint = x[list(CORE)].notna().all(axis=1).to_numpy()
    held = np.zeros(len(x), dtype=bool)
    labels = np.zeros(len(x), dtype=int)
    for duration, repeat in [(720, 1), (168, 5), (24, 20), (6, 30), (1, 60)]:
        step = 24 if duration >= 24 else 1
        starts = np.arange(step, len(x) - duration, step)
        for i in rng.permutation(starts):
            if (
                joint[i : i + duration].all()
                and not held[i - 1 : i + duration + 1].any()
            ):
                labels[i : i + duration] = duration
                held[i : i + duration] = True
                repeat -= 1
                if not repeat:
                    break
    if not held.any():
        raise ValueError("no eligible hours")
    return labels


def build(root):
    names = ["hourly-features", "hourly-dev-truth"]
    paths = [root / (name + ".duckdb") for name in names]
    if any(p.exists() for p in paths):
        raise FileExistsError("move previous fixture first")
    quality, events, frames = [], [], []
    with duckdb.connect(str(root / "pilot.duckdb"), read_only=True) as db:
        if db.execute("select count(*) from files").fetchone()[0] != 45:
            raise ValueError("incomplete pilot")
        for sid in PILOTS:
            series = pd.DataFrame(index=AXIS)
            for key in FIELDS:
                cols = ",".join(key + suffix for suffix in FLAGS)
                data = db.execute(
                    f"""select ts,{cols} from observations where station=?
                    and ts between ? and ? order by ts""",
                    [
                        sid,
                        AXIS[0] - pd.Timedelta(hours=2),
                        AXIS[-1] + pd.Timedelta(hours=2),
                    ],
                ).fetchdf()
                observed = normalize(data, key)
                # Inspect both sides before clipping to the requested pilot window.
                bounded = interior(observed)
                v = bounded.loc[AXIS[0] : AXIS[-1]]
                for a, b in gaps(v):
                    events.append(
                        {
                            "station": sid,
                            "element": key,
                            "first_hour": v.index[a],
                            "last_hour": v.index[b - 1],
                            "hours": int(b - a),
                        }
                    )
                quality.append(
                    {
                        "station": sid,
                        "element": key,
                        "first_hour": None if v.empty else v.index[0],
                        "last_hour": None if v.empty else v.index[-1],
                        "valid": int(v.count()),
                        "span": len(v),
                        "missing": int(v.isna().sum()),
                    }
                )
                series[key] = v
            series["station"] = sid
            if sid == TARGET:
                for key in CORE:
                    if (
                        series[key].first_valid_index() != AXIS[0]
                        or series[key].last_valid_index() != AXIS[-1]
                    ):
                        raise ValueError("target does not cover full requested pilot")
                labels = hide(series)
                truth = series.loc[labels > 0, list(CORE)].copy()
                truth["duration"] = labels[labels > 0]
                truth = truth.rename_axis("utc").reset_index()
                # Remove every target field during an outage, including related sensors.
                series.loc[labels > 0, list(FIELDS)] = np.nan
            frames.append(series.rename_axis("utc").reset_index())
    features = pd.concat(frames, ignore_index=True)  # noqa: F841 - DuckDB replacement scan
    stats = pd.DataFrame(quality)
    outages = pd.DataFrame(events)  # noqa: F841 - DuckDB replacement scan
    with duckdb.connect(str(paths[0])) as db:
        db.execute("create table inputs as select * from features")
        db.execute("create table quality as select * from stats")
        db.execute("create table gaps as select * from outages")
    with duckdb.connect(str(paths[1])) as db:
        db.execute("create table truth_hours as select * from truth")
    print(stats[stats.station == TARGET])
    print(truth.duration.value_counts())


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    build(p.parse_args().root)
