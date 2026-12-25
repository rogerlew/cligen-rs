"""Post hoc accounting for wet-after-dry error. No tuning or selection."""

import json

import numpy as np
from frequency_test import (
    HERE,
    candidate,
    derive,
    grids,
    inputs,
    load,
    matched,
)


def diagnose(w, q, obs, trial):
    # d = (1-w) * odds(q). Split the interaction equally across the
    # two paths from observed probabilities to the tested inputs.
    def odds(p):
        return p / (1 - p)

    def avg(x):
        return x.groupby(level="block").mean().mean()

    def summary(d):
        err = d - obs.wd
        return {"bias": avg(err), "mae": avg(abs(err))}

    oq, og = odds(q), odds(obs.wet)
    base = (1 - obs.ww) * og
    from_frequency = (oq - og) * (1 - (obs.ww + w) / 2)
    from_persistence = (obs.ww - w) * (oq + og) / 2
    residual = base - obs.wd
    np.testing.assert_allclose(
        from_frequency + from_persistence + residual,
        trial.wd - obs.wd,
        rtol=0,
        atol=1e-13,
    )
    return {
        "from_frequency": avg(from_frequency),
        "from_persistence": avg(from_persistence),
        "gauge_nonstationarity": avg(residual),
        "both_gauge": summary(base),
        "gauge_frequency_fixed_persistence": summary((1 - w) * og),
        "prism_frequency_gauge_persistence": summary((1 - obs.ww) * oq),
        "trial": summary(trial.wd),
    }


def run():
    trans, source, fit = inputs(), grids(), load()
    frozen = json.loads((HERE / "frequency.json").read_bytes())
    data = {}
    for tag, t in (("positive", 0), ("mm1", 1)):
        a, d, obs = matched(fit, tag)
        base = candidate(a, trans.loc[(tag, "ww")])
        q = source.loc[tag].prism.wet
        x = derive(base, d.yield_mm, q, t)
        data[tag] = diagnose(base.ww, q, obs, x)
        for field, value in data[tag]["trial"].items():
            np.testing.assert_allclose(
                value, frozen[tag]["implied"]["B3.7"][field]["wd"], atol=1e-14
            )
    return data


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, indent=2, allow_nan=False))
