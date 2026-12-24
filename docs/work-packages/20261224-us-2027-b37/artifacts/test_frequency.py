import unittest

import numpy as np
import pandas as pd
from frequency_test import derive, rounded, valid


class Frequency(unittest.TestCase):
    def setUp(self):
        self.b = pd.DataFrame(
            {"ww": [0.6], "wd": [0.1], "p_mean": [10.0], "p_sd": [3.0], "p_skew": [1.0]}
        )
        self.y = pd.Series([2.4])

    def test_flow(self):
        for q, d, m in ((0.2, 0.1, 12), (1 / 6, 0.08, 14.4)):
            x = derive(self.b, self.y, pd.Series([q]), 1)
            self.assertAlmostEqual(x.wd[0], d)
            self.assertAlmostEqual(x.p_mean[0], m)
            self.assertAlmostEqual(x.yield_mm[0] * 30, 72)
            y = rounded(x)
            valid(y.ww, y.wd, y.wet, y.p_mean, 1)

    def test_boundary(self):
        x = derive(self.b.assign(ww=0.5), self.y, pd.Series([2 / 3]), 0)
        self.assertAlmostEqual(x.wd[0], 1.0)
        for q in (0.8, 0.0, 1.0, np.nan, np.inf):
            with self.assertRaises(ValueError):
                derive(self.b.assign(ww=0.5), self.y, pd.Series([q]), 0)

    def test_amount_and_keys(self):
        for y in (0.1, 0.0, np.nan, np.inf):
            with self.assertRaises(ValueError):
                derive(self.b, pd.Series([y]), pd.Series([0.2]), 1)
        with self.assertRaises(ValueError):
            derive(self.b, self.y, pd.Series([0.2], index=[1]), 0)


if __name__ == "__main__":
    unittest.main()
