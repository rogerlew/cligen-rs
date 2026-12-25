"""Anonymous scatter distributions for the frozen dew-point comparison."""

import json
import sys
from pathlib import Path

import model as m
import numpy as np
import pandas as pd
from available import PROOF
from dew_review import METHODS, SEASONS, describe
from humidity import complete, monthly
from humidity_inputs import ROOT


def panel(x, y):
    # Keep only counts at quarter-degree intersections. No station identifiers.
    bins, n = np.unique(
        np.rint(np.column_stack((x.ravel(), y.ravel())) * 4).astype(int),
        axis=0,
        return_counts=True,
    )
    return {**describe(y - x), "bins": np.column_stack((bins, n)).tolist()}


def gauges(keys):
    points = np.load(ROOT / "fit.npz")
    assert (
        len(points.files) == 41 and set(points.files) <= m.Snapshot(True).allowed.keys()
    )
    pick = [i for i, k in enumerate(keys) if k in points.files]
    obs = np.stack([points[keys[i]] for i in pick])
    assert obs.shape == (41, 10958) and np.isfinite(obs).sum() == 279278
    path = ROOT / "dewpoint.npy"
    assert (
        m.sha(path)
        == (PROOF / "daily.sha256").read_text().split("  dewpoint.npy")[0].split()[-1]
    )
    daily = np.load(path, mmap_mode="r")[:, pick]
    # Keep the earlier RH diagnostic in the date mask for an exact paired test.
    valid = complete(obs, False)
    for name, x in zip(METHODS, daily, strict=True):
        valid &= complete(x, name == "Daymet VP")
    ref, years = monthly(obs, True, valid)
    assert np.all(years >= 10)
    p, d, _r, g = monthly(
        daily, True, np.broadcast_to(valid, (4, *valid.shape)).copy()
    )[0]
    estimates = {
        "PRISM": p,
        "gridMET q": g,
        "Daymet VP": d,
        "B3.8 blend": (p + g + 2 * d) / 4,
        "Selected": (3 * p + g) / 4,
    }
    prior = pd.read_csv(PROOF / "dew.csv")
    prior = prior[(prior.target == "GHCN ADPT") & (prior.group == "All")].set_index(
        ["season", "method"]
    )
    result = {}
    for name, idx in SEASONS.items():
        rows = {}
        for method, y in estimates.items():
            stats = describe(y[:, idx] - ref[:, idx])
            if method != "Selected":
                for field, val in stats.items():
                    assert abs(prior.loc[(name, method), field] - val) < 5.01e-7
            rows[method] = stats
        result[name] = rows
    plots = {}
    for label in ("stations", "months"):

        def collapse(x, label=label):
            return x.mean(1) if label == "stations" else x

        plots[label] = [
            panel(collapse(ref), collapse(y)) for y in (p, g, estimates["Selected"])
        ]
    mae = {k: abs(y - ref).mean(1) for k, y in estimates.items()}
    wins = {
        k: int((mae["Selected"] < y).sum()) for k, y in mae.items() if k != "Selected"
    }
    return result, plots, wins, [int(years.min()), int(years.max())]


def run(out):
    assert (
        m.preflight() == json.loads((m.PROOF / "preflight.json").read_bytes())
        and __debug__
    )
    prior = pd.read_csv(PROOF / "revision.csv")
    keys = prior.par.tolist()
    assert keys == m.Snapshot(False).keys
    stats, plots, wins, years = gauges(keys)
    path = ROOT / "values.npy"
    assert m.sha(path) == json.loads((PROOF / "native.json").read_bytes())["values"]
    dew = np.load(path)[:, :, -1]
    eligible = prior.grade.ne("U").to_numpy() & np.isfinite(dew).all((1, 2))
    assert eligible.sum() == 2617
    west = prior.par.str[:2].isin(["ca", "nv"]).to_numpy() & eligible
    assert west.sum() == 198
    for label, keep, season in (
        ("all", eligible, slice(None)),
        ("west", west, slice(5, 8)),
    ):
        p, g, d = dew[keep, :, season].transpose(1, 0, 2)
        plots[label] = [panel(x, d) for x in (p, g)]
    out.mkdir()
    (out / "plots.json").write_text(
        json.dumps(plots, separators=(",", ":"), allow_nan=False) + "\n"
    )
    results = {
        "matched_years": years,
        "lower_station_mae": wins,
        "monthly": stats,
        "views": {
            k: [{f: v for f, v in row.items() if f != "bins"} for row in group]
            for k, group in plots.items()
        },
    }
    (out / "study.json").write_text(
        json.dumps(results, indent=2, allow_nan=False) + "\n"
    )
    print(years, wins, stats["Annual"])
    for key, group in plots.items():
        print(
            key,
            [
                (
                    np.array(r["bins"])[:, :2].min() / 4,
                    np.array(r["bins"])[:, :2].max() / 4,
                    len(r["bins"]),
                )
                for r in group
            ],
        )


if __name__ == "__main__":
    run(Path(sys.argv[1]))
