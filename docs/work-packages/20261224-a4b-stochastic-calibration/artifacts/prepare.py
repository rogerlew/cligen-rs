"""A4b-S0 qualification and A4b-X1 exclusion receipts, without fitted statistics."""

from datetime import date
import json
import math
import sys
from hashlib import sha256

import metpy
from metpy.calc import (
    dewpoint_from_relative_humidity,
    dewpoint,
    saturation_vapor_pressure,
)
from metpy.units import units
import netCDF4
import numpy as np

from acquire import BASE, HERE, FIELDS, PILOT, select, snap, inventory
from grid import KEYS, fetch, th
from sample import read, values
from contract import check_td, digest, encode
from preflight import check, coverage, normalize


def raw(file, meta=None):
    info = json.loads((meta or file.with_suffix(".json")).read_bytes())
    check(sha256(file.read_bytes()).hexdigest() == info["sha256"], "source hash")
    return {k: info[k] for k in ("retrieved_utc", "bytes", "sha256", "url")}


def prism(phase, sites, window):
    root = BASE / "prism" / phase / window["role"]
    check(all((root / (f + ".raw")).exists() for f in FIELDS), "missing inventory")
    inventory(root, window)
    sources = {f: raw(root / (f + ".raw")) for f in FIELDS}
    cells = [snap(s["lon"], s["lat"]) for s in sites]
    payload = {c.id: [] for c in cells}
    altitude = {}
    for year in range(int(window["start"][:4]), int(window["end_exclusive"][:4])):
        folder = root / str(year)
        file = folder / "data.csv"
        record = raw(file, folder / "download.json")
        record["url"] = (
            "PRISM Explorer 800m SI daily RPC (temporary link retained privately)"
        )
        record["request"] = json.loads((folder / "request.json").read_bytes())
        sources[str(year)] = record
        for cell, z, rows in read(file, year, cells):
            check(altitude.setdefault(cell.id, z) == z, "changed elevation")
            for r in rows:
                check(len(r) == 12 and -9999 not in values(r), "incomplete PRISM row")
                payload[cell.id].append((r[4], values(r)))
    for s, c in zip(sites, cells, strict=True):
        cell = dict(
            id=c.id,
            center_lon_lat=c.center,
            elevation_m=altitude[c.id],
            crs="EPSG:4269",
            arcsec=30,
        )
        yield (
            s,
            payload[c.id],
            dict(
                cell=cell,
                files=sources,
                header="AN91d",
                release_sample=sha256((HERE / "sample.json").read_bytes()).hexdigest(),
                conversion="Explorer SI printed decimals, hPa x 100",
            ),
        )


def gridmet(site, window):
    check(metpy.__version__ == "1.6.2", "MetPy revision")
    data = fetch(site, window, offline=True)
    folder = BASE / "gridmet" / site["id"] / window["role"]
    sources = {}
    centers = set()
    for key in KEYS:
        field, name, u = th._SERIES[key]
        file = folder / (field + ".nc")
        with netCDF4.Dataset(file) as ds:
            v = ds[name]
            check(
                ds.geospatial_bounds_crs == "EPSG:4326"
                and ds["day"].calendar == "gregorian",
                "grid geometry/calendar",
            )
            centers.add(
                tuple(float(ds[k][th._nearest(ds[k], site[k])]) for k in ("lon", "lat"))
            )
            sources[field] = dict(
                **raw(file),
                version_date=ds.date,
                name=name,
                unit=u,
                scale=float(v.scale_factor),
                offset=float(v.add_offset),
                fill=int(v._FillValue),
            )
    (center,) = centers
    rain, lo, hi, solar, a, b = [np.array(data[k], dtype=np.float64) for k in KEYS]
    lo -= 273.15
    hi -= 273.15
    tmean = units.Quantity((lo + hi) / 2, "degC")
    td = (
        dewpoint_from_relative_humidity(tmean, (a + b) / 2 * units.percent)
        .to("degC")
        .magnitude
    )
    # Independent path through vapor pressure, using dimensionless RH.
    reference = (
        dewpoint(saturation_vapor_pressure(tmean.to("K")) * ((a + b) / 200))
        .to("degC")
        .magnitude
    )
    for x, y in zip(td, reference, strict=True):
        check_td(x, y)
    rows = list(
        zip(
            data["yyyy-mm-dd"],
            np.column_stack([rain, lo, hi, solar, td, a, b]).tolist(),
            strict=True,
        )
    )
    return rows, dict(
        cell=dict(center_lon_lat=center, arcsec=150, crs="EPSG:4326"),
        files=sources,
        metpy=metpy.__version__,
        td_check_max_c=float(abs(td - reference).max()),
        conversion="K minus 273.15, mean T and mean RH to unfloored TD, W/m2 x 0.0864",
    )


def screen(product, v):
    check(all(map(math.isfinite, v)) and v[0] >= 0 and v[3] >= 0, "invalid field")
    check(min(v[1], v[2], v[4]) > -237.3, "pressure domain")
    if product == "prism":
        check(min(v[5:]) >= 0, "negative VPD")
    else:
        check(0 < min(v[5:]) and max(v[5:]) <= 100, "RH domain")
    return [
        name for name, i in [("temperature", 1), ("moisture", 5)] if v[i] > v[i + 1]
    ]


def partition(product, site, window, rows, lineage):
    key = site["id"] + "-" + product
    rejected = {}
    normalized = []
    for day, v in rows:
        failures = screen(product, v)
        if failures:
            rejected[day] = failures
        # Both native adapters require seven present fields for this inventory.
        normalized.append(
            [day, not failures, [True] * 7, None if failures else normalize(product, v)]
        )
    start, end = [date.fromisoformat(window[k]) for k in ("start", "end_exclusive")]
    dates = [date.fromisoformat(d) for d, *_ in normalized]
    flags = [flag for _, flag, *_ in normalized]
    n, joint, pairs, months, years = coverage(start, end, dates, flags)
    check(
        n == window["expected_complete"] == window["axis"]
        and n - joint == len(rejected),
        "counts",
    )
    check(
        pairs
        == window["pairs_if_complete"]
        - len({i for i in range(1, n) if not all(flags[i - 1 : i + 1])}),
        "pair counts",
    )
    blob = b"".join(map(encode, normalized))
    path = BASE / "normalized" / window["role"]
    path.mkdir(parents=True, exist_ok=True)
    (path / (key + ".jsonl")).write_bytes(blob)
    receipt = dict(
        site=site,
        product=product,
        window=window,
        source=PILOT["sources"][product],
        lineage=lineage,
        producer_sha256=sha256((HERE / "prepare.py").read_bytes()).hexdigest(),
        native_reader="wepppy 5cadfcc7e043dbe95c93381aa0b4c00e4d65f077",
        raw_sha256=digest(lineage["files"]),
        normalized_sha256=sha256(blob).hexdigest(),
        mask_sha256=digest(flags),
        axis=n,
        source_eligible=joint,
        missing_by_field=[0] * 7,
        joint=joint,
        pairs=pairs,
        complete_months=months,
        complete_years=years,
        incomplete_months=sorted({d[:7] for d in rejected}),
        incomplete_years=sorted({d[:4] for d in rejected}),
        rejected=rejected,
        S0="HOLD" if rejected else "PASS",
        experiment="A4b-X1",
    )
    print(key, n, joint, pairs, months, years, rejected)
    return key, receipt


def main(phase, role):
    sites, window = select(phase, role)
    result = {}
    for site, rows, info in prism(phase, sites, window):
        key, receipt = partition("prism", site, window, rows, info)
        result[key] = receipt
    for site in sites:
        key, receipt = partition("gridmet", site, window, *gridmet(site, window))
        result[key] = receipt
    file = BASE / (phase + "-" + window["role"] + ".json")
    file.write_text(
        json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    main(*sys.argv[1:])
