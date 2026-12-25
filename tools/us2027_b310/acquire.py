"""Extend only the three B12 grids using the pinned acquisition protocol."""

import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from calendar_window import ROOT, preflight

HOME = Path.home() / ".local/share/cligen-rs"
BASE = HOME / "B12-1"
OUT = HOME / "B310-1"
WORK = ROOT / "docs/work-packages"
AUDIT = WORK / "20261224-us-2027-b1-b2/artifacts"
PROOF = WORK / "20261224-us-2027-b310/artifacts"
os.environ["B12"] = str(BASE)
sys.path[:0] = [str(BASE), str(AUDIT)]
import fetch


def day_jobs(jobs):
    for url, path in jobs:
        with (BASE / "day" / path.name).open("rb") as f:
            tile = f.read(160)
        if b"Tile: 11392" in tile:
            yield url.removesuffix(",2025"), path.with_suffix(".2021-24.csv")
            yield (
                url.replace("srad,", "").replace("2021,2022,2023,2024,", ""),
                path.with_suffix(".2025.csv"),
            )
        else:
            yield url, path


def run(source):
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    rows = fetch.catalog()
    fetch.ROOT = OUT
    fetch.YEARS = range(2021, 2026)
    if source == "prism":
        fetch.prism(rows)
    elif source in ("day", "grid"):
        jobs = dict.fromkeys(fetch.jobs(source, rows))
        if source == "day":
            jobs = day_jobs(jobs)
        if source == "grid":
            jobs = [
                j
                for j in jobs
                if j[1].stem.split("_")[0] in ("pr", "tmmn", "tmmx", "srad")
            ]
        with ThreadPoolExecutor(4 if source == "day" else 3) as pool:
            list(pool.map(fetch.get, jobs))
    elif source == "releases":
        for field in ("ppt", "tmin", "tmax", "soltotal", "tdmean", "vpdmin", "vpdmax"):
            fetch.get(
                (
                    f"https://services.nacse.org/prism/data/get/releaseDate/us/800m/{field}/20210101/20251231?json=true",
                    OUT / "releases" / (field + ".json"),
                )
            )
    else:
        raise ValueError(source)


if __name__ == "__main__":
    run(sys.argv[1])
