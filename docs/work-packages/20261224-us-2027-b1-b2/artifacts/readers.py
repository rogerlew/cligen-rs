"""Daily adapters. All returned values use the Gregorian axis, physical units and explicit masks."""

import json
import re
from datetime import datetime
from io import BytesIO

import numpy as np
from calendar_check import DATES, DAYMET, START
from fetch import ROOT, YEARS, digest
from pyproj import Transformer
from stations import arc, xyz

N = len(DATES)
MONTH = np.array([(d.year - 1991) * 12 + d.month - 1 for d in DATES])
FIRST = np.flatnonzero(np.r_[True, np.diff(MONTH) != 0])
LENGTH = np.diff(np.r_[FIRST, N])
DM_GRID = "+proj=lcc +lat_1=25 +lat_2=60 +lat_0=42.5 +lon_0=-100 +datum=WGS84 +units=m"
FORWARD = Transformer.from_crs(4326, DM_GRID, always_xy=True)
BACK = Transformer.from_crs(DM_GRID, 4326, always_xy=True)
CORE = ("p", "low", "high")


def receipt(path):
    info = json.loads(path.with_suffix(path.suffix + ".json").read_bytes())
    assert digest(path) == info["sha256"]
    return info


def support(r, source, cell, lon, lat, z, status="sampled", sha=""):
    km = (
        arc(np.linalg.norm(xyz(lon, lat) - xyz(r["longitude"], r["latitude"])))
        if lon is not None
        else None
    )
    return {
        "par": r["par"],
        "source": source,
        "cell": cell,
        "lon": lon,
        "lat": lat,
        "elevation_m": z,
        "reported_minus_product_m": None if z is None else float(r["reported_m"]) - z,
        "distance_km": km,
        "status": status,
        "sha256": sha,
    }


def absent(r, source, status="outside", sha=""):
    return support(r, source, "", None, None, None, status, sha)


def daymet(r):
    lat, lon = float(r["latitude"]), float(r["longitude"])
    if r["par"].startswith("pi"):
        return absent(r, "daymet", "location_conflict"), {}
    path = ROOT / "day" / f"{lat}_{lon}.csv"
    info = receipt(path)
    body = path.read_bytes()
    if info["status"] == 400 and b"Daymet Tile was not found" in body:
        return absent(r, "daymet", "no_tile", info["sha256"]), {}
    assert info["status"] == 200
    header = body.decode().split("\n", 7)[:7]
    assert list(map(float, re.findall(r"-?\d+\.?\d*", header[0]))) == [lat, lon]
    x, y = map(float, header[1].split(":")[1].split())
    assert np.allclose([x, y], FORWARD.transform(lon, lat), atol=0.011, rtol=0)
    assert "Version 4 R1" in header[5] and "ORNLDAAC/2129" in header[5]
    assert (
        header[6].strip()
        == "year,yday,dayl (s),prcp (mm/day),srad (W/m^2),tmax (deg c),tmin (deg c),vp (Pa)"
    )
    z = float(header[3].split()[1])
    # The published NA lattice is not assumed to extend into HI or PR tiles.
    tile = int(header[2].split()[1])
    if r["par"][:2] in ("hi", "pr", "vi"):
        cell, clon, clat = f"tile{tile}/query{x}_{y}", None, None
    else:
        col, row = round((x + 4560250) / 1000), round((4984000 - y) / 1000)
        assert 0 <= col < 7814 and 0 <= row < 8075
        cell = f"tile{tile}/r{row}c{col}"
        clon, clat = BACK.transform(col * 1000 - 4560250, 4984000 - row * 1000)
    data = np.loadtxt(BytesIO(body), skiprows=7, delimiter=",")
    assert np.isfinite(data).all() and not (data == -9999).any()
    assert np.array_equal(data[:, 0], np.repeat(list(YEARS), 365))
    assert np.array_equal(data[:, 1], np.tile(np.arange(1, 366), 30))
    full = np.full((8, N), np.nan)
    full[:, DAYMET] = data.T
    _, _, daylight, rain, solar, high, low, vp = full
    assert ((data[:, 2] >= 0) & (data[:, 2] <= 86400)).all()
    return support(r, "daymet", cell, clon, clat, z, sha=info["sha256"]), {
        "p": rain,
        "low": low,
        "high": high,
        "solar": solar * daylight / 1e6,
        "vp": vp,
    }


POINT = {
    b"PRCP": ("p", 10),
    b"TMIN": ("low", 10),
    b"TMAX": ("high", 10),
    b"ADPT": ("td", 10),
    b"RHMN": ("rhmin", 1),
    b"RHMX": ("rhmax", 1),
    b"RHAV": ("rhavg", 1),
    b"AWND": ("wind", 10),
    b"TSUN": ("sun_minutes", 1),
}


def ghcn_field(records, field):
    selected = records[records["element"] == field]
    indices = (
        (selected["year"].astype(int) - 1991) * 12 + selected["month"].astype(int) - 1
    )
    assert len(np.unique(indices)) == len(indices)
    entries = selected["days"]
    valid = np.arange(31)[None, :] < LENGTH[indices, None]
    slots = (FIRST[indices, None] + np.arange(31))[valid]
    values = entries["value"].astype(int)[valid]
    quality = entries["quality"][valid]
    measure = entries["measure"][valid]
    exclude = "ABCEHIP" if field == b"PRCP" else "L"
    reject = np.isin(measure, [k.encode() for k in exclude])
    present = values != -9999
    ok = present & (quality == b" ") & ~reject
    out = np.full(N, np.nan)
    out[slots[ok]] = values[ok] / POINT[field][1]
    flags = np.zeros(N, bool)
    flags[slots[ok]] = measure[ok] == (b"T" if field == b"PRCP" else b"H")
    return (
        out,
        flags,
        int((present & (quality != b" ")).sum()),
        int((present & (quality == b" ") & reject).sum()),
        {
            f"prcp_{k}": int(
                (present & (quality == b" ") & (measure == k.encode())).sum()
            )
            for k in exclude
        }
        if field == b"PRCP"
        else {},
    )


def ghcn(r, key, epochs, meta):
    path = ROOT / "obs" / (key + ".dly")
    info = receipt(path)
    assert info["status"] == 200
    site = meta[key]
    loc = support(
        r,
        "ghcn",
        key,
        site["ghcn_lon"],
        site["ghcn_lat"],
        site["ghcn_m"],
        sha=info["sha256"],
    )
    dtype = np.dtype(
        [
            ("id", "S11"),
            ("year", "S4"),
            ("month", "S2"),
            ("element", "S4"),
            (
                "days",
                [
                    ("value", "S5"),
                    ("measure", "S1"),
                    ("quality", "S1"),
                    ("source", "S1"),
                ],
                31,
            ),
            ("lf", "S1"),
        ]
    )
    records = np.fromfile(path, dtype=dtype)
    assert records.nbytes == path.stat().st_size
    assert (records["lf"] == b"\n").all() and (records["id"] == key.encode()).all()
    assert np.char.isdigit(records["year"]).all()
    records = records[(records["year"] >= b"1991") & (records["year"] <= b"2020")]
    assert np.isin(records["month"], [f"{i:02}".encode() for i in range(1, 13)]).all()
    data, flags, qc = {}, {}, {}
    for field, (v, _) in POINT.items():
        data[v], flags[v], qc[v + "_q"], qc[v + "_measurement"], reasons = ghcn_field(
            records, field
        )
        qc.update(reasons)
    linked = np.zeros(N, bool)
    for h in epochs:
        if h["ghcn"] == key:
            begin, end = [
                (datetime.strptime(h[f], "%Y%m%d").date() - START).days
                for f in ("begin", "end")
            ]
            linked[max(0, begin) : min(end, N)] = True
    return (
        loc,
        data,
        {
            "trace": flags["p"],
            "hourly_low": flags["low"],
            "hourly_high": flags["high"],
            "linked": linked,
        },
        qc,
    )
