"""Apply B3.8 to positive precipitation months. No reserved point reads."""

import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "docs/work-packages"
sys.path[:0] = [
    str(WORK / "20261224-us-2027-b3a-b3b/artifacts"),
    str(WORK / "20261224-us-2027-b38/artifacts"),
    str(ROOT / "tools/us2027_b6"),
]
import catalog
import joint
from climate import SCALE, P, divide, stats
from inputs import Snapshot
from revise import COVER, HOME, details, digest, save_json, verified


def eligible(flag, grids):
    if flag == "U":
        return "unresolved"
    if flag not in ("A", "B", "C", "D", "E"):
        raise ValueError("Unknown disposition")
    return "estimate" if flag != "E" and grids == 3 else "retain"


def parameters(base, counts, values, factors):
    result = base.copy()
    pair = 3 * counts[0] + 4 * counts[2]
    w = joint.adjust(divide(pair[:, 3], pair[:, 1]), factors[0])
    d = joint.adjust(base[:, 4], factors[1])
    q = divide(d, 1 - w + d)
    y = (3 * values[0, :, 6] + values[1, :, 6]) / 4
    result[:, [0, 3, 4, 5, 6]] = np.column_stack([divide(y, q), w, d, q, y])
    return result


def model(sample, delta):
    return parameters(
        sample.blend(delta, "rain"), sample.counts, sample.values, factors
    )


def station(par):
    _, grids, delta, point, reads = snapshot.load(par)
    assert point is None
    if len(grids) != 3 or catalog.unresolved(snapshot.stations[par]):
        return par, None, reads
    main, left, right = (stats(grids, "P", half=h) for h in (None, 0, 1))
    change = model(right, delta) - model(left, delta)
    change[~(left.ok(8, 10) & right.ok(8, 10))] = np.nan
    return par, (main.ok(24), model(main, delta), change), reads


def fitting():
    tag, threshold, base, depth, obs = next(joint.datasets())
    assert tag == "positive" and threshold == 0
    trial, folds = joint.crossfit(base, obs, depth.yield_mm, 0)
    assert len(folds) == 42 and len(obs) == 2581
    errors = (trial[list(P)] - obs[list(P)]).droplevel("block")
    assert errors.index.is_unique
    return joint.fit(base, obs), errors


def apply(out):
    global snapshot, factors
    if not out.is_relative_to(HOME):
        raise ValueError("private root required")
    out.mkdir(mode=0o700)
    snapshot = Snapshot(False)
    factors, errors = fitting()
    print("Odds", factors, flush=True)
    values = {}
    reads = {}
    with ProcessPoolExecutor(6) as pool:
        for par, estimate, access in pool.map(station, snapshot.keys, chunksize=8):
            reads.update(access)
            if estimate is not None:
                values[par] = estimate
    save_json(out / "grid_reads.json", reads)
    verified(out, "grid_reads.json", COVER["files"]["grid_reads.json"])
    df = details()
    keep = [
        "par",
        "record",
        "month",
        "field",
        "historical",
        "threshold",
        "grids",
        "days",
        "reason",
        "final",
        "final_score",
        "final_flag",
    ]
    rain = df[(df.threshold == "positive") & (df.record > 0)].copy()
    assert len(rain) == 2765 * 60
    action = np.array(
        [eligible(f, n) for f, n in zip(rain.final_flag, rain.grids, strict=True)]
    )
    use = action == "estimate"
    retain = action == "retain"
    rain.loc[retain & rain.final.notna(), "reason"] = "incomplete_B3.8_sources"
    rain.loc[retain, "final_flag"] = "E"
    rain.loc[~use, ["final", "final_score"]] = np.nan
    index = pd.MultiIndex.from_product([values, range(1, 13)], names=["par", "month"])
    mask, targets, splits = [
        np.concatenate(items) for items in zip(*values.values(), strict=True)
    ]
    index = index[mask]
    assert 5 * len(index) == use.sum()
    targets = targets[mask]
    splits = splits[mask]
    assert np.isfinite(targets).all()
    joint.valid(*targets[:, [3, 4, 5, 0]].T, 0)
    np.testing.assert_allclose(targets[:, 0] * targets[:, 5], targets[:, 6], rtol=1e-13)
    for j, k in enumerate(P[:5]):
        pick = use & (rain.field == k)
        g = rain[pick].set_index(["par", "month"])
        ix = index.get_indexer(g.index)
        assert np.all(ix >= 0) and len(np.unique(ix)) == len(index)
        prediction = targets[ix, j]
        if k in ("p_sd", "p_skew"):
            np.testing.assert_array_equal(prediction, g.final)
            continue
        split = splits[ix, j]
        error = errors[k].reindex(g.index).to_numpy()
        assert np.array_equal(np.isfinite(error), g.final_error.notna())
        score = np.fmax.reduce(np.abs([split, error, g.spread.to_numpy()])) / SCALE[k]
        loc = g.reset_index().par.map(
            {p: r["location"] for p, r in snapshot.stations.items()}
        )
        flag = catalog.grade(
            score,
            g.fit_years.to_numpy(),
            loc.ne("candidate").to_numpy() | np.isnan(split),
            loc.str.contains("elevation").to_numpy(),
        )
        rain.loc[pick, "final"] = prediction
        rain.loc[pick, "final_score"] = score
        rain.loc[pick, "final_flag"] = flag
    assert rain.final.notna().equals(rain.final_score.notna())
    rain[keep].to_parquet(out / "rain.parquet", index=False, compression="zstd")
    receipt = {
        "odds_ww": factors[0],
        "odds_wd": factors[1],
        "training_blocks": 42,
        "by_month": {k: int((action == k).sum() // 5) for k in np.unique(action)},
        "rain.parquet": digest((out / "rain.parquet").read_bytes()),
        "grid_reads.json": COVER["files"]["grid_reads.json"],
    }
    save_json(out / "science.json", receipt)
    print(receipt)


if __name__ == "__main__":
    apply(Path(sys.argv[1]).resolve())
