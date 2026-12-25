"""Reduce B3.1 grid-only comparisons to the fields used by daymet.html."""

import json
import sys
from pathlib import Path

import numpy as np
from revise import FIX, MONTH, SOURCES, details, selector


def export(path):
    d = details()
    p = list(SOURCES)
    annual = d[
        (d.field == "yield_mm")
        & (d.threshold == "positive")
        & (d.grids == 3)
        & (d.years >= 24)
        & d[p].notna().all(axis=1)
    ].copy()
    sites = selector("stations.csv")
    from catalog import unresolved

    a = annual[
        annual.par.isin([k for k, v in sites.items() if not unresolved(v)])
    ].sort_values(["par", "month"])
    a = a[a.groupby("par").month.transform("size") == 12]
    assert (a.years == np.where(a.month < 11, 30, 29)).all()
    means = (
        a[p].mul(np.bincount(MONTH % 12)[a.month - 1] / 30, axis=0).groupby(a.par).sum()
    )
    assert len(means) == FIX["annual_stations"]
    x = means.to_numpy()
    ref = x[:, :2].mean(axis=1)
    gap = x[:, 2] - ref
    assert (ref > 0).all()
    ratio = 100 * gap / ref
    spread = 100 * np.abs(x[:, 0] - x[:, 1]) / ref
    flags = (np.abs(ratio) > 20) & (spread <= 5)
    assert flags.sum() == 98
    parts = [
        [
            "Annual precipitation",
            "mm/year",
            np.column_stack([x, gap, ratio, spread]).round(7).tolist(),
        ]
    ]
    result = {
        "means": means.mean().to_dict(),
        "median": float(np.median(ratio)),
        "flagged": int(flags.sum()),
        "wet": int((flags & (gap > 0)).sum()),
        "west": sum(
            int(flag and float(sites[k]["longitude"]) < -110)
            for k, flag in zip(means.index, flags, strict=True)
        ),
        "paired": {},
    }
    for f, label, unit in [
        ("p_mean", "Wet-day mean", "mm/wet day"),
        ("wet", "Wet frequency", "% of days"),
        ("yield_mm", "Wet contribution", "mm/day"),
    ]:
        g = (
            d[d.par.isin(means.index) & d.field.eq(f) & d.reason.eq("estimate")]
            .pivot(index=["par", "month"], columns="threshold", values=p)
            .dropna()
            .sort_index()
        )
        assert len(g) == FIX["paired_months"]
        for t, rule in [("positive", ">0 mm"), ("mm1", "≥1 mm")]:
            x = g.xs(t, axis=1, level=1)[p].to_numpy() * (100 if f == "wet" else 1)
            ref = x[:, :2].mean(axis=1)
            assert (ref > 0).all()
            result["paired"][f + "_" + t] = float(np.median(100 * (x[:, 2] / ref - 1)))
            z = np.full((len(means) * 12, 3), np.nan)
            z[
                means.index.get_indexer(g.index.get_level_values(0)) * 12
                + g.index.get_level_values(1)
                - 1,
                :,
            ] = x
            parts.append(
                [
                    label + " · " + rule,
                    unit,
                    np.where(np.isfinite(z), z.round(7), None).tolist(),
                ]
            )
    path.write_text(
        json.dumps(
            [means.index.tolist(), parts], allow_nan=False, separators=(",", ":")
        )
    )
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    export(Path(sys.argv[1]))
