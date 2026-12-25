"""Independent numerical checks and a post hoc block sensitivity count."""

import calendar
import json

import numpy as np
from continuation import HERE, SUPPORT, P, inputs, load, matched


def replacement(rows):
    # Solve directly for B3.1 shares with a sum constraint. Relative to
    # those shares, the common 3:1 blend drops Daymet, the family blend
    # changes the first two coefficients and equal also changes Daymet.
    rates = rows[["prism", "gridmet", "daymet"]].to_numpy()
    ratios = rows[["trial", "common", "family", "equal"]].to_numpy()
    factors = np.array([[1, 1, 1], [1, 1, 0], [1, 3, 1.5], [1, 3, 0.75]])
    out = []
    for r, p in zip(rates, ratios, strict=True):
        if r[0] == r[1] == r[2]:
            out.append(r[0])
            continue
        mat = np.vstack([np.ones(3), factors * (r - p[:, None])])
        w, _, rank, _ = np.linalg.lstsq(mat, [1, 0, 0, 0, 0], rcond=None)
        assert rank == 3 and (w > 0).all()
        out.append((w[0] * r[0] + w[2] * r[2]) / (w[0] + w[2]))
    return np.array(out)


def estimate(frame):
    q = 1 / (1 + (1 - frame.ww) / frame.wd)
    return frame.assign(wet=q, yield_mm=q * frame.p_mean)


def block_scores(values, point):
    # B3 scales in P field order.
    assert list(values.columns) == list(P)
    err = np.abs(values.to_numpy() - point.to_numpy())
    loss = (err / [1.5, 2, 0.75, 0.05, 0.05, 0.05, 0.3]).mean(axis=1)
    ids = values.index.get_level_values("block")
    return np.array([loss[ids == i].mean() for i in ids.unique()])


def yearly(frame):
    complete = frame.ww.unstack("month").dropna().index
    w, d, amount = (
        col.unstack("month").loc[complete].to_numpy()
        for col in (frame.ww, frame.wd, frame.p_mean)
    )
    prob = np.zeros(len(w))
    for _ in range(2):
        wet = np.zeros_like(w)
        for year in range(1991, 2021):
            for m in range(12):
                for _ in range(calendar.monthrange(year, m + 1)[1]):
                    prob = prob * w[:, m] + (1 - prob) * d[:, m]
                    wet[:, m] += prob
    ids = complete.get_level_values("block")

    def average(x):
        return np.mean([x[ids == i].mean() for i in ids.unique()]) / 30

    return average(wet.sum(axis=1)), average((wet * amount).sum(axis=1))


def run():
    data = inputs()
    fit = load()
    saved = json.loads((HERE / "continuation.json").read_bytes())
    result = {}
    for tag in SUPPORT:
        base, _, obs = matched(fit, tag)
        rows = data.loc[(tag, "ww")]
        assert base.index.equals(rows.index)
        a = estimate(base)
        b = estimate(base.assign(ww=replacement(rows)))
        before, after = block_scores(a, obs), block_scores(b, obs)
        gate = saved[tag]["implied"]["B3.5"]["gate"]
        np.testing.assert_allclose(
            1 - after.mean() / before.mean(), gate["relative_gain"], rtol=0, atol=1e-12
        )
        assert len(before) == 42 and (after < before).sum() == gate["won"]
        ref = saved[tag]["annual"]["implied"]
        for key, arm in [("base", a), ("trial", b)]:
            np.testing.assert_allclose(
                yearly(arm),
                [ref[x][key] for x in ("wet_days", "depth_mm")],
                rtol=0,
                atol=1e-9,
            )
        gain = 1 - (after.sum() - after) / (before.sum() - before)
        result[tag] = {
            "blocks": len(before),
            "positive_gain": int((gain > 0).sum()),
            "at_least_two_percent": int((gain >= 0.02).sum()),
        }
    return result


if __name__ == "__main__":
    print(json.dumps(run(), indent=2))
