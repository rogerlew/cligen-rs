"""Freeze A3 synthetic calendar, conversion and rejection vectors after preflight.py."""
from datetime import date, timedelta
from pathlib import Path
import hashlib
import sys

import pyarrow as pa
import pyarrow.parquet as pq
import yaml

root = Path(__file__).parent
out = Path(sys.argv[1])
for name in ["gridmet", "site", "daymet", "prism", "prism-vpd"]:
    spec = yaml.safe_load((root / (name + ".yaml")).read_text())
    obs = spec["observed"]
    t = pq.read_table(out / obs["parquet"])
    assert all(t[k if isinstance(k, str) else k["column"]].null_count == 0
               for k in obs["columns"].values())
    year = spec["simulation"]["begin_year"]
    days = (date(year + 1, 1, 1) - date(year, 1, 1)).days
    assert [v.date() for v in t[obs["columns"]["date"]].to_pylist()] == [
        date(year, 1, 1) + timedelta(days=i) for i in range(days)]
    print(name, year, days, days, 0)

dates = [date(2020, 1, 1) + timedelta(days=i) for i in range(366)]
assert dates[59] == date(2020, 2, 29) and dates[-1] == date(2020, 12, 31)
masked = pq.read_table(out / "masked.parquet")
assert masked["measured"].to_pylist() == [True]*365 + [False]
assert [v.date() for v in masked["day"].to_pylist()] == dates
print("masked Gregorian 366 365 1 (Dec 31)")
values = dict(day=dates, rain=[0.02]+[0.]*365, low=[273.15]*366, high=[50]*366,
              pressure=[0.5]*366, measured=[i != 59 for i in range(366)])
print("vp Gregorian 366 365 1 (Feb 29), 0..10 degC, 500 Pa, one 0.02 mm day")
for name in ["vp", "raw-leap", "duplicate", "gap", "dry-null", "mask-null", "mask-int",
             "nan", "overflow", "underflow", "nonmidnight", "inexact"]:
    data = {key: col.copy() for key, col in values.items()}
    if name == "raw-leap":
        data = {key: col[:-1] for key, col in data.items()}
        data["measured"] = [True]*365
        print("raw leap 366 expected 365 present 1 missing (Dec 31), reject")
    elif name == "duplicate":
        data["day"][60] = dates[59]
    elif name == "gap":
        for col in data.values():
            del col[60]
    elif name == "dry-null":
        data["pressure"][59] = None
    elif name == "mask-null":
        data["measured"][59] = None
    elif name == "mask-int":
        data["measured"] = [1]*366
    elif name == "nan":
        data["low"][1] = float("nan")
    elif name == "overflow":
        data["rain"][1] = 1000.
    elif name == "underflow":
        data["rain"][1] = 1e-60
    elif name == "nonmidnight":
        data["day"] = pa.array(dates).cast(pa.timestamp("ms")).to_pylist()
        data["day"][0] += timedelta(seconds=1)
    elif name == "inexact":
        data["pressure"] = [2**53+1]*366
    pq.write_table(pa.table(data), out / (name+".parquet"), row_group_size=60, compression="zstd")
for path in sorted(out.glob("*.parquet")):
    print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name)
