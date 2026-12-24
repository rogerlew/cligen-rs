"""B3.5. Change one transition on the frozen B3.4 fit support."""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

HERE = Path(__file__).resolve().parent
B34 = HERE.parents[1] / "20261224-us-2027-b34/artifacts"
sys.path.insert(0, str(B34))
B33 = HERE.parents[1] / "20261224-us-2027-b33/artifacts"
sys.path.insert(0, str(B33))
from constraint import (
    LENGTHS,
    P,
    check,
    cyclic_occupancy,
    implied,
    load,
    matched,
    rounded,
    score,
)
from persistence import SOURCES, SUPPORT, decompose, inputs

KEEP = ["wd", "p_mean", "p_sd", "p_skew"]


def candidate(base, transitions):
    if not base.ww.equals(transitions.trial):
        raise ValueError("B3.1 wet-after-wet values or identities differ")
    rates = transitions[list(SOURCES)].to_numpy()
    pools = transitions[["equal", "family", "trial", "common"]].to_numpy()
    _, omitted, _ = decompose(rates, pools)
    x = implied(base.assign(ww=omitted[:, SOURCES.index("gridmet")]))
    assert x[KEEP].equals(base[KEEP])
    return x


def annual(base, trial, point):
    complete = point.wet.unstack("month").dropna().index

    def matrix(s):
        a = s.unstack("month").loc[complete, range(1, 13)].to_numpy()
        assert np.isfinite(a).all()
        return a

    def totals(x):
        wet = cyclic_occupancy(matrix(x.ww), matrix(x.wd))
        return wet.sum(axis=1), (wet * matrix(x.p_mean)).sum(axis=1)

    def avg(arr):
        return pd.Series(arr, index=complete).groupby(level="block").mean().mean()

    def summary(a, b, obs):
        return {
            "gauge": avg(obs),
            "base": avg(a),
            "trial": avg(b),
            "change": avg(b - a),
            "base_mae": avg(abs(a - obs)),
            "trial_mae": avg(abs(b - obs)),
            "decreases": int((b < a).sum()),
        }

    days_a, mm_a = totals(base)
    days_b, mm_b = totals(trial)
    lengths = LENGTHS.mean(axis=0)
    return {
        "sites": len(complete),
        "blocks": complete.unique("block").size,
        "wet_days": summary(days_a, days_b, matrix(point.wet) @ lengths),
        "depth_mm": summary(mm_a, mm_b, matrix(point.yield_mm) @ lengths),
    }


def compare(before, after, point):
    assert before[KEEP].equals(after[KEEP]) and before.index.equals(point.index)
    assert np.isfinite(after.values).all()
    results = score({"B3.1": before, "B3.5": after}, point)
    a, b = results.values()
    gate = b["gate"]
    assert gate["pass_gate"] == (
        gate["blocks"] >= 10
        and gate["won"] * 2 > gate["blocks"]
        and b["scaled"] <= 0.98 * a["scaled"]
        and all(
            b[metric][key] <= a[metric][key] * limit
            for key in P
            for metric, limit in [("mae", 1.05), ("p95", 1.10)]
        )
    )
    for key in KEEP:
        for metric in ("mae", "p95", "bias"):
            assert a[metric][key] == b[metric][key]
    return results


def study():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    transitions = inputs()
    frame = load()
    earlier = json.loads((B34 / "persistence.json").read_bytes())
    control = json.loads((B33 / "balance.json").read_bytes())
    data = {}
    for tag, sites in [("positive", 171), ("mm1", 166)]:
        base, _, point = matched(frame, tag)
        rows = transitions.loc[(tag, "ww")]
        assert point.ww.equals(rows.point)
        trial = candidate(base, rows)
        prior = implied(base)
        ra, rb = rounded(base), rounded(trial)
        results = {
            "support": SUPPORT[tag],
            "implied": compare(prior, trial, point),
            "original": compare(base, trial, point),
            "readback": compare(ra, rb, point),
            "annual": {
                "implied": annual(prior, trial, point),
                "readback": annual(ra, rb, point),
            },
        }
        for basis in ("implied", "original"):
            assert results[basis]["B3.1"] == control[tag][basis]["B3.1"]
        assert all(item["sites"] == sites for item in results["annual"].values())
        old = earlier[tag]["ww"]["sources"]["gridmet"]["without"]
        for metric in ("mae", "bias", "p95"):
            np.testing.assert_allclose(
                results["implied"]["B3.5"][metric]["ww"],
                old[metric],
                rtol=0,
                atol=1e-12,
            )
        data[tag] = results
    data["qualified_for_further_testing"] = all(
        data[t][s]["B3.5"]["gate"]["pass_gate"]
        for t in SUPPORT
        for s in ("implied", "original", "readback")
    )
    return data


if __name__ == "__main__":
    print(json.dumps(study(), sort_keys=True, indent=2, allow_nan=False))
