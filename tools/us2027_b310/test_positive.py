"""Synthetic dry-month cases on the canonical calendar."""

import unittest

import model
import numpy as np
from positive import estimate


class Positive(unittest.TestCase):
    def sample(self, events):
        model.calendar = model.Calendar(True)
        arrays = {}
        for source, values in enumerate(events):
            x = np.zeros(len(model.WINDOW))
            x[np.flatnonzero(model.calendar.index == 6)[: len(values)]] = values
            if source == 2:
                x[~model.calendar.native] = np.nan
            arrays[source] = {"p": x}
        return model.common_sample(arrays, "P")[2]

    def test_positive(self):
        s = self.sample([[2, 0, 5], [1, 2], [1]])
        self.assertFalse(s.ok(24)[6])
        target, _, _ = estimate(s, 6)
        self.assertTrue(np.isfinite(target).all())
        self.assertAlmostEqual(target[0] * target[5] * 930, (3 * 7 + 3) / 4)
        self.assertTrue(np.isnan(s.values[2, 6, 2]))
        s.years[6] = 23
        self.assertIsNone(estimate(s, 6))

    def test_single(self):
        s = self.sample([[], [3], []])
        y, ww, constant = estimate(s, 6)
        self.assertTrue(ww and constant)
        self.assertEqual(list(y[1:4]), [0, 0, 0])
        self.assertAlmostEqual(y[6] * 930, 0.75)
        self.assertIsNone(estimate(s, 5))

    def test_existing(self):
        s = self.sample([[1, 0, 3, 4, 0] * 15] * 3)
        self.assertTrue(s.ok(24)[6])
        y, ww, constant = estimate(s, 6)
        self.assertFalse(ww or constant)
        target = model.parameters(
            s.blend(np.zeros(3), "rain"), s.counts, s.values, model.ODDS
        )
        np.testing.assert_array_equal(y, target[6])
