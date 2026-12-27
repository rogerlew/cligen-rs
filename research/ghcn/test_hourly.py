"""NOAA GHCNh source timestamps are UTC report times."""

import pandas as pd
import pytest

from .hours import interior, normalize


def test_metar_running_total_and_missing_minutes():
    t = pd.to_datetime(
        [
            "2020-02-29 13:15",
            "2020-02-29 13:35",
            "2020-02-29 13:55",
            "2020-02-29 14:55",
            "2020-02-29 15:55",
        ]
    )
    x = pd.DataFrame(
        {
            "ts": t,
            "precipitation": [16.5, 43.2, 47.2, 15, 0],
            "precipitation_Quality_Code": ["1", "1", "5", "3", "5"],
            "precipitation_Source_Code": ["223", "223", "343", "343", "343"],
            "precipitation_Report_Type": ["FM16", "FM16", "FM15", "FM15", "FM15"],
            "precipitation_Measurement_Code": [None, None, None, None, "T"],
        }
    )
    v = normalize(x, "precipitation")
    assert v.iloc[0] == 47.2 and v.iloc[1] == 0
    assert v.index[0] == pd.Timestamp("2020-02-29 13:00")
    assert interior(v).isna().tolist() == [False, True, False]


def test_end_stamped_and_reject_multihour():
    x = pd.DataFrame(
        {
            "ts": pd.date_range("1980-01-01 00:00", periods=4, freq="h"),
            "precipitation": [1, 2, 3, 4],
            "precipitation_Quality_Code": [None] * 4,
            "precipitation_Source_Code": ["345", "345", "382", "382"],
            "precipitation_Report_Type": [None] * 4,
            "precipitation_Measurement_Code": [None, None, "06", "01"],
        }
    )
    v = normalize(x, "precipitation")
    assert v.tolist() == [2, 4]
    assert v.index[0] == pd.Timestamp("1980-01-01 00:00")


def test_outage_boundaries():
    import numpy as np

    from .hourly_holdout import blocked

    index = pd.date_range("1980-01-01", periods=8784, freq="h")
    data = np.ones((len(index), 3))
    data[:80, 1] = np.nan
    data[-80:, 2] = np.nan
    selected = blocked(index, data, "USW00004136")
    assert selected.any() and not selected[[0, 80, len(index) - 81, -1]].any()
    assert np.array_equal(selected, blocked(index, data, "USW00004136"))


def test_rejected_final_metar_never_reuses_partial_total():
    x = pd.DataFrame(
        {
            "ts": pd.to_datetime(["2000-01-01 12:45", "2000-01-01 12:54"]),
            "precipitation": [1.0, 2.0],
            "precipitation_Quality_Code": ["1", "3"],
            "precipitation_Source_Code": ["223", "343"],
            "precipitation_Report_Type": ["FM16", "FM15"],
            "precipitation_Measurement_Code": [None, None],
        }
    )
    assert normalize(x, "precipitation").empty


def test_cache_verify_and_resume_without_network(tmp_path, monkeypatch):
    import hashlib
    import io

    import pyarrow as pa
    import pyarrow.parquet as pq

    from . import hourly_cache as cache

    buf = io.BytesIO()
    pq.write_table(
        pa.table(
            {
                "STATION": ["USW00004136"],
                "DATE": ["2020-01-01T00:00:00"],
                "temperature": [0.0],
                "precipitation": [1.0],
            }
        ),
        buf,
    )
    blob = buf.getvalue()
    key = "hourly/access/by-year/2020/parquet/GHCNh_USW00004136_2020.parquet"
    row = {
        "key": key,
        "year": "2020",
        "station": "USW00004136",
        "bytes": len(blob),
        "etag": hashlib.md5(blob, usedforsecurity=False).hexdigest(),
    }
    monkeypatch.setattr(cache, "get", lambda *_: blob)
    receipt = cache.cache(tmp_path, row)
    monkeypatch.setattr(
        cache, "get", lambda *_: pytest.fail("network on verified cache hit")
    )
    assert cache.cache(tmp_path, row) == receipt
    with pytest.raises(ValueError, match="content differs"):
        cache.cache(tmp_path, {**row, "bytes": 1})


def test_hourly_model_rejects_external_padding():
    import numpy as np

    from .hourly_model import impute

    for temp in [[np.nan, 1.0, 2.0], [3.0, 2.0, np.nan]]:
        with pytest.raises(ValueError, match="outside observed"):
            impute(temp, np.zeros((3, 2)), np.zeros(3), "temperature")
