"""Synthetic tests for the B5 scientific comparisons and release filters."""

import unittest

import boundary as b
import numpy as np
import pandas as pd
import score


class Analysis(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        b.preflight()

    def test_prior_month(self):
        import climate as c

        # Losing January 31 removes the wet-to-wet February 1 transition
        # even though February still has identical coverage.
        p = np.zeros(len(c.DAYS))
        p[30:32] = 2
        complete = np.ones_like(c.DAYS)
        linked = complete.copy()
        linked[30] = False
        a = c.stats({0: {"p": p}}, "P", {"p": p, "linked": complete})
        z = c.stats({0: {"p": p}}, "P", {"p": p, "linked": linked})
        self.assertEqual(a.bits[1], z.bits[1])
        self.assertEqual(a.counts[1, 1, 3] - z.counts[1, 1, 3], 1)

    def test_gates(self):
        before = np.ones(4)
        for values, mae, tail, expected in [
            ([0.98] * 4, [], [], "pass"),
            ([0.99] * 4, [], [], "mixed"),
            ([0.5, 0.5, 1, 1], [], [], "mixed"),
            ([0.9] * 4, ["ww"], [], "mixed"),
            ([0.9] * 4, [], ["wd"], "mixed"),
            ([0.8] * 3, [], [], "insufficient"),
        ]:
            r = score.verdict(before[: len(values)], np.array(values), mae, tail)
            self.assertEqual(r["decision"], expected)

    def test_blocks(self):
        import climate as c

        rows = []
        for t in ("positive", "mm1"):
            for block in range(4):
                for field in c.P:
                    for _ in range(10 if block == 0 else 1):
                        row = {
                            "field": field,
                            "block": block,
                            "threshold": t,
                            "scale": c.SCALE[field],
                            "observed": 0.0,
                        }
                        for key in ("common", "archive"):
                            row[key + "_first"] = c.SCALE[field] * (
                                2 if block == 0 else 1
                            )
                            row[key + "_final"] = row[key + "_first"] * 0.9
                        rows.append(row)
        for v in score.rain_gate(pd.DataFrame(rows)).values():
            self.assertAlmostEqual(v["before"], 1.25)
            self.assertEqual(v["decision"], "pass")

    def test_suppression(self):
        df = pd.DataFrame(
            {
                "arm": "final",
                "level": "station",
                "field": "ww",
                "cells": [1, 10, 20],
                "stations": [1, 3, 7],
                "mae": [1.0, 2.0, 3.0],
            }
        )
        score.suppress(df, "grade_errors", ["mae"])
        self.assertEqual(df.mae.notna().tolist(), [False, False, True])


if __name__ == "__main__":
    unittest.main()
