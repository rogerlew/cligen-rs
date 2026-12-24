"""Public algebra, fallback and mask fixtures for the B3.2 revision."""

import unittest

import numpy as np
import revise as r


class Revision(unittest.TestCase):
    def test_mass(self):
        from climate import weights

        ids = [0, 1]
        self.assertEqual(weights(ids, "rain").tolist() + [0], r.FIX["rain_mass"])
        self.assertEqual(weights([1], "rain").tolist(), r.FIX["single_source"])
        counts = np.zeros((2, 12, 8))
        counts[:, :, 0] = np.array(r.FIX["wet_counts"])[:, None]
        st = r.Stats(ids, None, None, None, None, counts)
        np.testing.assert_allclose(
            r.catalog.effective(st, weights(ids, "rain"), "p_mean")[:, 0],
            r.FIX["conditional_weights"],
        )

    def test_masks(self):
        g = {i: {"p": np.arange(10958) % 3} for i in range(3)}
        self.assertIsNone(r.stats(r.remaining({2: g[2]}), "P"))
        old = r.stats(g, "P")
        new = r.stats(r.remaining(g), "P")
        self.assertEqual(new.days[-1] - old.days[-1], 8)
        self.assertEqual(r.common(old).days[-1], old.days[-1])
        np.testing.assert_array_equal(r.common(old).counts, old.counts[:2])
        self.assertEqual(r.common(old).ids, [0, 1])

    def test_retention(self):
        r.catalog.choice = {"rain": True}
        r.catalog.errors = {}
        site = {"par": "fixture", "location": "candidate", "ghcn_max_km": "0"}
        for row in r.catalog.group_rows(
            site, {}, np.zeros(3), dict.fromkeys(r.P[:5], np.zeros(12)), "P", "positive"
        ):
            self.assertTrue(
                (row["final_flag"] == ("E" if row["record"][0] else "U")).all()
            )
            self.assertTrue(np.isnan(row["final"]).all())
