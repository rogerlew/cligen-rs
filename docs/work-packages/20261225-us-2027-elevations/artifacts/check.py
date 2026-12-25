"""Check the exact scope of the six-release preview against the preceding one."""

import csv
import json
import sqlite3
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent


def catalog(root):
    data = json.loads((root / "catalog.json").read_bytes())
    return {r["key"]: r for r in data["stations"]}


def database(root):
    with sqlite3.connect((root / "stations.db").as_uri() + "?mode=ro", uri=True) as db:
        return {r[2]: r for r in db.execute("SELECT * FROM stations")}


def check(stage, old, new):
    loc = json.loads((HERE / "locations.json").read_bytes())
    before, after = catalog(old), catalog(new)
    prior, latest = stage / "2027.b6.4", stage / "2027.b6.5"
    prev, curr = database(prior), database(latest)
    assert len(before) == len(after) == 2765 and before.keys() == after.keys()
    assert len(prev) == 2673 and prev.keys() == curr.keys()
    assert len(loc) == 79 and loc.keys() <= curr.keys() <= before.keys()
    archives = list(old.glob("*.tar.gz"))
    assert len(archives) == 5
    for path in archives:
        assert path.read_bytes() == (new / path.name).read_bytes()
    grades = Counter()
    terrain = 0
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(
        [
            "par",
            "name",
            "old_grade",
            "new_grade",
            "severe",
            "estimated",
            "reported_m",
            "ned_m",
            "difference_m",
            "elevation_warning",
        ]
    )
    for k, a in sorted(before.items()):
        b = after[k]
        if k not in loc:
            assert a == b, k
            if k in prev:
                assert prev[k] == curr[k], k
                for name in (k, k.replace(".par", ".station.json")):
                    assert (prior / name).read_bytes() == (
                        latest / name
                    ).read_bytes(), name
            continue
        info = loc[k]
        current = b.pop("current")
        assert a["current"]["grade"] == "F"
        assert b.pop("prior") == a.pop("current"), k
        for record in (a, b):
            record.pop("comparison")
        assert a == b, k
        name = f"comparisons/{k}.json"
        charts = json.loads((new / name).read_bytes())
        charts.pop("2027.b6.5")
        assert charts == json.loads((old / name).read_bytes())
        lat, lon, ft = info["latitude"], info["longitude"], info["elevation"]
        assert curr[k][3:5] == (lat, lon) and curr[k][7] == ft
        geo, alt = (latest / k).read_text().splitlines()[1:3]
        assert (float(geo[6:13]), float(geo[19:26]), float(alt[12:18])) == (
            lat,
            lon,
            ft,
        )
        geo = current["location"]
        assert (geo["lat"], geo["lon"], geo["height"]) == (lat, lon, ft * 0.3048)
        difference = geo["height"] - geo["ned"][0]
        warning = abs(difference) >= 100
        assert warning == ("elevation" in geo["warning"].split("|"))
        d, n = current["counts"][:2]
        grade = current["grade"]
        assert (grade == "F") == (48 * d > 13 * n)
        if warning:
            assert d == n
        terrain += warning
        grades[grade] += 1
        out.writerow(
            [
                k,
                a["name"],
                "F",
                grade,
                d,
                n,
                round(geo["height"], 2),
                round(geo["ned"][0], 2),
                round(difference, 2),
                int(warning),
            ]
        )
    assert grades == {"A": 16, "B": 14, "C": 15, "D": 9, "F": 25} and terrain == 20


if __name__ == "__main__":
    check(*(Path(p).resolve() for p in sys.argv[1:]))
