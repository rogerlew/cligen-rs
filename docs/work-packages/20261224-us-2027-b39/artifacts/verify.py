"""Recount B3.9 public evidence. Optional reverse join on the private daily rosters."""

import csv
import json
import math
import sys
import zipfile
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
B12 = HERE.parents[1] / "20261224-us-2027-b1-b2/artifacts"


def load(name):
    with (B12 / (name + ".csv")).open() as f:
        return list(csv.DictReader(f))


def recount(d, roles):
    assert d["masks"].keys() == roles.keys()
    assert len(d["receipts"]) == 54
    assert sum(row["unkeyed"] for row in d["receipts"]) == 9304
    for keys in d["masks"].values():
        for k, n in (("daily", 30), ("norm81", 12), ("norm91", 12)):
            assert len(keys[k]) == n and set(keys[k]) <= set("01")
    for k, expect in (
        ("fit", [298, 269, 296, 294]),
        ("calibration", [76, 72, 76, 76]),
        ("evaluation", [35, 31, 34, 35]),
    ):
        members = [m for p, m in d["masks"].items() if roles[p] == k]
        assert [
            len(members),
            *(
                sum("1" in m[field] for m in members)
                for field in ("daily", "norm81", "norm91")
            ),
        ] == expect
        assert all("1" in m["daily"] + m["norm81"] for m in members)
    sites = d["sites"].values()
    assert len(sites) == 15
    for field in ("cells", "ars_cells"):
        assert {s[field]["block"] for s in sites} == {"-1/2"}
        counts = [
            len({tuple(s[field][grid]) for s in sites})
            for grid in ("prism", "daymet", "gridmet")
        ]
        assert counts == ([7, 7, 3] if field == "cells" else [8, 8, 2])
    assert sum(s["cells"] != s["ars_cells"] for s in sites) == 3
    assert (
        sum(r["block"] == "-1/2" and r["role"] == "fit" for r in load("partitions"))
        == 3
    )
    assert all(
        min(s[k].values()) > 13 for k in ("nearest_km", "ars_nearest_km") for s in sites
    )


def reverse(d, roles, root):
    # Independent column-name join in the opposite direction. Require
    # an active NOAA epoch and proximity for the supplemental count.
    aliases = defaultdict(set)
    epochs = defaultdict(list)
    for r in load("stations"):
        if r["par"] in roles:
            aliases[("COOP", r["coop"])].add(r["par"])
    for r in load("epochs"):
        if r["par"] in roles:
            for name, net in (
                ("icao", "ASOS"),
                ("coop_at_time", "COOP"),
                ("wban", "WBAN"),
            ):
                if r[name]:
                    key = (net, r[name])
                    aliases[key].add(r["par"])
                    epochs[key].append(r)
    close = set()
    for j, receipt in enumerate(x for x in d["receipts"] if x["layer"] == "daily"):
        day = receipt["date"]
        hits = set()
        with zipfile.ZipFile(root / (day + ".zip")) as z:
            (name,) = [n for n in z.namelist() if n.endswith(".stn.csv")]
            for row in csv.DictReader(z.read(name).decode("latin1").splitlines()[1:]):
                key = (row["Network"], row.get("ID", row.get("Station")))
                hits.update(aliases.get(key, ()))
                for e in epochs.get(key, ()):
                    if (
                        e["begin"] <= day < e["end"]
                        and e["ghcn"]
                        and e["lon"]
                        and e["lat"]
                    ):
                        x, y, u, v = (
                            math.radians(float(p))
                            for p in (
                                row.get("LON", row.get("Longitude")),
                                row.get("LAT", row.get("Latitude")),
                                e["lon"],
                                e["lat"],
                            )
                        )
                        dot = math.sin(y) * math.sin(v) + math.cos(y) * math.cos(
                            v
                        ) * math.cos(x - u)
                        if dot >= math.cos(1 / 6371.0088):
                            close.add(e["par"])
        assert hits == {p for p, m in d["masks"].items() if m["daily"][j] == "1"}
    print(
        json.dumps(
            {k: sum(roles[p] == k for p in close) for k in sorted(set(roles.values()))},
            sort_keys=True,
        )
    )


if __name__ == "__main__":
    data = json.loads((HERE / "screen.json").read_text())
    roles = {r["par"]: r["role"] for r in load("partitions")}
    recount(data, roles)
    if len(sys.argv) == 2:
        reverse(data, roles, Path(sys.argv[1]))
