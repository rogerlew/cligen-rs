"""Cross-check the frozen decision from fit rows and rain mixtures from moments."""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd
from revise import A, digest


def check_fit(fit):
    # Compute scores independently of develop.decide, including directional tests.
    scales = pd.Series(
        {
            "p_mean": 1.5,
            "p_sd": 2.0,
            "p_skew": 0.75,
            "wet": 0.05,
            "wd": 0.05,
            "ww": 0.05,
            "yield_mm": 0.3,
        }
    )
    report = json.loads((A / "errors.json").read_bytes())
    for tag, rows in fit.groupby("threshold"):
        dates = rows[rows.method.isin(["baseline", "common"])]
        by = ["block", "par", "month", "field"]
        targets = dates.pivot(index=by, columns="method", values="point")
        assert targets.baseline.equals(targets.common)
        errors = dates.assign(err=(dates.estimate - dates.point).abs()).pivot(
            index=by, columns="method", values="err"
        )
        assert not errors.isna().any().any()
        blocks = errors.groupby(["block", "field"]).mean().unstack()
        assert blocks.shape == (42, 14) and blocks.notna().all().all()
        old, new = [
            blocks[name].div(scales).mean(axis=1) for name in ["baseline", "common"]
        ]
        trial = report["tests"]["common_" + tag]
        assert int((new < old).sum()) == trial["won"]
        np.testing.assert_allclose(
            [old.mean(), new.mean(), 1 - new.mean() / old.mean()],
            [trial[k] for k in ["scaled_before", "scaled_after", "relative_gain"]],
            rtol=1e-12,
        )
        assert not trial["pass_gate"]
        for field in scales.index:
            for i, name in enumerate(["baseline", "common"]):
                np.testing.assert_allclose(
                    [
                        blocks[name][field].mean(),
                        np.percentile(errors[name].xs(field, level="field"), 95),
                    ],
                    trial["errors"][field][i][1:],
                )


def check_mix(rain):
    assert set(rain.threshold) == {"mm1", "positive"}
    assert len(rain) == 2765 * 12 * 7 * 2
    assert rain[["final_mass_daymet", "final_weight_daymet"]].eq(0).all().all()
    ok = rain[rain.reason.eq("estimate")]
    assert ok.years.ge(24).all()
    site = ["par", "month", "threshold"]

    def table(field):
        return ok.pivot(index=site, columns="field", values=field)

    final = table("final")
    assert final.notna().all().all()
    mean = final.p_mean
    var = 0.0
    third = 0.0
    for name in ["prism", "gridmet"]:
        weight = table("final_weight_" + name)
        values = table(name).fillna(0.0)
        delta = values.p_mean - mean
        var += weight.p_mean * (values.p_sd**2 + delta**2)
        third += weight.p_mean * (
            values.p_skew * values.p_sd**3 + 3 * delta * values.p_sd**2 + delta**3
        )
    np.testing.assert_allclose(np.sqrt(var), final.p_sd, rtol=1e-10)
    np.testing.assert_allclose(third / var**1.5, final.p_skew, atol=1e-9)
    linear = ok[~ok.field.isin(["p_sd", "p_skew"])]
    np.testing.assert_allclose(
        linear.final,
        linear.prism.fillna(0) * linear.final_weight_prism
        + linear.gridmet.fillna(0) * linear.final_weight_gridmet,
        atol=1e-12,
    )
    return len(final)


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    hashes = json.loads((A / "science.json").read_bytes())
    for key, h in hashes.items():
        if digest((folder / key).read_bytes()) != h:
            raise ValueError(key)
    check_fit(pd.read_parquet(folder / "fit.parquet"))
    print(
        "verified 42 blocks at both thresholds and",
        check_mix(pd.read_parquet(folder / "rain.parquet")),
        "rain tuples",
    )
