"""Exact same-engine readback for two private B4 builds, including station BLOBs."""

import json
import sys
from pathlib import Path

from verify_archive import connect


def compare(a, b):
    left, one = connect(a)
    right, two = connect(b)
    physical = one.pop("database_sha256") == two.pop("database_sha256")
    assert one == two
    query = "select table_name from information_schema.tables where table_schema='main' and table_type='BASE TABLE' order by table_name"
    names = left.execute(query).fetchall()
    assert names == right.execute(query).fetchall()
    report = {}
    for (table,) in names:
        assert table.isidentifier()
        sql = f"select * from {table} order by rowid"
        count = 0
        if table == "station_documents":
            # Scan payloads in physical order, 64 at a time to bound memory.
            sql = "select * from station_documents"
            q, r = left.execute(sql), right.execute(sql)
            while batch := q.fetchmany(64):
                assert batch == r.fetchmany(64)
                count += len(batch)
            assert not r.fetchone()
        else:
            x = left.execute(sql).fetch_arrow_table()
            y = right.execute(sql).fetch_arrow_table()
            assert x.equals(y), table
            count = len(x)
        report[table] = count
    assert (a / "reports/national.json").read_bytes() == (
        b / "reports/national.json"
    ).read_bytes()
    assert (a / "reports/summary.csv").read_bytes() == (
        b / "reports/summary.csv"
    ).read_bytes()
    print(
        json.dumps(
            {"tables_matched": report, "equal_container_bytes": physical}, indent=2
        )
    )
    left.close()
    right.close()


if __name__ == "__main__":
    compare(Path(sys.argv[1]), Path(sys.argv[2]))
