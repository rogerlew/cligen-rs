"""Make the B1 crosswalk and prospective B2 spatial partition without weather values."""

import csv
import math
from collections import Counter, defaultdict
from datetime import datetime
from hashlib import sha256

import numpy as np
from calendar_check import END, START
from fetch import HERE, ROOT, catalog, conus, digest
from history import history, identities, in_period
from pyproj import Transformer
from scipy.spatial import cKDTree
from scipy.spatial.distance import pdist
from terrain import VRT, summary

PILOTS = {"id106388.par", "ca046006.par", "ut422852.par"}
ALBERS = Transformer.from_crs(4326, 5070, always_xy=True)
RADIUS = 6371.0088


def write(name, rows):
    with (HERE / name).open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        w.writeheader()
        w.writerows(rows)


def xyz(lon, lat):
    a, b = np.radians([float(lon), float(lat)])
    return np.array([np.cos(a) * np.cos(b), np.sin(a) * np.cos(b), np.sin(b)])


def arc(chord):
    return 2 * RADIUS * np.arcsin(chord / 2)


def block(r):
    x, y = ALBERS.transform(r["longitude"], r["latitude"])
    return f"{math.floor(x / 400000)}/{math.floor(y / 400000)}"


def partition(rows, points):
    pilot_blocks = {block(r) for r in rows if r["par"] in PILOTS}
    owners, positions = [], []
    for i, r in enumerate(rows):
        r.update(block="", fold="", role="outside")
        if not conus(r):
            continue
        b = block(r)
        token = int(sha256(("B12/" + b).encode()).hexdigest()[:8], 16) % 5
        fold = (
            "fit"
            if b in pilot_blocks
            else ("evaluation", "calibration", "fit", "fit", "fit")[token]
        )
        r.update(block=b, fold=fold, role=fold)
        positions.extend(points[i])
        owners.extend([i] * len(points[i]))
    pairs = cKDTree(positions).query_pairs(2 * math.sin(25 / RADIUS))
    for i, j in pairs:
        a, b = rows[owners[i]], rows[owners[j]]
        if a["fold"] != b["fold"]:
            a["role"] = b["role"] = "buffer"
    for r in rows:
        if r["role"] not in ("outside", "buffer") and r["location"] != "candidate":
            r["role"] = "quarantine"


def header(r):
    path = ROOT / "us" / r["par"]
    name, geo, elev = path.read_bytes().decode("latin1").splitlines()[:3]
    code = f"{int(name[41:43]):02d}{int(name[43:47]):04d}"
    assert name.strip() == r["desc"].strip() and code == r["par"][2:8]
    assert float(geo[33:36]) == r["years"] and float(elev[12:17]) == r["elevation"]
    return {
        "par_sha256": digest(path),
        "coop": code,
        "header_lat": float(geo[6:13]),
        "header_lon": float(geo[19:26]),
        "reported_m": r["elevation"] * 0.3048,
    }


def metadata():
    stations = {}
    for line in (ROOT / "ghcnd-stations.txt").read_text().splitlines():
        z = float(line[31:37])
        stations[line[:11]] = {
            "ghcn_name": line[41:71].strip(),
            "ghcn_lat": float(line[12:20]),
            "ghcn_lon": float(line[21:30]),
            "ghcn_m": None if z == -999.9 else z,
        }
    periods = defaultdict(dict)
    for line in (ROOT / "ghcnd-inventory.txt").read_text().splitlines():
        if line[31:35] in ("TMIN", "TMAX", "PRCP"):
            periods[line[:11]][line[31:35]] = line[36:45].replace(" ", "-")
    return stations, periods


def connected_days(window):
    # Count the union, even when successive agency records overlap.
    end = START
    days = 0
    for h in sorted(window, key=lambda h: h["begin"]):
        if not h["ghcn"]:
            continue
        begin = max(datetime.strptime(h["begin"], "%Y%m%d").date(), end)
        stop = min(datetime.strptime(h["end"], "%Y%m%d").date(), END)
        days += max((stop - begin).days, 0)
        end = max(stop, end)
    return days


def crosswalk():
    rows = catalog()
    records = history(rows)
    stations, periods = metadata()
    count = Counter(r["par"][2:8] for r in rows)
    points, epochs = [], []
    for r in rows:
        r.update(header(r))
        code = r["coop"]
        hs = records[code]
        window = sorted(filter(in_period, hs), key=lambda h: (h["begin"], h["mms"]))
        epochs.extend(dict(par=r["par"], **h) for h in window)
        keys = identities(window) or identities(hs)
        target = xyz(r["longitude"], r["latitude"])
        coords = {(float(h["lon"]), float(h["lat"])) for h in window}
        places = [xyz(*c) for c in sorted(coords)]
        spread = arc(max(pdist(places))) if len(places) > 1 else (0 if places else None)
        site = (
            stations[keys[0]]
            if len(keys) == 1
            else dict.fromkeys(next(iter(stations.values())))
        )
        observed = [xyz(stations[k]["ghcn_lon"], stations[k]["ghcn_lat"]) for k in keys]
        offsets = [arc(np.linalg.norm(p - target)) for p in places]
        offset = max(arc(np.linalg.norm(p - target)) for p in observed)
        points.append([target] + places + observed)
        r.update(
            ghcn="|".join(keys),
            historical_ids="|".join(identities(hs)),
            **site,
            ghcn_max_km=offset,
            homr_aliases=sum(h["via"] == "ghcn" for h in window),
            homr_epochs=len(window),
            homr_link_days=connected_days(window),
            homr_locations=len(coords),
            homr_mms=len({h["mms"] for h in window}),
            homr_span_km=spread,
            homr_min_km=min(offsets, default=None),
            homr_max_km=max(offsets, default=None),
            homr_unlinked=sum(not h["ghcn"] for h in window),
            homr_first=min(h["begin"] for h in hs),
            homr_last=max(h["end"] for h in hs),
        )
        for v in ("PRCP", "TMIN", "TMAX"):
            r[v.lower() + "_inventory"] = "|".join(periods[k].get(v, "-") for k in keys)
        r.update(summary(r))
        flags = []
        if count[code] > 1:
            flags.append("duplicate")
        if (r["header_lat"], r["header_lon"]) != (r["latitude"], r["longitude"]):
            flags.append("header")
        if len(keys) != 1 or r["homr_unlinked"] or r["homr_mms"] > 1:
            flags.append("identity")
        if not coords:
            flags.append("no_epoch")
        if spread and spread >= 1:
            flags.append("shift")
        if offset >= 1 or max(offsets, default=0) >= 1:
            flags.append("offset")
        if r["ned_pixels"] != 1296:
            flags.append("terrain")
        if (
            r["reported_minus_ned_m"] is not None
            and abs(r["reported_minus_ned_m"]) >= 100
        ):
            flags.append("elevation")
        r["location"] = "|".join(flags) or "candidate"
    partition(rows, points)
    return rows, epochs


if __name__ == "__main__":
    import json

    rows, epochs = crosswalk()
    write("stations.csv", rows)
    write("epochs.csv", epochs)
    sources = [
        "us.tgz",
        "ghcnd-stations.txt",
        "ghcnd-inventory.txt",
        "ghcnd-version.txt",
        "readme.txt",
        "mshr_enhanced.txt.zip",
        "MSHR_Enhanced_Table.txt",
        "grid_elev.nc",
    ]
    hashes = {name: digest(ROOT / name) for name in sources}
    hashes["ned1/2024/.vrt"] = digest(VRT)
    (HERE / "sources.json").write_text(json.dumps(hashes, indent=2) + "\n")
    print(Counter(r["role"] for r in rows), len(epochs))
