"""B3.7. Separate frequency from persistence and monthly precipitation depth."""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

HERE = Path(__file__).resolve().parent
B36 = HERE.parents[1] / "20261224-us-2027-b36/artifacts"
sys.path.insert(0, str(B36))
sys.path.insert(0, str(HERE.parents[1] / "20261224-us-2027-b33/artifacts"))
from by_month import grids
from constraint import cyclic_occupancy
from monthly import (
    B3,
    LENGTHS,
    SUPPORT,
    annual,
    candidate,
    check,
    checks35,
    implied,
    inputs,
    load,
    matched,
    monthly_stats,
    rounded,
    score,
    split,
)


def valid(w, d, q, amount, threshold):
    ok = (
        np.isfinite(amount)
        & (amount > 0)
        & (amount >= threshold)
        & (w >= 0)
        & (w < 1)
        & (d > 0)
        & (d <= 1)
        & (q > 0)
        & (q < 1)
    )
    if not ok.all():
        raise ValueError(f"{int((~ok).sum())} infeasible station-months")
    np.testing.assert_allclose((1 - q) * d, q * (1 - w), rtol=0, atol=1e-13)


def derive(base, target, q, threshold):
    if not base.index.equals(q.index) or not q.index.equals(target.index):
        raise ValueError("unaligned frequency or depth")
    w = base.ww
    with np.errstate(divide="ignore", invalid="ignore"):
        d = q * (1 - w) / (1 - q)
        mean = target / q
    valid(w, d, q, mean, threshold)
    x = implied(base.assign(wd=d, p_mean=mean))
    np.testing.assert_allclose(x.wet, q, rtol=0, atol=1e-13)
    np.testing.assert_allclose(x.yield_mm, target, rtol=1e-13)
    return x


def rank(grids, obs, tag):
    names = ["prism", "gridmet", "daymet"]
    part = pd.DataFrame({key: abs(grids[key].wet - obs.wet) for key in names})
    groups = part.groupby(level="block").mean()
    assert len(groups) == 42
    avg = groups.mean()
    published = pd.read_csv(B3 / "scores.csv")
    ref = published[
        (published.field == "wet")
        & (published.threshold == tag)
        & published[["season", "support", "terrain"]].isna().all(axis=1)
    ].set_index("method")
    np.testing.assert_allclose(avg, ref.loc[names, "block_mae"], rtol=0, atol=1e-12)
    other = (groups.sum() - groups) / (len(groups) - 1)
    return {
        key: {"mae": avg[key], "wins": int(other[key].eq(other.min(axis=1)).sum())}
        for key in names
    }


def drift(x, q, y):
    days = LENGTHS.mean(axis=0)
    monthly = days[x.index.get_level_values("month") - 1]
    full = q.unstack("month").dropna().index

    def matrix(v):
        return v.unstack("month").loc[full, range(1, 13)].to_numpy()

    wet = cyclic_occupancy(matrix(x.ww), matrix(x.wd))

    def absolute(v):
        return {"mean": float(np.abs(v).mean()), "max": float(np.abs(v).max())}

    return {
        "stationary_days": absolute((x.wet - q) * monthly),
        "stationary_mm": absolute((x.yield_mm - y) * monthly),
        "cyclic_days": absolute(wet - matrix(q) * days),
        "cyclic_mm": absolute(wet * matrix(x.p_mean) - matrix(y) * days),
    }


def evaluate(arms, obs, old):
    # Earlier scoring helper uses the literal B3.1 key for the reference.
    a, b, c = arms
    s = score({"B3.1": a, "B3.6": b, "B3.7": c}, obs)
    s["B3.5"] = s.pop("B3.1")
    for key in ("B3.5", "B3.6"):
        assert s[key] == old[key]
    fixed = ["ww", "p_sd", "p_skew"]
    assert a[fixed].equals(c[fixed])
    before = checks35.block_scores(a, obs)
    after = checks35.block_scores(c, obs)
    gate = s["B3.7"]["gate"]
    np.testing.assert_allclose(
        gate["relative_gain"], 1 - after.mean() / before.mean(), atol=1e-12, rtol=0
    )
    assert gate["won"] == int((after < before).sum())
    return s


def run():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    old = json.loads((B36 / "monthly.json").read_bytes())
    source, trans, fit = grids(), inputs(), load()
    data = {}
    for tag, limit in (("positive", 0), ("mm1", 1)):
        A, D, obs = matched(fit, tag)
        ss = source.loc[tag]
        assert ss.point.equals(obs[ss.point.columns])
        a = candidate(A, trans.loc[(tag, "ww")])
        b, _ = split(a, D)
        q = ss.prism.wet
        y = D.yield_mm
        np.testing.assert_allclose(
            y, (3 * ss.prism.yield_mm + ss.gridmet.yield_mm) / 4, rtol=1e-13
        )
        c = derive(a, y, q, limit)
        result = {
            "support": SUPPORT[tag],
            "sources": rank(ss, obs, tag),
            "monthly": {},
            "annual": {},
            "drift": {},
        }
        for key, arms in (
            ("implied", (a, b, c)),
            ("readback", tuple(map(rounded, (a, b, c)))),
        ):
            base, _, trial = arms
            valid(trial.ww, trial.wd, trial.wet, trial.p_mean, limit)
            result[key] = evaluate(arms, obs, old[tag][key])
            result["monthly"][key] = {
                name: monthly_stats(x, obs)
                for name, x in zip(("B3.5", "B3.6", "B3.7"), arms, strict=True)
            }
            annuals = annual(base, trial, obs)
            assert annuals["sites"] == old[tag]["annual"][key]["sites"]
            np.testing.assert_allclose(
                checks35.yearly(trial),
                [annuals[f]["trial"] for f in ("wet_days", "depth_mm")],
                atol=1e-9,
                rtol=0,
            )
            result["annual"][key] = annuals
            result["drift"][key] = drift(trial, q, y)
        data[tag] = result
    data["qualified_for_further_testing"] = all(
        data[tag][key]["B3.7"]["gate"]["pass_gate"]
        for tag in SUPPORT
        for key in ("implied", "readback")
    )
    return data


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
