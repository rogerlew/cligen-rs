"""Descriptive calendar breakdown. Keep all decisions in monthly.py."""

import io
import json
from pathlib import Path

import numpy as np
import pandas as pd
from monthly import (
    B3,
    HERE,
    KEY,
    LENGTHS,
    SUPPORT,
    candidate,
    inputs,
    load,
    matched,
    split,
    verified,
)


def grids():
    digest = json.loads((B3 / "fit_receipt.json").read_bytes())["digests"][
        "matched.parquet"
    ]
    folder = Path.home() / ".local/share/cligen-rs/B3-1/fit"
    assert folder.resolve() == folder
    buf = verified(folder, "matched.parquet", digest)
    keys = ["threshold", *KEY, "field"]
    return (
        pd.read_parquet(
            io.BytesIO(buf),
            columns=keys + ["prism", "gridmet", "daymet", "point"],
            filters=[
                ("group", "==", "P"),
                ("field", "in", ["yield_mm", "wet", "p_mean"]),
            ],
        )
        .set_index(keys, verify_integrity=True)
        .sort_index()
        .unstack("field")
    )


def summarize(rows, obs):
    lengths = LENGTHS.mean(axis=0)[obs.index.get_level_values("month") - 1]

    def values(x):
        assert x.index.equals(obs.index)
        np.testing.assert_allclose(x.p_mean * x.wet, x.yield_mm, rtol=1e-12)
        return pd.DataFrame(
            {
                "depth_mm": lengths * x.yield_mm,
                "wet_days": lengths * x.wet,
                "mean_mm": x.p_mean,
            }
        )

    point = values(obs)
    result = []
    for m in range(13):
        mask = (
            (obs.index.get_level_values("month") == m)
            if m
            else np.ones(len(obs), dtype=bool)
        )
        sub = point[mask]
        limit = sub.index.unique("block").size
        sites = sub.index.unique("par").size
        assert limit >= 10 and sites >= 10

        def average(frame, mask=mask):
            return frame[mask].groupby(level="block").mean().mean().to_dict()

        entry = {
            "sites": sites,
            "blocks": limit,
            "months": len(sub),
            "gauge": average(point),
            "models": {},
        }
        for name, x in rows.items():
            v = values(x)
            entry["models"][name] = {
                "estimate": average(v),
                "bias": average(v - point),
                "mae": average(abs(v - point)),
            }
        result.append(entry)
    assert sum(row["months"] for row in result[1:]) == len(point)
    return result


def run():
    trans, fit, source = inputs(), load(), grids()
    saved = json.loads((HERE / "monthly.json").read_bytes())
    data = {}
    for tag in SUPPORT:
        original, d, obs = matched(fit, tag)
        ss = source.loc[tag]
        assert ss.point.equals(obs[ss.point.columns])
        base = candidate(original, trans.loc[(tag, "ww")])
        trial, _ = split(base, d)
        rows = summarize(
            {
                "prism": ss.prism,
                "gridmet": ss.gridmet,
                "daymet": ss.daymet,
                "B3.5": base,
                "B3.6": trial,
            },
            obs,
        )
        for name in ("B3.5", "B3.6"):
            for field, stats in saved[tag]["monthly"]["implied"][name].items():
                for key, val in stats.items():
                    x = (
                        rows[0]["gauge"]
                        if key == "gauge"
                        else rows[0]["models"][name][key]
                    )
                    np.testing.assert_allclose(x[field], val, atol=1e-12, rtol=0)
        for row in rows:

            def depth(name, row=row):
                return row["models"][name]["estimate"]["depth_mm"]

            np.testing.assert_allclose(
                depth("B3.6"),
                (3 * depth("prism") + depth("gridmet")) / 4,
                atol=1e-12,
                rtol=0,
            )
            assert (
                row["models"]["B3.5"]["estimate"]["wet_days"]
                == row["models"]["B3.6"]["estimate"]["wet_days"]
            )
        data[tag] = rows
    return data


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
