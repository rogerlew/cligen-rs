"""A4e-X1 supplementary public NOAA ISD KMWS exposure and preflight. Run from repo root."""

import csv
import hashlib
import json
import os
import re
import sys
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path
from urllib.request import urlopen

import pandas as pd
from station_screen import STATION, catalog, distance

URL = "https://noaa-global-hourly-pds.s3.amazonaws.com"
AXIS = pd.date_range("1996-01-01", "2026-01-01", inclusive="left", freq="h", tz="UTC")
STRICT = {"1", "5"}
GROSS = STRICT | {"0", "4", "9"}


def acquire(folder):
    heads, inv, _ = catalog(folder)
    raw = folder / "raw"
    raw.mkdir(exist_ok=True)
    receipts = {}
    for year in sorted(inv):
        path = raw / f"{year}.csv"
        uri = f"{URL}/{year}/{STATION}.csv"
        if path.exists():
            data = path.read_bytes()
        else:
            with urlopen(uri, timeout=90) as stream:
                assert stream.status == 200 and stream.url == uri
                data = stream.read()
        # Compare size and pinned single-part S3 ETag before parsing or accepting.
        assert [
            200,
            len(data),
            hashlib.md5(data, usedforsecurity=False).hexdigest(),
        ] == heads[str(year)]
        receipts[year] = {
            "url": uri,
            "sha256": hashlib.sha256(data).hexdigest(),
            "size": len(data),
        }
        if not path.exists():
            with path.open("xb") as out:
                out.write(data)
    return receipts, inv


def temperature(s, kind):
    val, flag = s.split(",")
    assert re.fullmatch(r"[+-][0-9]{4}", val) and len(flag) == 1
    x = int(val)
    bottom, top = {"TMP": (-932, 618), "DEW": (-982, 368)}[kind]
    return (x if bottom <= x <= top else None), flag


def rain(row):
    for idx in range(1, 5):
        data = row.get(f"AA{idx}")
        if data:
            duration, depth, condition, quality = data.split(",")
            if (
                duration == "01"
                and 0 <= int(depth) < 9999
                and condition in ("2", "9")
                and quality in STRICT
            ):
                yield condition == "2"


def earliest(items):
    first = min(items)[0]
    candidates = {value for when, value in items if when == first}
    if len(candidates) == 1:
        return candidates.pop()
    return None  # Conflicting timestamp at first eligible report masks this bin.


def fixtures():
    assert len(AXIS) == 262992 and len(AXIS[::24]) == 10958
    assert (
        str(AXIS[0]) == "1996-01-01 00:00:00+00:00"
        and str(AXIS[-1]) == "2025-12-31 23:00:00+00:00"
    )
    assert len(AXIS[AXIS.dayofyear == 366]) == 8 * 24
    assert earliest([(54, (120, 110)), (15, (125, 120))]) == (125, 120)
    assert earliest([(8, (80, 10)), (8, (90, 10))]) is None
    assert temperature("+9999,5", "TMP") == (None, "5")
    assert temperature("-0150,1", "DEW") == (-150, "1")
    assert list(rain({"AA1": "01,0000,2,5", "AA2": "03,0020,9,1"})) == [True]


def counts(mask):
    assert len(mask) == len(AXIS)
    by_day = mask.resample("D").sum().eq(24)
    months = by_day.groupby([by_day.index.year, by_day.index.month]).all()
    years = by_day.groupby(by_day.index.year).all()
    assert len(months) == 360 and len(years) == 30
    return {
        "hours": int(mask.sum()),
        "pairs": int((mask & mask.shift(fill_value=False)).sum()),
        "days": int(by_day.sum()),
        "day_pairs": int((by_day & by_day.shift(fill_value=False)).sum()),
        "months": int(months.sum()),
        "years": int(years.sum()),
        "mask_sha256": hashlib.sha256(mask.to_numpy().tobytes()).hexdigest(),
    }


def preflight(folder, output):
    fixtures()
    receipts, inv = acquire(folder)
    quality, locations, excluded, present = (Counter() for _ in range(4))
    sets = {
        k: set() for k in ["reports", "tmp", "dew", "gross_pair", "precip", "trace"]
    }
    bins = defaultdict(list)
    mismatches = {}
    for year, expected in sorted(inv.items()):
        actual = [0] * 12
        with (folder / "raw" / f"{year}.csv").open(newline="") as file:
            records = csv.DictReader(file)
            extras = [
                k
                for k in records.fieldnames
                if k.startswith(("GH", "GM", "GN", "GO", "GP", "AT", "AW", "MW"))
            ]
            for row in records:
                assert row["STATION"] == STATION and None not in row
                dt = datetime.fromisoformat(row["DATE"])
                assert dt.year == year and dt.tzinfo is None
                actual[dt.month - 1] += 1
                hour = dt.replace(minute=0, second=0, microsecond=0)
                site = row["LATITUDE"], row["LONGITUDE"], row["ELEVATION"]
                locations[",".join(site)] += 1
                if (
                    not all(site)
                    or distance(float(site[0]), float(site[1])) >= 1
                    or abs(float(site[2]) - 5710 * 0.3048) >= 100
                ):
                    excluded["geometry"] += 1
                    continue
                assert row["SOURCE"] != "I"
                sets["reports"].add(hour)
                present.update(k for k in extras if row[k])
                for trace in rain(row):
                    sets["precip"].add(hour)
                    if trace:
                        sets["trace"].add(hour)
                (t, tflag), (d, dflag) = [
                    temperature(row[k], k) for k in ("TMP", "DEW")
                ]
                quality.update(("TMP_" + tflag, "DEW_" + dflag))
                if t is not None and tflag in STRICT:
                    sets["tmp"].add(hour)
                if d is not None and dflag in STRICT:
                    sets["dew"].add(hour)
                if t is None or d is None:
                    excluded["missing_or_out_of_range"] += 1
                    continue
                if d > t:
                    excluded["supersaturated_report"] += 1
                    continue
                if {tflag, dflag} <= GROSS:
                    sets["gross_pair"].add(hour)
                if {tflag, dflag} <= STRICT:
                    bins[hour].append((dt, (t, d)))
        if actual != expected:
            mismatches[year] = {"actual": actual, "expected": expected}
    pairs = {}
    for hour, values in sorted(bins.items()):
        pair = earliest(values)
        if pair is None:
            excluded["ambiguous_hour"] += 1
        else:
            pairs[hour] = pair
    sets["pair"] = set(pairs)
    masks = {
        k: counts(pd.Series(AXIS.isin(pd.DatetimeIndex(list(v), tz="UTC")), index=AXIS))
        for k, v in sets.items()
    }
    # Pinned S3 object has 24 fewer reports than NCEI inventory in April 2008.
    assert list(mismatches) == [2008]
    assert [x - y for x, y in zip(*mismatches[2008].values(), strict=True)] == [
        0
    ] * 3 + [-24] + [0] * 8
    out = output / "kmws.csv"
    with out.open("x", newline="") as stream:
        w = csv.writer(stream)
        w.writerow(["utc_bin", "tmp_c", "dew_c"])
        for hour, (t, d) in pairs.items():
            w.writerow([hour.isoformat() + "Z", t / 10, d / 10])
    return {
        "files": receipts,
        "inventory_discrepancy": mismatches,
        "inventory_total": sum(sum(c) for c in inv.values()),
        "locations": locations,
        "quality": quality,
        "excluded": excluded,
        "additional_reports": present,
        "masks": masks,
        "paired_sha256": hashlib.sha256(out.read_bytes()).hexdigest(),
    }


if __name__ == "__main__":
    os.umask(0o077)
    source, dest = map(Path, sys.argv[1:])
    dest.mkdir()
    result = preflight(source, dest)
    (dest / "preflight.json").write_text(
        json.dumps(result, indent=2, sort_keys=True) + "\n"
    )
