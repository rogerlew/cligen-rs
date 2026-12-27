"""Point acquisition for bounded research pilots. Store raw ERA5 responses locally."""

import json
import urllib.parse
import urllib.request

import numpy as np
import pandas as pd

UNITS = {
    "temperature_2m": "°C",
    "dew_point_2m": "°C",
    "precipitation": "mm",
    "shortwave_radiation": "W/m²",
    "wind_speed_10m": "m/s",
    "wind_direction_10m": "°",
}


def fetch(url, path):
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(url, timeout=120) as r:
            data = r.read()
        path.with_suffix(path.suffix + ".url").write_text(url)
        path.write_bytes(data)
    if path.with_suffix(path.suffix + ".url").read_text() != url:
        raise ValueError("cache key mismatch")
    return path.read_bytes()


def hourly(cache, station, lat, lon, year, utc_offset):
    # Use fixed standard time. Midnight ending D belongs to D's last interval.
    local = pd.date_range(
        f"{year}-01-01", f"{year + 1}-01-01", freq="h", inclusive="left"
    )
    utc = local - pd.Timedelta(hours=utc_offset)
    end = utc + pd.Timedelta(hours=1)
    params = {
        "latitude": lat,
        "longitude": lon,
        "models": "era5",
        "elevation": "nan",
        "cell_selection": "nearest",
        "start_date": str(utc[0].date()),
        "end_date": str(end[-1].date()),
        "hourly": ",".join(UNITS),
        "wind_speed_unit": "ms",
        "timezone": "GMT",
    }
    url = "https://archive-api.open-meteo.com/v1/archive?" + urllib.parse.urlencode(
        params
    )
    payload = json.loads(fetch(url, cache / f"{station}-{year}-{utc_offset}.json"))
    if payload["utc_offset_seconds"] != 0 or any(
        payload["hourly_units"][k] != v for k, v in UNITS.items()
    ):
        raise ValueError("unexpected time basis or units")
    data = pd.DataFrame(payload["hourly"])
    data.index = pd.to_datetime(data.pop("time"))
    vals = pd.DataFrame(index=local)
    for k in UNITS:
        axis = end if k in ("precipitation", "shortwave_radiation") else utc
        vals[k] = data.loc[axis, k].to_numpy(float)
    if (
        not np.isfinite(vals.to_numpy()).all()
        or (vals[["precipitation", "shortwave_radiation", "wind_speed_10m"]] < 0)
        .any()
        .any()
    ):
        raise ValueError("incomplete ERA5 point data")
    return vals
