"""Build a portable summary, private chart review or local full site."""

import argparse
import csv
import json
import math
import os
import tarfile
from pathlib import Path
from urllib.parse import urlencode

from agreement import (
    AUDIT,
    B3,
    B4,
    COLLECTION,
    FIELDS,
    PASSES,
    POLICY,
    SOURCES,
    VERSION,
    boundaries,
    encode,
    inputs,
    sha,
    verified,
)
from notebook import (
    DEW,
    LOCATIONS,
    NATIVE,
    POSITIVE,
    PROMOTION,
    UPDATED,
    notebook,
    revisions,
)

STATIC = Path(__file__).resolve().parent / "static"
ASSETS = (
    "states.json",
    "US-Atlas-LICENSE.txt",
    "app.js",
    "atlas.css",
    "map.js",
    "daymet.css",
    "daymet.js",
    "daymet.json",
)


def route(par):
    return "stations/?" + urlencode(
        {"collection": COLLECTION, "version": VERSION, "station": par}
    )


def read(path):
    with path.open() as f:
        return {r["par"]: r for r in csv.DictReader(f)}


def display_value(field, x):
    """Convert printed .par units to the units in FIELDS."""
    if field in ("p_mean", "p_sd"):
        return x * 25.4
    if field in ("tmax", "tmin", "dew"):
        return (x - 32) * 5 / 9
    if field in ("sdmax", "sdmin"):
        return x * 5 / 9
    if field in ("solar", "solar_sd"):
        return x * 0.04184
    return x


def estimates(packages, folder, stations):
    [(version, receipt)] = json.loads((folder / "releases.json").read_bytes()).items()
    archive = verified(packages / (version + ".tar.gz"), receipt["archive"])
    pending = {k: s for k, s in stations.items() if s["normals"] is not None}
    with tarfile.open(archive, "r|gz") as bundle:
        for member in bundle:
            if not member.name.endswith(".par"):
                continue
            station = pending.pop(member.name)
            flags = station["flags"]
            lines = bundle.extractfile(member).read().splitlines()
            values = []
            for field, (_, _, record) in FIELDS.items():
                line = lines[record - 1]
                for j in range(8, 80, 6):
                    values.append(
                        None
                        if flags[len(values)] in "EU"
                        else round(display_value(field, float(line[j : j + 6])), 6)
                    )
            station["estimates"] = values
    assert not pending


def window(folder, packages, normals_folder=None):
    stations = revisions(folder)
    normals = json.loads(
        ((normals_folder or folder) / "station_normals.json").read_bytes()
    )
    assert normals.keys() == {k for k, r in stations.items() if r["grade"] != "U"}
    for key, station in stations.items():
        station["normals"] = normals.get(key)
    if packages:
        estimates(packages, folder, stations)
    return stations


def summary(packages=None):
    inputs()
    receipt = json.loads((B4 / "verification.json").read_bytes())
    for name, h in receipt["reports"].items():
        verified(B4 / name, h)
    stations = read(AUDIT / "stations.csv")
    flags = read(B3 / "flags.csv")
    dispositions = read(B3 / "stations.csv")
    grades = read(B4 / "summary.csv")
    assert len(stations) == 2765 and stations.keys() == flags.keys() == grades.keys()
    support = {k: read(AUDIT / (k + "_support.csv")) for k in SOURCES}
    revision = revisions()
    native = window(NATIVE, packages)
    current = window(DEW, packages, NATIVE)
    previous = window(LOCATIONS, packages)
    reviewed = json.loads((LOCATIONS / "locations.json").read_bytes())
    prior = window(POSITIVE, packages)
    previous_sparse = json.loads((LOCATIONS / "sparse.json").read_bytes())
    current_sparse = json.loads((NATIVE / "sparse.json").read_bytes())
    archived = window(UPDATED, packages)
    sparse = json.loads((POSITIVE / "sparse.json").read_bytes())
    baseline = window(PROMOTION, packages)
    assert current.keys() == baseline.keys() == revision.keys() == stations.keys()
    index = []
    for par, r in sorted(stations.items()):
        g = grades[par]
        place = par[:2].upper()
        name = r["desc"][:40].strip().removesuffix(" " + place).strip()
        item = {
            "key": par,
            "revision": revision[par],
            "current": current[par],
            "native": native[par],
            "baseline": baseline[par],
            "grids": [k for k in SOURCES if support[k][par]["status"] == "sampled"],
            "name": name,
            "state": place,
            "lat": float(r["latitude"]),
            "lon": float(r["longitude"]),
            "warning": r["location"],
            "reason": dispositions[par]["reason"],
            "url": route(par),
            "change": g["change"],
            "height": float(r["reported_m"]),
            "ned": [
                float(r[x]) if r[x] else None
                for x in ("ned_center_m", "ned_min_m", "ned_max_m")
            ],
        }
        for v in PASSES:
            item[v] = {
                "grade": g[v + "_grade"],
                "counts": [int(g[v + "_" + k]) for k in "dneu"],
                "cells": g[v + "_cells"],
                "flags": "".join(flags[par][v + "_" + k] for k in FIELDS),
            }
        if par in sparse:
            item["archive"] = archived[par]
            prior[par]["sparse"] = sparse[par]
        else:
            assert prior[par] == archived[par]
        item["prior"] = prior[par]
        if par in previous_sparse:
            previous[par]["sparse"] = previous_sparse[par]
        if par in current_sparse:
            native[par]["sparse"] = current[par]["sparse"] = current_sparse[par]
        if par in reviewed:
            item["reviewed"] = previous[par]
            loc = reviewed[par]
            native[par]["location"] = current[par]["location"] = previous[par][
                "location"
            ] = {
                "lat": loc["latitude"],
                "lon": loc["longitude"],
                "height": loc["reported_m"],
                "ned": [loc["ned_center_m"], loc["ned_min_m"], loc["ned_max_m"]],
                "warning": loc["location"],
            }
        else:
            assert previous[par] == prior[par]
        index.append(item)
    matched = json.loads((NATIVE / "windows.json").read_bytes())["regions"][
        "All regions"
    ]["all"]
    return {
        "windows": {
            "sites": matched["count"],
            "annual": [row[0] for row in matched["normals"][0]],
        },
        "collection": COLLECTION,
        "version": VERSION,
        "primary": "2027.b6.7",
        "movement": json.loads((PROMOTION / "comparison.json").read_bytes())[
            "stations"
        ],
        "policy": POLICY,
        "full": False,
        "stations": index,
        "national": json.loads((B4 / "national.json").read_bytes()),
        "fields": [[k, *v] for k, v in FIELDS.items()],
        "limits": [boundaries_row[1:] for boundaries_row in boundaries().values()],
    }


def local(out, data, folder):
    from verify_archive import connect

    db, identity = connect(folder)
    checks = json.loads((B4 / "verification.json").read_bytes())
    for key in ("sources_sha256", "documents_sha256"):
        assert identity[key] == checks[key]
    data["full"] = True
    data["identity"] = identity
    (out / "private").mkdir()
    q = db.execute(
        "select par,parameter_sha256,payload from station_documents order by par"
    )
    for i, item in enumerate(data["stations"]):
        key, h, payload = q.fetchone()
        assert item["key"] == key and sha(payload) == h
        item.update(id=i, sha=h)
        (out / "private" / f"{i}.json").write_bytes(payload)
    assert q.fetchone() is None
    db.close()


def file_precipitation(normals, history):
    """Include retained rain only in review, matching seasonalRows in app.js."""
    offsets = {field: i * 12 for i, field in enumerate(FIELDS)}
    days = (31, 28 + 8 / 30, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)
    total = 0
    for i, (rain, *_) in enumerate(normals):
        if rain is None:
            wd = history[offsets["wd"] + i]
            ww = history[offsets["ww"] + i]
            wet = days[i] * wd / (1 - ww + wd)
            rain = wet * history[offsets["p_mean"] + i]
        total += rain
    return total


def comparison_files(data, bundle, disagreement=None):
    """Bind the private monthly lines to the matching station on demand."""
    pin = (NATIVE / "comparisons.sha256").read_text().strip()
    rows = json.loads(verified(bundle, pin).read_bytes())
    if disagreement:
        from disagreement import offsets

        bars, data["agreementRanges"] = offsets(disagreement, data["stations"])
    for index, station in enumerate(data["stations"]):
        if station["current"]["normals"] is None:
            continue
        key = station["key"]
        comparison = rows.pop(key)
        for period in ("current", "native", "reviewed", "prior", "baseline", "archive"):
            if period not in station:
                continue
            window = station[period]
            if any(row[0] is None for row in window["normals"]):
                window["filePrecipMm"] = file_precipitation(
                    window["normals"], comparison["historical"]
                )
        if disagreement:
            comparison["disagreement"] = {
                period: [
                    row if math.isfinite(row[0]) else None
                    for row in matrix[index].tolist()
                ]
                for period, matrix in bars.items()
            }
        payload = encode(comparison)
        station["comparison"] = sha(payload)
        yield f"comparisons/{key}.json", payload
    assert not rows


def shell(h, base):
    html = (
        (STATIC / "index.html")
        .read_text()
        .replace("@BASE@", base)
        .replace("@CATALOG@", h)
    )
    for name in ("atlas.css", "map.js", "app.js"):
        digest = sha((STATIC / name).read_bytes())
        html = html.replace(f'"{name}"', f'"{name}?v={digest}"')
    return html


def main(out, folder=None, packages=None, review=None, disagreement=None):
    os.umask(0o077)
    data = summary(packages)
    if folder or review:
        from archive import private_target

        private_target(out)
        if review:
            (out / "comparisons").mkdir()
            for path, payload in comparison_files(data, review, disagreement):
                (out / path).write_bytes(payload)
        else:
            local(out, data, folder)
    else:
        out.mkdir(exist_ok=False)
    (out / "stations").mkdir()
    raw = encode(data)
    (out / "catalog.json").write_bytes(raw)
    for base, target in (("./", out), ("../", out / "stations")):
        (target / "index.html").write_text(shell(sha(raw), base))
    for asset in ASSETS:
        (out / asset).write_bytes((STATIC / asset).read_bytes())
    for name, content in notebook(sha(raw), packages).items():
        (out / name).write_bytes(content)
    (out / ".nojekyll").touch()


def args():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path)
    private = p.add_mutually_exclusive_group()
    private.add_argument("--local", type=Path, metavar="ARCHIVE_DIRECTORY")
    p.add_argument("--packages", type=Path)
    private.add_argument("--review", type=Path, metavar="PRIVATE_COMPARISONS_JSON")
    p.add_argument("--disagreement", type=Path, metavar="PRIVATE_SCORE_DIRECTORY")
    opts = p.parse_args()
    if opts.disagreement and not opts.review:
        p.error("--disagreement requires --review")
    if opts.review and not opts.packages:
        p.error("--review requires --packages")
    return opts


if __name__ == "__main__":
    a = args()
    main(a.out, a.local, a.packages, a.review, a.disagreement)
