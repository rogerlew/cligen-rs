"""Check location and field screening without fetching any weather data."""

import unittest

import numpy as np
from calendar_window import DATES, DAYMET
from relocate import warnings
from relocate_grids import screened


class ReviewedLocations(unittest.TestCase):
    def test_elevation_threshold(self):
        for residual in (-100, 100):
            self.assertEqual(warnings("elevation", residual, False), "elevation")
        for residual in (-99.999, 99.999):
            self.assertEqual(warnings("elevation", residual, False), "candidate")

    def test_historical_warning(self):
        flags = "shift|offset|elevation"
        self.assertEqual(warnings(flags, 5, True), "shift|offset")
        self.assertEqual(warnings(flags, 5, False), "shift")

    def test_masks(self):
        x = np.zeros((4, len(DATES)))
        x[:, ~np.array(DAYMET)] = np.nan
        x[0, 0] = -1
        x[1, 1] = 5
        x[3, 2] = -2
        result = screened(x, True)
        self.assertEqual(np.isfinite(result).sum(), 4 * 10950 - 4)
        self.assertTrue(np.isnan(result[1:3, 1]).all())
        self.assertEqual(result[0, 2], 0)
