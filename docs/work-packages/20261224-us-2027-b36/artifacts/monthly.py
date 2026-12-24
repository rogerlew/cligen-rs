"""B3.6: combine B3.5 occurrence with PRISM/gridMET depth on matched dates."""

import importlib.util
import io
import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

HERE = Path(__file__).resolve().parent
B35 = HERE.parents[1] / "20261224-us-2027-b35/artifacts"
B33 = HERE.parents[1] / "20261224-us-2027-b33/artifacts"
sys.path[:0] = [str(B35), str(B33)]
from constraint import B3, KEY, closure, frequency
from continuation import (
    LENGTHS,
    SUPPORT,
    P,
    annual,
    candidate,
    check,
    implied,
    inputs,
    load,
    matched,
    rounded,
    score,
)
from inputs import verified

# B1 also exports a verify module. Bind only the B3.5 implementation.
spec = importlib.util.spec_from_file_location("checks35", B35 / "verify.py")
checks35 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checks35)


def split(base, depth):
    if not base.index.equals(depth.index):
        raise ValueError("mismatched month identities")
    wet = frequency(base.ww, base.wd)
    trial = implied(base.assign(p_mean=depth.yield_mm / wet))
    assert np.isfinite(trial.values).all() and trial.wet.equals(base.wet)
    np.testing.assert_allclose(trial.yield_mm, depth.yield_mm, rtol=1e-13)
    return trial, trial.assign(p_sd=depth.p_sd, p_skew=depth.p_skew)


def monthly_stats(x, obs):
    lengths = LENGTHS.mean(axis=0)[x.index.get_level_values("month") - 1]

    def avg(v):
        return v.groupby(level="block").mean().mean()

    def summary(pred, point):
        err = pred - point
        return {
            "estimate": avg(pred),
            "gauge": avg(point),
            "bias": avg(err),
            "mae": avg(err.abs()),
        }

    return {
        "depth_mm": summary(x.yield_mm * lengths, obs.yield_mm * lengths),
        "wet_days": summary(x.wet * lengths, obs.wet * lengths),
        "mean_mm": summary(x.p_mean, obs.p_mean),
    }


def evaluate(base, trial, diag, obs):
    same = ["ww", "wd", "wet"]
    assert base[same].equals(trial[same]) and base[["p_sd", "p_skew"]].equals(
        trial[["p_sd", "p_skew"]]
    )
    assert trial[[k for k in P if k not in ("p_sd", "p_skew")]].equals(
        diag[[k for k in P if k not in ("p_sd", "p_skew")]]
    )
    # The B3.3 scorer keys its reference by the literal B3.1. Rebind it
    # to the actual B3.5 values, then check gains with an independent sum.
    s = score({"B3.1": base, "B3.6": trial, "spread": diag}, obs)
    s["B3.5"] = s.pop("B3.1")
    before = checks35.block_scores(base, obs)
    for name, x in (("B3.6", trial), ("spread", diag)):
        gate = s[name]["gate"]
        after = checks35.block_scores(x, obs)
        np.testing.assert_allclose(
            1 - after.mean() / before.mean(), gate["relative_gain"], rtol=0, atol=1e-12
        )
        assert int((after < before).sum()) == gate["won"]
    return s


def depths():
    # Verify the B6 common-date depth independently from the two B3 grids.
    digest = json.loads((B3 / "fit_receipt.json").read_bytes())["digests"][
        "matched.parquet"
    ]
    path = Path.home() / ".local/share/cligen-rs/B3-1/fit"
    assert path.resolve() == path
    buf = verified(path, "matched.parquet", digest)
    keys = ["threshold", *KEY]
    return (
        pd.read_parquet(
            io.BytesIO(buf),
            filters=[("field", "==", "yield_mm"), ("group", "==", "P")],
            columns=[*keys, "prism", "gridmet", "point"],
        )
        .set_index(keys, verify_integrity=True)
        .sort_index()
    )


def run():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    earlier = json.loads((B35 / "continuation.json").read_bytes())
    trans, frame, raw = inputs(), load(), depths()
    data = {}
    for tag, limit in (("positive", 0), ("mm1", 1)):
        original, depth, obs = matched(frame, tag)
        pair = raw.loc[tag]
        assert pair.point.equals(obs.yield_mm)
        np.testing.assert_allclose(
            (3 * pair.prism + pair.gridmet) / 4, depth.yield_mm, rtol=1e-13
        )
        base = candidate(original, trans.loc[(tag, "ww")])
        trial, diag = split(base, depth)
        result = {
            "support": SUPPORT[tag],
            "closure": closure(trial, depth.yield_mm, limit),
            "monthly": {},
            "annual": {},
        }
        for basis, (a, b, c) in [
            ("implied", (base, trial, diag)),
            ("readback", tuple(map(rounded, (base, trial, diag)))),
        ]:
            stats = evaluate(a, b, c, obs)
            prev = earlier[tag][basis]["B3.5"]
            assert stats["B3.5"] == {k: v for k, v in prev.items() if k != "gate"}
            result[basis] = stats
            result["monthly"][basis] = {
                "B3.5": monthly_stats(a, obs),
                "B3.6": monthly_stats(b, obs),
            }
            annuals = annual(a, b, obs)
            old = earlier[tag]["annual"][basis]
            assert (
                annuals["sites"] == old["sites"] and annuals["blocks"] == old["blocks"]
            )
            for field in ("wet_days", "depth_mm"):
                assert annuals[field]["base"] == old[field]["trial"]
                assert annuals[field]["gauge"] == old[field]["gauge"]
            np.testing.assert_allclose(
                checks35.yearly(b),
                [annuals[f]["trial"] for f in ("wet_days", "depth_mm")],
                rtol=0,
                atol=1e-9,
            )
            result["annual"][basis] = annuals
        data[tag] = result
    data["qualified_for_further_testing"] = all(
        data[tag][s]["B3.6"]["gate"]["pass_gate"]
        for tag in SUPPORT
        for s in ("implied", "readback")
    )
    return data


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, indent=2, allow_nan=False))
