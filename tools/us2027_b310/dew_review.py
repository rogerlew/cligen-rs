"""Compare native 30-year dew-point estimates with direct PRISM and fit-only ADPT."""

import json
import sys
from collections import Counter
from pathlib import Path

import model as m
import numpy as np
import pandas as pd
from humidity import complete, from_q, from_rh, invert, monthly
from humidity_grid import rows
from humidity_inputs import PARENT, ROOT

# isort: split
from inputs import selector
from normals import REGIONS

METHODS = ["PRISM", "Daymet VP", "gridMET RH", "gridMET q"]
SEASONS = {
    "Annual": range(12),
    "DJF": [11, 0, 1],
    "MAM": [2, 3, 4],
    "JJA": [5, 6, 7],
    "SON": [8, 9, 10],
}


def describe(x):
    finite = x[np.isfinite(x)]
    return {
        "n": len(finite),
        "mean": float(np.mean(finite)),
        "mae": float(np.mean(np.abs(finite))),
        "rmse": float(np.sqrt(np.mean(finite**2))),
        "p95_abs": float(np.percentile(np.abs(finite), 95)),
    }


def groups(stations, prism):
    states = np.array([r["par"][:2].upper() for r in stations])
    z = np.array([float(r["reported_m"]) for r in stations])
    relief = np.array([float(r["ned_relief_m"] or "nan") for r in stations])
    yield "All", np.ones(len(states), bool)
    for name, codes in REGIONS.items():
        yield name, np.isin(states, codes.split())
    yield "PRISM below 250 mm per year", prism[:, 0].sum(1) / 30 < 250
    yield "Elevation at least 1500 m", z >= 1500
    yield "Local relief at least 300 m", relief >= 300


def compare(values, months, sets, target):
    out = []
    for group, inside in sets:
        for season, indices in SEASONS.items():
            use = months & inside[:, None] & np.isin(np.arange(12), indices)
            n = int(use.any(1).sum())
            if n < 3:
                continue
            for method, x in values.items():
                out.append(
                    dict(
                        target=target,
                        group=group,
                        season=season,
                        method=method,
                        stations=n,
                        **describe(x[use]),
                    )
                )
    return out


def matched(values, obs):
    good = complete(obs, False)
    for name, data in values.items():
        good &= complete(data, name == "Daymet VP")
    ref, years = monthly(obs, True, good)
    errors = {k: monthly(x, True, good)[0] - ref for k, x in values.items()}
    return errors, years


def report(out):
    out.mkdir()
    stations = rows()
    prior = pd.read_csv(PARENT / "revision.csv")
    assert prior.par.tolist() == [s["par"] for s in stations]
    resolved = ~prior.grade.eq("U").to_numpy()
    dm, pr, grid = [
        np.load(ROOT / (k + ".npy"), mmap_mode="r")
        for k in ("daymet", "prism", "gridmet")
    ]
    z = selector("gridmet_support.csv")
    elevation = np.array(
        [
            float(
                s["grids"]["gridmet"]["height"]
                if "grids" in s and "gridmet" in s["grids"]
                else z[s["par"]]["elevation_m"] or "nan"
            )
            for s in stations
        ]
    )[:, None]
    low, high, rmin, rmax, q = (
        grid[:, 1],
        grid[:, 2],
        grid[:, 4],
        grid[:, 5],
        grid[:, 6],
    )
    daily = dict(
        zip(
            METHODS,
            (
                pr[:, 4],
                invert(dm[:, 4]),
                from_rh(low, high, rmin, rmax),
                from_q(q, elevation),
            ),
            strict=True,
        )
    )
    normal = {}
    evidence = {}
    for (key, x), lo in zip(daily.items(), (pr[:, 1], dm[:, 1], low, low), strict=True):
        valid = np.isfinite(x)
        v, y = monthly(x, key == "Daymet VP")
        v[y < 24] = np.nan
        normal[key] = v
        evidence[key] = {
            "days": int(valid.sum()),
            "above_min": int((x > lo).sum()),
            "sites": int(valid.any(1).sum()),
            "resolved_complete": int((resolved & np.isfinite(v).all(1)).sum()),
            "years": dict(sorted(Counter(y[y > 0].tolist()).items())),
        }
    perm = np.load(ROOT / "permanent.npy")
    for name, indices in [("gridMET RH", [1, 2, 4, 5]), ("gridMET q", [6])]:
        strict = perm[indices].all(0)
        x, y = monthly(np.where(strict, daily[name], np.nan), False)
        evidence[name]["nonpermanent_dates"] = int((~strict).sum())
        evidence[name]["full_minus_strict"] = describe(normal[name] - x)
    evidence["gridMET RH"].update(
        inverted_temperature=int((low > high).sum()),
        inverted_rh=int((rmin > rmax).sum()),
        rh_out_of_range=int(((rmin < 0) | (rmax > 100)).sum()),
    )
    evidence["Daymet VP"]["invert_monthly_minus_average_daily"] = describe(
        invert(monthly(dm[:, 4], True)[0]) - normal["Daymet VP"]
    )
    common = resolved[:, None] & np.isfinite(list(normal.values())).all(axis=0)
    assert common.all(1).sum() == 2617
    sets = list(groups(stations, pr))
    normal["B3.8 blend"] = (
        0.25 * normal["PRISM"] + 0.25 * normal["gridMET q"] + 0.5 * normal["Daymet VP"]
    )
    stats = compare(
        {k: x - normal["PRISM"] for k, x in normal.items() if k != "PRISM"},
        common,
        sets,
        "PRISM",
    )
    errors, years = matched(daily, pr[:, 4])
    for k, x in errors.items():
        if k != "PRISM":
            evidence[k]["native_minus_matched_difference"] = describe(
                (normal[k] - normal["PRISM"] - x)[common & (years >= 24)]
            )
    points = np.load(ROOT / "fit.npz")
    allowed = m.Snapshot(True).allowed
    assert set(points.files) <= allowed.keys()
    ids = np.array([i for i, s in enumerate(stations) if s["par"] in points.files])
    obs = np.stack([points[stations[i]["par"]] for i in ids])
    residuals, years = matched({k: x[ids] for k, x in daily.items()}, obs)
    residuals["B3.8 blend"] = (
        0.25 * residuals["PRISM"]
        + 0.25 * residuals["gridMET q"]
        + 0.5 * residuals["Daymet VP"]
    )
    evidence["fit"] = {
        "sites": len(ids),
        "linked_days": int(np.isfinite(obs).sum()),
        "extension_days": int(np.isfinite(obs[:, -m.TAIL :]).sum()),
        "matched_sites": int((years >= 10).any(1).sum()),
        "matched_months": int((years >= 10).sum()),
    }
    stats += compare(
        residuals, years >= 10, [(name, v[ids]) for name, v in sets], "GHCN ADPT"
    )
    full = pd.DataFrame(stats)
    full.to_csv(out / "dew.csv", index=False, float_format="%.6f")
    print(
        full[(full.group == "All") & (full.season == "Annual")]
        .round(3)
        .to_string(index=False)
    )
    print(evidence["fit"])
    (out / "dew.json").write_text(
        json.dumps(evidence, indent=2, sort_keys=True, allow_nan=False) + "\n"
    )
    np.save(ROOT / "dewpoint.npy", np.stack(list(daily.values())))


if __name__ == "__main__":
    report(Path(sys.argv[1]))
