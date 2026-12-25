"""Re-extract B3.10 grid support for the reviewed US 2015 locations only."""

import csv
import json
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

from acquire import AUDIT, BASE, OUT, PROOF, WORK, fetch
from calendar_window import DATES, preflight

# isort: split
import grid
import terrain

REVIEW = WORK / "20261225-us-2015-elevations/artifacts/offset-review.csv"
TARGET = OUT / "elevations"
YEARS = range(1996, 2026)


def sites():
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    assert (
        fetch.digest(REVIEW)
        == "81d42984f6ee5f4cb586c086673456711f697b8f9ce4ebcf92ddd8cace11ddc8"
    )
    with REVIEW.open() as handle:
        return [
            {
                "par": r["par"],
                "latitude": float(r["new_lat"]),
                "longitude": float(r["new_lon"]),
                "elevation": int(r["new_ft"]),
            }
            for r in csv.DictReader(handle)
        ]


def extract(kind):
    rows = sites()
    moved = [r for r in rows if r["par"] in offsets()]
    assert len(moved) == 65
    fetch.ROOT = TARGET
    fetch.YEARS = YEARS
    for sub in ("grid", "slices", "day", "prism", "ned"):
        (TARGET / sub).mkdir(exist_ok=True, parents=True)
    if kind == "day":
        with ThreadPoolExecutor(4) as pool:
            list(pool.map(fetch.get, fetch.jobs("day", moved)))
    elif kind == "prism":
        fetch.prism(moved)
    elif kind == "ned":
        assert (
            fetch.digest(terrain.VRT)
            == json.loads((AUDIT / "sources.json").read_bytes())["ned1/2024/.vrt"]
        )
        terrain.ROOT = TARGET
        with ProcessPoolExecutor(5, initializer=terrain.start) as pool:
            list(pool.map(terrain.extract, rows))
    elif kind == "grid":
        grid.DATES = DATES
        axes = grid.geometry(moved)
        grid.ROOT = TARGET
        jobs = []
        for y in YEARS:
            for v in fetch.GRID[:4]:
                name = f"{v}_{y}.nc"
                f = (BASE if y <= 2020 else OUT) / "grid" / name
                for src in (f, f.with_suffix(".nc.json")):
                    link = TARGET / "grid" / src.name
                    if not link.exists():
                        link.symlink_to(src)
                    assert link.samefile(src)
                jobs.append((y, v, axes))
        with ProcessPoolExecutor(4) as pool:
            for info in pool.map(grid.extract, jobs):
                print(info["file"], flush=True)
    else:
        raise ValueError(kind)


def offsets():
    with REVIEW.open() as handle:
        return {r["par"] for r in csv.DictReader(handle) if r["offset"] == "1"}


if __name__ == "__main__":
    extract(sys.argv[1])
