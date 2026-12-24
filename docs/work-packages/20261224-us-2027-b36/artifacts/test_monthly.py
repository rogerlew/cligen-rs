import unittest

import numpy as np
import pandas as pd
from monthly import P, implied, monthly_stats, split


class Monthly(unittest.TestCase):
    def setUp(self):
        idx = pd.MultiIndex.from_tuples(
            [("b", "p", 4)], names=["block", "par", "month"]
        )
        self.base = implied(
            pd.DataFrame([[10.0, 3.0, 1.0, 0.6, 0.1, 0.2, 2.0]], columns=P, index=idx)
        )
        self.depth = self.base.assign(
            yield_mm=(3 * 80 + 48) / 4 / 30, p_sd=5.0, p_skew=2.0
        )

    def test_hand(self):
        x, y = split(self.base, self.depth)
        self.assertAlmostEqual(x.p_mean.iloc[0], 12)
        stats = monthly_stats(x, self.base)
        self.assertAlmostEqual(stats["depth_mm"]["estimate"], 72)
        self.assertAlmostEqual(stats["wet_days"]["estimate"], 6)
        self.assertAlmostEqual(stats["depth_mm"]["bias"], 12)
        self.assertEqual((x.p_sd.iloc[0], x.p_skew.iloc[0]), (3, 1))
        self.assertEqual((y.p_sd.iloc[0], y.p_skew.iloc[0]), (5, 2))

    def test_count(self):
        x, _ = split(implied(self.base.assign(ww=0.5)), self.depth)
        self.assertAlmostEqual(x.wet.iloc[0] * 30, 5)
        self.assertAlmostEqual(x.p_mean.iloc[0], 14.4)
        self.assertAlmostEqual(x.yield_mm.iloc[0] * 30, 72)

    def test_invalid(self):
        with self.assertRaises(ValueError):
            split(self.base, self.depth.reset_index(drop=True))
        for w in (np.nan, 1.1):
            with self.assertRaises(ValueError):
                split(self.base.assign(ww=w), self.depth)


if __name__ == "__main__":
    unittest.main()
