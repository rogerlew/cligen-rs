import unittest

import numpy as np
import pandas as pd
from continuation import KEEP, LENGTHS, P, annual, candidate, compare, implied


class Continuation(unittest.TestCase):
    def setUp(self):
        ix = pd.MultiIndex.from_product(
            [["B"], ["p"], range(1, 13)], names=["block", "par", "month"]
        )
        self.base = implied(
            pd.DataFrame(
                [[10.0, 4.0, 1.0, 5 / 11, 0.1, 0.0, 0.0]] * 12, columns=P, index=ix
            )
        )
        self.r = pd.DataFrame(
            [[0.2, 0.4, 0.6, 190 / 450, 280 / 600, 5 / 11, 0.28]] * 12,
            columns=[
                "prism",
                "gridmet",
                "daymet",
                "equal",
                "family",
                "trial",
                "common",
            ],
            index=ix,
        )

    def test_fixture(self):
        x = candidate(self.base, self.r)
        np.testing.assert_allclose(x.ww, 7 / 15)
        np.testing.assert_allclose(x.wet, 3 / 19)
        np.testing.assert_allclose(x.yield_mm, 30 / 19)
        np.testing.assert_allclose(self.base.wet, 11 / 71)
        self.assertTrue(x[KEEP].equals(self.base[KEEP]))
        a = annual(self.base, x, self.base)
        self.assertAlmostEqual(
            a["depth_mm"]["change"], LENGTHS.sum() / 30 * 10 * (3 / 19 - 11 / 71)
        )
        self.assertEqual(a["wet_days"]["decreases"], 0)

    def test_ties_and_alignment(self):
        with self.assertRaises(ValueError):
            candidate(self.base, self.r.iloc[::-1])
        tied = candidate(self.base, self.r * 0 + 5 / 11)
        pd.testing.assert_frame_equal(tied, self.base)

    def test_fixed_fields(self):
        with self.assertRaises(AssertionError):
            compare(self.base, self.base.assign(wd=0.2), self.base)


if __name__ == "__main__":
    unittest.main()
