"""Check that streaming does not change station masks or accepted endpoints."""

import duckdb
import numpy as np
import pandas as pd

from .hourly_fixture import gaps
from .hourly_holdout import blocked, build


def test_station_holdout_stream(tmp_path):
    # Six records for one site span two Arrow batches. A second site starts later.
    index = pd.date_range("2020-02-27", periods=1234, freq="h")
    y = np.arange(len(index), dtype=float)
    y[52:65] = np.nan
    with duckdb.connect(str(tmp_path / "panels.duckdb")) as db:
        db.execute(
            "create table panels(station varchar,element varchar,first_hour timestamp,vals double[])"
        )
        for sid, offset in [("A", 0), ("B", 19)]:
            for i in reversed(range(6)):
                start = offset + i
                db.execute(
                    "insert into panels values(?,?,?,?)",
                    [
                        sid,
                        str(i),
                        index[start].to_pydatetime(),
                        [None if np.isnan(x) else x for x in y[start:]],
                    ],
                )
    build(tmp_path, True)
    with (
        duckdb.connect(str(tmp_path / "masked.duckdb"), read_only=True) as inputs,
        duckdb.connect(str(tmp_path / "development.duckdb"), read_only=True) as dev,
    ):
        for sid, offset in [("A", 0), ("B", 19)]:
            clock = index[offset:]
            data = np.tile(y[offset:, None], (1, 6))
            for i in range(6):
                data[:i, i] = np.nan
            hidden = blocked(clock, data, sid)
            expected = [
                (clock[a], b - a)
                for a, b in gaps(pd.Series(np.where(hidden, np.nan, 0)))
            ]
            assert (
                expected
                and inputs.execute(
                    "select start_hour,hours from blocks where station=? order by 1",
                    [sid],
                ).fetchall()
                == expected
            )
            for i in range(6):
                row = inputs.execute(
                    "select first_hour,vals from inputs where station=? and element=?",
                    [sid, str(i)],
                ).fetchone()
                assert row[0] == clock[i]
                vals = np.asarray(row[1], dtype=float)
                np.testing.assert_equal(vals, np.where(hidden, np.nan, data[:, i])[i:])
                actual = dev.execute(
                    "select utc,actual from answers where station=? and element=? order by 1",
                    [sid, str(i)],
                ).fetchall()
                assert actual == [
                    (clock[j], data[j, i])
                    for j in np.flatnonzero(hidden & np.isfinite(data[:, i]))
                ]
