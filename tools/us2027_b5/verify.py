"""Public-only checks on the B5 receipts, suppression and science gates."""

import json

import boundary as b
import numpy as np
import pandas as pd
from simulate import FIX, INDEX, PARAMS


def transfer(allowed, keys):
    import climate as c

    scope = json.loads((b.D / "scope.json").read_bytes())
    assert b.permission(allowed) == scope["approval_scope"]
    assert scope["simulation_keys"] == b.sha(b.encode(keys))
    audit = json.loads((b.D / "reads.json").read_bytes())
    assert (audit["legacy"], audit["point"], audit["grids"], audit["calibration"]) == (
        2673,
        35,
        105,
        0,
    )
    assert audit["transport_index"] == INDEX
    for name in [
        "errors.csv",
        "grade_errors.csv",
        "poor.csv",
        "eligibility.csv",
        "gradient.csv",
        "gates.json",
    ]:
        b.checked(b.D / name, audit[name])
    outcome = json.loads((b.D / "gates.json").read_bytes())
    errors = pd.read_csv(b.D / "errors.csv")
    sparse = (errors.stations < 3) | (errors.cells < 10) | (errors.axis == "block")
    assert errors.loc[sparse].iloc[:, 9:].isna().all().all()
    assert (
        errors.loc[(errors.axis != "all") | (errors.blocks < 3), "block_mae"]
        .isna()
        .all()
    )
    assert not any("max_increase" in k for k in errors)
    eligible = pd.read_csv(b.D / "eligibility.csv")
    assert (eligible.groupby(["group", "threshold"]).cells.sum() == 420).all()
    overall = errors[errors.axis == "all"]
    assert len(outcome) == 4
    for label, r in outcome.items():
        t, method = label.split("_")
        df = overall[overall.threshold == t].set_index(["method", "field"])
        first = df.loc[method + "_first"].sort_index()
        final = df.loc[method + "_final"].sort_index()
        assert (first.cells == final.cells).all() and (
            first.blocks == r["blocks"]
        ).all()
        for key, frame in [("before", first), ("after", final)]:
            assert set(frame.index) == set(c.P)
            assert (
                abs((frame.block_mae / frame.index.map(c.SCALE)).mean() - r[key]) < 1e-8
            )
        assert (
            list(first.index[final.block_mae > first.block_mae * 1.05])
            == r["mae_regressions"]
        )
        assert list(first.index[final.p95 > first.p95 * 1.10]) == r["tail_regressions"]
        passed = (
            r["wins"] > r["blocks"] / 2
            and r["after"] <= r["before"] * 0.98
            and not r["mae_regressions"]
            and not r["tail_regressions"]
        )
        assert r["decision"] == (
            "insufficient" if r["blocks"] < 4 else "pass" if passed else "mixed"
        )
    gradients = pd.read_csv(b.D / "gradient.csv")
    for _, g in gradients.groupby(["level", "arm"]):
        assert list(g.band) == ["AB", "C", "DF"] and g.cells.sum() == 2593
        assert (
            (g.blocks >= 2).all() and (g.stations >= 3).all() and (g.cells >= 10).all()
        )
        assert (np.diff(g.scaled_mae) > 0).all() and set(g.gradient) == {"increasing"}


def simulation(keys):
    receipt = json.loads((b.D / "simulation.json").read_bytes())
    assert receipt["transport"]["index"] == INDEX
    assert sum(receipt["runs"].values()) == FIX["runs"]
    assert receipt["repeat_runs"] == len(set(keys[::100] + ["ak505076.par"])) * 12
    qc = pd.read_csv(b.D / "qc.csv")
    assert (
        qc.runs.sum() == FIX["runs"]
        and (qc.groupby(["arm", "years", "burn"]).runs.sum() == len(keys)).all()
    )
    assert (
        qc.events.sum() == receipt["caps"] and qc.warnings.sum() == receipt["warnings"]
    )
    dep = pd.read_csv(b.D / "departure.csv")
    assert (
        len(dep) == len(PARAMS) * 2
        and (dep.months + dep.excluded == len(keys) * 12).all()
    )
    assert np.allclose(dep.mae_change, dep["2027_mae"] - dep["2015_mae"], atol=1e-8)
    for key, limit, k in [("mae", 1.05, "review_mae"), ("p95", 1.10, "review_tail")]:
        assert ((dep["2027_" + key] > dep["2015_" + key] * limit) == dep[k]).all()
    extremes = pd.read_csv(b.D / "extremes.csv")
    assert (
        len(extremes) == 24
        and (extremes.stations + extremes.excluded == len(keys)).all()
    )
    assert np.allclose(
        extremes.paired_change, extremes["2027_mean"] - extremes["2015_mean"], atol=1e-6
    )


if __name__ == "__main__":
    _, _, keys, allowed = b.preflight()
    transfer(allowed, keys)
    simulation(keys)
    print("B5 receipts and aggregate checks passed")
