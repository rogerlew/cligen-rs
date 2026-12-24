"""Exercise active wepppy source clients with synthetic offline responses."""

import math
import sys
from datetime import date
from decimal import Decimal as D
from decimal import getcontext
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch

import pandas as pd
import pyarrow.parquet as pq
import yaml

# NoDb probes its services during import. Keep this producer check offline.
with patch("redis.Redis.ping", return_value=True):
    from wepppy.climates.daymet import daymet_singlelocation_client as daymet
    from wepppy.climates.gridmet import gridmet_singlelocation_client as gridmet
    from wepppy.climates.prism import _bulk_protocol as prism

HERE = Path(__file__).resolve().parent
WIND = "th(DegreesClockwisefromnorth)"


def example(name):
    spec = yaml.safe_load((HERE / f"{name}.yaml").read_text())["observed"]
    assert set(spec) == {
        "location",
        "parquet",
        "source",
        "calendar",
        "humidity",
        "columns",
    }
    assert isinstance(spec["parquet"], str) and spec["parquet"].endswith(".parquet")
    return spec


def grid_response(year):
    dates = pd.date_range(f"{year}-01-01", f"{year}-12-31")
    fields = {
        "pr(mm)": 25.4,
        "srad(Wm-2)": 100.0,
        "tmmx(K)": 283.15,
        "tmmn(K)": 273.15,
        "vs(m/s)": 1.2,
        WIND: 195.0,
        "rmin(%)": 30.0,
        "rmax(%)": 90.0,
    }
    return {
        "yyyy-mm-dd": dates.strftime("%Y-%m-%d").tolist(),
        **{k: [x] * len(dates) for k, x in fields.items()},
    }


def bulk_frame():
    start, end = date(2021, 1, 1), date(2021, 12, 31)
    cell = SimpleNamespace(id="synthetic", center=(-120.0, 39.0))
    lines = [
        "Spatial resolution: 800m",
        "Grid Cell Interpolation: Off",
        f"Period: {start} - {end}",
        "Name,Longitude,Latitude,Elevation (m),Date,ppt (mm),tmin (degrees C),tmax (degrees C),tdmean (degrees C),soltotal (MJ/m^2/day)",
    ]
    lines.extend(
        f"synthetic,-120,39,2000,{d.date()},25.4,0.0,10.0,-3.0,8.368"
        for d in pd.date_range(start, end)
    )
    return prism.parse_bulk("\n".join(lines).encode(), [cell], start, end)[cell.id]


def mapped(table, spec):
    fields = {
        role: (binding if isinstance(binding, str) else binding["column"])
        for role, binding in spec["columns"].items()
    }
    assert set(fields.values()) <= set(table.column_names)
    assert len(fields) == len(set(fields.values()))
    return table.select(list(fields.values())).rename_columns(list(fields))


def check(root, spec, frame, year):
    path = root / spec["parquet"]
    frame.to_parquet(path)
    file = pq.ParquetFile(path)
    table = file.read()
    roles = mapped(table, spec)
    assert mapped(table, dict(spec, source="another label")).equals(roles)
    dates = pd.DatetimeIndex(roles["date"].to_pylist())
    assert dates.equals(pd.date_range(f"{year}-01-01", f"{year}-12-31"))
    for name in roles.column_names:
        if name == "source_observed":
            mask = roles[name].to_pylist()
            assert all(type(x) is bool for x in mask)
            assert spec["calendar"] == "masked_gregorian_v1"
        elif name != "date":
            assert all(D(str(value)).is_finite() for value in roles[name].to_pylist())
    codecs = {
        file.metadata.row_group(i).column(j).compression
        for i in range(file.num_row_groups)
        for j in range(file.metadata.num_columns)
    }
    print(
        path.name,
        len(dates),
        ",".join(sorted(codecs)),
        ",".join(table.column_names),
    )
    return roles


def check_generic(root, grid, original):
    spec = example("site")
    assert spec["source"] != grid["source"]
    assert spec["humidity"] == grid["humidity"]
    columns = spec["columns"]
    renamed = original.rename_columns([columns[k] for k in original.column_names])
    frame = renamed.to_pandas(ignore_metadata=True).set_index(columns["date"])
    frame = frame[frame.columns[::-1]]
    assert check(root, spec, frame, 2020).equals(original)
    print("Relabeled and reordered site matches every gridMET role.")
    masked = dict(
        spec,
        parquet="masked.parquet",
        calendar="masked_gregorian_v1",
        columns=dict(columns, source_observed="measured"),
    )
    frame["measured"] = [True] * 365 + [False]
    roles = check(root, masked, frame, 2020)
    assert roles["source_observed"].to_pylist() == [True] * 365 + [False]
    assert roles.drop(["source_observed"]).equals(original)
    print("Masked example 366 forcing, 365 observed, 1 supplied on Dec 31.")


def assemble(weather, wind):
    # Model the future producer handoff. CLIGEN never reads a second file.
    if not weather.index.is_unique or not weather.index.equals(wind.index):
        raise ValueError("weather and wind date mismatch")
    return weather.join(wind[["vs(m/s)", WIND]], validate="one_to_one")


def examples(root):
    grid = example("gridmet")
    day = example("daymet")
    source = example("prism")
    assert grid["humidity"] == "melodist_h4_v1"
    assert day["humidity"] == source["humidity"] == "daily_tdew_v1"
    with patch.object(gridmet, "_request_point", return_value=grid_response(2020)):
        frame = gridmet.retrieve_historical_timeseries(-120, 39, 2020, 2020)
    assert frame["pr(mm/day)"].eq(25.4).all()
    assert frame["rmin(%)"].eq(30).all() and frame["rmax(%)"].eq(90).all()
    check_generic(root, grid, check(root, grid, frame, 2020))
    raw = "year,yday,dayl(s),prcp(mm/day),srad(W/m^2),swe(kg/m^2),tmax(degc),tmin(degc),vp(Pa)\n"
    raw += "".join(
        f"2021,{i},36000.0,25.4,100.0,0.0,10.0,0.0,500.0\n" for i in range(1, 366)
    )
    with (
        patch.object(gridmet, "_request_point", return_value=grid_response(2021)),
        patch.object(daymet, "_download_daymet", return_value=raw),
    ):
        wind = gridmet.retrieve_historical_wind(-120, 39, 2021, 2021)
        frame = daymet.retrieve_historical_timeseries(
            -120, 39, 2021, 2021, gridmet_wind=True
        )
    assert frame["prcp(mm/day)"].eq(25.4).all()
    check(root, day, frame, 2021)
    frame = bulk_frame()
    assert frame.ppt.eq(25.4).all() and frame.tdmean.eq(-3).all()
    assert source["columns"]["solar_langley_day"] == {
        "column": "soltotal",
        "unit": "MJ/m2/day",
    }
    assert all(abs(x - 200) <= math.ulp(200.0) for x in frame.soltotal * (1e6 / 41840))
    for bad in [
        wind.iloc[:-1],
        wind.shift(1, freq="D"),
        pd.concat([wind, wind.iloc[-1:]]),
    ]:
        try:
            assemble(frame, bad)
        except ValueError:
            continue
        raise AssertionError("misaligned wind accepted")
    joined = assemble(frame, wind)
    roles = check(root, source, joined, 2021)
    assert roles["wind_velocity_m_s"].to_pylist() == wind["vs(m/s)"].tolist()
    assert roles["wind_direction_deg"].to_pylist() == wind[WIND].tolist()
    print("Producer assembly rejected short, shifted and duplicate wind axes.")
    vpd = example("prism-vpd")
    assert vpd["humidity"] == "linear_vpd_v1"
    for k in ["min", "max"]:
        assert vpd["columns"][f"vpd{k}_pa"] == {"column": f"vpd{k}", "unit": "hPa"}
        assert f"vpd{k}" not in frame
    extended = joined.assign(vpdmin=1.5, vpdmax=4.0)
    check(root, vpd, extended, 2021)
    print(
        "Prism800m ppt 25.4 mm, tdmean -3 C, soltotal 200 langley/day. VPD extension requires both missing columns."
    )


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
    # Constant endpoint vapor pressure can still give impossible midday VPD.
    low, high = es(D(0)) - 500, es(D(30)) - 500
    scalar_pressure = ((es(D(0)) - low) + (es(D(30)) - high)) / 2
    assert scalar_pressure == 500
    midpoint = es(D(15)) - (low + high) / 2
    assert midpoint < 0
    print(
        "PRISM 0 to 30 C, endpoint mean / midday actual Pa",
        scalar_pressure.normalize(),
        f"{midpoint:.10f}",
    )
    for temp in (D("-0.01"), D(0), D("0.01"), D(-10)):
        ratio = D("0.5")
        ice = D("611.15") * (D("22.452") * temp / (D("272.55") + temp)).exp()
        solver = ratio * (ice if temp <= 0 else es(temp))
        print(
            "50% RH at",
            temp,
            "C liquid / phase pressure Pa",
            f"{ratio * es(temp):.10f}",
            f"{solver:.10f}",
        )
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
    if len(sys.argv) == 1:
        with TemporaryDirectory() as temp:
            examples(Path(temp))
    else:
        root = Path(sys.argv[1])
        root.mkdir()
        examples(root)
    vectors()
