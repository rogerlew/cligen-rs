"""Physically separate masked inputs, development answers and test answers."""

import argparse
import hashlib
from pathlib import Path

import duckdb
import numpy as np
import pyarrow as pa

from .archive import DAYS, FIELDS, NA, RAW, support

PILOT = "USW00004136"


def number(key):
    return int(hashlib.sha256(key.encode()).hexdigest()[:16], 16)


def role(station, lat, lon):
    if station == PILOT:
        return "dev"
    if number("target:" + station) % 4:
        return "donor"
    return (
        "test"
        if number(f"block:{int(np.floor(lat / 2))}:{int(np.floor(lon / 2))}") % 5 == 0
        else "dev"
    )


def mask(station, x, lengths):
    """Place non-overlapping outages strictly inside common observed bounds."""
    rng = np.random.default_rng(number("mask-v1:" + station))
    spans = [support(v) for v in x]
    hidden = np.zeros_like(x, dtype=bool)
    cases = []
    if None in spans:
        return hidden, cases
    lo, hi = max(a for a, b in spans), min(b for a, b in spans)
    # One panel per four years of common exposure, with a mix of gap types.
    for i in range(max(1, (hi - lo) // 1461)):
        for kind, n in [
            ("joint", 30),
            ("joint", 7),
            ("single", 1),
            ("sampled", int(rng.choice(lengths))),
        ]:
            if hi - lo - 1 < n:
                continue
            keys = [0, 1, 2] if kind == "joint" else [int(rng.integers(3))]
            for start in rng.integers(lo + 1, hi - n + 1, 100):
                end = start + n
                if (
                    hidden[:, start - 1 : end + 1].any()
                    or (x[keys, start:end] == NA).any()
                ):
                    continue
                hidden[keys, start:end] = True
                for k in keys:
                    cases.append((station, FIELDS[k], int(start), int(end - 1), kind))
                break
    return hidden, cases


def insert(con, table, rows):
    if rows:
        batch = pa.Table.from_pylist(rows)  # noqa: F841 - DuckDB replacement scan
        con.execute(f"insert into {table} by name select * from batch")


def build(root):
    files = [root / f"{s}.duckdb" for s in ["features", "dev-truth", "test-truth"]]
    if any(p.exists() or p.with_suffix(".building").exists() for p in files):
        raise FileExistsError("preserve existing fixture first")
    source = duckdb.connect(str(root / "us-1980-2025.duckdb"), read_only=True)
    f, dev, test = [duckdb.connect(str(p.with_suffix(".building"))) for p in files]
    for con in (f, dev, test):
        con.execute("set threads=2; set memory_limit='2GB'")
    groups = {
        s: role(s, lat, lon)
        for s, lat, lon in source.execute(
            "select station,lat,lon from targets join stations using(station)"
        ).fetchall()
    }
    for con in (dev, test):
        con.execute(
            "create table truth(station varchar,element varchar,day_index int,actual double)"
        )
    f.execute("""create table panels(station varchar,element varchar,first_index int,vals int[]);
        create table cases(station varchar, element varchar, start_index int, end_index int, kind varchar)""")
    meta = source.execute("select * from stations").to_arrow_table()  # noqa: F841 - DuckDB replacement scan
    assignment = pa.table({"station": list(groups), "split": list(groups.values())})
    f.execute(
        """create table sites as select * from meta join assignment using(station)"""
    )
    # Estimate the empirical length distribution on donors only.
    source.register("roles", assignment)
    lengths = source.execute("""select n from gaps join roles using(station)
        where split='donor' order by station,element,first_day""").fetchnumpy()["n"]
    result = source.execute("""select station,element,first_day-date '1980-01-01' as ix,vals
            from series join roles using(station) order by station, element""")
    count = 0
    while rows := result.fetchmany(3 * 50):
        inputs, events, answers = [], [], {"dev": [], "test": []}
        for j in range(0, len(rows), 3):
            group = rows[j : j + 3]
            s = group[0][0]
            assert {r[0] for r in group} == {s} and {r[1] for r in group} == set(FIELDS)
            x = np.full((3, len(DAYS)), NA, np.int32)
            for _, k, a, arr in group:
                x[FIELDS.index(k), a : a + len(arr)] = arr
            split = groups[s]
            if split != "donor":
                hidden, cases = mask(s, x, lengths)
                for sid, key, a, b, kind in cases:
                    events.append(
                        {
                            "station": sid,
                            "element": key,
                            "start_index": a,
                            "end_index": b,
                            "kind": kind,
                        }
                    )
                for k, t in zip(*np.where(hidden)):
                    answers[split].append(
                        {
                            "station": s,
                            "element": FIELDS[k],
                            "day_index": int(t),
                            "actual": float(x[k, t]) / 10,
                        }
                    )
                x[hidden] = NA
            for _, key, a, arr in group:
                v = x[FIELDS.index(key), a : a + len(arr)]
                inputs.append(
                    {"station": s, "element": key, "first_index": a, "vals": v}
                )
        insert(f, "panels", inputs)
        insert(f, "cases", events)
        insert(dev, "truth", answers["dev"])
        insert(test, "truth", answers["test"])
        count += len(rows) // 3
        if count % 500 == 0:
            print(count, flush=True)
    source.close()
    for con in (f, dev, test):
        con.close()
    for p in files:
        p.with_suffix(".building").rename(p)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", type=Path, default=RAW)
    build(ap.parse_args().root)
