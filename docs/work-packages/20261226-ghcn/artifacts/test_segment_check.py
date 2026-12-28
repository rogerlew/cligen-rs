"""Synthetic UTC calendar for the 90-day sensitivity check."""

import duckdb
import pandas as pd
from segment_check import segments


def test_station_windows():
    # Exactly 87,660 hours either side of a 2,161 hour outage.
    first = pd.Timestamp("1980-01-01")
    step = pd.Timedelta(hours=1)
    left = first + 87660 * step
    right = left + 2161 * step
    end = right + 87659 * step
    with duckdb.connect() as db:
        db.execute("""create table quality(station varchar,element varchar,first_hour timestamp,
          last_hour timestamp,valid_hours integer,eligible bool);
          create table gaps(station varchar,element varchar,first_hour timestamp,last_hour timestamp,n_hours integer);
          create table targets(station varchar)""")
        db.execute(
            "insert into quality values ('A','temperature',?,?,175320,false),('A','precipitation',?,?,87660,true)",
            [first, end, right, end],
        )
        db.execute(
            "insert into gaps values ('A','temperature',?,?,2161)", [left, right - step]
        )
        summary = segments(db).set_index("element")
        assert summary.loc["joint", "additional"] == 1
        assert db.execute(
            "select a,b,valid from retained where element='temperature' order by a"
        ).fetchall() == [(first, left - step, 87660), (right, end, 87660)]
