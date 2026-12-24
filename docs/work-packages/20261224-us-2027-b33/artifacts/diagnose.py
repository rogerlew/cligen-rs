"""Post hoc explanation of wet-day mean errors. No parameter selection."""

import json

import numpy as np
from constraint import frequency, load, matched, variants


def diagnose(b, d, obs):
    arm = variants(b, d)["B3.3"]
    q = arm.wet
    # Identity relative to the empirical point ratio. The terms can cancel.
    depth = (d.yield_mm - obs.yield_mm) / q
    occurrence = obs.p_mean * (obs.wet - q) / q
    error = arm.p_mean - obs.p_mean
    np.testing.assert_allclose(depth + occurrence, error, atol=1e-11)
    old = (b.p_mean - obs.p_mean).abs()
    high = error.abs() >= error.abs().quantile(0.95)

    def block(x):
        return x.groupby(level="block").mean().mean()

    # Change one transition at a time, averaging the two possible orders.
    point_q = frequency(obs.ww, obs.wd)
    wet_first = frequency(b.ww, obs.wd)
    dry_first = frequency(obs.ww, b.wd)
    persistence = ((wet_first - point_q) + (q - dry_first)) / 2
    onset = ((dry_first - point_q) + (q - wet_first)) / 2
    residual = point_q - obs.wet
    np.testing.assert_allclose(
        persistence + onset + residual, q - obs.wet, atol=1e-14, rtol=0
    )

    def transition(delta, contribution):
        by_block = delta.groupby(level="block").mean()
        return {
            "bias": by_block.mean(),
            "blocks_above_point": int(by_block.gt(0).sum()),
            "frequency_term": block(contribution),
        }

    def group(mask):
        assert mask.sum() >= 10
        return {
            "months": int(mask.sum()),
            "stations": q[mask].index.unique("par").size,
            "baseline_p95": old[mask].quantile(0.95),
            "candidate_p95": error[mask].abs().quantile(0.95),
            "tail_count": int((high & mask).sum()),
            "mae_change": (error[mask].abs() - old[mask]).mean(),
        }

    return {
        "depth_term": block(depth),
        "occurrence_term": block(occurrence),
        "net": block(error),
        "wet_after_wet": transition(b.ww - obs.ww, persistence),
        "wet_after_dry": transition(b.wd - obs.wd, onset),
        "observed_stationary_minus_empirical": block(residual),
        "excess_frequency": block(q - obs.wet),
        "negative_tail": int((high & error.lt(0)).sum()),
        "tail_size": int(high.sum()),
        "below_10pct": group(q.lt(0.10)),
        "at_least_10pct": group(q.ge(0.10)),
    }


if __name__ == "__main__":
    df = load()
    print(
        json.dumps(
            {t: diagnose(*matched(df, t)) for t in ["positive", "mm1"]},
            sort_keys=True,
            indent=2,
            allow_nan=False,
        )
    )
