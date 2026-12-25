"""B3.9 input exposure and Riesel metadata. Read no gauge observations or grid values."""

import csv
import hashlib
import io
import json
import math
import re
import sys
import xml.etree.ElementTree as ET
import zipfile
from collections import Counter
from pathlib import Path

import numpy as np
from bs4 import BeautifulSoup
from netCDF4 import Dataset
from pyproj import Transformer

B12 = Path(__file__).resolve().parents[2] / "20261224-us-2027-b1-b2/artifacts"
ROLES = {"fit": 298, "calibration": 76, "evaluation": 35}
NORMALS = ("norm81", "norm91")
DAYMET = "+proj=lcc +lat_1=25 +lat_2=60 +lat_0=42.5 +lon_0=-100 +datum=WGS84 +units=m"


def sha(b):
    return hashlib.sha256(b).hexdigest()


def dates():
    return [f"{year}{(year - 1991) % 12 + 1:02}15" for year in range(1991, 2021)]


def rows(name):
    with (B12 / (name + ".csv")).open() as f:
        yield from csv.DictReader(f)


def depth_keys(row):
    return {
        (n, row[k])
        for n, k in (("COOP", "coop_at_time"), ("WBAN", "wban"), ("ASOS", "icao"))
        if row[k]
    }


def distance(a, b):
    x, y = map(math.radians, a)
    u, v = map(math.radians, b)
    h = (
        math.sin((y - v) / 2) ** 2
        + math.cos(v) * math.cos(y) * math.sin((x - u) / 2) ** 2
    )
    return 12742.0176 * math.asin(math.sqrt(h))


def roster(data, *, historical=False):
    f = io.StringIO(data.decode("latin1"))
    if "provided input data" not in next(f):
        raise ValueError("wrong inventory")
    table = csv.reader(f)
    if next(table)[:6] not in (
        ["ID", "NAME", "LON", "LAT", "ELEV(m)", "Network"],
        ["Station", "Name", "Longitude", "Latitude", "Elevation(m)", "Network"],
    ):
        raise ValueError("unexpected inventory schema")
    keys = set()
    positions = []
    unkeyed = 0
    for row in table:
        x, y = float(row[2]), float(row[3])
        if not (-180 <= x <= 180 and -90 <= y <= 90):
            raise ValueError("invalid station")
        if historical and len(row) == 5 and not row[0]:
            unkeyed += 1
        elif len(row) == 7 and row[0] and row[5]:
            keys.add((row[5], row[0]))
        else:
            raise ValueError("missing station key")
        positions.append((x, y))
    if not keys:
        raise ValueError("empty inventory")
    return keys, positions, unkeyed


def rain_points(lines):
    for line in lines:
        _, y, x, field, start, end = line.split()
        if field == "PRCP" and int(start) <= 2020 and int(end) >= 1991:
            yield float(x), float(y)


def metadata(root, normals):
    releases = (root / "before.json").read_bytes()
    assert releases == (root / "after.json").read_bytes()
    assert sha(releases) == next(
        r["sha256"] for r in rows("prism_releases") if r["field"] == "ppt"
    )
    published = {d.replace("-", ""): date for d, date, *_ in json.loads(releases)}
    for day in dates():
        with zipfile.ZipFile(root / (day + ".zip")) as z:
            prefix = "prism_ppt_us_30s_" + day
            info = z.read(prefix + ".info.txt")
            assert b"an81/" in info and b"PRISM_DATASET_VERSION: D2" in info
            yield "daily", day, z.read(prefix + ".stn.csv"), sha(info), published[day]
    pins = {r["file"]: r["sha256"] for r in rows("normal_files")}
    for m in range(1, 13):
        with zipfile.ZipFile(root / f"norm{m:02}.zip") as z:
            prefix = f"PRISM_ppt_30yr_normal_1981_2010_800m_{m:02}_bil"
            info = z.read(prefix + ".info.txt")
            assert b"an81/" in info
            yield "norm81", str(m), z.read(prefix + ".stn.csv"), sha(info), None
        p = normals / f"PRISM_ppt_30yr_normal_800mM4_{m:02}_bil.stn.csv"
        data = p.read_bytes()
        assert sha(data) == pins[p.name]
        yield "norm91", str(m), data, None, None


def riesel(root):
    paper = ET.parse(root / "paper.xml")
    assert "10.1002/jeq2.70236" in [n.text for n in paper.findall(".//article-id")]
    labels = (root / "10216.html").read_text().lower()
    assert "69(wxyrd)" in labels and "w9(plots)" in labels
    sites = {}
    for row in paper.find(".//table-wrap").findall(".//tr")[1:]:
        name, lat, lon, _ = [c.text for c in row]
        g = {"WXYRD": "69", "RG PLT": "w9"}.get(name, name.removeprefix("RG").lower())
        point = float(lon.replace("−", "-")), float(lat)
        page = BeautifulSoup((root / (g + ".html")).read_bytes(), "html.parser")
        assert page.title.get_text().lower().split(" :")[0].endswith(" " + g)
        text = " ".join(page.stripped_strings)
        a, b, c, d = map(
            int,
            re.search(
                r"Latitude 31 (\d+) (\d+) Longitude 96 (\d+) (\d+)", text
            ).groups(),
        )
        ars = -(96 + c / 60 + d / 3600), 31 + a / 60 + b / 3600
        linked = {
            int(a.get_text(strip=True))
            for a in page.select("a[href]")
            if re.fullmatch(r"(199\d|20[01]\d|2020)", a.get_text(strip=True))
        }
        assert (g == "84a") == ("inexplicably high" in text)
        sites[name] = {
            "ars": g,
            "point": point,
            "ars_point": ars,
            "offset_m": round(1000 * distance(point, ars), 1),
            "no_year_link": sorted(set(range(1991, 2021)) - linked),
        }
    assert len(sites) == len({s["ars"] for s in sites.values()}) == 15
    return sites


def geometry(path):
    dm = Transformer.from_crs(4326, DAYMET, always_xy=True)
    albers = Transformer.from_crs(4326, 5070, always_xy=True)
    nad = Transformer.from_crs(4326, 4269, always_xy=True, allow_ballpark=False)
    with Dataset(path) as grid:
        lon, lat = (np.array(grid[k][:], dtype=float) for k in ("lon", "lat"))

    def cells(point):
        x, y = dm.transform(*point)
        a, b = albers.transform(*point)
        u, v = nad.transform(*point)
        return {
            "block": f"{math.floor(a / 400000)}/{math.floor(b / 400000)}",
            "daymet": [round((4984000 - y) / 1000), round((x + 4560250) / 1000)],
            "prism": [
                math.floor((49.9374999999995 - v) / 0.008333333333),
                math.floor((u + 125.02083333333351) / 0.008333333333),
            ],
            "gridmet": [
                int(np.argmin(abs(lat - point[1]))),
                int(np.argmin(abs(lon - point[0]))),
            ],
        }

    return cells


def screen(root, b12, normals):
    pins = json.loads((B12 / "sources.json").read_text())
    for path in ("grid_elev.nc", "ghcnd-inventory.txt"):
        assert sha((b12 / path).read_bytes()) == pins[path]
    grid = geometry(b12 / "grid_elev.nc")
    sites = riesel(root)
    role = {r["par"]: r["role"] for r in rows("partitions")}
    assert Counter(role.values()) == ROLES
    stations = {r["par"]: r for r in rows("stations") if r["par"] in role}
    aliases = {p: {("COOP", s["coop"])} for p, s in stations.items()}
    for r in rows("epochs"):
        if r["par"] in role:
            aliases[r["par"]] |= depth_keys(r)
    layers = ["daily", *NORMALS]
    masks = {p: {k: "" for k in layers} for p in role}
    receipts = []
    nearby = {k: set() for k in layers}
    for layer, date, data, info, release in metadata(root, normals):
        keys, coords, unkeyed = roster(data, historical=layer == "norm81")
        nearby[layer].update(
            (x, y) for x, y in coords if -97.5 < x < -96 and 31 < y < 32
        )
        receipts.append(
            {
                "layer": layer,
                "date": date,
                "sha256": sha(data),
                "info": info,
                "release": release,
                "rows": len(coords),
                "unkeyed": unkeyed,
            }
        )
        for p in role:
            masks[p][layer] += str(int(bool(aliases[p] & keys)))
    for r in rows("normal_inputs"):
        if r["par"] in role and r["field"] == "ppt":
            assert masks[r["par"]]["norm91"] == r["months"]
    with (b12 / "ghcnd-inventory.txt").open() as f:
        nearby["ghcn"] = {
            (x, y) for x, y in rain_points(f) if -97.5 < x < -96 and 31 < y < 32
        }
    for which in ROLES:
        nearby[which] = {
            (float(s[lon]), float(s[lat]))
            for s in stations.values()
            if s["role"] == which
            for lon, lat in (("longitude", "latitude"), ("ghcn_lon", "ghcn_lat"))
        }
    for site in sites.values():
        point = site["point"]
        site["cells"] = grid(point)
        site["ars_cells"] = grid(site["ars_point"])
        for name, location in (
            ("nearest_km", point),
            ("ars_nearest_km", site["ars_point"]),
        ):
            site[name] = {
                k: round(min(distance(location, c) for c in positions), 3)
                for k, positions in nearby.items()
            }
            # The box cuts only the four large source inventories. It must contain
            # the complete search circle, even at the furthest nearest point.
            x, y = location
            assert -97 < x < -96.6 and 31.4 < y < 31.6
            assert max(site[name][k] for k in [*layers, "ghcn"]) < 40
    summary = {}
    for which in ROLES:
        group = [masks[p] for p in role if role[p] == which]
        summary[which] = {
            k: dict(sorted(Counter(r[k].count("1") for r in group).items()))
            for k in layers
        }
    return {"summary": summary, "sites": sites, "masks": masks, "receipts": receipts}


if __name__ == "__main__":
    print(
        json.dumps(
            screen(*map(Path, sys.argv[1:])), indent=2, sort_keys=True, allow_nan=False
        )
    )
