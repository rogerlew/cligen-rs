import unittest

import numpy as np
import pandas as pd
from constraint import FIX, LENGTHS, P, cyclic_occupancy, frequency, variants


class Balance(unittest.TestCase):
    def test_identity(self):
        fixture = FIX
        b = pd.DataFrame(
            [[9, 4, 1, fixture["ww"], fixture["wd"], 0.19, 1.71]], columns=P
        )
        d = b.assign(p_mean=8, wet=0.3, p_sd=5, p_skew=2, yield_mm=fixture["daily_mm"])
        arms = variants(b, d)
        x = arms["B3.3"].iloc[0]
        self.assertAlmostEqual(x.wet, fixture["q"])
        self.assertAlmostEqual(x.p_mean, fixture["conditional_mm"])
        self.assertAlmostEqual(30 * x.yield_mm, fixture["thirty_day_mm"])
        self.assertEqual((x.p_sd, x.p_skew), (5, 2))
        self.assertEqual(arms["mean_only"].p_sd.iloc[0], 4)
        self.assertAlmostEqual(arms["split"].yield_mm.iloc[0], 0.19 * 8)

    def test_fail_closed(self):
        for w, d in FIX["invalid"] + [[np.nan, 0.1], [0.5, np.inf]]:
            with self.assertRaises(ValueError):
                frequency(np.array([w]), np.array([d]))

    def test_calendar(self):
        self.assertEqual(LENGTHS.sum(), 10958)
        self.assertEqual(LENGTHS[9, 1], 29)
        w = np.array([[0.91, 0.25, 0.62] * 4, [0.6] * 12])
        d = np.array([[0.14, 0.04, 0.3] * 4, [0.1] * 12])
        expected = cyclic_occupancy(w, d)
        np.testing.assert_allclose(expected[1], 0.2 * LENGTHS.mean(axis=0))
        wet = np.zeros(len(w))
        for _ in range(2):
            totals = np.zeros_like(w)
            for lengths in LENGTHS:
                for m, count in enumerate(lengths):
                    for _ in range(count):
                        wet = wet * w[:, m] + (1 - wet) * d[:, m]
                        totals[:, m] += wet
        np.testing.assert_allclose(expected, totals / 30, atol=1e-10)


if __name__ == "__main__":
    unittest.main()
