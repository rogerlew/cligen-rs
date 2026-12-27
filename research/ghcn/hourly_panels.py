"""Station-bounded report audit and outage fixtures over all available years."""

import argparse
import csv
from pathlib import Path

import duckdb
import pandas as pd

from .hourly_db import FIELDS, FLAGS, PILOTS
from .hourly_fixture import gaps
from .hourly_source import ROOT
from .hours import interior, normalize


def audit(root, regional):
    with (root / "manifest.csv").open() as f:
        manifest = pd.DataFrame(csv.DictReader(f))
    if regional:
        manifest = manifest[manifest.station.isin(PILOTS)]
    output = root / ("region" if regional else "national")
    output.mkdir(exist_ok=True)
    path = output / "panels.duckdb"
    with duckdb.connect(str(path)) as db:
        db.execute("""set threads=3; set memory_limit='3GB';
          create table if not exists quality(station varchar, element varchar,first_hour timestamp,
          last_hour timestamp, span_hours int, valid_hours int, max_gap int, long_gap_hours int, eligible bool);
          create table if not exists gaps(station varchar,element varchar, first_hour timestamp,
          last_hour timestamp, n_hours int);
          create table if not exists panels(station varchar,element varchar,first_hour timestamp, vals double[]);
          create table if not exists processed(station varchar primary key);
          create or replace view targets as select station,max(first_hour) as first_hour,min(last_hour) as last_hour
            from quality where element in ('temperature','precipitation') group by station having
            count(*)=2 and bool_and(eligible) and date_diff('hour',max(first_hour),min(last_hour))+1>=87660""")
        done = {r[0] for r in db.execute("select station from processed").fetchall()}
        for sid, rows in manifest.groupby("station", sort=True):
            if sid in done:
                continue
            files = [
                root / "parquet" / r.year / Path(r.key).name for r in rows.itertuples()
            ]
            if any(not p.exists() for p in files):
                continue
            db.execute("begin")
            for key in FIELDS:
                cols = ",".join(key + suffix for suffix in FLAGS)
                data = db.execute(
                    f"""select date::timestamp as ts,{cols} from read_parquet(?)
                    where {key} is not null order by ts""",
                    [[str(p) for p in files]],
                ).fetchdf()
                if data.empty:
                    continue
                v = interior(normalize(data, key))
                if v.empty:
                    continue
                holes = gaps(v)
                size = holes[:, 1] - holes[:, 0]
                longest = int(size.max(initial=0))
                count = int(v.count())
                long_hours = int(size[size >= 720].sum())
                eligible = (
                    count >= 87660
                    and count >= 0.9 * len(v)
                    and longest <= 2160
                    and long_hours <= 0.05 * len(v)
                )
                db.execute(
                    "insert into quality values (?,?,?,?,?,?,?,?,?)",
                    [
                        sid,
                        key,
                        v.index[0].to_pydatetime(),
                        v.index[-1].to_pydatetime(),
                        len(v),
                        count,
                        longest,
                        long_hours,
                        eligible,
                    ],
                )
                if len(holes):
                    windows = pd.DataFrame(  # noqa: F841 - DuckDB replacement scan
                        {
                            "first_hour": v.index[holes[:, 0]],
                            "last_hour": v.index[holes[:, 1] - 1],
                            "n_hours": size,
                        }
                    )
                    db.execute("insert into gaps select ?,?,* from windows", [sid, key])
                if eligible:
                    arr = pd.DataFrame({"value": v.to_numpy()})  # noqa: F841 - DuckDB replacement scan
                    db.execute(
                        "insert into panels select ?,?,?,list(value order by ordinal) from (select value,row_number() over () as ordinal from arr)",
                        [sid, key, v.index[0].to_pydatetime()],
                    )
            db.execute("insert into processed values (?)", [sid])
            db.execute("commit")
            print(sid, flush=True)
        print(
            db.execute("select count(*) from processed").fetchone(),
            "of",
            manifest.station.nunique(),
        )


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    p.add_argument("--regional", action="store_true")
    audit(**vars(p.parse_args()))
