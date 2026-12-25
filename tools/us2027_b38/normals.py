"""Compare printed station normals on common full-year support and verify B3.8."""

import csv
import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/us2027_b6"))
sys.path.insert(0, str(ROOT / "docs/work-packages/20261224-us-2027-b3a-b3b/artifacts"))
import project
from climate import legacy
from revise import MONTH, SOURCES, details, save_json, selector, verified

REGIONS = {
    "Northwest": "ID OR WA",
    "West": "CA NV",
    "Southwest": "AZ CO NM UT",
    "Northern Rockies and Plains": "MT NE ND SD WY",
    "South": "AR KS LA MS OK TX",
    "Upper Midwest": "IA MI MN WI",
    "Ohio Valley": "IL IN KY MO OH TN WV",
    "Southeast": "AL FL GA NC SC VA",
    "Northeast": "CT DE ME MD MA NH NJ NY PA RI VT",
}
DAYS = np.bincount(MONTH % 12) / 30
CURRENT = "2027.b6.2"


def table(root, version):
    receipt = project.RELEASES[version]
    db = root / version
    manifest = json.loads(verified(db, "manifest.json", receipt["manifest"]))
    assert manifest["version"] == version and len(manifest["stations"]) == 2673
    return {
        k: legacy(verified(db, k, r["par"])) for k, r in manifest["stations"].items()
    }


def expected(x):
    wet = DAYS * x["wd"] / (1 - x["ww"] + x["wd"])
    return np.column_stack((wet * x["p_mean"], wet, x["tmax"], x["tmin"]))


def summary(months):
    annual = months.sum(axis=0)
    annual[2:] = np.tensordot(DAYS, months[:, 2:], axes=1) / DAYS.sum()
    return np.concatenate((annual[None, ...], months))


def check_parameters(frame, files):
    # Independent re-derivation from archived sufficient statistics.
    def field(name):
        return frame[frame.field == name].set_index(["par", "month"]).sort_index()

    w, d, y = map(field, ["ww", "wd", "yield_mm"])
    m = (w.grids == 3) & w.final.notna()
    assert m.sum() == 30758
    recipe = project.RELEASES[CURRENT]["recipe"]

    def odds(p, factor):
        return 1 / (1 + (1 / p - 1) / factor)

    wp = 3 * w.prism_prior_wet
    wm = 4 * w.daymet_prior_wet
    a = odds((wp * w.prism + wm * w.daymet) / (wp + wm), recipe["odds_ww"])
    b = odds(d.final, recipe["odds_wd"])
    q = b / (1 - a + b)
    depth = 0.75 * y.prism + 0.25 * y.gridmet
    check = pd.DataFrame(
        {
            "ww": a,
            "wd": b,
            "p_mean": depth / q,
            "p_sd": field("p_sd").final,
            "p_skew": field("p_skew").final,
        }
    )
    print_rows = check[m].copy()
    for name in check:
        values = np.array([files[p][name][i - 1] for p, i in check.index[m]])
        print_rows[name] = values
        np.testing.assert_allclose(
            values, check[name][m], atol=recipe_tolerance(name), rtol=0
        )
        retained = ~m & w.final_flag.ne("U")
        original = field(name).historical[retained]
        np.testing.assert_array_equal(
            [files[p][name][i - 1] for p, i in original.index], original
        )
    assert (
        (print_rows.ww < 1).all()
        and (print_rows.wd > 0).all()
        and (print_rows.p_mean > 0).all()
    )
    rounded = print_rows.p_mean * print_rows.wd / (1 - print_rows.ww + print_rows.wd)
    return float(
        (
            (rounded - depth[m]).abs()
            * DAYS[rounded.index.get_level_values("month") - 1]
        ).max()
    )


def recipe_tolerance(name):
    return {
        "ww": 0.000051,
        "wd": 0.000051,
        "p_mean": 0.00128,
        "p_sd": 0.00128,
        "p_skew": 0.00051,
    }[name]


def run(stage, out):
    out.mkdir()
    archive = details()
    archive = archive[archive.threshold != "mm1"]
    models = {
        r["reconciliation"]: table(stage, v)
        for v, r in project.RELEASES.items()
        if r.get("normal_period", "1991-2020") == "1991-2020"
    }
    latest = models["B3.8"]
    drift = check_parameters(archive, latest)
    with (project.PROMOTION / "revision.csv").open() as f:
        flags = {r["par"]: r["flags"] for r in csv.DictReader(f)}
    assert set(latest) == {k for k, v in flags.items() if "U" not in v}
    selected = sorted(k for k in latest if not set(flags[k][:84]) & set("EU"))
    assert len(selected) == 2416
    stations = {}
    for k in latest:
        row = expected(latest[k])
        rain = [flags[k][j] != "E" for j in range(12)]
        data = row.round(4).tolist()
        for j in range(12):
            if not rain[j]:
                data[j][:2] = [None, None]
            for col, start in [(2, 60), (3, 72)]:
                if flags[k][start + j] == "E":
                    data[j][col] = None
        stations[k] = data
    rows = archive[archive.par.isin(selected)].sort_values(["par", "month"])

    def values(name, key):
        part = rows[rows.field == name]
        assert (
            part.grids.eq(3).all()
            and (part.par.to_numpy() == np.repeat(selected, 12)).all()
        )
        return part[key].to_numpy().reshape(-1, 12)

    hist = {k: values(k, "historical") for k in ["ww", "wd", "tmax", "tmin", "p_mean"]}
    ref = [
        expected({name: x[j] for name, x in hist.items()}) for j in range(len(selected))
    ]
    group = {"2015": ref}
    for k in SOURCES:
        group[k] = np.stack(
            [
                values("yield_mm", k) * DAYS,
                values("wet", k) * DAYS,
                values("tmax", k),
                values("tmin", k),
            ],
            axis=-1,
        )
    for name, model in models.items():
        group[name] = [expected(model[k]) for k in selected]
    values_by_site = np.stack(list(group.values()), axis=-1)
    assert np.isfinite(values_by_site).all()
    states = [s for region in REGIONS.values() for s in region.split()]
    assert len(states) == 48 and set(states) == {k[:2].upper() for k in selected}
    roles = selector("partitions.csv")
    withheld = np.array(
        [
            roles.get(k, {}).get("role") in ("calibration", "evaluation")
            for k in selected
        ]
    )
    result = {"sources": list(group), "regions": {}, "max_depth_drift_mm": drift}
    for label, area in {"All regions": " ".join(states), **REGIONS}.items():
        mask = np.array([k[:2].upper() in area.split() for k in selected])
        region = {"states": area}
        for key, scope in (("all", mask), ("withheld", mask & withheld)):
            count = int(scope.sum())
            # Never expose small historical station groups via regional means.
            region[key] = {
                "count": count,
                "normals": summary(values_by_site[scope].mean(axis=0)).round(4).tolist()
                if count >= 3
                else None,
            }
        result["regions"][label] = region
    save_json(out / "normals.json", result)
    (out / "station_normals.json").write_text(
        json.dumps(stations, sort_keys=True, separators=(",", ":"), allow_nan=False)
        + "\n"
    )
    print("Max depth drift", drift)
    for k, v in result["regions"].items():
        print(
            k,
            v["all"]["count"],
            v["withheld"]["count"],
            np.round(v["all"]["normals"][0][0], 1),
        )


if __name__ == "__main__":
    run(*map(Path, sys.argv[1:]))
