"""Check Explorer sample against all seven official native rasters."""

import json
import zipfile
import csv
from datetime import date
from hashlib import sha256
import rasterio
from acquire import BASE, FIELDS, PILOT, snap
from preflight import check, coverage, normalize

UNITS = ("mm", "degrees C", "degrees C", "degrees C", "hPa", "hPa", "MJ/m^2/day")
HEADER = [
    "Name",
    "Longitude",
    "Latitude",
    "Elevation (m)",
    "Date",
    *(f"{x} ({u})" for x, u in zip(FIELDS, UNITS)),
]


def read(file, year, cells):
    lines = file.read_text(encoding="utf-8-sig").splitlines()
    for line in [
        "Spatial resolution: 800m",
        "Grid Cell Interpolation: Off",
        f"Period: {year}-01-01 - {year}-12-31",
        "PRISM day definition: 24 hours ending at 1200 UTC on the day shown",
        "Dataset: AN91d",
    ]:
        check(line in lines[:10], "unexpected PRISM header")
    header, *data = filter(bool, csv.reader(lines[10:]))
    check(header == HEADER, "PRISM fields/units")
    check({row[0] for row in data} == {c.id for c in cells}, "cell inventory")
    for cell in cells:
        rows = [row for row in data if row[0] == cell.id]
        check(len({tuple(row[1:4]) for row in rows}) == 1, "mixed geometry")
        x, y, z = map(float, rows[0][1:4])
        check(
            abs(x - cell.center[0]) <= 0.000051
            and abs(y - cell.center[1]) <= 0.000051
            and -500 < z < 9000,
            "cell center/elevation",
        )
        coverage(
            date(year, 1, 1),
            date(year + 1, 1, 1),
            [date.fromisoformat(r[4]) for r in rows],
            [True] * len(rows),
        )
        yield cell, z, rows


def values(row):
    return [float(row[i]) for i in (5, 6, 7, 11, 8, 9, 10)]


def qualify():
    file = BASE / "sample/1984/data.csv"
    site = PILOT["sites"][0]
    ((cell, z, rows),) = read(file, 1984, [snap(site["lon"], site["lat"])])
    for r in rows:
        check(len(r) == 12 and -9999 not in values(r), "missing")
        normalize("prism", values(r))
    results = {}
    for field, printed in zip(FIELDS, rows[59][5:], strict=True):
        path = (BASE / (field + ".zip")).resolve()
        stem = f"prism_{field}_us_30s_19840229"
        with rasterio.open(f"zip://{path}!{stem}.tif") as grid:
            check(
                grid.index(site["lon"], site["lat"]) == (596, 1048)
                and grid.nodata == -9999,
                "wrong raster",
            )
            pixel = float(grid.read(1, window=((596, 597), (1048, 1049)))[0, 0])
        with zipfile.ZipFile(path) as zf:
            info = dict(
                s.split(": ", 1)
                for s in zf.read(stem + ".info.txt").decode().splitlines()
                if ": " in s
            )
        check(
            round(pixel, len(printed.split(".")[1])) == float(printed),
            "grid disagreement",
        )
        results[field] = dict(
            sha256=sha256(path.read_bytes()).hexdigest(),
            native=pixel,
            bulk=printed,
            series=info["PRISM_DATASET_TYPE"],
            version=info["PRISM_DATASET_VERSION"],
        )
    print(
        json.dumps(
            dict(
                axis=len(rows),
                valid=len(rows),
                cell=cell.id,
                elevation_m=z,
                csv_sha256=sha256(file.read_bytes()).hexdigest(),
                leap_day=results,
            ),
            indent=2,
        )
    )


if __name__ == "__main__":
    qualify()
