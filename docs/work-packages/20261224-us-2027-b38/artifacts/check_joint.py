"""Verify paired moments by simultaneous solution. Describe the B3.6 contrast."""

import json

import numpy as np
from joint import HERE, checks35, crossfit, datasets, split
from scipy.optimize import root
from scipy.special import expit, logit


def alternate(base, y, obs, folds, trial):
    # Independently solve both equations in log odds. Use explicit
    # per-block averages, without the fitting routine's sample weights.
    ids = base.index.get_level_values("block")
    fit_blocks = sorted(set(ids))
    assert len(fit_blocks) == 42 and set(fit_blocks) == set(folds.index)
    rows = {k: np.flatnonzero(ids == k) for k in fit_blocks}
    logits = logit(base[["ww", "wd"]].to_numpy())
    point = obs[["ww", "wet"]].to_numpy()
    derived = np.full((len(base), 4), np.nan)
    for held in fit_blocks:
        others = [rows[k] for k in fit_blocks if k != held]
        train = np.concatenate(others)
        assert not set(rows[held]).intersection(train)
        assert len(np.unique(train)) == len(base) - len(rows[held])
        start = np.cumsum([0] + [len(group) for group in others[:-1]])
        size = np.array([len(group) for group in others])[:, None]

        def residual(params, train=train, start=start, size=size):
            w, d = expit(logits[train] + params).T
            # Long-run fraction from the mean lengths of wet and dry runs.
            wet = 1 / (1 - w)
            q = wet / (wet + 1 / d)
            error = np.column_stack((w, q)) - point[train]
            return (np.add.reduceat(error, start, axis=0) / size).mean(axis=0)

        answer = root(residual, np.zeros(2), tol=1e-11)
        assert answer.success
        np.testing.assert_allclose(residual(answer.x), 0, atol=1e-12)
        fitted = np.log(folds.loc[held].to_numpy())
        np.testing.assert_allclose(residual(fitted), 0, atol=1e-12)
        np.testing.assert_allclose(answer.x, fitted, rtol=0, atol=1e-10)
        ix = rows[held]
        w, d = expit(logits[ix] + answer.x).T
        wet = 1 / (1 - w)
        q = wet / (wet + 1 / d)
        derived[ix] = np.column_stack((w, d, q, y.to_numpy()[ix] / q))
    np.testing.assert_allclose(
        derived, trial[["ww", "wd", "wet", "p_mean"]], atol=1e-10, rtol=0
    )


def run():
    report = json.loads((HERE / "joint.json").read_bytes())
    results = {}
    for tag, t, base, depth, obs in datasets():
        trial, folds = crossfit(base, obs, depth.yield_mm, t)
        alternate(base, depth.yield_mm, obs, folds, trial)
        previous, _ = split(base, depth)
        np.testing.assert_allclose(previous.yield_mm, trial.yield_mm, rtol=1e-13)
        a, b, c = (checks35.block_scores(x, obs) for x in (base, previous, trial))
        for name, scores in [("B3.5", a), ("B3.6", b), ("B3.8", c)]:
            np.testing.assert_allclose(
                report[tag]["implied"][name]["scaled"],
                scores.mean(),
                rtol=0,
                atol=1e-12,
            )
        results[tag] = {
            "vs_B36_gain": 1 - c.mean() / b.mean(),
            "better_than_B36_blocks": int((c < b).sum()),
            "B36_gain_points": 100 * (1 - b.mean() / a.mean()),
            "additional_gain_points": 100 * (b.mean() - c.mean()) / a.mean(),
        }
    return results


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
