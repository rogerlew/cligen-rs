"""Catalog NOAA GHCN-Hourly US Parquet objects with a stable per-file receipt."""

import argparse
import csv
import hashlib
import re
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from xml.etree import ElementTree as ET

import requests

BASE = "https://www.ncei.noaa.gov/oa/global-historical-climatology-network/"
LOCAL = threading.local()
ROOT = Path("docs/work-packages/20261226-ghcn/raw/hourly")


def get(key="", **params):
    if not hasattr(LOCAL, "session"):
        LOCAL.session = requests.Session()
    for attempt in range(6):
        try:
            r = LOCAL.session.get(BASE + key, params=params, timeout=(10, 90))
            r.raise_for_status()
            return r.content
        except requests.RequestException:
            if attempt == 5:
                raise
            time.sleep(2**attempt)


def list_year(year):
    prefix = f"hourly/access/by-year/{year}/parquet/GHCNh_US"
    args = {"list-type": "2", "prefix": prefix}
    rows = []
    while True:
        root = ET.fromstring(get(**args))
        for obj in root.findall("{*}Contents"):
            key = obj.findtext("{*}Key")
            m = re.fullmatch(
                re.escape(prefix) + r"([^/]{9})_" + str(year) + r"\.parquet", key
            )
            if not m:
                raise ValueError(key)
            rows.append(
                (
                    year,
                    "US" + m[1],
                    int(obj.findtext("{*}Size")),
                    obj.findtext("{*}ETag").strip('"'),
                    key,
                )
            )
        if root.findtext("{*}IsTruncated") == "false":
            break
        token = root.findtext("{*}NextContinuationToken")
        if not token or token == args.get("continuation-token"):
            raise ValueError("pagination failure")
        args["continuation-token"] = token
    if not rows or len(rows) != len({r[1] for r in rows}):
        raise ValueError(year)
    print(year, len(rows), sum(r[2] for r in rows), flush=True)
    return sorted(rows)


def catalog(folder):
    folder.mkdir(exist_ok=True, parents=True)
    if (folder / "manifest.csv").exists() or (folder / "parquet").exists():
        raise FileExistsError(
            "reuse the retained manifest or choose a fresh root for another NOAA release"
        )
    (folder / "ghcnh-station-list.txt").write_bytes(
        get("hourly/doc/ghcnh-station-list.txt")
    )
    with ThreadPoolExecutor(4) as pool, (folder / "manifest.csv.part").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["year", "station", "bytes", "etag", "key"])
        for rows in pool.map(list_year, range(1980, 2026)):
            writer.writerows(rows)
    (folder / "manifest.csv.part").replace(folder / "manifest.csv")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    folder = p.parse_args().root
    catalog(folder)
    print(
        "inventory sha256",
        hashlib.sha256((folder / "manifest.csv").read_bytes()).hexdigest(),
    )
