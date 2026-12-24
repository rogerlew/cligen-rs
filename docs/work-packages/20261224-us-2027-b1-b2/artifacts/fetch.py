"""Acquire public source snapshots into a private, resumable working directory."""

import json
import os
import sqlite3
import sys
import tarfile
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import date
from hashlib import sha256
from pathlib import Path

import requests
from calendar_check import check

ROOT = Path(os.environ["B12"])
HERE = Path(__file__).resolve().parent
GRID = ("pr", "tmmn", "tmmx", "srad", "rmin", "rmax")
YEARS = range(1991, 2021)


def digest(path):
    with path.open("rb") as f:
        return sha256(f.read()).hexdigest()


def catalog():
    manifest = json.loads(
        Path("crates/cligen/src/stations/manifests.json").read_bytes()
    )
    spec = next(c for c in manifest["collections"] if c["name"] == "us-2015")
    assert digest(ROOT / "us.tgz") == spec["archive"]["sha256"]
    with tarfile.open(ROOT / "us.tgz") as archive:
        for entry in archive:
            if entry.isfile():
                assert (
                    archive.extractfile(entry).read()
                    == (ROOT / "us" / entry.name).read_bytes()
                )
    with sqlite3.connect(f"file:{ROOT}/us/2015_stations.db?mode=ro", uri=True) as db:
        db.row_factory = sqlite3.Row
        rows = [dict(r) for r in db.execute("select * from stations order by par")]
    assert len(rows) == len({r["par"] for r in rows}) == spec["catalog_rows"]
    return rows


def get(job):
    url, path = job
    receipt = Path(str(path) + ".json")
    if receipt.exists():
        info = json.loads(receipt.read_bytes())
        assert info["url"] == url
        if info["status"] == 200:
            assert digest(path) == info["sha256"]
        return
    for delay in (1, 5, 15):
        try:
            r = requests.get(url, timeout=(15, 120))
            if r.status_code not in (400, 404):
                r.raise_for_status()
            path.write_bytes(r.content)
            receipt.write_text(
                json.dumps(
                    {
                        "url": url,
                        "status": r.status_code,
                        "date": r.headers.get("date"),
                        "modified": r.headers.get("Last-Modified"),
                        "sha256": digest(path),
                        "size": len(r.content),
                    }
                )
            )
            print(path.name, r.status_code, len(r.content), flush=True)
            return
        except requests.RequestException as exc:
            print(path.name, exc, flush=True)
            time.sleep(delay)
    raise RuntimeError(path.name)


def prism(rows):
    from provider import _bulk_transport as rpc
    from provider._bulk_protocol import snap

    rpc.VARIABLES = ("ppt", "tmin", "tmax", "tdmean", "vpdmin", "vpdmax", "soltotal")
    cells = sorted(
        {snap(r["longitude"], r["latitude"]) for r in rows if conus(r)},
        key=lambda c: c.id,
    )
    for year in YEARS:
        for start in range(0, len(cells), 500):
            job = ROOT / "prism" / f"{year}-{start}"
            path = job / "data.csv"
            if path.exists():
                assert (
                    digest(path)
                    == json.loads((job / "download.json").read_bytes())["sha256"]
                )
                continue
            job.mkdir()
            body = rpc.BulkTransport(poll_seconds=3).extract(
                cells[start : start + 500], date(year, 1, 1), date(year, 12, 31), job
            )
            path.write_bytes(body)
            print(job.name, len(body), flush=True)


def conus(r):
    return r["par"][:2] not in ("ak", "pi", "hi", "pr", "vi")


def jobs(source, rows):
    if source == "day":
        years = ",".join(map(str, YEARS))
        for r in rows:
            if r["par"][:2] == "pi":
                continue
            lat, lon = r["latitude"], r["longitude"]
            yield (
                (
                    f"https://daymet.ornl.gov/single-pixel/api/data?lat={lat}&lon={lon}"
                    f"&vars=prcp,tmax,tmin,srad,vp,dayl&years={years}"
                ),
                ROOT / source / f"{lat}_{lon}.csv",
            )
    elif source == "grid":
        for y in YEARS:
            for v in GRID:
                name = f"{v}_{y}.nc"
                yield (
                    "https://www.northwestknowledge.net/metdata/data/" + name,
                    ROOT / source / name,
                )
    elif source == "obs":
        from history import history, identities

        records = history(rows)
        ids = {key for group in records.values() for key in identities(group)}
        for key in sorted(ids):
            yield (
                f"https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/{key}.dly",
                ROOT / source / (key + ".dly"),
            )


if __name__ == "__main__":
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    source = sys.argv[1]
    rows = catalog()
    if source == "prism":
        prism(rows)
    else:
        with ThreadPoolExecutor({"day": 4, "grid": 3, "obs": 3}[source]) as pool:
            list(pool.map(get, dict.fromkeys(jobs(source, rows))))
