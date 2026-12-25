"""Fixtures for descriptive spread and signed period differences."""

import unittest

import numpy as np
from support import bands, directions


class Support(unittest.TestCase):
    def test_upper_bounds_and_missing(self):
        self.assertEqual(bands(np.array([0, 0.5, 1, 2, 2.001, np.nan]), 1), "NNMWVS")
        self.assertEqual(bands(np.array([0.025, 0.05, 0.1, 0.11]), 0.05), "NMWV")

    def test_time_is_separate(self):
        self.assertEqual(directions(np.array([-22.0, 0, 22, np.nan])), "-=+?")
        self.assertEqual(bands(np.full(4, 0.370), 1), "NNNN")
