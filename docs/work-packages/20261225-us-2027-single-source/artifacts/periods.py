"""Count native field-days before and after 2020 at all sampled grid locations."""

import csv
import sys
from pathlib import Path

import numpy as np
from calendar_window import DATES, DAYMET

writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(
    [
        "grid",
        "years",
        "field",
        "role",
        "sites",
        "native_days_per_site",
        "finite",
        "valid",
        "used_in_complete_months",
    ]
)
dates = np.array(DATES, dtype="datetime64[D]")
for name, sites, fields in [
    ("prism", 2702, "pr tmin tmax srad tdmean"),
    ("gridmet", 2701, "pr tmin tmax srad rmin rmax sph"),
    ("daymet", 2752, "pr tmin tmax srad vp"),
]:
    data = np.load(Path(sys.argv[1]) / (name + ".npy"), mmap_mode="r")
    native = np.array(DAYMET) if name == "daymet" else np.ones(len(dates), bool)
    assert data.shape == (2765, len(fields.split()), len(dates))
    for label, mask in [
        ("1996-2020", dates < np.datetime64("2021-01-01")),
        ("2021-2025", dates >= np.datetime64("2021-01-01")),
    ]:
        axis = mask & native
        month = dates[axis].astype("datetime64[M]")
        cut = np.r_[0, np.flatnonzero(month[1:] != month[:-1]) + 1]
        lengths = np.diff(np.r_[cut, len(month)])
        temperatures = (data[:, 1] <= data[:, 2])[:, axis]
        for j, field in enumerate(fields.split()):
            a = data[:, j][:, axis]
            valid = np.isfinite(a)
            count = int(valid.sum())
            assert valid.any(1).sum() <= sites
            if field in ["tmin", "tmax"]:
                valid &= temperatures
            elif field in ["pr", "srad"]:
                valid &= a >= 0
            elif field in ["vp", "sph"]:
                valid &= a > 0
            elif field in ["rmin", "rmax"]:
                valid &= temperatures
            used = np.logical_and.reduceat(valid, cut, axis=1).sum(0) @ lengths
            role = "RH comparison" if field in ["rmin", "rmax"] else "estimate"
            writer.writerow(
                [name, label, field, role, sites, axis.sum(), count, valid.sum(), used]
            )
