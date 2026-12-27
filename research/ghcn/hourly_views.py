"""Create a small local DuckDB catalog over native station-year files."""

import argparse
import hashlib
from pathlib import Path

import duckdb

from .hourly_source import ROOT


def create(root):
    root = root.resolve()
    path = root / "ghcnh-us.duckdb"
    temp = path.with_suffix(".building")
    if temp.exists():
        raise FileExistsError(temp)

    def literal(p):
        return "'" + str(p).replace("'", "''") + "'"

    with duckdb.connect(str(temp)) as db:
        db.execute(
            "create table inventory as select * from read_csv_auto(?)",
            [str(root / "manifest.csv")],
        )
        db.execute(
            "create table provenance as select ? as manifest_sha256",
            [hashlib.sha256((root / "manifest.csv").read_bytes()).hexdigest()],
        )
        db.execute(
            """create table stations as select substr(line,1,11) as station, substr(line,13,8)::double as lat,
            substr(line,22,9)::double as lon, nullif(substr(line,32,6)::double,-999.9) as elevation_m,
            substr(line,39,2) as state, trim(substr(line,42,30)) as name
            from read_csv(?,header=false,delim='\t',columns={'line':'VARCHAR'},quote='')
            where starts_with(line,'US')""",
            [str(root / "ghcnh-station-list.txt")],
        )
        db.execute(f"""create view cached as select parse_filename(file) as basename,
                    file from glob({literal(root / "parquet/*/*.parquet")});
            create view coverage as select year, count(*) as expected, count(file) as downloaded,
                    sum(bytes) as expected_bytes,sum(if(file is null,0,bytes)) as downloaded_bytes
                    from inventory left join cached on parse_filename(key)=basename group by year;
            create view reports as select * from read_parquet({literal(root / "parquet/*/*.parquet")},filename=true)""")
        print(
            db.execute("select sum(expected),sum(downloaded) from coverage").fetchone()
        )
    temp.replace(path)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=ROOT)
    create(p.parse_args().root)
