"""Offline checks on the published receipts. No raw weather or network required."""

import csv
import json
import sys
from collections import Counter, defaultdict
from itertools import combinations
from pathlib import Path

import numpy as np
from calendar_check import check
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
ROLES = ("fit", "calibration", "evaluation")


def read(file):
    with (HERE / file).open() as f:
        return list(csv.DictReader(f))


def spatial(rows):
    by_role = defaultdict(set)
    points = defaultdict(set)
    for h in read("epochs.csv"):
        points[h["par"]].add((float(h["lat"]), float(h["lon"])))
    for r in rows:
        if r["role"] not in ROLES:
            continue
        assert r["location"] == "candidate" and r["role"] == r["fold"]
        assert "|" not in r["ghcn"]
        by_role[r["role"]].update(points[r["par"]])
        for lat, lon in [("latitude", "longitude"), ("ghcn_lat", "ghcn_lon")]:
            by_role[r["role"]].add((float(r[lat]), float(r[lon])))

    def positions(role):
        lat, lon = np.radians(list(by_role[role])).T
        return np.column_stack(
            [np.cos(lat) * np.sin(lon), np.cos(lat) * np.cos(lon), np.sin(lat)]
        )

    minima = {}
    for a, b in combinations(ROLES, 2):
        dist = cKDTree(positions(a)).query(positions(b))[0].min()
        km = 12742.0176 * np.arcsin(dist / 2)
        assert km >= 50
        minima[a + "_" + b] = round(km, 6)
        for key in ["block", "coop", "ghcn"]:
            assert {r[key] for r in rows if r["role"] == a}.isdisjoint(
                r[key] for r in rows if r["role"] == b
            )
    return minima


def bits(value, n):
    data = np.unpackbits(
        np.frombuffer(bytes.fromhex(value), dtype="u1"), bitorder="little"
    )
    assert len(data) == (n + 7) // 8 * 8 and not data[n:].any()
    return data[:n]


def verify_product(name, stations):
    support = read(name + "_support.csv")
    quality = read(name + "_quality.csv")
    records = read(name + "_coverage.csv")
    keys = [(r["par"], r["cell"]) for r in support]
    assert len(keys) == len(set(keys))
    assert {k for k, _ in keys} == set(stations)
    if name == "ghcn":
        assert set(keys) == {
            (r["par"], k) for r in stations.values() for k in r["ghcn"].split("|")
        }
    else:
        assert len(keys) == len(stations)
    assert [(r["par"], r["cell"]) for r in quality] == keys
    fields = {
        "daymet": "p low high solar vp joint",
        "gridmet": "p low high solar rhmin rhmax joint",
        "prism": "p low high solar td vpdmin vpdmax joint",
        "ghcn": "p low high td rhmin rhmax rhavg wind sun_minutes joint linked_joint",
    }[name].split()
    assert [(r["par"], r["cell"], r["field"]) for r in records] == [
        (k, c, v) for k, c in keys for v in fields
    ]
    ids = defaultdict(set)
    for r in support:
        if r["status"] == "sampled" and stations[r["par"]]["role"] in ROLES:
            ids[r["cell"]].add(stations[r["par"]]["role"])
    assert all(len(v) == 1 for v in ids.values())
    counts = {}
    for r in records:
        k, c, v = r["par"], r["cell"], r["field"]
        months = bits(r["month_bits"], 360)
        years = bits(r["year_bits"], 30)
        assert int(r["months"]) == months.sum() and int(r["years"]) == years.sum()
        assert np.array_equal(months.reshape(30, 12).all(axis=1), years)
        assert (
            int(r["civil_months"]) <= months.sum()
            and int(r["civil_years"]) <= years.sum()
        )
        days = int(r["days"])
        assert 0 <= days <= (10950 if name == "daymet" else 10958)
        if v == "joint":
            for field in ("p", "low", "high"):
                assert days <= counts[k, c, field]
        if v == "linked_joint":
            assert days <= min(
                counts[k, c, "joint"], int(stations[k]["homr_link_days"])
            )
        if r["available"]:
            assert days + int(r["invalid"]) <= int(r["available"])
        counts[k, c, v] = days
    for r in quality:
        if name == "ghcn":
            assert int(r["p_measurement"]) == sum(
                int(r["prcp_" + k]) for k in "ABCEHIP"
            )
            if stations[r["par"]]["role"] != "fit":
                assert not any(
                    v
                    for k, v in r.items()
                    if "wet" in k or "mm1" in k or k in ("trace", "td_above_low")
                )
        p = counts[r["par"], r["cell"], "p"]
        assert int(r["pairs"]) <= max(p - 1, 0)
        if r["wet"]:
            assert int(r["mm1"]) <= int(r["wet"]) <= p
            for t in ("wet", "mm1"):
                assert int(r[t + "_ww"]) <= int(r["pair_" + t])
                assert int(r[t + "_dw"]) <= int(r["pairs"]) - int(r["pair_" + t])
        else:
            assert name == "ghcn" and stations[r["par"]]["role"] != "fit"
    return {"status": Counter(r["status"] for r in support), "masks": len(records)}


def joint_check(stations):
    # Bound common support by each input and verify monthly bitmaps.
    grids = ("prism", "daymet", "gridmet")
    common = {}
    maxima = {}
    for source in (*grids, "ghcn"):
        for r in read(source + "_coverage.csv"):
            field = r["field"]
            if source == "ghcn" and field == "joint":
                continue
            if field == "linked_joint":
                field = "joint"
            if field not in ("p", "low", "high", "solar", "joint"):
                continue
            k = (r["par"], r["cell"] if source == "ghcn" else "", field)
            maxima[k] = min(maxima.get(k, 10950), int(r["days"]))
    for r in read("common.csv"):
        k = (r["par"], r["cell"], r["field"])
        assert k not in common and (r["scope"] == "grids") == (not r["cell"])
        mask = bits(r["month_bits"], 360)
        years = bits(r["year_bits"], 30)
        assert mask.sum() == int(r["months"]) and years.sum() == int(r["years"])
        assert np.array_equal(mask.reshape(30, 12).all(axis=1), years)
        assert 0 <= int(r["days"]) <= maxima[k]
        if r["cell"]:
            base = common[r["par"], "", r["field"]]
            assert int(r["days"]) <= int(base["days"])
            assert (mask <= bits(base["month_bits"], 360)).all()
        common[k] = r
    assert common.keys() == maxima.keys()
    partitions = read("partitions.csv")
    eligible = {r["par"] for r in stations.values() if r["role"] in ROLES}
    assert (
        len(eligible) == len(partitions) == 409
        and {r["par"] for r in partitions} == eligible
    )
    for r in partitions:
        assert all(r[k] == stations[r["par"]][k] for k in ("role", "block", "ghcn"))
        assert r["independent"] == "unproven"
        assert r["common_years"] == common[r["par"], r["ghcn"], "joint"]["years"]
    return len(common)


def main(sources):
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    rows = read("stations.csv")
    stations = {r["par"]: r for r in rows}
    assert len(rows) == len(stations) == 2765
    assert len({r["coop"] for r in rows}) == 2764
    assert sum(int(r["ned_pixels"]) == 1296 for r in rows) == 2757
    assert all(
        abs(float(r["reported_m"]) - float(r["elevation"]) * 0.3048) < 1e-9
        for r in rows
    )
    assert all(
        stations[k]["fold"] == "fit"
        for k in ("id106388.par", "ca046006.par", "ut422852.par")
    )
    assert len(read("epochs.csv")) == 19555
    assert len(read("normal_files.csv")) == 84
    assert len(read("normal_inputs.csv")) == 2765 * 7
    assert len(read("grid_files.csv")) == 180
    if "prism" in sources:
        files = read("prism_files.csv")
        assert (
            len(files) == 180
            and sum(int(r["cells"]) * int(r["dates"]) for r in files) == 2701 * 10958
        )
    result = {
        "stations": len(stations),
        "roles": Counter(r["role"] for r in rows),
        "min_km": spatial(rows),
        "products": {s: verify_product(s, stations) for s in sources},
    }
    if len(sources) == 4:
        result["intersections"] = joint_check(stations)
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1:] or ["prism", "gridmet", "daymet", "ghcn"])
