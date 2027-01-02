"""Cache the year-end 2024 USGS one arc-second historical tile selection."""

import csv
import fcntl
import hashlib
import json
import shutil
import subprocess
import threading
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import UTC, datetime
from pathlib import Path
from xml.etree import ElementTree as ET

import requests

ROOT = Path(__file__).resolve().parents[1] / "raw/ned1/2024"
S3 = "https://prd-tnm.s3.amazonaws.com/"
PIN = "4ffb87d1a71876c3b9d1ef13c782b3502b2915a897f0ae93edcab34d0099ac81"
LOCAL = threading.local()


def inventory(path):
    """Select the latest USGS filename date through 2024 for each tile."""
    prefix = "StagedProducts/Elevation/1/TIFF/historical/"
    params = {"list-type": 2, "prefix": prefix}
    latest = {}
    with requests.Session() as session:
        while True:
            response = session.get(S3, params=params, timeout=(12, 60))
            response.raise_for_status()
            page = ET.fromstring(response.content)
            for item in page.findall("{*}Contents"):
                key = item.findtext("{*}Key")
                if not key.endswith(".tif"):
                    continue
                tile = Path(key).parent.name
                stamp = datetime.strptime(key[-12:-4], "%Y%m%d")
                if stamp.year > 2024 or (tile in latest and key <= latest[tile][0]):
                    continue
                latest[tile] = (
                    key,
                    item.findtext("{*}Size"),
                    item.findtext("{*}LastModified")[:10],
                    item.findtext("{*}ETag").strip('"'),
                )
            if page.findtext("{*}IsTruncated") == "false":
                break
            params["continuation-token"] = page.findtext("{*}NextContinuationToken")
            if not params["continuation-token"]:
                raise ValueError("incomplete USGS inventory")
    tmp = path.with_suffix(".csv.part")
    with tmp.open("w", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["tile", "key", "bytes", "modified", "etag"])
        for tile in sorted(latest):
            writer.writerow([tile, *latest[tile]])
    if hashlib.sha256(tmp.read_bytes()).hexdigest() != PIN:
        raise ValueError("USGS inventory changed, inspect manifest.csv.part")
    tmp.replace(path)


def download(row):
    path = ROOT / "tiles" / Path(row["key"]).name
    if not hasattr(LOCAL, "client"):
        LOCAL.client = requests.Session()
    for retry in range(6):
        if shutil.disk_usage(ROOT).free < 16 * 2**30:
            raise OSError("less than 16 GiB free")
        existing = path.exists()
        try:
            if existing:
                data = path.read_bytes()
            else:
                response = LOCAL.client.get(
                    S3 + row["key"],
                    headers={"If-Match": '"' + row["etag"] + '"'},
                    timeout=(12, 90),
                )
                response.raise_for_status()
                data = response.content
            if (
                len(data) != int(row["bytes"])
                or hashlib.md5(data, usedforsecurity=False).hexdigest() != row["etag"]
            ):
                raise ValueError("tile differs from inventory")
            if not existing:
                part = path.with_suffix(".tif.part")
                part.write_bytes(data)
                part.replace(path)
            return hashlib.sha256(data).hexdigest()
        except (requests.RequestException, ValueError):
            if existing or retry == 5:
                raise
            time.sleep(2**retry)


def mosaic(rows):
    files = ["tiles/" + Path(row["key"]).name for row in rows]
    (ROOT / "tiles.txt").write_text("\n".join(files) + "\n")
    tmp = ROOT / "building.vrt"
    subprocess.run(
        [
            "gdalbuildvrt",
            "-strict",
            "-overwrite",
            "-tr",
            str(1 / 3600),
            str(1 / 3600),
            "-input_file_list",
            "tiles.txt",
            tmp.name,
        ],
        cwd=ROOT,
        check=True,
    )
    sources = ET.parse(tmp).findall(".//SourceFilename")
    if [s.text for s in sources] != files or any(
        s.get("relativeToVRT") != "1" for s in sources
    ):
        raise ValueError("unexpected mosaic input list")
    tmp.replace(ROOT / "ned1-2024.vrt")


def run():
    path = ROOT / "manifest.csv"
    if not path.exists():
        inventory(path)
    if hashlib.sha256(path.read_bytes()).hexdigest() != PIN:
        raise ValueError("unexpected USGS manifest")
    with path.open() as f:
        rows = list(csv.DictReader(f))
    (ROOT / "tiles").mkdir(exist_ok=True)
    receipts = {}
    size = 0
    errors = {}
    total = sum(int(row["bytes"]) for row in rows)

    def status(state):
        data = {
            "state": state,
            "utc": datetime.now(UTC).isoformat(),
            "manifest_sha256": PIN,
            "verified": len(receipts),
            "files": len(rows),
            "verified_bytes": size,
            "total_bytes": total,
            "failures": len(errors),
            "errors": errors,
        }
        tmp = ROOT / "status.json.tmp"
        tmp.write_text(json.dumps(data, indent=2) + "\n")
        tmp.replace(ROOT / "status.json")
        print(data, flush=True)

    status("running")
    try:
        with ThreadPoolExecutor(6) as pool:
            futures = {pool.submit(download, row): row for row in rows}
            for future in as_completed(futures):
                row = futures[future]
                try:
                    receipts[row["tile"]] = future.result()
                except Exception as exc:
                    errors[row["tile"]] = str(exc)
                    status("running")
                    if (
                        len(errors) >= 20
                        or isinstance(exc, OSError)
                        and not isinstance(exc, requests.RequestException)
                    ):
                        for job in futures:
                            job.cancel()
                        raise
                else:
                    size += int(row["bytes"])
                    if len(receipts) % 10 == 0:
                        status("running")
        if errors or size != total:
            raise RuntimeError("missing tiles")
        (ROOT / "SHA256SUMS").write_text(
            "".join(
                receipts[r["tile"]] + "  tiles/" + Path(r["key"]).name + "\n"
                for r in rows
            )
        )
        status("building-mosaic")
        mosaic(rows)
    except Exception:
        status("incomplete")
        raise
    status("complete")


if __name__ == "__main__":
    ROOT.mkdir(parents=True, exist_ok=True)
    with (ROOT / "download.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run()
