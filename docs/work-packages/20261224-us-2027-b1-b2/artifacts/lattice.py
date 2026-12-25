"""Cross-check projected Daymet NA cells against four local V4 daily planes."""

import csv
import json
import os
import re
from hashlib import sha256
from itertools import islice
from pathlib import Path

import netCDF4 as nc
import numpy as np
from calendar_check import check
from fetch import HERE, ROOT
from verify import read

PATH = Path(
    os.getenv(
        "DAYMET_NA", "/wc1/geodata/daymet/v4/prcp/daymet_v4_daily_na_prcp_1991.nc"
    )
)
DAYS = (1, 91, 182, 274)


def run():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    stations = {r["par"]: r for r in read("stations.csv")}
    indices = []
    values = []
    for row in read("daymet_support.csv"):
        match = re.fullmatch(r"tile\d+/r(\d+)c(\d+)", row["cell"])
        if not match:
            continue
        indices.append(tuple(map(int, match.groups())))
        r = stations[row["par"]]
        path = ROOT / "day" / (r["latitude"] + "_" + r["longitude"] + ".csv")
        with path.open() as f:
            for _ in range(7):
                next(f)
            records = csv.reader(f)
            values.append(
                [
                    float(rec[3])
                    for i, rec in enumerate(islice(records, 274), 1)
                    if i in DAYS
                ]
            )
    y, x = np.asarray(indices).T
    expected = np.asarray(values)
    report = []
    with nc.Dataset(PATH) as grid:
        assert grid.start_year == 1991 and grid["prcp"].units == "mm/day"
        assert np.array_equal(grid["x"][:], np.arange(7814) * 1000 - 4560250)
        assert np.array_equal(grid["y"][:], 4984000 - np.arange(8075) * 1000)
        assert np.array_equal(grid["yearday"][:], np.arange(1, 366))
        for i, day in enumerate(DAYS):
            plane = grid["prcp"][day - 1, :, :]
            selected = plane[y, x]
            residual = np.abs(selected.astype(float).filled(np.nan) - expected[:, i])
            report.append(
                {
                    "yday": day,
                    "count": len(y),
                    "matched": int((residual <= 0.0051).sum()),
                    "wet": int((expected[:, i] > 0).sum()),
                    "missing": int(np.ma.count_masked(selected)),
                    "plane_sha256": sha256(
                        plane.filled(-9999).astype("<f4").tobytes()
                    ).hexdigest(),
                }
            )
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    run()
