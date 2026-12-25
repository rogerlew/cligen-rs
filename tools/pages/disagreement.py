"""Translate frozen B3.1 discrepancy cutoffs into private B3.8 chart offsets."""

import json

import numpy as np
import pandas as pd
from agreement import B3, FIELDS, ORDER, boundaries, verified
from notebook import DEW, LOCATIONS, NATIVE, POSITIVE, PROMOTION, UPDATED

# SPEC-US-2027-B3, one screening unit in each parameter's display units.
SCALE = {
    "p_mean": 1.5,
    "p_sd": 2,
    "p_skew": 0.75,
    "ww": 0.05,
    "wd": 0.05,
    "tmax": 1,
    "tmin": 1,
    "sdmax": 1,
    "sdmin": 1,
    "solar": 1.5,
    "solar_sd": 1,
    "dew": 1,
}
VERSIONS = {
    "baseline": PROMOTION,
    "archive": UPDATED,
    "prior": POSITIVE,
    "reviewed": LOCATIONS,
    "native": NATIVE,
    "current": DEW,
}
# The explorer removed the split-period term after 2027.b6.3 was archived.
PERIOD_FIX = "775bf9c926406d69e263a86790c3f12278894640fcbcedbd424315188f2f1cad"
KEYS = ["par", "field", "month"]


def scores(path, pin, column, reference=False):
    columns = (
        KEYS + [column] + (["record", "threshold", "final_flag"] if reference else [])
    )
    frame = pd.read_parquet(verified(path, pin), columns=columns)
    if reference:
        frame = frame[(frame.record > 0) & (frame.threshold != "mm1")]
        frame = frame[frame.final_flag.isin(list("ABCD"))]
    return frame.set_index(KEYS, verify_integrity=True)[column]


def offsets(root, stations):
    """Return per-release offsets and ranks, plus shared field-month extrema and scales."""
    receipt = json.loads((B3 / "coverage.json").read_bytes())
    reference = scores(
        root / "details.parquet",
        receipt["files"]["details.parquet"],
        "final_score",
        reference=True,
    )
    keys = pd.MultiIndex.from_product(
        [[s["key"] for s in stations], list(FIELDS), range(1, 13)], names=KEYS
    )
    samples = reference.groupby(level=["field", "month"])
    limits = boundaries()
    distributions = []
    for field in FIELDS:
        for month in range(1, 13):
            values = np.sort(samples.get_group((field, month)).to_numpy())
            n, *cuts = limits[field, month]
            ranks = (np.array([10, 30, 70, 90]) * n + 99) // 100 - 1
            assert len(values) == n and np.array_equal(values[ranks], cuts)
            distributions.append((values, cuts, SCALE[field]))

    result = {}
    for period, folder in VERSIONS.items():
        [(version, release)] = json.loads(
            (folder / "releases.json").read_bytes()
        ).items()
        recipe = release["recipe"]
        path = root / f"{version}.parquet"
        if period == "baseline":
            rain = scores(path, recipe["rain.parquet"], "final_score")
            # B3.8 changed only precipitation in the original 1991–2020 window.
            other = reference[
                ~reference.index.get_level_values("field").isin(rain.index.levels[1])
            ]
            series = pd.concat([rain, other])
        else:
            pin = PERIOD_FIX if period == "archive" else recipe["parameters"]
            series = scores(path, pin, "score")
        matrix = series.reindex(keys).to_numpy().reshape(len(stations), 144)
        cells = np.array([list(s.get(period, s["prior"])["cells"]) for s in stations])
        rows = np.full((*matrix.shape, 3), np.nan)
        for i, (values, cuts, scale) in enumerate(distributions):
            mask = np.isin(cells[:, i], list(ORDER))
            score = matrix[mask, i]
            assert np.isfinite(score).all()
            assert np.array_equal(
                np.array(list(ORDER))[np.searchsorted(cuts, score)], cells[mask, i]
            )
            rows[mask, i, 0] = (cuts[0] - score) * scale
            rows[mask, i, 1] = (cuts[-1] - score) * scale
            rows[mask, i, 2] = (
                np.searchsorted(values, score, side="right") * 100 / len(values)
            )
        result[period] = rows
    ranges = [[values[0], values[-1], scale] for values, _, scale in distributions]
    return result, ranges
