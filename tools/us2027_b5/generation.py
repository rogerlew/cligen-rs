"""Summarize departures, interannual extremes and matched-burn variation."""

import argparse
import json
from collections import Counter

import boundary as b
import numpy as np
import orjson
import pandas as pd
from simulate import ARMS, CONTROL, EXTREMES, FIX, INDEX, PARAMS

FIELDS = list(PARAMS)
TAILS = ["annual_mm", "annual_sd_mm"] + [
    key + "_" + op for key in EXTREMES for op in ("mean", "max")
]


def paired(x):
    """Station × arm × burn. All three replicates in both arms or none."""
    valid = np.isfinite(x).all(axis=(1, 2))
    assert x.shape[1:] == (2, 3) and valid.any()
    return x[valid]


def spread(x):
    return x.std(axis=1, ddof=1).mean()


def departure(y, k, values):
    # station × arm × burn × calendar month × (effective target, generated)
    diff = values[..., 1] - values[..., 0]
    errors = paired(diff.transpose(0, 3, 1, 2).reshape(-1, 2, 3))
    left, right = errors[:, 0], errors[:, 1]
    row = {
        "years": y,
        "field": k,
        "months": len(errors),
        "excluded": len(values) * 12 - len(errors),
    }
    for arm, x in zip(ARMS, [left, right], strict=True):
        row.update(
            {
                arm + "_bias": x.mean(),
                arm + "_mae": np.abs(x).mean(),
                arm + "_p95": np.quantile(np.abs(x), 0.95),
                arm + "_burn_mean_mae": np.abs(x.mean(axis=1)).mean(),
                arm + "_burn_sd": spread(x),
            }
        )
    row.update(
        mae_change=row["2027_mae"] - row["2015_mae"],
        paired_sd=spread(right - left),
        review_mae=row["2027_mae"] > 1.05 * row["2015_mae"],
        review_tail=row["2027_p95"] > 1.1 * row["2015_p95"],
    )
    return row


def extreme(y, k, values):
    v = paired(values)
    delta = v[:, 1] - v[:, 0]
    row = {
        "years": y,
        "metric": k,
        "stations": len(v),
        "excluded": len(values) - len(v),
        "paired_change": delta.mean(),
        "paired_sd": spread(delta),
        "paired_p05": np.quantile(delta, 0.05),
        "paired_p95": np.quantile(delta, 0.95),
    }
    for i, arm in enumerate(ARMS):
        x = v[:, i]
        row.update(
            {
                arm + "_mean": x.mean(),
                arm + "_p95": np.quantile(x, 0.95),
                arm + "_burn_sd": spread(x),
            }
        )
    return row


def transport(index):
    items = list(index["inputs"].values())
    loss = {}
    for f in sorted(set().union(*(r["loss"].keys() for r in items))):
        errors = np.array([x for r in items for x in r["loss"].get(f, [])])
        loss[f] = {
            "count": len(errors),
            "max": float(errors.max()),
            "mean": float(errors.mean()),
        }
    retained = sum(int(r["retained"]) for r in items)
    assert retained == 4006 and sum(r["count"] for r in loss.values()) == 380906
    return {
        "loss": loss,
        "skew_clamp_zero": {
            a: np.sum([r[a + "_skew"] for r in items], axis=0).tolist() for a in ARMS
        },
        "retained": retained,
        "excluded": index["excluded"],
        "pairs": len(items),
        "index": INDEX,
    }


def load(keys, digests):
    shape = (len(keys), 2, 2, 3)
    months = np.full((*shape, len(FIELDS), 12, 2), np.nan)
    tails = np.full((*shape, len(TAILS)), np.nan)
    runs = []
    for i, p in enumerate(keys):
        result = orjson.loads(b.checked(b.HOME / "runs" / (p + ".json"), digests[p]))
        assert set(result) == set(ARMS)
        if p == CONTROL:
            assert result["2015"] == result["2027"]
        for a, arm in enumerate(ARMS):
            assert len(result[arm]) == 6
            for j, r in enumerate(result[arm]):
                h, u = divmod(j, 3)
                run = {
                    "arm": arm,
                    "years": FIX["years"][h],
                    "burn": FIX["burns"][u],
                    "status": r.get("failure", "ok"),
                    "caps": r.get("caps", 0),
                }
                runs.append(run)
                if "failure" in r:
                    continue
                assert all(
                    len(r[name]) == 64 for name in ["report", "cli", "provenance"]
                )
                months[i, a, h, u] = [r["monthly"][k] for k in FIELDS]
                tails[i, a, h, u] = [r["extremes"][k] for k in TAILS]
    assert len(runs) == FIX["runs"]
    return pd.DataFrame(runs), months, tails


def summarize(out):
    _, _, keys, _ = b.preflight()
    inputs = orjson.loads(b.checked(b.HOME / "inputs/index.json", INDEX))
    assert sorted(inputs["inputs"]) == keys
    raw = (b.HOME / "runs/digests.json").read_bytes()
    digests = orjson.loads(raw)
    assert sorted(digests) == keys
    # Clean replays have no interruption checkpoints.
    for name, receipt in json.loads((b.D / "restart.json").read_bytes()).items():
        checkpoint = b.HOME / name
        if checkpoint.exists():
            entries = orjson.loads(b.checked(checkpoint, receipt["digest"]))
            assert len(entries) == receipt["complete_station_bundles"]
            assert entries.items() <= digests.items()
    repeat = orjson.loads((b.HOME / "repeat/digests.json").read_bytes())
    assert sorted(repeat) == sorted(set(keys[::100] + [CONTROL]))
    for p, h in repeat.items():
        assert h == digests[p]
        b.checked(b.HOME / "repeat" / (p + ".json"), h)
    runs, months, tails = load(keys, digests)
    departures = []
    extremes = []
    for h, y in enumerate(FIX["years"]):
        for f, k in enumerate(FIELDS):
            departures.append(departure(y, k, months[:, :, h, :, f]))
        for f, k in enumerate(TAILS):
            extremes.append(extreme(y, k, tails[:, :, h, :, f]))
    qc = (
        runs.assign(with_caps=runs.caps > 0)
        .groupby(["arm", "years", "burn", "status"])
        .agg(
            runs=("arm", "size"), warnings=("with_caps", "sum"), events=("caps", "sum")
        )
        .reset_index()
    )
    receipt = {
        "runs": dict(Counter(runs.status)),
        "repeat_runs": len(repeat) * 12,
        "run_digest": b.sha(raw),
        "repeat_digest": b.sha(b.encode(repeat)),
        "transport": transport(inputs),
        "warnings": int((runs.caps > 0).sum()),
        "caps": int(runs.caps.sum()),
    }
    out.mkdir()
    for file, table in [
        ("departure", pd.DataFrame(departures)),
        ("extremes", pd.DataFrame(extremes)),
        ("qc", qc),
    ]:
        table.to_csv(out / (file + ".csv"), index=False, float_format="%.10g")
    (out / "simulation.json").write_text(
        json.dumps(receipt, allow_nan=False, indent=2) + "\n"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("name", choices=["summary", "resummary"])
    summarize(b.HOME / parser.parse_args().name)
