"""Validate PRISM Explorer responses and release inventories at native SI resolution."""

import json
from datetime import date

import numpy as np
import pandas as pd
from calendar_check import DATES
from dependencies import FIELDS
from fetch import ROOT, YEARS, conus, digest
from provider._bulk_protocol import parse_release, snap
from stations import write

HEADER = "Name,Longitude,Latitude,Elevation (m),Date,ppt (mm),tmin (degrees C),tmax (degrees C),tdmean (degrees C),vpdmin (hPa),vpdmax (hPa),soltotal (MJ/m^2/day)"


def inventory():
    rows = []
    for field in FIELDS:
        path = ROOT / "releases" / (field + ".json")
        info = parse_release(path.read_bytes(), field, DATES[0], DATES[-1])
        dates = [v[0] for v in info.values()]
        rows.append(
            {
                "field": field,
                "dates": len(info),
                "first_release": min(dates),
                "last_release": max(dates),
                "sha256": digest(path),
            }
        )
    write("prism_releases.csv", rows)


def batch(path, year, cells):
    names = [c.id for c in cells]
    loc = json.loads((path / "request.json").read_bytes())
    assert loc["names"].split("|") == names
    assert (
        loc["interp"] == "0"
        and loc["units"] == "si"
        and loc["stats"].split() == list(FIELDS)
    )
    data = path / "data.csv"
    sha = digest(data)
    assert sha == json.loads((path / "download.json").read_bytes())["sha256"]
    with data.open() as f:
        header = [next(f).strip() for _ in range(11)]
    assert (
        header[1] == f"Locations: {len(names)}"
        and header[3] == "Spatial resolution: 800m"
    )
    assert (
        header[4] == f"Period: {year}-01-01 - {year}-12-31"
        and header[5] == "Dataset: AN91d"
    )
    assert (
        header[6]
        == "PRISM day definition: 24 hours ending at 1200 UTC on the day shown"
    )
    assert header[7] == "Grid Cell Interpolation: Off" and header[10] == HEADER
    df = pd.read_csv(data, skiprows=10, keep_default_na=False)
    dates = [d.isoformat() for d in DATES if d.year == year]
    assert np.array_equal(df.Name, np.repeat(names, len(dates)))
    assert np.array_equal(df.Date, np.tile(dates, len(cells)))
    n = len(cells)
    for i, key in enumerate(["Longitude", "Latitude"]):
        centers = [c.center[i] for c in cells]
        assert np.allclose(
            df[key], np.repeat(centers, len(dates)), atol=0.000051, rtol=0
        )
    elev = df["Elevation (m)"].to_numpy().reshape(n, -1)
    assert (
        np.isfinite(elev).all() and (elev > -999).all() and (elev == elev[:, :1]).all()
    )
    values = (
        df.iloc[:, [5, 6, 7, 11, 8, 9, 10]]
        .to_numpy(float)
        .reshape(n, -1, 7)
        .transpose(0, 2, 1)
    )
    assert np.isfinite(values).all() and (values > -999).all()
    values[:, 5:] *= 100
    receipt = {
        "job": path.name,
        "cells": n,
        "dates": len(dates),
        "sha256": sha,
        "generated": header[8].split(": ", 1)[1],
    }
    return elev[:, 0], values, receipt


def prepare(rows, years=YEARS):
    inventory()
    mapping = {
        i: snap(float(r["longitude"]), float(r["latitude"]))
        for i, r in enumerate(rows)
        if conus(r)
    }
    cells = sorted(set(mapping.values()), key=lambda c: c.id)
    by_cell = {c: [] for c in cells}
    for i, c in mapping.items():
        by_cell[c].append(i)
    geometry, files, arrays = {}, [], []
    (ROOT / "slices").mkdir(exist_ok=True)
    for year in years:
        out = np.full(
            (len(rows), 7, (date(year + 1, 1, 1) - date(year, 1, 1)).days), np.nan
        )
        for start in range(0, len(cells), 500):
            path = ROOT / "prism" / f"{year}-{start}"
            part = cells[start : start + 500]
            z, values, info = batch(path, year, part)
            files.append(info)
            for j, c in enumerate(part):
                for i in by_cell[c]:
                    site = (c.id, *c.center, z[j])
                    assert geometry.setdefault(i, site) == site
                    out[i] = values[j]
        path = ROOT / "slices" / f"prism_{year}.npy"
        np.save(path, out)
        arrays.append(np.load(path, mmap_mode="r"))
        print(year, flush=True)
    if years == YEARS:
        write("prism_files.csv", files)
    return geometry, arrays
