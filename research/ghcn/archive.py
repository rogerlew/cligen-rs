"""Ingest U.S. GHCN-Daily records without discarding flags or failed stations."""

import argparse
from itertools import batched
from pathlib import Path

import duckdb
import numpy as np
import pyarrow as pa

from .source import PIN, acquire, us_records

RAW = Path("docs/work-packages/20261226-ghcn/raw")
FIELDS = ("PRCP", "TMIN", "TMAX")
NA = -9999


def calendar_axis(first, last):
    return np.arange(f"{first}-01-01", f"{last + 1}-01-01", dtype="datetime64[D]")


DAYS = calendar_axis(1980, 2025)
MONTHS = np.arange("1980-01", "2026-01", dtype="datetime64[M]")
OFFSETS = (MONTHS.astype("datetime64[D]") - DAYS[0]).astype(int)
LENGTHS = np.diff(np.r_[OFFSETS, len(DAYS)])


def month_number(records):
    year = records[:, 11:15].copy().view("S4").ravel().astype(int)
    month = records[:, 15:17].copy().view("S2").ravel().astype(int)
    if not ((year >= 1980) & (year <= 2025) & (month >= 1) & (month <= 12)).all():
        raise ValueError("invalid monthly key")
    return 12 * (year - 1980) + month - 1


def decode(lines):
    """Return screened monthly values in native tenths. Raw bytes remain authoritative."""
    records = np.asarray(lines, dtype="S269").view("S1").reshape(-1, 269)
    idx = month_number(records)
    cells = records[:, 21:].reshape(-1, 31, 8)
    values = cells[:, :, :5].copy().view("S5").reshape(-1, 31).astype(np.int32)
    if np.any((np.arange(31) >= LENGTHS[idx, None]) & (values != NA)):
        raise ValueError("nonmissing observation outside month")
    pr = records[:, 17:21].copy().view("S4") == b"PRCP"
    reject = (cells[:, :, 6] != b" ") | (
        pr & ((values < 0) | (cells[:, :, 5] == b"P") | (cells[:, :, 5] == b"I"))
    )
    values[reject] = NA
    return values


def support(v):
    valid = np.flatnonzero(v != NA)
    return (int(valid[0]), int(valid[-1])) if valid.size else None


def gap_runs(v):
    """Half-open internal intervals only. An absent element has no fillable days."""
    span = support(v)
    if span is None:
        return np.empty((0, 2), dtype=int)
    a, b = span
    return (
        np.flatnonzero(np.diff((v[a : b + 1] == NA).astype(np.int8))) + a + 1
    ).reshape(-1, 2)


def load_batch(db, paths):
    lines = []
    for path, buf in paths:
        if len(buf) % 270 or not buf.endswith(b"\n"):
            raise ValueError(f"unexpected record width in {path}")
        a = np.frombuffer(buf, dtype="S1").reshape(-1, 270)
        if (a[:, 269] != b"\n").any() or (
            a[:, :11].copy().view("S11") != path.encode()
        ).any():
            raise ValueError(f"bad station ID or separator in {path}")
        years = a[:, 11:15].copy().view("S4").ravel().astype(int)
        lines.append(a[(years >= 1980) & (years <= 2025), :269])
    records = np.concatenate(lines)
    if not len(records):
        return
    idx = month_number(records)
    sids = records[:, :11].copy().view("S11").ravel()
    elem = records[:, 17:21].copy().view("S4").ravel()
    raw = records.view("S269").ravel()
    months = MONTHS[idx].astype("datetime64[D]")
    batch = pa.table(  # noqa: F841 - DuckDB replacement scan
        {
            "station": pa.array(sids, type=pa.string()),
            "month_start": months,
            "element": pa.array(elem, type=pa.string()),
            "line": pa.array(raw, type=pa.string()),
        }
    )
    db.execute("insert into monthly select * from batch")
    core = np.isin(elem, [x.encode() for x in FIELDS])
    if not core.any():
        return
    values = decode(raw[core])
    ids, ix = np.unique(sids[core], return_inverse=True)
    field = np.searchsorted([b"PRCP", b"TMAX", b"TMIN"], elem[core])
    field = np.array([0, 2, 1])[field]
    keys = (ix * 3 + field) * len(MONTHS) + idx[core]
    if len(np.unique(keys)) != len(keys):
        raise ValueError("duplicate core month")
    cube = np.full((len(ids), 3, len(DAYS) + 3), NA, np.int32)
    for n in (28, 29, 30, 31):
        sel = LENGTHS[idx[core]] == n
        day = OFFSETS[idx[core][sel], None] + np.arange(n)
        cube[ix[sel, None], field[sel, None], day] = values[sel, :n]
    cube = cube[:, :, : len(DAYS)]
    bad = (cube[:, 1] > cube[:, 2]) & (cube[:, 2] != NA) & (cube[:, 1] != NA)
    cube[:, 1][bad] = cube[:, 2][bad] = NA
    stats, gaps, series = [], [], []
    for sid, station in zip(ids, cube):
        for key, v in zip(FIELDS, station):
            span = support(v)
            if span is None:
                continue
            a, b = span
            runs = gap_runs(v)
            lengths = runs[:, 1] - runs[:, 0]
            args = (sid.decode(), key)
            stats.append(
                (
                    *args,
                    a,
                    b,
                    b - a + 1,
                    int((v != NA).sum()),
                    len(runs),
                    int(lengths.max(initial=0)),
                    int(lengths[lengths >= 30].sum()),
                )
            )
            gaps.extend((*args, int(x), int(y) - 1, int(y - x)) for x, y in runs)
            series.append(v[a : b + 1])
    if stats:
        summary = pa.Table.from_pylist(
            [
                dict(
                    zip(
                        (
                            "station",
                            "element",
                            "a",
                            "b",
                            "span_days",
                            "valid_days",
                            "n_gaps",
                            "max_gap",
                            "long_gap_days",
                        ),
                        row,
                    )
                )
                for row in stats
            ]
        )
        vectors = summary.append_column(  # noqa: F841 - DuckDB replacement scan
            "vals", pa.array(series, type=pa.list_(pa.int32()))
        )
        db.execute("""insert into series select station, element,
            date '1980-01-01'+a::int, date '1980-01-01'+b::int, span_days,
            valid_days,n_gaps,max_gap,long_gap_days, vals from vectors""")
    if gaps:
        data = pa.table(dict(zip(("station", "element", "a", "b", "n"), zip(*gaps))))  # noqa: F841 - DuckDB replacement scan
        db.execute("""insert into gaps select station,element,
             date '1980-01-01'+a::int,date '1980-01-01'+b::int,n from data""")


def build(root, pin=PIN, fetch=False, new_snapshot=False):
    out = root / "us-1980-2025.duckdb"
    stage = out.with_suffix(".building")
    if out.exists() or stage.exists():
        raise FileExistsError(
            "preserve existing database or explicitly move it before retry"
        )
    hashes = acquire(root, pin, fetch, new_snapshot)
    meta = {
        r[:11]: r
        for r in (root / "ghcnd-stations.txt").read_text().splitlines()
        if r.startswith("US")
    }
    stations, version = [], []
    with duckdb.connect(str(stage)) as db:
        db.execute("set threads=4; set memory_limit='6GB'")
        db.execute("""create table monthly(station varchar, month_start date, element varchar, line varchar);
          create table series(station varchar, element varchar, first_day date, last_day date,
            span_days int, valid_days int, n_gaps int, max_gap int, long_gap_days int, vals int[]);
          create table gaps(station varchar, element varchar, first_day date, last_day date, n int)""")
        for block in batched(us_records(root / "ghcnd_all.tar.gz", version), 160):
            for sid, _ in block:
                r = meta[sid]
                elev = float(r[31:37])
                stations.append(
                    {
                        "station": sid,
                        "name": r[41:71].strip(),
                        "state": r[38:40],
                        "lat": float(r[12:20]),
                        "lon": float(r[21:30]),
                        "elev": None if elev == -999.9 else elev,
                    }
                )
            load_batch(db, block)
            if len(stations) % 1600 == 0:
                print(len(stations), flush=True)
        if not stations:
            raise ValueError("empty US station set")
        metadata = pa.Table.from_pylist(stations)  # noqa: F841 - DuckDB replacement scan
        db.execute("create table stations as select * from metadata")
        db.execute(
            "create table source as select ? as version_text, ? as archive_sha256, ? as metadata_sha256",
            [version[0], hashes["ghcnd_all.tar.gz"], hashes["ghcnd-stations.txt"]],
        )
        db.execute("""create view quality as select * exclude(vals),
          valid_days/span_days as coverage, valid_days >= 3652 and valid_days/span_days >= 0.9
          and max_gap <= 90 and long_gap_days/span_days <= 0.05 as candidate from series;
          create view targets as select station,max(first_day) as first_day,min(last_day) as last_day
          from quality group by station having count(*)=3 and bool_and(candidate)
            and min(last_day)-max(first_day)+1 >= 3652;
          create view daily as select station,element,
            first_day+generate_subscripts(vals,1)::int-1 as obs_date,
            nullif(unnest(vals),-9999)/10.0 as value from series;
          create view par_window as select * from daily
            where obs_date between date '1996-01-01' and date '2025-12-31'""")
        assert not db.execute("""select count(*) from series where len(vals)<>span_days
            or vals[1]=-9999 or vals[-1]=-9999 or span_days<>last_day-first_day+1""").fetchone()[
            0
        ]
        print(db.execute("select count(*) from targets").fetchone(), flush=True)
    stage.rename(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=RAW)
    parser.add_argument("--pin", type=Path, default=PIN)
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--new-snapshot", action="store_true")
    build(**vars(parser.parse_args()))
