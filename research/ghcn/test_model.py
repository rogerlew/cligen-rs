import numpy as np
import pandas as pd
import pytest

from .model import check_window, reconstruct


def test_no_extrapolation():
    check_window(4, 9, [(4, 10), (3, 9)])
    for bounds in [[(5, 11)], [(3, 8)], []]:
        with pytest.raises(ValueError):
            check_window(4, 9, bounds)


def test_mass_temperature_and_dry_grid():
    times = pd.date_range("2020-02-28", periods=72, freq="h")
    era = pd.DataFrame(
        {
            "precipitation": np.r_[np.zeros(71), 5],
            "temperature_2m": np.tile(np.arange(24), 3),
            "dew_point_2m": 5.0,
        },
        index=times,
    )
    target = np.array([[2, 0, 3], [-1, 1, 2], [3, 5, 8]])
    hourly = reconstruct(era, target)
    assert np.allclose(
        hourly.precipitation.to_numpy().reshape(-1, 24).sum(axis=1), target[0]
    )
    t = hourly.temperature_2m.to_numpy().reshape(-1, 24)
    assert np.allclose(t.min(axis=1), target[1]) and np.allclose(
        t.max(axis=1), target[2]
    )
    assert (hourly.dew_point_2m <= hourly.temperature_2m).all()
