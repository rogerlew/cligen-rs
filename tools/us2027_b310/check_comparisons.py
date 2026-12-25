"""Cross-check private chart tables against prior monthly calculations."""

import json
import sys
from pathlib import Path

import model
import numpy as np
import pandas as pd
from revise import COVER


def check(site, science):
    catalog = json.loads((site / "catalog.json").read_bytes())
    assert [v[0] for v in catalog["fields"]] == list(model.RECORD)
    stations = catalog["stations"]
    names = [s["key"] for s in stations if "comparison" in s]
    rows = [json.loads((site / f"comparisons/{k}.json").read_bytes()) for k in names]
    assert len(rows) == 2673
    old = model.HOME / "B3-1/catalog/details.parquet"
    assert model.sha(old) == COVER["files"][old.name]
    baseline = pd.read_parquet(
        old,
        columns=["par", "record", "month", "threshold", "historical", *model.SOURCES],
    )
    baseline = baseline[
        (baseline.record > 0) & (baseline.threshold != "mm1") & baseline.par.isin(names)
    ].sort_values(["par", "record", "month"])
    assert list(baseline.par.unique()) == names
    history = np.array([r["historical"] for r in rows])
    np.testing.assert_allclose(
        history.ravel(), baseline.historical, atol=5.01e-7, rtol=0
    )
    report = {"stations": len(rows), "historical": history.size}
    for window, version, native in (
        ("baseline", "2027.b6.2", model.STORE / "control"),
        ("current", catalog["primary"], science),
    ):
        selected = np.array([s[window]["normals"] is not None for s in stations])
        assert [
            s["key"] for s, keep in zip(stations, selected, strict=True) if keep
        ] == names
        expected = np.load(native / "native.npy")[selected]
        chart_version = "2027.b6.6" if version == "2027.b6.7" else version
        charts = np.array(
            [
                [
                    r.get(chart_version, r.get("2027.b6.4", r["2027.b6.3"]))[source]
                    for source in model.SOURCES
                ]
                for r in rows
            ],
            dtype=float,
        )
        masks = np.array(
            [
                [v is not None for v in s[window]["estimates"]]
                for s in stations
                if "comparison" in s
            ]
        )
        expected_mask = masks.copy()
        if chart_version in ("2027.b6.4", "2027.b6.5", "2027.b6.6"):
            for i, station in enumerate(s for s in stations if "comparison" in s):
                for key, entry in station[window].get("sparse", {}).items():
                    if "direct" in entry:
                        j = int(key) - 1
                        count = np.isfinite(charts[i, :, j:60:12]).sum(0)
                        np.testing.assert_array_equal(count, entry["direct"])
                        expected_mask[i, j:60:12] = count > 0
        np.testing.assert_array_equal(np.isfinite(charts).any(axis=1), expected_mask)
        if window == "baseline":
            ref = baseline[list(model.SOURCES)].to_numpy().reshape(len(names), 144, 3)
            ref[~masks] = np.nan
            np.testing.assert_allclose(
                charts.transpose(0, 2, 1), ref, atol=5.01e-7, rtol=0
            )
        # Three-source months in the regional inputs give an independent readback
        # of source order, wet-day depth and both daily temperature means.
        with np.errstate(invalid="ignore"):
            depth = expected[:, :, 0] / expected[:, :, 1]
        for j, values in enumerate((depth, expected[:, :, 2], expected[:, :, 3])):
            start = [0, 60, 72][j]
            plotted = charts[:, :, start : start + 12].transpose(0, 2, 1)
            use = masks[:, start : start + 12] & np.isfinite(values).all(axis=2)
            assert use.any()
            np.testing.assert_allclose(plotted[use], values[use], atol=5.01e-7, rtol=0)
        report[version] = {
            source: int(np.isfinite(charts[:, j]).sum())
            for j, source in enumerate(model.SOURCES)
        }
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
