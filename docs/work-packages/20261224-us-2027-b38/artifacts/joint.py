"""B3.8: fit persistence and wet fraction together on other blocks."""

import json
import math
import sys
from pathlib import Path

import numpy as np
import pandas as pd

HERE = Path(__file__).resolve().parent
B37 = HERE.parents[1] / "20261224-us-2027-b37/artifacts"
sys.path.insert(0, str(B37))
from frequency_test import (
    SUPPORT,
    annual,
    candidate,
    check,
    checks35,
    drift,
    grids,
    implied,
    inputs,
    load,
    matched,
    monthly_stats,
    rounded,
    score,
    split,
    valid,
)


def adjust(p, k):
    return k * p / ((1 - p) + k * p)


def solve(fn, goal):
    lo, hi = -30.0, 30.0
    if not fn(math.exp(lo)) <= goal <= fn(math.exp(hi)):
        raise ValueError("unbracketed occurrence target")
    for _ in range(64):
        mid = (lo + hi) / 2
        if fn(math.exp(mid)) < goal:
            lo = mid
        else:
            hi = mid
    k = math.exp((lo + hi) / 2)
    if not abs(fn(k) - goal) < 1e-12:
        raise ValueError("occurrence moment did not converge")
    return k


def fit(base, obs):
    if not base.index.equals(obs.index):
        raise ValueError("misaligned occurrence records")
    ids = base.index.get_level_values("block")
    codes, counts = np.unique(ids, return_inverse=True, return_counts=True)[1:]
    weights = 1 / (len(counts) * counts[codes])
    w, d = base.ww.to_numpy(), base.wd.to_numpy()
    for p in (w, d, obs.ww.to_numpy(), obs.wet.to_numpy()):
        if not ((p >= 0) & (p <= 1)).all():
            raise ValueError("invalid occurrence data")
    a = solve(lambda k: weights @ adjust(w, k), weights @ obs.ww.to_numpy())
    dry = 1 - adjust(w, a)

    def fraction(k):
        D = adjust(d, k)
        return weights @ (D / (dry + D))

    return a, solve(fraction, weights @ obs.wet.to_numpy())


def predict(base, target, threshold, a, b):
    if not base.index.equals(target.index):
        raise ValueError("misaligned depth records")
    x = implied(base.assign(ww=adjust(base.ww, a), wd=adjust(base.wd, b)))
    x["p_mean"] = target / x.wet
    x["yield_mm"] = x.wet * x.p_mean
    valid(x.ww, x.wd, x.wet, x.p_mean, threshold)
    np.testing.assert_allclose(
        x.wet * (1 - x.ww) / (1 - x.wet), x.wd, atol=1e-13, rtol=0
    )
    np.testing.assert_allclose(x.yield_mm, target, rtol=1e-13, atol=0)
    return x


def crossfit(base, obs, y, threshold):
    if (
        not base.index.equals(obs.index)
        or not base.index.equals(y.index)
        or not base.index.is_unique
    ):
        raise ValueError("misaligned or duplicate records")
    blocks = base.index.get_level_values("block")
    shifts = {}
    for block in blocks.unique():
        train = blocks != block
        shifts[block] = fit(base.loc[train], obs.loc[train])
    factors = pd.DataFrame.from_dict(shifts, orient="index", columns=["ww", "wd"])
    a, b = (factors.loc[blocks, key].to_numpy() for key in ("ww", "wd"))
    return predict(base, y, threshold, a, b), factors


def evaluation(base, previous, trial, obs, old):
    assert base[["p_sd", "p_skew"]].equals(trial[["p_sd", "p_skew"]])
    # The earlier scorer uses the literal B3.1 for the reference column.
    result = score({"B3.1": base, "B3.6": previous, "B3.8": trial}, obs)
    result["B3.5"] = result.pop("B3.1")
    for key in ("B3.5", "B3.6"):
        assert result[key] == old[key]
    gate = result["B3.8"]["gate"]
    a, b = (checks35.block_scores(x, obs) for x in (base, trial))
    assert len(a) == 42 and (b < a).sum() == gate["won"]
    np.testing.assert_allclose(
        1 - b.mean() / a.mean(), gate["relative_gain"], atol=1e-12, rtol=0
    )
    return result


def datasets():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    trans, source, frame = inputs(), grids(), load()
    for tag, t in (("positive", 0), ("mm1", 1)):
        orig, depth, obs = matched(frame, tag)
        base = candidate(orig, trans.loc[(tag, "ww")])
        g = source.loc[tag]
        assert g.point.equals(obs[g.point.columns])
        np.testing.assert_allclose(
            (3 * g.prism.yield_mm + g.gridmet.yield_mm) / 4, depth.yield_mm, rtol=1e-13
        )
        yield tag, t, base, depth, obs


def study():
    prior = json.loads((B37 / "frequency.json").read_bytes())
    data = {}
    for tag, t, base, depth, obs in datasets():
        y = depth.yield_mm
        previous, _ = split(base, depth)
        trial, folds = crossfit(base, obs, y, t)
        assert len(folds) == 42
        out = {
            "support": SUPPORT[tag],
            "median_odds_multipliers": folds.median().to_dict(),
            "monthly": {},
            "annual": {},
            "drift": {},
        }
        arms = base, previous, trial
        for key, (a, b, c) in [
            ("implied", arms),
            ("readback", tuple(map(rounded, arms))),
        ]:
            valid(c.ww, c.wd, c.wet, c.p_mean, t)
            out[key] = evaluation(a, b, c, obs, prior[tag][key])
            out["monthly"][key] = {
                name: monthly_stats(x, obs)
                for name, x in zip(("B3.5", "B3.6", "B3.8"), (a, b, c), strict=True)
            }
            yearly = annual(a, c, obs)
            assert yearly["sites"] == prior[tag]["annual"][key]["sites"]
            np.testing.assert_allclose(
                checks35.yearly(c),
                [yearly[f]["trial"] for f in ("wet_days", "depth_mm")],
                rtol=0,
                atol=1e-9,
            )
            out["annual"][key] = yearly
            out["drift"][key] = drift(c, trial.wet, y)
        data[tag] = out
    data["qualified_for_further_testing"] = all(
        data[t][key]["B3.8"]["gate"]["pass_gate"]
        for t in SUPPORT
        for key in ("implied", "readback")
    )
    return data


if __name__ == "__main__":
    print(json.dumps(study(), sort_keys=True, indent=2, allow_nan=False))
