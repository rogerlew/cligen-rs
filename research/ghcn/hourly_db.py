"""Stream a pinned US GHCNh object manifest into DuckDB. Resume at file boundaries."""

import argparse
import csv
import hashlib
import io
import re
import shutil
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import duckdb
import pyarrow as pa
import pyarrow.parquet as pq

from .hourly_source import ROOT, get

FIELDS = (
    "temperature",
    "precipitation",
    "dew_point_temperature",
    "relative_humidity",
    "wind_speed",
    "wind_direction",
)
FLAGS = (
    "",
    "_Quality_Code",
    "_Measurement_Code",
    "_Report_Type",
    "_Source_Code",
    "_Source_Station_ID",
)
COLUMNS = ["STATION", "DATE", "LATITUDE", "LONGITUDE", "ELEVATION"] + [
    v + f for v in FIELDS for f in FLAGS
]
PILOTS = (
    "USW00004136",
    "USW00024157",
    "USW00024114",
    "USW00094176",
    "USW00094119",
    "USW00024136",
    "USW00094129",
    "USW00024149",
    "USW00004129",
)


def read(row, root):
    key = row["key"]
    if (
        not re.fullmatch(
            r"hourly/access/by-year/(19[89][0-9]|20[01][0-9]|202[0-5])/parquet/GHCNh_US[^/]{9}_\1\.parquet",
            key,
        )
        or key.split("/")[-1] != f"GHCNh_{row['station']}_{row['year']}.parquet"
    ):
        raise ValueError(key)
    local = root / "parquet" / row["year"] / Path(key).name
    buf = local.read_bytes() if local.exists() else get(key)
    if (
        len(buf) != int(row["bytes"])
        or hashlib.md5(buf, usedforsecurity=False).hexdigest() != row["etag"]
    ):
        raise ValueError("NOAA object changed: " + row["key"])
    tab = pq.ParquetFile(io.BytesIO(buf)).read(columns=COLUMNS, use_threads=False)
    if set(tab.column_names) != set(COLUMNS):
        raise ValueError("schema drift " + row["key"])
    tab = tab.select(COLUMNS)
    return tab, {
        "station": row["station"],
        "yr": int(row["year"]),
        "sha256": hashlib.sha256(buf).hexdigest(),
        "etag": row["etag"],
        "nbytes": len(buf),
        "reports": len(tab),
    }


def build(root, pilot, workers):
    with (root / "manifest.csv").open() as f:
        rows = list(csv.DictReader(f))
    if pilot:
        rows = [
            r for r in rows if r["station"] in PILOTS and 2018 <= int(r["year"]) <= 2022
        ]
    if not rows:
        raise ValueError("empty manifest")
    name = "pilot.duckdb" if pilot else "us-hourly.duckdb"
    with duckdb.connect(str(root / name)) as db, ThreadPoolExecutor(workers) as pool:
        db.execute("""set threads=4;set memory_limit='4GB';
            create table if not exists files(station varchar, yr int, sha256 varchar, etag varchar,
            nbytes bigint, reports bigint, primary key(station,yr))""")
        done = {
            (s, y): e
            for s, y, e in db.execute("select station,yr,etag from files").fetchall()
        }
        manifest = {(r["station"], int(r["year"])): r["etag"] for r in rows}
        if len(manifest) != len(rows) or not done.items() <= manifest.items():
            raise ValueError("manifest mismatch")
        pending = [r for r in rows if (r["station"], int(r["year"])) not in done]
        # Keep only a bounded queue of in-flight files.
        from collections import deque

        work = iter(pending)
        queue = deque()

        def add():
            r = next(work, None)
            if r is not None:
                queue.append(pool.submit(read, r, root))

        for _ in range(workers * 3):
            add()
        for start in range(0, len(pending), 32):
            if shutil.disk_usage(root).free < 20 * 2**30:
                raise OSError("less than 20 GiB free")
            group = []
            for _ in pending[start : start + 32]:
                group.append(queue.popleft().result())
                add()
            chunks, receipts = zip(*group)
            records = pa.concat_tables(chunks)  # noqa: F841 - DuckDB replacement scan
            summary = pa.Table.from_pylist(receipts)  # noqa: F841 - DuckDB replacement scan
            db.execute("begin")
            db.execute("""create temp view batch_data as select STATION as station,
                       DATE::timestamp as ts, * exclude(STATION, DATE) from records""")
            bad = db.execute("""select count(*) from (
                  select station,year(ts) as yr,count(*) as n from batch_data group by all
                  ) full join summary using(station,yr) where n is distinct from reports""").fetchone()[
                0
            ]
            if bad:
                raise ValueError("station/time mismatch")
            db.execute("""create table if not exists observations as select * from batch_data limit 0;
                 insert into observations by name select * from batch_data;
                 insert into files by name select * from summary;
                 drop view batch_data; commit""")
            print(len(done) + start + len(receipts), "/", len(rows), flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    p.add_argument("--pilot", action="store_true")
    p.add_argument("--workers", type=int, default=6)
    build(**vars(p.parse_args()))
