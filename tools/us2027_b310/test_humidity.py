import unittest

import numpy as np
from humidity import from_q, from_rh, invert, monthly


class Humidity(unittest.TestCase):
    def test_units(self):
        self.assertAlmostEqual(float(invert(611.2)), 0)
        self.assertTrue(np.isnan(invert(0)))
        # FAO-56 example 5, daily vapor pressure 1.70 kPa.
        self.assertAlmostEqual(
            float(from_rh(18, 25, 54, 82)), float(invert(1700)), delta=0.05
        )
        self.assertTrue(np.isnan(from_rh(25, 18, 54, 82)))
        self.assertTrue(np.isnan(from_rh(18, 25, 82, 54)))
        self.assertGreater(float(from_rh(10, 30, 75, 100)), 10)
        self.assertAlmostEqual(
            float(from_q(0.01, 0)), float(invert(101300 * 0.01 / 0.62578))
        )
        self.assertLess(float(from_q(0.01, 2000)), float(from_q(0.01, 0)))

    def test_native(self):
        x = np.full((1, 10958), 12.0)
        x[0, 365] = np.nan
        normal, years = monthly(x, True)
        self.assertTrue((years == 30).all())
        self.assertTrue((normal == 12).all())
        self.assertEqual(monthly(x, False)[1][0, -1], 29)
        x[0, 59] = np.nan
        self.assertEqual(monthly(x, True)[1][0, 1], 29)
