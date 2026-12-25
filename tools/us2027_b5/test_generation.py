"""Synthetic burn pairs and adversarial missingness."""

import unittest

import numpy as np
from generation import departure, extreme


class Generation(unittest.TestCase):
    def test_complete_burn_sets_by_endpoint(self):
        values = np.zeros((2, 2, 3, 12, 2))
        values[..., 0] = 10
        values[:, 0, :, :, 1] = np.array([9, 10, 11])[:, None]
        values[:, 1, :, :, 1] = np.array([10, 12, 14])[:, None]
        values[0, 0, 1, 5, 0] = np.nan
        row = departure(30, "tmax", values)
        self.assertEqual((row["months"], row["excluded"]), (23, 1))
        self.assertEqual(row["2015_bias"], 0)
        self.assertAlmostEqual(row["2015_mae"], 2 / 3)
        self.assertEqual(row["2015_burn_mean_mae"], 0)
        self.assertEqual(row["2027_bias"], 2)
        self.assertEqual(row["paired_sd"], 1)
        self.assertEqual(row["2027_burn_sd"], 2)
        self.assertTrue(row["review_mae"] and row["review_tail"])

    def test_extreme_pairing(self):
        x = np.array([[[1, 2, 3], [5, 4, 3]], [[20, 45, 9], [2, 3, np.nan]]])
        r = extreme(100, "annual_mm", x)
        self.assertEqual((r["stations"], r["excluded"]), (1, 1))
        self.assertEqual(r["paired_change"], 2)
        self.assertEqual(r["paired_sd"], 2)


if __name__ == "__main__":
    unittest.main()
