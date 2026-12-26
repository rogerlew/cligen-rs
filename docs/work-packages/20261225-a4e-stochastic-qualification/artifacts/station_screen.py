"""Audit pinned NOAA metadata only from the campaign root. No weather or mixed outcomes."""

import csv
import hashlib
import json
import math
import sys
from pathlib import Path
from zipfile import ZipFile

B12 = Path.home() / ".local/share/cligen-rs/B12-1"
AUDIT = Path("docs/work-packages/20261224-us-2027-b1-b2/artifacts")
PIN = {
    "isd-history.csv": "1994747ab4af1b97e63adb434b4d0d022f2daee76f0c144ea9ab46be2d906604",
    "isd-inventory.csv": "6cf9dc6438fcc3d889642685dead4e506b06a84d7b91939786c9cb44617d34c8",
    "isd-format-document.pdf": "1be604b08b5f7c2429e6aef178ff8893019c234bc7bc51bfb7ec1e16a6682f04",
    "heads.json": "4da3702810565821a1834e7ca0867e352682951ecbeff270c0ca87a667fc0020",
}
STATION = "72289093136"
YEARS = range(1996, 2026)
KEYS = ["id106388.par", "ca046006.par", "ut422852.par", "ca048758.par"]


def distance(y, x, a=34.23, b=-118.07):
    y, x, a, b = map(math.radians, (y, x, a, b))
    h = (
        math.sin((y - a) / 2) ** 2
        + math.cos(y) * math.cos(a) * math.sin((x - b) / 2) ** 2
    )
    return 12742.0176 * math.asin(math.sqrt(h))


def catalog(folder):
    if not __debug__:
        raise RuntimeError("Assertions required")
    for k, v in PIN.items():
        assert hashlib.sha256((folder / k).read_bytes()).hexdigest() == v
    roles = list(csv.DictReader((AUDIT / "partitions.csv").open()))
    assert [
        sum(r["role"] == k for r in roles) for k in ("calibration", "evaluation")
    ] == [76, 35]
    assert all("USW00093136" not in r["ghcn"] for r in roles)
    assert [(r["role"], r["ghcn"]) for r in roles if r["par"] == KEYS[1]] == [
        ("fit", "USC00046006")
    ]
    inv = {
        int(y): list(map(int, counts))
        for u, w, y, *counts in csv.reader((folder / "isd-inventory.csv").open())
        if u + w == STATION and int(y) in YEARS
    }
    heads = json.loads((folder / "heads.json").read_bytes())
    assert set(heads) == set(map(str, YEARS))
    assert all(heads[str(y)][0] == (200 if y in inv else 404) for y in YEARS)
    assert all(len(c) == 12 and sum(c) > 0 for c in inv.values())
    loc = [
        r
        for r in csv.DictReader((folder / "isd-history.csv").open())
        if r["USAF"] + r["WBAN"] == STATION
    ]
    assert len(loc) == 1 and loc[0]["ICAO"] == "KMWS"
    assert distance(float(loc[0]["LAT"]), float(loc[0]["LON"])) < 1
    assert abs(float(loc[0]["ELEV(M)"]) - 5710 * 0.3048) < 100
    return heads, inv, loc


def screen(folder):
    _, inv, loc = catalog(folder)
    pins = json.loads((AUDIT / "sources.json").read_bytes())
    for f in (
        "mshr_enhanced.txt.zip",
        "MSHR_Enhanced_Table.txt",
        "ghcnd-inventory.txt",
    ):
        assert hashlib.sha256((B12 / f).read_bytes()).hexdigest() == pins[f]
    stations = {
        r["par"]: (float(r["latitude"]), float(r["longitude"]))
        for r in csv.DictReader((AUDIT / "stations.csv").open())
        if r["par"] in KEYS
    }
    nearest = {k: (50.0, "") for k in KEYS}
    matches = []
    with ZipFile(B12 / "mshr_enhanced.txt.zip") as z:
        (member,) = z.namelist()
        with z.open(member) as lines:
            for line in lines:
                if line[21:31].strip() not in (b"MMS", b"GHCNH", b"USAF"):
                    continue
                key = line[1806:1826].strip().decode("ascii")
                if not key or line[32:40] >= b"20260101" or line[41:49] <= b"19960101":
                    continue
                if not line[1299:1319].strip() or not line[1320:1340].strip():
                    continue
                y, x = float(line[1299:1319]), float(line[1320:1340])
                for k, (a, b) in stations.items():
                    if abs(y - a) > 0.7 or abs(x - b) > 1:
                        continue
                    km = distance(y, x, a, b)
                    nearest[k] = min(nearest[k], (km, key))
                    if km < 1:
                        assert k == KEYS[1] and key == "USW00093136"
                        assert line[1030:1050].strip() == b"FEET"
                        assert abs(float(line[989:1029]) - 5710) * 0.3048 < 100
                        matches.append(
                            [
                                line[i - 1 : j].strip().decode("ascii")
                                for i, j in [
                                    (1, 20),
                                    (33, 40),
                                    (42, 49),
                                    (93, 112),
                                    (114, 133),
                                    (990, 1029),
                                    (1300, 1319),
                                    (1321, 1340),
                                    (1416, 1431),
                                    (1807, 1826),
                                ]
                            ]
                        )
    assert len(matches) == 2
    print(
        json.dumps(
            {
                "nearest_km": nearest,
                "colocation": matches,
                "history": loc,
                "counts": inv,
                "total": sum(map(sum, inv.values())),
                "pins": PIN,
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    screen(Path(sys.argv[1]))
