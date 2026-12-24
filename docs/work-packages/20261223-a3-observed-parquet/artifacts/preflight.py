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


def check(path, spec, digest, first, last, expected, reversed_count=0):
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

    lo, hi = (table[bindings[key]].to_pylist() for key in ("tmin_c", "tmax_c"))
    bad = [i for i in range(len(lo)) if lo[i] > hi[i]]
    assert len(bad) == reversed_count
    for i in bad:
        print("Reject", dates[i].as_py().date(), "Tmin > Tmax", lo[i], hi[i])
    if spec["humidity"] == "daily_tdew_v1":
        dew = table[bindings["tdew_c"]].to_pylist()
        valid = [(a, b, t) for a, b, t in zip(lo, hi, dew, strict=True) if a <= b]
        print(
            "Ordered days / TD above Tmin / TD above Tmax",
            len(valid),
            sum(t > a for a, b, t in valid),
            sum(t > b for a, b, t in valid),
        )
    else:
        assert spec["humidity"] == "melodist_h4_v1"
        low, high = (
            table[bindings[key]].to_pylist() for key in ("rhmin_pct", "rhmax_pct")
        )
        assert all(0 < x <= y <= 100 for x, y in zip(low, high, strict=True))


def es(t):
    return 611 * (D("17.3") * t / (D("237.3") + t)).exp()


def at_hour(kind, a, b, low, high, t):
    f = D("0.5") if a == b else min(D(1), max(D(0), (t - a) / (b - a)))
    if kind == "RH":
        rh = (1 - f) * high + f * low
        return rh, es(t) * rh / 100
    assert kind == "VPD"
    deficit = (1 - f) * low + f * high
    actual = es(t) - deficit
    if actual <= 0:
        raise ValueError("nonpositive vapor pressure")
    return deficit, actual


def vectors():
    getcontext().prec = 50
    for name, a, b, vp in [
        ("TD -5 C", 0, 10, es(D(-5))),
        ("TD +2 C", 0, 10, es(D(2))),
        ("VP 500 Pa", 0, 10, D(500)),
    ]:
        rhmin, rhmax = [min(D(100), 100 * vp / es(D(t))) for t in (b, a)]
        assert 0 < rhmin <= rhmax <= 100
        print("Daymet", name, "RHmin / RHmax (%)", f"{rhmin:.10f}", f"{rhmax:.10f}")
    print("pair Tmin Tmax min max T_hour -> RH (%) or VPD (Pa), actual pressure (Pa)")
    for kind, a, b, x, y, temps in [
        ("RH", 0, 10, 30, 90, [-1, 0, 5, 10, 11]),
        ("RH", -4, -4, 50, 90, [-4]),
        ("VPD", 0, 10, 150, 400, [0, 5, 10]),
        ("VPD", 0, 0, 150, 400, [0]),
    ]:
        for t in temps:
            local, pressure = at_hour(kind, *map(D, (a, b, x, y, t)))
            print(kind, a, b, x, y, t, "->", f"{local:.10f}", f"{pressure:.10f}")
    # Guard against accidentally interpolating endpoint RH for PRISM.
    _, p = at_hour("VPD", *map(D, (0, 10, 150, 400, 5)))
    assert p == es(D(5)) - 275
    other = es(D(5)) * (2 - 150 / es(D(0)) - 400 / es(D(10))) / 2
    assert p != other
    print("Endpoint RH interpolation would give", f"{other:.10f}", "Pa")
    try:
        at_hour("VPD", *map(D, (0, 10, 611, 700, 0)))
    except ValueError as exc:
        print("Reject VPD 611 Pa at 0 C", exc)
    else:
        raise AssertionError("zero vapor pressure accepted")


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
            reversed_count=7,
        )
    prism = example("prism")
    assert prism["humidity"] == "linear_vpd_v1"
    for k in ["min", "max"]:
        assert prism["columns"][f"vpd{k}_pa"] == {
            "column": f"vpd{k}(hPa)",
            "unit": "hPa",
        }
    vectors()
