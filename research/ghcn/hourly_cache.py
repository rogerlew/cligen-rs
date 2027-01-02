"""Retain native NOAA GHCNh Parquet bytes. Recheck files on resume, publish atomically."""

import argparse
import csv
import fcntl
import hashlib
import io
import json
import re
import shutil
import time
from collections import deque
from concurrent.futures import ThreadPoolExecutor
from datetime import UTC, datetime
from pathlib import Path

import pyarrow.parquet as pq

from .hourly_db import PILOTS
from .hourly_source import ROOT, get


def validate(row):
    year, station = row["year"], row["station"]
    if (
        not re.fullmatch("[0-9]{4}", year)
        or not 1980 <= int(year) <= 2025
        or not re.fullmatch(r"US[A-Za-z0-9_-]{9}", station)
    ):
        raise ValueError(row)
    if (
        row["key"]
        != f"hourly/access/by-year/{year}/parquet/GHCNh_{station}_{year}.parquet"
    ):
        raise ValueError(row)


def checked(buf, row):
    if (
        len(buf) != int(row["bytes"])
        or hashlib.md5(buf, usedforsecurity=False).hexdigest() != row["etag"]
    ):
        raise ValueError("content differs from NOAA inventory")
    obj = pq.ParquetFile(io.BytesIO(buf))
    if not {"STATION", "DATE", "temperature", "precipitation"}.issubset(
        obj.schema_arrow.names
    ):
        raise ValueError("invalid GHCNh schema")
    return hashlib.sha256(buf).hexdigest(), obj.metadata.num_rows


def cache(root, row):
    validate(row)
    path = root / "parquet" / row["year"] / Path(row["key"]).name
    if path.exists():
        return checked(path.read_bytes(), row)
    buf = get(row["key"])
    result = checked(buf, row)
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_suffix(".parquet.part")
    part.write_bytes(buf)
    part.replace(path)
    return result


def run(root, workers):
    path = root / "manifest.csv"
    manifest_sha = hashlib.sha256(path.read_bytes()).hexdigest()
    with path.open() as f:
        rows = list(csv.DictReader(f))
    if len(rows) != len({(r["station"], r["year"]) for r in rows}) or {
        int(r["year"]) for r in rows
    } != set(range(1980, 2026)):
        raise ValueError("duplicate keys or missing years")
    for r in rows:
        validate(r)
    rows.sort(key=lambda r: (r["station"] not in PILOTS, r["year"], r["station"]))
    total = sum(int(r["bytes"]) for r in rows)
    done = size = n_reports = 0
    failed = []

    def status(state):
        data = {
            "state": state,
            "utc": datetime.now(UTC).isoformat(),
            "manifest_sha256": manifest_sha,
            "verified": done,
            "files": len(rows),
            "verified_bytes": size,
            "total_bytes": total,
            "rows": n_reports,
            "failures": len(failed),
        }
        tmp = root / "status.json.tmp"
        tmp.write_text(json.dumps(data, indent=2) + "\n")
        tmp.replace(root / "status.json")
        print(data, flush=True)

    status("running")
    with (
        (root / "receipts.csv.part").open("w") as receipt,
        ThreadPoolExecutor(workers) as pool,
    ):
        writer = csv.writer(receipt, lineterminator="\n")
        writer.writerow(["year", "station", "bytes", "sha256", "reports"])
        for attempt in range(3):
            it = iter(rows if attempt == 0 else failed)
            if attempt:
                if not failed:
                    break
                time.sleep(30 * attempt)
                failed = []
            q = deque()

            def submit(it=it, q=q):
                row = next(it, None)
                if row:
                    q.append((row, pool.submit(cache, root, row)))

            for i in range(3 * workers):
                submit()
            while q:
                row, job = q.popleft()
                if done % 128 == 0:
                    receipt.flush()
                    if shutil.disk_usage(root).free < 12 * 2**30:
                        status("paused-low-disk")
                        raise OSError("less than 12 GiB free")
                try:
                    sha, n = job.result()
                except Exception as exc:
                    failed.append(row)
                    print(row["key"], str(exc), flush=True)
                    if len(failed) > 100 and done < 100:
                        status("paused-source-errors")
                        raise
                else:
                    writer.writerow([row["year"], row["station"], row["bytes"], sha, n])
                    done += 1
                    size += int(row["bytes"])
                    n_reports += n
                    if done % 256 == 0 or done == len(PILOTS) * 5:
                        status("running")
                submit()
    if failed or done != len(rows) or size != total:
        status("incomplete")
        raise RuntimeError("failed objects remain; see log and rerun")
    (root / "receipts.csv.part").replace(root / "receipts.csv")
    status("complete")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--workers", type=int, choices=range(1, 13), default=8)
    args = parser.parse_args()
    with (args.root / "download.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run(args.root, args.workers)
