"""Compare every released file and prepare private station charts."""

import json
import sys
from pathlib import Path

import model as m
import pandas as pd
from normals import expected
from positive import PRIOR, RAIN, VERSION


def check(run, bundle):
    assert (
        m.sha(bundle)
        == "40897f5815c6d940c450a005506439886948bf95d79126c03ba5077a27434648"
    )
    charts = json.loads(bundle.read_bytes())
    support = json.loads((run / "science/support.json").read_bytes())
    old, new = (run / "stage" / v for v in (PRIOR, VERSION))
    flags = [
        pd.read_csv(folder / "revision.csv", index_col="par")
        for folder in (m.STORE / "period-fix/science", run / "science")
    ]
    a, b = flags
    assert list(a.index) == list(b.index)
    evidence = []
    oldpins = json.loads((m.PROOF / "releases.json").read_bytes())[PRIOR]
    manifests = []
    for folder, receipt in [
        (old, oldpins),
        (new, json.loads((run / "export/releases.json").read_bytes())[VERSION]),
    ]:
        manifests.append(
            json.loads(m.verified(folder, "manifest.json", receipt["manifest"]))[
                "stations"
            ]
        )
    assert manifests[0].keys() == manifests[1].keys() == charts.keys()
    for key, chart in charts.items():
        left, right = [
            m.verified(folder, key, manifest[key]["par"])
            for folder, manifest in zip((old, new), manifests, strict=True)
        ]
        change = support.get(key, {})
        prev = m.legacy(left)
        after = m.legacy(right)
        totals = [expected(v) for v in (prev, after)]
        compare = left.splitlines(keepends=True)
        for month, info in change.items():
            j = int(month) - 1
            if "sources" not in info:
                assert sum(info["counts"]) == 0
                continue
            if VERSION not in chart:
                chart[VERSION] = {k: v.copy() for k, v in chart[PRIOR].items()}
            for k, values in zip(m.SOURCES, info["sources"], strict=True):
                for r, value in enumerate(values):
                    assert chart[PRIOR][k][12 * r + j] is None
                    chart[VERSION][k][12 * r + j] = value
            for r, f in enumerate(RAIN):
                assert (
                    a.loc[key, "flags"][12 * r + j] == "E"
                    and b.loc[key, "flags"][12 * r + j] not in "EU"
                )
                line = m.RECORD[f] - 1
                lo = 8 + 6 * j
                compare[line] = (
                    compare[line][:lo]
                    + right.splitlines(keepends=True)[line][lo : lo + 6]
                    + compare[line][lo + 6 :]
                )
            evidence.append(
                [
                    key,
                    j + 1,
                    totals[0][j, 0],
                    totals[1][j, 0],
                    totals[0][j, 1],
                    totals[1][j, 1],
                    prev["p_mean"][j],
                    after["p_mean"][j],
                ]
            )
        assert b"".join(compare) == right
    d = pd.DataFrame(
        evidence,
        columns=[
            "station",
            "month",
            "prior_mm",
            "new_mm",
            "prior_days",
            "new_days",
            "prior_wet_mean",
            "new_wet_mean",
        ],
    )
    d["delta_mm"] = d.new_mm - d.prior_mm
    d.to_csv(run / "differences.csv", index=False)
    for key, month in [
        ("ca048351", 7),
        ("ca049035", 7),
        ("nd321225", 12),
        ("ia135123", 2),
        ("or350265", 8),
        ("id108080", 7),
    ]:
        assert b.loc[key + ".par", "flags"][month - 1] not in "EU"
    assert len(d) == 643
    print(d.describe().round(3).to_string(), d.station.nunique())
    print(d.iloc[d.delta_mm.abs().argsort().iloc[-6:]].to_string())
    print(
        "absolute",
        d.delta_mm.abs().quantile([0.5, 0.9, 0.95]),
        "under1",
        sum(d.delta_mm.abs() < 1),
        "less than 5",
        sum(d.new_mm < 5),
        "increased",
        sum(d.delta_mm > 0),
    )
    print(
        "annual shift",
        d.delta_mm.sum() / len(charts),
        "grades",
        pd.crosstab(a.grade, b.grade),
    )
    print(
        "gridMET only",
        sum(i.get("gridmet_ww", False) for r in support.values() for i in r.values()),
        "constant",
        sum(i.get("constant", False) for r in support.values() for i in r.values()),
    )
    file = run / "comparisons.json"
    file.write_text(json.dumps(charts, separators=(",", ":"), allow_nan=False))
    print(m.sha(file))
    compact = {
        k: {
            month: {f: x for f, x in info.items() if f != "sources"}
            for month, info in row.items()
        }
        for k, row in support.items()
    }
    (run / "sparse.json").write_text(json.dumps(compact, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
