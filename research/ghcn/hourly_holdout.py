"""Sample site outages across screened elements. Separate input and answer files."""

import argparse
from itertools import groupby
from operator import itemgetter
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd

from .fixture import number
from .hourly_db import PILOTS
from .hourly_fixture import gaps
from .hourly_source import ROOT


def blocked(index, values, sid):
    """One set of station outages across channels. Each endpoint stays visible."""
    rng = np.random.default_rng(number("ghcnh-outage-v1:" + sid))
    forbidden = np.zeros(len(index), bool)
    for v in values.T:
        finite = np.flatnonzero(np.isfinite(v))
        if finite.size:
            forbidden[finite[[0, -1]]] = True
    chosen = np.zeros(len(index), bool)
    years = max(1, len(index) // 8766)
    for n, repeats in [(720, 1), (168, 3), (24, 9), (6, 12), (1, 24)]:
        for _ in range(max(1, years * repeats // 4)):
            if n >= len(index):
                continue
            for start in rng.integers(0, len(index) - n + 1, 100):
                stop = start + n
                if (
                    forbidden[start:stop].any()
                    or chosen[max(start - 1, 0) : stop + 1].any()
                ):
                    continue
                if np.isfinite(values[start:stop]).all(axis=0).any():
                    chosen[start:stop] = True
                    break
    return chosen


def records(db):
    # Panel construction appends each station's channels in one transaction.
    # Stream once instead of decompressing a large list column once per station.
    db.execute("set threads=1; set preserve_insertion_order=true")
    batches = db.sql(
        "select station,element,first_hour,vals from panels"
    ).to_arrow_reader(4)
    for batch in batches:
        for station, element, start, values in zip(*batch.columns):
            yield (
                station.as_py(),
                element.as_py(),
                start.as_py(),
                values.values.to_numpy(zero_copy_only=False),
            )


def build(folder, regional):
    outputs = [
        folder / "masked.duckdb",
        folder / "development.duckdb",
        folder / "reserved.duckdb",
    ]
    if any(p.exists() or p.with_suffix(".building").exists() for p in outputs):
        raise FileExistsError("use a new fixture directory")
    with duckdb.connect(str(folder / "panels.duckdb"), read_only=True) as c:
        stations = {
            r[0] for r in c.execute("select distinct station from panels").fetchall()
        }
        if (
            not regional
            and c.execute("select count(*) from processed").fetchone()[0]
            != pd.read_csv(folder.parent / "manifest.csv").station.nunique()
        ):
            raise ValueError("national screening still in progress")
        if not stations:
            raise ValueError("no screened records")
        f, dev, res = [duckdb.connect(str(p.with_suffix(".building"))) for p in outputs]
        f.execute("""create table inputs(station varchar, element varchar, first_hour timestamp,
                   vals double[], role varchar);
                   create table blocks(station varchar, start_hour timestamp, hours int, role varchar)""")
        for db in [dev, res]:
            db.execute(
                "create table answers(station varchar, element varchar, utc timestamp, actual double)"
            )
        pending = stations.copy()
        for sid, series in groupby(records(c), key=itemgetter(0)):
            if sid not in pending:
                raise ValueError("noncontiguous station in panels")
            pending.remove(sid)
            # All early regional data are for development only.
            split = (
                "dev"
                if regional or sid in PILOTS
                else ("test" if number("hour-test:" + sid) % 5 == 0 else "dev")
            )
            data = {}
            for _, key, start, vals in sorted(series, key=itemgetter(1)):
                if key in data:
                    raise ValueError("duplicate panel")
                data[key] = pd.Series(
                    vals,
                    index=pd.date_range(start, periods=len(vals), freq="h"),
                    dtype=float,
                )
            frame = pd.DataFrame(data).asfreq("h")
            hide = blocked(frame.index, frame.to_numpy(), sid)
            starts, ends = gaps(pd.Series(np.where(hide, np.nan, 0))).T
            if len(starts):
                outages = pd.DataFrame(  # noqa: F841 - DuckDB replacement scan
                    {"start_hour": frame.index[starts], "hours": ends - starts}
                )
                f.execute(
                    "insert into blocks select ?, start_hour, hours, ? from outages",
                    [sid, split],
                )
            for key, v in data.items():
                mask = pd.Series(hide, index=frame.index).loc[v.index]
                if mask.iloc[0] or mask.iloc[-1]:
                    raise ValueError("would hide support boundary")
                valid = v[mask & v.notna()]
                truth = pd.DataFrame({"utc": valid.index, "actual": valid.to_numpy()})  # noqa: F841 - DuckDB replacement scan
                (dev if split == "dev" else res).execute(
                    "insert into answers select ?,?,* from truth", [sid, key]
                )
                masked = pd.DataFrame(  # noqa: F841 - DuckDB replacement scan
                    {"pos": np.arange(len(v)), "val": v.mask(mask).to_numpy()}
                )
                f.execute(
                    "insert into inputs select ?,?,?,list(val order by pos),? from masked",
                    [sid, key, v.index[0].to_pydatetime(), split],
                )
            if len(pending) % 100 == 0:
                print("remaining stations", len(pending), flush=True)
        if pending:
            raise ValueError("incomplete panel scan")
        print(
            len(stations),
            "sites",
            dev.execute("select count(*) from answers").fetchone()[0],
            "development cells",
        )
        for db in (f, dev, res):
            db.close()
    for p in outputs:
        p.with_suffix(".building").rename(p)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--regional", action="store_true")
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    build(args.root / ("region" if args.regional else "national"), args.regional)
