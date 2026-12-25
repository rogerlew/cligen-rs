import unittest

import numpy as np
from promote import eligible, parameters


class Promotion(unittest.TestCase):
    def test_normals(self):
        from normals import DAYS, expected, summary

        row = {
            "ww": 0.6,
            "wd": 0.1,
            "p_mean": 12,
            "tmax": np.arange(12),
            "tmin": np.arange(12) - 5,
        }
        months = expected(row)
        np.testing.assert_allclose(months[3], [72, 6, 3, -2])
        result = summary(np.stack([months, months], axis=-1))
        np.testing.assert_allclose(
            result[0, :, 0],
            [
                2.4 * 10958 / 30,
                0.2 * 10958 / 30,
                DAYS @ row["tmax"] / DAYS.sum(),
                DAYS @ row["tmin"] / DAYS.sum(),
            ],
        )

    def test_population(self):
        import json

        from normals import project

        data = json.loads((project.PROMOTION / "normals.json").read_bytes())
        regions = data["regions"]
        total = regions.pop("All regions")
        self.assertEqual(len(regions), 9)
        self.assertEqual(total["all"]["count"], 2416)
        self.assertEqual(total["withheld"]["count"], 93)
        for key in ("all", "withheld"):
            self.assertEqual(
                sum(r[key]["count"] for r in regions.values()), total[key]["count"]
            )
        np.testing.assert_allclose(
            np.average(
                [r["all"]["normals"] for r in regions.values()],
                axis=0,
                weights=[r["all"]["count"] for r in regions.values()],
            ),
            total["all"]["normals"],
            atol=0.00011,
        )
        self.assertIsNone(regions["West"]["withheld"]["normals"])

    def test_joint(self):
        # Equal prior counts, PRISM and Daymet persistence both 0.5.
        # gridMET persistence must have no effect. 72 mm over six wet days.
        x = np.zeros((3, 1, 8))
        x[:, :, 1] = 100
        x[:, 0, 3] = [50, 90, 50]
        values = np.zeros((3, 1, 7))
        values[:, 0, 6] = [2, 3.6, 100]
        base = np.array([[9.0, 3.0, 1.0, 0.7, 0.2, 0.5, 4.5]])
        result = parameters(base, x, values, (1.5, 4 / 9))
        np.testing.assert_allclose(result, [[12, 3, 1, 0.6, 0.1, 0.2, 2.4]])
        self.assertEqual(base[0, 0], 9)

    def test_support(self):
        self.assertEqual(eligible("A", 3), "estimate")
        self.assertEqual(eligible("D", 2), "retain")
        self.assertEqual(eligible("E", 3), "retain")
        self.assertEqual(eligible("U", 3), "unresolved")
        with self.assertRaises(ValueError):
            eligible("?", 3)


if __name__ == "__main__":
    unittest.main()
