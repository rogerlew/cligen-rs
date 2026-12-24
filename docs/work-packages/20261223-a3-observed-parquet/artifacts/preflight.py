"""Offline A3 design checks. No generator or station database access."""

import calendar
import datetime as dt
import hashlib
import math
import sys
from decimal import Decimal as D
from decimal import getcontext
from pathlib import Path

import pyarrow as pa
import pyarrow.parquet as pq
import yaml

HERE = Path(__file__).resolve().parent


def example(name):
    return yaml.safe_load((HERE / f"{name}.yaml").read_text())["observed"]


def check(path, spec, digest, first, last, expected):
    assert hashlib.sha256(path.read_bytes()).hexdigest() == digest
    table = pq.ParquetFile(path).read()
    bindings = spec["columns"]
    assert len(set(bindings.values())) == len(bindings)
    dates = table[bindings["date"]]
    assert dates.type == pa.timestamp("ns")
    start = dt.datetime(first, 1, 1)
    end = dt.datetime(last + 1, 1, 1)
    assert len(dates) == (end - start).days == expected[0]
    masked = []
    for i, stamp in enumerate(dates.to_pylist()):
        assert stamp == start + dt.timedelta(days=i)
        if (
            spec["calendar"] == "wepppy_daymet_padded_v1"
            and calendar.isleap(stamp.year)
            and stamp.month == 12
            and stamp.day == 31
        ):
            masked.append(stamp.year)
    assert (len(dates) - len(masked), len(masked)) == expected[1:]
    for role, name in bindings.items():
        if role != "date":
            field = table[name]
            assert field.type == pa.float64() and not field.null_count
            assert all(math.isfinite(x) for x in field.to_pylist())
    print(path.name, "axis / observed / masked", *expected)
    if masked:
        print("Excluded December 31 from observed counts", *masked)


def vectors():
    # Independent high precision extrema by direct maximization, no derivative.
    getcontext().prec = 50
    A, B = D("17.3"), D("237.3")

    def es(t):
        return 611 * (A * t / (B + t)).exp()

    def td(e):
        z = (e / 611).ln()
        return B * z / (A - z)

    print("method TD(a) TD(b) scalar TDmin TDmax in degrees C")
    for method, a, b, x, y in [
        ("H4", -5, 10, 30, 95),
        ("H4", -4, -4, 50, 90),
        ("H4", 0, 8, 100, 100),
        ("VPD_Pa", 0, 10, 150, 200),
    ]:
        a, b, x, y = map(D, (a, b, x, y))
        if method == "H4":
            c, w = y / 100, x / 100
        else:
            c, w = 1 - x / es(a), 1 - y / es(b)

        def dew(t, a=a, b=b, c=c, w=w):
            rh = (c + w) / 2 if a == b else c + (w - c) * (t - a) / (b - a)
            return td(es(t) * rh)

        left, right = a, b
        for _ in range(150):
            l = (2 * left + right) / 3
            r = (left + 2 * right) / 3
            if dew(l) < dew(r):
                left = l
            else:
                right = r
        extremes = dew(a), dew(b)
        values = (
            *extremes,
            dew((a + b) / 2),
            min(extremes),
            max(*extremes, dew((left + right) / 2)),
        )
        print(method, *(f"{v:.10f}" for v in values))
    print("VP_500_Pa", f"{td(D(500)):.10f}")


if __name__ == "__main__":
    work = Path(sys.argv[1]) / "docs/work-packages"
    grid = example("gridmet")
    day = example("daymet")
    check(
        work / "20261208_gridmet_thredds_fallback/artifacts" / grid["parquet"],
        grid,
        "8b696320db9f27623e79575997aaf859e5637b4154ddc05e7b40ff35f3374333",
        2020,
        2020,
        (366, 366, 0),
    )
    check(
        work / "20260917_daymet_source_preservation/artifacts/after" / day["parquet"],
        day,
        "d0bd1806b5cd92e52d3dbf514c1849b9eb7a1c1fd1f465608c0fc083a81312d8",
        2021,
        2021,
        (365, 365, 0),
    )
    if len(sys.argv) == 3:
        for role in ["wind_velocity_m_s", "wind_direction_deg"]:
            del day["columns"][role]
        check(
            Path(sys.argv[2]),
            day,
            "d7ed0e418b85e12ba3f5581abafa83fd6aa2df8fd271720cf7dcc3932b05f173",
            1980,
            2025,
            (16802, 16790, 12),
        )
    prism = example("prism")
    for k in ["min", "max"]:
        assert prism["columns"][f"vpd{k}_pa"] == {
            "column": f"vpd{k}(hPa)",
            "unit": "hPa",
        }
    vectors()
