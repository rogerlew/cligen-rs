"""B3.4 matched transition errors and signed contributions. No daily reads."""

import io
import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "20261224-us-2027-b33/artifacts"))
from constraint import B3, KEY, check, load
from inputs import SOURCES, verified

MASS = np.array([[1, 1, 1], [1, 1, 2], [3, 1, 4], [3, 1, 0]], float)
FIELDS = {"ww": "wet_after_wet", "wd": "wet_after_dry"}
SUPPORT = {"positive": [2581, 249, 42], "mm1": [2535, 248, 42]}


def decompose(rates, pools):
    """Recover relative conditioning counts from redundant observed pools."""
    for values in (rates, pools):
        if not ((values >= 0) & (values <= 1)).all():
            raise ValueError("invalid probability")
    tied = np.ptp(rates, axis=1) == 0
    # A tied row has a unique omission result but no identifiable shares.
    shares = np.zeros_like(rates, dtype=float)
    omitted = rates.copy()
    if tied.any():
        np.testing.assert_allclose(
            pools[tied], np.repeat(rates[tied, :1], 4, axis=1), rtol=0, atol=1e-10
        )
    r, p = rates[~tied], pools[~tied]
    if len(r):
        matrix = MASS * (r[:, None, :] - p[:, :, None])
        _, s, vh = np.linalg.svd(matrix, full_matrices=False)
        if (s[:, 1] < 1e-10).any():
            raise ValueError("ambiguous conditioning counts")
        a = vh[:, -1, :]
        a = a / a.sum(axis=1, keepdims=True)
        if not (a > 0).all():
            raise ValueError("nonpositive conditioning counts")
        weights = a[:, None, :] * MASS
        weights /= weights.sum(axis=2, keepdims=True)
        np.testing.assert_allclose(
            (weights * r[:, None, :]).sum(axis=2), p, rtol=0, atol=1e-10
        )
        w = weights[:, 2, :]
        shares[~tied] = w
        omitted[~tied] = ((w * r).sum(axis=1, keepdims=True) - w * r) / (1 - w)
    np.testing.assert_allclose(omitted[:, 2], pools[:, 3], rtol=0, atol=1e-10)
    return shares, omitted, tied


def inputs():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    receipt = json.loads((B3 / "fit_receipt.json").read_bytes())
    path = Path.home() / ".local/share/cligen-rs/B3-1/fit"
    assert path.resolve() == path
    data = verified(path, "matched.parquet", receipt["digests"]["matched.parquet"])
    keys = ["threshold", "field", *KEY]
    cols = ["years", "bits", "days", "point"]
    fields = list(FIELDS)
    base = (
        pd.read_parquet(
            io.BytesIO(data),
            filters=[("group", "==", "P"), ("field", "in", fields)],
            columns=keys + cols + list(SOURCES) + ["equal", "family", "trial"],
        )
        .set_index(keys, verify_integrity=True)
        .sort_index()
    )
    fit = load()
    for method in ("baseline", "common"):
        ref = (
            fit[(fit.method == method) & fit.field.isin(fields)]
            .set_index(keys, verify_integrity=True)
            .sort_index()
        )
        assert base[cols].equals(ref[cols]) and (base.years >= 10).all()
        if method == "baseline":
            assert base.trial.equals(ref.estimate)
        else:
            base["common"] = ref.estimate
    assert (
        base.loc[:, ["point", *SOURCES, "trial"]]
        .apply(lambda x: x.between(0, 1))
        .all()
        .all()
    )
    assert (
        base.loc[(slice(None), "ww"), :]
        .reset_index("field", drop=True)[cols[:3]]
        .equals(
            base.loc[(slice(None), "wd"), :].reset_index("field", drop=True)[cols[:3]]
        )
    )
    return base


def report(part, tag, field, old, prior):
    support = [
        len(part),
        part.index.unique("par").size,
        part.index.unique("block").size,
    ]
    assert support == SUPPORT[tag]
    r = part[list(SOURCES)].to_numpy()
    p = part[["equal", "family", "trial", "common"]].to_numpy()
    w, omit, tie = decompose(r, p)
    point = part.point.to_numpy()
    errors = r - point[:, None]
    base = part.trial.to_numpy() - point
    terms = w * errors
    rest = np.where(tie, base, 0)
    np.testing.assert_allclose(terms.sum(axis=1) + rest, base, rtol=0, atol=1e-10)
    # Daymet contributes the difference from the retained 3:1 blend.
    np.testing.assert_allclose(
        w[:, 2] * (r[:, 2] - p[:, 3]), p[:, 2] - p[:, 3], atol=1e-10, rtol=0
    )

    def blocks(x):
        return pd.Series(x, index=part.index).groupby(level="block").mean().to_numpy()

    def avg(x):
        return blocks(x).mean()

    def stats(err):
        return {
            "bias": avg(err),
            "mae": avg(abs(err)),
            "p95": np.quantile(abs(err), 0.95),
            "positive_blocks": int((blocks(err) > 0).sum()),
        }

    blend = stats(base)
    previous = prior[tag][FIELDS[field]]
    np.testing.assert_allclose(blend["bias"], previous["bias"], atol=1e-14)
    assert blend["positive_blocks"] == previous["blocks_above_point"]
    result = {
        "support": support,
        "blend": blend,
        "ties": int(tie.sum()),
        "unallocated": avg(rest),
        "sources": {},
    }
    for i, name in enumerate((*SOURCES, "trial")):
        err = base if name == "trial" else errors[:, i]
        metric = stats(err)
        record = old.loc[tag, field, name]
        np.testing.assert_allclose(
            [metric["mae"], metric["p95"], err.mean()],
            record[["block_mae", "p95", "bias"]].to_numpy(float),
            rtol=0,
            atol=1e-12,
        )
        if name == "trial":
            continue
        without = omit[:, i] - point
        alt = stats(without)
        wins = blocks(abs(without)) < blocks(abs(base))
        bias_wins = abs(blocks(without)) < abs(blocks(base))
        term = avg(terms[:, i])
        lower = term + avg(np.minimum(rest, 0))
        upper = term + avg(np.maximum(rest, 0))
        result["sources"][name] = {
            "alone": metric,
            "effective_share": avg(w[:, i]),
            "share_upper": avg(w[:, i] + tie),
            "term": term,
            "lower": lower,
            "upper": upper,
            "without": alt,
            "delta_bias": alt["bias"] - blend["bias"],
            "delta_mae": alt["mae"] - blend["mae"],
            "mae_wins": int(wins.sum()),
            "mae_losses": int((blocks(abs(without)) > blocks(abs(base))).sum()),
            "abs_bias_wins": int(bias_wins.sum()),
            "joint_wins": int((wins & bias_wins).sum()),
        }
    dm = result["sources"]["daymet"]
    result["daymet_test"] = bool(
        blend["bias"] > 0
        and dm["lower"] > blend["bias"] / 2
        and abs(dm["without"]["bias"]) < abs(blend["bias"])
        and dm["delta_mae"] < 0
        and dm["joint_wins"] > support[2] / 2
    )
    # A single tied observation must not be recoverable by subtraction.
    if tie.any():
        unit = 10000
        result["unallocated"] = None
        for row in result["sources"].values():
            row["term"] = None
            for key in ("lower", "effective_share"):
                row[key] = np.floor(row[key] * unit) / unit
            for key in ("upper", "share_upper"):
                row[key] = np.ceil(row[key] * unit) / unit
    return result


def study():
    df = inputs()
    old = pd.read_csv(B3 / "scores.csv")
    old = old[old[["season", "terrain", "support"]].isna().all(axis=1)].set_index(
        ["threshold", "field", "method"], verify_integrity=True
    )
    prior = json.loads(
        (HERE.parents[1] / "20261224-us-2027-b33/artifacts/diagnosis.json").read_bytes()
    )
    data = {
        tag: {
            field: report(df.loc[(tag, field)], tag, field, old, prior)
            for field in FIELDS
        }
        for tag in SUPPORT
    }
    data["consistent_daymet_excess"] = all(
        data[tag]["ww"]["daymet_test"] for tag in SUPPORT
    )
    return data


if __name__ == "__main__":
    print(json.dumps(study(), indent=2, allow_nan=False))
