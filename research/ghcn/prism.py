"""Optional retrospective PRISM predictors for the Spokane development run."""

import hashlib
import io
import json

import numpy as np
import pandas as pd

from .hourly_fixture import AXIS

CELL = "r302c899"
FIELDS = ["ppt (mm)", "tmin (degrees C)", "tmax (degrees C)"]


def labels(utc):
    """Label each interval start by the date of the next 12 UTC boundary."""
    return (utc + pd.Timedelta(hours=12)).normalize()


def predictors(folder):
    blob = (folder / "data.csv").read_bytes()
    digest = hashlib.sha256(blob).hexdigest()
    if digest != json.loads((folder / "download.json").read_text())["sha256"]:
        raise ValueError("PRISM checksum mismatch")
    if blob.decode().splitlines()[1:8] != [
        "Locations: 1",
        '"Climate variables: ppt,tmin,tmax"',
        "Spatial resolution: 800m",
        "Period: 2019-01-01 - 2022-01-01",
        "Dataset: AN91d",
        "PRISM day definition: 24 hours ending at 1200 UTC on the day shown",
        "Grid Cell Interpolation: Off",
    ]:
        raise ValueError("unexpected PRISM product or time convention")
    data = pd.read_csv(io.BytesIO(blob), skiprows=10)
    if list(data) != [
        "Name",
        "Longitude",
        "Latitude",
        "Elevation (m)",
        "Date",
        *FIELDS,
    ]:
        raise ValueError("unexpected PRISM fields or units")
    if not data.Name.eq(CELL).all() or not np.allclose(
        data[["Longitude", "Latitude"]], [-117.5250, 47.41666667], atol=0.000051, rtol=0
    ):
        raise ValueError("incorrect PRISM cell")
    data.index = pd.to_datetime(data.Date, format="%Y-%m-%d")
    days = labels(AXIS)
    if not data.index.equals(days.unique()):
        raise ValueError("PRISM calendar mismatch")
    x = data.loc[days, FIELDS].to_numpy(float)
    if (
        not np.isfinite(x).all()
        or (x[:, 0] < 0).any()
        or (x[:, 1] <= -999).any()
        or (x[:, 1] > x[:, 2]).any()
    ):
        raise ValueError("invalid PRISM precipitation or extrema")
    return x, {
        "cell": CELL,
        "dataset": "AN91d",
        "fields": FIELDS,
        "sha256": digest,
        "target_exposure": "possible",
        "use": "development only",
    }
