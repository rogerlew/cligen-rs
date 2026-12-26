"""Offline boundary checks for the study adapters."""

import numpy as np


def wind_tests(valid):
    for w in (0.0, 360.0, np.nextafter(np.float32(360), np.float32(0))):
        assert valid(float(w), 1.0)
    for w in (-1e-20, 360.0000000001, 360 + 46 / 32768, float("inf"), float("nan")):
        assert not valid(w, 1.0)
    for ulp in (22, 28, 44):
        x = 360 + ulp / 32768
        assert not valid(x, 1.0)
        assert valid(x, 1.0, x)
        assert not valid(x + 1 / 32768, 1.0, x)
        assert not valid(x, -1.0, x)
        assert not valid(x, np.nan, x)


def moisture_tests(endpoints, solar_scale):
    lo = np.array([0.0, -10.0, -20.0])
    hi = np.array([0.0, 10.0, 5.0])
    td = np.array([-1.0, -1.0, -7.50001])
    result = endpoints(lo, hi, td)
    assert result["rhmin_pct"][0] == result["rhmax_pct"][0]
    assert (result["rhmax_pct"] <= 100).all()
    for f in (
        lambda: endpoints(lo, hi, td + 12),
        lambda: solar_scale(np.ones(2), np.ones(2), 0.1),
    ):
        try:
            f()
        except ValueError:
            continue
        raise AssertionError("infeasible transformation accepted")
