"""Run from the checkout with PyArrow and pandas before weather comparisons."""
from datetime import date, timedelta
from hashlib import sha256
from pathlib import Path
import pandas as pd

prn = Path("fixtures/mt-wilson-ca/ws.prn")
assert sha256(prn.read_bytes()).hexdigest() == "0b2b1c9cfd36b267d47d1f7aab58ce8f2795e051dd9ca24e4495390d373418ef"
rows = [list(map(int, line.split())) for line in prn.read_text().splitlines()]
assert len(rows) == 7670
for i, row in enumerate(rows):
    d = date(1990, 1, 1) + timedelta(days=i)
    assert len(row) == 6 and row[:3] == [d.month,d.day,d.year] and 9999 not in row[3:]
assert d == date(2010,12,31) and sum(r[:2] == [2,29] for r in rows) == 5
print("Gregorian PRN 1990-2010 inclusive, 7670 valid days, 5 leap days, 252 months, 21 years")
base = Path("docs/work-packages/20261223-a3-observed-parquet/artifacts")
for name, excluded in [("site.prn", []), ("vp", [59]), ("masked", [365])]:
    path = base / "inputs" / (name + ".parquet")
    assert sha256(path.read_bytes()).hexdigest() + " " + path.name in (base / "freeze.txt").read_text()
    frame = pd.read_parquet(path)
    dates = pd.to_datetime(frame["day"] if "day" in frame else frame.index)
    assert list(dates) == list(pd.date_range("2020-01-01", "2020-12-31"))
    assert not frame.isna().any().any()
    flags = frame.select_dtypes(include="bool")
    assert [i for i,b in enumerate(flags.all(axis=1)) if not b] == excluded
    print(name, "Gregorian 2020, 366 rows, observed", 366-len(excluded), "excluded indices", excluded)
