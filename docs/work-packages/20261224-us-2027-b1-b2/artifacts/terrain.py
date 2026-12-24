"""Read WEPPpy's corrected 1 arcsecond mosaic. Keep raw windows for offline replay."""

import json
import math
import os
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import rasterio
from fetch import HERE, ROOT, catalog, check, digest
from rasterio.windows import Window

VRT = Path(os.getenv("NED_VRT", "/wc1/geodata/ned1/2024/.vrt"))


def start():
    global src, env
    env = rasterio.Env(
        GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR",
        GDAL_HTTP_TIMEOUT=45,
        GDAL_HTTP_MAX_RETRY=3,
        GDAL_HTTP_RETRY_DELAY=2,
    )
    env.__enter__()
    src = rasterio.open(VRT)
    assert src.crs.to_epsg() == 4269 and abs(src.res[0] * 3600 - 1) < 1e-6
    assert src.nodata == -999999


def extract(row):
    path = ROOT / "ned" / (row["par"] + ".npy")
    if path.exists() and path.with_suffix(".json").exists():
        return
    lon, lat = row["longitude"], row["latitude"]
    # Include pixel centers in the half-open rounding box and the containing pixel.
    inv = ~src.transform
    left, top = inv * (lon - 0.005, lat + 0.005)
    right, bottom = inv * (lon + 0.005, lat - 0.005)
    x, y, x1, y1 = [math.ceil(z - 0.5) for z in (left, top, right, bottom)]
    i, j = src.index(lon, lat)
    tile = src.read(1, window=Window(x, y, x1 - x, y1 - y))
    assert tile.shape == (36, 36) and np.isfinite(tile).all()
    tmp = path.with_suffix(".tmp")
    with tmp.open("wb") as f:
        np.save(f, tile)
    path.with_suffix(".json").write_text(json.dumps([x, y, j - x, i - y]))
    tmp.replace(path)
    print(row["par"], (tile != src.nodata).sum(), flush=True)


def summary(row):
    path = ROOT / "ned" / (row["par"] + ".npy")
    x, y, j, i = json.loads(path.with_suffix(".json").read_bytes())
    data = np.load(path)
    good = data[data != -999999]
    out = {
        "ned_sha256": digest(path),
        "ned_col": x + j,
        "ned_row": y + i,
        "ned_pixels": good.size,
        "ned_center_m": None,
        "ned_min_m": None,
        "ned_max_m": None,
        "ned_relief_m": None,
        "reported_minus_ned_m": None,
        "outside_range": None,
    }
    if data[i, j] != -999999:
        out["ned_center_m"] = float(data[i, j])
        out["reported_minus_ned_m"] = row["elevation"] * 0.3048 - out["ned_center_m"]
    if good.size:
        lo, hi = float(good.min()), float(good.max())
        out.update(
            ned_min_m=lo,
            ned_max_m=hi,
            ned_relief_m=hi - lo,
            outside_range=not lo <= row["elevation"] * 0.3048 <= hi,
        )
    return out


if __name__ == "__main__":
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    (ROOT / "ned").mkdir(exist_ok=True)
    rows = catalog()
    with ProcessPoolExecutor(6, initializer=start) as pool:
        list(pool.map(extract, rows, chunksize=5))
