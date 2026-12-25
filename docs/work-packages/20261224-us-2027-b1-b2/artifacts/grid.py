"""Select native gridMET centers once and decode annual NetCDF packing."""

import json
from concurrent.futures import ProcessPoolExecutor
from datetime import date

import netCDF4 as nc
import numpy as np
from calendar_check import DATES, check
from fetch import GRID, HERE, ROOT, YEARS, catalog, conus, digest
from stations import write

UNITS = ("mm", "K", "K", "W m-2", "%", "%")
NAMES = (
    "precipitation_amount",
    "air_temperature",
    "air_temperature",
    "surface_downwelling_shortwave_flux_in_air",
    "relative_humidity",
    "relative_humidity",
)


def nearest(axis, values):
    distance = abs(axis[:, None] - np.asarray(values))
    return distance.argmin(axis=0), distance.min(axis=0)


def geometry(rows):
    with nc.Dataset(ROOT / "grid_elev.nc") as dem:
        assert dem["elevation"].units == "meters"
        lon, lat = np.asarray(dem["lon"][:]), np.asarray(dem["lat"][:])
        x, dx = nearest(lon, [r["longitude"] for r in rows])
        y, dy = nearest(lat, [r["latitude"] for r in rows])
        z = dem["elevation"][:][y, x]
    inside = np.array([conus(r) for r in rows]) & (dx <= 1 / 48) & (dy <= 1 / 48)
    return lon, lat, x, y, z, inside


def extract(args):
    year, field, axes = args
    lon, lat, x, y, _, inside = axes
    path = ROOT / "grid" / f"{field}_{year}.nc"
    info = json.loads(path.with_suffix(".nc.json").read_bytes())
    assert digest(path) == info["sha256"] and info["status"] == 200
    k = GRID.index(field)
    expected = [(d - date(1900, 1, 1)).days for d in DATES if d.year == year]
    with nc.Dataset(path) as f:
        assert f.geospatial_bounds_crs == "EPSG:4326"
        assert np.array_equal(lon, f["lon"][:]) and np.array_equal(lat, f["lat"][:])
        assert f["day"].units == "days since 1900-01-01 00:00:00"
        assert f["day"].calendar == "gregorian" and np.array_equal(
            f["day"][:], expected
        )
        v = f[NAMES[k]]
        assert v.dimensions == ("day", "lat", "lon") and v.long_name == field
        assert v.units == UNITS[k] and v._FillValue == 32767
        data = np.full((len(x), len(expected)), np.nan)
        for i in range(0, len(expected), 61):
            part = v[i : i + 61][:, y[inside], x[inside]].T
            assert np.isfinite(part.compressed()).all()
            data[inside, i : i + part.shape[1]] = part.filled(np.nan)
        if k in (1, 2):
            data -= 273.15
        if k == 3:
            data *= 0.0864
        np.save(ROOT / "slices" / path.stem, data)
        return {
            "file": path.name,
            "sha256": info["sha256"],
            "version": f.date,
            "scale": v.scale_factor,
            "offset": v.add_offset,
            "permanent": getattr(f, "last_permanent_slice", ""),
            "provisional": getattr(f, "last_provisional_slice", ""),
            "early": getattr(f, "last_early_slice", ""),
        }


if __name__ == "__main__":
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    (ROOT / "slices").mkdir(exist_ok=True)
    axes = geometry(catalog())
    with ProcessPoolExecutor(5) as pool:
        records = list(pool.map(extract, [(y, v, axes) for y in YEARS for v in GRID]))
    write("grid_files.csv", records)
