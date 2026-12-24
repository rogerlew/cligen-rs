import json
import unittest

import numpy as np
import pandas as pd
from climate import CIVIL, convert, rain_counts, rain_metrics, stats, weights
from develop import correction, decide
from inputs import point_name, selector
from preflight import DAYS, HERE, check

F = json.loads((HERE / "fixtures.json").read_text())


class Research(unittest.TestCase):
    def test_calendar(self):
        check()
        st = stats(
            {
                0: {"p": np.ones_like(CIVIL, float)},
                2: {"p": np.where(DAYS, 1.0, np.nan)},
            },
            "P",
        )
        self.assertEqual(st.days.sum(), 10950)
        self.assertEqual(st.counts[0, :, 1].sum(), 10942)
        self.assertFalse(st.ok(10).any())

    def test_weights(self):
        for supplied, value in F["weights"]:
            ids = np.flatnonzero(supplied)
            np.testing.assert_allclose(weights(ids), np.array(value)[ids])
        np.testing.assert_allclose(weights([0, 1, 2], "rain"), [0.375, 0.125, 0.5])

    def test_precipitation(self):
        x = np.array(F["rain"]["depth"])
        for name in ("positive", "mm1"):
            c = rain_counts(
                x, np.ones_like(x, bool), name == "mm1", np.zeros_like(x, int)
            )
            np.testing.assert_array_equal(c[0, :5], F["rain"][name])
            y = x[x > 0] if name == "positive" else x[x >= 1]
            vals = rain_metrics(c, np.full(12, len(x)))[0]
            np.testing.assert_allclose(
                vals[:3], [y.mean(), y.std(), np.mean(((y - y.mean()) / y.std()) ** 3)]
            )
            self.assertAlmostEqual(vals[0] * vals[5], vals[6])

    def test_constant_decimal_depth(self):
        rain = np.resize([0.0, 0.3], len(CIVIL))
        st = stats({0: {"p": rain}}, "P")
        self.assertFalse(st.ok(24).any())
        self.assertTrue((st.values[0, :, 1] == 0).all())
        self.assertTrue(np.isnan(st.values[0, :, 2]).all())

    def test_grade(self):
        from catalog import grade

        scores = np.array(list(F["grade"].values()))
        np.testing.assert_array_equal(
            grade(scores, np.full(4, 24), False, False), list("ABCD")
        )
        self.assertEqual(grade(0.1, 24, True, False), "C")
        self.assertEqual(grade(0.1, 24, False, True), "D")

    def test_units(self):
        got = [
            convert(k, v)
            for k, v in zip(["p_sd", "tmax", "sdmin", "solar"], F["unit_inputs"])
        ]
        np.testing.assert_allclose(got, F["unit_outputs"])

    def test_access(self):
        allowed = {
            k: r["ghcn"]
            for k, r in selector("partitions.csv").items()
            if r["role"] == "fit"
        }
        for key, site in selector("stations.csv").items():
            if site["role"] in F["withhold"]:
                with self.assertRaises(PermissionError):
                    point_name(allowed, key)
        self.assertEqual(len(allowed), 298)

    def test_correction_gate(self):
        self.assertEqual(correction(np.ones(9)), 0)
        self.assertEqual(correction(np.full(10, 3)), -0.5)
        df = pd.DataFrame(
            {
                "par": list(range(20)),
                "field": ["tmax", "tmin"] * 10,
                "point": 0.0,
                "first": 1.0,
                "trial": 0.7,
                "block": np.repeat(np.arange(10), 2),
            }
        )
        self.assertTrue(decide(df, ["tmax", "tmin"])["pass_gate"])
        df.loc[df.field == "tmax", "trial"] = 1.06
        self.assertFalse(decide(df, ["tmax", "tmin"])["pass_gate"])


if __name__ == "__main__":
    unittest.main()
