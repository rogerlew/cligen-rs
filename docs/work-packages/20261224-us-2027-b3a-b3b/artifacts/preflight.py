"""B3.1 prospective calendar and synthetic examples. No private data imports."""

import json
import sys
from datetime import date
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
AUDIT = HERE.parents[1] / "20261224-us-2027-b1-b2/artifacts"
sys.path.insert(0, str(AUDIT))
import calendar_check as calendar  # noqa: E402

AXIS = np.asarray(calendar.DATES, dtype="datetime64[D]")
DAYS = np.array(calendar.DAYMET)
MONTH = AXIS.astype("datetime64[M]").astype(int) - 252
FIRST = np.flatnonzero(np.r_[True, np.diff(MONTH) != 0])


def eligible(mask, expected):
    """Each source must first pass its own complete native month."""
    return np.logical_and.reduceat(mask | ~expected, FIRST)


def pairs(mask):
    return mask & np.r_[False, mask[:-1]]


def check():
    receipt = calendar.check()
    assert receipt == json.loads((AUDIT / "preflight.json").read_bytes())
    assert len(FIRST) == 360 and (MONTH[[0, -1]] == [0, 359]).all()
    leap = calendar.DATES.index(date(2000, 2, 29))
    december = calendar.DATES.index(date(2000, 12, 31))
    assert DAYS[leap] and not DAYS[december] and not pairs(DAYS)[december + 1]
    valid = DAYS.copy()
    valid[leap] = False
    complete = eligible(valid, DAYS)
    assert complete.sum() == 359 and complete.reshape(30, 12).all(1).sum() == 29
    civil = np.ones_like(DAYS)
    assert eligible(DAYS, civil).sum() == 352
    assert eligible(DAYS, DAYS).sum() == 360 and pairs(DAYS).sum() == 10942
    # Even if Daymet masked Dec 31, a missing native NOAA value costs the month.
    point = civil.copy()
    point[december] = False
    shared = DAYS & eligible(point, civil)[MONTH]
    assert shared.sum() == 10920
    assert not pairs(shared)[december + 1] and not pairs(shared)[0]
    end = civil.copy()
    end[-60:] = False
    assert eligible(end, civil).sum() == 358
    receipt.update(
        common="complete native months before intersecting labels",
        native_missing_dec31_fixture=int(shared.sum()),
        missing_feb29_fixture_months=int(complete.sum()),
        gridmet_cutoff_fixture_months=int(eligible(end, civil).sum()),
    )
    return receipt


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
