"""Reconcile the displayed release without importing fitting or grading code."""

import json
import sys
from collections import Counter
from pathlib import Path


def catalog(root):
    return {
        s["key"]: s
        for s in json.loads((root / "catalog.json").read_bytes())["stations"]
    }


def check(old, new, stage):
    before, after = catalog(old), catalog(new)
    assert len(after) == 2765 and before.keys() == after.keys()
    counts = Counter()
    for archive in old.glob("*.tar.gz"):
        assert archive.read_bytes() == (new / archive.name).read_bytes()
        counts["unchanged_archives"] += 1
    for k, s in after.items():
        previous = before[k]
        prior = s.get("reviewed", s["prior"])
        assert previous["current"] == prior and s["prior"] == previous.get(
            "prior", previous["current"]
        ), k
        for v in ("baseline", "archive", "revision", "first", "final"):
            assert previous.get(v) == s.get(v)
        cur = s["current"]
        flags, cells = cur["flags"], cur["cells"]
        assert len(cells) == 144
        severe = n = 0
        for f, c, a in zip(flags, cells, cur["direct"], strict=True):
            if f in "EU":
                assert c == f and a == "0"
            elif a in "01":
                assert c == "-S"[int(a)]
                counts["uncompared_severe"] += f == "D"
                counts["single"] += c == "S"
            else:
                assert c in "ABCDF" and a in "23"
                n += 1
                severe += f == "D"
        assert cur["counts"] == [severe, n, flags.count("E"), flags.count("U")]
        counts["comparable"] += n
        if n:
            grade = "ABCDF"[
                sum(severe / n > x for x in [1 / 16, 1 / 9, 29 / 144, 13 / 48])
            ]
        else:
            grade = "U" if "U" in cells else "S" if "S" in cells else "E"
        assert grade == cur["grade"], k
        if grade == "U":
            counts["unresolved"] += 1
            continue
        if grade == "S":
            assert s["grids"] == ["daymet"] and cells == "S" * 144
            counts["single_stations"] += 1
        path = Path("comparisons") / (k + ".json")
        comp = json.loads((new / path).read_bytes())
        lines = comp.pop("2027.b6.6")
        assert comp == json.loads((old / path).read_bytes()), k
        counts["prior_charts"] += 1
        recovered = 0
        dew = (stage / "2027.b6.6" / k).read_bytes().splitlines()[15][8:]
        for m in range(12):
            if prior["flags"][m] == "E" and flags[m] != "E":
                assert all(flags[m + 12 * j] != "E" for j in range(5))
                assert cur["normals"][m][0] > 0
                recovered += 1
            i = 132 + m
            if flags[i] == "E":
                continue
            counts["new_dew_months"] += prior["flags"][i] == "E"
            p, g, d = [lines[name][i] for name in ("prism", "gridmet", "daymet")]
            family = [x for x in (p, g) if x is not None]
            groups = ([sum(family) / len(family)] if family else []) + (
                [d] if d is not None else []
            )
            assert int(cur["direct"][i]) == len(family) + (d is not None)
            # The file stores Fahrenheit in six columns with variable precision.
            printed = dew[6 * m : 6 * m + 6]
            digits = len(printed.split(b".")[1])
            expected = 32 + 1.8 * sum(groups) / len(groups)
            assert abs(float(printed) - expected) <= 0.5 * 10 ** (-digits) + 1e-6, k
            assert abs((float(printed) - 32) / 1.8 - cur["estimates"][i]) <= 5.01e-7, k
            counts["dew_months"] += 1
        counts["new_rain_months"] += recovered
        counts["new_rain_stations"] += recovered > 0
    print(json.dumps(counts, sort_keys=True, indent=2))


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
