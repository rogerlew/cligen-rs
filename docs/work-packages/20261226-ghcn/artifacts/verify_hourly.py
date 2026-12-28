"""Audit US GHCNh raw bytes and row group identities without reading answers."""

import csv
import hashlib
import io
import json
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import pyarrow.parquet as pq

from research.ghcn.hourly_db import COLUMNS
from research.ghcn.hourly_source import ROOT

PIN = "272ed20f3dc151f8e11b4abc9ebb7b0f02082fa1472852355bd08678758b4588"


def check(root):
    status = json.loads((root / "status.json").read_text())
    if (
        status["state"] != "complete"
        or hashlib.sha256((root / "manifest.csv").read_bytes()).hexdigest() != PIN
        or status["manifest_sha256"] != PIN
    ):
        raise ValueError("not the completed national snapshot")
    with (root / "receipts.csv").open() as stream:
        receipts = {(r["station"], r["year"]): r for r in csv.DictReader(stream)}
    if len(receipts) != 166575:
        raise ValueError("missing or duplicated receipts")
    report_count = 0
    # Bound native Parquet footer allocations by recycling the worker per batch.
    with (
        (root / "manifest.csv").open() as stream,
        ProcessPoolExecutor(max_workers=1, max_tasks_per_child=1) as pool,
    ):
        batch = []
        for i, row in enumerate(csv.DictReader(stream), 1):
            batch.append((row, receipts.pop((row["station"], row["year"]))))
            if len(batch) == 1600 or not receipts:
                report_count += pool.submit(check_batch, root, batch).result()
                batch = []
                print(i, report_count, flush=True)
    if receipts or report_count != 3690678711:
        raise ValueError("incomplete verification")
    print("verified", i, report_count, flush=True)


def check_batch(root, batch):
    cols = set(COLUMNS)
    report_count = 0
    for row, receipt in batch:
        sid, year = row["station"], row["year"]
        path = root / "parquet" / year / Path(row["key"]).name
        blob = path.read_bytes()
        if (
            len(blob) != int(row["bytes"])
            or row["bytes"] != receipt["bytes"]
            or hashlib.sha256(blob).hexdigest() != receipt["sha256"]
            or hashlib.md5(blob, usedforsecurity=False).hexdigest() != row["etag"]
        ):
            raise ValueError(path)
        meta = pq.read_metadata(io.BytesIO(blob))
        if meta.num_rows != int(receipt["reports"]) or not cols.issubset(
            meta.schema.names
        ):
            raise ValueError(path)
        report_count += meta.num_rows
        for j in range(meta.num_row_groups):
            group = meta.row_group(j)
            st, dt = group.column(0), group.column(2)
            a, b = st.statistics, dt.statistics
            if not (
                st.path_in_schema == "STATION"
                and dt.path_in_schema == "DATE"
                and a
                and b
                and a.null_count == b.null_count == 0
                and a.min == a.max == sid
                and b.min[:4] == b.max[:4] == year
            ):
                raise ValueError(f"unverified station or year in {path}, group {j}")
    return report_count


if __name__ == "__main__":
    check(ROOT)
