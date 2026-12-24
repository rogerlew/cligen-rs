import unittest

import numpy as np
import pandas as pd
from joint import crossfit, fit, implied, predict, rounded, solve, valid


class Joint(unittest.TestCase):
    def setUp(self):
        idx = pd.MultiIndex.from_tuples(
            [("A", 1), ("A", 2), ("A", 3), ("B", 1), ("C", 1)], names=["block", "month"]
        )
        self.base = implied(
            pd.DataFrame(
                {"ww": 0.5, "wd": 0.2, "p_mean": 10.0, "p_sd": 3.0, "p_skew": 1.0},
                index=idx,
            )
        )
        self.y = pd.Series(2.4, index=idx)
        self.obs = self.base.assign(
            ww=[0.55, 0.55, 0.55, 0.65, 0.6], wet=[0.1, 0.1, 0.1, 0.3, 0.2]
        )

    def test_weighting_and_fixture(self):
        a, b = fit(self.base, self.obs)
        np.testing.assert_allclose([a, b], [1.5, 4 / 9])
        x = predict(self.base, self.y, 1, a, b)
        for item in (x, rounded(x)):
            valid(item.ww, item.wd, item.wet, item.p_mean, 1)
            np.testing.assert_allclose(item.wet, 0.2)
            np.testing.assert_allclose(item.p_mean, 12, atol=0.02)
            np.testing.assert_allclose(item.yield_mm * 30, 72, atol=0.05)

    def test_exclusion(self):
        first, params = crossfit(self.base, self.obs, self.y, 1)
        revised = self.obs.copy()
        revised.loc["A", ["ww", "wet"]] = 0.4
        second, other = crossfit(self.base, revised, self.y, 1)
        pd.testing.assert_series_equal(params.loc["A"], other.loc["A"])
        pd.testing.assert_frame_equal(first.loc["A"], second.loc["A"])
        self.assertFalse(first.loc["B"].equals(second.loc["B"]))

    def test_failures(self):
        for v in (np.nan, 1.2, -0.01):
            with self.assertRaises(ValueError):
                fit(self.base.assign(ww=v), self.obs)
        with self.assertRaises(ValueError):
            crossfit(self.base, self.obs.iloc[::-1], self.y, 1)
        with self.assertRaises(ValueError):
            predict(self.base, self.y / 100, 1, 1, 1)
        with self.assertRaises(ValueError):
            solve(lambda _: 0.0, 0.2)


if __name__ == "__main__":
    unittest.main()
