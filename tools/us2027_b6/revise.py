"""B3.2 precipitation experiment. Keep input reads within the B3 boundary."""

import io
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "docs/work-packages"
B = WORK / "20261224-us-2027-b3a-b3b/artifacts"
A = WORK / "20261224-us-2027-b5a-b6/artifacts"
HOME = Path.home() / ".local/share/cligen-rs"
sys.path.insert(0, str(B))
import catalog
from climate import RECORD
from inputs import SOURCES, selector
from preflight import MONTH

__all__ = ["MONTH", "RECORD", "SOURCES", "selector"]
from climate import P, Stats, legacy, stats
from develop import decide, save_json
from inputs import Snapshot, digest, verified

if not __debug__:
    raise RuntimeError("enable assertions")
FIX = json.loads((A / "fixtures.json").read_bytes())
COVER = json.loads((B / "coverage.json").read_bytes())
FIT = json.loads((B / "fit_receipt.json").read_bytes())


def details():
    path = HOME / "B3-1/catalog"
    verified(path, "details.parquet", COVER["files"]["details.parquet"])
    return pd.read_parquet(path / "details.parquet")


def remaining(grids):
    return {i: v for i, v in grids.items() if i != 2}


def common(st):
    # Hold masks, counts and point comparator fixed, drop the third grid.
    keep = [i for i, k in enumerate(st.ids) if k != 2]
    if not keep:
        return None
    return Stats(
        [st.ids[i] for i in keep],
        st.years,
        st.bits,
        st.days,
        st.values[keep],
        st.counts[keep],
    )


def comparison(site, grids, delta, point):
    for tag in ("positive", "mm1"):
        old = stats(grids, "P", point, tag == "mm1")
        if old is None or not remaining(grids):
            continue
        new = stats(remaining(grids), "P", point, tag == "mm1")
        same = common(old)
        for method, st in [("baseline", old), ("common", same), ("revised", new)]:
            pred = st.blend(delta, "rain")
            for m in np.flatnonzero((old if method == "common" else st).ok(10)):
                for j, k in enumerate(P):
                    obs = (old if method == "common" else st).values[-1, m, j]
                    yield (
                        site["par"],
                        site["block"],
                        tag,
                        m + 1,
                        k,
                        method,
                        pred[m, j],
                        obs,
                        st.years[m],
                        st.days[m],
                        st.bits[m],
                    )


def evaluate(out):
    snap = Snapshot(True)
    reads = {}
    rows = []
    for par in snap.keys:
        _, grids, delta, point, access = snap.load(par)
        rows.extend(comparison(snap.stations[par], grids, delta, point))
        reads.update(access)
    save_json(out / "fit_reads.json", reads)
    verified(out, "fit_reads.json", FIT["digests"]["fit_reads.json"])
    df = pd.DataFrame(
        rows,
        columns=[
            "par",
            "block",
            "threshold",
            "month",
            "field",
            "method",
            "estimate",
            "point",
            "years",
            "days",
            "bits",
        ],
    )
    df["error"] = df.estimate - df.point
    df.to_parquet(out / "fit.parquet", index=False)
    keys = ["par", "block", "threshold", "field", "month"]
    old = df[df.method == "baseline"].set_index(keys)
    original = pd.read_parquet(
        io.BytesIO(
            verified(
                HOME / "B3-1/fit", "matched.parquet", FIT["digests"]["matched.parquet"]
            )
        )
    )
    base = original[original.group == "P"].set_index(keys)
    assert old.index.equals(base.index)
    for col in ("point", "years", "days", "bits", "trial"):
        np.testing.assert_array_equal(
            old["estimate" if col == "trial" else col], base[col]
        )
    results = {"fit_keys": len(snap.keys), "files": len(reads), "tests": {}}
    for method in ("common", "revised"):
        after = df[df.method == method].set_index(keys)
        paired = old.join(
            after, how="inner", rsuffix="_new", validate="one_to_one"
        ).reset_index()
        paired["first"] = paired.error
        paired["trial"] = paired.error_new
        paired["point"] = 0.0
        for tag, part in paired.groupby("threshold"):
            test = decide(part, P)
            test.update(
                pairs=len(part) // 7,
                stations=part.par.nunique(),
                lost=len(old.loc[old.index.get_level_values("threshold") == tag]) // 7
                - len(part) // 7,
                added=len(after.loc[after.index.get_level_values("threshold") == tag])
                // 7
                - len(part) // 7,
                changed_days=int((part.days != part.days_new).sum() // 7),
            )
            test["errors"] = {}
            for field, g in part.groupby("field"):
                test["errors"][field] = [
                    [
                        x.mean(),
                        x.abs().groupby(g.block).mean().mean(),
                        x.abs().quantile(0.95),
                    ]
                    for x in (g.error, g.error_new)
                ]
            results["tests"][method + "_" + tag] = test
    save_json(out / "errors.json", results)
    return df


def station(par):
    raw, g, d, point, access = source.load(par)
    assert point is None
    hist = legacy(raw)
    recs = [
        r
        for tag in ("positive", "mm1")
        for r in catalog.group_rows(
            source.stations[par], remaining(g), d, hist, "P", tag
        )
    ]
    return {
        k: np.concatenate([r[k] for r in recs])
        for k in recs[0]
        if not k.startswith("first")
    }, access


def apply(out, df):
    global source
    source = Snapshot(False)
    catalog.choice = {"rain": True}
    catalog.errors = {}
    null = np.full(12, np.nan)
    for key, part in df[df.method == "revised"].groupby(["par", "field", "threshold"]):
        loc = part.set_index("month").reindex(range(1, 13))
        catalog.errors[key] = loc.years.to_numpy(), null, loc.error.to_numpy()
    reads = {}
    groups = []
    with ProcessPoolExecutor(6) as pool:
        for r, access in pool.map(station, source.keys, chunksize=8):
            reads.update(access)
            groups.append(r)
    save_json(out / "grid_reads.json", reads)
    verified(out, "grid_reads.json", COVER["files"]["grid_reads.json"])
    rain = pd.DataFrame({k: np.concatenate([g[k] for g in groups]) for k in groups[0]})
    assert not rain.final_mass_daymet.any() and not rain.final_weight_daymet.any()
    valid = rain.reason == "estimate"
    for name in ["mass", "weight"]:
        np.testing.assert_allclose(
            rain.filter(regex="^final_" + name + "_").sum(axis=1), valid.astype(int)
        )
    a = rain[valid].pivot(
        index=["par", "threshold", "month"], columns="field", values="final"
    )
    np.testing.assert_allclose(a.wet * a.p_mean, a.yield_mm)
    assert a.notna().all().all()
    rain.to_parquet(out / "rain.parquet", index=False, compression="zstd")
    save_json(
        out / "science.json",
        {p.name: digest(p.read_bytes()) for p in sorted(out.iterdir())},
    )


if __name__ == "__main__":
    dest = Path(sys.argv[1]).resolve()
    if not dest.is_relative_to(HOME):
        raise ValueError("private data root required")
    dest.mkdir(mode=0o700)
    apply(dest, evaluate(dest))
