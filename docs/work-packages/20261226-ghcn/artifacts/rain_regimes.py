"""Count precipitation reports before screening by calendar year and convention."""

import csv
from pathlib import Path

import duckdb

from research.ghcn.hourly_source import ROOT


def run(root):
    output = root / "national" / "rain-regimes.csv"
    db = duckdb.connect()
    db.execute("set threads=2;set memory_limit='1200MB'")
    with open(root / "manifest.csv") as f:
        rows = list(csv.DictReader(f))
    with output.with_suffix(".part").open("w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            [
                "year",
                "report_group",
                "files_with_reports",
                "reports",
                "zero",
                "positive",
                "negative",
                "peak_mm",
            ]
        )
        for year in sorted({r["year"] for r in rows}):
            paths = [
                str(root / "parquet" / year / Path(r["key"]).name)
                for r in rows
                if r["year"] == year
            ]
            db.execute(
                "create or replace temp table counts(category varchar,files int,n bigint,z bigint,p bigint,neg bigint,peak double)"
            )
            for i in range(0, len(paths), 128):
                db.execute(
                    """insert into counts
                select case
                  when precipitation_source_code='382' and precipitation_measurement_code='Z' then '382_assumed_zero'
                  when precipitation_source_code='382' then '382_other'
                  when precipitation_source_code='345' then '345'
                  when precipitation_report_type in ('FM15','FM16','SA','SAO') then 'airport'
                  else 'other' end as category,
                  count(distinct filename), count(*),countif(precipitation=0),countif(precipitation>0),
                  countif(precipitation<0),max(precipitation)
                from read_parquet(?, filename=true) where precipitation is not null group by 1""",
                    [paths[i : i + 128]],
                )
            data = db.execute(
                "select category,sum(files),sum(n),sum(z),sum(p),sum(neg),round(max(peak),3) from counts group by 1 order by 1"
            ).fetchall()
            for row in data:
                w.writerow([year, *row])
            f.flush()
            print(year, sum(r[2] for r in data), flush=True)
    output.with_suffix(".part").replace(output)


if __name__ == "__main__":
    run(ROOT)
