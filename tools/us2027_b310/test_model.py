"""Shifted-window fixtures for support and persistence, no source inputs."""

import unittest

import model
import numpy as np


class Window(unittest.TestCase):
    def setUp(self):
        self.axis = model.Calendar(True)
        model.calendar = self.axis
        model.updated = True

    def test_overlap(self):
        np.testing.assert_array_equal(
            model.WINDOW[: -model.TAIL], model.AXIS[model.TAIL :]
        )
        np.testing.assert_array_equal(
            model.DAYMET[: -model.TAIL], model.DAYS[model.TAIL :]
        )
        self.assertEqual(model.TAIL, 1826)

    def test_eligibility_and_pairs(self):
        x = np.arange(len(model.WINDOW)) % 5 + 0.0
        x[~self.axis.native] = np.nan
        good = self.axis.complete([x], True)
        self.assertTrue(good.all())
        self.assertEqual(self.axis.complete([x], False).sum(), 352)

        def counts():
            return model.sample({2: [x]}, good, "P").counts[0, :, 1:3].sum()

        self.assertEqual(counts(), 10941)
        x[-1] = np.nan
        good = self.axis.complete([x], True)
        self.assertEqual(good.sum(), 359)
        self.assertFalse(good[-1])
        self.assertEqual(counts(), 10941 - 31)
        x[59] = np.nan
        self.assertFalse(self.axis.complete([x], True)[1])

    def test_vintage_and_gap(self):
        x = np.ones(len(model.WINDOW))
        for year in (2020, 2022):
            x[
                (model.WINDOW >= np.datetime64(f"{year}-11-02"))
                & (model.WINDOW <= np.datetime64(f"{year}-12-31"))
            ] = np.nan
        good = self.axis.complete([x], False)
        self.assertEqual(good.sum(), 356)
        self.assertEqual(good.reshape(30, 12).all(1).sum(), 28)
        st = model.sample({0: [x]}, good, "P")
        self.assertFalse(st.ok(24).any())
        self.assertEqual(st.counts[0, 0, 1:3].sum(), 30 * 31 - 3)

    def test_require_all_grids_for_rain(self):
        x = np.arange(len(model.WINDOW)) % 7 + 0.0
        grids = {i: {"p": x.copy()} for i in range(3)}
        grids[2]["p"][~self.axis.native] = np.nan
        self.assertIsNone(model.estimate({0: grids[0]}, np.zeros(3), "P"))
        st, values, _ = model.estimate(grids, np.zeros(3), "P")
        self.assertTrue(st.ok(24).all())
        np.testing.assert_allclose(values[:, 0] * values[:, 5], st.values[0, :, 6])
