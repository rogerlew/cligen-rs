"""Verify unchanged archives, history, weather fields and new dew-point cells."""

import csv
import json
import sys
from collections import Counter
from pathlib import Path


def check(old, new, stage):
    reference = Path("docs/specifications/us-2027-agreement-v1.csv")
    with reference.open() as f:
        limits = {
            int(x["month"]): [float(x[g + "_max"]) for g in "ABCD"]
            for x in csv.DictReader(f)
            if x["field"] == "dew"
        }
    counts = Counter()
    for path in old.glob("*.tar.gz"):
        assert path.read_bytes() == (new / path.name).read_bytes()
        counts["archives"] += 1
    catalogs = [
        json.loads((root / "catalog.json").read_bytes())["stations"]
        for root in [old, new]
    ]
    for a, b in zip(*catalogs, strict=True):
        key = a["key"]
        x, y = a.pop("current"), b.pop("current")
        assert x == b.pop("native") and a == b, key
        for field in ["flags", "cells", "direct"]:
            assert x[field][:132] == y[field][:132]
        assert x["normals"] == y["normals"]
        valid = [f for c, f in zip(y["cells"], y["flags"], strict=True) if c in "ABCDF"]
        assert y["counts"] == [
            valid.count("D"),
            len(valid),
            y["flags"].count("E"),
            y["flags"].count("U"),
        ]
        if valid:
            ratio = valid.count("D") / len(valid)
            assert (
                y["grade"]
                == "ABCDF"[sum(ratio > v for v in (1 / 16, 1 / 9, 29 / 144, 13 / 48))]
            )
        if y["grade"] == "U":
            assert x == y and not (stage / "2027.b6.7" / key).exists()
            counts["unresolved"] += 1
            continue
        path = Path("comparisons") / (key + ".json")
        assert (old / path).read_bytes() == (new / path).read_bytes()
        grids = json.loads((new / path).read_bytes())["2027.b6.6"]
        left, right = [
            (stage / v / key).read_bytes().splitlines(keepends=True)
            for v in ["2027.b6.6", "2027.b6.7"]
        ]
        assert (
            left[:15] == right[:15]
            and left[16:] == right[16:]
            and left[15][:8] == right[15][:8]
        )
        counts["files"] += 1
        counts["changed_files"] += left != right
        for m in range(12):
            i = 132 + m
            p, g, d = [grids[k][i] for k in ("prism", "gridmet", "daymet")]
            value = next((v for v in (p, g, d) if v is not None), None)
            if value is None:
                assert y["cells"][i] == "E" and left[15] == right[15]
                counts["historical"] += 1
                continue
            if p is not None and g is not None:
                value = (3 * p + g) / 4
                grade = "ABCDF"[sum(abs(p - g) > limit for limit in limits[m + 1])]
                assert y["direct"][i] == "2" and y["cells"][i] == grade
                counts["paired"] += 1
            else:
                assert y["direct"][i] == "1" and y["cells"][i] == "S"
                counts[
                    "single_prism"
                    if p is not None
                    else "single_gridmet"
                    if g is not None
                    else "single_daymet"
                ] += 1
            token = right[15][8 + 6 * m : 14 + 6 * m]
            precision = len(token.split(b".")[1])
            assert (
                abs(float(token) - (32 + value * 1.8))
                <= 0.5 * 10 ** (-precision) + 1e-6
            )
            assert abs(y["estimates"][i] - (float(token) - 32) / 1.8) < 5.01e-7
    assert (
        counts["archives"] == 7
        and counts["files"] == 2673
        and counts["unresolved"] == 92
    )
    print(json.dumps(counts, sort_keys=True, indent=2))


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
