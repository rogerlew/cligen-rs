import hashlib
import json

import numpy as np
import pandas as pd
import pytest

from .hourly_fixture import AXIS
from .prism import labels, predictors


def test_noon_utc_boundary():
    times = pd.to_datetime(["2020-02-29 11:00", "2020-02-29 12:00", "2021-12-31 12:00"])
    assert labels(times).equals(
        pd.to_datetime(["2020-02-29", "2020-03-01", "2022-01-01"])
    )
    assert AXIS.size == 26304
    assert labels(AXIS).value_counts().sort_index().tolist() == [4] + [24] * 1095 + [20]


def test_prism_fixture(tmp_path):
    header = """PRISM Time Series Data
Locations: 1
"Climate variables: ppt,tmin,tmax"
Spatial resolution: 800m
Period: 2019-01-01 - 2022-01-01
Dataset: AN91d
PRISM day definition: 24 hours ending at 1200 UTC on the day shown
Grid Cell Interpolation: Off
Time series generated: 2026-Dec-26
Details: http://www.prism.oregonstate.edu/documents/PRISM_datasets.pdf
Name,Longitude,Latitude,Elevation (m),Date,ppt (mm),tmin (degrees C),tmax (degrees C)
"""
    rows = "".join(
        f"r302c899,-117.5250,47.4167,691,{d.date()},{d.day},-2,3\n"
        for d in pd.date_range("2019-01-01", "2022-01-01")
    )

    def write(data):
        blob = data.encode()
        (tmp_path / "data.csv").write_bytes(blob)
        (tmp_path / "download.json").write_text(
            json.dumps({"sha256": hashlib.sha256(blob).hexdigest()})
        )

    write(header + rows)
    x, _ = predictors(tmp_path)
    assert x.shape == (26304, 3)
    np.testing.assert_array_equal(x[[0, 3, 4, -1], 0], [1, 1, 2, 1])
    for old, new in [
        ("2019-01-02", "2019-01-01"),
        ("r302c899", "r302c900"),
        ("-2,3", "4,3"),
        ("-2,3", "-9999,3"),
        ("1,-2,3", "-1,-2,3"),
        ("1200 UTC", "0000 UTC"),
        ("ppt (mm)", "ppt (in)"),
    ]:
        write((header + rows).replace(old, new, 1))
        with pytest.raises(ValueError):
            predictors(tmp_path)
    (tmp_path / "data.csv").write_text(header + rows)
    with pytest.raises(ValueError, match="checksum"):
        predictors(tmp_path)
