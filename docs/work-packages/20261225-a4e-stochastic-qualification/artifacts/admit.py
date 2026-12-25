"""Read only approved PRISM grid rows and sealed .7 release evidence."""

import csv
import json
import sys
from datetime import UTC, datetime, timedelta, timezone

import numpy as np
import pyarrow.parquet as pq
from common import KEYS, ROOT, STAGE, WP, B, R, X, digest, read, save, sha, station

sys.path[:0] = [str(ROOT / "tools/us2027_b310"), str(ROOT / "tools/us2027_b6"), str(B)]
import calendar_window as cal
import project
from preflight import coverage, normalize

B12 = WP / "20261224-us-2027-b1-b2/artifacts"
DEW = WP / "20261225-us-2027-dew-point/artifacts"
HEADER = "Name,Longitude,Latitude,Elevation (m),Date,ppt (mm),tmin (degrees C),tmax (degrees C),tdmean (degrees C),vpdmin (hPa),vpdmax (hPa),soltotal (MJ/m^2/day)"


def lookup(file, key):
    with file.open() as f:
        return {r[key]: r for r in csv.DictReader(f)}


def lineage(i):
    key = KEYS[i]
    identity, par, doc = project.selection(STAGE, STAGE.name, key)
    assert digest(STAGE.with_suffix(".7.tar.gz")) == identity["archive"]
    assert digest(X / "station-cligen") == identity["binary"]
    assert digest(STAGE / "SOURCES.md") == identity["sources"]
    science = STAGE.parents[1] / "one/science"
    assert digest(science / "parameters.parquet") == identity["recipe"]["parameters"]
    assert (
        digest(science / "locations.json")
        == read(DEW / "inputs.json")["reviewed_locations"]
    )
    assert key not in read(science / "locations.json")  # no relocation
    source = lookup(B12 / "stations.csv", "par")[key]
    loc = json.loads(doc)["parameters"]["location"]
    assert (loc["latitude"], loc["longitude"], loc["elevation"]) == tuple(
        float(source[k]) for k in ("latitude", "longitude", "elevation")
    )
    units = json.loads(doc)["units"]
    assert [
        units[k]
        for k in ("temperature", "elevation", "solar_radiation", "precipitation_depth")
    ] == ["degree_fahrenheit", "foot", "langley_per_day", "inch"]
    if i < 3:
        old = (ROOT / read(B / "pilot.json")["sites"][i]["station"]).read_bytes()
    else:
        old = (R / "B12-1/us" / key).read_bytes()
    assert sha(old) == source["par_sha256"]
    a, b = old.splitlines(), par.splitlines()
    assert a[:3] + [a[14]] + a[16:] == b[:3] + [b[14]] + b[16:]
    fields = pq.read_table(
        science / "parameters.parquet", filters=[("par", "=", key)]
    ).to_pylist()
    assert len(fields) == 144 and all(
        f["direct"] == (2 if f["field"] in ("ww", "dew") else 3) for f in fields
    )
    for f in fields:
        if f["field"] in ("tmin", "tmax", "solar", "dew"):
            j = {"tmin": 0, "tmax": 1, "solar": 3, "dew": 4}[f["field"]]
            assert (
                abs(station(i)[f["month"] - 1, j] - f["final_value"])
                <= identity["max_roundtrip_error"][f["field"]] + 1e-10
            )
    return {
        "location": loc,
        "grids": {
            k: lookup(B12 / (k + "_support.csv"), "par")[key]["cell"]
            for k in ["prism", "gridmet", "daymet"]
        },
        "legacy": source["par_sha256"],
        "role": source["role"],
        "par": sha(par),
        "document": sha(doc),
        "months_lt30": [
            [f["field"], f["month"], f["years"]] for f in fields if f["years"] < 30
        ],
    }


def screen(row):
    rain, lo, hi, s, td, a, b = row
    assert (
        np.isfinite(row).all() and min(lo, hi, td) > -237.3 and min(rain, s, a, b) >= 0
    )
    if lo > hi or a > b:
        return None
    return normalize("prism", row)


def fixtures():
    cal.preflight()
    assert screen([0.001, -5, 0, 4, -2, 0, 2]) == (0.001, -5, 0, 4, -2, 0, 200)
    assert screen([0, 1, 0, 1, 2, 0, 1]) is screen([0, 0, 1, 1, 2, 1, 0]) is None
    assert abs((32 - 32) * 5 / 9) == 0 and 100 * 0.04184 == 4.184
    local = datetime(2024, 12, 31, 23, tzinfo=timezone(timedelta(hours=-8)))
    assert local.astimezone(UTC) == datetime(2025, 1, 1, 7, tzinfo=UTC)


def extract(i, geometry, files):
    cell = geometry["cell"]
    dates, rows, rejected = [], [], {}
    for year in range(1996, 2026):
        label = f"{year}-{[2000, 1000, 0, 0][i]}"
        folder = R / ("B12-1" if year < 2021 else "B310-1") / "prism" / label
        req = read(folder / "request.json")
        assert (
            cell in req["names"].split("|")
            and req["interp"] == "0"
            and req["units"] == "si"
        )
        path = folder / "data.csv"
        assert digest(path) == files[label] == read(folder / "download.json")["sha256"]
        with path.open() as f:
            header = [next(f).strip() for _ in range(11)]
            assert (
                header[3:8]
                == [
                    "Spatial resolution: 800m",
                    f"Period: {year}-01-01 - {year}-12-31",
                    "Dataset: AN91d",
                    "PRISM day definition: 24 hours ending at 1200 UTC on the day shown",
                    "Grid Cell Interpolation: Off",
                ]
                and header[10] == HEADER
            )
            for line in f:
                if not line.startswith(cell + ","):
                    continue
                _, lon, lat, z, dt, *raw = line.strip().split(",")
                for value, name in zip((lon, lat, z), ("lon", "lat", "elevation_m")):
                    assert abs(float(value) - float(geometry[name])) <= 0.000051
                day = cal.date.fromisoformat(dt)
                assert day.year == year
                data = list(map(float, raw))
                v = screen([data[j] for j in (0, 1, 2, 6, 3, 4, 5)])
                if v is None:
                    rejected[dt] = "temperature" if data[1] > data[2] else "vpd"
                dates.append(day)
                rows.append(v)
    counts = coverage(cal.START, cal.STOP, dates, [v is not None for v in rows])
    out = X / "inputs" / str(i)
    save(out, [[str(day), v] for day, v in zip(dates, rows, strict=True)])
    return {
        "observed": [len(rows)] * 7,
        "joint": counts[1],
        "pairs": counts[2],
        "months": counts[3],
        "years": counts[4],
        "rejected": rejected,
        "normalized": digest(out),
        "grid": geometry,
    }


if __name__ == "__main__":
    fixtures()
    sites = [lineage(i) for i in range(4)]
    files = {k: v["sha256"] for k, v in lookup(B12 / "prism_files.csv", "job").items()}
    tail = R / "B310-1/prism.json"
    assert digest(tail) == read(DEW / "inputs.json")["prism"]["input_manifest"]
    files.update(read(tail))
    (X / "inputs").mkdir()
    grid = lookup(B12 / "prism_support.csv", "par")
    for i, key in enumerate(KEYS):
        sites[i].update(extract(i, grid[key], files))
    save(
        X / "admission.json",
        {
            "sites": sites,
            "calendar": cal.preflight(),
            "files": {
                k: v
                for k, v in files.items()
                if k[:4].isdigit()
                and int(k[:4]) >= 1996
                and int(k.split("-")[1]) in (0, 1000, 2000)
            },
        },
    )
